// ═════════════════════════════════════════════════════════════════════════
// craft-portal-chooser (F33 · 1.0-153) — O SELETOR NATIVO DO PORTAL DE TELA
// ═════════════════════════════════════════════════════════════════════════
// A ferida que esta frente cura: o xdg-desktop-portal-wlr, sem chooser
// configurado, cai no seletor CRU de fábrica (a janela pálida
// "Select a source to share:" — sem pele, sem filtro, sem cara de
// casa) e o fuzzel de era cobria o buraco como efeito colateral de
// uma dependência inteira de launcher. F33 APOSENTA o fuzzel da casa
// INTEIRA (pacote, skel, dumps, gates — ver o dossiê da frente) e o
// seletor de tela nasce NATIVO AQUI: um binário Rust GTK4 +
// gtk4-layer-shell que veste a folha mestra da casa (elite-core::
// THEME_CSS), fala o protocolo chooser_type=default do portal e
// ainda EMPURRA a gravação de tela/janela (gpu-screen-recorder)
// para DENTRO da mesma janela — o pedido de compartilhamento e o
// botão de gravar são o MESMO gesto do dono.
//
// O PROTOCOLO (chooser_type=default do xdg-desktop-portal-wlr):
// o portal roda o chooser_cmd com a lista na STDIN — uma linha
// "Monitor: <nome>" por monitor conectado e "Window: <título>" por
// janela aberta — fecha a stdin e LÊ a stdout: a linha ESCOLHIDA
// deve voltar VERBATIM (byte a byte — o portal casa a resposta com
// a lista que ele mesmo escreveu); stdout vazia + exit 1 é o
// cancelar honesto (o Esc, o clique fora, a janela fechada).
//
// A ARQUITETURA DO SANDBOX (a lei do degrau da casa): a lógica PURA
// (o parser da stdin, o filtro, o argv do gravador, o pidfile, a
// pasta de destino) é std-only e testa em QUALQUER lugar; a janela
// GTK mora no ui.rs atrás da feature "gui" (o MESMO desenho do
// craft-dock-rs/craft-pick — o CI do pacote liga a gui com o
// pkg-config gtk4; o CI local prova os contratos sem biblioteca
// gráfica nenhuma).
// ═════════════════════════════════════════════════════════════════════════

#[cfg(feature = "gui")]
mod ui;

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};

/// A identidade do papel (o --help e o craft-help leem DAQUI — uma
/// verdade só, a gramática da suíte 35-ajuda).
pub const USO: &str = "uso: craft-portal-chooser [--record screen|window|stop | --help | --version]\n\
     \x20 — o seletor NATIVO do portal de tela (F33: o fuzzel de era\n\
     \x20 sai da casa e o chooser_type=default do xdg-desktop-portal-wlr\n\
     \x20 veste a pele Elite).\n\
     \x20 (sem argumentos) = o pedido do PORTAL: linhas Monitor:/Window:\n\
     \x20 na stdin, a linha ESCOLHIDA na stdout + exit 0; Esc/clique fora\n\
     \x20 = stdout vazia + exit 1 (o contrato do portal).\n\
     \x20 --record screen = grava a TELA inteira (gpu-screen-recorder -w\n\
     \x20 screen -f 60 -a default) em ~/Vídeos/gravacao-<data>.mp4.\n\
     \x20 --record window = grava a JANELA FOCADA no instante do clique\n\
     \x20 (gsr -w focused — a janela que tem o teclado quando o seletor\n\
     \x20 fecha; escolha o foco ANTES de chamar, o gsr julga sozinho).\n\
     \x20 --record stop   = PARA a gravação ativa (SIGINT: o gsr faz o\n\
     \x20 flush limpo do mp4) e avisa o arquivo salvo; sem gravação\n\
     \x20 ativa é o no-op honesto (voz + exit 0, nunca um chute).\n\
     \x20 -h | --help | uso  este papel · --version  a versão";

// ═════════════════════════════════════════════════════════════════════════
// O PROTOCOLO DO PORTAL — o parser da stdin (puro, testável)
// ═════════════════════════════════════════════════════════════════════════

/// UMA linha do portal transformada em item de lista: a linha
/// `original` viaja ÍNTEGRA (o portal casa a resposta byte a byte com
/// a lista que ELE escreveu — qualquer retoque na ponta é a escolha
/// perdida na cara de quem pediu o compartilhamento); o `titulo` é o
/// que o dono LÊ na janela (o id de janela de era sai da frente) e
/// `eh_monitor` decide o ícone (a escada do monitor vs. o ícone REAL
/// do app da janela).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntradaPortal {
    /// a linha VERBATIM do portal (o contrato da stdout).
    pub original: String,
    /// o rótulo que o dono lê (id/prefixo de era fora, só o nome).
    pub titulo: String,
    /// true = Monitor: (uma tela física); false = Window: (um app).
    pub eh_monitor: bool,
}

/// O que este parser ASSUME sobre a lista do portal (documentado de
/// frente — o contrato que os testes prendem): as linhas válidas
/// começam com `Monitor:` ou `Window:` (o resto é ruído ignorado —
/// o portal de versões futuras pode anexar comentários e o seletor
/// não morre por isso); o texto depois dos dois pontos é o rótulo
/// (trim de ponta); e uma linha de janela PODE nascer com um
/// prefixo de id (`123: Título`, `42 | Título`, `7 - Título` — o
/// `<digits><sep>` de um portal que numera as janelas): o token é
/// DESCASCADO para o rótulo, a linha original segue inteira.
pub fn parse_linhas_portal(entrada: &str) -> Vec<EntradaPortal> {
    let mut saida = Vec::new();
    for bruta in entrada.lines() {
        let linha = bruta.trim();
        if linha.is_empty() {
            continue; // linha vazia é o silêncio do pipe, não item
        }
        let Some((qual, resto)) = linha.split_once(':') else {
            continue; // sem os dois pontos não é linha do portal — ignora
        };
        let qual = qual.trim();
        let (eh_monitor, titulo) = if qual.eq_ignore_ascii_case("Monitor") {
            (true, resto.trim().to_string())
        } else if qual.eq_ignore_ascii_case("Window") {
            (false, tira_prefixo_de_id(resto.trim()))
        } else {
            continue; // nem Monitor nem Window: ruído tolerado
        };
        if titulo.is_empty() {
            // o título VAZIO é item legítimo (janela sem título do
            // protocolo wlr-foreign-toplevel existe — o portal escreve
            // a linha do mesmo jeito); o rótulo vira o rótulo honesto.
            saida.push(EntradaPortal {
                original: linha.to_string(),
                titulo: "(sem título)".to_string(),
                eh_monitor,
            });
            continue;
        }
        saida.push(EntradaPortal {
            original: linha.to_string(),
            titulo,
            eh_monitor,
        });
    }
    saida
}

/// O DESCASQUE do prefixo de id (a tolerância de cima): um token
/// `<digits>` na CABEÇA do rótulo seguido de espaços livres e UM
/// separador CANÔNICO (`: | - — – · » >`) — com espaço de respiro
/// dos DOIS lados — é o id de janela que o portal anexou (`"42:
/// Steam"`, `"12 | Steam"`, `"7 - Jogo"`, `"12 Steam"` — o espaço
/// sozinho TAMBÉM separa); ele sai da frente do dono e FICA na
/// linha original (o contrato da stdout é verbatim). A GUARDA do
/// título: número grudado em LETRA (`"1984o Ano"`) ou título que é
/// só o número (`"2042"`) nunca é cortado. O PREÇO documentado do
/// formato ambíguo do portal: um título que começa com número E
/// separador de era (`"2042 — O Jogo"`) perde o primeiro token — a
/// casa assume o `<digits><sep>` como assinatura de id, UM token
/// só, nunca dois seguidos.
fn tira_prefixo_de_id(rotulo: &str) -> String {
    let digitos: usize = rotulo.chars().take_while(char::is_ascii_digit).count();
    if digitos == 0 {
        return rotulo.to_string(); // não começa com dígito: título puro
    }
    let depois = &rotulo[digitos..];
    let Some(primeiro) = depois.chars().next() else {
        return rotulo.to_string(); // só dígitos: o número É o título
    };
    // a GUARDA: sem espaço nem separador colado nos dígitos, o número
    // é do TÍTULO (o "1984o" de uma edição numerada não morre)
    if primeiro != ' ' && !matches!(primeiro, ':' | '|' | '-' | '—' | '–' | '·' | '»' | '>') {
        return rotulo.to_string();
    }
    // os espaços livres DEPOIS dos dígitos…
    let mut comido = depois.trim_start_matches(' ');
    // …e UM separador canônico com os espaços que o seguem
    if let Some(sep) = comido.chars().next() {
        if matches!(sep, ':' | '|' | '-' | '—' | '–' | '·' | '»' | '>') {
            comido = comido[sep.len_utf8()..].trim_start_matches(' ');
        }
    }
    if comido.is_empty() {
        return rotulo.to_string(); // "42: " com o título faltando: não corta
    }
    comido.to_string()
}

/// O FILTRO da busca (a gramática do pick da casa): substring
/// case-insensitive — o dono digita "fire" e acha "Mozilla Firefox";
/// filtro vazio casa TUDO (a lista inteira volta — o reset honesto).
pub fn casa_filtro(texto: &str, filtro: &str) -> bool {
    let filtro = filtro.trim();
    if filtro.is_empty() {
        return true;
    }
    texto.to_lowercase().contains(&filtro.to_lowercase())
}

// ═════════════════════════════════════════════════════════════════════════
// A GRAVAÇÃO — gpu-screen-recorder (o argv, a pasta, o pidfile)
// ═════════════════════════════════════════════════════════════════════════

/// A PASTA DE GRAVAÇÃO da casa (a mesma escola do craft-shot com as
/// fotos): `Vídeos` com acento é a pasta XDG do dono brasileiro e
/// ganha a preferência SEMPRE que já existe; senão a `Videos` sem
/// acento (a que os apps gringos criam); senão a `Videos` é a
/// escolhida e QUEM GRAVA cria (o caller faz o mkdir — a função é a
/// DECISÃO pura, o efeito colateral mora no spawn).
pub fn dir_de_gravacao(base: &Path) -> PathBuf {
    let com_acento = base.join("Vídeos");
    if com_acento.is_dir() {
        return com_acento;
    }
    base.join("Videos")
}

/// O NOME DO ARQUIVO (o carimbo `gravacao-AAAAMMDD-HHMMSS.mp4` — a
/// mesma régua do craft-shot: nenhum arquivo nasce em cima do outro).
pub fn arquivo_de_gravacao(dir: &Path, carimbo: &str) -> PathBuf {
    dir.join(format!("gravacao-{carimbo}.mp4"))
}

/// O CARIMBO DE AGORA (o `date +%Y%m%d-%H%M%S` da casa — o MESMO
/// formato do craft-shot/craft-dump; sem o date no PATH o fallback é
/// o epoch em segundos: monotônico, nunca colide, só é mais feio).
pub fn carimbo_agora() -> String {
    if let Some(s) = colhe_stdout(&["date", "+%Y%m%d-%H%M%S"]) {
        if !s.trim().is_empty() {
            return s.trim().to_string();
        }
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "sem-data".into())
}

/// O ARGV EXATO do gravador (o contrato do spawn): `gpu-screen-
/// recorder -w screen|focused -f 60 -a default -o <arquivo>` — o
/// `-w screen` pega a tela inteira, o `-w focused` pega a janela
/// com o foco no instante da gravação (o gsr julga SOZINHO qual
/// janela é — por isso o --record window é honesto sobre o foco:
/// o seletor fecha e o foco volta pra quem o tinha). O áudio é o
/// device `default` do PipeWire da casa; 60 fps é a régua do jogo.
pub fn cmd_gravacao(tela: bool, arquivo: &Path) -> Vec<String> {
    let janela = if tela { "screen" } else { "focused" };
    vec![
        "gpu-screen-recorder".to_string(),
        "-w".to_string(),
        janela.to_string(),
        "-f".to_string(),
        "60".to_string(),
        "-a".to_string(),
        "default".to_string(),
        "-o".to_string(),
        arquivo.to_string_lossy().into_owned(),
    ]
}

/// O PIDFILE da gravação (`$XDG_RUNTIME_DIR/elite/gsr.pid` — o
/// tmpfs PRIVADO do dono, a mesma morada do session.lock; o /tmp é
/// o fallback legítimo do root/headless). Duas linhas: o pid do gsr
/// e o CAMINHO do arquivo em curso (quem PARA precisa avisar ONDE
/// a gravação caiu — a voz da casa).
pub fn pidfile_gravacao() -> PathBuf {
    let dir = std::env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    dir.join("elite/gsr.pid")
}

/// O pid está VIVO? (a sonda do /proc da casa — o comm não mente:
/// pid reciclado não ressuscita papel).
pub fn pid_vivo(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

/// A gravação ATIVA (o estado dos botões da janela): lê o pidfile,
/// confere o pid no /proc e devolve o CAMINHO em curso — Some(path)
/// é o "gravando… <arquivo>" no rodapé; None é o repouso (sem
/// pidfile, pid morto ou papel ilegível: o estado honesto é SEMPRE
/// derivável do chão, nunca adivinhado).
pub fn gravacao_ativa(pidfile: &Path) -> Option<String> {
    let papel = std::fs::read_to_string(pidfile).ok()?;
    let mut linhas = papel.lines();
    let pid = linhas.next()?.trim().parse::<u32>().ok()?;
    if !pid_vivo(pid) {
        return None;
    }
    let arquivo = linhas.next()?.trim().to_string();
    if arquivo.is_empty() {
        return None;
    }
    Some(arquivo)
}

/// O TOAST da casa (a MESMA gramática do craft-shot: notify-send da
/// libnotify com o app da casa no -a, o id fixo no -r — a próxima
/// SUBSTITUI, nunca empilha — e o timeout curto; melhor esforço
/// calado: sem binário ou sem central o aviso não é motivo de erro).
pub fn notifica(mensagem: &str) {
    let _ = std::process::Command::new("notify-send")
        .args([
            "-a",
            "Elite · Gravação",
            "-r",
            "7475",
            "-t",
            "2000",
            "Gravação de tela",
            mensagem,
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// A CASA do dono (a mesma tolerância do elite-core: HOME ausente
/// no ambiente de teste não derruba o papel).
pub fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/root"))
}

/// Colhe a stdout de um comando (o `colhe` do craft-dump — melhor
/// esforço: falha de spawn devolve None, nunca pânico).
fn colhe_stdout(argv: &[&str]) -> Option<String> {
    std::process::Command::new(argv[0])
        .args(&argv[1..])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// O ÍCONE REAL da janela (a escola da dock, versão pauta do
/// seletor): o NOME do .desktop mais LONGO que cabe no título da
/// janela ganha o ícone DELE — "Mozilla Firefox — Página" veste o
/// firefox, o título solto veste nada (o glifo honesto cobre). Pura
/// sobre o mapa (o teste prende o contrato); a UI varre o disco.
pub fn icone_para_titulo(titulo: &str, mapa: &[(String, String)]) -> Option<String> {
    let alvo = titulo.to_lowercase();
    let mut melhor: Option<(usize, &str)> = None;
    for (nome, icone) in mapa {
        let nome_min = nome.trim().to_lowercase();
        if nome_min.is_empty() {
            continue;
        }
        if alvo.contains(&nome_min) {
            // o nome MAIS LONGO vence (o "Firefox" genérico nunca
            // rouba o lugar do "Mozilla Firefox" específico)
            if melhor.as_ref().is_none_or(|(tam, _)| *tam < nome_min.chars().count()) {
                melhor = Some((nome_min.chars().count(), icone));
            }
        }
    }
    melhor.map(|(_, icone)| icone.to_string())
}

/// A VARREDURA dos .desktops da casa (o índice nome→ícone da dock,
/// versão pauta do seletor): as TRÊS moradas do freedesktop — o
/// ~/.local/share/applications do dono (AppImages do craft-appimage
/// e Flatpaks de usuário), o /usr/local/share/applications da casa e
/// o /usr/share/applications do sistema — lidas na ordem, o PRIMEIRO
/// casamento na frente (o dono vence o sistema). Cada .desktop
/// entrega o par (Name=, Icon=); sem Icon= o par não nasce (a escada
/// da UI cai no glifo honesto — ícone fantasma não veste).
pub fn varre_desktops_icones(home: &Path) -> Vec<(String, String)> {
    let mut saida = Vec::new();
    let moradas = [
        home.join(".local/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
        PathBuf::from("/usr/share/applications"),
    ];
    for morada in moradas {
        let Ok(entidades) = std::fs::read_dir(&morada) else {
            continue; // morada ausente é a vida normal do rig mínimo
        };
        for entidade in entidades.flatten() {
            let caminho = entidade.path();
            if caminho.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(papel) = std::fs::read_to_string(&caminho) else {
                continue;
            };
            let mut nome = None;
            let mut icone = None;
            for linha in papel.lines() {
                if let Some(resto) = linha.strip_prefix("Name=") {
                    if nome.is_none() {
                        nome = Some(resto.trim().to_string());
                    }
                } else if let Some(resto) = linha.strip_prefix("Icon=") {
                    if icone.is_none() {
                        icone = Some(resto.trim().to_string());
                    }
                }
            }
            if let (Some(nome), Some(icone)) = (nome, icone) {
                if !nome.is_empty() && !icone.is_empty() {
                    saida.push((nome, icone));
                }
            }
        }
    }
    saida
}

// ── o spawn e o stop (o efeito colateral mora AQUI, a decisão nos puros) ──

/// O SIGINT que desce no gsr (o kill(2) CRU da casa — gui) — a face
/// da gui usa o libc (o caminho canônico); a face SEM gui (o binário
/// de testes que nunca viaja) fala com o /bin/kill do procps: a
/// SEMÂNTICA é a mesma, o flush limpo do mp4 do gsr mora no sinal,
/// não no emissor.
#[cfg(feature = "gui")]
fn desce_sigint(pid: i32) {
    unsafe {
        libc::kill(pid, libc::SIGINT);
    }
}

#[cfg(not(feature = "gui"))]
fn desce_sigint(pid: i32) {
    let _ = std::process::Command::new("kill")
        .args(["-s", "INT", &pid.to_string()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// INICIA a gravação: decide a pasta (dir_de_gravacao), o nome com
/// carimbo, arma o argv (cmd_gravacao) e solta o gsr DESAPEGADO (o
/// grupo de processo PRÓPRIO via process_group(0): o gsr NÃO morre
/// com o seletor, o seletor NÃO é pai de zumbi — o spawn cai e o
/// papel do pid é a ÚNICA corda entre os dois). O pidfile nasce
/// ATÔMICO (write_atomic do elite-core: tmp+fsync+rename — o crash
/// no meio da escrita nunca deixa meio papel); se o papel falha, o
/// gsr recém-nascido é COLHIDO no mesmo fôlego (gravação sem papel é
/// gravação órfã — o dono jamais acharia o botão de parar). Recusa
/// com voz se JÁ há gravação ativa (dois gsr brigando pela GPU é a
/// receita do arquivo corrompido — o stop vem primeiro, sempre).
pub fn inicia_gravacao(tela: bool) -> Result<String, String> {
    let pidfile = pidfile_gravacao();
    if gravacao_ativa(&pidfile).is_some() {
        return Err("já há uma gravação ativa — pare-a primeiro (craft-portal-chooser --record stop)".into());
    }
    let dir = dir_de_gravacao(&home_dir());
    if std::fs::create_dir_all(&dir).is_err() {
        return Err(format!("a pasta de gravação não nasceu: {}", dir.display()));
    }
    let arquivo = arquivo_de_gravacao(&dir, &carimbo_agora());
    let argv = cmd_gravacao(tela, &arquivo);
    let filho = std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .process_group(0)
        .spawn();
    let mut filho = match filho {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err("gpu-screen-recorder ausente — sudo pacman -S gpu-screen-recorder".into());
        }
        Err(e) => return Err(format!("o gpu-screen-recorder não subiu: {e}")),
    };
    let pid = filho.id();
    // o papel ATÔMICO (pid + caminho — quem PARA precisa dos DOIS);
    // falhou o papel, o recém-nascido é colhido (nada órfão no chão)
    if elite_core::persist::write_atomic(&pidfile, format!("{pid}\n{}\n", arquivo.display()).as_bytes()).is_err() {
        let _ = filho.kill();
        return Err("o pidfile da gravação não nasceu (runtime dir ausente?)".into());
    }
    // o filho é DESAPEGADO de propósito: solta a alça SEM esperar
    // (o gsr no grupo próprio segue vivo; o /proc o confirma pelo pid)
    drop(filho);
    notifica("Gravação iniciada — pare pelo seletor (craft-portal-chooser --record stop)");
    Ok(arquivo.display().to_string())
}

/// PARA a gravação: lê o pidfile, desce o SIGINT (o gsr faz o FLUSH
/// limpo do container mp4 — o SIGKILL de era deixava o arquivo sem
/// o moov atom e a gravação INTEIRA morria com ele; o INT é o
/// aperto de mão), colhe o papel e AVISA o arquivo salvo. Sem
/// pidfile é o NO-OP HONESTO: voz no papel ("nenhuma gravação
/// ativa") e Ok — parar o que não roda nunca é erro do dono.
pub fn para_gravacao_em(pidfile: &Path) -> Result<String, String> {
    let papel = match std::fs::read_to_string(pidfile) {
        Ok(p) => p,
        Err(_) => return Ok("nenhuma gravação ativa".to_string()),
    };
    let mut linhas = papel.lines();
    let pid = match linhas.next().and_then(|l| l.trim().parse::<i32>().ok()) {
        Some(p) => p,
        None => {
            // papel ILEGÍVEL: o estado do chão manda — a gravação não
            // existe para a casa (o fóssil sai com voz)
            let _ = std::fs::remove_file(pidfile);
            return Ok("pidfile ilegível — colhido (nenhuma gravação ativa)".into());
        }
    };
    let arquivo = linhas.next().unwrap_or("").trim().to_string();
    desce_sigint(pid);
    let _ = std::fs::remove_file(pidfile);
    if arquivo.is_empty() {
        notifica("Gravação parada");
    } else {
        notifica(&format!("Gravação salva em {arquivo}"));
    }
    Ok(format!("gravação parada — {arquivo}"))
}

/// A porta da CLI do stop (o pidfile da CASA é o alvo; o _em é a
/// porta dos testes com o papel de mentira no tmp).
pub fn para_gravacao() -> Result<String, String> {
    para_gravacao_em(&pidfile_gravacao())
}

// ═════════════════════════════════════════════════════════════════════════
// A STDIN do portal — a coleta com prazo (o guard do chamador esquecido)
// ═════════════════════════════════════════════════════════════════════════

/// Lê a stdin ATÉ O EOF (o portal escreve a lista e FECHA a ponta
/// dele — o EOF é o sinal de lista completa). O PRAZO é a rede do
/// chamador esquecido: um humano que roda o seletor no terminal SEM
/// dar o Ctrl-D não deixa o papel pendurado para sempre — vencido o
/// prazo, o que chegou é o que vale (o portal de verdade fecha em
/// milissegundos; o teto de 2s cobre a máquina lenta e o descuido
/// da mão). None = nem o prazo entregou algo: a lista é vazia.
pub fn le_stdin_com_prazo(prazo: std::time::Duration) -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        let mut papel = String::new();
        let _ = std::io::stdin().read_to_string(&mut papel);
        let _ = tx.send(papel);
    });
    rx.recv_timeout(prazo).ok()
}

// ═════════════════════════════════════════════════════════════════════════
// O MAIN — a porta da CLI (a decisão vem ANTES de qualquer GTK)
// ═════════════════════════════════════════════════════════════════════════

#[cfg(not(feature = "gui"))]
fn main() {
    // a lei L6 da casa: sem a feature o binário é HONESTO na porta —
    // nunca um seletor fantasma que aceita a stdin e não desenha nada
    eprintln!("craft-portal-chooser: o seletor precisa da feature 'gui' (o CI do pacote liga — a lei L6)");
    std::process::exit(1);
}

#[cfg(feature = "gui")]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // o verbo seguro ANTES de qualquer GTK (a lei E90 da suíte 35-ajuda:
    // a descoberta não depende de biblioteca gráfica) — o pede_ajuda é
    // o contrato COMPARTILHADO das ferramentas (a mesma porta do pick)
    if craft_tools::pede_ajuda(&args, USO) {
        return;
    }
    if args.iter().any(|a| a == "-v" || a == "--version") {
        println!("craft-portal-chooser {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    match args.first().map(String::as_str) {
        // ── o modo de gravação (a porta da CLI e dos botões da janela) ──
        Some("--record") => {
            let alvo = args.get(1).map(String::as_str);
            let resultado = match alvo {
                Some("screen") => inicia_gravacao(true),
                Some("window") => inicia_gravacao(false),
                Some("stop") => para_gravacao(),
                _ => Err("uso: craft-portal-chooser --record screen|window|stop".into()),
            };
            match resultado {
                Ok(msg) => {
                    println!("{msg}");
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("craft-portal-chooser: ✖ {e}");
                    std::process::exit(1);
                }
            }
        }
        // ── o SELETOR do portal (o modo de sempre: stdin → janela → stdout)
        None => {
            let papel = match le_stdin_com_prazo(std::time::Duration::from_secs(2)) {
                Some(p) => p,
                None => {
                    // a stdin nunca fechou: lista vazia é a resposta honesta
                    eprintln!("craft-portal-chooser: a stdin do portal não fechou no prazo (lista vazia)");
                    std::process::exit(1);
                }
            };
            let entradas = parse_linhas_portal(&papel);
            if entradas.is_empty() {
                // nada a escolher NÃO é erro do portal (a tela sem janela
                // e sem monitor é o mundo impossível; a lista vazia que
                // CHEGOU é o silêncio que se responde com o cancelar de
                // contrato: stdout calada, exit 1)
                eprintln!("craft-portal-chooser: o portal não entregou fonte nenhuma");
                std::process::exit(1);
            }
            ui::abre(&entradas);
        }
        Some(outro) => {
            eprintln!("craft-portal-chooser: argumento desconhecido '{outro}'");
            eprintln!("{USO}");
            std::process::exit(2);
        }
    }
}

// ═════════════════════════════════════════════════════════════════════════
// OS TESTES DA CASA (f33_* — cada um PODE falhar: a prova da frente)
// ═════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    fn workdir(nome: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "elite-portal-f33-{nome}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn f33_o_parser_classifica_monitor_e_janela_com_tolerancia() {
        // a lista CANÔNICA do portal: um monitor e duas janelas
        let papel = "Monitor: DP-1\nWindow: Mozilla Firefox\nWindow: 42: Steam\n";
        let itens = parse_linhas_portal(papel);
        assert_eq!(itens.len(), 3, "a lista inteira vira item");
        assert!(itens[0].eh_monitor, "Monitor: é monitor");
        assert_eq!(itens[0].titulo, "DP-1");
        assert!(!itens[1].eh_monitor, "Window: é janela");
        assert_eq!(itens[1].titulo, "Mozilla Firefox");
        // o id prefixado DESCASCA do rótulo…
        assert_eq!(itens[2].titulo, "Steam", "o <digits>: sai da frente do dono");
        // …mas a linha ORIGINAL segue VERBATIM (o contrato do portal)
        assert_eq!(itens[2].original, "Window: 42: Steam");
        // o sep pode ser o canônico ':' OU o espaço/'|'/'-' dos portais vizinhos
        assert_eq!(tira_prefixo_de_id("12 Steam"), "Steam");
        assert_eq!(tira_prefixo_de_id("12 | Steam"), "Steam");
        assert_eq!(tira_prefixo_de_id("12 - Steam"), "Steam");
        // número SEM separador é TÍTULO (o "2042" de um jogo não morre)
        assert_eq!(tira_prefixo_de_id("2042"), "2042");
        // número grudado em letra é do título ("1984o" não é id)
        assert_eq!(tira_prefixo_de_id("1984o Ano"), "1984o Ano");
    }

    #[test]
    fn f33_linhas_invalidas_e_vazias_sao_o_silencio_tolerado() {
        // ruído no meio da lista NÃO derruba o seletor: só as linhas
        // do protocolo viram item, o resto é ignorado com dignidade
        let papel = "\n\nMonitor: HDMI-A-1\nSelect a source to share:\nWindow: foot\nlixa solta sem dois pontos\n\n";
        let itens = parse_linhas_portal(papel);
        assert_eq!(itens.len(), 2, "só Monitor:/Window: contam");
        assert_eq!(itens[0].titulo, "HDMI-A-1");
        assert_eq!(itens[1].titulo, "foot");
        // a lista VAZIA é a resposta vazia (o portal calado)
        assert!(parse_linhas_portal("").is_empty());
        assert!(parse_linhas_portal("\n \n\t\n").is_empty());
        // o título VAZIO ganha o rótulo honesto (a janela sem nome do
        // wlr-foreign-toplevel existe e o dono não lê linha cega)
        let sem_titulo = parse_linhas_portal("Window: \n");
        assert_eq!(sem_titulo.len(), 1);
        assert_eq!(sem_titulo[0].titulo, "(sem título)");
        // o whitespace de ponta é cortado do rótulo, não da original
        let com_poeira = parse_linhas_portal("  Window:   Firefox  \n");
        assert_eq!(com_poeira[0].titulo, "Firefox");
        assert_eq!(com_poeira[0].original, "Window:   Firefox");
    }

    #[test]
    fn f33_a_escolha_devolve_a_linha_original_byte_a_byte() {
        // o contrato da stdout: a linha que o portal ESCREVEU é a
        // linha que volta — nem espaço, nem acento refeito, nada
        let papel = "Monitor: eDP-1 1363x768@60\nWindow: Café ☕ — a janela do dono\nWindow: 7 | Jogo pesado (2042 GB)\n";
        let itens = parse_linhas_portal(papel);
        assert_eq!(itens[1].original, "Window: Café ☕ — a janela do dono");
        // a impressão da escolha é a ORIGINAL (nem o descasque do id
        // pode vazar para a ponta — o portal casa byte a byte)
        assert_eq!(itens[2].original, "Window: 7 | Jogo pesado (2042 GB)");
        let escolhida = &itens[2];
        assert_ne!(escolhida.titulo, escolhida.original, "o rótulo é para o DONO, a original é para o PORTAL");
        assert!(escolhida.original.starts_with("Window: 7 | Jogo"));
    }

    #[test]
    fn f33_o_filtro_e_substring_caso_cego() {
        // a gramática do pick: substring case-insensitive nos DOIS lados
        assert!(casa_filtro("Mozilla Firefox", "fire"));
        assert!(casa_filtro("Mozilla Firefox", "FIRE"));
        assert!(casa_filtro("Mozilla Firefox", "zilla f"));
        assert!(!casa_filtro("Mozilla Firefox", "chrome"));
        // acento é acento (a casa não dobra: o usuário digita o que lê —
        // o "vação" de "Gravação" casa com o texto com acento)
        assert!(casa_filtro("Gravação de tela", "vação"));
        // filtro VAZIO (ou só espaço) é o reset: a lista inteira volta
        assert!(casa_filtro("qualquer coisa", ""));
        assert!(casa_filtro("qualquer coisa", "   "));
        // e a borda honesta: filtro maior que o texto nunca casa
        assert!(!casa_filtro("foot", "foot -e sh"));
    }

    #[test]
    fn f33_a_pasta_preferida_e_videos_com_acento() {
        let dir = workdir("pasta");
        // a pasta com ACENTO já existente: ela ganha, sempre
        std::fs::create_dir_all(dir.join("Vídeos")).unwrap();
        assert_eq!(dir_de_gravacao(&dir), dir.join("Vídeos"));
        // as DUAS no chão (a bagunça do app gringo): o acento segue
        // vencendo — a preferência é da LÍNGUA do dono
        std::fs::create_dir_all(dir.join("Videos")).unwrap();
        assert_eq!(dir_de_gravacao(&dir), dir.join("Vídeos"));
        // só a SEM acento: ela é a casa (a que o app gringo fez)
        let dir2 = workdir("pasta2");
        std::fs::create_dir_all(dir2.join("Videos")).unwrap();
        assert_eq!(dir_de_gravacao(&dir2), dir2.join("Videos"));
        // NENHUMA no chão: a decisão é a sem acento e o CALLER cria
        // (a função decide, o efeito mora no spawn — documentado)
        let dir3 = workdir("pasta3");
        assert_eq!(dir_de_gravacao(&dir3), dir3.join("Videos"));
        assert!(!dir3.join("Videos").exists(), "a decisão NÃO cria a pasta (o spawn cria)");
        // o nome do arquivo: o carimbo da casa no dir escolhido
        assert_eq!(
            arquivo_de_gravacao(&dir.join("Vídeos"), "20260101-101010"),
            dir.join("Vídeos/gravacao-20260101-101010.mp4")
        );
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&dir2);
        let _ = std::fs::remove_dir_all(&dir3);
    }

    #[test]
    fn f33_o_argv_do_gsr_e_o_contrato_exato() {
        let arquivo = Path::new("/home/dono/Vídeos/gravacao-20260101-101010.mp4");
        // a TELA: -w screen (a tela inteira do dono)
        let tela = cmd_gravacao(true, arquivo);
        assert_eq!(
            tela,
            vec![
                "gpu-screen-recorder".to_string(),
                "-w".to_string(),
                "screen".to_string(),
                "-f".to_string(),
                "60".to_string(),
                "-a".to_string(),
                "default".to_string(),
                "-o".to_string(),
                arquivo.display().to_string(),
            ],
            "o argv da tela é o contrato escrito"
        );
        // a JANELA: TUDO igual, só o -w muda para focused
        let janela = cmd_gravacao(false, arquivo);
        assert_eq!(janela[0], "gpu-screen-recorder");
        assert_eq!(janela[2], "focused", "-w focused é a janela focada");
        // os OUTROS oito argumentos são IDÊNTICOS (o fps, o áudio e o
        // destino não mudam com o alvo — a régua é a mesma)
        for i in [0usize, 1, 3, 4, 5, 6, 7, 8] {
            assert_eq!(tela[i], janela[i], "só o -w distingue tela de janela");
        }
        assert_eq!(janela[8], "/home/dono/Vídeos/gravacao-20260101-101010.mp4");
    }

    #[test]
    fn f33_o_stop_sem_pidfile_e_o_noop_honesto() {
        let dir = workdir("stop");
        let pidfile = dir.join("gsr.pid");
        // SEM papel no chão: parar é VOZ + sucesso (nunca o chute e
        // nunca o crash — o dono que pede o stop no repouso quer o
        // estado, não um erro de arquivo ausente)
        let r = para_gravacao_em(&pidfile).unwrap_or_default();
        assert_eq!(r, "nenhuma gravação ativa", "o no-op fala o estado");
        // papel ILEGÍVEL (o fóssil truncado de um crash de era): colhido
        // com voz — o chão volta a ser a verdade
        std::fs::write(&pidfile, b"lixo sem pid\n").unwrap();
        let r2 = para_gravacao_em(&pidfile).unwrap_or_default();
        assert!(r2.contains("ilegível"), "o fóssil ilegível é nomeado");
        assert!(!pidfile.exists(), "o fóssil sai do chão");
        // o CAMINHO do pidfile é o contrato da casa (elite/gsr.pid no
        // runtime PRIVADO do dono)
        let env_guard = std::env::var("XDG_RUNTIME_DIR").ok();
        std::env::set_var("XDG_RUNTIME_DIR", "/run/user/4242");
        assert_eq!(pidfile_gravacao(), PathBuf::from("/run/user/4242/elite/gsr.pid"));
        match env_guard {
            Some(v) => std::env::set_var("XDG_RUNTIME_DIR", v),
            None => std::env::remove_var("XDG_RUNTIME_DIR"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn f33_a_gravacao_ativa_deriva_do_chao_nunca_do_palpite() {
        let dir = workdir("ativa");
        let pidfile = dir.join("gsr.pid");
        // SEM pidfile: o repouso (None — os botões mostram GRAVAR)
        assert!(gravacao_ativa(&pidfile).is_none());
        // o pid MORTO no papel (o fóssil de um gsr de era): repouso
        // também — 4294967293 está além do pid_max do Linux (2^22-1):
        // JAMAIS um processo real, o /proc confirma
        std::fs::write(&pidfile, b"4294967293\n/casa/gravacao-x.mp4\n").unwrap();
        assert!(gravacao_ativa(&pidfile).is_none(), "pid morto é repouso");
        // o PID VIVO (o próprio teste): gravando — e o CAMINHO viaja
        std::fs::write(&pidfile, format!("{}\n/casa/gravacao-y.mp4\n", std::process::id())).unwrap();
        assert_eq!(gravacao_ativa(&pidfile), Some("/casa/gravacao-y.mp4".to_string()));
        // o papel SEM caminho é meio papel: o estado honesto é repouso
        std::fs::write(&pidfile, format!("{}\n", std::process::id())).unwrap();
        assert!(gravacao_ativa(&pidfile).is_none(), "meio papel não é gravação");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn f33_a_janela_resolve_o_icone_pelo_titulo_do_desktop() {
        // o mapa (nome → ícone) que a UI varre dos .desktops da casa
        let mapa = [
            ("Mozilla Firefox".to_string(), "firefox".to_string()),
            ("Firefox".to_string(), "firefox".to_string()),
            ("Steam".to_string(), "steam".to_string()),
            ("Archcraft-Elite: ~/my-project".to_string(), "foot".to_string()),
        ];
        // o título da janela casa com o NOME mais LONGO que cabe nele
        // (o "Mozilla Firefox — Página" veste o ícone do Firefox — o
        // "Firefox" curto NUNCA rouba o lugar do nome completo)
        assert_eq!(icone_para_titulo("Mozilla Firefox — Página inicial", &mapa).as_deref(), Some("firefox"));
        assert_eq!(icone_para_titulo("Steam (32 bytes)", &mapa).as_deref(), Some("steam"));
        assert_eq!(icone_para_titulo("Archcraft-Elite: ~/my-project", &mapa).as_deref(), Some("foot"));
        // sem casamento nenhum: None (a UI veste o glifo honesto)
        assert!(icone_para_titulo("Janela solta de app remoto", &mapa).is_none());
        // o título é o JUIZ case-insensitive ("steam minúsculo veste")
        assert_eq!(icone_para_titulo("steam big picture", &mapa).as_deref(), Some("steam"));
        // e a varredura do disco acha o par de UM .desktop de verdade:
        // o home de mentira com um .desktop de app do dono
        let dir = workdir("desktops");
        let apps = dir.join(".local/share/applications");
        std::fs::create_dir_all(&apps).unwrap();
        std::fs::write(
            apps.join("org.teste.Contador.desktop"),
            "[Desktop Entry]\nType=Application\nName=Contador de Era\nIcon=contador-icon\nExec=contador\n",
        )
        .unwrap();
        let varridos = varre_desktops_icones(&dir);
        assert!(varridos.iter().any(|(n, i)| n == "Contador de Era" && i == "contador-icon"), "o par Name/Icon nasce do .desktop: {varridos:?}");
        // o .desktop SEM Icon= não vira par (ícone fantasma não veste)
        std::fs::write(
            apps.join("semicone.desktop",
            ),
            "[Desktop Entry]\nType=Application\nName=Sem Ícone\nExec=semicone\n",
        )
        .unwrap();
        let varridos2 = varre_desktops_icones(&dir);
        assert!(!varridos2.iter().any(|(n, _)| n == "Sem Ícone"), "sem Icon= não nasce par");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
