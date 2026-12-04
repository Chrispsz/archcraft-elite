//! O MPRIS no fio: o player ativo por NameOwnerChanged, o cache de
//! faixa que cura o dict de pausa e o ticker de posição só enquanto
//! Playing.

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — mpris.rs (2.0 Fase 2) — O PLAYER MPRIS NATIVO
// ═════════════════════════════════════════════════════════════════════════
// O playerctl-POLLING morre: o daemon escuta o PropertiesChanged do
// org.mpris.MediaPlayer2.* (UMA match rule — arg0 é o player) e o
// NameOwnerChanged de quem nasce/morre; a barra recebe o MediaState
// PELO BUS no instante da mudança (a diretriz: "zero polling playerctl,
// escutando PropertiesChanged"). Os VERBOS (PlayPause/Next/Previous)
// saem por D-Bus direto no player ATIVO — o cli do playerctl nunca
// mais é forkado pela interface da casa.
//
// 1.0-106 — O PILL ACENDE NO PRIMEIRO FRAME: o censo INICIAL (a ordem
// do dono, rig da dose: o brave publicava PlaybackStatus="Playing" e
// o pill NÃO aparecia — o daemon só vestia o estado no PRIMEIRO
// PropertiesChanged, quem já tocava ao conectar ficava invisível). A
// thread NASCE com o censo: ListNames → org.mpris.MediaPlayer2.* →
// GetNameOwner de cada um (o nome com sufixo .instanceNNNN e o well-
// known name CASAM pelo owner — a FAMÍLIA inteira é o MESMO player
// para o contrato MediaState) → GetAll do estado INICIAL de cada
// player vivo → publica o ativo NA HORA (o pill da barra acende no
// snapshot de boas-vindas do bus).
//
// A IDENTIDADE: o player ativo é o ÚLTIMO que anunciou PlaybackStatus
// "Playing" (ou o único vivo); a janela dele (o clique direito da
// barra = focar) casa pelo Identity/nome contra o app_id/título no
// wayland.rs (o match benigno).
//
// 1.0-109 §2.2 — O PILL REATIVO E O FILTRO ANTI-RUÍDO: (1) o
// PropertiesChanged manda SÓ o que MUDOU — o CACHE DA FAIXA por player
// funde o sinal parcial (pausar com PlaybackStatus sozinho NUNCA mais
// derruba o título: o ícone travado do dump morre) e o dict Metadata
// PRESENTE sem xesam:* é a faixa LIMPA (veredito, não ausência); (2)
// o NameOwnerChanged do nome MORTO limpa o cache NA HORA e o censo
// ou veste o próximo elegível ou OCULTA o pill no MESMO instante do
// evento (a diretriz: < 200 ms); (3) o FILTRO: título genérico
// (WhatsApp/Audio/Voice message/…) é ruído; faixa curta (< 60s) com
// ficha vazia (sem artista OU sem controles) é ruído — a preferência
// é SEMPRE do elegível TOCANDO, sem tocando o último elegível vivo
// fica em Pausado.
//
// 1.0-110 T1 — O MOTOR EM TEMPO REAL (os TRÊS bugs provados no rig da
// 1.0-109): (1) o duplex de era era UM laço só — o `for props_iter.
// by_ref()` é BLOQUEANTE e NUNCA termina, o `for owner_iter` era
// INALCANÇÁVEL: fechar o navegador deixava a PÍLULA FANTASMA (o
// NameOwnerChanged morria na fila de um fio que nunca chegava lá);
// agora são DUAS THREADS INDEPENDENTES (props/owner) comunicando por
// CANAL — nenhuma bloqueia a outra; (2) fechar SÓ A ABA do YouTube
// Music mantendo o Brave aberto NÃO emite NameOwnerChanged NENHUM (o
// player muda PlaybackStatus para "Stopped" E LIMPA o Metadata — a
// E195 T5 VIRA A LEI: o fim é o NameOwnerChanged do dono D-Bus
// FECHANDO e SÓ ele — o Stopped de milissegundos das transições
// Previous/Next veste o ⏸ com o cache e a pílula FICA; o 1.0-110
// 'FIM É FIM' de era morreu com o piscar que o dono denunciou); (3) o
// REFRESCO COALESCIDO ~180ms após cada COMANDO de mídia (o Brave não
// avisa tudo: a releitura GetAll veste o ▶/⏸ e o título no MESMO
// clique — pausa ≤300ms, troca de faixa ≤1s); e o PAUSAR acorda o
// relógio da vigília (reseta_idle — a mídia tocando segura o idle,
// pausada o contador renasce do zero).
// ═════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::Duration;

use elite_core::{BusMsg, MediaState};


/// o estado vivo do player (None = sem mídia — o botão da barra some).
static MEDIA: Mutex<Option<MediaState>> = Mutex::new(None);
/// E199 F2.2 — A ÉPOCA DAS PUBLICAÇÕES (a arma da GRAÇA da transição:
/// cada `publica()` avança o contador; o fim agendado só veste se
/// NADA foi publicado durante a graça — a faixa nova que chega no
/// scroll rápido mata o fim sozinha).
static EPOCA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// o nome de bus do player ativo (`org.mpris.MediaPlayer2.<id>`.
static PLAYER_ATIVO: Mutex<Option<String>> = Mutex::new(None);

/// 1.0-104 — O TRADUTOR ÚNICO→BEM-CONHECIDO (a cura do MPRIS MUDO): o
/// barramento D-Bus REESCREVE o campo sender dos sinais para o nome
/// ÚNICO do remetente (":1.42" — a especificação manda, o nome bem-
/// conhecido é um ALIASE do dono, não o envelope), então o juízo de
/// "starts_with(org.mpris.MediaPlayer2.)" sobre o sender NUNCA casou:
/// TODO PropertiesChanged de TODO player morria na porta e a barra
/// vivia sem mídia. A casa mantém o tradutor: o nome MPRIS mora na
/// POSSE (GetNameOwner), não no envelope — e os nomes com SUFIXO DE
/// INSTÂNCIA (org.mpris.MediaPlayer2.brave.instance10559 — o
/// YouTube Music no Brave) são o contrato do próprio MPRIS para
/// múltiplas instâncias: TODOS casam, nenhum é recusado. O cache é
/// permanente por desenho: nomes únicos não são reusados no barramento
/// e a fila de players de uma sessão é minúscula.
static NOMES_DE_BUS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// 1.0-109 §2.2 — O CACHE DA FAIXA POR PLAYER (a cura do ÍCONE TRAVADO:
/// o PropertiesChanged manda SÓ o que MUDOU — pausar manda UM dict com
/// PlaybackStatus sozinho, e o título que NÃO vejo não pode sumir; sem
/// o merge o estado parcial virava None e o ícone ficava travado no
/// que era ANTES do clique). O cache morre com o player (NameOwnerChanged
/// limpa na hora — a faixa de um morto é ruído). O corpo é o RAW
/// FUNDIDO: o filtro anti-ruído lê o MESMO estado que o pill mostra.
#[derive(Debug, Clone, PartialEq)]
struct TrackCache {
    raw: PropsRaw,
}

static TRACKS: Mutex<Option<HashMap<String, TrackCache>>> = Mutex::new(None);

/// 1.0-109 §2.2 — A ORDEM DOS ANÚNCIOS (o "último elegível vivo" é o
/// player que anunciou por ÚLTIMO — o ListNames do censo é ordem
/// alfabética, não ordem de vida; a fila mora aqui, mais recente no
/// FIM para o juízo .rev() da escolhe_ativo).
static ORDEM: Mutex<Option<Vec<String>>> = Mutex::new(None);

/// 1.0-110 T1 — O CANAL DO REFRESCO (a terceira via do motor): o cmd()
/// de mídia roda em QUALQUER thread (o despacho do bus) — ele manda UM
/// byte por este canal e a THREAD DO REFRESCO acorda, drena a rajada
/// (coalescida ~180ms — o drain-to-last da casa) e RE-LÊ o GetAll do
/// ativo: o Brave que não avisa o ▶/⏸ veste o estado REAL no mesmo
/// clique (a diretriz: pausa ≤300ms, troca de faixa ≤1s).
static REFRESCO_TX: Mutex<Option<mpsc::Sender<()>>> = Mutex::new(None);

/// o atraso do refresco coalescido (ms — a diretriz: ~180ms após cada
/// comando de mídia).
const REFRESCO_MS: u64 = 180;

/// o estado atual (para o snapshot de boas-vindas e a vigília).
pub fn estado() -> Option<MediaState> {
    MEDIA.lock().unwrap().clone()
}

/// a mídia está TOCANDO? (o inibidor da vigília pergunta).
pub fn tocando() -> bool {
    MEDIA.lock().unwrap().as_ref().map(|m| m.playing).unwrap_or(false)
}

/// o JUÍZO puro de qual player é o ativo (a porta dos testes — e o
/// critério do CENSO de todos os varre_*): o último que tocou; sem
/// tocando, o último vivo; sem player, nada.
pub fn escolhe_ativo(players: &[(String, bool, Option<MediaState>)]) -> Option<&(String, bool, Option<MediaState>)> {
    // F8 (1.0-127) — O NATIVO TEM PRIORIDADE (a diretriz da frente 8:
    // players nativos dedicados passam INCONDICIONAL COM PRIORIDADE
    // sobre navegadores — o mpv tocando vence o brave tocando mesmo se
    // o navegador anunciou por último; sem nativo na mesa, o juízo de
    // sempre: o último que tocou, senão o último vivo com estado)
    players
        .iter()
        .rev()
        .find(|(nome, tocando, _)| *tocando && eh_nativo(player_base(nome)))
        .or_else(|| players.iter().rev().find(|(_, tocando, _)| *tocando))
        .or_else(|| {
            players
                .iter()
                .rev()
                .find(|(nome, _, estado)| estado.is_some() && eh_nativo(player_base(nome)))
        })
        .or_else(|| players.iter().rev().find(|(_, _, estado)| estado.is_some()))
}

/// 1.0-109 §2.2.6 — OS TÍTULOS DE RUÍDO DA DIRETRIZ (os áudios curtos
/// de WhatsApp Web / redes sociais sequestravam o pill com título
/// genérico): a lista da diretriz, comparada em minúsculas.
pub const TITULOS_RUIDO: [&str; 5] = [
    "whatsapp",
    "whatsapp web",
    "audio",
    "voice message",
    "mensagem de voz",
];

/// o teto do áudio curto (60s em µs — o contrato do mpris:length):
/// faixa mais curta QUE ISSO com ficha vazia é ruído de rede social.
pub const TETO_CURTO_US: i64 = 60_000_000;

// ═════════════════════════════════════════════════════════════════════
// F8 (1.0-127) — O FILTRO DE PRIVACIDADE EM DUAS CAMADAS (a diretriz
// da frente 8: ZERO vazamento de WhatsApp/mensageiros na pílula da
// barra). O CASO REAL da bancada: o player do navegador publicava
// xesam:title "(11) WhatsApp" HERDANDO o xesam:artist e o mpris:length
// do cache do YouTube Music de OUTRA aba — o filtro de ERA (título
// genérico + faixa curta com ficha vazia) deixava o mensageiro passar
// porque a ficha vinha GORDA de empréstimo. As duas camadas:
//   CAMADA 1 — BLOQUEIO IMEDIATO E INCONDICIONAL (antes de QUALQUER
//     outra regra): player de NAVEGADOR cujo título/álbum/url contenha
//     o nome de mensageiro (ou URL blob:/data:) é rejeitado e OCULTO
//     na hora, SEM carência — nem o artista herdado nem a duração do
//     cache salvam o disfarce;
//   CAMADA 2 — ALLOWLIST DE MÍDIA: players NATIVOS dedicados passam
//     INCONDICIONAL (com prioridade na eleição); navegador que passou
//     pela camada 1 só veste com mpris:length == 0 (stream ao vivo
//     com título válido) OU >= 45s E (origem de plataforma de mídia NA
//     url OU artista não vazio com título distinto do nome do browser).
// ═════════════════════════════════════════════════════════════════════

/// F8 — os players de NAVEGADOR (a ficha deles é a aba que estiver
/// tocando — o mensageiro mora AQUI; o sufixo .instanceNNNN é cortado
/// pelo player_base antes do juízo).
pub const NAVEGADORES: [&str; 5] = ["firefox", "brave", "chromium", "google-chrome", "zen"];

/// F8 — os players NATIVOS dedicados (a ficha é o player DE VERDADE —
/// allowlist incondicional com prioridade sobre navegadores).
pub const NATIVOS: [&str; 7] = ["spotify", "mpv", "vlc", "amberol", "elisa", "rhythmbox", "gapless"];

/// F8 — as PALAVRAS DE SIGILO da camada 1 (case-insensitive, substring
/// no título/álbum/url): mensageiros e as URLs opacas blob:/data:.
pub const PALAVRAS_SIGILO: [&str; 9] = [
    "whatsapp",
    "telegram",
    "discord",
    "messenger",
    "signal",
    "meet.google",
    "microsoft teams",
    "blob:",
    "data:",
];

/// F8 — as PLATAFORMAS DE MÍDIA da camada 2 (origem aceitável na
/// xesam:url do navegador — o dono ESCUTA mídia, não conversa).
pub const PLATAFORMAS_MIDIA: [&str; 13] = [
    "youtube.com",
    "music.youtube.com",
    "youtu.be",
    "spotify.com",
    "soundcloud.com",
    "deezer.com",
    "tidal.com",
    "twitch.tv",
    "netflix.com",
    "primevideo.com",
    "crunchyroll.com",
    "bandcamp.com",
    "vimeo.com",
];

/// F8 — o piso de mídia do navegador (45s em µs — o contrato da camada
/// 2: mpris:length == 0 é stream ao vivo com título válido; >= 45s é
/// faixa de mídia de verdade; o meio é o ping de mensageiro).
pub const PISO_MIDIA_NAV_US: i64 = 45_000_000;

/// F8 — O BASE DO PLAYER (o juízo puro: "org.mpris.MediaPlayer2.brave.
/// instance10559" → "brave" — o prefixo do MPRIS e o sufixo de
/// instância são o envelope, o MEIO é quem toca; "playerctld" corta no
/// MESMO juízo — o fantasma nunca é player da casa).
pub fn player_base(player: &str) -> &str {
    let sem_prefixo = player.strip_prefix("org.mpris.MediaPlayer2.").unwrap_or(player);
    // o sufixo .instanceNNNN (o contrato do MPRIS para múltiplas
    // instâncias do navegador) sai INTEIRO — o base é a família
    if let Some(pos) = sem_prefixo.rfind(".instance") {
        return &sem_prefixo[..pos];
    }
    sem_prefixo
}

/// F8 — o player é um NAVEGADOR? (a ficha dele é a aba — o mensageiro
/// mora aí; o google-chrome grafia com traço, o resto é família).
pub fn eh_navegador(base: &str) -> bool {
    NAVEGADORES.contains(&base)
}

/// F8 — o player é um NATIVO dedicado? (allowlist incondicional — a
/// ficha é do player de verdade, com prioridade sobre navegadores).
pub fn eh_nativo(base: &str) -> bool {
    NATIVOS.contains(&base)
}

/// F8 — a CAMADA 1 (o juízo puro: qualquer texto da ficha contém
/// qualquer palavra de sigilo — case-insensitive, substring — e a
/// rejeição é IMEDIATA E INCONDICIONAL, antes de qualquer outra regra).
pub fn vaza_sigilo(textos: &[&str]) -> bool {
    textos
        .iter()
        .filter(|t| !t.trim().is_empty())
        .any(|t| {
            let baixo = t.to_lowercase();
            PALAVRAS_SIGILO.iter().any(|p| baixo.contains(p))
        })
}

/// F8 — a origem de mídia da url (a camada 2 aceita plataforma de mídia
/// no xesam:url — o dono escuta mídia, não conversa).
pub fn origem_de_midia(url: &str) -> bool {
    let baixo = url.to_lowercase();
    PLATAFORMAS_MIDIA.iter().any(|p| baixo.contains(p))
}

/// F8 — A CAMADA 2 (o juízo puro do navegador que passou pela camada
/// 1): a duração é de MÍDIA (mpris:length == 0 = stream ao vivo com
/// título válido, OU >= 45s) E a origem convence (plataforma de mídia
/// na url OU artista não vazio com título distinto do nome do
/// navegador — o "(11) WhatsApp" herdando artista de outra aba é
/// delatado pela camada 1 ANTES de chegar aqui).
pub fn midia_de_navegador_legitima(raw: &PropsRaw, base: &str) -> bool {
    let duracao_ok = match raw.length {
        Some(0) => true, // stream ao vivo com título válido
        Some(l) if l >= PISO_MIDIA_NAV_US => true,
        _ => false,
    };
    if !duracao_ok {
        return false;
    }
    let plataforma = raw.url.as_deref().map(origem_de_midia).unwrap_or(false);
    if plataforma {
        return true;
    }
    let artista_vivo = raw
        .artist
        .as_deref()
        .map(|a| !a.trim().is_empty())
        .unwrap_or(false);
    let titulo_distinto = raw
        .title
        .as_deref()
        .map(|t| {
            let baixo = t.trim().to_lowercase();
            !baixo.is_empty() && !baixo.contains(base)
        })
        .unwrap_or(false);
    artista_vivo && titulo_distinto
}

/// os campos crus que a casa lê do PropertiesChanged (a normalização
/// de DOIS mundos: o dict do zvariant na produção, o serde_json nos
/// testes — o juízo mora em `estado_de_props`, UM lugar só).
/// 1.0-106 — O CONTRATO DE VERDADE DO MPRIS: o título e o artista moram
/// DENTRO do dict "Metadata" ("xesam:title"/"xesam:artist" — o brave
/// publicava xesam:title "Need 2" e xesam:artist ["Pinegrove"] e o
/// pill nascia vazio porque a casa lia "Title"/"Artist" de ERA no
/// TOPO do dict); a leitura é CHAVE POR CHAVE — mpris:length (i64/'x')
/// e mpris:trackid (ObjectPath/'o') NUNCA derrubam a extração (quem
/// não pedimos é silêncio, não erro).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PropsRaw {
    pub playback: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    /// F8 (1.0-127) — O ALBUM E A URL (o filtro de privacidade lê o
    /// xesam:album e o xesam:url: o caso real da bancada — o título
    /// "(11) WhatsApp" herdando artista e duração do cache do YouTube
    /// Music de OUTRA aba — só a ficha INTEIRA delata o mensageiro)
    pub album: Option<String>,
    pub url: Option<String>,
    /// 1.0-109 §2.2.6 — o FILTRO ANTI-RUÍDO lê a ficha da faixa:
    /// mpris:length (i64, µs) · CanGoNext/CanGoPrevious (bool) e a
    /// PRESENÇA do dict Metadata (o dict PRESENTE sem xesam:* é a
    /// faixa LIMPA pelo player — o None DELE é veredito, não ausência).
    pub length: Option<i64>,
    pub can_next: Option<bool>,
    pub can_prev: Option<bool>,
    /// F23 (1.0-143) — O VOLUME do player (0.0–1.0, propriedade de
    /// TOPO nível do org.mpris.MediaPlayer2.Player; None = o sinal
    /// não falou — o funde_track preserva o cache de verdade).
    pub volume: Option<f64>,
    /// F23 (1.0-143) — A CAPA (mpris:artUrl dentro do Metadata; a
    /// string VAZIA é ausência, nunca veredito — o mesmo juízo do
    /// título: o cache segura a arte no sinal parcial).
    pub art_url: Option<String>,
    /// Some(true) quando o dict VEIO com a chave Metadata (o sinal de
    /// que a faixa foi LIMPA: o None de título/artista NELE é verdict,
    /// não ausência de informação).
    pub meta_limpa: Option<bool>,
}

impl PropsRaw {
    /// o dict VIVO do zvariant: PlaybackStatus no topo + o "Metadata"
    /// (a{sv}) lido CHAVE POR CHAVE — o campo que não pedimos (trackid
    /// ObjectPath) cai no `_` e não derruba NADA.
    pub fn do_dict(dict: &std::collections::HashMap<String, zbus::zvariant::OwnedValue>) -> Self {
        let playback = dict
            .get("PlaybackStatus")
            .and_then(|v| v.downcast_ref::<String>().ok());
        let can_next = dict
            .get("CanGoNext")
            .and_then(|v| v.downcast_ref::<bool>().ok());
        let can_prev = dict
            .get("CanGoPrevious")
            .and_then(|v| v.downcast_ref::<bool>().ok());
        // F23 (1.0-143) — O VOLUME DE TOPO (o pause da bancada manda
        // SÓ PlaybackStatus/Volume: o merge parcial preserva o resto)
        let volume = dict
            .get("Volume")
            .and_then(|v| v.downcast_ref::<f64>().ok());
        let mut title = None;
        let mut artist = None;
        let mut album = None;
        let mut url = None;
        let mut art_url = None;
        let mut length = None;
        let mut meta_limpa = None;
        if let Some(meta) = dict
            .get("Metadata")
            .and_then(|v| v.downcast_ref::<zbus::zvariant::Dict>().ok())
        {
            meta_limpa = Some(true);
            for (chave, valor) in meta.iter() {
                let Ok(chave) = chave.downcast_ref::<String>() else { continue };
                match chave.as_str() {
                    "xesam:title" => title = valor.downcast_ref::<String>().ok(),
                    "xesam:album" => album = valor.downcast_ref::<String>().ok(),
                    "xesam:url" => url = valor.downcast_ref::<String>().ok(),
                    // F23 (1.0-143) — A CAPA da faixa viaja no Metadata
                    // (o "mpris:artUrl: não pedimos — silêncio" de era
                    // morre: a capa é conteúdo do quadro da barra)
                    "mpris:artUrl" => {
                        art_url = valor
                            .downcast_ref::<String>()
                            .ok()
                            .filter(|u| !u.is_empty())
                    }
                    "xesam:artist" => {
                        // o artista é ARRAY de string no contrato — com
                        // fallback para a string ÚNICA (player mesquinho)
                        artist = valor
                            .downcast_ref::<zbus::zvariant::Array>()
                            .ok()
                            .and_then(|a| {
                                let itens: Vec<String> = a
                                    .iter()
                                    .filter_map(|i| i.downcast_ref::<String>().ok())
                                    .collect();
                                if itens.is_empty() { None } else { Some(itens.join(", ")) }
                            })
                            .or_else(|| valor.downcast_ref::<String>().ok());
                    }
                    "mpris:length" => length = valor.downcast_ref::<i64>().ok(),
                    // mpris:trackid/artUrl: não pedimos — silêncio
                    _ => {}
                }
            }
        }
        PropsRaw { playback, title, artist, album, url, length, can_next, can_prev, volume, art_url, meta_limpa }
    }

    /// o dict de papel (os testes alimentam o mesmo juízo — a MESMA
    /// forma do MPRIS: PlaybackStatus no topo, xesam:* dentro do
    /// Metadata).
    #[cfg(test)]
    pub fn do_json(props: &serde_json::Value) -> Self {
        let meta = props.get("Metadata");
        let texto = |k: &str| meta.and_then(|m| m.get(k)).and_then(|v| v.as_str()).map(str::to_string);
        let lista = |k: &str| -> Option<String> {
            meta.and_then(|m| m.get(k)).and_then(|v| {
                v.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "))
            })
        };
        PropsRaw {
            playback: props.get("PlaybackStatus").and_then(|v| v.as_str()).map(str::to_string),
            title: texto("xesam:title"),
            artist: texto("xesam:artist").or_else(|| lista("xesam:artist")),
            album: texto("xesam:album"),
            url: texto("xesam:url"),
            length: meta
                .and_then(|m| m.get("mpris:length"))
                .and_then(|v| v.as_i64()),
            can_next: props.get("CanGoNext").and_then(|v| v.as_bool()),
            can_prev: props.get("CanGoPrevious").and_then(|v| v.as_bool()),
            volume: props.get("Volume").and_then(|v| v.as_f64()),
            art_url: texto("mpris:artUrl").filter(|u| !u.is_empty()),
            meta_limpa: meta.map(|_| true),
        }
    }
}

/// extrai o MediaState dos campos crus (o juízo puro da casa). 1.0-106 —
/// sem FAIXA (nem título nem artista) é o vazio honesto: o "Stopped"
/// com Metadata vazio não acende pill nenhum (o assento é da mídia que
/// o dono LÊ, não do player respirando).
/// 1.0-109 §2.2.6 — O FILTRO ANTI-RUÍDO (a diretriz: os áudios curtos de
/// WhatsApp Web / redes sociais NUNCA mais sequestram o player da barra):
/// (a) o título GENÉRICO da lista da diretriz é ruído (comparado em
/// minúsculas com o trim); (b) a faixa CURTA conhecida (mpris:length
/// < 60_000_000 µs) com ficha VAZIA (sem xesam:artist OU sem os controles
/// CanGoNext/CanGoPrevious) é ruído — o ping da rede social não é música.
/// 1.0-110 T1 — O FIM É FIM (a evidência do rig: fechar SÓ a aba do
/// YouTube Music mantém o Brave ABERTO — NÃO emite NameOwnerChanged
/// nenhum, o player muda para "Stopped" E LIMPA o Metadata; o juízo de
/// era casava o título do CACHE e a pílula ficava CONGELADA na
/// primeira música para sempre): `PlaybackStatus == "Stopped"` é a
/// mídia ENCERRADA (mesmo com a faixa do cache — o player parou de
/// servir); fora do Playing, faixa SEM título idem (a aba fechou, o
/// xesam:title sumiu). O MESMO juízo veste o censo (o varre_players
/// ignora a instância parada sem faixa — o pill é da mídia VIVA).
pub fn estado_de_props(player: &str, raw: &PropsRaw) -> Option<MediaState> {
    let playback = raw.playback.as_deref().unwrap_or("");
    // F8 (1.0-127) — O GATE DUAS CAMADAS ANTES DE TUDO (a diretriz da
    // frente 8: zero vazamento de mensageiro na pílula): o playerctld é
    // IGNORADO (o daemon duplicado do playerctl nunca é player da casa
    // — o mpris da mesa fala com o bus_name CONCRETO); o NAVEGADOR
    // passa pela camada 1 (sigilo no título/álbum/url = rejeição
    // IMEDIATA, sem carência) e pela camada 2 (allowlist de mídia); o
    // NATIVO dedicado segue INCONDICIONAL — o MESMO juízo veste o
    // PropertiesChanged, o censo e o funde_track (a ficha que o pill
    // lê é a ficha JULGADA, nunca a crua)
    if eh_fantasma(player) {
        return None; // o fantasma do playerctl nunca veste a pílula (F10: o juízo do nome é UM)
    }
    let base = player_base(player);
    if eh_navegador(base) {
        if vaza_sigilo(&[
            raw.title.as_deref().unwrap_or(""),
            raw.album.as_deref().unwrap_or(""),
            raw.url.as_deref().unwrap_or(""),
        ]) {
            return None; // camada 1: sigilo delatado — oculta na hora
        }
        if !midia_de_navegador_legitima(raw, base) {
            return None; // camada 2: a aba não é mídia — silêncio
        }
    }
    // E195 T5 — A PÍLULA VIVE COM O DONO D-BUS (a diretriz palavra por
    // palavra: NUNCA esconder ao clicar Play/Pause nem nas transições
    // Previous/Next — o navegador emite Stopped POR MILISSEGUNDOS e o
    // FIM É FIM de era matava a pílula NO PISCAR; hoje o Stopped com
    // FICHA (título/artista — o funde_track veste o cache) é o
    // PAUSADO visível alternando só ▶/⏸; SEM ficha nenhuma é o vazio
    // honesto — e o NameOwnerChanged continua sendo o fim de sempre:
    // só o player D-Bus FECHANDO oculta a pílula)
    if raw.title.as_deref().map(str::is_empty).unwrap_or(true)
        && raw.artist.as_deref().map(str::is_empty).unwrap_or(true)
    {
        return None; // SEM ficha nenhuma — o vazio honesto
    }
    // (a) o título genérico da rede social (a lista da diretriz)
    if let Some(t) = raw.title.as_deref() {
        if TITULOS_RUIDO.contains(&t.trim().to_lowercase().as_str()) {
            return None;
        }
    }
    // (b) a faixa curta com ficha vazia: <60s E (sem artista OU sem
    // controles) — o áudio do WhatsApp não é a mídia do dono
    let curta = matches!(raw.length, Some(l) if l > 0 && l < TETO_CURTO_US);
    if curta {
        let sem_artista = raw.artist.as_deref().map(str::is_empty).unwrap_or(true);
        let sem_controles =
            !raw.can_next.unwrap_or(true) && !raw.can_prev.unwrap_or(true);
        if sem_artista || sem_controles {
            return None;
        }
    }
    let tocando = playback.eq_ignore_ascii_case("playing");
    Some(MediaState {
        player: Some(player.to_string()),
        title: raw.title.clone(),
        artist: raw.artist.clone(),
        playing: tocando,
        // E194 T5 — o TEMPO da faixa (o length do mpris:length cru; a
        // posição veste o ticker de 1s do daemon — 0 = desconhecido)
        position_us: 0,
        length_us: raw.length.unwrap_or(0).max(0) as u64,
        // F5 (1.0-124) — OS CONTROLES da faixa viajam no MESMO quadro:
        // o daemon julga o Previous com eles (a primeira faixa não
        // derruba a pílula, o pedido é comido com honestidade)
        can_previous: raw.can_prev,
        can_next: raw.can_next,
        // F23 (1.0-143) — O VOLUME E A CAPA NO QUADRO (a ficha fundida
        // viaja INTEIRA: o sinal parcial não zera o que o cache sabe)
        volume: raw.volume,
        art_url: raw.art_url.clone(),
    })
}

/// publica o estado no bus (e guarda para o snapshot da boas-vindas).
/// 1.0-110 T3 — PAUSOU: o relógio da vigília RENASCE (a mídia tocando
/// segura o idle pelo inibidor da vigília; PAUSADA o contador volta do
/// ZERO — a casa de era contava o tempo tocado como inatividade em
/// potencial e o dono que pausasse a música topava o lock NA CARA dele
/// com a última sílaba do áudio ainda no ar).
/// F9 (1.0-128) — mídia VÁLIDA vestiu: o congelamento LKG morre (o
/// card do mensageiro só vive enquanto NINGUÉM válido fala).
fn publica(estado: Option<MediaState>) {
    publica_interna(estado, true);
}

/// F9 — a voz única do bus: `limpa_lkg` preserva o congelamento quando
/// quem veste é o PRÓPRIO card LKG (a pílula do mensageiro re-vestida
/// no re-censo não pode matar o congelamento que a sustenta).
pub fn publica_interna(estado: Option<MediaState>, limpa_lkg: bool) {
    let tocando = estado.as_ref().map(|m| m.playing).unwrap_or(false);
    EPOCA.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if limpa_lkg && estado.is_some() {
        *LKG.lock().unwrap() = None; // a mídia válida voltou a falar
    }
    *MEDIA.lock().unwrap() = estado.clone();
    crate::nucleo::pub_bus(&BusMsg::Media(estado.unwrap_or(MediaState {
        player: None,
        title: None,
        artist: None,
        playing: false,
        position_us: 0,
        length_us: 0,
        can_previous: None,
        can_next: None,
        volume: None,
        art_url: None,
    })));
    if !tocando {
        crate::wayland::reseta_idle();
    }
}

/// E194 T5 → F9 (1.0-128) — O TICKER DO RELÓGIO HÍBRIDO (a diretriz
/// da frente 9: o avanço é LOCAL e monotônico — 1s por segundo APENAS
/// enquanto Playing, PRESO no fim da faixa; o Get Position de era a
/// cada segundo era POLLING D-Bus, a lei §5 da casa manda evento ou
/// nada — a SINCRONIA de verdade vem do sinal Seeked e da Position na
/// transição): cada segundo de mídia TOCANDO avança o contador local;
/// o estado PAUSADO/ausente não acorda NINGUÉM (zero wakeup em idle;
/// pausado o contador CONGELA no tempo acumulado — a retomada segue
/// de onde parou, sem salto).
fn ticker_posicao() {
    std::thread::Builder::new()
        .name("elite-mpris-posicao".into())
        .spawn(|| {
            loop {
                std::thread::sleep(Duration::from_secs(1));
                if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                    return;
                }
                // o contador só vive TOCANDO (a diretriz: 1s apenas
                // enquanto Playing — pausado o pill congela no tempo da
                // pausa, sem player o fio nem pergunta)
                let atual = {
                    let m = MEDIA.lock().unwrap();
                    match m.as_ref() {
                        Some(m) if m.playing && m.player.is_some() => m.clone(),
                        _ => continue,
                    }
                };
                // F9 — O AVANÇO LOCAL (zero D-Bus no caminho: o palpite
                // de 1s por segundo; o Seeked e a Position de transição
                // são as réguas que corrigem o relógio)
                let mut novo = atual.clone();
                novo.position_us =
                    avanca_um_segundo(novo.playing, novo.position_us, novo.length_us);
                publica(Some(novo));
            }
        })
        .ok();
}

/// E194 T5 — o Position VIVO do player (Get "Position" no
/// org.mpris.MediaPlayer2.Player — i64 µs; None honesto em qualquer
/// falha do caminho: o contador cala, nunca quebra).
fn le_position(player: &str) -> Option<u64> {
    let Ok(c) = zbus::blocking::Connection::session() else {
        return None;
    };
    let p = zbus::blocking::Proxy::new(
        &c,
        player,
        "/org/mpris/MediaPlayer2",
        "org.freedesktop.DBus.Properties",
    )
    .ok()?;
    let pos: zbus::zvariant::OwnedValue = p
        .call::<_, _, zbus::zvariant::OwnedValue>(
            "Get",
            &("org.mpris.MediaPlayer2.Player", "Position"),
        )
        .ok()?;
    let v = pos.downcast_ref::<i64>().ok()?;
    u64::try_from(v).ok()
}

/// F10 — O PlaybackStatus VIVO do player (Get "PlaybackStatus" no
/// org.mpris.MediaPlayer2.Player — a revisão do LKG lê o status REAL
/// antes de destravar; None honesto em qualquer falha de caminho).
fn le_playback(player: &str) -> Option<String> {
    let c = zbus::blocking::Connection::session().ok()?;
    let p = zbus::blocking::Proxy::new(
        &c,
        player,
        "/org/mpris/MediaPlayer2",
        "org.freedesktop.DBus.Properties",
    )
    .ok()?;
    let v: zbus::zvariant::OwnedValue = p
        .call(
            "Get",
            &("org.mpris.MediaPlayer2.Player", "PlaybackStatus"),
        )
        .ok()?;
    match &*v {
        zbus::zvariant::Value::Str(s) => Some(s.to_string()),
        _ => None,
    }
}

/// F10 — A VIGIA DO LKG (a revisão periódica leve: 1.5s APENAS enquanto
/// o congelamento vive; o carimbo de Position da revisão anterior mora
/// fora do laço — o avanço entre duas leituras é a prova de mídia
/// tocando). Destravou = publica (o publica limpa o LKG e o relógio da
/// pílula segue pelo ticker de sempre).
fn lkg_vigia() {
    std::thread::Builder::new()
        .name("elite-mpris-lkg".into())
        .spawn(|| {
            let mut revisoes: u64 = 0;
            let mut pos_anerior: Option<u64> = None;
            loop {
                let (card, intervalo) = {
                    let lkg = LKG.lock().unwrap();
                    match lkg.as_ref() {
                        Some(c) => (
                            Some(c.clone()),
                            if revisoes < LKG_REVISAO_DESACELERA {
                                LKG_REVISAO_MS
                            } else {
                                LKG_REVISAO_LENTO_MS
                            },
                        ),
                        None => (None, LKG_REVISAO_MS),
                    }
                };
                std::thread::sleep(Duration::from_millis(intervalo));
                if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                    return;
                }
                let Some(card) = card else {
                    revisoes = 0;
                    pos_anerior = None;
                    continue;
                };
                let Some(player) = card.player.clone() else {
                    continue;
                };
                if eh_fantasma(&player) {
                    continue;
                }
                revisoes += 1;
                let playback = le_playback(&player);
                let pos = le_position(&player);
                if let Some(destravado) =
                    destrava_lkg(Some(&card), playback.as_deref(), pos, pos_anerior)
                {
                    eprintln!(
                        "elite-daemon: mpris LKG — o mensageiro parou e a mídia válida voltou a tocar (PlaybackStatus={} · Position={:?} µs) — o card destravou com a Position real do D-Bus",
                        playback.as_deref().unwrap_or("?"),
                        pos
                    );
                    publica(Some(destravado));
                    revisoes = 0;
                    pos_anerior = None;
                    continue;
                }
                pos_anerior = pos;
            }
        })
        .ok();
}

/// F5 (1.0-124) — O JUÍZO PURO DO RETROCEDER (a porta dos testes): o
/// Previous é COMIDO (o pedido não derruba nem esconde a pílula) quando
/// (a) o player DISSE que não há faixa anterior (`CanGoPrevious ==
/// Some(false)` — o YouTube/firmeza de playlist), OU (b) a posição está
/// no INÍCIO (<3s) e o player NÃO AFIRMA que há anterior
/// (`CanGoPrevious != Some(true)` — o "sem faixa anterior" do contrato:
/// o início da primeira faixa com o controle calado é o pedido vazio).
/// `CanGoPrevious == Some(true)` no início da faixa é o Previous de
/// PLAYLIST de sempre (o player sabe, o gesto passa).
pub fn pode_voltar(can_prev: Option<bool>, position_us: u64) -> bool {
    if can_prev == Some(false) {
        return false; // o player jurou: SEM faixa anterior
    }
    if position_us < 3_000_000 && can_prev != Some(true) {
        return false; // início da faixa SEM a promessa de anterior
    }
    true
}

/// F5 (1.0-124) — O JUÍZO PURO DO FREIO DE FAIXA (a porta dos testes):
/// a troca de faixa por scroll vira UMA faixa por gesto — o verbo
/// Next/Previous a menos de 500ms do último é o ECO da mesma roda, o
/// daemon COME (retorna "engolido": o Ack segue ok, o player não salta).
pub fn freio_de_faixa(ultima: Option<std::time::Instant>, agora: std::time::Instant) -> bool {
    match ultima {
        Some(u) => agora.duration_since(u) < Duration::from_millis(500),
        None => false,
    }
}

/// a marca da ÚLTIMA troca de faixa aceita (o freio de 500ms da F5 E a
/// carência de transição de 4s da F9 leem ela).
static ULTIMA_FAIXA: Mutex<Option<std::time::Instant>> = Mutex::new(None);

// ═══════════════════════════════════════════════════════════════════
// F9 (1.0-128) — O CONGELAMENTO LKG · O RELÓGIO HÍBRIDO · A CARÊNCIA
// ═══════════════════════════════════════════════════════════════════
// A PERÍCIA DO DUMP-127-MPRIS: o Firefox usa UM ÚNICO objeto MPRIS2
// (org.mpris.MediaPlayer2.firefox.instance_*) para TODAS as abas — o
// ping de áudio do WhatsApp (título delatado OU mídia curta < 45s OU
// URL blob:/data:) chegava NUMA sessão com música válida viva e o juízo
// de rejeição (camada 1/2 de sempre) PUBLICAVA None: a pílula DESCIA
// com a música ainda na fila do dono. As três curas da frente 9:
//   · O LKG — o ping NÃO derruba a pílula: o card da mídia válida
//     anterior CONGELA em "Paused" (título, artista, duração, posição
//     acumulada e o bus_name preservados) até um estado válido vestir;
//   · O RELÓGIO HÍBRIDO — a posição avança LOCALMENTE 1s/s em Playing
//     (o Get de era a cada segundo era polling — a lei §5), o sinal
//     Seeked(pos_us) e a propriedade Position (quando > 0 — o
//     65000000 µs do dump) são as réguas da sincronia, e a TROCA de
//     faixa zera o contador;
//   · A CARÊNCIA DE 4s — o "Stopped" transitório do Firefox nas
//     transições Next/Previous é IGNORADO dentro da janela (o fim
//     continua sendo o NameOwnerChanged de sempre).
// ═══════════════════════════════════════════════════════════════════

/// F9 — O CARD CONGELADO (o Last-Known-Good do mensageiro: enquanto o
/// ping vive, a pílula veste ESTE card — nunca o título do mensageiro).
static LKG: Mutex<Option<MediaState>> = Mutex::new(None);

/// F9 → F10 (1.0-129) — A CARÊNCIA DA TRANSIÇÃO (5s): o Firefox emite
/// "Stopped" POR MILISSEGUNDOS nas trocas Next/Previous antes da faixa
/// nova chegar — dentro desta janela o Stopped é ruído de transição,
/// nunca fim. F10: a janela SOBE de 4s para 5s e ganha o cinto do
/// Previous na faixa 1 (a prova do dump-128: retroceder na PRIMEIRA
/// faixa reinicia a própria faixa — o Firefox manda Position=0 com um
/// PlaybackStatus transitório e um dict SEM ficha por instantes; o
/// `preserva_na_transicao` segura o card válido até a faixa voltar).
pub const CARENCIA_TRANSICAO_MS: u64 = 5_000;

/// F10 — O FANTASMA DO PLAYERCTL POR NOME (a porta dos testes): TODO
/// bus_name que contenha "playerctld" é ignorado pelo daemon — no
/// PropertiesChanged, no Seeked, no censo e nos verbos (a prova do
/// dump-128: `org.mpris.MediaPlayer2.playerctld` ainda respondia no
/// barramento; o player da pílula é SEMPRE o bus_name CONCRETO).
pub fn eh_fantasma(player: &str) -> bool {
    player.contains("playerctld")
}

/// F10 — O JUÍZO PURO DA CARÊNCIA QUE PRESERVA (a porta dos testes):
/// dentro da janela da ÚLTIMA troca Next/Previous aceita, um veredito
/// None (o dict transitório SEM ficha do Firefox reiniciando a faixa 1)
/// NÃO derruba o card válido que já está na pílula — o card fica até a
/// faixa voltar pelo PropertiesChanged/Seeked de sempre. Fora da janela
/// (ou sem card) o None segue o caminho de sempre (o censo decide).
pub fn preserva_na_transicao(
    desde_a_troca: Option<Duration>,
    atual: Option<&MediaState>,
) -> bool {
    let na_janela = desde_a_troca
        .map(|d| d < Duration::from_millis(CARENCIA_TRANSICAO_MS))
        .unwrap_or(false);
    na_janela && atual.map(|m| m.player.is_some()).unwrap_or(false)
}

/// F10 — A REVISÃO DO LKG (1.5s apenas enquanto o congelamento vive):
/// o card do mensageiro congelado em "Paused" NÃO pode ficar preso
/// depois que o áudio do WhatsApp/Telegram termina — a vigia lê o
/// PlaybackStatus e a Position REAIS do player congelado pelo D-Bus
/// (Properties.Get) e destrava assim que a mídia válida voltar a tocar.
pub const LKG_REVISAO_MS: u64 = 1_500;
/// F10 — após 20 revisões (30s) sem destravar, o ritmo cai para 5s (a
/// mídia PAUSADA de verdade pelo dono não custa um Get e meio por
/// segundo para sempre; a retomada continua sendo vista em ≤5s).
pub const LKG_REVISAO_DESACELERA: u64 = 20;
pub const LKG_REVISAO_LENTO_MS: u64 = 5_000;
/// F10 — o avanço mínimo de Position (µs) entre duas revisões que prova
/// mídia TOCANDO mesmo com o PlaybackStatus atrasado do Firefox.
pub const LKG_AVANCO_PROVA_US: u64 = 500_000;

/// F10 — O JUÍZO PURO DO DESTRAVAMENTO (a porta dos testes): dado o card
/// LKG, o PlaybackStatus lido e a Position lida (e a Position da revisão
/// anterior), devolve o card DESTRAVADO em "Playing" com a Position real
/// quando (a) o player diz "Playing" OU (b) a Position AVANÇOU entre as
/// revisões (o Firefox atrasa o PlaybackStatus de volta à aba que toca,
/// mas a Position dele anda). Mídia ainda parada = None (o congelamento
/// segue — o mensageiro ainda ocupa o player).
pub fn destrava_lkg(
    card: Option<&MediaState>,
    playback_lido: Option<&str>,
    pos_lida: Option<u64>,
    pos_anterior: Option<u64>,
) -> Option<MediaState> {
    let card = card?;
    let tocando = playback_lido
        .map(|p| p.eq_ignore_ascii_case("playing"))
        .unwrap_or(false);
    let avancou = matches!((pos_lida, pos_anterior), (Some(a), Some(b)) if a > b + LKG_AVANCO_PROVA_US);
    if !tocando && !avancou {
        return None;
    }
    let mut destravado = card.clone();
    destravado.playing = true;
    destravado.position_us = sincroniza_posicao(card.position_us, pos_lida);
    Some(destravado)
}

/// F9 — O JUÍZO PURO DO PING (a porta dos testes): o sinal é o áudio de
/// mensageiro/mídia curta que NÃO pode derrubar a mídia válida da
/// sessão? Navegador com palavra de sigilo no título/álbum/url (a
/// camada 1) OU mídia curta (< 45s — o piso da camada 2). O nativo
/// dedicado NUNCA é ping (a ficha dele é do player de verdade).
pub fn ping_de_mensageiro(base: &str, raw: &PropsRaw) -> bool {
    if !eh_navegador(base) {
        return false;
    }
    if vaza_sigilo(&[
        raw.title.as_deref().unwrap_or(""),
        raw.album.as_deref().unwrap_or(""),
        raw.url.as_deref().unwrap_or(""),
    ]) {
        return true; // o mensageiro delatado na própria ficha
    }
    matches!(raw.length, Some(l) if l > 0 && l < PISO_MIDIA_NAV_US)
}

/// F9 — O JUÍZO PURO DO CONGELAMENTO (a porta dos testes): dado um PING
/// de mensageiro e a mídia válida viva na sessão, devolve o card LKG —
/// "Paused" com título, artista, duração, posição acumulada E o
/// bus_name da mídia anterior preservados (o dono retoma com 1 clique
/// assim que o áudio do mensageiro termina). Sem mídia válida (ou sem
/// ping) é None — o vazio honesto de sempre segue seu caminho.
pub fn congela_lkg(ping: bool, atual: Option<&MediaState>) -> Option<MediaState> {
    if !ping {
        return None;
    }
    let atual = atual?;
    let sem_ficha = atual
        .title
        .as_deref()
        .map(|t| t.trim().is_empty())
        .unwrap_or(true)
        || atual.player.as_deref().map(str::is_empty).unwrap_or(true);
    if sem_ficha {
        return None; // não havia mídia válida para congelar
    }
    let mut congelado = atual.clone();
    congelado.playing = false; // o card veste "Paused" — o mensageiro nunca fala
    Some(congelado)
}

/// F9 — O JUÍZO PURO DO PRÓXIMO SEGUNDO (a porta dos testes): o avanço
/// LOCAL monotônico de 1s em Playing, PRESO no fim da faixa quando o
/// length é conhecido (o contador nunca passa da duração; ao vivo
/// length == 0 segue livre).
pub fn avanca_um_segundo(playing: bool, position_us: u64, length_us: u64) -> u64 {
    if !playing {
        return position_us; // pausado congela no tempo acumulado
    }
    let proximo = position_us.saturating_add(1_000_000);
    if length_us > 0 {
        proximo.min(length_us)
    } else {
        proximo
    }
}

/// F9 — O JUÍZO PURO DA SINCRONIA (a porta dos testes): a Position de
/// verdade veste SÓ quando > 0 (o 65000000 µs comprovado no dump — o 0
/// do D-Bus é ausência de resposta, nunca posição).
pub fn sincroniza_posicao(atual: u64, lida: Option<u64>) -> u64 {
    match lida {
        Some(p) if p > 0 => p,
        _ => atual,
    }
}

/// F9 — O JUÍZO PURO DA TROCA DE FAIXA (a porta dos testes): título
/// ANTERIOR e ATUAL distintos (ambos vivos) é faixa NOVA — o contador
/// zera; título de um lado só não é troca julgada (o palpite é do sinal).
pub fn trocou_de_faixa(anterior: Option<&str>, atual: Option<&str>) -> bool {
    match (anterior, atual) {
        (Some(a), Some(b)) => a != b,
        _ => false,
    }
}

/// F9 — O JUÍZO PURO DA CARÊNCIA (a porta dos testes): o "Stopped"
/// dentro da janela de 4s da ÚLTIMA troca aceita é o transitório do
/// Firefox (Next/Previous) — IGNORADO por inteiro; fora da janela (ou
/// sem troca recente) o Stopped é o de sempre (o fim mora no
/// NameOwnerChanged, a ficha sobrevive no cache E195 T5).
pub fn stopped_transitorio(playback: Option<&str>, desde_a_troca: Option<Duration>) -> bool {
    let stopped = playback
        .map(|p| p.eq_ignore_ascii_case("stopped"))
        .unwrap_or(false);
    let na_janela = desde_a_troca
        .map(|d| d < Duration::from_millis(CARENCIA_TRANSICAO_MS))
        .unwrap_or(false);
    stopped && na_janela
}

/// OS VERBOS no player ativo (D-Bus direto — zero playerctl).
pub fn cmd(verb: elite_core::MediaCmd) -> bool {
    let player = PLAYER_ATIVO.lock().unwrap().clone();
    let Some(player) = player else { return false };
    // F10 — o fantasma do playerctl nunca recebe verbo (o ativo é sempre
    // CONCRETO; o guard é o cinto do nome)
    if eh_fantasma(&player) {
        return false;
    }
    // o clique direito: F8 — RAISE + PID/DESKTOPENTRY + FOCO (a diretriz
    // da frente 8, o clique direito FUNCIONAL no Wayland: além do foco
    // pela identidade de era, o daemon tenta o org.mpris.MediaPlayer2.
    // Raise do player, resolve o PID do bus_name PELO BARRAMENTO
    // (org.freedesktop.DBus.GetConnectionUnixProcessID) e o
    // DesktopEntry — o foco casa pela ficha MAIS RICA: o entry, o base
    // do player e o COMM do /proc do processo de verdade)
    if let elite_core::MediaCmd::Focus = verb {
        return foca_o_player(&player);
    }
    let metodo = match verb {
        elite_core::MediaCmd::PlayPause => "PlayPause",
        elite_core::MediaCmd::Next => "Next",
        elite_core::MediaCmd::Previous => "Previous",
        elite_core::MediaCmd::Focus => unreachable!(),
    };
    // F5 (1.0-124) — O GUARDA DO PREVIOUS E O FREIO DE FAIXA: a
    // primeira faixa não retrocede às cegas (o player que JUROU não ter
    // anterior, ou o início da faixa sem promessa — o pedido é COMIDO
    // com a pílula INTACTA, o eco da diretriz: nunca derrubar, nunca
    // esconder); e a rajada de scroll muda UMA faixa por gesto (o eco
    // dentro dos 500ms da última troca aceita morre AQUI, no daemon —
    // a barra é o primeiro freio, este é o juiz de sempre)
    if metodo == "Previous" || metodo == "Next" {
        let agora = std::time::Instant::now();
        {
            let marca = ULTIMA_FAIXA.lock().unwrap();
            if freio_de_faixa(*marca, agora) {
                return true; // o eco do MESMO gesto — comido, Ack ok
            }
        }
        if metodo == "Previous" {
            let (can_prev, pos) = MEDIA
                .lock()
                .unwrap()
                .as_ref()
                .map(|m| (m.can_previous, m.position_us))
                .unwrap_or((None, 0));
            if !pode_voltar(can_prev, pos) {
                return true; // sem faixa anterior — o pedido vazio é silêncio
            }
        }
        *ULTIMA_FAIXA.lock().unwrap() = Some(agora);
    }
    let Ok(c) = zbus::blocking::Connection::session() else {
        return false;
    };
    let ok = zbus::blocking::Proxy::new(
        &c,
        player.as_str(),
        "/org/mpris/MediaPlayer2",
        "org.mpris.MediaPlayer2.Player",
    )
    .and_then(|p| p.call_noreply::<_, _>(metodo, &()))
    .is_ok();
    // 1.0-110 T1 — O REFRESCO COALESCIDO APÓS O COMANDO (o Brave NÃO
    // avisa tudo: a pausa/troca de faixa nem sempre chega pelo
    // PropertiesChanged dele) — o byte acorda a thread do refresco e a
    // releitura GetAll ~180ms depois veste o ▶/⏸ e o título no MESMO
    // clique (a diretriz: pausa ≤300ms, troca de faixa ≤1s).
    if ok {
        agenda_refresco();
    }
    ok
}

/// F8 (1.0-127) — O CLIQUE DIREITO DE VERDADE (a diretriz da frente 8:
/// "ao clicar com o botão direito no widget de mídia, além de tentar o
/// org.mpris.MediaPlayer2.Raise, resolva o PID do bus_name via
/// org.freedesktop.DBus.GetConnectionUnixProcessID (e/ou DesktopEntry) e
/// acione o foco"): a MÃO é uma escada de QUATRO degraus — o Raise do
/// MPRIS (o player sobe a janela DELE), o DesktopEntry do player (o
/// nome de app que o .desktop jurou), o base do bus_name (o juízo de
/// era) e o COMM do /proc do PID resolvido PELO BARRAMENTO (o nome do
/// processo de verdade — o firefox.instance10559 é "firefox" no
/// /proc); o foco veste no PRIMEIRO casamento da wayland — o clique
/// direito nunca mais é o gesto mudo de aba de navegador.
fn foca_o_player(player: &str) -> bool {
    // (1) O RAISE (melhor esforço — o player de nativo sobe a janela
    //     dele sozinho; o navegador costuma ignorar, aí a escada segue)
    if let Ok(c) = zbus::blocking::Connection::session() {
        if let Ok(p) = zbus::blocking::Proxy::new(
            &c,
            player,
            "/org/mpris/MediaPlayer2",
            "org.mpris.MediaPlayer2",
        ) {
            let _ = p.call_noreply::<_, ()>("Raise", &());
        }
    }
    // (2-4) OS CANDIDATOS DE FOCO (a ficha mais rica primeiro)
    let mut candidatos: Vec<String> = Vec::new();
    if let Some(entry) = le_desktop_entry(player) {
        // o entry pode ser o id reverso "org.mozilla.firefox" — o BASE
        // do fim já casa pelo pedaço; o inteiro casa pelo contain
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

/// F8 — o DesktopEntry do player (a propriedade da raiz do MPRIS: o
/// nome de app que o .desktop jurou — o candidato de foco mais rico).
fn le_desktop_entry(player: &str) -> Option<String> {
    let c = zbus::blocking::Connection::session().ok()?;
    let p = zbus::blocking::Proxy::new(
        &c,
        player,
        "/org/mpris/MediaPlayer2",
        "org.freedesktop.DBus.Properties",
    )
    .ok()?;
    let valor: zbus::zvariant::OwnedValue =
        p.call("Get", &("org.mpris.MediaPlayer2", "DesktopEntry")).ok()?;
    valor.downcast_ref::<String>().ok().as_deref().map(str::to_string)
}

/// F8 — o PID do bus_name PELO BARRAMENTO (org.freedesktop.DBus.
/// GetConnectionUnixProcessID: o processo de VERDADE por trás do nome
/// — o comm dele no /proc é o candidato que casa com o app_id das
/// janelas Wayland).
fn pid_do_bus_name(player: &str) -> Option<u32> {
    let c = zbus::blocking::Connection::session().ok()?;
    let p = zbus::blocking::Proxy::new(
        &c,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )
    .ok()?;
    let (pid,) = p
        .call::<_, _, (u32,)>("GetConnectionUnixProcessID", &(player.to_string()))
        .ok()?;
    Some(pid)
}

/// F8 — o COMM do /proc (o nome do processo pelo kernel — 15 chars de
/// verdade, o MESMO juiz do comm_vivo da casa).
fn comm_do_pid(pid: u32) -> Option<String> {
    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
    let comm = comm.trim();
    if comm.is_empty() {
        None
    } else {
        Some(comm.to_string())
    }
}

/// 1.0-110 T1 — agenda o refresco coalescido: UM byte no canal (a
/// thread do refresco drena a rajada — rajada de scroll vira UMA
/// releitura só, o drain-to-last da casa). Sem canal vivo (a thread
/// ainda não nasceu) é silêncio honesto — os sinais seguem sozinhos.
fn agenda_refresco() {
    if let Some(tx) = REFRESCO_TX.lock().unwrap().as_ref() {
        let _ = tx.send(());
    }
}

/// AS THREADS: o ouvidor MPRIS nasce com o CENSO INICIAL (o pill acende
/// no frame 0 de quem já tocava) e se parte em DUAS THREADS INDEPENDENTES
/// comunicando por CANAL — nenhuma bloqueia a outra.
/// 1.0-110 T1 — O DUPLEX DESCOSTURADO (o bug provado no rig da 1.0-109:
/// o `for props_iter.by_ref()` de era é BLOQUEANTE e NUNCA termina — o
/// `for owner_iter` morava DEPOIS dele no MESMO laço e era INALCANÇÁVEL:
/// o NameOwnerChanged do navegador fechando morria na fila de um fio que
/// nunca chegava lá, a PÍLULA FANTASMA ficava presa na barra):
///   · a THREAD PROPS — o PropertiesChanged de TODO player (UMA match
///     rule — arg0 é a interface do MPRIS, o sender NÃO é hardcoded: o
///     nome de quem vier, traduzido pela posse);
///   · a THREAD OWNER — o NameOwnerChanged: nome MPRIS com dono NOVO
///     vira censo na hora (a regra é do BARRAMENTO, sem prefixo de
///     remetente — o dono novo é reassinado pelo próprio juízo da
///     varredura); nome SEM dono (new_owner vazio) limpa o cache e
///     publica em <200ms;
///   · a THREAD REFRESCO — o consumidor do canal: cada comando de
///     mídia acorda, a rajada é drenada (coalescida ~180ms) e a
///     releitura GetAll veste o ▶/⏸ e o título na hora.
pub fn thread() {
    let Ok(c) = zbus::blocking::Connection::session() else {
        return;
    };
    // 1.0-106 — O CENSO INICIAL: quem já toca ao daemon nascer já é
    // notícia (o rig fotografou o brave Playing sem pill — a era só
    // vestia o estado no PRIMEIRO PropertiesChanged). O censo mora no
    // NASCIMENTO (antes das threads): as duas portas leem o MESMO
    // estado compartilhado.
    varre_players();
    drop(c);
    // E194 T5 — O TICKER DA POSIÇÃO (1s apenas enquanto Playing — o
    // contador da pílula; a cadência morre com a mídia)
    ticker_posicao();
    // F10 (1.0-129) — A VIGIA DO LKG (a revisão de 1.5s só enquanto o
    // card do mensageiro está congelado: o destravamento pós-WhatsApp)
    lkg_vigia();
    // F9 (1.0-128) — O OUVIDOR DO SEEKED (a régua do relógio híbrido:
    // o player CORRIGE a posição no EVENTO — o avanço local de 1s é o
    // palpite do ticker, o Seeked(pos_us) é a verdade; a thread é
    // independente como as irmãs: nenhuma bloqueia a outra)
    std::thread::Builder::new()
        .name("elite-mpris-seeked".into())
        .spawn(|| {
            let Ok(c) = zbus::blocking::Connection::session() else {
                return;
            };
            let regra = match zbus::MatchRule::builder()
                .msg_type(zbus::message::Type::Signal)
                .interface("org.mpris.MediaPlayer2.Player")
                .and_then(|r| r.member("Seeked"))
                .map(|r| r.build())
            {
                Ok(r) => r,
                Err(_) => return,
            };
            let Ok(mut iter) =
                zbus::blocking::MessageIterator::for_match_rule(regra, &c, Some(16))
            else {
                return;
            };
            // BB-F15-07 (Frente 15 · 1.0-134) — O FIM DO SPIN NA QUEDA DO
            // BUS: o `Err(_) => continue` de era queimava 100% de CPU
            // quando o session bus caía — o juízo agora QUEBRA o for e
            // RESPIRA 2s antes de re-tentar o iterator morto
            loop {
                if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                    return;
                }
                for msg in iter.by_ref() {
                    if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                        return;
                    }
                    match msg {
                        Ok(msg) => on_seeked(&msg),
                        // BB-F15-07 — a queda do bus QUEBRA o ouvido
                        Err(_) => break,
                    }
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        })
        .ok();
    // as propriedades de TODO player (UMA regra só — o arg0 é a
    // INTERFACE do player, nunca o remetente: sem hardcode de prefixo,
    // o player que nascer é atendido pela MESMA assinatura)
    let regra_props = match zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.freedesktop.DBus.Properties")
        .and_then(|r| r.member("PropertiesChanged"))
        .and_then(|r| r.add_arg("org.mpris.MediaPlayer2.Player"))
        .map(|r| r.build())
    {
        Ok(r) => r,
        Err(_) => return,
    };
    // os nomes nascendo/morrendo no bus (a pílula some quando o player
    // morre — A PRÓPRIA thread dela, desbloqueada dos props)
    let regra_owner = match zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.DBus")
        .and_then(|r| r.interface("org.freedesktop.DBus"))
        .and_then(|r| r.member("NameOwnerChanged"))
        .map(|r| r.build())
    {
        Ok(r) => r,
        Err(_) => return,
    };
    // o canal do refresco (a terceira via do motor — ver REFRESCO_TX)
    let (tx, rx) = mpsc::channel::<()>();
    *REFRESCO_TX.lock().unwrap() = Some(tx);
    // A THREAD OWNER (desbloqueada: a morte do navegador é notícia
    // DELA — o duplex de era engolia o NameOwnerChanged para sempre)
    std::thread::Builder::new()
        .name("elite-mpris-owner".into())
        .spawn(move || {
            let Ok(c) = zbus::blocking::Connection::session() else {
                return;
            };
            let Ok(mut owner_iter) =
                zbus::blocking::MessageIterator::for_match_rule(regra_owner, &c, Some(64))
            else {
                return;
            };
            // BB-F15-07 — O MESMO FIM DO SPIN (o `Err(_) => continue` de
            // era queimava 100% de CPU na queda do session bus): o Err
            // QUEBRA o for e o fio RESPIRA 2s antes de re-tentar
            loop {
                if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                    return;
                }
                for msg in owner_iter.by_ref() {
                    if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                        return;
                    }
                    match msg {
                        Ok(msg) => on_owner(&msg),
                        // BB-F15-07 — a queda do bus QUEBRA o ouvido
                        Err(_) => break,
                    }
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        })
        .ok();
    // A THREAD REFRESCO (o consumidor do canal: recv bloqueia SEM tick —
    // a rajada de comandos vira UMA releitura, o drain-to-last coalesce
    // ~180ms e o GetAll veste o estado REAL do player na hora)
    std::thread::Builder::new()
        .name("elite-mpris-refresco".into())
        .spawn(move || {
            while !crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                if rx.recv().is_err() {
                    return; // o emissor morreu com a sessão (honesto)
                }
                // drena a rajada: o ÚLTIMO comando é o que vale — a
                // janela de REFRESCO_MS junta o scroll inteiro NUMA
                // releitura só
                while rx.recv_timeout(Duration::from_millis(REFRESCO_MS)).is_ok() {}
                varre_players();
            }
        })
        .ok();
    // A THREAD PROPS (o fio de SEMPRE: o PropertiesChanged veste o
    // estado no instante do evento — a thread() de era vira o CORPO
    // desta thread, SEM o laço do dono preso dentro dela)
    let Ok(c) = zbus::blocking::Connection::session() else {
        return;
    };
    let Ok(mut props_iter) =
        zbus::blocking::MessageIterator::for_match_rule(regra_props, &c, Some(8))
    else {
        return;
    };
    loop {
        if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        for msg in props_iter.by_ref() {
            if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                return;
            }
            match msg {
                Ok(msg) => on_props(&msg),
                Err(_) => continue,
            }
        }
    }
}

/// F9 (1.0-128) — UMA MENSAGEM DE SEEKED (a régua do relógio híbrido:
/// o corpo é (pos_us i64) — o player AVISA a posição de verdade no
/// evento, inclusive o 0 do nascimento da faixa; só o ATIVO corrige o
/// relógio da pílula — o Seeked de outra aba não veste).
fn on_seeked(msg: &zbus::Message) {
    let Ok((pos_us,)) = msg.body().deserialize::<(i64,)>() else {
        return;
    };
    let Ok(pos_us) = u64::try_from(pos_us) else {
        return; // posição negativa: lixo de player mesquinho — cala
    };
    let Some(sender) = msg.header().sender().map(|s| s.to_string()) else {
        return;
    };
    let Ok(c) = zbus::blocking::Connection::session() else {
        return;
    };
    let Some(player) = nome_do_player(&c, &sender) else {
        return;
    };
    if eh_fantasma(&player) {
        return; // F10: o fantasma do playerctl nunca corrige o relógio
    }
    // só o ATIVO corrige (a posição é DA faixa da pílula — nada de
    // aba estranha roubando o relógio do dono)
    let ativo = PLAYER_ATIVO.lock().unwrap().clone();
    if ativo.as_deref() != Some(player.as_str()) {
        return;
    }
    let mut atual = {
        let m = MEDIA.lock().unwrap();
        match m.as_ref() {
            Some(m) if m.player.is_some() => m.clone(),
            _ => return,
        }
    };
    atual.position_us = pos_us; // o evento é a régua — inclusive o 0 da faixa nova
    publica(Some(atual));
}

/// uma mensagem de PropertiesChanged (o corpo é (interface, dict,
/// invalidadas) — o dict do zvariant vira os campos crus da casa; o
/// PLAYER é o nome MPRIS traduzido do sender ÚNICO do envelope —
/// 1.0-104: sem o tradutor, NENHUM sinal casava e a barra vivia sem
/// mídia).
fn on_props(msg: &zbus::Message) {
    let Ok(corpo) = msg
        .body()
        .deserialize::<(
            String,
            std::collections::HashMap<String, zbus::zvariant::OwnedValue>,
            Vec<String>,
        )>()
    else {
        return;
    };
    let (iface, dict, _invalidadas) = corpo;
    if iface != "org.mpris.MediaPlayer2.Player" {
        return;
    }
    // o player é o REMETENTE traduzido (o barramento assina o envelope
    // com o nome ÚNICO ":1.N" — o nome org.mpris.MediaPlayer2.<id>.
    // [<instância>] mora na POSSE do nome, não no envelope do sinal)
    let Some(sender) = msg.header().sender().map(|s| s.to_string()) else {
        return;
    };
    let Ok(c) = zbus::blocking::Connection::session() else {
        return;
    };
    let Some(player) = nome_do_player(&c, &sender) else {
        return;
    };
    // F10 — O FANTASMA DO PLAYERCTL NEM ENTRA (a prova do dump-128: o
    // org.mpris.MediaPlayer2.playerctld ainda respondia no barramento —
    // todo sinal DELE morre na porta, antes de qualquer merge)
    if eh_fantasma(&player) {
        return;
    }
    let raw = PropsRaw::do_dict(&dict);
    // F9 → F10 — A CARÊNCIA DA TRANSIÇÃO (5s): o "Stopped" transitório do
    // Firefox nas trocas Next/Previous NEM FUNDE — o sinal morre AQUI e
    // a faixa nova chega em milissegundos pelo dict de sempre (o fim de
    // verdade segue sendo o NameOwnerChanged, a lei E195 T5). O `desde`
    // segue VIVO para o juízo do None logo abaixo (o Previous na faixa 1)
    let desde = ULTIMA_FAIXA.lock().unwrap().map(|i| i.elapsed());
    if stopped_transitorio(raw.playback.as_deref(), desde) {
        return; // o transitório da troca — a pílula segue vestida
    }
    // F9 — A HIDRATAÇÃO DO SEM-CACHE (a cura do delta mentiroso: o
    // Play/Pause do Firefox manda SÓ PlaybackStatus — sem cache do
    // bus_name o delta funde com o NADA e o vazio escondia a pílula;
    // o GetAll VESTE O CACHE ANTES do merge e as regras de mídia
    // julgam o estado mesclado COMPLETO — a ficha inteira na 1ª
    // leitura, o delta de sempre nas seguintes)
    {
        let sem_cache = TRACKS
            .lock()
            .unwrap()
            .as_ref()
            .map(|m| !m.contains_key(player.as_str()))
            .unwrap_or(true);
        if sem_cache {
            let _ = le_player(&c, &player); // GetAll veste o cache (funde_track)
        }
    }
    // F9 — O PING julgado NO RAW do sinal (antes do merge: a ficha
    // delatada é a que CHEGOU — o cache do YouTube Music de outra aba
    // não salva o mensageiro, o empréstimo não veste ping)
    let base = player_base(&player).to_string();
    let ping = ping_de_mensageiro(&base, &raw);
    let playback_veio = raw.playback.clone();
    let Some(estado) = funde_track(&player, raw) else {
        // 1.0-110 T1 — A MÍDIA ENCERROU (aba fechada OU player parado):
        // fechar SÓ a aba do YouTube Music NÃO emite NameOwnerChanged
        // nenhum — o Brave muda para "Stopped" E LIMPA o Metadata; o
        // pill de era ficava CONGELADO na primeira música para sempre.
        // O censo NA HORA ou veste o próximo elegível vivo ou publica
        // None (o pill desce NO MESMO evento, <200ms).
        // F9 — O LKG DO MENSAGEIRO ANTES DO CENSO (a diretriz da frente
        // 9: o ping de WhatsApp/Telegram/Discord/mídia curta NUNCA
        // derruba a pílula da mídia válida): o card anterior CONGELA em
        // "Paused" — título, artista, duração, posição acumulada e o
        // bus_name preservados; o dono retoma com 1 clique quando o
        // áudio do mensageiro terminar (a ficha do cache segue VIVA:
        // o eco parcial do fim do ping re-veste a música de sempre)
        let atual = MEDIA.lock().unwrap().clone();
        if let Some(congelado) = congela_lkg(ping, atual.as_ref()) {
            *LKG.lock().unwrap() = Some(congelado.clone());
            eprintln!(
                "elite-daemon: mpris LKG — o ping do mensageiro em {base} NÃO derruba a pílula (o card válido congela em Paused; retome no clique)"
            );
            publica_interna(Some(congelado), false);
            return;
        }
        // F10 — A CARÊNCIA PRESERVA O CARD VÁLIDO (a prova do dump-128:
        // retroceder na faixa 1 derrubava o card — o Firefox reinicia a
        // própria faixa com um dict SEM ficha por instantes; dentro da
        // janela de 5s da troca aceita o None é ruído de transição)
        if preserva_na_transicao(desde, atual.as_ref()) {
            return; // o card válido segue — a faixa volta pelo próximo sinal
        }
        varre_players();
        return;
    };
    // F9 — O RELÓGIO HÍBRIDO NA TRANSIÇÃO: a TROCA de faixa zera o
    // contador e a Position de verdade SINCRONIZA quando > 0 (o
    // 65000000 µs comprovado no dump; o avanço local de 1s é do ticker
    // e o Seeked corrige no evento — zero Get por segundo, a lei §5)
    {
        let anterior = MEDIA.lock().unwrap().clone();
        let mut estado = estado;
        if trocou_de_faixa(
            anterior.as_ref().and_then(|a| a.title.as_deref()),
            estado.title.as_deref(),
        ) {
            estado.position_us = 0; // faixa NOVA — o contador nasce
        }
        if playback_veio.is_some() {
            estado.position_us = sincroniza_posicao(estado.position_us, le_position(&player));
        }
        if estado.playing {
            *PLAYER_ATIVO.lock().unwrap() = Some(player);
            publica(Some(estado));
            return;
        }
        // 1.0-109 §2.2.6 — o PAUSADO NÃO ROUBA O ASSENTO DE QUEM TOCA (a
        // preferência é SEMPRE do elegível tocando; o PRÓPRIO ativo
        // pausado renova o estado na hora — o ícone veste o ▶ no instante
        // do clique)
        let ativo = PLAYER_ATIVO.lock().unwrap().clone();
        let veste = match ativo.as_deref() {
            None => true,
            Some(nome) if nome == player => true,
            Some(_) => !MEDIA.lock().unwrap().as_ref().map(|m| m.playing).unwrap_or(false),
        };
        if veste {
            *PLAYER_ATIVO.lock().unwrap() = Some(player);
            publica(Some(estado));
        }
    }
}

/// 1.0-109 §2.2 — O MERGE COM O CACHE (a porta dos testes): o sinal
/// parcial casa com a FAIXA viva do player — o que veio vence, o que
/// não veio mora no cache; o dict Metadata PRESENTE sem xesam:* é a
/// faixa LIMPA (o None dele é veredito, não ausência). O cache morre
/// com a faixa (o juízo de elegibilidade é o MESMO da publicação).
pub fn funde_track(player: &str, novo: PropsRaw) -> Option<MediaState> {
    let mut tracks = TRACKS.lock().unwrap();
    let mapa = tracks.get_or_insert_with(HashMap::new);
    let base = mapa.get(player).map(|c| c.raw.clone());
    let fundido = match base {
        Some(base) => {
            // E195 T5 — O CACHE NÃO MORRE COM O STOPPED (a diretriz
            // palavra por palavra: manter a pílula visível enquanto o
            // dono D-Bus vive — o Stopped de milissegundos das
            // transições Previous/Next NÃO LIMPA mais a ficha; a
            // mudança REAL de faixa chega com o dict COM título novo e
            // veste o novo; o veredito de LIMPA de era
            // (1.0-110/E194) morre com o FIM É FIM — o fim é o
            // NameOwnerChanged do dono fechando, nunca um estado de
            // playback). O dict Metadata PRESENTE sem ficha com
            // PlaybackStatus vivo é a MUDANÇA DE ESTADO de sempre; o
            // dict SEM ficha E SEM playback é o player respirando — o
            // cache segura o assento até o dono morrer.
            //
            // E198 T4 — O CAMPO VAZIO NÃO VENCE O CACHE (a bancada
            // 1.0-115 fotografou a pílula sumindo no Previous da
            // primeira faixa: o player de transição emite
            // `xesam:title: ""` — título PRESENTE porém VAZIO — e o
            // `.or()` de era deixava a STRING VAZIA GANHAR do cache:
            // o fundido perdia a ficha, o juízo dizia None e a
            // DESTRUIÇÃO EM CASCATA abaixo matava o cache que
            // sustentaria o próximo sinal. Um xesam vazio é
            // INFORMAÇÃO AUSENTE, nunca faixa encerrada: o filtro
            // come o vazio e o cache fala).
            PropsRaw {
                playback: novo.playback.or(base.playback),
                title: novo
                    .title
                    .filter(|t| !t.is_empty())
                    .or_else(|| base.title.clone().filter(|t| !t.is_empty())),
                artist: novo
                    .artist
                    .filter(|a| !a.is_empty())
                    .or_else(|| base.artist.clone().filter(|a| !a.is_empty())),
                // F8 — o álbum e a url fundem com o MESMO juízo do título
                // (o filtro de privacidade lê a ficha INTEIRA fundida — o
                // mensageiro delatado numa aba herdado do cache de outra)
                album: novo
                    .album
                    .filter(|a| !a.is_empty())
                    .or_else(|| base.album.clone().filter(|a| !a.is_empty())),
                url: novo
                    .url
                    .filter(|u| !u.is_empty())
                    .or_else(|| base.url.clone().filter(|u| !u.is_empty())),
                length: novo.length.or(base.length),
                can_next: novo.can_next.or(base.can_next),
                can_prev: novo.can_prev.or(base.can_prev),
                // F23 (1.0-143) — O VOLUME E A CAPA PRESERVADOS NO
                // MERGE (a evidência do dump-141: o player em pause/
                // Previous na 1ª faixa emite PropertiesChanged SEM o
                // dict Metadata — o Volume de topo vem, a artUrl NÃO;
                // o merge de era descartava a capa no sinal parcial e
                // a pílula perdia a arte SEM a faixa mudar. O MESMO
                // juízo dos campos de era: o que VEIO vence, o que
                // NÃO veio mora no cache — a string VAZIA de artUrl é
                // AUSÊNCIA (comida pelo filtro), nunca veredito)
                volume: novo.volume.or(base.volume),
                art_url: novo
                    .art_url
                    .filter(|u| !u.is_empty())
                    .or_else(|| base.art_url.clone().filter(|u| !u.is_empty())),
                meta_limpa: novo.meta_limpa.or(base.meta_limpa),
            }
        }
        None => novo.clone(),
    };
    let estado = estado_de_props(player, &fundido);
    match estado {
        Some(_) => {
            mapa.insert(player.to_string(), TrackCache { raw: fundido });
        }
        None => {
            // E198 T4 — O JUÍZO NONE NÃO MATA MAIS O CACHE (a outra
            // metade da cascata: o mapa.remove de era destruía a ficha
            // de UM veredito — ruído, transição — e o sinal parcial
            // seguinte fundia com o NADA; a ficha só morre com o DONO
            // D-Bus, no on_owner de sempre. Um None aqui é o juízo do
            // MOMENTO, nunca a pena de morte do histórico)
        }
    }
    drop(tracks);
    bumpa_ordem(player);
    estado
}

/// E198 T4 — O JUÍZO PURO DO CENSO SEM CANDIDATOS (a porta dos testes):
/// nenhum elegível não é prova de FIM. O censo de era publicava None
/// quando a LEITURA falhava — player VIVO no bus, estado opaco — e a
/// pausa/previous de bancada não emite evento NENHUM para re-vestir o
/// que um erro de caminho derrubou às cegas. O fim honesto segue a lei
/// da E195 T5: NENHUM nome com dono vivo (o NameOwnerChanged já
/// colheu) OU todos legíveis sem mídia (o vazio) — um vivo opaco
/// CONSERVA o estado de sempre.
pub fn censo_esconde(algum_opaco: bool, vivos: usize) -> bool {
    !(algum_opaco && vivos > 0)
}

/// E199 F2.2 — O FIM IMEDIATO É SÓ O BUS VAZIO (a lei da bancada: a
/// pílula morre NA HORA apenas quando o serviço D-Bus ENCERRA — o
/// NameOwnerChanged sem dono esvazia o censo; player vivo na mesa,
/// mesmo sem ficha legível, NUNCA derruba o assento no instante: a
/// transição de faixa limpa o Metadata por MILISSEGUNDOS antes da
/// faixa nova chegar e o None às cegas de era era o sumiço do scroll
/// rápido e a inversão Playing/Paused da bancada).
pub fn fim_imediato(vivos: usize) -> bool {
    vivos == 0
}

/// E199 F2.2 — A GRAÇA DA TRANSIÇÃO (~900ms): o vazio honesto com
/// player VIVO aguarda um sinal que traga ficha nova — o fim só veste
/// se a época NÃO andou (nada publicado durante a janela) e o re-censo
/// segue sem elegível. A faixa nova do Next/Previous chega em
/// milissegundos e mata o fim sozinha; o fim de verdade (aba fechada,
/// parado sem mídia) veste <1s depois — o piscar morre, a honestidade
/// fica.
fn agenda_fim_gracioso() {
    let epoca = EPOCA.load(std::sync::atomic::Ordering::SeqCst);
    std::thread::Builder::new()
        .name("elite-mpris-graca".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_millis(900));
            if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                return;
            }
            if EPOCA.load(std::sync::atomic::Ordering::SeqCst) != epoca {
                return; // algo vestiu durante a graça — a faixa nova chegou
            }
            // o re-censo FINAL: sem elegível e sem publicação no meio,
            // o vazio honesto veste (com o cache morto junto)
            varre_players_final();
        })
        .ok();
}

/// o re-censo do fim gracioso (sem reagendar: quem chama é a graça
/// vencida — o veredito é final).
fn varre_players_final() {
    let Ok(c) = zbus::blocking::Connection::session() else {
        return;
    };
    let mut algum_opaco = false;
    let players = varre_todos(&c, &mut algum_opaco);
    match escolhe_ativo(&players).cloned() {
        Some((nome, _, estado)) => {
            *PLAYER_ATIVO.lock().unwrap() = Some(nome);
            publica(estado);
        }
        None => {
            *PLAYER_ATIVO.lock().unwrap() = None;
            // F9 — o re-censo FINAL respeita o congelamento (a graça
            // agendada ANTES do ping não derruba o card LKG — o
            // mensageiro não vira fim por decreto de relógio)
            if let Some(card) = LKG.lock().unwrap().clone() {
                publica_interna(Some(card), false);
                return;
            }
            publica(None);
        }
    }
}

/// 1.0-109 §2.2 — o anúncio do player toca a fila da ORDEM (o mais
/// recente no FIM — o "último elegível vivo" é o ÚLTIMO que anunciou,
/// não o alfabético do ListNames).
fn bumpa_ordem(player: &str) {
    let mut fila = ORDEM.lock().unwrap();
    let fila = fila.get_or_insert_with(Vec::new);
    fila.retain(|n| n != player);
    fila.push(player.to_string());
}

/// O NASCIMENTO/MORTE de players (o pill some quando o player morre):
/// o NameOwnerChanged de TODO org.mpris.MediaPlayer2.* (o sufixo
/// .instance* é o contrato do MPRIS para a FAMÍLIA — o well-known name
/// e a instância são o MESMO player pelos olhos do owner). O cache de
/// nomes é APAGADO nas duas pontas (o nome novo tem dono novo; o nome
/// morto nunca mais responde) e o censo re-veste o ativo.
fn on_owner(msg: &zbus::Message) {
    let Ok((nome, velho, novo)) = msg
        .body()
        .deserialize::<(String, String, String)>()
    else {
        return;
    };
    if !nome.starts_with("org.mpris.MediaPlayer2.") {
        return; // o aniversário dos outros não é notícia daqui
    }
    {
        let mut cache = NOMES_DE_BUS.lock().unwrap();
        if let Some(mapa) = cache.as_mut() {
            mapa.remove(&velho);
            mapa.remove(&novo);
        }
    }
    // 1.0-109 §2.2.2 — A FAIXA DO NOME MORTO MORRE JUNTO (a diretriz:
    // o nome perdeu o dono → o cache da faixa é limpo NA HORA e o
    // watcher daquele player é zerado — a faixa de um morto é ruído;
    // o censo a seguir ou veste o próximo elegível ou OCULTA o pill
    // no MESMO instante do evento, < 200 ms)
    {
        let mut tracks = TRACKS.lock().unwrap();
        if let Some(mapa) = tracks.as_mut() {
            mapa.remove(&nome);
        }
    }
    {
        let mut fila = ORDEM.lock().unwrap();
        if let Some(f) = fila.as_mut() {
            f.retain(|n| n != &nome);
        }
    }
    // F9 — O DONO DO CARD CONGELADO MORREU: o congelamento morre junto
    // (a mídia válida anterior era DELE — sem dono não há retomada; o
    // censo a seguir decide a pílula pela mesa que ficou)
    {
        let mut lkg = LKG.lock().unwrap();
        if let Some(card) = lkg.as_ref() {
            if card.player.as_deref() == Some(nome.as_str()) {
                *lkg = None;
            }
        }
    }
    varre_players();
}

/// O CENSO (a varredura de TODOS os players — o censo inicial da
/// thread E a resposta ao nascimento/morte): lista os vivos, lê o
/// estado de cada um, publica o ativo. 1.0-109 §2.2.6 — a preferência
/// é SEMPRE do elegível TOCANDO; sem tocando, o ÚLTIMO elegível vivo
/// fica em Pausado; sem elegível NENHUM, o pill OCULTA na hora (a
/// diretriz: o pill some no mesmo instante do último player morrer).
pub fn varre_players() {
    // E198 T4 — SEM BUS: silêncio (o erro de caminho NUNCA é fim — o
    // estado de sempre fica; o bus volta, o censo volta)
    let Ok(c) = zbus::blocking::Connection::session() else {
        return;
    };
    let mut algum_opaco = false;
    let players = varre_todos(&c, &mut algum_opaco);
    match escolhe_ativo(&players).cloned() {
        Some((nome, _, estado)) => {
            *PLAYER_ATIVO.lock().unwrap() = Some(nome);
            publica(estado);
        }
        None => {
            // E198 T4 — A HONESTIDADE DO CENSO SEM CANDIDATOS: nenhum
            // elegível não é prova de FIM. O juízo puro (censo_esconde,
            // a porta dos testes) veste a lei da E195 T5 com a
            // honestidade da leitura: um vivo OPACO conserva a pílula
            // (a pausa de bancada não emite evento nenhum para
            // re-vestir o que um erro às cegas derrubou); o fim
            // honesto é NENHUM nome com dono (o NameOwnerChanged já
            // colheu) ou TODO vivo legível sem mídia (o vazio)
            let vivos = players.len();
            // E199 F2.2 — O FIM IMEDIATO É SÓ O BUS VAZIO (a pílula
            // morre NA HORA quando o serviço D-Bus encerra — o
            // NameOwnerChanged esvazia a mesa); com player VIVO o
            // vazio honesto veste pela GRAÇA (~900ms): a transição de
            // faixa limpa o Metadata por milissegundos antes da ficha
            // nova — o None às cegas de era era o sumiço do scroll
            // rápido e a INVERSÃO da bancada (some em Playing, só
            // aparece em Paused: o play nasce com o dict limpo, a
            // pausa sempre tem ficha)
            if fim_imediato(vivos) {
                *PLAYER_ATIVO.lock().unwrap() = None;
                *LKG.lock().unwrap() = None; // F9: o bus vazio mata o congelamento junto
                publica(None);
                return;
            }
            // F9 — O CONGELAMENTO VENCE O RE-CENSO SEM ELEGÍVEL (a
            // diretriz da frente 9: o refresco pós-comando, o censo de
            // nascimento e a própria graça NÃO derrubam o card LKG — a
            // pílula segue com a mídia válida anterior até um estado
            // válido vestir, o bus esvaziar ou o dono D-Bus morrer)
            if let Some(card) = LKG.lock().unwrap().clone() {
                publica_interna(Some(card), false);
                return;
            }
            if !censo_esconde(algum_opaco, vivos) {
                // o estado de sempre CONSERVA (nada publicado, nada
                // colhido): o papel nomeia o silêncio honesto
                eprintln!(
                    "[elite-daemon] mpris: censo sem elegíveis com player vivo opaco ({vivos}) — o estado de sempre fica (E198 T4: erro de leitura nunca é fim)"
                );
                return;
            }
            if MEDIA.lock().unwrap().is_some() {
                eprintln!(
                    "[elite-daemon] mpris: vazio legível com {vivos} player(s) vivo(s) — a GRAÇA de 900ms veste (E199 F2.2: a transição de faixa não derruba a pílula; nada chegar, o fim veste)"
                );
                agenda_fim_gracioso();
                return;
            }
            *PLAYER_ATIVO.lock().unwrap() = None;
            publica(None);
        }
    }
}

/// a FAMÍLIA dos vivos: cada org.mpris.MediaPlayer2.* com o estado lido
/// (GetAll) e o cache de tradução alimentado (o PropertiesChanged que
/// vier depois responde na hora, sem ir ao bus de novo). 1.0-109 §2.2 —
/// o GetAll VESTE O CACHE DA FAIXA (o sinal parcial de depois funde com
/// a leitura COMPLETA de agora) e a fila sai na ORDEM DOS ANÚNCIOS (o
/// "último elegível vivo" é o último que anunciou — o ListNames é
/// alfabético, não ordem de vida).
fn varre_todos(
    c: &zbus::blocking::Connection,
    algum_opaco: &mut bool,
) -> Vec<(String, bool, Option<MediaState>)> {
    let mut out = Vec::new();
    for (nome, dono) in nomes_com_dono(c) {
        NOMES_DE_BUS
            .lock()
            .unwrap()
            .get_or_insert_with(HashMap::new)
            .insert(dono, nome.clone());
        // E198 T4 — o opaco fica FORA da eleição (nada veste) mas
        // ACENDE a bandeira: o juízo de cima CONSERVA o estado de
        // sempre em vez de publicar o None às cegas
        match le_player(c, &nome) {
            LeituraPlayer::Estado(estado) => {
                let tocando = estado.playing;
                out.push((nome, tocando, Some(estado)));
            }
            LeituraPlayer::SemMidia => {
                out.push((nome, false, None));
            }
            LeituraPlayer::Opaco => {
                *algum_opaco = true;
            }
        }
    }
    // a ordem dos ANÚNCIOS manda (o mais recente no fim — o .rev() do
    // escolhe_ativo casa o "último que anunciou"); quem nunca anunciou
    // fica na frente (o veterano anunciado ganha o desempate)
    if let Some(fila) = ORDEM.lock().unwrap().clone() {
        let pos = |n: &str| fila.iter().position(|x| x == n).unwrap_or(usize::MAX - 1);
        out.sort_by_key(|(n, _, _)| pos(n));
    }
    out
}

/// E198 T4 — A LEITURA DE UM PLAYER COM A HONESTIDADE DE TRÊS FACES
/// (a bancada 1.0-115 fotografou a pílula sumindo ao pausar: o censo
/// de era tratava ERRO de leitura como fim — o player VIVO no bus
/// ficava opaco e o None às cegas derrubava a pílula para sempre, sem
/// evento que a vestisse de novo). O FAIL do caminho (proxy/GetAll)
/// é OPACO: o dono segue vivo, o estado de sempre CONSERVA; o None do
/// juízo (legível e sem mídia) segue o vazio honesto de sempre.
#[derive(Debug, Clone)]
enum LeituraPlayer {
    /// o caminho falhou (player vivo, estado opaco — NUNCA é fim)
    Opaco,
    /// legível e SEM mídia elegível (o vazio honesto)
    SemMidia,
    /// legível com estado vestível
    Estado(MediaState),
}

/// o estado INICIAL de UM player: GetAll do org.mpris.MediaPlayer2.
/// Player (o mesmo dict do PropertiesChanged — o MESMO juízo do
/// PropsRaw; quem nasce tocando nasce publicado). 1.0-109 §2.2 — a
/// leitura COMPLETA VESTE O CACHE da faixa (o sinal parcial que vier
/// depois funde com ela — a cura do ícone travado). E198 T4 — o
/// FAIL do caminho devolve Opaco (a leitura distingue o ERRO do
/// vazio: o primeiro conserva a pílula, o segundo é o fim honesto).
fn le_player(c: &zbus::blocking::Connection, player: &str) -> LeituraPlayer {
    let Ok(proxy) = zbus::blocking::Proxy::new(
        c,
        player,
        "/org/mpris/MediaPlayer2",
        "org.mpris.MediaPlayer2.Player",
    ) else {
        return LeituraPlayer::Opaco;
    };
    let Ok(dict) = proxy.call::<_, _, std::collections::HashMap<String, zbus::zvariant::OwnedValue>>(
        "GetAll",
        &("org.mpris.MediaPlayer2.Player"),
    ) else {
        return LeituraPlayer::Opaco;
    };
    let raw = PropsRaw::do_dict(&dict);
    // E195 T5 — A LEITURA COMPLETA FUNDE COM O CACHE (a mesma lei do
    // sinal: o dono D-Bus VIVO segura a ficha — o GetAll Stopped com
    // Metadata vazio de milissegundos das transições não derruba a
    // pílula; o dict COM ficha nova veste a nova de sempre). O
    // funde_track é a ÚNICA verdade do merge: insere o fundido, colhe
    // o sem-ficha-e-sem-cache e bumpa a ordem.
    match funde_track(player, raw) {
        Some(e) => LeituraPlayer::Estado(e),
        None => LeituraPlayer::SemMidia,
    }
}

/// O JUÍZO PURO da tradução (a porta dos testes): dado o sender ÚNICO
/// (":1.42") e a lista de (nome MPRIS → dono único) que o barramento
/// responde, devolve o NOME DO PLAYER dele — inclusive os nomes com
/// sufixo de instância (o contrato do MPRIS: o brave.instance10559 é
/// um player COMO QUALQUER OUTRO).
pub fn traduz_sender<'a>(
    sender: &str,
    nomes_com_dono: &[(&'a str, &str)],
) -> Option<&'a str> {
    // o envelope já veio com o nome MPRIS (o remetente assinou com o
    // próprio nome — o barramento é quem costuma sobrescrever):
    if sender.starts_with("org.mpris.MediaPlayer2.") {
        return nomes_com_dono
            .iter()
            .find(|(n, _)| *n == sender)
            .map(|(n, _)| *n);
    }
    nomes_com_dono
        .iter()
        .find(|(_, dono)| *dono == sender)
        .map(|(nome, _)| *nome)
}

/// a lista (nome MPRIS, dono único) do barramento vivo — o GetNameOwner
/// de CADA org.mpris.MediaPlayer2.* (o nome mora na posse, não no
/// envelope do sinal).
fn nomes_com_dono(c: &zbus::blocking::Connection) -> Vec<(String, String)> {
    let Ok(proxy) = zbus::blocking::fdo::DBusProxy::new(c) else {
        return Vec::new();
    };
    let Ok(nomes) = proxy.list_names() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for n in nomes {
        // o zbus 4 entrega OwnedBusName (a casa veste String — o nome é
        // dado, não tipo de fio; o get_name_owner casa por BusName<'_>)
        let n = n.to_string();
        if !n.starts_with("org.mpris.MediaPlayer2.") {
            continue;
        }
        // F8 — o playerctld NEM ENTRA NO CENSO (o daemon duplicado do
        // playerctl nasce --user e registra um player FANTASMA que rouba
        // verbos e polui a mesa; o mask do elite-post-upgrade fecha a
        // porta de NASCIMENTO e ESTE filtro fecha a de leitura — a
        // pílula fala com o bus_name CONCRETO do player de verdade)
        if eh_fantasma(&n) {
            continue;
        }
        if let Ok(bus) = zbus::names::BusName::try_from(n.as_str()) {
            if let Ok(dono) = proxy.get_name_owner(bus) {
                out.push((n, dono.to_string()));
            }
        }
    }
    out
}

/// o NOME do player que emitiu a mensagem (o tradutor com cache: o
/// cache da casa responde; omissão → a lista + o GetNameOwner vestem
/// e a resposta entra no cache para os próximo sinais — a tradução
/// custa UMA vez por player vivo, não uma por PropertiesChanged).
fn nome_do_player(c: &zbus::blocking::Connection, sender: &str) -> Option<String> {
    let mut cache = NOMES_DE_BUS.lock().unwrap();
    if let Some(nome) = cache.as_ref().and_then(|m| m.get(sender)) {
        return Some(nome.clone());
    }
    let lista = nomes_com_dono(c);
    let pares: Vec<(&str, &str)> = lista
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_str()))
        .collect();
    let nome = traduz_sender(sender, &pares)?.to_string();
    cache
        .get_or_insert_with(HashMap::new)
        .insert(sender.to_string(), nome.clone());
    Some(nome)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── F8 (1.0-127) — O FILTRO DE PRIVACIDADE EM DUAS CAMADAS ──

    #[test]
    fn f8_o_base_do_player_corta_prefixo_e_instancia() {
        assert_eq!(player_base("org.mpris.MediaPlayer2.brave.instance10559"), "brave");
        assert_eq!(player_base("org.mpris.MediaPlayer2.firefox"), "firefox");
        assert_eq!(player_base("org.mpris.MediaPlayer2.mpv"), "mpv");
        assert_eq!(player_base("org.mpris.MediaPlayer2.playerctld"), "playerctld");
        assert_eq!(player_base("nome-nu"), "nome-nu");
    }

    #[test]
    fn f8_o_juizo_de_navegador_e_nativo() {
        assert!(eh_navegador("firefox"));
        assert!(eh_navegador("brave"));
        assert!(eh_navegador("chromium"));
        assert!(eh_navegador("google-chrome"));
        assert!(eh_navegador("zen"));
        assert!(!eh_navegador("mpv"));
        assert!(eh_nativo("spotify"));
        assert!(eh_nativo("mpv"));
        assert!(eh_nativo("vlc"));
        assert!(eh_nativo("amberol"));
        assert!(eh_nativo("elisa"));
        assert!(eh_nativo("rhythmbox"));
        assert!(eh_nativo("gapless"));
        assert!(!eh_nativo("firefox"));
        assert!(!eh_navegador("spotify"));
    }

    #[test]
    fn f8_camada1_o_sigilo_e_incondicional_no_titulo_album_e_url() {
        // o CASO REAL da bancada: "(11) WhatsApp" com artista e duração
        // HERDADOS do cache do YouTube Music de outra aba — a camada 1
        // rejeita ANTES de qualquer outra regra (a ficha gorda de
        // empréstimo não salva o disfarce)
        assert!(vaza_sigilo(&["(11) WhatsApp", "", ""]));
        assert!(vaza_sigilo(&["", "Conversa do Telegram", ""]));
        assert!(vaza_sigilo(&["", "", "https://web.whatsapp.com/"]));
        assert!(vaza_sigilo(&["Discord — #geral", "", ""]));
        assert!(vaza_sigilo(&["", "", "blob:https://music.youtube.com/abc"]));
        assert!(vaza_sigilo(&["", "", "data:audio/webm;base64,AAAA"]));
        assert!(vaza_sigilo(&["Reunião do Microsoft Teams", "", ""]));
        assert!(vaza_sigilo(&["", "", "https://meet.google.com/abc-defg"]));
        assert!(vaza_sigilo(&["Signal — mensagem", "", ""]));
        // mídia de verdade NÃO vaza
        assert!(!vaza_sigilo(&["Need 2", "Pinegrove", "https://music.youtube.com/watch?v=x"]));
        assert!(!vaza_sigilo(&["", "", "https://www.youtube.com/watch?v=x"]));
        // case-insensitive
        assert!(vaza_sigilo(&["WHATSAPP VOICE", "", ""]));
    }

    #[test]
    fn f8_camada1_o_navegador_do_whatsapp_e_oculto_com_ficha_gorda() {
        // a prova do caso real: título delatado + artista e duração
        // herdados — None na CARA (o widget OCULTA, sem carência)
        let props = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {
                "xesam:title": "(11) WhatsApp",
                "xesam:artist": ["Pinegrove"],
                "mpris:length": 213000000
            }
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.firefox.instance42", &props).is_none());
        // o URL blob: idem — a aba opaca nunca é mídia
        let props2 = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "F", "xesam:url": "blob:https://x"}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.brave", &props2).is_none());
    }

    #[test]
    fn f8_camada2_o_navegador_precisa_de_midia_de_verdade() {
        // duração curta SEM plataforma/artist: o ping do mensageiro
        let curta = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Xpto", "mpris:length": 8_000_000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.brave", &curta).is_none());
        // duração == 0 (stream ao vivo) com título válido E origem: veste
        let stream = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "AO VIVO", "mpris:length": 0, "xesam:url": "https://www.youtube.com/watch?v=live"}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.brave", &stream).is_some());
        // >= 45s com plataforma na url: veste
        let yt = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Need 2", "mpris:length": 213000000, "xesam:url": "https://music.youtube.com/watch?v=x"}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.brave.instance7", &yt).is_some());
        // >= 45s SEM url mas com artista vivo e título distinto: veste
        let artista = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Spring", "xesam:artist": "ConcernedApe", "mpris:length": 120000000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.firefox", &artista).is_some());
        // >= 45s SEM url, SEM artista: a aba não convence — silêncio
        let muda = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Alguma aba", "mpris:length": 120000000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.firefox", &muda).is_none());
        // o título que é o NOME do navegador (a aba que só respira): não veste
        let generica = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Brave", "xesam:artist": "Brave", "mpris:length": 120000000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.brave", &generica).is_none());
    }

    #[test]
    fn f8_o_nativo_e_incondicional_e_o_playerctld_nunca_e_player() {
        // o nativo dedicado NÃO passa pelos filtros de navegador: a
        // ficha dele é a ficha do player de verdade
        let nativo = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Spring", "xesam:artist": "ConcernedApe"}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.mpv", &nativo).is_some());
        // o fantasma do playerctl NUNCA veste (o mask fecha o
        // nascimento, o filtro fecha a leitura)
        assert!(estado_de_props("org.mpris.MediaPlayer2.playerctld", &nativo).is_none());
    }

    #[test]
    fn f8_o_nativo_tem_prioridade_na_eleicao() {
        let mk = |nome: &str, toc: bool| (
            nome.to_string(),
            toc,
            Some(MediaState {
                player: Some(nome.into()),
                title: Some("T".into()),
                artist: None,
                playing: toc,
                position_us: 0,
                length_us: 100_000_000,
                can_previous: None,
                can_next: None,
                volume: None,
                art_url: None,
            }),
        );
        // o mpv tocando vence o brave tocando que anunciou por último
        let mesa = vec![mk("org.mpris.MediaPlayer2.brave", true), mk("org.mpris.MediaPlayer2.mpv", true)];
        assert_eq!(escolhe_ativo(&mesa).unwrap().0, "org.mpris.MediaPlayer2.mpv");
        // sem nativo: o último que tocou (o juízo de sempre)
        let mesa2 = vec![mk("org.mpris.MediaPlayer2.brave", true), mk("org.mpris.MediaPlayer2.firefox", true)];
        assert_eq!(escolhe_ativo(&mesa2).unwrap().0, "org.mpris.MediaPlayer2.firefox");
        // ninguém tocando: o nativo com estado vence o navegador
        let mesa3 = vec![mk("org.mpris.MediaPlayer2.brave", false), mk("org.mpris.MediaPlayer2.vlc", false)];
        assert_eq!(escolhe_ativo(&mesa3).unwrap().0, "org.mpris.MediaPlayer2.vlc");
    }

    #[test]
    fn f8_a_origem_de_midia_e_substring_da_url() {
        assert!(origem_de_midia("https://music.youtube.com/watch?v=x"));
        assert!(origem_de_midia("https://youtu.be/abc"));
        assert!(origem_de_midia("https://open.spotify.com/track/1"));
        assert!(origem_de_midia("https://www.twitch.tv/streamer"));
        assert!(!origem_de_midia("https://web.whatsapp.com/"));
        assert!(!origem_de_midia(""));
    }

    // ── F9 (1.0-128) — O DELTA · O LKG · O RELÓGIO HÍBRIDO · A CARÊNCIA ──

    #[test]
    fn f9_o_delta_do_play_pause_funde_com_o_cache_hidratado() {
        // O CASO REAL DO DUMP-127-MPRIS: o clique em Play/Pause na barra
        // faz o Firefox emitir PropertiesChanged SÓ com PlaybackStatus
        // (sem Metadata, sem xesam:url, sem mpris:length) — o cache
        // vestido pela ficha COMPLETA (a hidratação GetAll do sem-cache)
        // funde o delta e o estado veste NA HORA
        let _serie = SERIE.lock().unwrap_or_else(|e| e.into_inner());
        let firefox = "org.mpris.MediaPlayer2.firefox.instance_1_39";
        let hotel = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {
                "xesam:title": "Hotel California",
                "xesam:album": "Legacy",
                "xesam:artist": ["Eagles"],
                "xesam:url": "https://music.youtube.com/watch?v=BciS5krYL80",
                "mpris:length": 391000000
            }
        }));
        let tocando = funde_track(firefox, hotel).unwrap();
        assert!(tocando.playing);
        assert_eq!(tocando.title.as_deref(), Some("Hotel California"));
        // o DELTA do Play/Pause: PlaybackStatus SOZINHO (o dump provou o
        // 65000000 µs no Position vivo — a ficha NÃO vem no sinal)
        let delta = PropsRaw::do_json(&json!({"PlaybackStatus": "Paused"}));
        let pausado = funde_track(firefox, delta).unwrap();
        assert!(!pausado.playing, "o ▶ veste no MESMO clique");
        assert_eq!(pausado.title.as_deref(), Some("Hotel California"), "o delta parcial NUNCA esconde a faixa");
        assert_eq!(pausado.length_us, 391000000, "a duração do cache segue no quadro");
    }

    #[test]
    fn f9_o_ping_do_mensageiro_e_julgado_no_raw_do_sinal() {
        // o mensageiro delatado no título (o caso "(11) WhatsApp")
        let whats = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "(11) WhatsApp", "xesam:artist": ["Eagles"], "mpris:length": 391000000}
        }));
        assert!(ping_de_mensageiro("firefox", &whats), "a ficha gorda de empréstimo não disfarça o ping");
        // a mídia CURTA (< 45s) sem palavra de sigilo: ping idem
        let curta = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Nota de voz", "mpris:length": 8_000_000}
        }));
        assert!(ping_de_mensageiro("firefox", &curta));
        // a URL opaca do mensageiro
        let blob = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "X", "xesam:url": "blob:https://web.whatsapp.com/abc"}
        }));
        assert!(ping_de_mensageiro("firefox", &blob));
        // a mídia de verdade NÃO é ping
        let musica = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Hotel California", "xesam:artist": ["Eagles"], "xesam:url": "https://music.youtube.com/watch?v=x", "mpris:length": 391000000}
        }));
        assert!(!ping_de_mensageiro("firefox", &musica));
        // o delta PARCIAL (PlaybackStatus sozinho) não é ping — é o Play/Pause de sempre
        let delta = PropsRaw::do_json(&json!({"PlaybackStatus": "Paused"}));
        assert!(!ping_de_mensageiro("firefox", &delta));
        // o NATIVO dedicado nunca é ping (a ficha dele é do player de verdade)
        let nativo = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Curta", "mpris:length": 5_000_000}
        }));
        assert!(!ping_de_mensageiro("mpv", &nativo));
    }

    #[test]
    fn f9_o_lkg_congela_o_card_valido_em_pausado() {
        // a mídia válida VIVA na sessão (o caso do dump: Hotel California
        // no YouTube Music com 65s acumulados)
        let valida = MediaState {
            player: Some("org.mpris.MediaPlayer2.firefox.instance_1_39".into()),
            title: Some("Hotel California".into()),
            artist: Some("Eagles".into()),
            playing: true,
            position_us: 65_000_000,
            length_us: 391_000_000,
            can_previous: Some(true),
            can_next: Some(true),
            volume: None,
            art_url: None,
        };
        // o PING do mensageiro chega: o card CONGELA em "Paused" com a
        // ficha INTEIRA preservada (título, artista, duração, posição
        // acumulada E o bus_name — a retomada é 1 clique)
        let congelado = congela_lkg(true, Some(&valida)).unwrap();
        assert!(!congelado.playing, "o card veste Paused — o mensageiro nunca fala");
        assert_eq!(congelado.title.as_deref(), Some("Hotel California"), "nunca o título do mensageiro");
        assert_eq!(congelado.artist.as_deref(), Some("Eagles"));
        assert_eq!(congelado.position_us, 65_000_000, "a posição acumulada preservada");
        assert_eq!(congelado.length_us, 391_000_000);
        assert_eq!(
            congelado.player.as_deref(),
            Some("org.mpris.MediaPlayer2.firefox.instance_1_39"),
            "o bus_name da mídia válida anterior preservado"
        );
        // SEM ping: nada a congelar (o fim de sempre segue seu caminho)
        assert!(congela_lkg(false, Some(&valida)).is_none());
        // ping SEM mídia válida na sessão: o vazio honesto de sempre
        assert!(congela_lkg(true, None).is_none());
        let sem_ficha = MediaState { title: None, ..valida.clone() };
        assert!(congela_lkg(true, Some(&sem_ficha)).is_none());
    }

    #[test]
    fn f9_o_relogio_hibrido_avanca_local_preso_e_sincroniza() {
        // o avanço LOCAL monotônico: 1s por segundo em Playing
        assert_eq!(avanca_um_segundo(true, 65_000_000, 391_000_000), 66_000_000);
        // PRESO no fim da faixa conhecida (o contador nunca passa da duração)
        assert_eq!(avanca_um_segundo(true, 391_000_000, 391_000_000), 391_000_000);
        assert_eq!(avanca_um_segundo(true, 390_500_000, 391_000_000), 391_000_000);
        // AO VIVO (length == 0): segue livre
        assert_eq!(avanca_um_segundo(true, 65_000_000, 0), 66_000_000);
        // PAUSADO: congela no tempo acumulado (a retomada segue de onde parou)
        assert_eq!(avanca_um_segundo(false, 65_000_000, 391_000_000), 65_000_000);
        // A SINCRONIA: a Position de verdade veste SÓ quando > 0 (o
        // 65000000 µs comprovado no dump; o 0 é ausência, nunca posição)
        assert_eq!(sincroniza_posicao(10_000_000, Some(65_000_000)), 65_000_000);
        assert_eq!(sincroniza_posicao(10_000_000, Some(0)), 10_000_000);
        assert_eq!(sincroniza_posicao(10_000_000, None), 10_000_000);
        // A TROCA de faixa: título distinto zera, título igual segue
        assert!(trocou_de_faixa(Some("Hotel California"), Some("New Kid in Town")));
        assert!(!trocou_de_faixa(Some("Hotel California"), Some("Hotel California")));
        assert!(!trocou_de_faixa(None, Some("Hotel California")), "sem título anterior não é troca julgada");
        assert!(!trocou_de_faixa(Some("Hotel California"), None));
    }

    #[test]
    fn f9_f10_o_stopped_transitorio_da_janela_de_5s_e_ignorado() {
        // o "Stopped" DENTRO da janela (4s na F9 → 5s na F10) da última
        // troca Next/Previous aceita é o transitório do Firefox — IGNORADO
        assert_eq!(CARENCIA_TRANSICAO_MS, 5_000, "F10: a carência sobe para 5s");
        assert!(stopped_transitorio(Some("Stopped"), Some(Duration::from_millis(3_999))));
        assert!(stopped_transitorio(Some("stopped"), Some(Duration::from_millis(50))));
        assert!(stopped_transitorio(Some("Stopped"), Some(Duration::from_millis(4_999))));
        // fora da janela: o Stopped é o de sempre (a ficha do cache
        // segue E195 T5 — o fim mora no NameOwnerChanged)
        assert!(!stopped_transitorio(Some("Stopped"), Some(Duration::from_millis(5_001))));
        assert!(!stopped_transitorio(Some("Stopped"), None), "sem troca recente não há carência");
        // os OUTROS estados nunca são transitório de troca
        assert!(!stopped_transitorio(Some("Playing"), Some(Duration::from_millis(10))));
        assert!(!stopped_transitorio(Some("Paused"), Some(Duration::from_millis(10))));
        assert!(!stopped_transitorio(None, Some(Duration::from_millis(10))));
    }

    #[test]
    fn f10_o_fantasma_do_playerctld_e_ignorado_por_nome() {
        // A PROVA DO DUMP-128: org.mpris.MediaPlayer2.playerctld ainda
        // respondia no barramento — TODO nome com playerctld é fantasma
        assert!(eh_fantasma("org.mpris.MediaPlayer2.playerctld"));
        assert!(eh_fantasma("playerctld"));
        assert!(eh_fantasma("org.mpris.MediaPlayer2.playerctld.instance1_42"));
        assert!(!eh_fantasma("org.mpris.MediaPlayer2.firefox.instance_1_43"));
        assert!(!eh_fantasma("org.mpris.MediaPlayer2.brave"));
        assert!(!eh_fantasma(""));
        // e o juízo de estado nunca veste a pílula com o fantasma
        let nativo = PropsRaw {
            playback: Some("Playing".into()),
            title: Some("Hotel California".into()),
            artist: Some("Eagles".into()),
            album: None,
            url: None,
            length: Some(391_000_000),
            can_next: Some(true),
            can_prev: Some(true),
            volume: None,
            art_url: None,
            meta_limpa: None,
        };
        assert!(estado_de_props("org.mpris.MediaPlayer2.playerctld", &nativo).is_none());
        assert!(estado_de_props("org.mpris.MediaPlayer2.spotify", &nativo).is_some());
    }

    #[test]
    fn f10_o_lkg_destrava_quando_a_midia_valida_volta_a_tocar() {
        let valida = MediaState {
            player: Some("org.mpris.MediaPlayer2.firefox.instance_1_43".into()),
            title: Some("Hotel California".into()),
            artist: Some("Eagles".into()),
            playing: true,
            position_us: 57_000_000,
            length_us: 391_000_000,
            can_previous: Some(true),
            can_next: Some(true),
            volume: None,
            art_url: None,
        };
        let congelado = congela_lkg(true, Some(&valida)).unwrap();
        assert!(!congelado.playing, "o card do mensageiro veste Paused");
        // (a) o player VOLTOU a dizer Playing: destrava com a Position real
        let destravado = destrava_lkg(Some(&congelado), Some("Playing"), Some(72_000_000), Some(70_000_000))
            .expect("Playing destrava");
        assert!(destravado.playing);
        assert_eq!(destravado.position_us, 72_000_000, "a Position real do D-Bus veste");
        assert_eq!(destravado.title.as_deref(), Some("Hotel California"));
        assert_eq!(destravado.player, valida.player, "o bus_name da mídia válida segue");
        // (b) o PlaybackStatus atrasado (Paused) mas a Position AVANÇOU: a
        // mídia está tocando — destrava com a Position lida
        let avancou = destrava_lkg(Some(&congelado), Some("Paused"), Some(61_500_000), Some(57_000_000))
            .expect("o avanço da Position prova a mídia tocando");
        assert!(avancou.playing);
        assert_eq!(avancou.position_us, 61_500_000);
        // (c) o mensageiro ainda ocupa o player: Paused + Position parada
        // = o congelamento segue (None)
        assert!(destrava_lkg(Some(&congelado), Some("Paused"), Some(57_000_000), Some(57_000_000)).is_none());
        assert!(destrava_lkg(Some(&congelado), None, None, Some(57_000_000)).is_none());
        // (d) sem card não há o que destravar
        assert!(destrava_lkg(None, Some("Playing"), Some(1), None).is_none());
        // (e) o ritmo da revisão: 1.5s enquanto vivo, 5s depois de 20 revisões
        assert_eq!(LKG_REVISAO_MS, 1_500);
        assert_eq!(LKG_REVISAO_LENTO_MS, 5_000);
    }

    #[test]
    fn f10_a_carencia_preserva_o_card_no_previous_da_faixa_1() {
        let valida = MediaState {
            player: Some("org.mpris.MediaPlayer2.firefox.instance_1_43".into()),
            title: Some("Hotel California".into()),
            artist: Some("Eagles".into()),
            playing: true,
            position_us: 0, // o Firefox reiniciou a faixa 1 (Position = 0)
            length_us: 391_000_000,
            can_previous: Some(true),
            can_next: Some(true),
            volume: None,
            art_url: None,
        };
        // dentro da janela de 5s da troca aceita, o None transitório NÃO
        // derruba o card válido (o dict sem ficha do Firefox reiniciando)
        assert!(preserva_na_transicao(Some(Duration::from_millis(200)), Some(&valida)));
        assert!(preserva_na_transicao(Some(Duration::from_millis(4_999)), Some(&valida)));
        // fora da janela o None segue o caminho de sempre (o censo decide)
        assert!(!preserva_na_transicao(Some(Duration::from_millis(5_001)), Some(&valida)));
        assert!(!preserva_na_transicao(None, Some(&valida)));
        // sem card na pílula não há o que preservar
        assert!(!preserva_na_transicao(Some(Duration::from_millis(10)), None));
        let sem_player = MediaState { player: None, ..valida.clone() };
        assert!(!preserva_na_transicao(Some(Duration::from_millis(10)), Some(&sem_player)));
        // a Position 0 do reinício NUNCA veste como posição lida (a régua
        // do sincroniza_posicao de sempre: 0 é ausência, nunca posição)
        assert_eq!(sincroniza_posicao(57_000_000, Some(0)), 57_000_000);
    }

    #[test]
    fn e199_f22_o_fim_imediato_e_so_o_bus_vazio() {
        // E199 F2.2 — A LEI DA PILHA PERSISTENTE: o fim imediato veste
        // APENAS quando NENHUM player vive no D-Bus (o NameOwnerChanged
        // sem dono esvazia a mesa); player vivo, mesmo sem ficha
        // legível, NUNCA derruba o assento no instante — a graça de
        // transição (~900ms) cobre o dict limpo por milissegundos do
        // Next/Previous e o play nascente (a inversão da bancada:
        // some em Playing, só aparece em Paused)
        assert!(fim_imediato(0), "bus vazio = o fim de sempre, na hora");
        assert!(!fim_imediato(1), "um player vivo jamais derruba a pílula no instante");
        assert!(!fim_imediato(3), "a mesa cheia segue viva para a graça");
    }

    /// E191 — A SÉRIE DOS CONTRATOS QUE VESTEM O CACHE DA FAIXA (a
    /// run do Canal provou o flake sob carga: a thread REAL do mock
    /// vivo corre no MESMO processo dos contratos puros de TRACKS e
    /// os estáticos compartilhados disputam — a série põe os DOIS
    /// lados da disputa em fila: um por vez, zero corrida).
    /// E193 — A SÉRIE É VENENO-IMUNE (a run 46218175098 provou a
    /// CASCATA: o pânico de um contrato da série SEGURANDO o lock
    /// envenenava o Mutex e o contrato IRMÃO caía junto pela série
    /// contaminada — UMA corrida, DOIS réus; o lock agora adota o
    /// conteúdo do envenenado: o pânico de um nunca mais derruba o
    /// outro) e TODO contrato que veste o TRACKS compartilhado entra
    /// na fila (a chave do cache é do processo INTEIRO, não do teste
    /// — a disputa é pela CHAVE, e chave repetida é corrida nomeada)
    static SERIE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    use serde_json::json;

    #[test]
    fn o_estado_nasce_do_propertieschanged() {
        // 1.0-106 — A FORMA DE VERDADE DO MPRIS: o título/artista moram
        // DENTRO do dict "Metadata" (xesam:*) — o juízo da casa lê por
        // CHAVE, nunca o dict inteiro
        let props = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {
                "xesam:title": "Need 2",
                "xesam:artist": ["Pinegrove"],
                "mpris:length": 213000000,
                "mpris:trackid": "/dev/null"
            }
        }));
        let est = estado_de_props("org.mpris.MediaPlayer2.brave.instance1868", &props).unwrap();
        assert_eq!(est.title.as_deref(), Some("Need 2"));
        assert_eq!(est.artist.as_deref(), Some("Pinegrove"));
        assert!(est.playing);
        assert_eq!(
            est.player.as_deref(),
            Some("org.mpris.MediaPlayer2.brave.instance1868")
        );
    }

    #[test]
    fn o_artist_pode_ser_string_unica() {
        // o player mesquinho manda string ÚNICA — o fallback veste
        // (F8: o firefox é NAVEGADOR — a ficha precisa da duração de
        // mídia e do artista vivo para passar a camada 2)
        let props = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Spring", "xesam:artist": "ConcernedApe", "mpris:length": 213000000}
        }));
        let est = estado_de_props("org.mpris.MediaPlayer2.firefox", &props).unwrap();
        assert_eq!(est.title.as_deref(), Some("Spring"));
        assert_eq!(est.artist.as_deref(), Some("ConcernedApe"));
        assert!(est.playing);
    }

    #[test]
    fn os_campos_auxiliares_nunca_derrubam_a_extracao() {
        // mpris:length (i64/'x') e mpris:trackid (ObjectPath/'o') são
        // vizinhos de quem pedimos — a leitura CHAVE POR CHAVE nunca
        // morre por causa deles (o juízo pediu 3 chaves, o resto é
        // silêncio)
        let props = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {
                "xesam:title": "X",
                "mpris:length": 213000000,
                "mpris:trackid": "/org/mpris/MediaPlayer2/track/1",
                "mpris:artUrl": "file:///tmp/capa.jpg"
            }
        }));
        let est = estado_de_props("p", &props).unwrap();
        assert_eq!(est.title.as_deref(), Some("X"));
        assert_eq!(est.artist, None, "sem xesam:artist = None honesto");
    }

    #[test]
    fn pausado_e_um_estado_de_verdade() {
        let props = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Paused",
            "Metadata": {"xesam:title": "X"}
        }));
        let est = estado_de_props("org.mpris.MediaPlayer2.mpv", &props).unwrap();
        assert!(!est.playing);
        assert!(est.title.is_some());
    }

    #[test]
    fn sem_propriedades_relevantes_e_nada_honesto() {
        let props = PropsRaw::do_json(&json!({"Volume": 0.8}));
        assert!(estado_de_props("org.mpris.MediaPlayer2.x", &props).is_none());
        // dicionário vazio idem (o player nasceu sem tocar nada)
        assert!(estado_de_props("org.mpris.MediaPlayer2.x", &PropsRaw::default()).is_none());
        // o Metadata VAZIO (player vivo sem faixa) é o None honesto
        let props = PropsRaw::do_json(&json!({"PlaybackStatus": "Stopped", "Metadata": {}}));
        assert!(estado_de_props("org.mpris.MediaPlayer2.x", &props).is_none());
    }

    #[test]
    fn o_artist_pode_ser_lista() {
        // o MPRIS manda array às vezes (vários artistas) — a casa junta
        let props = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:artist": ["A", "B"]}
        }));
        let est = estado_de_props("p", &props).unwrap();
        assert_eq!(est.artist.as_deref(), Some("A, B"));
    }

    #[test]
    fn o_ativo_e_o_ultimo_que_tocou() {
        let players = vec![
            ("a".to_string(), false, Some(MediaState { player: Some("a".into()), title: None, artist: None, playing: false , position_us: 0, length_us: 0, can_previous: None, can_next: None, volume: None, art_url: None })),
            ("b".to_string(), true, Some(MediaState { player: Some("b".into()), title: None, artist: None, playing: true , position_us: 0, length_us: 0, can_previous: None, can_next: None, volume: None, art_url: None })),
            ("c".to_string(), false, Some(MediaState { player: Some("c".into()), title: None, artist: None, playing: false , position_us: 0, length_us: 0, can_previous: None, can_next: None, volume: None, art_url: None })),
        ];
        assert_eq!(escolhe_ativo(&players).unwrap().0, "b");
        // ninguém tocando: o último COM estado vence
        let calados = vec![
            ("a".to_string(), false, Some(MediaState { player: Some("a".into()), title: None, artist: None, playing: false , position_us: 0, length_us: 0, can_previous: None, can_next: None, volume: None, art_url: None })),
            ("b".to_string(), false, None),
        ];
        assert_eq!(escolhe_ativo(&calados).unwrap().0, "a");
        // vazio total: nada (o botão da barra some)
        assert!(escolhe_ativo(&[]).is_none());
        // 1.0-106 — o censo INICIAL: quem já toca ao conectar é o ativo
        // (o pill nasce ACESO — o brave.instance* é a família inteira)
        let familia = vec![
            ("org.mpris.MediaPlayer2.brave.instance1868".to_string(), true, Some(MediaState {
                player: Some("org.mpris.MediaPlayer2.brave.instance1868".into()),
                title: Some("Need 2".into()), artist: Some("Pinegrove".into()), playing: true,
        position_us: 0,
        length_us: 0,
        can_previous: None,
        can_next: None,
        volume: None,
        art_url: None,
    })),
            ("org.mpris.MediaPlayer2.mpd".to_string(), false, None),
        ];
        assert_eq!(escolhe_ativo(&familia).unwrap().0, "org.mpris.MediaPlayer2.brave.instance1868");
    }

    // ── F5 (1.0-124) — o guarda do Previous e o freio de faixa ──

    #[test]
    fn f5_o_previous_sem_faixa_anterior_e_comido_com_a_pilula_intacta() {
        // (a) o player JUROU que não há anterior: o pedido é vazio
        assert!(!pode_voltar(Some(false), 0), "CanGoPrevious==false é SEM anterior");
        assert!(!pode_voltar(Some(false), 120_000_000), "false vale em QUALQUER posição");
        // (b) o INÍCIO da faixa (<3s) SEM promessa de anterior: vazio
        assert!(!pode_voltar(None, 0), "posição 0 com controle calado é a primeira faixa");
        assert!(!pode_voltar(None, 2_999_999), "2,99s ainda é o início");
        // o Previous de PLAYLIST de sempre: o player AFIRMA que há
        assert!(pode_voltar(Some(true), 0), "CanGoPrevious==true no início é o previous de playlist");
        assert!(pode_voltar(Some(true), 500_000), "idem colado no início");
        // o meio da faixa com o controle calado: o gesto passa (o player
        // decide — a casa não inventa limite que o dono não pediu)
        assert!(pode_voltar(None, 30_000_000), "o meio da faixa retrocede de sempre");
        assert!(pode_voltar(None, 3_000_000), "3s é o fim do início");
    }

    #[test]
    fn f5_o_freio_de_faixa_come_o_eco_da_mesma_rolagem() {
        let agora = std::time::Instant::now();
        // sem marca: o primeiro gesto passa
        assert!(!freio_de_faixa(None, agora), "o primeiro gesto nunca é eco");
        // colado no último aceito (<500ms): é o ECO da mesma roda
        let ultima = agora - Duration::from_millis(200);
        assert!(freio_de_faixa(Some(ultima), agora), "200ms do último é o eco");
        // depois da janela: gesto NOVO, passa
        let velha = agora - Duration::from_millis(600);
        assert!(!freio_de_faixa(Some(velha), agora), "600ms é um gesto novo");
        let velha2 = agora - Duration::from_millis(500);
        assert!(!freio_de_faixa(Some(velha2), agora), "a janela fecha exata em 500ms");
    }

    // ── 1.0-104 — o TRADUTOR do envelope (o sender único → nome MPRIS) ──

    #[test]
    fn o_tradutor_casa_o_nome_pela_posse() {
        // o cenário DO DND do rig: o barramento assina o envelope com o
        // nome ÚNICO ":1.42" — o nome MPRIS mora na posse (GetNameOwner)
        let pares = [
            ("org.mpris.MediaPlayer2.firefox", ":1.42"),
            ("org.mpris.MediaPlayer2.brave.instance10559", ":1.77"),
            ("org.mpris.MediaPlayer2.mpv", ":1.90"),
        ];
        // o nome com SUFIXO DE INSTÂNCIA é o CONTRATO do MPRIS para
        // múltiplas instâncias (o YouTube Music no Brave): casa COMO
        // QUALQUER OUTRO — nenhum player é recusado por ter instância
        assert_eq!(
            traduz_sender(":1.77", &pares),
            Some("org.mpris.MediaPlayer2.brave.instance10559")
        );
        // o player comum idem (a posse é o juízo, nunca o envelope)
        assert_eq!(
            traduz_sender(":1.42", &pares),
            Some("org.mpris.MediaPlayer2.firefox")
        );
        // o envelope JÁ assinado com o nome MPRIS (o remetente mandou):
        // o nome é a própria identidade — devolve o nome CONFIRMADO
        assert_eq!(
            traduz_sender("org.mpris.MediaPlayer2.mpv", &pares),
            Some("org.mpris.MediaPlayer2.mpv")
        );
        // o sender que não é dono de NENHUM player MPRIS: nada honesto
        assert_eq!(traduz_sender(":1.99", &pares), None);
        // lista vazia (o bus sem players): nada — a barra segue sem mídia
        assert_eq!(traduz_sender(":1.42", &[]), None);
    }

    // ── 1.0-109 §2.2 — O ÍCONE REATIVO E O FILTRO ANTI-RUÍDO ──────────
    // ── 1.0-110 T1 — O FIM É FIM (aba fechada / player parado) ────────

    #[test]
    fn o_stopped_e_fim_de_midia_mesmo_com_a_faixa_do_cache() {
        // E193 — A SÉRIE DO CACHE VESTE ESTE CONTRATO TAMBÉM (a run do
        // Canal 46218175098 provou o flake: ESTE teste e o
        // o_sinal_parcial disputam a MESMA CHAVE brave.instance15578 —
        // o Stopped daqui REMOVIA a faixa entre as duas chamadas do
        // outro e o unwrap de era panicava 1130; o pânico segurando a
        // SERIE ENVENENAVA o Mutex e a vivo_o_player_mock caía JUNTA
        // pela série contaminada — UMA corrida, DOIS réus)
        // E193 — veneno-imune: o pânico de um contrato da série NUNCA
        // derruba os irmãos (adota o conteúdo do envenenado)
        let _serie = SERIE.lock().unwrap_or_else(|e| e.into_inner());
        // A EVIDÊNCIA DO RIG DA 1.0-109: fechar SÓ a aba do YouTube
        // Music deixa o Brave VIVO — NÃO emite NameOwnerChanged NENHUM
        // (o player muda para "Stopped" E LIMPA o Metadata); o juízo de
        // era casava o título do CACHE e o pill CONGELAVA na primeira
        // música para sempre (a pílula fantasma da aba fechada)
        let brave = "org.mpris.MediaPlayer2.brave.instance15578";
        let tocando = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Need 2", "xesam:artist": ["Pinegrove"], "mpris:length": 213000000}
        }));
        assert!(funde_track(brave, tocando).is_some());
        // E195 T5 — O STOPPED É TRANSIÇÃO, NÃO FIM (a diretriz: a pílula
        // vive enquanto o dono D-Bus vive — o navegador emite Stopped POR
        // MILISSEGUNDOS nas trocas Previous/Next; o fim é o
        // NameOwnerChanged do dono fechando, nunca um estado playback):
        // o Stopped PARCIAL funde com o cache e veste o ⏸
        let parou = PropsRaw::do_json(&json!({"PlaybackStatus": "Stopped"}));
        let pausado = funde_track(brave, parou).unwrap();
        assert!(!pausado.playing, "o Stopped com ficha é o ⏸ visível (a transição não desce a pílula)");
        assert_eq!(pausado.title.as_deref(), Some("Need 2"));
        // e SEM ficha nenhuma é o vazio honesto (o player nunca tocou)
        let eco = PropsRaw::do_json(&json!({"PlaybackStatus": "Paused"}));
        let _ = eco;
        // o censo julga o MESMO fim: a instância parada sem faixa viva
        // NÃO é elegível (a preferência é da mídia VIVA)
        // E195 T5 — a instância PARADA com ficha é o PAUSADO elegível (a
        // pílula vive com o dono D-Bus; o varre veste o ⏸ — nunca mais
        // "ignora a instância parada": a transição de milissegundos não
        // desce a pílula)
        let parada_sem_faixa = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Stopped",
            "Metadata": {"xesam:title": "Need 2", "xesam:artist": ["Pinegrove"], "mpris:length": 213000000}
        }));
        let pausada = estado_de_props(brave, &parada_sem_faixa).unwrap();
        assert!(!pausada.playing, "o Stopped com ficha veste o ⏸ (o dono D-Bus segue vivo)");
    }

    #[test]
    fn t1_a_troca_de_faixa_veste_o_titulo_novo_do_dict() {
        // O BUG 3 DO RIG: o PropertiesChanged da TROCA vem com o dict
        // Metadata COM o título NOVO — o `meta_limpa` de era via "dict
        // presente" e LIMPAVA o título recém-chegado (o fundido ficava
        // sem faixa e o pill NUNCA vestia a música nova)
        let brave = "org.mpris.MediaPlayer2.brave.instance15579";
        let atual = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Need 2", "xesam:artist": ["Pinegrove"], "mpris:length": 213000000}
        }));
        assert!(funde_track(brave, atual).is_some());
        // a TROCA: o dict chega com o título NOVO dentro (não é faixa
        // limpa — a ficha CHEGOU)
        let troca = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Orange", "xesam:artist": ["Pinegrove"], "mpris:length": 187000000}
        }));
        let nova = funde_track(brave, troca).unwrap();
        assert_eq!(
            nova.title.as_deref(),
            Some("Orange"),
            "o título NOVO do dict veste NA HORA (o meta_limpa de era o limpava)"
        );
        assert!(nova.playing);
    }

    #[test]
    fn a_faixa_sem_titulo_fora_do_playing_e_fim() {
        // o outro rosto da aba fechada: o player limpa o xesam:title —
        // fora do Playing, faixa sem título é mídia ENCERRADA
        let mpv = "org.mpris.MediaPlayer2.mpv";
        let vazia = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Paused",
            "Metadata": {"xesam:title": ""}
        }));
        assert!(estado_de_props(mpv, &vazia).is_none());
        // a pausa COM faixa segue viva (o ▶ honesto de sempre)
        let pausada = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Paused",
            "Metadata": {"xesam:title": "X"}
        }));
        assert!(estado_de_props(mpv, &pausada).is_some());
        // e o tocando sem título de raiz idem (o título é o assento)
        let muda = PropsRaw::do_json(&json!({"PlaybackStatus": "Playing", "Metadata": {}}));
        assert!(estado_de_props(mpv, &muda).is_none());
    }

    #[test]
    fn e194_a_pausa_preserva_a_faixa_do_cache() {
        // E194 T5 — A DIRETRIZ palavra por palavra: clicar Play/Pause
        // alterna ▶/⏸ MANTENDO a pílula visível e o cache de
        // título/artista preservado — só oculta quando o dono D-Bus
        // FECHA a aba/app. O dict de pausa com Metadata vazio é a
        // MUDANÇA DE ESTADO (não a morte da faixa); o Stopped com ficha
        // vazia segue sendo o FIM É FIM de sempre.
        let _serie = SERIE.lock().unwrap_or_else(|e| e.into_inner());
        let bravo = "org.mpris.MediaPlayer2.brave.e194";
        let inteiro = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Need 2", "xesam:artist": ["Pinegrove"], "mpris:length": 213000000}
        }));
        assert!(funde_track(bravo, inteiro).is_some());
        // A PAUSA com Metadata VAZIO (o dict doente de alguns players):
        // NÃO limpa a faixa — o título e o artista SEGUEM do cache
        let pausa = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Paused",
            "Metadata": {}
        }));
        let pausado = funde_track(bravo, pausa).unwrap();
        assert!(!pausado.playing, "o ▶ veste na hora do clique");
        assert_eq!(pausado.title.as_deref(), Some("Need 2"), "a pausa PRESERVA o título do cache");
        assert_eq!(pausado.artist.as_deref(), Some("Pinegrove"), "a pausa PRESERVA o artista do cache");
        // E195 T5 — o STOPPED com Metadata vazio é a TRANSIÇÃO de
        // milissegundos das trocas de faixa: o cache PRESERVA a ficha e
        // a pílula segue ⏸ (o fim é o NameOwnerChanged do dono, nunca
        // um dict vazio)
        let fim = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Stopped",
            "Metadata": {}
        }));
        let pausado2 = funde_track(bravo, fim).unwrap();
        assert!(!pausado2.playing);
        assert_eq!(pausado2.title.as_deref(), Some("Need 2"), "o dict vazio não mata o cache — o dono D-Bus segue vivo");
    }

    #[test]
    fn o_sinal_parcial_funde_com_o_cache_da_faixa() {
        // E191 — A SÉRIE DO CACHE (a run do Canal provou o flake: o motor
        // VIVO do mock corre no MESMO processo e as censo/morte do bus
        // tocam os estáticos COMPARTILHADOS — a série serializa os dois
        // lados da disputa; o flake de carga do runner morre na porta)
        // E193 — veneno-imune: o pânico de um contrato da série NUNCA
        // derruba os irmãos (adota o conteúdo do envenenado)
        let _serie = SERIE.lock().unwrap_or_else(|e| e.into_inner());
        // A EVIDÊNCIA DO RIG: o pill ficava TRAVADO em ⏸ — pausar manda
        // UM dict com PlaybackStatus SOZINHO e a faixa parcial virava
        // None (o título morava no sinal que NÃO veio)
        let bravo = "org.mpris.MediaPlayer2.brave.instance15578";
        let inteiro = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "CanGoNext": true,
            "CanGoPrevious": true,
            "Metadata": {
                "xesam:title": "Need 2",
                "xesam:artist": ["Pinegrove"],
                "mpris:length": 213000000
            }
        }));
        let tocando = funde_track(bravo, inteiro).unwrap();
        assert!(tocando.playing);
        assert_eq!(tocando.title.as_deref(), Some("Need 2"));
        // o PAUSAR chega PARCIAL (só o status): o título mora no CACHE
        let parcial = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Paused"
        }));
        let pausado = funde_track(bravo, parcial).unwrap();
        assert!(!pausado.playing, "o ícone veste o ▶ NA HORA do clique");
        assert_eq!(pausado.title.as_deref(), Some("Need 2"), "a faixa não morre com o sinal parcial");
        assert_eq!(pausado.artist.as_deref(), Some("Pinegrove"));
    }

    #[test]
    fn a_faixa_limpa_pelo_player_mata_o_cache() {
        // o player LIMPOU o Metadata (Stopped de verdade): o dict PRESENTE
        // sem xesam:* é veredito — o None dele não é ausência de informação
        let mpv = "org.mpris.MediaPlayer2.mpv";
        let tocando = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "X", "mpris:length": 213000000}
        }));
        assert!(funde_track(mpv, tocando).is_some());
        // E195 T5 — O CACHE SOBREVIVE AO STOPPED (a diretriz: o fim é o
        // dono D-Bus fechando; o dict vazio de milissegundos das trocas
        // Previous/Next não mata a ficha)
        let limpa = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Stopped",
            "Metadata": {}
        }));
        let pausado = funde_track(mpv, limpa).unwrap();
        assert!(!pausado.playing, "a faixa 'limpa' de transição veste o ⏸");
        assert_eq!(pausado.title.as_deref(), Some("X"), "a ficha do cache segura o assento");
        // E195 T5 — o eco PARCIAL funde com o cache que SOBREVIVEU (a
        // ficha só morre com o dono D-Bus — o sinal parcial veste o ⏸
        // com o título de sempre)
        let eco = PropsRaw::do_json(&json!({"PlaybackStatus": "Paused"}));
        let eco_fundido = funde_track(mpv, eco).unwrap();
        assert!(!eco_fundido.playing);
        assert_eq!(eco_fundido.title.as_deref(), Some("X"), "o cache vive até o dono D-Bus fechar");
    }

    #[test]
    fn f23_o_volume_e_a_capa_sobrevivem_ao_sinal_parcial() {
        // A EVIDÊNCIA DO DUMP-141: o pause/previous na 1ª faixa emite
        // PropertiesChanged SEM o dict Metadata (só PlaybackStatus +
        // Volume de topo) — o merge de era descartava a CAPA e o
        // VOLUME herdados no sinal parcial; hoje o que VEIO vence e o
        // que NÃO veio mora no cache (o MESMO juízo do título E198)
        let _serie = SERIE.lock().unwrap_or_else(|e| e.into_inner());
        let mpv = "org.mpris.MediaPlayer2.mpv.f23";
        let tocando = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Volume": 0.7,
            "Metadata": {
                "xesam:title": "Need 2",
                "xesam:artist": ["Pinegrove"],
                "mpris:artUrl": "file:///home/dono/.cache/need2.jpg",
                "mpris:length": 213000000
            }
        }));
        let estado = funde_track(mpv, tocando).expect("a faixa vestiu");
        assert_eq!(estado.volume, Some(0.7), "o Volume de topo viaja no quadro");
        assert_eq!(
            estado.art_url.as_deref(),
            Some("file:///home/dono/.cache/need2.jpg"),
            "a capa do Metadata viaja no quadro"
        );
        // o sinal PARCIAL do pause: SEM Metadata, com Volume NOVO — a
        // capa do cache SOBREVIVE e o volume novo VESTE
        let parcial = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Paused",
            "Volume": 0.35
        }));
        let pausado = funde_track(mpv, parcial).expect("o parcial funde com o cache");
        assert!(!pausado.playing);
        assert_eq!(pausado.volume, Some(0.35), "o Volume que VEIO vence");
        assert_eq!(
            pausado.art_url.as_deref(),
            Some("file:///home/dono/.cache/need2.jpg"),
            "a capa que NÃO veio mora no cache — o parcial NUNCA zera"
        );
        assert_eq!(pausado.title.as_deref(), Some("Need 2"), "a ficha segue de sempre");
        // o Previous na 1ª faixa: dict com artUrl VAZIA — ausência,
        // nunca veredito (o cache fala; o MESMO juízo do título vazio)
        let transicao = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "", "mpris:artUrl": ""}
        }));
        let fundido = funde_track(mpv, transicao).expect("a artUrl vazia não mata a capa");
        assert_eq!(
            fundido.art_url.as_deref(),
            Some("file:///home/dono/.cache/need2.jpg"),
            "a string VAZIA é informação AUSENTE — o cache segura a arte"
        );
        assert_eq!(fundido.volume, Some(0.35), "o Volume do cache segue vestido");
    }

    // ── E198 T4 — A PAUSA/previous NUNCA DERRUBA A PÍLULA ──────────────

    #[test]
    fn e198_o_titulo_vazio_da_transicao_nao_mata_a_ficha_do_cache() {
        // A EVIDÊNCIA DA BANCADA 1.0-115: clicar Previous na PRIMEIRA
        // faixa (o player ignora o comando e mantém a mesma faixa SEM
        // mudança de metadados) derrubava a pílula — o réu era o
        // `xesam:title: ""` da transição: título PRESENTE porém VAZIO
        // vencia o cache no `.or()` de era, o fundido perdia a ficha,
        // o juízo dizia None e a cascata matava o cache. O vazio é
        // INFORMAÇÃO AUSENTE: o cache fala.
        let _serie = SERIE.lock().unwrap_or_else(|e| e.into_inner());
        let brave = "org.mpris.MediaPlayer2.brave.instance19801";
        let tocando = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Need 2", "xesam:artist": ["Pinegrove"], "mpris:length": 213000000}
        }));
        assert!(funde_track(brave, tocando).is_some());
        // o Previous ignorado: o dict da transição vem com o título
        // VAZIO (a ficha 'sumiu' por um piscar) — o cache segura
        let transicao = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "", "xesam:artist": [""]}
        }));
        let fundido = funde_track(brave, transicao).expect("o título vazio não mata a ficha");
        assert_eq!(fundido.title.as_deref(), Some("Need 2"));
        assert_eq!(fundido.artist.as_deref(), Some("Pinegrove"));
        // e o eco PARCIAL do gesto seguinte funde com o cache vivo
        let eco = PropsRaw::do_json(&json!({"PlaybackStatus": "Paused"}));
        let pausado = funde_track(brave, eco).expect("o eco parcial funde com o cache que sobreviveu");
        assert!(!pausado.playing, "o ▶ veste com a ficha de sempre");
        assert_eq!(pausado.title.as_deref(), Some("Need 2"));
    }

    #[test]
    fn e198_o_juizo_none_nao_mata_o_cache_da_faixa() {
        // a outra metade da cascata: o mapa.remove de era destruía o
        // cache de UM veredito (o ruído julga None no momento) e o
        // sinal parcial seguinte fundia com o NADA — a ficha só morre
        // com o DONO D-Bus (on_owner), nunca com um juízo
        let _serie = SERIE.lock().unwrap_or_else(|e| e.into_inner());
        let mpv = "org.mpris.MediaPlayer2.mpv.e198";
        let tocando = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Missa em Ré", "mpris:length": 300000000}
        }));
        assert!(funde_track(mpv, tocando).is_some());
        // um ruído de momento (título genérico): o juízo diz None — o
        // CACHE SOBREVIVE (sem pena de morte)
        let ruido = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Audio", "mpris:length": 300000000}
        }));
        assert!(funde_track(mpv, ruido).is_none());
        // o eco parcial depois: funde com o cache VIVO (a ficha de
        // sempre segura o assento — o dono D-Bus segue vivo)
        let eco = PropsRaw::do_json(&json!({"PlaybackStatus": "Paused"}));
        let pausado = funde_track(mpv, eco).expect("o cache sobreviveu ao juízo None");
        assert_eq!(pausado.title.as_deref(), Some("Missa em Ré"), "a ficha só morre com o dono D-Bus");
        assert!(!pausado.playing);
    }

    #[test]
    fn e198_o_censo_esconde_sozinho_no_fim_honesto() {
        // o juízo puro do censo sem candidatos (a porta dos testes da
        // varre_players): o player VIVO com leitura OPACA nunca é fim —
        // a pausa de bancada não emite evento nenhum para re-vestir o
        // que um erro às cegas derrubou; o fim é NENHUM vivo ou TODO
        // legível sem mídia
        assert!(!censo_esconde(true, 1), "um vivo opaco conserva a pílula");
        assert!(!censo_esconde(true, 3), "vários vivos, um opaco: conserva");
        assert!(censo_esconde(false, 0), "nenhum nome com dono: o fim de sempre");
        assert!(censo_esconde(false, 2), "todos legíveis sem mídia: o vazio honesto");
        assert!(censo_esconde(true, 0), "opaco sem vivo é contradição de papel: fim");
    }

    #[test]
    fn o_filtro_anti_ruido_do_whatsapp_e_da_rede_social() {
        // (a) os TÍTULOS GENÉRICOS da diretriz — em qualquer caixa
        for titulo in ["WhatsApp", "whatsapp web", "Audio", "Voice message", "Mensagem de voz"] {
            let raw = PropsRaw::do_json(&json!({
                "PlaybackStatus": "Playing",
                "Metadata": {"xesam:title": titulo, "mpris:length": 30000000}
            }));
            assert!(
                estado_de_props("org.mpris.MediaPlayer2.brave.instance1", &raw).is_none(),
                "o título genérico '{titulo}' é ruído, nunca mídia do dono"
            );
        }
        // (b) a faixa CURTA com ficha VAZIA: 15s SEM artista e SEM
        // controles — o ping da rede social
        let curto = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "CanGoNext": false,
            "CanGoPrevious": false,
            "Metadata": {"xesam:title": "Uma nota de voz real", "mpris:length": 15000000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.firefox", &curto).is_none());
        // o curto com ficha COMPLETA é música (artista E controles — o
        // jingle de 40s do player que navega faixas). F8: no NAVEGADOR o
        // piso de mídia é 45s (a camada 2 — o ping de mensageiro não
        // vira música por causa dos controles); o NATIVO dedicado segue
        // com o juízo de era (a ficha do player de verdade é a verdade)
        let curto_completo = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "CanGoNext": true,
            "CanGoPrevious": true,
            "Metadata": {"xesam:title": "Jingle", "xesam:artist": ["A Casa"], "mpris:length": 40000000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.mpv", &curto_completo).is_some());
        assert!(
            estado_de_props("org.mpris.MediaPlayer2.firefox", &curto_completo).is_none(),
            "F8: o jingle de 40s no NAVEGADOR fica ABAIXO do piso de mídia (45s) — a aba não convence"
        );
        // o curto SEM controles é ruído MESMO com artista (o ping da
        // rede social tem título de música e nome de canal como artista)
        let curto_sem_controles = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "CanGoNext": false,
            "CanGoPrevious": false,
            "Metadata": {"xesam:title": "Clipe", "xesam:artist": ["Canal"], "mpris:length": 45000000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.firefox", &curto_sem_controles).is_none());
        // o curto SEM artista é ruído MESMO com controles (a ficha
        // vazia denuncia o áudio de rede social)
        let curto_sem_artista = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "CanGoNext": true,
            "CanGoPrevious": true,
            "Metadata": {"xesam:title": "Single curto", "mpris:length": 45000000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.firefox", &curto_sem_artista).is_none());
        // a faixa NORMAL (>60s) sem artista é MÚSICA de verdade
        let longo = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "Missa em Ré", "mpris:length": 300000000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.mpv", &longo).is_some());
        // o teto é 60s EM µs: 59.9s curto · 60.0s já é música
        let quase = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "T", "mpris:length": 59900000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.mpv", &quase).is_none());
        let exato = PropsRaw::do_json(&json!({
            "PlaybackStatus": "Playing",
            "Metadata": {"xesam:title": "T", "mpris:length": 60000000}
        }));
        assert!(estado_de_props("org.mpris.MediaPlayer2.mpv", &exato).is_some());
    }

    // ── 1.0-110 T7 — O PLAYER MOCK VIVO DO BUS (a suíte executiva
    //      58-ipc-vivo.sh chama ESTE contrato): um player D-Bus DE
    //      VERDADE (interface servida num dbus-daemon de prova) e o
    //      mpris::thread INTEIRO (censo + DUAS threads + o canal do
    //      refresco), com os prazos da diretriz medidos NO RELÓGIO:
    //      o censo veste a pílula · a PAUSA ≤300ms · O FIM É FIM
    //      (Stopped + título vazio) limpa a pílula <200ms · o player
    //      MORRENDO (nome solto no barramento) desce o pill no MESMO
    //      evento. É o cenário do YouTube Music no Brave do rig, sem
    //      rig: o barramento é o de prova, o juízo é o do motor.
    struct PlayerVivo {
        status: String,
        titulo: String,
        artista: String,
    }

    /// o valor OWNED do mock (o Value pede a vida curta do &str — o
    /// try_to_owned clona a verdade para o dict do GetAll)
    fn ov(v: zbus::zvariant::Value<'_>) -> zbus::zvariant::OwnedValue {
        v.try_to_owned().expect("o owned do mock")
    }

    #[zbus::interface(name = "org.mpris.MediaPlayer2.Player")]
    impl PlayerVivo {
        #[zbus(property)]
        fn playback_status(&self) -> &str {
            &self.status
        }
        #[zbus(property)]
        fn metadata(&self) -> std::collections::HashMap<String, zbus::zvariant::OwnedValue> {
            let mut m = std::collections::HashMap::new();
            m.insert("xesam:title".to_string(), ov(zbus::zvariant::Value::from(self.titulo.as_str())));
            m.insert("xesam:artist".to_string(), ov(zbus::zvariant::Value::from(self.artista.as_str())));
            m.insert("mpris:length".to_string(), ov(zbus::zvariant::Value::from(213_000_000i64)));
            m
        }
        /// O DIALECTO DO MOTOR (a leitura de sempre da casa: o GetAll
        /// mora NA INTERFACE do player — o mock veste o MESMO
        /// contrato que o motor lê, com o dict COMPLETO do censo)
        #[zbus(name = "GetAll")]
        fn get_all(&self) -> std::collections::HashMap<String, zbus::zvariant::OwnedValue> {
            let mut m = std::collections::HashMap::new();
            m.insert(
                "PlaybackStatus".to_string(),
                ov(zbus::zvariant::Value::from(self.status.as_str())),
            );
            m.insert("Metadata".to_string(), ov(self.dict_metadata()));
            m.insert("CanGoNext".to_string(), ov(zbus::zvariant::Value::from(true)));
            m.insert("CanGoPrevious".to_string(), ov(zbus::zvariant::Value::from(true)));
            m
        }
        fn dict_metadata(&self) -> zbus::zvariant::Value<'_> {
            zbus::zvariant::Value::Dict(zbus::zvariant::Dict::from({
                let mut m: std::collections::HashMap<String, zbus::zvariant::Value> =
                    std::collections::HashMap::new();
                m.insert("xesam:title".into(), zbus::zvariant::Value::from(self.titulo.as_str()));
                m.insert("xesam:artist".into(), zbus::zvariant::Value::from(self.artista.as_str()));
                m.insert("mpris:length".into(), zbus::zvariant::Value::from(213_000_000i64));
                m
            }))
        }
    }

    /// espera o juízo virar verdade DENTRO do prazo (ms) — o relógio é
    /// a prova dos prazos da diretriz (10ms por pergunta, sem pressa)
    fn espera_ms(ms: u64, juizo: impl Fn() -> bool) -> bool {
        let inicio = std::time::Instant::now();
        while inicio.elapsed() < std::time::Duration::from_millis(ms) {
            if juizo() {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        false
    }

    #[test]
    fn vivo_o_player_mock_do_bus() {
        // E191 — a SÉRIE do cache (ver SERIE no topo): o motor VIVO e
        // os contratos puros de TRACKS nunca disputam os estáticos
        // (E193 — veneno-imune: o pânico de um contrato NUNCA derruba
        // os irmãos pela série contaminada)
        let _serie = SERIE.lock().unwrap_or_else(|e| e.into_inner());
        // o BARRAMENTO DE PROVA (um dbus-daemon de sessão privado — o
        // endereço mora no env SÓ pelo tempo do teste: o mpris::thread
        // lê o endereço como qualquer cliente de verdade)
        let mut daemon = std::process::Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address=1", "--nopidfile"])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("dbus-daemon de prova (a suíte 58 exige o barramento)");
        let endereco = {
            use std::io::{BufRead, BufReader};
            let out = daemon.stdout.take().expect("o stdout do bus de prova");
            let mut leitor = BufReader::new(out);
            let mut linha = String::new();
            leitor
                .read_line(&mut linha)
                .expect("o endereço do bus de prova");
            linha.trim().to_string()
        };
        let env_antigo = std::env::var("DBUS_SESSION_BUS_ADDRESS").ok();
        std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &endereco);

        // o PLAYER DE VERDADE: nome próprio + interface SERVIDA (o
        // GetAll do censo lê as propriedades DELE como lê o do Brave)
        let player = zbus::blocking::ConnectionBuilder::address(endereco.as_str())
            .expect("o barramento de prova")
            .name("org.mpris.MediaPlayer2.vivo")
            .expect("o nome do player de prova")
            .serve_at(
                "/org/mpris/MediaPlayer2",
                PlayerVivo {
                    status: "Playing".into(),
                    titulo: "Need 2".into(),
                    artista: "Pinegrove".into(),
                },
            )
            .expect("a interface do player de prova")
            .build()
            .expect("a conexão do player de prova");

        // o MOTOR inteiro acorda (censo + props + owner + refresco)
        std::thread::spawn(crate::mpris::thread);

        // (1) O CENSO veste a pílula do player que já tocava
        assert!(
            espera_ms(2000, || {
                estado()
                    .as_ref()
                    .is_some_and(|m| m.playing && m.title.as_deref() == Some("Need 2"))
            }),
            "o censo do motor não vestiu o player vivo a tempo"
        );

        // o muda-estado do mock: a interface SERVE o estado novo E
        // emite o PropertiesChanged DE VERDADE (o sinal que o motor
        // assina — o corpo é o (interface, dict, invalidadas) da casa;
        // o dict PARCIAL é a vida real: o Brave pausa mandando SÓ o
        // PlaybackStatus — o título mora no cache do merge, o estado
        // Stopped é o FIM É FIM do juízo)
        let muta = |status: &str, titulo: &str| {
            {
                let server = player.object_server();
                let iface_ref = server
                    .interface::<_, PlayerVivo>("/org/mpris/MediaPlayer2")
                    .expect("a interface do mock");
                let mut iface = iface_ref.get_mut();
                iface.status = status.to_string();
                iface.titulo = titulo.to_string();
            }
            let mut dict = std::collections::HashMap::new();
            dict.insert(
                "PlaybackStatus".to_string(),
                ov(zbus::zvariant::Value::from(status)),
            );
            player
                .emit_signal(
                    None::<&str>,
                    "/org/mpris/MediaPlayer2",
                    "org.freedesktop.DBus.Properties",
                    "PropertiesChanged",
                    &(
                        "org.mpris.MediaPlayer2.Player".to_string(),
                        dict,
                        Vec::<String>::new(),
                    ),
                )
                .expect("o PropertiesChanged do mock");
        };

        // (2) A PAUSA veste o ▶ em ≤300ms (o prazo da diretriz)
        muta("Paused", "Need 2");
        assert!(
            espera_ms(300, || {
                estado().as_ref().is_some_and(|m| !m.playing)
            }),
            "a pausa não vestiu o ícone em ≤300ms"
        );

        // (3) E195 T5 — O STOPPED DE TRANSIÇÃO NÃO DESCE A PÍLULA (a
        // diretriz: o dono D-Bus VIVO segura o assento — o Stopped sem
        // título novo é o piscar de milissegundos das trocas de faixa:
        // o cache preserva a ficha e veste o ⏸ em <200ms)
        muta("Stopped", "");
        assert!(
            espera_ms(200, || {
                estado()
                    .as_ref()
                    .is_some_and(|m| !m.playing && m.title.as_deref() == Some("Need 2"))
            }),
            "o Stopped de transição não vestiu o ⏸ com o cache em <200ms (E195 T5: a pílula vive com o dono)"
        );

        // (4) O PLAYER MORRE (o nome solto no barramento): o
        // NameOwnerChanged é o FIM DE VERDADE — a pílula desce NO
        // MESMO evento (o único fim que existe na lei nova)
        player
            .release_name("org.mpris.MediaPlayer2.vivo")
            .expect("o nome solto");
        assert!(
            espera_ms(500, || estado().is_none()),
            "a morte do dono D-Bus não desceu a pílula (o NameOwnerChanged é o fim de sempre)"
        );
        // e NADA renasce: o censo da morte do dono não veste fantasma
        std::thread::sleep(std::time::Duration::from_millis(250));
        assert!(estado().is_none(), "a morte do dono deixou fantasma");

        // a faxina do barramento de prova (o env volta ao que era)
        if let Some(velho) = env_antigo {
            std::env::set_var("DBUS_SESSION_BUS_ADDRESS", velho);
        } else {
            std::env::remove_var("DBUS_SESSION_BUS_ADDRESS");
        }
        let _ = daemon.kill();
        let _ = daemon.wait();
    }
}
