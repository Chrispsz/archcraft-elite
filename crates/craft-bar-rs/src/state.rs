//! O NÚCLEO PURO da barra: datas pt_BR, os parsers (wpctl,
//! bluetoothctl) e os juízos de ícone/tooltip — std-only, testado sem
//! GTK (a lei do degrau).

// ELITE · craft-bar-rs — state.rs (E140). O NÚCLEO PURO da top bar:
// TUDO que a barra decide mora aqui como função std-only testável em
// qualquer lugar (a lei do degrau da dock E132 — a UI apenas VESTE as
// decisões; nenhum juízo mora na camada GTK).
//
// O QUE MORA AQUI:
//   · O RELÓGIO pt_BR DE FÁBRICA (a cura A2 do dossiê): a data é
//     composta em pt_BR pelas TABELAS da casa ("Seg, 23 Nov · 19:30")
//     — não existe locale de processo, não existe format-alt, não
//     existe o texto que muda ao clicar. O dia/mês em inglês do waybar
//     (o strftime roda no locale DO PROCESSO) morre por desenho: as
//     palavras são da casa, o texto é UM só em qualquer clique.
//   · A CONTA DO CALENDÁRIO sem dependência: dias-desde-época →
//     civil (ano/mês/dia) + dia da semana (o algoritmo de Hinnant,
//     reinterpretado por days_from_civil — a prova é o teste contra
//     datas conhecidas, inclusive o limite de ano bissexto).
//   · OS PARSERS dos aliados da casa: `wpctl get-volume` (volume+MUDO
//     em UMA linha) e `bluetoothctl show` (Powered:),
//     `craft-game pill` (o JSON mínimo do waybar: text/class/tooltip —
//     o contrato é ESTE e a barra é cliente dele, sem serde: o par
//     aspas-vírgula do "text" é o contrato estável da família).
//   · O JUÍZO DOS ÍCONES (E147 — NOMES DE ÍCONE GTK em vez dos
//     codepoints Nerd Font: a fonte GTK padrão não fala Nerd e o
//     '\uf085 2' da tela do dono era o réu — o tema Papirus/GNOME da
//     casa tem todos os nomes, o render NUNCA mais quebra).
//   · O DEBOUNCE DO DRAWER (a cura A1) MORREU com o próprio drawer: o
//     botão de apps dispara o launcher de era DIRETO (1.0-106 — o wrapper
//     craft-apps fica para o W-d do rc.xml, a barra não empurra
//     gaveta nenhuma);
//   · A BATERIA pelo /sys (capacity + status) — parâmetro path, a
//     porta dos testes.
//
// ESCOPO HONESTO (o que NÃO mora aqui — nomeado):
//   ✗ roteamento de áudio (a casa do roteador é o craft-audio-route,
//     shell, com o snapshot E139 — a barra só MOSTRA e muta);
//   ✗ o GERENCIADOR COMPLETO de redes (a porta única é o
//     elite-abre-rede: o iwgtk da comunidade abre ELE quando
//     instalado, a queda honesta veste o iwctl OFICIAL no foot —
//     E200 F2; a barra só MOSTRA e alterna o meio); 
//   ✗ o veredito do modo de jogo (o elite-daemon é o dono; a barra
//     acende o pill no SIGRTMIN+8 que ELE manda).

use std::path::Path;

use elite_core::{MediaState, MediaStatus, PowerProfile, WifiEstado};

// ── O BUS 2.0 (os estados que o daemon publica — o juízo de VESTIR) ────

/// O TEXTO DO PLAYER pelo estado do bus (F25 · 1.0-145: o daemon elege
/// UM player MPRIS pelo GetAll + PropertiesChanged e o quadro tipado
/// cruza o fio; a pílula some sem mídia válida).
///
/// A LEI DA PÍLULA NOVA:
/// · VISIBILIDADE LIMPA — `!active`, título vazio (trim) ou status
///   Stopped = None: a barra desce o contêiner INTEIRO (nenhum
///   espaçamento, margem ou borda residual); só Playing/Paused vestem;
/// · O TEXTO é "Título — Artista" com artista não vazio, ou só
///   "Título" (YouTube, navegador, Stremio e mpv raramente mandam
///   `xesam:artist`); o truncamento é por CARACTERES UTF-8 (`chars()
///   .take`) — acentos, emojis e `&`/`<`/`>` nunca quebram;
/// · O ÍCONE é a AÇÃO (⏸ tocando · ▶ pausado) e o PAUSADO veste a
///   meia-luz (o `.pausado` da folha mestra — a opacidade sutil);
/// · O TOOLTIP é limpo: o inteiro, o app AMIGÁVEL com o estado e a
///   legenda dos gestos — nunca o nome técnico org.mpris.MediaPlayer2.*;
/// · o ESCAPE é da UI (glib::markup_escape_text antes do Pango): aqui
///   o texto é cru e completo — o teste prova que ele cruza inteiro.
pub struct PilulaMidia {
    /// o ícone de AÇÃO GTK (tocando=⏸ pausa · pausado=▶ play).
    pub icone: &'static str,
    /// "Título — Artista" (ou só "Título") truncado em LARGURA_PILULA chars.
    pub texto: String,
    /// o tooltip COMPLETO em 3 linhas limpas (nada de nome técnico).
    pub tooltip: String,
    /// o estado pausado (a meia-luz sutil da pílula).
    pub pausado: bool,
}

/// a largura confortável da pílula (em CARACTERES — a contagem é UTF-8
/// segura: um emoji vale um)
pub const LARGURA_PILULA: usize = 34;

/// F25 — O TRUNCAMENTO UTF-8 SEGURO: conta CARACTERES (nunca bytes),
/// nunca parte um acento ou emoji no meio; o texto maior ganha a reticência
pub fn trunca_pilula(texto: &str, max: usize) -> String {
    let total = texto.chars().count();
    if total <= max {
        return texto.to_string();
    }
    let corte: String = texto.chars().take(max.saturating_sub(1)).collect();
    format!("{corte}…")
}

/// 1.0-109 §2.2 — O NOME AMIGÁVEL DO APP (a diretriz: o tooltip NUNCA
/// mostra org.mpris.MediaPlayer2.brave.instance15578 — mostra "Brave").
/// O juízo PURO: tira o prefixo MPRIS, tira o sufixo de instância
/// (.instanceNNNN — o contrato do MPRIS para múltiplas janelas) e veste
/// o nome da família com a inicial maiúscula (brave → Brave, mpv → mpv).
pub fn nome_amigavel(player: &str) -> String {
    let base = player
        .strip_prefix("org.mpris.MediaPlayer2.")
        .unwrap_or(player);
    let base = match base.rfind(".instance") {
        Some(pos) => &base[..pos],
        None => base,
    };
    match base {
        "firefox" => "Firefox".to_string(),
        "brave" => "Brave".to_string(),
        "chromium" => "Chromium".to_string(),
        "chrome" | "google-chrome" => "Chrome".to_string(),
        "spotify" => "Spotify".to_string(),
        "vlc" => "VLC".to_string(),
        "mpv" => "mpv".to_string(),
        "elisa" => "Elisa".to_string(),
        _ => {
            // desconhecido: a primeira letra maiúscula, o resto como o
            // player se apresentou (honesto, sem inventar)
            let mut cs = base.chars();
            match cs.next() {
                Some(p) => p.to_uppercase().collect::<String>() + cs.as_str(),
                None => "Mídia".to_string(),
            }
        }
    }
}

/// A PÍLULA pelo quadro do fio (None = a barra desce o contêiner INTEIRO).
pub fn media_pill(m: &MediaState) -> Option<PilulaMidia> {
    if !m.active || m.title.trim().is_empty() || m.status == MediaStatus::Stopped {
        return None; // sem mídia em cena: nenhum assento, nenhum espaçamento
    }
    let titulo = m.title.trim();
    let artista = m.artist.trim();
    let inteiro = if artista.is_empty() {
        titulo.to_string()
    } else {
        format!("{titulo} — {artista}")
    };
    let texto = trunca_pilula(&inteiro, LARGURA_PILULA);
    // O ÍCONE É A AÇÃO: ⏸ quando Tocando (a pausa é a promessa do clique);
    // ▶ quando Pausado ou Parado (o play convida)
    let (icone, pausado, estado) = match m.status {
        MediaStatus::Playing => ("media-playback-pause-symbolic", false, "Tocando"),
        MediaStatus::Paused => ("media-playback-start-symbolic", true, "Pausado"),
        MediaStatus::Stopped => unreachable!("o Parado desceu na porta de cima"),
    };
    let app = m
        .player_name
        .as_deref()
        .map(nome_amigavel)
        .unwrap_or_else(|| "Mídia".to_string());
    // F27 — o direito PROMETE o que o daemon hoje faz: a escada de foco
    // casa a janela pelo TÍTULO da faixa (a isolada) e só então pela
    // identidade do app — "focar a janela" é a verdade do gesto
    let tooltip = format!(
        "{inteiro}\n{app} · {estado}\nClique: Play/Pause · Scroll: Faixa · Dir.: focar a janela do player"
    );
    Some(PilulaMidia {
        icone,
        texto,
        tooltip,
        pausado,
    })
}

// 1.0-93 — AS PÍLULAS DA MESA E O TÍTULO ATIVO SAIRAM DA BARRA (a ordem
// do dono, rig da 1.0-92: os botões '1 2 3 4' duplicavam o scroll/atalhos
// do labwc e o título duplicava a moldura da janela — a troca de mesa
// mora no scroll/atalhos W-1..4 do rc.xml, a barra fica LIMPA).

// ── O RELÓGIO pt_BR (a palavra é da casa, nunca do locale) ─────────────

/// Os dias da semana ABREVIADOS em pt_BR (índice = dias-desde-época
/// mod 7, com 1970-01-01 = quinta-feira = índice 4).
pub const DIAS_PT: [&str; 7] = ["Dom", "Seg", "Ter", "Qua", "Qui", "Sex", "Sáb"];
/// Os meses ABREVIADOS em pt_BR (índice 1-12 — "Jan"… "Dez").
pub const MESES_PT: [&str; 12] = [
    "Jan", "Fev", "Mar", "Abr", "Mai", "Jun", "Jul", "Ago", "Set", "Out", "Nov", "Dez",
];

/// A DATA da casa: "Seg, 23 Nov · 19:30" (a cura A2 — o texto é UM
/// só; clicar não alterna NADA). Os argumentos são o civil + o dia da
/// semana 0-6 (Dom=0) para a porta dos testes; a UI os tira do epoch.
pub fn relogio_ptbr(wday: u32, dia: u32, mes: u32, hora: u32, min: u32) -> String {
    let wd = DIAS_PT[(wday % 7) as usize];
    let mo = MESES_PT[(mes.clamp(1, 12) - 1) as usize];
    format!("{}, {:02} {} · {:02}:{:02}", wd, dia, mo, hora, min)
}

/// O civil (ano, mês, dia) a partir dos dias-desde-época (a via
/// canônica de Hinnant — a era antes de 1970 nunca é pedida aqui, mas
/// o algoritmo cobre; o teste crava as datas conhecidas).
/// E151 — cfg(test): o binário da barra lê o relógio do glib
/// (DateTime::now_local) — a aritmética civil é dos CONTRATOS (o teste
/// crava as datas conhecidas); no release ela não existe (zero
/// dead_code na gui, a diretriz do dono).
#[cfg(test)]
pub fn civil_de_dias(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 - doe / 36524 + doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// O dia da semana (0-6, Dom=0) dos dias-desde-época: 1970-01-01 foi
/// quinta (4); o resto é a aritmética do calendário.
/// E151 — cfg(test) idem (o comentário da acima: os contratos são o
/// consumidor; o release não carrega aritmética que ninguém chama).
#[cfg(test)]
pub fn dia_semana(dias: i64) -> u32 {
    ((dias + 4).rem_euclid(7)) as u32
}

// ── O ÁUDIO pelo wpctl (a cura A3 do lado da barra) ────────────────────

/// O par (volume 0.0-1.0+over, MUDO) da linha do `wpctl get-volume`:
/// `Volume: 0.45` / `Volume: 1.50 [MUTED]`. None = saída inesperada
/// (a barra CONSERVA o estado anterior — um wpctl engasgado nunca
/// apaga o que o dono vê).
pub fn parse_volume_wpctl(s: &str) -> Option<(f64, bool)> {
    let linha = s.lines().next()?.trim();
    let resto = linha.strip_prefix("Volume:")?.trim();
    let mudo = resto.contains("[MUTED]");
    let num: &str = resto
        .split_whitespace()
        .next()
        // o sufixo '%' nunca vem do wpctl — mas se VIER (a lição do
        // craft-audio: '45%' derrubou o Python com float('45%')), a
        // casa mastiga: o juízo não morre por causa de um sufixo
        .map(|t| t.trim_end_matches('%'))?;
    let v: f64 = num.parse().ok()?;
    Some((v, mudo))
}

// E147 — O FIM DOS GLIFOS NERD FONT NA BARRA (a evidência do dono: o
// '\uf085 2' na tela era o NOME do codepoint que a fonte GTK padrão
// não contém — Inter/Adwaita Sans não fala Nerd Font; o waybar da era
// antiga só acertava porque o CSS dele pede JetBrainsMono NF por
// nome). A casa agora veste SÓ NOMES DE ÍCONE GTK (Image::from_icon_name)
// — o Papirus/GNOME da casa tem todos os nomes abaixo, o render NUNCA
// quebra de novo, e a fonte da barra é a do sistema sem juramento de
// glyph.

/// O ÍCONE do VOLUME (nome de ícone GTK, não glifo): mudo = muted ·
/// baixo (<0.34) = low · alto = high.
pub fn icone_volume(v: f64, mudo: bool) -> &'static str {
    if mudo {
        "audio-volume-muted-symbolic"
    } else if v < 0.34 {
        "audio-volume-low-symbolic"
    } else {
        "audio-volume-high-symbolic"
    }
}

/// O ÍCONE do MICROFONE: vivo = sensitivity-high · mudo = muted (o
/// realce visual do mudo é a classe .muted do CSS — a gramática vermelha).
pub fn icone_mic(mudo: bool) -> &'static str {
    if mudo {
        "microphone-sensitivity-muted-symbolic"
    } else {
        "microphone-sensitivity-high-symbolic"
    }
}

// ── A REDE PERSISTENTE (a cura A4 — o botão NUNCA sai da barra) ────────

/// O estado da rede da casa: exatamente TRÊS estados, TODOS com glifo
/// e tooltip — não existe o estado "ícone sumiu" (o waybar escondia o
/// módulo no off; aqui o assento é por construção).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoRede {
    /// cabo ethernet conectado (glifo uf6ff, o network-wired FA).
    Cabo,
    /// Wi-Fi conectado (glifo uf1eb — o tooltip leva o nome da rede).
    Wifi,
    /// sem rede NENHUMA (cabo fora + Wi-Fi desligado/sem sinal — o
    /// glifo uf92d da E134, o "Wi-Fi desligado" que o dono pediu).
    Desligado,
}

// ── 1.0-110 T1 — OS PARSERS nmcli DA BARRA MORRERAM COM O POLLER ──
//      (enterro com voz): o `nmcli -t device status` da barra era o
//      belt de 5s — o estado da rede agora é o PUSH do daemon
//      (BusMsg::Network por evento do iwd + systemd-networkd — E200
//      F2: a pilha nativa da casa; o julgamento puro
//      mora no elite-daemon::network::julga_dispositivos). O

// ── E195-b T1 — O MEIO SELECIONADO (a REDE INTELIGENTE da diretriz) ──
//      o `#netbtn` fala de MEIO, não só de estado: o dono prioriza o
//      CABO por estabilidade e o scroll troca Cabo ↔ Wi-Fi na hora —
//      o meio escolhido vive em `~/.config/elite/net-mode` (a
//      persistência da casa) e o ícone SEMPRE veste o meio SELECIONADO
//      (aceso quando o meio está conectado/online, opaco quando
//      desconectado ou desligado — o estado real chega pelo fio do
//      daemon, a escolha é do dono).

/// E195-b T1 — O meio selecionado da rede (a persistência
/// `~/.config/elite/net-mode`: "ethernet" prioriza o cabo, "wifi"
/// veste o sem fio — a troca do scroll escreve AQUI).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetMode {
    /// o CABO é o meio selecionado (a prioridade de estabilidade).
    Cabo,
    /// o Wi-Fi é o meio selecionado (a queda automática sem fio).
    Wifi,
}

/// E195-b T1 — lê o `net-mode` persistido (None = arquivo ausente ou
/// conteúdo estranho — o primeiro fio do daemon decide e persiste).
pub fn parse_net_mode(texto: &str) -> Option<NetMode> {
    match texto.trim() {
        "ethernet" => Some(NetMode::Cabo),
        "wifi" => Some(NetMode::Wifi),
        _ => None,
    }
}

/// E195-b T1 — o texto do meio (a gramática do arquivo persistido).
pub fn net_mode_texto(m: NetMode) -> &'static str {
    match m {
        NetMode::Cabo => "ethernet",
        NetMode::Wifi => "wifi",
    }
}

/// E195-b T1 — o meio de quem ACORDOU (a prioridade da diretriz: cabo
/// conectado vence SEMPRE — no boot e na chegada do fio; sem cabo o
/// sem fio veste sozinho).
pub fn modo_preferido(e: EstadoRede) -> NetMode {
    match e {
        EstadoRede::Cabo => NetMode::Cabo,
        _ => NetMode::Wifi,
    }
}

/// E195-b T1 — O ÍCONE DO MEIO SELECIONADO (a diretriz palavra por
/// palavra: exibir SEMPRE o ícone correspondente ao meio selecionado —
/// Cabo quando `ethernet`, Wi-Fi quando `wifi`; o aceso/opaco veste
/// pela classe CSS, o glifo é do MEIO).
/// F31 → F33 — O PRIMEIRO NOME DA ESCADA É O CANÔNICO (a lição em DUAS
/// doses: o □ do dump-150 provou que o tema do rig não cobria o nome
/// de era; a 1.0-152 provou que o has_icon do tema vivo MENTE sobre o
/// render — o nome que ele DIZ ter virava image-missing na cara da
/// barra). O render de agora veste a ESCADA `candidatos_icone_rede`
/// cujo primeiro degrau é SEMPRE o nome CANÔNICO standard (as três
/// famílias network-wired/wireless/offline, todas -symbolic, todas no
/// adwaita-icon-theme — pacote BASE garantido da casa) e confia na
/// CADEIA DE FALLBACK DO PRÓPRIO GTK no render (use-fallback: tema →
/// hicolor → default/Adwaita — nenhum caminho de glifo Unicode volta,
/// a era Nerd morreu na E147).
pub fn icone_rede_modo(
    m: NetMode,
    e: EstadoRede,
    wifi: Option<&WifiEstado>,
) -> &'static str {
    candidatos_icone_rede(m, e, wifi)[0]
}

/// F31 → F33 — A ESCADA DE ÍCONES DA REDE (a segunda dose do cinto
/// contra o □ quebrado: a escada F31 de `has_icon` ainda deixava o
/// image-missing vivo no rig — o IconTheme resolve um nome pelo
/// has_icon e o RENDER dele mesmo assim falha em alguns temas vivos,
/// e nenhum degrau de sinônimo é garantia de chão). A gramática F33:
/// TODO primeiro degrau é o nome CANÔNICO standard do estado — as
/// famílias network-wired/network-wireless/network-offline, todas
/// `-symbolic`, todas no adwaita-icon-theme (pacote BASE da casa,
/// elite/packages.add linha 388 — o chão é o chão de FÁBRICA, não um
/// sinônimo de terceiro); o render confia na CADEIA DE FALLBACK do
/// GTK (tema → hicolor → default/Adwaita, ligada pelo use-fallback da
/// Image — a rede de E147/E151 de sempre). O OFFLINE é um glifo
/// PRÓPRIO: EstadoRede::Desligado veste o `network-offline-symbolic`
/// em AMBOS os meios ANTES de qualquer juízo de meio (a barra de Cabo
/// de era mostrava o fio apagado mentindo 'meio desconectado' para um
/// mundo SEM rede nenhuma — o dono lê 'sem rede' no primeiro olhar).
pub fn candidatos_icone_rede(
    m: NetMode,
    e: EstadoRede,
    wifi: Option<&WifiEstado>,
) -> &'static [&'static str] {
    // F33 — O OFFLINE VESTE PRIMEIRO, EM QUALQUER MEIO (a lição da
    // 1.0-153: o estado GERAL da casa fala ANTES do meio selecionado —
    // sem cabo e sem Wi-Fi o glifo é o OFFLINE canônico, a luz apagada
    // da classe .apagado conta o resto da história)
    if e == EstadoRede::Desligado {
        return &[
            "network-offline-symbolic",
            "network-wireless-disconnected-symbolic",
            "network-wired-symbolic",
        ];
    }
    match m {
        NetMode::Cabo => {
            // o cabo é UM glifo universal (Adwaita, Papirus, hicolor)
            &[
                "network-wired-symbolic",
                "network-wired",
                "preferences-system-network",
            ]
        }
        NetMode::Wifi => {
            // F24 (1.0-144) — A CONEXÃO DO RÁDIO, NÃO DO VENCEDOR: a
            // FOTO do rádio (Powered + Station) manda; SEM foto (daemon
            // de era) o estado do vencedor veste — a tolerância de
            // sempre do fio. F33 — a escada desconectada acorda pelo
            // DISCONNECTED canônico (o standard do GTK; o offline puro
            // desce para o chão da família — a ordem de era invertia
            // os sinônimos e o tema vivo escolhia pior).
            // v162 — O SINAL REAL VESTE O GRAU DO GLIFO (a evidência do
            // dump-profundo-v161: o ícone conectado era o EXCELLENT
            // estático com o sinal caindo — hoje o /70 do kernel veste
            // a escada weak/ok/good/excellent; sem leitura o
            // excellent de era segue — a tolerância do fio)
            let conectado = wifi.map(|w| w.conectado).unwrap_or(e == EstadoRede::Wifi);
            if conectado {
                match wifi.and_then(|w| w.sinal) {
                    Some(s) if s >= 75 => &[
                        "network-wireless-signal-excellent-symbolic",
                        "network-wireless-symbolic",
                        "network-wireless-connected-symbolic",
                    ],
                    Some(s) if s >= 50 => &[
                        "network-wireless-signal-good-symbolic",
                        "network-wireless-signal-excellent-symbolic",
                        "network-wireless-symbolic",
                    ],
                    Some(s) if s >= 25 => &[
                        "network-wireless-signal-ok-symbolic",
                        "network-wireless-signal-good-symbolic",
                        "network-wireless-symbolic",
                    ],
                    Some(_) => &[
                        "network-wireless-signal-weak-symbolic",
                        "network-wireless-signal-ok-symbolic",
                        "network-wireless-symbolic",
                    ],
                    None => &[
                        "network-wireless-signal-excellent-symbolic",
                        "network-wireless-symbolic",
                        "network-wireless-connected-symbolic",
                    ],
                }
            } else {
                &[
                    "network-wireless-disconnected-symbolic",
                    "network-wireless-offline-symbolic",
                    "network-offline-symbolic",
                ]
            }
        }
    }
}

/// E195-b T1 — o meio selecionado está VIVO no estado do fio? (Cabo
/// vivo = aceso em branco; o contrário = opaco/apagado — a classe CSS
/// decide a luz, este juízo decide QUAL).
pub fn modo_vivo(m: NetMode, e: EstadoRede, wifi: Option<&WifiEstado>) -> bool {
    match m {
        NetMode::Cabo => e == EstadoRede::Cabo,
        // F24 — o meio Wi-Fi acende pela FOTO do rádio (a station
        // conectada de verdade, nunca o vencedor do assento)
        NetMode::Wifi => wifi.map(|w| w.conectado).unwrap_or(e == EstadoRede::Wifi),
    }
}

// ── E200 F2 — OS PARSERS DO connmanctl MORRERAM COM O CONNMAN (a rede ──
//      nativa da casa não tem `connmanctl technologies` para vestir: o
//      DIREITO do botão alterna a interface com o iwctl/networkctl
//      DIRETO — a direção do gesto nasce do EstadoRede que o daemon
//      publica, SEM fork de leitura — e o SCROLL só troca a preferência
//      persistida. Nenhum parser de terminal de rede vive na barra.

//      `estado_rede_nmcli`/`essid_nmcli` de era saíram junto: nenhum
//      fantasma de parser vive sem chamador na casa.

// E195-b T3 — O `icone_rede` DE ERA MORREU COM O MEIO SELECIONADO (o
// ícone da rede agora veste `icone_rede_modo`: o glifo é do MEIO
// escolhido, nunca do estado sozinho — a diretriz E195-b T1; o órfão
// sem chamador saiu na auditoria).

/// O tooltip do estado da rede (o que o dono lê ao parar o mouse).
/// 1.0-106 — O MAPA NOVO DO CLIQUE (a ordem do dono: esquerdo é o
/// SELETOR RÁPIDO da casa, meio o editor completo, direito alterna a
/// CONEXÃO ATIVA — a ação de 1 clique sem janela nenhuma).
/// E194 T4 — A FOTO COMPLETA NO TOOLTIP (a diretriz: interface, rede e
/// IP — 'enp7s0 · Cabo de casa · 192.168.0.10' na primeira linha; sem
/// foto o tooltip fala menos, NUNCA mente).
/// v165 — A PORTA DE TESTES da gramática sem sinal (a gui de produção
/// veste a sobrecarga `tooltip_rede_sinal` — este contratos de cinco
/// argumentos é o juízo do núcleo sem gui; a gui não o chama).
#[cfg_attr(feature = "gui", allow(dead_code))]
pub fn tooltip_rede(
    e: EstadoRede,
    essid: Option<&str>,
    wifi_on: Option<bool>,
    iface: Option<&str>,
    ip: Option<&str>,
) -> String {
    tooltip_rede_sinal(e, essid, wifi_on, iface, ip, None)
}

/// v162 — O TOOLTIP COM O SINAL REAL (a sobrecarga da porta de sempre:
/// o percentual 0-100 do kernel viaja na primeira linha — "Casa · 69%";
/// None = o tooltip de era, a tolerância do fio)
pub fn tooltip_rede_sinal(
    e: EstadoRede,
    essid: Option<&str>,
    wifi_on: Option<bool>,
    iface: Option<&str>,
    ip: Option<&str>,
    sinal: Option<u8>,
) -> String {
    let radio = match wifi_on {
        Some(true) => " · Wi-Fi ligado",
        Some(false) => " · Wi-Fi DESLIGADO",
        None => "",
    };
    // v179 — O MAPA ENXUTO (a prova da auditoria-178, SECAO 22: o
    // bbox do tooltip da rede media ~600px de largura — a linha do
    // mapa de gestos de era tinha 88 chars numa LINHA ÚNICA; a régua
    // nova cabe em ~60: a palavra inteira sem esticar a bolha)
    let mapa = "clique: gerenciar · direito: rádio Wi-Fi · scroll: cabo/Wi-Fi";
    let foto_limpa = match (iface, ip) {
        (Some(i), Some(p)) => format!("{i} · {p}"),
        (Some(i), None) => i.to_string(),
        (None, Some(p)) => p.to_string(),
        _ => String::new(),
    };
    // E199 F2.3 — A PRIMEIRA LINHA É DIRETA (a bancada pediu o tooltip
    // de uma linha: "Rede cabeada · <IP>" — o estado na cara, o mapa de
    // gestos vira a SEGUNDA linha discreta). v162 — o SINAL vestido na
    // cara (o dono lê a qualidade SEM abrir nada)
    match e {
        EstadoRede::Cabo => format!("Rede cabeada · {foto_limpa}{radio}\n{mapa}"),
        EstadoRede::Wifi => {
            let rede = essid.unwrap_or("Wi-Fi");
            match sinal {
                Some(s) => format!("{rede} · sinal {s}% · {foto_limpa}{radio}\n{mapa}"),
                None => format!("{rede} · {foto_limpa}{radio}\n{mapa}"),
            }
        }
        EstadoRede::Desligado => match wifi_on {
            Some(false) => format!("Wi-Fi desligado\n{mapa}"),
            _ => format!("Sem conexão{radio}\n{mapa}"),
        },
    }
}

// ── 1.0-106 — O SELETOR RÁPIDO DE REDE (o esquerdo da barra: o craft-pick
//    E195 T2 → E200 F2 — O SELETOR DE REDE CASEIRO MORREU COM O CRAFT-NET (a
//    diretriz do princípio 2: a porta de rede da barra é a FERRAMENTA
//    da comunidade — iwgtk/iwctl; os parses daqui saíram junto com o
//    elite_core::rede de era, o last-net.state, o nmcli e o connmanctl).

// ── O BLUETOOTH (o par dedicated da diretriz) ──────────────────────────

/// O Bluetooth está LIGADO na saída do `bluetoothctl show`? (procura a
/// linha "Powered: yes" — a casa só lê o estado, quem liga/desliga é o
/// blueman-manager, a ferramenta de verdade que o clique abre).
pub fn bt_ligado(saida: &str) -> bool {
    saida
        .lines()
        .any(|l| l.trim().eq_ignore_ascii_case("powered: yes"))
}

// ── E200 F2 — O powered_da_tecnologia MORREU COM O CONNMAN (a regra de
//      ouro: nenhum parser vive sem chamador — o rádio do sem fio é o
//      iwctl D-Bus do iwd, a direção do gesto nasce do EstadoRede).

// ── F4 (1.0-123) — O FEEDBACK VISUAL DO MODO DE JOGO E O ALVO DO ─────
//      DIREITO DA REDE: os dois juízos que o dump-122 nomeou DIVERGENTES
//      no uso ao vivo do rig moram AQUI como funções PURAS (a lei do
//      degrau de sempre: nenhum juízo mora na camada GTK — a UI veste).

/// F5 (1.0-124) — O RÓTULO DO PERFIL (função PURA, a porta dos testes):
/// a palavra do dono para o plano de energia do daemon — o tooltip do
/// botão de jogo carrega o perfil ESCOLHIDO na MESMA linha do estado.
pub fn rotulo_perfil(perfil: PowerProfile) -> &'static str {
    match perfil {
        PowerProfile::Performance => "Performance",
        PowerProfile::Balanced => "Balanceado",
        PowerProfile::Economy => "Economia",
    }
}

/// F5 (1.0-124) — O PASSO DO SCROLL (função PURA, a porta dos testes):
/// o scroll do botão de jogo caminha no anel Performance → Balanceado →
/// Economia → Performance; `sobe` é a direção do gesto (cima = próximo
/// do anel, baixo = o anterior — o giro tem SENTIDO, não sorte).
pub fn perfil_passo(perfil: PowerProfile, sobe: bool) -> PowerProfile {
    match (perfil, sobe) {
        (PowerProfile::Performance, true) => PowerProfile::Balanced,
        (PowerProfile::Balanced, true) => PowerProfile::Economy,
        (PowerProfile::Economy, true) => PowerProfile::Performance,
        (PowerProfile::Performance, false) => PowerProfile::Economy,
        (PowerProfile::Balanced, false) => PowerProfile::Performance,
        (PowerProfile::Economy, false) => PowerProfile::Balanced,
    }
}

/// F4 → F5 (1.0-124) — O TOOLTIP DO MODO DE JOGO (função PURA, a porta
/// dos testes): a palavra que o dono lê no hover do assento — ATIVO em
/// CAIXA ALTA quando o estágio do daemon está vestido de verdade, e o
/// PERFIL DE ENERGIA na MESMA linha (a diretriz F5: o tooltip fala
/// "Modo de jogo: ATIVO · Perfil: Performance" — o estado E o plano na
/// mesma respirada; a classe CSS `on` acende o mauve #cba6f7).
pub fn tooltip_jogo(ativa: bool, perfil: PowerProfile) -> String {
    // v179 — A SEGUNDA LINHA DOS GESTOS (a mesma régua enxuta da rede:
    // o estado na primeira linha, o mapa curto na segunda — a bolha
    // deixa de esticar 70 chars numa linha única)
    if ativa {
        format!(
            "Modo de jogo: ATIVO · Perfil: {p}\nclique: desligar · scroll: trocar perfil",
            p = rotulo_perfil(perfil)
        )
    } else {
        format!(
            "Modo de jogo: inativo · Perfil: {p}\nclique: ligar · scroll: trocar perfil",
            p = rotulo_perfil(perfil)
        )
    }
}

/// F27 (1.0-147) → v157 (E44) — O TOOLTIP DA BATERIA COM O ESTADO VIVO
/// (a diretriz dos tooltips: TODO módulo da barra descreve o que o
/// ponteiro LÊ e o que cada gesto faz — o dono consulta o estado SEM
/// clicar): o percentual, o carregando, o CONSUMO em Watts e a ETIQUETA
/// do EPP que o sysfs veste de verdade — os gestos do pill novo no fim.
pub fn tooltip_bateria(cap: u8, carregando: bool, watts: f32, epp: Option<&str>) -> String {
    let mut s = format!("Bateria · {cap}%");
    if carregando {
        s.push_str(" · carregando");
    }
    if watts > 0.0 {
        s.push_str(&format!(" · {}", fmt_watts(watts)));
    }
    if let Some(e) = epp {
        s.push_str(&format!(" · EPP {e}"));
    }
    s.push_str(" — clique/deslize: trocar o perfil · direito: o resumo falado");
    s
}

/// v157 (E44) — O RETRATO VIVO da bateria: capacidade, cabo e o CONSUMO
/// instantâneo em Watts (o pill da barra narra o que a máquina gasta).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BateriaViva {
    pub cap: u8,
    pub carregando: bool,
    pub watts: f32,
}

/// v157 — O WATT DO /sys: `power_now` (µW) é a palavra direta do
/// hardware; sem ela, a queda honesta `current_now` (µA) ×
/// `voltage_now` (µV) — µA·µV = pW, o divisor é 1e12. O sinal varia por
/// firmware (há quem negue a descarga): o ABS fala, o estado é do
/// `status`. Sem nenhum nó: 0.0 (o pill mostra só o percentual).
fn watts_da_bateria(base: &Path) -> f32 {
    let inteiro = |nome: &str| -> Option<i64> {
        std::fs::read_to_string(base.join(nome))
            .ok()?
            .trim()
            .parse::<i64>()
            .ok()
    };
    if let Some(pw) = inteiro("power_now") {
        return pw.unsigned_abs() as f32 / 1_000_000.0;
    }
    match (inteiro("current_now"), inteiro("voltage_now")) {
        (Some(i), Some(v)) => i.unsigned_abs() as f32 * v.unsigned_abs() as f32 / 1_000_000_000_000.0,
        _ => 0.0,
    }
}

/// v157 — O RETRATO COMPLETO em `base` (o diretório BAT* da vez —
/// `acha_bateria` varre o power_supply): None sem bateria legível.
pub fn le_bateria_viva(base: &Path) -> Option<BateriaViva> {
    let (cap, carregando) = le_bateria(base)?;
    Some(BateriaViva {
        cap,
        carregando,
        watts: watts_da_bateria(base),
    })
}

/// v157 — O TEXTO DO PILL: "76%" sozinho ou "76% · 7.4 W" quando o
/// hardware fala o consumo (o traço fino da casa entre os dois).
pub fn texto_bateria(bv: &BateriaViva) -> String {
    if bv.watts > 0.0 {
        format!("{}% · {}", bv.cap, fmt_watts(bv.watts))
    } else {
        format!("{}%", bv.cap)
    }
}

/// v157 — O WATT FORMATADO (uma casa decimal — a régua do pill).
pub fn fmt_watts(w: f32) -> String {
    format!("{w:.1} W")
}

/// v157 — A BATERIA DA VEZ: varre o power_supply pelo `type` (BAT0,
/// BAT1, BATC — o NOME é do fabricante, a casa lê o TIPO, nunca o
/// índice; o pill de era cravava BAT0 e sumia no rig com BAT1).
pub fn acha_bateria(power_supply: &Path) -> Option<std::path::PathBuf> {
    let rd = std::fs::read_dir(power_supply).ok()?;
    for e in rd.flatten() {
        let tipo = std::fs::read_to_string(e.path().join("type"))
            .unwrap_or_default()
            .trim()
            .to_string();
        if tipo == "Battery" {
            return Some(e.path());
        }
    }
    None
}

/// v157 — O EPP VIVO do cpu0 (a ETIQUETA da verdade: o que o sysfs veste
/// de FATO — balance_power na bateria do cabo, power na crítica,
/// performance no jogo; o perfil LÓGICO mora no bus, o EPP mora no /sys
/// e os dois conversam pelo elite-power — o pill mostra o que VESTIU).
pub fn le_epp(sys: &Path) -> Option<String> {
    let v = std::fs::read_to_string(
        sys.join("devices/system/cpu/cpu0/cpufreq/energy_performance_preference"),
    )
    .ok()?
    .trim()
    .to_string();
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

/// v157 — A ETIQUETA CURTA do EPP no pill (3-4 glifos no assento de
/// 28px; o nome COMPLETO vive no tooltip).
pub fn epp_curto(epp: &str) -> &'static str {
    match epp {
        "performance" => "PERF",
        "balance_performance" => "BAL",
        "balance_power" => "BAT",
        "power" => "ECO",
        _ => "CPU",
    }
}

/// v157 — O BRILHO VIVO: o nó de MAIOR `max_brightness` é o painel de
/// verdade (o amdgpu_bl1/intel_backlight de centenas de degraus contra
/// o acpi_video0 fantasma — a MESMA lei do elite-brightness, aqui em
/// Rust puro para o belt da barra); o percentual arredonda pra CIMA
/// (1/255 é 1%, não 0 — o piso de leitura da casa).
pub fn le_backlight_pct(backlight: &Path) -> Option<u8> {
    let rd = std::fs::read_dir(backlight).ok()?;
    let mut melhor: Option<(u64, u64)> = None;
    for e in rd.flatten() {
        let le = |n: &str| -> Option<u64> {
            std::fs::read_to_string(e.path().join(n))
                .ok()?
                .trim()
                .parse::<u64>()
                .ok()
        };
        if let (Some(max), Some(cur)) = (le("max_brightness"), le("brightness")) {
            if max == 0 {
                continue;
            }
            // (o juiz de clippy da casa: o match explícito, zero lint)
            let substitui = match melhor {
                Some((m, _)) => max > m,
                None => true,
            };
            if substitui {
                melhor = Some((max, cur));
            }
        }
    }
    let (max, cur) = melhor?;
    // v157 — o div_ceil da stdlib (a mesma cura do clippy do dump: a
    // divisão arredondada manual é o réu nomeado — 1/255 é 1%, nunca 0)
    Some(((cur * 100).div_ceil(max).min(100)) as u8)
}

/// F24 (1.0-144) — O ALVO DO DIREITO É SEMPRE O RÁDIO Wi-Fi (função
/// PURA, a porta dos testes): a diretriz da missão separa os gestos —
/// o SCROLL alterna APENAS qual meio é EXIBIDO (nunca toca no
/// adaptador), o DIREITO alterna O MEIO ATIVO DE VERDADE (o Powered
/// do iwd pelo D-Bus: o LED da placa apaga, a associação paralela
/// morre — o dono no cabo opera limpo). O alvo nasce do `Powered`
/// REAL lido do quadro: `Some(true)` = ligado → o verbo DESLIGA;
/// `Some(false)` ou `None` (desligado ou calado) → LIGA (o pedido do
/// dono acorda o que dorme — o silêncio nunca bloqueia o gesto).
/// F31 — o juízo só vive nos TESTES agora (o direito da rede fala com
/// a foto do MEIO SELECIONADO — o `alvo_radio_foto` de cima; o teste
/// dele é a porta dos testes da gramática do rádio de sempre).
#[cfg(test)]
pub fn alvo_radio(radio: Option<bool>) -> bool {
    !radio.unwrap_or(false)
}

/// F29 (1.0-149) → F31 — A AÇÃO DO DIREITO DO BOTÃO DE REDE (o
/// ISOLAMENTO ESTRITO: o botão fala SÓ com o meio que ele VESTE — a
/// lição do dump-150: o direito de era alternava o MEIO ATIVO e o
/// dono no cabo via a rota MORRER com o Wi-Fi ainda dormindo; os logs
/// fotografaram 'derrubando as conexões' — cabo down pelo networkctl
/// E rádio Powered=false no MESMO giro). A gramática nova: o net_mode
/// (o meio que o ícone veste) decide o ALVO e o ESTADO dele decide a
/// DIREÇÃO — vivo → solta, morto → religa. O Wi-Fi é do iwd SEMPRE
/// (Powered pelo D-Bus); o cabo é do networkctl SEMPRE (down/up do
/// link cabeado); NENHUM gesto toca o meio que o botão não veste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoMeio {
    /// o CABO pelo verbo do daemon (networkctl down/up — o polkit
    /// 50-elite-network autoriza o wheel sem senha)
    Ethernet(bool),
    /// o RÁDIO Wi-Fi de sempre (Powered do iwd pelo D-Bus)
    Radio(bool),
}

/// F31 — O JUÍZO PURO DO ISOLAMENTO ESTRITO (a porta dos testes): o
/// MEIO SELECIONADO (net_mode) é o alvo — cabo veste Ethernet (o estado
/// do cabo decide a direção: vivo → solta o link, morto → religa o
/// fio), Wi-Fi veste Radio (a FOTO do rádio decide: ligado → desliga,
/// desligado/calado → liga). O MEIO SELECIONADO manda, não o ativo — o
/// dono troca de alvo pelo scroll (o net-mode persiste), o direito age
/// no que o ícone veste. O outro meio JAMAIS é tocado no gesto.
pub fn alvo_meio(
    modo: NetMode,
    rede: EstadoRede,
    radio: Option<bool>,
) -> AcaoMeio {
    match modo {
        NetMode::Cabo => AcaoMeio::Ethernet(rede != EstadoRede::Cabo),
        NetMode::Wifi => AcaoMeio::Radio(alvo_radio_foto(rede, radio)),
    }
}

/// F31 — a FOTO do rádio para o juízo do toggle (a foto do daemon manda;
/// sem foto, o estado do vencedor é a tolerância de sempre do fio).
fn alvo_radio_foto(rede: EstadoRede, radio: Option<bool>) -> bool {
    match radio {
        Some(ligado) => !ligado,
        None => rede != EstadoRede::Wifi,
    }
}

// ── O JSON MÍNIMO da família (game) ──────────────────────

/// E195-b T2 — O PRIMEIRO DEVICE da saída do `bluetoothctl devices
/// [Connected|Paired]` (a linha `Device AA:BB:CC:DD:EE:FF Nome` — o
/// scroll do #btbtn conecta/desconecta o ÚLTIMO pareado: a lista do
/// bluetoothctl nasce do mais recente; None = lista vazia).
pub fn primeiro_device(saida: &str) -> Option<(&str, &str)> {
    for linha in saida.lines() {
        let linha = linha.trim();
        let Some(resto) = linha.strip_prefix("Device ") else {
            continue;
        };
        // o MAC é o primeiro token do resto; o nome é tudo que sobra (a
        // linha só com o MAC é honesta: o nome vazio, nunca None)
        let (mac, nome) = resto.split_once(char::is_whitespace).unwrap_or((resto, ""));
        return Some((mac, nome.trim()));
    }
    None
}

// ── E196 A1 — O LIMIAR DO GESTO DE SCROLL (a diretriz da blindagem: o
//      EventControllerScroll do GTK4 emita TANTO deltas de roda (±1.0
//      por entalhe, ScrollUnit::Wheel) QUANTO deltas fracionários do
//      trackpad (ScrollUnit::Smooth, ~0.1 por evento); os botões de
//      TROCA — rede, jogo, bluetooth, mídia — só vestem o gesto com
//      `dy.abs() >= 0.5`: o micro-delta do trackpad encostado NÃO vira
//      troca acidental e a rajada fracionária longa não soma trocas
//      duplas no mesmo gesto (o debounce de 350/400/300ms segue como
//      o freio de sempre — o limiar é o primeiro portão dele).

/// E196 A1 — o delta do scroll É um gesto de troca? (a diretriz
/// palavra por palavra: mínimo `dy.abs() >= 0.5` somado ao debounce —
/// o entalhe da roda vale, o eco fracionário do trackpad não).
pub fn dy_de_gesto(dy: f64) -> bool {
    dy.abs() >= 0.5
}

// E198 T3 — O JSON_TEXT DO WAYBAR MORREU COM O PILL (a bancada 1.0-115:
// nenhum chamador vivo — o estado do jogo é o FIO GameMode do bus e a
// pílula MPRIS é o MediaState do elite-core; o parser de era, a METADE
// do glifo duplo — o eco do 'craft-game pill' vestia glifo Nerd que a
// fonte da casa não tem — foi sepultado COM VOZ, junto com o caminho
// SIGRTMIN+8 que o consumia na ui.rs e o teste que o contratava).

// ── E149 → E200 F2 · O MAPA DIRETO (a diretriz do dono: o clique
//    ESQUERDO abre a FERRAMENTA de verdade do módulo — pwvucontrol/
//    iwgtk/blueman — e o DIREITO a ação rápida; os popovers
//    customizados da casa morreram com os parsers de LISTA deles — o
//    parse do rádio do nmcli (`parse_wifi_radio`) morreu JUNTO com o
//    NetworkManager, e o do ConnMan morreu com o ConnMan: o toggle de
//    E200 lê a DIREÇÃO no EstadoRede do fio do daemon, nunca um
//    parser residente de era) ────────────────────────────────────

// ── E149 · A FOTO DE ÁUDIO (o NÚCLEO PURO que alimenta o ÍCONE do
//    botão e os toggles rápidos — o mixer completo mora no pwvucontrol,
//    a ferramenta dedicada que o clique esquerdo abre; os defaults dos
//    dois lados seguem sendo a verdade que a barra veste) ────────────

/// Um dispositivo de áudio do `wpctl status` (nome do nó, volume,
/// mudo, é o padrão? — o id PipeWire era da era das listas; o ícone
/// da barra só veste os defaults, E149).
#[derive(Debug, Clone, PartialEq)]
pub struct DispositivoAudio {
    pub nome: String,
    pub vol: f64,
    pub mudo: bool,
    pub padrao: bool,
}

/// O PARSE do `wpctl status` (as seções Sinks: e Sources: da árvore;
/// as linhas de dados têm a forma `│ ├─ * 76. nome [vol: 0.60]` — o
/// '*' é o padrão, o id é o primeiro número do texto, o nome vai até o
/// `[vol:`; `[MUTED]` quando presente é a verdade do mudo). As linhas
/// "Monitor of" (loopback de sink dentro de Sources) SAEM — não são
/// dispositivo escolhível, é o eco da saída.
pub fn parse_wpctl_status(saida: &str) -> (Vec<DispositivoAudio>, Vec<DispositivoAudio>) {
    let mut sinks: Vec<DispositivoAudio> = Vec::new();
    let mut fontes: Vec<DispositivoAudio> = Vec::new();
    let mut secao = 0u8; // 0 = fora · 1 = Sinks · 2 = Sources
    for linha in saida.lines() {
        let t = linha.trim();
        // a árvore do wpctl veste os dois lados da linha (│ ├─ … ─): o
        // CABEÇALHO é julgado pelos glifos FORA (os dados entram pela
        // porta da parse_linha_dispositivo, que lê a linha crua)
        let fim = t
            .trim_start_matches(|c: char| {
                c == '│' || c == '├' || c == '└' || c == '─' || c == ' '
            })
            .trim_end_matches(|c: char| {
                c == '│' || c == '├' || c == '└' || c == '─' || c == ' '
            });
        let fim = fim.trim();
        if fim == "Sinks:" {
            secao = 1;
            continue;
        }
        if fim == "Sources:" {
            secao = 2;
            continue;
        }
        if fim == "Devices:"
            || fim == "Endpoints:"
            || fim == "Streams:"
            || fim == "Audio"
            || fim == "Video"
            || fim == "Settings"
        {
            secao = 0;
            continue;
        }
        if secao == 0 {
            continue;
        }
        if let Some(d) = parse_linha_dispositivo(linha) {
            if d.nome.starts_with("Monitor of") {
                continue;
            }
            if secao == 1 {
                sinks.push(d);
            } else {
                fontes.push(d);
            }
        }
    }
    (sinks, fontes)
}

/// UMA linha de dispositivo do wpctl status (a porta dos testes):
/// devolve o DispositivoAudio ou None quando a linha não é de dados.
pub fn parse_linha_dispositivo(linha: &str) -> Option<DispositivoAudio> {
    // o id é o PRIMEIRO número seguido de ponto (os glifos da árvore
    // nunca são dígitos — a fronteira é honesta)
    let chars: Vec<char> = linha.chars().collect();
    let mut i = 0usize;
    while i < chars.len() && !chars[i].is_ascii_digit() {
        i += 1;
    }
    if i >= chars.len() {
        return None;
    }
    while i < chars.len() && chars[i].is_ascii_digit() {
        i += 1;
    }
    // o ponto + o espaço fecham o id ("76. "); sem eles é lixo (ex.: um
    // número no meio de um cabeçalho). O NÚMERO em si era o id PipeWire
    // das listas — o ícone da barra não o usa mais (E149), mas a
    // VALIDAÇÃO do formato segue: o ponto é a fronteira honesta.
    if i + 1 > chars.len() || chars.get(i) != Some(&'.') {
        return None;
    }
    i += 1; // o ponto
    while i < chars.len() && chars[i] == ' ' {
        i += 1;
    }
    let limite = chars[..i].iter().map(|c| c.len_utf8()).sum::<usize>();
    let padrao = linha[..limite.min(linha.len())].contains('*');
    let resto: String = chars[i..].iter().collect();
    let resto = resto.trim();
    // o nome vai até o "[vol:" (sem ele a linha não é de dispositivo)
    let (nome, vol, mudo) = {
        let k = resto.find("[vol:")?;
        let nome = resto[..k].trim();
        let depois = &resto[k..];
        let mudo = depois.contains("[MUTED]");
        let num: String = depois
            .trim_start_matches("[vol:")
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        (nome.to_string(), num.parse::<f64>().unwrap_or(0.0), mudo)
    };
    if nome.is_empty() {
        return None;
    }
    Some(DispositivoAudio {
        nome,
        vol,
        mudo,
        padrao,
    })
}

// ── A BATERIA pelo /sys (a porta path-parametrizada dos testes) ────────

/// (capacidade %, carregando) da fonte — None sem bateria (desktop:
/// o pill NEM NASCE, o assento não existe por desenho).
pub fn le_bateria(base: &Path) -> Option<(u8, bool)> {
    let cap: u8 = std::fs::read_to_string(base.join("capacity"))
        .ok()?
        .trim()
        .parse()
        .ok()?;
    let status = std::fs::read_to_string(base.join("status"))
        .unwrap_or_default()
        .trim()
        .to_string();
    Some((cap, status == "Charging" || status == "Full"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── o relógio pt_BR: a PALAVRA é da casa ──────────────────────────

    #[test]
    fn relogio_ptbr_a_data_que_nunca_muda_de_texto() {
        // 2026-11-23 é segunda-feira; 19:30 — a cara exata do dossiê
        assert_eq!(relogio_ptbr(1, 23, 11, 19, 30), "Seg, 23 Nov · 19:30");
        assert_eq!(relogio_ptbr(0, 4, 7, 9, 5), "Dom, 04 Jul · 09:05");
        assert_eq!(relogio_ptbr(6, 31, 12, 23, 59), "Sáb, 31 Dez · 23:59");
        // o dia da semana fora do range não pânico (clamp honesto do
        // índice — a UI nunca manda lixo, mas o núcleo não morre por ele)
        // 8 % 7 = 1 = Seg (o clamp do índice é honesto)
        assert_eq!(relogio_ptbr(8, 1, 1, 0, 0), "Seg, 01 Jan · 00:00");
    }

    #[test]
    fn e196_o_limiar_do_gesto_come_o_eco_do_trackpad() {
        // E196 A1 — o entalhe da RODA é gesto (±1.0 por evento); o eco
        // fracionário do trackpad (~0.1 por evento do ScrollUnit::Smooth)
        // NÃO veste troca nenhuma — o limiar de 0.5 é o primeiro portão
        assert!(dy_de_gesto(1.0));
        assert!(dy_de_gesto(-1.0));
        assert!(dy_de_gesto(0.5));
        assert!(dy_de_gesto(-0.5));
        assert!(!dy_de_gesto(0.49));
        assert!(!dy_de_gesto(-0.49));
        assert!(!dy_de_gesto(0.1));
        assert!(!dy_de_gesto(0.0));
        // a fronteira é o ABS (a direção do gesto nunca decide o limiar)
        assert_eq!(dy_de_gesto(-0.6), dy_de_gesto(0.6));
    }

    // ── E195-b T1 — A REDE INTELIGENTE (o meio selecionado; os testes do
    //      connmanctl de era morreram com o ConnMan — E200 F2) ──────────

    // ── F4 (1.0-123) — O FEEDBACK DO JOGO E O ALVO DO DIREITO (os dois ─
    //      juízos que o dump-122 nomeou: a regressão vira teste) ────────

    #[test]
    fn f4_o_tooltip_do_jogo_fala_o_estado_na_cara() {
        // ATIVO em caixa alta quando vestido; inativo no equilíbrio — o
        // dono lê o estado no hover, a classe CSS `on` acende o mauve;
        // F5: o PERFIL DE ENERGIA viaja na MESMA linha do estado
        let ligado = tooltip_jogo(true, PowerProfile::Performance);
        let parado = tooltip_jogo(false, PowerProfile::Balanced);
        assert!(ligado.starts_with("Modo de jogo: ATIVO · Perfil: Performance"));
        assert!(parado.starts_with("Modo de jogo: inativo · Perfil: Balanceado"));
        // o jogo ATIVO sobrepõe o plano, mas o tooltip fala o perfil ESCOLHIDO
        let eco = tooltip_jogo(true, PowerProfile::Economy);
        assert!(eco.contains("Perfil: Economia"), "o perfil escolhido segue visível: {eco}");
        // os dois falam o mapa de gestos (o clique veste o toggle)
        assert!(ligado.contains("clique"));
        assert!(parado.contains("clique"));
    }

    #[test]
    fn f24_o_direito_da_rede_alveja_o_radio_de_verdade() {
        // F24 — o alvo do DIREITO é o RÁDIO (Powered real): ligado →
        // desliga; desligado OU calado → liga (o gesto nunca morre no
        // silêncio — o dono que pede acorda o que dorme)
        assert!(!alvo_radio(Some(true)), "rádio ligado → o verbo DESLIGA");
        assert!(alvo_radio(Some(false)), "rádio desligado → o verbo LIGA");
        assert!(alvo_radio(None), "calado (sem foto) → o verbo LIGA");
    }

    #[test]
    fn f31_o_direito_da_rede_e_do_meio_isolado() {
        // F31 — O ISOLAMENTO ESTRITO (a lição do dump-150: o direito de
        // era alternava o MEIO ATIVO — o dono no cabo via a rota MORRER
        // com o Wi-Fi dormindo e o log fotografou os DOIS meios caindo
        // no mesmo giro). A gramática nova: o net_mode decide o ALVO,
        // o ESTADO dele decide a DIREÇÃO — o outro meio JAMAIS é tocado
        // · CABO selecionado + cabo vivo → solta o link (rede cai com o
        //   link, SEM tocar o rádio — quem quiser o rádio faz o scroll)
        assert_eq!(
            alvo_meio(NetMode::Cabo, EstadoRede::Cabo, Some(true)),
            AcaoMeio::Ethernet(false),
            "cabo selecionado vivo → solta o link (o gesto é SÓ do cabo)"
        );
        // · CABO selecionado + cabo MORTO → religa o fio (o Wi-Fi segue
        //   no ar — o gesto nunca derruba o meio que o botão não veste)
        assert_eq!(
            alvo_meio(NetMode::Cabo, EstadoRede::Wifi, Some(true)),
            AcaoMeio::Ethernet(true),
            "cabo selecionado morto (Wi-Fi no ar) → religa o fio SEM tocar o rádio"
        );
        assert_eq!(
            alvo_meio(NetMode::Cabo, EstadoRede::Desligado, Some(false)),
            AcaoMeio::Ethernet(true),
            "cabo selecionado offline → o networkctl up devolve o fio"
        );
        // · Wi-Fi selecionado + rádio aceso → desliga o rádio (SÓ o
        //   Powered do iwd — o cabo de baixo segue respirando)
        assert_eq!(
            alvo_meio(NetMode::Wifi, EstadoRede::Wifi, Some(true)),
            AcaoMeio::Radio(false),
            "Wi-Fi selecionado com rádio aceso → desliga o rádio (o cabo não é tocado)"
        );
        assert_eq!(
            alvo_meio(NetMode::Wifi, EstadoRede::Wifi, Some(false)),
            AcaoMeio::Radio(true),
            "Wi-Fi selecionado com rádio apagado (foto velha) → LIGA o rádio"
        );
        // · Wi-Fi selecionado + SEM foto do daemon: o estado do vencedor
        //   é a tolerância de sempre (rede Wifi = conectado = desliga)
        assert_eq!(
            alvo_meio(NetMode::Wifi, EstadoRede::Cabo, None),
            AcaoMeio::Radio(true),
            "Wi-Fi selecionado, sem foto, cabo no ar → LIGA o rádio (o silêncio nunca bloqueia o gesto)"
        );
        assert_eq!(
            alvo_meio(NetMode::Wifi, EstadoRede::Wifi, None),
            AcaoMeio::Radio(false),
            "Wi-Fi selecionado, sem foto, rede Wi-Fi → desliga (o vencedor é a tolerância)"
        );
        assert_eq!(
            alvo_meio(NetMode::Wifi, EstadoRede::Desligado, None),
            AcaoMeio::Radio(true),
            "Wi-Fi selecionado offline → acorda o rádio"
        );
    }

    #[test]
    fn f33_a_escada_da_rede_acorda_pelo_nome_canonico() {
        // F33 — o primeiro degrau é o nome CANÔNICO standard de SEMPRE
        // (o adwaita-icon-theme BASE da casa tem as três famílias; o
        // has_icon do tema vivo é preferência, o use-fallback do render
        // é a garantia — o □ do rig 1.0-152 morre aqui)
        let wifi_off = WifiEstado { powered: true, conectado: false, ssid: None, sinal: None };
        let wifi_on = WifiEstado { powered: true, conectado: true, ssid: Some("Casa".into()), sinal: None };
        // o CABO é a escada canônica curta de sempre
        let escada = candidatos_icone_rede(NetMode::Cabo, EstadoRede::Cabo, Some(&wifi_on));
        assert_eq!(escada[0], "network-wired-symbolic", "o primeiro degrau do cabo é o canônico");
        assert_eq!(escada.len(), 3, "a escada tem chão de fábrica (adwaita)");
        // Wi-Fi CONECTADO: acorda pelo excellent-signal e cai no wireless puro
        let escada = candidatos_icone_rede(NetMode::Wifi, EstadoRede::Wifi, Some(&wifi_on));
        assert_eq!(escada[0], "network-wireless-signal-excellent-symbolic");
        assert!(escada.contains(&"network-wireless-symbolic"), "o wireless puro é o degrau universal");
        // Wi-Fi DESCONECTADO: acorda pelo DISCONNECTED canônico (o
        // standard do GTK — a escada de era abria pelo sinônimo errado)
        let escada = candidatos_icone_rede(NetMode::Wifi, EstadoRede::Wifi, Some(&wifi_off));
        assert_eq!(escada[0], "network-wireless-disconnected-symbolic");
        assert!(escada.contains(&"network-offline-symbolic"), "o offline puro é o chão da caída");
        // a foto do rádio manda no conectado (a F24 de sempre)
        assert_eq!(
            candidatos_icone_rede(NetMode::Wifi, EstadoRede::Cabo, Some(&wifi_on))[0],
            "network-wireless-signal-excellent-symbolic",
            "rádio conectado com cabo no ar → o glifo do Wi-Fi é o conectado (a FOTO manda)"
        );
    }

    #[test]
    fn f33_o_offline_veste_o_glifo_proprio_em_qualquer_meio() {
        // F33 — SEM cabo e SEM Wi-Fi o botão veste o OFFLINE canônico nos
        // DOIS meios (a barra de Cabo de era vestia o network-wired
        // APAGADO — mentia 'meio desconectado' para um mundo SEM rede)
        let wifi_off = WifiEstado { powered: false, conectado: false, ssid: None, sinal: None };
        for m in [NetMode::Cabo, NetMode::Wifi] {
            let escada = candidatos_icone_rede(m, EstadoRede::Desligado, Some(&wifi_off));
            assert_eq!(
                escada[0],
                "network-offline-symbolic",
                "o meio {m:?} offline veste o glifo STANDARD de offline (o estado GERAL fala primeiro)"
            );
            // a caída cobre os dois mundos (o sem fio e o fio)
            assert!(escada.contains(&"network-wireless-disconnected-symbolic"));
            assert!(escada.contains(&"network-wired-symbolic"));
        }
        // mesmo com a FOTO do rádio acesa, o estado GERAL manda: offline
        // é offline (o juízo do glifo vem ANTES do meio selecionado)
        let foto_estranha = WifiEstado { powered: true, conectado: true, ssid: None, sinal: None };
        assert_eq!(
            candidatos_icone_rede(NetMode::Wifi, EstadoRede::Desligado, Some(&foto_estranha))[0],
            "network-offline-symbolic",
            "o estado GERAL veste antes da foto do meio"
        );
    }

    #[test]
    fn f33_todo_primeiro_degrau_e_um_canonico_standard_symbolic() {
        // F33 — o primeiro degrau de TODA escada possível é um nome
        // `-symbolic` STANDARD das TRÊS famílias canônicas do GTK
        // (network-wired/wireless/offline): o has_icon pode MENTIR
        // sobre o render em temas vivos — o nome canônico + a cadeia de
        // fallback do GTK é a ÚNICA garantia contra o image-missing
        let wifi_off = WifiEstado { powered: true, conectado: false, ssid: None, sinal: None };
        let wifi_on = WifiEstado { powered: true, conectado: true, ssid: Some("Casa".into()), sinal: None };
        for (m, e, w) in [
            (NetMode::Cabo, EstadoRede::Cabo, Some(&wifi_on)),
            (NetMode::Cabo, EstadoRede::Wifi, Some(&wifi_on)),
            (NetMode::Cabo, EstadoRede::Desligado, Some(&wifi_off)),
            (NetMode::Wifi, EstadoRede::Cabo, Some(&wifi_on)),
            (NetMode::Wifi, EstadoRede::Wifi, Some(&wifi_on)),
            (NetMode::Wifi, EstadoRede::Wifi, Some(&wifi_off)),
            (NetMode::Wifi, EstadoRede::Desligado, Some(&wifi_off)),
            // sem foto do rádio: o estado do vencedor é a tolerância
            (NetMode::Wifi, EstadoRede::Wifi, None),
            (NetMode::Wifi, EstadoRede::Desligado, None),
            (NetMode::Cabo, EstadoRede::Desligado, None),
        ] {
            let primeiro = icone_rede_modo(m, e, w);
            assert!(
                primeiro.ends_with("-symbolic"),
                "o degrau {primeiro} não é -symbolic (o standard do GTK é a gramática)"
            );
            assert!(
                ["network-wired", "network-wireless", "network-offline"]
                    .iter()
                    .any(|familia| primeiro.starts_with(familia)),
                "o degrau {primeiro} não é das famílias canônicas do adwaita"
            );
        }
    }

    #[test]
    fn e195b_o_net_mode_fala_a_gramatica_do_arquivo() {
        // o arquivo persistido é uma palavra: ethernet/wifi (com espaços
        // de sobra — a escrita da casa pode ter newline no fim)
        assert_eq!(parse_net_mode("ethernet"), Some(NetMode::Cabo));
        assert_eq!(parse_net_mode("wifi\n"), Some(NetMode::Wifi));
        assert_eq!(parse_net_mode("  wifi  "), Some(NetMode::Wifi));
        // conteúdo estranho: None (o primeiro fio decide e persiste)
        assert_eq!(parse_net_mode(""), None);
        assert_eq!(parse_net_mode("eth"), None);
        assert_eq!(parse_net_mode("nmi de era"), None);
        // o texto é o INVERSO exato (a ida e a volta fecham o círculo)
        for m in [NetMode::Cabo, NetMode::Wifi] {
            assert_eq!(parse_net_mode(net_mode_texto(m)), Some(m));
        }
    }

    #[test]
    fn e195b_o_cabo_e_a_prioridade_de_quem_acorda() {
        // a diretriz: no boot (ou na chegada do fio) o CABO conectado
        // vence SEMPRE; sem cabo o sem fio veste sozinho
        assert_eq!(modo_preferido(EstadoRede::Cabo), NetMode::Cabo);
        assert_eq!(modo_preferido(EstadoRede::Wifi), NetMode::Wifi);
        assert_eq!(modo_preferido(EstadoRede::Desligado), NetMode::Wifi);
    }

    fn wifi_estado(powered: bool, conectado: bool) -> WifiEstado {
        WifiEstado { powered, conectado, ssid: None, sinal: None }
    }

    // ── v162 — O SINAL REAL: a escada do glifo + o tooltip com o % ─────

    fn wifi_com_sinal(sinal: Option<u8>) -> WifiEstado {
        WifiEstado { powered: true, conectado: true, ssid: Some("Casa".into()), sinal }
    }

    #[test]
    fn v162_a_escada_do_glifo_veste_o_grau_do_sinal() {
        // a evidência do dump-profundo-v161: o ícone conectado era o
        // EXCELLENT estático — hoje o sinal do kernel veste o degrau
        let ok = |s: u8| candidatos_icone_rede(NetMode::Wifi, EstadoRede::Wifi, Some(&wifi_com_sinal(Some(s))))[0];
        assert_eq!(ok(100), "network-wireless-signal-excellent-symbolic", "≥75 = excellent");
        assert_eq!(ok(75), "network-wireless-signal-excellent-symbolic");
        assert_eq!(ok(74), "network-wireless-signal-good-symbolic", "50-74 = good");
        assert_eq!(ok(50), "network-wireless-signal-good-symbolic");
        assert_eq!(ok(49), "network-wireless-signal-ok-symbolic", "25-49 = ok");
        assert_eq!(ok(25), "network-wireless-signal-ok-symbolic");
        assert_eq!(ok(24), "network-wireless-signal-weak-symbolic", "<25 = weak");
        assert_eq!(ok(0), "network-wireless-signal-weak-symbolic");
        // sem leitura: o EXCELLENT de era (a tolerância do fio)
        let sem = candidatos_icone_rede(NetMode::Wifi, EstadoRede::Wifi, Some(&wifi_com_sinal(None)))[0];
        assert_eq!(sem, "network-wireless-signal-excellent-symbolic");
    }

    #[test]
    fn v162_o_tooltip_veste_o_sinal_na_primeira_linha() {
        // "Casa · sinal 69% · wlp3s0 · IP" — o dono lê a qualidade SEM abrir nada
        let t = tooltip_rede_sinal(
            EstadoRede::Wifi,
            Some("Casa"),
            Some(true),
            Some("wlp3s0"),
            Some("192.168.1.10"),
            Some(69),
        );
        assert!(t.starts_with("Casa · sinal 69% · wlp3s0 · 192.168.1.10"), "o % na cara: {t}");
        // sem leitura: a primeira linha de era (a tolerância do fio)
        let sem = tooltip_rede_sinal(EstadoRede::Wifi, Some("Casa"), Some(true), None, None, None);
        assert!(sem.starts_with("Casa · ") && !sem.contains("sinal"), "sem sinal = o texto de era: {sem}");
        // o cabo não fala de sinal (a régua é do rádio)
        let cabo = tooltip_rede_sinal(EstadoRede::Cabo, None, Some(true), Some("enp7s0"), None, Some(50));
        assert!(cabo.starts_with("Rede cabeada · enp7s0"), "o cabo segue o texto de era: {cabo}");
    }

    #[test]
    fn e195b_o_icone_e_do_meio_selecionado() {
        // a diretriz palavra por palavra: o glifo veste o MEIO, nunca o
        // estado do OUTRO (cabo selecionado = glifo de fio, sempre).
        // F33 — o OFFLINE é a exceção da diretriz NOVA: estado GERAL
        // Desligado veste o glifo de SEM REDE em qualquer meio (o fio
        // apagado mentia 'meio desconectado' para um mundo sem rede)
        assert_eq!(icone_rede_modo(NetMode::Cabo, EstadoRede::Cabo, None), "network-wired-symbolic");
        assert_eq!(icone_rede_modo(NetMode::Cabo, EstadoRede::Wifi, None), "network-wired-symbolic");
        assert_eq!(icone_rede_modo(NetMode::Cabo, EstadoRede::Desligado, None), "network-offline-symbolic");
        // wifi selecionado: sinal quando vivo, desconectado quando não
        // (SEM foto do rádio: o estado do vencedor veste — a tolerância)
        assert_eq!(
            icone_rede_modo(NetMode::Wifi, EstadoRede::Wifi, None),
            "network-wireless-signal-excellent-symbolic"
        );
        assert_eq!(
            icone_rede_modo(NetMode::Wifi, EstadoRede::Desligado, None),
            "network-offline-symbolic"
        );
        // F33 — o standard do GTK é o DISCONNECTED canônico (o glifo
        // do MEIO sem foto calada; o offline puro desce na escada)
        assert_eq!(
            icone_rede_modo(NetMode::Wifi, EstadoRede::Cabo, None),
            "network-wireless-disconnected-symbolic"
        );
    }

    #[test]
    fn f24_o_icone_do_meio_wifi_le_a_foto_do_radio_nao_o_vencedor() {
        // A EVIDÊNCIA do dump-143: cabo E Wi-Fi conectados — o vencedor
        // Cabo deixava o glifo Wi-Fi mentindo 'offline'. A FOTO do rádio
        // manda: conectado de verdade acende o sinal MESMO com o cabo
        // vencendo o assento do juízo
        let vivo = wifi_estado(true, true);
        assert_eq!(
            icone_rede_modo(NetMode::Wifi, EstadoRede::Cabo, Some(&vivo)),
            "network-wireless-signal-excellent-symbolic",
            "o rádio conectado acende — o vencedor Cabo não mente mais"
        );
        // rádio LIGADO sem conexão: desconectado honesto (não é
        // 'desligado' — F33: o CANÔNICO do GTK é o disconnected, o
        // offline puro desce para o chão da família)
        let solto = wifi_estado(true, false);
        assert_eq!(
            icone_rede_modo(NetMode::Wifi, EstadoRede::Cabo, Some(&solto)),
            "network-wireless-disconnected-symbolic"
        );
        // rádio DESLIGADO: offline do mesmo jeito (o tooltip fala a
        // diferença — o glifo da casa tem DUAS luzes, o texto as TRÊS;
        // F33 — o estado GERAL Desligado veste o OFFLINE canônico)
        let apagado = wifi_estado(false, false);
        assert_eq!(
            icone_rede_modo(NetMode::Wifi, EstadoRede::Desligado, Some(&apagado)),
            "network-offline-symbolic"
        );
    }

    #[test]
    fn e195b_a_luz_acende_so_no_meio_selecionado_vivo() {
        // aceso em branco quando o meio SELECIONADO está conectado;
        // opaco quando desconectado ou desligado (o outro meio vivo
        // NÃO acende o assento do meio escolhido)
        assert!(modo_vivo(NetMode::Cabo, EstadoRede::Cabo, None));
        assert!(modo_vivo(NetMode::Wifi, EstadoRede::Wifi, None));
        assert!(!modo_vivo(NetMode::Cabo, EstadoRede::Wifi, None));
        assert!(!modo_vivo(NetMode::Cabo, EstadoRede::Desligado, None));
        assert!(!modo_vivo(NetMode::Wifi, EstadoRede::Cabo, None));
        assert!(!modo_vivo(NetMode::Wifi, EstadoRede::Desligado, None));
        // F24 — a luz do meio Wi-Fi vem da FOTO do rádio: conectado de
        // verdade acende MESMO com o cabo vencendo o assento
        let vivo = WifiEstado { powered: true, conectado: true, ssid: None, sinal: None };
        assert!(modo_vivo(NetMode::Wifi, EstadoRede::Cabo, Some(&vivo)));
        let solto = WifiEstado { powered: true, conectado: false, ssid: None, sinal: None };
        assert!(!modo_vivo(NetMode::Wifi, EstadoRede::Cabo, Some(&solto)));
    }

    // ── E195-b T2 — A SIMETRIA DE 3 GESTOS (bluetooth/jogo) ─────────

    #[test]
    fn e195b_o_primeiro_device_do_bluetoothctl() {
        // a lista do `bluetoothctl devices` (a mais recente primeiro —
        // o scroll conecta/desconecta o ÚLTIMO pareado)
        let lista = "Device F8:5C:7D:2A:1B:9E Headset Arkemia\nDevice 4C:87:5D:11:22:33 Teclado da mesa\n";
        assert_eq!(
            primeiro_device(lista),
            Some(("F8:5C:7D:2A:1B:9E", "Headset Arkemia"))
        );
        // o nome pode ter espaços (o MAC é o PRIMEIRO token — o resto
        // é o nome inteiro, com as pontas aparadas)
        let um = "Device 11:22:33:44:55:66 Mouse sem fio da mesa\n";
        assert_eq!(
            primeiro_device(um),
            Some(("11:22:33:44:55:66", "Mouse sem fio da mesa"))
        );
        // lista vazia/estranha: None (não há device para conversar)
        assert_eq!(primeiro_device(""), None);
        assert_eq!(primeiro_device("sem device nenhum"), None);
        // linha com o MAC sozinho: o nome vazio é honesto
        assert_eq!(
            primeiro_device("Device 00:11:22:33:44:55 \n"),
            Some(("00:11:22:33:44:55", ""))
        );
    }

    #[test]
    fn f5_o_passo_do_scroll_caminha_no_anel_dos_perfis() {
        // o anel completo na direção de SUBIR (o giro da roda para cima)
        assert_eq!(perfil_passo(PowerProfile::Performance, true), PowerProfile::Balanced);
        assert_eq!(perfil_passo(PowerProfile::Balanced, true), PowerProfile::Economy);
        assert_eq!(perfil_passo(PowerProfile::Economy, true), PowerProfile::Performance);
        // o anel na direção de DESCER (o giro tem SENTIDO)
        assert_eq!(perfil_passo(PowerProfile::Performance, false), PowerProfile::Economy);
        assert_eq!(perfil_passo(PowerProfile::Balanced, false), PowerProfile::Performance);
        assert_eq!(perfil_passo(PowerProfile::Economy, false), PowerProfile::Balanced);
        // o rótulo do dono veste cada perfil (o tooltip fala a palavra)
        assert_eq!(rotulo_perfil(PowerProfile::Performance), "Performance");
        assert_eq!(rotulo_perfil(PowerProfile::Balanced), "Balanceado");
        assert_eq!(rotulo_perfil(PowerProfile::Economy), "Economia");
    }

    #[test]
    fn civil_e_dia_semana_as_datas_conhecidas() {
        // 1970-01-01 (quinta) até 2026-11-23 (segunda): o par civil ×
        // dia-da-semana provado nas duas pontas e no bissexto 2024
        assert_eq!(civil_de_dias(0), (1970, 1, 1));
        assert_eq!(dia_semana(0), 4); // quinta
        // 2026-11-23 = dia 20.780 desde a época (o dump 192038 é a testemunha)
        let (a, m, d) = civil_de_dias(20_780);
        assert_eq!((a, m, d), (2026, 11, 23));
        assert_eq!(dia_semana(20_780), 1); // segunda
        // 2024-02-29 (o bissexto que separa os que sabem dos que chutam)
        let (a2, m2, d2) = civil_de_dias(19_782);
        assert_eq!((a2, m2, d2), (2024, 2, 29));
        // vésperas de mês/ano: 1999-12-31 e 2000-01-01
        assert_eq!(civil_de_dias(10_956), (1999, 12, 31));
        assert_eq!(civil_de_dias(10_957), (2000, 1, 1));
        assert_eq!(dia_semana(10_957), 6); // sábado
    }

    // ── E147 · o wpctl status: a central de áudio pelo parse PURO ──────

    #[test]
    fn wpctl_status_o_parse_dos_dois_lados() {
        // o cenário DO DUMP do dono (20261124-204130): analógico interno,
        // HDMI e o sink do microfone USB; fonte mono do Fifine
        let saida = "Audio\n ├─ API: v4\n │\n ├─ Sinks:\n │  │\n \
            │  ├─ * 80. alsa_output.pci-0000_0c_00.4.analog-stereo [vol: 0.60]\n \
            │  ├─ 76. alsa_output.pci-0000_0a_00.1.hdmi-stereo-extra3 [vol: 0.74]\n \
            │  │\n ├─ Sources:\n │  │\n \
            │  ├─ * 1101. alsa_input.usb-MV-SILICON_fifine_Microphone_20190808-00.mono-fallback [vol: 0.80]\n \
            │  ├─ 1102. Monitor of alsa_output.pci-0000_0c_00.4.analog-stereo [vol: 0.60]\n \
            │  │\n ├─ Devices:\n │\n └─ Settings:";
        let (sinks, fontes) = parse_wpctl_status(saida);
        assert_eq!(sinks.len(), 2, "monitor NUNCA entra em sinks");
        assert_eq!(fontes.len(), 1, "o Monitor of é o eco da saída — fora");
        let padrao = sinks.iter().find(|d| d.padrao).unwrap();
        assert_eq!(
            padrao.nome,
            "alsa_output.pci-0000_0c_00.4.analog-stereo"
        );
        assert_eq!(padrao.vol, 0.60);
        let hdmi = sinks.iter().find(|d| !d.padrao).unwrap();
        assert!(hdmi.nome.contains("hdmi-stereo-extra3"));
        assert!(!hdmi.padrao);
        let mic = &fontes[0];
        assert!(mic.nome.contains("fifine"));
    }

    #[test]
    fn wpctl_status_o_mudo_e_a_arvore_vazia() {
        let saida = "Sinks:\n * 9. nome [vol: 0.50] [MUTED]\n 10. outro [vol: 1.50]\n";
        let (sinks, fontes) = parse_wpctl_status(saida);
        assert!(fontes.is_empty());
        assert_eq!(sinks.len(), 2);
        assert!(sinks[0].mudo);
        assert_eq!(sinks[0].vol, 0.50);
        assert_eq!(sinks[1].vol, 1.50);
        assert!(!sinks[1].mudo);
        // linhas de cabeçalho/árvore nunca viram dispositivo
        let (s, f) = parse_wpctl_status("Sinks:\n │  │\n\nSources:\n");
        assert!(s.is_empty() && f.is_empty());
    }

    // ── o wpctl: volume + MUDO em uma linha ─────────────────────────

    #[test]
    fn wpctl_volume_e_mudo_nas_duas_caras() {
        assert_eq!(parse_volume_wpctl("Volume: 0.45\n"), Some((0.45, false)));
        assert_eq!(
            parse_volume_wpctl("Volume: 1.50 [MUTED]\n"),
            Some((1.50, true))
        );
        // a lição do craft-audio E138: um sufixo '%' NUNCA mais derruba
        // o juízo (o Python morreu de float('45%'))
        assert_eq!(parse_volume_wpctl("Volume: 45%\n"), Some((45.0, false)));
        // lixo absoluto: None (o estado anterior CONSERVADO pela UI)
        assert_eq!(parse_volume_wpctl(""), None);
        assert_eq!(parse_volume_wpctl("erro: nenhum dispositivo\n"), None);
        assert_eq!(parse_volume_wpctl("Volume: abc\n"), None);
    }

    #[test]
    fn icones_de_audio_e_mic_sao_nomes_gtk() {
        assert_eq!(icone_volume(0.45, true), "audio-volume-muted-symbolic");
        assert_eq!(icone_volume(0.20, false), "audio-volume-low-symbolic");
        assert_eq!(icone_volume(0.80, false), "audio-volume-high-symbolic");
        assert_eq!(icone_mic(false), "microphone-sensitivity-high-symbolic");
        assert_eq!(icone_mic(true), "microphone-sensitivity-muted-symbolic");
    }

    // ── 1.0-110 T1 — O TESTE nmcli_os_tres_estados MORREU COM O PARSER:
    //      o julgamento Cabo/Wifi/Offline é o MESMO de sempre e mora
    //      AGORA no elite-daemon::network::julga_dispositivos (testado
    //      LÁ contra o NM DeviceType/State do D-Bus — o belt de nmcli
    //      da barra foi quem morreu, o ícone é o push do fio).

    #[test]
    fn icones_e_tooltips_da_rede() {
        // E195-b T3 — os glifos de era saíram com o `icone_rede` órfão:
        // o ícone da rede veste o MEIO SELECIONADO (o teste crava a
        // família visual no `e195b_o_icone_e_do_meio_selecionado`).
        assert!(tooltip_rede(EstadoRede::Wifi, Some("Casa 5G"), None, None, None)
            .starts_with("Casa 5G"));
        // E195 T2 — O MAPA NOVO DO CLIQUE no tooltip (a ferramenta
        // COMPLETA da comunidade — connman-gtk/connmanctl na porta)
        assert!(tooltip_rede(EstadoRede::Desligado, None, None, None, None)
            .contains("clique: gerenciar"));
        // 1.0-104 — O RÁDIO DO Wi-Fi TEM VOZ MESMO COM O CABO (o dono lê o
        // estado do rádio no tooltip do ícone do fio — sem adivinhar)
        let cabo_wifi_off = tooltip_rede(EstadoRede::Cabo, None, Some(false), None, None);
        assert!(cabo_wifi_off.contains("Wi-Fi DESLIGADO"), "{cabo_wifi_off}");
        let cabo_wifi_on = tooltip_rede(EstadoRede::Cabo, None, Some(true), None, None);
        assert!(cabo_wifi_on.contains("Wi-Fi ligado"), "{cabo_wifi_on}");
        // sem a verdade do rádio (nmcli calado): o tooltip segue honesto —
        // sem AFIRMAR estado do rádio (só o gesto de sempre segue na frase)
        assert!(
            !tooltip_rede(EstadoRede::Cabo, None, None, None, None).contains("Wi-Fi ligado"),
            "sem leitura não há afirmação"
        );
        assert!(
            !tooltip_rede(EstadoRede::Cabo, None, None, None, None).contains("Wi-Fi DESLIGADO"),
            "sem leitura não há afirmação"
        );
        // o off com o rádio desligado NOMEIA o réu (quem clicou lê o feito)
        let off_radio = tooltip_rede(EstadoRede::Desligado, None, Some(false), None, None);
        assert!(off_radio.contains("Wi-Fi desligado"), "{off_radio}");
        // E194 T4 — A FOTO COMPLETA NO TOOLTIP (interface · rede · IP —
        // 'enp7s0:ethernet:connected' com o IP na cara do dono)
        let foto = tooltip_rede(
            EstadoRede::Cabo,
            Some("Cabo de casa"),
            None,
            Some("enp7s0"),
            Some("192.168.0.10"),
        );
        assert!(foto.contains("enp7s0 · 192.168.0.10"), "{foto}");
        let wifi_foto = tooltip_rede(
            EstadoRede::Wifi,
            Some("Casa 5G"),
            None,
            Some("wlp5s0"),
            Some("192.168.1.42"),
        );
        assert!(wifi_foto.starts_with("Casa 5G · wlp5s0 · 192.168.1.42"), "{wifi_foto}");
        // sem IP: a interface fala, sem mentir o resto
        let so_iface = tooltip_rede(EstadoRede::Cabo, Some("Cabo"), None, Some("enp7s0"), None);
        assert!(so_iface.contains("enp7s0") && !so_iface.contains("· ·"), "{so_iface}");
    }

    // ── F25 (1.0-145) — A PÍLULA DO QUADRO NOVO ──────────────────────────

    // ── F27 (1.0-147) — o tooltip da bateria com o estado vivo ──

    #[test]
    fn f27_o_tooltip_da_bateria_conta_o_estado() {
        // v157 — o tooltip ganha o WATT, o EPP e os gestos do pill novo
        assert_eq!(
            tooltip_bateria(84, false, 0.0, None),
            "Bateria · 84% — clique/deslize: trocar o perfil · direito: o resumo falado"
        );
        assert_eq!(
            tooltip_bateria(21, true, 4.2, Some("balance_power")),
            "Bateria · 21% · carregando · 4.2 W · EPP balance_power — clique/deslize: trocar o perfil · direito: o resumo falado"
        );
    }

    // ── v157 (E44) — o pill da bateria viva e o do brilho ────────────

    #[test]
    fn v157_a_bateria_viva_le_o_sys_de_papel() {
        let dir = std::env::temp_dir().join(format!("craft-bar-batviva-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("capacity"), "40\n").unwrap();
        std::fs::write(dir.join("status"), "Discharging\n").unwrap();
        // a palavra direta: power_now em µW (7.4 W)
        std::fs::write(dir.join("power_now"), "7400000\n").unwrap();
        let bv = le_bateria_viva(&dir).expect("bateria legível");
        assert_eq!(bv.cap, 40);
        assert!(!bv.carregando);
        assert!((bv.watts - 7.4).abs() < 0.01, "watts {}", bv.watts);
        // a queda honesta: current_now (µA) × voltage_now (µV) = pW
        std::fs::remove_file(dir.join("power_now")).unwrap();
        std::fs::write(dir.join("current_now"), "-2000000\n").unwrap();
        std::fs::write(dir.join("voltage_now"), "7700000\n").unwrap();
        let bv = le_bateria_viva(&dir).expect("bateria legível");
        assert!((bv.watts - 15.4).abs() < 0.01, "watts fallback {}", bv.watts);
        // o texto do pill: percentual sozinho quando o hardware não fala
        std::fs::remove_file(dir.join("current_now")).unwrap();
        std::fs::remove_file(dir.join("voltage_now")).unwrap();
        let bv = le_bateria_viva(&dir).expect("bateria legível");
        assert_eq!(bv.watts, 0.0);
        assert_eq!(texto_bateria(&bv), "40%");
        std::fs::write(dir.join("power_now"), "7420000\n").unwrap();
        assert_eq!(texto_bateria(&le_bateria_viva(&dir).unwrap()), "40% · 7.4 W");
        // sem bateria legível: None (o pill nem nasce)
        assert_eq!(le_bateria_viva(&dir.join("nao-existe")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn v157_acha_bateria_le_o_tipo_nunca_o_indice() {
        let dir = std::env::temp_dir().join(format!("craft-bar-achabat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // o rig com BAT1 (o nome do fabricante varia — o TIPO é a lei)
        std::fs::create_dir_all(dir.join("BAT1")).unwrap();
        std::fs::create_dir_all(dir.join("AC")).unwrap();
        std::fs::write(dir.join("BAT1/type"), "Battery\n").unwrap();
        std::fs::write(dir.join("BAT1/capacity"), "55\n").unwrap();
        std::fs::write(dir.join("AC/type"), "Mains\n").unwrap();
        let achada = acha_bateria(&dir).expect("a BAT1 pelo type");
        assert!(achada.ends_with("BAT1"), "achou {:?}", achada);
        // só tomada: nenhuma bateria
        std::fs::remove_dir_all(dir.join("BAT1")).unwrap();
        assert_eq!(acha_bateria(&dir), None);
        // o galpão vazio/ausente: None honesto
        assert_eq!(acha_bateria(&dir.join("nao-existe")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn v157_o_epp_curto_e_o_backlight_vivo() {
        // a etiqueta curta do EPP (os 3-4 glifos do assento de 28px)
        assert_eq!(epp_curto("performance"), "PERF");
        assert_eq!(epp_curto("balance_performance"), "BAL");
        assert_eq!(epp_curto("balance_power"), "BAT");
        assert_eq!(epp_curto("power"), "ECO");
        assert_eq!(epp_curto("desconhecido"), "CPU");
        // o EPP vivo do cpu0 (o rig de papel)
        let dir = std::env::temp_dir().join(format!("craft-bar-epp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let no = dir.join("devices/system/cpu/cpu0/cpufreq");
        std::fs::create_dir_all(&no).unwrap();
        assert_eq!(le_epp(&dir), None); // sem o nó: None honesto
        std::fs::write(no.join("energy_performance_preference"), "balance_power\n").unwrap();
        assert_eq!(le_epp(&dir).as_deref(), Some("balance_power"));
        // o brilho: o nó de MAIOR max_brightness é o painel de verdade
        let bl = dir.join("class/backlight");
        std::fs::create_dir_all(bl.join("amdgpu_bl1")).unwrap();
        std::fs::create_dir_all(bl.join("acpi_video0")).unwrap();
        std::fs::write(bl.join("amdgpu_bl1/max_brightness"), "255\n").unwrap();
        std::fs::write(bl.join("amdgpu_bl1/brightness"), "128\n").unwrap();
        std::fs::write(bl.join("acpi_video0/max_brightness"), "100\n").unwrap();
        std::fs::write(bl.join("acpi_video0/brightness"), "50\n").unwrap();
        assert_eq!(le_backlight_pct(&bl), Some(51), "128/255 → 51% (o nó de 255 vence)");
        std::fs::write(bl.join("amdgpu_bl1/brightness"), "1\n").unwrap();
        assert_eq!(le_backlight_pct(&bl), Some(1), "1/255 → 1% (nunca 0 — o piso de leitura)");
        assert_eq!(le_backlight_pct(&dir.join("vazio")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn midia(status: MediaStatus, titulo: &str, artista: &str) -> MediaState {
        MediaState {
            active: true,
            player_name: Some("org.mpris.MediaPlayer2.firefox".into()),
            status,
            title: titulo.into(),
            artist: artista.into(),
            can_next: true,
            can_previous: true,
            can_play_pause: true,
        }
    }

    #[test]
    fn f25_o_pill_da_midia_do_bus() {
        let m = midia(MediaStatus::Playing, "Need 2", "Pinegrove");
        let pill = media_pill(&m).unwrap();
        assert_eq!(pill.texto, "Need 2 — Pinegrove");
        assert_eq!(pill.icone, "media-playback-pause-symbolic");
        assert!(!pill.pausado);
        assert_eq!(
            pill.tooltip,
            "Need 2 — Pinegrove\nFirefox · Tocando\nClique: Play/Pause · Scroll: Faixa · Dir.: focar a janela do player"
        );
        // o PAUSADO veste o ▶ e a meia-luz
        let pill2 = media_pill(&midia(MediaStatus::Paused, "Need 2", "Pinegrove")).unwrap();
        assert_eq!(pill2.icone, "media-playback-start-symbolic");
        assert!(pill2.pausado);
        assert!(pill2.tooltip.contains("Firefox · Pausado"));
        // SEM artista (YouTube, navegador, Stremio, mpv): só o título
        let sem_artista = media_pill(&midia(MediaStatus::Playing, "ZELDA MULTIPLAYER", "")).unwrap();
        assert_eq!(sem_artista.texto, "ZELDA MULTIPLAYER");
        assert_eq!(sem_artista.tooltip.lines().next(), Some("ZELDA MULTIPLAYER"));
        // o título com espaços: o trim veste
        assert_eq!(media_pill(&midia(MediaStatus::Playing, "  Faixa  ", "  Artista ")).unwrap().texto, "Faixa — Artista");
    }

    #[test]
    fn f25_a_pilula_desce_limpa_sem_midia_valida() {
        // o quadro inativo (a aba fechada, o último player morto): None
        assert!(media_pill(&MediaState::vazio()).is_none());
        // ativo com título vazio ou só espaços: None (a regra da aba fechada)
        assert!(media_pill(&midia(MediaStatus::Playing, "", "Pinegrove")).is_none());
        assert!(media_pill(&midia(MediaStatus::Paused, "   ", "")).is_none());
        // inativo mesmo com título (o daemon nunca manda, mas a barra não veste)
        let inativo = MediaState { active: false, ..midia(MediaStatus::Playing, "Need 2", "") };
        assert!(media_pill(&inativo).is_none());
        // o Parado com título NÃO veste a pílula (a arbitragem do daemon
        // nunca o elege; a barra é o segundo cinto)
        assert!(media_pill(&midia(MediaStatus::Stopped, "Need 2", "")).is_none(), "o Parado não é mídia em cena");
    }

    #[test]
    fn f25_o_truncamento_e_utf8_seguro_e_os_caracteres_especiais_cruzam_inteiros() {
        // o truncamento conta CARACTERES: 34 emojis valem 34 (não 68 bytes)
        let emojis: String = "🎮".repeat(40);
        let t = trunca_pilula(&emojis, LARGURA_PILULA);
        assert_eq!(t.chars().count(), LARGURA_PILULA);
        assert!(t.ends_with('…'));
        assert!(t.chars().all(|c| c == '🎮' || c == '…'), "nenhum emoji partido");
        // o limite exato não ganha reticências
        let exato: String = "a".repeat(LARGURA_PILULA);
        assert_eq!(trunca_pilula(&exato, LARGURA_PILULA), exato);
        // os caracteres especiais do Pango cruzam crus e INTEIROS até o
        // limite (o escape é o gesto da UI — glib::markup_escape_text)
        let especial = "Tom & Jerry <3AC/DC> 🎮🔥 — çãéõ";
        let t = trunca_pilula(especial, LARGURA_PILULA);
        assert_eq!(t, especial, "o texto curto cruza inteiro");
        assert!(t.contains('&') && t.contains('<') && t.contains('>'));
        // um título longo com acentos: o corte nunca parte um char
        let longo = "ÇÃÉÕ".repeat(20);
        let t = trunca_pilula(&longo, LARGURA_PILULA);
        assert_eq!(t.chars().count(), LARGURA_PILULA);
        assert!(t.chars().all(|c| "ÇÃÉÕ…".contains(c)));
        // a pílula com o texto longo: o tooltip leva o INTEIRO, o rótulo o corte
        let pill = media_pill(&midia(MediaStatus::Playing, &longo, "")).unwrap();
        assert_eq!(pill.texto.chars().count(), LARGURA_PILULA);
        assert_eq!(pill.tooltip.lines().next(), Some(longo.as_str()));
        // um teto mínimo nunca pânica
        assert_eq!(trunca_pilula("abc", 1), "…");
        assert_eq!(trunca_pilula("abc", 0), "…");
    }

    #[test]
    fn bluetooth_o_powered_da_verdade() {
        let on = "Controller 00:11:22:33:44:55\n\tPowered: yes\n\tDiscovering: no\n";
        assert!(bt_ligado(on));
        let off = "Controller 00:11:22:33:44:55\n\tPowered: no\n";
        assert!(!bt_ligado(off));
        assert!(!bt_ligado("No default controller available"));
        assert!(!bt_ligado(""));
    }

    // E198 T3 — o teste do json_text morreu com o parser (o pill waybar
    // de era não tem mais consumidor na barra: ver o túmulo no corpo)

    // ── a bateria pelo /sys ────────────────────────────────────────────

    #[test]
    fn bateria_do_sys_pela_porta_path() {
        let dir = std::env::temp_dir().join(format!("craft-bar-bat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("capacity"), "76\n").unwrap();
        std::fs::write(dir.join("status"), "Discharging\n").unwrap();
        assert_eq!(le_bateria(&dir), Some((76, false)));
        std::fs::write(dir.join("status"), "Charging\n").unwrap();
        assert_eq!(le_bateria(&dir), Some((76, true)));
        // sem o arquivo: None (desktop — o pill nem nasce)
        assert_eq!(le_bateria(&dir.join("nao-existe")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn o_nome_amigavel_da_familia() {
        // a instância do Brave (YouTube Music) veste o nome da loja
        assert_eq!(
            nome_amigavel("org.mpris.MediaPlayer2.brave.instance15578"),
            "Brave"
        );
        assert_eq!(nome_amigavel("org.mpris.MediaPlayer2.firefox"), "Firefox");
        assert_eq!(nome_amigavel("org.mpris.MediaPlayer2.chromium"), "Chromium");
        assert_eq!(nome_amigavel("org.mpris.MediaPlayer2.spotify"), "Spotify");
        assert_eq!(nome_amigavel("org.mpris.MediaPlayer2.vlc"), "VLC");
        // o mpv é o mpv (o nome que o dono conhece é minúsculo)
        assert_eq!(nome_amigavel("org.mpris.MediaPlayer2.mpv"), "mpv");
        // o desconhecido veste a inicial maiúscula SEM inventar nome
        assert_eq!(nome_amigavel("org.mpris.MediaPlayer2.audacious"), "Audacious");
        // sem o prefixo MPRIS: o nome NU também veste o juízo
        assert_eq!(nome_amigavel("brave"), "Brave");
        // o vazio honesto: Mídia (nunca nome quebrado)
        assert_eq!(nome_amigavel(""), "Mídia");
        assert_eq!(nome_amigavel("org.mpris.MediaPlayer2."), "Mídia");
    }

}
