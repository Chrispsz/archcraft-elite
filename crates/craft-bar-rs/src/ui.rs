//! A CAMADA GTK4 da barra: os assentos (apps, relógio, mídia, jogo,
//! áudio/mic, rede inteligente com net-mode, bluetooth, sessão), os
//! gestos de 3 faces e a ponte por MENSAGEM.

// ELITE · craft-bar-rs — ui.rs (E149 — O MAPA DIRETO, a simplificação
// radical da diretriz: a barra abre FERRAMENTAS DE VERDADE, não inventa
// controles que as ferramentas dedicadas já fazem melhor).
// Este módulo SÓ compila com a feature "gui" (exige o GTK dev do
// ambiente de build do pacote — o CI valida; o sandbox sem GTK
// compila/testa o NÚCLEO: state/main).
//
// O MAPA DE CLIQUES E149 (a lei nova da casa, válida para TODOS os
// botões da barra):
//   · CLIQUE ESQUERDO = o controle principal abre DIRETO — áudio →
//     pwvucontrol (pavucontrol honesto quando só ele existe), rede →
//     A FERRAMENTA COMPLETA DA COMUNIDADE (E200 F2: iwgtk — a GUI
//     GTK4 do iwd pela porta única elite-abre-rede), bluetooth →
//     blueman-manager, apps → o CRAFT-APPS (1.0-108 — a MESMA
//     gaveta da tecla Windows), bateria → craft-bat;
//   · CLIQUE DIREITO = a AÇÃO RÁPIDA sem janela nenhuma — mute/desmute
//     da SAÍDA, a CONEXÃO ATIVA liga/desliga (networking para o cabo,
//     rádio para o Wi-Fi — 1.0-106), power do Bluetooth;
//   · 1.0-105 — O ESQUERDO VESTE O `clicked` DO PRÓPRIO GtkButton: o
//     GestureClick externo NUNCA via o botão 1 (o botão consome o
//     gesto interno e emite `clicked` — o mesmo caminho do botão
//     Sessão que SEMPRE funcionou). O GestureClick fica EXCLUSIVO do
//     direito/meio e o EventControllerScroll da rolagem;
//   · CLIQUE DO MEIO = o segundo lado (mudo do MICROFONE) / o editor
//     completo de conexões (rede);
//   · SCROLL = o gesto de ajuste fino (volume, faixa do player);
//   · HOVER = o feedback visual da pele (theme.css) + o tooltip que
//     diz o que cada clique faz.
//
// 1.0-106 — O RELÓGIO É HORA/CALENDÁRIO: a central de notificações da
// era MORREU por ordem do dono (o rig fotografou o crash-loop do
// start-limit-hit e as chamadas travadas ao bus dela — dispensada
// INTEIRA, sem substituto): o esquerdo abre o CALENDÁRIO (o popover
// GTK4 que já existia no clique do meio), NENHUM timeout D-Bus em
// org.freedesktop.Notifications existe no caminho do clique — o
// relógio nunca mais trava em notificador nenhum.
//
// O QUE MORREU NESTA SIMPLIFICAÇÃO (o enterro com prova):
//   · OS POPOVERS CUSTOMIZADOS de áudio/rede/bluetooth (sliders,
//     listas e switches próprios — a fragilidade que o dump fotografou;
//     pwvucontrol, iwgtk e blueman-manager mandam);
//   · O MENU RÁPIDO do botão Aplicativos ("Bloquear tela" e "Encerrar
//     sessão" tinham DOIS endereços — menu do desktop e menu de
//     sessão; o dedupe da diretriz: a SESSÃO é o endereço único);
//   · O MÓDULO DE 2º PLANOS (a pílula dos aplicativos de fundo): a
//     ordem do dono ("deve ser completamente removido") — o botão, a
//     Msg, o belt e o SIGRTMIN+9 saem daqui E do elite-daemon E do
//     pacote (o fóssil morre no post_upgrade com voz);
//   · O GLIFO NERD FONT NO LABEL (o '\uf085 2' da tela do dono era o
//     codepoint que a fonte GTK padrão não tem — Inter/Adwaita Sans não
//     fala Nerd): TODOS os ícones da barra são Image::from_icon_name
//     (audio-volume-*, network-*, bluetooth-*, applications-games, battery-*
//     — o Papirus/GNOME da casa tem todos, o render NUNCA mais quebra);
//   · O BLUETOOTH MUDO (o clique chamava o blueman-manager que o
//     elite-clean REMOVIA do sistema — o conflito estrutural que o
//     dono nomeou): o gerenciador DEVOLVEU ao sistema e o esquerdo o
//     abre; o direito alterna o power do adaptador.
//
// O QUE FICA (prova de campo da 1.0-93/94/95 — não se quebra o que
// funciona):
//   · a FAIXA layer-shell + a LEI DO CLIQUE no released (5px de
//     tolerância de arrasto, E140);
//   · O CRAFT-APPS no botão de apps (1.0-108 — a MESMA gaveta da tecla
//     Windows; o launcher de era seguia vivo como launcher de terminal);
//   · o RELÓGIO pt_BR que nunca muda de texto + o calendário SÓ no
//     clique (1.0-108 — o hover de era morreu);
//   · o MPRIS/jogo PELO FIO DO BUS + os sinais SIGRTMIN+8 (jogo) e
//     SIGUSR2 (a pele);
//   · a SESSÃO e o CALENDÁRIO em JANELAS DE CAMADA Overlay (1.0-109
//     §2.1: os menus vestem o MenuCamada — SEMPRE acima da gaveta top
//     do craft-apps; o PopoverMenu/MenuButton de era morreu com o
//     popover pendurado) e a COVEIRA dos filhos curtos (E146/C — o
//     spawn→wait, zero <defunct>).
use crate::state::{
    AcaoMeio,
    acha_bateria, alvo_meio, bt_ligado, dy_de_gesto, epp_curto, icone_rede_modo,
    icone_volume, le_backlight_pct, le_bateria_viva, le_epp,
    media_pill, modo_preferido, modo_vivo, net_mode_texto, parse_net_mode,
    parse_volume_wpctl, parse_wpctl_status, primeiro_device, relogio_ptbr,
    texto_bateria, tooltip_bateria, tooltip_jogo, tooltip_rede_sinal, perfil_passo,
    DispositivoAudio, EstadoRede,
    NetMode,
};
use crate::{bus_sock, css_path, current_uid, log, VERSION};
use elite_core::MediaState;
use std::cell::{Cell, RefCell};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::Duration;

use gtk4::prelude::*;
use gtk4::{gdk, glib};
use gtk4 as gtk;
use gtk4_layer_shell::LayerShell;

/// A altura da faixa (E151 — a ordem do dono: 28px, a proporção da
/// barra obsidiana; a zona exclusiva segue automática e honesta).
const ALTURA: i32 = 28;
/// 1.0-110 T1 — O DEBOUNCE TRAILING do volume no scroll (a diretriz:
/// a rajada de rolagem só dispara UM wpctl DEPOIS que o gesto silencia
/// por 70ms — cada passo REARMA a janela; o daemon coalesce 400ms na
/// frente dele).
const VOLUME_TRAILING_MS: u64 = 70;
/// F9 (1.0-128) — O DEBOUNCE TRAILING DA FAIXA no scroll do #playerbtn
/// (a diretriz da frente 9: 180ms — a rajada da roda/trackpad virava
/// MÚLTIPLOS Next/Previous que o Firefox DESCARTAVA no retrocesso; o
/// gesto INTEIRO acumula numa janela e UM comando limpo sai DEPOIS do
/// silêncio — o freio de 500ms do daemon segue na frente dele).
const MIDIA_TRAILING_MS: u64 = 180;
/// F31 → F33 — O RENDER DA REDE PELA ESCADA CANÔNICA (a segunda lição
/// do □ quebrado: a escada de `has_icon` da F31 ainda deixava o
/// image-missing vivo no rig — o IconTheme diz TER o nome e o RENDER
/// dele mesmo assim falha em alguns temas vivos; nenhum sinônimo é
/// garantia de chão). A gramática F33 tem DOIS cintos:
///   · o PREFERENCE pass de `has_icon` segue (o sinônimo que o tema
///     VIVO tem veste primeiro — o Papirus ganha o excellent dele);
///   · o use-fallback da Image acorda a CADEIA DE RENDER do PRÓPRIO
///     GTK (tema → hicolor → default/Adwaita) — o primeiro degrau é
///     SEMPRE o nome CANÔNICO standard (as famílias network-wired/
///     wireless/offline, todas no adwaita-icon-theme — pacote BASE da
///     casa, elite/packages.add 388): quando NENHUM candidato passa no
///     has_icon o canônico veste INCONDICIONAL e o render segue a rede
///     de fallback dele — o □ morre pela raiz. NENHUM caminho de
///     glifo Unicode existe (a era Nerd morreu na E147 e não volta).
fn veste_icone_rede(
    img: &gtk::Image,
    modo: crate::state::NetMode,
    estado: crate::state::EstadoRede,
    wifi: Option<&elite_core::WifiEstado>,
) {
    let escada = crate::state::candidatos_icone_rede(modo, estado, wifi);
    // F33 — o CINTO DE RENDER (a prova do rig 1.0-152: o has_icon é
    // preferência, o use-fallback é a GARANTIA — a cadeia tema →
    // hicolor → default/Adwaita veste quando o degrau escolhido não
    // renderiza no tema vivo; sem isto o image-missing nascia de novo)
    img.set_use_fallback(true);
    if let Some(disp) = gtk::gdk::Display::default() {
        let tema = gtk::IconTheme::for_display(&disp);
        for nome in escada {
            if tema.has_icon(nome) {
                img.set_icon_name(Some(nome));
                return;
            }
        }
    }
    // sem display (ou tema mudo): o PRIMEIRO degrau CANÔNICO de sempre
    // (o render do GTK segue a rede de fallback dele — a garantia F33)
    img.set_icon_name(Some(escada[0]));
}

/// E195-b T1 — O DEBOUNCE DA TROCA DE MEIO no scroll do #netbtn (a
/// diretriz: 350ms — a roda/trackpad dispara vários eventos no mesmo
/// gesto, o freio veste a troca UMA vez).
const NET_TROCA_MS: u64 = 350;
/// A tolerância de arrasto: released a >10px do press é ARRASTO, não
/// clique (a cura 1.0-101 do audit 99: 5px descartava cliques REAIS em
/// telas de 120Hz — o jitter do pointer entre pressed e released passa
/// da metade do frame; 10px é a folga que o dono pediu).
const ARRASTO_PX: f64 = 10.0;

/// Os sinais da casa (o handler cru async-signal-safe + O CANO: o
/// handler guarda o veredito no atomic E escreve 1 byte no pipe — a
/// leitora dedicada (arma_cano_sinais, no fim do arquivo) dorme no
/// read(2) e entrega por MENSAGEM na ponte. A glib 0.22 não traz
/// unix_signal_add NEM MainContext::channel — provado no compilador
/// da casa; o self-pipe é a via crua do Unix de sempre, zero dreno
/// periódico acordando a faixa).
static SIG: AtomicI32 = AtomicI32::new(0);
// v178+ — UM leitor de DND por vez: rajadas de eventos do subscribe não
// empilham threads nem processos; o worker tem teto de 2s.
static DND_REFRESCO: AtomicBool = AtomicBool::new(false);
extern "C" fn on_signal(sig: i32) {
    SIG.store(sig, Ordering::SeqCst);
    // o CANO acorda a leitora (write(2) é async-signal-safe — o mesmo
    // gesto do wake pipe do daemon)
    let w = CANO_W.load(Ordering::SeqCst);
    if w >= 0 {
        let byte: u8 = 1;
        unsafe {
            libc::write(w, &byte as *const u8 as *const libc::c_void, 1);
        }
    }
}

/// As mensagens da thread de fundo para a UI (a thread NUNCA toca
/// GTK — a lei da casa; a entrega é POR MENSAGEM no main loop: cada
/// quadro acorda UM idle — zero dreno periódico em idle, 1.0-110 T1).
enum Msg {
    /// A FOTO DO ÁUDIO DO GESTO (o clique de mudo/scroll pede o refresh
    /// NA HORA — thread curta, fork por gesto e nunca em belt).
    /// None = o wpctl engasgou — o estado anterior CONSERVADO.
    AudioDet(Option<AudioDetalhe>),
    /// 1.0-110 T1 — O ÁUDIO PELO FIO (o daemon publica o AudioState a
    /// cada evento do PipeWire — a barra sem belts veste o ícone e o
    /// percentual do push, zero wpctl por cadência).
    AudioBus(elite_core::AudioState),
    /// (estado, essid, a FOTO DO RÁDIO Wi-Fi, interface, IP) da rede —
    /// 1.0-110 T1: a fonte VIVA é o push do daemon (BusMsg::Network por
    /// evento do iwd + systemd-networkd — E200 F2: o ouvidor D-Bus do
    /// daemon é o único ouvidor); o assento é PERSISTENTE por desenho.
    /// E194 T4 — a FOTO COMPLETA (iface + IP) viaja no MESMO quadro (o
    /// tooltip fala interface · rede · IP). F24 (1.0-144) — a foto do
    /// RÁDIO (Powered/conectado/SSID) viaja INTEIRA mesmo quando o cabo
    /// vence: o ícone do MEIO SELECIONADO lê DELA, nunca do vencedor.
    Rede(EstadoRede, Option<String>, Option<elite_core::WifiEstado>, Option<String>, Option<String>),
    /// E195-b T1 — o MEIO SELECIONADO trocou (o scroll do #netbtn
    /// alterna Cabo ↔ Wi-Fi e veste o modo NA HORA: o ícone troca no
    /// MESMO gesto, o fio do daemon acende quando o meio conecta; a
    /// persistência `net-mode` viaja junto).
    NetModo(NetMode),
    /// Powered do adaptador (None = bluetoothctl ausente/sem adaptador;
    /// o fio do daemon é a fonte de sempre: o BlueZ PropertiesChanged).
    Bt(Option<bool>, Option<u8>),
    /// 2.0 → F25 (1.0-145) — o quadro MPRIS eleito pelo daemon (o pill
    /// desce com o quadro inativo — a visibilidade é o juízo do state)
    Media(MediaState),
    /// 2.0 → F5 (1.0-124) — o modo de jogo pelo FIO (o estado E o perfil
    /// de energia chegam JOS NO mesmo quadro GameMode — o tooltip veste)
    BusGame(bool, elite_core::PowerProfile),
    /// 2.0 — o handle do bus vivo (o Arc do cliente — os cliques pedem
    /// por ele; chega por mensagem porque o Rc da UI não cruza threads)
    Bus(std::sync::Arc<elite_core::bus::BusClient>),
    /// 1.0-110 T1 — O SINAL DA CASA PELO CANO (self-pipe: o handler
    /// async-signal-safe escreve 1 byte; a leitora dedicada veste o
    /// atomic e ENTREGA por idle — a glib 0.22 não tem unix_signal_add
    /// NEM MainContext::channel, provado no compilador; o cano é a via
    /// crua do Unix de sempre, zero dreno de 100ms acordando a faixa).
    Sinal(i32),
    /// F20 — O FECHO CRUZADO CHEGOU PELO FIO: OUTRA superfície abriu um
    /// overlay de prioridade ou lançou uma janela externa — os menus
    /// da barra descem NO MESMO idle (o gerenciador central de overlays
    /// na prática: cada um fecha os seus, o `who` do fio já excluiu o
    /// autor da própria mensagem).
    FechaOverlays,
    /// v170.6 — O CENSO DAS SAÍDAS PELO FIO (o botão de Projeção veste
    /// a visibilidade dinâmica: SO com 2+ saídas no ar — a diretriz do
    /// dono para o desktop de UM monitor; o W-p e o menu.xml seguem as
    /// portas de sempre. O daemon conta os globals wl_output e publica
    /// por EVENTO — zero polling na barra).
    Outputs(u32),
    /// v178 → v186 (P1.5) — O SINO DO SUBSCRIBE DO SWAYNC (a lua do DND
    /// re-veste a cada evento de notificação que o swaync fala no fio de
    /// assinatura — o `-s` oficial documenta add/close) e o refresco do
    /// toggle do painel pelo clique direito do relógio e pelo fecho
    /// cruzado dos overlays: SEM poll de 30s.
    DndCheca,
    /// v178+ — o resultado do leitor de DND saiu da thread de fundo:
    /// Some(true/false) veste a lua no idle da UI; None = falha/teto (a
    /// lua conserva o estado anterior).
    Dnd(Option<bool>),
}

/// A FOTO do áudio da casa (o padrão de SAÍDA e o de ENTRADA — os dois
/// defaults são a verdade que o botão veste; o resto é do pwvucontrol).
struct AudioDetalhe {
    sink: Option<DispositivoAudio>,
    fonte: Option<DispositivoAudio>,
}

/// A barra inteira (os widgets que mudam de cara).
struct State {
    clock_label: gtk::Label,
    btn_audio: gtk::Button,
    /// E147 — o ícone de volume do botão (Image::from_icon_name — o
    /// glifo Nerd morreu com a fonte que não o tinha).
    audio_img: gtk::Image,
    /// E151 — O MICROFONE É ASSENTO PRÓPRIO (a diretriz do dono: Áudio
    /// (saída) e Microfone (entrada) SEPARADOS, ícones de mudo
    /// distintos — o mudo do mic não é mais o clique do meio).
    btn_mic: gtk::Button,
    /// E151 — o ícone do microfone (microphone-sensitivity-*).
    mic_img: gtk::Image,
    btn_rede: gtk::Button,
    /// E147 — o ícone de rede (Image::from_icon_name).
    rede_img: gtk::Image,
    btn_bt: gtk::Button,
    /// E147 — o ícone de bluetooth (Image::from_icon_name).
    bt_img: gtk::Image,
    btn_game: gtk::Button,
    btn_player: gtk::Button,
    /// 1.0-101 — o ÍCONE DE AÇÃO da mídia (media-playback-start/pause
    /// — o glifo Nerd da pílula morre com a fonte que não o tem).
    player_img: gtk::Image,
    player_label: gtk::Label,
    /// 1.0-104 → F24 (1.0-144) — A FOTO DO RÁDIO Wi-Fi (Powered +
    /// Station conectada + SSID — None = calado, o tooltip não inventa
    /// o que não leu; o ícone do meio Wi-Fi lê DAQUI, nunca do
    /// vencedor do juízo).
    wifi: Option<elite_core::WifiEstado>,
    btn_bat: Option<gtk::Button>,
    /// v157 (E44) — OS PUNHOS DO PILL VIVO (o belt de 30s veste os
    /// widgets DIRETO, sem navegar os filhos por índice — a lição da
    /// casa: o assento ganhou o WATT e a etiqueta EPP, a navegação de
    /// era só sabia de Image+Label).
    bat_img: Option<gtk::Image>,
    bat_rot: Option<gtk::Label>,
    bat_epp: Option<gtk::Label>,
    /// v157 — o label e o botão do BRILHO (o pill do /sys/class/backlight:
    /// o belt renova o texto E o tooltip — o percentual do ponteiro nunca
    /// mente o que o painel veste).
    brilho_rot: Option<gtk::Label>,
    brilho_btn: Option<gtk::Button>,
    /// O último minuto desenhado no relógio (o label só toca na
    /// virada — nenhum gesto por segundo).
    minuto_desenhado: u32,
    rede: EstadoRede,
    /// E195-b T1 — O MEIO SELECIONADO da rede inteligente (Cabo ou
    /// Wi-Fi — a persistência `~/.config/elite/net-mode`; o scroll
    /// troca, o fio do cabo chegando veste o cabo por prioridade).
    net_mode: NetMode,
    /// E195-b T1 — o net-mode JÁ tem arquivo na casa? (false = o
    /// primeiro fio do daemon decide o meio de quem acordou e persiste
    /// — a diretriz: cabo presente vence, sem cabo o sem fio veste).
    net_mode_arquivo: bool,
    essid: Option<String>,
    /// E194 T4 — a FOTO da rede viva (iface + IP da conexão ativa — o
    /// tooltip do dono fala interface, rede e IP)
    rede_iface: Option<String>,
    rede_ip: Option<String>,
    /// 1.0-110 T5 — O TÍTULO DA FAIXA VIVA (o juízo da micro-animação:
    /// a troca de faixa acorda o pulso de opacity de 140ms da pílula —
    /// o título IGUAL não anima nada).
    media_titulo: Option<String>,
    /// 2.0 — o handle do bus (o Arc do cliente vivo — os pedidos dos
    /// cliques: PlayPause/Next/Focus/mesa/jogo)
    bus_cli: Rc<RefCell<Option<std::sync::Arc<elite_core::bus::BusClient>>>>,
    /// v165 — o fio do bus está MORTO agora? (o belt de 5s lê o vivo()
    /// do BusClient e veste o estado morto UMA vez — o congelado de era
    /// nunca mais passa por vivo; a reconexão repõe o quadro inteiro)
    fio_morto: bool,
    /// 1.0-109 §2.1 — O CARD DO CALENDÁRIO VESTE A CAMADA (a janela
    /// Overlay — SEMPRE acima da gaveta top do craft-apps; o popover
    /// de era era FILHO da superfície top da barra e a gaveta o cobria
    /// inteiro — a evidência do dump 1.0-108)
    menu_cal: craft_tools::MenuCamada,
    /// v170.6 — O BOTÃO DE PROJEÇÃO COM VISIBILIDADE DINÂMICA (só vive
    /// com 2+ saídas no ar — o censo do fio Outputs; o frame 0 nasce
    /// escondido e o primeiro quadro decide).
    btn_proje: gtk::Button,
    /// v178 — O ASSENTO DO ⏻ (o vigia do pidfile acende o assento mesmo
    /// quando o card nasce por OUTRA porta — W-p, menu.xml — ver
    /// arma_vigia_popovers)
    btn_power: gtk::Button,
    /// v178 — O VIGIA DO PIDFILE DOS POPOVERS vive no Estado (o
    /// FileMonitor solto morre com o Drop — a lição do vigia dos pins
    /// da dock)
    popover_watch: Option<gtk4::gio::FileMonitor>,
    /// F5 (1.0-124) — O PERFIL DE ENERGIA vivo (o fio GameMode carrega o
    /// perfil escolhido; o scroll do botão de jogo caminha no anel a
    /// PARTIR dele — o estado é do daemon, a barra só guarda o eco)
    perfil_energia: elite_core::PowerProfile,
    /// F29 T6 (1.0-149) — O PLAY MULTI VIVO (o fio AudioState carrega o
    /// estado do sink combinado do daemon; o MEIO do botão de áudio
    /// lê AQUI o alvo do toggle — ligado desliga, calado liga)
    play_multi: bool,
    /// v177 — O ASSENTO DO POP-UP ABERTO (a diretriz do fechamento-176:
    /// destacar na barra o ícone do módulo cujo pop-up está na tela —
    /// Projeção/Energia; o pop-up é o craft-portal-chooser EXTERNO, o
    /// assento acende no clique e a vigia lê o /proc até ele morrer).
    assento_popover: Option<gtk::Button>,
    /// v177 — O INDICADOR DISCRETO DO DND (a integração do swaync: a
    /// lua pequena ao lado do relógio quando o Não Perturbe veste —
    /// 13 notificações escondidas não podem mais passar despercebidas).
    clock_dnd: gtk::Image,
}

// ── 1.0-110 T1 — A PONTE VIVA DA CASA (o canal que a glib 0.22 não ───
//      tem: a diretriz pede `glib::MainContext::channel` — provado NO
//      COMPILADOR da casa (gtk4 0.11 → glib 0.22.11): a API morreu da
//      glib-rs e o unix_signal_add NUNCA morou lá. O EFEITO é o mesmo
//      que a diretriz pede: a thread de fundo SÓ acorda o main loop
//      POR MENSAGEM (um `glib::idle_add` POR quadro — o closure Send
//      carrega a Msg; o corpo corre na MAIN THREAD e lê o estado Rc
//      da thread-local dEle) — ZERO dreno periódico, ZERO wakeup em
//      idle: a faixa dorme até o fio do bus/um gesto falar).
// ─────────────────────────────────────────────────────────────────────
thread_local! {
    static ESTADO_UI: RefCell<Option<Rc<RefCell<State>>>> = const { RefCell::new(None) };
}

/// A ENTREGA (chamada de QUALQUER thread: a Msg Send acorda UM idle
/// no main loop — a aplicação veste o estado Rc no corpo do idle,
/// onde tocar GTK é da lei).
fn entrega(msg: Msg) {
    // o Option carrega a Msg para DENTRO do FnMut (o idle_add é FnMut
    // por tipo — o take() de UMA vez preserva a semântica de um idle
    // por quadro: a Break desce o idle depois do primeiro giro)
    let mut msg = Some(msg);
    glib::idle_add(move || {
        if let Some(msg) = msg.take() {
            ESTADO_UI.with(|caixa| {
                if let Some(st) = caixa.borrow().as_ref() {
                    aplica(st, msg);
                }
            });
        }
        glib::ControlFlow::Break
    });
}

/// A MÃE das mensagens da UI (a build registra o estado UMA vez: os
/// idles da ponte sempre têm a quem vestir).
fn registra_estado(st: &Rc<RefCell<State>>) {
    ESTADO_UI.with(|caixa| *caixa.borrow_mut() = Some(st.clone()));
}

pub fn run() -> i32 {
    // F27 (1.0-147) — O PÂNICO DEIXA DE MORRER CALADO (o mesmo hook da
    // dock: com panic="abort" (E151) TODO pânico veste SIGABRT sem réu
    // no papel — o hook escreve a localização no bars.log ANTES do
    // abort; o core de amanhã nasce documentado)
    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        crate::log(&format!(
            "PÂNICO NA BARRA (o abort segue — F27 veste a evidência): {info}"
        ));
        anterior(info);
    }));
    arma_rt();
    cala_o_gdk();
    let app = gtk::Application::new(Some("elite.craft.Bar"), Default::default());
    app.connect_activate(build);
    app.run().get() as i32
}

/// F23 (1.0-143) — O CINTO CONTRA O SPAM DO GLIB/GDK (a evidência do
///      dump-141: `Gdk-WARNING **: gdk_frame_timings_presented()` repetindo
///      no papel a cada quadro apresentado — o ruído de diagnóstico do
///      frame clock que NINGUÉM lê enterrava as decisões da casa no
///      bars.log). O juízo é o da casa: a PRIMEIRA voz de cada mensagem
///      segue ao destino de sempre (journal/stderr — o diagnóstico vive,
///      o ERRO nunca é escondido), as REPETIÇÕES são comidas (o spam
///      morre). As DUAS portas da glib vestem o MESMO cinto: o escritor
///      ESTRUTURADO (o GDK4 moderno — onde o frame_timings mora) e o
///      handler LEGADO (a mensagem sem campos, com a 1ª voz no papel
///      próprio da barra).
fn cala_o_gdk() {
    use std::collections::HashSet;
    use std::sync::Mutex;
    static JA_FALOU: Mutex<Option<HashSet<String>>> = Mutex::new(None);
    // a régua do dedupe (true = a PRIMEIRA vez desta mensagem) — função
    // LIVRE porque as DUAS portas da glib vestem o MESMO cinto (a
    // closure de era não era Copy e não vestia dois donos)
    fn primeira(chave: &str) -> bool {
        let mut g = JA_FALOU.lock().unwrap_or_else(|e| e.into_inner());
        g.get_or_insert_with(HashSet::new).insert(chave.to_string())
    }
    // (a) o escritor ESTRUTURADO da glib (g_warning/g_message modernos:
    // campos MESSAGE/GLIB_DOMAIN — o gdk_frame_timings_presented() vive
    // AQUI): a 1ª voz segue pro writer de sempre, a repetição vira
    // Handled calado
    glib::log_set_writer_func(move |level, fields| {
        let msg = fields
            .iter()
            .find(|f| f.key() == "MESSAGE")
            .and_then(|f| f.value_str())
            .unwrap_or("");
        let dom = fields
            .iter()
            .find(|f| f.key() == "GLIB_DOMAIN")
            .and_then(|f| f.value_str())
            .unwrap_or("");
        if primeira(&format!("{dom}:{msg}")) {
            glib::log_writer_default(level, fields)
        } else {
            glib::LogWriterOutput::Handled
        }
    });
    // (b) o handler LEGADO (a mensagem sem campos estruturados): a 1ª
    // voz veste o papel PRÓPRIO da barra (o bars.log do daemon segue
    // limpo), a repetição é silêncio
    glib::log_set_default_handler(move |domain, level, msg| {
        let dom = domain.unwrap_or("");
        if primeira(&format!("{dom}:{msg}")) {
            crate::log(&format!("glib: [{dom}] {level:?}: {msg} (as repetições desta são caladas — o spam do frame clock morre, F23)"));
        }
    });
}

/// 1.0-94 — A ARMADURA RT (a cura da morte "zsh: real-time event N" /
/// TOPBAR_COUNT=0): TODO sinal do intervalo real-time (SIGRTMIN..
/// SIGRTMAX) vira HANDLED no PRIMEIRO instante do processo. O padrão do
/// Linux para RT é TERMINAR o processo — e o daemon sinaliza a barra
/// (SIGRTMIN+8: a transição do modo de jogo) e a própria REGISTRAÇÃO
/// do "elite.craft.Bar" no bus dispara sinais ANTES do build() armar os
/// handlers (a janela GTK-init era o cadafalso; o respawn em loop 2s →
/// sinal → morte era o TOPBAR_COUNT=0 do rig da 1.0-93 — a era waybar
/// era imune POR CONFIG, os módulos dela registravam os sinais).
/// E147 — o +9 dos 2º planos NÃO TEM mais emissor (o módulo morreu) e
/// o +8 segue HANDLED no drena; os demais RT viram ruído inofensivo na
/// bandeira (a disposição padrão nunca mais mata a barra, venha o
/// sinal de quem vier).
pub fn arma_rt() {
    unsafe {
        let mut s = libc::SIGRTMIN();
        let max = libc::SIGRTMAX();
        while s <= max {
            libc::signal(s, on_signal as *const () as libc::sighandler_t);
            s += 1;
        }
    }
}

fn build(app: &gtk::Application) {
    if !gtk4_layer_shell::is_supported() {
        // o labwc fala layer-shell; se isto aparecer, a sessão mudou.
        // A barra é ESTA (E140 — o waybar aposentou); sem fallback por
        // desenho: a verdade no papel e o respawn do session re-tenta.
        log(&format!(
            "craft-bar-rs {VERSION}: o compositor NÃO fala layer-shell — \
             saindo (a top bar da casa É esta; sem fallback por desenho E140)"
        ));
        return;
    }
    let window = gtk::ApplicationWindow::new(app);
    window.set_widget_name("barwindow");
    // A FAIXA: ancorada Top+Left+Right — a largura é da tela, a zona
    // exclusiva automática reserva a altura das maximizadas.
    window.init_layer_shell();
    window.set_layer(gtk4_layer_shell::Layer::Top);
    window.set_anchor(gtk4_layer_shell::Edge::Top, true);
    window.set_anchor(gtk4_layer_shell::Edge::Left, true);
    window.set_anchor(gtk4_layer_shell::Edge::Right, true);
    window.auto_exclusive_zone_enable();
    // v170.4 — A BARRA NUNCA QUER O TECLADO (o alerta do Prompt 1/5 na
    // carne: o OnDemand de era deixava a faixa CANDIDATA ao teclado para
    // sempre — um clique na barra tomava o palco e o OnDemand ficava
    // PRESO fora de menu aberto, o Backspace morto nas janelas de fundo
    // até o próximo foco). Os cardápios da barra são superfícies
    // PRÓPRIAS (o MenuCamada veste o OnDemand DELE e o solta no
    // fecho/esconder — o Esc mora no menu, nunca na faixa); a faixa
    // ociosa veste None ETERNO: o teclado é das janelas do dono, a
    // barra é ponteiro puro.
    window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::None);
    window.set_namespace(Some("craft-bar"));
    window.set_default_size(-1, ALTURA);
    // BLOCO 3 — O OUVIDOR DO MONITOR (a ordem do dono: GdkMonitor/
    // wl_output por EVENTO, zero polling ocioso): resolução/Hz/escala/
    // hotplug recalculam âncoras e zona exclusiva NO EVENTO.
    ouve_monitores(&window);

    // O CORPO (1.0-93 — o CenterBox do dono: o RELÓGIO fica EXATAMENTE
    // no centro da tela, independente da largura dos lados; esquerda
    // minimalista · centro · direita funcional — a convenção 2.0 da casa)
    let corpo = gtk::CenterBox::new();
    corpo.set_widget_name("barbox");
    let esq = caixa_lateral(gtk::Align::Start);
    let centro = caixa_lateral(gtk::Align::Center);
    let dir = caixa_lateral(gtk::Align::End);
    corpo.set_start_widget(Some(&esq));
    corpo.set_center_widget(Some(&centro));
    corpo.set_end_widget(Some(&dir));
    window.set_child(Some(&corpo));

    // 1.0-110 T1 — O POLLER MORREU INTEIRO (a diretriz: Audio, Bluetooth,
    // GameMode e Rede vêm EXCLUSIVAMENTE por push do bus — o daemon é a
    // fonte de tudo e o snapshot de boas-vindas é o frame 0 honesto; o
    // belt de 2s/5s/10s/30s de wpctl/nmcli/bluetoothctl/craft-game era
    // um fork por cadência que a casa não paga mais). O que fica é o
    // GESTO: o clique de mudo e o scroll de volume pedem o refresh NA
    // HORA em thread curta própria (fork por gesto, nunca em belt).
    // 2.0 — O FIO VIVO: o BusClient persistente (Hello 'craft-bar-rs';
    // a reconexão 5→20→100ms é da fundação — o daemon renasce e a barra
    // reaparece com o snapshot das boas-vindas). O Arc fica com a UI
    // (os pedidos dos cliques); a thread lê QUADROS PARA SEMPRE e veste
    // cada estado na Msg da casa — a ENTREGA é um idle por quadro (a
    // ponte viva acima: zero dreno periódico acordando a faixa)
    {
        let caminho = bus_sock();
        std::thread::spawn(move || {
            loop {
                if let Some((cli, rx)) =
                    elite_core::bus::BusClient::connect(&caminho, "craft-bar-rs")
                {
                    // o Arc chega à UI por mensagem (o Rc não cruza
                    // threads — a lei do GTK; o BusClient é Send+Sync)
                    entrega(Msg::Bus(std::sync::Arc::clone(&cli)));
                    for msg in rx {
                        match msg {
                            elite_core::BusMsg::Media(m) => {
                                entrega(Msg::Media(m));
                            }
                            elite_core::BusMsg::GameMode(gm) => {
                                entrega(Msg::BusGame(gm.active, gm.profile));
                            }
                            // 1.0-106 — o BlueZ do daemon (o Powered
                            // consultado no arranque + cada mudança): o
                            // ícone veste o fio ANTES do primeiro frame
                            elite_core::BusMsg::Bluetooth(bt) => {
                                entrega(Msg::Bt(Some(bt.radio_on), bt.bateria_bt));
                            }
                            // 1.0-110 T1 — O ÁUDIO PELO FIO (o daemon
                            // publica o AudioState a cada evento do
                            // PipeWire: o ícone/percentual veste o push
                            // — zero belt de wpctl na barra)
                            elite_core::BusMsg::Audio(a) => {
                                entrega(Msg::AudioBus(a));
                            }
                            // 1.0-110 T1 — A REDE PELO FIO (o daemon
                            // publica o NetworkState POR EVENTO do
                            // iwd + systemd-networkd — E200 F2: plug/unplug
                            // veste o ícone <500ms, zero belt de fork)
                            elite_core::BusMsg::Network(n) => {
                                // F24 — o SSID da FOTO DO RÁDIO (o dono lê
                                // a rede do Wi-Fi no tooltip mesmo com o
                                // cabo vencendo o assento do juízo)
                                let essid = n
                                    .wifi
                                    .as_ref()
                                    .and_then(|w| w.ssid.clone())
                                    .or_else(|| n.label.clone());
                                entrega(Msg::Rede(
                                    match n.kind {
                                        elite_core::NetworkKind::Cabo => EstadoRede::Cabo,
                                        elite_core::NetworkKind::Wifi => EstadoRede::Wifi,
                                        elite_core::NetworkKind::Offline => EstadoRede::Desligado,
                                    },
                                    essid,
                                    n.wifi,
                                    n.iface,
                                    n.ip,
                                ));
                            }
                            // F20 — O GERENCIADOR CENTRAL DE OVERLAYS NO FIO:
                            // outra superfície abriu overlay prioritário ou
                            // lançou janela externa — os menus da barra
                            // descem no idle seguinte (o autor da mensagem
                            // já se excluiu no fio: ninguém fecha o que
                            // ACABOU de abrir — o cross-dismiss de era
                            // engolia o próprio clique de abertura)
                            elite_core::BusMsg::FechaOverlays { who, .. }
                                if who != "craft-bar-rs" => {
                                    entrega(Msg::FechaOverlays);
                                }
                            // v170.6 — O CENSO DAS SAÍDAS PELO FIO (o
                            // botão de Projeção veste a visibilidade por
                            // EVENTO — 2+ saídas no ar = ele vive)
                            elite_core::BusMsg::Outputs { vivos } => {
                                entrega(Msg::Outputs(vivos));
                            }
                            _ => {} // os outros domínios não são da barra
                        }
                    }
                }
                // daemon ausente: o BusClient da fundação já esperou o
                // backoff dele; aqui o respiro evita a fila de renascimentos
                std::thread::sleep(Duration::from_millis(300));
            }
        });
    }

    // E195-b T1 — O MEIO SELECIONADO ACORDA DO ARQUIVO (a persistência
    // `~/.config/elite/net-mode`: a escolha do dono sobrevive ao boot —
    // a escrita atômica da fundação veste o arquivo; sem arquivo (ou
    // conteúdo estranho) a queda honesta é o Wi-Fi até o primeiro fio
    // do daemon decidir pela realidade e persistir)
    let (net_mode_inicial, net_mode_tem_arquivo) =
        elite_core::persist::read_if_exists(&elite_core::persist::elite_config_dir().join("net-mode"))
            .and_then(|b| String::from_utf8(b).ok())
            .and_then(|t| parse_net_mode(&t))
            .map(|m| (m, true))
            .unwrap_or((NetMode::Wifi, false));

    let st = Rc::new(RefCell::new(State {
        clock_label: gtk::Label::new(None),
        btn_audio: gtk::Button::new(),
        audio_img: gtk::Image::from_icon_name("audio-volume-high-symbolic"),
        btn_mic: gtk::Button::new(),
        mic_img: gtk::Image::from_icon_name(crate::state::icone_mic(false)),
        btn_rede: gtk::Button::new(),
        rede_img: gtk::Image::from_icon_name(icone_rede_modo(
            // E195-b T1 — o MEIO SELECIONADO na leitura do boot: o
            // arquivo persistido veste o glifo do frame 0; sem arquivo
            // o Wi-Fi é a queda honesta até o primeiro fio do daemon
            // (modo_preferido veste e persiste — cabo vence na chegada)
            net_mode_inicial,
            EstadoRede::Desligado,
            None,
        )),
        btn_bt: gtk::Button::new(),
        bt_img: gtk::Image::from_icon_name("bluetooth-disabled-symbolic"),
        btn_game: gtk::Button::new(),
        btn_power: gtk::Button::new(),
        popover_watch: None,
        btn_player: gtk::Button::new(),
        player_img: gtk::Image::from_icon_name("media-playback-start-symbolic"),
        player_label: gtk::Label::new(None),
        wifi: None,
        btn_bat: None,
        bat_img: None,
        bat_rot: None,
        bat_epp: None,
        brilho_rot: None,
        brilho_btn: None,
        minuto_desenhado: u32::MAX,
        rede: EstadoRede::Desligado,
        net_mode: net_mode_inicial,
        net_mode_arquivo: net_mode_tem_arquivo,
        essid: None,
        rede_iface: None,
        rede_ip: None,
        media_titulo: None,
        bus_cli: Rc::new(RefCell::new(None)),
        fio_morto: false,
        menu_cal: craft_tools::MenuCamada::novo("craft-calendario"),
        // v170.6 — o botão de Projeção nasce ESCONDO (o censo do fio
        // decide — o desktop de UM monitor não paga o assento)
        btn_proje: {
            let b = gtk::Button::new();
            b.set_widget_name("projetbtn");
            b.set_has_frame(false);
            b.set_visible(false);
            b
        },
        perfil_energia: elite_core::PowerProfile::Balanced,
        play_multi: false,
        assento_popover: None,
        clock_dnd: gtk::Image::new(),
    }));
    // a PONTE registra a mãe dos idles (todo entrega tem a quem vestir)
    registra_estado(&st);
    // os ícones da barra nascem no tamanho do assento (16px — a unidade
    // visual da casa; o label Nerd nunca mais entra aqui)
    st.borrow().audio_img.set_pixel_size(16);
    st.borrow().mic_img.set_pixel_size(16);
    st.borrow().rede_img.set_pixel_size(16);
    st.borrow().bt_img.set_pixel_size(16);
    // F33 — O CINTO DE RENDER DA REDE DESDE O NASCIMENTO (o mesmo
    // use-fallback do `veste_icone_rede`: a cadeia tema → hicolor →
    // default/Adwaita do GTK fica LIGADA no frame 0 — o glifo
    // canônico veste em QUALQUER chão, o image-missing □ nunca mais
    // nasce no assento da rede)
    st.borrow().rede_img.set_use_fallback(true);

    // E151 — ZERO VAZAMENTO DE TEMA GTK4 (a diretriz do dono: o seletor
    // roxo travado e o quadrado branco morrem pela RAIZ): nenhum botão
    // da barra fica com foco persistente (focus_on_click(false) +
    // can_focus(false)) — o contorno do tema nunca pinta; a reação é
    // EXCLUSIVAMENTE o :hover suave da pele da casa. A aplicação corre
    // sobre a árvore pronta no fim do build (apaga_foco_da_barra).

    // ── ESQUERDA (E149 — minimalista, a ordem do dono): o botão de
    //    apps com ÍCONE GTK de verdade + a palavra "Aplicativos" (sem
    //    siglas técnicas); o clique dispara o CRAFT-APPS (1.0-108 — A
    //    MESMA PORTA DA TECLA WINDOWS: o botão abria o launcher enquanto o
    //    W-d abria a grade visual do craft-apps — a evidência do rig
    //    1.0-107.3; a casa tem UMA gaveta, o launcher de era segue vivo para quem
    //    o quiser no terminal). As pílulas da mesa (`1 2 3 4`) e o
    //    título ativo SAÍRAM da barra: a troca de mesa é o
    //    scroll/atalhos W-1..4 do labwc, o título mora na moldura da
    //    própria janela — a barra fica LIMPA
    let btn_apps = botao_apps();
    esq.append(&btn_apps);

    // ── CENTRO (1.0-93): o relógio em HORÁRIO LOCAL (a ordem do dono,
    //    rig da 1.0-92: o epoch puro vestia UTC — o glib::DateTime
    //    now_local veste o fuso DO SISTEMA), o TEXTO nunca muda ao
    //    clicar (a cura A2 intacta), o CALENDÁRIO nasce em popover GTK4
    //    (a pele roxa/escuro da casa) EXCLUSIVAMENTE NO CLIQUE — o relógio é
    //    HORA/CALENDÁRIO (1.0-106: a central de era morreu sem
    //    substituto, nenhum notificador no caminho do clique)
    let btn_clock = gtk::Button::new();
    btn_clock.set_widget_name("clockbtn");
    btn_clock.set_has_frame(false);
    {
        // v177 → v178 — O RELÓGIO GANHA A LUA DO DND (a integração do
        // swaync: o clique direito abre a central, a lua discreta acende
        // quando o Não Perturbe veste — o label de sempre segue intacto,
        // a lua é a companheira calada). v178 — A LEGIBILIDADE DA BANCADA
        // (o print 07 do pacote-178: a lua de 12px sumia no glifo — o
        // pixel sobe para 14, a opacidade para 0.9 e o respiro entre o
        // texto e a lua ganha o degrau do relógio da casa)
        let caixa = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let lbl = st.borrow().clock_label.clone();
        caixa.append(&lbl);
        let lua = gtk::Image::from_icon_name("notifications-disabled-symbolic");
        lua.set_pixel_size(14);
        lua.set_opacity(0.9);
        lua.set_visible(false);
        caixa.append(&lua);
        st.borrow_mut().clock_dnd = lua;
        btn_clock.set_child(Some(&caixa));
    }
    // 1.0-107/108 — O TOOLTIP DO RELÓGIO MORRE (a diretriz §9: "remover o
    // tooltip redundante de calendário no hover (tooltip: false),
    // mantendo a abertura do calendário exclusivamente no clique") e
    // 1.0-108 — O HOVER MORRE JUNTO: nenhum EventControllerMotion mora
    // no relógio (nenhuma cortesia de 350ms, nenhum popover por
    // proximidade do ponteiro — o clique é o ÚNICO gesto que abre o
    // calendário; a pele do hover do theme.css segue como sempre)
    btn_clock.set_has_tooltip(false);
    // 1.0-93 — O CALENDÁRIO (a ordem do dono: o card roxo/escuro da
    // casa; 1.0-108 — EXCLUSIVAMENTE NO CLIQUE; 1.0-109 §2.1 — O CARD
    // VESTE A CAMADA: o popover de era era FILHO da superfície top da
    // barra — a gaveta do craft-apps (a MESMA camada top) que nascia
    // DEPOIS o cobria inteiro; a janela Overlay do MenuCamada nasce
    // SEMPRE acima, o conteúdo nasce UMA vez (o card é estático)
    {
        let cal = gtk::Calendar::new();
        // F7 (1.0-126) — A AGENDA VESTE O CARD (a diretriz da frente 7:
        // o corpo é o palco TRANSPARENTE da janela e o #menu-card carrega
        // o calendário — a MESMA pele dos menus de camada (base sólida,
        // aresta FORTE, raio 11px); as margens de 8px de era morrem: o
        // card nasce a 3px da barra (a régua RESPIRO_MENU de sempre) e
        // o respiro interno é o padding compacto da folha mestra)
        let corpo = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
        card.set_widget_name("menu-card");
        card.append(&cal);
        corpo.append(&card);
        st.borrow().menu_cal.conteudo(&corpo);
    }
    // 1.0-106 — O ESQUERDO ABRE O CALENDÁRIO (a ordem do dono: o relógio é
    // HORA/CALENDÁRIO — a central de notificações morreu SEM substituto, o
    // card que já existia no clique do meio é PROMOVIDO ao esquerdo; o
    // `clicked` do próprio botão é o caminho de sempre, ZERO D-Bus no
    // caminho — nenhum notificador trava o clique)
    // 1.0-108: o clique é o ÚNICO gesto — o hover/enter de era
    // (o card que saltava ao encostar o mouse) morreu inteiro
    {
        let st = st.clone();
        let btn = btn_clock.clone();
        btn_clock.connect_clicked(move |_| {
            abre_calendario(&st, &btn);
        });
    }
    // UM gesture só para os botões do MEIO/DIREITO do relógio (a lição da
    // dock: dois GestureClick no mesmo widget disputam a sequência — e o
    // botão 1 é do `clicked`, nunca do gesture): o MEIO abre/fecha o
    // calendário; o DIREITO COPIA a data/hora (E195-b T2 — a diretriz de
    // simetria: o texto do relógio vai ao wl-copy com o toast discreto —
    // quem esperava o DND de era tem o calendário no meio de qualquer
    // forma). E198 T3 — O ELSE DE ERA ENGOLIA O BOTÃO 1 (a bancada
    // 1.0-115 fotografou o calendário que nem abria nem fechava: o
    // gesture em fase CAPTURA via o release do botão 1 ANTES do
    // `clicked` e o MESMO clique alternava o card DUAS vezes — pisca,
    // morre, nada abre; o botão 1 agora é EXCLUSIVO do `clicked`, o
    // gesture veste SÓ o 2 — um clique, um toggle)
    {
        let st = st.clone();
        clique_solto(&btn_clock, move |botao| if botao == 3 {
            // v177 — O DIREITO ABRE A CENTRAL DO SWAYNC (a integração
            // que faltava: o swaync tematizado corria como filho do
            // daemon SEM NENHUMA porta — 13 notificações escondidas em
            // dnd=true; o -t alterna a central, o -sw não espera o
            // retorno e a lua do relógio re-veste no mesmo gesto)
            // F20 → v186 (P1.3/P1.4) — a central é overlay de outro
            // processo: os irmãos da barra (agenda, gaveta, cards, menu
            // da dock) descem ANTES do toggle pelo verbo único do daemon
            // com `painel=false` (o relógio é o dono do `-t` da central:
            // o `-cp` do fecho não entra na corrida do toggle).
            fecha_overlays_para_central(&st);
            solta(&["swaync-client", "-t", "-sw"]);
            let st_lua = st.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                refresca_dnd(&st_lua);
            });
        } else if botao == 2 {
            // v177 — O MEIO COPIA DATA/HORA (a cópia do direito de era
            // muda de dedo para não morrer com a central: o wl-copy + o
            // toast discreto de sempre)
            let texto = st.borrow().clock_label.text().to_string();
            std::thread::spawn(move || copia_relogio(&texto));
        });
    }
    // E194 T7 — O DISPARADOR ACESO ENQUANTO O CARDÁPIO VIVE (a diretriz:
    // iluminar em roxo o ícone que abriu o menu — o relógio veste o .on
    // enquanto o calendário está na tela, o MESMO assento do ⏻)
    {
        let btn = btn_clock.clone();
        st.borrow()
            .menu_cal
            .win()
            .connect_notify_local(Some("is-active"), move |w, _| {
                if w.is_active() {
                    btn.add_css_class("on");
                } else {
                    btn.remove_css_class("on");
                }
            });
    }
    centro.append(&btn_clock);

    // v177 → v178 → v186 (P1.5) — A LUA DO DND VESTE NO ARRANQUE E POR
    // EVENTO (a régua em DUAS camadas, zero poll: (1) o arranque veste o
    // frame 0; (2) o SUBSCRIBE do swaync — `swaync-client -s`, a
    // assinatura oficial de add/close do 0.12.7 — acorda a lua a cada
    // evento de notificação numa thread de fundo que renasce se o fio
    // cair). O toggle do painel no clique direito do relógio refresca a
    // lua na abertura E no fecho pelo gesto; o -D é o leitor puro (v178:
    // o -d de era era o TOGGLE).
    {
        let st = st.clone();
        refresca_dnd(&st);
        std::thread::spawn(ouve_swaync_subscribe);
    }

    // ── DIREITA (E147 — o contrato mouse-first: game → player → áudio →
    //    microfone (E151) → rede → bluetooth → bateria → sessão.
    //    1.0-109 §2.3 — OS TRÊS GRUPOS LIDOS DE LONGE (a diretriz: Mídia
    //    (game+player) · Hardware (áudio/microfone/rede/bluetooth/
    //    bateria) · Sessão (⏻) separados CLARAMENTE pelo divisor sutil,
    //    padding UNIFORME entre os ícones de cada grupo — a faixa lê em
    //    grupos, não em 8 ícones soltos)) ──
    {
        let s = st.borrow();
        let btn_game = s.btn_game.clone();
        let btn_player = s.btn_player.clone();
        let player_img = s.player_img.clone();
        let player_label = s.player_label.clone();
        let btn_audio = s.btn_audio.clone();
        let audio_img = s.audio_img.clone();
        let btn_mic = s.btn_mic.clone();
        let mic_img = s.mic_img.clone();
        let btn_rede = s.btn_rede.clone();
        let rede_img = s.rede_img.clone();
        let btn_bt = s.btn_bt.clone();
        let bt_img = s.bt_img.clone();
        drop(s);

        // O MODO DE JOGO (E115/E126 intactos: o estado REAL do
        // GameMode no pill, clique DIREITO desliga na hora) — acende
        // no SIGRTMIN+8 que o elite-daemon manda na transição. O ícone
        // é Image de ÍCONE (gamepad applications-games — o tema da casa tem)
        // o ROXO da paleta (#a855f7 — 1.0-104: o assento do jogo é o
        // acento da casa, o indicador persistente lê-se de longe).
        {
            // E194 T6 — O GAMEPAD MAIS NÍTIDO (a diretriz: trocar o glifo
            // por um ícone de controle mais nítido — o applications-games
            // do tema da casa é o gamepad DESENHADO, não o glifo fino de
            // input: lê-se DE LONGE no assento de 16px)
            let img = gtk::Image::from_icon_name("applications-games-symbolic");
            img.set_pixel_size(16);
            btn_game.set_child(Some(&img));
        }
        btn_game.set_widget_name("gamebtn");
        btn_game.set_has_frame(false);
        // E191 T2 — O TOGGLE DE 1 CLIQUE (a diretriz: sem menu, sem
        // craft-pick — o assento é o PRÓPRIO interruptor): o botão vive
        // SEMPRE na barra (OFF = ícone neutro @elite-fg; ON = ícone
        // branco + assento roxo pelo .on) e o clique ESQUERDO veste o
        // craft-game toggle (o MESMO motor do CLI: governador
        // performance + perfil da GPU DETECTADA + inibidor do logind +
        // o toast do swaync); o estado REAL volta pelo fio (o bus
        // publica o GameMode — o tooltip veste a verdade)
        // F4 (1.0-123) — O TOOLTIP NASCE PELO NÚCLEO PURO (tooltip_jogo):
        // a palavra é a MESMA do fio (o frame 0 do boas-vindas veste o
        // estado de verdade logo depois — a perícia do dump-122 nomeou
        // o assento sem indicativo claro: agora o estado fala NA CARA)
        btn_game.set_visible(true);
        btn_game.set_tooltip_text(Some(&tooltip_jogo(false, elite_core::PowerProfile::Balanced)));
        // F28 (1.0-148) — O DEBOUNCE É DO BOTÃO, NÃO DO BOTÃO
        // ESQUERDO (a prova do dossiê às 20:27: o clique DIREITO do
        // assento tinha NENHUM guarda — o eco dele nascia um pedido
        // cada, e a rajada espaçada atravessava o debounce da fila do
        // daemon INTEIRA; o carimbo agora é COMPARTILHADO: esquerdo e
        // direito juram pelo MESMO relógio — um pedido por janela de
        // gesto, de QUALQUER dedo)
        let ultimo_clique = Rc::new(Cell::new(
            std::time::Instant::now() - Duration::from_secs(10),
        ));
        {
            let bus = st.borrow().bus_cli.clone();
            let ultimo_clique = ultimo_clique.clone();
            // E199 F2.1 — O DEBOUNCE DO CLIQUE (~300ms): a rajada
            // ON→OFF→ON do duplo clique nervoso NUNCA atravessa — um
            // pedido por janela de gesto, o estágio REAL volta pelo fio
            // e o toast do craft-game de sempre confirma a transição
            btn_game.connect_clicked(move |_| {
                let agora = std::time::Instant::now();
                if agora.duration_since(ultimo_clique.get()) < Duration::from_millis(300) {
                    return; // o eco do MESMO gesto — o debounce come
                }
                ultimo_clique.set(agora);
                // E198 T3 — O CLIQUE FALA COM O ESTÁGIO REAL (a bancada
                // 1.0-115 flagrou o flip otimista de era: o assento
                // acendia ANTES do motor e MENTIA quando o gamemoded
                // recusava — o pedido agora viaja PELO BUS ao daemon
                // (BusReq::Game → craft-game → game-notify) e a verdade
                // volta pelo fio GameMode: o assento só acende com o
                // estágio VESTIDO de verdade; sem fio (barra órfã de
                // daemon) o fork direto é a queda de sempre)
                if bus.borrow().is_some() {
                    pede_jogo(&bus, elite_core::GameCmd::Toggle);
                } else {
                    solta(&["craft-game", "toggle"]);
                }
            });
        }
        {
            // F5 (1.0-124) — O DIREITO ALTERNA COMO O ESQUERDO (a diretriz
            // da reescrita: clique esquerdo OU direito alternam
            // ATOMICAMENTE o estado no daemon — o Off de dedo de era
            // morre com o estado atômico: um verbo, uma verdade, o
            // assento veste pelo fio no MESMO gesto). F28 — o carimbo
            // COMPARTILHADO veste: o direito come o eco pela MESMA
            // janela de 300ms do esquerdo (a prova de 20:27: o eco do
            // direito atravessava SEM guarda nenhuma)
            let bus = st.borrow().bus_cli.clone();
            let ultimo_clique = ultimo_clique.clone();
            clique_solto(&btn_game, move |botao| if botao == 3 {
                let agora = std::time::Instant::now();
                if agora.duration_since(ultimo_clique.get()) < Duration::from_millis(300) {
                    return; // o eco do MESMO gesto — o MESMO debounce do esquerdo
                }
                ultimo_clique.set(agora);
                if bus.borrow().is_some() {
                    pede_jogo(&bus, elite_core::GameCmd::Toggle);
                } else {
                    solta(&["craft-game", "toggle"]);
                }
            });
        }
        {
            // F5 (1.0-124) — O SCROLL TROCA O PERFIL PELO FIO DO DAEMON (a
            // reescrita do modo de jogo: o perfil de energia é o estado do
            // elite-daemon — o pedido viaja como BusReq::Profile, o
            // governor de CPU e o DPM da GPU vestem NO sysfs pelo
            // ajudante raiz da casa, ZERO powerprofilesctl — a perícia do
            // dump-123 fotografou o SEM_POWERPROFILESCTL: o gesto de era
            // nascia morto); o debounce de 350ms come o eco da roda e o
            // toast único -r 9105 confirma o perfil novo
            let st = st.clone();
            let ultimo = Rc::new(Cell::new(
                std::time::Instant::now() - Duration::from_secs(10),
            ));
            // E196 A1 — O LIMIAR VESTE O GESTO (o GTK4 emite deltas de
            // roda ±1.0 por entalhe E deltas fracionários ~0.1 por
            // evento do trackpad Smooth — só o entalhe é gesto de troca:
            // o eco encostado do trackpad NÃO troca o perfil sozinho)
            scroll(&btn_game, move |dy| {
                if !dy_de_gesto(dy) {
                    return; // o eco fracionário do trackpad — o LIMIAR come
                }
                let agora = std::time::Instant::now();
                if agora.duration_since(ultimo.get()) < Duration::from_millis(350) {
                    return; // o eco do MESMO gesto — o debounce come
                }
                ultimo.set(agora);
                // o anel caminha a partir do perfil VIVO do estado (o
                // giro tem SENTIDO: cima = próximo, baixo = anterior)
                let (perfil, bus) = {
                    let s = st.borrow();
                    let cli = s.bus_cli.borrow().clone();
                    (s.perfil_energia, cli)
                };
                let alvo = perfil_passo(perfil, dy < 0.0);
                std::thread::spawn(move || pede_perfil_energia(bus.as_ref(), alvo));
            });
        }
        // E195 T5 — O GAMEPAD ENTRA NO GRUPO DO SISTEMA (a diretriz:
        // agrupar TODOS os ícones do sistema juntos à direita E a
        // pílula MPRIS imediatamente À ESQUERDA desse grupo — o botão
        // de era sozinho antes do divisor era o espaçador largo com
        // cara de placeholder; hoje a ordem é [Mídia] | [game · áudio
        // · mic · rede · bt · bateria · sessão] — o divisor separa a
        // MÍDIA do SISTEMA, nada mais)


        // O PLAYER MPRIS NATIVO (2.0 → F25 · 1.0-145: o estado chega PELO
        // FIO — o quadro que o daemon ELEGE entre os players vivos pelo
        // GetAll + PropertiesChanged; zero playerctl, zero polling). As
        // AÇÕES também viajam no fio: esquerdo = Play/Pause, scroll
        // cima/baixo = próxima/anterior, direito = FOCAR a janela do
        // player (a escada de foco do daemon).
        // A PÍLULA: ícone de AÇÃO + "Título — Artista" (o juízo mora no
        // state::media_pill); oculta (o contêiner INTEIRO desce, 0px)
        // sem mídia válida, visível tocando OU pausado — o pausado veste
        // a meia-luz (.pausado) e o ▶.
        btn_player.set_widget_name("playerbtn");
        btn_player.set_has_frame(false);
        btn_player.set_valign(gtk::Align::Center);
        {
            // F20 — O TÍTULO/CAPA É BOTÃO PRÓPRIO (a diretriz do player
            // da top bar: clicar no TÍTULO foca a janela do reprodutor
            // E fecha qualquer overlay aberto; o ícone de ação do pill
            // segue Play/Pause — as DUAS portas no MESMO assento)
            let linha = gtk::Box::new(gtk::Orientation::Horizontal, 5);
            player_img.set_pixel_size(14);
            player_img.set_valign(gtk::Align::Center);
            player_label.set_valign(gtk::Align::Center);
            // o texto é MARKUP escapado (glib::markup_escape_text): o
            // "&"/"<"/">" de um título nunca derruba o Pango
            player_label.set_use_markup(true);
            let titulo = gtk::Box::new(gtk::Orientation::Horizontal, 5);
            titulo.set_valign(gtk::Align::Center);
            titulo.append(&player_label);
            let btn_titulo = gtk::Button::new();
            btn_titulo.set_has_frame(false);
            btn_titulo.set_valign(gtk::Align::Center);
            btn_titulo.set_child(Some(&titulo));
            {
                let st = st.clone();
                let bus = st.borrow().bus_cli.clone();
                btn_titulo.connect_clicked(move |_| {
                    // F20 — o clique no título/capa do player: foca a
                    // janela do reprodutor E fecha qualquer overlay aberto
                    fecha_overlays_da_barra(&st);
                    pede_bus(&bus, elite_core::MediaCmd::Focus);
                });
            }
            linha.set_valign(gtk::Align::Center);
            linha.append(&player_img);
            linha.append(&btn_titulo);
            btn_player.set_child(Some(&linha));
        }
        btn_player.set_visible(false);
        btn_player.set_tooltip_text(Some(
            "Mídia — clique no ▶⏸: play/pause · clique no título: trazer o player à frente · scroll: faixa",
        ));
        // 1.0-105 — o ESQUERDO (Play/Pause) pelo `clicked`; o MEIO/DIREITO
        // seguem no gesture (próxima faixa / focar o player)
        {
            let bus = st.borrow().bus_cli.clone();
            btn_player.connect_clicked(move |_| {
                pede_bus(&bus, elite_core::MediaCmd::PlayPause);
            });
        }
        {
            let st = st.clone();
            let bus = st.borrow().bus_cli.clone();
            clique_solto(&btn_player, move |botao| {
                let verbo = match botao {
                    2 => elite_core::MediaCmd::Next,
                    3 => {
                        // F20 — o FOCO do direito fecha os overlays junto
                        // (a janela do reprodutor nasce À VISTA)
                        fecha_overlays_da_barra(&st);
                        elite_core::MediaCmd::Focus
                    }
                    _ => return,
                };
                pede_bus(&bus, verbo);
            });
        }
        {
            let bus = st.borrow().bus_cli.clone();
            // F9 (1.0-128) — O SCROLL COM TRAILING DE 180ms (a diretriz
            // da frente 9: a trava LEADING de 500ms de era mandava o
            // comando NO PRIMEIRO passo e o resto da rajada morria no
            // limiar — o Firefox engolia rajadas e DESCARTAVA o
            // retrocesso; agora a rajada INTEIRA acumula na MESMA
            // janela rearmada a cada passo e UM comando limpo sai
            // DEPOIS do silêncio de 180ms — a MESMA gramática do volume,
            // o freio de 500ms do daemon segue como juiz na frente)
            let acumulado: Rc<RefCell<(i64, u64)>> = Rc::new(RefCell::new((0, 0)));
            scroll(&btn_player, {
                let acumulado = Rc::clone(&acumulado);
                let bus = Rc::clone(&bus);
                move |dy| {
                    if !dy_de_gesto(dy) {
                        return; // o eco fracionário do trackpad — o LIMIAR come
                    }
                    // a diretriz de sempre: scroll para CIMA (dy<0) =
                    // PRÓXIMA faixa · para BAIXO (dy>0) = faixa ANTERIOR
                    acumula_faixa(&acumulado, dy < 0.0, &bus);
                }
            });
        }
        dir.append(&btn_player);

        // 1.0-109 §2.2 — O PILL ÚNICO (a diretriz: ZERO botões extras —
        // o ⏭ avulso de era ocupava a faixa sem botão de retroceder; o
        // scroll do PRÓPRIO pill veste a faixa: cima = próxima, baixo =
        // anterior, com o DEBOUNCE de 250ms que mata o salto duplo do
        // gesto — os controles vivem TODOS no próprio pill).

        // 1.0-109 §2.3 → E195 T5 — O DIVISOR ENTRE MÍDIA E SISTEMA (o
        // grupo da direita nasce: o divisor sutil separa a PÍLULA de
        // mídia (visível SÓ com player vivo — imediatamente à esquerda
        // daqui) dos ícones de MÁQUINA (game · 🔊 · 🎙 · 🌐 · ᛒ / bateria
        // · ⏻ — TODOS juntos à direita, sem espaçador largo de era); o
        // padding dos ícones segue UNIFORME dentro de cada grupo)
        dir.append(&separa_grupo());
        // E195 T5 — o gamepad abre o GRUPO DO SISTEMA (a diretriz:
        // apenas UM ícone de controle na barra e ele mora com os
        // ícones de máquina — o assento de era ANTES do divisor era o
        // vazio largo entre a mídia e o hardware)
        dir.append(&btn_game);

        // E149/E151 — O MAPA DIRETO DO ÁUDIO: SAÍDA é o botão de
        // cima; o ESQUERDO abre a FERRAMENTA dedicada (pwvucontrol), o
        // DIREITO alterna o mudo da SAÍDA, o SCROLL ajusta o volume —
        // o mudo do MICROFONE morou no clique do meio e MORRE (o mic
        // ganhou assento próprio abaixo).
        btn_audio.set_has_frame(false);
        btn_audio.set_child(Some(&audio_img));
        btn_audio.set_tooltip_text(Some(
            "Áudio (saída) — clique: pwvucontrol · scroll: volume · direito: mudo",
        ));
        // 1.0-105 — o ESQUERDO (o mixer dedicado) pelo `clicked`; o
        // DIREITO (mudo da saída) segue no gesture. F20 — o clique que
        // LANÇA janela externa fecha a gaveta e qualquer popover aberto
        // (a janela nova nasce À VISTA, sem overlay de era na frente)
        {
            let st = st.clone();
            btn_audio.connect_clicked(move |_| {
                fecha_overlays_da_barra(&st);
                abre_mixer();
            });
        }
        {
            let st = st.clone();
            clique_solto(&btn_audio, move |botao| if botao == 3 {
                solta(&["wpctl", "set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]);
                pede_audio_detalhe();
                osd_volume();
            } else if botao == 2 {
                // F29 T6 — O MEIO É DO PLAY MULTI (a diretriz do dono:
                // tocar em DUAS saídas ao mesmo tempo): o verbo viaja
                // pelo BUS (o daemon veste/cai o module-combine-sink do
                // PipeWire, o default segue o combine e o AudioState
                // novo publica na hora). O alvo nasce do estado REAL
                // do fio (ligado desliga, calado liga — o mesmo juízo
                // alvo_radio de sempre); o ícone/tooltip veste pelo
                // AudioState.play_multi do próximo quadro
                let (multi, cli) = {
                    let s = st.borrow();
                    let cli = s.bus_cli.borrow().clone();
                    (s.play_multi, cli)
                };
                std::thread::spawn(move || {
                    let on = !multi;
                    match cli.as_ref().map(|c| c.send_req(elite_core::BusReq::PlayMulti { on })) {
                        Some(Some(_)) => {
                            if on {
                                toast_audio("Play Multi ligando — o áudio sai em todas as saídas")
                            } else {
                                toast_audio("Play Multi desligando — a saída única de sempre")
                            }
                        }
                        _ => toast_audio("O daemon calado — o Play Multi fica"),
                    }
                });
            });
        }
        {
            // 1.0-110 T5 — O VOLUME COALESCIDO NO SCROLL TRAILING (a
            // diretriz: a rajada de rolagem de era era UM wpctl POR
            // passo — dez scrolls = DEZ forks; o acumulador soma a rajada
            // e cada passo REARMA a janela de 70ms: o gesto silenciou,
            // UM wpctl com o TOTAL — a geração guarda quem é a última
            // janela; o daemon coalesce 400ms na frente dele)
            let acumulado: Rc<RefCell<(i64, u64)>> = Rc::new(RefCell::new((0, 0)));
            scroll(&btn_audio, {
                let acumulado = Rc::clone(&acumulado);
                move |dy| {
                    acumula_volume(&acumulado, dy < 0.0, 5, "@DEFAULT_AUDIO_SINK@");
                }
            });
        }
        dir.append(&btn_audio);

        // E151 — O MICROFONE É ASSENTO PRÓPRIO (a diretriz: Áudio e
        // Microfone SEPARADOS com ícones de mudo distintos): o ESQUERDO
        // abre o mesmo mixer (aba de entrada), o DIREITO alterna o mudo
        // da ENTRADA, o SCROLL ajusta o ganho — nada do segundo lado
        // escondido num clique do meio que ninguém descobre.
        btn_mic.set_widget_name("micbtn");
        btn_mic.set_has_frame(false);
        btn_mic.set_child(Some(&mic_img));
        btn_mic.set_tooltip_text(Some(
            "Microfone (entrada) — clique: pwvucontrol · scroll: ganho · direito: mudo",
        ));
        // 1.0-105 — idem do áudio: o ESQUERDO (o mixer, aba de
        // entrada) pelo `clicked`; o DIREITO (mudo do mic) no gesture
        // F20 — o lançamento externo fecha os overlays (a janela à vista)
        {
            let st = st.clone();
            btn_mic.connect_clicked(move |_| {
                fecha_overlays_da_barra(&st);
                abre_mixer();
            });
        }
        {
            clique_solto(&btn_mic, move |botao| if botao == 3 {
                solta(&["wpctl", "set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"]);
                pede_audio_detalhe();
            });
        }
        {
            // 1.0-110 T5 — idem do áudio: o ganho do mic veste o MESMO
            // acumulador trailing (a rajada vira UM wpctl com o total —
            // o acumulador nasce FORA do closure: a rajada inteira soma
            // na MESMA janela de 70ms)
            let acumulado: Rc<RefCell<(i64, u64)>> = Rc::new(RefCell::new((0, 0)));
            scroll(&btn_mic, {
                let acumulado = Rc::clone(&acumulado);
                move |dy| {
                    // E195-b T2 — O GANHO VESTE O PASSO DE 5% (a diretriz
                    // de simetria: o microfone segue o MESMO passo da
                    // saída — o 3% de era era meio-gesto)
                    acumula_volume(&acumulado, dy < 0.0, 5, "@DEFAULT_AUDIO_SOURCE@");
                }
            });
        }
        dir.append(&btn_mic);

        // A REDE PERSISTENTE (a cura A4: o botão NUNCA sai — Cabo/
        // Wi-Fi/Desligado com ÍCONE GTK SEMPRE). 1.0-110 T1 — O ESTADO
        // é o PUSH do daemon (BusMsg::Network por evento do ConnMan —
        // E195 T2: plug/unplug veste <500ms, zero belt de fork). E195
        // T2 → E200 F2 — O CLIQUE ABRE A FERRAMENTA COMPLETA DA COMUNIDADE
        // (a diretriz do princípio 2: o esquerdo abre a PORTA ÚNICA
        // `elite-abre-rede` — o iwgtk GTK4 do iwd quando presente, a
        // queda honesta veste o iwctl OFICIAL no foot; a MESMA porta
        // da tecla W-n e da gaveta).
        // E195-b T1 → E200 F2 — A GRAMÁTICA DE 3 GESTOS (a REDE NATIVA):
        // · ESQUERDO abre o gerenciador IMEDIATAMENTE (zero atraso de
        //   clique — a porta única da casa);
        // · DIREITO liga/desliga a INTERFACE ATIVA do meio SELECIONADO
        //   (wifi: iwctl device <iface> set-property Powered on/off —
        //   a placa e o LED, a volta reconecta às redes conhecidas;
        //   ethernet: networkctl up/down <iface> — o link de fio); a
        //   direção nasce do EstadoRede do fio do daemon e o efeito
        //   volta pelo MESMO bus (o ouvidor iwd/networkd publica a
        //   mudança real — o ícone veste <500ms);
        // · SCROLL (cima OU baixo, limiar 0.5 + debounce 350ms) alterna
        //   a PREFERÊNCIA ethernet ↔ wifi: persiste no
        //   `~/.config/elite/net-mode`, veste o ícone NA HORA e avisa
        //   no toast único (notify-send -r 9102).
        // O ícone é SEMPRE do MEIO SELECIONADO (aceso conectado, opaco
        // desconectado — o fio do daemon acende a luz).
        btn_rede.set_widget_name("netbtn");
        btn_rede.set_has_frame(false);
        btn_rede.set_child(Some(&rede_img));
        btn_rede.set_tooltip_text(Some(
            // v179 — a régua enxuta da bolha (duas linhas curtas)
            "Rede\nclique: gerenciar · direito: rádio Wi-Fi · scroll: cabo/Wi-Fi",
        ));
        {
            let st = st.clone();
            btn_rede.connect_clicked(move |_| {
                // E200 F2 — A PORTA ÚNICA (a diretriz: o clique abre o
                // iwgtk VIA elite-abre-rede — o W-n e a gaveta
                // vestem a MESMA porta, um endereço só). F20 — o clique
                // que lança janela externa fecha os overlays da casa
                fecha_overlays_da_barra(&st);
                abre_rede();
            });
        }
        {
            let st = st.clone();
            clique_solto(&btn_rede, move |botao| if botao == 2 {
                fecha_overlays_da_barra(&st);
                abre_rede();
            } else if botao == 3 {
                // F4 (1.0-123) → F24 (1.0-144) → F29 (1.0-149) — O
                // DIREITO É DO MEIO ATIVO (a evidência do dump de 3h50:
                // a internet caía NO CABO e a interface segurava a rota
                // padrão sem porta de saída — o direito de era só falava
                // com o RÁDIO, o dono não tinha como soltar o fio).
                // F31 — O ISOLAMENTO ESTRITO (a lição do dump-150: o
                // direito de era alternava o MEIO ATIVO — o dono no
                // cabo via a rota MORRER com o Wi-Fi ainda dormindo e o
                // log fotografou 'cabo down' E 'Powered=false' no mesmo
                // giro). O juízo puro alvo_meio agora é do MEIO
                // SELECIONADO (o que o ícone veste — o net-mode do
                // scroll): cabo veste Ethernet{vivo→solta/morto→religa}
                // (networkctl da interface cabeada SÓ), Wi-Fi veste
                // Radio{ligado→desliga/apagado→liga} (Powered do iwd
                // SÓ) — o outro meio JAMAIS é tocado no gesto. O
                // efeito volta SOZINHO pelos eventos do networkd/iwd
                // (o ouvidor do censo publica a foto nova — o ícone
                // veste no gesto)
                let (meio, cli) = {
                    let s = st.borrow();
                    let cli = s.bus_cli.borrow().clone();
                    (
                        alvo_meio(s.net_mode, s.rede, s.wifi.as_ref().map(|w| w.powered)),
                        cli,
                    )
                };
                std::thread::spawn(move || {
                    let pedido = match meio {
                        AcaoMeio::Ethernet(on) => {
                            let req = elite_core::BusReq::Ethernet { on };
                            let msg = if on {
                                "Cabo religando… (o networkctl up devolve o fio ao ar)"
                            } else {
                                "Cabo saindo do ar… (a rota cai com o link — o Wi-Fi assume)"
                            };
                            (req, msg)
                        }
                        AcaoMeio::Radio(on) => {
                            let req = elite_core::BusReq::WifiRadio { on };
                            let msg = if on {
                                "Rádio Wi-Fi ligando…"
                            } else {
                                "Rádio Wi-Fi desligando…"
                            };
                            (req, msg)
                        }
                    };
                    match cli.as_ref().map(|c| c.send_req(pedido.0)) {
                        Some(Some(_)) => toast_rede(pedido.1),
                        _ => toast_rede("O daemon calado — a rede fica"),
                    }
                });
            });
        }
        {
            // E195-b T1 — O SCROLL TROCA CABO ↔ Wi-Fi (debounce de
            // 350ms — a diretriz: o gesto da roda/trackpad dispara
            // vários eventos no mesmo toque, o freio segura o eco e a
            // troca veste UMA vez por gesto)
            let st = st.clone();
            let ultimo = Rc::new(Cell::new(
                std::time::Instant::now() - Duration::from_secs(10),
            ));
            // E196 A1 — O LIMIAR VESTE O GESTO (a diretriz da
            // blindagem: só o entalhe da roda ±1.0 é TROCA — o eco
            // fracionário do trackpad encostado não desconecta NADA)
            scroll(&btn_rede, move |dy| {
                if !dy_de_gesto(dy) {
                    return; // o eco fracionário do trackpad — o LIMIAR come
                }
                let agora = std::time::Instant::now();
                if agora.duration_since(ultimo.get()) < Duration::from_millis(NET_TROCA_MS) {
                    return; // o eco do MESMO gesto — o debounce come
                }
                ultimo.set(agora);
                let atual = st.borrow().net_mode;
                std::thread::spawn(move || troca_rede(atual));
            });
        }
        dir.append(&btn_rede);

        // E149 — O BLUETOOTH DIRETO (a diretriz: o clique ESQUERDO abre
        // o gerenciador de VERDADE — o blueman-manager da casa, que o
        // elite-clean não remove mais; o DIREITO alterna o POWER do
        // adaptador na hora — a ação imediata sem janela).
        btn_bt.set_has_frame(false);
        btn_bt.set_child(Some(&bt_img));
        btn_bt.set_tooltip_text(Some(
            "Bluetooth — clique: gerenciar (blueman) · direito: ligar/desligar · scroll: conectar o último pareado",
        ));
        {
            // 1.0-105 — o ESQUERDO (blueman-manager) pelo `clicked` do
            // próprio botão; o DIREITO (power) segue no gesture. F20 —
            // o lançamento externo fecha os overlays (a janela à vista)
            let st = st.clone();
            btn_bt.connect_clicked(move |_| {
                if std::path::Path::new("/usr/bin/blueman-manager").exists() {
                    fecha_overlays_da_barra(&st);
                    solta(&["blueman-manager"]);
                } else {
                    log("bluetooth: blueman-manager ausente — o pacote chega pelo elite-update (a cura da casa)");
                }
            });
        }
        {
            clique_solto(&btn_bt, move |botao| if botao == 3 {
                std::thread::spawn(move || {
                    let ligado = um_longo("bluetoothctl", &["show"]).map(|t| bt_ligado(&t));
                    if let Some(on) = ligado {
                        let cmd = if on { "off" } else { "on" };
                        solta(&["bluetoothctl", "power", cmd]);
                        // 1.0-110 T1 — o refresh do GESTO veste pela
                        // PONTE (o fio do daemon confirma logo depois:
                        // o PropertiesChanged do BlueZ publica no bus)
                        entrega(Msg::Bt(Some(!on), None));
                    }
                });
            });
        }
        {
            // E195-b T2 — O SCROLL DO BLUETOOTH CONECTA/DESCONECTA O
            // ÚLTIMO PAREADO (a diretriz de simetria: o gesto veste o
            // device mais recente da lista do bluetoothctl — conectado
            // solta, desconectado veste; o debounce de 400ms come o
            // eco da roda, o toast único -r 9104 fala o nome do device)
            let ultimo = Rc::new(Cell::new(
                std::time::Instant::now() - Duration::from_secs(10),
            ));
            // E196 A1 — O LIMIAR VESTE O GESTO (o mesmo portão da
            // rede: o eco encostado do trackpad não desconecta o
            // fone — só o entalhe da roda vale TROCA)
            scroll(&btn_bt, move |dy| {
                if !dy_de_gesto(dy) {
                    return; // o eco fracionário do trackpad — o LIMIAR come
                }
                let agora = std::time::Instant::now();
                if agora.duration_since(ultimo.get()) < Duration::from_millis(400) {
                    return; // o eco do MESMO gesto — o debounce come
                }
                ultimo.set(agora);
                std::thread::spawn(troca_device_bluetooth);
            });
        }
        dir.append(&btn_bt);
    }

    // v170.6 — O BOTÃO DE PROJEÇÃO COM VISIBILIDADE DINÂMICA (a diretriz
    // do dono para o Bloco 2 da dose: no desktop de UM monitor ele NÃO
    // paga assento — nasce ESCONDO e vive SÓ com 2+ saídas no ar; o censo
    // é do FIO (BusMsg::Outputs — o daemon conta os globals wl_output por
    // EVENTO, zero polling na barra). O CLIQUE abre o craft-display-
    // switch menu (a MESMA folha do W-p) e os atalhos W-p/menu.xml
    // seguem as portas de sempre para quando plugar TV/segundo monitor)
    {
        let btn_proje = gtk::Button::new();
        btn_proje.set_widget_name("projetbtn");
        btn_proje.set_has_frame(false);
        {
            let img = gtk::Image::from_icon_name("video-display-symbolic");
            img.set_pixel_size(16);
            btn_proje.set_child(Some(&img));
        }
        btn_proje.set_tooltip_text(Some("Projeção — estender / duplicar / VRR (o W-p é a mesma folha)"));
        // o frame 0 nasce ESCONDO (o censo do fio decide — o primeiro
        // quadro Outputs veste a visibilidade real)
        btn_proje.set_visible(false);
        let st_proje = st.clone();
        let btn_assento = btn_proje.clone();
        btn_proje.connect_clicked(move |_| {
            solta(&["craft-display-switch", "menu"]);
            // v177 — O ASSENTO DO POP-UP (a diretriz do fechamento-176)
            acende_assento_popover(&st_proje, btn_assento.clone());
        });
        dir.append(&btn_proje);
        // o punho veste o ESTADO (o braço Msg::Outputs do aplica lê o
        // mesmo botão — o frame 0 do literal nasce escondido e este
        // objeto real o substitui ANTES do primeiro quadro do fio)
        st.borrow_mut().btn_proje = btn_proje;
    }

    // A BATERIA VIVA (só quando EXISTE — desktop não paga o assento): o
    // frame 0 já nasce cheio, o belt de 30s renova pelo /sys (sem fork
    // nenhum — o /sys é barato). E147: ícone GTK + percentual (o glifo
    // Nerd f0e7 morre com a fonte que não o tinha). v157 (E44) — O PILL
    // GANHA O WATT E A ETIQUETA EPP: o texto vira "40% · 7.4 W" com a
    // etiqueta curta do EPP que o sysfs veste de verdade (BAT na
    // bateria do cabo · ECO na crítica · BAL na tomada · PERF no jogo —
    // o perfil lógico mora no bus, o EPP mora no /sys) e o CLIQUE/SCROLL
    // trocam o perfil pelo fio do daemon (economia → balanceado →
    // desempenho; o "bateria" balance_power é o CABO, não um quarto
    // perfil — o EPP narra o que vestiu). O DIREITO segue o resumo
    // falado de sempre (craft-bat). A bateria da vez é achada pelo
    // TIPO (BAT0/BAT1/BATC — o índice é do fabricante, nunca da casa).
    let caminho_bat = acha_bateria(std::path::Path::new("/sys/class/power_supply"));
    let tem_contador_bateria = caminho_bat.is_some();
    if let Some(ps_bat) = &caminho_bat {
        let btn_bat = gtk::Button::new();
        btn_bat.set_widget_name("batbtn");
        btn_bat.set_has_frame(false);
        let viva0 = le_bateria_viva(ps_bat);
        let epp0 = le_epp(std::path::Path::new("/sys"));
        // F27 — o tooltip nasce com o ESTADO VIVO (o belt de 30s veste a
        // cada rodada — o dono LÊ o estado no ponteiro antes do clique)
        btn_bat.set_tooltip_text(Some(&match &viva0 {
            Some(bv) => tooltip_bateria(bv.cap, bv.carregando, bv.watts, epp0.as_deref()),
            None => "Bateria — clique/deslize: trocar o perfil · direito: o resumo falado".to_string(),
        }));
        // v157 — O ESQUERDO TROCA O PERFIL pelo fio (o anel da casa no
        // passo seguinte; o debounce de 300ms come o eco do duplo clique)
        {
            let st = st.clone();
            let ultimo = Rc::new(Cell::new(
                std::time::Instant::now() - Duration::from_secs(10),
            ));
            btn_bat.connect_clicked(move |_| {
                let agora = std::time::Instant::now();
                if agora.duration_since(ultimo.get()) < Duration::from_millis(300) {
                    return;
                }
                ultimo.set(agora);
                let (perfil, bus) = {
                    let s = st.borrow();
                    let cli = s.bus_cli.borrow().clone();
                    (s.perfil_energia, cli)
                };
                let alvo = perfil_passo(perfil, true);
                std::thread::spawn(move || pede_perfil_energia(bus.as_ref(), alvo));
            });
        }
        // 1.0-105 — O DIREITO segue o resumo falado (craft-bat na porta
        // de sempre — a mão que quer OUVIR a bateria não perde a porta)
        clique_solto(&btn_bat, |botao| {
            if botao == 3 {
                solta(&["craft-bat"]);
            }
        });
        // v157 — O SCROLL TROCA O PERFIL (o mesmo anel do botão de jogo:
        // cima = próximo, baixo = anterior; o limiar come o eco do
        // trackpad e o debounce de 350ms come o eco da roda)
        {
            let st = st.clone();
            let ultimo = Rc::new(Cell::new(
                std::time::Instant::now() - Duration::from_secs(10),
            ));
            scroll(&btn_bat, move |dy| {
                if !dy_de_gesto(dy) {
                    return;
                }
                let agora = std::time::Instant::now();
                if agora.duration_since(ultimo.get()) < Duration::from_millis(350) {
                    return;
                }
                ultimo.set(agora);
                let (perfil, bus) = {
                    let s = st.borrow();
                    let cli = s.bus_cli.borrow().clone();
                    (s.perfil_energia, cli)
                };
                let alvo = perfil_passo(perfil, dy < 0.0);
                std::thread::spawn(move || pede_perfil_energia(bus.as_ref(), alvo));
            });
        }
        let img = gtk::Image::from_icon_name("battery-good-symbolic");
        img.set_pixel_size(16);
        let rot = gtk::Label::new(None);
        let rot_epp = gtk::Label::new(None);
        rot_epp.set_opacity(0.7);
        if let Some(bv) = &viva0 {
            img.set_icon_name(Some(bat_icone(bv.cap)));
            rot.set_text(&texto_bateria(bv));
            if let Some(e) = &epp0 {
                rot_epp.set_text(epp_curto(e));
            }
        }
        let linha = gtk::Box::new(gtk::Orientation::Horizontal, 5);
        linha.append(&img);
        linha.append(&rot);
        linha.append(&rot_epp);
        btn_bat.set_child(Some(&linha));
        dir.append(&btn_bat);
        {
            let mut s = st.borrow_mut();
            s.btn_bat = Some(btn_bat);
            s.bat_img = Some(img);
            s.bat_rot = Some(rot);
            s.bat_epp = Some(rot_epp);
        }
    }

    // v157 (E44) — O BRILHO NO GRUPO DA MÁQUINA (só quando o painel
    // EXISTE: um nó vivo em /sys/class/backlight — o notebook; o desktop
    // sem backlight não paga o assento, a lei do gate de hardware). O
    // pill mostra o percentual do nó VIVO (o de MAIOR max_brightness —
    // amdgpu_bl1/intel_backlight, nunca o acpi_video0 fantasma), o SCROLL
    // ajusta 5% pela porta elite-brightness (o piso de 1% e o OSD são
    // DELA — a barra nunca escreve no sysfs) e o CLIQUE narra o OSD.
    let tem_backlight =
        le_backlight_pct(std::path::Path::new("/sys/class/backlight")).is_some();
    if tem_backlight {
        let btn_br = gtk::Button::new();
        btn_br.set_widget_name("brilhobtn");
        btn_br.set_has_frame(false);
        if let Some(pct) = le_backlight_pct(std::path::Path::new("/sys/class/backlight")) {
            btn_br.set_tooltip_text(Some(&format!(
                "Brilho · {pct}% — deslize: ajusta 5% (o piso é 1%) · clique: o OSD narra"
            )));
        }
        // o CLIQUE narra (o OSD do elite-brightness — zero escrita no gesto)
        btn_br.connect_clicked(move |_| {
            solta(&["elite-brightness", "show"]);
        });
        // o SCROLL ajusta (cada entalhe da roda é UM passo de 5% — o
        // limiar come o eco do trackpad; o merge PERDERIA passos, cada
        // entalhe veste o seu)
        scroll(&btn_br, move |dy| {
            if !dy_de_gesto(dy) {
                return;
            }
            let verbo = if dy < 0.0 { "up" } else { "down" };
            solta(&["elite-brightness", verbo]);
        });
        let img_br = gtk::Image::from_icon_name("display-brightness-symbolic");
        img_br.set_pixel_size(16);
        let rot_br = gtk::Label::new(None);
        if let Some(pct) = le_backlight_pct(std::path::Path::new("/sys/class/backlight")) {
            rot_br.set_text(&format!("{pct}%"));
        }
        let linha_br = gtk::Box::new(gtk::Orientation::Horizontal, 5);
        linha_br.append(&img_br);
        linha_br.append(&rot_br);
        btn_br.set_child(Some(&linha_br));
        dir.append(&btn_br);
        {
            let mut s = st.borrow_mut();
            s.brilho_rot = Some(rot_br);
            s.brilho_btn = Some(btn_br);
        }
    }

    // 1.0-109 §2.3 → E198 T5 — O DIVISOR ENTRE HARDWARE E SESSÃO (o
    //    último grupo da faixa: o ⏻ da sessão lê-se DE LONGE, separado
    //    da máquina). E198 T5 — O PONTO RESIDUAL MORRE (a bancada
    //    1.0-115 fotografou o 'ponto azul' entre Bluetooth e Energia:
    //    o divisor de 1px SEM contador ao lado — desktop sem BAT0 —
    //    lia-se como um PIXEL solto no vão, não como grupo; o divisor
    //    só VIVE quando o grupo dele tem o que separar: a bateria (o
    //    CONTADOR) presente — sem contador o assento DESCE
    //    (set_visible(false)) e o vão fica LIMPO)
    let sep_sessao = separa_grupo();
    // E198 T5 → v157 — o divisor desce quando o grupo da máquina está
    // VAZIO (sem bateria E sem brilho — o pill novo também sustenta o
    // grupo sozinho no notebook com bateria morta)
    if !tem_contador_bateria && !tem_backlight {
        sep_sessao.set_visible(false);
    }
    dir.append(&sep_sessao);

    // ── A SESSÃO + ENERGIA usam a mesma superfície do seletor (também
    //    acionada por XF86PowerOff); não há um segundo menu próprio ──
    let btn_power = gtk::Button::new();
    btn_power.set_widget_name("powerbtn");
    btn_power.set_has_frame(false);
    {
        let img = gtk::Image::from_icon_name("system-shutdown-symbolic");
        img.set_pixel_size(16);
        btn_power.set_child(Some(&img));
    }
    btn_power.set_tooltip_text(Some(
        // v179 — A BOLHA ENXUTA (a prova da auditoria-178, SECAO 22: o
        // tooltip do ⏻ media 880px de LARGURA — a linha única de 80
        // chars; a régua nova são DUAS linhas curtas, o título na cara)
        "Sessão e energia\nBloquear · Encerrar sessão · Suspender · Reiniciar · Desligar",
    ));
    {
        let st = st.clone();
        let btn_assento = btn_power.clone();
        btn_power.connect_clicked(move |_| {
            fecha_irmaos_da_barra(&st);
            solta(&["craft-idle", "menu"]);
            // v177 — O ASSENTO DO POP-UP (a diretriz: o ícone do módulo
            // cujo card está aberto acende na barra — a vigia lê o
            // /proc até o chooser encerrar)
            acende_assento_popover(&st, btn_assento.clone());
        });
    }
    dir.append(&btn_power);
    // v178 — o assento do ⏻ no Estado (o vigia do pidfile o acende
    // quando o card nasce por OUTRA porta — W-p, menu.xml)
    st.borrow_mut().btn_power = btn_power;

    // os SINAIS da casa (SIGRTMIN+8 jogo · SIGUSR2 CSS; o +9 dos 2º
    // planos morreu com o módulo E147 — o handler do intervalo RT
    // inteiro segue armado pela arma_rt: venha o sinal de quem vier,
    // a barra NUNCA morre pela disposição padrão)
    unsafe {
        libc::signal(libc::SIGRTMIN() + 8, on_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGUSR2, on_signal as *const () as libc::sighandler_t);
    }

    // 1.0-109 §2.1 — O CLIQUE FORA QUE NÃO É ENGOLIDO: o press em
    // QUALQUER filho da barra fecha os menus de camada ANTES do botão
    // agir — o gesto mora na JANELA em fase de CAPTURA (vê o press
    // primeiro, de cima para baixo) e NUNCA reclama a sequência: o
    // botão embaixo recebe o MESMO evento (o clique destinado ao ícone
    // passa DIRETO, o menu desce no MESMO instante).
    {
        let st = st.clone();
        let gesto_fora = gtk::GestureClick::new();
        gesto_fora.set_button(0);
        gesto_fora.set_propagation_phase(gtk::PropagationPhase::Capture);
        gesto_fora.connect_pressed(move |_g, _n, _x, _y| {
            let cal = st.borrow().menu_cal.aberto();
            if cal {
                let s = st.borrow();
                s.menu_cal.fecha();
                drop(s);
                crate::log("menus da barra desceram pelo clique na mãe (o clique do ícone segue — nada é engolido)");
            }
        });
        window.add_controller(gesto_fora);
    }

    load_css();
    desenha_relogio(&st); // o frame 0 já nasce com a hora certa
    // v178 — O VIGIA DO PIDFILE DOS POPOVERS (a garantia do .on para as
    // OUTRAS portas: o W-p do teclado e o menu.xml abrem a folha sem
    // clique — o assento acende pelo inotify do pidfile do card)
    arma_vigia_popovers(&st);
    // E151 — A PÁLIDA DO FOCO corre sobre a ÁRVORE PRONTA (todos os
    // botões/menubuttons já nasceram): nenhum tema externo veste
    // contorno/seleção aqui nunca mais.
    apaga_foco_da_barra(corpo.upcast_ref());
    window.set_visible(true);

    log(&format!(
        "craft-bar-rs {VERSION} no ar (1.0-140 F20 · o gerenciador central de overlays: a hierarquia rígida (sessão/agenda > popovers/menu de contexto > gaveta > janelas), a abertura EXCLUSIVA que fecha os irmãos e a gaveta no mesmo gesto, o cross-dismiss pelo fio (FechaOverlays com o who que livra o autor — o réu de era engolia o próprio clique de abertura), o lançamento de janela externa que fecha TUDO e o TÍTULO do player que vira botão de FOCO (a janela do reprodutor nasce à vista) · \
         a PONTE acorda o main loop SÓ por mensagem (um idle por quadro — zero dreno periódico) · \
         relógio na VIRADA do minuto (desenha só na virada) · \
         SAÍDA e MICROFONE em assentos próprios · o volume scroll com TRAILING de 70ms · \
         rede: esquerdo a porta elite-abre-rede · direito liga/desliga a interface ativa (iwctl/networkctl — E200 F2) · \
         scroll troca a PREFERÊNCIA cabo/Wi-Fi (net-mode persistido)"
    ));

    // 1.0-110 T1 — OS SINAIS PELO CANO (self-pipe): o handler
    // async-signal-safe escreve 1 byte; a leitora dedicada dorme no
    // read(2) e entrega o veredito do atomic POR MENSAGEM na ponte —
    // zero dreno de 100ms acordando a faixa em idle (o drena morreu
    // com o canal mpsc; o cano é a via crua do Unix de sempre)
    arma_cano_sinais();
    // o RELÓGIO NA VIRADA: agenda a próxima virada do MINUTO (um
    // timeout por minuto, não um por segundo — o label só muda na
    // virada; a faixa dorme o minuto inteiro)
    agenda_relogio(&st);
    // v165 — O BELT DE 5s DA VIDA DO FIO (a evidência do
    // dump-unificado-v164 §2: o daemon morto deixava a barra com o
    // ÚLTIMO quadro CONGELADO — o canal da UI nunca fecha porque a
    // thread leitora reconecta para sempre, e a barra nunca ficava
    // sabendo da queda). O belt lê o `vivo()` do BusClient: fio caído
    // desce a pílula de mídia e apaga o fio do Bluetooth (o estado
    // morto é VESTIDO — o congelado de era nunca mais passa por vivo);
    // a reconexão traz o quadro de boas-vindas na hora (o daemon
    // responde o Hello com o snapshot inteiro — mídia, bluetooth,
    // áudio e rede repõem tudo)
    {
        let st = st.clone();
        glib::timeout_add_seconds_local(5, move || {
            let (morto, ja_morto) = {
                let s = st.borrow();
                let cli = s.bus_cli.borrow();
                let morto = cli.as_ref().is_some_and(|c| !c.vivo());
                (morto, s.fio_morto)
            };
            if morto && !ja_morto {
                {
                    let mut s = st.borrow_mut();
                    s.fio_morto = true;
                }
                log("o fio do bus CAIU — mídia e bluetooth descem até o daemon voltar (a reconexão repõe o quadro na hora)");
                entrega(Msg::Media(elite_core::MediaState::default()));
                entrega(Msg::Bt(None, None));
            } else if !morto && ja_morto {
                st.borrow_mut().fio_morto = false;
            }
            glib::ControlFlow::Continue
        });
    }

    // o BELT de 30s da bateria VIVA e do brilho (o /sys é barato — sem
    // fork na casa; os punhos diretos vestem os widgets SEM navegar os
    // filhos por índice — a navegação de era só sabia de Image+Label e
    // o pill novo carrega o WATT e a etiqueta EPP)
    if st.borrow().btn_bat.is_some() || st.borrow().brilho_rot.is_some() {
        // (o belt nasce se QUALQUER dos dois pills existe — cada rodada
        // julga o seu lado sozinho, o /sys ausente é silêncio honesto)
        let st = st.clone();
        glib::timeout_add_seconds_local(30, move || {
            let (btn, img, rot, rot_epp, rot_br, btn_br_belt) = {
                let s = st.borrow();
                (
                    s.btn_bat.clone(),
                    s.bat_img.clone(),
                    s.bat_rot.clone(),
                    s.bat_epp.clone(),
                    s.brilho_rot.clone(),
                    s.brilho_btn.clone(),
                )
            };
            // A BATERIA VIVA da vez (pelo TIPO — o BAT* pode ir e voltar:
            // a bateria removível é uma realidade de notebook)
            if let Some(bv) = acha_bateria(std::path::Path::new("/sys/class/power_supply"))
                .and_then(|ps| le_bateria_viva(&ps))
            {
                let epp = le_epp(std::path::Path::new("/sys"));
                if let Some(img) = &img {
                    img.set_icon_name(Some(if bv.carregando {
                        "battery-full-charging-symbolic"
                    } else {
                        bat_icone(bv.cap)
                    }));
                }
                if let Some(rot) = &rot {
                    rot.set_text(&texto_bateria(&bv));
                }
                if let Some(rot_epp) = &rot_epp {
                    match &epp {
                        Some(e) => rot_epp.set_text(epp_curto(e)),
                        None => rot_epp.set_text(""),
                    }
                }
                // F27 — o tooltip da bateria veste o estado da rodada (o
                // percentual, o carregando, o WATT e o EPP no ponteiro)
                if let Some(btn) = &btn {
                    btn.set_tooltip_text(Some(&tooltip_bateria(
                        bv.cap,
                        bv.carregando,
                        bv.watts,
                        epp.as_deref(),
                    )));
                }
            }
            // O BRILHO da rodada (o /sys/class/backlight é barato também)
            if let Some(pct) = le_backlight_pct(std::path::Path::new("/sys/class/backlight")) {
                if let Some(rot_br) = &rot_br {
                    rot_br.set_text(&format!("{pct}%"));
                }
                if let Some(btn_br) = &btn_br_belt {
                    btn_br.set_tooltip_text(Some(&format!(
                        "Brilho · {pct}% — deslize: ajusta 5% (o piso é 1%) · clique: o OSD narra"
                    )));
                }
            }
            glib::ControlFlow::Continue
        });
    }
}

// ── a THREAD DE FUNDO morreu INTEIRA na 1.0-110 T1 (a diretriz: TODO ──
//      estado chega por PUSH do bus — o poller de belts (áudio 2s · rede
//      5s · bluetooth 10s · cinto de jogo 30s) era um fork por cadência
//      para ler o que o daemon já publica POR EVENTO no fio. O que fica
//      é o GESTO: `pede_audio_detalhe` (o clique de mudo/scroll pergunta
//      ao wpctl NA HORA em thread curta) e os solta()s dos cliques.
//      A leitora do CANO dos sinais mora no fim do arquivo.

/// Roda UM comando curto e devolve a stdout (None em qualquer erro —
/// a UI CONSERVA o estado anterior: um engasgo nunca apaga o que o
/// dono vê). Custo: um fork; o dono é a thread de fundo.
/// E196 A1 — O TETO DE 10s (a blindagem: um aliado engasgado — um
/// connmanctl sem daemon morto, um wpctl com o PipeWire pendurado —
/// NUNCA mais pendura a worker thread para sempre; o watchdog mata o
/// filho no teto e devolve None, a UI conserva o estado anterior).
fn um_longo(prog: &str, args: &[&str]) -> Option<String> {
    use std::io::Read;
    let mut filho = Command::new(prog)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let inicio = std::time::Instant::now();
    loop {
        match filho.try_wait() {
            Ok(Some(status)) => {
                let mut saida = String::new();
                if let Some(mut so) = filho.stdout.take() {
                    let _ = so.read_to_string(&mut saida);
                }
                if !status.success() {
                    return None;
                }
                return Some(saida);
            }
            Ok(None) => {
                if inicio.elapsed() > Duration::from_secs(10) {
                    let _ = filho.kill();
                    let _ = filho.wait();
                    log(&format!("um_longo: {prog} engasgado — morto pelo teto de 10s (a UI conserva o estado anterior)"));
                    return None;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => return None,
        }
    }
}

/// A FOTO COMPLETA do áudio (E147): o `wpctl status` alimenta as
/// LISTAS e o `wpctl get-volume` dá A VERDADE do mudo/volume dos dois
/// padrões (o status pode não marcar o MUTED — a porta que sempre
/// falou verdade vence). None no todo = wpctl ausente/engasgado (a UI
/// CONSERVA o estado anterior).
fn foto_audio() -> Option<AudioDetalhe> {
    let saida = um_longo("wpctl", &["status"])?;
    let (mut sinks, mut fontes) = parse_wpctl_status(&saida);
    if let Some((v, m)) = um_longo("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .and_then(|t| parse_volume_wpctl(&t))
    {
        if let Some(d) = sinks.iter_mut().find(|d| d.padrao) {
            d.vol = v;
            d.mudo = m;
        }
    }
    if let Some((v, m)) = um_longo("wpctl", &["get-volume", "@DEFAULT_AUDIO_SOURCE@"])
        .and_then(|t| parse_volume_wpctl(&t))
    {
        if let Some(d) = fontes.iter_mut().find(|d| d.padrao) {
            d.vol = v;
            d.mudo = m;
        }
    }
    let sink = sinks.iter().find(|d| d.padrao).cloned();
    let fonte = fontes.iter().find(|d| d.padrao).cloned();
    Some(AudioDetalhe { sink, fonte })
}

/// A UI pede a FOTO do áudio NA HORA (o gesto do mute não espera o
/// push do daemon — a resposta é o gesto; o fio veste logo depois e
/// é idempotente no ícone).
fn pede_audio_detalhe() {
    std::thread::spawn(move || {
        entrega(Msg::AudioDet(foto_audio()));
    });
}

/// v156 (Commit 5) — O OSD DO VOLUME NO GESTO (a diretriz: ao alterar o
/// volume — o scroll na barra ou a tecla no teclado — o dono VÊ qual
/// saída está falando: o NOME CURTO da saída ativa junto ao percentual,
/// o `HB200 · 50%` contra o `Starship/Matisse · 45%` — a barra
/// percentual do swayosd não dizia QUAL saída estava falando). A FOTO é
/// a MESMA do pede_audio_detalhe (wpctl status + get-volume em thread
/// curta); o craft-osd é best-effort (sem bin no PATH o ícone da barra
/// segue — o aviso nunca bloqueia o gesto).
fn osd_volume() {
    std::thread::spawn(move || {
        let Some(foto) = foto_audio() else { return };
        let Some(sink) = foto.sink else { return };
        let nome = sink.nome.clone();
        let (texto, icone) = if sink.mudo {
            (format!("{nome} · mudo"), "audio-volume-muted-symbolic")
        } else {
            (
                format!("{nome} · {}%", (sink.vol * 100.0).round() as i32),
                "audio-volume-high-symbolic",
            )
        };
        solta(&["craft-osd", &texto, icone, "--ms", "900"]);
    });
}

/// E195-b T1 → E200 F2 — A PORTA ÚNICA DA REDE (a diretriz: o clique
/// abre o iwgtk VIA `elite-abre-rede` — o bin da casa decide o
/// gerenciador (iwgtk presente abre ELE; a queda honesta veste o
/// iwctl OFICIAL no foot); o clique da barra, a tecla W-n e a
/// gaveta de aplicativos vestem a MESMA porta — um endereço só, zero
/// lógica de ferramenta duplicada na barra).
fn abre_rede() {
    solta(&["elite-abre-rede"]);
}

/// E195-b T1 — O TOAST ÚNICO DA REDE (o `-r 9102` da diretriz: o
/// notify-send com id fixo SUBSTITUI a notificação anterior — cliques
/// repetidos não empilham cartões no swaync).
fn toast_rede(msg: &str) {
    solta(&[
        "notify-send",
        "-a",
        "Elite · Rede",
        "-r",
        "9102",
        "-t",
        "4000",
        "Rede",
        msg,
    ]);
}

/// F29 T6 — O TOAST DO PLAY MULTI (o mesmo molde do toast_rede: o
/// `-r` fixo SUBSTITUI o cartão anterior — o clique repetido nunca
/// empilha; o app da casa agrupa sob o nome certo no swaync).
fn toast_audio(msg: &str) {
    solta(&[
        "notify-send",
        "-a",
        "Elite · Áudio",
        "-r",
        "9103",
        "-t",
        "4000",
        "Áudio",
        msg,
    ]);
}

/// E195-b T1 — A PERSISTÊNCIA DO MEIO (a escrita atômica da fundação
/// veste o `~/.config/elite/net-mode`: a escolha do dono sobrevive ao
/// boot; roda em thread própria — nenhum fsync no fio da UI).
fn persiste_net_mode(modo: NetMode) {
    let path = elite_core::persist::elite_config_dir().join("net-mode");
    // F12 (1.0-131) — A QUEBRA DE LINHA NO FIM (o arquivo de era nascia
    // `ethernet` sem o \n — o `cat` do dono colava o prompt na palavra e
    // qualquer `wc -l` mentia zero; o parse_net_mode já tolerava o trim)
    let _ = elite_core::persist::write_atomic(&path, format!("{}\n", net_mode_texto(modo)).as_bytes());
}


/// E200 F2 — O SCROLL ALTERNA A PREFERÊNCIA ethernet ↔ wifi (a
/// diretriz completa da dose): o gesto troca o MEIO SELECIONADO,
/// persiste no `~/.config/elite/net-mode` (a escolha do dono sobrevive
/// ao boot — a escrita atômica da fundação veste o arquivo), veste o
/// ícone NA HORA (Msg::NetModo — o glifo do meio novo acende opaco até
/// o fio do daemon confirmar a conexão viva) e conversa no toast único
/// `-r 9102` (curto — a troca de preferência é um aviso, não um
/// relatório). A REDE em si NÃO é tocada pelo gesto: quem veste o link
/// é o desenho nativo (o networkd prefere o cabo pelo .network da
/// casa — duas rotas default cabem no mesmo boot; o RÁDIO manual é o
/// clique DIREITO (F24: Powered do iwd pelo verbo do bus — o LED da
/// placa), o gestor completo é o iwgtk do clique ESQUERDO — cada
/// gesto UMA porta, a gramática de 3 gestos da casa).
fn troca_rede(atual: NetMode) {
    let outra = if atual == NetMode::Cabo {
        NetMode::Wifi
    } else {
        NetMode::Cabo
    };
    // 1. O MODO E O ÍCONE NA HORA (a diretriz: atualiza o net-mode e o
    // ícone da barra imediatamente — o glifo do meio novo acende opaco
    // até o fio do daemon confirmar a conexão viva)
    entrega(Msg::NetModo(outra));
    persiste_net_mode(outra);
    // 2. O TOAST CURTO (o swaync fala a troca — o cartão substitui o
    // anterior, nunca empilha)
    toast_rede(if outra == NetMode::Cabo {
        "Rede: Wi-Fi → Cabo"
    } else {
        "Rede: Cabo → Wi-Fi"
    });
}

/// E195-b T2 — O DIREITO DO RELÓGIO COPIA DATA/HORA (a diretriz: o
/// texto vivo do relógio veste o wl-copy — o clipboard da casa sempre
/// tem a hora na mão; o toast discreto confirma o gesto).
/// v177 → v178 — A LUA DO DND (a integração do swaync): lê o
/// `swaync-client -D` (o GET de verdade — true/false na stdout, o ping
/// barato de milissegundos) e veste a lua discreta ao lado do relógio
/// quando o Não Perturbe está ativo. Sem swaync-client no chão: a lua
/// desce em silêncio (a barra segue viva).
/// v178 → v186 (P1.5) — A CURA DA LOTERIA (a perícia do
/// pacote-auditoria-178 P3: o chamador de v177 usava o `-d` — que no
/// swaync 0.12.7 é o --TOGGLE-dnd («Toggle and print the current dnd
/// state» do --help do rig): a lua re-vestia o estado DEPOIS de VIRÁ-LO
/// — a barra alternava o Não Perturbe do dono sozinha. O `-D` é o
/// leitor puro; o poll de 30s morreu de vez no v186 — o refresh é por
/// evento (`swaync-client -s`) e pelo gesto do painel.)
/// Lê o DND (`swaync-client -D`) fora da thread GTK, com teto de 2s:
/// true/false = resposta do swaync; None = falhou ou engasgou (o filho
/// leva kill + wait e a lua conserva o estado anterior).
fn le_dnd() -> Option<bool> {
    let mut filho = Command::new("swaync-client")
        .arg("-D")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let inicio = std::time::Instant::now();
    loop {
        match filho.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                use std::io::Read;
                let mut saida = String::new();
                if let Some(mut so) = filho.stdout.take() {
                    let _ = so.read_to_string(&mut saida);
                }
                return Some(saida.trim() == "true");
            }
            Ok(None) => {
                if inicio.elapsed() >= Duration::from_secs(2) {
                    let _ = filho.kill();
                    let _ = filho.wait();
                    log("relógio: swaync-client -D engasgado — morto pelo teto de 2s (a lua conserva o estado anterior)");
                    return None;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => {
                let _ = filho.kill();
                let _ = filho.wait();
                return None;
            }
        }
    }
}

/// v177→v178+ — a lua do DND nunca mais bloqueia a thread GTK: o leitor
/// roda numa thread curta, deduplicado por DND_REFRESCO (um por vez),
/// com teto de 2s e resultado entregue pelo idle (Msg::Dnd).
fn refresca_dnd(_st: &Rc<RefCell<State>>) {
    if DND_REFRESCO
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    struct SoltaDnd;
    impl Drop for SoltaDnd {
        fn drop(&mut self) {
            DND_REFRESCO.store(false, Ordering::Release);
        }
    }
    let nasceu = std::thread::Builder::new()
        .name("bar-dnd".into())
        .spawn(|| {
            let _guarda = SoltaDnd;
            entrega(Msg::Dnd(le_dnd()));
        });
    if let Err(e) = nasceu {
        log(&format!("relógio: a thread do DND não nasceu ({e}) — a lua conserva o estado"));
        DND_REFRESCO.store(false, Ordering::Release);
    }
}

/// v178 → v186 (P1.5) — A ASSINATURA DO SWAYNC (a régua da lua em DUAS
/// camadas — ver o comentário do arranque —, zero poll): uma thread de
/// fundo mantém o `swaync-client
/// -s` VIVO lendo o fio de eventos de notificação (add/close — o que o
/// 0.12.7 documenta no --help do rig; o SEM -sw é de propósito: sem o
/// swaync no ar o cliente ESPERA em vez de morrer, e a thread acorda
/// SOZINHA quando o supervisor ergue o residente de novo). Cada linha é
/// UM evento: a lua re-veste pelo fio (o DND não muda, mas o estado é
/// barato de reler — e se um evento futuro do upstream falar do DND, a
/// lua veste NO MESMO instante sem linha nova aqui). O fio morto
/// (swaync caiu) renasce em 2s: a assinatura é para sempre, o custo é
/// um processo calado dormindo no read(2).
fn ouve_swaync_subscribe() {
    use std::io::BufRead;
    loop {
        let mut crianca = match Command::new("swaync-client")
            .arg("-s")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => {
                std::thread::sleep(Duration::from_millis(2000));
                continue;
            }
        };
        if let Some(out) = crianca.stdout.take() {
            let leitor = std::io::BufReader::new(out);
            // cada linha é um evento JSON: a lua re-veste pelo fio —
            // o throttling é da PRÓPRIA natureza (um evento por
            // notificação, rajadas raras de toast)
            for linha in leitor.lines() {
                if linha.is_ok() {
                    entrega(Msg::DndCheca);
                }
            }
        }
        // a COVEIRA da casa: o cliente morto é colhido (zero <defunct>
        // pendurado na barra — a lição do craft-display de era)
        let _ = crianca.wait();
        // o fio caiu (swaync desligou): um respiro e a assinatura renasce
        std::thread::sleep(Duration::from_millis(2000));
    }
}

/// v177 — O CHOOSER VIVO? (a varredura do /proc pelo comm prefixado —
/// o comm trunca em 15 chars: "craft-portal-chooser" nasce
/// "craft-portal-ch"; o prefixo casa sem chute). Zero fork: a leitura
/// do /proc é barata e só corre ENQUANTO um pop-up vive.
fn chooser_vivo() -> bool {
    let Ok(rd) = std::fs::read_dir("/proc") else {
        return false;
    };
    for entry in rd.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if let Ok(comm) = std::fs::read_to_string(format!("/proc/{pid}/comm")) {
            if comm.trim().starts_with("craft-portal") {
                return true;
            }
        }
    }
    false
}

/// v177 — O ASSENTO DO POP-UP ABERTO (a diretriz do fechamento-176:
/// destacar na barra o ícone do módulo cujo pop-up está na tela —
/// Projeção/Energia). O pop-up é o craft-portal-chooser EXTERNO (a
/// card âncora da top bar): o assento acende no clique e a vigia de
/// 600ms lê o /proc até o último chooser morrer — a classe desce no
/// MESMO instante (um assento por vez: a hierarquia F20 fecha os
/// irmãos, o assento segue a mesma lei).
fn acende_assento_popover(st: &Rc<RefCell<State>>, btn: gtk::Button) {
    if let Some(velho) = st.borrow_mut().assento_popover.replace(btn.clone()) {
        velho.remove_css_class("on");
    }
    btn.add_css_class("on");
    let st_vigia = st.clone();
    let btn_vigia = btn.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(600), move || {
        // o assento trocou de dono (outro módulo abriu): a vigia velha
        // se retira em silêncio
        let atual = st_vigia.borrow().assento_popover.clone();
        if atual.as_ref() != Some(&btn_vigia) {
            return glib::ControlFlow::Break;
        }
        if !chooser_vivo() {
            btn_vigia.remove_css_class("on");
            st_vigia.borrow_mut().assento_popover = None;
            log("assento do pop-up desceu (o chooser da folha encerrou)");
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });
}

/// v178 — O VIGIA DO PIDFILE DOS POPOVERS (a garantia da auditoria-178
/// P4.2: o assento `.on` acende para a porta que abriu o card — o CLIQUE
/// na barra acende na hora (acende_assento_popover), mas o W-p do
/// teclado e o menu.xml abrem a MESMA folha SEM clique: ninguém acendia
/// nada. O craft-portal-chooser escreve o pidfile `elite/craft-popover.pid`
/// com o TÍTULO do card no nascimento ("Projeção — DP-2…" · "Energia —…")
/// — o gio::FileMonitor do DIRETÓRIO (a MESMA gramática inotify do vigia
/// dos pins da dock, zero polling) vê a escrita, lê a CABEÇA do título
/// e acende o assento do botão DONO; a vigia de 600ms do
/// acende_assento_popover desce o assento quando o processo morre. O
/// clique e o pidfile podem acordar JUNTOS: a função é idempotente por
/// construção (o mesmo botão re-acende, o vigia segue ÚNICO por assento).
fn arma_vigia_popovers(st: &Rc<RefCell<State>>) {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(format!("/run/user/{}", current_uid())));
    let pasta = runtime.join("elite");
    let Some(monitor) = gtk4::gio::File::for_path(&pasta)
        .monitor_directory(gtk4::gio::FileMonitorFlags::NONE, gtk4::gio::Cancellable::NONE)
        .ok()
    else {
        log("assento: o vigia do pidfile dos popovers não nasceu (o .on segue só do clique — honesto)");
        return;
    };
    // o monitor VIVE no Estado (o Drop do FileMonitor desce o vigia — a
    // lição do pins_watch da dock)
    st.borrow_mut().popover_watch = Some(monitor.clone());
    let st_cb = st.clone();
    // a geração trailing de 150ms (a rajada de create+write vira UM julgamento)
    let geracao = Rc::new(std::cell::Cell::new(0u64));
    let geracao_cb = geracao.clone();
    monitor.connect_changed(move |_m, arquivo, _outro, evento| {
        // v178-correção: o closure do connect_changed entrega &File (nunca
        // Option — o and_then do rascunho não compilava; o idioma é o do
        // pins_watch da dock, o único que o Canal já provou verde).
        let nome = arquivo
            .basename()
            .map(|b| b.to_string_lossy().into_owned())
            .unwrap_or_default();
        if nome != "craft-popover.pid" {
            return; // o outro papel da casa não é daqui
        }
        if !matches!(
            evento,
            gtk4::gio::FileMonitorEvent::Created
                | gtk4::gio::FileMonitorEvent::ChangesDoneHint
                | gtk4::gio::FileMonitorEvent::Changed
        ) {
            return; // a morte do papel é da vigia do assento (o /proc decide)
        }
        let minha = geracao_cb.get() + 1;
        geracao_cb.set(minha);
        // o caminho nasce FORA do timeout (o closure aninhado move o
        // LOCAL de cada evento — o runtime do closure externo segue
        // emprestado a cada giro)
        let pid_caminho = runtime.join("elite/craft-popover.pid");
        let st = st_cb.clone();
        let geracao = geracao_cb.clone();
        glib::timeout_add_local_once(Duration::from_millis(150), move || {
            if geracao.get() != minha {
                return; // a janela velha: o último evento veste
            }
            // a CABEÇA do título nomeia o dono do assento (a identidade
            // v174: o título dinâmico muda a cada gesto — só o TIPO vale)
            let titulo = std::fs::read_to_string(&pid_caminho).unwrap_or_default();
            let cabeca = titulo.split(" — ").next().unwrap_or("").trim();
            let alvo = match cabeca {
                "Projeção" => Some(st.borrow().btn_proje.clone()),
                "Energia" => Some(st.borrow().btn_power.clone()),
                _ => None,
            };
            if let Some(btn) = alvo {
                acende_assento_popover(&st, btn);
                log(&format!(
                    "assento: o card de {cabeca} nasceu por outra porta (W-p/menu) — o assento acendeu pelo vigia do pidfile"
                ));
            }
        });
    });
}

fn copia_relogio(texto: &str) {
    if texto.trim().is_empty() {
        return; // o relógio nunca é vazio, mas a casa não copia silêncio
    }
    solta(&["wl-copy", texto]);
    solta(&[
        "notify-send",
        "-a",
        "Elite · Relógio",
        "-r",
        "9103",
        "-t",
        "2500",
        "Relógio",
        &format!("Copiado: {texto}"),
    ]);
}

/// F5 (1.0-124) — O PEDIDO DE PERFIL PELO FIO (a reescrita do modo de
/// jogo): o scroll do #gamebtn manda `BusReq::Profile` ao daemon — o
/// governor de CPU e o DPM da GPU vestem no sysfs pelo ajudante raiz,
/// o estado NOVO volta pelo GameMode no MESMO gesto (o tooltip veste o
/// perfil na hora). Sem fio (barra órfã de daemon) o toast discreto
/// avisa — a barra JAMAIS escreve no sysfs por conta própria.
fn pede_perfil_energia(
    bus: Option<&std::sync::Arc<elite_core::bus::BusClient>>,
    alvo: elite_core::PowerProfile,
) {
    let ok = bus.map(|cli| cli.send_req(elite_core::BusReq::Profile { to: alvo }).is_some())
        .unwrap_or(false);
    if !ok {
        solta(&[
            "notify-send",
            "-a",
            "Elite · Jogo",
            "-r",
            "9105",
            "-t",
            "2500",
            "Perfil de energia",
            "o daemon da sessão está fora — o perfil segue o de agora",
        ]);
        return;
    }
    // o toast discreto de sempre (o estado oficial veste pelo fio)
    let rotulo = match alvo {
        elite_core::PowerProfile::Performance => "Performance",
        elite_core::PowerProfile::Balanced => "Balanceado",
        elite_core::PowerProfile::Economy => "Economia",
    };
    solta(&[
        "notify-send",
        "-a",
        "Elite · Jogo",
        "-r",
        "9105",
        "-t",
        "2500",
        "Perfil de energia",
        &format!("Perfil: {rotulo}"),
    ]);
}

/// E195-b T2 — O SCROLL DO BLUETOOTH CONECTA/DESCONECTA O ÚLTIMO
/// PAREADO (a diretriz: o device CONECTADO solta, o ÚLTIMO PAREADO
/// veste — a lista do bluetoothctl nasce do mais recente; sem device
/// o toast discreto avisa e nada quebra; o toast único `-r 9104` fala
/// o nome).
fn troca_device_bluetooth() {
    // o conectado primeiro (o gesto DESCONECTA quem está na linha)
    if let Some(conectados) = um_longo("bluetoothctl", &["devices", "Connected"]) {
        if let Some((mac, nome)) = primeiro_device(&conectados) {
            solta(&["bluetoothctl", "disconnect", mac]);
            solta(&[
                "notify-send",
                "-a",
                "Elite · Bluetooth",
                "-r",
                "9104",
                "-t",
                "3000",
                "Bluetooth",
                &format!("Desconectado: {nome}"),
            ]);
            return;
        }
    }
    // ninguém na linha: o ÚLTIMO PAREADO veste
    if let Some(pareados) = um_longo("bluetoothctl", &["devices", "Paired"]) {
        if let Some((mac, nome)) = primeiro_device(&pareados) {
            solta(&["bluetoothctl", "connect", mac]);
            solta(&[
                "notify-send",
                "-a",
                "Elite · Bluetooth",
                "-r",
                "9104",
                "-t",
                "3000",
                "Bluetooth",
                &format!("Conectando: {nome}"),
            ]);
            return;
        }
    }
    solta(&[
        "notify-send",
        "-a",
        "Elite · Bluetooth",
        "-r",
        "9104",
        "-t",
        "2500",
        "Bluetooth",
        "Nenhum dispositivo pareado",
    ]);
}


/// O CALENDÁRIO do relógio: o card que já existia no clique do meio
/// PROMOVIDO ao clique esquerdo (1.0-106 — o relógio é HORA/CALENDÁRIO,
/// nenhum notificador no caminho: o clique é TODO do GTK, zero D-Bus,
/// zero timeout — o card abre/fecha no MESMO instante do gesto).
/// 1.0-109 §2.1 — O CARD VESTE A CAMADA (a diretriz: a janela Overlay
/// nasce SEMPRE acima da gaveta top do craft-apps; o popover de era era
/// FILHO da superfície top da barra e a gaveta o cobria inteiro): o
/// clique é o TOGGLE de sempre — aberto FECHA, fechado ABRE ABAIXO do
/// relógio.
fn abre_calendario(st: &Rc<RefCell<State>>, btn: &gtk::Button) {
    // F20 — A ABERTURA EXCLUSIVA: a agenda fecha a gaveta e os overlays
    // das outras superfícies pelo fio
    abre_exclusivo(st, "cal");
    st.borrow().menu_cal.alterna(btn, false); // a mãe mora no TOPO: o card desce
}

// ── a APLICAÇÃO (a PONTE chama na main thread: uma mensagem vira widget) ──

/// 1.0-110 T1 — O SINAL PELO CANO (a leitora dedicada dorme no read(2)
/// do pipe; cada byte acordou = UM sinal da casa): SIGRTMIN+8 (a
/// transição do modo de jogo — a thread curta pergunta o pill),
/// SIGUSR2 (a pele relê). Os demais RT são ruído inofensivo (a arma_rt
/// já impediu a morte pela disposição padrão).
fn arma_cano_sinais() {
    // o pipe(2) de sempre (O_CLOEXEC: o cano não vaza para os filhos)
    let mut fds = [0i32; 2];
    if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
        log("sinais: o cano não abriu — os sinais ficam no atomic (honesto)");
        return;
    }
    CANO_W.store(fds[1], Ordering::SeqCst);
    std::thread::Builder::new()
        .name("elite-cano-sinais".into())
        .spawn(move || {
            let leitura = fds[0];
            let mut byte = [0u8; 1];
            loop {
                let n = unsafe { libc::read(leitura, byte.as_mut_ptr().cast(), 1) };
                if n <= 0 {
                    return; // o cano fechou: a thread vai junto (honesto)
                }
                let sig = SIG.swap(0, Ordering::SeqCst);
                if sig == 0 {
                    continue; // o byte era eco de um sinal já colhido
                }
                // E198 T3 — O SIGRTMIN+8 MORREU (o pill waybar de era:
                // NADA na casa manda o sinal — o estado do jogo é o FIO
                // GameMode do bus, o game-notify do craft-game; o eco
                // deste caminho era a METADE do glifo duplo da bancada).
                // O sinal segue ARMADO na disposição de sempre (a barra
                // nunca morre por sinal de ninguém): o byte de qualquer
                // fóssil é COLHIDO e ignorado
                if sig == libc::SIGUSR2 {
                    // a pele relê NA MAIN THREAD (o idle da ponte veste)
                    entrega(Msg::Sinal(libc::SIGUSR2));
                }
            }
        })
        .ok();
    // o handler de sempre agora ACORDA o cano (write é async-signal-safe)
    // — o atomic segue como veredito da leitora
}

/// o CANO DE ESCRITA dos sinais (o handler escreve 1 byte por sinal —
/// acordar a leitora dedicada; o valor mora no SIG de sempre).
static CANO_W: AtomicI32 = AtomicI32::new(-1);

/// Uma mensagem vira widget (emprestimos CURTOS — o gesto mora no
/// clone, nunca no borrow aninhado; a lição da dock E-auditoria).
fn aplica(st: &Rc<RefCell<State>>, msg: Msg) {
    match msg {
        Msg::AudioDet(detalhe) => {
            let Some(d) = detalhe else {
                return; // wpctl engasgou — o estado anterior CONSERVADO
            };
            let s = st.borrow_mut();
            // E151 — OS DOIS ASSENTOS VESTEM JUNTOS: a SAÍDA (ícone de
            // volume + classe .muted própria) e a ENTRADA (ícone de mic
            // + classe própria) — um lado mudo NUNCA mais pinta o
            // botão do outro.
            if let Some(sink) = d.sink.as_ref() {
                s.audio_img.set_icon_name(Some(icone_volume(sink.vol, sink.mudo)));
                if sink.mudo {
                    s.btn_audio.add_css_class("muted");
                } else {
                    s.btn_audio.remove_css_class("muted");
                }
                veste_tooltip(
                    &s.btn_audio,
                    &format!(
                        "Áudio · {} · {}%{} — clique: pwvucontrol · scroll: volume · direito: mudo",
                        sink.nome,
                        (sink.vol * 100.0).round() as i64,
                        if sink.mudo { " · MUDO" } else { "" },
                    ),
                );
            }
            if let Some(fonte) = d.fonte.as_ref() {
                s.mic_img.set_icon_name(Some(crate::state::icone_mic(fonte.mudo)));
                if fonte.mudo {
                    s.btn_mic.add_css_class("muted");
                } else {
                    s.btn_mic.remove_css_class("muted");
                }
                veste_tooltip(
                    &s.btn_mic,
                    &format!(
                        "Microfone · {} · {}%{} — clique: pwvucontrol · scroll: ganho · direito: mudo",
                        fonte.nome,
                        (fonte.vol * 100.0).round() as i64,
                        if fonte.mudo { " · MUDO" } else { "" },
                    ),
                );
            }
        }
        Msg::AudioBus(a) => {
            // 1.0-110 T1 — o PUSH do fio veste o ÍCONE e o percentual
            // (o AudioState do daemon: a foto do gesto é o mesmo juízo
            // do AudioDet acima — a idempotência do fio é de sempre)
            let mut s = st.borrow_mut();
            // F29 T6 — O PLAY MULTI VESTE o estado e o glifo (o MEIO do
            // botão lê o eco AQUI: ligado desliga, calado liga — o
            // mesmo juízo alvo_radio de sempre)
            s.play_multi = a.play_multi;
            if a.play_multi {
                s.btn_audio.add_css_class("playmulti");
            } else {
                s.btn_audio.remove_css_class("playmulti");
            }
            s.audio_img.set_icon_name(Some(icone_volume(
                f64::from(a.sink_volume) / 100.0,
                a.sink_muted,
            )));
            if a.sink_muted {
                s.btn_audio.add_css_class("muted");
            } else {
                s.btn_audio.remove_css_class("muted");
            }
            // E195 T5 — OS RÓTULOS REAIS (a diretriz: '<Saída> · <XX>%' e
            // '<Microfone> · <XX>%' desde o boot — o 255 de era morre no
            // daemon, a barra mostra o nome do sink E o percentual do mic
            // lidos no wpctl de verdade)
            let saida = a
                .sink_name
                .as_deref()
                .filter(|n| !n.is_empty())
                .unwrap_or("Saída padrão");
            veste_tooltip(
                &s.btn_audio,
                &format!(
                    "Áudio · {saida} · {}%{}{} — clique: pwvucontrol · scroll: volume · direito: mudo · meio: Play Multi",
                    a.sink_volume,
                    if a.sink_muted { " · MUDO" } else { "" },
                    if a.play_multi { " · PLAY MULTI" } else { "" },
                ),
            );
            s.mic_img.set_icon_name(Some(crate::state::icone_mic(a.source_muted)));
            if a.source_muted {
                s.btn_mic.add_css_class("muted");
            } else {
                s.btn_mic.remove_css_class("muted");
            }
            veste_tooltip(
                &s.btn_mic,
                &format!(
                    "Microfone · {}%{} — clique: pwvucontrol · scroll: ganho · direito: mudo",
                    a.source_volume,
                    if a.source_muted { " · MUDO" } else { "" },
                ),
            );
        }
        Msg::Rede(estado, essid, wifi, iface, ip) => {
            let mut s = st.borrow_mut();
            let antes = s.rede;
            s.rede = estado;
            s.essid = essid.clone();
            s.wifi = wifi.clone();
            s.rede_iface = iface.clone();
            s.rede_ip = ip.clone();
            // E195-b T1 — A PRIORIDADE AO CABO NA CHEGADA DO FIO (a
            // diretriz: no boot ou ao CONECTAR o cabo, o meio
            // selecionado vira Cabo por estabilidade — a TRANSIÇÃO
            // conta, nunca o fio que JÁ estava: a escolha explícita do
            // dono (scroll para o Wi-Fi com cabo na mesa) NÃO é
            // roubada de volta pelo chatty do iwd/networkd)
            if estado == EstadoRede::Cabo && antes != EstadoRede::Cabo && s.net_mode == NetMode::Wifi {
                s.net_mode = NetMode::Cabo;
                let modo = s.net_mode;
                std::thread::spawn(move || persiste_net_mode(modo));
                s.net_mode_arquivo = true;
            }
            // E195-b T1 — SEM ARQUIVO na casa: o primeiro fio decide o
            // meio de quem acordou (cabo presente vence, sem cabo o sem
            // fio veste) e a escolha NASCE persistida — o próximo boot
            // acorda com o meio deste
            if !s.net_mode_arquivo {
                s.net_mode = modo_preferido(estado);
                s.net_mode_arquivo = true;
                let modo = s.net_mode;
                std::thread::spawn(move || persiste_net_mode(modo));
            }
            // E195-b T1 — O ÍCONE É DO MEIO SELECIONADO (aceso em
            // branco quando o meio está conectado/online, opaco quando
            // desconectado ou desligado — a classe CSS decide a luz,
            // a gramática R6 da casa: nunca cor inline no Rust).
            // F24 — o meio Wi-Fi lê a FOTO DO RÁDIO (a conexão de
            // verdade, nunca o vencedor do assento do juízo)
            let modo = s.net_mode;
            veste_icone_rede(&s.rede_img, modo, estado, s.wifi.as_ref());
            if modo_vivo(modo, estado, s.wifi.as_ref()) {
                s.btn_rede.remove_css_class("apagado");
                s.btn_rede.add_css_class("vivo");
            } else {
                s.btn_rede.add_css_class("apagado");
                s.btn_rede.remove_css_class("vivo");
            }
            veste_tooltip(
                &s.btn_rede,
                &tooltip_rede_sinal(
                    estado,
                    essid.as_deref(),
                    wifi.as_ref().map(|w| w.powered),
                    iface.as_deref(),
                    ip.as_deref(),
                    wifi.as_ref().and_then(|w| w.sinal),
                ),
            );
        }
        Msg::NetModo(modo) => {
            // E195-b T1 — O SCROLL TROCOU O MEIO (a diretriz: o ícone e
            // o net-mode vestem IMEDIATAMENTE — o glifo do meio novo
            // acende opaco até o fio do daemon confirmar a conexão; a
            // persistência viaja na mesma mensagem)
            let mut s = st.borrow_mut();
            s.net_mode = modo;
            s.net_mode_arquivo = true;
            let estado = s.rede;
            veste_icone_rede(&s.rede_img, modo, estado, s.wifi.as_ref());
            if modo_vivo(modo, estado, s.wifi.as_ref()) {
                s.btn_rede.remove_css_class("apagado");
                s.btn_rede.add_css_class("vivo");
            } else {
                s.btn_rede.add_css_class("apagado");
                s.btn_rede.remove_css_class("vivo");
            }
            veste_tooltip(
                &s.btn_rede,
                &tooltip_rede_sinal(
                    estado,
                    s.essid.as_deref(),
                    s.wifi.as_ref().map(|w| w.powered),
                    s.rede_iface.as_deref(),
                    s.rede_ip.as_deref(),
                    s.wifi.as_ref().and_then(|w| w.sinal),
                ),
            );
            std::thread::spawn(move || persiste_net_mode(modo));
        }
        Msg::Bt(estado, bateria_bt) => {
            let s = st.borrow_mut();
            match estado {
                Some(true) => {
                    s.bt_img.set_icon_name(Some("bluetooth-active-symbolic"));
                    s.btn_bt.remove_css_class("off");
                    // v162 — A BATERIA DO DISPOSITIVO NO TOOLTIP (o
                    // org.bluez.Battery1 do fone/mouse conectado viaja
                    // no contrato do daemon: o dono lê o percentil SEM
                    // abrir nada — a faixa segue limpa de sempre)
                    let texto = match bateria_bt {
                        Some(b) => format!(
                            "Bluetooth ligado · bateria do dispositivo {b}% — clique: gerenciar (blueman) · direito: desligar · scroll: conectar o último pareado"
                        ),
                        None => "Bluetooth ligado — clique: gerenciar dispositivos (blueman) · direito: desligar · scroll: conectar o último pareado".to_string(),
                    };
                    s.btn_bt.set_tooltip_text(Some(&texto));
                }
                Some(false) => {
                    s.bt_img.set_icon_name(Some("bluetooth-disabled-symbolic"));
                    s.btn_bt.add_css_class("off");
                    s.btn_bt.set_tooltip_text(Some(
                        "Bluetooth desligado — clique: gerenciar dispositivos (blueman) · direito: ligar",
                    ));
                }
                None => {
                    s.bt_img.set_icon_name(Some("bluetooth-disabled-symbolic"));
                    s.btn_bt.add_css_class("off");
                    s.btn_bt.set_tooltip_text(Some("Sem adaptador Bluetooth"));
                }
            }
        }
        Msg::Media(m) => {
            // 2.0 — o MPRIS pelo fio: o estado tipado vira a pílula
            // 1.0-101 (ícone de AÇÃO + "Título — Artista" ≤28; sem
            // player no bus o assento SAI — oculto 0px)
            // 1.0-109 §2.2 — O PILL ÚNICO (o ⏭ avulso de era MORREU: o
            // scroll/clique do PRÓPRIO pill veste a faixa inteira — uma
            // pílula só de mídia em cena)
            // 1.0-110 T5 — A MICRO-ANIMAÇÃO DA TROCA (140ms, SÓ opacity:
            // a faixa NOVA acorda o pulso .faixa-nova da folha mestra
            // — a transição suave da pele veste e devolve; o título
            // IGUAL não anima NADA, o play/pause não paga pulso)
            // F25 (1.0-145) — o quadro INTEIRO chega (ativo ou vazio): a
            // pílula nasce do juízo puro do state (None = desce)
            let pill = media_pill(&m);
            let trocou = match (&pill, st.borrow().media_titulo.as_ref()) {
                (Some(novo), Some(velho)) => Some(novo.texto.clone()) != Some(velho.clone()),
                (Some(_), None) => true,
                (None, _) => false,
            };
            let mut s = st.borrow_mut();
            s.media_titulo = pill.as_ref().map(|p| p.texto.clone());
            match pill {
                Some(pill) => {
                    s.player_img.set_icon_name(Some(pill.icone));
                    // F25 — o ESCAPE SEGURO antes do Pango (o markup só
                    // veste texto escapado: o título do dono é DADO,
                    // nunca gramática)
                    s.player_label.set_markup(&glib::markup_escape_text(&pill.texto));
                    // F25 — o PAUSADO veste a meia-luz sutil (.pausado);
                    // o tocando é a pílula cheia
                    if pill.pausado {
                        s.btn_player.add_css_class("pausado");
                    } else {
                        s.btn_player.remove_css_class("pausado");
                    }
                    s.btn_player.set_tooltip_text(Some(&pill.tooltip));
                    s.btn_player.set_visible(true);
                    if trocou {
                        s.btn_player.add_css_class("faixa-nova");
                        let btn = s.btn_player.clone();
                        glib::timeout_add_local_once(Duration::from_millis(140), move || {
                            btn.remove_css_class("faixa-nova");
                        });
                    }
                }
                None => {
                    // F25 — O COLAPSO TOTAL: o contêiner INTEIRO desce
                    // (visible=false, 0px de margem — nenhum espaço vivo
                    // entre #gamebtn e o volume sem mídia) e a meia-luz
                    // sai junto (a próxima pílula nasce limpa)
                    s.btn_player.remove_css_class("pausado");
                    s.btn_player.set_visible(false);
                }
            }
        }
        Msg::BusGame(ativa, perfil) => {
            // E191 T2 — O ESTADO REAL VESTE O ASSENTO (o toggle de 1
            // clique: o botão vive SEMPRE — OFF ícone neutro, ON o .on
            // roxo da folha mestra — e o TOOLTIP carrega a verdade do
            // momento: o dono lê o que o clique vai fazer)
            // F4 (1.0-123) — O FEEDBACK DE LIGADO/DESLIGADO VESTE NA CARA
            // (a perícia do dump-122: o ícone 16px em mauve sobre a
            // obsidiana era quase indistinguível do neutro — a classe
            // `on` agora acende o ASSENTO INTEIRO pela folha mestra
            // #gamebtn.on: fundo/borda mauve #cba6f7 + ícone aceso; o
            // tooltip nasce do NÚCLEO PURO tooltip_jogo — UM juízo, a
            // UI veste — 'Modo de jogo: ATIVO' vs 'Modo de jogo:
            // inativo', lê-se de longe)
            let mut s = st.borrow_mut();
            // F5 — o perfil VIVO guarda no estado (o próximo scroll
            // caminha no anel A PARTIR daqui) e o tooltip veste os dois
            s.perfil_energia = perfil;
            s.btn_game.set_visible(true);
            if ativa {
                s.btn_game.add_css_class("on");
            } else {
                s.btn_game.remove_css_class("on");
            }
            veste_tooltip(&s.btn_game, &tooltip_jogo(ativa, perfil));
        }
        Msg::Bus(cli) => {
            // o fio (re)nasceu: o handle fica com a UI para os pedidos
            *st.borrow_mut().bus_cli.borrow_mut() = Some(cli);
        }
        Msg::Sinal(sig) => {
            if sig == libc::SIGUSR2 {
                load_css();
                log("bar.css relido (SIGUSR2 — a pele da casa sem renascer)");
            }
        }
        // F20 — O FECHO CRUZADO DO BUS: outra superfície abriu overlay
        // prioritário (sessão/agenda/popover/menu de contexto) ou lançou
        // janela externa — os menus da barra descem NO MESMO idle (a
        // hierarquia é rígida: quem nasce em cima manda no degrau de baixo)
        Msg::FechaOverlays => {
            let algum = {
                let s = st.borrow();
                let a = s.menu_cal.aberto();
                if a {
                    s.menu_cal.fecha();
                }
                a
            };
            if algum {
                log("menus da barra desceram pelo fecho cruzado do bus (F20 — outra superfície assumiu o palco)");
            }
            // v186 (P1.5) — o painel do swaync desceu com o palco; se o
            // DND foi virado dentro dele, a lua re-veste no mesmo idle
            // (sem poll de 30s — a leitura é por evento/gesto)
            refresca_dnd(st);
        }
        // v170.6 — O CENSO DAS SAÍDAS VESTE A VISIBILIDADE (2+ saídas no
        // ar = o botão de Projeção vive; UM monitor = escondido — a
        // diretriz do dono, o fio é por EVENTO e o mesmo quadro repete
        // o estado idempotente de sempre)
        Msg::Outputs(vivos) => {
            let s = st.borrow();
            s.btn_proje.set_visible(vivos >= 2);
        }
        // v178 — O EVENTO DO SUBSCRIBE DO SWAYNC (a assinatura de
        // add/close falou): a lua re-veste na hora — o leitor é o -D
        // puro, o custo é um ping de milissegundos por evento
        Msg::DndCheca => {
            refresca_dnd(st);
        }
        Msg::Dnd(Some(dnd)) => {
            let lua = st.borrow().clock_dnd.clone();
            if lua.is_visible() != dnd {
                lua.set_visible(dnd);
                log(if dnd {
                    "relógio: a lua do DND acendeu (o Não Perturbe veste — a central segue no clique direito)"
                } else {
                    "relógio: a lua do DND desceu (as notificações voltaram a falar)"
                });
            }
        }
        Msg::Dnd(None) => {}
    }
}

/// v186 (P1.3/P1.4) — A PORTA ÚNICA DO FECHO DA BARRA: o pedido viaja
/// pelo fio persistente ao daemon, que desce a gaveta, os cards do
/// chooser (quando `cards`), o painel do swaync e transmite o
/// `BusMsg::FechaOverlays` aos menus de camada. Nenhum `pkill` nem
/// `publish` avulso no cliente: o `who` livra o autor do eco.
fn pede_fecho_universal(st: &Rc<RefCell<State>>, cards: bool, painel: bool) {
    let cli = {
        let s = st.borrow();
        let bus = s.bus_cli.clone();
        let cli = bus.borrow().clone();
        cli
    };
    if let Some(cli) = cli {
        let _ = cli.send_req(elite_core::BusReq::FechaOverlays {
            who: "craft-bar-rs".into(),
            exceto_pid: None,
            cards,
            painel,
        });
    }
    // o painel pode ter descido junto com o palco (`painel=true`): se o
    // DND foi virado dentro dele, a lua re-veste agora (sem poll — P1.5)
    if painel {
        refresca_dnd(st);
    }
}

/// F20 — O GERENCIADOR CENTRAL DE OVERLAYS DA BARRA (a hierarquia rígida
///      da casa: 1) Agenda/Calendário; 2) os
///      popovers da top bar e o menu de contexto da dock; 3) a gaveta de
///      aplicativos; 4) as janelas normais da sessão — quem nasce em um
///      degrau FECHA TUDO abaixo e AO LADO no mesmo gesto). ABRIR é
///      exclusivo: a agenda fecha seus overlays irmãos e o daemon desce
///      a gaveta, os cards e o painel do swaync pelo verbo ÚNICO do fio
///      (`BusReq::FechaOverlays`, v186 P1.3/P1.4).
///      O `exceto` é o menu que está ABRINDO (o alterna dele consulta o
///      carimbo de 200ms do fecho — fechá-lo aqui seria engolir o próprio
///      clique de abertura, o réu do cross-dismiss de era).
fn abre_exclusivo(
    st: &Rc<RefCell<State>>,
    exceto: &str,
) {
    {
        let s = st.borrow();
        if exceto != "cal" {
            s.menu_cal.fecha();
        }
    }
    pede_fecho_universal(st, true, true);
}

/// v186 (P1.3/P1.4) — o direito do relógio abre/fecha a central do
/// swaync: os irmãos da barra descem pelo verbo único SEM o `-cp` do
/// painel (`painel=false` — o relógio é o dono do toggle).
fn fecha_overlays_para_central(st: &Rc<RefCell<State>>) {
    {
        let s = st.borrow();
        s.menu_cal.fecha();
    }
    pede_fecho_universal(st, true, false);
}

/// F20 — O LANÇAMENTO DE JANELA EXTERNA FECHA TUDO (a diretriz: o clique
///      na barra que dispara pwvucontrol/blueman-manager/elite-abre-rede
///      fecha a gaveta E qualquer popover aberto — a janela nova nasce
///      À VISTA, sem overlay de era na frente dela).
fn fecha_overlays_da_barra(st: &Rc<RefCell<State>>) {
    abre_exclusivo(st, "nenhum");
}

/// v174 → v186 (P1.3/P1.4) — O FECHO DOS IRMÃOS DO ⏻ (o réu do
///      pisca-e-reabre do dump-174: o card de energia aberto morria
///      ANTES do toggle do seletor ler o pidfile). O verbo único do
///      daemon desce a gaveta, o painel do swaync e os menus de camada
///      com `cards = false`: o card do chooser fica VIVO para o alterna
///      decidir (mesmo card = toggle limpo; outro card = substituição).
fn fecha_irmaos_da_barra(st: &Rc<RefCell<State>>) {
    {
        let s = st.borrow();
        s.menu_cal.fecha();
    }
    pede_fecho_universal(st, false, true);
}

/// E147 — O MIXER COMPLETO da central (a diretriz: pwvucontrol é a
/// ferramenta de verdade; pavucontrol é o irmão que o rig pode ter —
/// a barra nunca promete o que o sistema não tem).
fn abre_mixer() {
    if std::path::Path::new("/usr/bin/pwvucontrol").exists() {
        solta(&["pwvucontrol"]);
    } else if std::path::Path::new("/usr/bin/pavucontrol").exists() {
        solta(&["pavucontrol"]);
    } else {
        log("mixer: nem pwvucontrol nem pavucontrol no sistema — nada a abrir (honesto)");
    }
}

/// 1.0-104 — O TOOLTIP SÓ VESTE QUANDO MUDA (a ordem do dono: estável
/// enquanto o ponteiro mora no botão — o texto IGUAL não re-pincha o
/// popover do GTK a cada belt de 2s; o que muda veste, o que é igual
/// fica quieto no hover).
fn veste_tooltip<W: IsA<gtk::Widget>>(w: &W, texto: &str) {
    if w.tooltip_text().as_deref() != Some(texto) {
        w.set_tooltip_text(Some(texto));
    }
}

/// O ícone da bateria pelo nível (os nomes do tema — nunca glifo Nerd).
fn bat_icone(cap: u8) -> &'static str {
    match cap {
        0..=15 => "battery-empty-symbolic",
        16..=35 => "battery-low-symbolic",
        36..=70 => "battery-good-symbolic",
        _ => "battery-full-symbolic",
    }
}

// ── o RELÓGIO (a palavra pt_BR da casa, na virada do minuto) ───────────

/// 1.0-93 — O HORA LOCAL DE VERDADE (a ordem do dono, rig da 1.0-92:
/// o epoch puro vestia UTC — 3 horas erradas no Brasil): o
/// `glib::DateTime::now_local()` veste o FUSO DO SISTEMA e a casa
/// compõe a palavra pt_BR com as TABELAS de sempre ("Seg, 23 Nov ·
/// 19:30"). O label só toca na virada do minuto (nenhum gesto por
/// segundo); o calendário do hover nasce do MESMO relógio.
fn desenha_relogio(st: &Rc<RefCell<State>>) {
    let Ok(agora) = glib::DateTime::now_local() else {
        return; // sem fuso conhecido a barra fica CALADA (nunca mente hora)
    };
    let m = agora.minute() as u32;
    let mut s = st.borrow_mut();
    if s.minuto_desenhado != m {
        s.clock_label.set_text(&relogio_ptbr(
            (agora.day_of_week().rem_euclid(7)) as u32,
            agora.day_of_month() as u32,
            agora.month() as u32,
            agora.hour() as u32,
            m,
        ));
        s.clock_label.set_tooltip_text(Some(&format!(
            "{:02}/{:02}/{} — clique: calendário",
            agora.day_of_month(),
            agora.month(),
            agora.year()
        )));
        s.minuto_desenhado = m;
    }
}

/// 1.0-110 T1 — A AGENDA DA VIRADA (a diretriz: a faixa SEM wakeups
/// periódicos em idle — o timer de 1s de era acordava o relógio 60
/// vezes por minuto para tocar o label UMA vez). A agenda conta os
/// milissegundos até a PRÓXIMA virada do minuto (+50ms de folga do
/// frame) e reagenda a si mesma: um timeout POR MINUTO, a faixa dorme
/// o minuto inteiro.
fn agenda_relogio(st: &Rc<RefCell<State>>) {
    let espera = match glib::DateTime::now_local() {
        Ok(agora) => {
            let uso = (agora.second() * 1_000_000 + agora.microsecond()) as u64;
            // a PRÓXIMA virada do minuto (+50ms de folga do frame)
            Duration::from_micros(60_000_000u64 - uso + 50_000)
        }
        Err(_) => Duration::from_secs(1), // sem fuso: tenta de novo em 1s
    };
    let st = st.clone();
    glib::timeout_add_local_once(espera, move || {
        desenha_relogio(&st);
        agenda_relogio(&st); // a próxima virada (o ciclo da casa)
    });
}

// ── OS WIDGETS da casa ────────────────────────────────────────────────

/// Uma das três zonas (esquerda/centro/direita) com o alinhamento e
/// o hexpand que dá o centrar EXATO do meio (a gramática waybar).
fn caixa_lateral(halign: gtk::Align) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    b.set_hexpand(true);
    b.set_halign(halign);
    b.set_valign(gtk::Align::Center);
    b
}

/// 1.0-109 §2.3 — O DIVISOR SUTIL DOS GRUPOS DA FAIXA (a diretriz: Mídia
/// · Hardware · Sessão lidos DE LONGE como blocos — o separador vertical
/// de 1px na cor da borda da casa com o respiro dos 6px dos lados; o
/// padding dos ícones DENTRO de cada grupo segue uniforme, o divisor é
/// o único que respira — a pele `#barbox separator` da folha mestra).
fn separa_grupo() -> gtk::Separator {
    let sep = gtk::Separator::new(gtk::Orientation::Vertical);
    sep.set_valign(gtk::Align::Center);
    sep
}

/// E151 — A PÁLIDA DO FOCO (zero vazamento de tema GTK4): corre sobre
/// a árvore da barra e DESATIVA o foco persistente em TODO botão —
/// `focus_on_click(false)` (o clique não rouba a Banana do tema) e
/// `can_focus(false)` (o contorno `:focus` do tema externo nunca
/// pinta). O seletor roxo travado do menu de energia de era e o
/// quadrado branco do MenuButton `:checked` morreram aqui E no CSS
/// (1.0-109 §2.1: o ⏻ é BOTÃO PURO — nenhum ToggleButton por dentro,
/// o cardápio é a janela de camada). A barra reage EXCLUSIVAMENTE ao
/// `:hover`.
fn apaga_foco_da_barra(raiz: &gtk::Widget) {
    if let Ok(b) = raiz.clone().downcast::<gtk::Button>() {
        b.set_focus_on_click(false);
        b.set_can_focus(false);
    }
    // 1.0-109 §2.1: o MenuButton MORREU (o cardápio é a janela de
    // camada) — o downcast de era saiu com ele (nenhum menubutton na
    // árvore da barra)
    let mut c = raiz.first_child();
    while let Some(filho) = c {
        c = filho.next_sibling();
        apaga_foco_da_barra(&filho);
    }
}

/// E149 — O BOTÃO DE APPS (ícone GTK + palavra). 1.0-108 — O CLIQUE
/// DISPARA O CRAFT-APPS (a evidência do rig 1.0-107.3: o botão abria o
/// launcher enquanto a tecla Windows abria a grade visual do craft-apps —
/// a casa tem UMA gaveta; o launcher de era segue vivo como launcher de
/// terminal, a barra veste a MESMA porta da tecla Windows). O menu rápido do clique direito MORREU (as
/// ações dele moram no menu do desktop e no de energia — o dedupe da
/// diretriz). O alinhamento vive nos 28px da faixa: Box verticalmente
/// CENTRADO, ícone 16px e label sem margem própria (o padding da pele
/// manda — theme.css).
fn botao_apps() -> gtk::Button {
    let btn = gtk::Button::new();
    btn.set_widget_name("appbtn");
    btn.set_has_frame(false);
    btn.set_valign(gtk::Align::Center);
    let linha = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    linha.set_valign(gtk::Align::Center);
    let img = gtk::Image::from_icon_name("view-app-grid-symbolic");
    img.set_pixel_size(16);
    img.set_valign(gtk::Align::Center);
    img.set_margin_top(0);
    img.set_margin_bottom(0);
    let lbl = gtk::Label::new(Some("Aplicativos"));
    lbl.set_valign(gtk::Align::Center);
    lbl.set_margin_top(0);
    lbl.set_margin_bottom(0);
    linha.append(&img);
    linha.append(&lbl);
    btn.set_child(Some(&linha));
    btn.set_tooltip_text(Some(
        "Aplicativos — clique: a grade de apps (a MESMA porta da tecla Windows)",
    ));
    {
        // 1.0-108 — O CRAFT-APPS pelo `clicked` DO PRÓPRIO BOTÃO (a
        // MESMA gaveta da tecla Windows — a evidência do rig: o botão
        // abria o launcher enquanto o W-d abria a grade visual; UMA casa,
        // UMA gaveta; o launcher de era segue vivo como launcher de terminal)
        btn.connect_clicked(move |_| {
            solta(&["craft-apps"]);
        });
    }
    btn
}

/// A LEI DO CLIQUE (a cura B1 + 1.0-105): o verbo do MEIO/DIREITO
/// dispara EXCLUSIVAMENTE no GestureClick::released com tolerância
/// de arrasto < 10px — nunca no press, nunca no clicked (o par
/// press×clicked era o duplo verbo). O ESQUERDO NÃO MORA AQUI: o
/// GtkButton consome o botão 1 no gesto INTERNO e emite `clicked` —
/// o esquerdo de toda a barra veste `connect_clicked` (o MESMO
/// caminho do botão Sessão de sempre; o gesture externo nunca via o
/// botão 1 e o clique esquerdo morria calado).
fn clique_solto<W: IsA<gtk::Widget>>(btn: &W, acao: impl Fn(u32) + 'static) {
    let gesture = gtk::GestureClick::new();
    gesture.set_button(0);
    // E194 T2 — A CURA DO 1º CLIQUE MORTO (a evidência do dump 1.0-111:
    // o primeiro clique na barra morria depois do despertar de vídeo ou
    // de um items-changed de monitor — o gesto da bolha perdia a corrida
    // para a ATIVAÇÃO da janela layer-shell renascida): o gesto veste a
    // fase de CAPTURA e vê o clique ANTES da janela decidir se é
    // ativação — o verbo dispara no MESMO instante (o direito/meio dos
    // botões da barra voltam a acordar no primeiro toque, wake ou não).
    gesture.set_propagation_phase(gtk::PropagationPhase::Capture);
    let press = Rc::new(Cell::new((0.0f64, 0.0f64)));
    {
        let press = press.clone();
        gesture.connect_pressed(move |_g, _n, x, y| {
            press.set((x, y));
        });
    }
    {
        let press = press.clone();
        gesture.connect_released(move |g, _n, x, y| {
            let (px, py) = press.get();
            let dist = ((x - px) * (x - px) + (y - py) * (y - py)).sqrt();
            if dist >= ARRASTO_PX {
                return; // ARRASTO, não clique (a tolerância do dossiê)
            }
            let botao = g.current_button();
            if botao != 0 {
                acao(botao);
            }
        });
    }
    btn.add_controller(gesture);
}

/// O SCROLL da casa (áudio: volume · player: faixa): vertical, com
/// o gesto calado (Propagation::Stop — o evento é da barra).
fn scroll<W: IsA<gtk::Widget>>(btn: &W, acao: impl Fn(f64) + 'static) {
    let sc = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    sc.connect_scroll(move |_s, _dx, dy| {
        acao(dy);
        glib::Propagation::Stop
    });
    btn.add_controller(sc);
}

/// 1.0-110 T1/T5 — O ACUMULADOR DO VOLUME NO SCROLL TRAILING (a
/// diretriz: cada passo da rajada SOMA no acumulador compartilhado E
/// rearma a janela de 70ms — o gesto silenciou, UM wpctl aplica o
/// TOTAL e o pedido de detalhe veste o ícone/percentual no frame
/// seguinte; o daemon coalesce 400ms na frente dele). Rajada de
/// scroll = UM fork, DEPOIS do silêncio do gesto.
fn acumula_volume(
    acumulado: &Rc<RefCell<(i64, u64)>>,
    para_cima: bool,
    passo: i64,
    alvo: &'static str,
) {
    let mut acc = acumulado.borrow_mut();
    acc.0 += if para_cima { passo } else { -passo };
    // 1.0-110 T1 — O TRAILING DE 70ms (a diretriz: o debounce é FINAL —
    // cada passo REARMA a janela; a GERAÇÃO guarda quem é a última: as
    // janelas velhas acordam e CALAM, a última aplica o TOTAL acumulado
    // num wpctl SÓ quando o gesto silencia)
    acc.1 = acc.1.wrapping_add(1);
    let geracao = acc.1;
    drop(acc);
    let acumulado = Rc::clone(acumulado);
    glib::timeout_add_local_once(Duration::from_millis(VOLUME_TRAILING_MS), move || {
        let mut acc = acumulado.borrow_mut();
        if acc.1 != geracao {
            return; // a janela VELHA: a última geração veste (trailing)
        }
        let total = acc.0;
        *acc = (0, 0);
        drop(acc);
        if total != 0 {
            // a gramática de sempre do wpctl: "10%+" / "10%-" (o número
            // primeiro, o sinal colado no fim — o passo de era era 5%+)
            let argumento = format!("{}%{}", total.abs(), if total > 0 { "+" } else { "-" });
            solta(&[
                "wpctl",
                "set-volume",
                "--limit",
                "1.5",
                alvo,
                &argumento,
            ]);
            // 1.0-104 — o ícone/percentual veste no gesto (a thread curta
            // pergunta ao wpctl e o push do daemon veste no fio logo
            // depois — idempotente no ícone)
            pede_audio_detalhe();
            // v156 (Commit 5) — o OSD do volume no gesto (só o assento da
            // SAÍDA narra: o scroll do mic não fala da saída)
            if alvo == "@DEFAULT_AUDIO_SINK@" {
                osd_volume();
            }
        }
    });
}

/// O filho FORK-AND-FORGET da casa: stdout/stderr no vazio, grupo
/// próprio (o processo sobrevive à barra por desenho — ferramentas
/// de verdade não são filhos que a barra colhe).
/// 2.0 — o pedido MPRIS pelo fio (o verbo viaja ao daemon que fala
/// D-Bus com o player ativo — zero playerctl na interface da casa).
fn pede_bus(
    bus: &Rc<RefCell<Option<std::sync::Arc<elite_core::bus::BusClient>>>>,
    verbo: elite_core::MediaCmd,
) {
    if let Some(cli) = bus.borrow().as_ref() {
        let _ = cli.send_req(elite_core::BusReq::Media(verbo));
    }
}

/// F9 (1.0-128) — O ACUMULADOR DA FAIXA NO SCROLL TRAILING (a diretriz
/// da frente 9: cada passo da rajada soma NO acumulador compartilhado E
/// rearma a janela de 180ms — o gesto silenciou, UM verbo viaja ao
/// daemon pela direção LÍQUIDA da rajada; o Firefox nunca mais engole
/// rajadas de Next/Previous e o retrocesso veste de verdade). A
/// GERAÇÃO guarda quem é a última janela: as velhas acordam e CALAM.
fn acumula_faixa(
    acumulado: &Rc<RefCell<(i64, u64)>>,
    proxima: bool,
    bus: &Rc<RefCell<Option<std::sync::Arc<elite_core::bus::BusClient>>>>,
) {
    let mut acc = acumulado.borrow_mut();
    acc.0 += if proxima { 1 } else { -1 };
    acc.1 = acc.1.wrapping_add(1);
    let geracao = acc.1;
    drop(acc);
    let acumulado = Rc::clone(acumulado);
    let bus = Rc::clone(bus);
    glib::timeout_add_local_once(Duration::from_millis(MIDIA_TRAILING_MS), move || {
        let mut acc = acumulado.borrow_mut();
        if acc.1 != geracao {
            return; // a janela VELHA: a última geração veste (trailing)
        }
        let total = acc.0;
        *acc = (0, 0);
        drop(acc);
        if total != 0 {
            // a direção LÍQUIDA da rajada: UM comando limpo ao player
            pede_bus(&bus, if total > 0 {
                elite_core::MediaCmd::Next
            } else {
                elite_core::MediaCmd::Previous
            });
        }
    });
}

/// E198 T3 — o pedido do MODO DE JOGO pelo fio (o verbo viaja ao daemon
/// que forka o craft-game — o estágio REAL volta pelo GameMode do bus
/// que o game-notify publica; o flip otimista de era mentia quando o
/// gamemoded recusava e o assento ficava aceso sem motor).
fn pede_jogo(
    bus: &Rc<RefCell<Option<std::sync::Arc<elite_core::bus::BusClient>>>>,
    verbo: elite_core::GameCmd,
) {
    if let Some(cli) = bus.borrow().as_ref() {
        let _ = cli.send_req(elite_core::BusReq::Game(verbo));
    }
}

/// F4 (1.0-123) — O SNAPSHOT PEDIDO PELO GESTO (o cinto do vestir NA
/// HORA): o direito da rede muda o chão (networkctl/iwctl) e o fio do
/// daemon publica o PropertiesChanged logo depois — mas o gesto também
/// O filho FORK-AND-FORGET da casa: stdout/stderr no vazio, grupo
/// próprio (o processo sobrevive à barra por desenho — ferramentas
/// de verdade não são filhos que a barra colhe).
/// E146/C — A COVEIRA: o Child abandonado no Drop virava `<defunct>`
/// (o rig 1.0-94 fotografou 6 zumbis pendurados no pid da barra — o
/// Linux deixa o morto na tabela até ALGUÉM colher). A thread
/// dedicada é a coveira: spawn → wait — o exit status é colhido
/// ANTES do Child morrer no escopo.
/// O grupo próprio SEGUE (a ferramenta não morre com a coveira nem
/// com a barra; o wait só COLHE, não espera viver).
fn solta(argv: &[&str]) {
    if argv.is_empty() {
        return;
    }
    // argv emprestado não atravessa o move: a cópia própria da thread
    let argv: Vec<String> = argv.iter().map(|s| (*s).to_string()).collect();
    // E151 — o Result do spawn é IGNORADO DE PROPÓSITO (a coveira é
    // best-effort: sem thread, o fork nem nasce — o log de baixo já
    // diz); o let _ cala o unused_must_use sem esconder nada.
    let _ = std::thread::Builder::new()
        .name("solta-coveira".into())
        .spawn(move || {
            // v170 — O FILHO DESTACADO DE VERDADE (o `systemd-run --user
            // --scope` isola o utility/app numa scope PRÓPRIA — o
            // KillMode=process da unit deixa o filho vivo no restart da
            // barra e o cgroup dela fica limpo pro logout; a queda
            // honesta sem systemd-run é o spawn direto de sempre).
            match Command::new("systemd-run")
                .args(["--user", "--scope", "--quiet", "--"])
                .args(&argv)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .process_group(0)
                .spawn()
            {
                Ok(mut systemd_run) => {
                    // A COLHEITA do systemd-run (ele espera o filho na
                    // scope — sem este wait o Z mora na tabela)
                    let _ = systemd_run.wait();
                }
                Err(_) => match Command::new(&argv[0])
                    .args(&argv[1..])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .process_group(0)
                    .spawn()
                {
                    Ok(mut filho) => {
                        // A COLHEITA: sem este wait o kernel guarda o
                        // morto como Z até a barra morrer (a tabela do
                        // ps inchava a cada gesto).
                        let _ = filho.wait();
                    }
                    Err(e) => {
                        crate::log(&format!("solta: {} não nasceu ({e})", argv[0]));
                    }
                },
            }
        });
}

/// ── BLOCO 3 — O OUVIDOR DO MONITOR (a ordem do dono: GdkMonitor/
/// wl_output por EVENTO, zero polling ocioso) ──────────────────────
/// O gesto é EVENTO, nunca poll: `monitor-added`/`monitor-removed`/
/// `monitors-changed` (o display) e `invalidate` (CADA monitor — o sinal
/// de GEOMETRIA/ESCALA do wl_output; docs GDK: "emitted when the
/// monitor's geometry or scale changes") re-afirmam as âncoras e a zona
/// exclusiva e commit o resize NO MESMO frame (a lei E144: resize é
/// commit, não animação) — a barra recalcula geometria em troca de
/// resolução/Hz/escala e em hotplug sem renascer (o DRM uevent do
/// elite-daemon SIGUSR2 cuida do refresh de pele; ESTE ouvidor cuida da
/// GEOMETRIA). O frame pacing segue o frame clock do compositor (frame
/// callbacks do Wayland) — alinhado ao Hz nativo por desenho do
/// protocolo, sem timer nenhum.
fn reafirma_geometria(window: &gtk::ApplicationWindow) {
    window.set_anchor(gtk4_layer_shell::Edge::Top, true);
    window.set_anchor(gtk4_layer_shell::Edge::Left, true);
    window.set_anchor(gtk4_layer_shell::Edge::Right, true);
    window.auto_exclusive_zone_enable();
    window.queue_resize();
}

fn ouve_monitores(window: &gtk::ApplicationWindow) {
    let Some(disp) = gdk::Display::default() else {
        return;
    };
    // os monitores VIVOS no arranque: o invalidate é o sinal de
    // geometria/escala do wl_output (a troca de modo chega AQUI)
    let lista = disp.monitors();
    for i in 0..lista.n_items() {
        let Some(mon) = lista.item(i).and_downcast::<gdk::Monitor>() else {
            continue;
        };
        let w = window.clone();
        mon.connect_invalidate(move |_| reafirma_geometria(&w));
    }
    // hotplug/churn — O SUBSTITUTO CANÔNICO (a cura do Canal vermelho
    // #45632905510: o gdk4 0.11.5 NÃO gera os sinais monitor-added/
    // monitor-removed/monitors-changed — deprecated desde o GTK 4.16, o
    // gir do 0.11 os deixou FORA de DisplayExt e o E0599 julgou; o
    // comentário da era que dizia 'deprecated SÓ sob a feature v4_16, o
    // 0.11 o entrega sem aviso' MENTIA — a classe E33 morre junto). A
    // via viva do GDK ≥4.16 é o GListModel de monitors(): o items-changed
    // cobre hotplug E churn num ouvidor só (docs GDK: "use the list model
    // and monitor changes" — o mesmo modelo que a casa já percorre acima).
    {
        let w = window.clone();
        // F29 (1.0-149) — O DEBOUNCE DA RAJADA: o GDK entrega o churn
        // do GListModel em RAJADAS de 4–6 items-changed no MESMO gesto
        // (a evidência do bar.log do dump de 3h50: seis re-afirmações
        // coladas por evento) — a re-afirmação é IDEMPOTENTE, mas o
        // LOG viaja seis vezes. A bandeira pendente + o coalescedor de
        // 250ms veste: a rajada inteira vira UM gesto, UM log (o
        // ouvidor de invalidate de cada monitor segue imediato — o
        // gesto de geometria é barato e por-monitor)
        let pendente = Rc::new(std::cell::Cell::new(false));
        lista.connect_items_changed(move |model, pos, removidos, adicionados| {
            // cada monitor NOVO ganha o próprio ouvidor de invalidate
            // (o gesto de GEOMETRIA/escala chega por ele, não por aqui)
            for i in pos..pos + adicionados {
                let Some(mon) = model.item(i).and_downcast::<gdk::Monitor>() else {
                    continue;
                };
                let novo = w.clone();
                mon.connect_invalidate(move |_| reafirma_geometria(&novo));
            }
            if removidos > 0 || adicionados > 0 {
                if pendente.get() {
                    return; // a rajada já tem gesto marcado — o eco cala
                }
                pendente.set(true);
                let w = w.clone();
                let pendente = pendente.clone();
                glib::timeout_add_local_once(
                    std::time::Duration::from_millis(250),
                    move || {
                        pendente.set(false);
                        // a saída de um monitor: a âncora sobrevive no
                        // output que fica; o churn reafirma de qualquer
                        // forma
                        reafirma_geometria(&w);
                        log("GdkDisplay: items-changed no modelo de monitores — âncoras/zona exclusiva re-afirmadas (F29: a rajada veste UM gesto)");
                    },
                );
            }
        });
    }
}

/// A pele da casa: a FOLHA MESTRA embutida (elite-core) entra PRIMEIRO e
/// o override LIVRE do dono (~/.config/elite/bar.css) SOMA POR BAIXO do
/// cascade — o dono vence os empates, a mestra nunca morre (1.0-104 — a
/// MESMA cura da dock: o override de era SUBSTITUÍA a folha inteira e as
/// regras `popover > contents` da mestra — a pele escura do calendário e
/// do menu de sessão — morriam com ele; a mestra entra primeiro, o
/// popover é da casa em QUALQUER rig, com ou sem override). SIGUSR2
/// relê no mesmo gesto.
fn load_css() {
    let mestra = elite_core::THEME_CSS;
    let css = std::fs::read_to_string(css_path())
        .map(|extra| format!("{mestra}\n{extra}"))
        .unwrap_or_else(|_| mestra.to_string());
    let provider = gtk::CssProvider::new();
    provider.load_from_data(&css);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_USER,
        );
    }
}

