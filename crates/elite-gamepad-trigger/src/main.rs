// ═══════════════════════════════════════════════════════════════════════════
// Archcraft ELITE · elite-gamepad-trigger (v168) — O GATILHO UNIVERSAL DO
// MODO CONSOLE
// ═══════════════════════════════════════════════════════════════════════════
// O GESTO ANTI-ACIDENTE (a evidência do dump-v167-completo: o dono pede
// o Modo Console PELO CONTROLE): segurar BTN_MODE (o Home/Guide do Xbox,
// o PS do DualShock/DualSense, o botão da casa do Switch Pro e do 8BitDo)
// por 2 segundos OU segurar o combo BTN_SELECT + BTN_START por 2 segundos
// (a porta dos clones SEM botão Home mapeado). Soltar antes dos 2s CANCELA
// na hora — o tap do Home segue pertencendo ao overlay da Steam/jogo.
//
// AS CERCAS (a proteção contra conflito da diretriz):
//   · o LOCKFILE do elite-bigpicture (${XDG_RUNTIME_DIR}/elite/
//     bigpicture.lock): preso = o Modo Console já está de pé, o gesto cala;
//   · O JOGO VIVO: um /proc varre o comm dos processos por wineserver/
//     gamescope — com jogo na tela o Home segue sendo do jogo (o
//     Steam Input/overlay é o dono da vez);
//   · O REFRIO: 15s de silêncio depois de cada disparo (o lockfile do
//     bigpicture nasce milissegundos depois do gesto — o prazo cobre a
//     largada sem re-trigger).
//
// A LEI DO NÃO-TOQUE: todo /dev/input/event* abre O_RDONLY | O_NONBLOCK e
// NUNCA veste EVIOCGRAB — o jogo e o Steam Input seguem donos do
// dispositivo; o gatilho só OUVE o que passa. A descoberta é pelo
// EVIOCGBIT(EV_KEY): quem tem BTN_GAMEPAD (0x130, o BTN_SOUTH do
// input-event-codes.h) E (BTN_MODE ou o par SELECT+START) é controle.
// O HOTPLUG é REAL: o inotify ouve /dev/input e o Bluetooth/USB que
// chega depois do login entra sem reiniciar nada.
//
// O ZERO BUSY-LOOP: UM epoll espera o inotify + os fds dos controles +
// UM timerfd do prazo do gesto (armado/desarmado pelos eventos; sem
// gesto pendente o processo DORME).
//
// A VIDA DE RESIDENTE: nasce pelo supervisor do elite-daemon (a vaga
// "gamepad-trigger", o mesmo berço do swayosd — stdout/stderr no
// bars.log, respawn com backoff, flock próprio de instância única).
// O GAMEPAD_TRIGGER="0" do bigpicture.conf o deixa ESTACIONADO (dorme
// 1h e re-confere — ligar a chave traz o gatilho no prazo, sem relogin).
// ═══════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// BTN_GAMEPAD é o alias do BTN_SOUTH (linux/input-event-codes.h: o
/// bit que TODO controle de jogo carrega — a palavra do kernel).
const BTN_SOUTH: u16 = 0x130;
const BTN_SELECT: u16 = 0x13a;
const BTN_START: u16 = 0x13b;
const BTN_MODE: u16 = 0x13c;

const EV_KEY: u16 = 0x01;

/// (KEY_MAX 0x2ff + 8) / 8 — o mapa de bits de teclas inteiro.
const KEY_BYTES: usize = 96;

/// O gesto completa em 2s (a diretriz do dono: anti-acidente).
const SEGURAR_MS: u64 = 2_000;
/// O refrigério entre disparos (a largada do bigpicture + o teto de
/// re-trigger do mesmo gesto segurado).
const REFRIO_MS: u64 = 15_000;
/// O sono do estacionado (o GAMEPAD_TRIGGER=0 re-confere por hora).
const SONO_ESTACIONADO_S: u64 = 3_600;

const BIGPICTURE_BIN: &str = "/usr/local/bin/elite-bigpicture";

// ── a pureza testável (a lei do degrau da casa: o núcleo sem syscall) ─────

/// O bit `code` do mapa EVIOCGBIT está aceso?
fn bit_set(mapa: &[u8], code: u16) -> bool {
    let byte = (code / 8) as usize;
    mapa.get(byte)
        .map_or(false, |b| (b >> (code % 8)) & 1 == 1)
}

/// EVIOCGBIT(ev, len) — o _IOR('E', 0x20 + ev, len) do uapi (o request
/// do ioctl montado NA MÃO porque o libc não carrega a macro do kernel;
/// a aritmética é a do linux/ioctl.h: dir 2 = _IOR).
fn eviocgbit(ev: u16, len: usize) -> libc::c_ulong {
    ((2u64) << 30)
        | ((len as u64) << 16)
        | ((b'E' as u64) << 8)
        | ((0x20 + ev as u64) & 0xff)
}

/// O input_event do uapi em 64 bits: timeval (2×i64) + type + code +
/// value — 24 bytes SEM padding (a prova mora no teste de tamanho).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
struct InputEvent {
    _tv_sec: i64,
    _tv_usec: i64,
    kind: u16,
    code: u16,
    value: i32,
}

impl InputEvent {
    fn de_bytes(b: &[u8]) -> Option<Self> {
        if b.len() < std::mem::size_of::<Self>() {
            return None;
        }
        let mut buf = [0u8; std::mem::size_of::<Self>()];
        buf.copy_from_slice(&b[..std::mem::size_of::<Self>()]);
        Some(Self {
            _tv_sec: i64::from_le_bytes(buf[0..8].try_into().ok()?),
            _tv_usec: i64::from_le_bytes(buf[8..16].try_into().ok()?),
            kind: u16::from_le_bytes(buf[16..18].try_into().ok()?),
            code: u16::from_le_bytes(buf[18..20].try_into().ok()?),
            value: i32::from_le_bytes(buf[20..24].try_into().ok()?),
        })
    }
}

/// O estado do gesto de UM controle (a máquina que o teste julga sem
/// syscall: cada nota move os prazos; `pronto` só veste com os 2s
/// completos de SEGURAR).
#[derive(Debug, Default, Clone)]
struct Gesto {
    select: bool,
    start: bool,
    modo_desde: Option<Instant>,
    combo_desde: Option<Instant>,
}

impl Gesto {
    /// O evento EV_KEY do controle (value 1 = press, 0 = release; o 2
    /// de auto-repeat é silêncio — o prazo já corre do press).
    fn nota(&mut self, code: u16, value: i32, agora: Instant) {
        match value {
            1 => match code {
                BTN_MODE => {
                    self.modo_desde = Some(agora);
                }
                BTN_SELECT => {
                    self.select = true;
                    self.combo_desde = if self.select && self.start {
                        self.combo_desde.or(Some(agora))
                    } else {
                        None
                    };
                }
                BTN_START => {
                    self.start = true;
                    self.combo_desde = if self.select && self.start {
                        self.combo_desde.or(Some(agora))
                    } else {
                        None
                    };
                }
                _ => {}
            },
            0 => match code {
                BTN_MODE => {
                    self.modo_desde = None;
                }
                BTN_SELECT => {
                    self.select = false;
                    self.combo_desde = None;
                }
                BTN_START => {
                    self.start = false;
                    self.combo_desde = None;
                }
                _ => {}
            },
            _ => {}
        }
    }

    /// O prazo mais cedo que COMPLETA o gesto (None = nada pendente).
    fn prazo(&self) -> Option<Instant> {
        [self.modo_desde, self.combo_desde]
            .into_iter()
            .flatten()
            .min()
            .map(|t| t + Duration::from_millis(SEGURAR_MS))
    }

    /// O gesto completou os 2s? (chamado no disparo do timer — as
    /// notas de release já cancelaram quem soltou antes)
    fn pronto(&self, agora: Instant) -> bool {
        let cheio = Duration::from_millis(SEGURAR_MS);
        self.modo_desde.map_or(false, |t| agora.duration_since(t) >= cheio)
            || self
                .combo_desde
                .map_or(false, |t| agora.duration_since(t) >= cheio)
    }

    /// Zera o gesto (após o disparo — o mesmo Hold não dispara 2×).
    fn esvazia(&mut self) {
        *self = Gesto::default();
    }
}

// ── a conf (o GAMEPAD_TRIGGER do bigpicture.conf manda na vida) ───────────

/// Lê uma chave KEY="VALOR" da conf (o ~/.config/elite/bigpicture.conf do
/// dono primeiro; o mestre /usr/local/share/elite/bigpicture/bigpicture.conf
/// de fábrica atrás). None = a chave não mora em nenhum dos dois.
fn conf_le(chave: &str) -> Option<String> {
    let home = std::env::var_os("HOME")?;
    let candidatos = [
        PathBuf::from(&home).join(".config/elite/bigpicture.conf"),
        PathBuf::from("/usr/local/share/elite/bigpicture/bigpicture.conf"),
    ];
    for caminho in candidatos {
        let Ok(papel) = std::fs::read_to_string(&caminho) else {
            continue;
        };
        for linha in papel.lines() {
            let Some(resto) = linha.strip_prefix(chave) else {
                continue;
            };
            if let Some(valor) = resto.strip_prefix("=\"") {
                if let Some(valor) = valor.strip_suffix('"') {
                    return Some(valor.to_string());
                }
            }
        }
    }
    None
}

/// O gatilho vive? (default LIGADO — a chave "0" estaciona).
fn habilitado() -> bool {
    conf_le("GAMEPAD_TRIGGER").map_or(true, |v| v != "0")
}

// ── as cercas do disparo ──────────────────────────────────────────────────

/// Há jogo em execução? (o /proc varre o comm dos vivos: wineserver =
/// Proton na tela; gamescope = o compositor de jogo — o Modo Console
/// incluso. O Home segue sendo do JOGO nessas horas.)
fn jogo_vivo() -> bool {
    let Ok(direito) = std::fs::read_dir("/proc") else {
        return false;
    };
    for entrada in direito.flatten() {
        let nome = entrada.file_name();
        let Some(nome) = nome.to_str() else { continue };
        if nome.is_empty() || !nome.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        if let Ok(mut f) = std::fs::File::open(entrada.path().join("comm")) {
            let mut comm = String::new();
            if f.read_to_string(&mut comm).is_ok() {
                let comm = comm.trim_end();
                if comm == "wineserver" || comm == "gamescope" {
                    return true;
                }
            }
        }
    }
    false
}

/// O elite-bigpicture está de pé? (o lockfile dele preso com flock = a
/// superfície viva; o arquivo ausente ou destravado = ninguém na sala).
fn bigpicture_vivo() -> bool {
    let Some(run) = std::env::var_os("XDG_RUNTIME_DIR") else {
        return false;
    };
    let caminho = PathBuf::from(&run).join("elite/bigpicture.lock");
    let Ok(c) = std::ffi::CString::new(caminho.as_os_str().as_bytes()) else {
        return false;
    };
    let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC) };
    if fd < 0 {
        return false; // ausente = ninguém de pé
    }
    let preso = unsafe { libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) } == 0;
    unsafe { libc::close(fd) };
    !preso // destravou por aqui = não estava preso = ninguém; erro = preso
}

/// O disparo: confere as cercas e lança o Modo Console (o filho
/// destacado — o gatilho segue vivo para o próximo gesto).
fn dispara(ultimo: &mut Option<Instant>) {
    let agora = Instant::now();
    if ultimo.is_some_and(|t| agora.duration_since(t) < Duration::from_millis(REFRIO_MS)) {
        return; // o refrigério do gesto (a largada do bigpicture)
    }
    if bigpicture_vivo() {
        eprintln!("elite-gamepad-trigger: o gesto chegou com o Modo Console DE PÉ — o Home segue do jogo (o lockfile falou)");
        *ultimo = Some(agora);
        return;
    }
    if jogo_vivo() {
        eprintln!("elite-gamepad-trigger: o gesto chegou com jogo NA TELA — o Home segue do jogo/overlay (o wineserver/gamescope falou)");
        *ultimo = Some(agora);
        return;
    }
    eprintln!("elite-gamepad-trigger: o gesto completou os 2s — o Modo Console sobe (elite-bigpicture --source gamepad)");
    *ultimo = Some(agora);
    let filho = Command::new(BIGPICTURE_BIN)
        .arg("--source")
        .arg("gamepad")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .process_group(0)
        .spawn();
    if let Err(e) = filho {
        eprintln!("elite-gamepad-trigger: o elite-bigpicture não subiu ({e}) — o binário viaja no pacote elite-system");
    }
}

// ── os dispositivos (a descoberta e o hotplug) ────────────────────────────

/// Um controle aberto (fd + o estado do gesto + o resto de leitura
/// parcial do evdev).
struct Dev {
    fd: i32,
    path: PathBuf,
    sobra: Vec<u8>,
    gesto: Gesto,
}

/// É um controle? (o EVIOCGBIT do EV_KEY: BTN_GAMEPAD presente E a
/// porta do gesto — BTN_MODE ou o par SELECT+START — no mesmo mapa).
fn qualifica(fd: i32) -> bool {
    let mut mapa = [0u8; KEY_BYTES];
    let r = unsafe {
        libc::ioctl(fd, eviocgbit(EV_KEY, KEY_BYTES), mapa.as_mut_ptr())
    };
    if r < 0 {
        return false;
    }
    bit_set(&mapa, BTN_SOUTH) && (bit_set(&mapa, BTN_MODE) || (bit_set(&mapa, BTN_SELECT) && bit_set(&mapa, BTN_START)))
}

fn abre_evento(path: &Path) -> Option<Dev> {
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_NONBLOCK | libc::O_CLOEXEC) };
    if fd < 0 {
        return None;
    }
    if !qualifica(fd) {
        unsafe { libc::close(fd) };
        return None; // teclado/mouse/outro HID: nem abre a conversa
    }
    Some(Dev {
        fd,
        // o to_path_buf é o dono do caminho (o clone de &Path clonaria a
        // REFERÊNCIA — o E0308 da primeira bateria da CI)
        path: path.to_path_buf(),
        sobra: Vec::new(),
        gesto: Gesto::default(),
    })
}

/// Os /dev/input/event* do chão (a ordem é a do nome — estável).
fn lista_eventos() -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir("/dev/input") else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = dir
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map_or(false, |n| n.starts_with("event") && n[5..].bytes().all(|b| b.is_ascii_digit()))
        })
        .collect();
    v.sort();
    v
}

// ── o palco (epoll: inotify + controles + timerfd) ────────────────────────

fn main() {
    eprintln!("elite-gamepad-trigger 1.0.168: o gatilho do Modo Console (gesto de 2s: Home ou Select+Start — evdev O_NONBLOCK SEM EVIOCGRAB, hotplug por inotify, zero busy-loop)");
    // a conf manda na vida: estacionado = dorme e re-confere por hora
    while !habilitado() {
        eprintln!("elite-gamepad-trigger: GAMEPAD_TRIGGER=0 no bigpicture.conf — estacionado (re-confiro em 1h; ligar a chave traz o gatilho)");
        std::thread::sleep(Duration::from_secs(SONO_ESTACIONADO_S));
    }

    // o inotify do /dev/input (o hotplug de verdade: BT/USB que chega
    // depois do login entra sem reiniciar o residente)
    let inot = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
    if inot < 0 {
        eprintln!("elite-gamepad-trigger: o inotify do /dev/input não nasceu — o gatilho dorme (o residente renasce pelo supervisor)");
        std::thread::sleep(Duration::from_secs(SONO_ESTACIONADO_S));
        return;
    }
    unsafe {
        // a máscara do inotify é u32 no uapi (os IN_* do libc são c_int —
        // o OR inteiro veste o cast ÚNICO no fim da expressão)
        libc::inotify_add_watch(
            inot,
            b"/dev/input\0".as_ptr().cast(),
            (libc::IN_CREATE | libc::IN_DELETE | libc::IN_MOVED_TO | libc::IN_MOVED_FROM)
                as u32,
        );
    }

    // o timer do prazo do gesto (armado/desarmado pelas notas — sem
    // gesto pendente o processo DORME no epoll, zero CPU)
    let timer = unsafe { libc::timerfd_create(libc::CLOCK_MONOTONIC, libc::TFD_CLOEXEC) };

    let ep = unsafe { libc::epoll_create1(libc::EPOLL_CLOEXEC) };
    if timer < 0 || ep < 0 {
        eprintln!("elite-gamepad-trigger: o palco (epoll/timerfd) não nasceu — o residente renasce pelo supervisor");
        std::thread::sleep(Duration::from_secs(SONO_ESTACIONADO_S));
        return;
    }

    let mut devs: HashMap<i32, Dev> = HashMap::new();

    let mut ep_add = |fd: i32| unsafe {
        let mut ev = libc::epoll_event { events: libc::EPOLLIN as u32, u64: fd as u64 };
        libc::epoll_ctl(ep, libc::EPOLL_CTL_ADD, fd, &mut ev)
    };
    let _ = ep_add(inot);
    let _ = ep_add(timer);

    let mut ultimo_disparo: Option<Instant> = None;
    revarre(&mut devs, ep, &mut ep_add);

    let mut eventos = [libc::epoll_event { events: 0, u64: 0 }; 16];
    loop {
        let n = unsafe { libc::epoll_wait(ep, eventos.as_mut_ptr(), 16, -1) };
        if n < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            eprintln!("elite-gamepad-trigger: o epoll espertou erro ({err}) — o residente renasce pelo supervisor");
            return;
        }
        let mut mudou_gesto = false;
        let mut tocou_timer = false;
        for ev in &eventos[..n as usize] {
            let fd = ev.u64 as i32;
            if fd == inot {
                drena_inotify(inot);
                revarre(&mut devs, ep, &mut ep_add);
            } else if fd == timer {
                drena_timer(timer);
                tocou_timer = true;
            } else if let Some(dev) = devs.get_mut(&fd) {
                if ev.events & (libc::EPOLLHUP as u32 | libc::EPOLLERR as u32) != 0 {
                    if let Some(dev) = devs.remove(&fd) {
                        eprintln!(
                            "elite-gamepad-trigger: {} saiu do ar (HUP/ERR — o hotplug re-varre)",
                            dev.path.display()
                        );
                        unsafe {
                            libc::epoll_ctl(ep, libc::EPOLL_CTL_DEL, dev.fd, std::ptr::null_mut());
                            libc::close(dev.fd);
                        }
                    }
                    mudou_gesto = true;
                } else if le_eventos(dev, &mut mudou_gesto) {
                    let dev_fd = dev.fd;
                    let dev_path = dev.path.clone();
                    devs.remove(&dev_fd);
                    unsafe {
                        libc::epoll_ctl(ep, libc::EPOLL_CTL_DEL, dev_fd, std::ptr::null_mut());
                        libc::close(dev_fd);
                    }
                    eprintln!(
        "elite-gamepad-trigger: {} desconectou (EOF) — o gesto dele morre com o fio",
        dev_path.display()
    );
                }
            }
        }
        if tocou_timer {
            let agora = Instant::now();
            let mut venceu = false;
            for dev in devs.values_mut() {
                if dev.gesto.pronto(agora) {
                    venceu = true;
                    dev.gesto.esvazia();
                }
            }
            if venceu {
                dispara(&mut ultimo_disparo);
                mudou_gesto = true;
            }
        }
        if mudou_gesto {
            arma_timer(timer, &devs);
        }
    }
}

/// A re-varredura do hotplug: abre quem chegou, fecha quem morreu (a
/// palavra é a lista do /dev/input — o mapa converge para ela).
fn revarre(
    devs: &mut HashMap<i32, Dev>,
    ep: i32,
    ep_add: &mut dyn FnMut(i32) -> i32,
) {
    let vivos = lista_eventos();
    // quem morreu
    let mortos: Vec<i32> = devs
        .values()
        .filter(|d| !vivos.contains(&d.path))
        .map(|d| d.fd)
        .collect();
    for fd in mortos {
        if let Some(dev) = devs.remove(&fd) {
            unsafe {
                libc::epoll_ctl(ep, libc::EPOLL_CTL_DEL, dev.fd, std::ptr::null_mut());
                libc::close(dev.fd);
            }
        }
    }
    // quem chegou
    for path in vivos {
        if devs.values().any(|d| d.path == path) {
            continue;
        }
        if let Some(dev) = abre_evento(&path) {
            eprintln!(
                "elite-gamepad-trigger: controle no ar — {} (o gesto de 2s está de pé)",
                path.display()
            );
            let fd = dev.fd;
            devs.insert(fd, dev);
            if ep_add(fd) < 0 {
                if let Some(dev) = devs.remove(&fd) {
                    unsafe { libc::close(dev.fd) };
                }
            }
        }
    }
}

/// Lê os eventos pendentes de UM controle (as notas do gesto). Devolve
/// true quando o fio morreu (EOF — o controle saiu).
fn le_eventos(dev: &mut Dev, mudou: &mut bool) -> bool {
    let mut buf = [0u8; 8192];
    loop {
        let n = unsafe { libc::read(dev.fd, buf.as_mut_ptr().cast(), buf.len()) };
        if n < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::WouldBlock {
                break; // o não-bloqueante de sempre: drenou tudo
            }
            return true; // EIO e companhia: o fio morreu
        }
        if n == 0 {
            return true; // EOF: o dispositivo saiu
        }
        dev.sobra.extend_from_slice(&buf[..n as usize]);
        let tam = std::mem::size_of::<InputEvent>();
        let mut i = 0;
        while i + tam <= dev.sobra.len() {
            if let Some(ev) = InputEvent::de_bytes(&dev.sobra[i..i + tam]) {
                if ev.kind == EV_KEY {
                    dev.gesto.nota(ev.code, ev.value, Instant::now());
                    *mudou = true;
                }
            }
            i += tam;
        }
        dev.sobra.drain(..i);
    }
    false
}

/// Drena o buffer do inotify (o evento JÁ cumpriu o papel: a re-varredura
/// vem de quem chamou).
fn drena_inotify(inot: i32) {
    let mut buf = [0u8; 4096];
    loop {
        let n = unsafe { libc::read(inot, buf.as_mut_ptr().cast(), buf.len()) };
        if n <= 0 {
            break;
        }
    }
}

/// Drena o timerfd (a leitura zera o sinal).
fn drena_timer(timer: i32) {
    let mut oito = [0u8; 8];
    let _ = unsafe { libc::read(timer, oito.as_mut_ptr().cast(), 8) };
}

/// Arma o timer no prazo mais cedo de TODOS os gestos pendentes (None
/// pendente = timer desarmado — o processo dorme no epoll).
fn arma_timer(timer: i32, devs: &HashMap<i32, Dev>) {
    let prazo = devs.values().filter_map(|d| d.gesto.prazo()).min();
    let its = match prazo {
        Some(quando) => {
            let falta = quando.saturating_duration_since(Instant::now());
            libc::itimerspec {
                it_interval: libc::timespec { tv_sec: 0, tv_nsec: 0 },
                it_value: libc::timespec {
                    tv_sec: falta.as_secs() as i64,
                    tv_nsec: falta.subsec_nanos() as i64,
                },
            }
        }
        None => libc::itimerspec {
            it_interval: libc::timespec { tv_sec: 0, tv_nsec: 0 },
            it_value: libc::timespec { tv_sec: 0, tv_nsec: 0 },
        },
    };
    unsafe {
        // o old_value é *mut (o null() puro nasce *const — o E0308 da
        // primeira bateria da CI)
        libc::timerfd_settime(timer, 0, &its, std::ptr::null_mut());
    }
}

// ── os testes da pureza (a lei do degrau: sem syscall, sem /dev) ──────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v168_o_input_event_tem_24_bytes() {
        assert_eq!(std::mem::size_of::<InputEvent>(), 24, "o uapi de 64 bits");
    }

    #[test]
    fn v168_o_evento_lee_os_bytes_little_endian() {
        let mut b = [0u8; 24];
        b[0..8].copy_from_slice(&77i64.to_le_bytes());
        b[8..16].copy_from_slice(&1i64.to_le_bytes());
        b[16..18].copy_from_slice(&EV_KEY.to_le_bytes());
        b[18..20].copy_from_slice(&BTN_MODE.to_le_bytes());
        b[20..24].copy_from_slice(&1i32.to_le_bytes());
        let ev = InputEvent::de_bytes(&b).expect("24 bytes são um evento");
        assert_eq!((ev.kind, ev.code, ev.value), (EV_KEY, BTN_MODE, 1));
        assert!(InputEvent::de_bytes(&b[..23]).is_none(), "parcial é None");
    }

    #[test]
    fn v168_o_eviocgbit_monta_o_ior_do_uapi() {
        // _IOR('E', 0x21, 96): dir 2, len 96, 'E' 0x45, nr 0x21
        assert_eq!(eviocgbit(EV_KEY, KEY_BYTES), 0x8060_4521);
    }

    #[test]
    fn v168_o_bit_do_mapa_acende_pelo_codigo() {
        let mut mapa = [0u8; KEY_BYTES];
        mapa[0x130 / 8] = 1 << (0x130 % 8); // BTN_SOUTH
        assert!(bit_set(&mapa, BTN_SOUTH));
        assert!(!bit_set(&mapa, BTN_MODE));
        assert!(!bit_set(&[], BTN_SOUTH), "mapa curto não pânica");
    }

    #[test]
    fn v168_o_gesto_do_home_completa_em_2s_e_cancela_no_soltar() {
        let mut g = Gesto::default();
        let t0 = Instant::now();
        g.nota(BTN_MODE, 1, t0);
        assert_eq!(g.prazo(), Some(t0 + Duration::from_millis(SEGURAR_MS)));
        assert!(!g.pronto(t0 + Duration::from_millis(1_999)));
        assert!(g.pronto(t0 + Duration::from_millis(2_000)));
        g.nota(BTN_MODE, 0, t0 + Duration::from_millis(1_500));
        assert_eq!(g.prazo(), None, "soltou antes: o prazo morre");
        assert!(!g.pronto(t0 + Duration::from_secs(10)));
    }

    #[test]
    fn v168_o_gesto_do_combo_select_start_pede_os_dois() {
        let mut g = Gesto::default();
        let t0 = Instant::now();
        g.nota(BTN_SELECT, 1, t0);
        assert_eq!(g.prazo(), None, "um só não é combo");
        g.nota(BTN_START, 1, t0 + Duration::from_millis(300));
        assert_eq!(
            g.prazo(),
            Some(t0 + Duration::from_millis(300) + Duration::from_millis(SEGURAR_MS)),
            "o prazo conta do SEGUNDO pressionado"
        );
        g.nota(BTN_SELECT, 0, t0 + Duration::from_millis(1_000));
        assert_eq!(g.prazo(), None, "soltar um dos dois cancela");
    }

    #[test]
    fn v168_o_auto_repeat_nao_mente_o_prazo() {
        let mut g = Gesto::default();
        let t0 = Instant::now();
        g.nota(BTN_MODE, 1, t0);
        g.nota(BTN_MODE, 2, t0 + Duration::from_millis(500)); // repeat
        assert_eq!(
            g.prazo(),
            Some(t0 + Duration::from_millis(SEGURAR_MS)),
            "o repeat não rearmou o prazo"
        );
    }

    #[test]
    fn v168_o_esvazia_mata_o_gesto_disparado() {
        let mut g = Gesto::default();
        let t0 = Instant::now();
        g.nota(BTN_MODE, 1, t0);
        g.esvazia();
        assert_eq!(g.prazo(), None);
        assert!(!g.pronto(t0 + Duration::from_secs(5)));
    }
}
