//! elite-core — a FUNDAÇÃO da casa: os contratos tipados que cruzam o
//! bus.sock (áudio, mídia, rede, bluetooth, janelas, jogo), o protocolo
//! JSON estável entre versões e a documentação viva da arquitetura 2.0.

// ═════════════════════════════════════════════════════════════════════════
// elite-core — os CONTRATOS da casa 2.0 (a fundação do workspace unificado)
// ═════════════════════════════════════════════════════════════════════════
// O único lugar onde o estado do desktop tem TIPO: os módulos gráficos
// (craft-bar-rs, craft-dock-rs), o elite-daemon e o craft-dump-rs falam
// a MESMA língua — AudioState, MediaState, NetworkState, BluetoothState,
// GameModeState, WindowInfo, WorkspaceInfo — pelo bus.sock da sessão
// (§elite-core::ipc), com persistência atômica em ~/.config/elite/
// (§elite-core::persist) e a pele única da casa (§THEME_CSS).
//
// Leis que este crate carrega:
//   · std-first: o núcleo compila e testa em QUALQUER lugar (o sandbox
//     sem gtk4 prova os contratos; a gui é feature dos módulos gráficos).
//   · serde + JSON no fio: novos campos são Option — a versão N+1 do
//     daemon nunca quebra a versão N da barra (o fio é lento o bastante).
//   · PT-BR nas faces do produto (L10) — os textos vivem nos módulos
//     gráficos; aqui só a estrutura.
// ═════════════════════════════════════════════════════════════════════════

pub mod bus;
pub mod ipc;
pub mod persist;
// E195 T2 — O MÓDULO rede.rs MORREU COM O NETWORKMANAGER (o enterro com
// substituto vivo: o julgamento da rede mora AGORA no ouvidor ConnMan do
// elite-daemon/src/network.rs — o craft-net, o nmcli e o last-net.state
// de era saíram da árvore no mesmo gesto; a LEI da ethernet vencedora
// segue viva no julga_servicos do ouvidor novo).

// a morada do estado do dono no contrato da raiz (os consumidores falam
// elite_core::elite_config_dir — o caminho é contrato, não detalhe)
pub use persist::elite_config_dir;

use serde::{Deserialize, Serialize};

/// A folha mestra única da casa (Design System ELITE).
/// Barra, dock e popovers embutem ESTE texto — uma pele só, zero drift.
pub const THEME_CSS: &str = include_str!("../assets/theme.css");

/// O caminho do bus da sessão: `/run/user/$UID/elite/bus.sock`.
/// O `ELITE_BUS_DIR` sobrepõe (testes e rigs fora do padrão XDG).
pub fn bus_dir(uid: u32) -> std::path::PathBuf {
    if let Ok(dir) = std::env::var("ELITE_BUS_DIR") {
        return std::path::PathBuf::from(dir);
    }
    let runtime = std::env::var("XDG_RUNTIME_DIR")
        .unwrap_or_else(|_| format!("/run/user/{uid}"));
    std::path::PathBuf::from(runtime).join("elite")
}

pub fn bus_sock_path(uid: u32) -> std::path::PathBuf {
    bus_dir(uid).join("bus.sock")
}

/// O caminho do LOCK DA SESSÃO do elite-daemon (1.0-93 — a ordem do
/// dono, rig da 1.0-92: o `/tmp/elite-daemon-session.lock` sofria
/// `os error 13` — /tmp é MUNDO COMPARTILHADO, com sticky bit e donos
/// de eras; o lock da sessão mora AGORA no tmpfs PRIVADO do dono:
/// `$XDG_RUNTIME_DIR/elite/session.lock` (`/run/user/<uid>/elite/…`).
/// O `ELITE_BUS_DIR` sobrepõe junto com o bus (os testes usam o mesmo
/// endereço; o `/tmp/elite-daemon-session.lock` segue como FALLBACK de
/// último recurso para ambientes sem XDG_RUNTIME_DIR — o daemon decide
/// ao abrir, nunca aqui).
pub fn session_lock_path(uid: u32) -> std::path::PathBuf {
    bus_dir(uid).join("session.lock")
}

/// O FALLBACK de `/tmp` (o último recurso quando o runtime privado
/// não abre — o mundo legado; quem lê decide qual está VIVO).
pub const SESSION_LOCK_FALLBACK: &str = "/tmp/elite-daemon-session.lock";

/// O teto de conexão ao bus (1.0-93 — a ordem do dono: nenhum cliente
/// da casa trava esperando o daemon ocupado; o UDS local conecta em
/// µs, o teto mata a classe dos 49s).
pub const IPC_CONNECT_TETO_MS: u64 = 500;

// ── Contratos de estado (a língua comum) ─────────────────────────────────

/// Áudio: saída padrão + microfone (o wpctl é a fonte; o contrato é o tipo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioState {
    /// volume da saída 0..100 (o piso de 40% do roteador é política do daemon)
    pub sink_volume: u8,
    pub sink_muted: bool,
    pub source_muted: bool,
    /// E195 T5 — o volume REAL do microfone 0..150 lido no wpctl (a
    /// barra exibe "Microfone · XX%" desde o boot; serde default
    /// 0 = o daemon velho sem o campo segue cruzando o fio)
    #[serde(default)]
    pub source_volume: u8,
    /// 'Starship/Matisse HD Audio Controller' | 'Navi 31 HDMI/DP Audio' | …
    pub sink_name: Option<String>,
    /// o HDMI sem alto-falante cedeu para a analógica (marcador E140)
    pub analog_preferred: bool,
    /// 1.0-122 F3 (A-5) — o default é sink BLUETOOTH (bluez_output.*):
    /// o rádio NUNCA veste o rótulo "analógica prioritária" (o dump-121
    /// fotografou 'saída HB200 (61 · analógica prioritária)' — o
    /// fone BT não é fio nenhum); serde default false = o daemon velho
    /// sem o campo segue cruzando o fio
    #[serde(default)]
    pub sink_bluetooth: bool,
    /// F29 T6 (1.0-149) — O PLAY MULTI ATIVO: o sink COMBINADO da casa
    /// (module-combine-sink do PipeWire) é o default e copia o áudio
    /// para TODAS as saídas de hardware da classe alvo; a top bar veste
    /// o glifo/tooltip na hora (serde default false = o daemon velho
    /// sem o campo segue cruzando o fio — o contrato tolera quem não fala)
    #[serde(default)]
    pub play_multi: bool,
}

/// F25 (1.0-145) — Mídia: o player MPRIS SELECIONADO pela arbitragem do
/// daemon (o motor em elite-daemon/src/mpris.rs lê o GetAll de cada
/// player vivo, funde o PropertiesChanged dele e elege UM para a barra).
/// O contrato carrega SÓ o que a pílula consome: `active` (false = a
/// pílula desce sem deixar espaçamento), o bus_name do player, o status
/// estrito (Playing/Paused/Stopped), o título e o artista já
/// normalizados (string vazia = ausente — YouTube, navegador, Stremio e
/// mpv raramente mandam `xesam:artist`) e as três promessas do player
/// (CanGoNext/CanGoPrevious/CanPlay|CanPause). O ticker de posição de
/// era (os campos de posição e duração em µs) morreu com o motor antigo:
/// nenhum Get por segundo, o estado é o que o player ANUNCIA.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MediaState {
    /// há um player com título válido na mesa (false = sem mídia)
    #[serde(default)]
    pub active: bool,
    /// o bus_name do player selecionado (`org.mpris.MediaPlayer2.<id>`
    /// [.instanceNNNN]); None quando inativo
    #[serde(default)]
    pub player_name: Option<String>,
    /// o PlaybackStatus do player selecionado (mapeado estritamente)
    #[serde(default)]
    pub status: MediaStatus,
    /// o `xesam:title` (com trim(); vazio = sem mídia)
    #[serde(default)]
    pub title: String,
    /// o `xesam:artist` (lista unida por ", " ou string única; vazio = ausente)
    #[serde(default)]
    pub artist: String,
    /// CanGoNext do player (desconhecido = true: o verbo segue, o player julga)
    #[serde(default = "default_true")]
    pub can_next: bool,
    /// CanGoPrevious do player (idem)
    #[serde(default = "default_true")]
    pub can_previous: bool,
    /// CanPlay OU CanPause do player (idem)
    #[serde(default = "default_true")]
    pub can_play_pause: bool,
}

/// o default tolerante do fio para os booleanos de mídia (ausente = o
/// player não falou; a barra segue aceitando o gesto)
fn default_true() -> bool {
    true
}

impl MediaState {
    /// o quadro INATIVO (sem player, sem título — a pílula desce)
    pub fn vazio() -> Self {
        Self::default()
    }

    /// o quadro tem o que a pílula mostra? (ativo E título não vazio)
    pub fn visivel(&self) -> bool {
        self.active && !self.title.trim().is_empty()
    }
}

/// F25 (1.0-145) — O PLAYBACKSTATUS ESTRITO do MPRIS: o daemon mapeia
/// só os três valores da especificação; qualquer outra assinatura é
/// ignorada (o estado anterior fica — um player mesquinho nunca derruba
/// o quadro). `stopped` é o estado de descanso.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaStatus {
    Playing,
    Paused,
    #[default]
    Stopped,
}

/// Rede: o botão NUNCA desaparece — estado offline é um estado tipado.
/// E194 T4 — a FOTO COMPLETA para o tooltip do dono (interface · rede ·
/// IP): o censo do daemon coleta o nome da interface e o primeiro IPv4
/// da conexão ativa (os campos nascem com `default` — o fio tolera o
/// daemon velho e vice-versa, a lei dos campos novos da casa).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkState {
    pub kind: NetworkKind,
    /// rótulo humano (a casa nunca mostra 'enp7s0'/'wlan0' cru)
    pub label: Option<String>,
    /// a interface da conexão ativa (E194 T4 — o tooltip fala 'enp7s0')
    #[serde(default)]
    pub iface: Option<String>,
    /// o primeiro IPv4 da conexão ativa (E194 T4 — o tooltip fala o IP)
    #[serde(default)]
    pub ip: Option<String>,
    /// F24 (1.0-144) — A FOTO DO RÁDIO Wi-Fi (Powered do iwd + a
    /// Station conectada + o SSID dela): viaja NO QUADRO INTEIRO,
    /// mesmo quando o CABO vence o juízo — o ícone do MEIO
    /// SELECIONADO na barra lê DAQUI (a evidência do dump-143: com
    /// cabo E Wi-Fi vivos ao mesmo tempo, o vencedor era Cabo e o
    /// glifo do Wi-Fi mentia 'desligado' para um rádio LIGADO e
    /// conectado — o meio exibido nunca mais herda o estado do
    /// vencedor). None = sem rádio/sem iwd (a barra não palpite).
    #[serde(default)]
    pub wifi: Option<WifiEstado>,
}

/// F24 (1.0-144) — O ESTADO DO RÁDIO Wi-Fi separado do vencedor do
/// juízo: `powered` é o net.connman.iwd.Device.Powered DE VERDADE (o
/// LED da placa — rfkill interno do iwd), `conectado` é a Station
/// State == "connected" (com o SSID no bolso para o tooltip do dono
/// ler a rede mesmo com o cabo na mesa).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WifiEstado {
    pub powered: bool,
    pub conectado: bool,
    /// o SSID da rede conectada (None = sem rede conectada)
    pub ssid: Option<String>,
    /// v162 — O SINAL REAL em porcentagem 0-100 (o /proc/net/wireless
    /// do rig veste a régua: link/70; None = sem leitura — o ícone cai
    /// na escada estática de era). A lei do fio: campo NOVO é Option com
    /// serde default (a barra velha lê o quadro novo SEM quebrar).
    #[serde(default)]
    pub sinal: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkKind {
    Cabo,
    Wifi,
    Offline,
}

/// Bluetooth: radio + conexões (a tela certa é o blueman; aqui só o estado).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BluetoothState {
    pub radio_on: bool,
    pub connected: u8,
    /// v162 — A BATERIA do dispositivo conectado em porcentagem 0-100
    /// (org.bluez.Battery1.Percentage do primeiro conectado; None = sem
    /// bateria exposta — o tooltip da barra narra sem poluir a faixa).
    /// A lei do fio: campo NOVO é Option com serde default.
    #[serde(default)]
    pub bateria_bt: Option<u8>,
}

/// GameMode: o pill da barra acende por ESTE contrato (SIGRTMIN+8 hoje;
/// o bus v2 cruza o mesmo estado pelo socket — a barra lê por onde chegar).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameModeState {
    pub active: bool,
    // F24 (1.0-144) — OS CAMPOS MORTOS `game`/`gpu_performance` SAÍRAM:
    // o `game` era o ÚLTIMO fóssil do detector automático de jogos
    // (morto na 1.0-107 — o modo é interruptor MANUAL, a lei F23) e o
    // `gpu_performance` era CÓPIA de `active` (nenhuma informação nova
    // atravessava o fio — a auditoria da FASE 0 nomeou os dois).
    /// F5 (1.0-124) — O PERFIL DE ENERGIA da casa (o scroll do botão de
    /// jogo troca; o governor de CPU e o DPM da GPU nascem DELE quando o
    /// jogo está inativo). serde default = Balanceado: o daemon velho
    /// sem o campo segue cruzando o fio (a lei do fio lento de sempre).
    #[serde(default)]
    pub profile: PowerProfile,
}

/// F5 (1.0-124) — O PERFIL DE ENERGIA da casa (o poder que mora no
/// daemon: o scroll do botão de jogo pede a troca PELO BUS, o daemon
/// aplica o governor de CPU e o nível DPM da GPU DIRETO no sysfs pelo
/// ajudante raiz `elite-power` — ZERO power-profiles-daemon, zero
/// gamemoded no caminho do gesto). O modo de jogo ATIVO sobrepõe o
/// perfil (performance/high), mas o perfil ESCOLHIDO sobrevive e veste
/// no desligar do jogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PowerProfile {
    /// CPU performance · GPU high — o máximo sustentado.
    Performance,
    /// CPU schedutil · GPU auto — o equilíbrio da casa (default).
    #[default]
    Balanced,
    /// CPU powersave · GPU low — a economia de sempre.
    Economy,
}

/// Janela: o toplevel visto pelo compositor (zwlr-foreign-toplevel).
/// O `fullscreen` entra com serde default (o fio tolera quem não fala —
/// a mesma lei dos campos novos como Option, sem quebrar leitores velhos).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowInfo {
    /// o id da CASA (a dock comuta por ele)
    pub id: u32,
    pub app_id: String,
    pub title: Option<String>,
    pub focused: bool,
    pub minimized: bool,
    /// v186 (P1.1) — o estado maximizado do protocolo (byte 0 do State
    /// do zwlr-foreign-toplevel); serde default mantém o fio tolerante
    /// a leitores/daemons de era (mesma lei do fullscreen).
    #[serde(default)]
    pub maximized: bool,
    #[serde(default)]
    pub fullscreen: bool,
    /// 1.0-100 → v165/v186 — A TAG DA MESA APRENDIDA da janela (a
    /// melhor hipótese da casa; None = nunca vista em mesa conhecida).
    /// NÃO é filtro: `na_mesa_viva` combina a presença do protocolo
    /// (`on_current_workspace`) com a tag — presença `Some(true)` vence;
    /// minimizada usa a tag; `Some(false)` é fora do viewport; `None`
    /// cai na tag (None = presumida viva). O `default` mantém o fio
    /// tolerante (daemon velho sem a mesa não quebra o dock novo e
    /// vice-versa).
    #[serde(default)]
    pub desk: Option<u32>,
    /// F11 (1.0-130) — A PRESENÇA NA MESA ATIVA PELA PRÓPRIA JANELA (a
    /// verdade do protocolo `zwlr_foreign_toplevel_handle_v1`: cada
    /// toplevel_id recebe `output_enter` (visível no output) e
    /// `output_leave` (saiu do viewport) — o daemon mantém o conjunto de
    /// outputs onde ESTA janela está entrada e publica o veredito por
    /// id: `Some(true)` = entrada em algum output, `Some(false)` = o
    /// compositor já falou dela e não está em output nenhum, `None` = o
    /// protocolo ainda não falou (a janela nasceu e o `done` inicial
    /// não chegou — o consumidor cai na heurística `desk` de sempre).
    /// NUNCA é herdado de outro toplevel do mesmo app_id.
    #[serde(default)]
    pub on_current_workspace: Option<bool>,
}

/// Workspace atual (o labwc expõe via wayland; a barra v2 mostra por IPC).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceInfo {
    pub current: u32,
    pub count: u32,
    /// nome humano quando o dono nomeou o workspace
    pub label: Option<String>,
}

/// A mensagem que cruza o bus (o único enum no fio — o daemon publica,
/// os clientes assinam; novos verbos entram como variantes novas).
///
/// 2.0 Fase 2 — o fio agora é BIDIRECIONAL: além dos estados publicados,
/// o cliente PEDE (`Req`) e o daemon confirma (`Ack`). O pedido viaja
/// com um `id` crescente por cliente — o Ack casa o pedido sem precisar
/// de correlação de conteúdo (o id é do cliente; o daemon ecoa cru).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum BusMsg {
    Audio(AudioState),
    Media(MediaState),
    Network(NetworkState),
    Bluetooth(BluetoothState),
    GameMode(GameModeState),
    /// o snapshot INTEIRO da dock (a lista cruza de uma vez — a ORDEM é
    /// o anel MRU: índice 0 = janela mais recentemente focada; a dock v2
    /// deriva o rank daqui, sem campo extra no fio)
    Windows { windows: Vec<WindowInfo> },
    Workspace(WorkspaceInfo),
    /// v170.6 — O CENSO DAS SAÍDAS NO FIO (o botão de Projeção da barra
    /// aparece SO com 2+ saídas no ar — a diretriz do dono para o
    /// desktop de UM monitor; o W-p e o menu.xml seguem as portas de
    /// sempre). O daemon conta os globals `wl_output` VIVOS do registry
    /// (o compositor cria/destrói o global com o enable/disable da
    /// saída — o plug/hotplug e o `--off`/`--on` falam aqui) e publica
    /// POR EVENTO (zero polling na barra — a lei da casa).
    Outputs { vivos: u32 },
    /// o cliente diz quem é (o daemon nomeia no papel do dump)
    Hello { who: String },
    /// F20 → v186 (P1.3/P1.4) — O GERENCIADOR CENTRAL DE OVERLAYS NO
    /// FIO: um cliente abriu um overlay de prioridade (menu de
    /// sessão/agenda/popover da top bar/menu de contexto da dock) ou
    /// lançou uma janela EXTERNA (pwvucontrol, blueman-manager…) — o
    /// broadcast é retransmitido a TODAS as superfícies da sessão e cada
    /// uma fecha os SEUS overlays na hora (o `who` nomeia o autor:
    /// ninguém fecha o overlay que ACABOU de abrir). `cards` (default
    /// true no fio) acompanha o pedido: quando false (o toggle do ⏻ que
    /// preserva o card vivo até o alterna ler o pidfile) o chooser NÃO
    /// fecha o próprio card — os menus de camada da barra/dock descem
    /// normalmente. A hierarquia é rígida: sessão/agenda > popovers/menu
    /// de contexto > gaveta de apps > janelas normais.
    FechaOverlays {
        who: String,
        #[serde(default = "default_true")]
        cards: bool,
    },
    /// 2.0 — o veredito de um pedido do cliente (id do Req; ok = o
    /// comando foi ACEITO — o efeito mora no estado publicado a seguir)
    Ack { id: u32, ok: bool },
    /// 2.0 — um pedido do cliente para o daemon (verbos da casa). O
    /// `id` é do CLIENTE (crescente por conexão) — o daemon ecoa no
    /// Ack sem interpretar (a correlação é dever de quem pediu)
    Req { id: u32, req: BusReq },
}

/// Os verbos que o cliente pode pedir ao daemon (2.0). Janela é por id
/// do protocolo (o mesmo id que viaja no `Windows`); mídia fala com o
/// player MPRIS ativo; jogo é o modo manual; a mesa é o SYNC do rc.xml
/// (DeskSet/DeskStep — o registro da troca que o bind JÁ fez; a era do
/// pulo sintetizado morreu com o wlrctl na v160).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BusReq {
    /// focar/restaurar a janela (activate + unset_minimized)
    Activate { id: u32 },
    /// minimizar a janela (o toggle do 2º clique da dock)
    Minimize { id: u32 },
    /// v186 (P1.1) — maximizar/restaurar a janela pelo protocolo
    /// (set_maximized / unset_maximized no handle do toplevel)
    Maximize { id: u32, on: bool },
    /// v186 (P1.1) — tela cheia ligar/desligar pelo protocolo
    /// (set_fullscreen / unset_fullscreen no handle do toplevel)
    Fullscreen { id: u32, on: bool },
    /// fechar a janela (WM_DELETE gracioso pelo handle Wayland)
    Close { id: u32 },
    /// pedir o snapshot INTEIRO agora (o daemon manda Windows + estados)
    Snapshot,
    /// os verbos do player MPRIS ativo (zero playerctl, zero polling)
    Media(MediaCmd),
    /// o modo de jogo manual (o pill da barra clica AQUI)
    Game(GameCmd),
    /// 1.0-100 — O SYNC DA MESA (o audit 99 §4): o labwc fez a troca
    /// (bind do rc.xml com o Execute do sync) — o daemon REGISTRA e
    /// publica, NUNCA sintetiza tecla (a síntese de era morreu com o
    /// wlrctl na v160 — quem pede a mesa é o teclado do dono).
    DeskSet { to: u32 },
    /// 1.0-100 — O passo RELATIVO da mesa ("left" | "right" |
    /// "left-occupied" | "right-occupied"): quem sabe a mesa corrente
    /// é o daemon (o CLI do rc.xml não sabe) — o cálculo com wrap e a
    /// ocupação aprendida moram no workspace.rs.
    DeskStep { dir: String },
    /// 1.0-110 T3 — A SUSPENSÃO NATIVA (o verbo do item "Suspender" da
    /// barra E do craft-suspend): o daemon trava DESACOPLADO, espera a
    /// superfície do lock MAPEADA (teto 3s + assento 400ms) e chama
    /// org.freedesktop.login1.Manager.Suspend(true) pela conexão zbus
    /// system COMPARTILHADA (fallback systemctl suspend) — o caminho
    /// ÚNICO do sono da casa (o journalctl do logind registra a chamada).
    Suspend,
    /// F5 (1.0-124) — O PERFIL DE ENERGIA pelo fio (o scroll do botão de
    /// jogo da barra pede AQUI): o daemon guarda o perfil escolhido,
    /// aplica o governor de CPU + o DPM da GPU pelo sysfs (o modo de
    /// jogo ATIVO sobrepõe até o desligar) e publica o GameMode novo no
    /// MESMO gesto — o tooltip veste o perfil na hora.
    Profile { to: PowerProfile },
    /// F24 (1.0-144) — O RÁDIO Wi-Fi PELO FIO (o DIREITO do botão de
    /// rede da barra pede AQUI): Powered = false/true no
    /// net.connman.iwd.Device DIRETO no D-Bus — o LED da placa apaga
    /// DE VERDADE (o rfkill interno do iwd), a associação paralela
    /// morre na hora e o estado volta pelo PropertiesChanged do
    /// ouvidor (o ícone veste SOZINHO, sem snapshot pedido).
    WifiRadio { on: bool },
    /// F29 (1.0-149) — O CABO PELO FIO (o DIREITO do botão de rede da
    /// barra quando o meio ATIVO é o cabo — a evidência do dump de
    /// 3h50: o cabo segurava a rota padrão com a internet caída e o
    /// dono não tinha COMO soltá-lo pela barra). O daemon veste o
    /// `networkctl down/up` na interface cabeada (a rota padrão cai
    /// com o link — o Wi-Fi assume na hora; o polkit
    /// 50-elite-network.rules autoriza o wheel sem senha: a action
    /// manage-links). O estado volta SOZINHO pelos eventos do
    /// networkd (o ouvidor do censo publica a foto nova — o ícone
    /// veste no mesmo gesto, nunca mudo).
    Ethernet { on: bool },
    /// F29 T6 (1.0-149) — O PLAY MULTI PELO FIO (a diretriz do dono:
    /// tocar em DUAS saídas ao mesmo tempo — fone + caixa, HDMI +
    /// analógica — sem trocar de fio). O daemon cria/Remove o
    /// module-combine-sink do PipeWire (UM sink virtual que copia o
    /// áudio para TODAS as saídas de hardware da classe alvo), veste
    /// o combine como DEFAULT (os streams seguem o default — zero
    /// movimentação por stream) e publica o AudioState.play_multi
    /// na hora; off = o módulo cai e o default de antes VOLTA (o
    /// roteamento inteligente de sempre segue dono da escolha).
    PlayMulti { on: bool },
    /// F33 (1.0-153) — O CENSO DA REDE PELO FIO (a barra ACORDOU do
    /// sono e PERGUNTA: o acordar não gera PropertiesChanged no iwd/
    /// networkd quando a visão do link atravessou o sono inalterada —
    /// o daemon é o ÚNICO ouvidor de rede da casa, E200 F2: o pedido
    /// veste o censo + a publicação INCONDICIONAL no mesmo giro e o
    /// quadro Network novo acende o ícone da barra na hora; a
    /// adição é aditiva — nenhum papel dos outros verbos muda).
    CensoRede,
    /// F31 → v186 (P1.3/P1.4) — O FECHO UNIVERSAL DOS OVERLAYS: a lição
    /// do dump-150 (o item do menu.xml abria a janela nova com a gaveta
    /// travada em cima) virou a porta ÚNICA de todo dismiss da casa. O
    /// pedido veste o caminho COMPLETO no daemon: a gaveta (nwg-drawer)
    /// desce, os cards do chooser e o painel do swaync descem com o
    /// palco, e o `BusMsg::FechaOverlays` é BROADCAST a todos (barras e
    /// docks fecham os menus de camada no mesmo instante). O `who` livra
    /// o autor do eco no fio; o `exceto_pid` é o card do chooser que está
    /// NASCENDO/alternando (o pedido fecha os irmãos sem matar o próprio
    /// autor — o toggle do ⏻ preserva o card novo). `cards` (default true
    /// no fio) diz se o sweep dos cards do chooser acompanha o fecho: o
    /// toggle do ⏻ pede false para preservar o card vivo até o alterna
    /// ler o pidfile; o restante pede true. `painel` (default true)
    /// acompanha o `swaync-client -cp` do fecho: o direito do relógio
    /// pede false porque ELE é o dono do toggle da central (fechar o
    /// painel pelo daemon antes do `-t` do relógio abriria/fecharia na
    /// corrida); todo o resto pede true. Os clientes não guardam mais
    /// `pkill` nem publicação avulsa: chamam ESTE verbo.
    FechaOverlays {
        who: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        exceto_pid: Option<u32>,
        #[serde(default = "default_true")]
        cards: bool,
        #[serde(default = "default_true")]
        painel: bool,
    },
    /// v157 — O PERFIL PELO CABO (o udev `99-elite-power.rules` chama
    /// `elite-daemon cabo` como raiz no plug/unplug do carregador e no
    /// add da BAT*): o daemon LÊ o /sys — bateria, tomada e porcentagem
    /// — e veste o plano do notebook: na bateria o EPP `balance_power`
    /// do amd-pstate-epp OU do intel_pstate (o `power` abaixo de 25%) com
    /// o DPM `low` do amdgpu; na tomada `balance_performance` + `auto`;
    /// o jogo ativo segue mandando (performance/high) e o perfil fica
    /// GUARDADO para o desligar — o mesmo contrato do verbo Profile.
    /// Zero `platform_profile` no caminho: o nó é o energy_performance_preference
    /// de cada CPU e o power_dpm_force_performance_level da GPU. O
    /// desktop (sem BAT*/chassi portátil) é no-op honesto.
    PerfilCabo,
    /// v164 — O GESTO SendToDesktop REGISTRADO (o cinto novo do rc.xml:
    /// `elite-daemon janela-desk N|left|right|left-occupied|right-occupied`
    /// ao lado do `<action name="SendToDesktop" follow="yes"/>` — o
    /// wlr-foreign-toplevel NÃO carrega metadado de workspace e a
    /// janela enviada seguia com a tag VELHA na tabela do daemon: a
    /// dock de outra mesa via a janela "na mesa de era" e o activate
    /// puxava o compositor DE VOLTA — a evidência do dump-profundo-v163
    /// §3). O pedido veste a TABELA AUTORITATIVA: a janela FOCADA mora
    /// na mesa `to` de agora em diante e a corrente veste `to` junto (o
    /// follow do labwc já levou o viewport — registra, NUNCA sintetiza
    /// tecla nem pede activate: o gesto do compositor fez o feito).
    WindowDesk { to: String },
    /// v169 — O RESET DA VIGÍLIA PELO FIO (o menu novo do craft-idle
    /// escreve o idle.conf e pede AQUI: os timers de TELA/TRAVA/SONO
    /// renascem com os valores NOVOS no MESMO instante — a mudança
    /// vale SEM relogin e SEM esperar o próximo ciclo; o craft-idle
    /// chama pelo CLI `elite-daemon idle`). O reset desarma TUDO que
    /// contava e rearma a cadeia do ZERO (a mesma porta do Resumed —
    /// o conf é lido FRESCO na armação de cada ciclo).
    IdleReset,
}

/// Os verbos de mídia (MPRIS) no fio do bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaCmd {
    PlayPause,
    Next,
    Previous,
    /// trazer a janela do player para a frente (o clique direito)
    Focus,
}

/// Os verbos do modo de jogo no fio do bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameCmd {
    On,
    Off,
    Toggle,
    Status,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bus_path_tem_o_uid_do_usuario() {
        // sem env override o caminho mora no /run/user/$UID da casa
        let p = bus_sock_path(1000);
        assert!(p.ends_with("elite/bus.sock"), "caminho errado: {p:?}");
        assert!(p.starts_with("/run/user/1000"));
    }

    #[test]
    fn o_lock_da_sessao_mora_no_tmpfs_do_dono() {
        // 1.0-93 — o lock ISOLADO: /run/user/<uid>/elite/session.lock
        // (o /tmp compartilhado era o os error 13 do rig)
        let p = session_lock_path(1000);
        assert!(p.ends_with("elite/session.lock"), "caminho errado: {p:?}");
        assert!(p.starts_with("/run/user/1000"));
        assert!(!SESSION_LOCK_FALLBACK.contains("run/user"));
        assert_eq!(IPC_CONNECT_TETO_MS, 500);
    }

    #[test]
    fn bus_path_respeita_o_override_de_teste() {
        std::env::set_var("ELITE_BUS_DIR", "/tmp/elite-bus-teste");
        let p = bus_sock_path(0);
        std::env::remove_var("ELITE_BUS_DIR");
        assert_eq!(p, std::path::PathBuf::from("/tmp/elite-bus-teste/bus.sock"));
    }

    #[test]
    fn contratos_cruzam_o_fio_e_voltam_iguais() {
        let audio = AudioState {
            sink_volume: 40,
            sink_muted: false,
            source_muted: true,
            source_volume: 62,
            sink_name: Some("Starship/Matisse HD Audio Controller".into()),
            analog_preferred: true,
            sink_bluetooth: false,
            play_multi: false,
        };
        let msg = BusMsg::Audio(audio.clone());
        let json = serde_json::to_string(&msg).unwrap();
        let back: BusMsg = serde_json::from_str(&json).unwrap();
        assert_eq!(back, msg);

        // 1.0-122 F3 (A-5) — o rádio no fio: o fone BT veste o próprio
        // rótulo e o JSON VELHO (sem o campo) segue parseando — o
        // serde default carrega o daemon de era cruzando o fio novo
        let bt = AudioState {
            sink_volume: 61,
            sink_muted: false,
            source_muted: false,
            source_volume: 0,
            sink_name: Some("HB200".into()),
            analog_preferred: false,
            sink_bluetooth: true,
            play_multi: false,
        };
        let msg_bt = BusMsg::Audio(bt);
        let json_bt = serde_json::to_string(&msg_bt).unwrap();
        let back_bt: BusMsg = serde_json::from_str(&json_bt).unwrap();
        assert_eq!(back_bt, msg_bt);
        // o papel de era (sem sink_bluetooth) ainda cruza o fio (a tag
        // "t":"audio" é a língua do bus — o campo novo carrega o default)
        let json_velho = r#"{"t":"audio","sink_volume":61,"sink_muted":false,"source_muted":false,"source_volume":0,"sink_name":"HB200","analog_preferred":false}"#;
        let era: BusMsg = serde_json::from_str(json_velho).unwrap();
        let BusMsg::Audio(a) = era else { panic!("era") };
        assert!(!a.sink_bluetooth, "o JSON de era carrega o default (false) sem quebrar");

        let win = WindowInfo {
            id: 10,
            app_id: "steam_app_413150".into(),
            title: Some("Stardew Valley".into()),
            focused: true,
            minimized: false,
            maximized: false,
            fullscreen: false,
            desk: Some(3), on_current_workspace: None,
        };
        let msg = BusMsg::Windows { windows: vec![win.clone()] };
        let json = serde_json::to_string(&msg).unwrap();
        let back: BusMsg = serde_json::from_str(&json).unwrap();
        assert_eq!(back, msg);
        // o fio é tolerante: campo novo desconhecido não quebra o leitor velho
        let with_extra = json.replacen(
            "\"windows\":[",
            "\"futuro\":null,\"windows\":[",
            1,
        );
        let back: BusMsg = serde_json::from_str(&with_extra).unwrap();
        assert!(matches!(back, BusMsg::Windows { .. }));
    }

    #[test]
    fn rede_offline_e_um_estado_tipado_e_nao_um_botao_sumido() {
        let st = NetworkState {
            kind: NetworkKind::Offline,
            label: None,
            iface: None,
            ip: None,
            wifi: None,
        };
        let json = serde_json::to_string(&BusMsg::Network(st)).unwrap();
        assert!(json.contains("offline"));
        // E194 T4 — o fio tolera o daemon VELHO sem a foto nova (os
        // campos iface/ip nascem `default`: o leitor novo não quebra com
        // o papel de era — a lei dos campos novos da casa)
        let velho = r#"{"t":"network","kind":"cabo","label":"Cabo"}"#;
        let st: NetworkState = serde_json::from_str(velho).unwrap();
        assert_eq!(st.kind, NetworkKind::Cabo);
        assert!(
            st.iface.is_none() && st.ip.is_none() && st.wifi.is_none(),
            "o papel de era veste sem a foto"
        );
        // F24 (1.0-144) — O RÁDIO NO QUADRO: a foto do Wi-Fi viaja
        // INTEIRA mesmo quando o juíz cala (None) e o papel de ERA
        // segue cruzando — o MEIO SELECIONADO da barra nunca mais
        // herda o estado do vencedor
        let com_radio = r#"{"t":"network","kind":"cabo","label":null,"wifi":{"powered":true,"conectado":true,"ssid":"Natalya Dias"}}"#;
        let st: NetworkState = serde_json::from_str(com_radio).unwrap();
        let w = st.wifi.expect("a foto do rádio no quadro");
        assert!(w.powered && w.conectado);
        assert_eq!(w.ssid.as_deref(), Some("Natalya Dias"));
    }

    #[test]
    fn folha_mestra_tem_os_tokens_da_casa() {
        // a pele única: a paleta e as três famílias vivem no mesmo papel
        // (1.0-109 §2.1: os popovers nativos morreram — a família dos
        // menus é a janela de camada #menuwin, SEMPRE acima da gaveta)
        for token in [
            "@define-color elite-bg",
            "@define-color elite-danger",
            // v170.4 — O POPOVER NATIVO ancorado à top bar (a pele da
            // diretriz: superfície #181825 translúcida e borda #262637
            // vestem @define-color — a R1 segue viva)
            "@define-color elite-popover-surface",
            "@define-color elite-popover-border",
            "#barwindow",
            "#dockbox",
            "#menuwin {",
            "#popoverwin {",
            "button.running",
            "button.focused",
            "button.minimized",
            "button.outra-mesa",
        ] {
            assert!(
                THEME_CSS.contains(token),
                "folha mestra sem o token '{token}'"
            );
        }
        assert!(!THEME_CSS.contains("waybar"), "a era waybar não volta");
    }

    #[test]
    fn os_pedidos_e_acks_cruzam_o_fio_e_voltam_iguais() {
        // 2.0 — o fio bidirecional: os verbos da casa (janela, mídia,
        // jogo, mesa, snapshot) e o eco do veredito
        let pedidos = vec![
            BusReq::Activate { id: 42 },
            BusReq::Minimize { id: 42 },
            BusReq::Maximize { id: 42, on: true },
            BusReq::Maximize { id: 42, on: false },
            BusReq::Fullscreen { id: 42, on: true },
            BusReq::Fullscreen { id: 42, on: false },
            BusReq::Close { id: 7 },
            BusReq::Snapshot,
            BusReq::Media(MediaCmd::PlayPause),
            BusReq::Media(MediaCmd::Next),
            BusReq::Media(MediaCmd::Previous),
            BusReq::Media(MediaCmd::Focus),
            BusReq::Game(GameCmd::On),
            BusReq::Game(GameCmd::Off),
            BusReq::Game(GameCmd::Toggle),
            BusReq::Game(GameCmd::Status),
            // v164 — o cinto do SendToDesktop (a tabela autoritativa
            // ganha a voz do gesto: número direto OU passo relativo)
            BusReq::WindowDesk { to: "3".into() },
            BusReq::WindowDesk { to: "left-occupied".into() },
            // v186 (P1.3/P1.4) — o fecho universal no fio (com e sem o
            // card do chooser preservado pelo pid; sem sweep de cards)
            BusReq::FechaOverlays {
                who: "craft-bar-rs".into(),
                exceto_pid: None,
                cards: true,
                painel: true,
            },
            BusReq::FechaOverlays {
                who: "craft-popover".into(),
                exceto_pid: Some(4242),
                cards: true,
                painel: true,
            },
            BusReq::FechaOverlays {
                who: "craft-bar-rs".into(),
                exceto_pid: None,
                cards: false,
                painel: true,
            },
            BusReq::FechaOverlays {
                who: "craft-bar-rs".into(),
                exceto_pid: None,
                cards: true,
                painel: false,
            },
        ];
        for r in pedidos {
            let msg = BusMsg::Req { id: 77, req: r.clone() };
            let json = serde_json::to_string(&msg).unwrap();
            let back: BusMsg = serde_json::from_str(&json).unwrap();
            assert_eq!(back, msg, "o pedido não sobreviveu ao fio: {json}");
        }
        // v186 — o papel de era (sem `exceto_pid`/`cards`/`painel`) ainda
        // cruza o fio: os campos novos são aditivos (None e true)
        let velho = r#"{"t":"req","id":3,"req":{"fecha_overlays":{"who":"craft-bar-rs"}}}"#;
        let back: BusMsg = serde_json::from_str(velho).unwrap();
        assert!(matches!(
            back,
            BusMsg::Req {
                req: BusReq::FechaOverlays {
                    ref who,
                    exceto_pid: None,
                    cards: true,
                    painel: true,
                },
                ..
            } if who == "craft-bar-rs"
        ), "o pedido de era veste sem os campos novos");
        // o broadcast de era (sem `cards`) veste o default true no fio
        let velho_msg = r#"{"t":"fecha_overlays","who":"craft-popover"}"#;
        let back: BusMsg = serde_json::from_str(velho_msg).unwrap();
        assert_eq!(
            back,
            BusMsg::FechaOverlays {
                who: "craft-popover".into(),
                cards: true,
            },
            "o broadcast de era veste como cards=true"
        );
        let ack = BusMsg::Ack { id: 9, ok: true };
        let json = serde_json::to_string(&ack).unwrap();
        let back: BusMsg = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ack);
        // a tag do fio é a língua da casa (json minúsculo, sem Rust no fio)
        assert!(json.contains("\"ack\""));
    }

    #[test]
    fn a_ordem_do_windows_e_o_anel_mru_do_contrato() {
        // a dock deriva o rank da ORDEM — índice 0 é o topo do MRU; o
        // contrato prova que a lista preserva a ordem no fio
        let snap = BusMsg::Windows {
            windows: vec![
                WindowInfo { id: 1, app_id: "foot".into(), title: None, focused: true, minimized: false, maximized: false, fullscreen: false, desk: None, on_current_workspace: None },
                WindowInfo { id: 2, app_id: "brave-browser".into(), title: Some("Brave".into()), focused: false, minimized: false, maximized: false, fullscreen: false, desk: None, on_current_workspace: None },
                WindowInfo { id: 3, app_id: "foot".into(), title: None, focused: false, minimized: true, maximized: false, fullscreen: true, desk: None, on_current_workspace: None },
            ],
        };
        let json = serde_json::to_string(&snap).unwrap();
        // a ordem id 1,2,3 preservada no texto do fio
        assert!(json.find("\"id\":1").unwrap() < json.find("\"id\":2").unwrap());
        let back: BusMsg = serde_json::from_str(&json).unwrap();
        let BusMsg::Windows { windows } = back else { panic!("não é Windows") };
        assert_eq!(windows[0].id, 1);
        assert!(windows[2].minimized);
        assert!(!windows[2].maximized);
        assert!(windows[2].fullscreen);
    }

    #[test]
    fn v186_window_info_maximized_roundtrip_e_json_de_era() {
        let win = WindowInfo {
            id: 1,
            app_id: "foot".into(),
            title: None,
            focused: false,
            minimized: false,
            maximized: true,
            fullscreen: false,
            desk: None,
            on_current_workspace: None,
        };
        let json = serde_json::to_string(&win).unwrap();
        let back: WindowInfo = serde_json::from_str(&json).unwrap();
        assert!(back.maximized);
        assert_eq!(back, win);
        // daemon/dock de era sem o campo: o default false mantém o fio
        // tolerante (mesma lei dos campos novos da casa)
        let velho = r#"{"id":1,"app_id":"foot","title":null,"focused":false,"minimized":false,"fullscreen":false,"desk":null,"on_current_workspace":null}"#;
        let era: WindowInfo = serde_json::from_str(velho).unwrap();
        assert!(!era.maximized, "JSON de era sem maximized carrega o default false");
    }

    // ── F5 (1.0-124) — o perfil de energia e os controles da mídia ──

    #[test]
    fn f5_o_perfil_de_energia_cruza_o_fio_e_o_papel_de_era_veste() {
        // o quadro NOVO: GameMode com perfil Economy
        let msg = BusMsg::GameMode(GameModeState {
            active: false,
            profile: PowerProfile::Economy,
        });
        let json = serde_json::to_string(&msg).unwrap();
        let back: BusMsg = serde_json::from_str(&json).unwrap();
        assert_eq!(back, msg);
        // a língua do fio é snake_case ("economy", não "Economy")
        assert!(json.contains("\"profile\":\"economy\""), "o perfil viaja em snake_case: {json}");

        // o papel de ERA (sem o campo profile) segue parseando — o
        // default Balanceado carrega o daemon velho cruzando o fio novo
        // F24 — o papel de ERA (campos mortos de F23) segue parseando:
        // serde ignora o desconhecido (o fio lento nas duas direções)
        let velho = r#"{"t":"game_mode","active":true,"game":null,"gpu_performance":true}"#;
        let era: BusMsg = serde_json::from_str(velho).unwrap();
        let BusMsg::GameMode(gm) = era else { panic!("era") };
        assert!(gm.active);
        assert_eq!(gm.profile, PowerProfile::Balanced, "o default do fio é o Balanceado");
    }

    #[test]
    fn f5_o_verbo_profile_viaja_no_fio_com_o_id_do_pedido() {
        let req = BusReq::Profile { to: PowerProfile::Performance };
        let msg = BusMsg::Req { id: 7, req: req.clone() };
        let json = serde_json::to_string(&msg).unwrap();
        let back: BusMsg = serde_json::from_str(&json).unwrap();
        assert_eq!(back, msg);
        // a tag do verbo é "profile" (snake_case, tag externa do BusReq)
        assert!(json.contains("\"req\":{\"profile\":{\"to\":\"performance\"}}"), "o verbo no fio: {json}");
    }

    #[test]
    fn f33_o_verbo_censo_rede_cruza_o_fio_e_volta_igual() {
        // F33 — o verbo novo da barra que ACORDOU: a tag é a língua
        // snake_case do fio ("censo_rede", tag unitária como o Snapshot)
        // e o papel VELHO dos outros verbos segue idêntico (a adição é
        // ADITIVA — o enum só GANHA braço, nenhuma serialização muda)
        let msg = BusMsg::Req { id: 33, req: BusReq::CensoRede };
        let json = serde_json::to_string(&msg).unwrap();
        let back: BusMsg = serde_json::from_str(&json).unwrap();
        assert_eq!(back, msg, "o verbo não sobreviveu ao fio: {json}");
        assert!(json.contains("\"censo_rede\""), "a tag do verbo no fio: {json}");
        // os vizinhos de sempre seguem cruzando IGUAIS (a prova de que
        // a adição não mexeu no papel dos outros)
        let vizinho = BusMsg::Req { id: 34, req: BusReq::Ethernet { on: true } };
        let json_v = serde_json::to_string(&vizinho).unwrap();
        let back_v: BusMsg = serde_json::from_str(&json_v).unwrap();
        assert_eq!(back_v, vizinho);
        assert!(json_v.contains("\"ethernet\":{\"on\":true}"), "o vizinho no fio: {json_v}");
    }

    #[test]
    fn f25_a_midia_carrega_o_contrato_da_pilula_com_defaults_tolerantes() {
        let m = MediaState {
            active: true,
            player_name: Some("org.mpris.MediaPlayer2.brave.instance10559".into()),
            status: MediaStatus::Paused,
            title: "GALO VÉIO — ZELDA MULTIPLAYER 🎮🔥".into(),
            artist: String::new(),
            can_previous: true,
            can_next: false,
            can_play_pause: true,
        };
        let json = serde_json::to_string(&BusMsg::Media(m.clone())).unwrap();
        let back: BusMsg = serde_json::from_str(&json).unwrap();
        assert_eq!(back, BusMsg::Media(m));
        // o status viaja em snake_case e o título com emoji cruza inteiro
        assert!(json.contains("\"status\":\"paused\""), "o status no fio: {json}");
        assert!(json.contains("🎮🔥"), "o emoji no fio: {json}");
        // o quadro inativo: active=false, sem player, Stopped — e NÃO é visível
        let vazio = MediaState::vazio();
        assert!(!vazio.active);
        assert_eq!(vazio.status, MediaStatus::Stopped);
        assert!(vazio.player_name.is_none());
        assert!(!vazio.visivel());
        // ativo com título vazio também não veste a pílula (a regra da aba fechada)
        let sem_titulo = MediaState { active: true, ..MediaState::vazio() };
        assert!(!sem_titulo.visivel());
        // o papel SEM os controles: os defaults tolerantes vestem (o
        // daemon que não leu Can* nunca desarma o gesto da barra)
        let sem_controles: BusMsg = serde_json::from_str(
            r#"{"t":"media","active":true,"player_name":"org.mpris.MediaPlayer2.mpv","status":"playing","title":"T","artist":""}"#,
        )
        .unwrap();
        let BusMsg::Media(m) = sem_controles else { panic!("media") };
        assert!(m.can_next && m.can_previous && m.can_play_pause);
        // a pílula só veste o quadro VISÍVEL: ativo E título não vazio
        assert!(!MediaState::vazio().visivel());
        assert!(!MediaState { active: true, ..MediaState::vazio() }.visivel());
        assert!(MediaState { active: true, title: "T".into(), ..MediaState::vazio() }.visivel());
    }
}
