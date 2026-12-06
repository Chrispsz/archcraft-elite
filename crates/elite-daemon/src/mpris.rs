//! elite-daemon — mpris.rs (1.0-145 · F25) — O PLAYER MPRIS REESCRITO DO ZERO
//!
//! O motor D-Bus REATIVO e Limpo: a mesa dos players vivos, o estado
//! canônico de cada um (GetAll + PropertiesChanged) e a arbitragem
//! determinística de quem veste a pílula da top bar.

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — mpris.rs (F25 · 1.0-145) — O PLAYER MPRIS REESCRITO DO ZERO
// ═════════════════════════════════════════════════════════════════════════
// A EVIDÊNCIA (a bancada real após a 1.0-143 e a 1.0-144): o player MPRIS
// continuava falhando — metadados CONGELADOS ao fechar abas de navegador,
// perda de informação ao pausar ou trocar de faixa, dessincronização entre
// múltiplos players e estados fantasmas na top bar. A perícia do código de
// era nomeou as causas: o motor acumulava camadas de heurística
// (cache fundido com `.or()` por campo, carência de 5s, "graça" de 900ms,
// card congelado do mensageiro, Stopped transitório, ticker de posição)
// que se contradictiziam — o campo vazio não vencia o cache, o cache não
// morria com o juízo None, e o título de uma aba FECHADA sobrevivia
// para sempre.
//
// A LEI NOVA (a especificação org.mpris.MediaPlayer2 + a crate zbus 4):
//   1. DESCOBERTA E CICLO DE VIDA — `ListNames` no nascimento registra
//      todo `org.mpris.MediaPlayer2.*` com dono; o sinal
//      `org.freedesktop.DBus.NameOwnerChanged` registra o player que nasce
//      e APAGA da memória o que morreu (zero referência morta).
//   2. ESTADO CANÔNICO POR PLAYER — `Properties.GetAll` no descobrimento
//      (PlaybackStatus, Metadata, CanGoNext, CanGoPrevious, CanPlay,
//      CanPause) e `PropertiesChanged` em seguida: o sinal PARCIAL atualiza
//      SÓ o que veio (o PlaybackStatus sozinho NUNCA apaga o Metadata); a
//      chave Metadata PRESENTE substitui a ficha INTEIRA (um vídeo sem
//      `xesam:artist` não herda o artista da música anterior); Metadata
//      vazio ou sem `xesam:title` não vazio ZERA a ficha na hora (a aba
//      fechada do navegador nunca mais congela o título).
//   3. ARBITRAGEM DETERMINÍSTICA — cada player tem estado independente; a
//      pílula veste (a) o player TOCANDO com título válido que anunciou a
//      reprodução mais recentemente, (b) senão o PAUSADO com título válido
//      mais recentemente atualizado, (c) senão o quadro inativo.
//   4. COMANDOS ASSÍNCRONOS — PlayPause/Next/Previous saem por thread
//      própria direto ao bus_name do player SELECIONADO (o loop do bus.sock
//      nunca espera o player; o erro de um player que fechou é silêncio).
//
// O ENVELOPE DOS SINAIS: o barramento assina o sender com o nome ÚNICO do
// remetente (":1.42"), nunca com o nome bem-conhecido — a mesa mantém o
// tradutor dono → bus_name alimentado pelo GetNameOwner do censo e pelo
// (nome, dono_velho, dono_novo) do NameOwnerChanged.
// ═════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use elite_core::{MediaCmd, MediaState, MediaStatus};
use zbus::zvariant::{Dict, OwnedValue, Value};

/// o prefixo dos nomes MPRIS no barramento
pub const PREFIXO_MPRIS: &str = "org.mpris.MediaPlayer2.";
/// a interface do player (as propriedades e os verbos)
pub const IFACE_PLAYER: &str = "org.mpris.MediaPlayer2.Player";
/// a interface de propriedades (o GetAll canônico)
const IFACE_PROPS: &str = "org.freedesktop.DBus.Properties";
/// o caminho único do MPRIS
const CAMINHO: &str = "/org/mpris/MediaPlayer2";

/// a janela do refresco pós-comando (o Brave nem sempre avisa o ▶/⏸ — a
/// releitura GetAll veste o estado REAL depois do gesto; a rajada de
/// scroll vira UMA releitura)
const REFRESCO_MS: u64 = 200;

/// F28 (1.0-148) — a cadência do RECENSO anti-zumbi (ListNames no bus
/// local a cada 5s: o estado fantasma morre com idade máxima de 5s —
/// barato de mais para a certeza, raro de mais para incomodar)
pub const RECENSO_S: u64 = 5;

/// A MESA: os players vivos com o estado canônico de cada um, o tradutor
/// dono → bus_name e o player que a pílula veste.
#[derive(Debug, Default)]
pub struct Mesa {
    /// bus_name → estado canônico
    players: HashMap<String, Player>,
    /// nome único do barramento (":1.42") → bus_name (o envelope dos sinais)
    donos: HashMap<String, String>,
    /// o player eleito na última arbitragem (o alvo dos verbos)
    pub selecionado: Option<String>,
}

/// o PlaybackStatus estrito da especificação
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tocada {
    Tocando,
    Pausado,
    #[default]
    Parado,
}

impl Tocada {
    /// o mapeamento ESTRITO: só os três valores da especificação
    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "Playing" => Some(Self::Tocando),
            "Paused" => Some(Self::Pausado),
            "Stopped" => Some(Self::Parado),
            _ => None,
        }
    }

    pub fn contrato(self) -> MediaStatus {
        match self {
            Self::Tocando => MediaStatus::Playing,
            Self::Pausado => MediaStatus::Paused,
            Self::Parado => MediaStatus::Stopped,
        }
    }
}

/// a ficha da faixa (título e artista já normalizados; vazio = ausente)
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ficha {
    pub titulo: String,
    pub artista: String,
}

impl Ficha {
    pub fn com_titulo(&self) -> bool {
        !self.titulo.is_empty()
    }
}

/// o estado canônico de UM player
#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub tocada: Tocada,
    pub ficha: Ficha,
    pub pode_proxima: Option<bool>,
    pub pode_anterior: Option<bool>,
    pub pode_tocar: Option<bool>,
    pub pode_pausar: Option<bool>,
    /// a época do último anúncio de TOCANDO (o desempate entre tocando)
    pub tocou_em: u64,
    /// a época da última atualização (o desempate entre pausados)
    pub atualizado_em: u64,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            tocada: Tocada::Parado,
            ficha: Ficha::default(),
            pode_proxima: None,
            pode_anterior: None,
            pode_tocar: None,
            pode_pausar: None,
            tocou_em: 0,
            atualizado_em: 0,
        }
    }
}

impl Player {
    /// o título é válido (não vazio)?
    pub fn com_titulo(&self) -> bool {
        self.ficha.com_titulo()
    }
}

/// um delta de propriedades (o PropertiesChanged parcial): None = a chave
/// NÃO veio no sinal (o estado anterior fica)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Delta {
    pub tocada: Option<Tocada>,
    /// Some(ficha) = a chave Metadata VEIO (substituição integral, mesmo vazia)
    pub ficha: Option<Ficha>,
    pub pode_proxima: Option<bool>,
    pub pode_anterior: Option<bool>,
    pub pode_tocar: Option<bool>,
    pub pode_pausar: Option<bool>,
}

impl Delta {
    /// o sinal pede releitura? (propriedade INVALIDADA — a especificação
    /// manda reler pelo Get/GetAll)
    pub fn precisa_reler(invalidadas: &[String]) -> bool {
        invalidadas.iter().any(|k| {
            matches!(
                k.as_str(),
                "PlaybackStatus" | "Metadata" | "CanGoNext" | "CanGoPrevious" | "CanPlay" | "CanPause"
            )
        })
    }
}

// ── A EXTRAÇÃO DEFENSIVA DOS VARIANTS D-BUS ────────────────────────────────

/// o artista: `Array<String>` (itens não vazios unidos por ", ") OU string
/// única; qualquer outra assinatura é ausência
pub fn artista_de_valor(valor: &Value<'_>) -> String {
    // um variant embrulhado (Value::Value) é desembrulhado antes do juízo
    let valor = match valor {
        Value::Value(embrulho) => embrulho,
        valor => valor,
    };
    match valor {
        Value::Array(lista) => lista
            .iter()
            .filter_map(|item| item.downcast_ref::<String>().ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        _ => valor
            .downcast_ref::<String>()
            .ok()
            .map(|s| s.trim().to_string())
            .unwrap_or_default(),
    }
}

/// a ficha de um valor `Metadata` (a{sv}): título com trim(); artista pela
/// regra de cima. Metadata vazio, sem `xesam:title` ou com título vazio
/// ZERA a ficha (o artista órfão nunca veste — a regra da aba fechada).
pub fn ficha_de_valor(valor: &Value<'_>) -> Ficha {
    let mut ficha = Ficha::default();
    if let Ok(dict) = valor.downcast_ref::<Dict>() {
        for (chave, item) in dict.iter() {
            let Ok(chave) = chave.downcast_ref::<String>() else { continue };
            match chave.as_str() {
                "xesam:title" => {
                    ficha.titulo = item
                        .downcast_ref::<String>()
                        .map(|t| t.trim().to_string())
                        .unwrap_or_default();
                }
                "xesam:artist" => ficha.artista = artista_de_valor(item),
                _ => {}
            }
        }
    }
    if ficha.com_titulo() {
        ficha
    } else {
        Ficha::default()
    }
}

/// o delta de um dict de propriedades (GetAll ou o dict do
/// PropertiesChanged): chave por chave, o campo não pedido é silêncio
pub fn delta_de_dict(dict: &HashMap<String, OwnedValue>) -> Delta {
    let bool_de = |chave: &str| dict.get(chave).and_then(|v| v.downcast_ref::<bool>().ok());
    Delta {
        tocada: dict
            .get("PlaybackStatus")
            .and_then(|v| v.downcast_ref::<String>().ok())
            .and_then(|s| Tocada::de_texto(&s)),
        ficha: dict.get("Metadata").map(|v| ficha_de_valor(v)),
        pode_proxima: bool_de("CanGoNext"),
        pode_anterior: bool_de("CanGoPrevious"),
        pode_tocar: bool_de("CanPlay"),
        pode_pausar: bool_de("CanPause"),
    }
}

// ── A PRIVACIDADE QUE SOBREVIVE (F8 · 1.0-127) ─────────────────────────────

/// os players de NAVEGADOR (a ficha deles é a aba que estiver tocando —
/// o mensageiro mora aí)
pub const NAVEGADORES: [&str; 5] = ["firefox", "brave", "chromium", "google-chrome", "zen"];

/// as PALAVRAS DE SIGILO (case-insensitive, substring no título): o dono
/// escuta mídia, não conversa — o ping do mensageiro nunca veste a pílula
pub const PALAVRAS_SIGILO: [&str; 7] = ["whatsapp", "telegram", "discord", "messenger", "signal", "meet.google", "microsoft teams"];

/// o BASE do player ("org.mpris.MediaPlayer2.brave.instance10559" →
/// "brave"; o sufixo .instanceNNNN é o envelope da instância)
pub fn player_base(player: &str) -> &str {
    let sem_prefixo = player.strip_prefix(PREFIXO_MPRIS).unwrap_or(player);
    match sem_prefixo.rfind(".instance") {
        Some(pos) => &sem_prefixo[..pos],
        None => sem_prefixo,
    }
}

/// o fantasma do playerctl (o daemon duplicado que registra um player
/// espelho — ele NUNCA é player da casa)
pub fn eh_fantasma(player: &str) -> bool {
    player_base(player) == "playerctld"
}

/// a ficha de um NAVEGADOR delata mensageiro? (a camada 1 de sempre: a
/// rejeição é imediata — o "(11) WhatsApp" de aba de navegador nunca veste
/// a pílula da barra)
pub fn ficha_sigilosa(player: &str, ficha: &Ficha) -> bool {
    let base = player_base(player);
    if !NAVEGADORES.contains(&base) {
        return false;
    }
    let texto = format!("{} {}", ficha.titulo, ficha.artista).to_lowercase();
    PALAVRAS_SIGILO.iter().any(|p| texto.contains(p))
}

impl Mesa {
    pub fn new() -> Self {
        Self::default()
    }

    /// registra o player com o dono ÚNICO dele (o envelope dos sinais)
    pub fn registra(&mut self, nome: &str, dono: &str) {
        if eh_fantasma(nome) {
            return;
        }
        // o nome re-usado: o dono antigo sai do tradutor
        self.donos.retain(|_, n| n != nome);
        self.donos.insert(dono.to_string(), nome.to_string());
        self.players.entry(nome.to_string()).or_default();
    }

    /// o player morreu (NameOwnerChanged sem dono): a memória dele sai
    /// INTEIRA — estado, tradução e a seleção
    pub fn remove(&mut self, nome: &str) {
        self.players.remove(nome);
        self.donos.retain(|_, n| n != nome);
        if self.selecionado.as_deref() == Some(nome) {
            self.selecionado = None;
        }
    }

    /// F28 (1.0-148) — O RECENSO CEIFA OS ZUMBIS (a prova do
    /// dossiê-unificado: o player que TRAVOU — processo vivo, bus vivo,
    /// SINAL nenhum — ficava "Tocando" na pílula PARA SEMPRE; o censo
    /// de arranque nunca mais rodava e o NameOwnerChanged só fala na
    /// MORTE honesta do nome; queda do bus da sessão idem — a MESA
    /// antiga sobrevivia até o sinal que nunca vinha). A ceifa é o
    /// espelho do `remove` em SÉRIE: quem não mora na lista de nomes
    /// VIVOS do barramento sai INTEIRO (estado, tradução, seleção).
    /// Devolve os nomes ceifados (o recenso loga e publica quem saiu).
    pub fn ceifa(&mut self, vivos: &[String]) -> Vec<String> {
        let mortos: Vec<String> = self
            .players
            .keys()
            .filter(|nome| !vivos.contains(nome))
            .cloned()
            .collect();
        for nome in &mortos {
            self.remove(nome);
        }
        mortos
    }

    /// o bus_name do remetente único do envelope (":1.42")
    pub fn nome_do_dono(&self, dono: &str) -> Option<&str> {
        self.donos.get(dono).map(String::as_str)
    }

    /// aplica um delta ao estado canônico do player: o que veio vence, o
    /// que não veio fica (o PlaybackStatus sozinho nunca apaga a ficha)
    pub fn aplica(&mut self, nome: &str, delta: &Delta, epoca: u64) {
        let Some(player) = self.players.get_mut(nome) else { return };
        if let Some(tocada) = delta.tocada {
            player.tocada = tocada;
            if tocada == Tocada::Tocando {
                player.tocou_em = epoca; // o anúncio de reprodução mais recente
            }
        }
        if let Some(ficha) = &delta.ficha {
            player.ficha = ficha.clone(); // substituição INTEGRAL (inclusive a vazia)
        }
        player.pode_proxima = delta.pode_proxima.or(player.pode_proxima);
        player.pode_anterior = delta.pode_anterior.or(player.pode_anterior);
        player.pode_tocar = delta.pode_tocar.or(player.pode_tocar);
        player.pode_pausar = delta.pode_pausar.or(player.pode_pausar);
        player.atualizado_em = epoca;
    }

    /// A ARBITRAGEM: quem veste a pílula agora?
    pub fn elege(&self) -> Option<(&String, &Player)> {
        let elegivel = |(nome, player): &(&String, &Player)| {
            player.com_titulo() && !ficha_sigilosa(nome, &player.ficha)
        };
        // (1) TOCANDO com título — vence o que anunciou a reprodução mais
        //     recentemente
        self.players
            .iter()
            .filter(|par| elegivel(par) && par.1.tocada == Tocada::Tocando)
            .max_by_key(|(_, p)| p.tocou_em)
            // (2) senão o PAUSADO com título — o mais recentemente atualizado
            .or_else(|| {
                self.players
                    .iter()
                    .filter(|par| elegivel(par) && par.1.tocada == Tocada::Pausado)
                    .max_by_key(|(_, p)| p.atualizado_em)
            })
    }

    /// o quadro que cruza o fio (o eleito, ou o inativo)
    pub fn quadro(&self) -> MediaState {
        match self.elege() {
            Some((nome, p)) => MediaState {
                active: true,
                player_name: Some(nome.clone()),
                status: p.tocada.contrato(),
                title: p.ficha.titulo.clone(),
                artist: p.ficha.artista.clone(),
                can_next: p.pode_proxima.unwrap_or(true),
                can_previous: p.pode_anterior.unwrap_or(true),
                can_play_pause: p.pode_tocar.unwrap_or(true) || p.pode_pausar.unwrap_or(true),
            },
            None => MediaState::vazio(),
        }
    }
}

// ── O ESTADO GLOBAL E A PUBLICAÇÃO ─────────────────────────────────────────

static MESA: LazyLock<Mutex<Mesa>> = LazyLock::new(|| Mutex::new(Mesa::new()));

/// a época dos anúncios (cada sinal aplicado avança — os desempates da
/// arbitragem comparam épocas, nunca relógios)
static EPOCA: AtomicU64 = AtomicU64::new(0);

/// o último quadro publicado (a publicação é idempotente: quadro igual
/// não repete o broadcast)
static PUBLICADO: Mutex<Option<MediaState>> = Mutex::new(None);

/// o canal do refresco pós-comando (ver thread())
static REFRESCO_TX: Mutex<Option<mpsc::Sender<String>>> = Mutex::new(None);

/// o estado atual (o snapshot de boas-vindas e os testes)
pub fn estado() -> MediaState {
    MESA.lock().unwrap_or_else(|e| e.into_inner()).quadro()
}

/// a mídia está TOCANDO? (o inibidor da vigília pergunta)
pub fn tocando() -> bool {
    let quadro = estado();
    quadro.active && quadro.status == MediaStatus::Playing
}

/// A PUBLICAÇÃO: re-elege, guarda o selecionado (o alvo dos verbos) e
/// transmite aos clientes do bus.sock — só quando o quadro MUDOU.
pub fn publica() {
    let quadro = {
        let mut mesa = MESA.lock().unwrap_or_else(|e| e.into_inner());
        mesa.selecionado = mesa.elege().map(|(nome, _)| nome.clone());
        mesa.quadro()
    };
    let mut publicado = PUBLICADO.lock().unwrap_or_else(|e| e.into_inner());
    if *publicado == Some(quadro.clone()) {
        return;
    }
    *publicado = Some(quadro.clone());
    drop(publicado);
    crate::nucleo::pub_bus(&elite_core::BusMsg::Media(quadro));
}

/// o bus_name do player SELECIONADO (o alvo dos verbos)
pub fn selecionado() -> Option<String> {
    MESA.lock().unwrap_or_else(|e| e.into_inner()).selecionado.clone()
}

/// F27 (1.0-147) — o TÍTULO da faixa do player SELECIONADO (a
/// identidade da JANELA ISOLADA do player: o foco da pílula casa o
/// toplevel por ELE — "Hotel California | YouTube Music" — antes da
/// identidade genérica do app; vazio/ausente = sem título, a escada
/// de identidade de sempre decide)
pub fn titulo_selecionado() -> Option<String> {
    let mesa = MESA.lock().unwrap_or_else(|e| e.into_inner());
    let nome = mesa.selecionado.as_deref()?;
    let titulo = mesa.players.get(nome)?.ficha.titulo.trim().to_string();
    (!titulo.is_empty()).then_some(titulo)
}

/// a SÉRIE dos testes que tocam a MESA global (o player mock vivo e o
/// snapshot do núcleo nunca disputam a mesa um do outro)
#[cfg(test)]
pub static SERIE: Mutex<()> = Mutex::new(());

/// semeia a mesa global para OUTRO teste (o snapshot de boas-vindas do
/// núcleo): a mesa nasce limpa com UM player no estado pedido
#[cfg(test)]
pub fn semeia_para_teste(player: &str, tocada: Tocada, ficha: Ficha) {
    let mut mesa = MESA.lock().unwrap_or_else(|e| e.into_inner());
    *mesa = Mesa::new();
    mesa.registra(player, ":1.1");
    mesa.aplica(player, &Delta { tocada: Some(tocada), ficha: Some(ficha), ..Delta::default() }, 1);
}

/// aplica um delta vindo do D-Bus e publica
fn aplica_e_publica(nome: &str, delta: &Delta) {
    let epoca = EPOCA.fetch_add(1, Ordering::SeqCst) + 1;
    MESA.lock().unwrap_or_else(|e| e.into_inner()).aplica(nome, delta, epoca);
    publica();
}

// ── OS VERBOS ──────────────────────────────────────────────────────────────

/// OS VERBOS no player SELECIONADO: a chamada D-Bus sai por thread própria
/// (o despacho do bus.sock nunca espera o player) e o erro de um player
/// que fechou no meio do caminho é silêncio honesto.
pub fn cmd(verb: MediaCmd) -> bool {
    let Some(player) = selecionado() else {
        return false;
    };
    let metodo = match verb {
        MediaCmd::PlayPause => "PlayPause",
        MediaCmd::Next => "Next",
        MediaCmd::Previous => "Previous",
        // o direito da barra: Raise + PID/DesktopEntry + foco (a escada de
        // sempre da wayland — o clique direito nunca é gesto mudo)
        MediaCmd::Focus => return foca_o_player(&player),
    };
    let nasceu = std::thread::Builder::new()
        .name("elite-mpris-verbo".into())
        .spawn({
            let player = player.clone();
            move || envia_verbo(&player, metodo)
        })
        .is_ok();
    if nasceu {
        agenda_refresco(&player);
    }
    nasceu
}

/// UMA chamada D-Bus ao player (o verbo cru — o Ack do bus não depende
/// dela; o papel nomeia o fracasso)
fn envia_verbo(player: &str, metodo: &str) -> bool {
    let Ok(c) = zbus::blocking::Connection::session() else {
        return false;
    };
    let Ok(proxy) = zbus::blocking::Proxy::new(&c, player, CAMINHO, IFACE_PLAYER) else {
        return false;
    };
    match proxy.call_noreply::<_, ()>(metodo, &()) {
        Ok(()) => true,
        Err(erro) => {
            eprintln!("elite-daemon: mpris verbo {metodo} em {player} falhou ({erro}) — o player fechou ou recusou, o estado segue pelos sinais");
            false
        }
    }
}

/// agenda o refresco coalescido do player do comando: UM nome no canal, a
/// thread do refresco drena a rajada e RE-LÊ o GetAll dele (o Brave que
/// não avisa o ▶/⏸ veste o estado REAL depois do gesto)
fn agenda_refresco(player: &str) {
    if let Some(tx) = REFRESCO_TX.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = tx.send(player.to_string());
    }
}

/// o clique direito de verdade: o Raise do MPRIS (melhor esforço) e o foco
/// pela ficha mais rica — o DesktopEntry do player, o base do bus_name e
/// o comm do /proc do PID resolvido pelo barramento
/// F27 (1.0-147) — O TÍTULO DA FAIXA ENTRA NA FRENTE DA ESCADA: a
/// evidência do trace do dossiê-v2 (o clique na pílula só fazia o
/// Raise no org.mpris.MediaPlayer2.firefox.instance_1_35 — e a mídia
/// tocando numa janela ISOLADA do navegador nunca recebia foco): o
/// toplevel do player carrega o TÍTULO da faixa no nome da janela
/// ("Hotel California | YouTube Music"); a PRIMEIRA passada casa a
/// janela pelo TÍTULO (a mais específica — a janela isolada), e SÓ
/// se nenhuma veste é que a identidade genérica do app (DesktopEntry,
/// base do bus_name, comm) decide — sem o título na frente, o MRU
/// entregaria a janela PRINCIPAL do navegador (a primeira que casa
/// "firefox") e a janela do player seguiria no fundo.
fn foca_o_player(player: &str) -> bool {
    if let Ok(c) = zbus::blocking::Connection::session() {
        if let Ok(p) = zbus::blocking::Proxy::new(&c, player, CAMINHO, "org.mpris.MediaPlayer2") {
            let _ = p.call_noreply::<_, ()>("Raise", &());
        }
    }
    // F27 — A PASSADA DO TÍTULO (a janela isolada do player): títulos
    // curtos demais (≤ 3 caracteres) não provam nada — um "TV" casaria
    // qualquer janela com as letras; o juízo pede prova MÍNIMA
    if let Some(titulo) = titulo_selecionado() {
        let t = titulo.trim();
        // 1.0-148 CI — o collapsible_if do clippy: um juízo só, uma linha só
        if t.chars().count() > 3
            && crate::wayland::foca_player_multi(&[t.to_string()])
        {
            return true; // a janela do player achada pelo título da faixa
        }
    }
    let mut candidatos: Vec<String> = Vec::new();
    if let Some(entry) = le_desktop_entry(player) {
        candidatos.push(entry);
    }
    candidatos.push(player_base(player).to_string());
    if let Some(pid) = pid_do_bus_name(player) {
        if let Some(comm) = comm_do_pid(pid) {
            candidatos.push(comm);
        }
    }
    crate::wayland::foca_player_multi(&candidatos)
}

/// o DesktopEntry do player (o nome de app que o .desktop jurou)
fn le_desktop_entry(player: &str) -> Option<String> {
    let c = zbus::blocking::Connection::session().ok()?;
    let p = zbus::blocking::Proxy::new(&c, player, CAMINHO, IFACE_PROPS).ok()?;
    let valor: OwnedValue = p.call("Get", &("org.mpris.MediaPlayer2", "DesktopEntry")).ok()?;
    valor.downcast_ref::<String>().ok()
}

/// o PID do bus_name PELO BARRAMENTO (GetConnectionUnixProcessID)
fn pid_do_bus_name(player: &str) -> Option<u32> {
    let c = zbus::blocking::Connection::session().ok()?;
    let p = zbus::blocking::Proxy::new(&c, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus").ok()?;
    let (pid,) = p.call::<_, _, (u32,)>("GetConnectionUnixProcessID", &(player.to_string())).ok()?;
    Some(pid)
}

/// o COMM do /proc (o nome do processo pelo kernel)
fn comm_do_pid(pid: u32) -> Option<String> {
    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
    let comm = comm.trim();
    (!comm.is_empty()).then(|| comm.to_string())
}

// ── O MOTOR D-BUS ──────────────────────────────────────────────────────────

/// A LEITURA CANÔNICA de um player (Properties.GetAll da interface do
/// player) aplicada à mesa. Err = o player não respondeu (fechou ou
/// trancou): o estado dele fica como está — erro de leitura NUNCA é fim.
pub fn hidrata(c: &zbus::blocking::Connection, player: &str) -> zbus::Result<()> {
    let proxy = zbus::blocking::Proxy::new(c, player, CAMINHO, IFACE_PROPS)?;
    let dict: HashMap<String, OwnedValue> = proxy.call("GetAll", &(IFACE_PLAYER,))?;
    aplica_e_publica(player, &delta_de_dict(&dict));
    Ok(())
}

/// o dono ÚNICO de um nome bem-conhecido (GetNameOwner): None = o nome
/// está sem dono (o player morreu no meio da pergunta)
fn dono_do_nome(dbus: &zbus::blocking::fdo::DBusProxy<'_>, nome: &str) -> Option<String> {
    let bus = zbus::names::BusName::try_from(nome).ok()?;
    dbus.get_name_owner(bus).ok().map(|d| d.to_string())
}

/// O CENSO: todo `org.mpris.MediaPlayer2.*` com dono entra na mesa com o
/// estado canônico dele (ListNames + GetNameOwner + GetAll)
/// F28 (1.0-148) — O RECENSO PERIÓDICO (o antídoto do estado fantasma):
/// lista os nomes MPRIS VIVOS do barramento e ceifa da MESA quem não
/// mora mais lá — o player travado que nunca anunciou a própria morte,
/// o nome que caiu na QUDA do bus sem NameOwnerChanged. Devolve o
/// número de zumbis ceifados (0 = a mesa casa com o barramento).
pub fn recenso(c: &zbus::blocking::Connection) -> usize {
    let Ok(dbus) = zbus::blocking::fdo::DBusProxy::new(c) else { return 0 };
    let Ok(nomes) = dbus.list_names() else { return 0 };
    let vivos: Vec<String> = nomes
        .iter()
        .map(|n| n.to_string())
        .filter(|n| n.starts_with(PREFIXO_MPRIS) && !eh_fantasma(n))
        .collect();
    let mortos = {
        let mut mesa = MESA.lock().unwrap_or_else(|e| e.into_inner());
        mesa.ceifa(&vivos)
    };
    if !mortos.is_empty() {
        eprintln!(
            "elite-daemon: mpris recenso — {} zumbi(s) ceifado(s) da mesa ({}) — o estado fantasma morre aqui (F28)",
            mortos.len(),
            mortos.join(", ")
        );
        publica();
    }
    mortos.len()
}

/// o censo de arranque (quem já tocava ao daemon nascer)
pub fn censo(c: &zbus::blocking::Connection) {
    let dbus = match zbus::blocking::fdo::DBusProxy::new(c) {
        Ok(d) => d,
        Err(_) => return,
    };
    let Ok(nomes) = dbus.list_names() else { return };
    for nome in nomes {
        let nome = nome.to_string();
        if !nome.starts_with(PREFIXO_MPRIS) || eh_fantasma(&nome) {
            continue;
        }
        let Some(dono) = dono_do_nome(&dbus, &nome) else {
            continue; // sem dono no meio do censo: o NameOwnerChanged avisa
        };
        MESA.lock().unwrap_or_else(|e| e.into_inner()).registra(&nome, &dono);
        if let Err(erro) = hidrata(c, &nome) {
            eprintln!("elite-daemon: mpris censo — GetAll em {nome} falhou ({erro}); o player entra Parado e o sinal dele veste");
        }
    }
    publica();
}

/// o bus_name do remetente de um sinal: o tradutor da mesa responde; a
/// omissão (o sinal chegou antes do NameOwnerChanged) cai no GetNameOwner
/// de cada nome MPRIS vivo
fn nome_do_remetente(c: &zbus::blocking::Connection, remetente: &str) -> Option<String> {
    let conhecido = {
        let mesa = MESA.lock().unwrap_or_else(|e| e.into_inner());
        mesa.nome_do_dono(remetente).map(str::to_string)
    };
    if conhecido.is_some() {
        return conhecido; // o tradutor da mesa responde (zero ida ao barramento)
    }
    let dbus = zbus::blocking::fdo::DBusProxy::new(c).ok()?;
    let nomes = dbus.list_names().ok()?;
    for nome in nomes {
        let nome = nome.to_string();
        if !nome.starts_with(PREFIXO_MPRIS) || eh_fantasma(&nome) {
            continue;
        }
        if let Some(dono) = dono_do_nome(&dbus, &nome) {
            if dono == remetente {
                MESA.lock().unwrap_or_else(|e| e.into_inner()).registra(&nome, remetente);
                return Some(nome);
            }
        }
    }
    None
}

/// uma mensagem de PropertiesChanged (o corpo é (interface, dict,
/// invalidadas)): o dict parcial vira delta no player do remetente
fn on_props(c: &zbus::blocking::Connection, msg: &zbus::Message) {
    let Ok(corpo) = msg.body().deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>() else {
        return;
    };
    let (iface, dict, invalidadas) = corpo;
    if iface != IFACE_PLAYER {
        return;
    }
    let Some(remetente) = msg.header().sender().map(|s| s.to_string()) else {
        return;
    };
    // o sinal de um player que a mesa ainda não conhece: hidrata antes
    let desconhecido = {
        let mesa = MESA.lock().unwrap_or_else(|e| e.into_inner());
        mesa.nome_do_dono(&remetente).is_none()
    };
    let Some(nome) = nome_do_remetente(c, &remetente) else {
        return; // não é player MPRIS (ou morreu no meio do caminho)
    };
    if desconhecido {
        let _ = hidrata(c, &nome);
    }
    aplica_e_publica(&nome, &delta_de_dict(&dict));
    // propriedade INVALIDADA: a especificação manda reler
    if Delta::precisa_reler(&invalidadas) {
        let _ = hidrata(c, &nome);
    }
}

/// o nascimento e a morte dos nomes (NameOwnerChanged = (nome, dono
/// velho, dono novo)): com dono novo o player entra e é lido; sem dono a
/// memória dele sai INTEIRA e a arbitragem re-elege na hora
fn on_owner(c: &zbus::blocking::Connection, msg: &zbus::Message) {
    let Ok((nome, velho, novo)) = msg.body().deserialize::<(String, String, String)>() else {
        return;
    };
    if !nome.starts_with(PREFIXO_MPRIS) || eh_fantasma(&nome) {
        return;
    }
    if novo.is_empty() {
        MESA.lock().unwrap_or_else(|e| e.into_inner()).remove(&nome);
        publica();
        return;
    }
    let _ = velho; // o tradutor é reassinado pelo registra (o nome novo tem dono novo)
    MESA.lock().unwrap_or_else(|e| e.into_inner()).registra(&nome, &novo);
    if let Err(erro) = hidrata(c, &nome) {
        eprintln!("elite-daemon: mpris — o player {nome} nasceu mas o GetAll falhou ({erro}); o primeiro sinal dele veste");
    }
}

/// a regra do PropertiesChanged de TODO player MPRIS (arg0 é a INTERFACE
/// do player — o remetente nunca é hardcoded)
fn regra_props() -> Option<zbus::MatchRule<'static>> {
    zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(IFACE_PROPS)
        .and_then(|r| r.member("PropertiesChanged"))
        .and_then(|r| r.add_arg(IFACE_PLAYER))
        .ok()
        .map(|r| r.build())
}

/// a regra do NameOwnerChanged (o barramento avisa quem nasce e quem morre)
fn regra_owner() -> Option<zbus::MatchRule<'static>> {
    zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.DBus")
        .and_then(|r| r.interface("org.freedesktop.DBus"))
        .and_then(|r| r.member("NameOwnerChanged"))
        .ok()
        .map(|r| r.build())
}

/// O OUVIDOR de uma regra: consome até o fim, trata o erro como queda do
/// barramento (respira 2s e re-assina — nunca o spin de 100% de CPU)
fn ouve(
    regra: zbus::MatchRule<'static>,
    nome_thread: &str,
    mut ao_receber: impl FnMut(&zbus::blocking::Connection, &zbus::Message) + Send + 'static,
) {
    std::thread::Builder::new()
        .name(nome_thread.to_string())
        .spawn(move || {
            let Ok(c) = zbus::blocking::Connection::session() else {
                return;
            };
            while !crate::STOP.load(Ordering::SeqCst) {
                let Ok(mut iter) = zbus::blocking::MessageIterator::for_match_rule(regra.clone(), &c, Some(64)) else {
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                };
                for msg in iter.by_ref() {
                    if crate::STOP.load(Ordering::SeqCst) {
                        return;
                    }
                    match msg {
                        Ok(msg) => ao_receber(&c, &msg),
                        // a queda do bus QUEBRA o ouvido (respira e re-assina)
                        Err(_) => break,
                    }
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        })
        .ok();
}

/// AS THREADS DO MOTOR: as duas regras são assinadas ANTES do censo (o
/// sinal que nasce no meio da leitura inicial fica na fila do ouvidor e
/// veste depois dela), o censo hidrata quem já tocava e publica no
/// arranque, e a thread do refresco consome os comandos.
pub fn thread() {
    let (Some(regra_props), Some(regra_owner)) = (regra_props(), regra_owner()) else {
        return;
    };
    let (tx, rx) = mpsc::channel::<String>();
    *REFRESCO_TX.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
    // 1.0-148 CI — o redundant_closure do clippy: o verbo de era
    // embrulhado numa closure que nada acrescenta — o caminho direto veste
    ouve(regra_owner, "elite-mpris-owner", on_owner);
    ouve(regra_props, "elite-mpris-props", on_props);
    // A THREAD DO REFRESCO: a rajada de comandos vira UMA releitura por
    // player (drena a janela e lê o GetAll de cada nome que sobrou)
    std::thread::Builder::new()
        .name("elite-mpris-refresco".into())
        .spawn(move || {
            while !crate::STOP.load(Ordering::SeqCst) {
                let Ok(primeiro) = rx.recv() else { return };
                let mut nomes = vec![primeiro];
                while let Ok(mais) = rx.recv_timeout(Duration::from_millis(REFRESCO_MS)) {
                    nomes.push(mais);
                }
                let Ok(c) = zbus::blocking::Connection::session() else { continue };
                for nome in nomes {
                    if MESA.lock().unwrap_or_else(|e| e.into_inner()).players.contains_key(&nome) {
                        let _ = hidrata(&c, &nome);
                    }
                }
            }
        })
        .ok();
    // O CENSO INICIAL: quem já tocava ao daemon nascer já é notícia (a
    // pílula acende no snapshot de boas-vindas do bus)
    if let Ok(c) = zbus::blocking::Connection::session() {
        censo(&c);
    }
    // F28 (1.0-148) — O RECENSO PERIÓDICO: a cada RECENSO_S o daemon
    // confere a MESA contra o barramento VIVO (ListNames é barato no bus
    // local) e ceifa o zumbi que o sinal nunca nomeou — o estado
    // fantasma ("Tocando" para sempre depois do player travar ou do bus
    // cair) morre com a idade máxima de RECENSO_S segundos
    std::thread::Builder::new()
        .name("elite-mpris-recenso".into())
        .spawn(move || {
            while !crate::STOP.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_secs(RECENSO_S));
                if crate::STOP.load(Ordering::SeqCst) {
                    return;
                }
                if let Ok(c) = zbus::blocking::Connection::session() {
                    recenso(&c);
                }
            }
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALPHA: &str = "org.mpris.MediaPlayer2.brave.instance10559";
    const BETA: &str = "org.mpris.MediaPlayer2.mpv";

    fn ficha(titulo: &str, artista: &str) -> Ficha {
        Ficha {
            titulo: titulo.into(),
            artista: artista.into(),
        }
    }

    /// o delta da leitura inicial completa de um player
    fn leitura_inicial(tocada: Tocada, ficha: Ficha) -> Delta {
        Delta {
            tocada: Some(tocada),
            ficha: Some(ficha),
            pode_proxima: Some(true),
            pode_anterior: Some(false),
            pode_tocar: Some(true),
            pode_pausar: Some(true),
        }
    }

    #[test]
    fn f28_o_recenso_ceifa_o_zumbi_e_preserva_o_vivo() {
        // a prova do dossiê-unificado: o player TRAVADO (bus vivo,
        // sinal nenhum) ficava "Tocando" para sempre — a ceifa confere
        // a MESA contra a lista de nomes VIVOS e o zumbi sai INTEIRO
        let mut mesa = mesa_com_dois();
        // ALPHA travou (não anuncia nada desde a ficha) — só BETA mora
        // na lista viva do barramento
        let vivos = vec![BETA.to_string()];
        let mortos = mesa.ceifa(&vivos);
        assert_eq!(mortos, vec![ALPHA.to_string()], "o zumbi é nomeado");
        assert!(!mesa.players.contains_key(ALPHA), "o estado fantasma saiu");
        assert!(mesa.players.contains_key(BETA), "o vivo preserva");
        assert!(
            mesa.donos.values().all(|n| n != &ALPHA.to_string()),
            "o tradutor do morto sai junto"
        );
        // a mesa casa com o barramento: a segunda ceifa é silêncio
        assert!(mesa.ceifa(&vivos).is_empty(), "idempotente de always");
    }

    fn mesa_com_dois() -> Mesa {
        let mut mesa = Mesa::new();
        mesa.registra(ALPHA, ":1.10");
        mesa.registra(BETA, ":1.20");
        mesa
    }

    #[test]
    fn f25_o_delta_parcial_de_status_preserva_titulo_e_artista() {
        let mut mesa = mesa_com_dois();
        mesa.aplica(ALPHA, &leitura_inicial(Tocada::Tocando, ficha("Need 2", "Pinegrove")), 1);
        assert_eq!(mesa.quadro().status, MediaStatus::Playing);
        // o sinal PARCIAL do Spotify/navegador: SÓ o PlaybackStatus
        let pausa = Delta {
            tocada: Some(Tocada::Pausado),
            ..Delta::default()
        };
        mesa.aplica(ALPHA, &pausa, 2);
        let quadro = mesa.quadro();
        assert_eq!(quadro.status, MediaStatus::Paused);
        assert_eq!(quadro.title, "Need 2");
        assert_eq!(quadro.artist, "Pinegrove");
        assert!(!quadro.can_previous, "o CanGoPrevious=false da leitura inicial fica");
        assert!(quadro.can_play_pause);
    }

    #[test]
    fn f25_a_faixa_sem_artista_nao_herda_o_artista_anterior() {
        let mut mesa = mesa_com_dois();
        mesa.aplica(ALPHA, &leitura_inicial(Tocada::Tocando, ficha("Need 2", "Pinegrove")), 1);
        // o Metadata PRESENTE substitui a ficha INTEIRA (o vídeo do YouTube
        // não tem xesam:artist)
        let troca = Delta {
            ficha: Some(ficha("ZELDA MULTIPLAYER 🎮🔥 & <gameplay>", "")),
            ..Delta::default()
        };
        mesa.aplica(ALPHA, &troca, 2);
        let quadro = mesa.quadro();
        assert_eq!(quadro.title, "ZELDA MULTIPLAYER 🎮🔥 & <gameplay>");
        assert_eq!(quadro.artist, "", "o artista da música anterior morre com a troca");
        assert_eq!(quadro.status, MediaStatus::Playing, "o status não veio — fica o de sempre");
    }

    #[test]
    fn f25_a_aba_fechada_do_navegador_zera_a_ficha_e_oculta_a_pilula() {
        let mut mesa = mesa_com_dois();
        mesa.aplica(ALPHA, &leitura_inicial(Tocada::Tocando, ficha("Need 2", "Pinegrove")), 1);
        assert!(mesa.quadro().visivel());
        // o navegador NÃO encerra o serviço ao fechar a aba: Stopped + Metadata {}
        let aba_fechada = Delta {
            tocada: Some(Tocada::Parado),
            ficha: Some(Ficha::default()),
            ..Delta::default()
        };
        mesa.aplica(ALPHA, &aba_fechada, 2);
        let quadro = mesa.quadro();
        assert!(!quadro.active, "sem título válido a pílula desce");
        assert!(quadro.title.is_empty());
        assert!(quadro.artist.is_empty());
        assert!(quadro.player_name.is_none());
        // idem o Metadata com artista órfão (sem xesam:title) vindo do dict real
        let mut orfao: HashMap<String, OwnedValue> = HashMap::new();
        orfao.insert("xesam:artist".into(), Value::from("Pinegrove").try_to_owned().unwrap());
        let mut sinal: HashMap<String, OwnedValue> = HashMap::new();
        sinal.insert("Metadata".into(), Value::Dict(Dict::from(orfao)).try_to_owned().unwrap());
        let delta = delta_de_dict(&sinal);
        assert_eq!(delta.tocada, None, "o status que não veio não é notícia");
        mesa.aplica(ALPHA, &delta, 3);
        assert!(!mesa.quadro().visivel());
        assert!(mesa.players[ALPHA].ficha.artista.is_empty(), "o artista órfão nunca veste");
    }

    #[test]
    fn f25_o_player_tocando_morre_e_o_pausado_assume() {
        let mut mesa = mesa_com_dois();
        mesa.aplica(BETA, &leitura_inicial(Tocada::Pausado, ficha("Faixa B", "Artista B")), 1);
        mesa.aplica(ALPHA, &leitura_inicial(Tocada::Tocando, ficha("Need 2", "Pinegrove")), 2);
        assert_eq!(mesa.elege().map(|(n, _)| n.as_str()), Some(ALPHA), "o tocando vence o pausado");
        // o NameOwnerChanged sem dono: a memória do A sai INTEIRA e o B assume
        mesa.remove(ALPHA);
        assert!(!mesa.players.contains_key(ALPHA));
        assert!(mesa.donos.values().all(|n| n != ALPHA));
        let quadro = mesa.quadro();
        assert_eq!(quadro.player_name.as_deref(), Some(BETA));
        assert_eq!(quadro.status, MediaStatus::Paused);
        assert_eq!(quadro.title, "Faixa B");
        mesa.remove(BETA);
        assert!(!mesa.quadro().active);
        assert!(mesa.selecionado.is_none());
    }

    #[test]
    fn f25_dois_tocando_vence_o_anuncio_mais_recente_e_parado_nunca_veste() {
        let mut mesa = mesa_com_dois();
        mesa.aplica(ALPHA, &leitura_inicial(Tocada::Tocando, ficha("Need 2", "Pinegrove")), 1);
        mesa.aplica(BETA, &leitura_inicial(Tocada::Tocando, ficha("Faixa B", "")), 2);
        assert_eq!(mesa.elege().map(|(n, _)| n.as_str()), Some(BETA), "o anúncio mais recente de Playing vence");
        // o A re-anuncia: reassume
        mesa.aplica(ALPHA, &Delta { tocada: Some(Tocada::Tocando), ..Delta::default() }, 3);
        assert_eq!(mesa.elege().map(|(n, _)| n.as_str()), Some(ALPHA));
        // o B para: o Parado nunca veste (mesmo com título)
        mesa.aplica(BETA, &Delta { tocada: Some(Tocada::Parado), ..Delta::default() }, 4);
        assert_eq!(mesa.elege().map(|(n, _)| n.as_str()), Some(ALPHA));
        // sem tocando, o pausado mais recentemente atualizado
        mesa.aplica(ALPHA, &Delta { tocada: Some(Tocada::Pausado), ..Delta::default() }, 5);
        assert_eq!(mesa.quadro().status, MediaStatus::Paused);
        assert_eq!(mesa.quadro().player_name.as_deref(), Some(ALPHA));
        mesa.aplica(ALPHA, &Delta { ficha: Some(Ficha::default()), ..Delta::default() }, 6);
        assert!(!mesa.quadro().active, "só o Parado com título fica fora — o vazio é o quadro inativo");
    }

    #[test]
    fn f25_a_extracao_defensiva_dos_variants() {
        // o artista em ARRAY (o contrato) com itens vazios
        let lista: Vec<String> = vec!["Pinegrove".into(), "  ".into(), "Outro".into()];
        let array = Value::Array(zbus::zvariant::Array::from(lista));
        assert_eq!(artista_de_valor(&array), "Pinegrove, Outro");
        // o artista em string única (player mesquinho)
        assert_eq!(artista_de_valor(&Value::from("  Artista Único ")), "Artista Único");
        // o artista em assinatura louca: ausência
        assert_eq!(artista_de_valor(&Value::from(42u32)), "");
        // o Metadata real: título com trim, artista em array, chaves estranhas ignoradas
        let mut meta: HashMap<String, Value> = HashMap::new();
        meta.insert("xesam:title".into(), Value::from("  Need 2 & <3 🎮 "));
        meta.insert("xesam:artist".into(), Value::Array(zbus::zvariant::Array::from(vec!["Pinegrove".to_string()])));
        meta.insert("mpris:trackid".into(), Value::from("/track/1"));
        meta.insert("mpris:length".into(), Value::from(213_000_000i64));
        let lida = ficha_de_valor(&Value::Dict(Dict::from(meta)));
        assert_eq!(lida, ficha("Need 2 & <3 🎮", "Pinegrove"));
        // o dict do PropertiesChanged parcial: só o que veio
        let mut dict: HashMap<String, OwnedValue> = HashMap::new();
        dict.insert("PlaybackStatus".into(), Value::from("Paused").try_to_owned().unwrap());
        dict.insert("Volume".into(), Value::from(0.5).try_to_owned().unwrap());
        let delta = delta_de_dict(&dict);
        assert_eq!(delta.tocada, Some(Tocada::Pausado));
        assert!(delta.ficha.is_none(), "o Metadata que NÃO veio não apaga nada");
        assert!(delta.pode_proxima.is_none());
        // a assinatura fora da especificação é ignorada (o estado anterior fica)
        assert_eq!(Tocada::de_texto("Banana"), None);
        assert_eq!(Tocada::de_texto("playing"), None);
        // a invalidação manda reler
        assert!(Delta::precisa_reler(&["Metadata".into()]));
        assert!(Delta::precisa_reler(&["Volume".into(), "PlaybackStatus".into()]));
        assert!(!Delta::precisa_reler(&["Volume".into()]));
    }

    #[test]
    fn f25_o_filtro_do_mensageiro_e_do_fantasma() {
        assert!(ficha_sigilosa("org.mpris.MediaPlayer2.firefox", &ficha("(11) WhatsApp", "")));
        assert!(ficha_sigilosa(ALPHA, &ficha("Galo", "Telegram Voice")));
        assert!(!ficha_sigilosa(BETA, &ficha("(11) WhatsApp", "")), "o player nativo é allowlist");
        assert!(!ficha_sigilosa(ALPHA, &ficha("Need 2", "Pinegrove")));
        // o mensageiro nunca veste a pílula mesmo sendo o único tocando
        let mut mesa = Mesa::new();
        mesa.registra(ALPHA, ":1.10");
        mesa.aplica(ALPHA, &leitura_inicial(Tocada::Tocando, ficha("(11) WhatsApp", "")), 1);
        assert!(!mesa.quadro().active);
        assert_eq!(player_base(ALPHA), "brave");
        assert_eq!(player_base(BETA), "mpv");
        assert!(eh_fantasma("org.mpris.MediaPlayer2.playerctld"));
        assert!(!eh_fantasma(ALPHA));
        // o fantasma nem entra na mesa
        let mut mesa = Mesa::new();
        mesa.registra("org.mpris.MediaPlayer2.playerctld", ":1.99");
        assert!(mesa.players.is_empty());
    }

    #[test]
    fn f25_o_tradutor_do_envelope_e_o_nome_reusado() {
        let mut mesa = Mesa::new();
        mesa.registra(ALPHA, ":1.10");
        assert_eq!(mesa.nome_do_dono(":1.10"), Some(ALPHA));
        assert_eq!(mesa.nome_do_dono(":1.99"), None);
        // o nome re-usado por dono novo: o envelope antigo sai do tradutor
        mesa.registra(ALPHA, ":1.77");
        assert_eq!(mesa.nome_do_dono(":1.10"), None);
        assert_eq!(mesa.nome_do_dono(":1.77"), Some(ALPHA));
    }

    // ── O PLAYER MOCK VIVO DO BUS (a suíte executiva 58-ipc-vivo.sh chama
    //    ESTE contrato): players D-Bus DE VERDADE servidos num dbus-daemon
    //    de prova, o mpris::thread INTEIRO (censo + ouvidor owner + ouvidor
    //    props + refresco) e os prazos medidos NO RELÓGIO.
    #[derive(Debug)]
    struct PlayerVivo {
        status: String,
        titulo: String,
        artista: Vec<String>,
        pub play_pauses: u32,
    }

    #[zbus::interface(name = "org.mpris.MediaPlayer2.Player")]
    impl PlayerVivo {
        #[zbus(property)]
        fn playback_status(&self) -> &str {
            &self.status
        }
        #[zbus(property)]
        fn metadata(&self) -> HashMap<String, OwnedValue> {
            let mut m = HashMap::new();
            m.insert("xesam:title".into(), ov(Value::from(self.titulo.as_str())));
            m.insert("xesam:artist".into(), ov(Value::Array(zbus::zvariant::Array::from(self.artista.clone()))));
            m.insert("mpris:length".into(), ov(Value::from(213_000_000i64)));
            m
        }
        #[zbus(property)]
        fn can_go_next(&self) -> bool {
            true
        }
        #[zbus(property)]
        fn can_go_previous(&self) -> bool {
            false
        }
        #[zbus(property)]
        fn can_play(&self) -> bool {
            true
        }
        #[zbus(property)]
        fn can_pause(&self) -> bool {
            true
        }
        fn play_pause(&mut self) {
            self.play_pauses += 1;
        }
        fn next(&mut self) {}
        fn previous(&mut self) {}
    }

    fn ov(v: Value<'_>) -> OwnedValue {
        v.try_to_owned().expect("o owned do mock")
    }

    /// o PropertiesChanged DE VERDADE do mock: o dict parcial que a casa
    /// quiser mandar (a vida real: o navegador pausa mandando SÓ o
    /// PlaybackStatus; a aba fechada manda Stopped + Metadata {})
    fn emite(player: &zbus::blocking::Connection, pares: Vec<(&str, OwnedValue)>) {
        let dict: HashMap<String, OwnedValue> = pares.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        player
            .emit_signal(
                None::<&str>,
                CAMINHO,
                IFACE_PROPS,
                "PropertiesChanged",
                &(IFACE_PLAYER.to_string(), dict, Vec::<String>::new()),
            )
            .expect("o PropertiesChanged do mock");
    }

    fn status(v: &str) -> (&'static str, OwnedValue) {
        ("PlaybackStatus", ov(Value::from(v)))
    }

    fn metadata(pares: Vec<(&str, OwnedValue)>) -> (&'static str, OwnedValue) {
        let dict: HashMap<String, Value> = pares.into_iter().map(|(k, v)| (k.to_string(), Value::from(v))).collect();
        ("Metadata", ov(Value::Dict(Dict::from(dict))))
    }

    fn titulo(v: &str) -> (&'static str, OwnedValue) {
        ("xesam:title", ov(Value::from(v)))
    }

    fn espera_ms(ms: u64, juizo: impl Fn() -> bool) -> bool {
        let inicio = std::time::Instant::now();
        while inicio.elapsed() < Duration::from_millis(ms) {
            if juizo() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    fn vivo(endereco: &str, nome: &str, status: &str, titulo: &str, artista: Vec<String>) -> zbus::blocking::Connection {
        zbus::blocking::ConnectionBuilder::address(endereco)
            .expect("o barramento de prova")
            .name(nome)
            .expect("o nome do player de prova")
            .serve_at(CAMINHO, PlayerVivo { status: status.into(), titulo: titulo.into(), artista, play_pauses: 0 })
            .expect("a interface do player de prova")
            .build()
            .expect("a conexão do player de prova")
    }

    #[test]
    fn vivo_o_player_mock_do_bus() {
        let _serie = SERIE.lock().unwrap_or_else(|e| e.into_inner());
        let mut daemon = std::process::Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address=1", "--nopidfile"])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("dbus-daemon de prova (a suíte 58 exige o barramento)");
        let endereco = {
            use std::io::{BufRead, BufReader};
            let out = daemon.stdout.take().expect("o stdout do bus de prova");
            let mut linha = String::new();
            BufReader::new(out).read_line(&mut linha).expect("o endereço do bus de prova");
            linha.trim().to_string()
        };
        let env_antigo = std::env::var("DBUS_SESSION_BUS_ADDRESS").ok();
        std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &endereco);

        // dois players de verdade: o brave (tocando) e o mpv (pausado)
        let alpha = vivo(&endereco, ALPHA, "Playing", "Need 2", vec!["Pinegrove".into()]);
        let beta = vivo(&endereco, BETA, "Paused", "Faixa B", vec![]);

        std::thread::spawn(crate::mpris::thread);

        // (1) O CENSO veste o player que já tocava (GetAll: status, ficha e controles)
        assert!(
            espera_ms(2000, || {
                let e = estado();
                e.active && e.player_name.as_deref() == Some(ALPHA) && e.status == MediaStatus::Playing
                    && e.title == "Need 2" && e.artist == "Pinegrove"
            }),
            "o censo do motor não vestiu o player vivo a tempo: {:?}",
            estado()
        );
        assert!(!estado().can_previous, "o CanGoPrevious=false do GetAll viaja no quadro");

        // (2) A PAUSA PARCIAL (≤300ms): só o PlaybackStatus — título e artista ficam
        emite(&alpha, vec![status("Paused")]);
        assert!(
            espera_ms(300, || {
                let e = estado();
                e.status == MediaStatus::Paused && e.title == "Need 2" && e.artist == "Pinegrove"
            }),
            "a pausa parcial não vestiu o status com a ficha preservada em ≤300ms: {:?}",
            estado()
        );

        // (3) A TROCA DE FAIXA SEM ARTISTA: o Metadata presente substitui a ficha inteira
        emite(
            &alpha,
            vec![status("Playing"), metadata(vec![titulo("ZELDA 🎮 & <gameplay>")])],
        );
        assert!(
            espera_ms(500, || {
                let e = estado();
                e.status == MediaStatus::Playing && e.title == "ZELDA 🎮 & <gameplay>" && e.artist.is_empty()
            }),
            "a faixa sem xesam:artist herdou o artista anterior: {:?}",
            estado()
        );

        // (4) A ABA FECHADA (<200ms): Stopped + Metadata {} zera a ficha do A
        //     e a arbitragem veste o próximo elegível (o B pausado)
        emite(&alpha, vec![status("Stopped"), metadata(vec![])]);
        assert!(
            espera_ms(200, || estado().player_name.as_deref() == Some(BETA)),
            "a aba fechada não derrubou o A da pílula: {:?}",
            estado()
        );
        {
            let mesa = MESA.lock().unwrap_or_else(|e| e.into_inner());
            let a = &mesa.players[ALPHA];
            assert!(a.ficha.titulo.is_empty() && a.ficha.artista.is_empty(), "a ficha do A não foi zerada: {:?}", a.ficha);
            assert_eq!(a.tocada, Tocada::Parado);
            assert_eq!(mesa.quadro().title, "Faixa B");
        }

        // (5) A ARBITRAGEM: o A re-anuncia TOCANDO com ficha → vence o B pausado
        //     (e depois o mais recente entre dois tocando)
        emite(&alpha, vec![status("Playing"), metadata(vec![titulo("Need 2")])]);
        assert!(espera_ms(300, || estado().player_name.as_deref() == Some(ALPHA) && estado().status == MediaStatus::Playing), "o A tocando não venceu o B pausado: {:?}", estado());
        emite(&beta, vec![status("Playing")]);
        assert!(espera_ms(300, || estado().player_name.as_deref() == Some(BETA) && estado().title == "Faixa B"), "o B tocando por último não venceu: {:?}", estado());

        // (6) O VERBO vai ao SELECIONADO (o B) sem bloquear (o mock conta o PlayPause)
        assert!(crate::mpris::cmd(MediaCmd::PlayPause));
        let pausas = || beta.object_server().interface::<_, PlayerVivo>(CAMINHO).map(|i| i.get().play_pauses).unwrap_or(0);
        assert!(espera_ms(1000, || pausas() == 1), "o PlayPause não chegou ao player selecionado");

        // (7) O A MORRE (nome solto): nada muda para a pílula (o B segue); o B
        //     morre: o quadro é o vazio e NENHUM fantasma renasce
        alpha.release_name(ALPHA).expect("o nome solto");
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(estado().player_name.as_deref(), Some(BETA), "a morte do A mexeu na pílula do B: {:?}", estado());
        assert!(!MESA.lock().unwrap_or_else(|e| e.into_inner()).players.contains_key(ALPHA), "a memória do A morto ficou na mesa");
        beta.release_name(BETA).expect("o nome solto");
        assert!(espera_ms(500, || !estado().active), "a morte do último dono não desceu a pílula: {:?}", estado());
        std::thread::sleep(Duration::from_millis(250));
        assert!(!estado().active, "a morte do dono deixou fantasma");
        assert!(crate::mpris::selecionado().is_none());
        assert!(!crate::mpris::cmd(MediaCmd::Next), "sem player eleito o verbo é o fracasso honesto");

        if let Some(velho) = env_antigo {
            std::env::set_var("DBUS_SESSION_BUS_ADDRESS", velho);
        } else {
            std::env::remove_var("DBUS_SESSION_BUS_ADDRESS");
        }
        let _ = daemon.kill();
        let _ = daemon.wait();
    }
}
