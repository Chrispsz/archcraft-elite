//! O AUDIT: os parse-adores e juízes de config (XML bem-formado, menu
//! sem texto fora de tag, INI por seção, YAML, calamares).

// ═════════════════════════════════════════════════════════════════════════
// craft-tools::audit — O JUIZ NATIVO DA CASA (1.0-103 — a erradicação do Python)
// ═════════════════════════════════════════════════════════════════════════
// A diretriz da dose (a radiografia de linguagens): ZERO Python no repo —
// nem arquivo .py nem bloco embutido. Todo julgamento/parsing de config
// (XML/INI/YAML/JSON), o aperto de mão do bus.sock e a resolução de
// Execute do menu/rc que viviam em heredocs python migram PARA CÁ, em
// Rust std-only testável (a lei do degrau: o núcleo compila em qualquer
// lugar; a pele GTK fica na feature "gui").
//
//   · `xml_bem_formado`     — o juiz de bem-formado (a era do fallback
//                             python ElementTree morre; o xmllint segue
//                             como juiz primário onde existe, este é o
//                             juiz EMBUTIDO que viaja no pacote);
//   · `menu_sem_orfao`      — a gramática E146: nenhum texto fora de tag
//                             (o membro órfão do E103 nunca atravessa);
//   · `ini_confere`         — a lição E137 (INI sem seção) + o estrito
//                             do INI da casa (a seção exigida é contrato
//                             de QUEM chama — o juiz é genérico);
//   · `yaml_valido`         — o gate da v1.1 (Calamares confs);
//   · `calamares_confere`   — o porte integral do validate-calamares.py
//                             (parse de TODOS os .conf + a resolução das
//                             instâncias @id da sequência contra o
//                             settings.conf — o que o Calamares real faz);
//   · `hello_bus`           — a prova de fala do bus.sock (o cliente
//                             elite-core de verdade, nunca uma imitação);
//   · `brave_bg_patch`      — o patch background_mode.enabled=false do
//                             Local State (JSON de verdade, idempotente);
//   · `binds_osd_reescreve` — as 5 reescritas EXATAS E74 (swayosd-client
//                             com fallback pactl/brightnessctl);
//   · `resolve_exec`        — a resolução executiva de TODO Execute do
//                             menu.xml ∪ rc.xml (o porte do juízo da
//                             fase 40 da suíte — sh, foot -e, for chains).
// ═════════════════════════════════════════════════════════════════════════

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

// ── XML: bem-formado (a máquina de estados mínima sobre o quick-xml) ──────

/// Julga o XML BEM-FORMADO (declaração, UM root, tags casadas, nada de
/// conteúdo após o fechamento do root — os contratos do parser real).
pub fn xml_bem_formado(texto: &str) -> bool {
    use quick_xml::events::Event;
    let mut leitor = quick_xml::Reader::from_str(texto);
    leitor.config_mut().trim_text(false);
    let mut buf = Vec::new();
    // profundidade de tags abertas: 0 fora do root; `ja_fechou` guardou o
    // fechamento do root (depois dele só resta whitespace/comentário/Eof)
    let mut profundidade = 0usize;
    let mut ja_fechou = false;
    loop {
        match leitor.read_event_into(&mut buf) {
            Ok(Event::Start(_)) => {
                if ja_fechou {
                    return false; // segundo root: dois documentos colados
                }
                profundidade += 1;
            }
            Ok(Event::End(_)) => {
                if profundidade == 0 {
                    return false; // fechamento sem abertura correspondente
                }
                profundidade -= 1;
                if profundidade == 0 {
                    ja_fechou = true;
                }
            }
            Ok(Event::Empty(_)) => {
                if ja_fechou {
                    return false;
                }
                // elemento vazio é root completo quando nada está aberto
                if profundidade == 0 {
                    ja_fechou = true;
                }
            }
            Ok(Event::Text(t)) => {
                if texto_evento_sujo(&t) && profundidade == 0 {
                    return false; // texto FORA do root: lixo
                }
                // o escape valida as entidades (&amp; sem fechar é réu —
                // o parser real recusa; o quick-xml cru aceitaria)
                if t.unescape().is_err() {
                    return false; // entidade crua/inválida
                }
                // texto dentro de tag é legítimo no XML comum (o rc.xml
                // tem <gap>10</gap>) — só conta como conteúdo do root
            }
            Ok(Event::CData(_)) => {
                if profundidade == 0 {
                    return false;
                }
                // CDATA é texto legítimo dentro do root
            }
            // 1.0-105 — O COMENTÁRIO TAMBÉM É EXAMINADO (a lição E156/8
            // vira lei do juiz: o quick-xml TOLERA '--' dentro de
            // comentário e o xmllint do Canal reprova 'not well-formed'
            // — a regra da ESPECIFICAÇÃO XML (comentário NÃO contém
            // '--') entra no juiz de casa: o réu morre na porteira,
            // nunca mais no Canal).
            Ok(Event::Comment(c)) => {
                if c.as_ref().windows(2).any(|w| w == b"--") {
                    return false; // '--' dentro de comentário: a spec nega
                }
            }
            Ok(Event::PI(_)) => {}
            Ok(Event::Decl(_)) => {
                if profundidade != 0 || ja_fechou {
                    return false; // declaração só antes do root
                }
            }
            Ok(Event::DocType(_)) => {
                if profundidade != 0 || ja_fechou {
                    return false; // DOCTYPE só antes do root
                }
            }
            Err(_) => return false, // aninhamento quebrado, entidade ruim…
            Ok(Event::Eof) => break,
        }
        buf.clear();
    }
    ja_fechou // um root DEU entrada e fechou
}

/// A gramática E146 do MENU: bem-formado E nenhum TEXTO em membro algum
/// (nem el.text nem el.tail — o membro órfão fora de tag é defeito).
pub fn menu_sem_orfao(texto: &str) -> bool {
    use quick_xml::events::Event;
    let mut leitor = quick_xml::Reader::from_str(texto);
    leitor.config_mut().trim_text(false);
    let mut buf = Vec::new();
    loop {
        match leitor.read_event_into(&mut buf) {
            Ok(Event::Text(t)) => {
                if texto_evento_sujo(&t) {
                    return false; // texto em qualquer lugar: membro órfão
                }
            }
            Ok(Event::CData(t)) => {
                if texto_evento_sujo(&t) {
                    return false; // CDATA é texto no ElementTree também
                }
            }
            Ok(Event::Start(_) | Event::End(_) | Event::Empty(_))
            | Ok(Event::Comment(_) | Event::Decl(_) | Event::PI(_))
            | Ok(Event::DocType(_)) => {}
            Err(_) => return false,
            Ok(Event::Eof) => return true,
        }
    }
}

/// O conteúdo de um evento Text/CData é sujo (não-whitespace)?
/// (o escape não fabrica espaço — o julgamento bruto é fiel)
fn texto_evento_sujo(t: &[u8]) -> bool {
    !t.iter().all(|&b| b.is_ascii_whitespace() || b == 0x0d || b == 0x0a || b == 0x09)
}

/// F4 (1.0-123) — OS RÓTULOS DO MENU (o teto E136 = 20 caracteres: a
/// função PURA devolve TODO `label` de `<item>`/`<menu>` na ordem do
/// arquivo — a porta dos testes e o verbo `menu-labels` do juiz de casa;
/// o teto SUBIU de 16 para 20 na frente 4 para comportar o 'Monitor de
/// Recursos' de 19 chars — o contrato da porteira conta cada rótulo).
pub fn rotulos_menu(texto: &str) -> Vec<String> {
    use quick_xml::events::Event;
    let mut leitor = quick_xml::Reader::from_str(texto);
    leitor.config_mut().trim_text(false);
    let mut buf = Vec::new();
    let mut rotulos = Vec::new();
    loop {
        match leitor.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let nome = e.name();
                if nome.as_ref() == b"item" || nome.as_ref() == b"menu" {
                    for a in e.attributes().flatten() {
                        if a.key.as_ref() == b"label" {
                            if let Ok(v) = a.unescape_value() {
                                rotulos.push(v.into_owned());
                            }
                        }
                    }
                }
            }
            Ok(Event::Eof) => return rotulos,
            Err(_) => return rotulos, // parse quebrado: o que deu (o juiz de XML veste antes)
            _ => {}
        }
    }
}

// ── INI: a lição E137 + o estrito do INI da casa ──────────────────────────

/// Julga um INI no espírito do configparser: seções `[nome]`, `chave =
/// valor` (ou `:`), comentários `#`/`;` de linha inteira, continuação por
/// indentação — e a regra da casa: pelo menos UMA seção (o INI quebrado
/// da E137 morreu de seção ausente). `estrito` rejeita seções e
/// chaves duplicadas (o strict=True do juízo original); `exigidas` é o
/// subconjunto obrigatório de SEÇÕES que o chamador contrata (o juiz é
/// GENÉRICO: quem pede é quem diz quais seções são lei — o INI de
/// era que nasceu nesta lição morreu na F33; o contrato vive no INI
/// do portal de tela agora).
pub fn ini_confere(texto: &str, estrito: bool, exigidas: &[String]) -> bool {
    let mut secoes: BTreeSet<String> = BTreeSet::new();
    let mut chaves: BTreeSet<(String, String)> = BTreeSet::new();
    let mut secao_atual: Option<String> = None;
    for linha in texto.lines() {
        let sem_indent = linha.trim_start();
        if sem_indent.is_empty() || sem_indent.starts_with('#') || sem_indent.starts_with(';') {
            continue;
        }
        if linha.starts_with([' ', '\t']) {
            // continuação de valor: só legítima sob uma chave já nascida
            if secao_atual.is_none() {
                return false;
            }
            continue;
        }
        if sem_indent.starts_with('[') {
            if !sem_indent.ends_with(']') || sem_indent.len() < 3 {
                return false;
            }
            let nome = sem_indent[1..sem_indent.len() - 1].trim().to_string();
            if nome.is_empty() {
                return false;
            }
            let novo = !secoes.contains(&nome);
            if estrito && !novo {
                return false; // seção duplicada (strict)
            }
            secoes.insert(nome.clone());
            secao_atual = Some(nome);
            continue;
        }
        // chave: a seção TEM de existir (MissingSectionHeaderError real)
        let Some(secao) = secao_atual.as_ref() else {
            return false;
        };
        let antes = sem_indent
            .split(['=', ':'])
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if antes.is_empty() || antes.contains(char::is_whitespace) {
            return false; // linha solta sem = nem : — lixo que o parser real recusa
        }
        if estrito && !chaves.insert((secao.clone(), antes)) {
            return false; // chave duplicada na seção (strict)
        }
    }
    if secoes.is_empty() {
        return false; // INI sem seção NENHUMA (a lição E137)
    }
    exigidas.iter().all(|ex| secoes.contains(ex))
}

// ── YAML: o gate da v1.1 (Calamares) ────────────────────────────────────

/// Julga o YAML bem-formado (o gate que a ISO v1.1 não tinha — o
/// shellprocess_btrfs quebrou o instalador no rig do dono).
pub fn yaml_valido(texto: &str) -> bool {
    yaml_rust2::YamlLoader::load_from_str(texto).is_ok()
}

// ── Calamares: o porte integral do validate-calamares.py ─────────────────

/// O que o Calamares real faz: parseia TODOS os .conf como YAML e resolve
/// as instâncias @id da sequência contra a seção `instances` do
/// settings.conf. Ok = (nº de confs, nº de entradas de sequência).
pub fn calamares_confere(raiz: &Path) -> Result<(usize, usize), String> {
    let cal = raiz.join("etc/calamares");
    if !cal.is_dir() {
        return Err(format!("{} não existe — raiz errada?", cal.display()));
    }
    let mut arquivos = vec![cal.join("settings.conf")];
    if let Ok(modulos) = std::fs::read_dir(cal.join("modules")) {
        let mut confs: Vec<_> = modulos
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "conf"))
            .collect();
        confs.sort();
        arquivos.extend(confs);
    }
    let mut ruins: Vec<String> = Vec::new();
    for f in &arquivos {
        let texto = std::fs::read_to_string(f).unwrap_or_default();
        if yaml_rust2::YamlLoader::load_from_str(&texto).is_err() {
            ruins.push(format!("{}: YAML INVÁLIDO", f.display()));
        }
    }
    if !ruins.is_empty() {
        return Err(format!(
            "YAML INVÁLIDO no Calamares (o instalador recusaria o módulo): {}",
            ruins.join(" · ")
        ));
    }
    use yaml_rust2::yaml::Yaml;
    let sc_texto = std::fs::read_to_string(cal.join("settings.conf")).unwrap_or_default();
    let sc = yaml_rust2::YamlLoader::load_from_str(&sc_texto)
        .map_err(|_| "settings.conf do Calamares não parseia".to_string())?
        .into_iter()
        .next()
        .ok_or("settings.conf vazio")?;
    let Yaml::Hash(h) = &sc else {
        return Err("settings.conf do Calamares não é um mapeamento".to_string());
    };
    let mut inst: BTreeMap<String, String> = BTreeMap::new();
    if let Some(Yaml::Array(insts)) = h.get(&Yaml::String("instances".into())) {
        for i in insts {
            let Yaml::Hash(hi) = i else { continue };
            let module = hi.get(&Yaml::String("module".into())).and_then(Yaml::as_str).unwrap_or("");
            let id = hi.get(&Yaml::String("id".into())).and_then(Yaml::as_str).unwrap_or("");
            let cfg = hi.get(&Yaml::String("config".into())).and_then(Yaml::as_str);
            let mid = format!("{module}@{id}");
            let cfg = cfg.map(str::to_string).unwrap_or_else(|| format!("{mid}.conf"));
            inst.insert(mid, cfg);
        }
    }
    let mut seq: Vec<String> = Vec::new();
    if let Some(Yaml::Array(fases)) = h.get(&Yaml::String("sequence".into())) {
        for fase in fases {
            let Yaml::Hash(hf) = fase else { continue };
            for chave in ["show", "exec"] {
                if let Some(Yaml::Array(entradas)) = hf.get(&Yaml::String(chave.into())) {
                    seq.extend(entradas.iter().filter_map(Yaml::as_str).map(str::to_string));
                }
            }
        }
    }
    for m in &seq {
        if !m.contains('@') {
            continue;
        }
        let Some(cfg) = inst.get(m) else {
            return Err(format!("sequência referencia {m} SEM instância declarada"));
        };
        if !cal.join("modules").join(cfg).exists() {
            return Err(format!("instância {m}: config modules/{cfg} AUSENTE"));
        }
    }
    Ok((arquivos.len(), seq.len()))
}

// ── bus.sock: a prova de fala (o cliente elite-core de verdade) ──────────

/// Conecta no bus.sock, se apresenta (Hello) e exige UM quadro de volta —
/// o snapshot de boas-vindas que só o daemon vivo responde (teto de 2s).
/// F29 T8 (1.0-149) — O TETO SOBE PARA 8s COM RE-TENTATIVA ÚNICA: a
/// evidência do dump 148 fotografou `bus_error: timed out` na seção
/// 3.1 do probe com o bus VIVO NA SEÇÃO 2 (a mesma corrida leu 2
/// janelas + mesa + mídia + jogo + áudio): o hello de 2s de era perdia
/// a corrida para o daemon OCUPADO (o snapshot de boas-vindas publica
/// a fila INTEIRA de estados — a barra pedindo Snapshot + o dump
/// coletando + o craft-game ecoando ENFILEIRAM o fio e o quadro do
/// audit chegava DEPOIS do teto). O teto novo (8s) cobre a fila de
/// pico com folga; a re-tentativa única cobre a reconexão do
/// accept-loop (a segunda chamada nasce COM o daemon já liberto) —
/// 20s NO TOTAL de paciência honesta, nunca o loop cego de era.
pub fn hello_bus(sock: &Path) -> bool {
    for _ in 0..2 {
        if hello_bus_tentativa(sock, Duration::from_secs(8)) {
            return true;
        }
    }
    false
}

/// F29 — UMA tentativa pura do hello (a porta dos testes: teto
/// explícito, zero estado).
fn hello_bus_tentativa(sock: &Path, teto: Duration) -> bool {
    let Some(mut fio) = elite_core::ipc::connect_bus(sock) else {
        return false;
    };
    let _ = fio.set_read_timeout(Some(teto));
    let _ = fio.set_write_timeout(Some(teto));
    let hello = elite_core::BusMsg::Hello {
        who: "craft-audit".to_string(),
    };
    if elite_core::ipc::send_frame(&mut fio, &hello).is_err() {
        return false;
    }
    matches!(elite_core::ipc::recv_frame(&mut fio), Ok(Some(_)))
}

/// 1.0-105 — A LISTA DE JANELAS ABERTAS do bus vivo (o juízo do
/// TOPLEVEL_COUNT do probe): conecta, Hello e drena o SNAPSHOT de
/// boas-vindas até o quadro `Windows` (o daemon manda a lista inteira —
/// janelas/mesa/mídia/jogo — no aperto de mão; teto de 2s no total).
/// Some(n) = a contagem das janelas abertas; None = daemon calado (o
/// chamador veste o honesto — nunca palpite).
pub fn conta_janelas(sock: &Path) -> Option<usize> {
    let mut fio = elite_core::ipc::connect_bus(sock)?;
    let _ = fio.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = fio.set_write_timeout(Some(Duration::from_secs(2)));
    let hello = elite_core::BusMsg::Hello {
        who: "craft-audit".to_string(),
    };
    elite_core::ipc::send_frame(&mut fio, &hello).ok()?;
    // o snapshot de boas-vindas: drena até o quadro Windows (a ordem dos
    // quadros é do daemon — mesa/mídia/jogo chegam junto; o teto segura)
    for _ in 0..16 {
        match elite_core::ipc::recv_frame(&mut fio).ok()? {
            Some(elite_core::BusMsg::Windows { windows }) => return Some(windows.len()),
            Some(_) => continue,   // o outro quadro do snapshot segue
            None => return None,   // o fio morreu sem a lista
        }
    }
    None
}

// ── Brave: o patch background_mode (JSON de verdade, idempotente) ───────

/// Os códigos do contrato original: 1 = já curado (nada a fazer) ·
/// 2 = patch aplicado (escrita atômica) · 3 = perfil exótico/corrompido
/// (sem tocar). O dono do arquivo é preservado pelo chamador.
pub fn brave_bg_patch(caminho: &Path) -> u8 {
    let Ok(bytes) = std::fs::read(caminho) else {
        return 3;
    };
    let Ok(mut doc) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return 3;
    };
    if !doc.is_object() {
        return 3;
    }
    if let Some(bm) = doc.get("background_mode") {
        if bm.get("enabled") == Some(&serde_json::Value::Bool(false)) {
            return 1; // idempotente: a chave false não é reescrita
        }
    }
    let bm = doc
        .as_object_mut()
        // invariante de compilação (juiz F28: julgado objeto acima)
        .expect("julgado objeto acima")
        .entry("background_mode")
        .or_insert_with(|| serde_json::json!({}));
    if !bm.is_object() {
        *bm = serde_json::json!({});
    }
    bm.as_object_mut()
        // invariante de compilação (juiz F28: objeto recém-vestido)
        .expect("objeto recém-vestido")
        .insert("enabled".to_string(), serde_json::Value::Bool(false));
    let Ok(novo) = serde_json::to_vec(&doc) else {
        return 3;
    };
    if elite_core::persist::write_atomic(caminho, &novo).is_err() {
        return 3;
    }
    2
}

// ── E74: as 5 reescritas EXATAS dos binds de volume/brilho ───────────────

/// As 5 reescritas do rc.xml (pactl/brightnessctl → swayosd-client com
/// fallback): devolve (novo texto, nº de binds reescritos).
pub fn binds_osd_reescreve(texto: &str) -> (String, usize) {
    const REGRAS: [(&str, &str); 5] = [
        (
            r#"command="pactl set-sink-volume @DEFAULT_SINK@ +5%""#,
            r#"command="sh -c 'swayosd-client --volume +5 || pactl set-sink-volume @DEFAULT_SINK@ +5%'""#,
        ),
        (
            r#"command="pactl set-sink-volume @DEFAULT_SINK@ -5%""#,
            r#"command="sh -c 'swayosd-client --volume -5 || pactl set-sink-volume @DEFAULT_SINK@ -5%'""#,
        ),
        (
            r#"command="pactl set-sink-mute @DEFAULT_SINK@ toggle""#,
            r#"command="sh -c 'swayosd-client --volume mute-toggle || pactl set-sink-mute @DEFAULT_SINK@ toggle"'""#,
        ),
        (
            r#"command="brightnessctl set +10%""#,
            r#"command="sh -c 'swayosd-client --brightness +10% || brightnessctl set +10%'""#,
        ),
        (
            r#"command="brightnessctl set 10%-""#,
            r#"command="sh -c 'swayosd-client --brightness -10% || brightnessctl set 10%-'"#,
        ),
    ];
    let mut novo = texto.to_string();
    let mut n = 0usize;
    for (de, para) in REGRAS {
        if novo.contains(de) {
            novo = novo.replace(de, para);
            n += 1;
        }
    }
    (novo, n)
}

// ── a resolução executiva de TODO Execute (menu.xml ∪ rc.xml) ────────────

/// O shlex do python (posix: aspas consumidas, escapes fora de aspas) —
/// None = aspas/escapes desbalanceados (o comando é réu, não o juiz).
pub fn shlex_split(s: &str) -> Option<Vec<String>> {
    let mut toks: Vec<String> = Vec::new();
    let mut atual = String::new();
    let mut tem_atual = false;
    let mut aspas: Option<char> = None;
    let mut escapado = false;
    for ch in s.chars() {
        if escapado {
            atual.push(ch);
            tem_atual = true;
            escapado = false;
            continue;
        }
        match ch {
            '\\' if aspas.is_none() => {
                escapado = true;
                tem_atual = true;
            }
            '\\' if aspas == Some('"') => {
                atual.push(ch);
                tem_atual = true;
            }
            '\'' if aspas.is_none() => {
                aspas = Some('\'');
                tem_atual = true;
            }
            '\'' if aspas == Some('\'') => {
                aspas = None;
            }
            '"' if aspas.is_none() => {
                aspas = Some('"');
                tem_atual = true;
            }
            '"' if aspas == Some('"') => {
                aspas = None;
            }
            c if c.is_whitespace() && aspas.is_none() => {
                if tem_atual {
                    toks.push(std::mem::take(&mut atual));
                    tem_atual = false;
                }
            }
            c => {
                atual.push(c);
                tem_atual = true;
            }
        }
    }
    if escapado || aspas.is_some() {
        return None; // desbalanceado: shlex levantaria ValueError
    }
    if tem_atual {
        toks.push(atual);
    }
    Some(toks)
}

/// A resolução de TODO `action name="Execute"` do menu ∪ rc: cada
/// comando aponta para um binário REAL (airootfs, compilado, pacote,
/// alias ou base do sistema) — devolve (total, réus).
pub fn resolve_exec(
    menu: &Path,
    rc: &Path,
    bindir: &Path,
    pkgfile: &Path,
    buildfile: &Path,
) -> (usize, Vec<String>) {
    let mut airootfs: BTreeSet<String> = BTreeSet::new();
    if let Ok(rd) = std::fs::read_dir(bindir) {
        for e in rd.flatten() {
            if let Some(n) = e.file_name().to_str() {
                airootfs.insert(n.to_string());
            }
        }
    }
    let mut pacotes: BTreeSet<String> = BTreeSet::new();
    if let Ok(txt) = std::fs::read_to_string(pkgfile) {
        for ln in txt.lines() {
            let l = ln.trim();
            if !l.is_empty() && !l.starts_with('#') {
                if let Some(primeiro) = l.split_whitespace().next() {
                    pacotes.insert(primeiro.to_string());
                }
            }
        }
    }
    let mut compilados: BTreeSet<String> = [
        "elite-daemon", "craft-bar-rs", "craft-dock-rs", "craft-dump",
        // F35: o craft-pick voltou a ser script de casa (o overlay o entrega)
        "craft-update", "craft-clean", "craft-help", "craft-audit",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if let Ok(src) = std::fs::read_to_string(buildfile) {
        let re = regex::Regex::new(r"for b in ([a-z0-9 \-]+) do")
        .expect("regex literal da casa"); // invariante de compilação (juiz F28: literal travado no fonte)
        for m in re.captures_iter(&src) {
            if let Some(grupo) = m.get(1) {
                for b in grupo.as_str().split_whitespace() {
                    compilados.insert(b.to_string());
                }
            }
        }
    }
    let aliases: BTreeMap<&str, &str> = [
        ("blueman-manager", "blueman"), ("blueman-adapters", "blueman"),
        ("wl-copy", "wl-clipboard"), ("wl-paste", "wl-clipboard"),
        ("pactl", "libpulse"), ("swayosd-client", "swayosd"), ("brave", "brave-origin"),
        // v177 — o cliente da central de notificações (o W-S-n do rc.xml
        // abre o swaync pela porta oficial; o pacote vive no packages.add
        // — o bin é do pacote, como o swayosd-client irmão)
        ("swaync-client", "swaync"),
        ("xauth", "xorg-xauth"), ("xhost", "xorg-xhost"), ("7z", "7zip"),
        ("paccache", "pacman-contrib"),
    ]
    .into_iter()
    .collect();
    let base: BTreeSet<&str> =
        ["sh", "systemctl", "xdg-open", "zsh", "gsettings", "loginctl", "env"]
            .into_iter()
            .collect();
    let palavras: BTreeSet<&str> = [
        "for", "in", "do", "done", "if", "then", "else", "elif", "fi",
        "exec", "export", "command", "local", "return", "while", "case", "esac",
    ]
    .into_iter()
    .collect();

    let resolve = |b: &str| -> bool {
        airootfs.contains(b)
            || compilados.contains(b)
            || pacotes.contains(b)
            || aliases.get(b).is_some_and(|a| pacotes.contains(*a))
            || base.contains(b)
    };

    // o primeiro binário principal de um comando (a gramática da casa:
    // foot wrapper, sh -c, ${TERMINAL:-X}, cadeia for, senão 1º token útil)
    let primeiro_binario = |cmd: &str| -> Option<String> {
        let cmd = cmd.trim();
        let toks = shlex_split(cmd)?;
        let mut toks = toks;
        if toks.first().map(String::as_str) == Some("foot") {
            if toks.len() == 1 {
                return Some("foot".to_string());
            }
            toks.remove(0);
            // 1.0-104 — AS FLAGS DO foot CAEM ANTES DO -e (o menu vestiu
            // o craft-help com a GEOMETRIA `foot -W 115x28 -e`: o juízo
            // antigo parava no VALOR da flag como se fosse binário):
            // o -e é o TERMINADOR — as outras flags caem com o VALOR
            // colado (o token seguinte que não começa com '-')
            while let Some(t) = toks.first().cloned() {
                if t == "-e" {
                    toks.remove(0);
                    break;
                }
                if t.starts_with('-') {
                    toks.remove(0);
                    if !toks.is_empty() && !toks[0].starts_with('-') {
                        toks.remove(0); // o valor da flag (115x28 do -W)
                    }
                    continue;
                }
                break; // corpo direto sem -e: o token é o alvo
            }
        }
        let mut corpo = toks.join(" ");
        if let Some(resto) = corpo.strip_prefix("sh -c ") {
            corpo = resto.to_string();
        } else if corpo.starts_with("sh -c") {
            corpo = corpo.replacen("sh -c", "", 1).trim_start_matches(char::is_whitespace).to_string();
        }
        let re_term = regex::Regex::new(r"\$\{TERMINAL:-(\w[\w\-]*)\}")
        .expect("regex literal"); // invariante de compilação (juiz F28)
        if let Some(m) = re_term.captures(&corpo) {
            return Some(m[1].to_string());
        }
        let re_chain =
            regex::Regex::new(r"for\s+\w+\s+in\s+([\w\.\-]+(?:\s+[\w\.\-]+)*)\s*;")
                .expect("regex literal"); // invariante de compilação (juiz F28)
        if let Some(m) = re_chain.captures(&corpo) {
            if let Some(primeiro) = m[1].split_whitespace().next() {
                return Some(primeiro.to_string());
            }
        }
        let plano = corpo
            .replace("&&", " ")
            .replace("||", " ")
            .replace([';', '|'], " ");
        for t in shlex_split(&plano).unwrap_or_default() {
            if palavras.contains(t.as_str())
                || t.starts_with('-')
                || t.contains('=')
                || t.contains('/')
                || t.starts_with('$')
            {
                continue;
            }
            return Some(t);
        }
        None
    };

    let mut total = 0usize;
    let mut reus: Vec<String> = Vec::new();
    for arq in [menu, rc] {
        let texto = std::fs::read_to_string(arq).unwrap_or_default();
        let nome = arq.file_name().and_then(|n| n.to_str()).unwrap_or("?").to_string();
        for comando in comandos_execute(&texto) {
            total += 1;
            match primeiro_binario(&comando) {
                None => reus.push(format!("{nome}: Execute sem binário principal: {}", comando.chars().take(60).collect::<String>())),
                Some(prim) => {
                    if !resolve(&prim) {
                        reus.push(format!(
                            "{nome}: '{prim}' não existe na casa (command='{}')",
                            comando.chars().take(60).collect::<String>()
                        ));
                    }
                }
            }
        }
    }
    // os fósseis históricos NUNCA voltam como Execute (a mordaça da casa)
    // F26 — O CRAFT-LOGOUT SAI DA LISTA: ele é o ENCERRAR ORDEIRO VIVO da
    // casa (1.0-108 etapa 2-d — o orquestrador cai primeiro, as
    // superfícies, os agentes e SÓ ENTÃO o labwc --exit); o fóssil de
    // E143 era o MENU DE SESSÃO craft-power (o binário morreu junto — o
    // texto de era o chamava de "menu de launcher"; o launcher aposentou na
    // F33 e a história do fóssil segue contada SEM o nome de era) — o
    // wrapper ordeiro segue dono do "Encerrar sessão" do menu.xml
    const FOSSEIS: [&str; 10] = [
        "craft-drawer", "craft-bars", "craft-connect", "craft-menu",
        "craft-player", "craft-power", "craft-audio-route",
        "craft-dock-gui", "craft-pin-pick", "craft-toplevel",
    ];
    for arq in [menu, rc] {
        let texto = std::fs::read_to_string(arq).unwrap_or_default();
        let nome = arq.file_name().and_then(|n| n.to_str()).unwrap_or("?").to_string();
        for f in FOSSEIS {
            if texto.contains(&format!("command=\"{f}")) || texto.contains(&format!(" {f} ")) {
                // o grep literal do juízo original: command="…fóssil…"
                let re = regex::Regex::new(&format!(r#"command="([^"]*\b{}\b[^"]*)""#, regex::escape(f)))
                    .expect("regex de fóssil"); // invariante de compilação (juiz F28: literal travado no fonte)
                for m in re.captures_iter(&texto) {
                    reus.push(format!(
                        "{nome}: fóssil '{f}' em Execute (command='{}')",
                        m[1].chars().take(50).collect::<String>()
                    ));
                }
            }
        }
    }
    (total, reus)
}

/// Os valores de `command` de todo `<action name="Execute" .../>` do texto
/// (atributo em elemento vazio ou par aberto/fechado — a gramática labwc).
fn comandos_execute(texto: &str) -> Vec<String> {
    use quick_xml::events::Event;
    let mut leitor = quick_xml::Reader::from_str(texto);
    let mut buf = Vec::new();
    let mut comandos = Vec::new();
    loop {
        match leitor.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name().as_ref() == b"action" {
                    let mut nome = String::new();
                    let mut comando = String::new();
                    for a in e.attributes().flatten() {
                        if a.key.as_ref() == b"name" {
                            nome = String::from_utf8_lossy(&a.value).into_owned();
                        } else if a.key.as_ref() == b"command" {
                            // v157 — O COMANDO DESCAPADO (a lição da CI: o
                            // `&quot;` do título "Ajuda — comandos da Elite"
                            // ficava LITERAL no tokenizador — o shlex via
                            // `&quot;Ajuda` como UM token e o pedaço `—` do
                            // título virava RÉU como se fosse binário; o
                            // valor do atributo é ENTIDADE XML e o juiz
                            // julga o COMANDO de verdade, aspas restauradas)
                            comando = a
                                .unescape_value()
                                .map(|v| v.into_owned())
                                .unwrap_or_else(|_| String::from_utf8_lossy(&a.value).into_owned());
                        }
                    }
                    if nome == "Execute" {
                        comandos.push(comando);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break, // XML quebrado: o juízo xml_ok acusa antes
            _ => {}
        }
        buf.clear();
    }
    comandos
}

/// F26 — A CHECAGEM CRUZADA ShowMenu × menu-id: TODO
/// `<action name="ShowMenu" menu="X">` (do rc.xml OU do próprio menu.xml)
/// tem de apontar para um `<menu id="X">` DEFINIDO no menu.xml — o labwc
/// grita 'no menu with id' no arranque e a tecla morre CALADA (a perícia
/// do dump-forense 1.0-145: o W-Escape apontava para um elite-sessao que
/// a reescrita F7 nunca definiu; o 'VÁLIDO' de sintaxe mentia para os
/// DOIS arquivos separados). Devolve (total de refs checadas, réus
/// nomeados); réus vazios = o cruzamento casa.
pub fn menus_cruzam(menu_xml: &str, rc_xml: &str) -> (usize, Vec<String>) {
    use quick_xml::events::Event;
    // FASE 1 — os ids definidos em QUALQUER nível do menu.xml (a única
    // casa de definições do labwc; coletados INTEIROS antes de qualquer
    // julgamento — a referência pode preceder a definição no documento)
    let mut ids: Vec<String> = Vec::new();
    {
        let mut leitor = quick_xml::Reader::from_str(menu_xml);
        let mut buf = Vec::new();
        loop {
            match leitor.read_event_into(&mut buf) {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                    if e.name().as_ref() == b"menu" {
                        for a in e.attributes().flatten() {
                            if a.key.as_ref() == b"id" {
                                let id = String::from_utf8_lossy(&a.value).into_owned();
                                if !id.is_empty() && !ids.contains(&id) {
                                    ids.push(id);
                                }
                            }
                        }
                    }
                }
                Ok(Event::Eof) => break,
                Err(_) => break, // XML quebrado: o juízo xml_ok acusa antes
                _ => {}
            }
            buf.clear();
        }
    }
    // FASE 2 — TODO ShowMenu dos DOIS arquivos aponta para um id da fase 1
    let mut total = 0usize;
    let mut reus: Vec<String> = Vec::new();
    for (nome, texto) in [("menu.xml", menu_xml), ("rc.xml", rc_xml)] {
        let mut leitor = quick_xml::Reader::from_str(texto);
        let mut buf = Vec::new();
        loop {
            match leitor.read_event_into(&mut buf) {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                    if e.name().as_ref() == b"action" {
                        let mut acao = String::new();
                        let mut alvo = String::new();
                        for a in e.attributes().flatten() {
                            if a.key.as_ref() == b"name" {
                                acao = String::from_utf8_lossy(&a.value).into_owned();
                            } else if a.key.as_ref() == b"menu" {
                                alvo = String::from_utf8_lossy(&a.value).into_owned();
                            }
                        }
                        if acao == "ShowMenu" && !alvo.is_empty() {
                            total += 1;
                            if !ids.contains(&alvo) {
                                reus.push(format!(
                                    "{nome}: ShowMenu → '{alvo}' sem <menu id> definido no menu.xml (tecla morta — o labwc grita 'no menu with id')"
                                ));
                            }
                        }
                    }
                }
                Ok(Event::Eof) => break,
                Err(_) => break, // XML quebrado: o juízo xml_ok acusa antes
                _ => {}
            }
            buf.clear();
        }
    }
    (total, reus)
}

/// F28 (1.0-148) — AS AÇÕES QUE O labwc 0.20.3 NÃO FALA (blacklist
/// estrita certificada por EVIDÊNCIA de runtime: o journal da 1.0-147
/// registrou 'Invalid action: MoveToCenter' ×8 — a F27 trocou o fóssil
/// "Center" de era por OUTRO fóssil; nenhum dos dois mora no léxico).
/// A lista é a gêmea estendida da `ACOES_ERA_LABWC` do craft-dump-rs
/// (a certificação de lá é por ausência no labwc-config(5) — nada de
/// palpite: ação FORA da lista é intocada e válida de sempre; ESTA
/// adiciona os dois fósseis de centralização que o journal provou).
pub const ACOES_INVALIDAS_LABWC: &[&str] = &[
    // a herança Openbox que o labwc nunca falou (a lista F23 de sempre)
    "Desktop", "DesktopLeft", "DesktopRight", "DesktopUp", "DesktopDown",
    "DesktopLast", "AddDesktop", "RemoveDesktop", "ToggleDock",
    "DirectionalFocus", "DirectionalTargetWindow", "MoveRelative",
    "ResizeRelative", "ShadeRelative", "UnshadeRelative", "SetDecor",
    // os fósseis de centralização (prova: journal 1.0-147 ×8 + auditor
    // de era marcando 'Acoes invalidas: Center' desde a F14)
    "Center", "MoveToCenter",
];

/// F28 → F29 (1.0-149) — O JUÍZO SEMÂNTICO dos `<action name="...">` do
/// rc.xml contra o labwc real: devolve os réus nomeados (`action:Center`…)
/// — vazio = o papel não veste nenhuma ação que o compositor recuse no
/// arranque (a recusa é o 'Invalid action' do labwc.log/journal: regra
/// INERTE, o utilitário nasce no 0,0 de sempre).
/// F29 — O ACENTO DE CENTRALIZAÇÃO VIRA RÉU: o dump da 1.0-148 provou
/// que o `MoveTo x="center" y="center"` da F28 é a PIOR espécie de
/// fóssil — o labwc ACEITA a ação (nenhum 'Invalid action' no journal)
/// e o parse do acento não-numérico vira 0,0: a "regra válida" MOVE a
/// janela para o canto que o `<placement><policy>center</policy>` do
/// v1.2 já centralizava sozinho. O juiz agora acusa o
/// `move-to:acentos` quando o MoveTo veste qualquer acento x/y que
/// não é INTEIRO EM PIXELS (a única gramática do labwc-actions(5);
/// "center" é LENDA de man que nunca existiu).
pub fn acoes_invalidas_labwc(texto: &str) -> Vec<String> {
    use quick_xml::events::Event;
    let mut achados: Vec<String> = Vec::new();
    let mut leitor = quick_xml::Reader::from_str(texto);
    let mut buf = Vec::new();
    loop {
        match leitor.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name().as_ref() == b"action" {
                    let mut nome = String::new();
                    let mut acento_ruim = false;
                    for a in e.attributes().flatten() {
                        if a.key.as_ref() == b"name" {
                            nome = String::from_utf8_lossy(&a.value).into_owned();
                        } else if (a.key.as_ref() == b"x" || a.key.as_ref() == b"y")
                            && nome == "MoveTo"
                        {
                            let acento = String::from_utf8_lossy(&a.value).into_owned();
                            if acento.parse::<i64>().is_err() {
                                acento_ruim = true;
                            }
                        }
                    }
                    if ACOES_INVALIDAS_LABWC.contains(&nome.as_str()) {
                        let achado = format!("action:{nome}");
                        if !achados.contains(&achado) {
                            achados.push(achado);
                        }
                    }
                    // F29 — o MoveTo de acento não-inteiro move para (0,0)
                    if acento_ruim {
                        let achado = "move-to:acentos".to_string();
                        if !achados.contains(&achado) {
                            achados.push(achado);
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break, // XML quebrado: o juízo xml_ok acusa antes
            _ => {}
        }
        buf.clear();
    }
    achados
}

// ── F29 (1.0-149) — O JUIZ DOS LANÇADORES .desktop (Exec/TryExec/Icon) ─────

/// A BASE UPSTREAM do archcraft (o que a ISO herda do perfil de montagem —
/// o Calamares instalador e o GParted que "já viaja na ISO"): o mundo do
/// juiz não é SÓ o packages.add da dose, é o chão inteiro do ISO vivo.
const BASE_UPSTREAM: &[&str] = &["calamares", "gparted"];

/// O MAPA ÍCONE→PACOTE da dose (o nome do ícone que o .desktop pede e o
/// pacote da casa que o entrega em /usr/share/icons/hicolor): a calibração
/// da árvore — foot, CoolerControl, blueman, nwg-look, octopi.
const ICONES_DE_PACOTE: &[(&str, &str)] = &[
    ("foot", "foot"),
    ("foot-client", "foot"),
    ("blueman", "blueman"),
    ("nwg-look", "nwg-look"),
    // v156 — o octopi saiu da casa (a unificação da loja); a linha de
    // era é LÁPIDE: o ícone mora no pacote do polvo que não volta
    // v158 — a lápide do pacote da Loja: o cachyos-packageinstaller
    // NÃO entrega ícone nenhum com o próprio nome (a captura real da
    // 1.0-157 fotografou o fantasma em branco na gaveta); o override
    // da casa pede system-software-install — que é do TEMA (embaixo)
    ("org.coolercontrol.CoolerControl", "coolercontrol"),
];

/// OS ÍCONES DO CHÃO UPSTREAM (o tema archcraft-* e os lançadores do
/// perfil de montagem — o Calamares do instalador e o GParted).
const ICONES_UPSTREAM: &[&str] = &["calamares", "gparted"];

/// OS ÍCONES PADRÃO DE TEMA (utilities-terminal e a família preferences-*:
/// o papirus-icon-theme da dose entrega TODOS em qualquer tamanho).
const ICONES_DE_TEMA: &[&str] = &[
    "utilities-terminal",
    "preferences-desktop-remote-desktop",
    "network-workgroup",
    "camera-video",
    // v158 — o glifo freedesktop da Loja de Aplicativos (a captura real
    // da 1.0-157 provou que o pacote não traz ícone com o nome dele;
    // o Papirus da casa entrega este em todos os tamanhos)
    "system-software-install",
    // v169 — o glifo applications-games do MODO CONSOLE saiu JUNTO com
    // o elite-bigpicture.desktop (a decisão fechada do dono: a porta
    // morreu inteira — o launchpad da Steam usa o ícone DELE)
];

/// F29 — O PRIMEIRO BINÁRIO do campo Exec (a gramática desktop: o `env`
/// abre a linha com VAR=valor coladas, o bin de verdade é o primeiro
/// token LIMPO — `env GSK_RENDERER=gl flatpak run …` veste `flatpak`;
/// os campos %f/%u do freedesktop caem com o token).
fn primeiro_binario_desktop(exec: &str) -> Option<String> {
    for tok in exec.split_whitespace() {
        if tok == "env" || tok.contains('=') || tok.starts_with('%') {
            continue; // as atribuições do env e os campos do freedesktop
        }
        if tok == "sudo" || tok == "sh" || tok == "-c" {
            continue; // o enfaixamento de sempre (a mesma escola do resolve_exec)
        }
        return Some(tok.to_string());
    }
    None
}

/// F29 — O ÍCONE RESOLVE no chão? (absoluto → existe na árvore; nome →
/// arquivo no tema da árvore, pacote da dose, chão upstream, tema padrão,
/// prefixo archcraft- do perfil ou a export do Flatpak do próprio app)
fn icone_resolve(
    icone: &str,
    raiz: &Path,
    pacotes: &BTreeSet<String>,
    eh_flatpak: bool,
) -> bool {
    if icone.starts_with('/') {
        return raiz.join(icone.trim_start_matches('/')).exists();
    }
    if eh_flatpak {
        return true; // a export do Flatpak entrega o ícone do próprio app
    }
    if icone.starts_with("archcraft-") {
        return true; // o tema do perfil de montagem (o chão upstream)
    }
    if ICONES_UPSTREAM.contains(&icone) || ICONES_DE_TEMA.contains(&icone) {
        return true;
    }
    if let Some((_, pacote)) = ICONES_DE_PACOTE.iter().find(|(nome, _)| *nome == icone) {
        return pacotes.contains(*pacote);
    }
    // o nome resolve em ALGUM tema da árvore? (hicolor/*/apps/nome.png…)
    icone_em_algum_tema(icone, &raiz.join("usr/share/icons"))
        || icone_em_algum_tema(icone, &raiz.join("usr/share/pixmaps"))
}

/// varre o dir (recursivo, teto de profundidade 5) procurando o ícone por
/// nome em qualquer tamanho/tema/categoria — o freedesktop resolve assim
fn icone_em_algum_tema(icone: &str, dir: &Path) -> bool {
    fn varre(icone: &str, dir: &Path, profundidade: u8) -> bool {
        if profundidade == 0 {
            return false;
        }
        let Ok(rd) = std::fs::read_dir(dir) else {
            return false;
        };
        for e in rd.flatten() {
            let Ok(tipo) = e.file_type() else { continue };
            if tipo.is_dir() {
                if varre(icone, &e.path(), profundidade - 1) {
                    return true;
                }
            } else if let Some(nome) = e.file_name().to_str() {
                let sem_ext = nome.split('.').next().unwrap_or("");
                if sem_ext == icone
                    && matches!(
                        nome.rsplit('.').next(),
                        Some("png") | Some("svg") | Some("svgz") | Some("xpm")
                    )
                {
                    return true;
                }
            }
        }
        false
    }
    varre(icone, dir, 5)
}

/// F29 (1.0-149) — O JUIZ DOS LANÇADORES: TODO `.desktop` VISÍVEL da
/// árvore (sem `NoDisplay=true` — o que o dono CLICA) precisa de Exec=
/// com binário real (airootfs · pacote da dose · compilado · upstream),
/// TryExec= que resolva (a lição do gearlever: a chave mentia) e Icon=
/// que resolva em arquivo do tema/pacote/upstream/flatpak. Os overrides
/// OCULTOS (NoDisplay — a ocultação de era dos apps que saíram) são
/// contados à parte: o juízo deles é o bem-formado (seção + Exec), nunca
/// a existência do alvo (ocultar o que não está na dose é o OFÍCIO
/// deles). Devolve (visíveis julgados, réus).
/// v159 — O MAPA BINÁRIO→PACOTE (o Exec fala o nome do BINÁRIO e o juiz
/// resolve pelo PACOTE que o entrega: o cachyos-pi é o bin do
/// cachyos-packageinstaller — o project() upstream nomeia o bin diferente
/// do pacote; o desktop_resolve casa pelo mapa antes de acusar)
const BINS_DE_PACOTE: &[(&str, &str)] = &[
    ("cachyos-pi", "cachyos-packageinstaller"),
];

/// v159 (Fase 0) — OS PACOTES BANIDOS DA CASA (a auditoria estática
/// nomeou os fósseis: o qt5-virtualkeyboard REAL é proibido no chão — a
/// ISO carrega o STUB de solver do build.sh, zero runtime; o
/// archcraft-cursor-qogirr é lápide desde a v156; o gtk-engine-murrine é
/// engine de GTK2 sem um app GTK2 na casa). O juiz: um banido na lista
/// de pacotes EXPLÍCITOS é réu imediato — a porteira e a ceifa da dose
/// convergem para o mesmo estado.
const PACOTES_BANIDOS: &[&str] = &[
    "qt5-virtualkeyboard",
    "archcraft-cursor-qogirr",
    "gtk-engine-murrine",
];

pub fn desktop_resolve(raiz: &Path, bindir: &Path, pkgfile: &Path) -> (usize, Vec<String>) {
    // o mundo: os bins da casa (airootfs/usr/local/bin), os pacotes da
    // dose, os compilados do workspace e a base upstream do ISO
    let mut mundo: BTreeSet<String> = BTreeSet::new();
    if let Ok(rd) = std::fs::read_dir(bindir) {
        for e in rd.flatten() {
            if let Some(n) = e.file_name().to_str() {
                mundo.insert(n.to_string());
            }
        }
    }
    let mut pacotes: BTreeSet<String> = BTreeSet::new();
    if let Ok(txt) = std::fs::read_to_string(pkgfile) {
        for ln in txt.lines() {
            let l = ln.trim();
            if !l.is_empty() && !l.starts_with('#') {
                if let Some(primeiro) = l.split_whitespace().next() {
                    pacotes.insert(primeiro.to_string());
                }
            }
        }
    }
    for c in ["elite-daemon", "craft-bar-rs", "craft-dock-rs", "craft-dump", "craft-osd"] {
        mundo.insert(c.to_string());
    }
    for b in BASE_UPSTREAM {
        mundo.insert(b.to_string());
    }
    for p in &pacotes {
        mundo.insert(p.clone());
    }
    // v159 — O BANIMENTO FALA PRIMEIRO (a Fase 0): pacote banido na
    // lista explícita é réu com nome e sobrenome — nada de resolver
    // ícone de um fóssil que a dose ceifa do chão
    let mut reus: Vec<String> = pacotes
        .iter()
        .filter(|p| PACOTES_BANIDOS.contains(&p.as_str()))
        .map(|p| format!("packages: '{p}' é BANIDO da casa (Fase 0 v159 — a ceifa da dose remove; a lista não pode nomeá-lo)"))
        .collect();

    let resolve_bin = |bin: &str| -> bool {
        // v159 — o mapa binário→pacote fala PRIMEIRO (o bin de nome próprio
        // resolve pelo pacote que o entrega na lista da dose)
        if let Some((_, pacote)) = BINS_DE_PACOTE.iter().find(|(b, _)| *b == bin) {
            if pacotes.contains(*pacote) {
                return true;
            }
        }
        if let Some(caminho) = bin.strip_prefix('/') {
            // absoluto: existe na árvore OU o basename vive no mundo (o
            // /usr/bin/* do upstream chega pelo pacote, não pela árvore)
            raiz.join(caminho.trim_start_matches('/')).exists() || mundo.contains(bin.rsplit('/').next().unwrap_or(bin))
        } else {
            mundo.contains(bin)
        }
    };

    let mut visiveis = 0usize;
    let mut ocultos = 0usize;
    for base in ["usr/local/share/applications", "usr/share/applications"] {
        let dir = raiz.join(base);
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            let Some(nome) = path.file_name().and_then(|n| n.to_str()) else { continue };
            if !nome.ends_with(".desktop") {
                continue;
            }
            let Ok(texto) = std::fs::read_to_string(&path) else {
                reus.push(format!("{nome}: ilegível"));
                continue;
            };
            if !texto.contains("[Desktop Entry]") {
                reus.push(format!("{nome}: sem a seção [Desktop Entry]"));
                continue;
            }
            let exec = campo(&texto, "Exec");
            let tryexec = campo(&texto, "TryExec");
            let icone = campo(&texto, "Icon");
            let oculto = texto.lines().any(|l| l.trim() == "NoDisplay=true");
            if oculto {
                // o ofício do oculto: esconder o que saiu — o alvo nem
                // precisa existir; o papel só precisa ser bem-formado
                ocultos += 1;
                if exec.is_none() {
                    reus.push(format!("{nome}: oculto mas SEM Exec= (papel malformado)"));
                }
                continue;
            }
            visiveis += 1;
            let eh_flatpak = texto.lines().any(|l| l.starts_with("X-Flatpak="))
                || exec.as_deref().map(|e| e.contains("flatpak run")).unwrap_or(false);
            match exec.as_deref().and_then(primeiro_binario_desktop) {
                None => reus.push(format!("{nome}: Exec= sem binário principal")),
                Some(bin) => {
                    if !resolve_bin(&bin) {
                        reus.push(format!(
                            "{nome}: Exec= aponta '{bin}' que não existe (airootfs/pacote/upstream)"
                        ));
                    }
                }
            }
            if let Some(te) = tryexec.as_deref() {
                if !resolve_bin(te.trim()) {
                    reus.push(format!(
                        "{nome}: TryExec= '{te}' não resolve (a lição do gearlever — a chave mentia)"
                    ));
                }
            }
            match icone.as_deref() {
                None => reus.push(format!("{nome}: sem Icon= (o lançador nasce sem cara)")),
                Some(ic) => {
                    if !icone_resolve(ic, raiz, &pacotes, eh_flatpak) {
                        reus.push(format!(
                            "{nome}: Icon= '{ic}' não resolve (tema/hicolor/pixmaps/pacote/flatpak)"
                        ));
                    }
                }
            }
        }
    }
    let _ = ocultos; // a voz do CLI (o total conta os VISÍVEIS julgados)
    (visiveis, reus)
}

/// lê o VALOR de um campo `Campo=` do [Desktop Entry] (primeira ocorrência
/// da chave em linha própria — a gramática dos .desktop do freedesktop)
fn campo(texto: &str, chave: &str) -> Option<String> {
    let prefixo = format!("{chave}=");
    for ln in texto.lines() {
        let l = ln.trim();
        if l.starts_with(&prefixo) {
            return Some(l[prefixo.len()..].trim().to_string());
        }
    }
    None
}

// ── v160 (Commit 3) — O DOMÍNIO GAMING/EAC (a era out-of-the-box) ─────────
// A sonda de TODAS as camadas da era EAC Linux v2: kernel, device, sysctl,
// limites, escalonador, runtimes 32/64, Secure Boot e Kernel Lockdown. A
// LEI DO INFORMATIVO é a do doctor de sempre: Secure Boot desligado NÃO é
// doença (é escolha do boot), o kernel BORE no lugar do EAC não é doença
// (bootar pela entrada EAC é a escolha do momento de jogar), o scx-lavd
// ausente não é doença (o BORE do kernel é o travesseiro da casa) — RÉU é
// só a camada QUEBRADA: ntsync ausente/fechado, max_map_count baixo, o
// soft do nofile abaixo do piso do esync, o loader 64-bit do Vulkan morto.
//
// O FALSO POSITIVO QUE ESTE DOMÍNIO MATA: o rig dump fotografou o
// coolercontrold chamando o lockdown LSM de "SecureBoot" — a sonda
// Super-I/O dele é bloqueada pelo LSM [integrity], NÃO pelo Secure Boot
// do firmware; os DOIS fatos moram em campos SEPARADOS aqui (a efivar
// SecureBoot-* é FIRMWARE; /sys/kernel/security/lockdown é o LSM do
// KERNEL — bichos diferentes, o conflation do coolercontrol morre na
// porta). E o legado BIOS sem efivarfs é "desconhecido", NUNCA
// "desligado" (o falso positivo que a casa não comete).

/// O BYTE DE VALOR da efivar SecureBoot-* (o payload = 4 bytes de
/// atributos + o valor — o MESMO juízo do doctor da casa): Some(1)
/// ligado, Some(0) desligado, None = payload curto demais para julgar.
pub fn byte_efivar_secureboot(bytes: &[u8]) -> Option<u8> {
    match bytes {
        [_, _, _, _, v, ..] => Some(*v),
        _ => None,
    }
}

/// O MODO ATIVO do lockdown LSM: o /sys/kernel/security/lockdown lista os
/// modos com o ATIVO entre colchetes ("none [integrity] confidentiality");
/// sem colchete (ou "none" ativo) = sem lockdown.
pub fn modo_lockdown(texto: &str) -> &str {
    let Some(abertura) = texto.find('[') else {
        return "none";
    };
    let resto = &texto[abertura + 1..];
    match resto.find(']') {
        Some(fim) => resto[..fim].trim(),
        None => "none",
    }
}

/// O PAR soft/hard do "Max open files" do /proc/self/limits (o processo do
/// audit lê os limites DELE MESMO — o reflexo do DefaultLimitNOFILE da
/// casa no filho do userd; "unlimited" não é número: None, sem chute).
pub fn parse_nofile_limits(texto: &str) -> Option<(u64, u64)> {
    for ln in texto.lines() {
        if ln.starts_with("Max open files") {
            // o rótulo são TRÊS palavras ("Max open files") — os números
            // vestem nos campos 3 e 4 da linha, a MESMA gramática do
            // nth(3) do craft-dump desde a 1.0-149 (o campos[1] de
            // nascimento lia "open": parse None, o campo nascia n/d —
            // a suíte do CI é quem pericia o núcleo, o sandbox não tem
            // toolchain e o pulo honesto escondeu o réu até a run verde)
            let numeros: Vec<&str> = ln.split_whitespace().skip(3).collect();
            if numeros.len() >= 2 {
                let soft = numeros[0].parse::<u64>().ok()?;
                let hard = numeros[1].parse::<u64>().ok()?;
                return Some((soft, hard));
            }
        }
    }
    None
}

/// v160 — A SONDA DO DOMÍNIO GAMING/EAC: lê as camadas sob `raiz` (o rig
/// vivo pericia com "/"; o teste de unidade alimenta a árvore de mentira)
/// e devolve (campos, réus) — os CAMPOS são o retrato (cada linha
/// "fato: valor"), os RÉUS são as camadas quebradas. Zero fork: só
/// leitura de /proc, /sys, /dev e /usr (a gramática do doctor).
pub fn gaming_eac(raiz: &Path) -> (Vec<String>, Vec<String>) {
    let mut campos: Vec<String> = Vec::new();
    let mut reus: Vec<String> = Vec::new();

    // KERNEL: o release de /proc/version (o 3º campo da linha — "7.3.8-1-
    // cachyos-eac"); o EAC vivo é NOTÍCIA boa, o BORE é a escolha de sempre
    // (bootar pela entrada EAC é o momento de jogar — nunca réu)
    let versao = std::fs::read_to_string(raiz.join("proc/version")).unwrap_or_default();
    let release = versao.split_whitespace().nth(2).unwrap_or("n/d").to_string();
    if release.contains("cachyos-eac") {
        campos.push(format!(
            "kernel: {release} (o kernel EAC da casa vivo — Fortnite/EAC pronto)"
        ));
    } else if release.contains("cachyos") {
        campos.push(format!(
            "kernel: {release} (o kernel EAC não é o vivo — boot pela entrada EAC é a escolha do momento de jogar)"
        ));
    } else {
        campos.push(format!("kernel: {release}"));
    }

    // DEVICE: /dev/ntsync existe E é 0666 (a regra 60-ntsync.rules da casa;
    // o Proton fala com o device DIRETO — fechado é privilégio de root)
    match std::fs::metadata(raiz.join("dev/ntsync")) {
        Ok(md) => {
            use std::os::unix::fs::MetadataExt;
            let modo = md.mode() & 0o777;
            if modo == 0o666 {
                campos.push(
                    "ntsync: /dev/ntsync vivo, modo 0666 (a regra da casa — o Proton lê o device direto)"
                        .to_string(),
                );
            } else {
                reus.push(format!(
                    "ntsync: /dev/ntsync presente com modo 0{modo:o} (a regra 60-ntsync.rules pede 0666 — udevadm control --reload && udevadm trigger)"
                ));
            }
        }
        Err(_) => {
            reus.push(
                "ntsync: /dev/ntsync ausente (o módulo sobe pelo elite-ntsync.conf; o Proton da casa espera o device — PROTON_USE_NTSYNC)"
                    .to_string(),
            );
        }
    }

    // SYSCTL: vm.max_map_count >= 1048576 (o alvo das referências EAC —
    // UE5/Proton reservam milhares de mapeamentos por processo)
    match std::fs::read_to_string(raiz.join("proc/sys/vm/max_map_count"))
        .ok()
        .and_then(|t| t.trim().parse::<u64>().ok())
    {
        Some(n) if n >= 1_048_576 => {
            campos.push(format!(
                "max_map_count: {n} (o alvo 1048576 da casa — UE5/Proton/EAC sem ENOMEM)"
            ));
        }
        Some(n) => {
            reus.push(format!(
                "max_map_count: {n} < 1048576 (o 99-elite-gaming.conf veste 1048576 — o jogo cai com ENOMEM no meio da partida)"
            ));
        }
        None => campos.push("max_map_count: n/d (/proc/sys/vm/max_map_count ilegível)".to_string()),
    }

    // LIMITES: o soft/hard do nofile DO PRÓPRIO PROCESSO (o reflexo do
    // 50-elite-nofile.conf da casa; réu só abaixo do PISO do esync 524288)
    match std::fs::read_to_string(raiz.join("proc/self/limits"))
        .ok()
        .and_then(|t| parse_nofile_limits(&t))
    {
        Some((soft, hard)) => {
            campos.push(format!(
                "ulimit -n: soft {soft} · hard {hard} (o teto da casa 1048576:2097152 veste no login — a sessão corrente segue com o que nasceu)"
            ));
            if soft < 524_288 {
                reus.push(format!(
                    "ulimit -n: soft {soft} < 524288 (o piso do esync — o drop-in 50-elite-nofile.conf veste nos gerenciadores; o próximo login nasce com o teto)"
                ));
            }
        }
        None => campos.push("ulimit -n: n/d (o /proc/self/limits não abriu)".to_string()),
    }

    // ESCALONADOR: o scx-lavd da casa — a prova viva é o processo no /proc;
    // /sys/kernel/sched_ext é a ConditionPathExists da unit (kernel sem
    // sched_ext = unit PULADA, o BORE segue — o travesseiro, nunca réu)
    let sched_ext = raiz.join("sys/kernel/sched_ext").exists();
    let scx_vivo = std::fs::read_dir(raiz.join("proc"))
        .map(|d| {
            d.flatten().any(|e| {
                let nome = e.file_name().to_string_lossy().into_owned();
                if !nome.chars().all(|c| c.is_ascii_digit()) {
                    return false;
                }
                std::fs::read_to_string(e.path().join("comm"))
                    .map(|c| c.trim() == "scx_lavd")
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false);
    if scx_vivo {
        campos.push(
            "scx-lavd: o processo vivo no /proc (o escalonador latência-first da casa)".to_string(),
        );
    } else if sched_ext {
        campos.push(
            "scx-lavd: o kernel tem sched_ext mas o processo não vive (a unit ConditionPathExists pula sem o diretório — o BORE do kernel segue)"
                .to_string(),
        );
    } else {
        campos.push(
            "scx-lavd: /sys/kernel/sched_ext ausente (o kernel não fala sched_ext — o BORE do kernel é o chão da casa)"
                .to_string(),
        );
    }

    // RUNTIMES 32/64: os loaders do Vulkan e os ICDs do vendor (a ISO v160
    // carrega o par 64+32; rigs de era vestem on-demand pelo elite-tune)
    let loader64 = raiz.join("usr/lib/libvulkan.so.1").exists();
    let loader32 = raiz.join("usr/lib32/libvulkan.so.1").exists();
    let mut icds: Vec<String> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(raiz.join("usr/share/vulkan/icd.d")) {
        for e in rd.flatten() {
            let nome = e.file_name().to_string_lossy().into_owned();
            if let Some(base) = nome.strip_suffix(".json") {
                icds.push(base.to_string());
            }
        }
    }
    icds.sort();
    if loader64 {
        let l32 = if loader32 {
            "✓".to_string()
        } else {
            "ausente (o lib32-vulkan-icd-loader da ISO — rigs de era vestem pelo elite-tune)"
                .to_string()
        };
        let lista = if icds.is_empty() {
            "NENHUM em /usr/share/vulkan/icd.d/ (instale o driver do vendor: sudo elite-drivers --apply)".to_string()
        } else {
            icds.join(", ")
        };
        campos.push(format!("vulkan: loader 64-bit ✓ · loader 32-bit {l32} · ICDs: {lista}"));
    } else {
        reus.push(
            "vulkan: o loader 64-bit ausente em /usr/lib/libvulkan.so.1 (o pacote vulkan-icd-loader da dose veste — TODO Vulkan morre sem o loader)"
                .to_string(),
        );
    }

    // SECURE BOOT: a efivar do FIRMWARE (byte 4 do payload — os 4 primeiros
    // são os atributos); o diretório ausente inteiro é LEGACY BIOS:
    // "desconhecido", NUNCA "desligado" (o falso positivo que não existe)
    let mut sb = "Secure Boot: desconhecido (UEFI sem a efivar SecureBoot-* acessível)".to_string();
    if raiz.join("sys/firmware/efi/efivars").exists() {
        if let Ok(rd) = std::fs::read_dir(raiz.join("sys/firmware/efi/efivars")) {
            for e in rd.flatten() {
                if !e.file_name().to_string_lossy().starts_with("SecureBoot-") {
                    continue;
                }
                if let Ok(b) = std::fs::read(e.path()) {
                    sb = match byte_efivar_secureboot(&b) {
                        Some(1) => {
                            "Secure Boot: ligado (a cadeia do firmware verifica kernel/bootloader)"
                                .to_string()
                        }
                        Some(0) => {
                            "Secure Boot: desligado (escolha do boot — o guiado veste: elite-tune --secureboot)"
                                .to_string()
                        }
                        _ => "Secure Boot: desconhecido (a efivar abriu sem payload legível)".to_string(),
                    };
                    break;
                }
            }
        }
    } else {
        sb = "Secure Boot: legacy BIOS (desconhecido — o efivarfs não existe neste boot)".to_string();
    }
    campos.push(sb);

    // KERNEL LOCKDOWN: o LSM do KERNEL — o campo SEPARADO que mata o
    // conflation do coolercontrol (a sonda Super-I/O dele morre no
    // [integrity], não na cadeia do firmware — bichos diferentes)
    let lock = std::fs::read_to_string(raiz.join("sys/kernel/security/lockdown"))
        .map(|t| match modo_lockdown(&t) {
            "none" => {
                "Kernel Lockdown: none (o LSM sem modo ativo — o kmem do root segue aberto)".to_string()
            }
            modo => format!(
                "Kernel Lockdown: {modo} (o LSM ativo — módulo não assinado e kmem do root vedados; a sonda Super-I/O do coolercontrold morre no [integrity]: NÃO é Secure Boot)"
            ),
        })
        .unwrap_or_else(|_| {
            "Kernel Lockdown: sem o arquivo (o kernel não expõe o LSM — sem lockdown)".to_string()
        });
    campos.push(lock);

    (campos, reus)
}

// ── o molde dos testes do núcleo (a lei do degrau: std-only) ─────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acoes_invalidas_labwc_acusa_os_fosseis_e_aprova_o_canonico() {
        // a regressão da 1.0-147: o journal registrou 'Invalid
        // MoveToCenter' ×8 — a F27 trocou um fóssil por outro
        let f27 = "<labwc_config><windowRules>\
<windowRule identifier=\"gparted\"><action name=\"MoveToCenter\" /></windowRule>\
<windowRule identifier=\"pwvucontrol\"><action name=\"Center\" /></windowRule>\
</windowRules></labwc_config>";
        let reus = acoes_invalidas_labwc(f27);
        assert_eq!(reus.len(), 2, "os dois fósseis nomeados: {reus:?}");
        assert!(reus.contains(&"action:Center".to_string()));
        assert!(reus.contains(&"action:MoveToCenter".to_string()));
        // F29 — a regressão da 1.0-148: o MoveTo x=center/y=center não
        // era recusado, era PARSEADO como 0,0 — a "regra válida" movia
        // a janela para o canto. O juiz agora nomeia o acento ruim
        let f28 = "<labwc_config><windowRules>\
<windowRule identifier=\"gparted\"><action name=\"MoveTo\" x=\"center\" y=\"center\" /></windowRule>\
</windowRules></labwc_config>";
        let reus_f28 = acoes_invalidas_labwc(f28);
        assert_eq!(reus_f28.len(), 1, "o acento não-inteiro nomeado: {reus_f28:?}");
        assert!(reus_f28.contains(&"move-to:acentos".to_string()));
        // a gramática CANÔNICA de verdade (F29): MoveTo de INTEIROS
        // EM PIXELS (a única que o labwc-actions(5) fala) — limpa
        let f29 = "<labwc_config><windowRules>\
<windowRule identifier=\"gparted\"><action name=\"MoveTo\" x=\"520\" y=\"320\" /></windowRule>\
</windowRules><keyboard><keybind key=\"W-l\">\
<action name=\"Execute\" command=\"craft-lock\" />\
</keybind></keyboard></labwc_config>";
        assert!(acoes_invalidas_labwc(f29).is_empty(), "o canônico veste");
        // o fóssil Openbox de era continua réu (a herança F23)
        assert_eq!(
            acoes_invalidas_labwc("<labwc_config><keyboard><keybind key=\"A-Tab\">\
<action name=\"DesktopLeft\" /></keybind></keyboard></labwc_config>"),
            vec!["action:DesktopLeft".to_string()]
        );
    }

    #[test]
    fn menus_cruzam_acusa_a_tecla_morta_e_aprova_o_cruzado() {
        let menu = "<openbox_menu><menu id=\"root-menu\" label=\"R\">\
<menu id=\"elite-sessao\" label=\"S\">\
<item label=\"Sair\"><action name=\"Execute\" command=\"craft-logout\" /></item>\
</menu></menu></openbox_menu>";
        let rc = "<labwc_config><keyboard>\
<keybind key=\"W-Escape\"><action name=\"ShowMenu\" menu=\"elite-sessao\" /></keybind>\
<keybind key=\"W-space\"><action name=\"ShowMenu\" menu=\"root-menu\" /></keybind>\
</keyboard></labwc_config>";
        let (total, reus) = menus_cruzam(menu, rc);
        assert_eq!(total, 2);
        assert!(reus.is_empty(), "cruzamento limpo: {reus:?}");
        // a regressão F7 do dump-forense: o menu NÃO define elite-sessao
        let fossil = "<openbox_menu><menu id=\"root-menu\" label=\"R\"></menu></openbox_menu>";
        let (total_f, reus_f) = menus_cruzam(fossil, rc);
        assert_eq!(total_f, 2);
        assert_eq!(reus_f.len(), 1, "só o elite-sessao é réu: {reus_f:?}");
        assert!(reus_f[0].contains("elite-sessao"), "o réu nomeia o alvo: {}", reus_f[0]);
        assert!(reus_f[0].contains("rc.xml"), "o réu nomeia o arquivo: {}", reus_f[0]);
    }

    #[test]
    fn xml_bem_formado_julga_os_dois_lados() {
        assert!(xml_bem_formado("<labwc_menu><menu /></labwc_menu>"));
        assert!(xml_bem_formado(
            "<?xml version=\"1.0\"?><!-- c --><a x=\"1\"><b>texto</b></a>"
        ));
        assert!(!xml_bem_formado("<a><b></a></b>")); // aninhamento quebrado
        assert!(!xml_bem_formado("<a></a><b></b>")); // dois roots colados
        assert!(!xml_bem_formado("<a></a>lixo")); // conteúdo após o root
        assert!(!xml_bem_formado("<a>")); // root aberto
        assert!(xml_bem_formado("<a>&amp;&#231;</a>")); // entidades legítimas
        assert!(!xml_bem_formado("<a>&amp</a>")); // entidade sem fechar
        // 1.0-105 — A LEI E156/8 NO JUIZ DE CASA (o quick-xml tolerava e o
        // xmllint do Canal reprovava: '--' dentro de comentário é réu da
        // ESPECIFICAÇÃO — o juiz de casa pega o réu ANTES do Canal)
        assert!(xml_bem_formado("<!-- comentário honesto --><a />"));
        assert!(!xml_bem_formado(
            "<!-- o foot não aceita --title=VALOR colado --><a />"
        ));
    }

    #[test]
    fn menu_sem_orfao_acusa_o_membro_fora_de_tag() {
        assert!(menu_sem_orfao("<menu><item /></menu>"));
        assert!(menu_sem_orfao("<menu>\n  <item />\n</menu>")); // só whitespace
        assert!(!menu_sem_orfao("<menu>texto</menu>")); // el.text sujo
        assert!(!menu_sem_orfao("<menu><item /></menu> órfão")); // el.tail sujo
        assert!(!menu_sem_orfao("<menu><![CDATA[x]]></menu>")); // CDATA é texto
        assert!(!menu_sem_orfao("<menu><item")); // quebrado nem chega a ser menu
    }

    // ── F4 (1.0-123) — O TETO E136 = 20 (o rótulo de 19 comporta; a ──────
    //      regressão vira teste: o menu-labels do juiz conta cada rótulo)

    #[test]
    fn f4_os_rotulos_do_menu_saem_na_ordem_e_completos() {
        let xml = "<openbox_menu>\
             <menu id=\"root-menu\" label=\"Raiz\">\
             <item label=\"Monitor de Recursos\"><action name=\"Execute\" command=\"resources\" /></item>\
             <item label=\"Discos\" />\
             <menu id=\"sub\" label=\"Captura de tela\" />\
             </menu></openbox_menu>";
        let rotulos = rotulos_menu(xml);
        assert_eq!(rotulos, vec!["Raiz", "Monitor de Recursos", "Discos", "Captura de tela"]);
        // o rótulo de 19 da F4 veste o teto NOVO; nada passa de 20
        assert_eq!("Monitor de Recursos".chars().count(), 19);
        assert!(rotulos.iter().all(|r| r.chars().count() <= 20));
        // um rótulo de 21 é réu do teto (o juiz da porteira aponta)
        assert!("Um rótulo bem comprido demais!!".chars().count() > 20);
        // sem label: lista vazia; parse quebrado: o que deu
        assert!(rotulos_menu("<menu><item /></menu>").is_empty());
        assert_eq!(rotulos_menu("<menu><item label=\"A\">").len(), 1);
    }

    #[test]
    fn ini_confere_a_licao_e137_e_o_estrito_do_ini_da_casa() {
        let bom = "[main]\nfont=monospace\n[colors]\nbackground=000000\n";
        assert!(ini_confere(bom, false, &[]));
        assert!(ini_confere(bom, true, &[]));
        let exigidas = ["main".into(), "colors".into(), "border".into()];
        assert!(ini_confere(&format!("{bom}[border]\nwidth=1\n"), true, &exigidas));
        assert!(!ini_confere(bom, true, &exigidas)); // border ausente
        assert!(!ini_confere("font=monospace\n", false, &[])); // sem seção NENHUMA
        assert!(!ini_confere("[main]\na=1\na=2\n", true, &[])); // chave duplicada
        // comentários e continuação legítimos:
        assert!(ini_confere("# nota\n; outra\n[main]\nfont=mono\n  continuação\n", true, &[]));
    }

    #[test]
    fn yaml_valido_julga_o_gate_da_v11() {
        assert!(yaml_valido("chave: valor\nlista:\n  - a\n  - b\n"));
        assert!(yaml_valido("# só comentário\n"));
        assert!(!yaml_valido("chave: [fechando\n"));
        assert!(!yaml_valido("a: 1\n b: 2:\n c [\n"));
    }

    #[test]
    fn calamares_confere_resolve_as_instancias_da_sequencia() {
        let raiz = std::env::temp_dir().join(format!("elite-calamares-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        let cal = raiz.join("etc/calamares/modules");
        std::fs::create_dir_all(&cal).unwrap();
        std::fs::write(
            raiz.join("etc/calamares/settings.conf"),
            "# comentário\nsequence:\n  - show:\n      - welcome\n  - exec:\n      - shellprocess@btrfs\ninstances:\n  - id: btrfs\n    module: shellprocess\n    config: btrfs.conf\n",
        )
        .unwrap();
        std::fs::write(cal.join("btrfs.conf"), "script: \"echo ok\"\n").unwrap();
        let (n, k) = calamares_confere(&raiz).expect("conf válido");
        assert_eq!(n, 2); // settings.conf + btrfs.conf
        assert_eq!(k, 2); // welcome + shellprocess@btrfs
        // a instância apontando para config AUSENTE:
        std::fs::write(
            raiz.join("etc/calamares/settings.conf"),
            "sequence:\n  - exec:\n      - shellprocess@sumido\ninstances:\n  - id: sumido\n    module: shellprocess\n    config: sumido.conf\n",
        )
        .unwrap();
        assert!(calamares_confere(&raiz).is_err());
        // YAML quebrado num módulo:
        std::fs::write(cal.join("btrfs.conf"), "script: [quebrado\n").unwrap();
        std::fs::write(
            raiz.join("etc/calamares/settings.conf"),
            "sequence:\n  - exec:\n      - shellprocess@btrfs\ninstances:\n  - id: btrfs\n    module: shellprocess\n    config: btrfs.conf\n",
        )
        .unwrap();
        assert!(calamares_confere(&raiz).is_err());
        let _ = std::fs::remove_dir_all(&raiz);
    }

    #[test]
    fn shlex_split_e_aspas_sagradas() {
        assert_eq!(shlex_split("foot -e craft-game menu").unwrap()[0], "foot");
        assert_eq!(shlex_split("a 'b c' \"d e\"").unwrap(), ["a", "b c", "d e"]);
        assert_eq!(shlex_split(r#"exec "${TERMINAL:-foot}""#).unwrap(), ["exec", "${TERMINAL:-foot}"]);
        assert_eq!(shlex_split("a\\ b").unwrap(), ["a b"]); // escape fora de aspas
        assert!(shlex_split("aspas 'abertas").is_none());
        assert!(shlex_split("barra \\").is_none());
    }

    #[test]
    fn binds_osd_reescreve_as_5_exatas() {
        let rc = "<keybind><action name=\"Execute\" command=\"pactl set-sink-volume @DEFAULT_SINK@ +5%\" /></keybind>";
        let (novo, n) = binds_osd_reescreve(rc);
        assert_eq!(n, 1);
        assert!(novo.contains("swayosd-client --volume +5 || pactl set-sink-volume"));
        assert_eq!(binds_osd_reescreve(rc).0.matches("swayosd-client").count(), 1);
        let (n2, n) = binds_osd_reescreve(&novo);
        assert_eq!(n, 0); // idempotente
        assert_eq!(n2, novo);
    }

    #[test]
    fn brave_bg_patch_os_tres_veredictos() {
        let dir = std::env::temp_dir().join(format!("elite-brave-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("Local State");
        // exótico/corrompido: 3
        std::fs::write(&f, "não é json").unwrap();
        assert_eq!(brave_bg_patch(&f), 3);
        // curado: 1
        std::fs::write(&f, r#"{"background_mode":{"enabled":false}}"#).unwrap();
        assert_eq!(brave_bg_patch(&f), 1);
        // patch: 2 + o valor fica false (idempotente na 2ª rodada)
        std::fs::write(&f, r#"{"background_mode":{"enabled":true},"outra":1}"#).unwrap();
        assert_eq!(brave_bg_patch(&f), 2);
        assert_eq!(brave_bg_patch(&f), 1);
        let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(d["background_mode"]["enabled"], serde_json::Value::Bool(false));
        assert_eq!(d["outra"], serde_json::Value::from(1)); // o resto preservado
        // sem background_mode nenhum: nasce o objeto
        std::fs::write(&f, r#"{"a":1}"#).unwrap();
        assert_eq!(brave_bg_patch(&f), 2);
        let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(d["background_mode"]["enabled"], serde_json::Value::Bool(false));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_exec_julga_binarios_reais_e_fosseis() {
        let dir = std::env::temp_dir().join(format!("elite-resolve-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let bin = dir.join("bin");
        let skel = dir.join("skel");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::create_dir_all(&skel).unwrap();
        std::fs::write(bin.join("craft-lock"), "#!/bin/sh\n").unwrap();
        let menu = skel.join("menu.xml");
        let rc = skel.join("rc.xml");
        std::fs::write(
            &menu,
            "<menu><item label=\"Fechar\"><action name=\"Execute\" command=\"craft-lock\" /></item>\
             <item label=\"Terminal\"><action name=\"Execute\" command=\"foot\" /></item>\
             <item label=\"Jogo\"><action name=\"Execute\" command=\"foot -e craft-game menu\" /></item>\
             <item label=\"Ajuda\"><action name=\"Execute\" command=\"foot -W 115x28 -e craft-help\" /></item></menu>",
        )
        .unwrap();
        std::fs::write(
            &rc,
            "<labwc_config><keybind key=\"W-x\"><action name=\"Execute\" command=\"foot\" /></keybind>\
             <keybind key=\"W-y\"><action name=\"Execute\" command=\"sh -c 'swayosd-client --volume +5 || pactl set-sink-volume @DEFAULT_SINK@ +5%'\" /></keybind></labwc_config>",
        )
        .unwrap();
        let pkgf = dir.join("packages.add");
        std::fs::write(&pkgf, "# comentário\nfoot\nswayosd\nlibpulse\ncraft-game\ncraft-help\n").unwrap();
        let buildf = dir.join("build.sh");
        std::fs::write(&buildf, "    for b in craft-update craft-clean do\n        :\n    done\n").unwrap();
        let (total, reus) = resolve_exec(&menu, &rc, &bin, &pkgf, &buildf);
        assert_eq!(total, 6);
        assert!(reus.is_empty(), "réus inesperados: {reus:?}");
        // v157 — O TÍTULO COM ASPAS E TRAVESSÃO (a regressão da CI: o
        // `&quot;` descapado vira UM token do shlex — o `—` do título
        // NUNCA é binário e o alvo do -e resolve)
        std::fs::write(
            &menu,
            "<menu><item label=\"Ajuda\"><action name=\"Execute\" command=\"foot -W 115x28 -T &quot;Ajuda — comandos da Elite&quot; -e craft-help\" /></item>             <item label=\"Atualizar\"><action name=\"Execute\" command=\"foot -T &quot;Atualizar o sistema&quot; -e craft-update\" /></item></menu>",
        )
        .unwrap();
        let (total, reus) = resolve_exec(&menu, &rc, &bin, &pkgf, &buildf);
        assert_eq!(total, 4, "os DOIS itens com título aspas contam (+ os 2 do rc)");
        assert!(reus.is_empty(), "o título com &quot; e — não gera réu: {reus:?}");
        // binário inexistente é réu:
        std::fs::write(
            &menu,
            "<menu><item label=\"X\"><action name=\"Execute\" command=\"binario-fantasma\" /></item></menu>",
        )
        .unwrap();
        let (total, reus) = resolve_exec(&menu, &rc, &bin, &pkgf, &buildf);
        assert_eq!(total, 3);
        assert!(reus.iter().any(|r| r.contains("binario-fantasma")));
        // fóssil é réu mesmo existindo:
        std::fs::write(
            &menu,
            "<menu><item label=\"X\"><action name=\"Execute\" command=\"craft-bars\" /></item></menu>",
        )
        .unwrap();
        let (_, reus) = resolve_exec(&menu, &rc, &bin, &pkgf, &buildf);
        assert!(reus.iter().any(|r| r.contains("fóssil 'craft-bars'")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ── F29 (1.0-149) — o juiz dos lançadores .desktop ──

    #[test]
    fn f29_desktop_resolve_o_lancador_sadio_e_os_reus() {
        let dir = std::env::temp_dir().join(format!("elite-dsk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let apps = dir.join("usr/local/share/applications");
        let bindir = dir.join("usr/local/bin");
        std::fs::create_dir_all(&apps).unwrap();
        std::fs::create_dir_all(&bindir).unwrap();
        let pkgf = dir.join("packages.add");
        std::fs::write(&pkgf, "foot\ncoolercontrol\nflatpak\n").unwrap();

        // o LANÇADOR SADIO: bin da dose + ícone do pacote
        std::fs::write(
            apps.join("bom.desktop"),
            "[Desktop Entry]\nType=Application\nName=Bom\nExec=foot\nIcon=foot\n",
        )
        .unwrap();
        // o FLATPAK: o env abre a linha, o ícone vem da export
        std::fs::write(
            apps.join("app-flat.desktop"),
            "[Desktop Entry]\nType=Application\nName=F\nExec=env GSK=gl flatpak run app.f\nIcon=app.f\nX-Flatpak=app.f\n",
        )
        .unwrap();
        // o OCULTO de era (NoDisplay): só o bem-formado importa
        std::fs::write(
            apps.join("oculto.desktop"),
            "[Desktop Entry]\nType=Application\nName=O\nExec=bin-que-saiu\nIcon=saiu\nNoDisplay=true\n",
        )
        .unwrap();
        let (visiveis, reus) = desktop_resolve(&dir, &bindir, &pkgf);
        assert_eq!(visiveis, 2);
        assert!(reus.is_empty(), "réus inesperados: {reus:?}");

        // O TRIO DE RÉUS de verdade: Exec morto, TryExec mentiroso (a
        // lição do gearlever), Icon fantasma
        std::fs::write(
            apps.join("mau.desktop"),
            "[Desktop Entry]\nType=Application\nName=Mau\nExec=bin-fantasma\nTryExec=gearlever\nIcon=icone-fantasma\n",
        )
        .unwrap();
        let (visiveis, reus) = desktop_resolve(&dir, &bindir, &pkgf);
        assert_eq!(visiveis, 3);
        assert!(reus.iter().any(|r| r.contains("bin-fantasma")), "réus: {reus:?}");
        assert!(reus.iter().any(|r| r.contains("TryExec= 'gearlever'")), "réus: {reus:?}");
        assert!(reus.iter().any(|r| r.contains("icone-fantasma")), "réus: {reus:?}");
        // o oculto NÃO é réu (o ofício dele é esconder o que saiu)
        assert!(!reus.iter().any(|r| r.contains("oculto")), "réus: {reus:?}");

        // o ABSOLUTO da casa resolve (o craft-root-gui do bindir)
        std::fs::write(bindir.join("craft-root-gui"), "#!/bin/sh\n").unwrap();
        std::fs::write(
            apps.join("mau.desktop"),
            "[Desktop Entry]\nType=Application\nName=Gui\nExec=/usr/local/bin/craft-root-gui gparted %f\nIcon=gparted\n",
        )
        .unwrap();
        let (_, reus) = desktop_resolve(&dir, &bindir, &pkgf);
        assert!(reus.is_empty(), "o absoluto da casa + o ícone upstream: {reus:?}");

        // o ícone por ARQUIVO no tema da árvore (hicolor/apps)
        let tema = dir.join("usr/share/icons/hicolor/48x48/apps");
        std::fs::create_dir_all(&tema).unwrap();
        std::fs::write(tema.join("casa.png"), b"png").unwrap();
        std::fs::write(
            apps.join("tema.desktop"),
            "[Desktop Entry]\nType=Application\nName=T\nExec=foot\nIcon=casa\n",
        )
        .unwrap();
        let (_, reus) = desktop_resolve(&dir, &bindir, &pkgf);
        assert!(reus.is_empty(), "o ícone do tema da árvore: {reus:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn f29_o_primeiro_binario_da_linha_exec() {
        // a gramática: o env cola VAR=valor, o bin é o primeiro token limpo
        assert_eq!(
            primeiro_binario_desktop("env GSK_RENDERER=gl flatpak run --system app"),
            Some("flatpak".into())
        );
        assert_eq!(primeiro_binario_desktop("foot --server"), Some("foot".into()));
        assert_eq!(
            primeiro_binario_desktop("env QTWEBENGINE_FLAGS=--disable-gpu coolercontrol"),
            Some("coolercontrol".into())
        );
        assert_eq!(primeiro_binario_desktop("sudo /usr/local/bin/x"), Some("/usr/local/bin/x".into()));
        assert_eq!(primeiro_binario_desktop("env A=1"), None, "só atribuições");
    }

    // ── v160 (Commit 3) — o domínio gaming/EAC (o rig de mentira) ──

    #[test]
    fn v160_o_dominio_gaming_eac_retrata_as_camadas_e_acusa_os_reus() {
        let dir = std::env::temp_dir().join(format!("elite-gaming-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // o rig SADIO de mentira: kernel EAC vivo, ntsync 0666, max_map no
        // alvo, teto de fds da casa, scx_lavd no /proc, loaders 64+32, ICDs
        // dos dois vendors, Secure Boot ligado e lockdown em [integrity]
        for d in [
            "proc/sys/vm", "proc/self", "proc/42", "dev", "sys/kernel/security",
            "sys/firmware/efi/efivars", "usr/lib", "usr/lib32", "usr/share/vulkan/icd.d",
        ] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        std::fs::write(dir.join("proc/version"), "Linux version 7.3.8-1-cachyos-eac (root@archcraft) #1 SMP PREEMPT_DYNAMIC\n").unwrap();
        std::fs::write(dir.join("proc/42/comm"), "scx_lavd\n").unwrap();
        std::fs::write(dir.join("proc/sys/vm/max_map_count"), "1048576\n").unwrap();
        std::fs::write(dir.join("proc/self/limits"), "Limit                     Soft Limit           Hard Limit           Units\nMax open files            1048576              2097152              files\n").unwrap();
        std::fs::write(dir.join("dev/ntsync"), b"nt").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.join("dev/ntsync"), std::fs::Permissions::from_mode(0o666)).unwrap();
        std::fs::write(dir.join("sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c"), [0x07u8, 0, 0, 0, 1]).unwrap();
        std::fs::write(dir.join("sys/kernel/security/lockdown"), "none [integrity] confidentiality\n").unwrap();
        std::fs::write(dir.join("usr/lib/libvulkan.so.1"), b"").unwrap();
        std::fs::write(dir.join("usr/lib32/libvulkan.so.1"), b"").unwrap();
        std::fs::write(dir.join("usr/share/vulkan/icd.d/radeon_icd.x86_64.json"), "{}").unwrap();
        std::fs::write(dir.join("usr/share/vulkan/icd.d/radeon_icd.i686.json"), "{}").unwrap();
        let (campos, reus) = gaming_eac(&dir);
        assert!(reus.is_empty(), "o rig sadio não tem réu: {reus:?}");
        assert!(campos.iter().any(|c| c.contains("7.3.8-1-cachyos-eac")), "o release no papel: {campos:?}");
        assert!(campos.iter().any(|c| c.contains("modo 0666")), "o modo do ntsync: {campos:?}");
        assert!(campos.iter().any(|c| c.contains("max_map_count: 1048576")), "o alvo: {campos:?}");
        assert!(campos.iter().any(|c| c.contains("soft 1048576 · hard 2097152")), "o teto de fds: {campos:?}");
        assert!(campos.iter().any(|c| c.contains("scx-lavd: o processo vivo")), "o escalonador: {campos:?}");
        assert!(campos.iter().any(|c| c.contains("loader 32-bit ✓ · ICDs: radeon_icd.i686")), "os runtimes: {campos:?}");
        assert!(campos.iter().any(|c| c.contains("Secure Boot: ligado")), "a efivar lida: {campos:?}");
        assert!(campos.iter().any(|c| c.contains("Kernel Lockdown: integrity")), "o lockdown É CAMPO SEPARADO: {campos:?}");
        // os RÉUS de verdade: ntsync fechado, max_map baixo, soft abaixo do
        // piso do esync (as camadas QUEBRADAS da era EAC)
        std::fs::set_permissions(dir.join("dev/ntsync"), std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::write(dir.join("proc/sys/vm/max_map_count"), "65530\n").unwrap();
        std::fs::write(dir.join("proc/self/limits"), "Max open files            1024                 524288              files\n").unwrap();
        let (_, reus) = gaming_eac(&dir);
        assert!(reus.iter().any(|r| r.contains("modo 0600")), "o ntsync fechado: {reus:?}");
        assert!(reus.iter().any(|r| r.contains("65530 < 1048576")), "o max_map baixo: {reus:?}");
        assert!(reus.iter().any(|r| r.contains("soft 1024 < 524288")), "o piso do esync: {reus:?}");
        // o LEGACY BIOS: sem efivars é DESCONHECIDO — nunca "desligado"
        let _ = std::fs::remove_dir_all(dir.join("sys/firmware/efi"));
        let (campos, _) = gaming_eac(&dir);
        assert!(campos.iter().any(|c| c.contains("legacy BIOS (desconhecido")), "sem efivarfs o veredito admite: {campos:?}");
        assert!(!campos.iter().any(|c| c.contains("Secure Boot: desligado")), "o falso positivo não existe: {campos:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn v160_os_parseres_do_dominio_gaming_eac() {
        // o byte da efivar SecureBoot (4 de atributos + o valor — o MESMO
        // juízo do doctor)
        assert_eq!(byte_efivar_secureboot(&[0x07, 0, 0, 0, 1]), Some(1));
        assert_eq!(byte_efivar_secureboot(&[0x07, 0, 0, 0, 0]), Some(0));
        assert_eq!(byte_efivar_secureboot(&[0x07, 0, 0, 0, 1, 0xAA]), Some(1));
        assert_eq!(byte_efivar_secureboot(&[0x07, 0, 0]), None);
        // o modo ativo do lockdown (o token ENTRE COLCHETES)
        assert_eq!(modo_lockdown("none [integrity] confidentiality"), "integrity");
        assert_eq!(modo_lockdown("none [confidentiality]"), "confidentiality");
        assert_eq!(modo_lockdown("[none] integrity confidentiality"), "none");
        assert_eq!(modo_lockdown("sem colchetes nenhum"), "none");
        // o par soft/hard do nofile (o "unlimited" não é número: sem chute)
        assert_eq!(parse_nofile_limits("Max open files            1048576              2097152              files"), Some((1048576, 2097152)));
        assert_eq!(parse_nofile_limits("Max open files            unlimited            unlimited            files"), None);
        assert_eq!(parse_nofile_limits("Max cpu time              unlimited            unlimited            seconds"), None);
    }
}
