//! A GRAMÁTICA DE CASAMENTO da dock: o snapshot tipado, a norma do
//! travessão, o matching estrito com fronteira e o anel de ciclo por
//! id.

// ELITE · craft-dock-rs — sock.rs (2.0 Fase 2). O CLIENTE DO BUS VIVO:
// o fio da dock é o /run/user/$UID/elite/bus.sock do elite-daemon (o
// toplevel.sock do craft-toplevel.c morreu com o binário de C). O
// protocolo no fio é o quadro da casa (4B LE + JSON da BusMsg) e a
// LÍNGUA é a do elite-core: Windows (a ORDEM é o anel MRU — o rank
// da dock nasce do índice), Req::Activate/Minimize/Close por id e o
// Ack que ecoa o pedido.
//
// O PORTO DA DOCK v2:
//   · a THREAD DE FUNDO da UI (ui.rs) assina o bus com o BusClient da
//     fundação (Hello + reconexão 5→20→100ms E135 embutida): cada
//     `Windows` publicado vira Snapshot no canal mpsc — o botão da
//     janela que FECHOU some NO MESMO frame (o evento chega da fonte);
//   · os VERBES do clique são clientes CURTOS (connect a unix socket
//     custa µs — a gramática da casa desde o C): Hello + Req + Ack,
//     morte em 1s — a LIST fresca no clique (a prova E135) e o verbo
//     confirmado são round-trips síncronos de verdade.
//
// As flags da casa seguem (1=maximized · 2=minimized · 4=activated ·
// 8=fullscreen) e a GRAMÁTICA DE CASAMENTO é a mesma de sempre (a
// inteligência da dock não mudou de endereço).
// Tudo aqui é std-only e TESTADO contra um daemon FALSO que fala o
// protocolo do bus (o parsing é função pura).
use std::collections::HashMap;

/// Flags do protocolo (o mapa do daemon — ver cabeçalho).
/// v186 (P1.2) — o F_MAXIMIZED voltou: o menu da dock lê o estado do
/// alvo para alternar Maximizar/Restaurar e a janela maxizada não mente.
#[cfg_attr(not(feature = "gui"), allow(dead_code))] // o leitor mora na ui.rs (gui)
pub const F_MAXIMIZED: u32 = 1;
pub const F_MINIMIZED: u32 = 2;
pub const F_ACTIVATED: u32 = 4;
#[cfg_attr(not(feature = "gui"), allow(dead_code))] // o leitor mora na ui.rs (gui)
pub const F_FULLSCREEN: u32 = 8;

/// Uma janela REAL da sessão (a entrada do snapshot).
#[derive(Debug, Clone, Default)]
pub struct WindowEntry {
    pub id: u64,
    pub flags: u32,
    pub rank: u32,
    pub app_id: String,
    pub title: String,
    /// Tag aprendida pelo daemon; é a queda honesta quando a presença do
    /// protocolo ainda não falou ou quando a janela está minimizada.
    pub desk: Option<u32>,
    /// Presença reportada por `output_enter`/`output_leave`; combinada
    /// com `desk` por `na_mesa_viva` no guard do toggle do clique (v165
    /// — nenhum filtro de mesa esconde janela da vista).
    pub on_current_workspace: Option<bool>,
}

/// O snapshot LIST: janelas por id + a janela focada (0 = nenhuma).
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub windows: HashMap<u64, WindowEntry>,
    pub focused: u64,
}

/// A decisão pura da presença na mesa ativa:
///   · a PRESENÇA do protocolo diz Some(true) — o compositor VIU a
///     janela no viewport (a verdade máxima); OU
///   · a janela está MINIMIZADA — ela SAIU de todos os outputs POR
///     NATUREZA (não por troca de mesa): a TAG desk é a única morada
///     dela; tag == mesa corrente (ou tag desconhecida) conta como na
///     mesa; OU
///   · o protocolo CALOU (None): a TAG decide — tag da corrente ou
///     desconhecida = na mesa (presumido), tag de outra = fora.
pub fn na_mesa_viva(w: &WindowEntry, mesa: u32) -> bool {
    if w.on_current_workspace == Some(true) {
        return true;
    }
    if w.flags & F_MINIMIZED != 0 {
        // a minimizada mora na TAG (a presença dela sempre é Some(false)
        // — sair do viewport é o jeito dela de existir)
        return match w.desk {
            Some(d) => d == mesa,
            None => true, // desconhecida na mesa corrente = presumida (v165)
        };
    }
    if w.on_current_workspace == Some(false) {
        return false; // o protocolo VIU ela fora: outra mesa
    }
    // o protocolo calou (None): a TAG é a queda honesta
    match w.desk {
        Some(d) => d == mesa,
        None => true, // a lei v165: o desconhecido é presumido vivo
    }
}

/// v186 (P1.2) — OS QUATRO ESTADOS DO INDICADOR, puros (o ui.rs só
/// veste as classes no botão):
///   · running    — existe janela do app (em qualquer mesa);
///   · focused    — alguma janela ativada e não minimizada;
///   · minimized  — TODAS as janelas do app minimizadas;
///   · outra-mesa — nenhuma janela está na mesa viva (`na_mesa_viva`).
pub fn estados_indicador(snap: &Snapshot, wids: &[u64], mesa: u32) -> (bool, bool, bool, bool) {
    let tem = !wids.is_empty();
    let mut focada = false;
    let mut todas_min = tem;
    let mut nenhuma_na_mesa = tem;
    for id in wids {
        let Some(w) = snap.windows.get(id) else {
            todas_min = false;
            nenhuma_na_mesa = false;
            continue;
        };
        if w.flags & F_ACTIVATED != 0 && w.flags & F_MINIMIZED == 0 {
            focada = true;
        }
        if w.flags & F_MINIMIZED == 0 {
            todas_min = false;
        }
        if na_mesa_viva(w, mesa) {
            nenhuma_na_mesa = false;
        }
    }
    (tem, focada, todas_min, nenhuma_na_mesa)
}

/// Converte o `Windows` do bus em Snapshot da dock (puro — o teste
/// alimenta a lista da casa direto). A ORDEM é o anel MRU (índice 0 =
/// topo): o rank nasce da posição; a focada é a flag; o título vazio
/// do bus (None) vira string vazia (a gramática interna da dock).
pub fn de_bus_windows(windows: &[elite_core::WindowInfo]) -> Snapshot {
    let mut snap = Snapshot::default();
    for (rank, w) in windows.iter().enumerate() {
        let mut flags = 0u32;
        if w.maximized {
            flags |= F_MAXIMIZED;
        }
        if w.minimized {
            flags |= F_MINIMIZED;
        }
        if w.focused {
            flags |= F_ACTIVATED;
            snap.focused = w.id as u64;
        }
        if w.fullscreen {
            flags |= F_FULLSCREEN;
        }
        snap.windows.insert(
            w.id as u64,
            WindowEntry {
                id: w.id as u64,
                flags,
                rank: rank as u32,
                app_id: w.app_id.clone(),
                title: w.title.clone().unwrap_or_default(),
                desk: w.desk,
                on_current_workspace: w.on_current_workspace,
            },
        );
    }
    snap
}

// ── a gramática de casamento da casa (v2.10.0→v2.10.6) ────────────────

/// v2.10 — as 3 formas canônicas de um candidato (original, minúscula,
/// título): o casamento de era era exato e case-sensitive ("Brave-
/// browser" nunca casava com "brave-browser" — o foco hoje é NATIVO do
/// protocolo no elite-daemon, mas a gramática de candidatos segue a
/// lei de sempre). Dedup na ordem.
/// (2.0 E143-corrige: a gramática só veste os TESTES de casamento —
/// a casa em produção casa pelo norm/resolve; cfg(test) com voz)
#[cfg(test)]
pub fn case_variants(c: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in [c.to_string(), c.to_lowercase(), title_case(c)] {
        if !v.is_empty() && !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

/// E134 — A NORMALIZAÇÃO DO TRAVESSÃO da casa para o CASAMENTO de
/// janelas: minúsculas + '_' equivale a '-'. O caso cravado pelo dono
/// (dump 1.0-80): o pin `hydra_plus.desktop` (stem "hydra_plus") e o
/// app_id do compositor "hydra-plus" são O MESMO app — sem a norma, o
/// exato e o near falham nos DOIS sentidos e o app aberto nascia botão
/// RAW duplicado ao lado do pin. A norma é AQUI (camada de casamento)
/// e não no fold do icons.rs (a chave de ÍCONE segue a gramática dela).
/// E195-b T3 — A NORM DE UM FÔLEGO (a diretriz byte a byte: o
/// `to_lowercase().replace()` de era alocava DUAS strings por chamada
/// no caminho de TODO evento de janela — o buffer ÚNICO nasce com a
/// capacidade do original, cada byte vira minúsculo e o '_' veste o
/// '-' no MESMO passe; o verbo é o mesmo, a conta é a metade).
pub fn norm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ch == '_' {
            out.push('-');
        } else {
            for min in ch.to_lowercase() {
                out.push(min);
            }
        }
    }
    out
}

/// O title() do Python (cada palavra capitalizada, resto minúsculo).
/// (idem E143-corrige: só veste os testes da gramática)
#[cfg(test)]
fn title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut cap = true;
    for ch in s.chars() {
        if ch.is_alphanumeric() {
            if cap {
                out.extend(ch.to_uppercase());
                cap = false;
            } else {
                out.extend(ch.to_lowercase());
            }
        } else {
            out.push(ch);
            cap = true;
        }
    }
    out
}

/// v2.10.6 — contenção ≥4 chars COM FRONTEIRA: 'brave' ⊂ 'brave-
/// browser' casa (o '-' é fronteira), mas 'foot' ⊂ 'footclient' NÃO
/// (letra colada é outro app). Vale nos DOIS sentidos. A fronteira é
/// o caractere colado na ocorrência não ser letra/número.
pub fn near_match(a: &str, c: &str) -> bool {
    if a.chars().count() < 4 || c.chars().count() < 4 {
        return false;
    }
    for (x, y) in [(c, a), (a, c)] {
        // 1.0-103 — while let duplo (a clippy-lente da auditoria): os
        // dois breaks viram a condição do laço
        let mut from = 0usize;
        while let (Some(hay), Some(rel)) = (y.get(from..), y.get(from..).and_then(|h| h.find(x))) {
            let i = from + rel;
            let _ = hay; // a fatia do par (o juízo usa y direto abaixo)
            let before_ok = y[..i].chars().next_back().is_none_or(|ch| !ch.is_alphanumeric());
            let after_ok = y[i + x.len()..].chars().next().is_none_or(|ch| !ch.is_alphanumeric());
            if before_ok && after_ok {
                return true;
            }
            from = i + 1;
        }
    }
    false
}

/// E198 T5 — O CANÔNICO DE APP_ID DA CASA (a bancada 1.0-115
/// fotografou: `raw entrou: brave-origin` + `guard liberado:
/// brave-browser.desktop morreu sem mapear` — o PACOTE da casa chama
/// o binário de brave-origin e o .desktop é o brave-browser.desktop
/// de sempre: o app_id vivo diverge do desktop-id por UM hífen e
/// nenhuma gramática de era (exata/stem/near) casava os dois — o
/// ícone ficava ÓRFÃO e o guard do lançamento expirava solto ao
/// voltar das mesas 2/3/4). O dicionário canônico casa o par em
/// TODAS as comparações da dock: a janela do navegador VESTE o pin de
/// sempre e o foco acha a janela EXISTENTE (nunca uma instância
/// nova). A régua é a norma de sempre + o par nomeado.
pub fn canon(id: &str) -> String {
    let n = norm(id);
    match n.as_str() {
        "brave-origin" => "brave-browser".to_string(),
        _ => n,
    }
}

/// O STEM de um app_id composto ("org.xfce.Thunar" → "thunar"; vazio
/// para id vazio).
pub fn stem_of(app_id: &str) -> &str {
    if app_id.is_empty() {
        ""
    } else {
        app_id.rsplit('.').next().unwrap_or("")
    }
}

// v165 — O casamento de identidade cobre o app INTEIRO, em TODAS as
// mesas (a lição do dump-unificado-v164 §2, reprovada de novo na v174:
// filtrar janela por mesa ESCONDE app aberto). NENHUM consumidor da
// UI filtra janela por mesa — os pins cobrem as janelas do app onde
// quer que morem e o raw duplicado nunca nasce.

/// F10 (1.0-129) — O RAW QUE DUPLICARIA UM PIN NUNCA NASCE (a prova do
/// dump-128: `raw entrou: firefox` ao lado do firefox.desktop fixado —
/// ao trocar de mesa ou abrir janela auxiliar, a janela do firefox em
/// OUTRA mesa não contava como coberta pelo pin e nascia um SEGUNDO
/// botão idêntico). O juízo puro (a porta dos testes): o app_id
/// canônico da janela (e o stem dele) casa o desktop-id de UM pin —
/// `firefox` / `firefox.desktop` / `org.mozilla.firefox` são O MESMO
/// app pela gramática da casa (a norma do travessão, o stem composto e
/// a contenção com fronteira do near_match). Múltiplas janelas ou
/// eventos raw do mesmo app JAMAIS geram ícones duplicados.
pub fn raw_duplica_pin(app_id: &str, pin_ids: &[String]) -> bool {
    if app_id.trim().is_empty() {
        return false;
    }
    let a = canon(app_id);
    let stem_a = norm(stem_of(&a));
    if stem_a.is_empty() {
        return false;
    }
    pin_ids.iter().any(|did| {
        let d = canon(did.strip_suffix(".desktop").unwrap_or(did));
        let stem_d = norm(stem_of(&d));
        stem_a == stem_d
            || (!stem_d.is_empty() && near_match(&stem_a, &stem_d))
            || near_match(&a, &d)
    })
}

/// v2.10.3→v2.10.6 — as janelas REAIS de um app no snapshot: app_id
/// casa os candidatos (case-insensitive: exato, STEM composto, ou
/// contenção com fronteira) OU o título contém o nome de exibição
/// (último recurso — SÓ quando strict=false; a lei E36: o verbo
/// DESTRUTIVO nunca casa por título). Devolve ids ORDENADOS.
pub fn windows_of_key(
    snap: &Snapshot,
    candidates: &[String],
    display_name: &str,
    strict: bool,
) -> Vec<u64> {
    // E134 — o casamento NASCE NORMALIZADO ('_' == '-'): hydra_plus
    // casa hydra-plus em TODAS as formas (exato, stem, near) — o
    // agrupamento de pin + aberto em UM só ícone é a ordem do dono.
    let cands: Vec<String> = candidates.iter().map(|c| canon(c)).collect();
    let name = norm(display_name.trim());
    let mut out = Vec::new();
    for w in snap.windows.values() {
        let a = canon(&w.app_id);
        // E195-b T3 — O TÍTULO É LAZY (a diretriz byte a byte: o título
        // da janela só veste a norma QUANDO o fallback por nome pode
        // conversar — no strict ele NUNCA nasce, um aloc a menos por
        // janela por evento)
        let stem = norm(stem_of(&a));
        let near = cands.iter().any(|c| near_match(&a, c));
        // E195 T4 — O MATCHING ESTRITO (a diretriz: exata por app_id /
        // StartupWMClass / binário Exec ANTES de qualquer fallback
        // parcial — e o fallback de título veste a FRONTEIRA DE PALAVRA
        // do near_match contra o NOME DE EXIBIÇÃO: o contains() cru de
        // era casava QUALQUER substring (a janela do foot virava do
        // Warehouse na agrupação fuzzy); a palavra inteira com
        // fronteira é o mínimo honesto)
        let titulo_casa = !strict
            && !name.is_empty()
            && near_match(&norm(&w.title), &name);
        if cands.iter().any(|c| c == &a)
            || (!stem.is_empty() && cands.iter().any(|c| c == &stem))
            || near
            || titulo_casa
        {
            out.push(w.id);
        }
    }
    out.sort_unstable();
    out
}

/// As janelas do botão RAW (o _raw_windows do Python): app_id == chave
/// OU stem == chave OU contenção com fronteira; sem app_id, a chave
/// veio do título e casa no título (fora do strict — lei E36).
pub fn raw_windows(snap: &Snapshot, key: &str, strict: bool) -> Vec<u64> {
    // E134 — a norma do travessão ('_' == '-') vale TAMBÉM no raw: a
    // janela "hydra-plus" veste a chave "hydra_plus" que o comm cravou
    let k = canon(key);
    let mut out = Vec::new();
    for w in snap.windows.values() {
        let a = canon(&w.app_id);
        let stem = norm(stem_of(&a));
        // o RAW é EXATO por desenho (a lei E130 do botão cru): o app_id
        // inteiro OU o stem — o near_match de subdomínio ('kolunmi'
        // dentro de 'io.github.kolunmi.bazaar') NÃO casa: o raw não
        // adivinha, só veste a chave que o comm cravou
        // E195-b T3 — o título LAZY idem do windows_of_key (o strict e
        // o app_id vivo NUNCA pagam a norma do título)
        if (!a.is_empty() && (a == k || (stem == k && !stem.is_empty())))
            || (!strict
                && a.is_empty()
                && !k.is_empty()
                && norm(&w.title).contains(&k))
        {
            out.push(w.id);
        }
    }
    out.sort_unstable();
    out
}

/// v2.10.1 — a próxima janela DO APP (o anel por id): a última que
/// NÓS focamos, senão a focada de verdade, senão a mais recente (o
/// menor rank = topo do MRU do daemon — a semântica do alt-tab).
pub fn cycle_next(snap: &Snapshot, wids: &[u64], last_act: Option<u64>) -> Option<u64> {
    if wids.is_empty() {
        return None;
    }
    if let Some(last) = last_act {
        if let Some(i) = wids.iter().position(|w| *w == last) {
            return Some(wids[(i + 1) % wids.len()]);
        }
    }
    if let Some(w) = wids.iter().find(|w| {
        snap.windows
            .get(w)
            .map(|e| e.flags & F_ACTIVATED != 0)
            .unwrap_or(false)
    }) {
        return Some(*w);
    }
    wids.iter()
        .min_by_key(|w| snap.windows.get(w).map(|e| e.rank).unwrap_or(u32::MAX))
        .copied()
}

/// F27 (1.0-147) — a janela ANTERIOR do anel (a contracara do scroll:
/// baixo = voltar): a última que NÓS focamos menos uma casa, com a
/// volta pelo fim; sem memória, a MAIS ANTIGA do anel (o fundo do
/// MRU — o oposto simétrico do cycle_next, o primeiro passo do scroll
/// para baixo atravessa o anel inteiro no sentido inverso).
pub fn cycle_prev(snap: &Snapshot, wids: &[u64], last_act: Option<u64>) -> Option<u64> {
    if wids.is_empty() {
        return None;
    }
    if let Some(last) = last_act {
        if let Some(i) = wids.iter().position(|w| *w == last) {
            return Some(wids[(i + wids.len() - 1) % wids.len()]);
        }
    }
    wids.iter()
        .max_by_key(|w| snap.windows.get(w).map(|e| e.rank).unwrap_or(u32::MAX))
        .copied()
}

/// E88 — a chave do lançamento MAPEOU? (o guard só protege o vão entre
/// o clique e a janela; mapeou = o vão acabou). O stem do desktop-id
/// casa o app_id: exato OU contenção com fronteira (a mesma gramática).
pub fn key_mapped(snap: &Snapshot, key: &str) -> bool {
    // E134 — a norma do travessão aqui também (hydra_plus mapeia)
    // E198 T5 — o CANÔNICO veste (brave-origin.desktop ↔ janela
    // brave-origin ↔ pin brave-browser.desktop: o guard VÊ o mapeamento)
    let stem = canon(key.strip_suffix(".desktop").unwrap_or(key));
    if stem.is_empty() {
        return false;
    }
    for w in snap.windows.values() {
        let a = canon(&w.app_id);
        if !a.is_empty() && (a == stem || near_match(&a, &stem)) {
            return true;
        }
    }
    false
}

// ── 1.0-109 — O CLIENTE DOS VERBES APOSENTA (com substituto vivo) ──────
// A EVIDÊNCIA DO DUMP 1.0-108: o bus.log do daemon fotografou
// `bus.cliente 3..7` — cada CLIQUE da dock abria um ToplevelClient NOVO
// (conexão curta + thread leitora de 1s + round-trip de até 1s BLOQUEANDO
// a main thread do GTK). O SUBSTITUTO VIVO é o BusClient PERSISTENTE da
// fundação (elite-core::bus): a thread de fundo da UI conecta UMA vez,
// entrega o Arc à UI e o BusClient RECONECTA sozinho quando o daemon
// renasce; os verbos viajam por send_req (fire-and-forget, teto de
// escrita de 500ms — NUNCA um round-trip no clique) e o eco chega pelo
// MESMO fio como Ack (nomeado no papel pelo dreno da UI). A prova viva
// mora no teste `cliente_contra_o_daemon_falso_do_bus` abaixo.

#[cfg(test)]
mod tests {
    use super::*;
    use elite_core::bus::{BusClient, BusServer, Incoming};
    use elite_core::{BusMsg, BusReq, WindowInfo};
    use std::path::PathBuf;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("craft-dock-rs-sock-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// o WINDOWS de amostra da casa (a ordem é o anel MRU: 0 = topo).
    fn sample_windows() -> Vec<WindowInfo> {
        vec![
            WindowInfo { id: 10, app_id: "io.github.kolunmi.Bazaar".into(), title: Some("Bazaar — downloads".into()), focused: true, minimized: false, maximized: false, fullscreen: false, desk: None, on_current_workspace: None },
            WindowInfo { id: 11, app_id: "foot".into(), title: Some("foot".into()), focused: false, minimized: false, maximized: false, fullscreen: false, desk: None, on_current_workspace: None },
            WindowInfo { id: 12, app_id: "thunar".into(), title: Some("Arquivos — a|b|c".into()), focused: false, minimized: true, maximized: false, fullscreen: true, desk: None, on_current_workspace: None },
        ]
    }

    // ── E198 T5 — O CANÔNICO DO NAVEGADOR DA CASA ──────────────────────

    #[test]
    fn e198_o_canonico_casa_o_brave_origin_no_pin_de_sempre() {
        // A EVIDÊNCIA DA BANCADA 1.0-115: 'raw entrou: brave-origin' +
        // 'guard liberado: brave-browser.desktop morreu sem mapear' — o
        // pacote da casa chama o binário de brave-origin e o .desktop é
        // o brave-browser.desktop de sempre; o app_id vivo diverge do
        // desktop-id por UM hífen e nenhuma gramática de era casava os
        // dois. O canônico veste TODAS as vias:
        let brave = vec![WindowInfo {
            id: 70,
            app_id: "brave-origin".into(),
            title: Some("Brave".into()),
            focused: true,
            minimized: false,
            maximized: false,
            fullscreen: false,
            desk: None,
            on_current_workspace: None,
        }];
        let snap = de_bus_windows(&brave);
        // (a) o GUARD do lançamento vê o mapeamento (a janela viva
        // casa o pin brave-browser.desktop — o guard nunca expira solto)
        assert!(
            key_mapped(&snap, "brave-browser.desktop"),
            "o guard do brave-browser.desktop VÊ a janela brave-origin"
        );
        // (b) a COBERTURA do pin: a janela casa os candidatos do
        // .desktop de sempre (nunca vira raw órfão)
        let wids = windows_of_key(&snap, &["brave-browser".to_string()], "Brave", true);
        assert_eq!(wids, vec![70], "a janela brave-origin é coberta pelo pin de sempre");
        // (c) o RAW também casa na volta (a chave canônica foca a MESMA
        // janela — o clique nunca abre instância nova)
        assert_eq!(raw_windows(&snap, "brave-origin", true), vec![70]);
        // (d) o canônico é a norma de sempre + o par da casa em
        // QUALQUER grafia (nada muda para os outros)
        assert_eq!(canon("Brave_Origin"), "brave-browser");
        assert_eq!(canon("foot"), "foot");
        // (e) e o upstream (app_id brave-browser) segue casando (o
        // canônico NÃO estreita a gramática — só soma o par da casa)
        let upstream = de_bus_windows(&[WindowInfo {
            id: 71,
            app_id: "brave-browser".into(),
            title: Some("Brave".into()),
            focused: false,
            minimized: false,
            maximized: false,
            fullscreen: false,
            desk: None,
            on_current_workspace: None,
        }]);
        assert!(key_mapped(&upstream, "brave-browser.desktop"));
    }

    #[test]
    fn o_windows_do_bus_vira_o_snapshot_da_dock() {
        let snap = de_bus_windows(&sample_windows());
        assert_eq!(snap.windows.len(), 3);
        assert_eq!(snap.focused, 10);
        let b = &snap.windows[&10];
        assert_eq!(b.app_id, "io.github.kolunmi.Bazaar");
        assert_eq!(b.flags, F_ACTIVATED);
        assert_eq!(b.rank, 0); // índice 0 = topo do MRU
        let f = &snap.windows[&11];
        assert_eq!(f.rank, 1);
        let t = &snap.windows[&12];
        // o título com PIPE segue inteiro (None/Some é do fio, a dock
        // vive de String)
        assert_eq!(t.title, "Arquivos — a|b|c");
        assert_eq!(t.flags, F_MINIMIZED | F_FULLSCREEN);
        // LIST vazio VÁLIDO: focada 0, sem janelas (a graça do vazio E71
        // mora em QUEM aplica o snapshot, não no parse)
        let vazio = de_bus_windows(&[]);
        assert!(vazio.windows.is_empty());
        assert_eq!(vazio.focused, 0);
        // o título None do fio vira vazio (a gramática interna)
        let sem_titulo = de_bus_windows(&[WindowInfo { id: 1, app_id: "x".into(), title: None, focused: false, minimized: false, maximized: false, fullscreen: false, desk: None, on_current_workspace: None }]);
        assert_eq!(sem_titulo.windows[&1].title, "");
    }

    #[test]
    fn v186_maximizado_veste_a_flag_e_os_quatro_estados_do_indicador() {
        let win = |id: u32, focused: bool, minimized: bool, maximized: bool, desk: Option<u32>, on: Option<bool>| WindowInfo {
            id,
            app_id: "foot".into(),
            title: Some("foot".into()),
            focused,
            minimized,
            maximized,
            fullscreen: false,
            desk,
            on_current_workspace: on,
        };
        let snap = de_bus_windows(&[
            win(1, true, false, true, Some(1), Some(true)),
            win(2, false, true, false, Some(1), Some(false)),
            win(3, false, false, false, Some(2), Some(false)),
        ]);
        assert_eq!(snap.windows[&1].flags & F_MAXIMIZED, F_MAXIMIZED);
        assert_eq!(snap.windows[&2].flags & F_MAXIMIZED, 0);
        // foco atual: janela ativada e não minimizada
        assert_eq!(estados_indicador(&snap, &[1], 1), (true, true, false, false));
        // minimizada na mesa corrente: running, minimizada, NÃO outra-mesa
        assert_eq!(estados_indicador(&snap, &[2], 1), (true, false, true, false));
        // não minimizada em outra mesa: meia-luz
        assert_eq!(estados_indicador(&snap, &[3], 1), (true, false, false, true));
        // duas janelas: só fica minimized quando TODAS estão minimizadas
        assert_eq!(estados_indicador(&snap, &[1, 2], 1), (true, true, false, false));
        // minimizada em outra mesa continua meia-luz pela tag
        let fora_min = de_bus_windows(&[win(9, false, true, false, Some(2), Some(false))]);
        assert_eq!(estados_indicador(&fora_min, &[9], 1), (true, false, true, true));
        // sem janela: nenhum estado acende
        assert_eq!(estados_indicador(&snap, &[], 1), (false, false, false, false));
    }

    #[test]
    fn as_formas_canonicas_do_casamento_seguinto_intactas() {
        assert_eq!(
            case_variants("brave-browser"),
            vec!["brave-browser", "Brave-Browser"]
        );
        assert_eq!(case_variants("foot"), vec!["foot", "Foot"]);
        assert!(near_match("brave", "brave-browser"));
        assert!(near_match("brave-browser-stable", "brave"));
        assert!(!near_match("foot", "footclient"));
        assert!(!near_match("ab", "abc"));
    }

    /// v178 — O CONTRATO DA BANCADA DA AUDITORIA-178 (a prova do P1: o
    /// payload REAL do `BusMsg::Windows` do rig — firefox + 2× foot
    /// fixados (o foot.desktop SEM StartupWMClass) + o wdisplays NÃO
    /// fixado que o daemon reportava vivo ('bus: 4 janela(s) na sessão'
    /// com 'bus: janela focada — wdisplays') e a dock de era NUNCA
    /// vestia. O quadro atravessa o FIO DE VERDADE (o recv_frame do
    /// ipc — 4 bytes LE + JSON, o mesmo caminho do bg_reader) e o
    /// snapshot nasce pronto para as TRÊS provas da dock:
    ///   · o PIN do firefox acende (.running: windows_of_key acha a
    ///     janela do app_id);
    ///   · o PIN do foot (sem StartupWMClass: os candidatos nascem do
    ///     binário do Exec) acende com AS DUAS janelas;
    ///   · o wdisplays NÃO é coberto por PIN nenhum (nasce DINÂMICO
    ///     depois do separador) e resolve o .desktop dele no índice.
    /// (A ponte de entrega à UI é gui-only — o contrato do fio é AQUI;
    /// a porteira ancora o registra_estado que faltava de era.)
    #[test]
    fn v178_o_payload_real_da_bancada_atravessa_o_fio_e_acende_a_dock() {
        // O QUADRO VIVO do rig (a ordem é o anel MRU: wdisplays no topo
        // — o dono acabou de abrir; a presença é a verdade do protocolo
        // output_enter/output_leave)
        let quadro = vec![
            WindowInfo {
                id: 41,
                app_id: "wdisplays".into(),
                title: Some("wdisplays".into()),
                focused: true,
                minimized: false,
                maximized: false,
                fullscreen: false,
                desk: Some(1),
                on_current_workspace: Some(true),
            },
            WindowInfo {
                id: 40,
                app_id: "firefox".into(),
                title: Some("Auditoria 178 — Mozilla Firefox".into()),
                focused: false,
                minimized: false,
                maximized: false,
                fullscreen: false,
                desk: Some(1),
                on_current_workspace: Some(true),
            },
            WindowInfo {
                id: 42,
                app_id: "foot".into(),
                title: Some("foot".into()),
                focused: false,
                minimized: false,
                maximized: false,
                fullscreen: false,
                desk: Some(1),
                on_current_workspace: Some(true),
            },
            WindowInfo {
                id: 43,
                app_id: "foot".into(),
                title: Some("foot (audit)".into()),
                focused: false,
                minimized: true,
                maximized: false,
                fullscreen: false,
                desk: Some(1),
                on_current_workspace: Some(false),
            },
        ];
        // O FIO DE VERDADE: o mesmo send_frame/recv_frame do bus (4B LE
        // + JSON) — nada de atalho de memória
        let msg = BusMsg::Windows { windows: quadro };
        let mut fio = Vec::<u8>::new();
        elite_core::ipc::send_frame(&mut fio, &msg).unwrap();
        let voltou = elite_core::ipc::recv_frame(&mut fio.as_slice()).unwrap().unwrap();
        let BusMsg::Windows { windows } = voltou else {
            panic!("o quadro da bancada não voltou pelo fio");
        };
        let snap = de_bus_windows(&windows);

        // (1) o quadro INTEIRO veste (o réu de era: a dock de v177
        // mostrava 3 pins E NADA disto — a ponte morta largava TODO
        // quadro no chão)
        assert_eq!(snap.windows.len(), 4, "as 4 janelas do bus vivem na dock");
        assert_eq!(snap.focused, 41, "o wdisplays é a focada do topo do MRU");
        assert!(na_mesa_viva(&snap.windows[&41], 1), "o wdisplays está na mesa corrente");
        assert!(na_mesa_viva(&snap.windows[&43], 1), "a foot minimizada mora na TAG da mesa (a presença Some(false) é a natureza dela)");

        // (2) o PIN do FIREFOX acende: os candidatos do focus_candidates
        // do firefox.desktop (StartupWMClass=firefox + o binário do Exec)
        // acham a janela do app_id "firefox"
        let cands_firefox = vec!["firefox".to_string()];
        let achados = windows_of_key(&snap, &cands_firefox, "Firefox", false);
        assert_eq!(achados, vec![40], "o pin do firefox casa a janela viva (o .running acende)");

        // (3) o PIN do FOOT acende SEM StartupWMClass (o /usr/local/
        // share/applications/foot.desktop da casa só tem Name/Exec/Icon:
        // os candidatos nascem do BINÁRIO do Exec=foot) — as DUAS
        // janelas contam (a minimizada é da MESMA família)
        let cands_foot = vec!["foot".to_string()];
        let achados = windows_of_key(&snap, &cands_foot, "Foot", false);
        assert_eq!(achados, vec![42, 43], "o pin do foot casa as DUAS janelas (a minimizada inclusa)");

        // (4) o WDISPLAYS não é coberto por PIN nenhum: nasce DINÂMICO
        // depois do separador (o caminho do sync_dynamic — os pins
        // qalculate/firefox/foot não falam dele)
        for pin in [cands_firefox, cands_foot, vec!["qalculate-gtk".to_string()]] {
            assert!(
                !windows_of_key(&snap, &pin, "pin", false).contains(&41),
                "nenhum pin da bancada cobre o wdisplays (ele é o dinâmico do separador)"
            );
        }
        // e o RAW dele casa pela chave própria (o botão cru do app aberto)
        assert_eq!(raw_windows(&snap, "wdisplays", false), vec![41]);

        // (5) o ÍNDICE resolve o .desktop do wdisplays (o override
        // NoDisplay do craft-apps preserva Name/Exec/Icon — o índice da
        // dock inclui NoDisplay por lei E21/1.0-104)
        let entradas = vec![
            crate::icons::DesktopEntry {
                id: "firefox.desktop".into(),
                name: "Firefox".into(),
                exec: "/usr/lib/firefox/firefox %u".into(),
                icon: "firefox".into(),
                wm_class: "firefox".into(),
                terminal: false,
                no_display: false,
                hidden: false,
            },
            crate::icons::DesktopEntry {
                id: "foot.desktop".into(),
                name: "Foot".into(),
                exec: "foot".into(),
                icon: "foot".into(),
                wm_class: String::new(), // SEM StartupWMClass: o binário é a chave
                terminal: false,
                no_display: false,
                hidden: false,
            },
            crate::icons::DesktopEntry {
                id: "wdisplays.desktop".into(),
                name: "Wdisplays".into(),
                exec: "wdisplays".into(),
                icon: "wdisplays".into(),
                wm_class: String::new(),
                terminal: false,
                no_display: true, // o override do craft-apps esconde da GAVETA, não da dock
                hidden: false,
            },
        ];
        let indice = crate::icons::desktop_index(&entradas);
        let firefox = crate::icons::resolve_desktop(&indice, &entradas, "firefox")
            .expect("o firefox fixado resolve (StartupWMClass no índice)");
        assert_eq!(firefox.id, "firefox.desktop");
        let foot = crate::icons::resolve_desktop(&indice, &entradas, "foot")
            .expect("o foot SEM StartupWMClass resolve pelo binário do Exec");
        assert_eq!(foot.id, "foot.desktop");
        let wdisplays = crate::icons::resolve_desktop(&indice, &entradas, "wdisplays")
            .expect("o wdisplays NÃO fixado resolve (NoDisplay entra no índice da dock — lei 1.0-104)");
        assert_eq!(wdisplays.id, "wdisplays.desktop");
        assert_eq!(
            crate::icons::focus_candidates(wdisplays, ""),
            vec!["wdisplays".to_string()],
            "os candidatos de foco do dinâmico nascem do binário"
        );
    }

    #[test]
    fn near_match_com_fronteira() {
        assert!(near_match("brave", "brave-browser"));
        assert!(!near_match("foot", "footclient")); // letra colada
        assert!(!near_match("ab", "abc")); // <4 chars
        // 1.0-106 — o HÍFEN é fronteira: 'foot' casa 'foot-server' (a
        // mesma família de terminal — o WMClass/comm do daemon casa o
        // botão do foot para o AGRUPAMENTO), mas a letra colada do
        // footclient continua sendo OUTRO app
        assert!(near_match("foot", "foot-server"));
    }

    /// E106/2 — A REGRESSÃO DA SEGUNDA INSTÂNCIA: com a janela do app no
    /// snapshot, o esquerdo é VERBO de foco (Activate/Minimize por id),
    /// NUNCA um lançamento — a cadeia que decide no on_left: janela
    /// presente no snapshot + guard aposentado pelo MAP. O launch só mora
    /// no ramo do VAZIO comprovado (a LIST fresca E135 no clique).
    #[test]
    fn o_clique_na_janela_do_snapshot_e_verbo_nunca_lancamento() {
        let snap = de_bus_windows(&[WindowInfo {
            id: 21,
            app_id: "thunar".into(),
            title: Some("Arquivos — a|b".into()),
            focused: true,
            minimized: false,
            maximized: false,
            fullscreen: false,
            desk: None,
            on_current_workspace: None,
        }]);
        let cands = vec!["thunar".to_string()];
        // a janela do app está no snapshot: o esquerdo veste o verbo de
        // foco — o clique NÃO passa pelo launch (nada de 2ª instância)
        assert_eq!(windows_of_key(&snap, &cands, "Thunar", false), vec![21]);
        assert_eq!(windows_of_key(&snap, &cands, "Thunar", true), vec![21]);
        // a focada + não minimizada: o TOGGLE E89 manda MIN por id
        assert!(snap.windows[&21].flags & F_ACTIVATED != 0);
        assert!(snap.windows[&21].flags & F_MINIMIZED == 0);
        // o guard E88 aposenta (mapeou = o vão acabou): o clique seguinte
        // é foco imediato, nunca um novo processo
        assert!(key_mapped(&snap, "thunar.desktop"));
        // o SEM-NOME idem: a janela cravada é a prova (o raw nunca lança
        // às cegas — o Act::Raw sem janela é o log que ensina)
        assert_eq!(raw_windows(&snap, "thunar", false), vec![21]);
        assert_eq!(raw_windows(&snap, "thunar", true), vec![21]);
        // o VAZIO comprovado é o ÚNICO caminho de lançamento: sem janela
        // no snapshot fresco, o guard E71 protege o vão de 8s
        let vazio = de_bus_windows(&[]);
        assert!(windows_of_key(&vazio, &cands, "Thunar", false).is_empty());
        assert!(!key_mapped(&vazio, "thunar.desktop"));
    }

    #[test]
    fn e134_a_norma_do_travessao_agrupa_o_pin_com_o_aberto() {
        // O CASO DO DONO (dump 1.0-80): hydra_plus.desktop ↔ app_id
        // "hydra-plus" — '_' e '-' são O MESMO traço no casamento
        assert_eq!(norm("Hydra_Plus"), "hydra-plus");
        assert_eq!(norm("hydra-plus"), "hydra-plus");
        let snap = de_bus_windows(&[WindowInfo { id: 77, app_id: "hydra-plus".into(), title: Some("Hydra".into()), focused: true, minimized: false, maximized: false, fullscreen: false, desk: None, on_current_workspace: None }]);
        let cands = vec!["hydra_plus".to_string()];
        assert_eq!(windows_of_key(&snap, &cands, "", true), vec![77]);
        assert_eq!(raw_windows(&snap, "hydra_plus", true), vec![77]);
        assert!(key_mapped(&snap, "hydra_plus.desktop"));
        assert_eq!(norm("foot"), "foot");
        assert!(windows_of_key(&snap, &["foot".to_string()], "", true).is_empty());
    }

    #[test]
    fn v169_a_mesa_viva_julga_presenca_tag_e_minimizada() {
        let j = |flags: u32, desk: Option<u32>, pres: Option<bool>| WindowEntry {
            id: 1, flags, rank: 0, app_id: "app".into(), title: String::new(),
            desk, on_current_workspace: pres,
        };
        // a janela NO viewport: bolinha cheia SEMPRE (a verdade máxima)
        assert!(na_mesa_viva(&j(0, Some(2), Some(true)), 1), "presença true vence tudo");
        assert!(na_mesa_viva(&j(0, None, Some(true)), 3), "presença true sem tag idem");
        // a MINIMIZADA da mesa corrente: Some(false) por NATUREZA — a tag
        // é a morada dela (o réu de v168: meia-luz para quem mora aqui)
        assert!(na_mesa_viva(&j(F_MINIMIZED, Some(1), Some(false)), 1), "minimizada da mesa corrente é da mesa");
        assert!(!na_mesa_viva(&j(F_MINIMIZED, Some(2), Some(false)), 1), "minimizada de OUTRA mesa é meia-luz");
        assert!(na_mesa_viva(&j(F_MINIMIZED, None, Some(false)), 1), "minimizada sem tag é presumida (v165)");
        // o protocolo CALOU (None — o done não chegou): a tag decide; o
        // desconhecido é PRESUMIDO vivo (o unwrap_or(false) de v168 era o
        // réu: meia-luz para TODO recém-chegado)
        assert!(na_mesa_viva(&j(0, None, None), 1), "protocolo calado sem tag = presumida");
        assert!(na_mesa_viva(&j(0, Some(1), None), 1), "tag da corrente com protocolo calado = na mesa");
        assert!(!na_mesa_viva(&j(0, Some(2), None), 1), "tag de outra mesa com protocolo calado = meia-luz");
        // o protocolo VIU fora (não minimizada): outra mesa, SEM apelo
        assert!(!na_mesa_viva(&j(0, Some(1), Some(false)), 1), "o protocolo manda: fora é fora");
    }

    #[test]
    fn v165_o_matcher_identifica_o_app_antes_do_filtro_de_mesa() {
        // A EVIDÊNCIA DO DUMP-UNIFICADO-v164 §2: com o
        // wlr-foreign-toplevel SEM metadado de mesa, o FILTRO estrito
        // `win.desk == active_desk` de v164 ESCONDIA janela viva e
        // fazia o clique esquerdo abrir SEGUNDA instância — o réu
        // nomeado da bancada. A tag VIAJA no snapshot e o matcher
        // devolve o app inteiro — NENHUM consumidor filtra por mesa.
        let snap = de_bus_windows(&[
            WindowInfo { id: 1, app_id: "firefox".into(), title: None, focused: false, minimized: false, maximized: false, fullscreen: false, desk: Some(1), on_current_workspace: Some(false) },
            WindowInfo { id: 2, app_id: "firefox".into(), title: None, focused: true, minimized: false, maximized: false, fullscreen: false, desk: Some(2), on_current_workspace: Some(true) },
        ]);
        assert_eq!(snap.windows[&1].desk, Some(1), "a tag da mesa viaja no snapshot (informativa)");
        assert_eq!(snap.windows[&2].desk, Some(2));
        // a cobertura F10 (TODAS as mesas) é o conjunto do clique: as
        // DUAS janelas do firefox contam — mesa, tag e presença não
        // escondem ninguém
        let alvo = windows_of_key(&snap, &["firefox".to_string()], "", false);
        let mut ids: Vec<u64> = alvo.clone();
        ids.sort();
        assert_eq!(ids, vec![1, 2], "o conjunto do clique é TODAS as janelas do app (nenhum filtro de mesa)");
    }

    #[test]
    fn v165_o_matcher_localiza_janelas_do_app_em_qualquer_mesa() {
        // O matcher localiza o app pelas janelas dele em qualquer mesa
        // — a MESMA língua do clique esquerdo e da bolinha.
        let snap = de_bus_windows(&[
            WindowInfo { id: 10, app_id: "firefox".into(), title: Some("Mesa 1".into()), focused: false, minimized: false, maximized: false, fullscreen: false, desk: Some(1), on_current_workspace: Some(false) },
            WindowInfo { id: 11, app_id: "foot".into(), title: Some("foot".into()), focused: false, minimized: false, maximized: false, fullscreen: false, desk: Some(1), on_current_workspace: Some(false) },
            WindowInfo { id: 12, app_id: "firefox".into(), title: Some("Mesa 2".into()), focused: true, minimized: false, maximized: false, fullscreen: false, desk: Some(2), on_current_workspace: Some(true) },
        ]);
        // o foot SÓ vive na mesa 1 — e o conjunto do clique VÊ ele
        let alvo = windows_of_key(&snap, &["foot".to_string()], "", false);
        assert_eq!(alvo, vec![11], "o conjunto do clique do foot é a janela DELA (mesa 1 — focada, não escondida)");
        // o firefox nas DUAS mesas: o conjunto soma TODAS (o ciclo do
        // clique alterna entre elas — o anel por id de sempre)
        let ff = windows_of_key(&snap, &["firefox".to_string()], "", false);
        let mut ff_ids: Vec<u64> = ff.clone();
        ff_ids.sort();
        assert_eq!(ff_ids, vec![10, 12], "o conjunto do firefox soma as janelas das DUAS mesas (o ciclo alterna)");
    }

    #[test]
    fn f10_o_raw_que_duplicaria_o_pin_nunca_nasce() {
        // A PROVA DO DUMP-128: `raw entrou: firefox` ao lado do
        // firefox.desktop fixado — o app_id vivo casa o pin pelas TRÊS
        // formas canônicas (firefox / firefox.desktop / org.mozilla.firefox)
        let pins = vec![
            "firefox.desktop".to_string(),
            "org.xfce.Thunar.desktop".to_string(),
            "footclient.desktop".to_string(),
        ];
        assert!(raw_duplica_pin("firefox", &pins));
        assert!(raw_duplica_pin("org.mozilla.firefox", &pins));
        assert!(raw_duplica_pin("Firefox", &pins));
        assert!(raw_duplica_pin("thunar", &pins));
        // o app SEM pin nenhum segue raw (o botão do sem-nome é a lei E106)
        assert!(!raw_duplica_pin("hydra", &pins));
        // a fronteira de palavra: foot NÃO é footclient
        assert!(!raw_duplica_pin("foot", &pins));
        // vazio e sem pins: nunca duplica
        assert!(!raw_duplica_pin("", &pins));
        assert!(!raw_duplica_pin("firefox", &[]));
    }

    #[test]
    fn janelas_do_app_no_snapshot() {
        let snap = de_bus_windows(&sample_windows());
        // o Bazaar do Flatpak: o app_id COMPLETO e o stem "bazaar" casam
        let cands = vec!["bazaar".to_string()];
        assert_eq!(windows_of_key(&snap, &cands, "", true), vec![10]);
        let cands2 = vec!["io.github.kolunmi.bazaar".to_string()];
        assert_eq!(windows_of_key(&snap, &cands2, "", true), vec![10]);
        // o título NUNCA casa em strict (lei E36: WM_DELETE sem risco)
        let thunar = vec!["thunar".to_string()];
        assert_eq!(windows_of_key(&snap, &thunar, "", true), vec![12]);
        // fora do strict, o nome de exibição no título é último recurso
        let nome = vec!["nao-existe".to_string()];
        assert!(windows_of_key(&snap, &nome, "Bazaar — downloads", false).contains(&10));
        assert!(windows_of_key(&snap, &nome, "Bazaar — downloads", true).is_empty());
        // o raw: stem composto da chave casa o app_id completo
        assert_eq!(raw_windows(&snap, "bazaar", true), vec![10]);
        assert_eq!(raw_windows(&snap, "kolunmi", true), Vec::<u64>::new());
        // a chave do lançamento mapeou? (E88)
        assert!(key_mapped(&snap, "io.github.kolunmi.Bazaar.desktop"));
        assert!(key_mapped(&snap, "foot"));
        assert!(!key_mapped(&snap, "nao-existe.desktop"));
    }

    #[test]
    fn ciclo_do_anel_por_id() {
        let snap = de_bus_windows(&sample_windows());
        let wids = vec![10u64, 11, 12];
        // sem memória: a focada (10, flag activated)
        assert_eq!(cycle_next(&snap, &wids, None), Some(10));
        // com memória: a PRÓXIMA da última que focamos (anel)
        assert_eq!(cycle_next(&snap, &wids, Some(10)), Some(11));
        assert_eq!(cycle_next(&snap, &wids, Some(12)), Some(10)); // dá a volta
        // memória fora do anel: ignora e segue a regra
        assert_eq!(cycle_next(&snap, &wids, Some(99)), Some(10));
        assert_eq!(cycle_next(&snap, &[], Some(1)), None);
    }

    #[test]
    fn f27_o_anel_ao_contrario_do_scroll() {
        let snap = de_bus_windows(&sample_windows());
        let wids = vec![10u64, 11, 12];
        // com memória: a ANTERIOR da última que focamos (a volta pelo fim)
        assert_eq!(cycle_prev(&snap, &wids, Some(10)), Some(12));
        assert_eq!(cycle_prev(&snap, &wids, Some(11)), Some(10));
        assert_eq!(cycle_prev(&snap, &wids, Some(12)), Some(11));
        // sem memória: o FUNDO do MRU (o passo simétrico do cycle_next —
        // o primeiro scroll para baixo pega a MAIS ANTIGA do anel)
        assert_eq!(cycle_prev(&snap, &wids, None), Some(12));
        // memória fora do anel e o vazio: o silêncio de sempre
        assert_eq!(cycle_prev(&snap, &wids, Some(99)), Some(12));
        assert_eq!(cycle_prev(&snap, &[], Some(1)), None);
    }

    /// O DAEMON FALSO que fala o protocolo do bus: Hello → boas-vindas
    /// (Windows) + Req → Ack (o circuito inteiro da Fase 2 em miniatura).
    #[test]
    fn cliente_contra_o_daemon_falso_do_bus() {
        let dir = tmpdir("bus");
        let sock = dir.join("bus.sock");
        let (srv, rx_nucleo) = BusServer::start(&sock).unwrap();
        let srv_bg = std::sync::Arc::clone(&srv);
        // o núcleo de mentira: boas-vindas com o snapshot + eco dos verbos
        std::thread::spawn(move || {
            for msg in rx_nucleo {
                match msg {
                    Incoming::Hello { id, who } => {
                        // (a dock de mentira tem DOIS clientes: o do
                        // verbo "craft-dock-rs" e o de fundo "-bg")
                        assert!(who.starts_with("craft-dock-rs"), "quem é {who}?");
                        srv.send_to(id, &BusMsg::Windows { windows: sample_windows() });
                    }
                    Incoming::Req { cliente, req_id, req } => {
                        let ok = match req {
                            BusReq::Activate { id }
                            | BusReq::Minimize { id }
                            | BusReq::Maximize { id, .. }
                            | BusReq::Fullscreen { id, .. }
                            | BusReq::Close { id } => id != 999,
                            _ => true,
                        };
                        srv.send_to(cliente, &BusMsg::Ack { id: req_id, ok });
                    }
                }
            }
        });

        // 1.0-109 — O FIO PERSISTENTE da fundação (a diretriz: UMA conexão
        // para a vida da dock — o ToplevelClient por clique morreu com a
        // evidência `bus.cliente 3..7`): as boas-vindas entregam o snapshot
        let (cli, rx) = BusClient::connect(&sock, "craft-dock-rs").unwrap();
        let mut snap = None;
        for _ in 0..4 {
            match rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap() {
                BusMsg::Windows { windows } => {
                    snap = Some(de_bus_windows(&windows));
                    break;
                }
                _ => continue,
            }
        }
        let snap = snap.expect("as boas-vindas do fio persistente entregaram o snapshot");
        assert_eq!(snap.windows.len(), 3);
        assert_eq!(snap.focused, 10);
        assert_eq!(snap.windows[&12].flags, F_MINIMIZED | F_FULLSCREEN);

        // os VERBOS fire-and-forget PELO MESMO FIO (id 999 é o joker que
        // falha de propósito): o send_req devolve o id do pedido (a
        // escrita atravessou) e o eco chega pelo MESMO canal
        let id_act = cli.send_req(BusReq::Activate { id: 10 }).unwrap();
        let id_min = cli.send_req(BusReq::Minimize { id: 10 }).unwrap();
        let id_max = cli.send_req(BusReq::Maximize { id: 10, on: true }).unwrap();
        let id_full = cli.send_req(BusReq::Fullscreen { id: 10, on: false }).unwrap();
        let id_close = cli.send_req(BusReq::Close { id: 12 }).unwrap();
        let id_falha = cli.send_req(BusReq::Activate { id: 999 }).unwrap();
        let mut acks = std::collections::HashMap::new();
        while acks.len() < 6 {
            match rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap() {
                BusMsg::Ack { id, ok } => {
                    acks.insert(id, ok);
                }
                _ => continue,
            }
        }
        assert_eq!(acks.get(&id_act), Some(&true), "o eco do foco chegou pelo fio");
        assert_eq!(acks.get(&id_min), Some(&true), "o eco do min chegou pelo fio");
        assert_eq!(acks.get(&id_max), Some(&true), "o eco do maximize chegou pelo fio");
        assert_eq!(acks.get(&id_full), Some(&true), "o eco do fullscreen chegou pelo fio");
        assert_eq!(acks.get(&id_close), Some(&true), "o eco do close chegou");
        assert_eq!(acks.get(&id_falha), Some(&false), "o joker falhou de propósito");

        // o broadcast do daemon chega no MESMO fio (a remoção instantânea
        // da Fase 2 segue viva — o snapshot da UI é o push)
        srv_bg.broadcast(&BusMsg::Windows { windows: vec![] });
        let msg = rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
        assert!(matches!(msg, BusMsg::Windows { .. }), "chegou {msg:?}");
        let _ = cli; // (o Arc vive na UI — o fio é dela)
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// v177 — A PROVA DO FECHAMENTO-176 (a bancada da regressão de longa
    /// data): 3 janelas vivas (firefox + 2× foot) contra os pins do rig
    /// (qalculate-gtk · firefox · foot) — o pin de quem TEM janela conta
    /// a janela (a bolinha acende), o pin parado fica parado, o app
    /// aberto NÃO fixado NÃO nasce raw duplicado e o filtro de mesa
    /// segue a lei v165 (janela de OUTRA mesa conta para o pin).
    #[test]
    fn v177_a_bancada_do_fechamento_176_janelas_vs_pins() {
        // O QUADRO do bus da bancada (bus: 3 janela(s), focada — foot):
        // firefox em OUTRA mesa (desk 2, on_current_workspace false — a
        // lei v165: o PIN cobre a janela onde ela morar) e 2× foot na 1
        let quadro = vec![
            WindowInfo { id: 7, app_id: "foot".into(), title: Some("foot".into()), focused: true, minimized: false, maximized: false, fullscreen: false, desk: Some(1), on_current_workspace: Some(true) },
            WindowInfo { id: 2, app_id: "foot".into(), title: Some("foot".into()), focused: false, minimized: false, maximized: false, fullscreen: false, desk: Some(1), on_current_workspace: Some(true) },
            WindowInfo { id: 4, app_id: "firefox".into(), title: Some("Teste de Dock e Jogos — Mozilla Firefox".into()), focused: false, minimized: false, maximized: false, fullscreen: false, desk: Some(2), on_current_workspace: Some(false) },
        ];
        let snap = de_bus_windows(&quadro);
        assert_eq!(snap.windows.len(), 3, "o censo inteiro nasce no snapshot");
        assert_eq!(snap.focused, 7, "a foot focada é a id 7");

        // OS PINS do rig: qalculate-gtk · firefox · foot (a ordem do papel)
        let pins = vec![
            "qalculate-gtk.desktop".to_string(),
            "firefox.desktop".to_string(),
            "foot.desktop".to_string(),
        ];

        // (1) o pin do FOOT acende: as DUAS janelas casam o candidato
        let cands_foot = vec!["foot".to_string()]; // o stem do .desktop
        let j_foot = windows_of_key(&snap, &cands_foot, "foot", false);
        assert_eq!(j_foot.len(), 2, "as 2 janelas do foot casam o pin (a bolinha acende)");

        // (2) o pin do FIREFOX acende MESMO com a janela em OUTRA mesa
        // (a lei v165: o pin é lançador, cobre o app inteiro)
        let cands_fx = vec!["firefox".to_string()];
        let j_fx = windows_of_key(&snap, &cands_fx, "Firefox", false);
        assert_eq!(j_fx.len(), 1, "a janela do firefox em outra mesa CONTA pro pin");

        // (3) o pin PARADO (qalculate-gtk) fica parado
        let j_qalc = windows_of_key(&snap, &["qalculate-gtk".to_string()], "Qalculate", false);
        assert!(j_qalc.is_empty(), "sem janela do qalculate: bolinha apagada");

        // (4) o filtro de MESA (o guard do clique — na_mesa_viva): a
        // janela do firefox EM OUTRA mesa não está na mesa viva, as foot
        // sim (presença do protocolo é a verdade máxima)
        let fx_entry = snap.windows.get(&4).unwrap();
        assert!(!na_mesa_viva(fx_entry, 1), "firefox na mesa 2: fora da mesa viva 1");
        let foot_entry = snap.windows.get(&7).unwrap();
        assert!(na_mesa_viva(foot_entry, 1), "foot na mesa 1 com presença: na mesa viva");

        // (5) NENHUM raw duplicado: o app aberto não-fixado (o app_id
        // 'foot' e 'firefox') casa pin — o botão extra NUNCA nasce
        assert!(raw_duplica_pin("foot", &pins), "foot tem pin: nunca vira raw");
        assert!(raw_duplica_pin("firefox", &pins), "firefox tem pin: nunca vira raw");
        // (6) o app aberto NÃO fixado: casa NENHUM pin → nasce dinâmico
        // depois do separador (o resolve_desktop acha o .desktop — aqui
        // a gramática pura: o raw é a queda e o pin não o cobre)
        assert!(!raw_duplica_pin("thunar", &pins), "thunar sem pin: o dinâmico nasce após o separador");
    }
}
