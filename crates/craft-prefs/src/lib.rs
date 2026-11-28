// ═════════════════════════════════════════════════════════════════════════
// ELITE · craft-prefs — a fundação PURA das Preferências da Sessão (E192 T4)
// ═════════════════════════════════════════════════════════════════════════
// O contrato std-only (a lei do degrau da casa: o núcleo testa sem GTK em
// QUALQUER máquina; a feature gui é o que o Canal liga):
//   · rc.xml  — a leitura e a escrita do bloco <libinput> (o perfil do
//     ponteiro: accelProfile + pointerSpeed), com o VALIDADOR XML embutido
//     ANTES de qualquer substituição (a gramática E107: arquivo que não
//     parseia NUNCA substitui o vivo — a escrita é atômica .tmp→rename);
//   · displays.conf — a linha canônica de cada saída e a alternância do
//     campo adaptive (VRR por monitor — o MESMO formato que o craft-display
//     lê no apply/recover de sempre);
//   · escreve_atomico — a reserva crescente + o rename (a escrita da
//     casa: nada substitui arquivo vivo pela metade).
// ═════════════════════════════════════════════════════════════════════════

/// E192 T4 — O VALIDADOR XML EMBUTIDO (o JUIZ DA CASA: o mesmo
/// xml_bem_formado da porteira — profundidade de tags abertas, o
/// comentário com dois hífens da E107, as entidades e o root que fecha).
/// Nenhuma escrita de rc.xml acontece SEM passar por aqui — o arquivo
/// do dono nunca é trocado por um que o labwc recuse inteiro.
pub fn valida_xml(texto: &str) -> bool {
    craft_tools::audit::xml_bem_formado(texto)
}

/// o perfil do ponteiro do rc.xml (o bloco <libinput> do category default).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct PerfilPonteiro {
    /// flat | adaptive (a curva do libinput)
    pub accel: String,
    /// -1.0..=1.0 (a string crua é a que o labwc lê)
    pub speed: String,
}

impl PerfilPonteiro {
    /// o perfil de FÁBRICA da casa (E192 T3: flat + 0.0 — precisão 1:1).
    pub fn padrao() -> Self {
        Self { accel: "flat".into(), speed: "0.0".into() }
    }
}

/// valida a velocidade (o labwc aceita -1.0..=1.0; a fronteira é do
/// próprio libinput — quem fura devolve erro NOMEADO, nunca escreve lixo).
pub fn speed_valido(speed: &str) -> bool {
    let Ok(v) = speed.trim().parse::<f32>() else {
        return false;
    };
    (-1.0..=1.0).contains(&v)
}

/// LÊ o bloco <libinput><device category="default"> do rc.xml (None quando
/// o arquivo não tem o bloco — domínio de quem editou demais; o chamador
/// decide se veste o default ou recusa).
pub fn ler_ponteiro(rc: &str) -> Option<PerfilPonteiro> {
    let mut dentro_libinput = false;
    let mut dentro_device = false;
    let mut perfil: Option<PerfilPonteiro> = None;
    for linha in rc.lines() {
        let t = linha.trim();
        // a tag EXATA na própria linha (comentário de era NÃO abre bloco)
        if !dentro_libinput {
            if t == "<libinput>" {
                dentro_libinput = true;
            }
            continue;
        }
        if t == "</libinput>" {
            break;
        }
        if t.starts_with("<device") && t.contains("default") {
            dentro_device = true;
            continue;
        }
        if t.starts_with("</device>") {
            dentro_device = false;
            continue;
        }
        if dentro_device {
            let p = perfil.get_or_insert_with(PerfilPonteiro::padrao);
            if let Some(v) = valor_de_tag(t, "accelProfile") {
                p.accel = v;
            } else if let Some(v) = valor_de_tag(t, "pointerSpeed") {
                p.speed = v;
            }
        }
    }
    perfil
}

/// o texto interno de `<tag>valor</tag>` na linha (None se a linha não é
/// a tag pedida; tag COMENTADA não é lida — o comentário começa com
/// '<!--', que não casa o par exato da tag).
fn valor_de_tag(linha: &str, tag: &str) -> Option<String> {
    let abre = format!("<{tag}>");
    let fecha = format!("</{tag}>");
    if linha.starts_with(&abre) && linha.ends_with(&fecha) {
        return Some(linha[abre.len()..linha.len() - fecha.len()].to_string());
    }
    None
}

/// ESCREVE o perfil do ponteiro no rc.xml (a edição é CIRÚRGICA por linha —
/// o arquivo inteiro com seus comentários e a identação do dono seguem
/// BYTE A BYTE; só o par accelProfile/pointerSpeed do device default
/// muda) e o resultado passa PELO VALIDADOR antes de voltar: arquivo
/// inválido NUNCA substitui o vivo (Err nomeado).
pub fn escreve_ponteiro(rc: &str, perfil: &PerfilPonteiro) -> Result<String, String> {
    if perfil.accel != "flat" && perfil.accel != "adaptive" {
        return Err(format!("perfil desconhecido: {} (flat | adaptive)", perfil.accel));
    }
    if !speed_valido(&perfil.speed) {
        return Err(format!("velocidade inválida: {} (o labwc aceita -1.0 até 1.0)", perfil.speed));
    }
    if !rc.contains("<libinput>") || !rc.contains("<device category=\"default\">") {
        return Err("o rc.xml não tem o bloco <libinput> com device default (domínio do dono — nada nasce de força)".into());
    }
    let mut linhas: Vec<String> = Vec::new();
    let mut viu_accel = false;
    let mut viu_speed = false;
    let mut dentro_device = false;
    for linha in rc.lines() {
        let t = linha.trim();
        if t.starts_with("<device") && t.contains("default") {
            dentro_device = true;
            linhas.push(linha.to_string());
            continue;
        }
        if t.starts_with("</device>") {
            // a inserção do par ausente mora no FECHO do device default (o
            // lugar é DENTRO do bloco, depois das escolhas que já vivem lá)
            if dentro_device && (!viu_accel || !viu_speed) {
                if !viu_accel {
                    linhas.push(format!("      <accelProfile>{}</accelProfile>", perfil.accel));
                }
                if !viu_speed {
                    linhas.push(format!("      <pointerSpeed>{}</pointerSpeed>", perfil.speed));
                }
            }
            dentro_device = false;
            linhas.push(linha.to_string());
            continue;
        }
        if dentro_device {
            if t.starts_with("<accelProfile>") {
                linhas.push(format!("      <accelProfile>{}</accelProfile>", perfil.accel));
                viu_accel = true;
                continue;
            }
            if t.starts_with("<pointerSpeed>") {
                linhas.push(format!("      <pointerSpeed>{}</pointerSpeed>", perfil.speed));
                viu_speed = true;
                continue;
            }
        }
        linhas.push(linha.to_string());
    }
    let mut novo = linhas.join("\n");
    if rc.ends_with('\n') {
        novo.push('\n');
    }
    if !valida_xml(&novo) {
        return Err("o rc.xml novo NÃO passou no validador XML (a escrita é recusada — o vivo fica)".into());
    }
    Ok(novo)
}

// ── displays.conf — a linha canônica e o adaptive (VRR) por saída ───────

/// a linha canônica da casa (o MESMO formato que o craft-display lê):
/// NOME|mode:LxA@T|pos:X,Y|scale:S|transform:T|adaptive:ESTADO
pub fn linha_display(
    saida: &str,
    modo: &str,
    pos: &str,
    scale: &str,
    transform: &str,
    adaptive: &str,
) -> String {
    format!("{saida}|mode:{modo}|pos:{pos}|scale:{scale}|transform:{transform}|adaptive:{adaptive}")
}

/// o nome da saída da linha canônica (o campo antes do primeiro '|').
fn nome_da_linha(linha: &str) -> &str {
    linha.split('|').next().unwrap_or("")
}

/// LÊ o adaptive da saída no displays.conf (None = sem linha/sem campo —
/// a saída não fala; o estado vivo segue).
pub fn ler_adaptive(conf: &str, saida: &str) -> Option<String> {
    for linha in conf.lines() {
        let t = linha.trim();
        if !t.starts_with('#') && nome_da_linha(t) == saida {
            for campo in t.split('|').skip(1) {
                if let Some(v) = campo.strip_prefix("adaptive:") {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

/// DEFINE a linha da saída no displays.conf (substitui a linha do MESMO
/// nome; ausente = APPEND no fim — a saída conectada ganha registro na
/// primeira escolha). Comentários e as outras linhas seguem byte a byte.
pub fn define_linha_display(conf: &str, linha: &str) -> String {
    let alvo = nome_da_linha(linha);
    let mut linhas: Vec<String> = Vec::new();
    let mut substituiu = false;
    for l in conf.lines() {
        let t = l.trim_start();
        if !t.starts_with('#') && nome_da_linha(l) == alvo {
            linhas.push(linha.to_string());
            substituiu = true;
        } else {
            linhas.push(l.to_string());
        }
    }
    if !substituiu {
        linhas.push(linha.to_string());
    }
    let mut novo = linhas.join("\n");
    if conf.ends_with('\n') || substituiu {
        novo.push('\n');
    }
    novo
}

/// E192 T4 — A ESCRITA ATÔMICA DA CASA (a reserva crescente + o rename:
/// nada substitui arquivo vivo pela metade — o mesmo desenho do
/// write_atomic da fundação, aqui com o sufixo único do processo).
pub fn escreve_atomico(caminho: &std::path::Path, conteudo: &str) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = caminho.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = caminho.with_extension(format!("tmp.{}", std::process::id()));
    {
        let mut fh = std::fs::File::create(&tmp)?;
        fh.write_all(conteudo.as_bytes())?;
        fh.sync_all()?;
    }
    std::fs::rename(&tmp, caminho)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RC_EXEMPLO: &str = "<labwc_config>\n  <mouse>\n    <context name=\"Root\" />\n  </mouse>\n  <!-- comentário da casa sem dois hífens -->\n  <libinput>\n    <device category=\"default\">\n      <tap>yes</tap>\n      <accelProfile>flat</accelProfile>\n      <pointerSpeed>0.0</pointerSpeed>\n    </device>\n  </libinput>\n</labwc_config>\n";

    const RC_SEM_PAR: &str = "<labwc_config>\n  <libinput>\n    <device category=\"default\">\n      <tap>yes</tap>\n    </device>\n  </libinput>\n</labwc_config>\n";

    #[test]
    fn o_validador_aceita_o_bom_e_recusa_o_torto() {
        assert!(valida_xml(RC_EXEMPLO));
        assert!(valida_xml("<a><b /></a>"));
        // a ferida E107: dois hífens em comentário é arquivo INTEIRO morto
        assert!(!valida_xml("<!-- dois hífens -- aqui -->\n<a />"));
        assert!(!valida_xml("<a><b></a>"));
        assert!(!valida_xml("<a>aberto"));
    }

    #[test]
    fn le_o_perfil_do_ponteiro() {
        let p = ler_ponteiro(RC_EXEMPLO).unwrap();
        assert_eq!(p.accel, "flat");
        assert_eq!(p.speed, "0.0");
    }

    #[test]
    fn o_perfil_padrao_da_casa_e_flat() {
        assert_eq!(PerfilPonteiro::padrao(), PerfilPonteiro { accel: "flat".into(), speed: "0.0".into() });
    }

    #[test]
    fn escreve_substituindo_o_par_existente() {
        let novo = escreve_ponteiro(
            RC_EXEMPLO,
            &PerfilPonteiro { accel: "adaptive".into(), speed: "0.5".into() },
        )
        .unwrap();
        assert!(novo.contains("<accelProfile>adaptive</accelProfile>"));
        assert!(novo.contains("<pointerSpeed>0.5</pointerSpeed>"));
        assert!(!novo.contains("<accelProfile>flat</accelProfile>"));
        // o resto do arquivo segue byte a byte (os comentários e o mouse)
        assert!(novo.contains("comentário da casa sem dois hífens"));
        assert!(novo.contains("<context name=\"Root\" />"));
        assert!(valida_xml(&novo));
    }

    #[test]
    fn escreve_inserindo_o_par_ausente() {
        let novo = escreve_ponteiro(RC_SEM_PAR, &PerfilPonteiro::padrao()).unwrap();
        assert!(novo.contains("<accelProfile>flat</accelProfile>"));
        assert!(novo.contains("<pointerSpeed>0.0</pointerSpeed>"));
        // o tap do dono segue NO LUGAR (a inserção é DEPOIS dele)
        let pos_tap = novo.find("<tap>yes</tap>").unwrap();
        let pos_accel = novo.find("<accelProfile>").unwrap();
        assert!(pos_tap < pos_accel);
        assert!(valida_xml(&novo));
    }

    #[test]
    fn a_escrita_e_idempotente() {
        let a = escreve_ponteiro(RC_EXEMPLO, &PerfilPonteiro::padrao()).unwrap();
        let b = escreve_ponteiro(&a, &PerfilPonteiro::padrao()).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn perfil_fora_da_lei_e_recusado_na_porta() {
        assert!(escreve_ponteiro(RC_EXEMPLO, &PerfilPonteiro { accel: "curva".into(), speed: "0.0".into() }).is_err());
        assert!(escreve_ponteiro(RC_EXEMPLO, &PerfilPonteiro { accel: "flat".into(), speed: "9.9".into() }).is_err());
        assert!(escreve_ponteiro(RC_EXEMPLO, &PerfilPonteiro { accel: "flat".into(), speed: "abc".into() }).is_err());
    }

    #[test]
    fn rc_sem_bloco_e_recusado_sem_forca() {
        assert!(escreve_ponteiro("<labwc_config />", &PerfilPonteiro::padrao()).is_err());
    }

    #[test]
    fn o_speed_valido_conhece_as_fronteiras() {
        assert!(speed_valido("0.0"));
        assert!(speed_valido("-1.0"));
        assert!(speed_valido("1.0"));
        assert!(!speed_valido("1.5"));
        assert!(!speed_valido(""));
        assert!(!speed_valido("rápido"));
    }

    #[test]
    fn a_linha_canonica_da_saida() {
        let l = linha_display("DP-1", "1920x1080@200.000", "0,0", "1", "normal", "enabled");
        assert_eq!(
            l,
            "DP-1|mode:1920x1080@200.000|pos:0,0|scale:1|transform:normal|adaptive:enabled"
        );
    }

    #[test]
    fn le_o_adaptive_da_saida() {
        let conf = "# cabeça da casa\nDP-1|mode:1920x1080@200.000|pos:0,0|scale:1|transform:normal|adaptive:enabled\n";
        assert_eq!(ler_adaptive(conf, "DP-1").as_deref(), Some("enabled"));
        assert_eq!(ler_adaptive(conf, "HDMI-A-1"), None);
        // comentário com nome de saída NÃO é linha de saída
        let conf2 = "# DP-1|adaptive:disabled\n";
        assert_eq!(ler_adaptive(conf2, "DP-1"), None);
    }

    #[test]
    fn alterna_o_adaptive_da_linha_viva() {
        let conf = "DP-1|mode:1920x1080@200.000|pos:0,0|scale:1|transform:normal|adaptive:enabled\n";
        let nova = define_linha_display(
            conf,
            &linha_display("DP-1", "1920x1080@200.000", "0,0", "1", "normal", "disabled"),
        );
        assert_eq!(ler_adaptive(&nova, "DP-1").as_deref(), Some("disabled"));
        // UMA linha só da saída (a substituição não duplica)
        assert_eq!(nova.matches("DP-1|").count(), 1);
    }

    #[test]
    fn a_saida_nova_ganha_linha_por_append() {
        let conf = "DP-1|mode:1920x1080@200.000|pos:0,0|scale:1|transform:normal|adaptive:enabled\n";
        let nova = define_linha_display(
            conf,
            &linha_display("HDMI-A-1", "1920x1080@60.000", "1920,0", "1", "normal", "enabled"),
        );
        assert!(nova.contains("DP-1|mode:"));
        assert!(nova.contains("HDMI-A-1|mode:"));
        assert_eq!(ler_adaptive(&nova, "HDMI-A-1").as_deref(), Some("enabled"));
    }

    #[test]
    fn comentarios_da_casa_sobrevivem_a_escrita() {
        let conf = "# Archcraft ELITE · displays.conf\nDP-1|mode:1920x1080@200.000|pos:0,0|scale:1|transform:normal|adaptive:enabled\n";
        let nova = define_linha_display(
            conf,
            &linha_display("DP-1", "1920x1080@200.000", "0,0", "1", "normal", "disabled"),
        );
        assert!(nova.starts_with("# Archcraft ELITE · displays.conf"));
    }

    #[test]
    fn a_escrita_atomica_entrega_o_conteudo() {
        let dir = std::env::temp_dir().join(format!("elite-prefs-{}", std::process::id()));
        let alvo = dir.join("displays.conf");
        let conteudo = "DP-1|mode:1920x1080@200.000|pos:0,0|scale:1|transform:normal|adaptive:enabled\n";
        escreve_atomico(&alvo, conteudo).unwrap();
        let lido = std::fs::read_to_string(&alvo).unwrap();
        assert_eq!(lido, conteudo);
        // a sobreposição é atômica e não deixa tmp no chão
        escreve_atomico(&alvo, "outra\n").unwrap();
        assert_eq!(std::fs::read_to_string(&alvo).unwrap(), "outra\n");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
