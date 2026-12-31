//! craft-dock-rs — A DOCK da casa: a ilha layer-shell ancorada ao sul
//! com pins e dinâmicos por EVENTO de toplevel (zero scan de /proc em
//! produção).

// ELITE · craft-dock-rs — main.rs (E132). A dock (taskbar) da casa em
// Rust: o corpo do craft-dock-gui (PyGObject, 2137 linhas) traduzido
// para gtk-rs + gtk4-layer-shell, ~40MB de RAM do Python fora.
//
// A ARQUITETURA (a lei do degrau — ver Cargo.toml):
//   · icons.rs  — identidade e ícone (PURE, testado local);
//   · procapp.rs — a sonda /proc do AppImage (PURE, testado local);
//   · sock.rs   — o protocolo do bus.sock + a gramática de
//     casamento de janelas (PURE + cliente UnixStream, testado local);
//   · ui.rs     — a camada GTK4/layer-shell (feature "gui" — compila
//     só onde há GTK dev; o CI do pacote é quem a valida).
//
// ESCOPO HONESTO DESTA v0.1 (o que foi PORTADO do Python):
//   ✓ pins (~/.config/elite/dock-pins — 1 desktop-id por linha, 2ª
//     coluna = hint de app_id, '#' é comentário; pin inválido é
//     ignorado com log, NUNCA crash — a lei da run #93);
//   ✓ a gramática UMA do clique (a viva de E140/E151, F27 (1.0-147)
//     completa os gestos do dono): esquerdo foca/cicla (toggle MIN no
//     app focado, E89) · MEIO abre NOVA JANELA do app (F27 — o MESMO
//     verbo do item "Nova janela" do menu, sem abrir o menu) · SCROLL
//     cima/baixo alterna o foco ENTRE as janelas do app (F27 — o anel
//     do clique ao contrário, com 2+ janelas) · direito abre o MENU DE
//     CAMADA (Fixar/Desafixar · Nova janela · Fechar janela(s) — E140,
//     na janela Overlay própria 1.0-109 §2.1);
//   ✓ o snapshot do bus.sock por ASSINATURA (thread de fundo com o
//     BusClient persistente do elite-core — Hello + reconexão honesta
//     5→20→100ms E135; cada `Windows` publicado é push com latência
//     ~0; o tick de 5s vivo cuida de ceifa/guard/pins — o toplevel.sock
//     de era morreu com o C de 3 gerações);
//   ✓ indicador "running" pela JANELA REAL (v2.10.3), dinâmicos com o
//     índice comm→.desktop, botões RAW com a denylist E106;
//   ✓ A CADEIA DE ÍCONES E130 completa (tema/fold → steam → Gear
//     Lever → cache sha256 → .DirIcon do mount vivo → extração em
//     THREAD com atualização via MainContext → glifo honesto) E o
//     matching reverse-DNS dos Flatpaks com ícone oficial dos exports
//     (E132 — a ordem do dono); E133: o degrau WINE/PROTON (o .exe do
//     cmdline → o cache exe-icons → os caches de jogo Steam/Lutris/
//     Heroic/Hydra → o ícone adjacente → a extração do recurso PE
//     embutido em THREAD) e o degrau BINÁRIO CUSTOM (ícone adjacente
//     ao /proc/<pid>/exe de Electron/Snap/Nix/portables);
//   ✓ o guard de lançamento de 8s (E71: o clique no vão não duplica)
//     com a liberação no MAP (E88) e a ceifa dos filhos zumbis;
//   ✓ E134 — a SINCRONIZAÇÃO IMEDIATA com o snapshot real: a graça do
//     vazio E71 (LIST vazio segurado 2 rodadas) APOSENTADA — o
//     indicador preso após fechar janelas transitórias morreu com ela;
//   ✓ SIGUSR1 = toggle W-S-d · SIGUSR2 = reload dos pins (v2.5.0).
// O QUE NÃO FOI PORTADO (nomeado, nunca escondido):
//   ✗ o MENU do direito E74 (craft-menu, o de launcher): o direito é o verbo
//     DIRETO "nova sessão" da gramática v2.10.10 — sem menu nesta v1;
//   ✗ o fallback de foco com o daemon morto: NUNCA EXISTIU — o foco é
//     NATIVO do protocolo wlr-foreign-toplevel no elite-daemon pela
//     dock (a era do binário externo de teclado sintético morreu com
//     o wlrctl na v160); sem daemon os verbos de foco/fecho ficam sem
//     rede NESTA v1 e o lançar segue honesto no log;
//   ✗ a E101 completa (a graça de 3s da classe daemonizada): o guard
//     aposenta no MAP, no expiry de 8s ou na morte do lançador — sem
//     o meio-tempo recursivo do Python;
//   ✗ a transição suave v2.11 (GtkRevealer) e a higiene E129 de
//     pixbufs (a GTK4 usa texturas próprias — o leak da GTK3 não se
//     aplica igual, mas a transição animada falta);
//   ✗ o _dismiss_overlays (pkill nwg-drawer) e o casaco de terminal
//     "foot" nos TUI fica no exec_ready (ESSE foi portado).
// E134 — A DOCK É DEFINITIVAMENTE ESTA: o craft-dock-gui Python saiu do
// pacote e da árvore (a migração da ordem do dono — o craft-bars lança
// SÓ o binário Rust; o post_upgrade remove o arquivo velho e encerra o
// processo Python vivo dos rigs da dose anterior).
// v164 — A INSTÂNCIA ÚNICA É DA PRÓPRIA DOCK (a evidência do
// dump-profundo-v163 §3: durante o reexec do elite-system no
// craft-update, DUAS instâncias da craft-dock-rs coexistiram na tela
// — o supervisor do daemon de era segurava a vaga residente, mas o
// TRIO que renasce na dose (o daemon reexec + o spawn novo) deixava
// a dock de era viva enquanto a nova abria a própria janela
// layer-shell: DUAS pílulas na mesma tela). A trava exclusiva veste
// NO PRÓPRIO CORPO da dock: flock em
// $XDG_RUNTIME_DIR/elite/dock-instance.lock ANTES de qualquer GTK —
// a segunda instância SIGTERMa o PID gravado (só se o comm é
// craft-dock-rs — PID reciclado é inocente), espera a liberação e
// SÓ ENTÃO abre a janela layer-shell (uma pílula em qualquer reexec).
// 1.0-103 — A AUDITORIA BYTE A BYTE: o stub sem-gui NÃO carrega o núcleo
// (o binário honesto de exit 1 não tem os módulos — zero dead_code no
// alvo; os módulos existem para o TESTE (cfg(test)) e para a GUI de
// verdade (feature "gui") — a lei do degrau sem um allow na casa)
#[cfg(any(test, feature = "gui"))]
mod icons;
// v156 (Commit 4) — A NORMALIZAÇÃO ÓPTICA: o funil std-only dos ícones
// (alpha-trim, escala 80%, densidade < 0.45 → squircle) — testa em
// qualquer lugar, veste a GUI pela ui.rs (a lei do degrau).
#[cfg(any(test, feature = "gui"))]
mod optics;
#[cfg(any(test, feature = "gui"))]
mod procapp;
#[cfg(any(test, feature = "gui"))]
mod sock;

#[cfg(feature = "gui")]
mod ui;

use std::path::PathBuf;

/// E132 — a versão do corpo Rust (o corpo Python v2.10.x foi APOSENTADO
/// pela E134: esta é a ÚNICA dock da casa).
/// F28 (1.0-148) — O CARIMBO NASCE DO CARGO (env!: a compilação veste a
/// versão REAL do pacote — o log de arranque jurava "0.1.0" enquanto o
/// pacote vestia 1.0-147: o mesmo carimbo que o craft-dump usa desde a
/// era; o bump mora no Cargo.toml da dose, JUNTO do pkgrel do build).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Um pin do dock-pins: o desktop-id (coluna 1) e o hint de app_id
/// opcional (coluna 2 — para apps que se apresentam com um id que nem
/// o StartupWMClass nem o binário adivinham).
#[derive(Debug, Clone, Default)]
pub struct Pin {
    pub desktop_id: String,
    pub hint: String,
}

/// 1.0-104 — O PIN DO LAUNCHER-HELPER NÃO É APP (a ordem do dono: o
/// 'hydra_plus.desktop' de era nascia botão de glifo genérico na dock
/// — o launcher é a PONTE do jogo, não um app; quem quiser o jogo
/// clica no JOGO — o índice da dock casa a janela dele pelo app_id
/// steam_app_* ou pelo título. O juízo é o stem do id, minúsculo, com
/// o traço da casa ('_' == '-')).
pub fn pin_eh_helper(desktop_id: &str) -> bool {
    let n: String = desktop_id
        .trim()
        .trim_end_matches(".desktop")
        .to_lowercase()
        .chars()
        .map(|c| if c == '_' { '-' } else { c })
        .collect();
    n == "hydra-plus"
}

/// Lê o arquivo de pins (PURE — o teste alimenta um arquivo de mentira
/// em temp dir). Pin inválido não derruba a dock: linha ruim é pulada,
/// '#' é comentário, arquivo ilegível = lista vazia (v2.1.1/v2.5.0).
/// 1.0-104 — o pin de LAUNCHER-HELPER é pulado com o mesmo silêncio
/// (a ponte não é app — o jogo é o app).
pub fn read_pins(path: &std::path::Path) -> Vec<Pin> {
    let mut pins = Vec::new();
    let Ok(txt) = std::fs::read_to_string(path) else {
        return pins; // arquivo ausente/ilegível: dock VIVA e vazia
    };
    for line in txt.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() || parts[0].starts_with('#') {
            continue;
        }
        if pin_eh_helper(parts[0]) {
            continue; // launcher-helper: a ponte não é app de dock
        }
        pins.push(Pin {
            desktop_id: parts[0].to_string(),
            hint: parts.get(1).unwrap_or(&"").to_string(),
        });
    }
    pins
}

// ── os caminhos da casa (os MESMOS que o craft-dock-gui APOSENTADO E134
//    usava: pins, CSS, log e cache de ícones ficam nos lugares que os
//    rigs já têm — nenhum outro binário os lê hoje) ───────────────────

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/root"))
}

fn xdg_dir(fallback: &str) -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(fallback))
}

pub fn cache_dir() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".cache"))
}

/// ~/.config/elite/dock-pins (gerido pelo craft-pin; skel de fábrica).
pub fn pins_path() -> PathBuf {
    xdg_dir(".config").join("elite/dock-pins")
}

/// ~/.config/elite/dock.css (a pele da pílula — a MESMA do Python).
pub fn css_path() -> PathBuf {
    xdg_dir(".config").join("elite/dock.css")
}

/// ~/.cache/elite/dock.log (evidência append-only, teto 1 MiB).
pub fn log_path() -> PathBuf {
    cache_dir().join("elite/dock.log")
}

/// ~/.cache/elite/appimage-icons (o cache E130 — o MESMO lugar que o
/// craft-dock-gui aposentado E134 usava: os rigs conservam os ícones
/// já extraídos pela era Python).
pub fn appicon_cache_dir() -> PathBuf {
    cache_dir().join("elite/appimage-icons")
}

/// ~/.cache/elite/icons (E133→1.0-105 — o cache UNIFICADO dos ícones
/// extraídos de executáveis Wine/Proton: `<sha256-do-caminho>.png`, o
/// MESMO formato do appimage-icons; o recurso PE extraído uma vez
/// serve para sempre — a dose 1.0-105 trouxe o caminho da ordem do
/// dono: `~/.cache/elite/icons/`; o dir de era `exe-icons` segue como
/// rede legível de QUEM JÁ tem o ícone extraído (nunca re-extrai o
/// que a era já colheu — o lookup corre os DOIS, a ESCRITA é nova).
pub fn exeicon_cache_dir() -> PathBuf {
    cache_dir().join("elite/icons")
}

/// 1.0-105 — o caminho CACHEADO de um .exe (a rede de era primeiro:
/// quem JÁ tem o ícone em ~/.cache/elite/exe-icons não paga a extração
/// de novo; o MISS é o caminho novo da dose).
#[cfg(any(test, feature = "gui"))]
pub fn exeicon_cache_lookup(exe: &str) -> PathBuf {
    let legado = cache_dir().join("elite/exe-icons");
    let candidato = icons::exe_icon_cache_path(&legado, exe);
    if candidato.is_file() {
        return candidato;
    }
    icons::exe_icon_cache_path(&exeicon_cache_dir(), exe)
}

/// 2.0 — $XDG_RUNTIME_DIR/elite/bus.sock (O FIO VIVO do elite-daemon:
/// o toplevel.sock morreu com o craft-toplevel.c — a dock assina o bus
/// e os verbos viajam por Req/Ack). 1.0-103: cfg(any(test, gui)) — o
/// núcleo procapp não carrega no stub sem-gui (a auditoria byte a byte).
#[cfg(any(test, feature = "gui"))]
pub fn bus_sock() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            #[cfg(any(test, feature = "gui"))]
            let uid = procapp::current_uid();
            #[cfg(not(any(test, feature = "gui")))]
            let uid = u32::MAX;
            format!("/run/user/{uid}").into()
        })
        .join("elite/bus.sock")
}

/// A evidência append-only no dock.log (teto 1 MiB — recente vale
/// mais; log() NUNCA derruba a dock, OSError engolido de propósito).
pub fn log(msg: &str) {
    log_to(&log_path(), msg);
}

/// O corpo do log (path PARAMETRIZADO — o teste prova o teto em cima
/// de um arquivo de mentira em temp dir).
pub fn log_to(path: &std::path::Path, msg: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(meta) = std::fs::metadata(path) {
        if meta.len() > 1_048_576 {
            let _ = std::fs::write(path, b"");
        }
    }
    use std::io::Write;
    if let Ok(mut fh) = std::fs::OpenOptions::new().append(true).create(true).open(path) {
        let _ = writeln!(fh, "{msg}");
    }
}

// ── v164 — A TRAVA DA INSTÂNCIA ÚNICA (uma pílula só, em qualquer reexec) ──

/// v164 — o arquivo da trava: $XDG_RUNTIME_DIR/elite/dock-instance.lock
/// (o MESMO galpão tmpfs do bus.sock — /run/user/<uid>/elite; o reboot
/// não herda fantasma). O supervisor do daemon segue com a vaga DELE
/// (resident-dock.lock) — ESTA trava é da PRÓPRIA dock: quem nasce por
/// QUALQUER porta (o supervisor, a dose, a mão do dono) disputa AQUI.
#[cfg(any(test, feature = "gui"))]
pub fn dock_instance_lock_path() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("elite/dock-instance.lock")
}

/// v164 — o juízo da instância anterior (a porta dos testes): o PID
/// gravado no lock é julgado ANTES de qualquer sinal — `None` (o lock
/// virgem) e o PRÓPRIO pid seguem SEM sinal; o PID morto idem (o flock
/// já soltou com ele — o fóssil de papel não encerra ninguém); o PID
/// VIVO cujo comm é craft-dock-rs é ENCERRADO (a irmã de era que
/// prende a pílula); o PID vivo de OUTRO nome é INOCENTE (PID
/// reciclado do sistema — jamais sinaliza processo alheio).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoInstancia {
    /// nenhuma irmã vive: a trava é nossa
    Segue,
    /// a dock de era prende a pílula: SIGTERM primeiro
    Encerra(u32),
}

#[cfg(any(test, feature = "gui"))]
pub fn juizo_instancia(pid_lido: Option<u32>, comm: Option<&str>, meu_pid: u32) -> AcaoInstancia {
    let Some(pid) = pid_lido else { return AcaoInstancia::Segue };
    if pid == 0 || pid == meu_pid {
        return AcaoInstancia::Segue; // o lock virgem ou o próprio processo
    }
    match comm {
        Some(c) if c.trim() == "craft-dock-rs" => AcaoInstancia::Encerra(pid),
        _ => AcaoInstancia::Segue, // morto, reciclado ou de outro nome: inocente
    }
}

/// C8 — o papel do lock da dock: PID + starttime do /proc (o par que
/// sobrevive à reciclagem de PID). A leitura aceita o papel legado de
/// uma linha (PID só, starttime None).
#[cfg(any(test, feature = "gui"))]
fn parse_papel_instancia(txt: &str) -> (Option<u32>, Option<u64>) {
    let mut linhas = txt.lines();
    let pid = linhas
        .next()
        .and_then(|l| l.trim().parse::<u32>().ok())
        .filter(|p| *p != 0);
    let start = linhas.next().and_then(|l| l.trim().parse::<u64>().ok());
    (pid, start)
}

#[cfg(any(test, feature = "gui"))]
fn papel_instancia(pid: u32, start: Option<u64>) -> String {
    match start {
        Some(s) => format!("{pid}\n{s}\n"),
        None => format!("{pid}\n"),
    }
}

/// C8 — a identidade do PID: state + starttime (campo 22) do
/// /proc/<pid>/stat (o comm pode ter parênteses — rfind(')')).
#[cfg(any(test, feature = "gui"))]
fn estado_e_start_do_pid(pid: u32) -> Option<(char, u64)> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let fim_comm = stat.rfind(')')?;
    let mut campos = stat[fim_comm + 1..].split_whitespace();
    let estado = campos.next()?.chars().next()?;
    let inicio = campos.nth(18)?.parse::<u64>().ok()?;
    Some((estado, inicio))
}

#[cfg(any(test, feature = "gui"))]
fn starttime_do_pid(pid: u32) -> Option<u64> {
    let (estado, inicio) = estado_e_start_do_pid(pid)?;
    if estado == 'Z' {
        None
    } else {
        Some(inicio)
    }
}

#[cfg(any(test, feature = "gui"))]
fn comm_do_pid(pid: u32) -> Option<String> {
    std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .ok()
        .map(|c| c.trim().to_string())
}

#[cfg(any(test, feature = "gui"))]
fn uid_e_meu(pid: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    let meu = std::fs::metadata("/proc/self").ok().map(|m| m.uid());
    let dele = std::fs::metadata(format!("/proc/{pid}")).ok().map(|m| m.uid());
    meu.is_some() && meu == dele
}

/// C8 — confere o starttime do papel contra o /proc vivo: papel legado
/// sem starttime segue aceitando o comm como prova; papel novo exige o
/// MESMO starttime (PID reciclado nunca é sinalizado).
#[cfg(any(test, feature = "gui"))]
pub fn start_confere(start_lido: Option<u64>, start_atual: Option<u64>) -> bool {
    match (start_lido, start_atual) {
        (Some(a), Some(b)) => a == b,
        (Some(_), None) => false,
        (None, _) => true,
    }
}

/// C8 — revalida a irmã AGORA (comm + uid + starttime) antes de
/// qualquer sinal: devolve o PID só quando é a dock de verdade.
#[cfg(feature = "gui")]
fn irma_confirmada(pid_lido: Option<u32>, start_lido: Option<u64>, meu_pid: u32) -> Option<u32> {
    let pid = pid_lido?;
    if pid == 0 || pid == meu_pid || !uid_e_meu(pid) {
        return None;
    }
    let comm = comm_do_pid(pid);
    let start_atual = starttime_do_pid(pid);
    match juizo_instancia(Some(pid), comm.as_deref(), meu_pid) {
        AcaoInstancia::Encerra(p) if start_confere(start_lido, start_atual) => Some(p),
        _ => None,
    }
}

/// v164 — O CORPO DA TRAVA (a gui veste no primeiro instante do main):
/// o juízo nomeia a irmã, o SIGTERM encerra, o flock exclusivo espera a
/// liberação (o /proc/<pid> de era não vira: a morte SOLTA o flock do
/// inode) e o PID NOVO é gravado no papel do lock. O teto é honesto:
/// 5s de SIGTERM e 2s de SIGKILL — quem não solta nem no kill é
/// nomeado no papel e a instância NOVA sai 0 (a pílula de era segue
/// dona da tela: duas janelas é o bug que esta trava mata).
#[cfg(feature = "gui")]
fn instancia_unica() {
    use std::os::unix::io::AsRawFd;
    let lock = dock_instance_lock_path();
    if let Some(dir) = lock.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut avisou = false;
    let inicio = std::time::Instant::now();
    loop {
        // o julgamento da irmã de era (comm + uid + starttime do /proc
        // REVALIDADO agora — o PID reciclado é inocente jamais sinalizado)
        let papel = std::fs::read_to_string(&lock).unwrap_or_default();
        let (pid_lido, start_lido) = parse_papel_instancia(&papel);
        if let Some(pid) = irma_confirmada(pid_lido, start_lido, std::process::id()) {
            if !avisou {
                avisou = true;
                log(&format!(
                    "instância única: a dock de era (pid {pid}) prende a pílula — SIGTERM e espera a liberação do flock (v164: duas janelas layer-shell é o bug que esta trava mata)"
                ));
            }
            unsafe {
                libc::kill(pid as libc::pid_t, libc::SIGTERM);
            }
        }
        // a disputa do flock: LOCK_EX|LOCK_NB — o dono vivo segura
        let f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock);
        let Ok(f) = f else {
            log("instância única: o lock não abriu — seguindo sem a trava (honesto no papel)");
            return;
        };
        let rc = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if rc == 0 {
            use std::io::{Seek, SeekFrom, Write as _};
            let mut f = f;
            // C8 — trunca E volta ao início ANTES de gravar o papel:
            // o arquivo do lock carrega PID + starttime sem lixo antigo
            let _ = f.set_len(0);
            let _ = f.seek(SeekFrom::Start(0));
            let papel = papel_instancia(std::process::id(), starttime_do_pid(std::process::id()));
            let _ = f.write_all(papel.as_bytes());
            log("instância única: o flock da dock-instance.lock é NOSSO (a pílula é uma só — v164)");
            std::mem::forget(f); // o fd vive até o processo: a trava não solta
            return;
        }
        // o lock está preso: 5s de SIGTERM, depois SIGKILL na irmã, e
        // o teto final nomeia (a instância nova SAI 0 — nunca duas)
        if inicio.elapsed() > std::time::Duration::from_secs(7) {
            log("instância única: a irmã de era NÃO soltou o lock (7s) — a instância nova sai e a pílula de era segue dona da tela");
            std::process::exit(0);
        }
        if inicio.elapsed() > std::time::Duration::from_secs(5) {
            // C8 — o SIGKILL também REVALIDA a identidade no instante
            // (o PID pode ter sido reciclado desde o começo da espera)
            if let Some(pid) = irma_confirmada(pid_lido, start_lido, std::process::id()) {
                unsafe {
                    libc::kill(pid as libc::pid_t, libc::SIGKILL);
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

// ── o main: com gui, a dock; sem gui, uma mensagem HONESTA ────────────

#[cfg(feature = "gui")]
fn main() {
    // o --help ANTES de qualquer GTK (a lei E90: a descoberta não
    // depende de biblioteca gráfica instalada)
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && ["-h", "--help", "uso"].contains(&args[1].as_str()) {
        println!(
            "uso: craft-dock — a DOCK nativa da casa (GTK4 + layer-shell; daemon\n\
             \x20    interno da sessão; sem argumentos)\n\
             \n\
             \x20  clique esquerdo: foca/cicla (app focado = MINIMIZA, toggle E89)\n\
             \x20  · meio: nova janela do app (F27) · scroll: alterna as janelas\n\
             \x20  do app (F27) · direito: menu (fixar · nova janela · fechar)\n\
             \x20  pins: ~/.config/elite/dock-pins (craft-pin) · W-S-d alterna\n\
             \x20  (SIGUSR1) · SIGUSR2 re-lê os pins · o papel mora em\n\
             \x20  ~/.cache/elite/dock.log. Chamada pelo elite-daemon session;\n\
             \x20  rodar na mão nasce dock duplicada (lei E30)."
        );
        return;
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        log("sem WAYLAND_DISPLAY — saindo (a dock só vive na sessão)");
        eprintln!("craft-dock: sem WAYLAND_DISPLAY — a dock só vive na sessão");
        std::process::exit(0);
    }
    // v164 — A TRAVA ANTES DE QUALQUER GTK (a janela layer-shell só
    // abre com o flock na mão: o reexec do elite-system no craft-update
    // deixa a dock de era viva por um instante — a trava encerra a
    // irmã e UMA pílula nasce, nunca duas)
    instancia_unica();
    std::process::exit(ui::run());
}

#[cfg(not(feature = "gui"))]
fn main() {
    // Compilado SEM a feature "gui": este binário é o NÚCLEO de
    // lógica (icons/procapp/sock) + os testes da casa — a camada GTK
    // (gtk4/gtk4-layer-shell) exige o pkg-config gtk4 do ambiente de
    // build do pacote. NUNCA uma dock fantasma silenciosa: quem rodar
    // isto recebe a verdade e um exit != 0.
    eprintln!(
        "craft-dock-rs {VERSION} — compilado SEM a feature 'gui': este binário\n\
         \x20é só o núcleo de lógica (protocolo/ícones//proc) e os testes da\n\
         \x20casa. A dock de verdade nasce com `cargo build --release` (feature\n\
         \x20gui ON — exige GTK4 dev no ambiente, o makedepends do PKGBUILD).\n\
         \x20elite-core: o bus da sessão vive em {:?} (o fio 2.0 que a dock\n\
         \x20assina quando a gui existir).",
        elite_core::bus_sock_path(uid_do_procfs())
    );
    std::process::exit(1);
}

/// O uid REAL do processo (procfs — a mesma leitura honesta da casa).
#[cfg(not(feature = "gui"))]
fn uid_do_procfs() -> u32 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        })
        .unwrap_or(1000)
}

/// F5 (1.0-124) — A ORDEM NOVA DO PAPEL (função PURA, a porta dos
/// testes): as linhas do dock-pins vestem a ordem da PÍLULA (cada linha
/// de pin reemitida INTEIRA — o hint da 2ª coluna e o comentário de
/// cauda sobrevivem à mudança de posição); as linhas que não são pins
/// (comentários soltos, ids fora da pílula) seguem no fim. None quando
/// NENHUM id casa (nada a reescrever — o unpin do dono chegou antes).
#[cfg(any(test, feature = "gui"))]
pub fn reordena_linhas(txt: &str, ids: &[String]) -> Option<String> {
    // as linhas classificadas: (é pin?, primeiro token, linha inteira)
    let mut linhas: Vec<(bool, String, String)> = Vec::new();
    for linha in txt.lines() {
        let t = linha.trim();
        let primeira = t.split_whitespace().next().unwrap_or("").to_string();
        let eh_pin = !primeira.is_empty() && ids.contains(&primeira);
        linhas.push((eh_pin, primeira, linha.to_string()));
    }
    if !linhas.iter().any(|(eh, _, _)| *eh) {
        return None; // nenhum pin casou — o papel não é nosso
    }
    let mut out = String::new();
    // os pins na ORDEM NOVA da pílula (a linha ORIGINAL viaja inteira)
    for id in ids {
        if let Some((_, _, linha)) = linhas.iter().find(|(eh, i, _)| *eh && i == id) {
            out.push_str(linha);
            out.push('\n');
        }
    }
    // o resto (comentários, ids fora da pílula) segue depois
    for (eh, _, linha) in &linhas {
        if !eh {
            out.push_str(linha);
            out.push('\n');
        }
    }
    Some(out)
}

// ── F31 — A AUTOLIMPEZA DO PAPEL DOS PINS (a lição do dump-elite-150:
//      o dock-pins do dono carregava 'hydra_plus.desktop' atravessando
//      TODOS os boots — o pin do LAUNCHER-HELPER é pulado pela leitura
//      de sempre, mas o PULO não é PODA: a linha seguia no arquivo para
//      sempre porque o caminho de poda de E139/F24 só julga quem ENTROU
//      na lista de resolução. A dupla também nunca morria: duas linhas
//      do MESMO id viravam DOIS botões na pílula. A cura é PURA: a
//      poda de fósseis de PAPEL roda em TODA remontagem (arranque,
//      reload do vigia, fixar/desafixar) — o helper é ceifado com voz,
//      a duplicata vira UMA linha (a primeira com o hint dela), o
//      comentário e a linha de cabeçalho do dono seguem vivos) ──────

/// F31 — o veredito da poda de papel: `None` = o papel já está limpo
/// (nada a escrever — a segunda passada é no-op idempotente); `Some`
/// devolve o texto LIMPO e o papel dos réus (uma frase por linha
/// ceifada, com o motivo — a voz da casa no dock.log).
pub fn poda_fosseis_pins(txt: &str) -> Option<(String, Vec<String>)> {
    let mut out = String::new();
    let mut reus: Vec<String> = Vec::new();
    let mut vistos: std::collections::HashSet<String> = std::collections::HashSet::new();
    for linha in txt.lines() {
        let t = linha.trim();
        let primeira = t.split_whitespace().next().unwrap_or("");
        // comentário/linha vazia: viaja inteira (o cabeçalho do dono é
        // documento, não pin)
        if primeira.is_empty() || primeira.starts_with('#') {
            out.push_str(linha);
            out.push('\n');
            continue;
        }
        // o LAUNCHER-HELPER é fóssil de papel (a ponte nunca é app: a
        // leitura de sempre pula; agora a LINHA morre também)
        if pin_eh_helper(primeira) {
            reus.push(format!(
                "{primeira} (launcher-helper: a ponte do jogo não é app de dock — 1.0-104)"
            ));
            continue;
        }
        // a DUPLICATA: o id que JÁ vestiu a pílula morre na 2ª ocorrência
        // (a primeira linha com o hint DELA é a que fica)
        if !vistos.insert(primeira.to_string()) {
            reus.push(format!(
                "{primeira} (duplicado: a primeira ocorrência fica — a pílula nunca veste dois botões do mesmo app)"
            ));
            continue;
        }
        out.push_str(linha);
        out.push('\n');
    }
    if reus.is_empty() {
        return None; // papel limpo: zero escrita (idempotente de lei)
    }
    Some((out, reus))
}

// ── F32 (1.0-152) → F33 (1.0-153) — O JUÍZO E A REORDENAÇÃO DO DROP ──
//      (nascidos no DnD externo de F32 e VIVOS no arraste in-process de
//      F33: o drop_antes julga a metade do alvo e o reordena_por_drop
//      move a origem pela IDENTIDADE — o did é a chave estável de
//      sempre, nenhum endereço volátil mora no caminho do drop. O juízo
//      de slot de era (F17: arraste_valido/slot_mais_proximo — o motion
//      caseiro alimentava os dois) morreu COM o mecanismo que os vestia;
//      a remontagem que troca a pílula sob o gesto continua desarmando
//      LIMPO (a lei F17 do gesto nunca sobreviver aos widgets segue
//      viva na remontagem e no cancela_arraste)

/// F32→F33 — O JUÍZO DO ANTES/DEPOIS no alvo do drop: o `x` é o
/// ponteiro DENTRO do botão alvo (F33: o drag-update converte o
/// ponteiro da pílula para a coordenada do alvo — a MESMA régua da
/// coordenada local do DropTarget::motion de era); a
/// metade esquerda veste ANTES (a barra de inserção acende à esquerda
/// do alvo), a direita DEPOIS. Na fronteira exata (o centro) o ANTES
/// vence — o drop na costura é a intenção de vir antes: zero jitter
/// de 1px na divisa.
pub fn drop_antes(x: f64, largura: f64) -> bool {
    x <= largura / 2.0
}

/// F32→F33 — A REORDENAÇÃO POR IDENTIDADE (o coração do drop): a
/// ORIGEM viaja pelo gesto como did (F33: o closure do GestureDrag
/// carrega a chave estável — o ContentProvider de era morreu com o DnD
/// externo) e o ALVO é o did do botão que o juízo PURO apontou com o
/// veredito `antes` do ponteiro. A origem SAI da fila primeiro (o
/// índice do alvo é lido na lista dos VIVOS — o algoritmo nunca deriva
/// endereço de lista que ainda vai mudar). Devolve a ordem NOVA quando
/// há troca REAL; `None` quando a origem ou o alvo não moram na lista
/// (o vigia/remontagem trocou a pílula sob a mão do gesto — nada a
/// escrever, o papel segue a verdade) ou quando a ordem resultante é
/// a MESMA (o drop no lugar: zero escrita, a idempotência de lei).
pub fn reordena_por_drop(ids: &[String], origem: &str, alvo: &str, antes: bool) -> Option<Vec<String>> {
    let pos_origem = ids.iter().position(|i| i == origem)?;
    let mut vivos: Vec<String> = ids.to_vec();
    vivos.remove(pos_origem);
    let pos_alvo = vivos.iter().position(|i| i == alvo)?;
    let destino = if antes { pos_alvo } else { pos_alvo + 1 };
    vivos.insert(destino, origem.to_string());
    (vivos != ids).then_some(vivos)
}

// ── F33 (1.0-153) — O ARRASTE IN-PROCESS (GestureDrag) ──────────────────
//      (a morte do DnD externo: o wl_data_device.start_drag do DragSource
//      de F32 era DESCARTADO pelo labwc — a janela layer-shell da dock
//      vive com KeyboardMode::None e SEM foco de seat ativo, o DnD do
//      Wayland exige exatamente esse foco para nascer, e o GtkButton de
//      origem ainda disputava a sequência com o grab do toolkit: arrastar
//      um pin NÃO FAZIA NADA no rig do dono. A cura é o gtk4::GestureDrag
//      — o arraste inteiro vive DENTRO do processo (begin/update/end na
//      MESMA sequência do GTK, zero ida ao compositor) e o juízo mora em
//      funções PURAS aqui: o limiar de armação e o alvo do ponteiro na
//      coordenada da pílula entram por parâmetro — o teste da casa
//      prova cada degrau SEM GTK nenhum) ─────────────────────────────

/// F33 — O LIMIAR DE ARMAÇÃO do arraste da dock: 8px EUCLIDIANOS da
/// prensa (dx²+dy² > 8²). O GestureDrag NÃO tem threshold embutido —
/// ESTE número é o threshold da casa: 8px mata o jitter do ponteiro a
/// 120Hz (a tremida de ±4px de um clique PARADO nunca arma o arraste)
/// enquanto um clique DE VERDADE sem movimento não chega nem perto; os
/// 6px da era E195/F32 e os 10px da barra são a faixa de referência da
/// casa — a dock veste o meio dela.
pub const ARRASTO_DOCK_PX: f64 = 8.0;

/// F33 — o veredito de ARMAÇÃO (PURE, a porta dos testes): true quando
/// o offset desde a prensa passou do limiar (distância EUCLIDIANA
/// ESTRITAMENTE maior que 8px — o empate exato segue clique: o tremor
/// de 120Hz parado NO limiar não é o dono puxando).
pub fn arrasto_valido(dx: f64, dy: f64) -> bool {
    dx * dx + dy * dy > ARRASTO_DOCK_PX * ARRASTO_DOCK_PX
}

/// F33 — O ALVO DO ARRASTE na coordenada da pílula (PURE, a porta dos
/// testes): `xs` são os retângulos (x, largura) dos pins VIVOS NA
/// ORDEM da pílula, `origem` é o índice do pin puxado DENTRO desse
/// vetor (o alvo JAMAIS é a própria origem — o drop nela é o no-op de
/// sempre) e `x` é o ponteiro na coordenada da pílula (a alocação do
/// botão de origem, relativa à pílula, somada à prensa e ao offset do
/// gesto). Devolve Some((índice do alvo, antes)): o PRIMEIRO pin cuja
/// faixa [x, x+largura] está À FRENTE do ponteiro veste o juízo da
/// metade (o drop_antes de F32 — o negativo à esquerda do alvo é
/// ANTES de lei); o ponteiro à ESQUERDA do primeiro pin é o (primeiro,
/// ANTES), o que passa do último é o (último, DEPOIS); None quando SÓ
/// a origem mora na pílula (nada a reordenar) ou quando a origem não
/// tem mais endereço no vetor (F17: a remontagem trocou a Vec sob o
/// gesto — o silêncio honesto de sempre).
pub fn alvo_do_arraste(xs: &[(f64, f64)], origem: usize, x: f64) -> Option<(usize, bool)> {
    if xs.is_empty() || origem >= xs.len() {
        return None; // pílula vazia ou a origem já não mora aqui (F17)
    }
    for (i, (px, largura)) in xs.iter().enumerate() {
        if i == origem {
            continue; // a origem nunca é alvo dela mesma
        }
        if x < px + largura {
            // dentro da faixa deste pin (ou à frente dele): o juízo da
            // própria metade veste ANTES/DEPOIS
            return Some((i, drop_antes(x - px, *largura)));
        }
    }
    // o ponteiro passou do último: o alvo é o ÚLTIMO pin vivo que não
    // é a origem, DEPOIS dele
    let ultimo = (0..xs.len()).rev().find(|i| *i != origem)?;
    Some((ultimo, false))
}

/// F5 → F28 (1.0-148) — A ESCRITA ATÔMICA da ordem nova: o
/// `elite_core::persist::write_atomic` da fundação (tmp+FSYNC+rename
/// no MESMO dir + a GUARDA DE SEQUÊNCIA T5 — o rename de era sem fsync
/// podia vestir o papel NO CACHE antes do disco: energia cortada no
/// meio deixava o dock-pins MEIO VESTIDO no reboot). Devolve true se
/// vestiu.
#[cfg(any(test, feature = "gui"))]
pub fn pins_reordena(ids: &[String]) -> bool {
    let path = pins_path();
    let Ok(txt) = std::fs::read_to_string(&path) else {
        return false;
    };
    let Some(out) = reordena_linhas(&txt, ids) else {
        return false;
    };
    elite_core::persist::write_atomic(&path, out.as_bytes()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── F32 (1.0-152) — o drag-and-drop nativo (o DnD do toolkit) ──

    #[test]
    fn f32_o_juizo_do_antes_ou_depois_no_ponteiro() {
        // a metade ESQUERDA do alvo veste ANTES, a direita DEPOIS (a
        // barra de inserção acende na costura que o ponteiro pede)
        assert!(drop_antes(4.0, 44.0), "a esquerda do alvo é ANTES");
        assert!(!drop_antes(40.0, 44.0), "a direita do alvo é DEPOIS");
        // a fronteira exata (o centro) veste ANTES — o drop na
        // costura é intenção de vir antes: zero jitter de 1px na divisa
        assert!(drop_antes(22.0, 44.0), "a costura exata veste ANTES");
        // largura ímpar: o 22.5 exato segue ANTES (o <= da metade)
        assert!(drop_antes(22.5, 45.0));
        assert!(!drop_antes(23.0, 45.0));
        // as bordas: a esquerda é ANTES, a direita é DEPOIS
        assert!(drop_antes(0.0, 44.0), "a borda esquerda é ANTES");
        assert!(!drop_antes(44.0, 44.0), "a borda direita é DEPOIS");
    }

    #[test]
    fn f32_a_reordenacao_por_drop_move_o_pin_para_antes_do_alvo() {
        // o dono arrastou o Firefox para ANTES do foot (a frente da fila)
        let ids: Vec<String> = ["foot.desktop", "thunar.desktop", "firefox.desktop"]
            .iter().map(|s| s.to_string()).collect();
        let novo = reordena_por_drop(&ids, "firefox.desktop", "foot.desktop", true).unwrap();
        assert_eq!(
            novo.join(" "),
            "firefox.desktop foot.desktop thunar.desktop",
            "o arrastado ABRE a fila"
        );
    }

    #[test]
    fn f32_a_reordenacao_por_drop_move_o_pin_para_depois_do_alvo() {
        // o foot arrastado para DEPOIS do firefox (o fim da fila)
        let ids: Vec<String> = ["foot.desktop", "thunar.desktop", "firefox.desktop"]
            .iter().map(|s| s.to_string()).collect();
        let novo = reordena_por_drop(&ids, "foot.desktop", "firefox.desktop", false).unwrap();
        assert_eq!(
            novo.join(" "),
            "thunar.desktop firefox.desktop foot.desktop",
            "o arrastado FECHA a fila"
        );
    }

    #[test]
    fn f32_o_drop_no_proprio_lugar_e_zero_escrita() {
        // o drop na posição EQUIVALENTE (antes do vizinho da frente,
        // depois do vizinho de trás) é a MESMA ordem: None — o papel
        // não escreve o que já veste (a idempotência de lei)
        let ids: Vec<String> = ["a.desktop", "b.desktop", "c.desktop"]
            .iter().map(|s| s.to_string()).collect();
        assert!(reordena_por_drop(&ids, "a.desktop", "b.desktop", true).is_none(), "a antes de b já é a ordem");
        assert!(reordena_por_drop(&ids, "c.desktop", "b.desktop", false).is_none(), "c depois de b já é a ordem");
        // o drop EM SI MESMO também é no-op (nada a mover)
        assert!(reordena_por_drop(&ids, "b.desktop", "b.desktop", true).is_none(), "drop em si mesmo não move nada");
    }

    #[test]
    fn f32_a_origem_ou_alvo_fora_da_pilha_e_none_honesto() {
        // a remontagem sob a mão do gesto: o did que o ContentProvider
        // carrega JÁ não mora na pílula (pin podado pelo vigia) — o
        // drop cala, o papel segue a verdade dos widgets vivos
        let ids: Vec<String> = ["a.desktop", "b.desktop"]
            .iter().map(|s| s.to_string()).collect();
        assert!(reordena_por_drop(&ids, "morto.desktop", "a.desktop", true).is_none(), "origem fora da pílula");
        assert!(reordena_por_drop(&ids, "a.desktop", "morto.desktop", true).is_none(), "alvo fora da pílula");
        // pílula vazia: silêncio
        assert!(reordena_por_drop(&[], "a.desktop", "b.desktop", true).is_none(), "pílula vazia");
    }

    #[test]
    fn f32_a_persistencia_do_drop_preserva_comentarios_e_hint() {
        // A CADEIA COMPLETA do drop: reordena_por_drop → reordena_linhas
        // → write_atomic (tmp+fsync+rename da fundação F28) — o
        // comentário de cabeçalho do dono e a 2ª coluna (app_id) de
        // cada linha viajam INTEIROS para a ordem nova
        let dir = std::env::temp_dir().join(format!("craft-dock-rs-dnd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("dock-pins");
        std::fs::write(
            &f,
            "# os fixados da casa\nfoot.desktop\nthunar.desktop org.xfce.Thunar\nfirefox.desktop\n",
        )
        .unwrap();
        // a pílula em ordem de leitura (o read_pins é o juiz)
        let pins = read_pins(&f);
        let ids: Vec<String> = pins.iter().map(|pin| pin.desktop_id.clone()).collect();
        // o dono arrastou o firefox para ANTES do foot
        let novos = reordena_por_drop(&ids, "firefox.desktop", "foot.desktop", true).unwrap();
        let txt = std::fs::read_to_string(&f).unwrap();
        let out = reordena_linhas(&txt, &novos).unwrap();
        assert!(elite_core::persist::write_atomic(&f, out.as_bytes()).is_ok());
        // o papel vestiu: a ordem nova COM o hint e o cabeçalho intactos
        let lido = std::fs::read_to_string(&f).unwrap();
        let linhas: Vec<&str> = lido.lines().collect();
        assert_eq!(linhas[0], "firefox.desktop", "o arrastado abre a fila");
        assert_eq!(linhas[1], "foot.desktop");
        assert_eq!(
            linhas[2], "thunar.desktop org.xfce.Thunar",
            "a 2ª coluna (app_id) viaja inteira"
        );
        assert_eq!(linhas[3], "# os fixados da casa", "o comentário do dono sobrevive");
        // a releitura veste a MESMA pílula nova (hint no lugar certo)
        let relidos = read_pins(&f);
        assert_eq!(relidos[0].desktop_id, "firefox.desktop");
        assert_eq!(relidos[1].desktop_id, "foot.desktop");
        assert_eq!(relidos[2].desktop_id, "thunar.desktop");
        assert_eq!(relidos[2].hint, "org.xfce.Thunar");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ── F33 (1.0-153) — o arraste in-process (GestureDrag) ──

    #[test]
    fn f33_o_limiar_de_8px_arma_o_arraste_e_nao_o_clique() {
        // a fronteira é EUCLIDIANA e ESTRITAMENTE maior que 8px: a
        // tremida de 7.99px do ponteiro a 120Hz é clique, o puxão de
        // 8.01px é o dono arrastando — e o empate EXATO de 8.0 segue
        // clique (o > estrito: o tremor PARADO no limiar não arma)
        assert!(!arrasto_valido(0.0, 0.0), "o clique parado nunca arma");
        assert!(!arrasto_valido(7.99, 0.0), "a tremida de 7.99px é clique");
        assert!(arrasto_valido(8.01, 0.0), "o puxão de 8.01px arma");
        assert!(!arrasto_valido(8.0, 0.0), "o empate exato de 8.0 segue clique");
        // a diagonal de √50 ≈ 7.07px não passa (o juízo é da SOMA dos
        // quadrados, nunca do eixo sozinho)
        assert!(!arrasto_valido(-5.0, -5.0), "a diagonal de ~7.07px não arma");
        // o puxão VERTICAL grande arma mesmo com o X pequeno (a
        // euclidiana soma os DOIS eixos — o dono sobe o pin para fora
        // da pílula e solta: o gesto é o MESMO de sempre)
        assert!(arrasto_valido(1.0, 9.0), "o Y grande manda na euclidiana");
        assert!(arrasto_valido(0.0, 8.01));
        assert!(!arrasto_valido(0.0, 7.99));
    }

    #[test]
    fn f33_o_alvo_do_arraste_julga_as_metades_e_as_bordas() {
        // TRÊS pins de 44px lado a lado (a pílula canônica da casa)
        let xs = [(0.0, 44.0), (44.0, 44.0), (88.0, 44.0)];
        // a origem é o PRIMEIRO: a metade esquerda do meio veste ANTES,
        // a direita DEPOIS (a barra de inserção acende na costura)
        assert_eq!(alvo_do_arraste(&xs, 0, 50.0), Some((1, true)), "a esquerda do alvo é ANTES");
        assert_eq!(alvo_do_arraste(&xs, 0, 80.0), Some((1, false)), "a direita do alvo é DEPOIS");
        // o ponteiro DENTRO da própria origem é o lugar de sempre: o
        // alvo cai no vizinho da frente, ANTES dele (a ordem que JÁ
        // veste — o reordena_por_drop devolve None, zero escrita)
        assert_eq!(alvo_do_arraste(&xs, 0, 30.0), Some((1, true)), "dentro da origem é o lugar de sempre");
        // à ESQUERDA do primeiro pin: o primeiro, ANTES
        assert_eq!(alvo_do_arraste(&xs, 1, -10.0), Some((0, true)), "antes do primeiro");
        // à DIREITA do último: o último, DEPOIS
        assert_eq!(alvo_do_arraste(&xs, 0, 500.0), Some((2, false)), "depois do último");
        // o último puxado para fora da pílula não tem pra onde ir: o
        // alvo cai no penúltimo, DEPOIS — a mesma posição de sempre
        assert_eq!(alvo_do_arraste(&xs, 2, 500.0), Some((1, false)), "a origem no fim fica no fim");
        // a costura EXATA entre os pins 1 e 2 (x=88): o juízo é do pin
        // 2, ANTES dele (a fronteira pertence à esquerda do próximo)
        assert_eq!(alvo_do_arraste(&xs, 0, 88.0), Some((2, true)));
        // o centro EXATO do alvo (x=66) veste ANTES (o <= da costura
        // F32 de sempre: zero jitter de 1px na divisa)
        assert_eq!(alvo_do_arraste(&xs, 0, 66.0), Some((1, true)));
        assert_eq!(alvo_do_arraste(&xs, 0, 66.01), Some((1, false)));
    }

    #[test]
    fn f33_o_alvo_do_arraste_sem_vizinho_e_none_honesto() {
        // UM pin só na pílula: o drop é nele mesma — None (nada a
        // reordenar, o gesto solta sem escrever uma linha)
        assert_eq!(alvo_do_arraste(&[(0.0, 44.0)], 0, 10.0), None);
        // pílula vazia: idem (o silêncio de sempre)
        assert_eq!(alvo_do_arraste(&[], 0, 10.0), None);
        // a origem FORA do vetor é o F17 de lei (a remontagem trocou a
        // Vec dos pins sob o gesto): None honesto, o papel segue a
        // verdade dos widgets vivos
        assert_eq!(alvo_do_arraste(&[(0.0, 44.0)], 9, 10.0), None);
    }

    #[test]
    fn f33_o_fim_do_arraste_alimenta_o_drop_e_o_papel_sobrevive() {
        // A CADEIA do drag_end: o (alvo, antes) do ÚLTIMO drag-update é
        // o par que alimenta o reordena_por_drop → reordena_linhas →
        // write_atomic — o comentário de cabeçalho do dono e o hint da
        // 2ª coluna (app_id) viajam INTEIROS na ordem nova (a mesma lei
        // F5/F32, agora comida pelo GestureDrag in-process)
        let dir = std::env::temp_dir().join(format!("craft-dock-rs-f33-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("dock-pins");
        std::fs::write(
            &f,
            "# os fixados da casa\nfoot.desktop\nthunar.desktop org.xfce.Thunar\nfirefox.desktop\n",
        )
        .unwrap();
        // a pílula em ordem de leitura + a GEOMETRIA viva de três pins
        // de 44px lado a lado (a mesma régua do drag-update da dock)
        let pins = read_pins(&f);
        let ids: Vec<String> = pins.iter().map(|pin| pin.desktop_id.clone()).collect();
        let xs: Vec<(f64, f64)> = ids
            .iter()
            .enumerate()
            .map(|(i, _)| (i as f64 * 44.0, 44.0))
            .collect();
        // o dono puxou o foot (origem 0) e soltou DENTRO da metade
        // DIREITA do firefox (x=120 é o pin 2): o drag_end veste DEPOIS
        // dele — o puxado FECHA a fila
        let (alvo, antes) = alvo_do_arraste(&xs, 0, 120.0).unwrap();
        assert_eq!((alvo, antes), (2, false), "a metade direita do último é DEPOIS");
        let novos = reordena_por_drop(&ids, &ids[0], &ids[alvo], antes).unwrap();
        assert_eq!(
            novos.join(" "),
            "thunar.desktop firefox.desktop foot.desktop",
            "o puxado fecha a fila"
        );
        // o papel veste a ordem nova COM o hint e o cabeçalho intactos
        let txt = std::fs::read_to_string(&f).unwrap();
        let out = reordena_linhas(&txt, &novos).unwrap();
        assert!(elite_core::persist::write_atomic(&f, out.as_bytes()).is_ok());
        let lido = std::fs::read_to_string(&f).unwrap();
        let linhas: Vec<&str> = lido.lines().collect();
        assert_eq!(
            linhas[0], "thunar.desktop org.xfce.Thunar",
            "a linha INTEIRA viaja (o hint na 1ª da fila)"
        );
        assert_eq!(linhas[1], "firefox.desktop");
        assert_eq!(linhas[2], "foot.desktop", "o arrastado fecha a fila");
        assert_eq!(linhas[3], "# os fixados da casa", "o comentário do dono sobrevive");
        let relidos = read_pins(&f);
        assert_eq!(relidos[0].desktop_id, "thunar.desktop");
        assert_eq!(relidos[1].desktop_id, "firefox.desktop");
        assert_eq!(relidos[2].desktop_id, "foot.desktop");
        assert_eq!(relidos[0].hint, "org.xfce.Thunar", "o hint viaja com o dono do pin");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ── F5 (1.0-124) — o arraste dos pins vira papel ──

    #[test]
    fn f5_a_ordem_do_arraste_veste_as_linhas_inteiras() {
        // o papel com hint e comentário de cauda (a linha INTEIRA viaja)
        let papel = "# os fixados\nfoot.desktop\nthunar.desktop org.xfce.Thunar # o files\nfirefox.desktop\n";
        // o dono arrastou o Firefox para a FRENTE (a pílula: ff, foot, thunar)
        let novo = reordena_linhas(
            papel,
            &[
                "firefox.desktop".to_string(),
                "foot.desktop".to_string(),
                "thunar.desktop".to_string(),
            ],
        )
        .unwrap();
        let linhas: Vec<&str> = novo.lines().collect();
        assert_eq!(linhas[0], "firefox.desktop", "o arrastado abre a fila");
        assert_eq!(linhas[1], "foot.desktop");
        assert_eq!(
            linhas[2], "thunar.desktop org.xfce.Thunar # o files",
            "a linha INTEIRA viaja (hint + cauda)"
        );
        assert_eq!(linhas[3], "# os fixados", "o comentário segue vivo no fim");
    }

    #[test]
    fn f31_a_poda_ceifa_o_helper_e_a_duplicata_com_voz() {
        // o papel do dump-elite-150: o helper atravessava TODOS os boots
        // (a leitura pulava, a poda de E139 nunca o via) e a duplicata
        // vestia DOIS botões do mesmo app
        let papel = "# pins da dock — 1 ID de .desktop por linha\n\
                     qalculate-gtk.desktop\n\
                     foot.desktop\n\
                     firefox.desktop\n\
                     hydra_plus.desktop\n\
                     foot.desktop org.xfce.Foot # a dupla\n\
                     # comentário de cauda do dono\n";
        let (limpo, reus) = poda_fosseis_pins(papel).unwrap();
        // o helper morre com o motivo nomeado
        assert!(reus.iter().any(|r| r.starts_with("hydra_plus.desktop") && r.contains("launcher-helper")));
        // a duplicata morre com o motivo nomeado
        assert!(reus.iter().any(|r| r.starts_with("foot.desktop") && r.contains("duplicado")));
        assert_eq!(reus.len(), 2, "só o helper e a dupla são réus: {reus:?}");
        // os vivos seguem na ordem de sempre
        let linhas: Vec<&str> = limpo.lines().collect();
        assert!(linhas.contains(&"qalculate-gtk.desktop"));
        assert!(linhas.contains(&"foot.desktop"));
        assert!(linhas.contains(&"firefox.desktop"));
        assert!(!limpo.contains("hydra_plus"), "o fóssil do helper sai do papel");
        assert_eq!(limpo.matches("foot.desktop").count(), 1, "UMA linha só do foot");
        // os comentários do dono viajam inteiros
        assert!(linhas.contains(&"# pins da dock — 1 ID de .desktop por linha"));
        assert!(linhas.contains(&"# comentário de cauda do dono"));
    }

    #[test]
    fn f31_a_poda_e_idempotente_no_papel_limpo() {
        // segunda passada no papel limpo: None (zero escrita — a lei)
        let papel = "# cabeçalho\nfoot.desktop\nthunar.desktop org.xfce.Thunar\n";
        assert!(poda_fosseis_pins(papel).is_none());
        // papel de só comentários também é limpo
        assert!(poda_fosseis_pins("# nada\n").is_none());
        // a segunda passada no resultado da primeira também é None
        let sujo = "a.desktop\na.desktop\n";
        let (limpo, _) = poda_fosseis_pins(sujo).unwrap();
        assert!(poda_fosseis_pins(&limpo).is_none(), "a segunda passada é no-op");
    }

    #[test]
    fn f31_a_primeira_ocorrencia_fica_com_o_hint_dela() {
        // a duplicata MATA a segunda linha — a primeira (com hint)
        // sobrevive: a pílula segue casando o foco pelo hint da primeira
        let papel = "b.desktop b.app.B\nb.desktop outra.cosa\n";
        let (limpo, reus) = poda_fosseis_pins(papel).unwrap();
        assert_eq!(limpo, "b.desktop b.app.B\n");
        assert_eq!(reus.len(), 1);
        assert!(reus[0].starts_with("b.desktop"));
    }

    #[test]
    fn f31_o_helper_de_traço_e_maiuscula_tambem_morre() {
        // as gramáticas de era (hífen, caixa alta) são o MESMO fóssil
        for fossil in ["Hydra-Plus.desktop", "hydra-plus.desktop", "HYDRA_PLUS.desktop"] {
            let papel = format!("a.desktop\n{fossil}\n");
            let (_, reus) = poda_fosseis_pins(&papel).unwrap();
            assert_eq!(reus.len(), 1, "{fossil} é réu");
        }
    }

    #[test]
    fn f5_a_reordenacao_sem_pin_casado_e_none_honesto() {
        // o unpin do dono chegou ANTES do soltar: nada a reescrever
        let papel = "# só comentários\nfoo.desktop\n";
        assert!(reordena_linhas(papel, &["bar.desktop".to_string()]).is_none());
        // papel vazio: idem (nada nosso no chão)
        assert!(reordena_linhas("", &["foo.desktop".to_string()]).is_none());
    }

    #[test]
    fn f5_o_id_fora_da_pílula_não_morre_na_reordenação() {
        // um pin no papel que a pílula não listou (dinâmico demorado)
        // SEGUE no papel — a reordenação nunca apaga o que não moveu
        let papel = "foot.desktop\nfoo.desktop\nbar.desktop\n";
        let novo = reordena_linhas(papel, &["bar.desktop".to_string()]).unwrap();
        let linhas: Vec<&str> = novo.lines().collect();
        assert_eq!(linhas[0], "bar.desktop", "o arrastado abre");
        assert!(linhas.contains(&"foot.desktop"), "o não-listado sobrevive");
        assert!(linhas.contains(&"foo.desktop"), "o não-listado sobrevive (2)");
    }

    #[test]
    fn pins_da_casa_com_hint_e_comentarios() {
        let dir = std::env::temp_dir().join(format!("craft-dock-rs-pins-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("dock-pins");
        std::fs::write(
            &f,
            "# os fixados da casa\n\
             foot.desktop\n\
             thunar.desktop org.xfce.Thunar\n\
             \n\
             # um comentário no meio\n\
             io.github.kolunmi.Bazaar.desktop\n\
             hydra_plus.desktop\n\
             linha-invalida-sem-ponto   \n",
        )
        .unwrap();
        let pins = read_pins(&f);
        // 1.0-104 — o pin do LAUNCHER-HELPER é pulado (a ponte do jogo
        // não é app de dock — o glifo genérico de era morre na raiz)
        assert_eq!(pins.len(), 4);
        assert_eq!(pins[0].desktop_id, "foot.desktop");
        assert_eq!(pins[0].hint, "");
        assert_eq!(pins[1].hint, "org.xfce.Thunar");
        assert_eq!(pins[3].desktop_id, "linha-invalida-sem-ponto");
        // arquivo ausente: lista VAZIA (a dock vive — run #93 nunca mais)
        assert!(read_pins(&dir.join("nao-existe")).is_empty());
    }

    #[test]
    fn o_pin_do_launcher_helper_nao_e_app() {
        // a ponte do jogo NÃO é app de dock (a forma com '_' e com '-')
        assert!(pin_eh_helper("hydra_plus.desktop"));
        assert!(pin_eh_helper("Hydra-Plus.desktop"));
        // o jogo e os apps da casa SEGUEM na fila
        assert!(!pin_eh_helper("steam_app_413150.desktop"));
        assert!(!pin_eh_helper("foot.desktop"));
        assert!(!pin_eh_helper("hydra.desktop"));
        assert!(!pin_eh_helper(""));
    }

    #[test]
    fn caminhos_sao_os_do_python() {
        // pins/log/cache nos MESMOS lugares que o craft-dock-gui usava
        // (a compatibilidade de estado sobreviveu à aposentadoria E134)
        assert!(pins_path().ends_with("elite/dock-pins"));
        assert!(css_path().ends_with("elite/dock.css"));
        assert!(log_path().ends_with("elite/dock.log"));
        assert!(appicon_cache_dir().ends_with("elite/appimage-icons"));
        // 1.0-105 — o cache UNIFICADO da dose: ~/.cache/elite/icons (o
        // dir de era exe-icons segue como rede LEGÍVEL do lookup)
        assert!(exeicon_cache_dir().ends_with("elite/icons"));
        assert!(bus_sock().ends_with("elite/bus.sock"));
    }

    #[test]
    fn e157_o_lookup_do_exeicone_veste_a_rede_de_era() {
        // 1.0-105 — quem JÁ tem o ícone no dir de era (exe-icons) não
        // paga a extração de novo: o lookup devolve o caminho de era
        // quando o arquivo EXISTE; o MISS cai no caminho novo da dose
        let legado = cache_dir().join("elite/exe-icons");
        let antigo = icons::exe_icon_cache_path(&legado, "/opt/jogo/A.exe");
        let novo = exeicon_cache_lookup("/opt/jogo/A.exe");
        if antigo.is_file() {
            assert_eq!(novo, antigo, "o ícone de ERA veste — zero re-extração");
        } else {
            assert_eq!(
                novo,
                icons::exe_icon_cache_path(&exeicon_cache_dir(), "/opt/jogo/A.exe"),
                "o MISS veste o caminho novo da dose"
            );
        }
    }

    #[test]
    fn v164_o_juizo_da_instancia_unica_nunca_encerra_inocente() {
        // A EVIDÊNCIA do dump-profundo-v163 §3: duas instâncias da dock
        // coexistiram na tela durante o reexec do craft-update — a
        // trava da v164 encerra A IRMÃ de era e nunca um inocente:
        // (a) o lock VIRGEM (pid None): segue sem sinal
        assert_eq!(juizo_instancia(None, None, 777), AcaoInstancia::Segue);
        // (b) o PRÓPRIO pid (o re-read do lock que a própria dock
        // gravou — o flock é do inode, o papel é só a voz): segue
        assert_eq!(juizo_instancia(Some(777), Some("craft-dock-rs"), 777), AcaoInstancia::Segue);
        // (c) o pid 0 do lock sujo: segue (nunca sinaliza o init)
        assert_eq!(juizo_instancia(Some(0), Some("craft-dock-rs"), 777), AcaoInstancia::Segue);
        // (d) A IRMÃ de era: pid vivo, comm craft-dock-rs → ENCERRA
        // (o SIGTERM veste e o flock dela solta com a morte)
        assert_eq!(
            juizo_instancia(Some(4242), Some("craft-dock-rs"), 777),
            AcaoInstancia::Encerra(4242)
        );
        // (e) o comm com a bandeira de fim de linha do /proc: idem
        // (o /proc/<pid>/comm vem com \n — o trim da casa veste)
        assert_eq!(
            juizo_instancia(Some(4242), Some("craft-dock-rs\n"), 777),
            AcaoInstancia::Encerra(4242)
        );
        // (f) o PID RECOLADO (reciclado pelo sistema para OUTRO nome):
        // INOCENTE — jamais sinaliza processo alheio
        assert_eq!(
            juizo_instancia(Some(4242), Some("systemd"), 777),
            AcaoInstancia::Segue
        );
        // (g) o comm ILGÍVEL (o processo morreu no meio da leitura):
        // sem prova, sem sinal (o flock do morto já soltou sozinho)
        assert_eq!(juizo_instancia(Some(4242), None, 777), AcaoInstancia::Segue);
    }

    #[test]
    fn c8_o_papel_da_instancia_e_identidade_revalidam_starttime() {
        // papel novo: PID + starttime; legado: só PID
        assert_eq!(parse_papel_instancia("4242\n987654\n"), (Some(4242), Some(987654)));
        assert_eq!(parse_papel_instancia("4242\n"), (Some(4242), None));
        assert_eq!(parse_papel_instancia("0\n5\n"), (None, Some(5)));
        assert_eq!(
            parse_papel_instancia(&papel_instancia(4242, Some(987654))),
            (Some(4242), Some(987654))
        );
        // starttime divergente = PID reciclado: NUNCA sinaliza
        assert!(start_confere(Some(10), Some(10)));
        assert!(!start_confere(Some(10), Some(11)));
        assert!(!start_confere(Some(10), None));
        // papel legado sem starttime segue aceitando o comm como prova
        assert!(start_confere(None, Some(11)));
        // o /proc desta dock de teste fala o starttime real
        let meu = std::process::id();
        assert!(starttime_do_pid(meu).is_some(), "o /proc/self fala o starttime");
        assert!(
            comm_do_pid(meu).map(|c| !c.is_empty()).unwrap_or(false),
            "o /proc/self fala o comm"
        );
        assert!(uid_e_meu(meu), "o /proc/self é do nosso uid");
        // pid inexistente (além do pid_max) não tem starttime nem comm
        assert!(starttime_do_pid(4_294_967_293).is_none());
        assert!(comm_do_pid(4_294_967_293).is_none());
    }

    #[test]
    fn v164_o_caminho_da_trava_mora_no_runtime_da_sessao() {
        // o MESMO galpão tmpfs do bus.sock: /run/user/<uid>/elite — o
        // reboot não herda fantasma (a trava de /tmp de era morreu)
        std::env::set_var("XDG_RUNTIME_DIR", "/run/user/4242");
        assert_eq!(
            dock_instance_lock_path(),
            PathBuf::from("/run/user/4242/elite/dock-instance.lock")
        );
        std::env::remove_var("XDG_RUNTIME_DIR");
        assert_eq!(
            dock_instance_lock_path(),
            PathBuf::from("/tmp/elite/dock-instance.lock"),
            "sem runtime: a queda honesta do /tmp (o lock não pode panificar a dock)"
        );
    }

    #[test]
    fn log_append_only_com_teto() {
        let dir = std::env::temp_dir().join(format!("craft-dock-rs-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("dock.log");
        std::fs::write(&f, vec![b'x'; 1_048_577]).unwrap();
        // o teto de 1 MiB zera o arquivo e a linha nova entra sozinha
        log_to(&f, "a linha nova depois do teto");
        let txt = std::fs::read_to_string(&f).unwrap();
        assert_eq!(txt, "a linha nova depois do teto\n");
        // abaixo do teto: append puro
        log_to(&f, "a segunda linha");
        let txt2 = std::fs::read_to_string(&f).unwrap();
        assert_eq!(txt2.lines().count(), 2);
    }
}
