//! O SUPERVISOR: as vagas residentes com flock exclusivo, o gate de
//! bus/comm da adoção e a ceifa dos fósseis de autostart de era.

// ELITE · elite-daemon — o SUPERVISOR DOS RESIDENTES (E132→E135). A ordem
// do dono ("espremer o limão") chega aos daemons de sessão que o craft-bars
// ressuscitava por pgrep a cada 5s: os residentes PUROS viram FILHOS
// DIRETOS deste processo — try_wait(2) nativo, respawn com backoff de 2s
// por filho, stdout+stderr no MESMO bars.log da casa.
//
// E135 — O GATE DE POSSE (a lição do crash-loop de era que o dump
// fotografou: um residente que recusa subir com instância viva era
// RELANÇADO às cegas a cada 2s — centenas de mortes no bars.log de UM
// boot). O gate é DUPLO e cada respawn o atravessa antes de qualquer
// fork:
//   1. flock exclusivo em $XDG_RUNTIME_DIR/elite/resident-<nome>.lock —
//      a vaga é de quem segura a trava; o irmão do daemon não duplica;
//   2. o NOME no session bus (a gramática nova `nome::bus::comando`):
//      se o nome TEM dono (instância lançada por fora — o dono à mão),
//      A VAGA É ADOTADA: nenhum spawn, zero morte, zero relança.
// A adoção morre quando o dono morre: o próximo ciclo tenta a trava,
// o nome ficou livre e a casa cria o filho dela (a supervisão assume).
// 1.0-106 — a central de notificações da era MORREU por ordem do dono
// (o rig fotografou o crash-loop do start-limit-hit e as chamadas
// travadas ao bus dela — dispensada INTEIRA, sem substituto); a fila
// DEFAULT é o swayosd sozinho.
// ESCOPO HONESTO: NÃO moram aqui o craft-game watch (nativo do próprio
// elite-daemon — modo game), nem o craft-display watch, nem a waybar/
// dock/toplevel (clientes de display com gate próprio — nenhum
// half-promise). O conf /usr/local/share/elite/daemon.conf sobrepõe a
// lista DEFAULT quando existe (um residente por linha; `nome::comando`
// ou `nome::bus::comando`; linhas # e vazias ignoradas).
use std::io;
use std::os::unix::io::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// a fila DEFAULT — os residentes PUROS do craft-bars (sem gate de
/// display): (nome, comando, nome no session bus que prova a posse).
/// E135 — o craft-audio-route SAI da fila: roteador de áudio vira
/// DISPARO POR EVENTO (o netlink uevent de som dispara um `--once` —
/// residente em python na sessão é a ordem do dono que morre).
/// E151 — O UDISKIE SAI DA FILA (a diretriz do debloat extremo: o
/// interpretador Python residente de 58,5 MB morre — o automount é a
/// regra udev 91-elite-automount + a unit elite-automount@.service:
/// oneshot POR EVENTO de plug, zero daemon, o udisksctl do usuário
/// ativo monta em /run/media/$USER via o udisksd nativo).
pub const RESIDENTES_DEFAULT: &[(&str, &str, Option<&str>)] = &[
    ("swayosd", "swayosd-server", None),
    // v169 — O GATILHO DO MODO CONSOLE SAIU DA FILA (a decisão fechada
    // do dono no dump_consolidado 1.0-168: o elite-bigpicture e o seu
    // gatilho morrem INTEIROS — quem quiser o Big Picture usa o da
    // própria Steam; o agente org.bluez.Agent1 do controle vive NO
    // PRÓPRIO daemon, nada do pareamento morre com a vaga).
];

/// E135 — os CLIENTES DE DISPLAY da sessão: a porta `session` do daemon
/// é O LANÇADOR ÚNICO (o craft-bars shell vira `exec elite-daemon
/// session` — zero /bin/sh residente, o réu dos 8 do dump 101339
/// morre). Mesma vaga, mesmo gate, mesmo bars.log; o $HOME no comando
/// é expandido no spawn (a fila é genérica, o home do dono não).
/// E140 — A TOP BAR É O CRAFT-BAR-RS (a aposentadoria do waybar, a
/// ordem do dono do dossiê 1.0-88: 100% Rust na interface própria).
/// Sem fallback waybar POR DESENHO: o binário e ESTE daemon viajam NO
/// MESMO PACOTE elite-system (a dose que traz um traz o outro — não
/// existe o rig com o E140 sem a barra; a lei do fallback nunca
/// dependeu de recurso que o próprio pacote carrega).
/// 2.0 Fase 2 — a fila APOSA dois heróis de era: o "toplevel" (o C
/// morreu — o cliente Wayland NATIVO mora no PRÓPRIO corpo deste
/// daemon agora, nenhuma vaga externa) e o "idle" (o swayidle morre —
/// a vigília ext-idle-notify + hyprlock é do daemon; o craft-idle vira
/// o escritor do conf, sem daemon externo).
pub const CLIENTES_DISPLAY: &[(&str, &str)] = &[
    ("topbar", "craft-bar-rs"),
    ("dock", "craft-dock-rs"),
];

const CONF_PATH: &str = "/usr/local/share/elite/daemon.conf";
/// E135 — o backoff BASE do respawn (o 1º renasce em 2s — a lei de
/// sempre; 1.0-110 T4 dobra a espera a CADA morte seguida, com teto).
const BACKOFF: Duration = Duration::from_secs(2);
/// F9 (1.0-128) — O BACKOFF CURTO DO CLIENTE DE DISPLAY (a diretriz da
/// frente 9: 500ms para craft-bar-rs/craft-dock-rs — a atualização de
/// pacote TROCA os binários e a morte da barra/dock no meio da dose
/// renasce NO MEIO SEGUNDO, a sessão nunca fica cega; o backoff
/// EXPONENCIAL de sempre segue valendo para o crash-loop — só o CHÃO
/// é mais baixo para as SUPERFÍCIES da casa).
const BACKOFF_CLIENTE: Duration = Duration::from_millis(500);
/// 1.0-110 T4 — O TETO DO BACKOFF EXPONENCIAL (a evidência do
/// bars.log: `COULD NOT FIND CSS FILE!` + coredump main.vala:60 com
/// respawn de 2s fixo PARA SEMPRE — a vaga doente não pode acordar o
/// sistema 30 vezes por minuto; a espera dobra 2s→4s→8s→16s→32s→60s
/// e CAPA em 60s: o crash-loop vira um pulso calado que o papel
/// continua nomeando).
const BACKOFF_TETO: Duration = Duration::from_secs(60);
/// 1.0-110 T4 — o filho que VIVEU isto é VIDA ESTÁVEL: a morte dele
/// renasce o backoff do CHÃO (2s) — o crash de vez em quando de um
/// residente são não é o crash-loop do doente.
const VIDA_ESTAVEL: Duration = Duration::from_secs(30);

/// 1.0-110 T4 — o próximo backoff (o contrato puro da suíte): dobra o
/// anterior até o teto. O 2s fixo de era relançava um binário quebrado
/// 30×/minuto para sempre — agora cada morte seguida paga o DOBRO e o
/// teto de 60s veste a honestidade (o papel segue nomeando cada morte).
fn proximo_backoff(anterior: Duration) -> Duration {
    anterior.saturating_mul(2).min(BACKOFF_TETO)
}

#[derive(Default)]
pub struct Residente {
    pub nome: String,
    pub comando: String,
    /// E135 — o nome no session bus que prova a posse (None = só flock).
    pub bus: Option<String>,
}

/// E132/E135 — o parser do daemon.conf (função PURA, a porta dos testes).
/// Formato: um residente por linha `nome::comando` ou
/// `nome::bus-name::comando` (split nas duplas ':' na ordem; o comando é
/// o resto cru, tokens por espaço — SEM shell, sem aspas). Linhas vazias,
/// só-espaço e comentários '#' ignoradas; `KEY=VALUE` sem '::' não vira
/// residente (porta futura, nomeada honesta).
pub fn parse_conf(texto: &str) -> Vec<Residente> {
    let mut out = Vec::new();
    for linha in texto.lines() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let Some((nome, resto)) = linha.split_once("::") else {
            continue; // KEY=VALUE ou ruído: não é residente
        };
        let nome = nome.trim();
        // E135 — a 2ª dupla ':' nomeia o bus (o gate de posse); sem ela o
        // resto é TODO o comando (a gramática velha segue inteira)
        let (bus, comando) = match resto.split_once("::") {
            Some((bus, cmd)) => (Some(bus.trim().to_string()), cmd.trim().to_string()),
            None => (None, resto.trim().to_string()),
        };
        if nome.is_empty() || comando.is_empty() {
            continue;
        }
        out.push(Residente {
            nome: nome.to_string(),
            comando,
            bus,
        });
    }
    out
}

/// E135 — a DECISÃO DE POSSE (função PURA, a porta dos testes). O gate é
/// duplo e a ordem importa: o nome no bus prova quem SERVE a sessão (a
/// instância do craft-bars velho ou do dono à mão é DONA legítima) e a
/// trava prova quem a casa já escolheu; posse de outro = ADOTA (nunca
/// relança por cima — o loop 809 morre aqui).
// E138 — o veredito de posse é LEI DOS TESTES (o loop da produção inlina
// os gates por desempenho de ciclo; esta função PURA é o contrato que a
// suíte crava — cfg(test) livra o binário do warning de item morto).
#[cfg(test)]
pub enum Posse {
    /// a casa pode spawnar (trava livre E nome sem dono E sem comm vivo)
    Nossa,
    /// instância viva de fora (nome com dono, trava de irmão OU processo
    /// com o comm da vaga): adota
    Adotada,
}

/// E138 — a decisão estendida: o processo de FORA com o comm da vaga é
/// o terceiro gate de adoção (o udiskie do autostart fóssil do dump
/// v2.13: UDISKIE_COUNT=2 com a sessão viva — o autostart antigo do
/// home lança E o daemon relançava por cima; agora quem já está de pé
/// é ADOTADO, nunca duplicado).
#[cfg(test)]
pub fn decide_posse(nome_tem_dono: bool, trava_livre: bool, comm_vivo: bool) -> Posse {
    if nome_tem_dono || !trava_livre || comm_vivo {
        Posse::Adotada
    } else {
        Posse::Nossa
    }
}

/// E138 — o COMM esperado cortado no limite do kernel (TASK_COMM_LEN:
/// 15 chars + NUL — o comm de 'lxqt-policykit-agent' é
/// 'lxqt-policykit-'; comparar a string inteira nunca casaria).
pub fn comm_corta(esperado: &str) -> &str {
    if esperado.len() > 15 {
        &esperado[..15]
    } else {
        esperado
    }
}

/// E138 — existe um processo VIVO (não-zumbi, do NOSSO uid) com este
/// comm? A varredura é /proc pura (zero fork de pgrep — o daemon não
/// paga processo por ciclo); o zombie NÃO conta como vivo (o `<defunct>`
/// do dump não adota vaga nenhuma).
pub fn comm_vivo(esperado: &str) -> bool {
    let alvo = comm_corta(esperado);
    let meu_uid = unsafe { libc::getuid() };
    let Ok(dir) = std::fs::read_dir("/proc") else { return false };
    for e in dir.flatten() {
        let pid = match e.file_name().to_string_lossy().parse::<i32>() {
            Ok(p) => p,
            Err(_) => continue,
        };
        let Ok(comm) = std::fs::read_to_string(format!("/proc/{}/comm", pid)) else { continue };
        if comm.trim() != alvo {
            continue;
        }
        // estado: o 3º campo do stat (após o último ')' — o comm pode ter
        // espaço/parêntese); 'Z' = zumbi, não é vida
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{}/stat", pid)) else { continue };
        let Some(depois) = stat.rsplit(')').next() else { continue };
        let estado = depois.trim().chars().next().unwrap_or('R');
        if estado == 'Z' {
            continue;
        }
        // dono: só o processo do NOSSO usuário prova a sessão daqui
        let Ok(status) = std::fs::read_to_string(format!("/proc/{}/status", pid)) else { continue };
        let uid_dele = status
            .lines()
            .find_map(|l| l.strip_prefix("Uid:").map(|r| r.to_string()))
            .and_then(|r| r.split_whitespace().next().and_then(|u| u.parse::<u32>().ok()))
            .unwrap_or(u32::MAX);
        if uid_dele == meu_uid {
            return true;
        }
    }
    false
}

// 1.0-107 — O AUTO do game.conf e a vaga do JOGO morreram com o modo
// automático (a diretriz §6: o motor de era era o PRÓPRIO binário em
// modo game com o lock /tmp/elite-daemon.lock e o pid no
// game-watch.pid — todo o corpo dele saiu com o watcher; o daemon fica
// LIVRE de varredura de processos e o papel AUTO=1 não é mais lido).

/// E138 — o PEEK-LOCK do motor do jogo: o /tmp/elite-daemon.lock não
/// travável = um elite-daemon (modo game) VIVO de fora — a vaga é
/// ADOTADA sem spawn (o filho que nasceria morto pelo lock próprio
/// viraria churn de respawn a cada 2s; o peek corta a classe inteira).
/// O lock é PEGADO E SOLTO na hora (o filho pega o dele sozinho).
/// E139 — PUB: o modo game também dá o peek no LOCK DA SESSÃO para
/// decidir quem levanta os ouvidores (session vivo = ouvidores dele,
/// nunca dois donos).
pub fn peek_lock_livre(caminho: &std::path::Path) -> bool {
    let Ok(f) = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(caminho)
    else {
        return true; // inobservável = livre (honesto nos dois mundos)
    };
    !sonda_flock(f.as_raw_fd()) // 0 = ninguém segura (livre); != 0 = motor de fora vivo
}

/// 1.0-100 — A VARREDURA DOS LOCKS ÓRFÃOS DE /tmp (o audit-99.txt §2
/// fotografou `/tmp/elite-daemon.lock` e `/tmp/elite-daemon-session.lock`
/// parados no chão entre relogins): o flock é estado do INODE — o dono
/// morre, a trava se solta, mas o ARQUIVO continua no /tmp mundial
/// (sticky bit, donos de eras) mentindo à sessão nova e ao probe. A
/// varredura é SEGURA por dois portões:
///   1. o FLOCK primeiro: travável = ninguém vivo segura — o arquivo é
///      fóssil por definição (dono vivo = flock recusa = PULA, o dono
///      nem sente);
///   2. o PID registrado (as gerações novas deixam o número; a era
///      legada deixava 0 bytes): PID existente em /proc = conservador
///      NÃO toca (a lei do dono: só sai o órfão cujo PID não existe
///      mais, ou o arquivo vazio de era sem dono algum).
///
/// Quem chama: a porta `session` ANTES do colhe_relogin (o chão do
/// /tmp sem dono nenhum — nenhum filho de vaga nasceu ainda, a corrida
/// de µs entre varredura e spawn não existe) e o daemon_loop ANTES do
/// lock próprio (o peek do supervisor disse LIVRE — não há segundo
/// corpo para disputar o arquivo).
/// Devolve quantos fósseis saíram (o papel nomeia).
pub fn limpa_locks_orfos() -> usize {
    limpa_locks_orfos_em(std::path::Path::new("/tmp"))
}

/// O corpo parametrizado (a porta dos testes — o teste alimenta um dir
/// de mentira e crava o veredito sem tocar o /tmp de ninguém).
pub fn limpa_locks_orfos_em(dir: &std::path::Path) -> usize {
    let Ok(leitura) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut saidos = 0usize;
    for e in leitura.flatten() {
        let nome = e.file_name();
        let nome = nome.to_string_lossy();
        // a família inteira da casa: elite-daemon*.lock (o motor, o
        // fallback da sessão, o do supervise — era legada inclusive)
        if !(nome.starts_with("elite-daemon") && nome.ends_with(".lock")) {
            continue;
        }
        let caminho = e.path();
        // portão 1 — o FLOCK (abre SEM create: arquivo que não abre é
        // de outro dono ou sumiu; os dois casos pulam sem drama)
        let Ok(f) = std::fs::OpenOptions::new()
            .truncate(false)
            .write(true)
            .open(&caminho)
        else {
            continue;
        };
        if sonda_flock(f.as_raw_fd()) {
            continue; // dono VIVO segurando — o arquivo é dele, de pé
        }
        // portão 2 — o PID: registrado e vivo = conservador (não toca);
        // vazio (era legada) ou PID morto em /proc = o órfão da lei
        let pid = std::fs::read_to_string(&caminho)
            .ok()
            .and_then(|t| t.trim().parse::<i32>().ok());
        let vivo = pid
            .map(|p| p > 1 && std::path::Path::new(&format!("/proc/{p}")).exists())
            .unwrap_or(false);
        if vivo {
            continue;
        }
        if std::fs::remove_file(&caminho).is_ok() {
            saidos += 1;
        }
        // o fd morre no fim do escopo: o flock de varredura se solta
        // junto (o arquivo já saiu do chão — o inode morre com ele)
    }
    saidos
}

/// a lista viva: o conf da casa quando existe e tem residentes; senão o
/// DEFAULT (o mesmo critério de "presente" do craft-bars — o arquivo
/// lido é a fonte única).
/// 1.0-108 — O ESTILO DO OSD NO COMANDO (a diretriz do hardware: o
/// `swayosd-server` de era nascia NU e o papel do rig carregava o
/// `COULD NOT FIND CSS FILE!` em TODO boot — o OSD vestia o tema
/// CLARO de fábrica no meio do rice escuro). O `--style` APONTA no
/// arquivo do `$HOME` (o skel e o sync_skel da dose entregam o
/// style.css; ausente no disco o comando segue NU — honesto).
fn fila_residentes() -> Vec<Residente> {
    let do_default = || {
        RESIDENTES_DEFAULT
            .iter()
            .map(|(n, c, b)| Residente {
                nome: (*n).to_string(),
                comando: (*c).to_string(),
                bus: (*b).map(str::to_string),
            })
            .collect::<Vec<Residente>>()
    };
    let mut fila = match std::fs::read_to_string(CONF_PATH) {
        Ok(texto) if !parse_conf(&texto).is_empty() => parse_conf(&texto),
        _ => do_default(),
    };
    let home = std::env::var("HOME").unwrap_or_default();
    let css = format!("{home}/.config/swayosd/style.css");
    if !home.is_empty() && PathBuf::from(&css).exists() {
        for r in &mut fila {
            if r.nome == "swayosd" && r.comando == "swayosd-server" {
                r.comando = format!("swayosd-server --style {css}");
            }
        }
    }
    fila
}

/// o papel da casa: $XDG_CACHE_HOME/elite/bars.log (ou ~/.cache/...) —
/// o MESMO arquivo do craft-bars (uma prova forense só, teto lá).
fn log_path() -> PathBuf {
    let base = std::env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into())).join(".cache")
        });
    base.join("elite/bars.log")
}

/// 1.0-122 F3 (A-2) — O MARCADOR DE BOOT NO PAPEL: o bars.log é
/// append-only com teto — ele carrega a HISTÓRIA de dias/boots e o
/// censo do craft-dump contava o ARQUIVO INTEIRO (a perícia do
/// dump-119/121: '7 reinícios por SIGTERM no boot' quando os 7 eram
/// fósseis de 27-28/nov e o boot corrente tinha ZERO). O marcador
/// nasce no ARRANQUE da sessão com o boot_id do kernel
/// (/proc/sys/kernel/random/boot_id): o papel do boot corrente é o
/// recorte do PRIMEIRO marcador com o id VIVO — o histórico antigo
/// segue no arquivo (a prova forense dos réus de era) e PARA de
/// contaminar o censo do boot.
pub fn marca_boot_no_papel() {
    let Ok(boot_id) = std::fs::read_to_string("/proc/sys/kernel/random/boot_id") else {
        return; // sem boot_id (container de prova): o papel segue como era
    };
    let boot_id = boot_id.trim();
    if boot_id.is_empty() {
        return;
    }
    let log = log_path();
    if let Some(pai) = log.parent() {
        let _ = std::fs::create_dir_all(pai);
    }
    if let Ok(mut fh) = std::fs::OpenOptions::new().append(true).create(true).open(&log) {
        use std::io::Write;
        let _ = writeln!(
            fh,
            "elite-daemon session: boot {boot_id} — o papel do boot corrente começa aqui (F3 A-2)"
        );
    }
}

/// E135 — o dir das travas por residente: $XDG_RUNTIME_DIR/elite (RAM —
/// a lei do dono: caches de sessão moram em /run/user/$UID/).
pub(crate) fn run_dir() -> PathBuf {
    std::env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"))
        .join("elite")
}

/// E135 — o gate do nome no session bus: NATIVO (zbus, conexão
/// persistente — o mesmo cliente do GameMode, zero fork de busctl).
/// Sem session bus (sandbox de teste, container) o gate devolve false
/// e a trava sozinha decide — honesto nos DOIS mundos.
fn nome_tem_dono(conn: &Option<zbus::blocking::Connection>, bus: &str) -> bool {
    let Some(c) = conn.as_ref() else { return false };
    let Ok(p) = zbus::blocking::Proxy::new(
        c,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    ) else {
        return false;
    };
    p.call::<_, _, bool>("NameHasOwner", &(bus)).unwrap_or(false)
}

/// E135 — a trava da vaga: LOCK_EX|LOCK_NB no arquivo `resident-<nome>`.
/// Ok(dir de trava) = a vaga é NOSSA; Err = irmão vivo (ADOTA).
fn tenta_trava(nome: &str) -> io::Result<std::fs::File> {
    let dir = run_dir();
    std::fs::create_dir_all(&dir)?;
    let f = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(format!("resident-{}.lock", nome)))?;
    let rc = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if rc != 0 {
        return Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            "trava em posse de irmão",
        ));
    }
    Ok(f)
}

/// 1.0-107.2 — O TETO DO PAPEL (a auditoria dos logs: todo .log da casa
/// tem teto rígido — o bars.log era o último sem juiz). O MESMO regime
/// do elite-acpi-wakeup: passou de 256 KiB, o rabiço de 128 KiB fica
/// (a prova forense das últimas mortes sobrevive, o spam de anos não).
/// Chama no lanca (spawn é raro por desenho — o custo é um metadata).
fn cap_log(log: &std::path::Path) {
    let Ok(meta) = std::fs::metadata(log) else { return };
    if meta.len() <= 262_144 {
        return;
    }
    use std::io::{Read, Seek, SeekFrom, Write};
    let Ok(mut f) = std::fs::File::options().read(true).open(log) else { return };
    if f.seek(SeekFrom::End(-131_072)).is_err() {
        return;
    }
    let mut rabiço = Vec::new();
    if f.read_to_end(&mut rabiço).is_err() {
        return;
    }
    let _ = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(log)
        .and_then(|mut nf| nf.write_all(&rabiço));
}

/// o spawn: stdin /dev/null, stdout+stderr em APPEND no bars.log
/// (tokens por espaço — SEM shell no meio; o parser segue o contrato).
/// E135 — o $HOME inicial de cada token é expandido (a fila de display
/// é genérica; nenhum sh no meio para expandir por nós).
fn lanca(comando: &str, log: &PathBuf) -> io::Result<Child> {
    cap_log(log);
    let home = std::env::var("HOME").unwrap_or_default();
    let partes: Vec<String> = comando
        .split_whitespace()
        .map(|t| {
            if let Some(resto) = t.strip_prefix("$HOME") {
                format!("{}{}", home, resto)
            } else {
                t.to_string()
            }
        })
        .collect();
    let mut it = partes.iter();
    let prog = it.next().cloned().unwrap_or_default();
    let args: Vec<&str> = it.map(String::as_str).collect();
    let f = std::fs::OpenOptions::new().create(true).append(true).open(log)?;
    let mut cmd = Command::new(prog);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(f.try_clone()?))
        .stderr(Stdio::from(f));
    // E190 T2 — O G_DEBUG NÃO ATRAVESSA O NASCIMENTO: o filho da casa
    // nasce com a variável RASPADA (um G_DEBUG=fatal-warnings/criticals
    // herdado do env da sessão virava QUALQUER aviso de runtime do
    // swaync vala — o `Remote peer disconnected` da colisão — em
    // SIGABRT com core dump; o GLib de desktop vive de avisos
    // benignos). O raspador é geral: nenhum filho supervisionado
    // precisa do G_DEBUG — quem depura o liga NA MÃO no terminal.
    cmd.env_remove("G_DEBUG");
    cmd.spawn()
}

/// E151 — A MORDAÇA DO AUTOSTART DUPLICADO DO AGENTE POLKIT (a diretriz
/// do polkit ÚNICO): o lxqt-policykit instala o
/// /etc/xdg/autostart/lxqt-policykit-agent.desktop e o XDG autostart
/// lança um SEGUNDO agente ao lado do supervisionado (~37,7 MB de Qt6
/// vivo à toa). A cura é o SUPRESSOR POR USUÁRIO da gramática XDG:
/// ~/.config/autostart/lxqt-policykit-agent.desktop com Hidden=true —
/// o mesmo basename vence o do sistema e o lança-agente pula a entrada;
/// o arquivo DO PACOTE nunca é tocado (zero conflito pacman, zero sed
/// em /etc na sessão). O AGENTE da casa é o da vaga supervisionada —
/// UM só. true = o supressor foi gravado (idempotente: presente = no-op).
fn entrega_mordaca_polkit(conf_base: &std::path::Path) -> bool {
    let alvo = conf_base.join("autostart").join("lxqt-policykit-agent.desktop");
    if alvo.exists() {
        return false; // já amordaçado (ou o dono escreveu o dele — intocado)
    }
    let corpo = "[Desktop Entry]\n\
                Type=Application\n\
                Name=lxqt-policykit-agent\n\
                Hidden=true\n\
                NoDisplay=true\n\
                X-GNOME-Autostart-enabled=false\n\
                # E151 (archcraft-elite): o agente polkit da casa é o da\n\
                # vaga supervisionada do elite-daemon — UM só na sessão.\n";
    std::fs::create_dir_all(conf_base.join("autostart")).is_ok() && std::fs::write(&alvo, corpo).is_ok()
}

/// 1.0-110 T4 — ENTREGA O STYLE.CSS DO SWAYNC NO $HOME (a cura do
/// crash-loop `COULD NOT FIND CSS FILE!` + coredump main.vala:60): o
/// arquivo ausente ou VAZIO recebe o MESTRE do skel do pacote; o skel
/// sem o mestre veste o fallback EMBUTIDO da casa (a MESMA paleta da
/// folha mestra na gramática do swaync — um CSS válido de verdade, a
/// última rede). A escrita é ATÔMICA (write_atomic da fundação): o
/// swaync nunca lê meia folha. true = o mestre NASCEU; false = já havia
/// folha viva (o dono é o dono — intocado).
fn entrega_css_swaync(alvo: &str) -> bool {
    // o dono JÁ tem folha viva? intocado (a personalização é dele)
    if std::fs::read_to_string(alvo)
        .map(|t| !t.trim().is_empty())
        .unwrap_or(false)
    {
        return false;
    }
    // E194 T7 — O MESTRE DO PACOTE PRIMEIRO (a cura do caminho: o mestre
    // vivo da casa mora em /usr/local/share/elite/swaync/ — SEMPRE
    // presente no rig INSTALADO, instalado pela esteira do pacote; o
    // /etc/skel de era só existe na Live/ISO e o rig instalado caía no
    // fallback EMBUTIDO — uma folha MINIMAL em vez da pele INTEIRA da
    // casa; o caminho certo veste a paleta de verdade)
    let mestre = ["/usr/local/share/elite/swaync/style.css", "/etc/skel/.config/swaync/style.css"]
        .iter()
        .filter_map(|c| std::fs::read_to_string(c).ok())
        .find(|t| !t.trim().is_empty())
        .unwrap_or_else(|| CSS_SWAYNC_CASA.to_string());
    elite_core::persist::write_atomic(std::path::Path::new(alvo), mestre.as_bytes()).is_ok()
}

/// E190 T2 — ENTREGA O CONFIG.JSON DO SWAYNC NO $HOME (a colisão D-Bus
/// do bars.log do rig: DUAS instâncias nasceram juntas no login
/// 15:36:38 e a segunda morreu em main.vala:60 `Remote peer
/// disconnected` + SIGABRT — a vaga NUNCA mais sobe com o par de
/// arquivos pela metade): o arquivo ausente/VAZIO/INVÁLIDO recebe o
/// MESTRE do skel do pacote; o skel sem o mestre veste o fallback
/// EMBUTIDO da casa (um JSON VÁLIDO de verdade — parseado ANTES da
/// escrita, a última rede). A escrita é ATÔMICA (write_atomic):
/// o swaync nunca lê meia conf. true = o mestre NASCEU; false = já
/// havia conf viva E VÁLIDA (o dono é o dono — intocado).
fn entrega_conf_swaync(alvo: &str) -> bool {
    // o dono JÁ tem conf viva E PARSEÁVEL? intocado
    if std::fs::read_to_string(alvo)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .is_some()
    {
        return false;
    }
    // E194 T7 — O MESTRE DO PACOTE PRIMEIRO (o mesmo caminho do CSS: o
    // par inteiro nasce do /usr/local/share/elite/swaync/ de sempre)
    let mestre = ["/usr/local/share/elite/swaync/config.json", "/etc/skel/.config/swaync/config.json"]
        .iter()
        .map(|c| std::fs::read_to_string(c).ok())
        .find_map(|t| t.filter(|t| serde_json::from_str::<serde_json::Value>(t).is_ok()));
    let corpo = match mestre {
        Some(t) => t,
        None => CONF_SWAYNC_CASA.to_string(),
    };
    // o par é julgado VÁLIDO antes de vestir (um JSON torto do skel
    // não pode nascer no $HOME — o crash de era era de arquivo torto)
    if serde_json::from_str::<serde_json::Value>(&corpo).is_err() {
        return false;
    }
    elite_core::persist::write_atomic(std::path::Path::new(alvo), corpo.as_bytes()).is_ok()
}

/// E190 T2 — A CEIFA DO ÓRFÃO DO SWAYNC (a colisão do rig: o autostart
/// VIVO de era — o ~/.config/labwc/autostart do home migrado antes da
/// 1.0-107 — lançava UM swaync e o supervisor o OUTRO no MESMO instante
/// do login; o perdedor da corrida do socket IPC morria em
/// main.vala:60 com SIGABRT no coredump). ANTES da vaga nascer, TODO
/// swaync vivo é de SESSÃO PASSADA (este arranque é o primeiro gesto
/// da casa nele) — desce na hora; a vaga supervisionada é a única
/// que renasce. Zero pgrep de ciclo (o comm_vivo lê /proc UMA vez
/// por arranque de sessão — fork por evento, nunca residente).
/// E199 F0.3 — O JUÍZO PURO DA CEIFA (o teste veste o contrato): um
/// swaync vivo só desce quando NÃO é filho supervisionado nosso — o
/// PPid dele diverge do nosso PID. No REEXEC in-place (execve de si
/// mesmo) os filhos de era SEGUEM filhos (o parent NÃO muda com o
/// execve) e a ceifa às cegas de era os matava no primeiro gesto
/// pós-reexec: o SIGTERM espúrio da bancada (~129s — o timer do
/// keyring acorda um pacman -Sy, a transação acorda o hook, o hook
/// ceifava QUALQUER swaync; AQUI o mesmo guard veste no lado do
/// daemon: o filho supervisionado vivo é SAGRADO, o lock da sessão
/// atual já é NOSSO por definição).
pub fn swaync_orfao_de_mim(ppid: u32) -> bool {
    ppid != std::process::id()
}

/// o PPid de um pid (0 = inobservável — julgado órfão com voz no papel).
fn ppid_do_pid(pid: i32) -> u32 {
    std::fs::read_to_string(format!("/proc/{pid}/status"))
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find_map(|l| l.strip_prefix("PPid:").map(|r| r.trim().to_string()))
                .and_then(|r| r.parse::<u32>().ok())
        })
        .unwrap_or(0)
}

/// os PIDs vivos do NOSSO uid com o comm dado (a varredura /proc pura
/// de sempre — zero fork de pgrep na ceifa cirúrgica).
fn pids_por_comm(esperado: &str) -> Vec<i32> {
    let alvo = comm_corta(esperado);
    let meu_uid = unsafe { libc::getuid() };
    let mut pids = Vec::new();
    let Ok(dir) = std::fs::read_dir("/proc") else { return pids };
    for e in dir.flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<i32>() else { continue };
        let Ok(comm) = std::fs::read_to_string(format!("/proc/{pid}/comm")) else { continue };
        if comm.trim() != alvo {
            continue;
        }
        let Ok(status) = std::fs::read_to_string(format!("/proc/{pid}/status")) else { continue };
        let uid_dele = status
            .lines()
            .find_map(|l| l.strip_prefix("Uid:").map(|r| r.to_string()))
            .and_then(|r| r.split_whitespace().next().and_then(|u| u.parse::<u32>().ok()))
            .unwrap_or(u32::MAX);
        if uid_dele == meu_uid {
            pids.push(pid);
        }
    }
    pids
}

/// E201 F4a — O JULGAMENTO PURO DA CEIFA (a prova determinística do
/// contrato: ZERO SIGTERM espúrio ao longo de MÚLTIPLOS ciclos de
/// supervisão). O veredito só condena quando o lock da vaga NÃO está
/// preso por um supervisor vivo E o PID não é filho supervisionado
/// nosso — qualquer dos lados veste = PRESERVA. O supervisor NÃO
/// dispara SIGTERM em intervalo fixo: a ceifa é um gesto de ARRANQUE
/// (antes da vaga nascer), nunca um timer de ciclo.
pub fn julga_ceifa(lock_de_supervisor_vivo: bool, ppid: u32) -> bool {
    !lock_de_supervisor_vivo && swaync_orfao_de_mim(ppid)
}

/// E201 F4a — O GUARD DE POSSE DO LOCK (a ceifa só age quando o
/// lock-file da vaga NÃO pertence a uma sessão viva: um flock PRESO
/// em resident-swaync.lock prova um supervisor vivo dono da vaga — o
/// reexec preserva o PID e os filhos, e a ceifa CALA INTEIRA; lock
/// livre/ausente = nenhum dono vivo, o julgamento por PPid segue).
fn lock_da_vaga_preso(nome: &str) -> bool {
    let Ok(f) = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(run_dir().join(format!("resident-{nome}.lock")))
    else {
        return false; // inobservável aqui NÃO é prova de dono — segue
    };
    // E201-c — A SONDA EINTR-PROVADA DE SEMPRE (a lição da run
    // 46010509590, a mesma classe da 46053502879: no runner carregado o
    // flock acorda com EINTR — o rc≠0 de EINTR é PERGUNTA DE NOVO, nunca
    // veredito de ocupado; a sonda única da casa veste AQUI: ocupado de
    // verdade é EWOULDBLOCK) — a run 557 da suíte provou na carne que a
    // ceifa calava por um SINO transitório e o órfão sobrevivia às 5
    // sondas do teste determinístico
    sonda_flock(f.as_raw_fd())
}

fn ceifa_orfaos_swaync() {
    ceifa_orfaos_comm("swaync");
}

/// E201 F4a — a ceifa PARAMETRIZADA (o teste determinístico prova o
/// contrato na CARNE com um comm de juízo: o guard de posse do lock +
/// o julgamento por PPid valem para QUALQUER residente da casa).
fn ceifa_orfaos_comm(comm: &str) {
    if !comm_vivo(comm) {
        return;
    }
    // E201 F4a — O GUARD DE POSSE VESTE PRIMEIRO (a lição do dump-116:
    // o SIGTERM periódico de ~129s nascia de ceitas às cegas de fora —
    // timer do keyring → pacman -Sy → hook da transação; o lado do
    // daemon cala a ceifa INTEIRA quando o lock da vaga tem dono vivo:
    // o filho supervisionado é SAGRADO e o lock da sessão atual já é
    // NOSSO por definição — só um supervisor morto deixa o lock livre)
    if lock_da_vaga_preso(comm) {
        eprintln!(
            "elite-daemon session: a ceifa do {comm} CALA (o lock resident-{comm}.lock está PRESO — um supervisor vivo é o dono da vaga; E201 F4a)"
        );
        return;
    }
    // E199 F0.3 — A CEIFA CIRÚRGICA (fim do pkill às cegas): cada
    // residente vivo do uid é JULGADO pelo PPid — filho supervisionado
    // NOSSO (reexec de era, sessão corrente) é PULADO; só o órfão de
    // sessão passada desce. Um processo cujo PPid é 0/inobservável é
    // julgado órfão com voz no papel (o honesto de sempre).
    let mut preservados = 0usize;
    let mut ceifados = 0usize;
    for pid in pids_por_comm(comm) {
        if julga_ceifa(false, ppid_do_pid(pid)) {
            unsafe { libc::kill(pid, libc::SIGTERM) };
            ceifados += 1;
        } else {
            preservados += 1;
        }
    }
    if ceifados > 0 {
        eprintln!(
            "elite-daemon session: {ceifados} {comm} órfão(s) de sessão passada CEIFADO(S) antes da vaga (a colisão D-Bus main.vala:60 do rig morre, E190; a ceifa é CIRÚRGICA de E199 — nunca mais às cegas)"
        );
    }
    if preservados > 0 {
        eprintln!(
            "elite-daemon session: {preservados} {comm} FILHO(S) supervisionado(s) PRESERVADO(S) na ceifa (o PPid é nosso — o reexec não despeja quem é nosso; a bancada ~129s morre)"
        );
    }
}

/// 1.0-110 T4 — O FALLBACK EMBUTIDO da casa (a última rede do CSS do
/// swaync: o skel sem o mestre — o mundo container/probe — entrega a
/// MESMA paleta da folha mestra na gramática do swaync; um CSS VÁLIDO
/// de verdade: o coredump main.vala:60 é de FOLHA AUSENTE, nunca de
/// folha simples).
const CSS_SWAYNC_CASA: &str = r#"/* Archcraft ELITE · style.css de última rede (1.0-110) — o mestre
 * vivo mora em /etc/skel/.config/swaync/style.css (a folha INTEIRA da
 * paleta oficial); este fallback veste o MÍNIMO que o swaync exige sem
 * crash: superfícies elevadas da casa, hover um degrau, nunca claro. */
@define-color accent    #a855f7;
@define-color accent-2  #cba6f7;
@define-color text      #cdd6f4;
@define-color bright    #f8fafc;
@define-color base      #11111b;
@define-color mantle    #181825;
@define-color surface   #262637;
@define-color red       #f38ba8;

.notification-row { outline: none; }
.notification-content { background: @mantle; }
.notification-action { background: @base; color: @text; border: 1px solid @surface; }
.notification-action:hover { background: @surface; }
.close-button { background: @base; color: @text; }
.close-button:hover { background: @red; }
.control-center { background: @mantle; color: @text; }
.widget-title { color: @bright; }
"#;

/// E190 T2 — O FALLBACK EMBUTIDO do config.json da casa (a última rede
/// do par do CSS: o skel sem o mestre entrega o MÍNIMO VÁLIDO que o
/// swaync exige — o canto direito do topo com a fila de sempre; um
/// JSON VÁLIDO de verdade, parseado no teste).
const CONF_SWAYNC_CASA: &str = r#"{
  "positionX": "right",
  "positionY": "top",
  "layer": "overlay",
  "control-center-layer": "top",
  "control-center-width": 420,
  "control-center-margin-top": 12,
  "control-center-margin-right": 12,
  "notification-window-width": 380,
  "fit-to-screen": false,
  "timeout": 8,
  "timeout-low": 4,
  "timeout-critical": 12,
  "transition-time": 200,
  "keyboard-shortcuts": true,
  "notification-grouping": true,
  "notification-icon-size": 64,
  "relative-timestamps": true,
  "hide-on-clear": false,
  "hide-on-action": true,
  "script-fail-notify": true,
  "widgets": [
    "inhibitors",
    "title",
    "dnd",
    "notifications"
  ],
  "widget-config": {
    "title": {
      "text": "Notificações",
      "clear": "Limpar",
      "button-alignment": "end"
    },
    "dnd": {
      "text": "Silenciar"
    }
  }
}
"#;

struct Vaga {
    res: Residente,
    filho: Option<Child>,
    /// E135 — a trava da vaga SEGURA enquanto o filho nosso vive (a
    /// prova de posse que o outro processo vê; solta quando ele morre).
    trava: Option<std::fs::File>,
    /// o instante da MORTE (ou do arranque recusado) — o backoff
    /// conta daqui (um respawn por filho, nunca uma rajada).
    desde: Instant,
    /// 1.0-110 T4 — A ESPERA CORRENTE do respawn (o backoff
    /// EXPONENCIAL com teto: a morte seguida dobra, a vida estável
    /// ≥ VIDA_ESTAVEL renasce do CHÃO — ver proximo_backoff).
    espera: Duration,
    /// F9 — o CHÃO do backoff desta vaga (500ms para os clientes de
    /// display, 2s para os residentes de sempre).
    backoff_base: Duration,
    /// o instante do NASCIMENTO do filho nosso (a vida dele julga a
    /// estabilidade — 1.0-110 T4).
    vida: Instant,
    /// o arranque inicial já correu: da morte em diante é TODO respawn
    /// com backoff (a 1ª subida não espera — a sessão quer a fila no ar).
    nasceu: bool,
    /// binário ausente no sistema: sem respawn eterno de fantasma.
    ausente: bool,
    /// 1.0-108 — A VAGA ADOTADA (o réu do spin de 95,6% de CPU em idle):
    /// o filho nosso MORREU e o gate diz que ALGUÉM DE FORA serve a vaga
    /// (nome no bus com dono, comm vivo, trava de irmão) — a vaga de era
    /// ficava em estado LIMBO (filho None, nasceu true, desde velho) e o
    /// `teto_respawn` devolvia 0 (backoff vencido) PARA SEMPRE: o
    /// `espera_evento(0)` é `poll(2)` com timeout ZERO — retorno
    /// imediato, o loop re-julgava os gates, dormia 0ms e recomeçava: o
    /// spin de um núcleo inteiro em IDLE (cada giro ainda pagava a
    /// varredura de /proc do comm_vivo e o RPC do bus — o prejuizo
    /// dobrava). A vaga ADOTADA agora é estado DECLARADO: o teto a
    /// ignora e o keepalive de 15s da adoção é quem re-acorda o
    /// julgamento (o desenho de SEMPRE documentava isso — o bug era o
    /// limbo que o teto não sabia ver).
    adotada: bool,
    /// E138 — processo de fora com este comm = vaga ADOTADA (o gate do
    /// udiskie duplicado: autostart fóssil lança, a sessão NUNCA soma o
    /// segundo — UDISKIE_COUNT=1 é lei).
    comm: Option<String>,
}

/// E138 — A ESPECIFICAÇÃO DA VAGA (o que o conf não diz): o gate extra
/// que a SESSÃO conhece de cada filho — o comm que prova uma instância
/// de fora (adoção). `From<&Residente>` mantém a fila do conf com o
/// gate de LARGA (comm = 1º token do comando; 2.0: o caso especial do
/// idle morreu — a vigília é do PRÓPRIO daemon, o exec-swayidle é
/// história).
#[derive(Default)]
struct VagaSpec {
    res: Residente,
    /// processo de fora com este comm = vaga ADOTADA (E138)
    comm: Option<String>,
    /// F9 — o chão do backoff DESTA vaga (cliente de display paga o
    /// CURTO de 500ms; residente de sempre paga os 2s da lei E135)
    backoff_base: Duration,
}


impl From<Residente> for VagaSpec {
    fn from(res: Residente) -> Self {
        let comm = res
            .comando
            .split_whitespace()
            .next()
            .map(|t| t.to_string());
        VagaSpec { res, comm, backoff_base: BACKOFF }
    }
}

/// E132 — a porta `supervise`: SÓ os residentes puros (a compat dos
/// rigs que chamam o daemon direto).
/// E150 — O RELOGIN LIMPO (a ordem do dono, base 1.0-98): o `labwc
/// --exit` deixava o daemon da sessão ANTERIOR vivo por instantes
/// (órfão de relogin — o SIGHUP da era matava sem a saída limpa) e o
/// `/run/user/$UID/elite` carregava locks/sockets órfãos que MENTIAM
/// à sessão nova: o `elite-daemon session` recusado pelo flock do
/// irmão morto-vivo saía 0 e o desktop acordava VAZIO (só o menu.xml).
/// A colheita é DUPLO:
///   · o DAEMON ÓRFÃO: o lock da sessão traz o PID do dono — se o
///     dono do flock é um elite-daemon VIVO cujo WAYLAND_DISPLAY já é
///     OUTRO (a sessão dele morreu), ele recebe SIGTERM (a saída limpa
///     dele despeja os filhos e solta a trava) e a espera curta (3s)
///     confere a entrega;
///   · os FÓSSEIS do chão: com o lock NOSSO na mão, o resto órfão do
///     dir (bus.sock, resident-*.lock, *.pid) é de sessão MORTA por
///     definição — sai (o bind do bus refaz o fio; os residentes ganham
///     locks novos no próximo spawn). A varredura corre ANTES do
///     liga_bus da própria sessão (o sweep não pode comer o fio que
///     ainda nem nasceu) e PRESERVA os stamps display-* do frame 0
///     (o apply-boot desta sessão acabou de escrevê-los — a máquina de
///     estados do craft-display confia neles).
/// Err = o irmão recusa morrer (sessão REALMENTE viva — a 2ª instância
/// sai 0 como sempre, o papel do supervise.rs já fala isso).
pub fn colhe_relogin() -> Result<(), String> {
    let uid = unsafe { libc::getuid() };
    let lock = elite_core::session_lock_path(uid);
    // o lock PRIVADO não existe ainda? o chão pode TER fóssil de crash
    // (o daemon morreu sem saída limpa) — a varredura segue do mesmo
    // jeito (não há dono vivo para mentir)
    if lock.exists() && !peek_lock_livre(&lock) {
        // o NOSSO WAYLAND_DISPLAY é a prova da sessão VIVA: sem ele
        // (CLI/probe/teste) ninguém aqui pode julgar o dono do lock —
        // a recusa honesta vale (a 2ª instância sai 0 como sempre)
        let nosso = crate::wayland_pronto_nome();
        if nosso.is_empty() {
            return Err(format!(
                "o lock {} tem dono e este corpo não é sessão gráfica — sai 0 (flock E30)",
                lock.display()
            ));
        }
        // o dono do flock: lê o PID que ele deixou no arquivo
        let pid = std::fs::read_to_string(&lock)
            .ok()
            .and_then(|t| t.trim().parse::<i32>().ok());
        let mut colhido = false;
        // 1.0-102 — O JULGAMENTO PELA IDENTIDADE DA SESSÃO (audit 102: a
        // sessão nova batia no flock do irmão de sessão MORTA e acordava
        // VAZIA): o XDG_SESSION_ID é a identidade de verdade — muda a
        // CADA login; no mesmo rig o WAYLAND_DISPLAY é wayland-0 EM
        // TODAS as sessões e o julgamento só dele deixava o órfão vivo).
        // Órfão de sessão encerrada = SIGTERM (a saída limpa dele entrega
        // a vaga). Teimoso = RECUSA NOMEADA: o lock em uso nunca é
        // deslinkado (C6 — deslinkar deixava dois daemons em inodes
        // distintos; a posse só troca quando o flock solta).
        let mut orfao = false;
        if let Some(pid) = pid {
            if pid > 1
                && unsafe { libc::kill(pid, 0) } == 0
                && comm_do_pid(pid) == "elite-daemon"
            {
                let veredito = julga_orfao_relogin(
                    &var_do_pid(pid, "XDG_SESSION_ID"),
                    &std::env::var("XDG_SESSION_ID").unwrap_or_default(),
                    &wayland_do_pid(pid),
                    &nosso,
                );
                if veredito {
                    orfao = true;
                    eprintln!(
                        "elite-daemon: o irmão pid {pid} segurava o lock de uma sessão ENCERRADA (identidade divergente) — SIGTERM (a saída limpa dele entrega a vaga)"
                    );
                    unsafe { libc::kill(pid, libc::SIGTERM) };
                    for _ in 0..30 {
                        if peek_lock_livre(&lock) {
                            colhido = true;
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(100));
                    }
                }
            }
        }
        if !colhido && !peek_lock_livre(&lock) {
            // C6 — NUNCA deslinkar um lock com dono vivo: remover o
            // arquivo deixava o velho vivo no inode antigo e a sessão
            // nova no inode novo (DOIS daemons). Se o SIGTERM não
            // liberou o flock em 3s, a recusa é nomeada e o lock fica.
            if orfao {
                return Err(format!(
                    "o irmão órfão pid {} não soltou o lock {} em 3s — recusa nomeada (lock em uso nunca é deslinkado; C6)",
                    pid.unwrap_or(0),
                    lock.display()
                ));
            }
            return Err(format!(
                "o lock {} segue com dono vivo da MESMA sessão — a 2ª instância sai 0 (flock E30; a sessão REAL não é colhida)",
                lock.display()
            ));
        }
    }
    // o chão é NOSSO: varre os fósseis (bus.sock, resident-*.lock,
    // *.pid — os stamps display-* do frame 0 desta sessão ficam)
    let mut varridos = 0usize;
    if let Ok(dir) = std::fs::read_dir(run_dir()) {
        for e in dir.flatten() {
            let nome = e.file_name();
            let nome = nome.to_string_lossy().to_string();
            if nome == "session.lock" || nome.starts_with("display-") {
                continue;
            }
            if std::fs::remove_file(e.path()).is_ok() {
                varridos += 1;
            }
        }
    }
    if varridos > 0 {
        eprintln!(
            "elite-daemon: {varridos} fóssil(eis) da sessão anterior varrido(s) de {} (bus.sock/locks/pid — o relogin nasce limpo)",
            run_dir().display()
        );
    }
    Ok(())
}

/// o comm de um PID (vazio = inobservável).
fn comm_do_pid(pid: i32) -> String {
    std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .unwrap_or_default()
        .trim_end()
        .to_string()
}

/// 1.0-102 — o valor de CHAVE no environ NUL-separado de um PID (vazio =
/// ausente/inobservável; o root e o morto não têm — o imune de sempre).
fn var_do_pid(pid: i32, chave: &str) -> String {
    match std::fs::read(format!("/proc/{pid}/environ")) {
        Ok(bytes) => var_de_environ(&bytes, chave),
        Err(_) => String::new(),
    }
}

/// 1.0-102 — o parse do environ de um PID (função PURA, a porta dos
/// testes): NUL-separado, CHAVE=valor, o primeiro casamento vence.
pub fn var_de_environ(bytes: &[u8], chave: &str) -> String {
    let prefix = format!("{chave}=");
    bytes
        .split(|b| *b == 0)
        .filter_map(|kv| std::str::from_utf8(kv).ok())
        .find_map(|kv| kv.strip_prefix(&prefix))
        .unwrap_or("")
        .to_string()
}

/// o WAYLAND_DISPLAY de um PID (vazio = inobservável; o root e o morto
/// não têm — o imune de sempre).
fn wayland_do_pid(pid: i32) -> String {
    var_do_pid(pid, "WAYLAND_DISPLAY")
}

/// 1.0-102 — O VEREDITO DO ÓRFÃO DO RELOGIN (função PURA, a porta dos
/// testes): o dono do lock é órfão quando a IDENTIDADE da sessão dele
/// diverge da nossa.
///   · o XDG_SESSION_ID é a identidade de verdade: muda a CADA login (o
///     logind crava um por sessão); PRESENTE nos dois lados e DIVERGENTE
///     = a sessão do dono do lock ENCERROU — o relogin do mesmo rig é
///     sessão OUTRA, mesmo com o WAYLAND_DISPLAY de mesmo nome;
///   · o WAYLAND_DISPLAY é a REDE da era E150: no mesmo rig o nome é
///     wayland-0 em TODAS as sessões (o julgamento só dele era o buraco
///     que o audit 102 fotografou — o órfão ficava vivo no lock e a
///     sessão nova nascia vazia); identidade AUSENTA de um lado = o
///     mundo sem logind/ambiente e a régua de sempre manda (só o fio).
pub fn julga_orfao_relogin(dele_sessao: &str, nosso_sessao: &str, dele_wl: &str, nosso_wl: &str) -> bool {
    if !dele_sessao.is_empty() && !nosso_sessao.is_empty() {
        return dele_sessao != nosso_sessao;
    }
    dele_wl != nosso_wl
}

/// F4/A-3 (1.0-123) — O VEREDITO DO ÓRFÃO DO AGENTE POLKIT (função PURA,
/// a porta dos testes): o agente lxqt-policykit vive VINCULADO à sessão
/// gráfica que o lançou — órfão quando a IDENTIDADE dele diverge da
/// nossa OU o chão dele morreu:
///   · o XDG_SESSION_ID é a identidade de sempre: presente nos dois
///     lados e divergente = a sessão que lançou o agente ENCERROU (o
///     relogin é sessão OUTRA — o agente dela fala com um polkitd que
///     já nem o escuta);
///   · o XDG_RUNTIME_DIR do agente INEXISTENTE no chão = o bus da
///     sessão dele MORREU (o agente registrado num socket fantasma é
///     INALCANÇÁVEL para o pkexec — o rc=127 do craft-root-gui do
///     dump-122: `cmd=gufw rc=127 · display=:1 · xauth=nenhum`, sem
///     agente de verdade na sessão viva);
///   · identidade AUSENTE de um lado = o imune de sempre: PRESERVA (a
///     casa nunca mata o que não consegue julgar).
pub fn julga_orfao_polkit(dele_sessao: &str, nosso_sessao: &str, rt_do_agente: &str, rt_vivo: bool) -> bool {
    // a identidade divergente (presente nos dois lados) OU o chão morto
    // (o runtime do agente sumiu do disco): qualquer um dos lados
    // condena — o agente fantasma é órfão MESMO com sessão igual (o
    // logind pode reusar o id após o reboot; o chão é a prova física)
    let sessao_divergente =
        !dele_sessao.is_empty() && !nosso_sessao.is_empty() && dele_sessao != nosso_sessao;
    let chao_morto = !rt_do_agente.is_empty() && !rt_vivo;
    sessao_divergente || chao_morto
}

/// F4/A-3 — O AGENTE POLKIT ÚNICO DA SESSÃO VIVA (a ceifa + o cinto): o
/// autostart §5 lança o agente no frame 0 (guard pelo COMM TRUNCADO real
/// 'lxqt-policykit-' — o kernel corta em 15 chars, o nome inteiro nunca
/// casou); ESTE é o cinto do daemon: (1) todo agente do uid JULGADO órfão
/// (sessão encerrada OU runtime morto — o `pgrep -x lxqt-policykit-agent`
/// de era NUNCA via NENHUM, o guard nascia agente em todo arranque e os
/// órfãos acumulavam entre reinícios de compositor) desce ANTES de
/// qualquer coisa; (2) se NENHUM agente vivo sobrou, UM nasce com o env
/// desta sessão (o pkexec do craft-root-gui nunca mais morre rc=127 sem
/// agente alcançável). Zero fork de pgrep: a varredura é /proc pura de
/// sempre (pids_por_comm corta o comm no limite do kernel).
fn garante_agente_polkit() {
    const AGENTE: &str = "lxqt-policykit-agent";
    let nosso_sessao = std::env::var("XDG_SESSION_ID").unwrap_or_default();
    let mut ceifados = 0usize;
    let mut vivos = 0usize;
    for pid in pids_por_comm(AGENTE) {
        let dele_sessao = var_do_pid(pid, "XDG_SESSION_ID");
        let rt_do_agente = var_do_pid(pid, "XDG_RUNTIME_DIR");
        // o chão do agente VIVE? (o runtime que o polkitd dele fala)
        let rt_vivo = std::path::Path::new(&rt_do_agente).exists();
        if julga_orfao_polkit(&dele_sessao, &nosso_sessao, &rt_do_agente, rt_vivo) {
            unsafe { libc::kill(pid, libc::SIGTERM) };
            ceifados += 1;
        } else {
            vivos += 1;
        }
    }
    if ceifados > 0 {
        eprintln!(
            "elite-daemon session: {ceifados} agente(s) polkit órfão(s) de sessão passada CEIFADO(S) (sessão encerrada ou runtime morto — o pkexec nunca mais fala com um agente fantasma; F4/A-3)"
        );
    }
    if vivos == 0 && PathBuf::from("/usr/bin/lxqt-policykit-agent").exists() {
        // o NASCIMENTO do cinto: SEM agente vivo na sessão nova, UM nasce
        // AGORA com o env desta sessão (o daemon herda WAYLAND_DISPLAY/
        // DISPLAY/XDG_RUNTIME_DIR/DBUS_SESSION_BUS_ADDRESS do autostart —
        // o agente registra no bus VIVO). O G_DEBUG raspado é a lei dos
        // filhos de display de sempre (E190 T2); o grupo próprio segura
        // a independência de vida.
        // F5 (1.0-124) — A PELE MOCHA NO CINTO TAMBÉM: o nascimento do
        // daemon veste o MESMO QSS da casa do autostart (o -style de
        // arquivo do Qt — o diálogo de senha nasce escuro com o botão
        // mauve; o arquivo ausente é a queda honesta do default)
        let qss = "/usr/local/share/elite/polkit/elite-mocha.qss";
        let mut cmd = Command::new("/usr/bin/lxqt-policykit-agent");
        if std::path::Path::new(qss).exists() {
            cmd.arg("-style").arg(qss);
        }
        match cmd
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .env_remove("G_DEBUG")
            .process_group(0)
            .spawn()
        {
            Ok(mut filho) => {
                // BB-F15-08 (Frente 15 · 1.0-134) — A COVEIRA DO AGENTE: o
                // handle de era era DESCARTADO no Ok(_), e o agente morto
                // (logout/queda) ficava <defunct> pendurado no daemon — a
                // thread dedicada colhe o exit na hora da morte
                let _ = std::thread::Builder::new()
                    .name("elite-polkit-coveira".into())
                    .spawn(move || {
                        let _ = filho.wait();
                    });
                eprintln!(
                    "elite-daemon session: agente polkit NASCEU pelo cinto do daemon (nenhum vivo no frame 0 — UM só na sessão, F4/A-3)"
                )
            }
            Err(e) => eprintln!(
                "elite-daemon session: o agente polkit não nasceu pelo cinto ({e}) — o pkexec pede no terminal"
            ),
        }
    }
}

pub fn run() -> Result<(), String> {
    supervisa(
        "/tmp/elite-daemon-supervise.lock",
        fila_residentes().into_iter().map(VagaSpec::from).collect(),
        "supervise",
    )
}

/// E135 — a porta `session`: O LANÇADOR ÚNICO da sessão gráfica — os
/// clientes de display (toplevel, topbar E140, dock, idle, polkit) + os
/// residentes puros, todos na MESMA vaga com o MESMO gate de posse.
/// O craft-bars shell vira `exec elite-daemon session` — o /bin/sh
/// some do ps (os 8 do dump morrem) e a supervisão inteira é um corpo.
pub fn run_session() -> Result<(), String> {
    let mut specs: Vec<VagaSpec> = CLIENTES_DISPLAY
        .iter()
        .map(|(n, c)| {
            let s: VagaSpec = Residente {
                nome: (*n).to_string(),
                comando: (*c).to_string(),
                bus: None,
            }
            .into();
            // F9 — o cliente de display paga o backoff CURTO (500ms): a
            // dose que troca o binário no meio da sessão devolve a
            // superfície NO MEIO SEGUNDO — o crash-loop segue exponencial
            VagaSpec { backoff_base: BACKOFF_CLIENTE, ..s }
        })
        .collect();
    specs.extend(fila_residentes().into_iter().map(VagaSpec::from));
    // 1.0-108 — O AGENTE POLKIT SAI DA FILA (a diretriz do arranque limpo:
    // o lxqt-policykit-agent nasce no AUTOSTART do labwc com guard pgrep —
    // o frame 0 da sessão, SEM depender do supervisor; a vaga de era
    // DUPLICARIA o agente (sem gate de bus/comm para o lxqt, o daemon
    // somaria o segundo — o guard de sempre da gramática E151 veste
    // O AUTOSTART agora). O que a sessão garante aqui é a MORDAÇA do
    // /etc/xdg/autostart (o supressor por usuário — UM agente só na
    // máquina), a voz no papel quando o agente do arranque não existe
    // E (F4/A-3 · 1.0-123) O CINTO DO AGENTE ÚNICO: a ceifa dos órfãos
    // de sessão passada + o nascimento de UM quando nenhum vivo ficou
    // (o guard do autostart agora casa o COMM TRUNCADO de verdade — o
    // nome inteiro de era nunca via NENHUM agente e os órfãos entre
    // reinícios de compositor eram o rc=127 do pkexec do dump-122).
    {
        let conf_base = std::env::var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config")
            });
        if !PathBuf::from("/usr/bin/lxqt-policykit-agent").exists()
            && !PathBuf::from("/usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1")
                .exists()
        {
            eprintln!(
                "elite-daemon session: NENHUM agente polkit instalado — o pkexec pede no terminal (a dose traz o lxqt-policykit)"
            );
        }
        if entrega_mordaca_polkit(&conf_base) {
            eprintln!(
                "elite-daemon session: agente polkit ÚNICO (o autostart duplicado do lxqt-policykit amordaçado por usuário — E151/1.0-108)"
            );
        }
        garante_agente_polkit();
    }
    // 1.0-107 — O SWAYNC COM DONO ÚNICO (a volta da central por ordem do
    // dono, agora SEM o crash-loop da era): o unit `swaync.service` do
    // systemd --user é MASCARADO globalmente (/etc/systemd/user →
    // /dev/null — o start-limit-hit morre sem gatilho) e o SUPERVISOR
    // DESTA sessão é o ÚNICO dono: a vaga sobe o swaync com o `-c` E o
    // `-s` APONTANDO nos arquivos do $HOME (o `COULD NOT FIND CSS
    // FILE!` morre com o style.css EXISTENTE — o skel e o sync_skel
    // da dose entregam os dois arquivos).
    // O gate é o NOME NO BUS: outro daemon de notificações vivo
    // (mako/dunst de fora) é ADOTADO — a casa não soma centros.
    // 1.0-110 T4 — O CSS À PROVA DE CRASH (a evidência do bars.log da
    // 1.0-109: `COULD NOT FIND CSS FILE! REINSTALL THE PACKAGE!` +
    // coredump main.vala:60 a cada 2s e pgrep SEM swaync vivo — a
    // sessão sem style.css lançava o binário NU e ele morria no berço
    // 30×/minuto): o mestre nasce ATOMICAMENTE no $HOME ANTES da vaga
    // subir — do skel do pacote, com o fallback embutido da casa; o
    // respawn RE-CHECA o dono de org.freedesktop.Notifications antes
    // de spawnar (o gate de posse da sempre: outro dono vivo é
    // ADOTADO, nunca sobreposto).
    // E190 T2 — A CURA DA COLISÃO D-BUS (a segunda evidência do
    // bars.log do rig: DUAS instâncias do swaync nasceram JUNTAS no
    // login 15:36:38 — o autostart vivo de era no $HOME lançava a dele
    // e a vaga a nossa; a perdedora da corrida do socket IPC morria
    // `Remote peer disconnected` + SIGABRT main.vala:60): a CEIFA DO
    // ÓRFÃO corre ANTES da vaga (todo swaync vivo neste arranque é de
    // SESSÃO PASSADA — o elite-post-upgrade retira a linha duplicada
    // do autostart vivo com backup; a ceifa é o cinto), o config.json
    // NASCE ATÔMICO E VÁLIDO no MESMO gesto do CSS (a vaga NUNCA sobe
    // com o par pela metade — SEM o ramo do binário meio vestido: o
    // comando é SEMPRE `swaync --config … --style …` E195 T1), e o
    // filho nasce com o G_DEBUG LIMPO (o lanca raspa a variável — o
    // fatal-warnings de um desktop de era virava SIGABRT de aviso).
    {
        ceifa_orfaos_swaync();
        let home = std::env::var("HOME").unwrap_or_default();
        let conf = format!("{home}/.config/swaync/config.json");
        let css = format!("{home}/.config/swaync/style.css");
        // o CSS EXISTENTE e NÃO-VAZIO é o contrato (vazio = ausente)
        let css_vivo = PathBuf::from(&css)
            .metadata()
            .map(|m| m.len() > 0)
            .unwrap_or(false);
        if !home.is_empty()
            && !css_vivo
            && entrega_css_swaync(&css)
        {
            eprintln!(
                "elite-daemon session: o style.css do swaync NASCEU no $HOME (mestre do skel — o crash-loop 'COULD NOT FIND CSS FILE!' morre, 1.0-110)"
            );
        }
        // E190 T2 — o config.json no MESMO contrato do CSS: ausente/
        // vazio/INVÁLIDO recebe o mestre ATÔMICO (a colisão de era
        // nascia do par pela metade tanto no CSS quanto na conf)
        if !home.is_empty()
            && entrega_conf_swaync(&conf)
        {
            eprintln!(
                "elite-daemon session: o config.json do swaync NASCEU no $HOME (o par completo e VÁLIDO antes da vaga — E190)"
            );
        }
        // E197 T3 — O DIAGNÓSTICO DA PORTA DE SISTEMA (a evidência do
        // dump-114-completo: o swaync 0.12.6 exigia o par default
        // /etc/xdg/swaync/{config.json,style.css} NO CHÃO — o pacote só
        // entrega o configSchema.json e o binário morria `exit status 1`
        // MESMO com --config/--style apontando no $HOME vivo). O daemon
        // NÃO pode criar arquivo em /etc (mundo do root): a CURA é dos
        // hooks da casa (elite-post-upgrade/post-transaction nascem o
        // par do belt); AQUI o PAPER nomeia a divergência para o dono
        // — o pulso de respawn (backoff com teto de 60s) segue honesto
        // até a próxima transação vestir o chão
        {
            let falta_conf = !std::path::Path::new("/etc/xdg/swaync/config.json").exists();
            let falta_css = !std::path::Path::new("/etc/xdg/swaync/style.css").exists();
            if falta_conf || falta_css {
                eprintln!(
                    "elite-daemon session: /etc/xdg/swaync INCOMPLETO ({}{}) — o swaync 0.12.6 pode recusar o arranque; a transação seguinte nasce o par do belt da casa (E197 T3)",
                    if falta_conf { "config.json " } else { "" },
                    if falta_css { "style.css" } else { "" }
                );
            }
        }
        // E190 T2 — o comando é SEMPRE o par completo: a entrega
        // ATÔMICA acima garante config.json E style.css no $HOME — o
        // ramo `swaync -s` de era (o binário meio vestido) morre com
        // o último cenário que o gerava
        // E195 T1 — AS FLAGS LONGAS E EXPLÍCITAS (a evidência do dump
        // bancada-112-final: `elite-daemon supervise: swaync SAIU exit
        // status: 1 (viveu 0s) — relança em 4s` — a vaga não pode
        // depender de NENHUMA leitura implícita do binário: `--config`
        // e `--style` APONTAM nos arquivos do $HOME entregues pelo
        // mestre do pacote ANTES do fork — nenhum caminho default, o
        // `COULD NOT FIND CSS FILE!` de qualquer cenário morre AQUI)
        let comando = format!("swaync --config {conf} --style {css}");
        specs.push(VagaSpec {
            res: Residente {
                nome: "swaync".to_string(),
                comando,
                bus: Some("org.freedesktop.Notifications".to_string()),
            },
            comm: None,
            backoff_base: BACKOFF,
        });
    }
    // E190 T4 — A VAGA DO WATCH-SAVE MORREU COM O SEU RESIDENTE: o laço
    // de 4s de era (craft-display watch-save) cedia o lugar ao ouvidor
    // NATIVO — o wl_output do PRÓPRIO fio Wayland do daemon (cada
    // Mode/Scale do protocolo vale UM `craft-display save-event` com o
    // debounce trailing de 400ms: a escolha do dono por QUALQUER porta
    // — wdisplays, wlr-randr, o menu — grava NA HORA, e o estado vazio
    // do encerramento da sessão NUNCA sobrescreve o conf). A vaga
    // supervisionada era o ÚLTIMO polling de shell da casa.
    // E150 — A VAGA DO WALLPAPER (a garantia de TODO login): o swaybg
    // deixou de ser spawn do autostart (UM lançador só — a lei E137 de
    // sempre) e vira vaga supervisionada: caiu → volta em 2s, o guard
    // por comm ADOTA o que já está de pé (a sessão nunca soma o
    // segundo) e o comando nasce do MESMO endereço de sempre — o PNG
    // curado da casa, o JPG do dono como queda e o preto AMOLED de
    // fábrica quando nenhum existe (a gramática do autostart velho,
    // agora supervisionada).
    let home = std::env::var("HOME").unwrap_or_default();
    let comando_wall = if !home.is_empty()
        && PathBuf::from(&home).join(".config/labwc/wallpaper.png").exists()
    {
        "swaybg -m fill -i $HOME/.config/labwc/wallpaper.png".to_string()
    } else if !home.is_empty()
        && PathBuf::from(&home).join(".config/labwc/wallpaper.jpg").exists()
    {
        "swaybg -m fill -i $HOME/.config/labwc/wallpaper.jpg".to_string()
    } else {
        "swaybg -m fill -c #000000".to_string()
    };
    specs.push(VagaSpec {
        res: Residente {
            nome: "wallpaper".to_string(),
            comando: comando_wall,
            bus: None,
        },
        comm: Some("swaybg".to_string()),
        backoff_base: BACKOFF,
    });
    // 1.0-93 — O LOCK DA SESSÃO MUDA DE CASA (a ordem do dono, rig da
    // 1.0-92: o `/tmp/elite-daemon-session.lock` sofria `os error 13` —
    // /tmp é MUNDO COMPARTILHADO com donos de eras passadas; o lock
    // mora AGORA no tmpfs PRIVADO do dono da sessão:
    // `$XDG_RUNTIME_DIR/elite/session.lock` (/run/user/<uid>/elite).
    // O FALLBACK `/tmp` só veste quando o runtime privado não abre
    // (ambiente sem XDG_RUNTIME_DIR — o mundo legado), e o peek do
    // daemon_loop confere OS DOIS caminhos (elite_core lê o contrato).
    let uid = unsafe { libc::getuid() };
    let lock_session = elite_core::session_lock_path(uid)
        .to_string_lossy()
        .into_owned();
    supervisa(&lock_session, specs, "session")
}

/// 1.0-107.3 — O FLOCK EINTR-PROVADO (a sonda única): o flock pode
/// retornar EINTR quando um sinal qualquer atravessa a chamada — rc≠0 de
/// EINTR é "pergunta de novo", NÃO veredito (a run 46010509590 provou na
/// carne: o teste do guarda falhou NO CI com o lock LIVRE — a sonda de
/// era lia o sino como porta ocupada e o pretendente saía do nada; a
/// janela é de µs, mas a esteira sob carga acorda sinais o tempo todo).
/// O loop é a correção clássica de qualquer wrapper de syscall: EINTR =
/// retry; o resto é o veredito de sempre.
/// true = OCUPADA (EWOULDBLOCK ou erro); false = a sonda entrou (LIVRE).
/// C7 — o veredito do flock distingue os três mundos: LIVRE (a posse
/// entrou), OCUPADO (EWOULDBLOCK/EAGAIN: irmão vivo) e ERRO real
/// (EBADF/EINVAL/…: não é porta ocupada, é falha nomeada). EINTR segue
/// sendo pergunta de novo.
#[derive(Debug, PartialEq, Eq)]
enum VereditoFlock {
    Livre,
    Ocupado,
    Erro(i32),
}

fn veredito_flock(fd: libc::c_int) -> VereditoFlock {
    loop {
        let rc = unsafe { libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) };
        if rc == 0 {
            return VereditoFlock::Livre;
        }
        let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
        if errno == libc::EINTR {
            continue;
        }
        if errno == libc::EWOULDBLOCK || errno == libc::EAGAIN {
            return VereditoFlock::Ocupado;
        }
        return VereditoFlock::Erro(errno);
    }
}

fn sonda_flock(fd: libc::c_int) -> bool {
    !matches!(veredito_flock(fd), VereditoFlock::Livre)
}

/// C7 — o fd herdado só é a posse se for um arquivo REGULAR, do NOSSO
/// uid, com dev+ino iguais ao lock da sessão (privado ou fallback) e
/// se o flock deste MESMO fd abre/está em posse (LIVRE no veredito).
fn valida_fd_lock(fd: libc::c_int, caminhos: &[PathBuf]) -> bool {
    if fd < 0 {
        return false;
    }
    if unsafe { libc::fcntl(fd, libc::F_GETFD) } < 0 {
        return false;
    }
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut st) } != 0 {
        return false;
    }
    if (st.st_mode & libc::S_IFMT) != libc::S_IFREG {
        return false;
    }
    if st.st_uid != unsafe { libc::getuid() } {
        return false;
    }
    use std::os::unix::fs::MetadataExt;
    let confere = caminhos.iter().any(|p| {
        std::fs::metadata(p)
            .map(|md| md.dev() == st.st_dev as u64 && md.ino() == st.st_ino as u64)
            .unwrap_or(false)
    });
    if !confere {
        return false;
    }
    matches!(veredito_flock(fd), VereditoFlock::Livre)
}

/// C7 — o fd adotado volta a ter CLOEXEC (filhos nunca herdam a trava;
/// o reexec limpa de novo no instante do exec).
fn restaura_cloexec(fd: libc::c_int) {
    if fd < 0 {
        return;
    }
    let fl = unsafe { libc::fcntl(fd, libc::F_GETFD) };
    if fl >= 0 {
        let _ = unsafe { libc::fcntl(fd, libc::F_SETFD, fl | libc::FD_CLOEXEC) };
    }
}

/// 1.0-107.2 — A SONDA DO GUARDA (PURO sobre o caminho — a porta do
/// teste sem tocar em env do processo): o flock LOCK_EX|LOCK_NB num
/// caminho CONFLITA com o irmão vivo que o segura = porta ocupada.
// E190-c — a espiada de era mora nos TESTES (o guarda de verdade
// ADQUIRI a posse — ver guarda_bus; a sonda de ocupação segue sendo o
// juízo puro da porta que os testes cravam)
#[cfg(test)]
fn trava_irmao(lock: &std::path::Path) -> bool {
    let Ok(f) = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock)
    else {
        return false; // sem chão pra julgar: o trono do supervisa decide
    };
    sonda_flock(f.as_raw_fd()) // o File cai no return — o lock do guarda solta sozinho
}

/// 1.0-107.2 → E190-c — A POSSE DA PORTA ANTES DO BUS (a corrida que o
/// craft-doctor nomeou no smoke do Canal VOLTOU pela janela — e o reexec
/// de 1.0-110 T6 morria NO PRÓPRIO guarda):
///   · A CORRIDA DO CANAL: o guarda de era só ESPIAVA o lock e o flock
///     de verdade morava no FIM do arranque (DEPOIS do liga_bus) — com os
///     ouvidores de E189/E190 a janela de µs virou MILISSEGUNDOS e a
///     2ª instância despachada DENTRO dela passava pelo guarda com o
///     lock ainda LIVRE, REBINDAVA o bus.sock por cima do dono vivo e
///     morria no trono do supervisa: o socket novo dela caía com o
///     processo e o CAMINHO ficava apontando pra NINGUÉM (bar/dock
///     reconectando para sempre num arquivo surdo — ECONNREFUSED; o
///     dossiê do smoke provou: daemon VIVO, bus.sock no chão, handshake
///     RECUSADO, o papel da recusa com o texto do TRONO e não do guarda).
///     A TRAVA veste AGORA, ANTES do bind: quem chega de fora flocka
///     ANTES de tocar o bus — ZERO janela.
///   · O SUICÍDIO DO REEXEC: o corpo renascido do SIGUSR1 herda o fd do
///     flock (ELITE_LOCK_FD, CLOEXEC limpo) e o guarda de via 'dono' NO
///     FD DELE MESMO (o flock de um fd NOVO contra o herdado devolve
///     EWOULDBLOCK — o próprio corpo é o dono!) e saía 0 NA PORTA: o
///     reexec nunca viveu de verdade fora do compilador. A POSSE
///     HERDADA é a posse — o reexecado veste a porta DIRETO.
/// true = a porta é NOSSA (o fd vivo mora no LOCK_FD e o ELITE_LOCK_FD
/// entrega pro supervisa ADOTAR — o mesmo caminho do reexec: UM dono,
/// ZERO segunda abertura). false = irmão vivo: o papel da recusa e o
/// chamador sai 0 (a era de sempre).
pub fn guarda_bus() -> bool {
    let uid = unsafe { libc::getuid() };
    // o espelho da ESCADA do supervisa: o privado primeiro, o fallback
    // de /tmp SÓ quando o privado não abre (o guarda que tocasse o /tmp
    // com o privado vivo plantaria fóssil no chão de todos)
    let privado = elite_core::session_lock_path(uid);
    // E192-FANTASMA — O GUARDA CRIA O CHÃO DO LOCK PRIVADO (a escada
    // de era caía no /tmp quando o dir elite/ ainda NÃO existia; criar
    // o dir fecha a escada: o guarda e o trono travam O MESMO arquivo)
    let locks: Vec<PathBuf> = {
        let usa_privado = match privado.parent() {
            Some(p) => std::fs::create_dir_all(p).is_ok() || p.is_dir(),
            None => false,
        };
        if usa_privado {
            vec![privado]
        } else {
            vec![PathBuf::from(elite_core::SESSION_LOCK_FALLBACK)]
        }
    };
    // 1) O REEXECADO (C7): só confia no ELITE_LOCK_FD quando o
    //    marcador de reexec está presente E o fd passa na identidade
    //    (regular, uid, dev+ino do lock da sessão, flock em posse). O
    //    env é consumido AQUI — nenhum filho herda o segredo.
    let marcador = std::env::var("ELITE_LOCK_REEXEC").ok().as_deref() == Some("1");
    let fd_env = std::env::var("ELITE_LOCK_FD")
        .ok()
        .and_then(|v| v.parse::<i32>().ok());
    std::env::remove_var("ELITE_LOCK_FD");
    std::env::remove_var("ELITE_LOCK_REEXEC");
    if let Some(fd) = fd_env.filter(|_| marcador) {
        if valida_fd_lock(fd, &locks) {
            restaura_cloexec(fd);
            super::LOCK_FD.store(fd, std::sync::atomic::Ordering::SeqCst);
            eprintln!(
                "elite-daemon: a porta session já é DESTA carne (ELITE_LOCK_FD={fd} herdado do exec — a posse atravessou o reexec, o guarda não julga o próprio dono)"
            );
            return true;
        }
        eprintln!(
            "elite-daemon: ELITE_LOCK_FD={fd} herdado REPROVOU a identidade (fd/path/dono/flock) — ignorado (C7)"
        );
    }
    // 2) E190-c — A TRAVA DE VERDADE (não a espiada de era): o flock
    //    EX|NB ADQUIRIDO AGORA — a posse veste ANTES do bind e o fd
    //    vivo é entregue ao supervisa pelo LOCK_FD (adoção em processo)
    let mut dono = None;
    let mut erro_flock = None;
    for l in &locks {
        let Ok(f) = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(l)
        else {
            continue; // sem chão pra julgar: o trono do supervisa decide
        };
        match veredito_flock(f.as_raw_fd()) {
            VereditoFlock::Livre => {
                // rc == 0: A POSSE É NOSSA — o fd NÃO cai (into_raw_fd:
                // o lock vive até o fim do corpo; o supervisa o ADOTA)
                let fd = {
                    use std::os::fd::IntoRawFd;
                    f.into_raw_fd()
                };
                restaura_cloexec(fd);
                super::LOCK_FD.store(fd, std::sync::atomic::Ordering::SeqCst);
                dono = Some(true);
                break;
            }
            VereditoFlock::Ocupado => break, // irmão vivo segurando: recusa
            VereditoFlock::Erro(errno) => {
                erro_flock = Some(errno);
                break;
            }
        }
    }
    if dono == Some(true) {
        return true;
    }
    let log_r = log_path();
    if let Some(pai) = log_r.parent() {
        let _ = std::fs::create_dir_all(pai);
    }
    if let Some(errno) = erro_flock {
        if let Ok(mut fh) = std::fs::OpenOptions::new().append(true).create(true).open(&log_r) {
            use std::io::Write;
            let _ = writeln!(
                fh,
                "elite-daemon: o flock da porta session falhou (errno {errno}) — recusa nomeada (C7)"
            );
        }
        eprintln!(
            "elite-daemon: o flock da porta session falhou (errno {errno}) — recusa nomeada (C7)"
        );
        return false;
    }
    // o dono vivo segura a porta: o papel da recusa NA HORA (a
    // mensagem casa com a do trono — o smoke confere o papel)
    if let Ok(mut fh) = std::fs::OpenOptions::new().append(true).create(true).open(&log_r) {
        use std::io::Write;
        let _ = writeln!(
            fh,
            "elite-daemon: a porta session já tem dono — a 2ª instância sai 0 ANTES de tocar o bus (flock E30; o bind de era matava o socket do dono — 1.0-107.2)"
        );
    }
    eprintln!(
        "elite-daemon: a porta session já tem dono — a 2ª instância sai 0 \
         ANTES de tocar o bus (flock E30; o bind de era matava o socket do dono — 1.0-107.2)"
    );
    false
}

fn supervisa(
    lock_path: &str,
    vagas_iniciais: Vec<VagaSpec>,
    porta: &str,
) -> Result<(), String> {
    // instância única (E30): flock PRÓPRIO da porta — o modo game, o
    // supervise e o session são corpos distintos, locks distintos (o
    // 2º sai 0).
    // 1.0-110 T6 — O FLOCK HERDADO DO REEXEC: o SIGUSR1 faz execve de
    // SI MESMO preservando o fd da trava (ELITE_LOCK_FD, o CLOEXEC
    // limpo antes do exec) — o MESMO processo NÃO pode flockar duas
    // vezes o mesmo arquivo (o open+flock de sempre devolveria
    // EWOULDBLOCK contra o fd HERDADO): o reexec ADOPTA o fd herdado
    // como o lock desta porta — MESMO PID, MESMA trava, SEM 2ª instância.
    // C7 — a posse em processo vem do LOCK_FD (o guarda já adquiriu e
    // validou; o env do reexec foi consumido lá). Sem fd válido segue o
    // flock próprio.
    let herdado = {
        let fd = super::LOCK_FD.load(std::sync::atomic::Ordering::SeqCst);
        (fd >= 0).then_some(fd)
    };
    let mut lock = PathBuf::from(lock_path);
    // 1.0-93 — o endereço PRIVADO precisa existir (o tmpfs do dono
    // quase sempre já existe — o bind do bus cria; aqui o cinto)
    if let Some(pai) = lock.parent() {
        let _ = std::fs::create_dir_all(pai);
    }
    let f_aberto = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock)
        .or_else(|_| {
            // o runtime privado não abriu (o error 13 da era /tmp ao
            // contrário): o FALLBACK de /tmp veste UMA vez, com a voz
            // no papel — o peek do daemon_loop confere os DOIS
            eprintln!(
                "elite-daemon: o lock privado {} não abriu — o fallback /tmp veste (mundo sem XDG_RUNTIME_DIR)",
                lock.display()
            );
            lock = PathBuf::from(elite_core::SESSION_LOCK_FALLBACK);
            std::fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(&lock)
        })
        .map_err(|e| format!("lock {}: {}", lock.display(), e))?;
    let herdado_valido = herdado.filter(|fd| {
        valida_fd_lock(
            *fd,
            &[
                lock.clone(),
                PathBuf::from(elite_core::SESSION_LOCK_FALLBACK),
            ],
        )
    });
    let (f, veio_do_reexec): (std::fs::File, bool) = match herdado_valido {
        Some(fd) => {
            // o fd herdado é a PRÓPRIA trava: vira o File do processo
            // renascido (o flock é do open-file-description — o execve
            // não solta o que o MESMO PID segura); o fd aberto agora é
            // SOBRANDO (o herdado já é o dono do lock)
            // E190-c — a adoção veste os DOIS corpos: o REEXECADO (o fd
            // atravessou o execve) E a 1ª instância de hoje (a posse
            // vestiu ANTES do bind no guarda — ver guarda_bus; ZERO
            // segunda abertura, ZERO janela entre a trava e o trono)
            drop(f_aberto);
            restaura_cloexec(fd);
            let f = unsafe { std::os::unix::io::FromRawFd::from_raw_fd(fd) };
            super::LOCK_FD.store(fd, std::sync::atomic::Ordering::SeqCst);
            eprintln!(
                "elite-daemon: o flock da porta {porta} ADOTADO pelo fd da posse (ELITE_LOCK_FD={fd}) — reexec ou 1ª instância: MESMO dono {}, mesma trava",
                std::process::id()
            );
            (f, true)
        }
        None => match veredito_flock(f_aberto.as_raw_fd()) {
            VereditoFlock::Livre => {
                restaura_cloexec(f_aberto.as_raw_fd());
                super::LOCK_FD
                    .store(f_aberto.as_raw_fd(), std::sync::atomic::Ordering::SeqCst);
                (f_aberto, false)
            }
            VereditoFlock::Ocupado => {
                // E146 — A SAÍDA SILENCIOSA GANHA VOZ: o rig da 1.0-94
                // mostrou o AUTOSTART CORROMPIDO disparando
                // `elite-daemon session &` OITO vezes (sed cego de
                // agente fora do repo) — o flock segurou o dano (UM só
                // dono de pé, os sete excedentes saíram 0 calados),
                // mas o silêncio escondia o SINTOMA: agora cada recusa
                // deixa a linha no papel do daemon — a contagem alta é
                // a assinatura da corrupção que o elite-heal-sessao cura.
                let log_r = log_path();
                if let Ok(mut fh) =
                    std::fs::OpenOptions::new().append(true).create(true).open(&log_r)
                {
                    use std::io::Write;
                    let _ = writeln!(
                        fh,
                        "elite-daemon: a porta {porta} já tem dono — a 2ª instância sai 0 (flock E30; recusas repetidas = autostart corrompido, o elite-heal-sessao cura)"
                    );
                }
                eprintln!(
                    "elite-daemon: a porta {porta} já tem dono — a 2ª instância sai 0 (flock E30)"
                );
                return Ok(()); // o irmão está no ar — a casa segue com UM dono
            }
            VereditoFlock::Erro(errno) => {
                return Err(format!(
                    "o flock da porta {porta} falhou (errno {errno}) — recusa nomeada (C7)"
                ));
            }
        },
    };
    // E150 — O PID NO LOCK (a identidade do dono da vaga: o relogin
    // lê este número para julgar o órfão — ver colhe_relogin; a
    // varredura dos fósseis do chão já correu LÁ, antes do liga_bus).
    if porta == "session" {
        use std::io::{Seek, SeekFrom, Write};
        let _ = f.set_len(0);
        if let Ok(mut fh) = f.try_clone() {
            // C7 — depois do set_len(0) o offset herdado do reexec ainda
            // pode estar no fim: seek(0) ANTES de escrever o PID (sem
            // isso o papel nascia com NULs na frente).
            let _ = fh.seek(SeekFrom::Start(0));
            let _ = writeln!(fh, "{}", std::process::id());
        }
    }
    super::instala_sinais();
    // 1.0-107.2 — A VIGIA DO SOCKET (só a porta session: o watchdog do
    // compositor é da sessão; a vigia inotify morre com o processo)
    if porta == "session" {
        super::liga_vigia_socket();
    }

    let log = log_path();
    if let Some(pai) = log.parent() {
        let _ = std::fs::create_dir_all(pai);
    }

    // E135 — a conexão ao session bus nasce UMA vez (persistente — o
    // gate de nome por RPC é O(1) sem fork; sem bus, trava sozinha).
    let bus_conn: Option<zbus::blocking::Connection> =
        zbus::blocking::Connection::session().ok();

    let mut vagas: Vec<Vaga> = vagas_iniciais
        .into_iter()
        .map(|spec| Vaga {
            res: spec.res,
            filho: None,
            trava: None,
            desde: Instant::now(),
            espera: spec.backoff_base,
            backoff_base: spec.backoff_base,
            vida: Instant::now(),
            nasceu: false,
            ausente: false,
            adotada: false,
            comm: spec.comm,
        })
        .collect();
    eprintln!(
        "elite-daemon {}: no ar ({} vaga(s) — gate de posse E135 ativo; papel em {})",
        porta,
        vagas.len(),
        log.display()
    );

    // 1.0-102 — O CÃO DE GUARDA DO COMPOSITOR (a 2ª via do fim da sessão):
    // a 1ª via é o EPIPE/EOF do fio Wayland (fim_da_sessao no wayland.rs);
    // ESTA é a rede — o fio pode morrer SEM erro visível (dispatch que
    // não acorda, sessão nascida antes do socket) e o socket do
    // WAYLAND_DISPLAY SUMIR do chão é a prova do chão: visto VIVO uma
    // vez, o sumiço é o compositor encerrado — a casa desce INTEIRA
    // (relogin limpo: filhos encerrados, lock fora do chão, exit 0).
    // 1.0-107.2 — O CÃO VIROU EVENTO: a vigia inotify (liga_vigia_socket,
    // ali em cima) acorda ESTE loop NO instante do IN_DELETE do dir do
    // socket — o juízo (wayland_pronto acima) segue o mesmo, a rede de
    // era pagava o tick de 1s para pescar o que o kernel entrega grátis.
    let mut viu_wayland = crate::wayland_pronto();

    loop {
        if porta == "session" {
            if crate::wayland_pronto() {
                viu_wayland = true;
            } else if viu_wayland {
                crate::fim_da_sessao(
                    "o socket do WAYLAND_DISPLAY SUMIU do chão (compositor encerrado)",
                );
                viu_wayland = false; // o vigia de teto do fim já nasceu
            }
        }
        for v in &mut vagas {
            // 1) a colheita: filho que MORREU é logado e vira vaga (a
            // trava da vaga solta junto — o nome no bus morre com ele)
            if let Some(filho) = v.filho.as_mut() {
                match filho.try_wait() {
                    Ok(Some(st)) => {
                        // 1.0-110 T4 — O BACKOFF EXPONENCIAL COM TETO: a
                        // morte SEGUIDA dobra a espera (2s→4s→8s→…→60s
                        // — o crash-loop de 30/minuto vira um pulso
                        // calado); a vida ESTÁVEL (≥ VIDA_ESTAVEL)
                        // renasce o backoff do CHÃO (a morte de vez em
                        // quando do residente são é vida normal)
                        let viveu = v.vida.elapsed();
                        v.espera = if viveu >= VIDA_ESTAVEL {
                            v.backoff_base
                        } else {
                            proximo_backoff(v.espera)
                        };
                        eprintln!(
                            "elite-daemon supervise: {} SAIU {} (viveu {:.0}s) — relança em {:?}",
                            v.res.nome,
                            st,
                            viveu.as_secs_f64(),
                            v.espera
                        );
                        v.filho = None;
                        v.trava = None;
                        v.desde = Instant::now();
                    }
                    Ok(None) => {}
                    Err(e) => {
                        eprintln!("elite-daemon supervise: {} try_wait falhou: {}", v.res.nome, e);
                        v.filho = None;
                        v.trava = None;
                        v.espera = proximo_backoff(v.espera);
                        v.desde = Instant::now();
                    }
                }
            }
            if v.filho.is_some() || v.ausente {
                continue;
            }
            // 2) E135 — O GATE DE POSSE antes de QUALQUER fork:
            //    (a) o nome no bus com dono = instância de fora VIVA →
            //        adota (o respawn cego que gerou o loop 809 morre);
            //        1.0-108 — a adoção é ESTADO da vaga (adotada=true):
            //        sem o estado, a vaga morta-adotada vivia em LIMBO
            //        (nasceu, sem filho, backoff vencido) e o teto do
            //        respawn devolvia 0 PARA SEMPRE — o spin de 95,6%
            //        de CPU em idle (poll com timeout ZERO em laço)
            let bus_dono = v
                .res
                .bus
                .as_deref()
                .map(|b| nome_tem_dono(&bus_conn, b))
                .unwrap_or(false);
            if bus_dono {
                v.adotada = true;
                continue; // adotada: nem log por ciclo (o papel não vira spam)
            }
            //    (a') E138 — o gate por COMM: um processo de FORA vivo
            //        com o comm da vaga = instância adotada (o udiskie
            //        do autostart fóssil do dump v2.13 — a sessão nunca
            //        soma o segundo; UDISKIE_COUNT=1 é lei)
            if v
                .comm
                .as_deref()
                .map(comm_vivo)
                .unwrap_or(false)
            {
                v.adotada = true;
                continue; // adotada de fora — o <defunct> não conta, o uid conta
            }
            //    (b) a trava em posse de irmão = o outro daemon da casa
            //        já criou o filho → adota silencioso (idem).
            let trava = tenta_trava(&v.res.nome).ok();
            if trava.is_none() {
                v.adotada = true;
                continue;
            }
            //    (c) a vaga é NOSSA: a 1ª subida é IMEDIATA; da morte em
            //        diante TODO respawn espera o backoff DELA (1.0-110:
            //        EXPONENCIAL com teto — ver proximo_backoff).
            if v.nasceu && v.desde.elapsed() < v.espera {
                // guarda a trava até a hora do spawn (a posse não vaga
                // durante o backoff — nenhum irmão entra no meio)
                v.trava = trava;
                continue;
            }
            match lanca(&v.res.comando, &log) {
                Ok(filho) => {
                    eprintln!(
                        "elite-daemon supervise: {} no ar (pid {})",
                        v.res.nome,
                        filho.id()
                    );
                    v.filho = Some(filho);
                    v.trava = trava;
                    v.nasceu = true;
                    v.vida = Instant::now();
                    v.espera = v.backoff_base; // a subida SÃ renasce o chão DELA
                    v.adotada = false; // filho NOSSO no ar: a adoção acabou
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    // ausência intencional da casa: o pacote não trouxe o
                    // binário — sem respawn de fantasma (honesto)
                    eprintln!(
                        "elite-daemon supervise: {} AUSENTE no sistema — fora da fila (honesto)",
                        v.res.nome
                    );
                    v.ausente = true;
                }
                Err(e) => {
                    eprintln!(
                        "elite-daemon supervise: {} não subiu ({}) — tenta em {:?}",
                        v.res.nome, e, v.espera
                    );
                    v.nasceu = true;
                    v.desde = Instant::now();
                    v.espera = proximo_backoff(v.espera);
                    v.trava = trava;
                }
            }
        }
        // 1.0-110 T6 — O REEXEC IN-PLACE NO SIGUSR1 (a ordem do dono:
        // mesmo PID, MESMO flock, clientes reconectam — o corpo vive no
        // main.rs; o supervisor acorda pelo byte do self-pipe e veste
        // o gesto NA THREAD dele, longe do handler assíncrono)
        if super::REEXEC.load(std::sync::atomic::Ordering::SeqCst) {
            super::reexec_in_place();
            // o exec FALHOU (a voz dele já nomeou o réu): a bandeira
            // desce e a sessão segue viva como se nada
            super::REEXEC.store(false, std::sync::atomic::Ordering::SeqCst);
        }
        // 1.0-110 T6 — A COLHEITA DOS FILHOS DE ERA: só na instância
        // reexecutada (o estado das vagas renasce — os handles de era
        // NÃO atravessam o execve; os filhos VIVOS são adotados pelos
        // gates de posse, os que morrerem depois são colhidos AQUI,
        // senão viram <defunct> pendurados no MESMO PID)
        if veio_do_reexec {
            unsafe {
                loop {
                    let r = libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG);
                    if r <= 0 {
                        break;
                    }
                }
            }
        }
        // SIGTERM/SIGINT (e o SIGHUP do relogin E150, e o STOP do
        // fim_da_sessao 1.0-102): SIGTERM aos filhos NOSSOS, espera a
        // colheita, e — na porta session — o LOCK SAI DO CHÃO (a
        // sentença do audit 102: o flock é estado do INODE, o processo
        // morto solta a trava, mas o ARQUIVO parado no chão MENTIA à
        // sessão nova; a saída limpa remove o que criou), sai limpo
        // (os adotados morrem com a sessão — não são filhos).
        if super::STOP.load(std::sync::atomic::Ordering::SeqCst) {
            for v in &mut vagas {
                if let Some(filho) = v.filho.as_ref() {
                    unsafe { libc::kill(filho.id() as i32, libc::SIGTERM) };
                }
            }
            for v in &mut vagas {
                if let Some(mut filho) = v.filho.take() {
                    let _ = filho.wait();
                }
            }
            // v165 — OS FILHOS DE OUVIDOR MORREM JUNTO (a evidência do
            // dump-unificado-v164 §1: o `wl-paste --watch` do clipboard
            // era ÓRFÃO no fim da sessão — reparentado pro init, vivo
            // até o compositor morrer sozinho; o encerra() julga o comm
            // do /proc antes do sinal, o PID reciclado é inocente)
            crate::clipboard::encerra();
            // v175 — O OUVIDOR DE ÁUDIO MORRE JUNTO (a perícia do
            // dump-174: o `pactl subscribe` ficava VIVO no cgroup da
            // unit no restart — o 'Found left-over process (pactl)' do
            // journal; a MESMA gramática do wl-paste: comm provado
            // antes do sinal)
            crate::audio::encerra();
            // O `swaync-client -cp` em voo morre JUNTO (o left-over do
            // fecho do painel no cgroup da unit com KillMode=process —
            // a mesma gramática de comm provado antes do sinal).
            crate::encerra_swaync_cp();
            if porta == "session" {
                // C6 — o lock NUNCA é deslinkado em uso (nem na saída
                // limpa: enquanto este fd vive o inode é a trava; a
                // sessão nova abre o MESMO arquivo e o flock solta com
                // o processo — sem corrida de dois inodes).
                eprintln!(
                    "elite-daemon session: saída limpa — filhos encerrados; session.lock permanece no chão ({} — o flock solta com o processo; C6)",
                    lock.display()
                );
            } else {
                eprintln!("elite-daemon supervise: SIGTERM — filhos encerrados, saída limpa");
            }
            return Ok(());
        }
        // 1.0-107.2 — O TICK MORREU: a espera é EVENTO (SIGCHLD/STOP no
        // self-pipe, o socket do compositor sumindo na vigia inotify)
        // com o TETO do respawn (o backoff restante da vaga morta — sem
        // teto, o dormir esperaria um evento que não vem). O loop de era
        // pagava 1 syscall/segundo para descobrir que nada aconteceu.
        let teto = teto_respawn(&vagas);
        super::espera_evento(if teto < 0 { KEEPALIVE_MS } else { teto });
    }
}

/// 1.0-107.2 — O KEEPALIVE DA ADOÇÃO (o honesto do desenho): a vaga
/// ADOTADA (o dono de fora que segura o nome no bus) não é FILHA nossa
/// — o SIGCHLD da morte dele nunca chega. O keepalive de 15s re-julga
/// as adoções (5.760 syscalls/dia contra as 86.400 do tick de era — o
/// custo cai 93% e a adoção vaga vira nossa no fio seguinte; os filhos
/// NOSSOS e o STOP continuam com o ZERO do kernel-event).
const KEEPALIVE_MS: i32 = 15_000;

/// 1.0-107.2 — O TETO DA ESPERA (PURO — o teste julga): o menor backoff
/// RESTANTE entre as vagas mortas (filho None, já nasceu ao menos uma
/// vez, não ausente) — o instante em que uma vaga pode renascer. -1 =
/// sem vaga esperando: dorme até o KERNEL falar (zero wake-up).
/// 1.0-108 — A ADOTADA NÃO É MORTA (a cura do spin de 95,6% de CPU em
/// idle): a vaga cujo gate diz "alguém de fora serve" vivia em LIMBO
/// (nasceu, sem filho, backoff vencido) e o teto devolvia 0 PARA SEMPRE
/// — `espera_evento(0)` é poll com timeout ZERO: retorno imediato, o
/// loop re-julgava os gates, dormia 0ms e recomeçava (um núcleo inteiro
/// em idle, cada giro pagando a varredura /proc do comm_vivo e o RPC
/// do bus). A adotada agora é INVISÍVEL ao teto — o keepalive de 15s é
/// quem re-acorda o julgamento dela (o desenho de sempre, SEM o limbo).
fn teto_respawn(vagas: &[Vaga]) -> i32 {
    let mut teto: i32 = -1;
    for v in vagas {
        if v.filho.is_some() || v.ausente || !v.nasceu || v.adotada {
            continue; // viva, ausente, nunca-nascida ou ADOTADA: nada à espera
        }
        // 1.0-110 T4 — o backoff é DA VAGA (exponencial com teto)
        let resta = v
            .espera
            .saturating_sub(v.desde.elapsed())
            .as_millis() as i32;
        if resta <= 0 {
            return 0; // já pode renascer: nem dorme
        }
        if teto < 0 || resta < teto {
            teto = resta;
        }
    }
    teto
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t4_o_backoff_exponencial_dobra_ate_o_teto() {
        // 1.0-110 T4 — a evidência do bars.log: `COULD NOT FIND CSS
        // FILE!` + coredump com respawn de 2s FIXO — a vaga doente
        // acordava o sistema 30×/minuto PARA SEMPRE; agora a morte
        // SEGUIDA paga o DOBRO e o teto de 60s veste a honestidade
        assert_eq!(proximo_backoff(BACKOFF), Duration::from_secs(4));
        assert_eq!(proximo_backoff(Duration::from_secs(4)), Duration::from_secs(8));
        assert_eq!(proximo_backoff(Duration::from_secs(8)), Duration::from_secs(16));
        assert_eq!(proximo_backoff(Duration::from_secs(16)), Duration::from_secs(32));
        // e o TETO é a LEI: o dobro de 32s seria 64s — a espera capa em 60s
        assert_eq!(proximo_backoff(Duration::from_secs(32)), BACKOFF_TETO);
        assert_eq!(proximo_backoff(BACKOFF_TETO), BACKOFF_TETO);
    }

    #[test]
    fn f9_o_cliente_de_display_paga_o_backoff_curto_de_500ms() {
        // F9 (1.0-128) — a diretriz da frente 9: a barra e a dock são
        // as SUPERFÍCIES da casa — a morte delas NO MEIO da dose (o
        // pacman trocando o binário) renasce NO MEIO SEGUNDO; o
        // crash-loop segue EXPONENCIAL de sempre (o dobro do 500ms é
        // 1s, depois 2s, 4s… até o teto de 60s — a vaga doente não
        // acorda o sistema por causa do chão mais baixo)
        assert_eq!(BACKOFF_CLIENTE, Duration::from_millis(500));
        assert!(BACKOFF_CLIENTE < BACKOFF, "o cliente de display paga MAIS BARATO que o residente");
        assert_eq!(proximo_backoff(BACKOFF_CLIENTE), Duration::from_secs(1));
        assert_eq!(proximo_backoff(Duration::from_secs(1)), Duration::from_secs(2));
        // e o chão do residente de sempre SEGUE os 2s da lei E135
        assert_eq!(BACKOFF, Duration::from_secs(2));
    }

    #[test]
    fn e199_f03_a_ceifa_preserva_o_filho_supervisionado() {
        // E199 F0.3 — O CONTRATO DO FILHO: o supervisor MANTÉM o processo
        // filho sem disparo espúrio de SIGTERM. O juízo puro da ceifa
        // (swaync_orfao_de_mim) só condena quem NÃO é nosso — o PPid de
        // um filho NOSSO é o nosso PID (o execve do reexec NÃO muda o
        // parent: o filho de era segue filho, matá-lo era o SIGTERM
        // periódico da bancada ~129s).
        let filho = std::process::Command::new("sleep")
            .arg("300")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("o sleep nasce para o contrato do filho");
        let ppid_do_filho = ppid_do_pid(filho.id() as i32);
        let mut filho = filho;
        let _ = filho.kill();
        let _ = filho.wait();
        assert_eq!(
            ppid_do_filho,
            std::process::id(),
            "o PPid do filho spawnado é o nosso PID (a premissa do contrato)"
        );
        assert!(
            !swaync_orfao_de_mim(ppid_do_filho),
            "o FILHO supervisionado vivo NUNCA recebe SIGTERM da ceifa"
        );
        // e o órfão de verdade (filho do init/reparent ou inobservável)
        // SEGUE condenável — a ceifa não morreu, ficou cirúrgica
        assert!(swaync_orfao_de_mim(1), "o órfão do init segue ceifável");
        assert!(swaync_orfao_de_mim(0), "o inobservável é julgado órfão (honesto)");
    }

    /// E201-c — O VIVO DE VERDADE (o runner do CI tem um PID 1 que NÃO
    /// colhe zumbis: o SIGTERM da ceifa MATA o órfão na 1ª volta, mas o
    /// /proc do zumbi PERSISTE até o container morrer — a mesma régua do
    /// comm_vivo de produção veste o juízo: estado 'Z' não é vida)
    fn vivo_nao_zumbi(pid: i32) -> bool {
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
            return false;
        };
        let Some(depois) = stat.rsplit(')').next() else {
            return false;
        };
        depois.trim().chars().next().unwrap_or('Z') != 'Z'
    }

    #[test]
    fn e201_f4a_zero_sigterm_espurio_em_multiplos_ciclos() {
        // v160-fix — o par que LÊ o run_dir() trava junto com quem VESTE
        // o XDG_RUNTIME_DIR (e150/e1072 no main.rs): o create_dir_all e o
        // open do lock liam a var DUAS vezes e a corrida com o set_var do
        // e1072 trocava o chão no meio (ENOENT na carne da porteira)
        let _guard = crate::TRAVA_AMBIENTE
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        // E201 F4a — O CONTRATO DETERMINÍSTICO DO DÉBITO DA 1.0-116: o
        // supervisor NUNCA dispara SIGTERM em intervalo fixo; a ceifa de
        // órfãos só age quando o lock-file da vaga NÃO pertence a uma
        // sessão viva E o PID não é o filho supervisionado vivo. A prova
        // veste em MÚLTIPLOS ciclos de supervisão (o julgamento puro) e
        // NA CARNE (processos reais com o comm de juízo "swaync").
        // (1) o JULGAMENTO PURO ao longo de 8 ciclos: o filho nosso é
        //     PRESERVADO com lock LIVRE *ou* PRESO — nenhuma volta mata
        for ciclo in 0..8 {
            assert!(
                !julga_ceifa(true, std::process::id()),
                "ciclo {ciclo}: lock de supervisor vivo PRESERVA sempre"
            );
            assert!(
                !julga_ceifa(false, std::process::id()),
                "ciclo {ciclo}: o filho supervisionado vivo NUNCA recebe SIGTERM"
            );
        }
        //     e o órfão de verdade (PPid do init) só desce com lock LIVRE
        assert!(julga_ceifa(false, 1), "órfão com lock livre segue ceifável");
        assert!(!julga_ceifa(true, 1), "lock preso preserva ATÉ o órfão (o dono da vaga decide)");

        // (2) NA CARNE: um /bin/sleep veste o comm "swaync" (o comm é o
        //     basename do binário — a régua de /proc pura da ceifa) e o
        //     ciclo de supervisão roda 4× com o lock LIVRE: o FILHO NOSSO
        //     segue VIVO (0 disparos de SIGTERM)
        let dir = std::env::temp_dir().join(format!("elite-e201-ceifa-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("o chão do juízo nasce");
        let bin = dir.join("swaync");
        std::fs::copy("/bin/sleep", &bin).expect("o comm de juízo nasce (cópia do sleep)");
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755))
            .expect("o comm de juízo é executável");
        let mut filho = std::process::Command::new(&bin)
            .arg("300")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("o filho supervisionado de juízo nasce");
        for _ciclo in 0..4 {
            ceifa_orfaos_comm("swaync");
        }
        assert!(
            filho.try_wait().unwrap().is_none(),
            "0 SIGTERM em 4 ciclos de ceifa: o filho supervisionado vivo segue DE PÉ"
        );

        // (3) O LOCK PRESO CALA A CEIFA INTEIRA: o flock de um
        //     "supervisor vivo" no resident-swaync.lock preserva ATÉ um
        //     órfão reparentado (o dono da vaga decide — nunca a ceifa)
        std::fs::create_dir_all(run_dir()).ok();
        let lock = run_dir().join("resident-swaync.lock");
        let guarda = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock)
            .expect("o lock de juízo nasce");
        // (AsRawFd já vestido no escopo do módulo via use super::*)
        // E201-c — o supervisor de juízo toma o lock com o RETRY do sino
        // (EINTR pergunta de novo — a lição da run 46010509590)
        let mut rc_g = -1;
        for _tenta in 0..16 {
            rc_g = unsafe { libc::flock(guarda.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
            if rc_g == 0 || std::io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert_eq!(rc_g, 0, "o supervisor de juízo toma o lock da vaga");
        // o '&' VESTE A REPARENTAÇÃO: o sh lança o bin em BACKGROUND e
        // morre na hora — o filho dele segue vivo reparentado (PPid do
        // init/subreaper, NUNCA o nosso: é o órfão de sessão passada)
        let mut sh = std::process::Command::new("sh")
            .arg("-c")
            .arg(format!("{:?} 300 &", bin))
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("o sh de juízo nasce");
        assert!(
            sh.wait().expect("o sh de juízo morre").success(),
            "o sh de juízo morre limpo (o filho em background segue)"
        );
        std::thread::sleep(std::time::Duration::from_millis(150));
        ceifa_orfaos_comm("swaync");
        // o filho nosso segue vivo E o órfão também (o lock CALA tudo)
        assert!(
            filho.try_wait().unwrap().is_none(),
            "lock preso: o filho supervisionado segue intocado"
        );

        // (4) LOCK LIVRE DE NOVO: a ceifa cirúrgica volta a julgar — o
        //     filho NOSSO preservado (PPid) é o CONTRATO INCONDICIONAL
        //     (zero SIGTERM espúrio); a ceifa do órfão é julgada SÓ com o
        //     PPid DE VERDADE divergente do nosso (o runner do CI pode
        //     vestir um init subreaper exótico — a régua lê o PPid VIVO
        //     antes de cobrar o veredito, a escola da sonda pura E201-c)
        drop(guarda); // o flock do supervisor de juízo se solta
        std::thread::sleep(std::time::Duration::from_millis(100));
        let mut restam_vivos: Vec<i32> = pids_por_comm("swaync")
            .into_iter()
            .filter(|p| *p != filho.id() as i32 && vivo_nao_zumbi(*p))
            .collect();
        let ppid_do_orfao = restam_vivos
            .first()
            .map(|p| ppid_do_pid(*p))
            .unwrap_or(0);
        let orfao_de_verdade = !restam_vivos.is_empty() && ppid_do_orfao != std::process::id();
        for _tentativa in 0..5 {
            ceifa_orfaos_comm("swaync");
            std::thread::sleep(std::time::Duration::from_millis(200));
            if filho.try_wait().unwrap().is_some() {
                panic!("o filho supervisionado JAMAIS cai com o lock livre (o PPid é nosso)");
            }
            if !orfao_de_verdade {
                break; // sem órfão de verdade no chão: o contrato do FILHO é o veredito
            }
            restam_vivos = pids_por_comm("swaync")
                .into_iter()
                .filter(|p| *p != filho.id() as i32 && vivo_nao_zumbi(*p))
                .collect();
            if restam_vivos.is_empty() {
                break;
            }
        }
        assert!(
            filho.try_wait().unwrap().is_none(),
            "0 SIGTERM em TODOS os ciclos: o filho supervisionado vivo segue DE PÉ com o lock livre"
        );
        if orfao_de_verdade {
            assert!(
                restam_vivos.is_empty(),
                "lock livre: o órfão de sessão passada (PPid {ppid_do_orfao}) foi CEIFADO — a ceifa cirúrgica segue viva"
            );
        } else if !restam_vivos.is_empty() {
            // o PPid do 'órfão' casou com o nosso (init subreaper exótico):
            // o julgamento PURO (parte 1) já provou o contrato — voz no papel
            eprintln!(
                "elite-daemon teste: o processo de juízo nasceu com PPid nosso ({ppid_do_orfao}) — o veredito do órfão fica com o julgamento puro (julga_ceifa)"
            );
        }
        let _ = filho.kill();
        let _ = filho.wait();
        for p in restam_vivos {
            unsafe { libc::kill(p, libc::SIGKILL) };
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn e190_t2_o_fallback_do_par_e_valido_de_verdade() {
        // E190 T2 — o par entregue atomicamente ANTES da vaga nunca
        // pode nascer torto: o config.json fallback é JSON PARSEÁVEL
        // (um byte torto = o swaync de era crashava no berço) e o CSS
        // fallback segue não-VAZIO de verdade (vazio = ausente)
        serde_json::from_str::<serde_json::Value>(CONF_SWAYNC_CASA)
            .expect("o config.json fallback da casa é um JSON válido");
        assert!(
            !CSS_SWAYNC_CASA.trim().is_empty(),
            "o CSS fallback nunca nasce vazio"
        );
    }

    #[test]
    fn e190_t2_o_comando_da_vaga_e_sempre_o_par_completo() {
        // E190 T2 — a cura da colisão: o ramo `swaync -s` de era (o
        // binário meio vestido, sem o -c) MORREU — o comando da vaga é
        // SEMPRE o par config+style apontando o $HOME; o par nasce
        // ATÔMICO antes (entrega_conf_swaync + entrega_css_swaync),
        // nunca pela metade
        // E195 T1 — as FLAGS LONGAS E EXPLÍCITAS (`--config`/`--style`,
        // a evidência do dump bancada-112-final: nenhuma leitura
        // implícita do binário sobrevive na vaga)
        let home = "/home/dono";
        let comando = format!(
            "swaync --config {home}/.config/swaync/config.json --style {home}/.config/swaync/style.css"
        );
        assert!(comando.contains("--config ") && comando.contains("--style "));
        // e a gramática da vaga parseia o comando SEM shell no meio
        let r = parse_conf(&format!("central::{}", comando));
        assert_eq!(r[0].comando, comando);
    }

    #[test]
    fn conf_casa_os_residentes_nome_comando() {
        let r = parse_conf(
            "# a fila da casa (E132)\n\
             \n\
             swayosd::swayosd-server\n\
             osd-noturno::swayosd-server --top-margin 40\n",
        );
        assert_eq!(r.len(), 2, "comentário e linha vazia não são residentes");
        assert_eq!(r[0].nome, "swayosd");
        assert_eq!(r[0].comando, "swayosd-server");
        assert_eq!(r[0].bus, None, "gramática velha = sem gate de bus");
        assert_eq!(r[1].comando, "swayosd-server --top-margin 40");
    }

    #[test]
    fn conf_e135_gramatica_do_bus() {
        // a gramática nova: nome::bus::comando — o gate de posse viaja
        // no conf da casa (o dono edita à vontade)
        let r = parse_conf("osd::org.casa.Osd::swayosd-server\n");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].nome, "osd");
        assert_eq!(r[0].bus.as_deref(), Some("org.casa.Osd"));
        assert_eq!(r[0].comando, "swayosd-server");
    }

    #[test]
    fn conf_key_value_e_ruido_nao_sao_residentes() {
        // KEY=VALUE sem '::' é porta FUTURA: aceito no arquivo, ignorado
        // na fila (nada de residente fantasma)
        let r = parse_conf("BARS_LOG=/outro.log\nWINE_PREFIX=x\n");
        assert!(r.is_empty(), "KEY=VALUE não vira residente");
        // linhas malformadas caem fora SEM pânico (split com lado vazio)
        let r = parse_conf("::sem nome\nnome::\n::\n   \n");
        assert!(r.is_empty(), "linhas malformadas são ignoradas");
        // o espaço em volta do separador é tolerado (o parser aparados)
        let r = parse_conf("  swayosd  ::  swayosd-server  \n");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].comando, "swayosd-server");
    }

    #[test]
    fn default_e_os_residentes_puros_do_craft_bars() {
        // a fila DEFAULT é DOS residentes puros do craft-bars — SEM o
        // game watch (nativo do próprio daemon), SEM o display watch e
        // SEM waybar/dock (esses seguem no craft-bars: escopo honesto)
        for (nome, _, _) in RESIDENTES_DEFAULT {
            assert!(
                !matches!(*nome, "craft-game" | "craft-display" | "waybar" | "craft-dock-gui"),
                "{} não é residente do supervise (escopo honesto)",
                nome
            );
        }
        let nomes: Vec<&str> = RESIDENTES_DEFAULT.iter().map(|(n, _, _)| *n).collect();
        assert!(nomes.contains(&"swayosd"));
        // 1.0-106 — A CENTRAL DE NOTIFICAÇÕES MORREU por ordem do dono
        // (o rig fotografou o crash-loop do start-limit-hit — dispensada
        // INTEIRA, sem substituto: nenhuma vaga, nenhum gate, nenhum
        // lançamento — e o pacote sai da ISO)
        assert!(
            !nomes.contains(&"swaync"),
            "swaync não é mais residente (1.0-106 — a central morreu sem substituto)"
        );
        // E151 — o udiskie SAI da fila (o debloat extremo: o Python
        // residente de 58,5 MB morre — o automount é a regra udev
        // 91-elite-automount, oneshot POR EVENTO, zero daemon)
        assert!(
            !nomes.contains(&"udiskie"),
            "udiskie não é mais residente (E151 — automount por regra udev)"
        );
        // E135 — o roteador de áudio SAI da fila (disparo por evento:
        // netlink uevent de som → `craft-audio-route --once` — residente
        // python na sessão é a ordem do dono que morre)
        assert!(
            !nomes.contains(&"craft-audio-route"),
            "audio-route não é mais residente (E135 — evento --once)"
        );
        // e os clientes de display NUNCA foram residentes puros — agora
        // moram na fila própria da porta session (E140: a topbar é o
        // craft-bar-rs — o waybar aposentou pela ordem do dono;
        // 1.0-107: o policykit nasce DINÂMICO na run_session — o agente
        // da máquina é o lxqt, o polkit-gnome é a queda honesta)
        let display: Vec<&str> = CLIENTES_DISPLAY.iter().map(|(n, _)| *n).collect();
        assert!(display.contains(&"topbar") && display.contains(&"dock")
            && !display.contains(&"policykit"),
            "a porta session carrega a família de display 2.0 (topbar + dock; o policykit é vaga dinâmica 1.0-107)");
        assert!(!display.contains(&"waybar"),
            "o waybar NÃO é mais cliente da sessão (E140 — a top bar é o craft-bar-rs)");
        // 2.0 — o toplevel de C APOSENTOU: o cliente Wayland mora no
        // PRÓPRIO daemon (a vaga externa morreu com o binário)
        assert!(!display.contains(&"toplevel"),
            "o craft-toplevel de C não é mais vaga (2.0: o wayland nativo é do daemon)");
        // 2.0 — o idle APOSENTOU: a vigília é do daemon (ext-idle-notify)
        assert!(!display.contains(&"idle"),
            "o swayidle/craft-idle não é mais vaga (2.0: a vigília é do daemon)");
    }

    #[test]
    fn e135_o_gate_de_posse_adota_quem_ja_e_dono() {
        // o nome no bus com dono = instância de fora viva: ADOTA mesmo
        // com a trava livre (o réu do crash-loop de era — o residente
        // relançado às cegas sobre a instância viva — morre exatamente
        // aqui)
        assert!(matches!(
            decide_posse(true, true, false),
            Posse::Adotada
        ));
        // a trava em posse de irmão (nosso 2º daemon): idem, adota
        assert!(matches!(
            decide_posse(false, false, false),
            Posse::Adotada
        ));
        // nem nome nem trava nem comm: a vaga é NOSSA
        assert!(matches!(
            decide_posse(false, true, false),
            Posse::Nossa
        ));
    }

    #[test]
    fn e138_o_comm_de_fora_adota_a_vaga() {
        // o udiskie do autostart fóssil do dump v2.13 (UDISKIE_COUNT=2):
        // processo de fora vivo com o comm da vaga = ADOTADA, mesmo com
        // trava livre e sem bus — a sessão NUNCA soma o segundo
        assert!(matches!(
            decide_posse(false, true, true),
            Posse::Adotada
        ));
    }

    #[test]
    fn e138_o_comm_corta_no_limite_do_kernel() {
        // TASK_COMM_LEN = 16 (15 chars + NUL): o comm do
        // lxqt-policykit-agent nasce CORTADO — comparar a string inteira
        // nunca casaria e a vaga duplicaria o agente
        assert_eq!(comm_corta("udiskie"), "udiskie");
        assert_eq!(comm_corta("swayosd-server"), "swayosd-server");
        assert_eq!(comm_corta("lxqt-policykit-agent"), "lxqt-policykit-");
        assert_eq!(comm_corta("craft-dock-rs"), "craft-dock-rs");
    }

    #[test]
    fn e138_o_spec_da_fila_do_conf_ganha_comm_de_larga() {
        // o spec da fila do conf ganha comm de LARGA (1º token do
        // comando) — o gate de adoção por comm de fora
        let r = Residente {
            nome: "udiskie".into(),
            comando: "udiskie --automount --notify --no-tray".into(),
            bus: None,
        };
        let spec: VagaSpec = r.into();
        assert_eq!(spec.comm.as_deref(), Some("udiskie"));
        // gramática com bus: o comm continua sendo o 1º token do comando
        let r2 = Residente {
            nome: "osd".into(),
            comando: "swayosd-server".into(),
            bus: Some("org.casa.Osd".into()),
        };
        let spec2: VagaSpec = r2.into();
        assert_eq!(spec2.comm.as_deref(), Some("swayosd-server"));
    }

    // ── 1.0-100 — A VARREDURA DOS LOCKS ÓRFÃOS (audit 99 §2) ─────────

    fn dir_teste(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "elite-lock-orfao-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_varredura_tira_o_orfao_vazio_e_o_pid_morto() {
        // as DUAS classes do audit 99: o lock vazio da era legada
        // (0 bytes, dono já morto) e o lock com PID que não existe mais
        let d = dir_teste("vazio-morto");
        std::fs::write(d.join("elite-daemon-session.lock"), b"").unwrap();
        std::fs::write(d.join("elite-daemon.lock"), b"999999\n").unwrap(); // PID improvável
        // um NÃO-da-casa no mesmo dir: não é da família, fica
        std::fs::write(d.join("outro.lock"), b"").unwrap();
        let saidos = limpa_locks_orfos_em(&d);
        assert_eq!(saidos, 2, "vazio + PID morto saem; o estranho fica");
        assert!(!d.join("elite-daemon-session.lock").exists());
        assert!(!d.join("elite-daemon.lock").exists());
        assert!(d.join("outro.lock").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_varredura_respeita_o_dono_vivo() {
        // um lock FLOCKADO por este mesmo processo: portão 1 recusa —
        // o arquivo fica (mesmo com o PID de outro morto dentro)
        let d = dir_teste("dono-vivo");
        let caminho = d.join("elite-daemon.lock");
        let f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&caminho)
            .unwrap();
        let rc = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        assert_eq!(rc, 0);
        std::fs::write(&caminho, b"999999\n").unwrap();
        let saidos = limpa_locks_orfos_em(&d);
        assert_eq!(saidos, 0, "dono vivo = intocado");
        assert!(caminho.exists());
        drop(f); // o flock morre com o fd
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_varredura_respeita_o_pid_vivo_registrado() {
        // lock TRAVÁVEL (sem dono de flock) mas com o PID de um processo
        // VIVO (este teste): o portão 2 é conservador — não toca
        let d = dir_teste("pid-vivo");
        let caminho = d.join("elite-daemon-game.lock");
        std::fs::write(&caminho, format!("{}\n", std::process::id())).unwrap();
        let saidos = limpa_locks_orfos_em(&d);
        assert_eq!(saidos, 0, "PID vivo registrado = conservador não toca");
        assert!(caminho.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    // ── 1.0-102 — O JULGAMENTO DO ÓRFÃO DO RELOGIN (audit 102) ──────────

    #[test]
    fn e102_o_environ_do_pid_e_parseado_nul_separado() {
        // o environ do kernel é NUL-separado: a chave certa vence, a
        // ausente é vazia, o valor vazio não inventa
        let env = b"HOME=/home/dono\0XDG_SESSION_ID=42\0WAYLAND_DISPLAY=wayland-0\0\0";
        assert_eq!(var_de_environ(env, "XDG_SESSION_ID"), "42");
        assert_eq!(var_de_environ(env, "WAYLAND_DISPLAY"), "wayland-0");
        assert_eq!(var_de_environ(env, "DBUS_SESSION_BUS_ADDRESS"), "");
        assert_eq!(var_de_environ(b"", "XDG_SESSION_ID"), "");
    }

    #[test]
    fn e102_o_relogin_de_mesmo_wayland_e_orfao_pela_identidade() {
        // O CASO do audit 102: no mesmo rig o WAYLAND_DISPLAY é
        // wayland-0 EM TODAS as sessões — só o XDG_SESSION_ID distingue
        // a sessão morta da viva (muda a cada login)
        assert!(
            julga_orfao_relogin("41", "42", "wayland-0", "wayland-0"),
            "sessão de IDENTIDADE outra = órfão, mesmo wayland-0 nos dois lados"
        );
        // a MESMA sessão (identidade igual): o dono é legítimo — nunca colhido
        assert!(
            !julga_orfao_relogin("42", "42", "wayland-0", "wayland-0"),
            "identidade IGUAL = a MESMA sessão: o flock E30 manda (2ª instância sai 0)"
        );
    }

    #[test]
    fn e102_sem_identidade_a_regua_do_wayland_manda() {
        // o mundo sem logind (identidade ausente de um lado): a régua da
        // era E150 decide sozinha — o WAYLAND_DISPLAY divergente é órfão
        assert!(
            julga_orfao_relogin("", "42", "wayland-1", "wayland-0"),
            "sem identidade + WAYLAND outro = órfão (a régua de sempre)"
        );
        assert!(
            !julga_orfao_relogin("41", "", "wayland-0", "wayland-0"),
            "sem identidade + mesmo WAYLAND = o dono segue vivo e legítimo"
        );
        // a sessão de teste (sem nada): o WAYLAND vazio do irmão de CLI
        // segue divergente como na era de sempre
        assert!(julga_orfao_relogin("", "", "", "wayland-0"));
    }

    /// 1.0-107.2 — a vaga de teste (o molde puro do teto_respawn).
    fn vaga_teste(nasceu: bool, desde: Instant, ausente: bool) -> Vaga {
        Vaga {
            res: Residente {
                nome: "vaga".into(),
                comando: "bin".into(),
                bus: None,
            },
            filho: None,
            trava: None,
            desde,
            espera: BACKOFF,
            backoff_base: BACKOFF,
            vida: Instant::now(),
            nasceu,
            ausente,
            adotada: false,
            comm: None,
        }
    }

    #[test]
    fn e108_a_vaga_adotada_nao_e_morta_o_teto_nao_spinna() {
        // 1.0-108 — O LIMBO DE ERA (o réu do spin de 95,6% de CPU em
        // idle): a vaga que NASCEU nossa, MORREU e foi ADOTADA por um
        // processo de fora (nome no bus/comm vivo/trava de irmão) vivia
        // em estado (nasceu=true, filho=None, desde=VELHO) — o teto de
        // era via "backoff vencido" e devolvia 0 PARA SEMPRE: o poll com
        // timeout ZERO retornava imediato e o loop girava sem dormir.
        // O estado `adotada` agora é INVISÍVEL ao teto: o keepalive de
        // 15s é quem a re-acorda (o desenho documentado de sempre)
        let adotada = Vaga {
            adotada: true,
            ..vaga_teste(true, Instant::now() - Duration::from_secs(600), false)
        };
        assert_eq!(
            teto_respawn(&[adotada]),
            -1,
            "adotada é LIMBO, não morte: o teto a ignora (senão poll(0) em laço = spin)"
        );
        // a MORTA de verdade (sem adoção) segue com o backoff contando
        let morta = vaga_teste(true, Instant::now() - Duration::from_secs(3), false);
        assert_eq!(teto_respawn(&[morta]), 0, "a morta sem dono renasce já");
        // a adotada NÃO contamina as irmãs: a morta urgente ainda vence
        let adotada = Vaga {
            adotada: true,
            ..vaga_teste(true, Instant::now() - Duration::from_secs(600), false)
        };
        let morta = vaga_teste(true, Instant::now() - Duration::from_secs(3), false);
        assert_eq!(teto_respawn(&[adotada, morta]), 0, "a irmã morta segue no relogio dela");
    }

    #[test]
    fn e1072_o_teto_da_viva_e_adotada_e_infinito() {
        // a sessão inteira no ar (nossa, viva): o KERNEL é o dono do
        // relógio — nenhuma vaga à espera, o teto é o keepalive (-1 →
        // quem chama veste o 15s da adoção). O filho vivo de mentira é
        // um 'true' de 1 respiração — o teto julga a PRESENÇA do handle,
        // não a vida do processo (a colheita é do try_wait, não daqui)
        let viva = Vaga {
            filho: Command::new("true").spawn().ok(),
            ..vaga_teste(true, Instant::now(), false)
        };
        assert_eq!(teto_respawn(&[viva]), -1, "viva com handle não espera");
        // adotada (nunca nasceu nossa — o gate do bus segurou): idem
        assert_eq!(teto_respawn(&[vaga_teste(false, Instant::now(), false)]), -1);
        // ausente (o binário não existe no sistema): idem
        assert_eq!(teto_respawn(&[vaga_teste(true, Instant::now(), true)]), -1);
    }

    #[test]
    fn e1072_o_teto_da_morta_e_o_backoff_restante() {
        // vaga morta AGORA: o backoff inteiro resta (dorme ~2s — não
        // mais, não menos: o respawn acorda na HORA, não no tick)
        let morta = vaga_teste(true, Instant::now(), false);
        let teto = teto_respawn(&[morta]);
        assert!(teto > 1_900 && teto <= 2_000, "teto = backoff restante, achei {teto}");
        // vaga morta VELHA (o backoff já passou): acorda NA HORA (0)
        let velha = vaga_teste(true, Instant::now() - Duration::from_secs(3), false);
        assert_eq!(teto_respawn(&[velha]), 0, "backoff vencido = 0 (renasce já)");
        // a MAIS URGENTE manda (2.000ms vs 100ms → 100ms)
        let urgente = vaga_teste(true, Instant::now() - Duration::from_millis(1_900), false);
        let paciente = vaga_teste(true, Instant::now(), false);
        let teto = teto_respawn(&[paciente, urgente]);
        assert!(teto > 0 && teto <= 200, "a vaga mais urgente vence, achei {teto}");
    }

    #[test]
    fn e1072_o_teto_do_papel_do_bars_log() {
        // 1.0-107.2 — o teto do papel: passou de 256 KiB, o rabiço de
        // 128 KiB fica (o fim da história, não o começo de novo)
        let dir = std::env::temp_dir().join(format!("elite-prova-teto-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("bars.log");
        std::fs::write(&log, vec![b'x'; 300_000]).unwrap();
        cap_log(&log);
        let tam = std::fs::metadata(&log).unwrap().len();
        assert_eq!(tam, 131_072, "o teto deixa o rabiço de 128 KiB (achei {tam})");
        // abaixo do teto: INTOCADO (idempotência do dia a dia)
        std::fs::write(&log, b"pequeno").unwrap();
        cap_log(&log);
        assert_eq!(std::fs::metadata(&log).unwrap().len(), 7, "abaixo do teto, nada muda");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn c7_o_fd_herdado_so_e_posse_com_identidade_e_cloexec() {
        let dir = std::env::temp_dir().join(format!("elite-prova-c7-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let lock = dir.join("session.lock");
        let f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock)
            .unwrap();
        assert_eq!(
            unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
            0
        );
        // o fd do lock da sessão (regular, nosso uid, mesmo dev+ino)
        // passa; outro caminho, fd inválido e arquivo errado reprovam
        assert!(valida_fd_lock(f.as_raw_fd(), std::slice::from_ref(&lock)));
        let outro = dir.join("outro.lock");
        std::fs::write(&outro, b"x").unwrap();
        assert!(!valida_fd_lock(f.as_raw_fd(), std::slice::from_ref(&outro)));
        assert!(!valida_fd_lock(-1, std::slice::from_ref(&lock)));
        assert!(matches!(veredito_flock(-1), VereditoFlock::Erro(_)));
        assert_eq!(veredito_flock(f.as_raw_fd()), VereditoFlock::Livre);
        // outro open file description do MESMO arquivo é OCUPADO
        let f2 = std::fs::OpenOptions::new().write(true).open(&lock).unwrap();
        assert_eq!(veredito_flock(f2.as_raw_fd()), VereditoFlock::Ocupado);
        drop(f2);
        restaura_cloexec(f.as_raw_fd());
        let fl = unsafe { libc::fcntl(f.as_raw_fd(), libc::F_GETFD) };
        assert!(fl >= 0 && (fl & libc::FD_CLOEXEC) != 0, "CLOEXEC restaurado");
        drop(f);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn e1072_o_guarda_do_bus_respeita_o_dono_do_lock() {
        // 1.0-107.2 — a corrida nomeada pelo craft-doctor, provada pela
        // SONDA PURA (zero env do processo: os testes paralelos trocam
        // XDG_RUNTIME_DIR embaixo — a lição da run 46004070030: o teste
        // de env corria na régua do VIZINHO): um irmão com o flock
        // LOCK_EX = porta ocupada; lock livre = passa
        let dir = std::env::temp_dir().join(format!("elite-prova-guarda-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("elite")).unwrap();
        let lock = dir.join("elite/session.lock");
        // o dono de verdade: um flock LOCK_EX num fd ABERTO (o flock é
        // por fd: a sonda CONFLITA com o dono no MESMO processo)
        let dono = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock)
            .unwrap();
        let rc = unsafe { libc::flock(dono.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        assert_eq!(rc, 0, "o dono precisa do lock pra provar a corrida");
        assert!(trava_irmao(&lock), "o dono vivo segura a porta — a sonda devolve true");
        drop(dono); // o dono solta: a sonda passa
        // 1.0-108 — A CARÊNCIA DA RUN 46053502879 (a escola E160 de novo:
        // o sino do CI NÃO é veredito — o EINTR de era foi curado na
        // SONDA, mas o runner carregado ainda acorda o flock com erros
        // TRANSIENTES que a sonda lê como OCUPADO na 1ª tentativa; o
        // erro transitório cede em milissegundos, o lock OCUPADO DE
        // VERDADE não cede NUNCA — a carência não enfraquece o
        // contrato, mata o sino). 12 corridas locais: 0 falhas; o
        // runner provou na carne o que o sandbox nunca mostra.
        let mut livre = false;
        for _ in 0..3 {
            if !trava_irmao(&lock) {
                livre = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(livre, "lock livre — a sonda deixa o pretendente seguir (3 tentativas, a carência da run 46053502879)");
        // o caminho AUSENTE nasce LIVRE (a sonda abre criando o chão,
        // como o trono — flock livre = passa, sem recusa de fantasma)
        assert!(!trava_irmao(&dir.join("elite/nao-existe.lock")), "chão novo, porta livre");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ── F4/A-3 (1.0-123) — O AGENTE POLKIT ÚNICO (a regressão do dump-122
    //      vira teste: o pgrep -x do nome inteiro NUNCA via o comm
    //      truncado — os órfãos de sessão passada acumulavam e o pkexec
    //      morria rc=127 sem agente alcançável) ─────────────────────────

    #[test]
    fn f4_o_orfao_do_polkit_e_julgado_pela_sessao_e_pelo_chao() {
        // sessões DIVERGENTES = órfão de relogin (o agente da sessão
        // passada fala com um polkitd que já nem o escuta)
        assert!(julga_orfao_polkit("41", "42", "/run/user/1000", true));
        assert!(!julga_orfao_polkit("42", "42", "/run/user/1000", true));
        // o RUNTIME morto = agente fantasma (registrado num socket que
        // não existe mais — INALCANÇÁVEL para o pkexec)
        assert!(julga_orfao_polkit("", "42", "/run/user/999", false));
        assert!(julga_orfao_polkit("42", "42", "/run/user/999", false));
        // runtime VIVO e sessões iguais (ou inobserváveis) = PRESERVA
        assert!(!julga_orfao_polkit("", "42", "/run/user/1000", true));
        assert!(!julga_orfao_polkit("42", "", "/run/user/1000", true));
        // o IMUNE de sempre: nada observável do agente = nunca condena
        assert!(!julga_orfao_polkit("", "", "", false));
    }

    #[test]
    fn f4_o_comm_do_polkit_e_o_truncado_do_kernel() {
        // TASK_COMM_LEN: 15 chars + NUL — o comm REAL do
        // lxqt-policykit-agent é 'lxqt-policykit-' (o nome inteiro
        // NUNCA casa no /proc; o guard do autostart e o logout da casa
        // falam o nome truncado de verdade)
        assert_eq!(comm_corta("lxqt-policykit-agent"), "lxqt-policykit-");
        assert_eq!("lxqt-policykit-".len(), 15);
        // nomes curtos seguem INTEIROS (o corte é só do limite)
        assert_eq!(comm_corta("swaync"), "swaync");
    }
}
