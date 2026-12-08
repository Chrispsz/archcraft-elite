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
//   ✗ o MENU do direito E74 (craft-menu/fuzzel): o direito é o verbo
//     DIRETO "nova sessão" da gramática v2.10.10 — sem menu nesta v1;
//   ✗ o FALLBACK wlrctl (daemon morto = /proc + wlrctl com as 3
//     formas canônicas): a dock Rust fala o bus.sock do elite-daemon —
//     sem daemon os verbos de foco/fecho ficam sem rede NESTA v1;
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
// 1.0-103 — A AUDITORIA BYTE A BYTE: o stub sem-gui NÃO carrega o núcleo
// (o binário honesto de exit 1 não tem os módulos — zero dead_code no
// alvo; os módulos existem para o TESTE (cfg(test)) e para a GUI de
// verdade (feature "gui") — a lei do degrau sem um allow na casa)
#[cfg(any(test, feature = "gui"))]
mod icons;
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

// ── F17 (1.0-136) — O ARRASTE BLINDADO ─────────────────────────────────
//      (a raiz do SIGABRT do rig 1.0-135: o coredump de 20:05:42 — o
//      craft-dock-rs morto por abort DENTRO de um closure de sinal do
//      GTK, no meio do arraste de um ícone; com panic="abort" (E151) o
//      pânico em produção É o signal 6 do core. O réu: o modo de
//      arraste guarda o ÍNDICE do pin puxado — e o índice é um
//      endereço VOLÁTIL: o vigia inotify do papel, o SIGUSR2 do
//      craft-pin e a remontagem diff-guard podem TROCAR a Vec dos
//      pins SOB a mão do dono (conjunto menor ou diferente — o
//      `pin morto podado` do dump-total-135 é a prova viva), e o
//      `Vec::remove(alvo)` com o alvo velho é o pânico fora dos
//      trilhos. A cura é DUPLA e PURA: todo juízo de índice do
//      caminho do arraste passa pela guarda de limites + identidade
//      (o botão armado tem que CONTINUAR sendo o pin do slot —
//      remontou, o arraste desarma LIMPO com log, nunca aborta), e a
//      remontagem CANCELA o arraste aberto ANTES de trocar os
//      widgets — nenhum estado de gesto sobrevive aos widgets que
//      já não existem).

/// F17 — A GUARDA DE LIMITES do índice do arraste (o contrato puro:
/// `alvo` só é um endereço vivo enquanto morar DENTRO da Vec atual
/// dos pins; fora dela o arraste desarma — o pânico de `Vec::remove`
/// fora dos limites, que com panic="abort" vestia o SIGABRT do core
/// do rig, não tem mais onde nascer).
pub fn arraste_valido(alvo: usize, n_pins: usize) -> bool {
    alvo < n_pins
}

/// F17 — O SLOT MAIS PRÓXIMO (o juízo puro do motion do arraste: o
/// pin cujo CENTRO está mais perto do `x`; `None` quando a pílula tem
/// menos de 2 pins, quando o vencedor é o PRÓPRIO slot atual (nada a
/// trocar) ou quando o `atual` já não é endereço vivo — o motion
/// cala, o abort de era não tem réu).
pub fn slot_mais_proximo(centros: &[(usize, f64)], x: f64, atual: usize) -> Option<usize> {
    if centros.len() < 2 || !arraste_valido(atual, centros.len()) {
        return None;
    }
    let mut melhor = atual;
    let mut melhor_d = f64::INFINITY;
    for (i, c) in centros {
        let d = (c - x).abs();
        if d < melhor_d {
            melhor_d = d;
            melhor = *i;
        }
    }
    (melhor != atual).then_some(melhor)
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

    // ── F17 (1.0-136) — o arraste blindado (a raiz do SIGABRT) ──

    #[test]
    fn f17_o_indice_velho_da_remontagem_nao_e_endereco_vivo() {
        // o cenário do core de 20:05: o arraste armou no slot 3 de uma
        // pílula de 4 pins e a remontagem (vigia/SIGUSR2) devolveu 2
        // (o `pin morto podado` do dump-total-135 é a prova viva)
        assert!(arraste_valido(3, 4), "o slot 3 na pílula de 4 é vivo");
        assert!(!arraste_valido(3, 2), "o slot 3 na pílula de 2 é o endereço morto de era (o pânico do Vec::remove)");
        assert!(!arraste_valido(0, 0), "pílula vazia: nenhum endereço");
        assert!(arraste_valido(0, 1), "o único pin é endereço vivo");
    }

    #[test]
    fn f17_o_slot_mais_proximo_calada_e_devolve_so_a_troca_real() {
        let centros = [(0usize, 24.0), (1, 72.0), (2, 120.0)];
        // o ponteiro no território do slot 2: nada a trocar
        assert_eq!(slot_mais_proximo(&centros, 118.0, 2), None, "o vencedor é o próprio slot — None");
        // o ponteiro puxado até o território do slot 0: a troca veste
        assert_eq!(slot_mais_proximo(&centros, 20.0, 2), Some(0));
        // a fronteira exata (24↔72, x=48) é EMPATE: o argmin estrito
        // CONSERVA o slot atual — zero jitter na fronteira
        assert_eq!(slot_mais_proximo(&centros, 48.0, 0), None, "empate na fronteira conserva o atual");
        // pílula de UM pin: ninguém com quem trocar (o guarda de <2 de era)
        assert_eq!(slot_mais_proximo(&[(0, 50.0)], 10.0, 0), None);
        // o atual VELHO (fora dos limites da lista nova): o motion cala
        // — o julgamento não nasce com endereço morto
        assert_eq!(slot_mais_proximo(&centros, 20.0, 7), None, "o atual fora da lista é a remontagem sob a mão");
        assert_eq!(slot_mais_proximo(&[], 20.0, 0), None, "lista vazia: silêncio");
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
