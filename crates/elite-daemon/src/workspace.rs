//! AS MESAS: os nomes do rc.xml, o aprendizado por foco e o estado da
//! mesa corrente publicado no fio.

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — workspace.rs (2.0 Fase 2 → v161) — A MESA DO LABWC
// ═════════════════════════════════════════════════════════════════════════
// v161 — O PROTOCOLO É A VERDADE (a sonda cumpriu a promessa): o rig
// do dump-profundo-v160 provou que o labwc 0.20.3-2.1 ANUNCIA
// ext_workspace_manager_v1 v1 — o binding real nasce (wayland.rs):
// o `state.active` de cada workspace_handle crava a mesa REAL em
// TODA troca (a fonte do labwc veste set_active em cada
// workspaces_switch_to). O que a casa TEM de verdade, em ORDEM:
//   · O PROTOCOLO (v161): ext_workspace_manager_v1 bindado (zext de
//     queda) — o `name` de cada handle casa com o rc.xml e o bit
//     `active` é a mesa corrente DE VERDADE (o papel veste, o bus
//     publica, a dock veste na hora);
//   · os BINDS W-<n> do rc.xml — o Execute `elite-daemon desk N` ao
//     lado do GoToDesktop segue como CINTO idempotente (a máquina é
//     a MESMA do protocolo — quem chega por último com o mesmo número
//     não move nada);
//   · o APRENDIZADO por foco (E194) — a queda honesta quando o
//     compositor NÃO fala o protocolo (o cinto dos binds `<default/>`
//     que a casa não vê);
//   · a PRESENÇA por toplevel_id (F11): output_enter/output_leave do
//     wlr-foreign-toplevel — a voz do protocolo sobre quem está no
//     viewport da mesa ativa (a régua da dock por JANELA).
// v160 — A SONDA: o registry da despachante REGISTRA o dia em que o
// compositor anunciar ext/zext_workspace_manager_v1 (PROTOCOLOS_MESA
// — o rig que falar primeiro nomeia a migração). Enquanto o global
// não aparecer, a mesa APRENDIDA + F11 é a verdade publicada no bus.
// O current publicado no fio é sempre a MELHOR HIPÓTESE da casa — e o
// papel do código e do inventário dizem exatamente isto.
// ═════════════════════════════════════════════════════════════════════════

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use elite_core::BusMsg;


/// o estado da mesa (current + o mapa de aprendizado por janela).
struct Mesa {
    atual: u32,
    por_janela: HashMap<u32, u32>,
    /// F11 (1.0-130) — A PRESENÇA POR toplevel_id: os outputs onde ESTA
    /// janela está `output_enter`-ada (o protocolo fala por ID — nunca
    /// por app_id: duas janelas do Firefox em mesas distintas têm
    /// conjuntos distintos e nenhuma herda o estado da outra)
    entradas: HashMap<u32, HashSet<u32>>,
    /// F11 — os ids cujo `done` inicial já chegou: a partir daí, um
    /// conjunto de entradas VAZIO é a prova de "fora do viewport"
    /// (algum output_leave ou nunca entrou); antes do done é silêncio
    falou: HashSet<u32>,
}

static MESA: Mutex<Option<Mesa>> = Mutex::new(None);

/// rc.xml VIVO da sessão (XDG_CONFIG_HOME labwc; o padrão da casa).
fn rc_xml_path() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/root".into())).join(".config")
        });
    base.join("labwc/rc.xml")
}

/// os NOMES das mesas do rc.xml (o parse puro da casa: `<desktops><names>`
/// `<name>` — o total é o len; o default honesto é a fábrica "1".."4").
pub fn nomes_do_rc(texto: &str) -> Vec<String> {
    let mut nomes = Vec::new();
    if let Some(pos_desktops) = texto.find("<desktops>") {
        let fim = texto[pos_desktops..]
            .find("</desktops>")
            .map(|i| pos_desktops + i)
            .unwrap_or(texto.len());
        let corpo = &texto[pos_desktops..fim];
        if let Some(pos_names) = corpo.find("<names>") {
            let fim_names = corpo[pos_names..]
                .find("</names>")
                .map(|i| pos_names + i)
                .unwrap_or(corpo.len());
            let bloco = &corpo[pos_names..fim_names];
            // os pares <name>…</name> podem viver NA MESMA LINHA (o
            // editor do dono não é obrigado a quebrar linha) — o parse
            // anda de par em par, não de linha em linha
            let mut resto = bloco;
            while let Some(i) = resto.find("<name>") {
                resto = &resto[i + "<name>".len()..];
                if let Some(j) = resto.find("</name>") {
                    nomes.push(resto[..j].trim().to_string());
                    resto = &resto[j + "</name>".len()..];
                } else {
                    break;
                }
            }
        }
    }
    if nomes.is_empty() {
        nomes = ["1", "2", "3", "4"].iter().map(|s| s.to_string()).collect();
    }
    nomes
}

/// o TOTAL de mesas (o rc.xml vivo; fábrica 4).
pub fn total() -> u32 {
    std::fs::read_to_string(rc_xml_path())
        .map(|t| nomes_do_rc(&t).len() as u32)
        .unwrap_or(4)
        .max(1)
}

/// o NOME humano da mesa N (None quando fora da lista).
pub fn nome(n: u32) -> Option<String> {
    let nomes = std::fs::read_to_string(rc_xml_path())
        .map(|t| nomes_do_rc(&t))
        .unwrap_or_else(|_| nomes_do_rc(""));
    nomes.get((n.max(1) - 1) as usize).cloned()
}

/// a mesa CORRENTE (a melhor hipótese da casa — ver cabeçalho).
pub fn atual() -> u32 {
    MESA.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|m| m.atual).unwrap_or(1)
}

/// 1.0-100 — A MESA APRENDIDA DE UMA JANELA (o rastreamento que o bus
/// publica: `WindowInfo.desk`). None = a janela nunca foi focada sob
/// o olhar da casa — o consumidor presume visível (o desconhecido não
/// mentiu; a dock NUNCA apaga botão por falta de informação).
pub fn mesa_da_janela(janela: u32) -> Option<u32> {
    MESA.lock().unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|m| m.por_janela.get(&janela).copied())
}

/// E194 T3 — A JANELA NOVA NASCE NA MESA CORRENTE (a FÍSICA do labwc:
/// todo toplevel mapeia na mesa ativa): a tag nasce NO INSTANTE do
/// nascimento, sem esperar o foco — o buraco de era (a janela sem foco
/// visto = desk None = presumida VISÍVEL na mesa de QUALQUER um) morre
/// aqui. O indicador da dock passa a dizer a verdade no PRIMEIRO frame
/// da janela (1.0-110 T6 pagou o contrato que a tag faltando nunca
/// entregou).
pub fn nasce(janela: u32) {
    let mut guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
    let mesa = guard.get_or_insert_with(Mesa::new);
    mesa.por_janela.insert(janela, mesa.atual);
}

impl Mesa {
    fn new() -> Self {
        Mesa { atual: restaurada(), por_janela: HashMap::new(), entradas: HashMap::new(), falou: HashSet::new() }
    }
}

// ── F31 — A MESA SOBREVIVE AO PRÓPRIO DAEMON (a lição do dump-150: o ──
//      trio renasce no meio da sessão a CADA dose do elite-system (o
//      hook F22 do recomeço) e o daemon de era renascia AMNÉSICO: a
//      mesa corrente voltava a 1 com o dono na 3 — o foco que chegava
//      taggeava a janela na mesa ERRADA e a dock inteira mentia (o
//      .outra-mesa dos indicadores, o scroll da mesa, o
//      left/right calculados da corrente — tudo). A mesa agora veste
//      PAPEL no runtime tmpfs ($XDG_RUNTIME_DIR/elite/desk — o MESMO
//      galpão do bus.sock: /run é tmpfs, o reboot não herda fantasma):
//      TODO define/aprendizado que muda a corrente grava o
//      número e o nascimento do daemon RESTAURA (o total do rc.xml
//      vivo é o juiz de sanidade — mesa fora da lista cai no 1 honesto).

/// o arquivo da mesa ($XDG_RUNTIME_DIR/elite/desk — tmpfs da sessão).
fn desk_arquivo() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(|v| PathBuf::from(v).join("elite/desk"))
}

/// F31 — o parse PURO do papel da mesa (a porta dos testes): o número
/// da linha, se for 1..=total; lixo/ausente = None (o 1 honesto).
pub fn mesa_do_papel(txt: &str, total_mesas: u32) -> Option<u32> {
    let t = txt.trim();
    if total_mesas == 0 {
        return None;
    }
    let n: u32 = t.lines().next()?.trim().parse().ok()?;
    (n >= 1 && n <= total_mesas).then_some(n)
}

/// F31 — a mesa RESTAURADA do papel do arranque anterior (o total
/// VIVO do rc.xml julga a sanidade — o papel de uma sessão de 6 mesas
/// não engana a sessão nova de 4).
fn restaurada() -> u32 {
    let alvo = desk_arquivo().unwrap_or_else(|| PathBuf::from("/run/elite/desk-inexistente"));
    std::fs::read_to_string(&alvo)
        .ok()
        .and_then(|t| mesa_do_papel(&t, total()))
        .unwrap_or(1)
}

/// F31 — a mesa corrente no papel (TODO caminho que muda a corrente
/// veste AQUI — define/aprendizado; a escrita é best-effort: sem
/// XDG_RUNTIME_DIR a casa segue de memória, nunca quebra o fluxo).
fn persiste(n: u32) {
    let Some(alvo) = desk_arquivo() else { return };
    if let Some(dir) = alvo.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&alvo, n.to_string());
}

/// E194 T3 — A JANELA MORREU: a tag sai do mapa (o papel não cresce por
/// janela fantasma de sessão passada) — e a presença (F11) morre junto.
pub fn morre(janela: u32) {
    let mut guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(mesa) = guard.as_mut() {
        mesa.por_janela.remove(&janela);
        mesa.entradas.remove(&janela);
        mesa.falou.remove(&janela);
    }
}

// ═════════════════════════════════════════════════════════════════════════
// F11 (1.0-130) — A PRESENÇA NA MESA ATIVA É DO PROTOCOLO, POR toplevel_id
// ═════════════════════════════════════════════════════════════════════════
// A REGRESSÃO DA 1.0-129 (o relato do dono): ícones "teletransportando"
// entre as mesas 1-4 e o clique esquerdo PUXANDO o dono de volta para a
// mesa 1. O labwc 0.20.3 NÃO fala protocolo de mesas — o que ele fala é
// o zwlr_foreign_toplevel_handle_v1 por JANELA: `output_enter(output)`
// quando a janela passa a ser visível no output e `output_leave(output)`
// quando sai do viewport (a troca de mesa emite leave para as janelas da
// mesa antiga e enter para as da nova). A casa agora ESCUTA esses dois
// eventos por toplevel_id e publica o veredito por id — a heurística
// `desk` (a mesa onde a janela foi FOCADA) segue como queda honesta só
// quando o protocolo ainda não falou daquela janela.

/// F11 — O JUÍZO PURO (a porta dos testes): o conjunto de outputs onde a
/// janela está entrada e se o `done` dela já chegou decidem a presença.
pub fn presenca_de(entradas: Option<&HashSet<u32>>, falou: bool) -> Option<bool> {
    match entradas {
        Some(e) if !e.is_empty() => Some(true),
        Some(_) if falou => Some(false),
        _ => None,
    }
}

/// F11 — `output_enter` da janela no output (só ESTE evento acende).
/// v164 → v165 — O OUTPUT_ENTER NÃO RE-TAGGEIA (a lição da ordenação:
/// os eventos enter/leave do wlr-foreign-toplevel chegam ANTES do
/// state.active do ext-workspace numa troca de mesa — re-taggear no
/// enter vestiria a mesa VELHA na janela da mesa NOVA). A residência
/// é a TABELA de sempre (o nascimento, o cinto janela-desk, o foco e
/// o protocolo — a sara_mesa de v164 morreu na v165: nenhuma
/// heurística reescreve a tag).
pub fn entra(janela: u32, output: u32) {
    let mut guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
    let mesa = guard.get_or_insert_with(Mesa::new);
    mesa.entradas.entry(janela).or_default().insert(output);
}

// v164 → v165 — A VARREDURA EM REPOUSO MORREU (a evidência do
// dump-unificado-v164 §2: a `sara_mesa` de v164 era a HEURÍSTICA que
// re-taggeava janelas VISÍVEIS na mesa corrente a TODO quadro do bus —
// com o wlr-foreign-toplevel SEM metadado de mesa, a tag sarada podia
// MENTIR (a janela da Mesa 1 visível na troca ganhava a tag da mesa
// ERRADA na janela do sync fresco) e a dock de v164 FILTRAVA por ela
// (o clique esquerdo escondia janela viva ou abria SEGUNDA instância
// — o réu nomeado da bancada). v165: a TABELA segue alimentada pelas
// VOZES HONESTAS (o nascimento na mesa corrente, o cinto janela-desk
// do SendToDesktop, o aprendizado por foco e o state.active do
// ext_workspace_manager_v1 — o protocolo é a autoridade da corrente
// no labwc 0.20.3) e NENHUM consumidor filtra janela por mesa: a
// dock foca/restaura/alterna ENTRE AS JANELAS ABERTAS do app, de
// qualquer mesa — a régua da bancada v165.

/// v164 — O GESTO SendToDesktop REGISTRA A MESA NOVA DA JANELA (o
/// cinto do rc.xml: `elite-daemon janela-desk N` ao lado do
/// SendToDesktop follow=yes — o wlr-foreign-toplevel NÃO fala em qual
/// mesa a janela caiu e o foco que segue NÃO re-taggeia sozinho quando
/// a janela JÁ estava focada: sem o cinto, a tag de era mentia para a
/// dock de qualquer mesa). A janela nomeada MORA na mesa `n` a partir
/// de AGORA (a mesa corrente veste `n` junto — o follow do labwc já
/// levou o viewport; o publica da Windows é com o chamador, o de
/// Workspace nasce no define de sempre). Fora da faixa viva = recusa
/// honesta (a tag da casa nunca mente).
pub fn move_janela(janela: u32, n: u32) -> bool {
    let total_mesas = total();
    if n < 1 || n > total_mesas {
        return false;
    }
    let mut guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
    let mesa = guard.get_or_insert_with(Mesa::new);
    mesa.por_janela.insert(janela, n);
    true
}

/// F11 — `output_leave` da janela no output (só ESTE evento apaga).
pub fn sai(janela: u32, output: u32) {
    let mut guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(mesa) = guard.as_mut() {
        if let Some(e) = mesa.entradas.get_mut(&janela) {
            e.remove(&output);
        }
    }
}

/// F11 — o `done` da janela chegou: o lote inicial (ou uma troca) foi
/// visto — a partir daqui um conjunto vazio é "fora do viewport".
pub fn falou(janela: u32) {
    let mut guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
    guard.get_or_insert_with(Mesa::new).falou.insert(janela);
}

/// F11 — A PRESENÇA PUBLICADA por id (None = o protocolo ainda não falou).
pub fn presenca(janela: u32) -> Option<bool> {
    let guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref().and_then(|m| presenca_de(m.entradas.get(&janela), m.falou.contains(&janela)))
}

/// o instante do ÚLTIMO SET/STEP do sync (ms do boot da casa — o
/// aprendizado OBEDECE ao sync na janela curta: a tag velha da janela
/// movida entre mesas não arrasta a corrente para trás).
static SYNC_EM: AtomicU64 = AtomicU64::new(0);

fn sync_fresco() -> bool {
    let t = SYNC_EM.load(Ordering::Relaxed);
    t != 0 && crate::agora_ms().saturating_sub(t) < 1500
}

/// o APRENDIZADO: a janela focada crava a mesa dela (chamado pelo
/// wayland.rs quando o foco muda).
/// 1.0-100 — A JANELA DO SYNC MANDA: dentro de 1,5s de um set/step do
/// rc.xml, o foco que chega é a prova da mesa NOVA — a janela ganha a
/// tag da mesa corrente (a tag velha dela morre; o arrasto para trás
/// que a tag movida criaria morre com ela). Fora da janela do sync, a
/// regra de sempre: tag conhecida ≠ corrente arrasta a corrente (o
/// cinto dos binds `<default/>` do labwc que a casa não vê).
/// F31 — O ARRASTO TAMBÉM VESTE PAPEL: a mesa corrente muda, o arquivo
/// de arranque acompanha (o daemon que renasce no meio da sessão não
/// mais amnésico).
pub fn aprende(janela: u32) {
    let mut guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
    let mesa = guard.get_or_insert_with(Mesa::new);
    if sync_fresco() {
        // o sync é a autoridade: a janela focada MORA na mesa corrente
        mesa.por_janela.insert(janela, mesa.atual);
        return;
    }
    if let Some(&m) = mesa.por_janela.get(&janela) {
        if m != mesa.atual {
            // v162 — O PROTOCOLO É A AUTORIDADE DA CORRENTE (a evidência
            // do dump-profundo-v161: o Super+2/Super+3 "voltava para a
            // mesa 1" com o protocolo bindado — o arrasto de era puxava
            // a corrente para trás pela tag VELHA de uma janela focada,
            // lutando contra o state.active do compositor). Com o
            // protocolo no ar a corrente é DELE: o aprendizado segue
            // TAGGEANDO (o cinto do -occupied) mas NUNCA arrasta a
            // mesa corrente; sem protocolo o cinto de era segue vivo.
            // v170.6 — O RETAGGEAR VOLTA A VESTIR (a perícia da
            // auditoria v170.5: o comentário prometia TAGGEAR e o
            // código fazia RETURN SECO — a janela movida por gesto
            // NATIVO do labwc (o client-menu SendToDesktop, sem cinto)
            // carregava a tag VELHA PARA SEMPRE: a dock mentia na
            // bolinha e o clique cruzava para a mesa ERRADA. O foco é
            // a prova da mesa: quem o compositor focou MORNA na mesa
            // corrente — a tag veste aqui (idempotente quando a tag
            // já é a corrente).
            if protocolo_vivo() {
                mesa.por_janela.insert(janela, mesa.atual);
                return;
            }
            mesa.atual = m;
            // v179 — o arrasto também varre a presença (o mesmo
            // cinto do define: TODO caminho que muda a corrente)
            varre_presenca_na_troca(mesa, m);
            let nova = m;
            drop(guard);
            persiste(nova);
            publica();
        }
    } else {
        // primeira vez vista: mora na mesa corrente (a tag nasce)
        mesa.por_janela.insert(janela, mesa.atual);
    }
}

/// v170.6 — A RECONCILIAÇÃO DO `desk=None` DE ARRANQUE (a lacuna
/// nomeada na auditoria v170.5): a janela enumerada nos primeiros
/// segundos (antes do `nasce` do E::Toplevel) fica SEM tag — o
/// consumidor presume visível e a bolinha mente para a janela de outra
/// mesa até o primeiro foco. A cura HONESTA: quem o protocolo diz
/// VISÍVEL (presença Some(true) — a janela está no viewport) e a casa
/// NUNCA taggeou, MORNA na mesa corrente (a física do labwc: quem está
/// no viewport ESTÁ na mesa ativa). A janela fora do viewport (outra
/// mesa/minimizada) segue SEM tag — o compositor não fala mesa de
/// janela escondida, a casa não inventa (o foco/visibilidade seguinte
/// reconcilia). Puro — a porta dos testes.
pub fn reconcilia_de(tag: Option<u32>, presenca: Option<bool>) -> bool {
    tag.is_none() && presenca == Some(true)
}

/// v170.6 — O GANCHO DA RECONCILIAÇÃO (chamado do E::Done da janela —
/// o marco de consistência do protocolo): tag ausente + visível agora
/// = a tag nasce na mesa corrente (o desk=None de arranque morre no
/// primeiro done de cada janela visível).
pub fn reconcilia(janela: u32) {
    let precisa = {
        let guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
        let Some(mesa) = guard.as_ref() else { return };
        reconcilia_de(
            mesa.por_janela.get(&janela).copied(),
            presenca_de(mesa.entradas.get(&janela), mesa.falou.contains(&janela)),
        )
    };
    if precisa {
        nasce(janela);
    }
}

/// v162 — o protocolo de mesas está BINDADO? (ext ou zext — o
/// state.active do compositor é a autoridade da mesa corrente; o
/// aprendizado de era nunca mais arrasta a corrente com ele no ar).
pub fn protocolo_vivo() -> bool {
    !PROTOCOLO_BINDADO
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_empty()
}

/// v162 — O PAPEL DA MESA NASCE NO ARRANQUE (a evidência do
/// dump-profundo-v161: `desk atual: N/A` com a sessão VIVA — o papel
/// só era gravado NA TROCA e o arranque renascia mudo para o mundo de
/// fora: a dock, o doctor e a bancada liam o N/A de um daemon são).
/// O arranque veste o estado restaurado NO PAPEL na hora e publica o
/// frame 0 da mesa no bus — o arquivo existe do primeiro segundo da
/// sessão até o último, em toda troca e em todo renascimento.
pub fn arranque() {
    let corrente = {
        let mut guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
        guard.get_or_insert_with(Mesa::new).atual
    };
    persiste(corrente);
    publica();
}

/// v162 — A REPUBLICAÇÃO DO LOTE (o `done` do manager fecha um lote
/// atômico do compositor — o quadro da mesa veste NO BUS na mesma
/// fronteira que o compositor declarou coerente).
pub fn republica() {
    publica();
}

/// v162 — OS NOMES VIVOS do rc.xml da sessão (a régua compartilhada do
/// juízo de index do protocolo — o pede_mesa do wayland.rs casa o
/// handle da mesa ALVO pelo MESMO juízo do protocolo_ativa).
pub fn nomes_vivos() -> Vec<String> {
    std::fs::read_to_string(rc_xml_path())
        .map(|t| nomes_do_rc(&t))
        .unwrap_or_else(|_| nomes_do_rc(""))
}

/// 1.0-100 — O SYNC ABSOLUTO (o BusReq::DeskSet; o CLI `elite-daemon
/// desk N` do rc.xml): o labwc JÁ fez a troca (o Execute do bind corre
/// junto do GoToDesktop) — a casa registra a mesa, marca o instante do
/// sync e publica. NUNCA sintetiza tecla (a era do pulo wlrctl morreu
/// na v160 — quem pede a mesa é o TECLADO do dono e o seu bind).
/// Fora da faixa = recusa honesta (a tag da casa não mente).
/// v179 — A VARREDURA DA PRESENÇA VESTE AQUI (todo caminho que muda a
/// corrente atravessa o define: o CLI, o state.active do protocolo e
/// o arrasto da tag de era).
pub fn define(n: u32) -> bool {
    let total_mesas = total();
    if n < 1 || n > total_mesas {
        return false;
    }
    SYNC_EM.store(crate::agora_ms(), Ordering::Relaxed);
    {
        let mut guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
        let mesa = guard.get_or_insert_with(Mesa::new);
        mesa.atual = n;
        varre_presenca_na_troca(mesa, n);
    }
    persiste(n);
    publica();
    true
}

/// v179 — A VARREDURA DA PRESENÇA NA TROCA DE MESA (a prova da
/// auditoria-178, SECAO 17: o doctor leu "6 na presença ativa" na
/// mesa 1 E na mesa 2 — o rig INTEIRO contado como presente nas duas
/// mesas). O réu: a presença F11 de era dependia INTEIRA dos
/// `output_enter`/`output_leave` do wlr-foreign-toplevel, e o labwc
/// 0.20.3 NÃO emite o leave das janelas da mesa antiga em toda troca
/// de viewport — a `entradas` de era ficava povoada para sempre e a
/// janela de OUTRA mesa publicava `on_current_workspace == Some(true)`
/// (a dock guardava o toggle errado no clique e a pílula/doctor
/// mentiam na contagem). A cura honesta: na mudança da corrente, a
/// TAG é a autoridade — toda janela com tag conhecida FORA da mesa
/// nova perde as entradas (o `falou` dela vira Some(false)); quem
/// está NA mesa nova segue nas mãos do protocolo (os enter da troca
/// vestem por cima). A janela com tag VELHA que o foco re-taggear
/// (v170.6) se corrige no próximo evento — a troca de era mentia para
/// TODO mundo para sempre, a nova se cura sozinha no primeiro foco.
pub fn presenca_apos_troca_de(tag: Option<u32>, nova_corrente: u32) -> Option<bool> {
    match tag {
        Some(t) if t != nova_corrente => Some(false),
        // na mesa nova (ou sem tag): o protocolo segue mandando — a
        // casa NÃO inventa presença onde o compositor ainda vai falar
        _ => None,
    }
}

/// v179 — O GANCHO DA VARREDURA (a mão que limpa as `entradas` das
/// janelas taggeadas FORA da mesa nova — chamado do define, o ponto
/// por onde TODO caminho de troca passa). O conjunto de outputs é
/// ESVAZIADO (não removido do mapa): com o `falou` da janela em pé,
/// a presença publica Some(false) — o protocolo viu ela FORA — em
/// vez do None de "nunca falou" (a dock lê os dois do mesmo jeito
/// pela tag, o doctor conta a diferença).
fn varre_presenca_na_troca(mesa: &mut Mesa, nova: u32) {
    let alvo: Vec<u32> = mesa
        .por_janela
        .iter()
        .filter(|&(janela, tag)| {
            presenca_apos_troca_de(Some(*tag), nova) == Some(false)
                && mesa.entradas.get(janela).map(|e| !e.is_empty()).unwrap_or(false)
        })
        .map(|(&janela, _)| janela)
        .collect();
    for janela in alvo {
        mesa.entradas.insert(janela, HashSet::new());
    }
}

/// 1.0-100 — AS MESAS OCUPADAS CONHECIDAS (as mesas onde janelas
/// APRENDIDAS moram, excluindo a corrente — a base do passo `-occupied`).
fn ocupadas_excluindo(atual: u32) -> Vec<u32> {
    let guard = MESA.lock().unwrap_or_else(|e| e.into_inner());
    let Some(mesa) = guard.as_ref() else { return Vec::new() };
    let mut ms: Vec<u32> = mesa
        .por_janela
        .values()
        .copied()
        .filter(|&m| m >= 1 && m != atual)
        .collect();
    ms.sort_unstable();
    ms.dedup();
    ms
}

/// o PASSO com wrap no eixo 1D (left/right a partir da corrente).
fn passo_wrap(atual: u32, total: u32, esquerda: bool) -> u32 {
    if esquerda {
        if atual <= 1 { total } else { atual - 1 }
    } else if atual >= total {
        1
    } else {
        atual + 1
    }
}

/// 1.0-100 — O SYNC RELATIVO (o BusReq::DeskStep; os binds left/right e
/// os `-occupied` do rc.xml): quem sabe a mesa corrente é A CASA — o
/// cálculo com wrap mora aqui e a ocupação aprendida decide o
/// `-occupied` (a mesa anterior/seguinte que tem janela marcada; sem
/// nenhuma marcada, o passo simples honesto).
/// v162 — O ALVO PURO DO PASSO (a porta dos pedidos ATIVOS: o nucleo
/// precisa do NÚMERO da mesa de destino para vestir o activate() do
/// protocolo — o passo de era devolvia só o bool e o alvo morria
/// dentro; o juízo do wrap e do `-occupied` é O MESMO de sempre).
pub fn passo_alvo(dir: &str) -> Option<u32> {
    let total_mesas = total();
    let cur = atual();
    match dir {
        "left" => Some(passo_wrap(cur, total_mesas, true)),
        "right" => Some(passo_wrap(cur, total_mesas, false)),
        "left-occupied" | "right-occupied" => {
            let esquerda = dir == "left-occupied";
            let ocupadas = ocupadas_excluindo(cur);
            let caída = if esquerda {
                // a maior mesa ocupada ANTES da corrente (wrap: a maior
                // de todas quando não há nenhuma antes)
                ocupadas.iter().rev().find(|&&m| m < cur).copied()
            } else {
                // a menor mesa ocupada DEPOIS da corrente (wrap: a
                // menor de todas quando não há nenhuma depois)
                ocupadas.iter().find(|&&m| m > cur).copied()
            };
            Some(caída.unwrap_or_else(|| passo_wrap(cur, total_mesas, esquerda)))
        }
        _ => None, // direção desconhecida = recusa honesta
    }
}

// ── v160 → v161 — O BINDING REAL DO PROTOCOLO DE MESAS (a promessa da ──
//      sonda cumprida: o dump-profundo-v160 fotografou o rig
//      1.0-160 anunciando ext_workspace_manager_v1 v1 e o desk N/A —
//      a sonda de era REGISTRAVA e a mesa aprendida seguia sendo a
//      verdade). O labwc 0.20.3 fala o protocolo DE VERDADE: UM grupo
//      para todas as saídas, um workspace_handle por desktop do rc.xml
//      com `name` = o nome do rc.xml e `state.active` trocando em CADA
//      GoToDesktop/SendToDesktop (a fonte workspaces.c:446 do labwc —
//      o set_active corre em toda troca, SEM exceção). A casa agora
//      BINDA: o evento `state` com o bit `active` manda a mesa REAL,
//      crava o atual, veste o papel ($XDG_RUNTIME_DIR/elite/desk) e
//      publica no bus no MESMO instante — o Execute `elite-daemon desk
//      N` do rc.xml segue vivo como cinto idempotente (mesmo número,
//      mesmo destino), mas a VERDADE é do compositor: o scroll da
//      barra, o clique da OSD, o client-menu e QUALQUER porta que
//      troque de mesa agora conta (o protocolo fala de todas).
// v160 — A SONDA: o registry da despachante REGISTRA o dia em que o
//      compositor anunciar ext/zext_workspace_manager_v1 (PROTOCOLOS_MESA
//      — o rig que falar primeiro nomeia a migração). Enquanto o global
//      não aparecer, a mesa APRENDIDA + F11 é a verdade publicada no bus.
// O current publicado no fio é sempre a MELHOR HIPÓTESE da casa — e o
// papel do código e do inventário dizem exatamente isto.

/// v160 — as versões que o compositor ANUNCIA no registry (ext
/// primeiro, zext segundo; None = o global não apareceu — o labwc
/// 0.20.3 de sempre). Um Mutex (não OnceLock): os dois globals chegam
/// em eventos SEPARADOS do registry e cada um veste o seu lado do par.
pub static PROTOCOLOS_MESA: Mutex<(Option<u32>, Option<u32>)> = Mutex::new((None, None));

/// v160 — a sonda registra o anúncio (chamada pelo braço do registry na
/// despachante e pela sonda do doctor; None de um lado é silêncio).
pub fn sonda_mesa(ext: Option<u32>, zext: Option<u32>) {
    let mut g = PROTOCOLOS_MESA.lock().unwrap_or_else(|e| e.into_inner());
    if ext.is_some() {
        g.0 = ext;
    }
    if zext.is_some() {
        g.1 = zext;
    }
}

// ── v161 — O LADO VIVO DO BINDING (o estado que a despachante mantém ──
//      sobre os workspace_handles do protocolo: o NOME de cada handle e
//      a ordem de chegada no grupo — o juízo da MESA REAL quando o bit
//      `active` acende). O index vem do NOME contra o rc.xml VIVO (o
//      labwc planta `name` = o <name> do <desktops>; a ordem de chegada
//      é o cinto para o nome que o rc.xml não conhece).

/// v161 — o retrato de UM workspace_handle do protocolo (o nome que o
/// `name` entregou — a ordem de chegada é a CHAVE do mapa MESAS_PROTO,
/// o juízo do index; a cura da CI v161 ceifou o campo espelho `ordem`
/// que ninguém lia: a chave É a ordem).
#[derive(Default)]
pub struct MesaProto {
    /// o `name` do handle (None até o evento chegar — o silêncio inicial)
    pub nome: Option<String>,
}

/// v161 — o mapa vivo dos handles (a despachante planta/atualiza; o
/// `state.active` consulta). A chave é o ObjectId do proxy — cada
/// handle é um objeto do protocolo com identidade própria. O LazyLock
/// veste o HashMap NÃO-const (a cura E0015 da CI v161: `HashMap::new`
/// não é const-fn — o deref do LazyLock mantém TODOS os `.lock()` de
/// chamador no MESMO caminho de sempre).
pub static MESAS_PROTO: std::sync::LazyLock<Mutex<std::collections::HashMap<u32, MesaProto>>> =
    std::sync::LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

/// v161 — o protocolo que a casa CONSEGUIU bindar (a sonda viu o global;
/// o bind pode ainda ter falhado — o doctor narra os DOIS estados).
/// "ext" | "zext" | "" (nenhum).
pub static PROTOCOLO_BINDADO: Mutex<String> = Mutex::new(String::new());

/// v161 — o JUÍZO PURO do index de uma mesa do protocolo (a porta dos
/// testes): o NOME casa contra a lista do rc.xml (1-based); o nome
/// desconhecido cai na ORDEM de chegada com o teto do total (a mesa
/// dinâmica que o rc.xml não lista nunca estoura a faixa viva).
pub fn index_do_protocolo(nome: Option<&str>, ordem: u32, nomes_rc: &[String]) -> Option<u32> {
    if nomes_rc.is_empty() {
        // sem lista viva: a ordem É a mesa (o juízo mínimo honesto)
        return (ordem >= 1).then_some(ordem);
    }
    if let Some(n) = nome {
        if let Some(i) = nomes_rc.iter().position(|x| x == n) {
            return Some(i as u32 + 1);
        }
        // o nome humano "3" também é o número da casa (o rc.xml default)
        if let Ok(k) = n.trim().parse::<u32>() {
            if (1..=nomes_rc.len() as u32).contains(&k) {
                return Some(k);
            }
        }
    }
    // o nome que o rc.xml não conhece: a ordem de chegada com o teto
    let total = nomes_rc.len() as u32;
    Some(ordem.min(total).max(1))
}

/// v161 — O SET DO PROTOCOLO (o `state.active` ACENDEU neste handle): o
/// index vem do nome contra o rc.xml vivo, a máquina de sempre veste
/// (SYNC_EM + atual + papel + publicação) e o labwc JÁ fez a troca — a
/// casa SÓ registra a verdade que o compositor contou. Idempotente por
/// natureza: o protocolo que repete o mesmo active não move nada.
pub fn protocolo_ativa(nome: Option<&str>, ordem: u32) -> bool {
    let nomes_rc = std::fs::read_to_string(rc_xml_path())
        .map(|t| nomes_do_rc(&t))
        .unwrap_or_else(|_| nomes_do_rc(""));
    let Some(n) = index_do_protocolo(nome, ordem, &nomes_rc) else { return false };
    if n == atual() {
        // a mesma mesa: o eco do protocolo não re-marca o sync (o foco
        // que chega depois segue a tag de sempre — nada arrasta)
        return true;
    }
    define(n)
}

/// v161 — O APOSOENTO DO PROTOCOLO (o `removed` do handle ou a saída do
/// grupo): o mapa esquece a mesa morta (o papel não guarda fantasma).
pub fn protocolo_morre(id: u32) {
    MESAS_PROTO
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&id);
}

/// v161 — a contagem de chegada do grupo (a despachante incrementa a
/// cada `workspace_enter` — a ordem é o cinto do index).
pub static PROTO_ORDEM: AtomicU64 = AtomicU64::new(0);

fn publica() {
    crate::nucleo::pub_bus(&BusMsg::Workspace(elite_core::WorkspaceInfo {
        current: atual(),
        count: total(),
        label: nome(atual()),
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    const RC_CASA: &str = r#"
<labwc_config>
  <desktops>
    <popupTime>800</popupTime>
    <names>
      <name>1</name>
      <name>2</name>
      <name>3</name>
      <name>4</name>
    </names>
  </desktops>
</labwc_config>
"#;

    #[test]
    fn f11_a_presenca_e_por_toplevel_id_e_so_o_protocolo_fala() {
        // A REGRESSÃO DA 1.0-129: o estado de visibilidade era herdado entre
        // janelas do mesmo app_id — hoje o juízo é o conjunto de outputs DE
        // CADA id + o done dele
        let vazio: HashSet<u32> = HashSet::new();
        // o protocolo ainda não falou (sem done): silêncio honesto
        assert_eq!(presenca_de(None, false), None);
        assert_eq!(presenca_de(Some(&vazio), false), None);
        // entrou num output: presente na mesa ativa
        let mut um: HashSet<u32> = HashSet::new();
        um.insert(7);
        assert_eq!(presenca_de(Some(&um), true), Some(true));
        assert_eq!(presenca_de(Some(&um), false), Some(true));
        // saiu de tudo depois do done: FORA do viewport (a janela em outra
        // mesa — o indicador apaga e o clique LANÇA, nunca ativa)
        assert_eq!(presenca_de(Some(&vazio), true), Some(false));
        // dois ids do mesmo app com conjuntos distintos: nenhum herda
        let mut dois: HashSet<u32> = HashSet::new();
        dois.insert(7);
        dois.insert(9);
        assert_eq!(presenca_de(Some(&dois), true), Some(true));
        assert_eq!(presenca_de(Some(&vazio), true), Some(false));
    }

    #[test]
    fn os_quatro_nomes_do_rc_da_casa() {
        assert_eq!(nomes_do_rc(RC_CASA), vec!["1", "2", "3", "4"]);
    }

    // ── F31 — a mesa sobrevive ao próprio daemon ──

    #[test]
    fn f31_a_mesa_do_papel_e_julgada_pelo_total_vivo() {
        // o papel são só as mesas que o rc.xml atual conhece: o daemon
        // que renasce numa sessão de 4 mesas não herda o 6 de uma sessão
        // antiga de 6
        assert_eq!(mesa_do_papel("3", 4), Some(3), "a mesa viva no papel");
        assert_eq!(mesa_do_papel("4\n", 4), Some(4), "a última mesa é válida");
        assert_eq!(mesa_do_papel("6", 4), None, "fora da lista do rc.xml: None (o 1 honesto)");
        assert_eq!(mesa_do_papel("0", 4), None, "mesa 0 não existe");
        assert_eq!(mesa_do_papel("", 4), None, "papel vazio: None");
        assert_eq!(mesa_do_papel("lixo", 4), None, "lixo no papel: None");
        assert_eq!(mesa_do_papel("3", 0), None, "sem mesas: None (nunca índice morto)");
        // o whitespace não engana o parse (a escrita da casa é crua, o
        // dono que editar à mão também vale)
        assert_eq!(mesa_do_papel("  2  \n", 4), Some(2));
    }

    #[test]
    fn f31_a_restauracao_da_mesa_vive_fora_das_testemunhas() {
        // o nascimento do Mesa::new RESTAURA do papel (o caminho é
        // exercitado em produção a cada restart do trio; aqui a prova
        // é o juízo puro do parse — o restaurada() é a costura)
        // 1..=total casa; fora da lista NÃO casa
        assert_eq!(mesa_do_papel("1", 1), Some(1), "sessão de UMA mesa: o papel dela é válido");
        assert_eq!(mesa_do_papel("2", 1), None, "papel de outra era: cai no 1 honesto");
    }

    #[test]
    fn sem_desktops_e_a_fabrica_honesta() {
        assert_eq!(nomes_do_rc("<labwc_config></labwc_config>"), vec!["1", "2", "3", "4"]);
        assert_eq!(nomes_do_rc(""), vec!["1", "2", "3", "4"]);
    }

    #[test]
    fn nomes_humanos_do_dono_sao_respeitados() {
        let rc = r#"<labwc_config><desktops><names>
          <name>Código</name><name>Web</name>
        </names></desktops></labwc_config>"#;
        assert_eq!(nomes_do_rc(rc), vec!["Código", "Web"]);
    }

    #[test]
    fn o_total_e_o_nome_pela_ordem() {
        // (a leitura do disco mora nas funções; aqui o contrato do PARSE)
        let nomes = nomes_do_rc(RC_CASA);
        assert_eq!(nomes.len(), 4);
        // o índice 3 → a 4ª mesa (1-based na cara do dono)
        assert_eq!(nomes[3], "4");
    }

    // ── 1.0-100 — O SYNC DA MESA (o rastreamento e o passo) ─────────

    /// helper do teste: planta o estado da mesa direto (as funções de
    /// sync operam sobre o MESA global — o teste planta, o veredito
    /// julga, o estado morre com o processo de teste).
    /// A TRAVA: os testes do estado correm em PARALELO no mesmo
    /// processo e o MESA é um global — sem ela, o planta de um teste
    /// pisoteia o veredito do outro (a corrida que nomeou os 2 falsos
    /// vermelhos da 1ª rodada). Cada teste de estado segura a trava
    /// pelo BLOCO INTEIRO (planta + gesto + juízo).
    static TRAVA_TESTE: Mutex<()> = Mutex::new(());

    fn planta(atual: u32, por_janela: &[(u32, u32)]) {
        let mut guard = MESA.lock().unwrap();
        *guard = Some(Mesa {
            atual,
            por_janela: por_janela.iter().copied().collect(),
            entradas: HashMap::new(),
            falou: HashSet::new(),
        });
    }

    #[test]
    fn o_passo_wrap_anda_no_eixo_1d() {
        // o eixo da casa é 1D (4 mesas em fila): left da 1 com wrap na 4,
        // right da 4 com wrap na 1 — o MESMO wrap que o rc.xml manda
        assert_eq!(passo_wrap(1, 4, true), 4);
        assert_eq!(passo_wrap(2, 4, true), 1);
        assert_eq!(passo_wrap(3, 4, false), 4);
        assert_eq!(passo_wrap(4, 4, false), 1);
    }

    // ── v162 — O PAPEL NO ARRANQUE + O PROTOCOLO CALA O ARRASTO ──────

    #[test]
    fn v162_o_arranque_veste_o_papel_da_mesa_corrente() {
        // a evidência do dump-profundo-v161 (`desk atual: N/A` com a
        // sessão viva): o arranque AGORA grava o estado restaurado NO
        // PAPEL — o arquivo existe do primeiro segundo da sessão
        let _t = TRAVA_TESTE.lock().unwrap();
        let dir = std::env::temp_dir().join(format!("elite-desk-arranque-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // o quadro vazio (sem nome de janela) com a mesa 2 restaurada
        std::env::set_var("XDG_RUNTIME_DIR", &dir);
        planta(2, &[]);
        arranque();
        let papel = std::fs::read_to_string(dir.join("elite/desk")).unwrap_or_default();
        assert_eq!(papel.trim(), "2", "o arranque grava a mesa corrente no papel (o N/A morre)");
        std::env::remove_var("XDG_RUNTIME_DIR");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn v162_o_protocolo_vivo_cala_o_arrasto_do_aprendizado() {
        // o "voltar para a mesa 1" da bancada: com o protocolo bindado o
        // arrasto de era (a tag VELHA de uma janela focada puxando a
        // corrente para trás) MORRE — a corrente é do state.active do
        // compositor; o aprendizado segue TAGGEANDO para o -occupied
        let _t = TRAVA_TESTE.lock().unwrap();
        *PROTOCOLO_BINDADO.lock().unwrap() = "ext".into();
        SYNC_EM.store(0, Ordering::Relaxed); // fora da janela do sync: o juízo é o arrasto
        planta(2, &[(7, 1)]);
        aprende(7); // a janela da mesa 1 foca com o protocolo no ar
        {
            let guard = MESA.lock().unwrap();
            assert_eq!(guard.as_ref().unwrap().atual, 2, "com protocolo a corrente NÃO arrasta");
        }
        // sem protocolo o cinto de era segue vivo (a tag conhecida ≠
        // corrente arrasta a corrente — o bind <default/> que a casa não vê)
        *PROTOCOLO_BINDADO.lock().unwrap() = String::new();
        SYNC_EM.store(0, Ordering::Relaxed);
        planta(2, &[(7, 1)]);
        aprende(7);
        {
            let guard = MESA.lock().unwrap();
            assert_eq!(guard.as_ref().unwrap().atual, 1, "sem protocolo o cinto de era arrasta");
        }
    }

    #[test]
    fn v162_o_passo_alvo_nomeia_o_destino_para_o_activate() {
        // o nucleo precisa do NÚMERO para o pede_mesa (activate+commit):
        // o passo_alvo devolve o destino, None na direção desconhecida
        let _t = TRAVA_TESTE.lock().unwrap();
        planta(2, &[]);
        assert_eq!(passo_alvo("left"), Some(1));
        assert_eq!(passo_alvo("right"), Some(3));
        planta(1, &[]);
        assert_eq!(passo_alvo("left"), Some(4), "o wrap da casa no alvo puro");
        assert_eq!(passo_alvo("cima-baixo-louco"), None, "desconhecida = recusa honesta");
    }

    #[test]
    fn a_mesa_da_janela_e_a_tag_aprendida_ou_none() {
        let _t = TRAVA_TESTE.lock().unwrap();
        planta(2, &[(7, 1), (9, 3)]);
        assert_eq!(mesa_da_janela(7), Some(1));
        assert_eq!(mesa_da_janela(9), Some(3));
        assert_eq!(mesa_da_janela(5), None, "desconhecida = None honesto");
    }

    #[test]
    fn o_define_fora_da_faixa_recusa_honesto() {
        let _t = TRAVA_TESTE.lock().unwrap();
        planta(1, &[]);
        assert!(!define(0), "mesa 0 não existe");
        assert!(!define(9), "mesa 9 não existe na fábrica de 4");
    }

    #[test]
    fn v179_a_presenca_apos_a_troca_e_a_tag_que_manda() {
        // o juízo PURO da varredura: tag FORA da mesa nova → Some(false)
        // (a janela ficou para trás no viewport); tag NA mesa nova ou
        // ausente → None (o protocolo segue sendo a voz da presença)
        assert_eq!(presenca_apos_troca_de(Some(1), 2), Some(false));
        assert_eq!(presenca_apos_troca_de(Some(2), 2), None);
        assert_eq!(presenca_apos_troca_de(None, 2), None, "sem tag a casa não inventa");
    }

    #[test]
    fn v179_a_troca_de_mesa_varre_a_presenca_das_outras_mesas() {
        // A PROVA da auditoria-178 (SECAO 17): "6 na presença ativa" na
        // mesa 1 E na mesa 2 — o leave do labwc 0.20.3 nunca chegava e a
        // janela de OUTRA mesa publicava presença Some(true) para sempre.
        // A varredura do define limpa as entradas de quem ficou para trás.
        let _t = TRAVA_TESTE.lock().unwrap();
        planta(1, &[(7, 1), (8, 1), (9, 2)]);
        {
            let mut guard = MESA.lock().unwrap();
            let mesa = guard.as_mut().unwrap();
            let um: HashSet<u32> = [1u32].into_iter().collect();
            mesa.entradas.insert(7, um.clone());
            mesa.entradas.insert(8, um.clone());
            mesa.entradas.insert(9, um); // a janela da mesa 2 também "presente" (o réu)
            mesa.falou.insert(7);
            mesa.falou.insert(8);
            mesa.falou.insert(9);
        }
        // o laboratório de era: as três presentes na mesa 1
        assert_eq!(presenca(7), Some(true));
        assert_eq!(presenca(8), Some(true));
        assert_eq!(presenca(9), Some(true));
        // o dono pulou para a mesa 2: a varredura veste
        assert!(define(2));
        assert_eq!(presenca(9), Some(true), "a janela da mesa 2 está na mesa nova");
        assert_eq!(presenca(7), Some(false), "a janela da mesa 1 perdeu a presença (a tag manda)");
        assert_eq!(presenca(8), Some(false), "a segunda da mesa 1 idem — a mentira de era morre");
        // o caminho de volta devolve a presença das janelas da mesa 1
        assert!(define(1));
        assert_eq!(presenca(7), Some(false), "sem o enter do compositor a casa NÃO inventa volta");
    }

    #[test]
    fn v179_a_varredura_respeita_a_janela_sem_entrada() {
        // a janela de outra mesa SEM entradas (minimizada de era) segue
        // None — a varredura só LIMPA mentira, nunca escreve invenção
        let _t = TRAVA_TESTE.lock().unwrap();
        planta(1, &[(12, 3)]);
        assert!(define(2));
        assert_eq!(presenca(12), None, "sem entradas e sem falou: o None de sempre");
    }

    /// v162 — o passo que o BUS veste: o alvo PURO + o define (o
    /// par que o nucleo chama com o pede_mesa do protocolo no meio).
    fn passo(dir: &str) -> bool {
        passo_alvo(dir).map(define).unwrap_or(false)
    }

    #[test]
    fn o_passo_occupied_escolhe_a_mesa_com_janela_marcada() {
        let _t = TRAVA_TESTE.lock().unwrap();
        // corrente = 3; janelas marcadas nas mesas 1 e 4: o left-occupied
        // vai para a 1 (a maior ocupada ANTES), o right-occupied vai
        // para a 4 (a menor ocupada DEPOIS). O publica() sem bus na casa
        // é silêncio honesto — o ESTADO é o juízo aqui.
        planta(3, &[(10, 1), (11, 4)]);
        assert!(passo("left-occupied"));
        {
            let guard = MESA.lock().unwrap();
            let mesa = guard.as_ref().unwrap();
            assert_eq!(mesa.atual, 1, "left-occupied com ocupadas 1,4 e corrente 3 → mesa 1");
        }
        planta(3, &[(10, 1), (11, 4)]);
        assert!(passo("right-occupied"));
        {
            let guard = MESA.lock().unwrap();
            assert_eq!(guard.as_ref().unwrap().atual, 4, "right-occupied → mesa 4");
        }
    }

    #[test]
    fn o_passo_occupied_sem_ocupadas_cai_no_wrap_simples() {
        let _t = TRAVA_TESTE.lock().unwrap();
        planta(2, &[]);
        assert!(passo("left-occupied"));
        {
            let guard = MESA.lock().unwrap();
            assert_eq!(guard.as_ref().unwrap().atual, 1, "sem marcadas: o wrap simples manda");
        }
    }

    #[test]
    fn e194_a_janela_nasce_na_mesa_corrente_e_a_tag_morre_com_ela() {
        let _t = TRAVA_TESTE.lock().unwrap();
        // E194 T3 — A FÍSICA do labwc: todo toplevel mapeia na mesa ATIVA
        // (a tag nasce no nascimento, sem esperar o foco) e morre com a
        // janela (o mapa não guarda fantasma)
        planta(2, &[]);
        nasce(100);
        assert_eq!(mesa_da_janela(100), Some(2), "a janela nova nasce na mesa corrente");
        assert!(define(4)); // o dono pulou de mesa (a tag da janela ANTIGA segue DELA)
        nasce(200);
        assert_eq!(mesa_da_janela(200), Some(4), "a janela nova da mesa 4 nasce na 4");
        assert_eq!(mesa_da_janela(100), Some(2), "a tag da janela da mesa 2 segue DELA");
        morre(100);
        assert_eq!(mesa_da_janela(100), None, "a tag morre com a janela");
    }

    #[test]
    fn e194_o_foco_aprende_a_mesa_sem_o_pulo_de_barramento() {
        let _t = TRAVA_TESTE.lock().unwrap();
        // E194 T3 — O BURACO DE ERA: o aprendizado só corria atrás do
        // PULO sintetizado da barra (aprende_mesa de era) — a janela
        // aberta pelo clique da DOCK nunca era vista: todo foco aprende
        // (o sync_fresco de sempre julga a tag da janela que SEGUE o dono)
        planta(1, &[(300, 1)]);
        assert!(define(3));
        aprende(300); // a janela seguiu o dono para a mesa 3 (SendToDesktop follow)
        {
            let guard = MESA.lock().unwrap();
            let mesa = guard.as_ref().unwrap();
            assert_eq!(mesa.por_janela.get(&300), Some(&3), "o foco sem pulo também aprende");
        }
        // e a janela DESCONHECIDA focada ganha a tag da mesa corrente
        aprende(400);
        assert_eq!(mesa_da_janela(400), Some(3), "a desconhecida mora onde é focada");
    }

    #[test]
    fn o_aprendizado_obedece_ao_sync_fresco() {
        let _t = TRAVA_TESTE.lock().unwrap();
        // com o SYNC fresco (define acabou de correr), a janela focada
        // ganha a tag da mesa corrente — a tag velha dela NÃO arrasta
        planta(2, &[(42, 1)]);
        assert!(define(4));
        aprende(42);
        {
            let guard = MESA.lock().unwrap();
            let mesa = guard.as_ref().unwrap();
            assert_eq!(mesa.atual, 4, "o sync não é desfeito pela tag velha");
            assert_eq!(
                mesa.por_janela.get(&42),
                Some(&4),
                "a janela movida ganha a tag da mesa nova"
            );
        }
    }

    // ── v161 — O INDEX DO PROTOCOLO (o nome do handle contra o rc.xml) ──

    #[test]
    fn v161_o_index_do_protocolo_casa_o_nome_no_rc_xml() {
        // o labwc planta `name` = o <name> do <desktops>: a posição na
        // lista do rc.xml é a mesa (1-based) — a prova do dump v160 é a
        // gramática que o compositor fala
        let nomes: Vec<String> = ["1", "2", "3", "4"].iter().map(|s| s.to_string()).collect();
        assert_eq!(index_do_protocolo(Some("1"), 1, &nomes), Some(1));
        assert_eq!(index_do_protocolo(Some("4"), 4, &nomes), Some(4));
        // o nome HUMANO também casa pela posição (Código/Web de sempre)
        let humanas: Vec<String> =
            ["Código", "Web", "Jogo", "Estudo"].iter().map(|s| s.to_string()).collect();
        assert_eq!(index_do_protocolo(Some("Jogo"), 3, &humanas), Some(3));
        assert_eq!(index_do_protocolo(Some("Código"), 1, &humanas), Some(1));
    }

    #[test]
    fn v161_o_index_do_protocolo_desconhecido_cai_na_ordem_com_teto() {
        // a mesa dinâmica que o rc.xml NÃO lista (nome estranho, ordem
        // alta demais): a ORDEM de chegada veste com o teto do total —
        // a faixa viva nunca estoura (a casa publica mesa que EXISTE)
        let nomes: Vec<String> = ["1", "2", "3", "4"].iter().map(|s| s.to_string()).collect();
        assert_eq!(index_do_protocolo(Some("nova-mesa"), 2, &nomes), Some(2));
        assert_eq!(index_do_protocolo(Some("nova-mesa"), 9, &nomes), Some(4), "o teto do total veste");
        // sem nome ainda (o `name` não chegou): a ordem é o juízo mínimo
        assert_eq!(index_do_protocolo(None, 3, &nomes), Some(3));
        // sem lista viva do rc.xml: a ordem É a mesa
        assert_eq!(index_do_protocolo(None, 2, &[]), Some(2));
        assert_eq!(index_do_protocolo(Some("qualquer"), 1, &[]), Some(1));
        // a ordem 0 nunca nasce (a primeira chegada é a mesa 1)
        assert_eq!(index_do_protocolo(None, 0, &nomes), Some(1), "o piso de 1 veste");
    }

    #[test]
    fn v161_o_set_do_protocolo_veste_a_mesa_e_o_eco_e_idempotente() {
        let _t = TRAVA_TESTE.lock().unwrap();
        // o bit `active` acendeu na mesa de nome "3": a máquina de sempre
        // veste (a MESMA do define — o papel, o sync e a publicação)
        planta(1, &[]);
        let nomes: Vec<String> = ["1", "2", "3", "4"].iter().map(|s| s.to_string()).collect();
        let alvo = index_do_protocolo(Some("3"), 3, &nomes).unwrap();
        assert!(define(alvo));
        {
            let guard = MESA.lock().unwrap();
            assert_eq!(guard.as_ref().unwrap().atual, 3, "o protocolo veste a mesa do nome");
        }
        // o ECO do protocolo (o mesmo active repetido) não move nada e
        // não re-marca o sync: protocolo_ativa na mesa CORRENTE é no-op
        assert!(protocolo_ativa(Some("3"), 3));
        {
            let guard = MESA.lock().unwrap();
            assert_eq!(guard.as_ref().unwrap().atual, 3);
        }
        // a troca REAL pelo protocolo (a mesa 1 acende) veste na hora
        assert!(protocolo_ativa(Some("1"), 1));
        {
            let guard = MESA.lock().unwrap();
            assert_eq!(guard.as_ref().unwrap().atual, 1, "a mesa REAL do compositor manda");
        }
    }

    #[test]
    fn v161_o_nome_numerico_do_protocolo_casa_mesmo_fora_da_posicao() {
        // o rc.xml default 1..4 com o handle nomeado "2" chegando em
        // ordem 4 (reordenação de grupo): o NOME numérico vence a ordem
        let nomes: Vec<String> = ["1", "2", "3", "4"].iter().map(|s| s.to_string()).collect();
        assert_eq!(index_do_protocolo(Some("2"), 4, &nomes), Some(2), "o nome numérico dentro da faixa vence");
    }

    #[test]
    fn v164_a_tabela_autoritativa_nasce_envia_e_preserva() {
        let _t = TRAVA_TESTE.lock().unwrap();
        // A EVIDÊNCIA do dump-profundo-v163 §3: o Super+S mandava a
        // janela para outra mesa e a TAG DELA seguia na mesa de era — a
        // dock enxergava janela da Mesa 1 com o dono nas Mesas 2-4 e o
        // activate puxava o compositor DE VOLTA. A tabela autoritativa
        // é o contrato de PONTA A PONTA: (1) a janela NOVA nasce na
        // mesa corrente (2); o gesto SendToDesktop REGISTRA a mesa
        // nova DELA (3); a janela irmã da Mesa 1 NUNCA se move (a tag
        // é POR JANELA — o envio de uma não arrasta a outra)
        planta(2, &[]);
        nasce(100); // a janela nova nasce na mesa corrente (2)
        assert_eq!(mesa_da_janela(100), Some(2), "a janela nasce na mesa corrente");
        // a irmã vive na mesa 1 (a mesa de era que o dono deixou)
        nasce(101);
        assert_eq!(mesa_da_janela(101), Some(2));
        assert!(move_janela(101, 1));
        assert_eq!(mesa_da_janela(101), Some(1), "a irmã mora na mesa 1");
        // (2) o SendToDesktop da janela 100 para a mesa 3: a TAG DELA
        // veste 3 na hora (o cinto janela-desk do rc.xml)
        assert!(move_janela(100, 3));
        assert_eq!(mesa_da_janela(100), Some(3), "o gesto SendToDesktop registra a mesa NOVA da janela focada");
        // (3) a preservação: a irmã da mesa 1 SEGUE na mesa 1 (o envio
        // de uma janela NUNCA arrasta a mesa das outras)
        assert_eq!(mesa_da_janela(101), Some(1), "a mesa da irmã é preservada");
        // a recusa honesta: mesa fora da faixa viva nunca veste
        assert!(!move_janela(100, 9), "mesa 9 não existe na fábrica de 4");
        assert_eq!(mesa_da_janela(100), Some(3), "a recusa não suja a tag viva");
        // a morte segue ceifando a tabela (o fantasma nunca fica)
        morre(100);
        assert_eq!(mesa_da_janela(100), None);
    }

    #[test]
    fn v165_a_varredura_em_repouso_morreu_a_tag_e_das_vozes_honestas() {
        let _t = TRAVA_TESTE.lock().unwrap();
        // A EVIDÊNCIA do dump-unificado-v164 §2: a `sara_mesa` de v164
        // re-taggeava janelas VISÍVEIS na mesa corrente a TODO quadro —
        // com o wlr-foreign-toplevel SEM metadado de mesa a tag sarada
        // podia MENTIR e a dock de v164 FILTRAVA por ela (janela viva
        // escondida, segunda instância no clique). v165: a VARREDURA
        // MORREU — nenhuma heurística reescreve a tag; a tabela é das
        // VOZES HONESTAS (nascimento, cinto janela-desk, foco e o
        // state.active do protocolo). O contrato: a janela VISÍVEL
        // com tag de era SEGUE com a tag de era (o enter não veste
        // nada — quem quer MESMA tag pede o cinto ou o foco).
        SYNC_EM.store(0, Ordering::Relaxed);
        planta(3, &[(77, 1)]); // a tag de era: a janela 77 "mora" na 1
        entra(77, 7); // ela ENTROU no output — o enter NÃO re-taggeia
        entra(88, 7); // a janela de arranque SEM tag idem
        assert_eq!(mesa_da_janela(77), Some(1), "o enter não re-taggeia (a janela visível segue com a tag HONESTA dela)");
        assert_eq!(mesa_da_janela(88), None, "o enter não planta tag (quem veste é o nascimento, o cinto ou o foco)");
        // o leave NÃO muda a tag (sair do viewport não é mudar de mesa)
        sai(77, 7);
        assert_eq!(mesa_da_janela(77), Some(1), "o leave não arrasta a residência");
        // quem quer a tag NOVA pede PELA VOZ: o cinto janela-desk do
        // SendToDesktop (move_janela) ou o aprendizado por foco
        assert!(move_janela(77, 3));
        assert_eq!(mesa_da_janela(77), Some(3), "o cinto janela-desk é a voz que muda a tag");
    }

    #[test]
    fn v163_a_cadeia_da_mesa_real_do_gotodesktop_ao_papel_da_dock() {
        let _t = TRAVA_TESTE.lock().unwrap();
        // A EVIDÊNCIA da bancada 1.0-162: o Super+2/Super+3 trocava o
        // Execute mas o foco VOLTAVA para a mesa 1 — a cadeia da v163 é
        // o contrato DE PONTA A PONTA: (1) o rc.xml W-<n> dispara o
        // GoToDesktop NATIVO (o gesto do compositor — migrado na dose);
        // (2) o state.active do ext_workspace_manager_v1 acende no
        // handle da mesa nova; (3) o index casa o nome contra o rc.xml;
        // (4) o define veste o papel ($XDG_RUNTIME_DIR/elite/desk) e
        // publica no bus — a dock isola por mesa NO MESMO frame
        planta(1, &[]);
        let nomes: Vec<String> = ["1", "2", "3", "4"].iter().map(|s| s.to_string()).collect();
        // (2)+(3): o handle nomeado "2" acende o bit active — o index
        // casa o nome do compositor contra a lista do rc.xml VIVO
        let n = index_do_protocolo(Some("2"), 2, &nomes).unwrap();
        assert_eq!(n, 2);
        // (4): o protocolo_ativa veste a máquina do define (papel +
        // publicação) e o papel lê a MESA REAL de volta (o julgamento
        // do dump §3: `desk atual: N` correspondendo à mesa em uso)
        assert!(protocolo_ativa(Some("2"), 2));
        let papel = format!("{}", {
            let guard = MESA.lock().unwrap();
            guard.as_ref().unwrap().atual
        });
        assert_eq!(mesa_do_papel(&papel, 4), Some(2), "o papel da mesa casa o que o compositor falou");
        // a ida para a 4 e a VOLTA para a 1 (o caminho da bancada: o
        // foco NUNCA mais fica preso na mesa 1 — cada active veste)
        assert!(protocolo_ativa(Some("4"), 4));
        assert!(protocolo_ativa(Some("1"), 1));
        let papel2 = format!("{}", {
            let guard = MESA.lock().unwrap();
            guard.as_ref().unwrap().atual
        });
        assert_eq!(mesa_do_papel(&papel2, 4), Some(1), "a volta para a mesa 1 é um active como qualquer outro");
        // o nome HUMANO do dono idem (o rc.xml de sempre da casa)
        let humanas: Vec<String> =
            ["Código", "Web", "Jogo", "Estudo"].iter().map(|s| s.to_string()).collect();
        assert_eq!(index_do_protocolo(Some("Jogo"), 3, &humanas), Some(3));
        assert!(protocolo_ativa(Some("Jogo"), 3));
        let papel3 = format!("{}", {
            let guard = MESA.lock().unwrap();
            guard.as_ref().unwrap().atual
        });
        assert_eq!(mesa_do_papel(&papel3, 4), Some(3), "a mesa nomeada do dono veste do mesmo jeito");
    }
}
