//! O áudio no fio: o estado PipeWire lido por wpctl e publicado por
//! evento — zero belt, o pactl normalizado é a queda honesta.

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — audio.rs (2.0 Fase 2) — O ROTEADOR DE ÁUDIO NATIVO
// ═════════════════════════════════════════════════════════════════════════
// O corpo Python do craft-audio-route (E30→E140) MORRE AQUI: a LEI do
// roteamento vira Rust no daemon (a diretriz §7: 100% Rust na camada
// própria — o PipeWire continua sendo o PipeWire, o pactl/wpctl são a
// porta CLI dele e o daemon é o cérebro). O QUE A LEI MANDA:
//
//   1. CLASSES: microfone/webcam/fifine/"Monitor of" são PROIBIDOS de
//      default (o sink fantasma do dump p6aw); fone/headset/BT são
//      `target` (nascem no trono); a analógica é `ok`; HDMI/DP é
//      POR ÚLTIMO (monitor sem caixa de som não rouba a mesa);
//   2. A ANALÓGICA PRIORITÁRIA (dossiê 1.0-88): HDMI default + sink
//      melhor existente = TROCA — salvo o marcador audio-hdmi-ok do
//      dono que QUER o monitor;
//   3. O PISO DA VOZ (E140): quem chega ao trono com volume 0 ganha
//      40% (a analógica 'vol: 0.00' do dump nunca mais nasce muda);
//   4. O AUTO_NULL PRESO (E132): o default CONFIGURADO do WirePlumber
//      em nenhum = a escolha persistente não existe; o set-default-
//      sink por BAIXO reescreve o configurado;
//   5. O JACK com detecção: a PORTA do sink atual segue a
//      disponibilidade (fone pluga → porta dele; sai → a de caixa);
//   6. O SNAPSHOT DE CONHECIDOS (E139): só QUEM CHEGOU vira default
//      (a escolha MANUAL do dono nunca é pisada);
//   7. O PÓS-SONO (E139): o default pré-sono volta se o HDMI/DP do
//      monitor sequestrou o som no wake; o que se foi cai na LEI;
//   8. O SEGUIDOR DE STREAMS (F35): quando o trono TROCA de dono, todo
//      sink-input ativo migra para o novo default (a ligação em curso
//      nunca fica presa na caixinha); o @DEFAULT_SOURCE@ não é tocado.
//
// O MOTOR é EVENTO: pactl subscribe (a fila do PipeWire) + netlink de
// som + o sono do logind — ZERO polling. Toda a lógica de decisão é
// PURA (SinkData entra, Veredito sai) e TESTADA; a execução pactl é
// o efeito raro por evento (a lei da casa: fork pontual ≠ residente).
// ═════════════════════════════════════════════════════════════════════════

use std::io::BufRead;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;

// ── os DADOS (o que o pactl -f json entrega — a tipagem da casa) ─────────

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SinkPorta {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// v176 — o pactl manda "availability": null quando a porta não
    /// fala do jugo (o blueprint do pro-audio da bancada): Option
    /// mastiga o null E o ausente (o serde de String recusava o
    /// arquivo inteiro — a lição do fechamento-175).
    #[serde(default)]
    pub availability: Option<String>,
}

/// o canal do pactl: o value chega como OBJETO {"value": X}, número
/// cru OU string com sufixo % — os três formatos nascem f64 0..1.5+
/// (a lição do craft-audio E138 vestida na porta da tipagem).
#[derive(Debug, Clone, Default)]
pub struct VolCanal {
    pub value: f64,
}

impl<'de> serde::Deserialize<'de> for VolCanal {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let bruto = serde_json::Value::deserialize(d)?;
        let valor = match &bruto {
            serde_json::Value::Object(m) => m.get("value").cloned(),
            outro => Some(outro.clone()),
        };
        Ok(VolCanal { value: f64_da_value(valor.as_ref().unwrap_or(&serde_json::Value::Null)) })
    }
}

/// o mapa de canais do pactl ({"front-left": {"value": 0.45}, ...}).
/// v176 — O CANAL É UM MAPA DE VERDADE (a prova do fechamento-175: o
/// perfil pro-audio da 0c_00.4 cria sinks com canais aux0/aux1 e o
/// microfone fifine fala mono — o front-left de era deixava o volume
/// cair no 1.0 calado; o mapa lê o canal que EXISTE).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VolumeMap {
    #[serde(flatten)]
    pub canais: std::collections::BTreeMap<String, VolCanal>,
}

impl VolumeMap {
    /// a ordem da casa: front-left (o estéreo de sempre) → mono (o
    /// fifine) → o PRIMEIRO disponível (aux0/aux1 do pro-audio — o
    /// BTreeMap entrega a ordem determinística).
    pub fn valor(&self) -> Option<f64> {
        self.canais
            .get("front-left")
            .or_else(|| self.canais.get("mono"))
            .or_else(|| self.canais.values().next())
            .map(|c| c.value)
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SinkData {
    /// o índice do pactl (a chave do move-sink-input — F35: o seguidor de
    /// streams casa o trono pelo NOME e move pelo índice)
    #[serde(default)]
    pub index: u32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// v176 — O PRO-AUDIO FALA NULL (a causa raiz do bus congelado do
    /// fechamento-175: o perfil pro-audio da 0c_00.4 entrega sinks com
    /// `"active_port": null` e `"ports": []` — o serde de String
    /// RECUSAVA O ARRAY INTEIRO, o censo voltava vazio calado e o
    /// último snapshot publicado ficava preso no bus (66) com o
    /// wpctl vivo em 0.50. Option mastiga null E ausente).
    #[serde(default)]
    pub active_port: Option<String>,
    /// E156 (1.0-107.3) — o mudo REAL do pactl (a fonte "mute": true/false):
    /// o AudioState do bus vestia o `false` cravado desde sempre — a
    /// telemetria do dump reportava "nunca mudo" num trono mudo. O campo
    /// mora no MESMO json que já chega (zero fork novo no sink).
    #[serde(default)]
    pub mute: bool,
    #[serde(default)]
    pub volume: Option<VolumeMap>,
    #[serde(default)]
    pub ports: Vec<SinkPorta>,
    #[serde(default)]
    pub properties: std::collections::HashMap<String, String>,
}

impl SinkData {
    /// o volume 0..1 do canal que fala (o piso da voz julga por ele).
    pub fn volume(&self) -> f64 {
        self.volume.as_ref().and_then(|v| v.valor()).unwrap_or(1.0)
    }
}

/// o value pode vir como número OU string (com sufixo %) — a tolerância
/// (a mesma gramática única E195 T5: a STRING "45%" vira a MESMA fração
/// do número 0.45 — o campo nasce SEMPRE 0..1.5+ e o *100 da publicação
/// é a ÚNICA conversão).
fn f64_da_value(v: &serde_json::Value) -> f64 {
    match v {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(1.0),
        serde_json::Value::String(s) => {
            let t = s.trim();
            if let Some(sem) = t.strip_suffix('%') {
                sem.trim().parse::<f64>().map(|v| v / 100.0).unwrap_or(1.0)
            } else {
                t.parse().unwrap_or(1.0)
            }
        }
        _ => 1.0,
    }
}

// ── as CLASSES (o juízo puro — a porta dos testes) ───────────────────────

/// as classes da casa: 'bad' (nunca default) · 'bluetooth' (o rádio —
/// nasce no trono como o target, 1.0-122 F3/A-5) · 'target' (nascem no
/// trono) · 'ok' (analógica de verdade) · 'hdmi' (por último).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Classe {
    Bad,
    Bluetooth,
    Target,
    Ok,
    Hdmi,
}

impl Classe {
    pub fn rank(self) -> u8 {
        match self {
            // A-5 — o rádio e o fone de fio EMPATAM no trono (a era
            // dava Target aos dois: o rank preserva o desempate de
            // sempre — a DIFERENÇA mora no rótulo, nunca na lei)
            Classe::Bluetooth | Classe::Target => 0,
            Classe::Ok => 1,
            Classe::Hdmi => 2,
            Classe::Bad => 3,
        }
    }
}

/// 1.0-122 F3 (A-5) — a classe é ANALÓGICA? (o rótulo do bus: true só
/// para o fio de verdade — Target/Ok; o rádio e o HDMI NUNCA vestem
/// "analógica prioritária": o dump-121 fotografou o fone HB200 BT com
/// o rótulo do fio). Puro — a porta dos testes.
pub fn classe_analogica(c: Classe) -> bool {
    matches!(c, Classe::Target | Classe::Ok)
}

/// E30/E36 — o juízo de classe do sink (desc + name + form_factor +
/// bus + profile). A MARCA fifine e o genérico 'microphone' ENTRAM: a
/// reincidência da doença p6aw por outro nome morre aqui.
/// E190 T4 — O MIC USB FIFINE AM8 NOMINADO (o sink falso de SAÍDA do
/// rig: 'alsa_output.usb-MV-SILICON_fifine_Microphone' — um
/// MICROFONE que o PipeWire lista como saída; a marca 'fifine' pega
/// a geração passada, mas o chip MV-SILICON é o dono do nome em
/// qualquer geração AMX) — 'mv-silicon' e 'am8' entram na lista da
/// mesma família (o mic de gravação NUNCA é a saída da casa).
pub fn classifica(s: &SinkData) -> Classe {
    let desc = format!("{} {}", s.description, s.name).to_lowercase();
    for ruim in [
        "microfone",
        "microphone",
        "fifine",
        "mv-silicon",
        "am8",
        "webcam",
        "câmera",
        "camera",
        "monitor of",
    ] {
        if desc.contains(ruim) {
            return Classe::Bad;
        }
    }
    let ff = s.properties.get("device.form_factor").cloned().unwrap_or_default().to_lowercase();
    let bus = s.properties.get("device.bus").cloned().unwrap_or_default().to_lowercase();
    let prof = s.properties.get("device.profile.name").cloned().unwrap_or_default().to_lowercase();
    // A-5 — O RÁDIO TEM NOME PRÓPRIO: bus bluetooth ou o prefixo do
    // PipeWire (bluez_output.*) → Classe::Bluetooth (mesmo rank do
    // Target, rótulo distinto no bus — o fone BT nunca veste
    // "analógica prioritária")
    if bus == "bluetooth" || desc.contains("bluez_output") {
        return Classe::Bluetooth;
    }
    if ff == "headphone" || ff == "headset" || ff == "speaker" || ff == "hands-free" {
        return Classe::Target;
    }
    if prof.contains("hdmi") || desc.contains("hdmi") || desc.contains("displayport") || desc.contains("dp audio") {
        return Classe::Hdmi;
    }
    Classe::Ok
}

/// o MELHOR remanescente (a LEI: target > ok > hdmi; bad jamais).
/// F17 (1.0-136) — O BONECO NUNCA É DESTINO (a evidência do
/// dump-total-135: `FALHA set-default-sink auto_null (saída sumiu)` em
/// TODA largada de daemon — o PipeWire ainda subindo devolve SÓ o
/// auto_null e o juízo de era o coroava "melhor remanescente": a
/// troca para o boneco é sempre inútil (o resume decide pela foto) e
/// na largada é uma CORRIDA (o pactl falha com a placa nascendo em
/// baixo — a linha de FALHA sistemática). O boneco sai da eleição:
/// sem candidato REAL o veredito é Nada — o evento do runtime decide).
pub fn escolhe(sinks: &[SinkData]) -> Option<&SinkData> {
    sinks
        .iter()
        .filter(|s| classifica(s) != Classe::Bad && !s.name.is_empty())
        .filter(|s| !e_boneco(&s.name))
        .min_by_key(|s| classifica(s).rank())
}

/// F17 — o sink é o BONECO do PipeWire? (auto_null — a saída vazia que
/// nasce antes das placas; puro, a porta dos testes).
pub fn e_boneco(nome: &str) -> bool {
    nome.starts_with("auto_null")
}

/// o veredito do motor (o que FAZER — puro, testado):
/// · Trocar { sink, descricao, motivo, piso } — o default atual cede;
/// · Porta { sink, porta, descricao } — o jack do sink atual segue a
///   disponibilidade (o fone do MESMO sink);
/// · Reafirmar — o auto_null: só reescreve o configurado;
/// · Nada — a lei está satisfeita.
#[derive(Debug, Clone, PartialEq)]
pub enum Veredito {
    Nada,
    Reafirmar { sink: String },
    Trocar { sink: String, descricao: String, motivo: &'static str, piso: bool },
    Porta { sink: String, porta: String, descricao: String },
}

/// o marcador do dono que QUER o HDMI (a escolha dele é a lei).
pub fn marcador_hdmi_ok() -> PathBuf {
    let cfg = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/root".into())).join(".config")
        });
    cfg.join("elite/audio-hdmi-ok")
}

/// O JUÍZO INTEIRO (E30→E139→E140, 1:1 do Python provado em campo):
/// `prev` = os nomes CONHECIDOS da última avaliação (só quem CHEGOU
/// vira default — a mão do dono é respeitada); `trigger` distingue o
/// arranque ("start") do evento ("event"); `hdmi_ok` = o marcador.
pub fn julga(sinks: &[SinkData], dflt: &str, prev: &[String], trigger: &str, hdmi_ok: bool) -> Veredito {
    if sinks.is_empty() {
        return Veredito::Nada;
    }
    let atual = sinks.iter().find(|s| s.name == dflt);
    // 1) o default sumiu (BT desconectou, USB saiu) → melhor remanescente
    let Some(atual) = atual else {
        let melhor = escolhe(sinks);
        return match melhor {
            Some(m) if m.name != dflt => Veredito::Trocar {
                sink: m.name.clone(),
                descricao: m.description.clone(),
                motivo: "saída sumiu",
                piso: m.volume() <= 0.001,
            },
            _ => Veredito::Nada,
        };
    };
    // 2) o jack do sink atual segue a disponibilidade
    if let Some(v) = julga_porta(atual) {
        return v;
    }
    // 3) sink NOVO de classe alvo → o som vai para ele na hora
    // A-5 — o alvo fala as DUAS caras: o fone de fio (Target) e o
    // rádio (Bluetooth) — os dois nascem no trono quando chegam
    if trigger != "start" {
        let chegaram: Vec<&str> = sinks
            .iter()
            .map(|s| s.name.as_str())
            .filter(|n| !prev.iter().any(|p| p == n))
            .collect();
        for s in sinks {
            if chegaram.contains(&s.name.as_str())
                && matches!(classifica(s), Classe::Target | Classe::Bluetooth)
            {
                return Veredito::Trocar {
                    sink: s.name.clone(),
                    descricao: s.description.clone(),
                    motivo: "conectado",
                    piso: s.volume() <= 0.001,
                };
            }
        }
    }
    // 4) default na classe proibida → cura
    if classifica(atual) == Classe::Bad {
        if let Some(m) = escolhe(sinks) {
            if m.name != dflt {
                return Veredito::Trocar {
                    sink: m.name.clone(),
                    descricao: m.description.clone(),
                    motivo: "saída inválida",
                    piso: m.volume() <= 0.001,
                };
            }
        }
        return Veredito::Nada;
    }
    // 5) E140 — o HDMI sem som CEDE para a analógica/fone
    if classifica(atual) == Classe::Hdmi && !hdmi_ok {
        if let Some(m) = escolhe(sinks) {
            if m.name != dflt {
                return Veredito::Trocar {
                    sink: m.name.clone(),
                    descricao: m.description.clone(),
                    motivo: "HDMI sem som — a analógica tem prioridade",
                    piso: m.volume() <= 0.001,
                };
            }
        }
    }
    Veredito::Nada
}

/// F12 (1.0-131) — O JUÍZO PURO DO FALLBACK ZERADO (a porta dos
/// testes): a prova do dump-130 — o `Default Configured Devices` do
/// WirePlumber nomeava o rádio Bluetooth desconectado
/// (`bluez_output.ED_25…`), o PipeWire derrubou o trono para a
/// analógica sozinho (SEM passar pelo `Trocar` da casa — o piso da voz
/// E140 só vestia em TROCA) e a analógica ficou `[vol: 0.00]`. Quando o
/// default MUDA de dono (o `dflt_antes` é outro — o rádio saiu, o boot
/// nasceu sem ele) e o sink que herdou o trono é analógico/fone com
/// volume no zero OU mudo, a casa veste o piso da voz: 40% + sem mudo.
/// Default IGUAL ao da rodada anterior = a mão do dono no volume é a
/// lei (nunca reerguer o zero que ELE escolheu a cada evento).
pub fn julga_piso_fallback(sinks: &[SinkData], dflt: &str, dflt_antes: Option<&str>) -> Veredito {
    if dflt.is_empty() || dflt_antes == Some(dflt) {
        return Veredito::Nada;
    }
    let Some(atual) = sinks.iter().find(|s| s.name == dflt) else {
        return Veredito::Nada;
    };
    if !matches!(classifica(atual), Classe::Ok | Classe::Target) {
        return Veredito::Nada;
    }
    if atual.volume() > 0.001 && !atual.mute {
        return Veredito::Nada;
    }
    Veredito::Trocar {
        sink: dflt.to_string(),
        descricao: atual.description.clone(),
        motivo: "o trono caiu numa saída zerada/muda — o piso da voz (F12)",
        piso: true,
    }
}

/// F12 — o default da ÚLTIMA rodada (a prova de que o trono TROCOU de
/// dono sem passar pela casa — o fallback do PipeWire quando o rádio
/// Bluetooth sai).
static DFLT_ANTES: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// E106/5a — O JUÍZO DO PÓS-SONO (puro — a porta dos testes). O relato do
/// rig: na volta da suspensão, com o fone Bluetooth morto no caminho, o
/// default PERMANECIA preso no HDMI mudo do monitor. A FOTO pré-sono manda
/// quando ainda vive; sem foto ou foto morta (o BT sumiu no sono), a LEI
/// decide — o julga com trigger "start" NUNCA deixa o HDMI do monitor no
/// trono sem a marca do dono (o caminho E140 de sempre).
pub fn julga_resume(sinks: &[SinkData], dflt: &str, pre: &str, hdmi_ok: bool) -> Veredito {
    if sinks.is_empty() {
        return Veredito::Nada;
    }
    // a foto ainda vive e REINA no trono: nada a fazer
    if !pre.is_empty() && pre == dflt && sinks.iter().any(|s| s.name == dflt) {
        return Veredito::Nada;
    }
    // a foto vive em OUTRO sink (o monitor roubou o trono no wake): ela
    // volta (E139 — o HDMI/DP do monitor não rouba o som pós-sono)
    if !pre.is_empty() && sinks.iter().any(|s| s.name == pre) {
        return Veredito::Trocar {
            sink: pre.to_string(),
            descricao: sinks
                .iter()
                .find(|s| s.name == pre)
                .map(|s| s.description.clone())
                .unwrap_or_else(|| pre.to_string()),
            motivo: "resume — o HDMI/DP do monitor não rouba o som pós-sono",
            piso: false,
        };
    }
    // sem foto (o sleep_save calado) ou foto MORTA (o fone BT desconectou
    // no sono): a LEI decide — o HDMI do monitor nunca PERMANECE no trono
    // mudo (o 'o resume decide pela lei' prometido pelo sleep_save sem
    // default vira FATO aqui)
    julga(sinks, dflt, &[], "start", hdmi_ok)
}

/// E106/5a — O JUÍZO DO AUTO_NULL PRESO (puro): o E132 reafirmava o
/// runtime CEGO — e quando o runtime caía no HDMI do monitor (o PipeWire
/// re-linka no wake sem o fone BT), reafirmar era GRAVAR o sequestro no
/// papel persistente do WirePlumber. A reafirmação agora OUVE a LEI: o
/// runtime HDMI sem a marca do dono cai no julga (E140 — a analógica
/// tem prioridade); o resto reafirma como sempre.
pub fn julga_autonull(sinks: &[SinkData], dflt: &str, hdmi_ok: bool) -> Veredito {
    let Some(atual) = sinks.iter().find(|s| s.name == dflt) else {
        return Veredito::Nada;
    };
    if classifica(atual) == Classe::Hdmi && !hdmi_ok {
        return julga(sinks, dflt, &[], "start", hdmi_ok);
    }
    Veredito::Reafirmar { sink: dflt.to_string() }
}

/// o juízo da PORTA (o jack com detecção): fone disponível → a porta
/// dele; fone saiu e a ativa era a dele → a 1ª disponível de caixa.
pub fn julga_porta(s: &SinkData) -> Option<Veredito> {
    if s.ports.is_empty() {
        return None;
    }
    let wire = |p: &SinkPorta| -> bool {
        let t = format!("{} {}", p.description, p.name).to_lowercase();
        t.contains("headphone") || t.contains("fone") || t.contains("headset")
    };
    let fones: Vec<&SinkPorta> = s.ports.iter().filter(|p| wire(p)).collect();
    if fones.is_empty() {
        return None;
    }
    let disp: Vec<&&SinkPorta> = fones.iter().filter(|p| p.availability.as_deref() == Some("yes")).collect();
    if let Some(pf) = disp.first() {
        if s.active_port.as_deref() != Some(pf.name.as_str()) {
            return Some(Veredito::Porta {
                sink: s.name.clone(),
                porta: pf.name.clone(),
                descricao: if pf.description.is_empty() { pf.name.clone() } else { pf.description.clone() },
            });
        }
    } else if s.active_port.as_deref().is_some_and(|p| !p.is_empty()) {
        let ativa_e_fone = s
            .ports
            .iter()
            .any(|p| Some(p.name.as_str()) == s.active_port.as_deref() && wire(p));
        if ativa_e_fone {
            // o fone saiu: volta para a 1ª porta disponível que NÃO é fio
            if let Some(outra) = s.ports.iter().find(|p| p.availability.as_deref() == Some("yes") && !wire(p)) {
                return Some(Veredito::Porta {
                    sink: s.name.clone(),
                    porta: outra.name.clone(),
                    descricao: if outra.description.is_empty() {
                        outra.name.clone()
                    } else {
                        outra.description.clone()
                    },
                });
            }
        }
    }
    None
}

// ── os PAPÉIS DA SESSÃO (os mesmos caminhos do Python — rig sem reinvenção)

pub fn known_path() -> PathBuf {
    crate::supervise::run_dir().join("audio-known")
}

pub fn presleep_path() -> PathBuf {
    crate::supervise::run_dir().join("audio-presleep")
}

/// o SNAPSHOT DE CONHECIDOS (E139 — a fronteira honesta: a mão do
/// dono nunca é pisada por um evento que só viu CHEGADA aparente).
pub fn carrega_conhecidos(p: &Path) -> Vec<String> {
    std::fs::read_to_string(p)
        .map(|t| {
            t.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

// ── F29 T6 (1.0-149) — O PLAY MULTI DA CASA (o sink combinado) ───────────
//
// A DIRETRIZ DO DONO: tocar em DUAS saídas ao MESMO tempo — fone +
// caixa, HDMI + analógica — sem trocar de fio. O mecanismo é o
// module-combine-sink do PipeWire (a porta pactl do pipewire-pulse):
// UM sink virtual (elite-play-multi) que copia o áudio para TODAS as
// saídas de HARDWARE presentes no gesto — veste como DEFAULT e TODO
// stream novo segue o default de sempre (zero movimentação por
// stream: o combine é um sink NORMAL no grafo do PipeWire).
//
// O CICLO:
//   ON  — guarda o default CORRENTE (a volta do off), carrega o
//         module-combine-sink com a lista de sinks de hardware VIVOS
//         (a classe alvo de sempre: analógica/HDMI/USB; o auto_null
//         e o próprio combine ficam FORA), veste o combine como
//         default e publica; sem DUAS saídas de verdade, o verbo
//         RECUSA com voz (uma saída só não é multi — o honesto é
//         negar, nunca fingir);
//   OFF — descarrega o módulo (o sink combinado morre com ele) e
//         restaura o default guardado (o roteamento inteligente da
//         casa segue dono da escolha de sempre).
//
// A CONFIANÇA: o id do módulo vive no AUDIO_LOG da casa (o papel de
// sempre — a recuperação de um crash consulta o pactl list-modules e
// ceifa o módulo órfão da sessão passada no arranque do daemon).

/// o nome do sink combinado da casa (o rótulo no grafo do PipeWire).
pub const NOME_COMBINE: &str = "elite-play-multi";

/// os sinks de HARDWARE vivos (o alvo do combine: analógica/HDMI/USB/BT
/// — o auto_null e o próprio combine ficam FORA da lista).
fn sinks_hardware(sinks: &[SinkData]) -> Vec<&SinkData> {
    sinks
        .iter()
        .filter(|s| s.name != NOME_COMBINE && s.name != "auto_null")
        .collect()
}

/// F29 — o VERBO ON (o fio do bus pede): carrega o combine e veste o
/// default. Devolve ok=se o multi vestiu (false = RECUSA nomeada: uma
/// saída só, pactl morto — o papel fala o porquê).
pub fn play_multi_on() -> bool {
    // o default CORRENTE é a volta do off (guardado no chão do runtime)
    let dflt = default_sink();
    let sinks = lista_sinks();
    let alvos = sinks_hardware(&sinks);
    if alvos.len() < 2 {
        log_audio(&format!(
            "PLAY MULTI recusado: {n} saída(s) de hardware no grafo (multi pede DUAS)",
            n = alvos.len()
        ));
        return false;
    }
    if dflt == NOME_COMBINE {
        // já vestido (idempotência de sempre): o eco re-publica
        return true;
    }
    // a lista de alvos no formato do module-combine-sink (sink=nome
    // por saída; o adaptador de era slave.sink NÃO é preciso no
    // PipeWire — a gramática nova é `sinks=` separado por vírgula)
    let lista: String = alvos.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(",");
    let Some(saida) = pactl(&[
        "load-module",
        "module-combine-sink",
        &format!("sink_name={NOME_COMBINE} sinks={lista}"),
    ]) else {
        log_audio("PLAY MULTI: o pactl load-module recusou (sem PipeWire? — honesto no papel)");
        return false;
    };
    let id_modulo = saida.trim().to_string();
    // o default veste o COMBINE (todo stream segue o default de sempre)
    // v176 — LC_ALL=C em TODA chamada pactl/wpctl: os subcomandos de TEXTO
    // formatam número pela locale (a vírgula decimal do pt_BR quebraria o
    // parse em outra era; o json é insensível, a blindagem é da casa)
    let ok = Command::new("pactl")
        .env("LC_ALL", "C")
        .args(["set-default-sink", NOME_COMBINE])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !ok {
        // o módulo nasceu mas o default não vestiu: o módulo cai NA HORA
        // (o combine sem default é um sink morto no grafo)
        let _ = Command::new("pactl")
            .env("LC_ALL", "C")
            .args(["unload-module", &id_modulo])
            .output();
        log_audio("PLAY MULTI: o set-default-sink recusou — o módulo caiu (o grafo segue limpo)");
        return false;
    }
    // o papel da volta: o default de antes + o id do módulo
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
    {
        let _ = elite_core::persist::write_atomic(
            &dir.join("elite/play-multi"),
            format!("{id_modulo}\n{dflt}\n").as_bytes(),
        );
    }
    log_audio(&format!(
        "PLAY MULTI vestiu → {NOME_COMBINE} ({lista}; o default de antes: {dflt})"
    ));
    nota("Play Multi ativo — o áudio sai em todas as saídas");
    true
}

/// F29 — o VERBO OFF: o módulo cai e o default de antes VOLTA.
pub fn play_multi_off() -> bool {
    // o papel da volta (id do módulo + default de antes)
    let papel = std::env::var("XDG_RUNTIME_DIR")
        .ok()
        .and_then(|dir| std::fs::read_to_string(std::path::Path::new(&dir).join("elite/play-multi")).ok());
    let (id_modulo, volta): (String, String) = match papel {
        Some(texto) => {
            let mut linhas = texto.lines();
            (
                linhas.next().unwrap_or_default().to_string(),
                linhas.next().unwrap_or_default().to_string(),
            )
        }
        None => (String::new(), String::new()),
    };
    // o módulo cai pelo ID do papel (ou pela varredura: o id de era
    // pode ter sido reciclado — o argumento do module-combine-sink
    // nomeia o réu na list-modules)
    let mut caiu = false;
    if !id_modulo.is_empty() {
        caiu = Command::new("pactl")
            .env("LC_ALL", "C")
            .args(["unload-module", &id_modulo])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
    }
    if !caiu {
        // a varredura honesta: ceifa o módulo do combine pelo nome
        if let Some(list) = pactl(&["list-modules", "short"]) {
            for linha in list.lines() {
                if linha.contains("module-combine-sink") && linha.contains(NOME_COMBINE) {
                    let Some(id) = linha.split_whitespace().next() else { continue };
                    caiu = Command::new("pactl")
                        .env("LC_ALL", "C")
                        .args(["unload-module", id])
                        .output()
                        .map(|o| o.status.success())
                        .unwrap_or(false)
                        || caiu;
                }
            }
        }
    }
    // o default de antes VOLTA (se ainda vive no grafo — a saída pode
    // ter morrido com o fone desligado; sem alvo, o roteamento
    // inteligente da casa decide no próximo evento)
    if !volta.is_empty() && volta != NOME_COMBINE {
        let sinks = lista_sinks();
        if sinks.iter().any(|s| s.name == volta) {
            let _ = Command::new("pactl")
                .env("LC_ALL", "C")
                .args(["set-default-sink", &volta])
                .output();
        }
    }
    // o papel da volta sai do chão (o estado novo é a verdade)
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
    {
        let _ = std::fs::remove_file(dir.join("elite/play-multi"));
    }
    log_audio("PLAY MULTI desligou (o módulo caiu; o default de antes voltou)");
    nota("Play Multi desligado — a saída única de sempre");
    caiu || id_modulo.is_empty() // sem módulo vivo: o off é idempotente
}

/// F29 — O ARRANQUE CEIFA O ÓRFÃO (o crash de era deixava o combine
/// no grafo com o papel perdido: o daemon novo acha o módulo pelo
/// NOME na list-modules e ceifa — o grafo da sessão nasce limpo).
pub fn play_multi_ceifa_orfao() {
    if let Some(list) = pactl(&["list-modules", "short"]) {
        for linha in list.lines() {
            if linha.contains("module-combine-sink") && linha.contains(NOME_COMBINE) {
                let Some(id) = linha.split_whitespace().next() else { continue };
                let _ = Command::new("pactl").env("LC_ALL", "C").args(["unload-module", id]).output();
                log_audio("PLAY MULTI: módulo órfão de sessão passada CEIFADO no arranque");
            }
        }
    }
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
    {
        let _ = std::fs::remove_file(dir.join("elite/play-multi"));
    }
}

pub fn grava_conhecidos(p: &Path, sinks: &[SinkData]) {
    let corpo: String = sinks.iter().map(|s| format!("{}\n", s.name)).collect();
    let _ = elite_core::persist::write_atomic(p, corpo.as_bytes());
}

// ── a EXECUÇÃO (o efeito raro por evento — o pactl é a porta CLI do PipeWire)

fn pactl(args: &[&str]) -> Option<String> {
    let saida = Command::new("pactl").env("LC_ALL", "C").args(args).output().ok()?;
    if !saida.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&saida.stdout).trim().to_string())
}

/// v176 — O PARSE COM VOZ (a lição do fechamento-175: o censo voltava
/// vazio CALADO — o `unwrap_or_default` de era engolia a causa exata e
/// o bus congelava no último snapshot sem NENHUMA linha no papel; o
/// erro do serde agora nasce no audio.log com a causa para a perícia).
fn sinks_do_json(json: &str) -> Vec<SinkData> {
    match serde_json::from_str(json) {
        Ok(v) => v,
        Err(e) => {
            log_audio(&format!(
                "pactl json: o parse RECUSOU ({e}) — o censo volta vazio e o ouvidor re-tenta no próximo evento do PipeWire (a causa exata no papel, nunca o silêncio de era — v176)"
            ));
            Vec::new()
        }
    }
}

pub fn lista_sinks() -> Vec<SinkData> {
    let Some(json) = pactl(&["-f", "json", "list", "sinks"]) else {
        return Vec::new();
    };
    sinks_do_json(&json)
}

pub fn default_sink() -> String {
    pactl(&["get-default-sink"]).unwrap_or_default()
}

fn foto_sinks_resume() -> (Vec<SinkData>, String) {
    let sinks = lista_sinks();
    let default = default_sink();
    (sinks, default)
}

/// E156 — o default SOURCE (a fonte de captação): o mesmo pactl, a porta
/// de entrada. Vazio = sem fonte viva (o honesto é o falso, nunca palpite).
pub fn default_source() -> String {
    pactl(&["get-default-source"]).unwrap_or_default()
}

/// E156 — O MUDO REAL DA FONTE (o microfone): a mesma tipagem serve (o
/// json das sources tem o MESMO shape dos sinks — name/mute/volume).
/// Chamado por EVENTO no publica_estado (debounced — fork eventual,
/// nunca residente): a telemetria deixa de cravar `false` no microfone
/// mudo do dono.
fn fonte_muda() -> bool {
    let nome = default_source();
    if nome.is_empty() {
        return false;
    }
    let Some(json) = pactl(&["-f", "json", "list", "sources"]) else {
        return false;
    };
    let fontes = sinks_do_json(&json);
    fontes.iter().find(|s| s.name == nome).map(|s| s.mute).unwrap_or(false)
}

/// E132 — o default CONFIGURADO do WirePlumber (o wpctl status fala;
/// 'auto_null' aqui = a doença mesmo com o runtime aparentando saúde).
pub fn configured_sink() -> String {
    let Ok(out) = Command::new("wpctl").env("LC_ALL", "C").arg("status").output() else {
        return String::new();
    };
    if !out.status.success() {
        return String::new();
    }
    let texto = String::from_utf8_lossy(&out.stdout);
    let Some(pos) = texto.find("Default Configured Devices:") else {
        return String::new();
    };
    let resto = &texto[pos..];
    let Some(linha) = resto.lines().find(|l| l.trim_start().starts_with("Audio/Sink")) else {
        return String::new();
    };
    // '0. alsa_output.pci-… (HD Audio…)' → o NOME do node
    let val = linha
        .split_once(':')
        .map(|(_, v)| v)
        .unwrap_or("")
        .trim()
        .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ');
    val.split('(').next().unwrap_or("").trim().to_string()
}

fn espera_audio() -> bool {
    for _ in 0..30 {
        if pactl(&["info"]).is_some() {
            return true;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    false
}

/// o papel do roteador (o ~/.cache/elite/audio.log, teto 256 KiB — o
/// mesmo contrato da casa desde o Python).
pub fn log_audio(msg: &str) {
    let dir = std::env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/root".into())).join(".cache")
        })
        .join("elite");
    let log = dir.join("audio.log");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(meta) = std::fs::metadata(&log) {
        if meta.len() > 262_144 {
            let _ = std::fs::write(&log, b"");
        }
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let _ = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&log)
        .and_then(|mut f| {
            use std::io::Write;
            f.write_all(format!("[{ts}] {msg}\n").as_bytes())
        });
}

fn nota(corpo: &str) {
    // BB-F15-08 (Frente 15 · 1.0-134) — A COVEIRA DA NOTA: o spawn sem
    // colheita de era deixava o notify-send morto como <defunct> pendurado
    // no daemon até o fim da sessão (a mesma lição E146/C da dock) — a
    // thread dedicada colhe o exit na hora da morte
    let corpo = corpo.to_string();
    let _ = std::thread::Builder::new().spawn(move || {
        if let Ok(mut filho) = Command::new("notify-send")
            .args(["-a", "Elite · Áudio", "-u", "low", "-t", "3000", "Áudio", &corpo])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            let _ = filho.wait();
        }
    });
}

/// v181/P4 — O NOME DE GENTE (a régua do `nome_curto` do elite-select,
/// palavra por palavra): a DESCRIÇÃO do sink vestida para a tela — o corte
/// no primeiro " (" / "," / " —" e o sufixo de PERFIL do PipeWire sai
/// ("Áudio interno Pro" → "Áudio interno" — o rótulo não mente o
/// dispositivo, v177); descrição vazia devolve o nome técnico (a boca
/// nunca inventa). Pura, testada — a nota da TROCA é a única boca.
pub fn nome_amigavel(descricao: &str, sink: &str) -> String {
    let mut d = descricao.trim();
    if d.is_empty() {
        return sink.to_string();
    }
    for sep in [" (", ",", " —"] {
        if let Some(i) = d.find(sep) {
            d = &d[..i];
        }
    }
    let d = d.trim();
    // o sufixo de PERFIL no fim: ' Pro' ou ' Pro N' (o número da saída)
    if let Some(p) = d.rfind(" Pro") {
        let cauda = &d[p + 4..];
        let cauda_de_perfil = cauda.is_empty()
            || (cauda.starts_with(' ') && cauda.len() > 1 && cauda[1..].bytes().all(|b| b.is_ascii_digit()));
        if cauda_de_perfil {
            return d[..p].trim().to_string();
        }
    }
    d.to_string()
}

/// APLICA um veredito (o pactl no caminho certo, o rc CHECADO — a
/// escola E33: log que anuncia sem conferir mente na falha).
pub fn aplica(v: &Veredito) -> bool {
    match v {
        Veredito::Nada => true,
        Veredito::Reafirmar { sink } => {
            let ok = Command::new("pactl")
                .env("LC_ALL", "C")
                .args(["set-default-sink", sink])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            if ok {
                log_audio(&format!("AUTO_NULL → configurado reafirmado: {sink}"));
            }
            ok
        }
        Veredito::Trocar { sink, descricao, motivo, piso } => {
            let ok = Command::new("pactl")
                .env("LC_ALL", "C")
                .args(["set-default-sink", sink])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            if !ok {
                log_audio(&format!("FALHA set-default-sink {sink} ({motivo})"));
                return false;
            }
            log_audio(&format!("TROCA ({motivo}) → {sink}"));
            // v181/P4 — O NOME DE GENTE NA TELA: o log forense fica com o
            // nome TÉCNICO de sempre; a NOTA veste a descrição curta de
            // gente (a MESMA régua do nome_curto do elite-select)
            nota(&format!("Saída: {}", nome_amigavel(descricao, sink)));
            if *piso {
                // E140 — O PISO DA VOZ: quem chega ao trono com zero
                // ganha 40% (nunca mais o 'vol: 0.00' mudo do dump)
                let ok = Command::new("pactl")
                    .env("LC_ALL", "C")
                    .args(["set-sink-volume", sink, "40%"])
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false);
                if ok {
                    log_audio(&format!("VOLUME 0 → 40% ({sink} — o piso da voz, E140)"));
                } else {
                    log_audio(&format!("FALHA set-sink-volume 40% {sink}"));
                }
                // F12 — o mudo sai junto do piso (a saída que herda o
                // trono zerada NUNCA fica muda: 'sem iniciar mutado/zerado')
                let ok = Command::new("pactl")
                    .env("LC_ALL", "C")
                    .args(["set-sink-mute", sink, "0"])
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false);
                if ok {
                    log_audio(&format!("MUDO → off ({sink} — o piso da voz, F12)"));
                }
            }
            true
        }
        Veredito::Porta { sink, porta, descricao } => {
            let ok = Command::new("pactl")
                .env("LC_ALL", "C")
                .args(["set-sink-port", sink, porta])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            if ok {
                log_audio(&format!("PORTA → {descricao} ({sink})"));
                nota(&format!("Fone: {descricao}"));
            } else {
                log_audio(&format!("FALHA set-sink-port {porta} @ {sink}"));
            }
            ok
        }
    }
}

// ═════════════════════════════════════════════════════════════════════════
// F35 (1.0-155) — O SEGUIDOR DE STREAMS ATIVOS (a forense de 1h30 do
// áudio: a ligação (WhatsApp Web, Discord, WebRTC) ficava PRESA na
// caixinha anterior quando o fone Bluetooth chegava — o PipeWire
// troca o default mas NÃO migra quem já toca; e a inversão: a chamada
// derrubava o fone para o perfil HFP). O daemon é o cérebro de áudio da
// casa e já roda a cada EVENTO: quando o @DEFAULT_SINK@ TROCA de dono,
// TODO sink-input ativo é movido para o novo trono (pactl move-sink-input
// — a ligação em andamento migra SEM interromper). O @DEFAULT_SOURCE@ NUNCA
// é tocado: o microfone de mesa é do dono (a chave da forense — o
// autoswitch-to-headset-profile morre no wireplumber.conf da casa).
// ═════════════════════════════════════════════════════════════════════════

/// UM sink-input do pactl json (o que o seguidor precisa: o índice é a
/// chave do move, o sink é o trono de hoje).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SinkInputData {
    #[serde(default)]
    pub index: u32,
    #[serde(default)]
    pub sink: u32,
}

/// F35 — O SEGUIDOR DECIDE? (puro — a porta dos testes): só na TROCA de
/// dono do trono (o `antes` é o default da rodada anterior; vazio é o
/// arranque do daemon — ninguém migra no boot: a mesa do dono segue
/// como ela acordou); o novo default tem de ser um sink REAL da lista
/// (o auto_null e o boneco nunca recebem streams — o trono falso é o
/// caso que o julga_autonull já trata) e devolve o par (índice, nome)
/// do destino.
pub fn seguidor_decide(dflt: &str, antes: &str, sinks: &[SinkData]) -> Option<(u32, String)> {
    if antes.is_empty() || dflt.is_empty() || dflt == antes || e_boneco(dflt) {
        return None;
    }
    sinks
        .iter()
        .find(|s| s.name == dflt)
        .map(|s| (s.index, s.name.clone()))
}

/// F35 — QUAIS inputs mudam de trono? (puro): todo sink-input que NÃO
/// está no destino — quem já toca nele fica (o move à toa é um clique
/// audível de silêncio; a idempotência é a lei).
pub fn inputs_a_mover(inputs: &[SinkInputData], destino: u32) -> Vec<u32> {
    inputs
        .iter()
        .filter(|i| i.sink != destino)
        .map(|i| i.index)
        .collect()
}

/// v170.3 — O DESTINO VIVO NA HORA DO MOVE (puro — a porta dos testes):
/// o seguidor decidiu com a FOTO da rodada; entre a foto e o gesto o
/// sink pode MORRER (o fone saiu, o rádio caiu — o race do move-sink-input
/// do relato). O destino só veste se a lista ATUAL ainda o tem VIVO e
/// ele NÃO é boneco (o auto_null reciclado nunca recebe streams).
pub fn destino_vivo(nome: &str, sinks: &[SinkData]) -> bool {
    !e_boneco(nome) && sinks.iter().any(|s| s.name == nome)
}

/// F35 — O EFEITO: move cada input ao destino pelo NOME do sink (o
/// destino é conferido na hora do move — nunca um índice reciclado).
/// Devolve quantos migraram (0 é o silêncio honesto: nada rodava ou o
/// pactl recusou — o log nomeia). A stream que FECHOU entre a listagem
/// e o move é recusa do pactl contada como silêncio (a elegância de
/// sempre: rc != 0 de um input morto não é erro da casa).
pub fn segue_streams(para: &str, indices: &[u32]) -> usize {
    let mut movidos = 0usize;
    for idx in indices {
        let ok = Command::new("pactl")
            .env("LC_ALL", "C")
            .arg("move-sink-input")
            .arg(idx.to_string())
            .arg(para)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|st| st.success())
            .unwrap_or(false);
        if ok {
            movidos += 1;
        }
    }
    movidos
}

/// F35 — A LISTA dos sink-inputs (o json do pactl; vazio quando o
/// PipeWire ainda não entrega — a queda honesta de sempre).
pub fn lista_sink_inputs() -> Vec<SinkInputData> {
    let Some(json) = pactl(&["-f", "json", "list", "sink-inputs"]) else {
        return Vec::new();
    };
    match serde_json::from_str(&json) {
        Ok(v) => v,
        Err(e) => {
            log_audio(&format!(
                "pactl json (sink-inputs): o parse RECUSOU ({e}) — o seguidor F35 fica em silêncio nesta rodada (v176)"
            ));
            Vec::new()
        }
    }
}

/// A RODADA COMPLETA: avalia, aplica, grava conhecidos e PUBLICA o
/// AudioState no bus (o estado vivo da casa 2.0).
pub fn rodada(trigger: &str) {
    if !espera_audio() {
        return;
    }
    let sinks = lista_sinks();
    if sinks.is_empty() {
        return;
    }
    let dflt = default_sink();
    // 1.0-122 F3 (A-5) — A JANELA DA NEGOCIAÇÃO BLUETOOTH: quando o
    // default que SUMIU é um sink do rádio, a reconexão negocia o
    // perfil (A2DP/HSP) por segundos e DEVOLVE o sink ao ar; saltar o
    // trono para o HDMI/analógica no meio da negociação é o THRASH do
    // audio.log (sumiu → HDMI → 'HDMI sem som' → bluez, tudo no MESMO
    // segundo — a foto do dump-121). Dentro da janela a LEI ESPERA:
    // publica o estado honesto e agenda o re-juízo de fim de janela
    // (thread one-shot NASCIDA pelo evento — zero polling, zero CPU em
    // repouso); o sink que volta (ou o fim da janela) reencontra a LEI
    // de sempre. O `grava_conhecidos` NÃO roda na janela (o prev segue
    // com o nome do rádio — o BT que volta NÃO é 'chegado', é o DONO
    // de sempre voltando ao trono que já é dele).
    let agora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let sumiu_bt = !dflt.is_empty()
        && e_bluetooth(&dflt)
        && !sinks.iter().any(|s| s.name == dflt);
    {
        let mut bt = BT_SUMIU_EM.lock().unwrap_or_else(|e| e.into_inner());
        if sumiu_bt {
            if bt.is_none() {
                *bt = Some(agora);
                log_audio(&format!(
                    "JANELA BT: {dflt} sumiu — a negociação do perfil tem até {JANELA_NEGOCIACAO_BT}s (o trono NÃO salta pro HDMI no meio — A-5 F3)"
                ));
            }
            if let Some(inicio) = *bt {
                if janela_negociacao_bt(agora.saturating_sub(inicio)) {
                    drop(bt);
                    publica_estado(&sinks, &dflt);
                    agenda_revalidacao_bt();
                    return;
                }
            }
            // expirou: a LEI de sempre (o rádio não voltou — o trono
            // segue para o melhor remanescente como sempre seguiu)
            *bt = None;
        } else if bt.is_some() {
            // voltou (ou o default trocou de dono): a janela fecha
            *bt = None;
        }
    }
    // E132 — o auto_null PRESO: runtime OU configurado em auto_null com
    // placa viva = a escolha persistente não existe; reafirma o runtime
    let conf = configured_sink();
    let conf_ruim = dflt.starts_with("auto_null") || conf == "auto_null";
    let hdmi_ok = marcador_hdmi_ok().exists();
    if conf_ruim && !dflt.is_empty() && !dflt.starts_with("auto_null") {
        // E106/5a — o reafirmar OUVE A LEI: o runtime caído no HDMI do
        // monitor (o PipeWire re-linka no wake sem o fone BT) NÃO é
        // reafirmado — reafirmar seria cravar o sequestro no papel
        // persistente do WirePlumber; o julga E140 entrega o trono à
        // analógica primeiro
        aplica(&julga_autonull(&sinks, &dflt, hdmi_ok));
    } else {
        let prev = carrega_conhecidos(&known_path());
        let veredito = julga(&sinks, &dflt, &prev, trigger, hdmi_ok);
        aplica(&veredito);
        // F12 — O FALLBACK ZERADO: o trono trocou de dono SEM a casa
        // (o rádio saiu e o PipeWire caiu na analógica) e quem herdou
        // está no zero/mudo → o piso da voz (só na troca de dono)
        if matches!(veredito, Veredito::Nada) {
            let antes = DFLT_ANTES.lock().map(|g| g.clone()).unwrap_or_default();
            aplica(&julga_piso_fallback(&sinks, &dflt, Some(antes.as_str())));
        }
    }
    // F35 — O SEGUIDOR DE STREAMS: o trono TROCOU de dono nesta rodada
    // (pela mão do daemon, do elite-select audio-out, do fone Bluetooth
    // que chegou ou do cabo P2 que entrou) — quem já toca segue para o
    // novo default SEM interromper; a fonte (o microfone de mesa) NUNCA
    // é tocada (o @DEFAULT_SOURCE@ não entra nesta história).
    {
        let antes = DFLT_ANTES.lock().map(|g| g.clone()).unwrap_or_default();
        if let Some((idx, nome)) = seguidor_decide(&dflt, &antes, &sinks) {
            // v170.3 — A PROVA DO DESTINO NA HORA DO GESTO: a foto da
            // rodada pode ter envelhecido entre a decisão e o move (o
            // race do relato: o fone saiu no meio) — a lista é
            // RE-CONSULTADA e o destino morto encerra o gesto com voz.
            let sinks_agora = lista_sinks();
            if destino_vivo(&nome, &sinks_agora) {
                let a_mover = inputs_a_mover(&lista_sink_inputs(), idx);
                if !a_mover.is_empty() {
                    let mut n = segue_streams(&nome, &a_mover);
                    // v170.6 — O RETRY CURTO DO SINK SUBINDO (a evidência
                    // do dump 170.4: "nenhum dos 1 input(s) moveu para
                    // bluez_output..." com o fone CHEGANDO — o sink já
                    // está na lista mas o card ainda negocia o perfil e
                    // o move-sink-input do pactl recusa no primeiro
                    // instante). Duas tentativas de 600ms com a lista
                    // re-consultada — o teto é de 1,2s, o laço é finito
                    // e o log nomeia o réu em TODAS as saídas.
                    if n == 0 {
                        for _ in 0..2 {
                            std::thread::sleep(Duration::from_millis(600));
                            let sinks_retry = lista_sinks();
                            if !destino_vivo(&nome, &sinks_retry) {
                                break; // o destino morreu no meio do retry
                            }
                            let ainda = inputs_a_mover(&lista_sink_inputs(), idx);
                            if ainda.is_empty() {
                                break; // já migrou (ou fechou) — nada a mover
                            }
                            n = segue_streams(&nome, &ainda);
                            if n > 0 {
                                break;
                            }
                        }
                    }
                    if n > 0 {
                        log_audio(&format!(
                            "SEGUIDOR F35: {n} stream(s) ativa(s) migraram para {nome} (o trono trocou de dono — a ligação em andamento segue)"
                        ));
                    } else {
                        log_audio(&format!("SEGUIDOR F35: nenhum dos {} input(s) moveu para {nome} (o pactl recusou — stream fechada no meio do gesto ou réu nomeado)", a_mover.len()));
                    }
                }
            } else {
                log_audio(&format!(
                    "SEGUIDOR F35: o destino {nome} MORREU entre a foto e o gesto — nada se moveu (a stream segue no trono velho vivo)"
                ));
            }
        }
    }
    if let Ok(mut g) = DFLT_ANTES.lock() {
        *g = dflt.clone();
    }
    grava_conhecidos(&known_path(), &sinks);
    publica_estado(&sinks, &default_sink());
}

/// 1.0-122 F3 (A-5) — a duração da janela de negociação Bluetooth (a
/// reconexão de perfil do bluez devolve o sink em ~1–3s; 8s é o teto
/// honesto — o rádio que não volta cede o trono à LEI de sempre).
pub const JANELA_NEGOCIACAO_BT: u64 = 8;

/// 1.0-122 F3 (A-5) — o nome é de sink Bluetooth? (bluez_output.* — o
/// PipeWire nomeia o rádio assim; o sink SUMIU, só o NOME restou para
/// julgar). Puro — a porta dos testes.
pub fn e_bluetooth(nome: &str) -> bool {
    nome.starts_with("bluez_output")
}

/// 1.0-122 F3 (A-5) — a janela AINDA vale? (decorridos < teto). Puro —
/// a porta dos testes.
pub fn janela_negociacao_bt(decorridos_s: u64) -> bool {
    decorridos_s < JANELA_NEGOCIACAO_BT
}

/// A-5 — o relógio da janela (o SEGUNDO em que o rádio sumiu; None =
/// janela fechada). Aberto pelo EVENTO da queda, fechado pelo retorno.
static BT_SUMIU_EM: std::sync::Mutex<Option<u64>> = std::sync::Mutex::new(None);

/// A-5 — o despertador de fim de janela já está no ar? (evita empilhar
/// threads one-shot na enxurrada de eventos da negociação)
static BT_REAGENDADA: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// A-5 — o DESPERTADOR de fim de janela: a thread one-shot dorme o teto
/// mais 1s e re-julga (o rádio que nunca voltou cede o trono à LEI — sem
/// este despertador a ausência de eventos deixaria o default apontando
/// um sink morto). Nasce do EVENTO, morre no disparo: zero polling.
fn agenda_revalidacao_bt() {
    if BT_REAGENDADA.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return; // o despertador já está no ar
    }
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(JANELA_NEGOCIACAO_BT + 1));
        BT_REAGENDADA.store(false, std::sync::atomic::Ordering::SeqCst);
        if !crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
            rodada("janela-bt");
        }
    });
}

/// publica o AudioState no bus (o daemon é a fonte única do estado).
/// E156 — o MUDO REAL: sink e fonte vestem o `mute` do pactl (o `false`
/// cravado de era morreu — o dump para de jurar "nunca mudo" num trono
/// mudo; a perícia de um "sem som" passa a ver o mudo no papel).
/// 1.0-110 T1 — o ÚLTIMO publicado fica GUARDADO (a mesma escola do
/// bluetooth::BT: o snapshot de boas-vindas veste o áudio no frame 0
/// do cliente — a barra sem belts só acorda por push e o frame 0 é o
/// fio).
pub fn publica_estado(sinks: &[SinkData], dflt: &str) {
    let atual = sinks.iter().find(|s| s.name == dflt);
    // E195 T5 — O VOLUME REAL PELO WPCTL (a evidência da linha 241 do
    // dump: 'saída … (255 · analógica prioritária)' — o parser do pactl
    // mastiga DOIS formatos (0..1 float OU "NN%" string) e o de era
    // MULTIPLICAVA por 100 os DOIS: o formato em % virava 255 na
    // saturação do u8; o wpctl get-volume é a FONTE ÚNICA de verdade do
    // WirePlumber (0..1.5), lida AQUI no publish — o USB SUSPENDED não
    // engana (o wpctl responde com o node vivo) e o boot já veste o
    // percentual certo. A queda honesta: o parser normalizado do pactl
    // (percent() — 0..1 vira %, NN% fica NN).
    let (vol_wpctl, mudo_wpctl) = if atual.is_some() {
        foto_wpctl("@DEFAULT_AUDIO_SINK@").unwrap_or((f64::NAN, false))
    } else {
        (f64::NAN, false)
    };
    let sink_vol = if vol_wpctl.is_finite() {
        (vol_wpctl.clamp(0.0, 1.5) * 100.0).round() as u8
    } else {
        atual.map(|s| percent(s.volume()).round() as u8).unwrap_or(0)
    };
    let sink_mudo = if vol_wpctl.is_finite() {
        mudo_wpctl
    } else {
        atual.map(|s| s.mute).unwrap_or(false)
    };
    // E195 T5 — o MICROFONE com volume (a barra exibe '<Microfone> ·
    // <XX>%': o wpctl do DEFAULT_AUDIO_SOURCE na MESMA foto; sem foto,
    // o mudo do pactl de sempre)
    let (fonte_vol, fonte_mudo) = match foto_wpctl("@DEFAULT_AUDIO_SOURCE@") {
        Some((v, m)) => ((v.clamp(0.0, 1.5) * 100.0).round() as u8, m),
        None => (0, fonte_muda()),
    };
    let estado = elite_core::AudioState {
        sink_volume: sink_vol,
        sink_muted: sink_mudo,
        source_muted: fonte_mudo,
        source_volume: fonte_vol,
        sink_name: atual.map(|s| s.description.clone()).filter(|d| !d.is_empty()),
        // A-5 — o rótulo do fio é só do fio (Target/Ok); o rádio veste
        // o rótulo próprio e o HDMI nenhum — o '!= Hdmi' de era dava
        // "analógica prioritária" ao fone BT do dump-121
        analog_preferred: atual.map(|s| classe_analogica(classifica(s))).unwrap_or(false),
        sink_bluetooth: atual.map(|s| classifica(s) == Classe::Bluetooth).unwrap_or(false),
        // F29 T6 — o PLAY MULTI no fio: o sink combinado é o default?
        play_multi: dflt == NOME_COMBINE,
    };
    *AUDIO.lock().unwrap_or_else(|e| e.into_inner()) = Some(estado.clone());
    crate::nucleo::pub_bus(&elite_core::BusMsg::Audio(estado));
}

/// E195 T5 — A FOTO WPCTL do alvo (0..1.5 + `[MUTED]`): o
/// `wpctl get-volume @DEFAULT_AUDIO_SINK@` responde 'Volume: 0.45' ou
/// 'Volume: 0.45 `[MUTED]`' — o parse casa o primeiro número e a marca;
/// None honesto em qualquer falha (sem wpctl/sem node — a queda veste
/// o pactl normalizado).
fn foto_wpctl(alvo: &str) -> Option<(f64, bool)> {
    let out = Command::new("wpctl")
        .env("LC_ALL", "C")
        .arg("get-volume")
        .arg(alvo)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let texto = String::from_utf8_lossy(&out.stdout);
    let mudo = texto.contains("[MUTED]");
    let vol = texto
        .split_whitespace()
        .find_map(|tok| tok.parse::<f64>().ok())?;
    Some((vol, mudo))
}

/// E195 T5 — o PARSER NORMALIZADO da fração (a belt da queda: com a
/// gramática única do f64_da_value o campo é SEMPRE fração 0..1.5+ — o
/// percent é o *100 de sempre, o clamp da publicação segura o teto).
fn percent(v: f64) -> f64 {
    v * 100.0
}

/// 1.0-110 T1 — o estado vivo para o snapshot de boas-vindas (None =
/// o pactl nunca falou — sem snapshot, sem mentira).
static AUDIO: std::sync::Mutex<Option<elite_core::AudioState>> =
    std::sync::Mutex::new(None);

/// o estado publicado (None = áudio ainda não censoado).
pub fn estado() -> Option<elite_core::AudioState> {
    AUDIO.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// F29 T6 — O RE-SNAPSHOT NA HORA (o verbo PlayMulti veste/cai e o
/// fio publica a verdade NO MESMO gesto — sem esperar o evento do
/// pactl subscribe; o censo lê os sinks VIVOS e o default NOVO).
pub fn republica_estado() {
    let sinks = lista_sinks();
    let dflt = default_sink();
    publica_estado(&sinks, &dflt);
}

/// E139 — a FOTO PRÉ-SONO (o PrepareForSleep(true) chama ANTES do
/// freeze: o pactl responde em ms quando o PipeWire vive).
/// F17 (1.0-136) — A FOTO É ÚNICA POR SONO (a evidência do
/// dump-total-135: cada sleep-save/resume DUPLICADO no mesmo
/// epoch — o `idle::suspende` fotografa ANTES de chamar o
/// login1.Manager.Suspend e o PrepareForSleep(true) do
/// thread_wakeguard chega LOGO ATRÁS re-fotografando o mesmo
/// instante — a dupla de era era o eco do MESMO sono, com o
/// craft-lock --if-needed nascendo duas vezes na mesma janela).
/// A janela de 3s colhe UMA foto por mergulho: a segunda chamada
/// da janela é silêncio (a foto já está no chão — idempotente por
/// construção).
pub fn sleep_save() {
    {
        static ULTIMA_FOTO: std::sync::Mutex<Option<std::time::Instant>> =
            std::sync::Mutex::new(None);
        let mut ultima = ULTIMA_FOTO.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = *ultima {
            if t.elapsed() < std::time::Duration::from_secs(3) {
                return; // o eco do MESMO sono (suspende + PrepareForSleep)
            }
        }
        *ultima = Some(std::time::Instant::now());
    }
    let d = default_sink();
    if d.is_empty() {
        log_audio("sleep-save: sem default vivo — o resume decide pela lei");
        return;
    }
    let _ = elite_core::persist::write_atomic(&presleep_path(), format!("{d}\n").as_bytes());
    log_audio(&format!("sleep-save: default pré-sono = {d}"));
}

/// E139 — o PÓS-SONO ANTI-SEQUESTRO: o default de antes volta se
/// ainda existe; o que se foi cai na LEI (HDMI por último, nunca o
/// sequestrador do monitor). E106/5a — o juízo é PURO (julga_resume — a
/// porta dos testes): sem foto ou foto morta (o fone BT desconectou no
/// sono), a LEI decide na hora — o HDMI do monitor nunca PERMANECE no
/// trono mudo do wake.
pub fn resume() {
    if !espera_audio() {
        // v170.5 — O SILENCIO DE ERA NOMEADO (o dump 170.4: o audio.log
        // gravou o sleep-save às 19:27 e NENHUMA linha de resume depois —
        // o pactl não respondeu dentro da espera de 60s e o return calado
        // deixou a perícia cega; o veredito agora nasce no papel)
        log_audio("resume: o pactl não respondeu em 60s de espera — nada julgado (o PipeWire acordou mudo ou a espera venceu; o réu fica nomeado nesta linha)");
        return;
    }
    let pre = std::fs::read_to_string(presleep_path())
        .map(|t| t.trim().to_string())
        .unwrap_or_default();
    // v171 — O BACKOFF FINITO DE 15s (PipeWire pode subir depois do
    // daemon; cada tentativa fotografa sinks e default na mesma rodada).
    let (mut sinks, mut cur) = foto_sinks_resume();
    for espera in [1, 2, 4, 8] {
        if !sinks.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_secs(espera));
        (sinks, cur) = foto_sinks_resume();
    }
    if sinks.is_empty() {
        log_audio("resume: zero sinks no pactl após 15s de backoff — estado limpo publicado; o subscribe mantém o censo inicial em cada reconexão");
        publica_estado(&[], "");
        return;
    }
    let hdmi_ok = marcador_hdmi_ok().exists();
    let v = julga_resume(&sinks, &cur, &pre, hdmi_ok);
    match &v {
        Veredito::Nada => {
            log_audio(&format!(
                "resume: default intacto ({})",
                if cur.is_empty() { "?" } else { &cur }
            ));
        }
        _ => {
            let _ = aplica(&v);
        }
    }
    grava_conhecidos(&known_path(), &sinks);
    publica_estado(&sinks, &default_sink());
}

/// O OUVIDOR: `pactl subscribe` (a fila de eventos do PipeWire — a
/// enxurrada do plug assenta 400ms antes da rodada; subscribe morto =
/// respawn com teto de 5s). Morre com o STOP do daemon.
///
/// v175 — O PID NASCE NO PAPEL (a perícia do dump-174 §16: o restart
/// do daemon deixava o filho `pactl subscribe` VIVO no cgroup da unit —
/// o STOP só era conferido DENTRO da leitura bloqueada do fio e ela
/// nunca acordava sem evento do PipeWire; o systemd nomeava o
/// 'Found left-over process (pactl) in control group' e o colhia no
/// SIGKILL. O `encerra()` da saída limpa o mata pelo comm do /proc — a
/// MESMA gramática v165 do wl-paste: o PID reciclado é inocente).
static SUBSCRIBE_PID: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// v175 — O ENCERRAMENTO LIMPO DO OUVIDOR DE ÁUDIO (o caminho limpo do
/// supervisor e o fim_da_sessão chamam AQUI: o SIGTERM só veste quando
/// o comm do /proc é pactl de verdade — a prova antes do sinal, a
/// escola da casa de sempre). A morte do filho desbloqueia a leitura
/// da thread (EOF no fio) e o STOP do laço colhe o resto.
pub fn encerra() {
    let pid = SUBSCRIBE_PID.load(std::sync::atomic::Ordering::Relaxed);
    if pid <= 0 {
        return;
    }
    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .unwrap_or_default()
        .trim()
        .to_string();
    if comm == "pactl" {
        unsafe { libc::kill(pid, libc::SIGTERM) };
        log_audio("subscribe: o ouvidor pactl encerrou com a sessão (o left-over de era no cgroup morre aqui — v175)");
    }
    SUBSCRIBE_PID.store(0, std::sync::atomic::Ordering::Relaxed);
}

pub fn thread_subscribe() {
    loop {
        if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let Ok(mut filho) = Command::new("pactl")
            .env("LC_ALL", "C")
            .arg("subscribe")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .stdin(Stdio::null())
            .spawn()
        else {
            std::thread::sleep(Duration::from_secs(5));
            continue;
        };
        // v175 — o PID no papel ANTES da leitura bloquear (o encerra()
        // da saída limpa o alcança mesmo sem evento do PipeWire)
        SUBSCRIBE_PID.store(filho.id() as i32, std::sync::atomic::Ordering::Relaxed);
        let Some(out) = filho.stdout.take() else {
            std::thread::sleep(Duration::from_secs(5));
            continue;
        };
        rodada("subscribe");
        let leitor = BufReader::new(out);
        let mut ultimo = std::time::Instant::now() - Duration::from_secs(10);
        for linha in leitor.lines() {
            if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                let _ = unsafe { libc::kill(filho.id() as i32, libc::SIGTERM) };
                return;
            }
            let Ok(l) = linha else { break };
            let low = l.to_lowercase();
            if !low.contains("sink") && !low.contains("card") && !low.contains("server") {
                continue;
            }
            // debounce: a enxurrada do plug assenta primeiro
            if ultimo.elapsed() < Duration::from_millis(400) {
                std::thread::sleep(Duration::from_millis(400));
            }
            ultimo = std::time::Instant::now();
            rodada("event");
        }
        // o subscribe morreu (pipewire reiniciou) — BB-F15-08: o filho é
        // COLHIDO ANTES do renascer (o handle de era era largado sem wait
        // e cada restart do pipewire deixava um pactl <defunct> pendurado
        // no daemon até o fim da sessão); v175: a vaga do PID no papel
        // também sai (o encerra() nunca mira um PID já morto)
        SUBSCRIBE_PID.store(0, std::sync::atomic::Ordering::Relaxed);
        let _ = filho.wait();
        // respira e recomeça
        std::thread::sleep(Duration::from_secs(2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f17_o_boneco_nunca_e_destino_da_troca() {
        // A PROVA DO DUMP-135: `FALHA set-default-sink auto_null (saída
        // sumiu)` em TODA largada — o PipeWire subindo devolve SÓ o
        // boneco e a eleição de era o coroava "melhor remanescente"
        // (rank Ok acima do HDMI!); a corrida do pactl com a placa
        // nascendo embaixo era a linha sistemática de FALHA
        assert!(e_boneco("auto_null"));
        assert!(e_boneco("auto_null.2"));
        assert!(!e_boneco("alsa_output.pci-0000_0c_00_4.analog-stereo"));
        assert!(!e_boneco("bluez_output.ED_25_F0_0E_B7_A4.1"));

        // a largada de era: o default REAL sumiu, só o boneco em cena →
        // NADA (o boneco nunca é destino; o evento do runtime decide)
        let boneco = sink("auto_null", "Saída de falsa", "", "", "", 0.8);
        let v = julga(std::slice::from_ref(&boneco), "alsa_output.pci-0000_0c_00_4.analog-stereo", &[], "start", false);
        assert!(matches!(v, Veredito::Nada), "só o boneco em cena: o veredito é Nada — nunca uma Trocar para auto_null");

        // a escolhe não devolve o boneco NEM misturado com reais
        let caixa = sink("alsa_output.pci-0000_0c_00_4.analog-stereo", "ALC897 Analog", "", "", "", 0.5);
        let lista = [boneco, caixa.clone()];
        let escolhido = escolhe(&lista);
        assert!(escolhido.is_some_and(|s| s.name == caixa.name), "com candidatos reais o boneco nem concorre");

        // e o boneco SOZINHO não é candidato
        assert!(escolhe(&[sink("auto_null", "Dummy Output", "", "", "", 0.8)]).is_none());
    }

    #[test]
    fn f12_o_fallback_zerado_do_bluetooth_ganha_o_piso_da_voz() {
        // A PROVA DO DUMP-130: o configured nomeava o rádio desconectado, o
        // PipeWire caiu na analógica SOZINHO e ela estava [vol: 0.00]
        let caixa = sink("alsa_output.pci-0000_0c_00_4.analog-stereo", "ALC897 Analog", "", "", "", 0.0);
        let mut caixa_muda = sink("alsa_output.pci-0000_0c_00_4.analog-stereo", "ALC897 Analog", "", "", "", 0.7);
        caixa_muda.mute = true;
        let radio = "bluez_output.ED_25_F0_0E_B7_A4.1";
        // o trono TROCOU de dono (o rádio era o default antes) e a analógica
        // está no zero → o piso da voz
        let v = julga_piso_fallback(std::slice::from_ref(&caixa), &caixa.name, Some(radio));
        assert!(matches!(v, Veredito::Trocar { ref sink, piso: true, .. } if sink == &caixa.name), "a analógica zerada que herda o trono ganha 40%");
        // muda (volume alto, mute true) idem
        assert!(matches!(julga_piso_fallback(std::slice::from_ref(&caixa_muda), &caixa_muda.name, Some(radio)), Veredito::Trocar { piso: true, .. }));
        // o default NÃO trocou de dono: a mão do dono no zero é a lei
        assert!(matches!(julga_piso_fallback(std::slice::from_ref(&caixa), &caixa.name, Some(caixa.name.as_str())), Veredito::Nada));
        // com volume de verdade: nada a fazer
        let caixa_ok = sink("alsa_output.pci-0000_0c_00_4.analog-stereo", "ALC897 Analog", "", "", "", 0.55);
        assert!(matches!(julga_piso_fallback(std::slice::from_ref(&caixa_ok), &caixa_ok.name, Some(radio)), Veredito::Nada));
        // sem default ou default desconhecido: nada
        assert!(matches!(julga_piso_fallback(std::slice::from_ref(&caixa_ok), "", Some(radio)), Veredito::Nada));
        assert!(matches!(julga_piso_fallback(std::slice::from_ref(&caixa_ok), "auto_null", Some(radio)), Veredito::Nada));
        // o HDMI zerado que herda o trono NÃO é a casa do piso (a LEI E140
        // o cede à analógica antes — o piso é da analógica/fone)
        let hdmi = sink("alsa_output.pci-0000_0a_00_1.hdmi-stereo", "Navi HDMI", "", "", "", 0.0);
        assert!(matches!(julga_piso_fallback(std::slice::from_ref(&hdmi), &hdmi.name, Some(radio)), Veredito::Nada));
    }

    fn sink(nome: &str, desc: &str, ff: &str, bus: &str, prof: &str, vol: f64) -> SinkData {
        let mut props = std::collections::HashMap::new();
        props.insert("device.form_factor".to_string(), ff.to_string());
        props.insert("device.bus".to_string(), bus.to_string());
        props.insert("device.profile.name".to_string(), prof.to_string());
        SinkData {
            index: 0,
            name: nome.to_string(),
            description: desc.to_string(),
            active_port: None,
            mute: false,
            volume: Some(vmap_front_left(vol)),
            ports: vec![],
            properties: props,
        }
    }

    /// o mapa de canais de teste (o front-left do estéreo de sempre)
    fn vmap_front_left(vol: f64) -> VolumeMap {
        VolumeMap {
            canais: [("front-left".to_string(), VolCanal { value: vol })]
                .into_iter()
                .collect(),
        }
    }

    fn porta(nome: &str, desc: &str, avail: &str) -> SinkPorta {
        SinkPorta {
            name: nome.to_string(),
            description: desc.to_string(),
            availability: if avail.is_empty() { None } else { Some(avail.to_string()) },
        }
    }

    #[test]
    fn as_quatro_classes_da_casa() {
        // a analógica Starship/Matisse do dono é OK
        let st = sink(
            "alsa_output.pci-0000_14_0",
            "Starship/Matisse HD Audio Controller",
            "internal",
            "pci",
            "analog-stereo",
            0.4,
        );
        assert_eq!(classifica(&st), Classe::Ok);
        // o HDMI da Navi sem alto-falante é a última da fila
        let hdmi = sink(
            "alsa_output.pci-0000_0c_0.3",
            "Navi 31 HDMI/DP Audio Controller",
            "hdmi",
            "pci",
            "hdmi-stereo",
            0.6,
        );
        assert_eq!(classifica(&hdmi), Classe::Hdmi);
        // o microfone fantasma é PROIBIDO (a marca E a palavra genérica)
        let bad = sink("alsa_input.usb-fifine", "Fifine Microphone Estéreo analógico", "microphone", "usb", "analog-stereo", 0.5);
        assert_eq!(classifica(&bad), Classe::Bad);
        let bad2 = sink("x", "USB Microphone", "", "usb", "", 0.5);
        assert_eq!(classifica(&bad2), Classe::Bad);
        // E190 T4 — O SINK FALSO DE SAÍDA DO FIFINE AM8 DO RIG: o
        // PipeWire lista o mic USB como SAÍDA — o nome inteiro
        // 'alsa_output.usb-MV-SILICON_fifine_Microphone' (a marca, o
        // chip E o modelo: a família inteira nunca é saída da casa)
        let am8 = sink(
            "alsa_output.usb-MV-SILICON_fifine_Microphone",
            "Fifine AM8 Analog Stereo",
            "",
            "usb",
            "analog-stereo",
            0.5,
        );
        assert_eq!(classifica(&am8), Classe::Bad);
        // e o chip sozinho idem (a geração nova sem a marca no desc)
        let mvs = sink("alsa_output.usb-MV-SILICON_Microphone", "AM8 Analog Stereo", "", "usb", "", 0.5);
        assert_eq!(classifica(&mvs), Classe::Bad);
        // 1.0-122 F3 (A-5) — o fone BT é BLUETOOTH: nome próprio no
        // juízo (bus bluetooth OU o prefixo bluez_output do PipeWire),
        // rank de trono IGUAL ao Target — o rótulo é que nunca mais
        // mente "analógica prioritária" no bus
        let bt = sink("bluez_output.00_11_22", "WH-1000XM5", "headset", "bluetooth", "a2dp-sink", 0.7);
        assert_eq!(classifica(&bt), Classe::Bluetooth);
        assert_eq!(bt_class_rank(&bt), 0, "o rádio EMPATA com o Target no trono (o desempate de sempre)");
        // o sink BT sem a prop device.bus também é rádio (o NOME fala)
        let bt_nome = sink("bluez_output.AA_BB_CC", "HB200", "headset", "", "a2dp-sink", 0.6);
        assert_eq!(classifica(&bt_nome), Classe::Bluetooth);
        // A-5 — o rótulo do fio é SÓ do fio: o rádio nunca veste
        assert!(!classe_analogica(classifica(&bt)), "o rádio NÃO é analógica (A-5 — o rótulo do dump-121)");
        assert!(!classe_analogica(classifica(&hdmi)), "o HDMI nunca veste o rótulo do fio");
        assert!(classe_analogica(classifica(&st)), "a analógica Ok veste");
        let fone_fio = sink("alsa_output.pci-1", "Family 17h Headphones", "headphone", "pci", "analog-stereo", 0.5);
        assert!(classe_analogica(classifica(&fone_fio)), "o fone de FIO (Target) veste o rótulo do fio");
        assert!(!classe_analogica(Classe::Bad), "o proibido nunca veste");
    }

    /// A-5 — o rank sem depender de empréstimo de variável do teste irmão
    fn bt_class_rank(s: &SinkData) -> u8 {
        classifica(s).rank()
    }

    #[test]
    fn a5_a_janela_da_negociacao_bt_e_o_nome_do_radio() {
        // o NOME do rádio (o PipeWire nomeia bluez_output.*)
        assert!(e_bluetooth("bluez_output.00_11_22_33_44_55"));
        assert!(e_bluetooth("bluez_output.x"));
        assert!(!e_bluetooth("alsa_output.pci-0000_14_0"));
        assert!(!e_bluetooth("auto_null"));
        assert!(!e_bluetooth(""));
        // a JANELA: decorridos < 8s vale; 8s em diante a LEI de sempre
        assert!(janela_negociacao_bt(0), "a queda acabou de acontecer");
        assert!(janela_negociacao_bt(7), "a negociação ainda pode devolver o sink");
        assert!(!janela_negociacao_bt(JANELA_NEGOCIACAO_BT), "o teto é exclusivo");
        assert!(!janela_negociacao_bt(60), "minutos depois a LEI decide o trono");
    }

    #[test]
    fn a5_o_radio_que_chega_toma_o_trono_como_o_target() {
        // o fone BT conecta DEPOIS do arranque (trigger event): nasce no
        // trono igual ao fone de fio — a classe Bluetooth é alvo de
        // chegada (a era já dava Target ao rádio; a lei segue idêntica)
        let caixa = sink("alsa_output.pci-1", "Starship/Matisse", "internal", "pci", "analog-stereo", 0.4);
        let fone_bt = sink("bluez_output.00_11", "HB200", "headset", "bluetooth", "a2dp", 0.7);
        let prev = vec![caixa.name.clone()];
        let v = julga(&[caixa.clone(), fone_bt.clone()], caixa.name.as_str(), &prev, "event", false);
        assert!(matches!(v, Veredito::Trocar { ref sink, .. } if sink == "bluez_output.00_11"),
            "o rádio que chega toma o trono (A-5 — classe alvo de chegada)");
        // e o rádio NO trono segue no trono (nenhum HDMI o incomoda)
        let hdmi = sink("alsa_output.pci-2", "Navi 31 HDMI/DP", "hdmi", "pci", "hdmi-stereo", 0.6);
        let v2 = julga(&[fone_bt, hdmi], "bluez_output.00_11", &["bluez_output.00_11".to_string()], "event", false);
        assert_eq!(v2, Veredito::Nada, "o rádio no trono é lei satisfeita");
    }

    #[test]
    fn o_hdmi_sem_som_cede_para_a_analogica() {
        // O CASO DO DOSSIÊ 1.0-88: default no HDMI Navi com a analógica
        // Starship viva e em 0.00 → TROCA com o PISO DA VOZ
        let analogica = sink(
            "alsa_output.pci-0000_14_0",
            "Starship/Matisse HD Audio Controller",
            "internal",
            "pci",
            "analog-stereo",
            0.0,
        );
        let hdmi = sink(
            "alsa_output.pci-0000_0c_0.3",
            "Navi 31 HDMI/DP Audio Controller",
            "hdmi",
            "pci",
            "hdmi-stereo",
            0.6,
        );
        let sinks = vec![analogica, hdmi];
        let v = julga(&sinks, "alsa_output.pci-0000_0c_0.3", &[], "start", false);
        assert_eq!(
            v,
            Veredito::Trocar {
                sink: "alsa_output.pci-0000_14_0".into(),
                descricao: "Starship/Matisse HD Audio Controller".into(),
                motivo: "HDMI sem som — a analógica tem prioridade",
                piso: true // volume 0.00 → o piso de 40% acende
            }
        );
        // o marcador do dono QUER o monitor: a escolha dele é a lei
        let v = julga(&sinks, "alsa_output.pci-0000_0c_0.3", &[], "start", true);
        assert_eq!(v, Veredito::Nada);
    }

    #[test]
    fn o_fone_que_chega_toma_o_trono_somente_se_e_novo() {
        let caixa = sink("alsa_output.pci-0000_14_0", "Starship/Matisse", "internal", "pci", "analog-stereo", 0.4);
        let fone = sink("bluez_output.00_11", "WH-1000XM5", "headset", "bluetooth", "a2dp", 0.7);
        let sinks = vec![caixa, fone];
        // o fone CHEGOU (fora dos conhecidos) → troca
        let v = julga(&sinks, "alsa_output.pci-0000_14_0", &["alsa_output.pci-0000_14_0".into()], "event", false);
        assert!(matches!(v, Veredito::Trocar { ref sink, .. } if sink == "bluez_output.00_11"));
        // o fone é VELHO conhecido → a mão do dono que o pôs segue
        let prev: Vec<String> = sinks.iter().map(|s| s.name.clone()).collect();
        let v = julga(&sinks, "alsa_output.pci-0000_14_0", &prev, "event", false);
        assert_eq!(v, Veredito::Nada);
    }

    #[test]
    fn o_microfone_fantasma_e_cura_imediata() {
        let mic = sink("alsa_output.usb-fifine", "Fifine Microphone", "microphone", "usb", "", 0.5);
        let boa = sink("alsa_output.pci-x", "Starship/Matisse", "internal", "pci", "analog-stereo", 0.4);
        let v = julga(&[boa, mic], "alsa_output.usb-fifine", &[], "start", false);
        assert!(matches!(v, Veredito::Trocar { ref sink, motivo: "saída inválida", .. } if sink == "alsa_output.pci-x"));
    }

    #[test]
    fn o_default_sumido_e_a_melhor_remanescente() {
        let caixa = sink("alsa_output.pci-a", "Starship", "internal", "pci", "", 0.4);
        let hdmi = sink("alsa_output.pci-b", "HDMI", "hdmi", "pci", "", 0.6);
        // o BT desconectou (era o default) → a analógica (rank ok) vence
        let v = julga(&[caixa, hdmi], "bluez_output.gone", &[], "event", false);
        assert!(matches!(v, Veredito::Trocar { ref sink, motivo: "saída sumiu", .. } if sink == "alsa_output.pci-a"));
    }

    #[test]
    fn e106_5a_o_fone_bt_morto_no_sono_o_hdmi_nao_permanece() {
        // O CASO DO RIG: o fone BT era o default pré-sono, desconectou no
        // caminho e o PipeWire deixou o HDMI do monitor no trono — o
        // resume antigo caía na rodada e o HDMI ficava MUDO para sempre.
        // A LEI (julga start): a analógica toma o trono
        let caixa = sink("alsa_output.pci-0000_14_0", "Starship/Matisse HD Audio", "internal", "pci", "analog-stereo", 0.4);
        let hdmi = sink("alsa_output.pci-0000_0c_0.3", "Navi 31 HDMI/DP Audio", "hdmi", "pci", "hdmi-stereo", 0.6);
        let sinks = vec![caixa, hdmi];
        let v = julga_resume(&sinks, "alsa_output.pci-0000_0c_0.3", "bluez_output.00_11", false);
        assert!(matches!(v, Veredito::Trocar { ref sink, motivo: "HDMI sem som — a analógica tem prioridade", .. } if sink == "alsa_output.pci-0000_14_0"));
        // SEM FOTO (o sleep_save calado — sem default vivo): a LEI decide
        // igual (a promessa "o resume decide pela lei" vira fato)
        let v = julga_resume(&sinks, "alsa_output.pci-0000_0c_0.3", "", false);
        assert!(matches!(v, Veredito::Trocar { ref sink, .. } if sink == "alsa_output.pci-0000_14_0"));
        // O DEFAULT TAMBÉM PODE ESTAR STALE (PipeWire conserva o nome
        // do fone que caiu): a analogica remanescente toma o trono.
        let v = julga_resume(&sinks, "bluez_output.00_11", "bluez_output.00_11", false);
        assert!(matches!(v, Veredito::Trocar { ref sink, motivo: "saída sumiu", .. } if sink == "alsa_output.pci-0000_14_0"));
    }

    #[test]
    fn e106_5a_a_foto_pre_sono_manda_enquanto_vive() {
        let caixa = sink("alsa_output.pci-0000_14_0", "Starship/Matisse HD Audio", "internal", "pci", "analog-stereo", 0.4);
        let hdmi = sink("alsa_output.pci-0000_0c_0.3", "Navi 31 HDMI/DP Audio", "hdmi", "pci", "hdmi-stereo", 0.6);
        let sinks = vec![caixa, hdmi];
        // a foto VIVE e reina: nada a fazer (o default intacto é a verdade)
        assert_eq!(julga_resume(&sinks, "alsa_output.pci-0000_14_0", "alsa_output.pci-0000_14_0", false), Veredito::Nada);
        // o monitor ROUBOU o trono e a foto vive: ela VOLTA (E139 intacta)
        let v = julga_resume(&sinks, "alsa_output.pci-0000_0c_0.3", "alsa_output.pci-0000_14_0", false);
        assert!(matches!(v, Veredito::Trocar { ref sink, motivo: "resume — o HDMI/DP do monitor não rouba o som pós-sono", .. } if sink == "alsa_output.pci-0000_14_0"));
    }

    #[test]
    fn e106_5a_o_auto_null_preso_nao_reafirma_o_hdmi_do_monitor() {
        // o E132 reafirmava o runtime CEGO: runtime caído no HDMI (o
        // PipeWire re-linka no wake sem o fone BT) era cravado no papel
        // persistente do WirePlumber. Agora a LEI decide (julga E140)
        let caixa = sink("alsa_output.pci-0000_14_0", "Starship/Matisse HD Audio", "internal", "pci", "analog-stereo", 0.4);
        let hdmi = sink("alsa_output.pci-0000_0c_0.3", "Navi 31 HDMI/DP Audio", "hdmi", "pci", "hdmi-stereo", 0.6);
        let sinks = vec![caixa, hdmi];
        let v = julga_autonull(&sinks, "alsa_output.pci-0000_0c_0.3", false);
        assert!(matches!(v, Veredito::Trocar { ref sink, .. } if sink == "alsa_output.pci-0000_14_0"));
        // o runtime SAUDÁVEL é reafirmado como sempre (o E132 intacto)
        assert_eq!(
            julga_autonull(&sinks, "alsa_output.pci-0000_14_0", false),
            Veredito::Reafirmar { sink: "alsa_output.pci-0000_14_0".into() }
        );
        // a MARCA do dono QUER o HDMI: a escolha dele é a lei
        assert_eq!(
            julga_autonull(&sinks, "alsa_output.pci-0000_0c_0.3", true),
            Veredito::Reafirmar { sink: "alsa_output.pci-0000_0c_0.3".into() }
        );
        // default que NÃO está na lista: nada (o julga_resume/julga cuidam)
        assert_eq!(julga_autonull(&sinks, "bluez_output.gone", false), Veredito::Nada);
    }

    #[test]
    fn o_jack_da_casa_segue_a_disponibilidade() {
        let mut s = sink("alsa_output.pci-a", "Starship/Matisse", "internal", "pci", "", 0.4);
        s.ports = vec![
            porta("analog-output-speaker", "Caixas de som", "yes"),
            porta("analog-output-headphones", "Fone de ouvido", "no"),
        ];
        s.active_port = Some("analog-output-speaker".into());
        // fone indisponível, ativa é caixa: nada
        assert_eq!(julga_porta(&s), None);
        // o fone CHEGOU: a porta troca para ele
        s.ports[1].availability = Some("yes".into());
        let v = julga_porta(&s).unwrap();
        assert!(matches!(v, Veredito::Porta { ref porta, .. } if porta == "analog-output-headphones"));
        // e o fone SAIU com a ativa DELE: volta para a caixa
        s.active_port = Some("analog-output-headphones".into());
        s.ports[1].availability = Some("no".into());
        let v = julga_porta(&s).unwrap();
        assert!(matches!(v, Veredito::Porta { ref porta, .. } if porta == "analog-output-speaker"));
    }

    #[test]
    fn o_papel_dos_conhecidos_e_a_persistencia_atomica() {
        let dir = std::env::temp_dir().join(format!("elite-audio-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("known");
        // vazio quando nunca existiu
        assert!(carrega_conhecidos(&p).is_empty());
        // grava e lê de volta (a escrita é ATÔMICA da fundação)
        let sinks = vec![
            sink("a", "A", "internal", "pci", "", 1.0),
            sink("b", "B", "hdmi", "pci", "", 1.0),
        ];
        grava_conhecidos(&p, &sinks);
        let lidos = carrega_conhecidos(&p);
        assert_eq!(lidos, vec!["a".to_string(), "b".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn o_configured_sink_do_wpctl_e_cacado_no_papel_certo() {
        // o parser do wpctl status: a linha certa, o nome limpo (o
        // índice e o nick fora — o Python E132 1:1)
        let papel = "Nodes:\n  Sinks:\n    1. alsa_output.pci-x [dropdown]\nDefault Configured Devices:\n  Audio/Sink: 44. alsa_output.pci-0000_14_0 (Starship/Matisse)\n\nDefault Devices:\n  Audio/Sink: alsa_output.pci-0000_14_0\n";
        let pos = papel.find("Default Configured Devices:").unwrap();
        let resto = &papel[pos..];
        let linha = resto.lines().find(|l| l.trim_start().starts_with("Audio/Sink")).unwrap();
        let val = linha
            .split_once(':')
            .map(|(_, v)| v)
            .unwrap_or("")
            .trim()
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ');
        assert_eq!(val.split('(').next().unwrap_or("").trim(), "alsa_output.pci-0000_14_0");
    }

    #[test]
    fn e195_o_parser_normalizado_mata_o_255() {
        // a evidência do dump: 'saída … (255 · analógica prioritária)'
        // — o "45%" do pactl multiplicado por 100 DE NOVO saturava o u8;
        // a GRAMÁTICA ÚNICA: a string % vira FRAÇÃO na porta do parse e
        // o campo nasce sempre 0..1.5+ (o *100 de sempre, sem saturar)
        assert!((percent(0.45) - 45.0).abs() < 1e-9);
        assert!((percent(0.08) - 8.0).abs() < 1e-9);
        assert!((percent(1.0) - 100.0).abs() < 1e-9);
        assert!((percent(1.5) - 150.0).abs() < 1e-9);
        // o clamp do wpctl na publicação: 0..150 SEM saturar
        assert_eq!((0.45f64.clamp(0.0, 1.5) * 100.0).round() as u8, 45);
        assert_eq!((1.5f64.clamp(0.0, 1.5) * 100.0).round() as u8, 150);
        assert_eq!((2.55f64.clamp(0.0, 1.5) * 100.0).round() as u8, 150);
    }

    #[test]
    fn o_volume_mastiga_os_dois_formatos_do_pactl() {
        // o E138 do craft-audio: float cru E string com sufixo.
        // E195 T5 — a GRAMÁTICA ÚNICA: os DOIS formatos nascem fração
        // (0.45 float e "45%" string vestem o MESMO 0.45 — o *100 da
        // publicação é a ÚNICA conversão; o "150%" vira 1.5)
        let json = r#"[{"name":"x","volume":{"front-left":{"value":0.45}}},{"name":"y","volume":{"front-left":{"value":"45%"}}},{"name":"z","volume":{"front-left":{"value":"150%"}}}]"#;
        let sinks: Vec<SinkData> = serde_json::from_str(json).unwrap();
        assert_eq!(sinks[0].volume(), 0.45);
        assert_eq!(sinks[1].volume(), 0.45);
        assert_eq!(sinks[2].volume(), 1.5);
    }

    #[test]
    fn e156_o_mudo_real_do_pactl_vira_estado() {
        // E156 — o AudioState de era cravava `false` no mudo: o trono MUDO
        // reportava "nunca mudo" na telemetria. O campo vem no MESMO json
        // (zero fork novo) e o ausente é o falso honesto (serde default).
        let json = r#"[
            {"name":"a","mute":true,"volume":{"front-left":{"value":0.55}}},
            {"name":"b","volume":{"front-left":{"value":0.40}}}
        ]"#;
        let sinks: Vec<SinkData> = serde_json::from_str(json).unwrap();
        assert!(sinks[0].mute, "o sink mudo vira mudo no estado");
        assert!(!sinks[1].mute, "o sink sem mute é o falso honesto");
        // o estado público veste o REAL: o default mudo é mudo, ponto.
        let atual = sinks.iter().find(|s| s.name == "a");
        assert!(atual.map(|s| s.mute).unwrap_or(false));
    }

    #[test]
    fn o_json_do_pactl_vira_sinks_tipados() {
        let json = r#"[{
            "name": "alsa_output.pci-0000_14_0",
            "description": "Starship/Matisse HD Audio Controller",
            "active_port": "analog-output-speaker",
            "ports": [{"name":"analog-output-speaker","description":"Caixas","availability":"yes"}],
            "volume": {"front-left": {"value": 0.395312}},
            "properties": {"device.form_factor": "internal", "device.bus": "pci", "device.profile.name": "analog-stereo"}
        }]"#;
        let sinks: Vec<SinkData> = serde_json::from_str(json).unwrap();
        assert_eq!(sinks.len(), 1);
        let s = &sinks[0];
        assert_eq!(s.name, "alsa_output.pci-0000_14_0");
        assert_eq!(s.ports.len(), 1);
        assert_eq!(s.active_port.as_deref(), Some("analog-output-speaker"));
        assert!((s.volume() - 0.395312).abs() < 1e-9);
        assert_eq!(classifica(s), Classe::Ok);
    }

    /// v176 — A PROVA DO FECHAMENTO-175 (o bug crítico da bancada): o
    /// perfil `alsa_card.pci-0000_0c_00.4=pro-audio` cria sinks com
    /// `active_port: null`, `ports: []` e canais `aux0`/`aux1` — o
    /// parser de era RECUSAVA O ARRAY INTEIRO (String não veste null)
    /// e o censo voltava VAZIO CALADO: o bus congelava no último
    /// snapshot (66) com o wpctl vivo em 0.50. O array agora parseia
    /// INTEIRO e o volume lê o canal que EXISTE.
    #[test]
    fn v176_o_pro_audio_da_bancada_parseia_inteiro() {
        let json = r#"[
            {"name":"alsa_output.pci-0000_0c_00.4.pro-output-0","description":"Áudio interno Pro","active_port":null,"ports":[],"mute":false,"volume":{"aux0":{"value":0.70},"aux1":{"value":0.70}}},
            {"name":"alsa_output.pci-0000_0c_00.4.pro-output-1","description":"Áudio interno Pro 1","active_port":null,"ports":[],"volume":{"aux0":0.55}},
            {"name":"bluez_output.ED_25_F0_0E_B7_A4.1","description":"HB200","active_port":null,"ports":[{"name":"headset-output","description":"Headset","availability":"yes"},{"name":"headset-hf-output","description":"Headset HF","availability":null}],"mute":false,"volume":{"front-left":{"value":0.50},"front-right":{"value":0.50}}},
            {"name":"alsa_input.usb-MV-SILICON_fifine_Microphone_20190808-00.mono-fallback","description":"fifine Microphone Mono","volume":{"mono":{"value":1.0}}}
        ]"#;
        let sinks: Vec<SinkData> =
            serde_json::from_str(json).expect("o pro-audio parseia INTEIRO (null não derruba o array)");
        assert_eq!(sinks.len(), 4, "todos os sinks nascem no censo");
        // o pro-audio: porta null é None, ports vazio é a lista vazia
        assert_eq!(sinks[0].active_port, None);
        assert!(sinks[0].ports.is_empty());
        assert!((sinks[0].volume() - 0.70).abs() < 1e-9, "aux0/aux1 veste o primeiro canal do mapa");
        // o canal cru (número sem objeto) também veste
        assert!((sinks[1].volume() - 0.55).abs() < 1e-9, "o número cru do canal é o value");
        // o bluez: front-left de sempre E a porta com availability null
        assert!((sinks[2].volume() - 0.50).abs() < 1e-9);
        assert_eq!(sinks[2].ports.len(), 2);
        assert_eq!(sinks[2].ports[0].availability.as_deref(), Some("yes"));
        assert_eq!(sinks[2].ports[1].availability, None, "availability null veste None");
        // o fifine: mono
        assert!((sinks[3].volume() - 1.0).abs() < 1e-9, "o mono do fifine é o canal da voz");
        // a classe segue a lei: o pro-audio onboard é Ok (não hdmi, não bad)
        assert_eq!(classifica(&sinks[0]), Classe::Ok);
        // e o censo de era NÃO voltaria vazio: a fonte (sources json) é a
        // MESMA tipagem — o pro-input-0/2 do dump parseia idem
        let fontes_json = r#"[
            {"name":"alsa_input.pci-0000_0c_00.4.pro-input-0","active_port":null,"ports":[],"volume":{"aux0":{"value":1.0},"aux1":{"value":1.0}}},
            {"name":"alsa_input.usb-MV-SILICON_fifine_Microphone_20190808-00.mono-fallback","volume":{"mono":{"value":1.0}}}
        ]"#;
        let fontes: Vec<SinkData> = serde_json::from_str(fontes_json).expect("o source pro-input idem");
        assert_eq!(fontes.len(), 2);
        assert!((fontes[1].volume() - 1.0).abs() < 1e-9);
    }

    // ── F35 (1.0-155) — O SEGUIDOR DE STREAMS ATIVOS ──────────────────────
    fn sink_idx(nome: &str, index: u32) -> SinkData {
        SinkData {
            index,
            name: nome.to_string(),
            ..Default::default()
        }
    }

    fn um_input(index: u32, sink: u32) -> SinkInputData {
        SinkInputData { index, sink }
    }

    #[test]
    fn f35_o_seguidor_so_age_na_troca_de_dono() {
        let sinks = vec![
            sink_idx("alsa_output.pci-0000_00_1f.3.analog-stereo", 40),
            sink_idx("bluez_output.11_22_33_AA_BB_CC.a2dp-sink", 55),
        ];
        // o fone Bluetooth CHEGOU e virou o trono: as streams seguem para ele
        let (idx, nome) = seguidor_decide("bluez_output.11_22_33_AA_BB_CC.a2dp-sink", "alsa_output.pci-0000_00_1f.3.analog-stereo", &sinks)
            .expect("a troca de dono migra");
        assert_eq!(idx, 55, "o índice do destino é o do sink REAL da lista");
        assert!(nome.starts_with("bluez_output"));
        // o default NÃO mudou: ninguém se move (o move à toa é silêncio audível)
        assert_eq!(seguidor_decide("bluez_output.11_22_33_AA_BB_CC.a2dp-sink", "bluez_output.11_22_33_AA_BB_CC.a2dp-sink", &sinks), None);
        // o ARRANQUE do daemon (antes vazio): ninguém migra no boot
        assert_eq!(seguidor_decide("bluez_output.11_22_33_AA_BB_CC.a2dp-sink", "", &sinks), None);
        // o default sumiu (o rádio caiu, a lista ainda não o tem): ninguém
        // migra para um trono FANTASMA — o julga_autonull cuida do trono
        assert_eq!(seguidor_decide("bluez_output.morto", "alsa_output.pci-0000_00_1f.3.analog-stereo", &sinks), None);
        // o auto_null/boneco NUNCA recebe streams
        assert_eq!(seguidor_decide("auto_null", "alsa_output.pci-0000_00_1f.3.analog-stereo", &sinks), None);
        assert_eq!(seguidor_decide("", "alsa_output.pci-0000_00_1f.3.analog-stereo", &sinks), None);
    }

    #[test]
    fn v1703_o_destino_do_move_e_provido_na_hora_do_gesto() {
        let sinks = vec![
            sink_idx("alsa_output.pci-0000_00_1f.3.analog-stereo", 40),
            sink_idx("bluez_output.11_22_33_AA_BB_CC.a2dp-sink", 55),
        ];
        // o destino vivo veste (a foto nova ainda o tem)
        assert!(destino_vivo("bluez_output.11_22_33_AA_BB_CC.a2dp-sink", &sinks));
        // o destino que MORREU entre a foto e o gesto não veste (o race
        // do move-sink-input: nada migra para trono fantasma)
        assert!(!destino_vivo("bluez_output.morto", &sinks));
        // a lista VAZIA (o PipeWire caiu inteiro) não veste destino nenhum
        assert!(!destino_vivo("alsa_output.pci-0000_00_1f.3.analog-stereo", &[]));
        // o boneco reciclado NUNCA recebe streams mesmo se a lista o tem
        let bonecos = vec![sink_idx("auto_null", 99)];
        assert!(!destino_vivo("auto_null", &bonecos));
    }

    #[test]
    fn f35_so_quem_nao_esta_no_destino_muda() {
        let inputs = vec![um_input(1205, 40), um_input(1206, 55), um_input(1207, 40)];
        // destino = o 55: só os dois que estão no 40 mudam (o 1206 fica)
        let mut mover = inputs_a_mover(&inputs, 55);
        mover.sort();
        assert_eq!(mover, vec![1205, 1207], "quem já toca no destino não é movido à toa");
        // todos já no destino: lista vazia (idempotência — zero pactl)
        assert!(inputs_a_mover(&[um_input(1, 55), um_input(2, 55)], 55).is_empty());
        // nenhuma stream ativa: nada a mover
        assert!(inputs_a_mover(&[], 55).is_empty());
        // o json do pactl mastiga os sink-inputs de verdade (o contrato do
        // seguidor: o índice é a chave do move)
        let papel = r#"[{"index":1205,"sink":40,"sink_name":"alsa_output.pci-0000_00_1f.3.analog-stereo"},{"index":1206,"sink":55,"sink_name":"bluez_output.11_22_33_AA_BB_CC.a2dp-sink"}]"#;
        let lidos: Vec<SinkInputData> = serde_json::from_str(papel).expect("o json do pactl é a tipagem");
        assert_eq!(lidos.len(), 2);
        assert_eq!(lidos[0].index, 1205);
        assert_eq!(lidos[1].sink, 55);
        assert_eq!(inputs_a_mover(&lidos, 55), vec![1205]);
        // o json do sinks traz o índice (o destino é casa pelo nome)
        let sinks_json = r#"[{"index":55,"name":"bluez_output.11_22_33_AA_BB_CC.a2dp-sink","description":"fone"}]"#;
        let sinks: Vec<SinkData> = serde_json::from_str(sinks_json).expect("o json do sinks");
        assert_eq!(seguidor_decide("bluez_output.11_22_33_AA_BB_CC.a2dp-sink", "caixa", &sinks).map(|(i, _)| i), Some(55));
    }

    #[test]
    fn p4_o_nome_de_gente_na_tela_da_troca() {
        // v181/P4 — a régua do nome_curto do elite-select, palavra por
        // palavra: o corte no " ("/","/" —", o sufixo Pro/Pro N de perfil
        // fora, o fallback técnico quando a descrição vem vazia
        assert_eq!(nome_amigavel("Áudio interno Pro", "alsa_output.pci-x"), "Áudio interno");
        assert_eq!(nome_amigavel("Áudio interno Pro 2", "alsa_output.pci-x"), "Áudio interno");
        assert_eq!(
            nome_amigavel("Starship/Matisse HD Audio Controller (AMD)", "alsa_output.pci-x"),
            "Starship/Matisse HD Audio Controller"
        );
        assert_eq!(nome_amigavel("Fone de ouvido, Bluetooth", "bluez_output.x"), "Fone de ouvido");
        assert_eq!(nome_amigavel("Navi 31 HDMI/DP — Audio", "alsa_output.hdmi"), "Navi 31 HDMI/DP");
        // 'Processor' NÃO é perfil de PipeWire — o corte honesto não morde
        assert_eq!(nome_amigavel("AMD Audio Processor", "alsa_output.pci-x"), "AMD Audio Processor");
        assert_eq!(nome_amigavel("", "alsa_output.pci-x"), "alsa_output.pci-x");
        assert_eq!(nome_amigavel("   ", "alsa_output.pci-x"), "alsa_output.pci-x");
    }
}
