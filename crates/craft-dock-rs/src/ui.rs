//! A CAMADA GTK4 da dock: a pílula que remonta por diff-guard, a
//! bolinha running do app aberto, o menu colado ao ícone e o guard
//! que fala uma vez por voo.

// ELITE · craft-dock-rs — ui.rs (E132). A camada GTK4 + gtk4-layer-shell
// da dock. Este módulo SÓ compila com a feature "gui" (exige o GTK dev
// do ambiente de build do pacote — o CI valida; o sandbox sem GTK
// compila/testa o NÚCLEO: icons/procapp/sock/main).
//
// O QUE ESTÁ PORTADO DO craft-dock-gui (e onde mora cada peça):
//   · a GEOMETRIA layer-shell (Python: ancorada SÓ na base — a
//     superfície TEM o tamanho da pílula, nada de faixa invisível
//     full-width comendo clique; zona exclusiva AUTOMÁTICA para as
//     maximizadas/tileadas). DIVERGÊNCIA HONESTA nomeada: a ordem
//     deste degrau pediu Layer::TOP (o Python usa Layer::BOTTOM — com
//     BOTTOM a tela cheia do app COBRE a dock; 1.0-105: o teclado
//     NUNCA é da dock — KeyboardMode::None, o anel roxo morreu no
//     CSS). O selo é de quem ordenou; se o rig reclamar do fullscreen,
//     é trocar UMA constante aqui;
//   · a assinatura do bus.sock (2.0 — o fio vivo do elite-daemon):
//     UMA thread de fundo é a DONA do BusClient persistente (Hello +
//     reconexão honesta 5→20→100ms E135 — o daemon renasce, a dock
//     reaparece); cada `Windows` publicado vira Snapshot num canal
//     mpsc (push de latência ~0; o toplevel.sock de era e o handshake
//     "EVT ON" E38 morreram com o C de 3 gerações); a UI acorda no
//     dreno de 50ms (thread NUNCA toca GTK — a lei da casa);
//   · a gramática UMA do clique (v2.10.10): esquerdo foca/cicla (1
//     janela do app E ela é a FOCADA = MINIMIZA, o toggle E89) ·
//     direito NOVA SESSÃO (o Exec do .desktop; no raw, o `argv[0]`
//     PROVADO no /proc) · meio encerra (CLOSE por id, STRICT E36 — o
//     título nunca manda WM_DELETE);
//   · E71: A PROVA NO LANÇAMENTO (uma LIST FRESCA julga antes de
//     abrir — janela que apareceu agora é FOCADA, não duplicada), o
//     GUARD de 8s no gargalo único e o MAP que aposenta o guard (E88);
//   · E134: A SINCRONIZAÇÃO IMEDIATA com o snapshot real: a graça do
//     vazio E71 (LIST vazio segurado 2 rodadas) APOSENTADA — o
//     indicador preso após fechar janelas transitórias morreu com ela;
//   · a cadeia de ícones E130/E132 COMPLETA (tema com fold → steam →
//     Gear Lever → cache sha256 → .DirIcon do mount vivo → EXTRAÇÃO
//     EM THREAD com apply via canal → glifo honesto) e o ícone OFICIAL
//     dos EXPORTS do Flatpak (a busca em arquivo cobre /var/lib/
//     flatpak/exports/share/icons e ~/.local/share/flatpak/exports/
//     share/icons — a ordem do dono);
//   · os dinâmicos (comm→.desktop pelo índice COM as chaves
//     reverse-DNS — o io.github.kolunmi.Bazaar resolve como "bazaar",
//     nome "Bazaar", ícone oficial, NUNCA raw), os RAW com a denylist
//     E106 e o indicador "running" pela JANELA REAL (v2.10.3);
//   · SIGUSR1 (W-S-d toggle) e SIGUSR2 (reload dos pins + da pele do
//     dock.css — o contrato do skel honrado na v178): a glib 0.22
//     NÃO tem unix_signal_add — o handler cru (libc::signal + atomic
//     async-signal-safe) escreve a bandeira e o dreno de 50ms colhe
//     (latência ≤50ms, documentada no DRAIN_MS);
//   · os pins são RE-LIDOS a cada tick e a pílula só remonta quando o
//     CONJUNTO muda (o craft-pin add/rm reflete no tick seguinte mesmo
//     sem sinal — a rede a mais que o Python não tinha).
//
// ESCOPO HONESTO DESTA v1 (o que FALTA, nomeado — ver main.rs também):
//   ✗ o fallback de foco com o daemon MORTO: NUNCA EXISTIU — o foco é
//     NATIVO do protocolo wlr-foreign-toplevel no elite-daemon (a era
//     do binário externo de teclado sintético morreu com o wlrctl na
//     v160); sem daemon os verbos de foco/fecho ficam sem rede e o
//     lançar segue honesto no log (o respawn do craft-bars cobre o
//     daemon em ≤5s);
//   ✗ a E101 completa (a graça de 3s da classe daemonizada): o guard
//     aposenta no MAP, no expiry de 8s ou na morte do lançador — sem
//     o meio-tempo recursivo do Python;
//   ✗ a transição suave v2.11 (GtkRevealer) e a higiene E129 de
//     pixbufs (a GTK4 usa texturas próprias — o leak da GTK3 não se
//     aplica igual, mas a animação de entrada/saída falta);
//   ✗ o indicador com daemon MORTO (o _fallback_alive do /proc): com
//     o daemon morto o indicador fica APAGADO nesta v1 (honesto — não
//     é a mentira de acender sem janela).
// E140 — O QUE ENTROU (a Parte 2 do dossiê 1.0-88): o MENU E74 do
//   direito é REAL (Fixar/Desafixar da Dock + Nova janela + Fechar —
//   a gaveta de launcher dos pins morreu; 1.0-109 §2.1: o menu de era em
//   PopoverMenu virou a JANELA DE CAMADA Overlay — SEMPRE acima da
//   gaveta), o clique
//   é EXCLUSIVAMENTE no released com tolerância de arrasto <5px (o
//   press×click duplicava o verbo) e a assinatura do fio não falece por
//   silêncio (o BusClient de hoje reconecta sozinho — zero espaço
//   preto no fecho; o "EVT ON" de era morreu com o toplevel.sock).
use crate::{appicon_cache_dir, css_path, icons, log, optics, pins_path, procapp, read_pins, sock,
            bus_sock, VERSION};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant};

use gtk4::prelude::*;
use gtk4::{gdk, glib};
// E-auditoria 2026-11-22 (a cura do Canal 44945339468): o crate gtk4 0.11
// NÃO re-exporta um módulo `gtk` — os widgets moram na RAIZ do crate; o
// alias abaixo mantém os ~120 caminhos `gtk::` do corpo intactos.
use gtk4 as gtk;
// (2.0 E143-corrige: o import EXPLÍCITO do ActionMap saiu — o Canal 141
// provou ele REDUNDANTE: o gtk4::prelude desta versão já veste o trait
// do add_action; a lição E140-corrigido fica na história dos commits)
// E-auditoria: o gtk4-layer-shell 0.8 NÃO expõe funções livres — a API
// é o trait LayerShell (init_layer_shell/set_layer/set_anchor/...) e o
// is_supported continua função livre (re-export da raiz).
use gtk4_layer_shell::LayerShell;

/// Escala fixa de fábrica (spec M3.2 — o mesmo 36 do Python).
const ICON_SIZE: i32 = 36;

/// v156 (Commit 4) — O FATOR DE ESCALA DO MONITOR para a rasterização
/// dos ícones em arquivo: o primeiro monitor vivo do display dita o
/// `scale_factor` (o dock ancora num output só — a lei da âncora base);
/// sem display (o stub sem-gui) o fallback honesto é 1.
fn fator_escala() -> i32 {
    if let Some(disp) = gdk::Display::default() {
        let lista = disp.monitors();
        for i in 0..lista.n_items() {
            if let Some(mon) = lista.item(i).and_downcast::<gdk::Monitor>() {
                return mon.scale_factor().max(1);
            }
        }
    }
    1
}

/// v156 (Commit 4) — A CARGA ESCALADA: o arquivo do ícone (PNG ou SVG)
/// rasterizado pelo IconPaintable do GTK no tamanho nativo
/// `ICON_SIZE × scale_factor` (o loader do GTK multiplica o scale por
/// dentro — o SVG nasce nítido no monitor 2x, nunca esticado) e
/// devolvido como buffer RGBA reto + dimensões. None quando o arquivo
/// não decodifica ou o snapshot não é textura simples (o chamador cai
/// no set_from_file de era — nunca um botão sem cara).
fn carregar_rgba_escalado(path: &Path, px: u32) -> Option<(Vec<u8>, u32, u32)> {
    let file = gtk::gio::File::for_path(path);
    let paintable = gtk::IconPaintable::for_file(&file, px as i32, 1);
    let snap = gtk::Snapshot::new();
    paintable.snapshot(&snap, px as f64, px as f64);
    let node = snap.to_node()?;
    let tex_node = node.downcast::<gtk::gsk::TextureNode>().ok()?;
    let tex = tex_node.texture();
    let w = tex.width() as u32;
    let h = tex.height() as u32;
    if w == 0 || h == 0 {
        return None;
    }
    // v157 — O DOWNLOAD PELO TextureDownloader COM FORMATO EXPLÍCITO (a
    // lição da CI: o `Texture::download` de era não dizia EM QUAL formato
    // os bytes vinham — o R8g8b8a8 AQUI é pedido por nome e o stride vem
    // junto; o funil optics fala RGBA reto de verdade)
    let mut dl = gdk::TextureDownloader::new(&tex);
    dl.set_format(gdk::MemoryFormat::R8g8b8a8);
    let (bytes, stride) = dl.download_bytes();
    if stride < (w as usize) * 4 || bytes.len() < (h as usize) * stride {
        return None;
    }
    let mut data = vec![0u8; (w * h * 4) as usize];
    let linha = (w as usize) * 4;
    for y in 0..h as usize {
        let so = y * stride;
        let de = y * linha;
        data[de..de + linha].copy_from_slice(&bytes[so..so + linha]);
    }
    Some((data, w, h))
}

/// v156 (Commit 4) — A NORMALIZAÇÃO ÓPTICA NO BOTÃO: todo `set_from_file`
/// da dock passa por aqui. O buffer escalado entra no funil `optics` (o
/// alpha-trim descarta a margem vazia, o glifo casa com 80% do slot
/// centrado em (w/2, h/2) e a silhueta com densidade < 0.45 ganha o
/// squircle de fundo) e sai como MemoryTexture no tamanho nativo — o
/// `set_pixel_size` mantém o slot em CSS px e o scale do monitor faz a
/// nitidez. Sem carga (arquivo estranho) o set_from_file de era cobre.
fn set_icon_file(img: &gtk::Image, path: &Path) {
    let scale = fator_escala();
    let px = (ICON_SIZE as u32) * (scale as u32);
    if let Some((buf, w, h)) = carregar_rgba_escalado(path, px) {
        let norm = optics::normalize(&buf, w, h, px, &optics::SquircleStyle::tema_da_casa());
        let bytes = glib::Bytes::from_owned(norm);
        let stride = (px * 4) as usize;
        let tex = gdk::MemoryTexture::new(
            px as i32,
            px as i32,
            gdk::MemoryFormat::R8g8b8a8,
            &bytes,
            stride,
        );
        img.set_paintable(Some(&tex));
        img.set_pixel_size(ICON_SIZE);
        return;
    }
    img.set_from_file(Some(path));
}

/// O float da pílula DENTRO da superfície (margem GTK — a zona
/// exclusiva cobre pílula + vão).
const PILL_FLOAT: i32 = 6;
/// O tick de segurança (o push do bus domina a latência do
/// snapshot; 5s = ceifa dos filhos + guard — o MESMO desenho
/// v2.10.26 do Python SEM o LIST de snapshot de era: o fio é push e o
/// reload dos pins é do VIGIA do arquivo desde a 1.0-110 T1).
const TICK_S: u64 = 5;
/// 1.0-110 T1 — O DRAIN_MS DE 50ms MORREU COM O CANAL mpsc (a entrega
/// é um idle POR QUADRO na ponte viva: zero cadência acordando a dock
/// em idle — a mesma lei da barra).
///
/// E140 → F33 — A TOLERÂNCIA DE ARRASTO no release: released a ≥6px do
/// press é ARRASTO, não clique (a ordem do dono, Parte 2 do dossiê —
/// a mesma lei da barra). F33 (1.0-153): o ARRASTE é o GestureDrag
/// IN-PROCESS com o limiar de ARMAÇÃO de 8px (o ARRASTO_DOCK_PX/
/// arrasto_valido do main.rs); ESTA tolerância veste o RELEASE que se
/// moveu SEM o arraste armar — a faixa 6–8px é o silêncio honesto
/// (nem clique nem arraste), o verbo de clique só veste o gesto
/// PARADO (a prensão longa de 250ms de era morreu com o motion
/// caseiro que a servia).
const ARRASTO_PX: f64 = 6.0;
/// E71 — o guard do lançamento em voo (o vão até a janela mapear).
const GUARD_S: f64 = 8.0;

// Linux x86-64 (o alvo da ISO): a glib 0.22 não traz unix_signal_add —
// o handler cru é a via (atomic async-signal-safe, drenado no idle).
const SIGUSR1: i32 = 10;
const SIGUSR2: i32 = 12;

static SIG: AtomicI32 = AtomicI32::new(0);
extern "C" fn on_signal(sig: i32) {
    SIG.store(sig, Ordering::SeqCst);
    // 1.0-110 T1 — O CANO acorda a leitora (write(2) é async-signal-safe;
    // o veredito mora no SIG de sempre e a entrega é por MENSAGEM)
    let w = CANO_W.load(Ordering::SeqCst);
    if w >= 0 {
        let byte: u8 = 1;
        unsafe {
            libc::write(w, &byte as *const u8 as *const libc::c_void, 1);
        }
    }
}

/// v186 (P1.3/P1.4) — O FECHO CRUZADO DA DOCK pelo verbo único do
/// daemon: a gaveta, os cards do chooser, o painel do swaync e o
/// broadcast aos menus de camada descem no MESMO pedido (o `who` livra
/// esta dock do eco; nenhum `pkill` nem `publish` avulso no cliente).
fn fecha_overlays_cruzados(st: &Rc<RefCell<State>>) {
    let _ = pede_verbo(
        st,
        elite_core::BusReq::FechaOverlays {
            who: "craft-dock-rs".into(),
            exceto_pid: None,
            cards: true,
            painel: true,
        },
    );
}

/// As mensagens da thread de fundo para a UI (a ENTREGA é um idle POR
/// quadro na ponte viva — 1.0-110 T1: a thread NUNCA toca GTK e a UI
/// NUNCA mais drena em cadência de 50ms).
enum Msg {
    /// Um snapshot do bus (None = transporte morto — a graça decide).
    Snapshot(Option<sock::Snapshot>),
    /// 1.0-109 — O FIO PERSISTENTE nasceu (a thread de fundo entrega o
    /// Arc do BusClient à UI: os VERBOS dos cliques viajam por ELE —
    /// uma conexão única para a vida da dock, zero `bus.cliente 3..7`
    /// por clique, zero IPC bloqueando a thread do GTK).
    Bus(std::sync::Arc<elite_core::bus::BusClient>),
    /// 1.0-109 — o eco do verbo (o Ack chega pelo fio persistente e a
    /// UI nomeia o resultado no papel — o clique nunca ESPEROU por ele).
    Ack { ok: bool },
    /// A extração em thread terminou: o ícone do raw está no cache.
    IconReady { key: String, path: PathBuf },
    /// 1.0-100 — A MESA CORRENTE mudou (o sync do rc.xml → o daemon
    /// publica `Workspace`): v165 — a mesa alimenta o ROLAMENTO da
    /// pílula e o guard do toggle do clique (NENHUM filtro de mesa
    /// esconde janela — o conjunto visível é o app aberto, de qualquer
    /// mesa). v168 — o TOTAL viaja junto (WorkspaceInfo.count: o
    /// rolamento da pílula conta as mesas que existem de verdade, não
    /// um chute).
    Mesa(u32, u32),
    /// 1.0-110 T1 — OS SINAIS PELO CANO (self-pipe: o handler cru
    /// async-signal-safe escreve 1 byte; a leitora dedicada entrega o
    /// veredito do atomic POR MENSAGEM na ponte — W-S-d toggle · SIGUSR2
    /// reload dos pins). A glib 0.22 não tem unix_signal_add NEM
    /// MainContext::channel (provado no compilador da casa); o dreno
    /// de 50ms morreu com ele — a dock dorme até o fio/falar.
    Sinal(i32),
    /// F20 — O FECHO CRUZADO CHEGOU PELO FIO: outra superfície abriu um
    /// overlay de prioridade (sessão/agenda/popover) ou lançou janela
    /// externa — o menu de contexto da dock desce NO MESMO idle (o
    /// `who` do fio já excluiu o autor da própria mensagem).
    FechaOverlays,
}

/// O alvo dos cliques de um botão: um app COM .desktop (pin/dinâmico)
/// ou um SEM-NOME (raw — AppImage/Steam sem .desktop instalado).
/// (E143-corrige: o hint (App) saiu — escrito e nunca lido; E106/5
/// DEVOLVE o name (Raw): a fixação do sem-nome gera o .desktop LOCAL
/// com o NOME DO BOTÃO — o tooltip nasce no botão, o pin nasce aqui)
#[derive(Clone)]
enum Act {
    App {
        did: String,
        cmd: String,
        cands: Vec<String>,
        name: String,
    },
    /// O SEM-NOME (AppImage sem .desktop): a chave é o stem do app_id.
    Raw { key: String, name: String },
}

struct PinRow {
    button: gtk::Button,
    act: Act,
}

struct RawRow {
    button: gtk::Button,
    image: gtk::Image,
}

/// O estado da dock (uma célula `Rc<RefCell>` na main thread — os
/// closures dos gestos clonam o Rc; NADA disto é Send).
struct State {
    window: gtk::ApplicationWindow,
    pill: gtk::Box,
    shown: bool,
    // pins: os fixados (dock-pins, NA ORDEM do arquivo) · dyns/raws:
    // os dinâmicos por desktop-id e os SEM-NOME por chave de app_id
    pins: Vec<PinRow>,
    dyns: HashMap<String, PinRow>,
    raws: HashMap<String, RawRow>,
    entries: Vec<icons::DesktopEntry>,
    index: HashMap<String, usize>,
    /// 1.0-104 — o índice POR NOME (o fold do Name do .desktop → a
    /// rede do título da janela: o "Stardew Valley" da janela casa o
    /// Name do .desktop que nenhum app_id nomeia).
    name_index: HashMap<String, usize>,
    pin_ids: HashSet<String>,
    pins_txt: String,
    /// E139 — a chave estável do conjunto resolvido (o diff-guard dos
    /// botões: remontagem SÓ quando o conjunto muda — zero recriação
    /// por tick, a lei v2.10.0).
    pins_chave: String,
    /// E139 — as faltas CONSECUTIVAS de cada pin (2 passadas seguidas
    /// sem resolver = morte real; um acerto no meio zera — a poda só
    /// remove o .desktop que realmente não existe em nenhum dir XDG).
    pin_misses: HashMap<String, u32>,
    // o snapshot da sessão (a JANELA é a verdade — v2.10.3)
    snap: sock::Snapshot,
    tl_alive: bool,
    /// 1.0-100 — a mesa corrente da sessão (o bus `Workspace`):
    /// alimenta o rolamento da pílula e o guard do toggle do clique
    /// (v165 — NENHUM filtro de mesa esconde janela).
    mesa: u32,
    /// v168 — O TOTAL DE MESAS (o WorkspaceInfo.count do bus: o total
    /// real da sessão — a régua do rolamento da pílula)
    mesas_total: u32,
    last_act: HashMap<String, u64>,
    launching: HashMap<String, Instant>,
    /// E195 T4 — o GUARD QUE FALA UMA VEZ POR VOO (a diretriz: o
    /// `lançamento em voo` do papel era spam — cada evento do
    /// foco/toplevel repetia a frase; o HashSet marca quem JÁ falou e
    /// o remove do conjunto quando o voo acaba. E195-b T0 — o campo
    /// que faltava na struct (a build do Canal esbarrava nele desde o
    /// E195 T4: os usos e o init nasceram, a declaração não).
    launching_falou: std::collections::HashSet<String>,
    /// F20 — O LUTO DO LANÇADOR (a graça E101 de 3s que faltava): o
    /// lançador morreu sem mapear e a janela pode nascer DEPOIS (o
    /// app daemonizado de era logava 'morreu sem mapear' FALSO e o
    /// guard liberava cedo demais — o clique seguinte abria a SEGUNDA
    /// instância); a chave entra em LUTO com prazo: mapeou dentro dele
    /// = aposentado em silêncio (o falso positivo morre), venceu o
    /// prazo = o 'morreu sem mapear' de sempre, AGORA honesto.
    /// F29 (1.0-149) — O EXIT STATUS VIAJA NO LUTO: o lançador de
    /// instância única (o firefox.desktop que delega a abertura para a
    /// janela JÁ MAPEADA e sai 0 limpo) não é falha NENHUMA — o bool
    /// `saiu_limpo` veste o veredito: prazo vencido + saída limpa =
    /// aposenta em SILÊNCIO (a gramática do guard não casa o app_id de
    /// todo mundo, o exit 0 casa — a evidência do dump de 3h50:
    /// 'guard liberado: firefox.desktop morreu sem mapear' com o
    /// firefox vivo e focado na mesa).
    luto: HashMap<String, (Instant, bool)>,
    children: Vec<(std::process::Child, Option<String>)>,
    home: PathBuf,
    uid: u32,
    /// 1.0-109 — O FIO PERSISTENTE (o Arc do BusClient da thread de
    /// fundo: os cliques pedem os verbos POR ELE — fire-and-forget com
    /// o teto de escrita de 500ms da fundação, NUNCA um round-trip
    /// bloqueando a main thread do GTK).
    bus: Option<std::sync::Arc<elite_core::bus::BusClient>>,
    /// 1.0-109 §2.1 — O MENU DE CAMADA (o clique direito veste a camada
    /// Overlay — SEMPRE acima da gaveta top do craft-apps; o popover de
    /// era era FILHO da superfície top da dock e a gaveta que nascia
    /// DEPOIS o cobria inteiro — a evidência do dump 1.0-108).
    menu: craft_tools::MenuCamada,
    /// 1.0-110 T1 — O VIGIA DO PAPEL DOS PINS (gio::FileMonitor/inotify
    /// no diretório do dock-pins: o craft-pin add/rm de FORA veste NO
    /// MESMO evento do arquivo — o tick de 5s segue só para ceifa e
    /// guard, a re-leitura periódica morreu com o vigia).
    pins_watch: Option<gtk4::gio::FileMonitor>,
    /// F5→F33 — O MODO DE EDIÇÃO DA ORDEM (true = um arraste in-process
    /// de pin está aberto: o GestureDrag passou do limiar de 8px,
    /// CLAIMou a sequência e o feedback de inserção veste o alvo
    /// corrente; o release/click de sempre chega calado — o guard do
    /// clique usa o modo como defesa em profundidade). F17 segue lei: a
    /// remontagem que troca a Vec dos pins desarma o modo LIMPO (o
    /// gesto NUNCA sobrevive aos widgets que já não existem — o
    /// SIGABRT de era não tem réu de novo).
    arrasto_ativo: std::cell::Cell<bool>,
    /// F17 — O DENYLIST FALA UMA VEZ (a evidência do dump-total-135:
    /// centenas de linhas do MESMO `'lxqt-policykit-agent' é diálogo de
    /// daemon` — um por evento de janela; o papel não repete a mesma
    /// lição por sessão).
    deny_falou: HashSet<String>,
}

// ── 1.0-110 T1 — A PONTE VIVA DA DOCK (o canal que a glib 0.22 não ───
//      tem — provado NO COMPILADOR: MainContext::channel morreu da
//      glib-rs e o unix_signal_add nunca morou lá. O EFEITO da
//      diretriz é o mesmo: a thread de fundo acorda o main loop SÓ
//      POR MENSAGEM (um glib::idle_add POR quadro — o closure Send
//      carrega a Msg; o corpo corre na MAIN THREAD e lê o estado Rc
//      da thread-local dEle) — ZERO dreno periódico, ZERO wakeup em
//      idle: a dock dorme até o bus/um sinal/um pin falar.
// ─────────────────────────────────────────────────────────────────────
thread_local! {
    static ESTADO_UI: RefCell<Option<Rc<RefCell<State>>>> = const { RefCell::new(None) };
}

/// A ENTREGA (chamada de QUALQUER thread: a Msg Send acorda UM idle
/// no main loop — a aplicação veste o estado Rc no corpo do idle).
fn entrega(msg: Msg) {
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

/// A MÃE dos idles (a build registra o estado UMA vez).
fn registra_estado(st: &Rc<RefCell<State>>) {
    ESTADO_UI.with(|caixa| *caixa.borrow_mut() = Some(st.clone()));
}

/// v165 — O CINTO CONTRA O SPAM DO GLIB/GDK NA DOCK (a evidência do
///      dump-unificado-v164 §1/§8: o `Gdk-WARNING **:
///      gdk_frame_timings_throttling_hint: runtime check failed
///      (self->result != GDK_FRAME_PREPARING)` nascia no papel do rig
///      (craft-dock-rs:1072) — a perícia: a dock NÃO consulta frame
///      timings NENHUM (zero gdk_frame_clock/frame_timings no código);
///      o aviso nasce DENTRO do GTK (gdkframetimings.c:443 — o frame
///      clock da janela layer-shell consultado pelo próprio GDK no
///      caminho do configure/map enquanto o frame ainda está em
///      preparação). Sem API da casa no caminho, a cura honesta é o
///      MESMO cinto da barra (craft-bar-rs cala_o_gdk): a PRIMEIRA voz
///      segue ao papel da casa (o diagnóstico vive — nada é escondido),
///      as REPETIÇÕES são comidas. As duas portas da glib vestem.
fn cala_o_gdk() {
    use std::collections::HashSet;
    use std::sync::Mutex;
    static JA_FALOU: Mutex<Option<HashSet<String>>> = Mutex::new(None);
    fn primeira(chave: &str) -> bool {
        let mut g = JA_FALOU.lock().unwrap_or_else(|e| e.into_inner());
        g.get_or_insert_with(HashSet::new).insert(chave.to_string())
    }
    // (a) o escritor ESTRUTURADO da glib (GDK4 moderno — os campos
    // MESSAGE/GLIB_DOMAIN): a 1ª voz segue pro writer de sempre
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
    // (b) o handler LEGADO (a mensagem sem campos — o Gdk-WARNING do
    // dump vive AQUI): a 1ª voz veste o papel PRÓPRIO da dock, a
    // repetição é silêncio
    glib::log_set_default_handler(move |domain, level, msg| {
        let dom = domain.unwrap_or("");
        if primeira(&format!("{dom}:{msg}")) {
            crate::log(&format!(
                "glib: [{dom}] {level:?}: {msg} (as repetições desta são caladas — o spam do frame clock morre, v165)"
            ));
        }
    });
}

pub fn run() -> i32 {
    // F27 (1.0-147) — O PÂNICO DEIXA DE MORRER CALADO (a evidência do
    // core 20:15:33 do dossiê-v2: SIGABRT com COREFILE present e ZERO
    // linha nova no dock.log — o pânico de produção com panic="abort"
    // (E151) vestia o sinal 6 sem réu no papel). O hook corre ANTES do
    // abort: a localização e a mensagem caem no dock.log NA HORA — o
    // próximo core nasce COM o backtrace da casa escrito no papel
    // (set_hook não impede o abort: ele o DOCUMENTA).
    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        crate::log(&format!(
            "PÂNICO NA DOCK (o abort segue — F27 veste a evidência): {info}"
        ));
        anterior(info);
    }));
    cala_o_gdk();
    arma_rt();
    let app = gtk::Application::new(Some("elite.craft.Dock"), Default::default());
    app.connect_activate(build);
    app.run().get() as i32
}

/// 1.0-94 — A ARMADURA RT (a mesma cura da barra): TODO sinal do
/// intervalo real-time (SIGRTMIN..SIGRTMAX) vira HANDLED no primeiro
/// instante — a disposição padrão do Linux para RT é TERMINAR o
/// processo, e nenhum sinal da casa (ou de fora) derruba mais a dock
/// (a instabilidade visual das trocas de resolução/refresh do rig da
/// 1.0-93 morria na mesma classe: qualquer RT perdido era processo
/// morto renascendo com a pílula da era anterior).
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

/// E106/5 — A VARREDURA FRESCA dos .desktops (com os EXPORTS do
/// Flatpak e o ~/.local do dono, NoDisplay INCLUÍDO — a lei 1.0-104 da
/// identidade dos jogos): devolve as entradas e os DOIS índices (o de
/// chave/comm e o de nome/título). O arranque chama UMA vez; a fixação
/// do sem-nome chama DE NOVO na hora (o .desktop LOCAL gerado precisa
/// entrar no índice NO MESMO clique — nunca podado na 2ª passada).
fn varre_desktops(
    home: &Path,
) -> (
    Vec<icons::DesktopEntry>,
    HashMap<String, usize>,
    HashMap<String, usize>,
) {
    let mut entries = Vec::new();
    for dir in icons::desktop_dirs(home) {
        entries.extend(icons::scan_desktop_dir_todos(&dir));
    }
    let index = icons::desktop_index(&entries);
    let name_index = icons::name_index(&entries);
    (entries, index, name_index)
}

/// E106/5 — A RE-INDEXAÇÃO NA HORA (o par da fixação do sem-nome): o
/// .desktop LOCAL que acabou de nascer entra no índice ANTES do
/// rebuild_pins julgar o pin novo — o estado segue a verdade do disco,
/// nunca a memória do arranque.
fn reindexa_desktops(st: &Rc<RefCell<State>>) {
    let home = st.borrow().home.clone();
    let (entries, index, name_index) = varre_desktops(&home);
    let mut s = st.borrow_mut();
    s.entries = entries;
    s.index = index;
    s.name_index = name_index;
}

fn build(app: &gtk::Application) {
    if !gtk4_layer_shell::is_supported() {
        // o labwc fala layer-shell; se isto aparecer, a sessão mudou.
        // E134: o craft-dock-gui Python foi APOSENTADO — não há fallback;
        // a dock sai com a verdade no papel (o respawn do craft-bars
        // re-tenta em ≤5s; sessão sem layer-shell não é a casa)
        log(&format!(
            "craft-dock-rs {VERSION}: o compositor NÃO fala layer-shell — \
             saindo (a dock da casa É esta; sem fallback por desenho E134)"
        ));
        return;
    }
    // E-auditoria 2026-11-22 (2ª camada da cura): o ApplicationWindow::new
    // do gtk4 0.11 toma &impl IsA<Application> — o Option<&App> do gtk3
    // era a API morta que a resolução abortada do 1º round escondeu.
    let window = gtk::ApplicationWindow::new(app);
    window.set_widget_name("dockwindow");
    // A GEOMETRIA da casa (Python v2.3.4): ancorada SÓ na base — a
    // layer-shell centra no eixo não-ancorado e a superfície TEM o
    // tamanho da pílula (nada de faixa invisível full-width comendo
    // clique ao lado dela). Zona exclusiva AUTOMÁTICA: maximizadas/
    // tileadas respeitam a faixa ("como funciona as outras distros").
    // DIVERGÊNCIA nomeada no cabeçalho: Layer::Top (a ordem deste
    // degrau) em vez do BOTTOM do Python.
    window.init_layer_shell();
    window.set_layer(gtk4_layer_shell::Layer::Top);
    window.set_anchor(gtk4_layer_shell::Edge::Bottom, true);
    window.auto_exclusive_zone_enable();
    // 1.0-105 — O TECLADO NUNCA É DA DOCK (KeyboardMode::None — a ordem
    // do dono: a dock JAMAIS rouba o foco de teclado no primeiro clique;
    // o OnDemand de era roubava o foco da janela real e o primeiro clique
    // só "acordava" a dock — o app abria no SEGUNDO. Os menus da dock
    // são mouse-first e veste o teclado exclusivo a janela PRÓPRIA do
    // menu de camada (1.0-109 §2.1 — a dock em si segue NONE); o contorno
    // :focus/:focus-visible morre no CSS (outline/box-shadow none) e o
    // anel roxo nunca mais acende).
    window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::None);
    window.set_namespace(Some("craft-dock"));

    let pill = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    pill.set_widget_name("dockbox");
    pill.set_margin_bottom(PILL_FLOAT);
    window.set_child(Some(&pill));
    // BLOCO 3 — O OUVIDOR DO MONITOR (a ordem do dono: GdkMonitor/
    // wl_output por EVENTO, zero polling): entra com a pílula já viva —
    // o ouvidor captura a janela e a pílula direto (o State ainda não
    // existe neste ponto).
    ouve_monitores(&window, &pill);

    // E149 — O TEARDOWN SEM ÓRFÃOS MORREU COM O POPOVER (1.0-109 §2.1: o
    // menu de camada é UMA janela TOPLEVEL própria — não é filho de
    // botão nenhum, o 'still has children left: GtkPopoverMenu' de era
    // era o enterro do repack E do EXIT; hoje nada mora pendurado: a
    // janela do menu desce com o processo da dock no mesmo tombamento).

    // o índice de .desktops (com os EXPORTS do Flatpak e as chaves
    // reverse-DNS — o "bazaar" do io.github.kolunmi.Bazaar.desktop)
    // 1.0-104 — A VARREDURA COMPLETA (com NoDisplay: a lei E21 é da
    // GAVETA, não da dock — o steam_app_413150.desktop do jogo Steam
    // NoDisplay entra no índice e a janela aberta veste o ÍCONE de
    // verdade) + O ÍNDICE POR NOME (a rede do título da janela)
    let home = crate::home_dir();
    // F31 — OS GALPÕES DE ÍCONE DO FLATPAK NO IconTheme DO DISPLAY (a
    // lição do dump-150: o has_icon de era não via os exports de
    // flatpak --user — só a busca EM ARQUIVO de baixo os achava; com o
    // environment(5) novo TODO app GTK da sessão vê os galpões, e a
    // dock veste o CINTO: os caminhos entram no tema DO PRÓPRIO
    // display da dock — o has_icon acerta no primeiro degrau, o SVG
    // ganha o tamanho do tema e a máquina de busca da casa segue de
    // rede para o que o tema não cobrir)
    if let Some(disp) = gtk::gdk::Display::default() {
        let tema = gtk::IconTheme::for_display(&disp);
        for galpao in [
            home.join(".local/share/flatpak/exports/share/icons"),
            std::path::PathBuf::from("/var/lib/flatpak/exports/share/icons"),
            home.join(".local/share/icons"),
        ] {
            if galpao.is_dir() {
                tema.add_search_path(&galpao);
            }
        }
    }
    let (entries, index, name_index) = varre_desktops(&home);
    log(&format!(
        "índice de .desktops: {} chave(s) resolvíveis + {} nome(s) de título",
        index.len(),
        name_index.len()
    ));

    // o canal mpsc MORREU INTEIRO na 1.0-110 T1 (a diretriz: o dreno de
    // 50ms acordava a dock 20 vezes por segundo para ver se o fio falou
    // — a entrega é AGORA um idle POR quadro na ponte viva: a thread de
    // fundo fala e a main thread acorda NO MESMO instante; sem nada a
    // dizer, a dock DORME). O fio do bus.sock segue DONO de um BusClient
    // persistente (reconexão 5→20→100ms E135) e o CANO dos sinais tem
    // leitora própria (self-pipe → entrega por mensagem).
    std::thread::spawn(move || bg_reader(bus_sock()));
    // a leitora do CANO dos sinais (self-pipe: o handler cru escreve 1
    // byte; a leitora dorme no read(2) e entrega o veredito do atomic
    // POR MENSAGEM — W-S-d toggle · SIGUSR2 reload dos pins)
    arma_cano_sinais();

    let st = Rc::new(RefCell::new(State {
        window,
        pill,
        shown: true,
        pins: Vec::new(),
        dyns: HashMap::new(),
        raws: HashMap::new(),
        entries,
        index,
        name_index,
        pin_ids: HashSet::new(),
        pins_txt: String::new(),
        snap: sock::Snapshot::default(),
        tl_alive: false,
        // 1.0-100 — a mesa inicial é a 1 (o labwc nasce na primeira;
        // o primeiro Workspace do bus corrige na hora)
        mesa: 1,
        mesas_total: 1,
        last_act: HashMap::new(),
        launching: HashMap::new(),
        // E195 T4 — o GUARD FALA UMA VEZ POR VOO (a prova do dock.log:
        // 12x a mesma frase de 'lançamento em voo' — o papel não é spam)
        launching_falou: std::collections::HashSet::new(),
        // F20 — o LUTO DO LANÇADOR (a graça E101 de 3s — o juízo do tick)
        luto: HashMap::new(),
        bus: None,
        menu: craft_tools::MenuCamada::novo("craft-dock-menu"),
        children: Vec::new(),
        pins_chave: String::new(),
        pin_misses: HashMap::new(),
        home,
        uid: procapp::current_uid(),
        pins_watch: None,
        // F33 — O MODO DO ARRASTE IN-PROCESS (true = o GestureDrag de um
        // pin passou do limiar de 8px e segurou a sequência; o release/
        // click de era chega calado e o guard do clique usa isto como
        // defesa em profundidade)
        arrasto_ativo: std::cell::Cell::new(false),
        deny_falou: HashSet::new(),
    }));
    // v178 — A PONTE REGISTRA A MÃE DOS IDLES DE VERDADE (a perícia do
    // pacote-auditoria-178: a linha abaixo NUNCA existiu no corpo — o
    // comentário de era JURAVA o registro e o ESTADO_UI seguia None para
    // sempre; TODO entrega() da dock (Snapshot do bus, Workspace, Ack,
    // FechaOverlays, IconReady, Sinal do cano) caía no `if let Some(st)`
    // MORTO do idle e morria em silêncio. A prova do rig: o dock.log
    // inteiro sem UMA linha do fio (zero 'dinâmico entrou', zero
    // 'toplevel:', zero 'menu da dock desceu pelo fecho cruzado') com o
    // daemon reportando 'bus: 3 janela(s)' ao lado — pins renderizados,
    // pontinho/separador/app aberto JAMAIS nascendo, o W-S-d morto e o
    // menu de contexto que não descia no Alt+Tab. A BARRA sempre chamou
    // o registra_estado dela (o espelho da prova: os logs dela FALAM) —
    // a dock esqueceu no meio do caminho e a v177 remendou o CSS do
    // pontinho sem tocar no réu. UM registro, TODO o fio volta a vestir.)
    registra_estado(&st);

    // v168 — O ROLAMENTO DA MESA NO FUNDO DA PÍLULA (a evidência do
    // dump-v167-completo §dock: "acionar/trocar áreas de trabalho pela
    // dock não faz absolutamente nada" — literal: NENHUMA superfície
    // da casa pedia DeskSet/DeskStep, o verbo vivia só no CLI). O
    // scroll NO FUNDO da pílula (os vãos entre os ícones e o respiro
    // das bordas — o ícone tem o SEU anel de janelas com Stop próprio)
    // pede o DeskStep do daemon: o ext_workspace_manager_v1 veste a
    // troca REAL, a direção é a MESMA do scroll do desktop no rc.xml
    // (para cima = mesa anterior, para baixo = próxima) e o Workspace
    // do bus re-veste as bolinhas no mesmo instante. Sem fio do daemon
    // o gesto cala (o juiz do tl_alive de sempre).
    {
        // a pílula vem do STATE (o local `pill` já foi MOVIDO para dentro
        // dele — e o st_mesa do closure é do closure: o borrow do Rc
        // movido era o E0382 da primeira bateria da CI)
        let pill_mesa = st.borrow().pill.clone();
        let st_mesa = st.clone();
        let roda_mesa = gtk::EventControllerScroll::new(
            gtk::EventControllerScrollFlags::VERTICAL,
        );
        roda_mesa.connect_scroll(move |_r, _dx, dy| {
            if dy.abs() < 0.5 || !st_mesa.borrow().tl_alive {
                return glib::Propagation::Stop;
            }
            fecha_overlays_cruzados(&st_mesa);
            let (atual, total) = {
                let s = st_mesa.borrow();
                (s.mesa, s.mesas_total)
            };
            let dir = if dy < 0.0 { "left" } else { "right" };
            if pede_verbo(&st_mesa, elite_core::BusReq::DeskStep { dir: dir.to_string() }) {
                log(&format!(
                    "scroll da pílula: mesa {dir} (atual {atual} de {total}) — o DeskStep no fio persistente"
                ));
            }
            glib::Propagation::Stop
        });
        pill_mesa.add_controller(roda_mesa);
    }

    // 1.0-109 §2.1 — O CLIQUE FORA QUE NÃO É ENGOLIDO: o press em
    // QUALQUER filho da dock fecha o menu ANTES do ícone agir — o
    // gesto mora na JANELA em fase de CAPTURA (vê o press primeiro, de
    // cima para baixo) e NUNCA reclama a sequência: o botão embaixo
    // recebe o MESMO evento (o clique destinado ao ícone passa DIRETO,
    // o menu desce no MESMO instante — o 1º clique engolido pelo grab
    // do popover de era morre aqui).
    {
        let st_clica = st.clone();
        let gesto_fora = gtk::GestureClick::new();
        gesto_fora.set_button(0);
        gesto_fora.set_propagation_phase(gtk::PropagationPhase::Capture);
        gesto_fora.connect_pressed(move |_g, _n, _x, _y| {
            if st_clica.borrow().menu.aberto() {
                st_clica.borrow().menu.fecha();
                log("menu da dock desceu pelo clique na mãe (o clique do ícone segue — nada é engolido)");
            }
        });
        let janela = st.borrow().window.clone();
        janela.add_controller(gesto_fora);
    }

    // F33 (1.0-153) — O RASTREADOR MOTION DA PÍLULA SEGUE MORTO (a lição
    // F32/F17 de sempre): o arraste in-process é o GestureDrag de CADA
    // pin — o drag-update chega à ORIGEM pelo grab implícito do GTK (a
    // entrega da sequência prende-se ao widget da prensa: TODO o
    // movimento entre a prensa e o soltar mora no gesto do botão
    // puxado, mesmo com o ponteiro sobre os irmãos), o juízo do alvo é
    // o alvo_do_arraste PURO do main.rs e o drag-end/cancel entregam o
    // FIM SEMPRE (o leave fantasma de pulso eterno que a F28 remendava
    // não tem onde nascer: soltar fora da pílula é o fim com o estado
    // desarmado, zero estado preso).

    // os sinais da casa (W-S-d toggle · reload dos pins)
    unsafe {
        // (E143-corrige: o lint function_casts — o salto via ponteiro é o
        // caminho canônico do novo rustc)
        libc::signal(SIGUSR1, on_signal as *const () as libc::sighandler_t);
        libc::signal(SIGUSR2, on_signal as *const () as libc::sighandler_t);
    }

    rebuild_pins(&st);
    // 1.0-110 T1 — O VIGIA DO PAPEL DOS PINS (gio::FileMonitor/inotify):
    // o craft-pin add/rm de FORA veste NO MESMO evento do arquivo (a
    // escrita é tmp+rename NO MESMO dir — o vigia mora no DIRETÓRIO e
    // filtra o nome do papel; o evento de burst vira UM rebuild com a
    // geração trailing de 150ms). O tick de 5s segue VIVO só para
    // ceifa/guard (a diretriz: a re-leitura periódica dos pins morre
    // com o vigia).
    arma_vigia_pins(&st);
    load_css();
    st.borrow().window.set_visible(true);

    log(&format!(
        "craft-dock-rs {VERSION} iniciada: {} pin(s) · bus.sock (BusClient \
         persistente com reconexão 5→20→100ms E135 + Windows por push + \
         verbos Req/Ack no mesmo fio · tick de segurança de 5s para \
         ceifa/guard/pins) · cadeia de \
         ícones E130/E132 ON (Flatpak reverse-DNS + Gear Lever + cache + \
         .DirIcon + extração em thread) · Layer::Top com teclado NUNCA \
         da dock (KeyboardMode::None — 1.0-105) · o MENU do direito na \
         camada Overlay (1.0-109 §2.1 — SEMPRE acima da gaveta, o clique \
         fora o desce SEM engolir o clique do ícone) · o ESCOPO HONESTO \
         mora no cabeçalho deste arquivo",
        st.borrow().pins.len(),
    ));

    // o dreno de 50ms MORREU COM O CANAL (1.0-110 T1: a entrega é um
    // idle por quadro na ponte — zero cadência acordando a dock);
    // o tick de 5s SEGUE VIVO (segurança — o push do bus domina a
    // latência do snapshot; aqui mora AGORA SÓ a ceifa dos filhos e o
    // guard dos lançamentos: o reload dos pins é do VIGIA do arquivo)
    {
        let st = st.clone();
        glib::timeout_add_seconds_local(TICK_S as u32, move || {
            poll_tick(&st);
            glib::ControlFlow::Continue
        });
    }
}

// ── a THREAD DE FUNDO — a dona do bus.sock ─────────────────────

/// A assinatura do bus.sock (2.0 — o fio vivo do elite-daemon): o
/// BusClient da fundação conecta, se apresenta ("craft-dock-rs") e lê
/// quadros PARA SEMPRE com a reconexão honesta 5→20→100ms E135
/// EMBUTIDA — o daemon renasce, a dock reaparece; o Hello novo arranca
/// as boas-vindas com o snapshot inteiro. Cada `Windows` publicado é
/// push de latência ~0; o snapshot NÃO tem tick nenhum (o tick de 5s
/// VIVO mora no poll_tick: ceifa dos filhos e guard — o reload dos
/// pins é do VIGIA do arquivo, 1.0-110 T1). NUNCA toca GTK: tudo pela
/// PONTE (um idle por quadro). Morreu o fio? O próximo giro reconecta
/// — a dock NUNCA depende dele (a lei v2.10.3).
fn bg_reader(sock_path: PathBuf) {
    loop {
        if let Some((cli, rx)) = elite_core::bus::BusClient::connect(&sock_path, "craft-dock-rs") {
            // 1.0-109 — O FIO PERSISTENTE NASCE: a UI guarda o Arc e os
            // VERBOS dos cliques viajam POR ELE (a conexão ÚNICA da dock
            // — o `bus.cliente 3..7` do dump era um ToplevelClient novo
            // POR CLIQUE; o BusClient da fundação RECONECTA sozinho quando
            // o daemon renasce: a mesma conexão para sempre)
            entrega(Msg::Bus(std::sync::Arc::clone(&cli)));
            for msg in rx {
                match msg {
                    elite_core::BusMsg::Windows { windows } => {
                        let snap = sock::de_bus_windows(&windows);
                        entrega(Msg::Snapshot(Some(snap)));
                    }
                    // 1.0-109 — o eco do verbo chega pelo MESMO fio: a UI
                    // nomeia o resultado no papel (o clique NUNCA esperou)
                    elite_core::BusMsg::Ack { ok, .. } => {
                        entrega(Msg::Ack { ok });
                    }
                    // 1.0-100 — A MESA CORRENTE (audit 99 §4): o sync do
                    // rc.xml publica Workspace — a dock re-julga a MESA
                    // CORRENTE no idle seguinte (classes, nunca remontagem)
                    elite_core::BusMsg::Workspace(w) => {
                        entrega(Msg::Mesa(w.current, w.count));
                    }
                    // F20 — O GERENCIADOR CENTRAL DE OVERLAYS NO FIO:
                    // outra superfície abriu overlay prioritário (menu de
                    // sessão/agenda/popover da top bar) ou lançou janela
                    // externa — o menu de contexto da dock desce no idle
                    // seguinte (o autor da mensagem já se excluiu no fio:
                    // ninguém fecha o que ACABOU de abrir)
                    elite_core::BusMsg::FechaOverlays { who, .. }
                        if who != "craft-dock-rs" => {
                            entrega(Msg::FechaOverlays);
                        }
                    _ => {} // os estados dos outros domínios não são da dock
                }
            }
        }
        // daemon ausente: o backoff de 100ms do BusClient já segurou a
        // pressão; aqui um respiro maior evita a fila de reconexões
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// 1.0-110 T1 — OS SINAIS PELO CANO (self-pipe): o handler cru guarda o
/// veredito no atomic E escreve 1 byte no pipe; a leitora dedicada dorme
/// no read(2) e entrega o sinal POR MENSAGEM na ponte — zero dreno de
/// 50ms acordando a dock em idle (o drain morreu com o canal mpsc).
fn arma_cano_sinais() {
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
                if sig != 0 {
                    entrega(Msg::Sinal(sig));
                }
            }
        })
        .ok();
}

/// o CANO DE ESCRITA dos sinais (o handler cru escreve 1 byte por sinal).
static CANO_W: AtomicI32 = AtomicI32::new(-1);

/// 1.0-110 T1 — O VIGIA DO PAPEL DOS PINS (gio::FileMonitor no DIRETÓRIO
/// do dock-pins: a escrita da casa é tmp+rename NO MESMO dir — o vigia
/// filtra o NOME do papel e o burst de eventos vira UM rebuild com a
/// geração trailing de 150ms; o tick de 5s segue só para ceifa/guard).
fn arma_vigia_pins(st: &Rc<RefCell<State>>) {
    let caminho = pins_path();
    let Some(dir) = caminho.parent() else { return };
    let Some(pasta) = gtk4::gio::File::for_path(dir)
        .monitor_directory(gtk4::gio::FileMonitorFlags::NONE, gtk4::gio::Cancellable::NONE)
        .ok()
    else {
        log("pins: o vigia do diretório não nasceu — o tick de segurança cobre (honesto)");
        return;
    };
    let nome = caminho
        .file_name()
        .and_then(|n| n.to_str().map(str::to_string))
        .unwrap_or_else(|| "dock-pins".to_string());
    let st = st.clone();
    let st_cb = st.clone();
    // a geração trailing: cada evento REARMA a janela de 150ms (a
    // última janela veste — as velhas calam; o burst inteiro é UM rebuild)
    let geracao = Rc::new(std::cell::Cell::new(0u64));
    let geracao_cb = geracao.clone();
    pasta.connect_changed(move |_m, arquivo, _outro, evento| {
        let da_vez = matches!(
            evento,
            gtk4::gio::FileMonitorEvent::Created
                | gtk4::gio::FileMonitorEvent::Moved
                | gtk4::gio::FileMonitorEvent::Changed
                | gtk4::gio::FileMonitorEvent::ChangesDoneHint
                | gtk4::gio::FileMonitorEvent::Deleted
        ) && arquivo
            .basename()
            .is_some_and(|b| b.to_string_lossy() == nome);
        if !da_vez {
            return; // evento do vizinho: o vigia é do papel dos pins só
        }
        geracao_cb.set(geracao_cb.get().wrapping_add(1));
        let minha = geracao_cb.get();
        // o clone do Rc atravessa o move do timer (o outer é Fn: os
        // clones nascem DENTRO do giro, nunca movidos do capturado)
        let geracao = geracao_cb.clone();
        let st = st_cb.clone();
        glib::timeout_add_local_once(Duration::from_millis(150), move || {
            if geracao.get() != minha {
                return; // a janela velha: o último evento veste (trailing)
            }
            log("pins: o papel mudou no disco — o vigia re-veste NA HORA (inotify, sem tick)");
            rebuild_pins(&st);
        });
    });
    st.borrow_mut().pins_watch = Some(pasta);
}

/// A APLICAÇÃO (a PONTE chama na main thread: uma mensagem vira widget —
/// o corpo do antigo drena de 50ms, acordado AGORA só por mensagem).
fn aplica(st: &Rc<RefCell<State>>, msg: Msg) {
    match msg {
        Msg::Snapshot(opt) => {
            let mut s = st.borrow_mut();
            apply_snapshot(&mut s, opt);
            // F23 (1.0-143) — O MAPA VALE NO PUSH (a evidência do dump-141:
            // 'guard em luto: foot.desktop morreu sem mapear' FALSO — o
            // foot mapeia em <300ms e o julgamento de era esperava o
            // TICK de 5s; hoje TODO quadro do bus aposenta o guard da
            // chave que mapeou NO MESMO idle do evento, o luto só julga
            // quem NÃO mapeou até o prazo de verdade)
            retira_mapeados_no_push(&mut s);
            update_indicators(&s);
            drop(s); // (o sync_dynamic pede o estado emprestado DE NOVO)
            sync_dynamic(st);
            // E135/E151 — O FLUSH SÍNCRONO UNIVERSAL no fim de TODA
            // rodada de evento (o recálculo real da superfície mora na
            // função única flush_superficie): TODO evento de janela
            // (Closed · Minimize · Maximize · abertura) vale no frame
            // corrente INDEPENDENTE de o conjunto ter mudado
            recalcula_superficie(st);
        }
        Msg::Bus(cli) => {
            // 1.0-109 — o fio persistente vestiu a UI: os cliques
            // daqui em diante falam por ELE (uma conexão só)
            st.borrow_mut().bus = Some(cli);
        }
        Msg::Ack { ok } => {
            log(if ok {
                "verbo ecoado pelo daemon (ok — o fio persistente falou)"
            } else {
                "verbo RECUSADO pelo daemon (o id não casa com janela viva — o snapshot corrige no frame seguinte)"
            });
        }
        Msg::IconReady { key, path } => {
            // o botão vivo ganha a cara nova (idle = main thread)
            let s = st.borrow();
            if let Some(row) = s.raws.get(&key) {
                set_icon_file(&row.image, &path);
                log(&format!(
                    "raw ícone: '{key}' EXTRAÍDO em thread para o cache ({})",
                    path.display()
                ));
            }
        }
        Msg::Mesa(n, total) => {
            let mudou = {
                let mut s = st.borrow_mut();
                let novo = n.max(1);
                let mudou = s.mesa != novo;
                s.mesa = novo;
                s.mesas_total = total.max(1);
                mudou
            };
            update_indicators(&st.borrow());
            // E198 T5 — O RESSYNC SÓ NA MUDANÇA REAL DA MESA (a lição
            // da run 8cf3bb1 flagrou em carne: pedir o quadro em TODA
            // publicação de Workspace era o LOOP PERFEITO — o
            // boas_vindas responde com Workspace DE NOVO, a dock pedia
            // de novo, e cada volta abria UMA CONEXÃO de sessão nova
            // (a tempestade de NameOwnerChanged acordava nucleo, zbus e
            // async-io: 79% de CPU 'em idle'). O GUARD da mudança corta
            // o ciclo: o resync veste na volta REAL da mesa (2/3/4 → 1
            // — o brave-origin órfão da bancada), o eco de sempre
            // (Workspace do mesmo valor, foco comum, boas-vindas) é
            // SILÊNCIO; o diff-guard do sync_dynamic segue comendo o
            // conjunto igual = zero remontagem)
            if mudou {
                pede_verbo(st, elite_core::BusReq::Snapshot);
            }
        }
        Msg::Sinal(sig) => {
            // 1.0-110 T1 — o veredito do CANO (o handler cru guardou o
            // sinal no atomic e a leitora entregou por mensagem)
            match sig {
                SIGUSR1 => {
                    let mut s = st.borrow_mut();
                    if s.shown {
                        s.window.set_visible(false);
                        s.shown = false;
                        log("toggle: dock escondida (W-S-d)");
                    } else {
                        s.window.set_visible(true);
                        s.shown = true;
                        log("toggle: dock visível (W-S-d)");
                    }
                }
                // v178 (o fechamento da auditoria-178): o USR2 relê os
                // pins E A PELE — a promessa do dock.css do skel («relê
                // no SIGUSR2») era só comentário de 1.0-104; o dono edita
                // o override e o vestiuário troca NO MESMO sinal (o
                // provedor antigo sai do display — o cascade fica limpo)
                SIGUSR2 => {
                    rebuild_pins(st);
                    load_css();
                    log("SIGUSR2: pins e pele recarregados (o dock.css do dono veste sem renascer a dock)");
                }
                _ => {}
            }
        }
        // F20 — O FECHO CRUZADO DO BUS: outra superfície abriu overlay
        // prioritário (menu de sessão/agenda/popover da top bar) ou
        // lançou janela externa — o menu de contexto da dock desce NO
        // MESMO idle (a hierarquia rígida: o degrau de cima manda)
        Msg::FechaOverlays => {
            let algum = {
                let s = st.borrow();
                let a = s.menu.aberto();
                if a {
                    s.menu.fecha();
                }
                a
            };
            if algum {
                log("menu da dock desceu pelo fecho cruzado do bus (F20 — outra superfície assumiu o palco)");
            }
        }
    }
}

/// F23 (1.0-143) — O MAPA VALE NO PUSH: o quadro FRESCO do bus (o
///      evento de janela do compositor retransmitido pelo daemon) aposenta
///      o guard de qualquer chave que mapeou, NO MESMO idle do evento — o
///      app rápido (o foot de sempre) mapeia em <300ms e o julgamento de
///      era esperava o TICK de 5s com o prazo do luto vencido NO MEIO; o
///      'morreu sem mapear' de era era FALSO na cara do dono. O luto
///      segue de rede de sempre: quem NÃO mapeou nem no push nem no
///      prazo é o falhou de verdade — o log honesto veste só nele.
fn retira_mapeados_no_push(s: &mut State) {
    if (s.launching.is_empty() && s.luto.is_empty()) || s.snap.windows.is_empty() {
        return;
    }
    let mapeados: Vec<String> = s
        .launching
        .keys()
        .chain(s.luto.keys())
        .filter(|k| sock::key_mapped(&s.snap, k))
        .cloned()
        .collect();
    for k in mapeados {
        let no_luto = s.luto.remove(&k).is_some();
        s.launching.remove(&k);
        s.launching_falou.remove(&k);
        if no_luto {
            log(&format!(
                "guard aposentado: {k} mapeou NO PUSH (F23 — o quadro do evento aposenta antes do tick; o falso 'morreu sem mapear' do app rápido morre)"
            ));
        }
    }
}

/// E134 — A SINCRONIZAÇÃO IMEDIATA COM O SNAPSHOT REAL: a graça do
/// vazio E71 (o LIST vazio segurado 2 rodadas) e a graça do snapshot
/// morto (o miss segurado 2) foram APOSENTADAS pela ordem do dono
/// (dump 1.0-80): o indicador de app ficava PRESO quando janelas
/// transitórias fechavam — o botão seguia "aberto" depois do fecho
/// porque a dock segurava o snapshot velho POR DESENHO. O snapshot do
/// bus é a FONTE: o que ele diz É o estado, na hora — janela que
/// fechou, indicador que apaga no mesmo frame do evento (o bus entrega
/// o Windows fresco com latência ~0). Fio morto = sessão sem janelas
/// conhecidas: indicadores apagados, tl_alive falso (a dock segue
/// VIVA — o respawn do craft-bars a devolve ao ar em ≤5s).
fn apply_snapshot(s: &mut State, opt: Option<sock::Snapshot>) {
    match opt {
        Some(snap) => {
            if snap.windows.is_empty() && !s.snap.windows.is_empty() {
                log("toplevel: LIST vazio — snapshot zerado NA HORA (o fecho de janela vale no frame do evento, sem graça)");
            }
            s.snap = snap;
            s.tl_alive = true;
        }
        None => {
            if s.tl_alive && !s.snap.windows.is_empty() {
                log("toplevel: LIST falhou — snapshot zerado (o transporte morto não segura indicador)");
            }
            s.snap = sock::Snapshot::default();
            s.tl_alive = false;
        }
    }
}

/// O TICK de 5s (segurança — o push do bus domina a latência do
/// snapshot; aqui mora a ceifa dos filhos e o guard dos lançamentos:
/// o reload dos pins é do VIGIA do arquivo desde a 1.0-110 T1 — a
/// re-leitura periódica morreu por desenho da diretriz).
fn poll_tick(st: &Rc<RefCell<State>>) {
    {
        let mut s = st.borrow_mut();
        reap_children(&mut s);
        // v165 — A QUEDA DO FIO É ESTADO (a evidência do
        // dump-unificado-v164 §2: o daemon morto deixava a dock com os
        // ícones CONGELADOS no último quadro — o canal da UI nunca
        // fecha porque a thread leitora reconecta para sempre). O tick
        // lê o `vivo()` do BusClient: fio caído zera o snapshot e apaga
        // os indicadores (tl_alive=false — o congelado nunca mais passa
        // por vivo); a reconexão traz o quadro de boas-vindas na hora
        // (o daemon responde o Hello com o snapshot inteiro)
        if s.tl_alive {
            let fio_caiu = s.bus.as_ref().is_some_and(|cli| !cli.vivo());
            if fio_caiu {
                log("o fio do bus CAIU — indicadores apagados até o daemon voltar (a reconexão traz o quadro novo na hora)");
                apply_snapshot(&mut s, None);
                retira_mapeados_no_push(&mut s);
                update_indicators(&s);
            }
        }
        // E88 — o MAP libera o guard: a janela APARECEU = o vão acabou
        if !s.launching.is_empty() && !s.snap.windows.is_empty() {
            let mapped: Vec<String> = s
                .launching
                .keys()
                .filter(|k| sock::key_mapped(&s.snap, k))
                .cloned()
                .collect();
            for k in mapped {
                s.launching.remove(&k);
                s.luto.remove(&k); // F20 — o luto morre com o mapa (sem log dobrado)
                log(&format!("guard aposentado: {k} mapeou — clique é foco imediato"));
            }
        }
        // E71 — os lançamentos em voo EXPIRAM (8s): mapeou ou falhou,
        // o guard se aposenta e o estado não acumula chave morta.
        let now = Instant::now();
        s.launching
            .retain(|_k, t| now.duration_since(*t).as_secs_f64() < GUARD_S);
        // F20 — O JULGAMENTO DO LUTO (a graça E101 de 3s): o lançador
        // morreu sem mapear e a chave aguardava — mapeou no prazo = o
        // guard aposenta em SILÊNCIO (o falso 'morreu sem mapear' de
        // era morre); venceu o prazo = o libera com o log de sempre,
        // AGORA honesto (nenhuma janela nasceu: o lançamento falhou
        // de verdade). O toggle/minimização de janela JÁ MAPEADA nunca
        // chega aqui (o clique de janela viva é pede_verbo, sem spawn
        // — o luto distingue o LANÇAMENTO novo do toggle de sempre).
        if !s.luto.is_empty() {
            let agora = Instant::now();
            let prontos: Vec<String> = s
                .luto
                .iter()
                .filter(|(k, (prazo, _))| agora >= *prazo || sock::key_mapped(&s.snap, k))
                .map(|(k, _)| (*k).clone())
                .collect();
            for k in prontos {
                let saiu_limpo = s.luto.remove(&k).map(|(_, l)| l).unwrap_or(false);
                if sock::key_mapped(&s.snap, &k) {
                    s.launching.remove(&k);
                    s.launching_falou.remove(&k);
                    log(&format!(
                        "guard aposentado: {k} mapeou NO LUTO E101 (o lançador morreu e a janela nasceu depois — o falso 'morreu sem mapear' de era morre)"
                    ));
                } else if saiu_limpo {
                    // F29 — O LUTO LIMPO APOSENTA EM SILÊNCIO: o lançador
                    // saiu 0 (o single-instance que delegou para a janela
                    // viva — a gramática do app_id não casa todo mundo, o
                    // rc=0 casa); sem log de falha (a evidência do dump
                    // de 3h50: o falso 'morreu sem mapear' com o firefox
                    // focado na mesa — o ruído morre aqui)
                    s.launching.remove(&k);
                    s.launching_falou.remove(&k);
                } else {
                    s.launching.remove(&k);
                    s.launching_falou.remove(&k);
                    log(&format!(
                        "guard liberado: {k} morreu sem mapear (E88 + luto E101 de 3s vencido, rc≠0 — nenhuma janela nasceu, o log é honesto agora)"
                    ));
                }
            }
        }
    }
    // 1.0-110 T1 — O RELOAD PERIÓDICO DOS PINS MORREU COM O VIGIA: o
    // craft-pin add/rm acorda o FileMonitor do diretório NO MESMO
    // evento do arquivo (inotify) — o tick segue só para ceifa/guard.
}

/// A ceifa dos zumbis (v2.10.3): todo app lançado pela dock é filho
/// DELA; saído sem colheita vira zumbi com comm vivo no /proc — o
/// indicador "continuava" depois do fecho. E88: a morte sem mapear
/// entra em LUTO (F20 — a graça de 3s da E101 enfim PORTADA): o
/// lançador daemonizado morre rc=0 e a janela mapeia DEPOIS — o
/// 'morreu sem mapear' de era era falso positivo na cara do dono e
/// liberava o guard cedo demais; o TICK julga o luto (mapeou no
/// prazo = aposenta em silêncio; venceu = libera com o log de sempre,
/// AGORA honesto — a LIST fresca na morte cobre a corrida vencida).
fn reap_children(s: &mut State) {
    let mut vivos = Vec::new();
    for (mut child, key) in s.children.drain(..) {
        match child.try_wait() {
            Ok(Some(status)) => {
                // F29 — O EXIT STATUS (a evidência do dump de 3h50: o
                // lançador single-instance sai 0 LIMPO delegando para a
                // janela viva — rc=0 nunca é 'morreu', é FEZ O TRABALHO)
                let saiu_limpo = status.success();
                if let Some(k) = &key {
                    // E101 (1) → 1.0-109 — A LIST FRESCA É O PUSH (o
                    // snapshot do Estado é sempre o ÚLTIMO quadro do
                    // compositor por EVENTO — a conexão de CLIQUE de era
                    // morreu com o with_client: a ceifa NUNCA abre fio
                    // nem espera IPC na main thread)
                    let mapped = sock::key_mapped(&s.snap, k);
                    if mapped {
                        log(&format!(
                            "guard aposentado: {k} mapeou (o push da morte do \
                             lançador) — clique é foco imediato"
                        ));
                        continue; // (o guard segue — o MAP do tick aposenta)
                    }
                    // F20 — O LUTO NO LUGAR DO LOG IMEDIATO (a graça E101
                    // de 3s que faltava): o lançador daemonizado morre
                    // rc=0 e a janela mapeia DEPOIS dele — o 'morreu sem
                    // mapear' de era era FALSO na maioria das vezes e
                    // liberava o guard cedo demais (o clique seguinte
                    // abria a SEGUNDA instância). A chave entra em LUTO:
                    // o tick julga — mapeou no prazo = aposenta em
                    // silêncio; venceu = o log de sempre, AGORA honesto.
                    // O GUARD SEGURA (a chave segue em launching — o
                    // clique durante o luto é o de sempre, foco quando a
                    // janela nascer).
                    s.luto.insert(
                        k.clone(),
                        (Instant::now() + Duration::from_secs(3), saiu_limpo),
                    );
                    if saiu_limpo {
                        // F29 — o luto limpo é SILENTE (o rc=0 do
                        // single-instance não é notícia: a janela já está
                        // na mesa ou nasce pelo caminho dele — o prazo
                        // apenas confere; o ruído de era morre)
                    } else {
                        log(&format!(
                            "guard em luto: {k} — o lançador morreu SUJO (rc≠0); a graça E101 de 3s julga (mapeou = aposenta, venceu = libera honesto)"
                        ));
                    }
                }
            }
            _ => vivos.push((child, key)),
        }
    }
    s.children = vivos;
}

// ── os PINS e a pílula ────────────────────────────────────────────────

/// E139 — A OPERAÇÃO NO PAPEL (dock-pins): o que a dock escreve quando o
/// juízo manda. Atualiza troca o id da linha (o hint da 2ª coluna e
/// qualquer comentário de cauda SOBREVIVEM); Remove poda a linha morta.
enum PodaOp {
    Atualiza { de: String, para: String },
    Remove(String),
}

/// E139 — A ESCRITA ATÔMICA DO dock-pins com RE-LEITURA NA HORA: o papel
/// é lido DE NOVO dentro da operação — o unpin do craft-pin que chegou
/// enquanto a dock julgava é respeitado NA HORA (a operação corre sobre
/// o conteúdo FRESCO; linha que o dono já tirou não é ressuscitada).
/// tmp+rename no MESMO dir: o corte de luz nunca deixa o arquivo pela
/// metade. Devolve true se o papel mudou.
fn pins_aplica(op: &PodaOp) -> bool {
    let path = pins_path();
    let Ok(txt) = std::fs::read_to_string(&path) else {
        return false;
    };
    let (alvo, nova): (&str, Option<&str>) = match op {
        PodaOp::Atualiza { de, para } => (de, Some(para)),
        PodaOp::Remove(id) => (id, None),
    };
    let mut out = String::new();
    let mut achou = false;
    for linha in txt.lines() {
        let t = linha.trim();
        let primeira = t.split_whitespace().next().unwrap_or("");
        if primeira == alvo {
            achou = true;
            // o resto da linha (o hint na 2ª coluna, comentário de cauda)
            // — a linha morta morre (o None da era era um braço vazio)
            if let Some(para) = nova {
                let resto = t.strip_prefix(primeira).unwrap_or("");
                out.push_str(para);
                out.push_str(resto);
                out.push('\n');
            }
            continue;
        }
        out.push_str(linha);
        out.push('\n');
    }
    if !achou {
        return false; // o unpin do dono chegou antes — nada a reescrever
    }
    // F28 — o MESMO write_atomic da fundação (fsync + guarda de
    // sequência — o unpin e o reordena vestem a MESMA lei de escrita)
    elite_core::persist::write_atomic(&path, out.as_bytes()).is_ok()
}

/// Os PINS: re-lê o dock-pins (1 desktop-id por linha, 2ª coluna =
/// hint de app_id, '#' é comentário), resolve cada id pela ESCADA ÚNICA
/// (icons::resolve_pin — a MESMA régua que julga a poda) e cria os
/// botões NA ORDEM DO ARQUIVO.
///
/// E139 — A DOCK QUE CURA OS PRÓPRIOS PINS: o id que a escada resolveu
/// com o ARQUIVO REAL (variação de caixa ou de prefixo do Gear Lever) é
/// ATUALIZADO no papel (tmp+rename com re-leitura fresca) e MANTÉM —
/// nunca podado. O id que NÃO resolve em DUAS passadas seguidas é
/// PODADO (o .desktop não existe em nenhum dir XDG — o loop do "pin
/// ignorado (desktop inexistente)" morre por desenho). A remontagem é
/// DIFF-GUARD: só quando o conjunto resolvido muda (zero recriação por
/// tick — a lei v2.10.0).
fn rebuild_pins(st: &Rc<RefCell<State>>) {
    // F31 — A AUTOLIMPEZA DE PAPEL ANTES DA LEITURA (a lição do dump-150:
    // o fóssil do launcher-helper atravessava TODOS os boots — a leitura
    // pulava a linha mas a PODA de E139/F24 só julgava quem entrou na
    // lista; a duplicata vestia DOIS botões). A poda roda em TODA
    // remontagem (arranque · vigia · fixar/desafixar): escrita ATÔMICA
    // de sempre, UM réu por linha de voz no dock.log, segunda passada
    // no-op de lei (None no papel limpo)
    if let Ok(txt) = std::fs::read_to_string(pins_path()) {
        if let Some((limpo, reus)) = crate::poda_fosseis_pins(&txt) {
            if elite_core::persist::write_atomic(&pins_path(), limpo.as_bytes()).is_ok() {
                for reu in &reus {
                    log(&format!("pins: fóssil de papel podado — {reu} (F31)"));
                }
                log(&format!(
                    "pins: a autolimpeza ceifou {} linha(s) e vestiu o papel limpo (F31 — escrita atômica)",
                    reus.len()
                ));
            }
        }
    }
    let mut resolved: Vec<(icons::DesktopEntry, String)> = Vec::new();
    let mut ops: Vec<PodaOp> = Vec::new();
    let mut falhas_hint: Vec<(String, String)> = Vec::new();
    {
        let s = st.borrow();
        for pin in read_pins(&pins_path()) {
            let hit = icons::resolve_pin(&s.index, &s.entries, &pin.desktop_id).cloned();
            match hit {
                Some(e) => {
                    if e.id != pin.desktop_id {
                        // a escada achou o ARQUIVO REAL: atualiza e mantém
                        log(&format!(
                            "pin resolvido pela escada: {} → {} (atualizado no papel, mantido — E139)",
                            pin.desktop_id, e.id
                        ));
                        ops.push(PodaOp::Atualiza {
                            de: pin.desktop_id.clone(),
                            para: e.id.clone(),
                        });
                    }
                    resolved.push((e, pin.hint));
                }
                None => falhas_hint.push((pin.desktop_id.clone(), pin.hint.clone())),
            }
        }
    }
    // F24 (1.0-144) — A VARREDURA DUPLA DA CASA (a evidência do
    // dump-143: o dock-pins carregava 5 ids e a pílula remontava 4 —
    // o fantasma 'hydra_plus' atravessava OS BOOTS porque a contagem
    // de faltas de E139 renascia com o processo: a 1ª falta de cada
    // arranque MORRIA com a dock e a 2ª passada nunca chegava). A
    // segunda passada agora é FRESCA E NA MESMA MONTAGEM: um re-escaneio
    // integral dos dirs XDG (o índice vivo pode estar VELHO — o vigia
    // inotify varre por evento) e quem resolve vira botão DE VERDADE;
    // quem falha DUAS VEZES SEGUIDAS é PODADO NA HORA (a régua E139
    // vira de verdade: 2 faltas no MESMO ciclo, zero fantasma eterno)
    if !falhas_hint.is_empty() {
        let (entries_f, index_f, _) = varre_desktops(&crate::home_dir());
        falhas_hint.retain(|(id, hint)| {
            match icons::resolve_pin(&index_f, &entries_f, id).cloned() {
                Some(e) => {
                    log(&format!(
                        "pin resolvido na varredura dupla: {id} (o índice vivo estava velho — F24)"
                    ));
                    resolved.push((e, hint.clone()));
                    false
                }
                None => true,
            }
        });
    }
    let falhas: Vec<String> = falhas_hint.into_iter().map(|(id, _)| id).collect();
    // o juízo das faltas: 2 passadas seguidas sem resolver = a poda
    // (fora do borrow — a escrita re-lê o papel fresco dentro dela)
    for id in &falhas {
        let n = {
            let mut s = st.borrow_mut();
            let n = s.pin_misses.entry(id.clone()).or_insert(0);
            *n += 1;
            *n
        };
        if n >= 2 {
            log(&format!(
                "pin morto podado: {id} (2 faltas seguidas — o .desktop não existe em nenhum dir XDG — E139)"
            ));
            ops.push(PodaOp::Remove(id.clone()));
        } else {
            log(&format!(
                "pin ignorado (desktop inexistente): {id} (falta {n}/2 — a poda espera a 2ª passada)"
            ));
        }
    }
    for (e, _) in &resolved {
        st.borrow_mut().pin_misses.remove(&e.id);
    }
    for op in &ops {
        pins_aplica(op);
    }
    // a remontagem é DIFF-GUARD: a chave estável do conjunto resolvido
    let mut chave = String::new();
    for (e, h) in &resolved {
        chave.push_str(&e.id);
        chave.push('\u{1}');
        chave.push_str(h);
        chave.push('\u{2}');
    }
    if st.borrow().pins_chave != chave {
        // F17 (1.0-136) — O ARRASTE ABERTO MORRE COM OS WIDGETS DE ERA:
        // a remontagem troca a Vec inteira (o botão armado vai junto) —
        // o estado de gesto NUNCA sobrevive à remontagem (o drag-end do
        // GestureDrag de era chega ao botão MORTO e o guard do modo
        // (arrasto_ativo, que o cancela_arraste abaixo desarmou) o cala:
        // o `Vec::remove` fora dos limites era o SIGABRT do core de
        // 20:05:42, sem réu de novo; o dono re-arrasta na pílula nova
        // se ainda quiser — a ordem do papel é a verdade de sempre)
        if st.borrow().arrasto_ativo.get() {
            cancela_arraste(st);
            log("pins: a remontagem cancelou o arraste aberto (o gesto morre com os widgets de era — F17)");
        }
        let mut rows: Vec<PinRow> = Vec::new();
        let mut pin_ids = HashSet::new();
        for (entry, hint) in &resolved {
            let btn = make_app_button(st, entry, hint, true);
            pin_ids.insert(entry.id.clone());
            rows.push(PinRow {
                button: btn,
                act: Act::App {
                    did: entry.id.clone(),
                    cmd: icons::exec_ready(entry),
                    cands: icons::focus_candidates(entry, ""),
                    name: entry.name.clone(),
                },
            });
        }
        let mut s = st.borrow_mut();
        s.pins = rows;
        s.pin_ids = pin_ids;
        s.pins_chave = chave;
        repack(&s);
        let n = s.pins.len();
        s.window.set_visible(true);
        log(&format!("pins remontados: {n} fixado(s)"));
    } else {
        st.borrow_mut().pins_chave = chave;
    }
    // o papel que a dock enxerga é o do DISCO (as ops acima podem ter
    // mudado o arquivo — o estado segue a verdade, nunca a memória)
    st.borrow_mut().pins_txt = std::fs::read_to_string(pins_path()).unwrap_or_default();
    // 1.0-102 — A RECONCILIAÇÃO ATÔMICA DO CICLO (a duplicação
    // transitória do pin morre aqui): o pin promovido e o dinâmico que
    // o representava são julgados NO MESMO ciclo de renderização — o
    // sync_dynamic lê o pin_ids NOVO (o dinâmico do app fixado SAI da
    // pílula no mesmo frame, nunca dois botões do mesmo app por alguns
    // instantes) e o update_indicators acende o .running no botão NOVO
    // NA HORA (o indicador de estado aberto não espera o tick de 5s).
    // Todo caminho que remonta os pins — o menu de camada (Fixar/
    // Desafixar), o SIGUSR2 (craft-pin de fora), o tick de segurança — sai
    // daqui com a pílula COERENTE com o snapshot vivo, num ciclo só.
    sync_dynamic(st);
    update_indicators(&st.borrow());
}

/// A pílula REMONTA em ordem canônica (pins · fio · dinâmicos · raws)
/// — SÓ quando o conjunto muda (zero remontagem por tick; a lei
/// v2.10.0 do diff-guard na forma que a GTK4 simplifica: widgets são
/// REORDENADOS, nunca recriados — o flicker da recriação é o que o
/// dono rejeitou). A transição ANIMADA v2.11 é degrau seguinte.
/// E148 — O CICLO DE VIDA DOS POPOVERS MORREU COM ELES (1.0-109 §2.1:
/// o menu de camada é UMA janela TOPLEVEL — nunca filho de botão, o
/// 'Gtk-WARNING: Finalizing dockbtn … still has children left:
/// GtkPopoverMenu' e os ESPAÇOS PRETOS ÓRFÃOS de era eram o enterro
/// do popover pendurado; hoje o botão morto sai SECO da pílula).
/// O queue_resize da pílula E da JANELA fecha o ciclo no MESMO frame
/// (a largura nova do layer-shell nasce sem espaço residual).
fn repack(s: &State) {
    let pill = &s.pill;
    // solta todos (os widgets vivem nas maps — só a ORDEM muda; o botão
    // morto sai SECO da pílula: o menu de camada é janela própria, nada
    // mora pendurado nele — 1.0-109 §2.1)
    let kids: Vec<gtk::Widget> = std::iter::successors(pill.first_child(), |w| w.next_sibling())
        .collect();
    for w in kids {
        pill.remove(&w);
    }
    // OS PINS SÃO LANÇADORES E FICAM VISÍVEIS EM TODA MESA (o botão do
    // app aberto é o dinâmico/raw; a bolinha .running conta a história
    // do app vivo, de qualquer mesa)
    for row in &s.pins {
        pill.append(&row.button);
    }
    if !s.dyns.is_empty() || !s.raws.is_empty() {
        // o fio só existe quando há os dois lados (v2.10.9: raw também
        // mora do lado direito do fio)
        let sep = gtk::Separator::new(gtk::Orientation::Vertical);
        sep.set_widget_name("dynsep");
        sep.set_margin_top(8);
        sep.set_margin_bottom(8);
        pill.append(&sep);
    }
    for did in sorted_keys(&s.dyns) {
        pill.append(&s.dyns[&did].button);
    }
    for key in sorted_keys(&s.raws) {
        pill.append(&s.raws[&key].button);
    }
    pill.set_visible(true);
    // E151 — o fecho do repack É o flush ÚNICO (o recálculo da superfície
    // mora numa função só; todo caminho que mexe na pílula — tick de 5s,
    // SIGUSR2, pin do menu de camada, snapshot do bus, abertura/fecho —
    // sai com a surface commitada no MESMO frame)
    flush_superficie(pill, &s.window);
}

/// E151 — O FLUSH ÚNICO DA SUPERFÍCIE (a diretriz: recálculo síncrono em
/// TODO evento de janela — Closed · Minimize · Maximize · Pin · Unpin ·
/// abertura): queue_draw + queue_resize da pílula E da janela + o ajuste
/// imediato da largura natural (a layer-shell só redimensiona quando a
/// árvore GTK comita — o trio no MESMO frame) e o flush do display. OS
/// CAMINHOS: o snapshot do bus (Closed/Minimize/Maximize — o dreno
/// chama recalcula_superficie SEMPRE, mesmo quando o conjunto não mudou:
/// o evento de flags NÃO pode esperar por outra ação na tela), o repack
/// (Pin/Unpin/abertura — os dinâmicos/pins remontam) e o ouvidor de
/// monitores (geometria/escala) — todos terminam AQUI, sem faixa preta
/// nem pílula defasada (a lei E144: resize é commit, não animação).
fn flush_superficie(pill: &gtk::Box, window: &gtk::ApplicationWindow) {
    pill.queue_draw();
    pill.queue_resize();
    // 1.0-100 — O RESIZE REAL DA SUPERFÍCIE (audit 99 §3 — a FAIXA
    // PRETA ao fechar apps): o gtk4-layer-shell SÓ comita o tamanho
    // novo quando a GtkWindow refaz o layout dela — e uma largura
    // explícita (set_default_size de era ou a última alocação
    // memorizada pela GTK) SEGURA a superfície no tamanho velho mesmo
    // com os ícones já fora. O par canônico da casa: set_default_size
    // (-1, -1) devolve a largura ao NATURAL da árvore e o queue_resize
    // força o relayout — o commit do layer-shell encolhe a superfície
    // NO MESMO frame da remoção (o flush de baixo dá a garantia de
    // pedido ao servidor; a lei E144 intacta: resize é commit).
    window.set_default_size(-1, -1);
    window.queue_resize();
    if let Some(d) = gdk::Display::default() {
        d.flush();
    }
}

/// E149 — O RECALCULO UNIVERSAL DA SUPERFÍCIE (a diretriz: force o
/// recálculo real da wl_surface ao fechar/remover ícones — a pílula
/// encolhe NO FRAME do evento, sem espaço preto à direita): o
/// queue_draw + o queue_resize da pílula E da janela e o flush do
/// display numa função única — o repack do tick de 5s, o SIGUSR2, a
/// ação do menu de camada e o snapshot do bus partilham o MESMO fecho (o
/// flush era só do caminho do snapshot — os outros deixavam o frame
/// velho respirar até o próximo repaint).
fn recalcula_superficie(st: &Rc<RefCell<State>>) {
    let s = st.borrow();
    flush_superficie(&s.pill, &s.window);
}

/// ── BLOCO 3 — O OUVIDOR DO MONITOR (a ordem do dono: GdkMonitor/
/// wl_output por EVENTO, zero polling ocioso) ──────────────────────
/// O gesto é EVENTO, nunca poll: `monitor-added`/`monitor-removed`/
/// `monitors-changed` (o display) e `invalidate` (CADA monitor — o sinal
/// de GEOMETRIA/ESCALA do wl_output; docs GDK: "emitted when the
/// monitor's geometry or scale changes") re-afirmam a âncora base e a
/// zona exclusiva e commit o resize NO MESMO frame via
/// recalcula_superficie (a lei E144: resize é commit, não animação) —
/// a pílula recalcula geometria em troca de resolução/Hz/escala e em
/// hotplug sem renascer (o DRM uevent do elite-daemon SIGUSR2 cuida do
/// refresh dos pins; ESTE ouvidor cuida da GEOMETRIA). O frame pacing
/// segue o frame clock do compositor (frame callbacks do Wayland) —
/// alinhado ao Hz nativo por desenho do protocolo, sem timer nenhum.
fn ouve_monitores(window: &gtk::ApplicationWindow, pill: &gtk::Box) {
    let Some(disp) = gdk::Display::default() else {
        return;
    };
    // o re-afirmar ÚNICO (âncora base + zona exclusiva + o MESMO flush
    // da pílula E151: queue_draw/queue_resize/flush)
    let reafirma = move |window: &gtk::ApplicationWindow, pill: &gtk::Box| {
        window.set_anchor(gtk4_layer_shell::Edge::Bottom, true);
        window.auto_exclusive_zone_enable();
        flush_superficie(pill, window);
    };
    // os monitores VIVOS no arranque: o invalidate é o sinal de
    // geometria/escala do wl_output (a troca de modo chega AQUI)
    let lista = disp.monitors();
    for i in 0..lista.n_items() {
        let Some(mon) = lista.item(i).and_downcast::<gdk::Monitor>() else {
            continue;
        };
        let w = window.clone();
        let p = pill.clone();
        mon.connect_invalidate(move |_| reafirma(&w, &p));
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
        let p = pill.clone();
        let l = lista.clone();
        l.connect_items_changed(move |model, pos, removidos, adicionados| {
            // cada monitor NOVO ganha o próprio ouvidor de invalidate
            // (o gesto de GEOMETRIA/escala chega por ele, não por aqui)
            for i in pos..pos + adicionados {
                let Some(mon) = model.item(i).and_downcast::<gdk::Monitor>() else {
                    continue;
                };
                let novo_w = w.clone();
                let novo_p = p.clone();
                mon.connect_invalidate(move |_| reafirma(&novo_w, &novo_p));
            }
            if removidos > 0 || adicionados > 0 {
                // a saída de um monitor: a âncora sobrevive no output que
                // fica; o churn reafirma de qualquer forma
                reafirma(&w, &p);
                log("GdkDisplay: items-changed no modelo de monitores — âncora/zona exclusiva re-afirmadas");
            }
        });
    }
}

/// As chaves de uma map de linhas, ORDENADAS (a ordem canônica da
/// casa: a remontagem é estável tick a tick).
fn sorted_keys<V>(m: &HashMap<String, V>) -> Vec<String> {
    let mut ks: Vec<String> = m.keys().cloned().collect();
    ks.sort();
    ks
}

/// O botão de um app COM .desktop (pin ou dinâmico — a gramática é UMA
/// desde a v2.10.10): ícone, tooltip que ENSINA os verbos, gestos.
/// F33 — o `eh_pin` é o juízo do CHAMADOR (rebuild_pins veste true,
/// sync_dynamic false): a lista viva de pins em `st.pins` só veste
/// DEPOIS dos botões nascerem (a remontagem cria os filhos ANTES do
/// `s.pins = rows`) e o gate de F32 (ler st.pins DENTRO do
/// wire_clicks) via a lista VELHA — no arranque ela está VAZIA e
/// NENHUM pin ganharia o gesto de arraste; o dinâmico e o raw
/// NUNCA arrastam (só a fila dos fixados reordena).
/// v177 — O PONTINHO DE VERDADE (a prova do fechamento-176: o
/// `background-image` do `.running` de era NUNCA acendeu no GTK do rig —
/// fotos 03/zoom provam ZERO indicador com 3 janelas vivas; o indicador
/// vira WIDGET: o filho do botão é um Overlay com o ícone de base e o
/// #dockdot (uma pílula 12×3 pintada por `background:` SIMPLES — o
/// MESMO mecanismo do `.on` do gamebtn, provado na bancada) ancorado
/// no pé. A lógica NÃO muda: `update_indicators` segue togglando a
/// classe `.running` NO BOTÃO — o CSS `button.running #dockdot` acende
/// o pontinho. O Overlay garante ZERO reflow: o dot é camada, o
/// conteúdo do botão nunca cresce.
fn filho_com_pill(img: &gtk::Image) -> gtk::Overlay {
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(img));
    let dot = gtk::Box::new(gtk::Orientation::Vertical, 0);
    dot.set_widget_name("dockdot");
    dot.set_halign(gtk::Align::Center);
    dot.set_valign(gtk::Align::End);
    overlay.add_overlay(&dot);
    overlay
}

/// v177 — o ÍCONE de dentro do botão (o Overlay embrulhou a imagem: o
/// RawRow segue com o handle vivo para o Msg::IconReady trocar a cara;
/// a queda honesta cobre a árvore de sempre).
fn img_do_botao(btn: &gtk::Button) -> gtk::Image {
    let filho = btn.child();
    if let Some(ov) = filho.clone().and_then(|f| f.downcast::<gtk::Overlay>().ok()) {
        if let Some(img) = ov.child().and_then(|c| c.downcast::<gtk::Image>().ok()) {
            return img;
        }
    }
    filho
        .and_then(|f| f.downcast::<gtk::Image>().ok())
        .unwrap_or_else(gtk::Image::new)
}

fn make_app_button(
    st: &Rc<RefCell<State>>,
    entry: &icons::DesktopEntry,
    hint: &str,
    eh_pin: bool,
) -> gtk::Button {
    let btn = gtk::Button::new();
    btn.set_has_frame(false);
    btn.set_widget_name("dockbtn");
    let img = app_icon_image(st, entry);
    btn.set_child(Some(&filho_com_pill(&img)));
    let name = if entry.name.is_empty() { entry.id.clone() } else { entry.name.clone() };
    // F27 — o tooltip ensina TODOS os gestos do ponteiro (a diretriz:
    // nenhuma ação de clique/scroll sem aviso no ícone — o dono LÊ o
    // que cada dedo faz ANTES de testar)
    btn.set_tooltip_text(Some(&format!(
        "{name} — esquerdo: focar/ciclar (Shift: nova janela) · meio: nova janela · scroll: alternar janelas · direito: menu (fixar · nova janela · fechar)"
    )));
    let act = Act::App {
        did: entry.id.clone(),
        cmd: icons::exec_ready(entry),
        cands: icons::focus_candidates(entry, hint),
        name,
    };
    wire_clicks(st, &btn, act, eh_pin);
    btn
}

/// O ícone de um app COM .desktop — a cadeia da casa para os que TÊM
/// identidade: (1) caminho ABSOLUTO do Icon= quando existe em disco;
/// (2) o TEMA do GTK (o Papirus-Dark da casa); (3) a BUSCA EM ARQUIVO
/// nas raízes E132 (os exports do Flatpak system+user — o ícone
/// OFICIAL do Flatpak mora lá — /usr/share/icons, o Gear Lever
/// ~/.local/share/icons e o pixmaps); (4) o glifo honesto. Os nomes
/// consultados: o Icon= E as alternativas REVERSE-DNS do id (o id
/// COMPLETO é o nome oficial de ícone do Flatpak).
fn app_icon_image(st: &Rc<RefCell<State>>, entry: &icons::DesktopEntry) -> gtk::Image {
    let img = gtk::Image::new();
    img.set_pixel_size(ICON_SIZE);
    if !entry.icon.is_empty() {
        let p = Path::new(&entry.icon);
        if p.is_absolute() && p.is_file() {
            set_icon_file(&img, p);
            return img;
        }
    }
    let display = match gdk::Display::default() {
        Some(d) => d,
        None => {
            log("sem display GDK — o glifo honesto entra");
            img.set_icon_name(Some("application-x-executable"));
            return img;
        }
    };
    let theme = gtk::IconTheme::for_display(&display);
    let home = st.borrow().home.clone();
    let mut names: Vec<String> = Vec::new();
    if !entry.icon.is_empty() {
        names.extend(icons::theme_icon_candidates(&entry.icon));
    }
    names.extend(icons::reverse_dns_alternates(&entry.id));
    for n in &names {
        if theme.has_icon(n) {
            img.set_icon_name(Some(n));
            return img;
        }
    }
    // a busca em arquivo: os EXPORTS do Flatpak e o Gear Lever (E132)
    let roots = icons::icon_roots(&home);
    for n in &names {
        if let Some(hit) = icons::find_icon_file(n, &roots) {
            set_icon_file(&img, &hit);
            return img;
        }
    }
    // o glifo honesto: sem ícone real, a promessa é a verdade
    img.set_icon_name(Some("application-x-executable"));
    img
}

/// O botão do SEM-NOME (raw — AppImage/Steam sem .desktop): a CADEIA
/// E130 COMPLETA, 1:1 do Python E126/E130:
///   (1) o TEMA com as variantes fold ('_'↔'-' da casa);
///   (2) o STEAM (`steam_app_<id>` → `steam_icon_<id>` / steam);
///   (3) o que o GEAR LEVER já extraiu (~/.local/share/icons + o
///       Icon= do .desktop de usuário) e a BUSCA nas raízes E132;
///   (4) o CACHE da casa (`~/.cache/elite/appimage-icons/<sha256-do-caminho>`
///       — o lugar que a era Python usava; rigs conservam);
///   (5) o .DirIcon do mount VIVO (o squashfs montado é legível —
///       vale mesmo sob --no-sandbox, o /proc/exe aponta para dentro);
///   (6) a EXTRAÇÃO EM THREAD de fundo (a UI não bloqueia no walk do
///       squashfs): o .DirIcon/maior PNG vai para o cache PERSISTENTE
///       e o botão vivo ganha a cara via canal (o dreno no idle aplica);
///   (6a) E133 — WINE/PROTON: o .exe do cmdline → o cache exe-icons
///       da casa → os caches de jogo (Steam/Lutris/Heroic/Hydra) → o
///       ícone adjacente → a extração do recurso PE em THREAD;
///   (6b) E133 — BINÁRIO CUSTOM (Electron/Snap/Nix/portable): o ícone
///       adjacente ao `/proc/<pid>/exe` (as raízes por nome — pixmaps e
///       ~/.local/share/icons incluídos — já caíram nos passos acima);
///   (7) o GLIFO honesto — sem NADA de verdade, a promessa é essa.
fn make_raw_button(st: &Rc<RefCell<State>>, key: &str, name: &str) -> gtk::Button {
    let btn = gtk::Button::new();
    btn.set_has_frame(false);
    btn.set_widget_name("dockbtn");
    let img = gtk::Image::new();
    img.set_pixel_size(ICON_SIZE);

    // E196 A3 — O EXPECT DE ERA MORRE (a blindagem: display GDK ausente
    // no meio da remontagem degradava para pânico e matava a dock — o
    // tema vira Option e o glifo honesto cobre o resto)
    let display = gdk::Display::default();
    let theme = display.as_ref().map(gtk::IconTheme::for_display);
    let (home, uid) = {
        let s = st.borrow();
        (s.home.clone(), s.uid)
    };

    let mut done = false;
    // (1) o TEMA com as variantes fold
    if let Some(theme) = theme.as_ref() {
        for cand in icons::theme_icon_candidates(key) {
            if theme.has_icon(&cand) {
                img.set_icon_name(Some(&cand));
                done = true;
                break;
            }
        }
    }
    // (2) o STEAM
    if !done {
        if let Some(theme) = theme.as_ref() {
            for cand in icons::steam_icon_candidates(key) {
                if theme.has_icon(&cand) {
                    img.set_icon_name(Some(&cand));
                    done = true;
                    break;
                }
            }
        }
    }
    // (3) o GEAR LEVER + a BUSCA nas raízes E132 (flatpak exports incl.)
    if !done {
        if let Some(hit) = icons::gearlever_icon(key, &home) {
            set_icon_file(&img, &hit);
            done = true;
            log(&format!("raw ícone: '{key}' veio do Gear Lever ({})", hit.display()));
        }
    }
    if !done {
        let roots = icons::icon_roots(&home);
        if let Some(hit) = icons::find_icon_file(key, &roots) {
            set_icon_file(&img, &hit);
            done = true;
        }
    }
    // (4) o CACHE da casa + a sonda /proc (environ APPIMAGE=, cmdline,
    // exe → o mount /tmp/.mount_*; o maps é a rede do procapp)
    let mut appimg: Option<PathBuf> = None;
    let mut mount: Option<PathBuf> = None;
    if !done {
        if let Some((ai, m)) = procapp::proc_appimage(Path::new("/proc"), key, uid) {
            let cached = icons::appicon_cache_path(&appicon_cache_dir(), &ai.to_string_lossy());
            if cached.is_file() {
                set_icon_file(&img, &cached);
                done = true;
                log(&format!(
                    "raw ícone: '{key}' veio do cache da casa ({})",
                    cached.display()
                ));
            }
            appimg = Some(ai);
            mount = m;
        }
    }
    // (5) o .DirIcon do mount VIVO
    if !done {
        if let Some(m) = &mount {
            if let Some(diricon) = procapp::diricon_of_mount(m) {
                set_icon_file(&img, &diricon);
                done = true;
                log(&format!(
                    "raw ícone: '{key}' ganhou o .DirIcon do AppImage montado ({})",
                    diricon.display()
                ));
            }
        }
    }
    // (6) a EXTRAÇÃO EM THREAD
    if !done {
        if let (Some(ai), Some(m)) = (appimg.clone(), mount.clone()) {
            let key = key.to_string();
            std::thread::spawn(move || {
                let dest = icons::appicon_cache_path(&appicon_cache_dir(), &ai.to_string_lossy());
                if let Some(got) = procapp::extract_diricon(&m, &dest) {
                    // 1.0-110 T1 — a extração entrega pela PONTE (o idle
                    // da main thread veste o ícone — sem canal, sem dreno)
                    entrega(Msg::IconReady { key, path: got });
                }
            });
        }
    }
    // (6a) E133 — WINE/PROTON: o .exe do cmdline + o ícone embutido. A
    // ordem da casa: o CACHE da casa (extraindo 1x serve p/ sempre) →
    // os CACHES DE JOGO que a loja já baixou (Steam/Lutris/Heroic/
    // Hydra — o .ico/.jpg da capa vale antes de extrair) → o ícone
    // ADJACENTE ao .exe (jogos portable) → a EXTRAÇÃO EM THREAD do
    // recurso PE (RT_GROUP_ICON → RT_ICON; PNG como está, DIB → PNG).
    if !done {
        if let Some(exe) = procapp::proc_wine_exe(Path::new("/proc"), key, uid) {
            // 1.0-105 — a rede de era primeiro (quem já colheu não
            // re-extrai) e o MISS veste o caminho novo da dose
            let cached = crate::exeicon_cache_lookup(&exe.to_string_lossy());
            if cached.is_file() {
                set_icon_file(&img, &cached);
                done = true;
                log(&format!(
                    "raw ícone: '{key}' veio do cache de exe ({})",
                    cached.display()
                ));
            }
            if !done {
                let stem = exe
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let roots = icons::game_cache_roots(&home);
                if let Some(hit) = icons::find_image_file(&stem, &roots) {
                    set_icon_file(&img, &hit);
                    done = true;
                    log(&format!(
                        "raw ícone: '{key}' veio do cache de jogo ({})",
                        hit.display()
                    ));
                }
            }
            if !done {
                if let Some(hit) = procapp::adjacent_icon(&exe) {
                    set_icon_file(&img, &hit);
                    done = true;
                    log(&format!(
                        "raw ícone: '{key}' ganhou o ícone adjacente ao .exe ({})",
                        hit.display()
                    ));
                }
            }
            if !done {
                let key = key.to_string();
                std::thread::spawn(move || {
                    let dest = icons::exe_icon_cache_path(&crate::exeicon_cache_dir(), &exe.to_string_lossy());
                    if let Some(got) = icons::extract_pe_icon(&exe, &dest) {
                        // 1.0-110 T1 — a extração entrega pela PONTE
                        entrega(Msg::IconReady { key, path: got });
                    }
                });
            }
        }
    }
    // (6b) E133 — BINÁRIO CUSTOM (Electron/Snap/Nix/portable): o ícone
    // ADJACENTE ao /proc/<pid>/exe — as raízes por NOME (tema, Gear
    // Lever e a busca E132 com pixmaps e ~/.local/share/icons) já
    // foram consultadas nos passos de cima; aqui é o exe que CARREGA
    // a própria cara junto.
    if !done {
        if let Some(exe) = procapp::proc_argv0_executable(Path::new("/proc"), key, uid) {
            if let Some(hit) = procapp::adjacent_icon(&exe) {
                set_icon_file(&img, &hit);
                done = true;
                log(&format!(
                    "raw ícone: '{key}' ganhou o ícone adjacente ao binário ({})",
                    hit.display()
                ));
            }
        }
    }
    // (7) o GLIFO honesto
    if !done {
        img.set_icon_name(Some("application-x-executable"));
    }
    btn.set_child(Some(&filho_com_pill(&img)));
    // F27 — o tooltip do sem-nome ensina a MESMA gramática completa
    btn.set_tooltip_text(Some(&format!(
        "{name} — esquerdo: focar/ciclar (Shift: nova janela) · meio: nova janela · scroll: alternar janelas · direito: menu (fixar · nova janela · fechar)"
    )));
    wire_clicks(
        st,
        &btn,
        Act::Raw { key: key.to_string(), name: name.to_string() },
        false, // o SEM-NOME nunca arrasta (só a fila dos fixados reordena)
    );
    btn
}

/// A GRAMÁTICA DO CLIQUE (v2.10.10, UMA para pin/dinâmico/raw) —
/// E140, REESCRITA PELO DOSSIÊ 1.0-88: o verbo dispara EXCLUSIVAMENTE
/// no GestureClick::released com tolerância de arrasto < 5px — o
/// conflito press×clicked (o verbo no `connect_pressed` E de novo no
/// `connect_clicked` do release) era o "clique rápido que foca E
/// minimiza no mesmo segundo" do dock.log: 'foco por id 10' seguido
/// de 'toggle: minimizado por id 10' em toda tentativa de clique
/// curto — o dono tinha que SEGURAR o botão para o release chegar
/// antes do segundo verbo. O `connect_clicked` segue vivo SÓ para o
/// TECLADO (Espaço/Enter): o eco do mouse morre na bandeira `eco`
/// (o release do gesto marca; o clicked que vem logo atrás do mouse
/// encontra a bandeira e sai — o do teclado encontra limpa e age).
/// F33 (1.0-153) — O ARRASTE IN-PROCESS mora AQUI também: o GestureDrag
/// do pin puxado (o `eh_pin` do chamador — o dinâmico e o raw NUNCA
/// arrastam: só a fila dos fixados reordena) arma no limiar de 8px e
/// o clique PARADO segue o caminho de sempre (o drag-begin só gruda a
/// prensa; NADA arma sem movimento).
fn wire_clicks(st: &Rc<RefCell<State>>, btn: &gtk::Button, act: Act, eh_pin: bool) {
    // E194 T2 — A CURA DO 1º CLIQUE MORTO (a evidência do dump 1.0-111:
    // o primeiro clique na dock morria depois do despertar de vídeo ou
    // de um items-changed de monitor — o GTK consumia o gesto na
    // ATIVAÇÃO da janela layer-shell renascida): o gesto dos botões veste
    // a fase de CAPTURA (o botão vê o clique ANTES da janela decidir se
    // é ativação — o clique dispara no MESMO instante) e o botão NUNCA
    // rouba o foco no clique (focus_on_click(false): o GTK de fábrica
    // transformava o 1º clique pós-remap em foco/ativação, com o verbo
    // do release engolido pela mudança de estado da janela).
    btn.set_focus_on_click(false);
    btn.set_can_focus(false);
    // E140 — O MENU DO BOTÃO DIREITO (a gaveta de launcher dos pins morreu
    // E140 atrás: Fixar/Desafixar mora AGORA no botão do próprio app,
    // com Nova janela e Fechar — a ordem do dono, Parte 2 do dossiê).
    // 1.0-109 §2.1 — O MENU VESTE A CAMADA: o PopoverMenu de era era
    // FILHO da superfície top da dock — a gaveta do craft-apps (a
    // MESMA camada top) que nascia DEPOIS o cobria inteiro, e o grab
    // dele engolia o 1º clique destinado ao ícone (o dump 1.0-108
    // fotografou os dois); o menu agora é UMA janela Overlay própria
    // (o MenuCamada da fundação) — SEMPRE acima da gaveta e o clique
    // fora o desce SEM engolir nada.
    let btn_c = btn.clone();
    let press = std::rc::Rc::new(std::cell::Cell::new((0.0f64, 0.0f64)));
    let eco = std::rc::Rc::new(std::cell::Cell::new(false));
    // F33 (1.0-153) — O ARRASTE IN-PROCESS DOS PINS (a morte do DnD
    // externo de F32): o DragSource pedia ao compositor o
    // wl_data_device.start_drag e o labwc DESCARTAVA o pedido — a
    // janela layer-shell da dock vive com KeyboardMode::None e SEM
    // foco de seat ativo, o protocolo DnD do Wayland exige exatamente
    // esse foco para nascer, e o GtkButton de origem ainda disputava
    // a sequência com o grab do toolkit: arrastar um pin NÃO FAZIA
    // NADA no rig do dono. A cura é o gtk4::GestureDrag — o arraste
    // INTEIRO mora no processo (begin/update/end na MESMA sequência
    // do GTK, zero ida ao compositor): o limiar de 8px ARMA o gesto
    // (o arrasto_valido do main.rs — o clique curto nunca arma e o
    // direito segue menu: o gesto ouve SÓ o botão 1), o CLAIM toma a
    // sequência (os OUTROS gestos do botão morrem calados: nenhum
    // verbo de clique nem eco de clicked nasce de um arraste) e o
    // drag-update chega à ORIGEM pelo grab implícito do GTK (a
    // entrega da sequência prende-se ao widget da prensa: TODO o
    // movimento mora no gesto do botão puxado, mesmo com o ponteiro
    // sobre os irmãos). O juízo do alvo é o alvo_do_arraste PURO do
    // main.rs (a GEOMETRIA viva dos pins entra por parâmetro — o did
    // é a chave estável de sempre, nenhum índice volátil no caminho)
    // e o drag-end/cancel vestem a casa pelo caminho de IDENTIDADE
    // de F32 (aplica_drop: memória + widgets + papel ATÔMICO, o hint
    // da 2ª coluna e o comentário do dono viajando inteiros).
    // o guard local do release: true enquanto O arraste deste botão
    // vive (o armar do drag-update veste; drag-end/cancel desvestem —
    // o released de um gesto virado arraste JAMAIS é verbo de clique)
    let arrastando = std::rc::Rc::new(std::cell::Cell::new(false));
    if eh_pin {
        if let Act::App { did, .. } = &act {
            // o estado partilhado pelos closures do gesto: a PRENSA em
            // coordenada do botão (o drag-begin gruda), o ÚLTIMO
            // (alvo, antes) julgado (o drag-update veste, o drag-end
            // lê) e o `arrastando` de sempre (o guard do release)
            let did_origem = did.clone();
            let inicio = std::rc::Rc::new(std::cell::Cell::new((0.0f64, 0.0f64)));
            let alvo = std::rc::Rc::new(RefCell::new(None::<(String, bool)>));
            let gesto = gtk::GestureDrag::new();
            // o arraste nasce SÓ do botão esquerdo (o GestureSingle de
            // fábrica já ouve o 1; o 0 dos cliques NÃO é daqui — o
            // direito segue menu, o meio segue a nova janela)
            gesto.set_button(1);
            gesto.set_propagation_phase(gtk::PropagationPhase::Capture);
            {
                let inicio = inicio.clone();
                gesto.connect_drag_begin(move |_g, x, y| {
                    // a PRENSA em coordenada do botão (o par que soma
                    // com a alocação dele para vestir a coordenada da
                    // pílula no update) — NADA arma aqui: o clique
                    // curto é clique, o juízo é do limiar no update
                    inicio.set((x, y));
                });
            }
            {
                let st = st.clone();
                let did_origem = did_origem.clone();
                let inicio = inicio.clone();
                let alvo = alvo.clone();
                let arrastando = arrastando.clone();
                let btn = btn.clone();
                gesto.connect_drag_update(move |g, dx, dy| {
                    // o LIMIAR da casa: enquanto o offset não passa dos
                    // 8px EUCLIDIANOS nada arma (o jitter do ponteiro
                    // a 120Hz morre aqui — o clique de verdade nunca
                    // se mexe nem perto disso)
                    if !arrastando.get() && !crate::arrasto_valido(dx, dy) {
                        return;
                    }
                    if !arrastando.get() {
                        // ARMA: o modo de sempre veste (o guard do
                        // release + o F17 da remontagem) e o CLAIM
                        // toma a sequência — os OUTROS gestos do
                        // botão (o GestureClick de casa e o interno do
                        // GtkButton) morrem calados: nenhum verbo de
                        // clique nasce de um gesto que virou arraste
                        arrastando.set(true);
                        st.borrow().arrasto_ativo.set(true);
                        btn.add_css_class("dragging");
                        g.set_state(gtk::EventSequenceState::Claimed);
                        log("drag da dock ARMADO (GestureDrag in-process — o limiar de 8px, o clique nunca vira arraste)");
                    }
                    // o ponteiro na coordenada da PÍLULA: a alocação do
                    // botão de origem (relativa à pílula, o pai direto
                    // de todos os pins — a lei do repack) soma com a
                    // prensa e o offset do gesto
                    let (prensa_x, _prensa_y) = inicio.get();
                    let pill_x = btn.allocation().x() as f64 + prensa_x + dx;
                    // o juízo PURO (a porta dos testes): os retângulos
                    // vivos NA ORDEM da pílula + o índice da origem —
                    // None é o silêncio honesto (só a origem mora na
                    // pílula, ou ela já saiu dela: F17, a remontagem
                    // trocou a Vec sob o gesto)
                    let julgado = {
                        let s = st.borrow();
                        s.pins
                            .iter()
                            .position(|r| matches!(&r.act, Act::App { did: d, .. } if d == &did_origem))
                            .and_then(|origem| {
                                let xs: Vec<(f64, f64)> = s
                                    .pins
                                    .iter()
                                    .map(|r| {
                                        (
                                            r.button.allocation().x() as f64,
                                            r.button.allocation().width() as f64,
                                        )
                                    })
                                    .collect();
                                crate::alvo_do_arraste(&xs, origem, pill_x).map(|(i, antes)| {
                                    let row = &s.pins[i];
                                    let did_alvo = match &row.act {
                                        Act::App { did, .. } => did.clone(),
                                        _ => String::new(),
                                    };
                                    (row.button.clone(), did_alvo, antes)
                                })
                            })
                    };
                    // a varredura barata de sempre: TODOS os filhos da
                    // pílula perdem a barra de inserção (o feedback é
                    // de UM alvo por vez — o alvo do update de era não
                    // tem onde ficar vestido) ...
                    let pill = st.borrow().pill.clone();
                    let filhos: Vec<gtk::Widget> =
                        std::iter::successors(pill.first_child(), |w| w.next_sibling()).collect();
                    for f in &filhos {
                        f.remove_css_class("drop-before");
                        f.remove_css_class("drop-after");
                    }
                    match julgado {
                        Some((alvo_btn, did_alvo, antes)) => {
                            // ... e o alvo CORRENTE veste a costura que
                            // o ponteiro pede (o box-shadow INSET da
                            // folha mestra: zero reflow da pílula
                            // enquanto o dono escolhe o lugar)
                            veste_feedback_drop(&alvo_btn, antes);
                            *alvo.borrow_mut() = Some((did_alvo, antes));
                        }
                        None => {
                            *alvo.borrow_mut() = None;
                        }
                    }
                });
            }
            // o FECHO ÚNICO (drag-end E o cancel do gesto base): quem
            // não armou NÃO faz nada (o GestureClick é dono do clique
            // de sempre); quem armou lê o ÚLTIMO (alvo, antes) e veste
            // a casa pelo caminho de IDENTIDADE — e o F17 de lei cala
            // o fecho se a remontagem já desarmou o modo (o gesto
            // morre com os widgets de era, o dono re-arrasta)
            let termina = {
                let st = st.clone();
                let did_origem = did_origem.clone();
                let alvo = alvo.clone();
                let arrastando = arrastando.clone();
                let btn = btn.clone();
                move || {
                    if !arrastando.get() {
                        return; // clique curto: o GestureClick fala
                    }
                    arrastando.set(false);
                    btn.remove_css_class("dragging");
                    if !st.borrow().arrasto_ativo.get() {
                        // F17: a remontagem já desarmou o modo — o gesto
                        // morre com os widgets de era, sem aplicar nada
                        return;
                    }
                    if let Some((did_alvo, antes)) = alvo.borrow().clone() {
                        aplica_drop(&st, &did_origem, &did_alvo, antes);
                    }
                    cancela_arraste(&st);
                }
            };
            {
                let termina = termina.clone();
                gesto.connect_drag_end(move |_g, _ox, _oy| termina());
            }
            {
                let termina = termina;
                gesto.connect_cancel(move |_g, _seq| termina());
            }
            btn.add_controller(gesto);
        }
    }
    // E195 T4 — O DEBOUNCE DO GESTO (a evidência do dump: a
    // REENTRÂNCIA de clique/redraw ecoava o release — o dock.log
    // fotografou 12 verbos do MESMO toque em janelas de 150ms; o
    // arrasto <6px matava o arrasto, mas o ECO do redraw passava:
    // um verbo POR gesto, a janela de 150ms engole o eco)
    let ultimo_verbo =
        std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now() - std::time::Duration::from_secs(10)));
    let gesture = gtk::GestureClick::new();
    gesture.set_button(0);
    gesture.set_propagation_phase(gtk::PropagationPhase::Capture);
    {
        let press = press.clone();
        gesture.connect_pressed(move |_g, _n, x, y| {
            press.set((x, y));
        });
    }
    {
        let st = st.clone();
        let act = act.clone();
        let press = press.clone();
        let eco = eco.clone();
        let ultimo_verbo = ultimo_verbo.clone();
        let arrastando = arrastando.clone();
        gesture.connect_released(move |g, _n, x, y| {
            // F33 — o release NO MEIO de um arraste in-process NUNCA é
            // verbo (o CLAIM do GestureDrag armado NEGA a sequência
            // aos outros gestos do botão e o GestureClick chega
            // calado — a defesa em profundidade segue viva: nem o
            // verbo nem o eco do clicked sobrevivem a um gesto que
            // virou arraste; o modo global cobre o arraste de OUTRO
            // botão que este release atravessaria)
            if arrastando.get() || st.borrow().arrasto_ativo.get() {
                arrastando.set(false);
                eco.set(true); // o clicked que vier atrás também morre
                return;
            }
            let (px, py) = press.get();
            if ((x - px) * (x - px) + (y - py) * (y - py)).sqrt() >= ARRASTO_PX {
                return; // ARRASTO, não clique (a tolerância do dossiê)
            }
            // E195 T4 — o eco do redraw (o release re-entregado pelo
            // remap da superfície) morre AQUI: um verbo por gesto
            if ultimo_verbo.get().elapsed() < std::time::Duration::from_millis(150) {
                eco.set(true); // o clicked que vier atrás também morre
                return;
            }
            ultimo_verbo.set(std::time::Instant::now());
            eco.set(true); // o eco do clicked do mouse morre aqui
            // v165 — O Shift+CLIQUE É GESTO EXPLÍCITO DE NOVA INSTÂNCIA
            // (a régua da bancada: o esquerdo puro foca/restaura/alterna
            // ENTRE as janelas abertas — o modificador é a voz do dono
            // pedindo a SEGUNDA janela, o MESMO verbo do meio e do item
            // "Nova janela" do menu do direito)
            let com_shift = g
                .current_event()
                .as_ref()
                .is_some_and(|e| e.modifier_state().contains(gdk::ModifierType::SHIFT_MASK));
            match g.current_button() {
                1 if com_shift => on_right_antigo(&st, &act),
                1 => on_left(&st, &act),
                // F27 (1.0-147) — O MEIO VESTE A NOVA JANELA (a
                // diretriz do dono: duplicar o app direto no ícone — o
                // MESMO verbo do item "Nova janela" do menu, sem abrir
                // o menu; o "encerrar" de era morreu no E151 e segue
                // morto — um destino = um lugar, o Fechar é do menu)
                2 => on_right_antigo(&st, &act),
                // o direito é o MENU de camada (o verbo "nova sessão"
                // mora no item dele — o menu do botão que chamou)
                3 => abre_menu_dock(&st, &act, &btn_c),
                _ => {}
            }
        });
    }
    // F27 (1.0-147) — O SCROLL DO ÍCONE ALTERNA AS JANELAS DO APP (a
    // diretriz do dono: o anel do alt-tab DENTRO do botão — scroll para
    // CIMA = próxima janela do app, para BAIXO = anterior; com menos de
    // DUAS janelas o scroll é silêncio (não há com quem alternar). O
    // MESMO anel do clique esquerdo (a memória é de quem rolou — o
    // last_act é partilhado com o clique, o ciclo segue COERENTE)
    {
        let st = st.clone();
        let act = act.clone();
        let roda = gtk::EventControllerScroll::new(
            gtk::EventControllerScrollFlags::VERTICAL,
        );
        roda.connect_scroll(move |_r, _dx, dy| {
            // v168 — O STOP DO ÍCONE (o scroll do botão é do ANEL do
            // app: consumido ou não, ele NÃO vaza para o fundo da
            // pílula — o rolamento de mesa nunca nasce em cima do
            // ícone, os dois gestos não se misturam)
            let _ = on_scroll_app(&st, &act, dy);
            glib::Propagation::Stop
        });
        btn.add_controller(roda);
    }
    btn.add_controller(gesture);
    // o TECLADO segue (Espaço/Enter = o verbo do esquerdo): o
    // clicked do mouse encontra a bandeira `eco` e sai calado
    {
        let st = st.clone();
        let act = act.clone();
        btn.connect_clicked(move |_| {
            if eco.get() {
                eco.set(false);
                return; // o eco do release do mouse — o gesto já falou
            }
            on_left(&st, &act);
        });
    }
}

// ── F33 (1.0-153) — O ARRASTE IN-PROCESS DOS PINS ──────────────────────
//      (a frente da dose: o gesto de arraste vive TODO dentro do
//      processo — o GestureDrag de cada pin ARMA no limiar de 8px
//      EUCLIDIANOS (o arrasto_valido do main.rs), CLAIMa a sequência (o
//      grab é do gesto: os updates seguem chegando à origem com o
//      ponteiro sobre os irmãos e os outros gestos do botão morrem
//      calados — nenhum verbo de clique nasce de um arraste), julga o
//      alvo pela GEOMETRIA VIVA na função PURA alvo_do_arraste e veste
//      a memória E o papel no drag-end pelo caminho de IDENTIDADE
//      (aplica_drop: reordena_por_drop + reorder_child_after +
//      write_atomic — o hint da 2ª coluna e o comentário do dono
//      viajam inteiros). O DnD externo de F32 morreu no labwc (o
//      wl_data_device.start_drag DESCARTADO sem foco de seat); a LEI
//      F17 segue viva: o gesto NUNCA sobrevive à remontagem que trocou
//      a Vec dos pins, e a reordenação é por IDENTIDADE — nenhum índice
//      volátil)

/// F32→F33 — o FEEDBACK DE INSERÇÃO no alvo: a barra mauve acende na
/// costura que o ponteiro pede (.drop-before à esquerda do alvo,
/// .drop-after à direita — a folha mestra veste o box-shadow INSET:
/// zero reflow da pílula enquanto o dono escolhe o lugar). F33: quem
/// veste é o drag-update do GestureDrag (o alvo corrente do juízo
/// PURO — o DropTarget de era morreu com o DnD externo do labwc).
fn veste_feedback_drop(btn: &gtk::Button, antes: bool) {
    if antes {
        btn.remove_css_class("drop-after");
        btn.add_css_class("drop-before");
    } else {
        btn.remove_css_class("drop-before");
        btn.add_css_class("drop-after");
    }
}

/// F32→F33 — O DROP VESTE A CASA: a reordenação POR IDENTIDADE pura (a
/// função do main.rs devolve a ordem nova ou None — o juízo de
/// origem/alvo/limite mora LÁ, testado local), a Vec em memória veste
/// a ordem nova NO MESMO frame (os widgets REORDENADOS via
/// reorder_child_after — nunca recriados: o reorder não unparenta, o
/// ícone não pisca) e o papel persiste de forma ATÔMICA (o
/// write_atomic da fundação F28: tmp+fsync+rename) com cada linha
/// viajando INTEIRA — o comentário de cabeçalho do dono e o hint da
/// 2ª coluna (app_id) sobrevivem à mudança de posição. F33: quem
/// chama é o drag-end do GestureDrag (o ÚLTIMO (alvo, antes) que o
/// drag-update julgou — o DropTarget::drop de era morreu com o DnD
/// externo do labwc).
fn aplica_drop(st: &Rc<RefCell<State>>, origem: &str, alvo: &str, antes: bool) {
    // a pílula em ORDEM de memória (a verdade viva dos widgets)
    let ids: Vec<String> = st
        .borrow()
        .pins
        .iter()
        .map(|row| match &row.act {
            Act::App { did, .. } => did.clone(),
            _ => String::new(),
        })
        .collect();
    // o juízo PURO (a porta dos testes): None é o drop honesto de
    // NADA a escrever — origem/alvo fora da pílula (o vigia trocou o
    // conjunto sob a mão do gesto) ou a ordem que JÁ veste
    let Some(novos) = crate::reordena_por_drop(&ids, origem, alvo, antes) else {
        log("drop: a origem/alvo não mora(m) mais na pílula (ou a ordem já veste) — o papel segue a verdade");
        return;
    };
    {
        let mut s = st.borrow_mut();
        // a Vec veste a ordem nova POR IDENTIDADE (nenhum índice de
        // era: cada row é achada pelo did — o endereço volátil não
        // mora no caminho do gesto)
        let nova: Vec<PinRow> = novos
            .iter()
            .filter_map(|did| {
                s.pins
                    .iter()
                    .find(|row| matches!(&row.act, Act::App { did: d, .. } if d == did))
                    .map(|row| PinRow { button: row.button.clone(), act: row.act.clone() })
            })
            .collect();
        if nova.len() != s.pins.len() {
            // a pílula trocou entre o juízo e o vestir (o vigia não
            // espera gesto nenhum): nada a escrever — o rebuild que
            // segue veste a verdade do disco, nunca a memória velha
            log("drop: a pílula remontou sob o gesto — o papel segue a verdade dos widgets vivos");
            return;
        }
        s.pins = nova;
        // os widgets REORDENADOS ao vivo (o reorder_child_after NÃO
        // unparenta — o botão segue o MESMO objeto, o grab do drag
        // sobrevive ao drop que veste a casa)
        let botoes: Vec<gtk::Button> = s.pins.iter().map(|r| r.button.clone()).collect();
        for b in botoes.iter().rev() {
            s.pill.reorder_child_after(b, None::<&gtk::Button>);
        }
        let janela = s.window.clone();
        let pill = s.pill.clone();
        flush_superficie(&pill, &janela);
    }
    // a persistência ATÔMICA (tmp+fsync+rename — F28): a linha INTEIRA
    // de cada pin viaja com o hint e o cabeçalho do dono intactos
    if crate::pins_reordena(&novos) {
        st.borrow_mut().pins_txt = std::fs::read_to_string(pins_path()).unwrap_or_default();
        log(&format!(
            "ordem da dock SALVA pelo arraste in-process ({} pin(s) — o papel vestiu a pílula)",
            novos.len()
        ));
    } else {
        log("drag: a ordem NÃO pôde ser salva no dock-pins (honesto no papel)");
    }
}

/// F17→F33 — O GESTO DESARMA LIMPO (o antídoto do abort segue LEI): a
/// remontagem dos pins (vigia inotify · SIGUSR2 · diff-guard) e o fim
/// do arraste in-process (drag-end/cancel do GestureDrag) chamam AQUI:
/// o modo cai e as classes de feedback saem de TODO filho da pílula (a
/// varredura varre a casa INTEIRA — o alvo do último update pode ter
/// se perdido no caminho, nenhuma barra mauve fantasma fica vestida;
/// o remove_css_class em widget desparentado é no-op seguro, nunca
/// pânico — a lei de sempre).
fn cancela_arraste(st: &Rc<RefCell<State>>) {
    st.borrow().arrasto_ativo.set(false);
    let pill = st.borrow().pill.clone();
    let filhos: Vec<gtk::Widget> =
        std::iter::successors(pill.first_child(), |w| w.next_sibling()).collect();
    for f in &filhos {
        f.remove_css_class("drop-before");
        f.remove_css_class("drop-after");
    }
}

/// 1.0-109 §2.1 — O DIREITO ABRE O MENU DE CAMADA: aberto FECHA
/// (toggle), fechado NASCE vestido para ESTE botão (a MESMA janela,
/// o conteúdo do act — o menu do botão que chamou, centrado nele,
/// ACIMA da pílula: a mãe mora na BASE e o menu sobe ATRÁS dela).
/// E194 T3 — O MENU COMPACTO COM A SETA (a diretriz: colado 6px acima
/// do ícone, CENTRADO nele, com o indicador visual apontando o item da
/// dock e espaçamento limpo — o divisor grosso de era morre com a
/// seta que aponta QUEM chamou).
fn abre_menu_dock(st: &Rc<RefCell<State>>, act: &Act, btn: &gtk::Button) {
    let menu = st.borrow().menu.clone();
    // E194-b T6 — O TOGGLE COM O CARIMBO DO FECHO (a diretriz: clicar com
    // o botão direito DE NOVO sobre o mesmo ícone com o menu aberto deve
    // fechar NA HORA): o is-active desce o menu quando o clique da dock
    // toma o palco — sem o carimbo, o toggle de era lia `!aberto()` e
    // REABRIA no mesmo gesto (o menu piscava e ficava); com o juiz do
    // fechou_em (a MESMA guarda do alterna da barra), fechou há menos de
    // 200ms é o gesto de fechar se consumando: o 2º direito fecha LIMPO.
    if menu.aberto() || menu.acabou_de_fechar() {
        menu.fecha(); // o toggle de sempre: o direito de novo desce
        return;
    }
    // F20 → v186 (P1.3/P1.4) — A ABERTURA EXCLUSIVA DO MENU DE
    // CONTEXTO: a gaveta de aplicativos, os cards e o painel descem NO
    // MESMO gesto pelo verbo único do daemon, e as outras superfícies
    // (os menus da barra, os popovers) descem pelo broadcast — a
    // hierarquia rígida da casa: menu de contexto > gaveta; abrir um
    // fecha o outro.
    fecha_overlays_cruzados(st);
    let (corpo, seta) = monta_menu_dock(st, act);
    menu.conteudo(&corpo);
    menu.abre_com_seta(btn, true, seta.upcast_ref()); // a mãe mora na BASE: o menu sobe ATRÁS dela
}

/// v186 (P1.2) — O ALVO EXPLÍCITO dos verbos de janela do menu: a
/// janela FOCADA do app (ativada e não minimizada), senão a mais
/// recente do anel MRU (menor rank); sem janelas = None (os itens de
/// estado não nascem — o menu não promete o que não alcança).
fn alvo_do_app(st: &Rc<RefCell<State>>, act: &Act) -> Option<u64> {
    let s = st.borrow();
    let wids = windows_of_state(&s, act, false);
    if wids.is_empty() {
        return None;
    }
    if let Some(focada) = wids.iter().find(|id| {
        s.snap.windows.get(id).is_some_and(|w| {
            w.flags & sock::F_ACTIVATED != 0 && w.flags & sock::F_MINIMIZED == 0
        })
    }) {
        return Some(*focada);
    }
    wids.iter()
        .min_by_key(|id| s.snap.windows.get(id).map(|w| w.rank).unwrap_or(u32::MAX))
        .copied()
}

/// v186 (P1.2) — o verbo de janela do menu fecha o menu e viaja pelo
/// fio persistente (o eco chega pelo Ack; o snapshot corrige no frame).
fn acao_janela(st: &Rc<RefCell<State>>, id: u64, req: elite_core::BusReq, verbo: &str) {
    st.borrow().menu.fecha();
    if !st.borrow().tl_alive {
        log(&format!(
            "{verbo}: sem fio do daemon (o verbo é nativo do protocolo nele)"
        ));
        return;
    }
    fecha_overlays_cruzados(st);
    if pede_verbo(st, req) {
        log(&format!("{verbo}: janela {id} (o eco chega pelo fio)"));
    }
}

/// O CONTEÚDO do menu do botão (Fixar/Desafixar conforme o estado VIVO
/// dos pins + Nova janela + Maximizar/Restaurar + Minimizar + Tela
/// cheia + Fechar — E140 intacto na carne nova).
/// E106/5 — O SEM-NOME TAMBÉM FIXA: com a PROVA de origem do /proc (ou
/// já fixado pelo .desktop LOCAL gerado), o par de pins nasce no raw —
/// a fixação gera o endereço e segue o fluxo normal; SEM prova o item
/// SOME (o menu não promete o que não lança — honestidade).
fn monta_menu_dock(st: &Rc<RefCell<State>>, act: &Act) -> (gtk::Box, gtk::DrawingArea) {
    // F7 (1.0-126) — O CORPO É O PALCO, O CARD É A PELE (a diretriz da
    // frente 7: o corpo é a caixa TRANSPARENTE da janela #menuwin; a
    // pele — fundo @elite-base, aresta mauve FORTE, raio 11px — mora no
    // CONTAINER interno #menu-card que carrega os itens; a SETA vive
    // FORA do card, na base do corpo, encostada na borda inferior do
    // card — o triângulo aponta EXTERNO ao ícone, card e seta lêem-se
    // UM objeto nascendo do ícone; a margem do corpo segue ZERO — o
    // respiro é o RESPIRO_MENU do posiciona_menu até a ponta da seta)
    let corpo = gtk::Box::new(gtk::Orientation::Vertical, 0);
    corpo.set_margin_top(0);
    corpo.set_margin_bottom(0);
    let card = gtk::Box::new(gtk::Orientation::Vertical, 2);
    card.set_widget_name("menu-card");
    let alvo = alvo_do_app(st, act);
    match act {
        Act::App { did, name, .. } => {
            let fixado = st.borrow().pin_ids.contains(did);
            let rotulo = if fixado { "Desafixar da Dock" } else { "Fixar na Dock" };
            card.append(&linha_de_menu(rotulo, {
                let st = st.clone();
                let did = did.clone();
                let name = name.clone();
                move || {
                    let fixado = st.borrow().pin_ids.contains(&did);
                    if fixado {
                        if pins_aplica(&PodaOp::Remove(did.clone())) {
                            log(&format!(
                                "pin: {name} DESAFIXADO pelo menu de camada (E140 — escrita atômica + remontagem na hora)"
                            ));
                            rebuild_pins(&st);
                        }
                    } else if pins_adiciona(&did) {
                        log(&format!(
                            "pin: {name} FIXADO pelo menu de camada (E140 — a gaveta de era dos pins morreu)"
                        ));
                        rebuild_pins(&st);
                    }
                    st.borrow().menu.fecha();
                }
            }));
        }
        // E106/5 — o par de pins do SEM-NOME (a prova do /proc decide;
        // sem prova o item NEM NASCE — o menu não promete o que não lança)
        Act::Raw { key, name } => {
            let id_local = icons::elite_desktop_id(key);
            let ja_fixado = st.borrow().pin_ids.contains(&id_local);
            let prova = procapp::raw_exec_provavel(Path::new("/proc"), key, st.borrow().uid);
            if ja_fixado || prova.is_some() {
                let rotulo = if ja_fixado { "Desafixar da Dock" } else { "Fixar na Dock" };
                card.append(&linha_de_menu(rotulo, {
                    let st = st.clone();
                    let key = key.clone();
                    let name = name.clone();
                    move || {
                        let id_local = icons::elite_desktop_id(&key);
                        let fixado = st.borrow().pin_ids.contains(&id_local);
                        if fixado {
                            if pins_aplica(&PodaOp::Remove(id_local.clone())) {
                                remove_desktop_gerado(&st, &id_local);
                                log(&format!(
                                    "pin: {name} DESAFIXADO pelo menu de camada (o .desktop \
                                     local gerado saiu junto — E106/5, escrita atômica + remontagem na hora)"
                                ));
                                reindexa_desktops(&st);
                                rebuild_pins(&st);
                            }
                        } else if fixa_raw(&st, &key, &name) {
                            log(&format!(
                                "pin: {name} FIXADO pelo menu de camada (o sem-nome ganhou \
                                 .desktop local — E106/5, o AppImage virou app de verdade)"
                            ));
                            reindexa_desktops(&st);
                            rebuild_pins(&st);
                        } else {
                            log(&format!(
                                "pin do sem-nome sem prova de origem ({key}) — nada fixado \
                                 (E106/5; instale o .desktop do app e ele vira dinâmico completo)"
                            ));
                        }
                        st.borrow().menu.fecha();
                    }
                }));
            }
        }
    }
    // E194 T3 — O DIVISOR GROSSO MORRE (a diretriz: espaçamento limpo —
    // sem separador largo entre o grupo dos pins e os verbos; a régua
    // de 1px do #menuwin separator segue viva para os menus de GRUPOS,
    // o da dock é UM grupo só e respira no padding dos itens)
    // NOVA JANELA (o verbo do direito antigo) — 1.0-109 §2.1: a gaveta
    // aberta desce JUNTO (a diretriz: o menu fecha o craft-apps para a
    // janela nova nascer À VISTA na hora)
    card.append(&linha_de_menu("Nova janela", {
        let st = st.clone();
        let act = act.clone();
        move || {
            st.borrow().menu.fecha();
            on_right_antigo(&st, &act);
        }
    }));
    // v186 (P1.2) — OS VERBOS DE JANELA DO MENU (alvo explícito: a
    // focada do app, senão a mais recente do MRU). Os três itens só
    // nascem quando há janela do app viva; o Fechar segue plural.
    if let Some(id) = alvo {
        let (maximizada, cheia) = st
            .borrow()
            .snap
            .windows
            .get(&id)
            .map(|w| {
                (
                    w.flags & sock::F_MAXIMIZED != 0,
                    w.flags & sock::F_FULLSCREEN != 0,
                )
            })
            .unwrap_or((false, false));
        let rotulo_max = if maximizada { "Restaurar" } else { "Maximizar" };
        let rotulo_cheia = if cheia { "Sair da tela cheia" } else { "Tela cheia" };
        card.append(&linha_de_menu(rotulo_max, {
            let st = st.clone();
            move || {
                acao_janela(
                    &st,
                    id,
                    elite_core::BusReq::Maximize { id: id as u32, on: !maximizada },
                    if maximizada { "restaurar" } else { "maximizar" },
                );
            }
        }));
        card.append(&linha_de_menu("Minimizar", {
            let st = st.clone();
            move || {
                acao_janela(
                    &st,
                    id,
                    elite_core::BusReq::Minimize { id: id as u32 },
                    "minimizar",
                );
            }
        }));
        card.append(&linha_de_menu(rotulo_cheia, {
            let st = st.clone();
            move || {
                acao_janela(
                    &st,
                    id,
                    elite_core::BusReq::Fullscreen { id: id as u32, on: !cheia },
                    if cheia { "sair da tela cheia" } else { "tela cheia" },
                );
            }
        }));
    }
    // FECHAR (o verbo do meio antigo — CLOSE gracioso por id): F27
    // veste o plural HONESTO — o verbo encerra TODAS as janelas do app
    // (uma por uma, WM_DELETE gracioso), o rótulo diz exatamente isso
    card.append(&linha_de_menu("Fechar janela(s)", {
        let st = st.clone();
        let act = act.clone();
        move || {
            st.borrow().menu.fecha();
            fecha_overlays_cruzados(&st); // a gaveta desce JUNTO do fecho (§2.1)
            on_middle(&st, &act);
        }
    }));
    // F7 (1.0-126) — O CARD SOBE PARA O PALCO E A SETA FICA FORA (a
    // diretriz da frente 7: o #menu-card (a pele) entra no corpo
    // (o palco transparente da janela) e a SETA é anexada DEPOIS,
    // ABAIXO do card — encostada na borda inferior dele, apontando
    // EXTERNO ao ícone da dock; o card de itens e o triângulo somam
    // UM objeto só: a seta é a CONTINUAÇÃO do card nascendo do ícone)
    corpo.append(&card);
    // E194 T3 — A SETA INDICADORA (a diretriz: o menu aponta o ícone
    // que o abriu — o triângulo na base, alinhado ao CENTRO do botão
    // pela MESMA geometria que posicionou o menu)
    let seta = seta_do_menu();
    corpo.append(&seta);
    (corpo, seta)
}

/// E194 T3 → F7 → F8 — A SETA DO MENU DA DOCK (a diretriz: colado
/// RESPIRO_DOCK acima do ícone, centrado nele, com o indicador visual
/// apontando o item da dock): um triângulo GTK puro desenhado no cairo
/// — SEM glifo de fonte (a lei E147 do render que nunca quebra): o
/// preenchimento veste o MAUVE VIBRANTE da casa (rgba(203, 166, 247,
/// 0.92) #cba6f7 — a diretriz F8: o farol que aponta o ícone clicado,
/// nunca o triângulo escuro de era que quase desaparecia) e as arestas
/// inclinadas vestem o lilás translúcido FORTE da borda do menu
/// (rgba(203,166,247,0.28) — o MESMO tom do #menu-card da folha
/// mestra: card e seta LÊ-SE como um objeto só apontando o ícone
/// clicado).
fn seta_do_menu() -> gtk::DrawingArea {
    let seta = gtk::DrawingArea::new();
    seta.set_size_request(14, 8);
    seta.set_halign(gtk::Align::Start);
    seta.set_valign(gtk::Align::End);
    seta.set_margin_bottom(0);
    // F6 (1.0-125) → F7 (1.0-126) — A SETA É EXTERNA AO CARD (a diretriz
    // da frente 7: a janela #menuwin veste TRANSPARENTE e o triângulo
    // mora FORA do #menu-card, na base da janela, ENCOSTADO na borda
    // inferior do card — a aresta horizontal do topo é a PRÓPRIA borda
    // do card (o stroke do topo de era desenhava a linha DUPLA); a seta
    // veste o preenchimento na BASE REAL do card (@elite-base #11111b)
    // e as arestas INCLINADAS no lilás translúcido FORTE da borda
    // (rgba(203,166,247,0.28) — o MESMO tom do #menu-card da folha
    // mestra: o card e a seta lêem-se UM objeto só apontando DIRETO
    // para o ícone clicado da dock, por FORA)
    seta.set_draw_func(|_, cr, w, h| {
        // F8 (1.0-127) — O PREENCHIMENTO MAUVE VIBRANTE (a diretriz da
        // frente 8: o triângulo escuro de era (#11111b) QUASE
        // DESAPARECIA contra a tela — o preenchimento veste o mauve
        // VIBRANTE da casa rgba(203, 166, 247, 0.92) #cba6f7: a seta é
        // o FAROL que aponta o ícone clicado da dock, lida a primeira
        // olhada; a base sólida de era morre com o triângulo fantasma)
        cr.set_source_rgba(203.0 / 255.0, 166.0 / 255.0, 247.0 / 255.0, 0.92);
        cr.new_path();
        cr.move_to(0.0, 0.0);
        cr.line_to(w as f64, 0.0);
        cr.line_to(w as f64 / 2.0, h as f64);
        cr.close_path();
        let _ = cr.fill();
        // as arestas INCLINADAS: o lilás translúcido FORTE da borda do
        // menu (#cba6f7 a 28% — o MESMO tom do #menu-card da folha
        // mestra); SEM a aresta horizontal do topo — a borda inferior
        // do card é a linha que fecha o triângulo (F7: nada duplicado)
        cr.set_source_rgba(203.0 / 255.0, 166.0 / 255.0, 247.0 / 255.0, 0.28);
        cr.set_line_width(1.0);
        cr.new_path();
        cr.move_to(0.5, 0.5);
        cr.line_to(w as f64 / 2.0, h as f64 - 0.5);
        cr.line_to(w as f64 - 0.5, 0.5);
        let _ = cr.stroke();
    });
    seta
}

/// 1.0-109 §2.1 — A LINHA DO MENU DE CAMADA (o botão puro da casa: a
/// pele mora no `#menuwin` da folha mestra, o rótulo mora à esquerda e
/// o verbo viaja no closure do clique — nada de grupo global com
/// estado velho).
fn linha_de_menu(rotulo: &str, verbo: impl Fn() + 'static) -> gtk::Button {
    let btn = gtk::Button::new();
    let rot = gtk::Label::new(Some(rotulo));
    rot.set_halign(gtk::Align::Start);
    btn.set_child(Some(&rot));
    btn.set_has_frame(false);
    btn.set_hexpand(true);
    btn.connect_clicked(move |_| verbo());
    btn
}


/// E140 — A FIXAÇÃO ATÔMICA (o par da pins_aplica): lê o papel FRESCO,
/// o id ausente entra NO FIM (a ordem do arquivo é a ordem da pílula),
/// tmp+rename no MESMO dir — o corte de luz nunca deixa pela metade.
/// false = já fixado ou papel inacessível (nada a reescrever).
fn pins_adiciona(id: &str) -> bool {
    let path = pins_path();
    let mut txt = std::fs::read_to_string(&path).unwrap_or_default();
    for linha in txt.lines() {
        if linha.split_whitespace().next() == Some(id) {
            return false; // já fixado — o estado não mente
        }
    }
    if !txt.is_empty() && !txt.ends_with('\n') {
        txt.push('\n');
    }
    txt.push_str(id);
    txt.push('\n');
    // 2.0 — a escrita cruza o contrato do elite-core (tmp na MESMA pasta +
    // fsync + rename; o mesmo gesto que cura os pins cura todo o estado)
    elite_core::persist::write_atomic(&path, txt.as_bytes()).is_ok()
}

/// E106/5 — A FIXAÇÃO DO SEM-NOME: gera o .desktop LOCAL em
/// ~/.local/share/applications/`elite-<chave>.desktop` (Name = o nome do
/// botão, Exec = a PROVA de origem do /proc — o MESMO lançamento que o
/// "Nova janela" usa, Icon = o ícone já colhido nos caches da casa
/// quando existe, StartupWMClass = a chave, NoDisplay=false) e fixa
/// pelo FLUXO NORMAL (pins_adiciona com o id novo). O papel é do DONO
/// (~/.local), nunca do sistema; sem prova de lançamento a fixação NEM
/// acontece (o item do menu já não nasce).
fn fixa_raw(st: &Rc<RefCell<State>>, key: &str, name: &str) -> bool {
    let (home, uid) = {
        let s = st.borrow();
        (s.home.clone(), s.uid)
    };
    let Some(exec) = procapp::raw_exec_provavel(Path::new("/proc"), key, uid) else {
        return false; // sem prova: a casa nunca fixa o que não lança
    };
    let id_local = icons::elite_desktop_id(key);
    let dir = home.join(".local/share/applications");
    let _ = std::fs::create_dir_all(&dir);
    let icon = raw_icon_caminho(key, uid);
    let corpo = icons::desktop_do_raw(key, name, &exec, icon.as_deref());
    // 2.0 — a escrita cruza o contrato do elite-core (tmp na MESMA pasta
    // + fsync + rename; o mesmo gesto que cura os pins cura o endereço)
    elite_core::persist::write_atomic(&dir.join(&id_local), corpo.as_bytes()).is_ok()
        && pins_adiciona(&id_local)
}

/// E106/5 — o ÍCONE do sem-nome para o .desktop gerado: o que a casa
/// JÁ colheu nos caches (o appimage-icons do AppImage · o icons do
/// .exe Wine/Proton) — o caminho de ARQUIVO vira Icon=; sem colheita o
/// campo omite (a cadeia completa mora no make_raw_button; aqui é só
/// o que o papel consegue prometer com verdade).
fn raw_icon_caminho(key: &str, uid: u32) -> Option<PathBuf> {
    if let Some((ai, _)) = procapp::proc_appimage(Path::new("/proc"), key, uid) {
        let c = icons::appicon_cache_path(&appicon_cache_dir(), &ai.to_string_lossy());
        if c.is_file() {
            return Some(c);
        }
    }
    if let Some(exe) = procapp::proc_wine_exe(Path::new("/proc"), key, uid) {
        let c = crate::exeicon_cache_lookup(&exe.to_string_lossy());
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

/// E106/5 — O DESAFIXAR APAGA SÓ O QUE A CASA GEROU: o .desktop local
/// com a assinatura da primeira linha sai com o pin; o .desktop do
/// dono, colocado à mão com o mesmo nome, FICA (o papel é dele — a
/// assinatura é o contrato).
fn remove_desktop_gerado(st: &Rc<RefCell<State>>, id_local: &str) {
    let path = st
        .borrow()
        .home
        .join(".local/share/applications")
        .join(id_local);
    match std::fs::read_to_string(&path) {
        Ok(txt) if icons::eh_desktop_da_casa(&txt) => {
            let _ = std::fs::remove_file(&path);
        }
        _ => {} // não é da casa (ou já saiu): o papel do dono fica
    }
}

// ── os VERBOS (a gramática UMA da casa) ───────────────────────────────

/// As janelas REAIS de um alvo no snapshot atual (strict = o verbo
/// DESTRUTIVO: o título nunca manda WM_DELETE — a lei E36). v165 — o
/// conjunto é TODAS as janelas ABERTAS do app, de QUALQUER mesa
/// (nenhum filtro de mesa esconde janela: a segunda instância de era
/// morre aqui e o foco de outra mesa viaja o viewport no Activate).
fn windows_of_state(s: &State, act: &Act, strict: bool) -> Vec<u64> {
    match act {
        Act::App { cands, name, .. } => {
            sock::windows_of_key(&s.snap, cands, name, strict)
        }
        Act::Raw { key, .. } => sock::raw_windows(&s.snap, key, strict),
    }
}

/// A chave do guard/anel de um alvo (did do .desktop ou `raw:<key>`).
fn act_key(act: &Act) -> String {
    match act {
        Act::App { did, .. } => did.clone(),
        Act::Raw { key, .. } => format!("raw:{key}"),
    }
}

/// 1.0-109 — O VERBO PELO FIO PERSISTENTE (a diretriz da dose: UMA
/// conexão única para a vida da dock — o `bus.cliente 3..7` do dump era
/// um ToplevelClient NOVO por clique, cada um com a própria thread
/// leitora de 1s; e NENHUMA operação de IPC bloqueia a thread
/// principal do GTK durante os cliques). O send_req da fundação é
/// fire-and-forget com o teto de ESCRITA de 500ms (o fio surdo não
/// congela o lock do bus e o shutdown limpo envenena nada); o eco chega
/// pelo MESMO fio como Msg::Ack (nomeado no papel pelo dreno) e o daemon
/// publica o snapshot NOVO a seguir — quem corrige um verbo perdido é
/// sempre o frame seguinte, nunca uma espera do clique.
fn pede_verbo(st: &Rc<RefCell<State>>, req: elite_core::BusReq) -> bool {
    let Some(cli) = st.borrow().bus.clone() else {
        return false; // o daemon ainda não nasceu (o belt de 5s cobre)
    };
    let ok = cli.send_req(req).is_some();
    if !ok {
        log("o fio persistente recusou a escrita (a reconexão E135 já vem — o clique segue pelo snapshot)");
    }
    ok
}

/// O ESQUERDO — foca/cicla (v165): 1 janela → foca/restaura (ou
/// MINIMIZA se ela é a focada — o toggle, só na mesa corrente); N →
/// cicla ENTRE elas (o anel por id, a memória é de quem clicou); 0 →
/// UMA LIST FRESCA julga (a prova no lançamento) e só então abre (com
/// o guard de 8s no gargalo único).
fn on_left(st: &Rc<RefCell<State>>, act: &Act) {
    let key = act_key(act);
    let wids = windows_of_state(&st.borrow(), act, false);
    if wids.is_empty() {
        // 1.0-109 — A PROVA NO CLIQUE É O PUSH (a ordem E135 contra o
        // snapshot VELHO nasce CURADA por desenho: o daemon publica
        // `Windows` por EVENTO — o snap da dock é sempre o último
        // quadro do compositor, não uma leitura de rodada passada; o
        // round-trip de LIST de era bloqueava a main thread até 1s).
        // O guard E71 do lançamento segue sendo a rede do vão de foco.
        // v165 — ZERO janelas do app é o ÚNICO caminho de lançamento
        // do esquerdo (a segunda instância de era morre aqui)
        launch(st, act, Some(&key));
        return;
    }
    fecha_overlays_cruzados(st);
    if !st.borrow().tl_alive {
        // daemon morto: o foco é NATIVO do protocolo no daemon — o
        // conjunto VIVO do app manda o verbo pelo fio da reconexão
        // (se o daemon voltou, o Activate veste; se não, o log ensina
        // — NUNCA a segunda instância com janela viva no papel, a
        // régua v165 cala o lançamento de era)
        log("clique com o fio do daemon morto e janela viva no papel — o Activate segue pelo fio da reconexão (nunca a segunda instância)");
        if pede_verbo(st, elite_core::BusReq::Activate { id: wids[0] as u32 }) {
            st.borrow_mut().last_act.insert(key, wids[0]);
        }
        return;
    }
    if wids.len() == 1 {
        let id = wids[0];
        let (flags, na_mesa) = {
            let s = st.borrow();
            s.snap
                .windows
                .get(&id)
                .map(|w| (w.flags, sock::na_mesa_viva(w, s.mesa)))
                .unwrap_or((0, true))
        };
        // E89 — O TOGGLE: 1 janela do app E ela é a FOCADA da sessão
        // (não minimizada, não fullscreen — sair de fullscreen é o Esc
        // do próprio app) → o clique MINIMIZA. O 2º clique deixa de
        // ser "nada acontece".
        // v169 — O TOGGLE É SÓ DA MESA CORRENTE (a evidência do
        // dump_consolidado 1.0-168: o clique em app focado de OUTRA
        // mesa MINIMIZAVA em vez de LEVAR até a janela — a bandeira
        // activated do último quadro não prova NADA sobre a mesa de
        // agora; fora da mesa o clique é SEMPRE o Activate que cruza)
        if flags & sock::F_ACTIVATED != 0
            && flags & sock::F_MINIMIZED == 0
            && flags & sock::F_FULLSCREEN == 0
            && na_mesa
            && pede_verbo(st, elite_core::BusReq::Minimize { id: id as u32 })
        {
            log(&format!("toggle: minimizado por id {id} (o eco chega pelo fio — o clique não esperou)"));
            return;
        }
        if pede_verbo(st, elite_core::BusReq::Activate { id: id as u32 }) {
            st.borrow_mut().last_act.insert(key, id);
            log(&format!("foco por id {id} (fire-and-forget no fio persistente)"));
            return;
        }
        // v2.10.6 — a morte no meio do clique degrada ao lançamento
        // honesto (o foco é nativo do protocolo no daemon — sem binário
        // externo de era no caminho)
        launch(st, act, Some(&key));
        return;
    }
    // N janelas: o anel do alt-tab DENTRO do botão do app
    let nxt = {
        let s = st.borrow();
        sock::cycle_next(&s.snap, &wids, s.last_act.get(&key).copied())
    };
    if let Some(n) = nxt {
        if pede_verbo(st, elite_core::BusReq::Activate { id: n as u32 }) {
            st.borrow_mut().last_act.insert(key.clone(), n);
            log(&format!("ciclo do app: id {n} ({} janelas — pelo fio persistente)", wids.len()));
            return;
        }
    }
    launch(st, act, Some(&key));
}

/// F27 (1.0-147) — O SCROLL DO ÍCONE (a diretriz do dono: alternar o
/// foco ENTRE as janelas abertas do app): cima = a PRÓXIMA no anel (o
/// MESMO cycle_next do clique esquerdo), baixo = a ANTERIOR (o anel ao
/// contrário — cycle_prev); com menos de DUAS janelas o gesto é
/// silêncio absoluto (uma janela não tem com quem alternar; zero
/// janelas idem — o clique esquerdo é quem lança). A memória é a MESMA
/// do clique (last_act): rolar e clicar seguem no MESMO anel, sem
/// saltos de memória.
fn on_scroll_app(st: &Rc<RefCell<State>>, act: &Act, dy: f64) -> bool {
    // o eco fracionário do trackpad morre no LIMIAR de sempre (a barra
    // usa o mesmo juízo — dy_de_gesto não existe na dock, o limiar é
    // literal e documentado). v168 — O RETORNO CONTA O GESTO (true =
    // o anel vestiu): o botão para a propagação no Stop de sempre — o
    // rolamento da MESA é do FUNDO da pílula, nunca do ícone
    if dy.abs() < 0.5 {
        return false;
    }
    let key = act_key(act);
    let wids = windows_of_state(&st.borrow(), act, false);
    if wids.len() < 2 {
        return false; // menos de duas janelas: o scroll não tem com quem alternar
    }
    if !st.borrow().tl_alive {
        return false; // sem fio do daemon o Activate não viaja — o gesto cala
    }
    let cima = dy < 0.0;
    let nxt = {
        let s = st.borrow();
        let ancora = s.last_act.get(&key).copied();
        if cima {
            sock::cycle_next(&s.snap, &wids, ancora)
        } else {
            sock::cycle_prev(&s.snap, &wids, ancora)
        }
    };
    if let Some(n) = nxt {
        fecha_overlays_cruzados(st);
        if pede_verbo(st, elite_core::BusReq::Activate { id: n as u32 }) {
            st.borrow_mut().last_act.insert(key, n);
            log(&format!(
                "scroll do app: id {n} ({} janelas — {}) no fio persistente",
                wids.len(),
                if cima { "próxima" } else { "anterior" }
            ));
            return true;
        }
    }
    false
}

/// O DIREITO ANTIGO — NOVA SESSÃO (v2.10.10, agora o item "Nova
/// janela" do menu E140): o verbo EXPLÍCITO de duplicar NÃO passa
/// chave (o guard é para o vão do foco, não para o pedido claro do
/// dono). No SEM-NOME, a PROVA de origem do /proc é quem lança (o
/// `argv[0]` executável → o AppImage do environ — E106/5: o MESMO
/// Exec que o .desktop local da fixação carrega); sem prova, o log
/// ensina (nunca adivinha).
fn on_right_antigo(st: &Rc<RefCell<State>>, act: &Act) {
    fecha_overlays_cruzados(st);
    match act {
        Act::App { .. } => launch(st, act, None),
        Act::Raw { key, .. } => {
            let uid = st.borrow().uid;
            match procapp::raw_exec_provavel(Path::new("/proc"), key, uid) {
                Some(exec) => {
                    log(&format!("nova sessão do sem-nome via /proc: {exec}"));
                    launch_cmd(st, &exec, None);
                }
                None => log(&format!(
                    "nova sessão sem prova de origem ({key}) — instale o \
                     .desktop do app e ele vira dinâmico completo"
                )),
            }
        }
    }
}

/// O MEIO — encerra o programa (CLOSE por id, gracioso WM_DELETE — o
/// app confirma se tiver o que salvar): STRICT por app_id (a lei E36:
/// o título nunca manda fechar — a aba "Arquivos do Windows" do Brave
/// não morre porque casa com o Thunar pt-BR).
fn on_middle(st: &Rc<RefCell<State>>, act: &Act) {
    let wids = windows_of_state(&st.borrow(), act, true);
    if wids.is_empty() {
        log("encerrar sem janelas do app — nada feito (strict)");
        return;
    }
    // 1.0-109 — os verbos viajam PELO FIO PERSISTENTE (um por janela,
    // fire-and-forget: o clique nunca espera o Ack — o daemon publica o
    // snapshot novo e os botões somem no MESMO frame do evento)
    if !st.borrow().tl_alive {
        log("encerrar: sem fio do daemon (o foco/fecho é nativo do protocolo nele)");
        return;
    }
    fecha_overlays_cruzados(st);
    for id in &wids {
        if pede_verbo(st, elite_core::BusReq::Close { id: *id as u32 }) {
            log(&format!("encerrado por id {id} (o eco chega pelo fio)"));
        }
    }
}

/// O lançamento com o guard E71 no gargalo único (todo verbo de abrir
/// passa aqui — só o DIREITO não passa chave).
fn launch(st: &Rc<RefCell<State>>, act: &Act, key: Option<&str>) {
    let cmd = match act {
        Act::App { cmd, .. } => cmd.clone(),
        // o raw não tem .desktop: o esquerdo sem janela NÃO lança às
        // cegas (o foco é nativo do protocolo no daemon; o log ensina)
        Act::Raw { key, .. } => {
            log(&format!("raw '{key}' sem janelas e sem .desktop — nada lançado"));
            return;
        }
    };
    launch_cmd(st, &cmd, key);
}

fn launch_cmd(st: &Rc<RefCell<State>>, cmd: &str, key: Option<&str>) {
    fecha_overlays_cruzados(st);
    // F20 — o lançamento de janela externa AVISA A CASA pelo fio (a
    // gaveta e os popovers de TODAS as superfícies descem: a janela
    // nova nasce À VISTA, sem overlay de era na frente dela)
    if cmd.is_empty() {
        return;
    }
    if let Some(k) = key {
        let mut s = st.borrow_mut();
        if let Some(t0) = s.launching.get(k) {
            let age = t0.elapsed().as_secs_f64();
            if age < GUARD_S {
                // E195 T4 — O GUARD FALA UMA VEZ POR VOO (a evidência do
                // dock.log: 12x 'lançamento em voo (foot.desktop)' — o
                // dono clicou de novo ou o redraw ecoou o gesto; o guard
                // SEGURA o lançamento mas o PAPE não repete a mesma frase
                // — o voo fala na PARTIDA, o resto é silêncio até mapear)
                if !s.launching_falou.contains(k) {
                    s.launching_falou.insert(k.to_string());
                    drop(s);
                    log(&format!(
                        "lançamento em voo ({k}) — cliques seguintes ignorados até mapear (guard por {:.1}s)",
                        GUARD_S - age
                    ));
                }
                return;
            }
        }
        // voo vencido ou novo: o papel rearma
        s.launching_falou.remove(k);
    }
    // v170 — O LANÇAMENTO DESTACADO DA CASA (o app que a dock lança
    // NUNCA mora no cgroup dela: o `systemd-run --user --scope` isola o
    // filho numa scope PRÓPRIA — o KillMode=process da unit deixa o app
    // vivo no restart/dose da dock, e o logout colhe o app pelo nome,
    // não por colateral). Sem systemd-run no PATH (rig estranho) é a
    // queda honesta: o spawn direto com process_group(0) de sempre.
    // o corpo de lançamento compartilhado (a marca no papel + o guard):
    // o filho vai à lista de crianças da dock (a coveira colhe o exit)
    let lanca_direto = |st: &Rc<RefCell<State>>, cmd: &str, key: Option<&str>| {
        match Command::new("sh")
            .arg("-c")
            .arg(cmd)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
        {
            Ok(child) => {
                let mut s = st.borrow_mut();
                s.children.push((child, key.map(|k| k.to_string())));
                if let Some(k) = key {
                    s.launching.insert(k.to_string(), Instant::now());
                    s.launching_falou.remove(k);
                }
                log(&format!("lançado: {cmd}"));
            }
            Err(e) => log(&format!("falha ao lançar {cmd}: {e}")),
        }
    };
    match Command::new("systemd-run")
        .args(["--user", "--scope", "--quiet", "--", "sh", "-c", &cmd])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
    {
        Ok(mut systemd_run) => {
            // a scope é a casa do app: o systemd-run ESPERA o filho
            // (o wait na coveira própria — o Z nunca mora na tabela)
            log(&format!("lançado em scope própria: {cmd}"));
            std::thread::Builder::new()
                .name("dock-lanca-coveira".into())
                .spawn(move || {
                    let _ = systemd_run.wait();
                })
                .ok();
        }
        Err(_) => {
            // a queda honesta (systemd-run ausente — rig estranho): o
            // spawn direto com process_group(0) de sempre
            lanca_direto(st, cmd, key);
        }
    }
}

// ── dinâmicos, raws e o indicador ─────────────────────────────────────

/// Os DINÂMICOS (comm→.desktop pelo índice, com as chaves REVERSE-DNS
/// dos Flatpaks) e os RAW (janelas não cobertas, com a denylist E106):
/// diff por CONJUNTO — nada remonta a pílula quando nada mudou (a lei
/// v2.10.0; a animação v2.11 é degrau seguinte, nomeada).
/// E195 T4 — A DENYLIST INTERNA DA DOCK (a diretriz palavra por palavra:
/// `craft-*`, `elite-*` e `xdg-desktop-portal*` NUNCA nascem botão — os
/// motores e diálogos da casa não são apps do dono; o ícone fantasma
/// que piscava na dock de era era o portal dos diálogos de arquivo).
/// E196 A3 — O `yad` E O `calamares` ENTRAM (a mesma classe do portal:
/// os diálogos yad do elite-tune/craft-appimage/craft-flatpak e o
/// instalador da sessão live NÃO são apps do dono) E o prefixo
/// `elite.` com PONTO fecha a janela latente dos IDs GTK da casa
/// (elite.craft.* — camada layer-shell hoje, toplevel amanhã).
pub(crate) fn app_id_negado(app_id: &str) -> bool {
    app_id.starts_with("xdg-desktop-portal")
        || app_id.starts_with("craft-")
        || app_id.starts_with("elite-")
        || app_id.starts_with("elite.")
        || app_id.starts_with("yad")
        || app_id.starts_with("calamares")
}

fn sync_dynamic(st: &Rc<RefCell<State>>) {
    // (1) AS CHAVES VIVAS: os app_ids das JANELAS do snapshot (E195 T4
    // — A LISTA REAL DE TOPLEVELS é a ÚNICA fonte: o scan de comms do
    // /proc de era criava o BOTÃO FANTASMA — o processo vivo SEM
    // janela (wdisplays de era preso à direita do separador) segurava
    // o ícone para sempre; hoje o botão dinâmico NASCE com a janela e
    // MORRE com a última dela NO MESMO FRAME do snapshot; a DENYLIST
    // da casa (craft-*/elite-*/portal) é a cerca dos diálogos de
    // daemon que NUNCA vestem ícone).
    // 1.0-102 — a MESMA régua do matching do ícone fixado (StartupWMClass
    // indexado, lowercase no fold, alternativas reverse-DNS, stems de
    // id composto): o botão do app aberto nasce do evento da janela no
    // frame seguinte.
    let mut chaves: Vec<String> = Vec::new();
    {
        let s = st.borrow();
        for w in s.snap.windows.values() {
            // E195 T4 — A DENYLIST INTERNA (a diretriz: craft-*, elite-*
            // e xdg-desktop-portal* NUNCA nascem botão — são diálogos e
            // motores da casa, não apps do dono; o ícone fantasma que
            // piscava era o portal dos diálogos de arquivo)
            if app_id_negado(&w.app_id) {
                continue;
            }
            if !w.app_id.is_empty() && !chaves.contains(&w.app_id) {
                chaves.push(w.app_id.clone());
            }
        }
    }
    // (2) current: did → (entry, comm) — resolve PELO ÍNDICE (o
    // comm "bazaar" acha o io.github.kolunmi.Bazaar.desktop: nome
    // "Bazaar", ícone oficial, NUNCA raw — a ordem do dono E132).
    // v165 — o dinâmico nasce para janela ABERTA em QUALQUER mesa (o
    // diff-guard remonta SÓ quando o conjunto visível muda de verdade).
    let mut current: Vec<(String, icons::DesktopEntry)> = Vec::new();
    {
        let s = st.borrow();
        for chave in &chaves {
            let Some(entry) = icons::resolve_desktop(&s.index, &s.entries, chave) else {
                continue;
            };
            let did = entry.id.clone();
            if did.is_empty()
                || entry.exec.is_empty()
                || s.pin_ids.contains(&did)
                || current.iter().any(|(d, _)| d == &did)
            {
                continue;
            }
            current.push((did, entry.clone()));
        }
    }
    // (2b) 1.0-104 — O TÍTULO NORMALIZADO DA JANELA (a rede dos jogos
    // Proton/Hydra: quando NEM o comm NEM o app_id casam — o app_id
    // steam_app_* casa o .desktop NoDisplay do ~/.local/share/
    // applications pelo índice de cima; o que SOBRA casa o TÍTULO da
    // janela pelo Name do .desktop — o "Stardew Valley" da janela é a
    // identidade de verdade e o ícone de verdade nasce dela)
    {
        let s = st.borrow();
        if s.tl_alive {
            for w in s.snap.windows.values() {
                if w.title.trim().is_empty() || app_id_negado(&w.app_id) {
                    continue;
                }
                let Some(entry) =
                    icons::resolve_por_titulo(&s.name_index, &s.entries, &w.title)
                else {
                    continue;
                };
                let did = entry.id.clone();
                if did.is_empty()
                    || entry.exec.is_empty()
                    || s.pin_ids.contains(&did)
                    || current.iter().any(|(d, _)| d == &did)
                {
                    continue;
                }
                current.push((did, entry.clone()));
            }
        }
    }
    // (3) os RAW: janelas do snapshot não cobertas por pin/dinâmico
    let mut raws: Vec<(String, String)> = Vec::new();
    // F17 — os NEGADOS desta rodada (o papel fala DEPOIS do borrow: a
    // coleção nasce DENTRO da leitura do snapshot; o juízo de
    // 'fala uma vez' corre FORA — o RefCell da casa nunca vira
    // double-borrow por um log)
    let mut negados: Vec<String> = Vec::new();
    {
        let s = st.borrow();
        if s.tl_alive {
            let mut covered: Vec<u64> = Vec::new();
            // F10 (1.0-129) — A COBERTURA É DE TODAS AS MESAS (a prova do
            // dump-128: `raw entrou: firefox` ao lado do firefox.desktop
            // fixado ao trocar de área de trabalho — o windows_of_state de
            // era filtrava pela mesa CORRENTE, a janela do firefox em
            // OUTRA mesa não contava como coberta pelo pin e o passo (3)
            // nascia um SEGUNDO botão idêntico; v160: o PIN é LANÇADOR e
            // fica MONTADO em qualquer mesa — a bolinha é quem fala da
            // mesa corrente; a cobertura segue a MESMA régua de TODAS as
            // mesas, senão o raw duplicado renasce a cada troca)
            for row in s.pins.iter().chain(s.dyns.values()) {
                match &row.act {
                    Act::App { cands, name, .. } => {
                        covered.extend(sock::windows_of_key(&s.snap, cands, name, false))
                    }
                    Act::Raw { key, .. } => covered.extend(sock::raw_windows(&s.snap, key, false)),
                }
            }
            // o cinto canônico (a diretriz: firefox / firefox.desktop /
            // org.mozilla.firefox são O MESMO app — um app_id que casa
            // UM pin nunca vira raw, mesmo que a gramática de foco não
            // tenha coberto a janela por título)
            let pin_ids: Vec<String> = s.pin_ids.iter().cloned().collect();
            // os dinâmicos DESTA rodada também cobrem (antes de existirem)
            for (_, e) in &current {
                covered.extend(sock::windows_of_key(
                    &s.snap,
                    &icons::focus_candidates(e, ""),
                    &e.name,
                    false,
                ));
            }
            for w in s.snap.windows.values() {
                if covered.contains(&w.id) {
                    continue;
                }
                // F10 — o raw que duplicaria um pin não nasce (a prova do
                // `raw entrou: firefox`: o app_id canônico da janela casa
                // o desktop-id de um pin fixado — o indicador de múltiplas
                // janelas e o ciclo por clique seguem no botão do pin)
                if sock::raw_duplica_pin(&w.app_id, &pin_ids) {
                    continue;
                }
                // E195 T4 — A DENYLIST INTERNA (portal + craft-* + elite-*:
                // os diálogos e motores da casa nunca vestem ícone)
                if app_id_negado(&w.app_id) {
                    continue;
                }
                // v165 — o raw também é do app aberto: a janela de
                // QUALQUER mesa nasce botão (a cobertura F10 e a
                // denylist de cima já julgaram o conjunto TODO)
                if let Some((key, name)) = icons::raw_key(&w.app_id, &w.title) {
                    if !raws.iter().any(|(k, _)| k == &key) {
                        raws.push((key, name));
                    }
                } else if !w.app_id.is_empty() || !w.title.trim().is_empty() {
                    // F17 — O DENYLIST FALA UMA VEZ POR SESSÃO (a
                    // evidência do dump-total-135: CENTENAS de linhas
                    // do MESMO 'lxqt-policykit-agent' — um por evento
                    // de janela do diálogo do polkit; a lição é a
                    // mesma do launching_falou E195 T4: o papel fala
                    // na PRIMEIRA vez, o resto é silêncio)
                    negados.push(if w.app_id.is_empty() {
                        w.title.clone()
                    } else {
                        w.app_id.clone()
                    });
                }
            }
        }
    }
    // F17 — o julgamento do DENYLIST FORA do borrow (um por sessão:
    // o papel fala na PRIMEIRA vez que a chave nega; o resto é
    // silêncio — as centenas de linhas do dump-total-135 morrem)
    for nome in &negados {
        if st.borrow_mut().deny_falou.insert(nome.clone()) {
            log(&format!(
                "raw DENYLIST/sem nome: '{}' é diálogo de daemon — \
                 sem botão (E106; a sessão já sabe — não repete, F17)",
                nome
            ));
        }
    }
    // (4) o diff: nada remonta quando nada mudou — v160 · paridade com o
    // Alt+Tab do labwc: o conjunto visível é o da MESA CORRENTE e a
    // troca de mesa muda quem está na vista; o guard é a DIETA (remonta
    // SÓ o que entrou/saiu — a remontagem integral por pulo de era não
    // volta, o conjunto igual segue árvore igual)
    let (dyn_set, raw_set): (HashSet<String>, HashSet<String>) = (
        current.iter().map(|(d, _)| d.clone()).collect(),
        raws.iter().map(|(k, _)| k.clone()).collect(),
    );
    let (old_dyn, old_raw) = {
        let s = st.borrow();
        (
            s.dyns.keys().cloned().collect::<HashSet<_>>(),
            s.raws.keys().cloned().collect::<HashSet<_>>(),
        )
    };
    if dyn_set == old_dyn && raw_set == old_raw {
        return;
    }
    // (5) remonta o que mudou (os botões nascem FORA do borrow_mut)
    let mut new_dyns: HashMap<String, PinRow> = HashMap::new();
    for (did, entry) in current {
        let btn = make_app_button(st, &entry, "", false);
        new_dyns.insert(
            did.clone(),
            PinRow {
                button: btn,
                act: Act::App {
                    did: did.clone(),
                    cmd: icons::exec_ready(&entry),
                    cands: icons::focus_candidates(&entry, ""),
                    name: entry.name.clone(),
                },
            },
        );
    }
    let mut new_raws: HashMap<String, RawRow> = HashMap::new();
    for (key, name) in raws {
        let btn = make_raw_button(st, &key, &name);
        let img = img_do_botao(&btn);
        new_raws.insert(key.clone(), RawRow { button: btn, image: img });
    }
    let mut s = st.borrow_mut();
    for gone in old_dyn.difference(&dyn_set) {
        log(&format!("dinâmico saiu: {gone}"));
    }
    for fresh in dyn_set.difference(&old_dyn) {
        log(&format!("dinâmico entrou: {fresh}"));
    }
    for gone in old_raw.difference(&raw_set) {
        log(&format!("raw saiu: {gone}"));
    }
    for fresh in raw_set.difference(&old_raw) {
        log(&format!("raw entrou: {fresh}"));
    }
    s.dyns = new_dyns;
    s.raws = new_raws;
    repack(&s);
    s.window.set_visible(true);
}

/// v186 (P1.2) — AS QUATRO CLASSES DO INDICADOR (o juízo puro está em
/// sock::estados_indicador; aqui só se veste o botão).
const CLASSES_INDICADOR: [&str; 4] = ["running", "focused", "minimized", "outra-mesa"];

fn aplica_indicadores(btn: &gtk::Button, snap: &sock::Snapshot, janelas: &[u64], mesa: u32) {
    let (running, focused, minimized, outra_mesa) = sock::estados_indicador(snap, janelas, mesa);
    for (classe, liga) in [
        (CLASSES_INDICADOR[0], running),
        (CLASSES_INDICADOR[1], focused),
        (CLASSES_INDICADOR[2], minimized),
        (CLASSES_INDICADOR[3], outra_mesa),
    ] {
        if liga {
            btn.add_css_class(classe);
        } else {
            btn.remove_css_class(classe);
        }
    }
}

/// O INDICADOR DOS QUATRO ESTADOS — running (janela aberta em qualquer
/// mesa), focused (ativada e não minimizada), minimized (todas
/// minimizadas) e outra-mesa (nenhuma na mesa viva). Com o daemon morto
/// TODAS as classes apagam — o vivo() do fio veste o estado morto no
/// tick, o quadro congelado de era nunca mais passa por vivo.
fn update_indicators(s: &State) {
    if !s.tl_alive {
        for row in s.pins.iter().chain(s.dyns.values()) {
            for classe in CLASSES_INDICADOR {
                row.button.remove_css_class(classe);
            }
        }
        for row in s.raws.values() {
            for classe in CLASSES_INDICADOR {
                row.button.remove_css_class(classe);
            }
        }
        return;
    }
    for row in s.pins.iter().chain(s.dyns.values()) {
        let janelas = windows_of_state(s, &row.act, false);
        aplica_indicadores(&row.button, &s.snap, &janelas, s.mesa);
    }
    for (key, row) in s.raws.iter() {
        let janelas = sock::raw_windows(&s.snap, key, false);
        aplica_indicadores(&row.button, &s.snap, &janelas, s.mesa);
    }
}

// ── a pele (o MESMO CSS da casa — ~/.config/elite/dock.css) ───────────

// A pele da pílula: o CSS do usuário (~/.config/elite/dock.css) veste
// POR CIMA da folha mestra embutida (elite-core::THEME_CSS — a MESMA
// fundação de bar/pick: a mestra nunca sai, o override SOMA por baixo
// do cascade — o dono vence em empate, a casa nunca fica pelada).
// 1.0-104 — A MESTRA NUNCA MAIS MORRE NO OVERRIDE (a cura do menu de
// contexto BRANCO: o dock.css de era SUBSTITUÍA a folha inteira e as
// regras `#menuwin` da mestra — a pele escura dos menus —
// morriam com ela; o menu de clique direito nascia com o fundo DEFAULT
// do tema externo. A mestra entra PRIMEIRO, o override vence os
// empates — o menu de camada é da casa em QUALQUER rig, com ou sem override).
thread_local! {
    // v178 (o fechamento da auditoria-178) — o contrato do skel dock.css
    // honrado de VERDADE: o USR2 relê os pins E A PELE. O load de era só
    // empilhava (cada chamada vestia UM provedor novo no display — o
    // antigo seguia vivo no cascade para sempre); o recarregável guarda o
    // corrente, TIRA o antigo do display antes de vestir o novo e o
    // cascade nunca duplica — o override do dono troca no mesmo sinal,
    // sem renascer a dock.
    static PROVEDOR_CSS: RefCell<Option<gtk::CssProvider>> = const { RefCell::new(None) };
}

fn load_css() {
    let mestra = elite_core::THEME_CSS;
    let css = std::fs::read_to_string(css_path()).map(|extra| format!("{mestra}\n{extra}"));
    if css.is_err() {
        log(&format!("CSS ausente ({}) — usando a folha mestra embutida", css_path().display()));
    }
    let css = css.unwrap_or_else(|_| mestra.to_string());
    let provider = gtk::CssProvider::new();
    // E-auditoria 2026-11-22: o load_from_string mora atrás da feature
    // v4_12 no gtk4-rs 0.11 (o CI não liga features de versão) — o
    // load_from_data é a via sempre-presente (deprecated apenas SOB a
    // feature, que não está ligada).
    provider.load_from_data(&css);
    if let Some(display) = gdk::Display::default() {
        let velho = PROVEDOR_CSS.with(|p| p.borrow_mut().replace(provider.clone()));
        if let Some(velho) = &velho {
            gtk::style_context_remove_provider_for_display(&display, velho);
        }
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_USER,
        );
    }
}

