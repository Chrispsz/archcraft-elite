// ═════════════════════════════════════════════════════════════════════════
// craft-portal-chooser (F33 · 1.0-153) — O SELETOR NATIVO DO PORTAL DE TELA
// ═════════════════════════════════════════════════════════════════════════
// A ferida que esta frente cura: o xdg-desktop-portal-wlr, sem chooser
// configurado, cai no seletor CRU de fábrica (a janela pálida
// "Select a source to share:" — sem pele, sem filtro, sem cara de
// casa) e o launcher de era cobria o buraco como efeito colateral de
// uma dependência inteira de launcher. F33 APOSENTA o launcher da casa
// INTEIRA (pacote, skel, dumps, gates — ver o dossiê da frente) e o
// seletor de tela nasce NATIVO AQUI: um binário Rust GTK4 +
// gtk4-layer-shell que veste a folha mestra da casa (elite-core::
// THEME_CSS), fala o protocolo chooser_type=dmenu do portal (v170.5 —
// o `default` de era era a corrente queimada wofi/rofi/mew que
// ignorava o chooser_cmd; o dmenu é quem alimenta a stdin) e
// ainda EMPURRA a gravação de tela/janela (gpu-screen-recorder)
// para DENTRO da mesma janela — o pedido de compartilhamento e o
// botão de gravar são o MESMO gesto do dono.
//
// O PROTOCOLO (chooser_type=dmenu do xdg-desktop-portal-wlr — v170.5:
// o `default` que a casa vestia NUNCA leu o chooser_cmd — o journal do
// dump 170.4 fotografou wofi/rofi/mew morrendo em /bin/sh):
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
// craft-dock-rs — o CI do pacote liga a gui com o
// pkg-config gtk4; o CI local prova os contratos sem biblioteca
// gráfica nenhuma).
//
// F34 (1.0-154) — O SELETOR UNIVERSAL: a mesma janela (#portalwin) ganha
// o modo `--pauta` — a stdin vira a lista (linhas simples ou TSV
// rótulo\tvalor\tícone\tsubtítulo), o filtro é FUZZY sem acento (substring
// OU subsequência), Enter devolve o VALOR (ou o índice com --index) e
// Esc é o exit code 1. O protocolo do portal fica INTACTO: sem argumentos
// é o pedido do xdg-desktop-portal-wlr de sempre, byte a byte.
//
// F35 (1.0-155) — O GRAVADOR É OPTDEPENDS: o gpu-screen-recorder saiu do
// depends= do elite-system (ele é CLI-only, sem .desktop — o rig que não
// grava não carrega o motor) e os botões Gravar Tela/Gravar Janela do
// portal nascem SÓ quando o binário está no PATH (a sonda pura é a mesma
// lei do degrau: std-only, testada sem GTK); uma gravação em curso segue
// com o seu Parar. O craft-pick de era virou wrapper de casa sobre o
// --pauta (a janela de seletor da casa é UMA).
// ═════════════════════════════════════════════════════════════════════════

#[cfg(feature = "gui")]
mod ui;

use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};

/// A identidade do papel (o --help e o craft-help leem DAQUI — uma
/// verdade só, a gramática da suíte 35-ajuda).
pub const USO: &str = "uso: craft-portal-chooser [--pauta [opções] | --popover lista|energia [opções] | --record screen|window|stop | --help | --version]\n\
     \x20 — o SELETOR UNIVERSAL da casa: o pedido NATIVO do portal de\n\
     \x20 tela (F33), o modo --pauta (F34) e o POPOVER NATIVO (v170.4)\n\
     \x20 na MESMA família Elite.\n\
     \x20 (sem argumentos) = o pedido do PORTAL: linhas Monitor:/Window:\n\
     \x20 na stdin, a linha ESCOLHIDA na stdout + exit 0; Esc/clique fora
\
     \x20 = stdout vazia + exit code 1 (o contrato do portal).\n\
     \x20 --pauta  = o seletor universal (o modo pauta dos chamadores da\n\x20 casa — o craft-apps/histórico o veste): a stdin é a lista — uma\n\
     \x20 linha por item, ou o TSV rótulo<TAB>valor<TAB>ícone<TAB>subtítulo;\n\
     \x20 Enter imprime o VALOR (ou o rótulo sem valor) e sai 0; Esc =\n\
     \x20 stdout vazia + exit code 1.\n\
     \x20   --prompt <texto>        o título da janela (e o rótulo acima da busca)\n\
     \x20   --placeholder <texto>    a dica do campo de filtro\n\
     \x20   --lines <n>              linhas visíveis, 1..=40 (padrão 12)\n\
     \x20   --width <px>             largura do card, 240..=1920 (padrão 560)\n\
     \x20   --index                  devolve o ÍNDICE da linha em vez do valor\n\
     \x20   flag errada = exit 2 (antes de qualquer janela); stdin vazia = exit 1.\n\
     \x20 --popover lista|energia = a FOLHA RÁPIDA NATIVA (v170.4) ancorada\n\
     \x20 à top bar — os QUATRO menus rápidos da casa (craft-idle, elite-\n\
     \x20 select power/audio-out, craft-display-switch): ZERO busca, ZERO\n\
     \x20 contador, ZERO tutorial, TODAS as opções fixas à vista; clique\n\
     \x20 fora fecha (o pano transparente), Esc fecha sem mudar nada, o\n\
     \x20 foco inicial cai no item ATIVO e a instância é ÚNICA (o pidfile\n\
     \x20 elite/craft-popover.pid: mesmo título = toggle que fecha limpo).\n\
     \x20   lista    a stdin é o TSV rótulo<TAB>valor<TAB>ícone<TAB>subtítulo;\n\
     \x20            o clique/Enter imprime o VALOR e sai 0\n\
     \x20   energia  a stdin é o estado `bloqueio N` /\n\
     \x20            `suspender N` / `manter on|off`; CADA gesto responde\n\
     \x20            UMA linha de protocolo (`bloqueio 0`, `suspender 30`,\n\
     \x20            `manter on|off`, `acao bloquear|\n\
     \x20            sessao|suspender|reiniciar|desligar`)\n\
     \x20   v170.6 — OS DOIS TIPOS DE CLIQUE (a diretriz): com `--aplica`,\n\
     \x20            os gestos de ESTADO (degraus, manter, sink, modos de\n\
     \x20            projeção) APLICAM no backend, RELEEM o estado\n\
     \x20            confirmado e re-renderizam a marca DENTRO do popover —\n\
     \x20            a folha NÃO fecha (o dono ajusta tudo ali dentro);\n\
     \x20            SÓ as ações TERMINAIS (`acao …` ou um valor de\n\
     \x20            `--termina`) fecham e entregam o foco. Sem `--aplica`\n\
     \x20            o contrato de era segue (um clique = uma linha = exit).\n\
     \x20   --aplica <molde>         o comando de ESTADO com o {valor} crú\n\
     \x20                            (obrigatório ter {valor}; teto 15s)\n\
     \x20   --rele <cmd>             a releitura do estado CONFIRMADO (a\n\
     \x20                            stdout re-renderiza a marca ativa)\n\
     \x20   --termina v1,v2          os valores TERMINAIS da lista (fecham\n\
     \x20                            e entregam o foco)\n\
     \x20   --prompt <texto>        o título do card\n\
     \x20   --ativo <valor>         a linha/segmento ATIVO (o foco inicial cai nele)\n\
     \x20   --width <px>            largura do card, 240..=960 (lista 380 · energia 320)\n\
     \x20   Esc/clique fora = stdout vazia + exit 1; flag errada = exit 2.\n\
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
            (false, tira_prefixo_de_id(&tira_hash_portal(resto.trim())))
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

fn tira_hash_portal(rotulo: &str) -> String {
    let Some(sem_fecha) = rotulo.strip_suffix(')') else {
        return rotulo.to_string();
    };
    let Some((titulo, hash)) = sem_fecha.rsplit_once(" (") else {
        return rotulo.to_string();
    };
    if titulo.is_empty() || hash.len() != 32 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return rotulo.to_string();
    }
    titulo.to_string()
}

#[cfg(any(feature = "gui", test))]
fn id_janela_portal(windows: &[elite_core::WindowInfo], titulo: &str) -> Option<u32> {
    windows
        .iter()
        .find(|window| window.title.as_deref() == Some(titulo))
        .map(|window| window.id)
}

#[cfg(feature = "gui")]
pub fn ativa_janela_portal(linha: &str) {
    let Some(entrada) = parse_linhas_portal(linha).into_iter().next() else {
        return;
    };
    if entrada.eh_monitor {
        return;
    }
    let caminho = elite_core::bus_dir(unsafe { libc::getuid() }).join("bus.sock");
    let Some((cliente, rx)) =
        elite_core::bus::BusClient::connect(&caminho, "craft-portal-chooser")
    else {
        eprintln!("craft-portal-chooser: não foi possível conectar ao daemon para ativar a janela selecionada");
        return;
    };
    if cliente.send_req(elite_core::BusReq::Snapshot).is_none() {
        eprintln!("craft-portal-chooser: o daemon não recebeu o pedido de snapshot do ScreenCast");
        return;
    }
    let windows = loop {
        match rx.recv_timeout(std::time::Duration::from_millis(750)) {
            Ok(elite_core::BusMsg::Windows { windows }) => break windows,
            Ok(_) => continue,
            Err(_) => {
                eprintln!("craft-portal-chooser: timeout esperando janelas para o ScreenCast");
                return;
            }
        }
    };
    let Some(id) = id_janela_portal(&windows, &entrada.titulo) else {
        eprintln!(
            "craft-portal-chooser: a janela escolhida '{}' não está no snapshot vivo; o portal ainda recebe a seleção original",
            entrada.titulo
        );
        return;
    };
    let Some(req_id) = cliente.send_req(elite_core::BusReq::Activate { id }) else {
        eprintln!("craft-portal-chooser: o daemon não recebeu a ativação da janela ScreenCast");
        return;
    };
    loop {
        match rx.recv_timeout(std::time::Duration::from_millis(750)) {
            Ok(elite_core::BusMsg::Ack { id, ok }) if id == req_id => {
                if !ok {
                    eprintln!("craft-portal-chooser: o daemon recusou ativar a janela ScreenCast");
                }
                return;
            }
            Ok(_) => continue,
            Err(_) => {
                eprintln!("craft-portal-chooser: timeout esperando confirmação de ativação ScreenCast");
                return;
            }
        }
    }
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
// O PAUTA (F34) — o seletor universal: o item, o parser, o fuzzy
// ═════════════════════════════════════════════════════════════════════════

/// UM item do pauta: o `rotulo` é o que o dono LÊ, o `valor` é o que a
/// stdout DEVOLVE (None = o rótulo é a resposta), o `icone` é um nome
/// do tema (ou um caminho de arquivo) e o `subtitulo` é a segunda
/// linha do item (None = o rótulo sozinho). Nasce do TSV
/// `rótulo<TAB>valor<TAB>ícone<TAB>subtítulo` ou da linha simples.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemPauta {
    /// o rótulo que o dono lê (sempre presente).
    pub rotulo: String,
    /// o valor devolvido na stdout; None devolve o rótulo.
    pub valor: Option<String>,
    /// nome do tema ou caminho de arquivo do ícone (None = o glifo honesto).
    pub icone: Option<String>,
    /// a segunda linha do item (None = sem subtítulo).
    pub subtitulo: Option<String>,
}

impl ItemPauta {
    /// O que a linha ESCOLHIDA imprime: o valor quando existe, o rótulo
    /// quando não (o contrato do pauta — nunca uma stdout vazia por
    /// falta de valor).
    pub fn saida(&self) -> &str {
        self.valor.as_deref().unwrap_or(&self.rotulo)
    }
}

/// O PARSER da stdin do pauta: cada linha não vazia é um item; o TSV
/// `rótulo<TAB>valor<TAB>ícone<TAB>subtítulo` tem de 1 a 4 campos —
/// os campos de cauda vazios (ou ausentes) viram None; o valor VAZIO
/// (ou linha de um campo só) é None e o rótulo volta na ponta; o
/// whitespace de cada campo é cortado. A linha vazia ou só espaço é
/// pulada (o silêncio do pipe); um `\t` LITERAL (barra + t) não é
/// separador — só o TAB de verdade separa.
pub fn parse_pauta(papel: &str) -> Vec<ItemPauta> {
    papel
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|linha| {
            let mut campos = linha.split('\t');
            let campo = |c: &str| {
                let t = c.trim();
                (!t.is_empty()).then(|| t.to_string())
            };
            let rotulo = campos.next().unwrap_or("").trim().to_string();
            let valor = campos.next().and_then(campo);
            let icone = campos.next().and_then(campo);
            let subtitulo = campos.next().and_then(campo);
            ItemPauta {
                rotulo,
                valor,
                icone,
                subtitulo,
            }
        })
        .collect()
}

/// O TEXTO NORMALIZADO (a base do fuzzy): as caixas altas descem
/// (to_lowercase — ÁÇÃ viram áçã) e os acentos Latin-1 comuns são
/// despidos (áàâãä→a, éèêë→e, íìîï→i, óòôõö→o, úùûü→u, ç→c, ñ→n); o
/// resto do texto segue inteiro. std-only de propósito — o normaliza
/// do craft-tools mora atrás da feature gui e os testes da casa
/// correm SEM ela (a lei do degrau).
pub fn sem_acento(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outro => outro,
        })
        .collect()
}

/// O FILTRO FUZZY (a gramática do pauta de verdade): filtro vazio
/// casa TUDO; senão casa quando o filtro normalizado é SUBSEQUÊNCIA do
/// texto normalizado — todos os caracteres aparecem na ORDEM, não
/// necessariamente grudados (a substring é um caso de subsequência,
/// portanto "gravacao" E "gvcao" acham "Gravação de Tela").
pub fn casa_fuzzy(texto: &str, filtro: &str) -> bool {
    let filtro: String = sem_acento(filtro.trim());
    if filtro.is_empty() {
        return true;
    }
    let texto = sem_acento(texto);
    let mut resto = texto.chars();
    filtro.chars().all(|c| resto.by_ref().any(|t| t == c))
}

/// O ITEM casa com o filtro? Casa quando o fuzzy acerta em QUALQUER
/// um dos textos do item — rótulo, valor (se houver) e subtítulo (se
/// houver): o dono digita "lock" e acha o "Bloquear" pelo valor.
pub fn item_casa(item: &ItemPauta, filtro: &str) -> bool {
    casa_fuzzy(&item.rotulo, filtro)
        || item.valor.as_deref().is_some_and(|v| casa_fuzzy(v, filtro))
        || item.subtitulo.as_deref().is_some_and(|s| casa_fuzzy(s, filtro))
}

/// AS OPÇÕES do `--pauta` (o que vem DEPOIS do verbo na argv): o
/// prompt do título, a dica do filtro, as linhas visíveis, a largura
/// do card e o modo índice. Os padrões são os do card de sempre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptsPauta {
    /// o título da janela (e o rótulo acima da busca); None = o título da casa.
    pub prompt: Option<String>,
    /// a dica do campo de filtro; None = a dica da casa.
    pub placeholder: Option<String>,
    /// as linhas visíveis (1..=40; padrão 12).
    pub lines: u32,
    /// a largura do card em px (240..=1920; padrão 560).
    pub width: i32,
    /// true = devolve o ÍNDICE da linha em vez do valor.
    pub index: bool,
}

impl Default for OptsPauta {
    fn default() -> Self {
        Self {
            prompt: None,
            placeholder: None,
            lines: 12,
            width: 560,
            index: false,
        }
    }
}

/// O PARSER das flags do `--pauta` (puro — roda ANTES de qualquer GTK;
/// o Err é a voz do exit 2): `--prompt <texto>`, `--placeholder
/// <texto>`, `--lines <n>` (1..=40), `--width <px>` (240..=1920) nas
/// formas com espaço OU com `=`; `--index` booleano. Flag sem valor
/// (ou seguida de outra flag) é Err; qualquer outro token com `-` na
/// frente é `opção desconhecida`; token sem `-` é `argumento
/// inesperado` (os itens vêm da stdin, NUNCA da argv).
pub fn parse_pauta_args(args: &[String]) -> Result<OptsPauta, String> {
    let mut opts = OptsPauta::default();
    let mut i = 0;
    while let Some(a) = args.get(i) {
        // o nome da flag e o valor grudado (`--lines=7`) ou solto
        let (flag, colado) = match a.split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (a.clone(), None),
        };
        // o valor solto é o próximo token quando ele NÃO é outra flag
        let solto = args.get(i + 1).filter(|v| !v.starts_with('-')).cloned();
        let valor = |flag: &str| -> Result<String, String> {
            colado
                .clone()
                .or_else(|| solto.clone())
                .ok_or_else(|| format!("{flag} exige um valor"))
        };
        // avança uma posição a mais quando o valor veio solto
        let mut come = 1;
        match flag.as_str() {
            "--prompt" => {
                let v = valor("--prompt")?;
                come += usize::from(colado.is_none());
                opts.prompt = Some(v);
            }
            "--placeholder" => {
                let v = valor("--placeholder")?;
                come += usize::from(colado.is_none());
                opts.placeholder = Some(v);
            }
            "--lines" => {
                let v = valor("--lines")?;
                come += usize::from(colado.is_none());
                let n = v.trim().parse::<u32>().ok()
                    .filter(|n| (1..=40).contains(n))
                    .ok_or_else(|| format!("--lines <n>: 1..=40 (recebi \"{v}\")"))?;
                opts.lines = n;
            }
            "--width" => {
                let v = valor("--width")?;
                come += usize::from(colado.is_none());
                let px = v.trim().parse::<i32>().ok()
                    .filter(|w| (240..=1920).contains(w))
                    .ok_or_else(|| format!("--width <px>: 240..=1920 (recebi \"{v}\")"))?;
                opts.width = px;
            }
            "--index" if colado.is_none() => opts.index = true,
            _ if a.starts_with('-') => return Err(format!("opção desconhecida: {a}")),
            _ => return Err(format!("argumento inesperado: {a}")),
        }
        i += come;
    }
    Ok(opts)
}

/// O que o Enter devolve em modo pauta: o ÍNDICE da linha com
/// `--index`, o VALOR (ou o rótulo) sem ele; None = índice fora da
/// lista (o cancelar honesto, nunca um chute).
pub fn escolha_pauta(itens: &[ItemPauta], idx: usize, index: bool) -> Option<String> {
    let item = itens.get(idx)?;
    Some(if index {
        idx.to_string()
    } else {
        item.saida().to_string()
    })
}

/// A ALTURA do card pauta (pura: o campo de busca + as linhas de
/// 48px), presa em 240..=560 — a UI ainda corta em 60% do monitor,
/// como sempre.
pub fn altura_pauta(linhas: u32) -> i32 {
    (72 + linhas as i32 * 48).clamp(240, 560)
}

// ═════════════════════════════════════════════════════════════════════════
// O POPOVER NATIVO (v170.4) — A FOLHA RÁPIDA DA CASA ANCORADA À TOP BAR
// ═════════════════════════════════════════════════════════════════════════
// Os menus rápidos da casa (Sessão/Energia do craft-idle e Projeção do
// craft-display-switch) deixam o BUSCADOR de era (o
// craft-pick/--pauta: barra de busca, contador 0/N, texto tutorial e o
// scroll que escondia opções fixas) e vestem a FOLHA de camada ancorada
// à top bar: zero busca, zero contador, zero tutorial, TODAS as opções
// fixas à vista; clique fora fecha no instante (o pano transparente),
// Esc fecha sem alterar nada, o foco inicial cai no item ATIVO e o
// teclado anda sem sequestrar a sessão (OnDemand no card aberto, None
// no fecho — o alerta do Prompt 1/5 sobre o OnDemand preso morre aqui).
//
// O CONTRATO com os chamadores de shell: a stdin veste o CONTEÚDO (a
// LISTA é o TSV de sempre do pauta rótulo\tvalor\tícone\tsubtítulo; a
// ENERGIA é a gramática `bloqueio N` / `suspender N` /
// `manter on|off`) e a STDOUT é a RESPOSTA: na lista o VALOR escolhido
// (exit 0); no cartão de energia UMA linha de protocolo por gesto —
// `bloqueio 0` · `suspender 30` · `manter on|off` ·
// `acao bloquear|sessao|suspender|reiniciar|desligar` — e o processo MORRE no primeiro
// gesto (um gesto = uma mudança = um exit; o chamador de shell grava
// e aplica NA HORA). Esc/clique fora = stdout vazia + exit 1 (o
// cancelar de sempre); flag errada = exit 2 ANTES de qualquer janela.

/// A FORMA do popover: a LISTA fixa (o item escolhido volta na stdout —
/// o mesmo TSV do pauta SEM filtro nenhum) ou o CARTÃO DE ENERGIA (o
/// protocolo de linhas: cada gesto é UMA linha de resposta).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormatoPopover {
    Lista,
    Energia,
}

/// AS OPÇÕES do `--popover` (tudo julgado ANTES de qualquer GTK — a
/// lei E90/E108 da casa): o formato, o título, o item ativo e a
/// largura do card.
/// v170.6 — A PILHA DOS DOIS TIPOS DE CLIQUE (a diretriz do dono):
/// o popover ganha o MODO ESTADO — os gestos de configuração/estado
/// (preset de auto-suspensão, o manter, a seleção de sink/source, os
/// modos de projeção) APLICAM NO BACKEND pelo `--aplica`, RELEEM o
/// estado confirmado pelo `--rele` e RE-RENDERIZAM a marcação ativa
/// DENTRO do próprio popover (a folha continua de pé para o dono
/// ajustar tudo ali dentro); SÓ as ações terminais ("Suspender agora",
/// "Bloquear", "Encerrar sessão", abrir app pela gaveta — a linha
/// `acao …` do protocolo ou um valor da lista `--termina`) FECHAM e
/// entregam o foco. Sem `--aplica` o contrato de era segue INTACTO
/// (um clique = uma linha = um exit — o power e os chamadores velhos
/// não mudam nada).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptsPopover {
    pub formato: FormatoPopover,
    /// o título da janela (o rótulo acima do conteúdo); None = o da casa.
    pub prompt: Option<String>,
    /// o VALOR da linha ativa (a cerceta do acento e o foco inicial —
    /// None = nenhuma ativa, o foco cai na primeira).
    pub ativo: Option<String>,
    /// a largura do card em px (240..=960; padrão 380 na lista e 320 no
    /// cartão de energia — o cartão ÚNICO da diretriz).
    pub largura: i32,
    /// v170.6 — o COMANDO DE APLICAÇÃO do modo estado (o molde com o
    /// `{valor}` crú — a shell do dono despedaça em palavras; as
    /// gramáticas da casa são palavras seguras). Gestos de ESTADO correm
    /// este comando e a folha CONTINUA; ausente = o contrato de era
    /// (todo clique fecha com a linha na stdout).
    pub aplica: Option<String>,
    /// v170.6 — o COMANDO DE RELEITURA do estado CONFIRMADO (a stdout
    /// dele re-renderiza a marcação ativa: no cartão de energia a
    /// gramática de sempre `tela N`/`bloqueio N`/`suspender N`/`manter
    /// on|off`; na lista a PRIMEIRA linha é o valor ativo). O dono vê o
    /// backend CONFIRMANDO dentro do popover — a marca otimista de era
    /// nunca mente porque não existe.
    pub rele: Option<String>,
    /// v170.6 — os valores TERMINAIS da lista (a lista `--termina
    /// v1,v2,v3`): quem clica NELES fecha e entrega o foco (o abrir app
    /// pela gaveta, o wdisplays). Os outros valores da lista vestem o
    /// modo estado quando o `--aplica` existe.
    pub termina: Vec<String>,
}

impl Default for OptsPopover {
    fn default() -> Self {
        Self {
            formato: FormatoPopover::Lista,
            prompt: None,
            ativo: None,
            largura: 380,
            aplica: None,
            rele: None,
            termina: Vec::new(),
        }
    }
}

/// O PARSER das flags do `--popover` (puro — roda ANTES de qualquer GTK;
/// o Err é a voz do exit 2): o PRIMEIRO token é o formato `lista` (o
/// padrão) ou `energia`; seguem `--prompt <texto>`, `--ativo <valor>` e
/// `--width <px>` (240..=960) nas formas com espaço OU com `=`. Flag
/// sem valor é Err; token com `-` desconhecido é Err; token solto sem
/// ser o formato é Err (o conteúdo vem da stdin, NUNCA da argv).
pub fn parse_popover_args(args: &[String]) -> Result<OptsPopover, String> {
    let mut opts = OptsPopover::default();
    // o formato é o primeiro token NÃO-flag (a presença dele decide a
    // lista de flags válidas seguintes — o resto é flag)
    let mut i = 0;
    if let Some(primeira) = args.first() {
        if !primeira.starts_with('-') {
            opts.formato = match primeira.as_str() {
                "lista" => FormatoPopover::Lista,
                "energia" => {
                    opts.largura = 320;
                    FormatoPopover::Energia
                }
                outro => {
                    return Err(format!("formato desconhecido: {outro} (lista | energia)"))
                }
            };
            i = 1;
        }
    }
    let args = &args[i..];
    let mut i = 0;
    while let Some(a) = args.get(i) {
        let (flag, colado) = match a.split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (a.clone(), None),
        };
        let solto = args.get(i + 1).filter(|v| !v.starts_with('-')).cloned();
        let valor = |flag: &str| -> Result<String, String> {
            colado
                .clone()
                .or_else(|| solto.clone())
                .ok_or_else(|| format!("{flag} exige um valor"))
        };
        let mut come = 1;
        match flag.as_str() {
            "--prompt" => {
                let v = valor("--prompt")?;
                come += usize::from(colado.is_none());
                opts.prompt = Some(v);
            }
            "--ativo" => {
                let v = valor("--ativo")?;
                come += usize::from(colado.is_none());
                opts.ativo = Some(v);
            }
            "--width" => {
                let v = valor("--width")?;
                come += usize::from(colado.is_none());
                let px = v.trim().parse::<i32>().ok()
                    .filter(|w| (240..=960).contains(w))
                    .ok_or_else(|| format!("--width <px>: 240..=960 (recebi \"{v}\")"))?;
                opts.largura = px;
            }
            // v170.6 — O MODO ESTADO: o molde de aplicação EXIGE o
            // `{valor}` (o gesto é o payload — um molde sem o placeholder
            // aplicaria ESTADO ERRADO em silêncio; o juízo é de parse,
            // antes de qualquer GTK, a lei E90)
            "--aplica" => {
                let v = valor("--aplica")?;
                come += usize::from(colado.is_none());
                if !v.contains("{valor}") {
                    return Err("--aplica exige o {valor} no molde (o gesto é o payload)".into());
                }
                opts.aplica = Some(v);
            }
            "--rele" => {
                let v = valor("--rele")?;
                come += usize::from(colado.is_none());
                opts.rele = Some(v);
            }
            "--termina" => {
                let v = valor("--termina")?;
                come += usize::from(colado.is_none());
                opts.termina = v
                    .split(',')
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty())
                    .collect();
            }
            _ => return Err(format!("opção desconhecida: {a}")),
        }
        i += come;
    }
    Ok(opts)
}

/// v170.6 — A LINHA É AÇÃO TERMINAL? (puro — a porta dos testes): a
/// gramática das ações imediatas (`acao bloquear|sessao|suspender|
/// reiniciar|desligar`) é a
/// voz TERMINAL do protocolo desde a v170.4 — quem fala `acao ` FECHA e
/// entrega o foco, nunca aplica estado.
pub fn e_linha_acao(valor: &str) -> bool {
    valor.starts_with("acao ")
}

/// v170.6 — O VALOR É TERMINAL NA LISTA? (puro): a ação do protocolo
/// (`acao …`) OU o valor está na lista `--termina` (o abrir app, o
/// wdisplays). Os outros são de ESTADO quando o `--aplica` existe.
pub fn valor_terminal(valor: &str, termina: &[String]) -> bool {
    e_linha_acao(valor) || termina.iter().any(|t| t == valor)
}

/// v170.6 — O MOLDE VESTE O VALOR (puro): o `{valor}` crú entra na shell
/// do dono — as gramáticas da casa são palavras seguras (`bloqueio 10`,
/// `manter on`, nomes de sink, verbos de projeção) e a shell despedaça
/// em argumentos, QUE É a gramática que os chamadores falam.
pub fn monta_aplica(molde: &str, valor: &str) -> String {
    molde.replace("{valor}", valor)
}

/// v170.6 — O APLICADOR DO MODO ESTADO (a mão do popover no backend):
/// corre o comando pelo `timeout`+`sh -c` com o TETO de 15s (o censo da
/// projeção paga até 6s por leitura do compositor; o teto cobre o ciclo
/// inteiro sem prender a folha para sempre — a folha nunca é refém do
/// backend). Devolve o rc e a stdout do comando (o log honesto da shell).
pub fn corre_aplica(comando: &str) -> (bool, String) {
    let saida = std::process::Command::new("timeout")
        .arg(TETO_APLICA.to_string())
        .arg("sh")
        .arg("-c")
        .arg(comando)
        .stdin(std::process::Stdio::null())
        .output();
    match saida {
        Ok(o) => (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).trim().to_string(),
        ),
        Err(_) => (false, String::new()),
    }
}

/// v170.6 — O PRAZO DO APLICADOR (o teto da corre_aplica em segundos —
/// a folha nunca é refém do backend; o valor vive aqui para a porteira).
pub const TETO_APLICA: u32 = 15;

/// O ESTADO do cartão de energia (o que o chamador escreve na stdin:
/// `bloqueio N`, `suspender N`, `manter on|off` — a linha
/// desconhecida é ruído ignorado com dignidade; a ausente veste a
/// FÁBRICA da casa 5/20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EstadoEnergia {
    pub bloqueio: u32,
    pub suspender: u32,
    pub manter: bool,
}

impl Default for EstadoEnergia {
    fn default() -> Self {
        Self {
            bloqueio: 5,
            suspender: 20,
            manter: false,
        }
    }
}

/// O PARSER da stdin do cartão de energia (puro, tolerante a lixo — a
/// lição do craft-idle: o papel de terceiro nunca derruba o dono).
pub fn parse_energia(papel: &str) -> EstadoEnergia {
    let mut e = EstadoEnergia::default();
    for linha in papel.lines() {
        let campos: Vec<&str> = linha.split_whitespace().collect();
        match campos.as_slice() {
            ["bloqueio", n] | ["Bloqueio", n] => {
                if let Ok(v) = n.parse::<u32>() {
                    e.bloqueio = v;
                }
            }
            ["suspender", n] | ["Suspender", n] | ["sono", n] => {
                if let Ok(v) = n.parse::<u32>() {
                    e.suspender = v;
                }
            }
            ["manter", "on" | "1" | "sim"] => e.manter = true,
            ["manter", "off" | "0" | "não" | "nao"] => e.manter = false,
            _ => {}
        }
    }
    e
}

/// OS PRESETS DO CARTÃO (Bloqueio [1m 5m 10m 15m 30m ∞],
/// Suspender [10m 20m 30m 60m ∞] — o ∞ é o
/// `0` do idle.conf, o degrau que nunca age sozinho).
pub const DEGRAUS_BLOQUEIO: &[u32] = &[1, 5, 10, 15, 30, 0];
pub const DEGRAUS_SUSPENDER: &[u32] = &[10, 20, 30, 60, 0];

/// O RÓTULO do degrau (o 0 é o ∞; o múltiplo de 60 veste horas — o
/// cartão nunca imprime "60 min" onde o dono lê "1h").
pub fn rotulo_minutos(v: u32) -> String {
    match v {
        0 => "∞".into(),
        n if n % 60 == 0 => format!("{}h", n / 60),
        n => format!("{n}m"),
    }
}

/// A LINHA DO PROTOCOLO de um degrau (`bloqueio 0` ·
/// `suspender 30` — o valor CRU, a shell que o interpreta).
/// v170.5 — O VERBO VESTE A CAIXA DO CONTRATO (a perícia do dump: o
/// TRACE do bash -x fotografou `_resp='Bloqueio 1'` caindo no `*)` do
/// case do craft-idle e o "DIFF idle.conf" SEM mudança — o rótulo da
/// linha (Tela/Bloqueio/Suspender, com a maiúscula da tela) vazou NA
/// LINHA DO PROTOCOLO e a shell que só fala `tela|bloqueio|suspender`
/// minúsculos DESCARTOU a escolha em silêncio: o timeout nunca mudava
/// e a marca ativa nunca andava. O lower-case é AQUI (a fonte única do
/// protocolo — os três rótulos passam por esta porta).
pub fn linha_energia(tipo: &str, valor: u32) -> String {
    format!("{} {valor}", tipo.to_lowercase())
}

/// O PIDFILE do popover (a morada do craft-pick.pid de sempre: o tmpfs
/// PRIVADO do dono; o override da porteira desloca, o /tmp é a queda
/// legítima da CI).
pub fn pidfile_popover() -> PathBuf {
    if let Ok(p) = std::env::var("CRAFT_POPOVER_PIDFILE") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(runtime).join("elite/craft-popover.pid")
}

/// a raiz do /proc para a sonda (o override da porteira desloca).
fn raiz_proc() -> PathBuf {
    PathBuf::from(std::env::var("CRAFT_POPOVER_RUNTIME").unwrap_or_else(|_| "/proc".into()))
}

/// O popover VIVO do /proc: o argv decide (o comm truncado do kernel
/// mente 15 chars — quem vive é quem carrega o nome no argv[0], a
/// mesma escola do craft-pick: pid reciclado não ressuscita papel).
pub fn popover_vivo(pid: u32) -> bool {
    if !(100..=4_194_303).contains(&pid) {
        return false;
    }
    let dir = raiz_proc().join(pid.to_string());
    if !dir.is_dir() {
        return false;
    }
    if let Ok(cmdline) = std::fs::read_to_string(dir.join("cmdline")) {
        let argv0 = cmdline.split('\0').next().unwrap_or("");
        let nome = argv0.rsplit('/').next().unwrap_or("");
        if nome == "craft-portal-chooser" {
            return true;
        }
    }
    // a sonda melhor-esforço do comm (o argv nulo do kernel de era)
    if let Ok(comm) = std::fs::read_to_string(dir.join("comm")) {
        return comm.trim() == "craft-portal-chooser" || comm.trim() == "craft-portal-ch";
    }
    false
}

/// v174 — A IDENTIDADE ESTÁVEL DO TOGGLE (o réu do pisca-e-reabre do
/// dump-174: os títulos dos cards são DINÂMICOS — "Energia — bloqueio
/// 15 min · suspensão 20m", "Projeção — DP-2 ativa…" mudam a cada
/// gesto de estado e o toggle de era comparava o título CRU: depois do
/// PRIMEIRO gesto dentro do card nenhuma comparação casava mais e cada
/// clique no botão da barra nascia UM card novo). A identidade é a
/// CABEÇA do título antes do separador " — " (todo chamador da casa
/// fala o TIPO primeiro; sem separador o título inteiro É a
/// identidade — o papel do pidfile segue com o título cru).
pub fn identidade_popover(titulo: &str) -> String {
    titulo.split(" — ").next().unwrap_or(titulo).trim().to_string()
}

/// v174 — O PID É UM CHOOSER DE VERDADE NO /proc REAL (o cinto do
/// SIGTERM do toggle: o juiz dos testes fabrica o /proc de mentira pelo
/// override `CRAFT_POPOVER_RUNTIME` — o sinal SO veste quem é chooser
/// no /proc da MÁQUINA; um pid de teste emprestado nunca é morto).
fn pid_e_chooser_real(pid: u32) -> bool {
    if !(100..=4_194_303).contains(&pid) {
        return false;
    }
    let Ok(cmdline) = std::fs::read_to_string(format!("/proc/{pid}/cmdline")) else {
        return false;
    };
    let argv0 = cmdline.split('\0').next().unwrap_or("");
    argv0.rsplit('/').next().unwrap_or("") == "craft-portal-chooser"
}

/// A INSTÂNCIA ÚNICA do popover (a diretriz da casa, palavra por
/// palavra — a gramática do craft-pick): lê o pidfile; existe vivo
/// com a MESMA identidade = o TOGGLE (o velho cai, o chamador sai 0
/// SEM abrir janela); OUTRA identidade = o velho cai e o novo veste.
/// O retorno true é o "saia agora".
pub fn alterna_instancia_popover(titulo: &str) -> bool {
    let papel = std::fs::read_to_string(pidfile_popover()).unwrap_or_default();
    let mut linhas = papel.lines();
    let pid_velho: Option<u32> = linhas.next().and_then(|p| p.trim().parse().ok());
    let titulo_velho = linhas.next().unwrap_or("").to_string();
    if let Some(pid) = pid_velho {
        if popover_vivo(pid) {
            // v174 → v186 (P1.3/P1.4) — O FECHO DETERMINÍSTICO EM DUAS
            // REDES: o verbo único do bus (`BusReq::FechaOverlays`) que
            // desce gaveta/cards irmãos/painel e transmite o fecho AOS
            // MENUS DE CAMADA (o `exceto_pid` preserva o card que está
            // nascendo; `cards=true` mata o card velho) E o SIGTERM no
            // pid verificado no /proc REAL (a rede que não depende do
            // fio do velho estar vivo: o card de fio morto nunca mais
            // fica empilhado por baixo do novo — e o juiz dos testes
            // NUNCA sinaliza: o override aponta o /proc de mentira, o
            // cinto só veste o pid de verdade).
            let caminho = pidfile_popover().with_file_name("bus.sock");
            let _ = elite_core::bus::envia_req_avulso(
                &caminho,
                "craft-popover-toggle",
                elite_core::BusReq::FechaOverlays {
                    who: "craft-popover-toggle".into(),
                    exceto_pid: Some(std::process::id()),
                    cards: true,
                    painel: true,
                },
                std::time::Duration::from_millis(500),
            );
            if pid_e_chooser_real(pid) {
                let _ = unsafe { libc::kill(pid as i32, libc::SIGTERM) };
            }
            if identidade_popover(&titulo_velho) == identidade_popover(titulo) {
                // o MESMO card na tela: o toggle — fecha o velho LIMPO
                return true;
            }
        }
    }
    false
}

/// GRAVA o próprio papel no pidfile (pid + título — o toggle do
/// próximo gesto lê AQUI).
pub fn guarda_instancia_popover(titulo: &str) {
    let papel = pidfile_popover();
    if let Some(dir) = papel.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&papel, format!("{}\n{}\n", std::process::id(), titulo));
}

/// COLHE o pidfile (a SAÍDA ÚNICA: nenhum popover invisível capturando
/// ponteiro — só o DONO apaga, o substituto já nasceu com o próprio
/// papel).
pub fn colhe_pidfile_popover() {
    let papel = pidfile_popover();
    if let Ok(conteudo) = std::fs::read_to_string(&papel) {
        if conteudo.lines().next().unwrap_or("").trim()
            == std::process::id().to_string()
        {
            let _ = std::fs::remove_file(&papel);
        }
    }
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

/// C9 — o comm que o kernel entrega do gravador em /proc/<pid>/comm
/// (TASK_COMM_LEN-1 = 15 bytes: "gpu-screen-recorder" vira
/// "gpu-screen-reco"). O nome inteiro também é aceito na sonda pura.
pub const COMM_GRAVADOR: &str = "gpu-screen-reco";

fn comm_do_pid(pid: u32) -> Option<String> {
    std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .ok()
        .map(|c| c.trim().to_string())
}

fn uid_do_pid(pid: u32) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(format!("/proc/{pid}"))
        .ok()
        .map(|m| m.uid())
}

/// C9 — state + starttime (campo 22) do /proc/<pid>/stat; o comm entre
/// parênteses é pulado por rfind(')') (a escola da casa).
fn estado_e_start(pid: u32) -> Option<(char, u64)> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let fim_comm = stat.rfind(')')?;
    let mut campos = stat[fim_comm + 1..].split_whitespace();
    let estado = campos.next()?.chars().next()?;
    let inicio = campos.nth(18)?.parse::<u64>().ok()?;
    Some((estado, inicio))
}

fn start_do_pid(pid: u32) -> Option<u64> {
    let (estado, inicio) = estado_e_start(pid)?;
    if estado == 'Z' {
        None
    } else {
        Some(inicio)
    }
}

/// C9 — A IDENTIDADE PURA DO PID DO GRAVADOR: o comm tem que ser o do
/// gpu-screen-recorder (o comm do kernel, 15 bytes), o dono tem que ser
/// o nosso uid, o processo não pode ser zumbi e o starttime novo (quando
/// o pidfile o carrega) tem que bater — PID reciclado NUNCA é sinalizado.
#[allow(clippy::too_many_arguments)]
pub fn identidade_gravador(
    pid: u32,
    start_esperado: Option<u64>,
    comm: Option<&str>,
    uid_meu: u32,
    uid_proc: Option<u32>,
    estado: Option<char>,
    start_atual: Option<u64>,
) -> bool {
    if pid == 0 {
        return false;
    }
    let Some(comm) = comm else { return false };
    let comm = comm.trim();
    if comm != COMM_GRAVADOR && comm != "gpu-screen-recorder" {
        return false;
    }
    if uid_proc != Some(uid_meu) {
        return false;
    }
    if matches!(estado, None | Some('Z')) {
        return false;
    }
    let Some(atual) = start_atual else {
        return false;
    };
    match start_esperado {
        Some(esperado) => esperado == atual,
        None => true, // pidfile legado de 2 linhas não carrega starttime
    }
}

fn validar_pid_gravador(pid: u32, start_esperado: Option<u64>) -> bool {
    let comm = comm_do_pid(pid);
    let uid_meu = unsafe { libc::getuid() };
    let uid_proc = uid_do_pid(pid);
    let est = estado_e_start(pid);
    identidade_gravador(
        pid,
        start_esperado,
        comm.as_deref(),
        uid_meu,
        uid_proc,
        est.map(|(e, _)| e),
        est.map(|(_, s)| s),
    )
}

/// O pid está VIVO e é o gravador? (comm + dono + não-zumbi — o pid
/// reciclado de outro processo nunca ressuscita papel).
pub fn pid_vivo(pid: u32) -> bool {
    validar_pid_gravador(pid, None)
}

/// C9 — o pidfile da gravação: 3 linhas (pid, starttime, caminho) no
/// papel novo; o legado de 2 linhas (pid, caminho) é aceito (sem
/// starttime, a identidade ainda exige comm/dono vivos).
pub fn ler_pidfile_gravacao(papel: &str) -> Option<(u32, Option<u64>, String)> {
    let linhas: Vec<&str> = papel.lines().map(|l| l.trim()).collect();
    if linhas.is_empty() {
        return None;
    }
    let pid = linhas[0].parse::<u32>().ok().filter(|p| *p != 0)?;
    let (start, caminho) = if linhas.len() >= 3 {
        let st = linhas[1].parse::<u64>().ok()?;
        (Some(st), linhas[2])
    } else if linhas.len() == 2 {
        (None, linhas[1])
    } else {
        return None;
    };
    if caminho.is_empty() {
        return None;
    }
    Some((pid, start, caminho.to_string()))
}

/// O papel ATÔMICO da gravação (pid + starttime + caminho).
pub fn papel_gravacao(pid: u32, start: u64, arquivo: &Path) -> String {
    format!("{pid}\n{start}\n{}\n", arquivo.display())
}

/// F35 — O BINÁRIO ESTÁ NO PATH? (a sonda PURA — a porta dos testes
/// recebe os diretórios prontos): cada diretório é visitado com o nome
/// colado; só um ARQUIVO EXECUTÁVEL (o bit x de alguém) conta — o
/// diretório com o nome do gravador não é ferramenta.
pub fn executavel_em(dirs: impl IntoIterator<Item = PathBuf>, binario: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    dirs.into_iter().any(|d| {
        std::fs::metadata(d.join(binario))
            .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    })
}

/// F35 — O BINÁRIO está no PATH do dono? (o shell spawn do gravador
/// consulta o MESMO PATH — a sonda e o spawn nunca divergem).
pub fn binario_no_path(binario: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| executavel_em(std::env::split_paths(&p), binario))
        .unwrap_or(false)
}

/// F35 — O RODAPÉ DE GRAVAÇÃO NASCE? (o juízo PURO do portal): os botões
/// vestem quando o gravador está no PATH OU quando uma gravação EM CURSO
/// precisa da porta de Parar — o bin ausente nunca deixa o dono sem o
/// jeito de encerrar o que já roda.
pub fn botao_de_gravacao_visivel(gravador_no_path: bool, gravando: bool) -> bool {
    gravador_no_path || gravando
}

/// A gravação ATIVA (o estado dos botões da janela): lê o pidfile,
/// confere a IDENTIDADE do pid (comm + dono + starttime) e devolve o
/// CAMINHO em curso — Some(path) é o "gravando… <arquivo>" no rodapé;
/// None é o repouso (sem pidfile, pid morto/reciclado ou papel
/// ilegível: o estado honesto é SEMPRE derivável do chão).
pub fn gravacao_ativa(pidfile: &Path) -> Option<String> {
    let papel = std::fs::read_to_string(pidfile).ok()?;
    let (pid, start, arquivo) = ler_pidfile_gravacao(&papel)?;
    if !validar_pid_gravador(pid, start) {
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

/// C9 — o SIGINT que desce no gsr pelo kill(2) DIRETO (libc é da
/// fundação): o resultado é devolvido (0 = sinal entregue; ESRCH =
/// processo já sumiu; outro errno = falha real que preserva o pidfile).
pub fn desce_sigint(pid: i32) -> Result<(), i32> {
    let r = unsafe { libc::kill(pid, libc::SIGINT) };
    if r == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or(libc::EINVAL))
    }
}

/// C9 — serializa o inicia_gravacao (o flock do gsr.lock ao lado do
/// pidfile): dois cliques concorrentes nunca sobem dois gsr.
fn trava_gravacao(pidfile: &Path) -> Result<std::fs::File, String> {
    let lock = pidfile.with_extension("lock");
    if let Some(pai) = lock.parent() {
        std::fs::create_dir_all(pai)
            .map_err(|e| format!("a pasta do lock de gravação não nasceu: {e}"))?;
    }
    let f = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock)
        .map_err(|e| format!("o lock da gravação não abriu: {e}"))?;
    loop {
        if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX) } == 0 {
            return Ok(f);
        }
        let errno = std::io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or(libc::EINVAL);
        if errno == libc::EINTR {
            continue;
        }
        return Err(format!("o flock da gravação falhou (errno {errno})"));
    }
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
/// C9 — o lock gsr.lock serializa o par clique+spawn (o check e o
/// papel são UM gesto só).
pub fn inicia_gravacao(tela: bool) -> Result<String, String> {
    let pidfile = pidfile_gravacao();
    let _trava = trava_gravacao(&pidfile)?;
    if gravacao_ativa(&pidfile).is_some() {
        return Err("já há uma gravação ativa — pare-a primeiro (craft-portal-chooser --record stop)".into());
    }
    // pidfile obsoleto (pid morto/reciclado) não bloqueia o novo gesto
    if pidfile.exists() {
        let _ = std::fs::remove_file(&pidfile);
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
    // C9 — o starttime do gsr recém-nascido entra no papel (o pid
    // reciclado nunca é confundido com a gravação viva)
    let mut start = None;
    for _ in 0..20 {
        if let Some(s) = start_do_pid(pid) {
            start = Some(s);
            break;
        }
        if matches!(filho.try_wait(), Ok(Some(_))) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let Some(start) = start else {
        let _ = filho.kill();
        let _ = filho.wait();
        return Err("o gpu-screen-recorder não deixou /proc (subiu e morreu na hora)".into());
    };
    // o papel ATÔMICO (pid + starttime + caminho — quem PARA precisa dos TRÊS);
    // falhou o papel, o recém-nascido é colhido (nada órfão no chão)
    let corpo = papel_gravacao(pid, start, &arquivo);
    if elite_core::persist::write_atomic(&pidfile, corpo.as_bytes()).is_err() {
        let _ = filho.kill();
        let _ = filho.wait();
        return Err("o pidfile da gravação não nasceu (runtime dir ausente?)".into());
    }
    // o filho é DESAPEGADO de propósito: solta a alça SEM esperar
    // (o gsr no grupo próprio segue vivo; o /proc o confirma pela identidade)
    drop(filho);
    drop(_trava);
    notifica("Gravação iniciada — pare pelo seletor (craft-portal-chooser --record stop)");
    Ok(arquivo.display().to_string())
}

/// PARA a gravação: lê o pidfile, revalida a IDENTIDADE (comm + dono +
/// starttime), desce o SIGINT (o gsr faz o FLUSH limpo do container
/// mp4 — o SIGKILL de era deixava o arquivo sem o moov atom e a
/// gravação INTEIRA morria com ele; o INT é o aperto de mão), colhe o
/// papel e AVISA o arquivo salvo. Sem pidfile é o NO-OP HONESTO: voz
/// no papel ("nenhuma gravação ativa") e Ok — parar o que não roda
/// nunca é erro do dono. C9 — o pidfile só sai depois do sinal REAL
/// (kill == 0) ou de stale CONFIRMADO (ESRCH/identidade divergente);
/// EPERM/erro real preserva o papel e devolve Err.
pub fn para_gravacao_em(pidfile: &Path) -> Result<String, String> {
    let _trava = trava_gravacao(pidfile)?;
    let papel = match std::fs::read_to_string(pidfile) {
        Ok(p) => p,
        Err(_) => return Ok("nenhuma gravação ativa".to_string()),
    };
    let Some((pid, start, arquivo)) = ler_pidfile_gravacao(&papel) else {
        // papel ILEGÍVEL: o estado do chão manda — a gravação não
        // existe para a casa (o fóssil sai com voz)
        let _ = std::fs::remove_file(pidfile);
        return Ok("pidfile ilegível — colhido (nenhuma gravação ativa)".into());
    };
    if !validar_pid_gravador(pid, start) || pid > i32::MAX as u32 {
        // pid morto, reciclado (comm/dono/starttime divergente) ou
        // zumbi: NUNCA sinaliza inocente; o papel obsoleto é colhido
        let _ = std::fs::remove_file(pidfile);
        return Ok("pidfile obsoleto — colhido (nenhuma gravação ativa)".into());
    }
    match desce_sigint(pid as i32) {
        Ok(()) => {
            let _ = std::fs::remove_file(pidfile);
            if arquivo.is_empty() {
                notifica("Gravação parada");
            } else {
                notifica(&format!("Gravação salva em {arquivo}"));
            }
            Ok(format!("gravação parada — {arquivo}"))
        }
        Err(errno) if errno == libc::ESRCH => {
            // já tinha morrido entre a validação e o kill: stale confirmado
            let _ = std::fs::remove_file(pidfile);
            Ok("gravação já tinha encerrado — pidfile colhido".into())
        }
        Err(errno) => Err(format!(
            "o SIGINT não chegou ao gpu-screen-recorder (pid {pid}, errno {errno}) — pidfile preservado"
        )),
    }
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
            ui::abre(ui::Modo::Portal(entradas));
        }
        // ── o SELETOR UNIVERSAL (F34): a stdin é a lista, o Enter devolve
        //    o valor — as flags são julgadas ANTES de qualquer GTK (exit 2)
        Some("--pauta") => {
            let opts = match parse_pauta_args(&args[1..]) {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("craft-portal-chooser: ✖ {e}");
                    eprintln!("{USO}");
                    std::process::exit(2);
                }
            };
            // o prazo é o mesmo do portal (2s): a stdin que não fecha
            // entrega o que chegou — lista vazia é o exit 1 honesto
            let papel = le_stdin_com_prazo(std::time::Duration::from_secs(2)).unwrap_or_default();
            let itens = parse_pauta(&papel);
            if itens.is_empty() {
                eprintln!("craft-portal-chooser: a stdin não entregou item nenhum");
                std::process::exit(1);
            }
            ui::abre(ui::Modo::Pauta(itens, opts));
        }
        // ── o POPOVER NATIVO (v170.4): a folha rápida ancorada à top bar —
        //    as flags são julgadas ANTES de qualquer GTK (exit 2), a
        //    instância é ÚNICA (o pidfile: mesmo título = toggle que sai 0
        //    sem janela) e a resposta é UMA linha na stdout (0) ou o
        //    cancelar de sempre (1)
        Some("--popover") => {
            let opts = match parse_popover_args(&args[1..]) {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("craft-portal-chooser: ✖ {e}");
                    eprintln!("{USO}");
                    std::process::exit(2);
                }
            };
            // o prazo é o mesmo do portal (2s): a stdin que não fecha
            // entrega o que chegou
            let papel = le_stdin_com_prazo(std::time::Duration::from_secs(2)).unwrap_or_default();
            let titulo = opts
                .prompt
                .clone()
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| "Elite".into());
            // a INSTÂNCIA ÚNICA (a gramática do pick): o MESMO título vivo
            // é o TOGGLE — o velho morre e ESTE processo sai 0 calado
            if alterna_instancia_popover(&titulo) {
                std::process::exit(0);
            }
            let spec = match opts.formato {
                FormatoPopover::Lista => {
                    let itens = parse_pauta(&papel);
                    if itens.is_empty() {
                        eprintln!("craft-portal-chooser: a stdin não entregou item nenhum");
                        std::process::exit(1);
                    }
                    ui::PopoverSpec::Lista {
                        itens,
                        prompt: opts.prompt.clone(),
                        ativo: opts.ativo.clone(),
                        largura: opts.largura,
                        aplica: opts.aplica.clone(),
                        rele: opts.rele.clone(),
                        termina: opts.termina.clone(),
                    }
                }
                FormatoPopover::Energia => ui::PopoverSpec::Energia {
                    estado: parse_energia(&papel),
                    prompt: opts.prompt.clone(),
                    largura: opts.largura,
                    aplica: opts.aplica.clone(),
                    rele: opts.rele.clone(),
                },
            };
            guarda_instancia_popover(&titulo);
            let acao = ui::corre_popover(&spec);
            colhe_pidfile_popover();
            match acao {
                Some(ui::Acao::Escolheu(linha)) => {
                    println!("{linha}");
                    std::process::exit(0);
                }
                _ => std::process::exit(1),
            }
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

    #[test]
    fn f35_o_gravador_so_e_ferramenta_quando_e_arquivo_executavel() {
        use std::os::unix::fs::PermissionsExt;
        let dir = workdir("path");
        // o bin EXECUTÁVEL no diretório: é ferramenta
        let gsr = dir.join("gpu-screen-recorder");
        std::fs::write(&gsr, b"#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&gsr, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(executavel_em([dir.clone()], "gpu-screen-recorder"), "o bin com o bit x no diretório é o gravador");
        // o mesmo nome SEM o bit de execução: não é ferramenta (o spawn recusaria)
        std::fs::set_permissions(&gsr, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!executavel_em([dir.clone()], "gpu-screen-recorder"), "o arquivo sem +x não sobe ao clique");
        // um DIRETÓRIO com o nome do gravador não é ferramenta
        std::fs::remove_file(&gsr).unwrap();
        std::fs::create_dir_all(&gsr).unwrap();
        assert!(!executavel_em([dir.clone()], "gpu-screen-recorder"), "diretório não é binário");
        // o nome ausente em TODO o PATH: ausente (o PATH vazio idem)
        let vazio = workdir("vazio");
        assert!(!executavel_em([dir.clone(), vazio.clone()], "gpu-screen-recorder"));
        assert!(!executavel_em(Vec::<PathBuf>::new(), "gpu-screen-recorder"));
        // a ordem do PATH não muda o veredito (o segundo diretório também veste)
        std::fs::remove_dir_all(&gsr).unwrap();
        let gsr2 = vazio.join("gpu-screen-recorder");
        std::fs::write(&gsr2, b"#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&gsr2, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(executavel_em([dir.clone(), vazio.clone()], "gpu-screen-recorder"), "o PATH inteiro é vasculhado");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&vazio);
    }

    #[test]
    fn v172_janela_escolhida_do_portal_casa_titulo_no_snapshot_vivo() {
        let windows = [
            ("foot", "foot"),
            ("Meet", "Meet"),
            ("Qalculate!", "Qalculate!"),
            ("Hydra Launcher", "hydra-plus"),
        ]
        .into_iter()
        .enumerate()
        .map(|(id, (title, app_id))| elite_core::WindowInfo {
            id: id as u32 + 42,
            app_id: app_id.into(),
            title: Some(title.into()),
            focused: false,
            minimized: true,
            maximized: false,
            fullscreen: false,
            desk: None,
            on_current_workspace: Some(true),
        })
        .collect::<Vec<_>>();

        for (label, expected_id) in [
            ("foot", 42),
            ("Meet", 43),
            ("Qalculate!", 44),
            ("Hydra Launcher", 45),
        ] {
            let hash = "0123456789abcdef0123456789ABCDEF";
            let row = format!("Window: {label} ({hash})");
            let entry = parse_linhas_portal(&row).remove(0);
            assert_eq!(entry.titulo, label);
            assert_eq!(
                entry.original, row,
                "a resposta ao portal permanece byte a byte"
            );
            assert_eq!(id_janela_portal(&windows, &entry.titulo), Some(expected_id));
        }

        assert_eq!(
            parse_linhas_portal("Window: Hydra Launcher (0123-not-a-hash)")
                .remove(0)
                .titulo,
            "Hydra Launcher (0123-not-a-hash)"
        );
        assert_eq!(id_janela_portal(&[], "Hydra Launcher"), None);
    }

    #[test]
    fn f35_o_rodape_de_gravacao_segue_o_optdepends() {
        // o gravador no PATH: os botões vestem (o portal de sempre)
        assert!(botao_de_gravacao_visivel(true, false), "com o gsr no PATH o rodapé de gravação nasce");
        assert!(botao_de_gravacao_visivel(true, true));
        // o gravador AUSENTE e nada gravando: o botão morto em silêncio não nasce
        assert!(!botao_de_gravacao_visivel(false, false), "sem o gsr e sem gravação o rodapé fica só no estado");
        // o gravador AUSENTE mas uma gravação EM CURSO: o Parar segue (o dono nunca fica preso)
        assert!(botao_de_gravacao_visivel(false, true), "a gravação em curso precisa da porta de parar");
    }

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
        // C9 — o PID VIVO mas de OUTRO comm (o próprio teste): o
        // pidfile não é de gravação nenhuma — repouso honesto
        std::fs::write(&pidfile, format!("{}\n/casa/gravacao-y.mp4\n", std::process::id())).unwrap();
        assert!(gravacao_ativa(&pidfile).is_none(), "comm errado não é gravação");
        // o papel SEM caminho é meio papel: o estado honesto é repouso
        std::fs::write(&pidfile, format!("{}\n", std::process::id())).unwrap();
        assert!(gravacao_ativa(&pidfile).is_none(), "meio papel não é gravação");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn c9_a_identidade_do_gravador_exige_comm_dono_starttime() {
        // (a) o caso feliz: comm do kernel truncado (15 bytes), nosso
        // uid, processo vivo e o MESMO starttime do pidfile
        assert!(identidade_gravador(
            4242,
            Some(987_654),
            Some("gpu-screen-reco"),
            1000,
            Some(1000),
            Some('S'),
            Some(987_654),
        ));
        // o nome inteiro também passa na sonda pura
        assert!(identidade_gravador(
            4242,
            None,
            Some("gpu-screen-recorder\n"),
            1000,
            Some(1000),
            Some('S'),
            Some(123),
        ));
        // (b) comm errado (PID reciclado por outro app): NUNCA
        assert!(!identidade_gravador(
            4242,
            Some(1),
            Some("firefox"),
            1000,
            Some(1000),
            Some('S'),
            Some(1),
        ));
        // (c) dono divergente (processo de outro uid): NUNCA
        assert!(!identidade_gravador(
            4242,
            Some(1),
            Some("gpu-screen-reco"),
            1000,
            Some(0),
            Some('S'),
            Some(1),
        ));
        // (d) starttime divergente = PID reciclado: NUNCA
        assert!(!identidade_gravador(
            4242,
            Some(10),
            Some("gpu-screen-reco"),
            1000,
            Some(1000),
            Some('S'),
            Some(11),
        ));
        // (e) zumbi ou /proc sumido: NUNCA
        assert!(!identidade_gravador(
            4242,
            Some(1),
            Some("gpu-screen-reco"),
            1000,
            Some(1000),
            Some('Z'),
            Some(1),
        ));
        assert!(!identidade_gravador(
            4242,
            Some(1),
            Some("gpu-screen-reco"),
            1000,
            None,
            None,
            None,
        ));
        // (f) pidfile: 3 linhas (pid/starttime/caminho) e legado 2 linhas
        assert_eq!(
            ler_pidfile_gravacao("4242\n987654\n/casa/gravacao.mp4\n"),
            Some((4242, Some(987_654), "/casa/gravacao.mp4".to_string()))
        );
        assert_eq!(
            ler_pidfile_gravacao("4242\n/casa/gravacao.mp4\n"),
            Some((4242, None, "/casa/gravacao.mp4".to_string()))
        );
        assert!(ler_pidfile_gravacao("4242\n").is_none(), "sem caminho não nasce");
        assert!(ler_pidfile_gravacao("lixo\n").is_none());
        assert_eq!(
            papel_gravacao(4242, 987_654, Path::new("/casa/gravacao.mp4")),
            "4242\n987654\n/casa/gravacao.mp4\n"
        );
        // desce_sigint devolve o erro real (ESRCH em pid além do pid_max)
        assert_eq!(desce_sigint(i32::MAX), Err(libc::ESRCH));
    }

    #[test]
    fn c9_o_stop_preserva_ou_colhe_o_pidfile_pelo_veredito_do_chao() {
        let dir = workdir("stop-c9");
        let pidfile = dir.join("gsr.pid");
        // pidfile com pid de OUTRO comm (o próprio teste): stale
        // confirmado — NUNCA sinaliza o inocente e o papel sai
        std::fs::write(&pidfile, format!("{}\n/casa/x.mp4\n", std::process::id())).unwrap();
        let r = para_gravacao_em(&pidfile).unwrap();
        assert!(r.contains("obsoleto"), "o stale é nomeado: {r}");
        assert!(!pidfile.exists(), "o pidfile obsoleto sai do chão");
        // pidfile novo (3 linhas) com starttime errado: PID reciclado
        // também é stale — nada de kill
        let pid = std::process::id();
        let start = start_do_pid(pid).expect("o /proc/self fala starttime");
        std::fs::write(
            &pidfile,
            papel_gravacao(pid, start.wrapping_add(77), Path::new("/casa/y.mp4")),
        )
        .unwrap();
        let r2 = para_gravacao_em(&pidfile).unwrap();
        assert!(r2.contains("obsoleto"), "starttime errado é obsoleto: {r2}");
        assert!(!pidfile.exists());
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

    // ── F34: o seletor universal (o pauta) — cada teste PODE falhar ──────

    /// o argv de mentira (o `&[String]` que a argv real entrega).
    fn argv(tokens: &[&str]) -> Vec<String> {
        tokens.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn f34_o_parser_pauta_le_linhas_simples() {
        // (a) a linha simples: o rótulo é a resposta, nada mais nasce
        let itens = parse_pauta("Bloquear\nSuspender\nSaír\n");
        assert_eq!(itens.len(), 3, "uma linha, um item");
        assert_eq!(itens[0], ItemPauta {
            rotulo: "Bloquear".into(),
            valor: None,
            icone: None,
            subtitulo: None,
        });
        assert_eq!(itens[2].rotulo, "Saír", "o acento do rótulo segue inteiro");
        assert_eq!(itens[2].saida(), "Saír", "sem valor o rótulo é a stdout");
        // a stdin VAZIA (ou só silêncio) não entrega item nenhum
        assert!(parse_pauta("").is_empty());
        assert!(parse_pauta("\n \n\t\n").is_empty(), "só espaço é o silêncio do pipe");
    }

    #[test]
    fn f34_o_parser_pauta_le_o_tsv_de_dois_a_quatro_campos() {
        // (b) o TSV COMPLETO: rótulo, valor, ícone, subtítulo
        let tsv = "Bloquear\tlock\temblem-locked\tTrava a tela\n";
        let itens = parse_pauta(tsv);
        assert_eq!(
            itens,
            vec![ItemPauta {
                rotulo: "Bloquear".into(),
                valor: Some("lock".into()),
                icone: Some("emblem-locked".into()),
                subtitulo: Some("Trava a tela".into()),
            }]
        );
        assert_eq!(itens[0].saida(), "lock", "o valor é a stdout quando existe");
        // o TSV de TRÊS campos: o subtítulo é None (a cauda ausente)
        let tres = parse_pauta("Gravar\trecord\tmedia-record\n");
        assert_eq!(tres[0].valor.as_deref(), Some("record"));
        assert_eq!(tres[0].icone.as_deref(), Some("media-record"));
        assert_eq!(tres[0].subtitulo, None);
        // o TSV de DOIS campos: o ícone e o subtítulo são None
        let dois = parse_pauta("Suspender\tsuspend\n");
        assert_eq!(dois[0], ItemPauta {
            rotulo: "Suspender".into(),
            valor: Some("suspend".into()),
            icone: None,
            subtitulo: None,
        });
        // o valor VAZIO (ou só espaço) é None — o rótulo volta na ponta
        let vazio = parse_pauta("Sair\t\t\t\n");
        assert_eq!(vazio[0].valor, None, "campo vazio é None");
        assert_eq!(vazio[0].saida(), "Sair", "sem valor o rótulo é a resposta");
        assert_eq!(vazio[0].icone, None);
        assert_eq!(vazio[0].subtitulo, None);
        // o TRIM de cada campo + a linha em branco no meio é pulada
        let sujo = parse_pauta("  Terminal   \n\n  Navegador \t web  \t web-browser \t Abre a página  \n   \n");
        assert_eq!(sujo.len(), 2, "as linhas só espaço são o silêncio");
        assert_eq!(sujo[1].rotulo, "Navegador");
        assert_eq!(sujo[1].valor.as_deref(), Some("web"), "o espaço de ponta é cortado");
        assert_eq!(sujo[1].icone.as_deref(), Some("web-browser"));
        assert_eq!(sujo[1].subtitulo.as_deref(), Some("Abre a página"));
        // o `\t` LITERAL (barra + t) NÃO separa — só o TAB de verdade
        let literal = parse_pauta("Rótulo\\tvalor\n");
        assert_eq!(literal[0].rotulo, "Rótulo\\tvalor", "a sequência escapada é texto");
        assert_eq!(literal[0].valor, None);
        // a linha com o \r de era ganha o trim comum (o valor nunca
        // carrega o carriage)
        let cr = parse_pauta("Sair\tsair\r\n");
        assert_eq!(cr[0].valor.as_deref(), Some("sair"), "o \\r de ponta é cortado");
    }

    #[test]
    fn f34_o_fuzzy_casa_sem_acento_e_sem_caixa() {
        // (c) o texto com acento é lido pelo que o dono DIGITA (sem)
        assert_eq!(sem_acento("Gravação de Tela"), "gravacao de tela");
        assert_eq!(sem_acento("ÇAÇA Ñandú AÉRI"), "caca nandu aeri");
        assert_eq!(sem_acento("ÀÉÎÕÜ äëïöü"), "aeiou aeiou", "as caixas altas descem");
        assert_eq!(sem_acento("Café 42 ☕"), "cafe 42 ☕", "o resto do texto segue inteiro");
        // a substring sem acento casa (a linha de sempre)
        assert!(casa_fuzzy("Gravação de Tela", "gravacao"));
        assert!(casa_fuzzy("Gravação de Tela", "Gravacao de tela"), "a caixa é cega");
        // a SUBSEQUÊNCIA casa de verdade (os caracteres na ordem, soltos)
        assert!(casa_fuzzy("Gravação de Tela", "gvcao"));
        assert!(casa_fuzzy("Gravação de Tela", "cao de te"));
        assert!(casa_fuzzy("Gravação de Tela", "gdt"));
        assert!(casa_fuzzy("Gravação de Tela", "  gvcao  "), "o espaço do filtro é cortado");
        // a não-combinação honesta (o z não mora no texto)
        assert!(!casa_fuzzy("Gravação de Tela", "zzz"));
        assert!(!casa_fuzzy("Gravação de Tela", "gvcaoz"), "um caractere a mais mata a subsequência");
        assert!(!casa_fuzzy("Mozilla Firefox", "chrome"));
        // a inversão de ordem nunca casa (a subsequência é ORDENADA)
        assert!(!casa_fuzzy("abc", "cba"));
        // o filtro VAZIO (ou só espaço) é o reset: tudo casa
        assert!(casa_fuzzy("qualquer coisa", ""));
        assert!(casa_fuzzy("qualquer coisa", "   "));
        // e o TEXTO vazio só casa o filtro vazio
        assert!(casa_fuzzy("", ""));
        assert!(!casa_fuzzy("", "a"));
    }

    #[test]
    fn f34_o_item_casa_pelo_rotulo_pelo_valor_e_pelo_subtitulo() {
        // (c) o item casa por QUALQUER dos textos dele
        let item = ItemPauta {
            rotulo: "Bloquear".into(),
            valor: Some("lock".into()),
            icone: Some("emblem-locked".into()),
            subtitulo: Some("Trava a tela".into()),
        };
        assert!(item_casa(&item, "bloq"), "pelo rótulo");
        assert!(item_casa(&item, "lock"), "pelo VALOR (o dono digita o que lembra)");
        assert!(item_casa(&item, "trva tela"), "pelo SUBTÍTULO (fuzzy)");
        assert!(!item_casa(&item, "zzz"), "texto nenhum casa → não casa");
        // o ícone NÃO é texto de busca (o dono não digita nome de tema)
        assert!(!item_casa(&item, "emblem"));
        // o item sem valor e sem subtítulo só casa pelo rótulo
        let simples = ItemPauta {
            rotulo: "Suspender".into(),
            valor: None,
            icone: None,
            subtitulo: None,
        };
        assert!(item_casa(&simples, "susp"));
        assert!(!item_casa(&simples, "lock"));
        // e o filtro vazio casa tudo (o reset)
        assert!(item_casa(&simples, ""));
    }

    #[test]
    fn f34_a_escolha_devolve_valor_rotulo_ou_indice() {
        // (d) a stdout do pauta: o valor quando existe…
        let itens = parse_pauta("Bloquear\tlock\nSuspender\tsuspend\nSair\n");
        assert_eq!(escolha_pauta(&itens, 0, false).as_deref(), Some("lock"));
        assert_eq!(escolha_pauta(&itens, 1, false).as_deref(), Some("suspend"));
        // …o RÓTULO quando o valor é None (nunca stdout vazia)
        assert_eq!(escolha_pauta(&itens, 2, false).as_deref(), Some("Sair"));
        // o --index devolve o ÍNDICE (a posição na lista da stdin)
        assert_eq!(escolha_pauta(&itens, 0, true).as_deref(), Some("0"));
        assert_eq!(escolha_pauta(&itens, 2, true).as_deref(), Some("2"));
        // o índice FORA da lista é None (o cancelar honesto)
        assert_eq!(escolha_pauta(&itens, 3, false), None);
        assert_eq!(escolha_pauta(&itens, usize::MAX, true), None);
        assert_eq!(escolha_pauta(&[], 0, false), None, "lista vazia não tem escolha");
    }

    #[test]
    fn f34_as_flags_do_pauta_sao_julgadas_antes_da_janela() {
        // (e) SEM flags: os padrões da casa
        let opts = parse_pauta_args(&argv(&[])).unwrap();
        assert_eq!(opts, OptsPauta::default(), "os padrões são o Default");
        assert_eq!((opts.lines, opts.width, opts.index), (12, 560, false));
        assert_eq!((opts.prompt, opts.placeholder), (None, None));
        // as formas com ESPAÇO
        let o = parse_pauta_args(&argv(&["--prompt", "Para onde?", "--placeholder", "digite", "--lines", "20", "--width", "800", "--index"])).unwrap();
        assert_eq!(o.prompt.as_deref(), Some("Para onde?"));
        assert_eq!(o.placeholder.as_deref(), Some("digite"));
        assert_eq!((o.lines, o.width, o.index), (20, 800, true));
        // as formas com `=`
        let o2 = parse_pauta_args(&argv(&["--prompt=Power", "--placeholder=Busque", "--lines=7", "--width=320", "--index"])).unwrap();
        assert_eq!(o2.prompt.as_deref(), Some("Power"));
        assert_eq!(o2.placeholder.as_deref(), Some("Busque"));
        assert_eq!((o2.lines, o2.width, o2.index), (7, 320, true));
        // --lines fora da régua 1..=40 é Err (o 0 e o 99)
        for ruim in ["0", "99", "abc", "-3", ""] {
            let r = parse_pauta_args(&argv(&["--lines", ruim]));
            assert!(r.is_err(), "--lines {ruim} tem de ser Err");
            let r = parse_pauta_args(&argv(&[&format!("--lines={ruim}")]));
            assert!(r.is_err(), "--lines={ruim} tem de ser Err");
        }
        // --width fora da régua 240..=1920 é Err
        assert!(parse_pauta_args(&argv(&["--width", "239"])).is_err());
        assert!(parse_pauta_args(&argv(&["--width", "1921"])).is_err());
        assert!(parse_pauta_args(&argv(&["--width", "mil"])).is_err());
        // as bordas da régua são HONESTAS (o 1 e o 40, o 240 e o 1920)
        assert_eq!(parse_pauta_args(&argv(&["--lines", "1"])).unwrap().lines, 1);
        assert_eq!(parse_pauta_args(&argv(&["--lines", "40"])).unwrap().lines, 40);
        assert_eq!(parse_pauta_args(&argv(&["--width", "240"])).unwrap().width, 240);
        assert_eq!(parse_pauta_args(&argv(&["--width", "1920"])).unwrap().width, 1920);
        // flag SEM valor é Err (o valor não veio)
        assert_eq!(parse_pauta_args(&argv(&["--width"])), Err("--width exige um valor".into()));
        assert!(parse_pauta_args(&argv(&["--prompt"])).is_err());
        assert!(parse_pauta_args(&argv(&["--lines"])).is_err());
        // …e o token que é OUTRA flag não é valor (o --prompt recusa o
        // --lines como texto)
        assert_eq!(
            parse_pauta_args(&argv(&["--prompt", "--lines", "7"])),
            Err("--prompt exige um valor".into())
        );
        // flag DESCONHECIDA é Err com o nome (exit 2 antes de qualquer GTK)
        let r = parse_pauta_args(&argv(&["--vertical"]));
        assert_eq!(r, Err("opção desconhecida: --vertical".into()));
        assert_eq!(parse_pauta_args(&argv(&["-x"])), Err("opção desconhecida: -x".into()));
        // POSICIONAL é Err (os itens vêm da stdin, NUNCA da argv)
        let r = parse_pauta_args(&argv(&["--index", "Bloquear"]));
        assert_eq!(r, Err("argumento inesperado: Bloquear".into()));
        // a flag ERRADA depois da boa não contamina o resto (o Err é todo)
        assert!(parse_pauta_args(&argv(&["--lines", "5", "--xau"])).is_err());
    }

    #[test]
    fn f34_a_altura_do_card_sobe_com_as_linhas_e_e_presa() {
        // (f) a régua pura: 72 + linhas*48, presa em 240..=560
        assert_eq!(altura_pauta(1), 240, "1 linha: o piso de 240");
        assert_eq!(altura_pauta(4), 72 + 4 * 48, "a régua é campo + 48/linha");
        // 12 linhas = 648 → o teto de 560 (a janela nunca engole a tela)
        assert_eq!(72 + 12 * 48, 648, "o cru é 648 — a função prende");
        assert_eq!(altura_pauta(12), 560, "o teto de 560");
        assert_eq!(altura_pauta(40), 560, "40 linhas: o teto segue");
        assert_eq!(altura_pauta(0), 240, "o zero (que a argv recusa) é o piso");
        // e os padrões do Default
        let d = OptsPauta::default();
        assert_eq!((d.lines, d.width, d.index), (12, 560, false));
        assert!(d.prompt.is_none() && d.placeholder.is_none());
    }

    // ═════════════════════════════════════════════════════════════════════
    // v170.4 — O POPOVER NATIVO (a prova da frente: cada um PODE falhar)
    // ═════════════════════════════════════════════════════════════════════

    #[test]
    fn v1704_o_parser_do_popover_julga_formato_e_flags_antes_do_gtk() {
        let argv = |v: &[&str]| -> Vec<String> { v.iter().map(|s| (*s).to_string()).collect() };
        // o formato é o primeiro token: lista (padrão) e energia (a
        // largura do cartão único veste 320)
        let lista = parse_popover_args(&argv(&["lista"])).unwrap();
        assert_eq!(lista.formato, FormatoPopover::Lista);
        assert_eq!(lista.largura, 380, "a lista nasce com a largura da casa");
        let energia = parse_popover_args(&argv(&["energia"])).unwrap();
        assert_eq!(energia.formato, FormatoPopover::Energia);
        assert_eq!(energia.largura, 320, "o cartão ÚNICO da diretriz é 320");
        // sem formato veste a lista (as flags diretas são a forma curta)
        let direto = parse_popover_args(&argv(&["--prompt", "Projeção"])).unwrap();
        assert_eq!(direto.formato, FormatoPopover::Lista);
        assert_eq!(direto.prompt.as_deref(), Some("Projeção"));
        // as três flags nas duas formas (espaço e =)
        let flags = parse_popover_args(&argv(&[
            "lista",
            "--prompt",
            "Saída de áudio",
            "--ativo=bluez_output.HB200.5C",
            "--width",
            "420",
        ]))
        .unwrap();
        assert_eq!(flags.prompt.as_deref(), Some("Saída de áudio"));
        assert_eq!(flags.ativo.as_deref(), Some("bluez_output.HB200.5C"));
        assert_eq!(flags.largura, 420);
        // flag sem valor é Err com o nome
        assert_eq!(
            parse_popover_args(&argv(&["lista", "--ativo"])),
            Err("--ativo exige um valor".into())
        );
        // formato desconhecido e flag desconhecida são Err (exit 2 ANTES
        // de qualquer janela — a lei E108 da casa)
        assert!(parse_popover_args(&argv(&["menu"])).is_err());
        assert!(parse_popover_args(&argv(&["lista", "--index"])).is_err());
        // a largura fora do teto é Err (240..=960)
        assert!(parse_popover_args(&argv(&["lista", "--width", "1920"])).is_err());
        assert!(parse_popover_args(&argv(&["lista", "--width", "100"])).is_err());
    }

    #[test]
    fn v174_a_linha_do_protocolo_so_expoe_os_dois_tempos() {
        for (rotulo, v, esperado) in [
            ("Bloqueio", 1, "bloqueio 1"),
            ("Suspender", 30, "suspender 30"),
        ] {
            let linha = crate::linha_energia(rotulo, v);
            assert_eq!(linha, esperado, "o protocolo é do contrato da shell");
            let casa = linha.starts_with("bloqueio ") || linha.starts_with("suspender ");
            assert!(casa, "a linha {linha:?} morre no *) da shell");
        }
        assert_eq!(crate::linha_energia("Bloqueio", 0), "bloqueio 0");
    }

    #[test]
    fn v1706_os_dois_tipos_de_clique_julgam_antes_do_gtk() {
        // A DIRETRIZ DO DONO (a pilha dos dois tipos de clique): as
        // linhas `acao …` do rodapé da sessão são TERMINAIS (fecham e
        // entregam o foco) — nunca de estado.
        assert!(e_linha_acao("acao bloquear"));
        assert!(e_linha_acao("acao suspender"));
        assert!(e_linha_acao("acao sessao"));
        assert!(e_linha_acao("acao reiniciar"));
        assert!(e_linha_acao("acao desligar"));
        assert!(!e_linha_acao("tela 10"));
        assert!(!e_linha_acao("manter on"));
        assert!(!e_linha_acao("estender"));
        assert!(!e_linha_acao(""));
        // a lista `--termina` nomeia os valores terminais dela (o abrir
        // app pela gaveta, o wdisplays) — os outros são de estado
        let termina = vec!["wdisplays".to_string(), "gparted".to_string()];
        assert!(valor_terminal("wdisplays", &termina));
        assert!(valor_terminal("gparted", &termina));
        assert!(!valor_terminal("estender", &termina));
        assert!(!valor_terminal("espelhar", &termina));
        // a linha `acao …` é terminal MESMO sem lista nenhuma
        assert!(valor_terminal("acao bloquear", &[]));
        // o molde veste o valor CRU (a shell despedaça em palavras)
        assert_eq!(
            monta_aplica("craft-idle {valor}", "bloqueio 10"),
            "craft-idle bloqueio 10"
        );
        assert_eq!(
            monta_aplica("elite-select aplica-sink {valor}", "bluez_output.HB200.5C"),
            "elite-select aplica-sink bluez_output.HB200.5C"
        );
        assert_eq!(
            monta_aplica("craft-display-switch modo {valor}", "estender"),
            "craft-display-switch modo estender"
        );
    }

    #[test]
    fn v1706_o_parser_do_modo_estado_julga_o_molde_e_os_terminais() {
        let argv = |v: &[&str]| -> Vec<String> { v.iter().map(|s| (*s).to_string()).collect() };
        // o modo estado completo: aplica (com o {valor}), rele e termina
        let opts = parse_popover_args(&argv(&[
            "lista",
            "--aplica",
            "craft-display-switch modo {valor}",
            "--rele",
            "craft-display-switch modo",
            "--termina=wdisplays",
        ]))
        .unwrap();
        assert_eq!(
            opts.aplica.as_deref(),
            Some("craft-display-switch modo {valor}")
        );
        assert_eq!(opts.rele.as_deref(), Some("craft-display-switch modo"));
        assert_eq!(opts.termina, vec!["wdisplays".to_string()]);
        // a lista `--termina` com espaços e vazios entre vírgulas poda
        let opts = parse_popover_args(&argv(&[
            "lista",
            "--termina",
            " a , ,b , ",
        ]))
        .unwrap();
        assert_eq!(opts.termina, vec!["a".to_string(), "b".to_string()]);
        // o molde SEM o {valor} é recusado ANTES de qualquer GTK (a lei
        // E90: um molde sem payload aplicaria ESTADO ERRADO em silêncio)
        assert_eq!(
            parse_popover_args(&argv(&["lista", "--aplica", "pactl set-default-sink"])),
            Err("--aplica exige o {valor} no molde (o gesto é o payload)".into())
        );
        // o chamador LEGADO (sem as flags novas) nasce limpo — o
        // contrato de era intacto
        let velho = parse_popover_args(&argv(&["energia"])).unwrap();
        assert!(velho.aplica.is_none() && velho.rele.is_none() && velho.termina.is_empty());
        // flag sem valor é Err com o nome (a gramática de sempre)
        assert_eq!(
            parse_popover_args(&argv(&["lista", "--rele"])),
            Err("--rele exige um valor".into())
        );
        assert_eq!(
            parse_popover_args(&argv(&["lista", "--termina"])),
            Err("--termina exige um valor".into())
        );
    }

    #[test]
    fn v174_a_gramatica_da_energia_le_os_dois_degraus_e_tolerante_a_lixo() {
        // o papel CANÔNICO do craft-idle: bloqueio, suspensão e manter
        let e = parse_energia("bloqueio 15\nsuspender 30\nmanter off\n");
        assert_eq!(
            e,
            EstadoEnergia { bloqueio: 15, suspender: 30, manter: false },
            "os dois degraus e o interruptor leem da stdin"
        );
        // o manter em on (a ordem: a shell guarda os degraus e veste 0 0 0)
        let e = parse_energia("bloqueio 0\nsuspender 0\nmanter on\n");
        assert!(e.manter, "manter on veste true");
        // a linha antiga da tela é ignorada; o papel legado nunca derruba
        let e = parse_energia("tela 10\n\ncomentário solto\nlua cheia\nbloqueio 5\n");
        assert_eq!(e.bloqueio, 5);
        // a AUSENTE veste a fábrica da casa (5/20)
        assert_eq!(
            parse_energia(""),
            EstadoEnergia { bloqueio: 5, suspender: 20, manter: false }
        );
        // o valor de lixo no degrau é ignorado (o degrau veste a fábrica)
        let e = parse_energia("bloqueio xablau\n");
        assert_eq!(e.bloqueio, 5);
    }

    #[test]
    fn v174_os_presets_do_cartao_sao_os_da_diretriz_e_o_rotulo_e_humano() {
        // Bloqueio [1 5 10 15 30 ∞], Suspender [10 20 30 60 ∞]
        assert_eq!(DEGRAUS_BLOQUEIO, &[1u32, 5, 10, 15, 30, 0][..]);
        assert_eq!(DEGRAUS_SUSPENDER, &[10u32, 20, 30, 60, 0][..]);
        // o rótulo humano: minutos, horas e o ∞ (nunca "60 min" onde o
        // dono lê "1h")
        assert_eq!(rotulo_minutos(0), "∞");
        assert_eq!(rotulo_minutos(1), "1m");
        assert_eq!(rotulo_minutos(5), "5m");
        assert_eq!(rotulo_minutos(30), "30m");
        assert_eq!(rotulo_minutos(60), "1h");
        assert_eq!(rotulo_minutos(120), "2h");
        // a linha do protocolo: o valor CRU (a shell interpreta)
        assert_eq!(linha_energia("bloqueio", 0), "bloqueio 0");
    }

    #[test]
    fn v1704_a_instancia_unica_julga_o_pid_pelo_argv_e_o_pidfile_veste() {
        // o /proc de mentira da porteira: o pid com o ARGV certo vive
        let dir = std::env::temp_dir().join(format!(
            "elite-popover-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(dir.join("proc/4242")).unwrap();
        std::fs::write(
            dir.join("proc/4242/cmdline"),
            "/usr/local/bin/craft-portal-chooser\0--popover\0",
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("proc/4243")).unwrap();
        std::fs::write(dir.join("proc/4243/cmdline"), "/bin/sleep\x0060\0").unwrap();
        // o pid VIVO é o que carrega o nome no argv[0] (o comm truncado
        // de 15 chars mente — a escola do craft-pick)
        std::env::set_var("CRAFT_POPOVER_RUNTIME", dir.join("proc"));
        std::env::set_var(
            "CRAFT_POPOVER_PIDFILE",
            dir.join("elite/craft-popover.pid"),
        );
        let sock = dir.join("elite/bus.sock");
        std::fs::create_dir_all(sock.parent().unwrap()).unwrap();
        let (_server, incoming) = elite_core::bus::BusServer::start(&sock).unwrap();
        // v186 — o daemon falso responde o Ack do pedido e retransmite o
        // broadcast FechaOverlays como o nucleo real faz (o envia_req_avulso
        // do alterna espera o Ack para seguir)
        {
            let srv = std::sync::Arc::clone(&_server);
            std::thread::spawn(move || {
                while let Ok(msg) = incoming.recv() {
                    if let elite_core::bus::Incoming::Req { cliente, req_id, req } = msg {
                        let (who, cards) = match req {
                            elite_core::BusReq::FechaOverlays { who, cards, .. } => (who, cards),
                            _ => ("nao-fecha".to_string(), true),
                        };
                        srv.send_to(cliente, &elite_core::BusMsg::Ack { id: req_id, ok: true });
                        if who != "nao-fecha" {
                            srv.broadcast(&elite_core::BusMsg::FechaOverlays { who, cards });
                        }
                    }
                }
            });
        }
        let (_listener, rx) =
            elite_core::bus::BusClient::connect(&sock, "craft-popover").unwrap();
        assert!(popover_vivo(4242), "o argv do chooser é o popover vivo");
        assert!(!popover_vivo(4243), "o sleep nunca é popover");
        assert!(!popover_vivo(999_999), "pid fora do intervalo é morto");
        assert!(!popover_vivo(0), "o zero é morto");
        // o TOGGLE: o MESMO título devolve true (o chamador sai 0)
        std::fs::create_dir_all(dir.join("elite")).unwrap();
        std::fs::write(dir.join("elite/craft-popover.pid"), "4242\nProjeção\n").unwrap();
        assert!(
            alterna_instancia_popover("Projeção"),
            "mesmo título vivo = toggle (true)"
        );
        assert!(
            dir.join("elite/craft-popover.pid").exists(),
            "o toggle preserva o pidfile até o processo vivo fechar e colher"
        );
        assert!(matches!(
            rx.recv_timeout(std::time::Duration::from_secs(1)),
            Ok(elite_core::BusMsg::FechaOverlays { who, cards: true })
                if who == "craft-popover-toggle"
        ), "o toggle pede fechamento limpo pelo fio (o verbo unico do daemon)");
        // v174 — O TOGGLE DO TÍTULO DINÂMICO (a prova do dump-174: o card
        // de energia muda o título a cada gesto de estado e o toggle de
        // era NUNCA casava — cada clique no ⏻ nascia um card novo; a
        // IDENTIDADE é a cabeça antes do " — ")
        std::fs::write(
            dir.join("elite/craft-popover.pid"),
            "4242\nEnergia — bloqueio 15 min · suspensão 20 min\n",
        )
        .unwrap();
        assert!(
            alterna_instancia_popover("Energia — bloqueio 10 min · suspensão 30 min"),
            "o MESMO card com o título mudado é o toggle (a identidade casa)"
        );
        assert!(
            identidade_popover("Energia — bloqueio 15 min · suspensão 20 min") == "Energia",
            "a identidade é a cabeça do título"
        );
        assert_eq!(
            identidade_popover("Projeção — DP-2 ativa (sem segunda tela conectada)"),
            "Projeção",
            "a projeção idem — a cabeça é o TIPO do card"
        );
        assert_eq!(
            identidade_popover("Projeção"),
            "Projeção",
            "sem separador o título inteiro é a identidade"
        );
        // a instância velha colhe o próprio papel antes do novo título
        std::fs::remove_file(dir.join("elite/craft-popover.pid")).unwrap();
        // o OUTRO título: pede o fecho e segue (false — o novo veste)
        std::fs::write(dir.join("elite/craft-popover.pid"), "4242\nProjeção\n").unwrap();
        assert!(
            !alterna_instancia_popover("Energia — bloqueio 5m · suspensão 20m"),
            "outro título = substituição (false)"
        );
        // o pidfile com papel ILEGÍVEL é o repouso honesto (false, nada
        // explode)
        std::fs::write(dir.join("elite/craft-popover.pid"), "xablau\n").unwrap();
        assert!(!alterna_instancia_popover("Projeção"), "papel ilegível não mata nada");
        // o guarda_instancia escreve pid + título e o colhe_pidfile só
        // apaga o papel PRÓPRIO
        guarda_instancia_popover("Projeção");
        let papel = std::fs::read_to_string(dir.join("elite/craft-popover.pid")).unwrap();
        assert_eq!(papel, format!("{}\nProjeção\n", std::process::id()));
        colhe_pidfile_popover();
        assert!(
            !dir.join("elite/craft-popover.pid").exists(),
            "o dono colhe o próprio papel"
        );
        // o papel de TERCEIRO nunca é colhido pelo substituto
        std::fs::write(dir.join("elite/craft-popover.pid"), "1\nProjeção\n").unwrap();
        colhe_pidfile_popover();
        assert!(
            dir.join("elite/craft-popover.pid").exists(),
            "só o DONO apaga (o substituto não colhe papel alheio)"
        );
        let _ = std::fs::remove_dir_all(&dir);
        // o ambiente sai LIMPO (os testes da casa não vazam override)
        std::env::remove_var("CRAFT_POPOVER_RUNTIME");
        std::env::remove_var("CRAFT_POPOVER_PIDFILE");
    }
}
