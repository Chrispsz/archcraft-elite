//! craft-dump — A TELEMETRIA v2: os parses de /proc e o retrato
//! honesto da sessão (o dump que a bancada lê).

// ═════════════════════════════════════════════════════════════════════════
// craft-dump-rs — o NÚCLEO da telemetria v2 (2.0)
// ═════════════════════════════════════════════════════════════════════════
// O papel que se conhece: era nativa, a família de sessão esperada, a
// ausência TOTAL do legado, os serviços críticos e os parâmetros de boot.
// O núcleo é PURO (entrada = texto colhido; saída = veredito tipado) —
// testa em qualquer lugar; o main é a mão que colhe (systemctl/procfs/cmdline).
// ═════════════════════════════════════════════════════════════════════════

/// O legado que NUNCA mais vive na casa 2.0 (processo, bin ou conf).
pub const LEGADO: &[&str] = &[
    "waybar",
    "craft-audio",       // a UI Python (o roteador era OUTRO papel — que também morreu)
    "craft-bars",        // o supervisor sh — o lançador único é elite-daemon session
    "craft-connect",     // os menus de launcher de rede/bluetooth — iwgtk/blueman são a tela
    "craft-pin-pick",    // o picker de launcher de pins — o popover da dock tomou o lugar
    "craft-menu",        // o painel de launcher (2.0: o craft-pick GTK4 tomou o lugar)
    "craft-player",      // o poller de 1s — o MPRIS pelo bus tomou o lugar
    "craft-drawer",      // o wrapper sh — o nwg-drawer direto tomou o lugar
    "craft-power",       // o menu de sessão de launcher — o popover + elite-sessao tomaram
    "craft-logout",      // o wrapper do power — idem
    "craft-menu-dismiss",// o fechar-por-pid — o GTK/labwc fecham sozinhos
    "craft-audio-route", // 2.0: o roteador Python — o audio.rs do daemon tomou
    "craft-toplevel",    // 2.0: o C de 3 gerações — o wayland.rs do daemon tomou
    "craft-bgapps",      // E147: o indicador de 2º planos — a ordem do dono o
                         // tirou da interface E do código (o post-upgrade o ceifa)
    "swayidle",          // 2.0: a vigília é do daemon (ext-idle-notify nativo)
];

/// A família de sessão 2.0 esperada de pé (comm).
pub const FAMILIA_SESSAO: &[&str] = &[
    "elite-daemon",   // o orquestrador único (session + game + supervise)
    "craft-dock-rs",  // a dock GTK4 nativa
    "craft-bar-rs",   // a top bar GTK4 nativa
];

/// Os serviços críticos do sistema 2.0 (o papel nomeia o ausente).
/// E195 T2 → E200 F2 — o ConnMan SAIU da lista com o pacote inteiro
/// (a rede da casa é a pilha 100% userspace do systemd: iwd rádio,
/// networkd link, resolved DNS — o papel nomeia os donos novos).
/// v160 — O COOLERCONTROLD SAIU DA LISTA CRÍTICA (a lei do marcador:
/// default-off por desenho — um coolercontrold ausente é POLÍTICA da
/// casa, não doença; quem o quer no boot veste o opt-in
/// /etc/elite/coolercontrol-autostart com um toque e o GUI acorda o
/// serviço na demanda. O papel não pode chamar de réu o desenho da
/// própria casa — a seção de boot do dump segue mostrando o estado
/// real dele, só não mais como membro da família crítica).
pub const SERVICOS_CRITICOS: &[&str] = &[
    "systemd-networkd",
    "systemd-resolved",
    "iwd",
    "bluetooth",
    // 1.0-93: a unit DIRETA da casa é a dona do sched_ext — o loader
    // genérico scx_loader é Conflicts= (desligado, nunca crítico).
    "scx-lavd",
];

/// Juízo de um comm de processo contra a lista do legado.
/// EXATO (não prefixo): o réu 'craft-audio' (a UI aposentada) não pode
/// comer o 'craft-audio-route' (o roteador — tuning vivo da casa).
pub fn e_legado(comm: &str) -> bool {
    LEGADO.contains(&comm)
}

/// O relatório de um serviço: presente/ausente a partir do texto do
/// `systemctl --no-legend --all list-unit-files` (cabeças de linha).
pub fn servico_presente(saida_systemctl: &str, unit: &str) -> bool {
    saida_systemctl.lines().any(|l| {
        let cabeca = l.split_whitespace().next().unwrap_or("");
        // o unit pode nascer 'coolercontrold.service' ou com o caminho cheio
        let nome = cabeca.split('/').next_back().unwrap_or(cabeca);
        nome == unit || nome == format!("{unit}.service") || cabeca == format!("{unit}.service")
    })
}

/// Juízo do kernel cmdline: o parâmetro pedido está lá (palavra inteira
/// ou com =valor — 'mitigations=off' casa, 'mitigations=100' NÃO casa).
pub fn cmdline_tem(cmdline: &str, parametro: &str) -> bool {
    cmdline.split_whitespace().any(|p| {
        p == parametro
            || p.strip_prefix(parametro)
                .map(|r| r.starts_with('='))
                .unwrap_or(false)
    })
}

/// E190 T4 — O NTSYNC DE VERDADE (o relato do rig: o cmdline nem sempre
/// carrega o token — a regra udev 60-ntsync da casa carrega o módulo no
/// evento do device INDEPENDENTE do loader: o /sys/module/ntsync vivo OU
/// o /dev/ntsync aberto provam o ntsync PRESENTE mesmo sem o token do
/// grub; o cmdline é a via do loader, o kernel vivo é a verdade).
/// `sys_mod` = /sys/module/ntsync existe; `dev` = /dev/ntsync existe;
/// a via do loader conta JUNTO (qualquer uma veste o PRESENTE).
pub fn ntsync_presente(cmdline: &str, sys_mod: bool, dev: bool) -> bool {
    cmdline_tem(cmdline, "ntsync") || sys_mod || dev
}

/// A linha do relatório: honesta — PRESENTE/AUSENTE com o nome.
pub fn linha_servico(saida: &str, unit: &str) -> String {
    if servico_presente(saida, unit) {
        format!("serviço: {unit} PRESENTE")
    } else {
        format!("serviço: {unit} AUSENTE (o réu nomeado no papel)")
    }
}

/// Bloco de boot: os parâmetros da diretriz (o que já existe NÃO é tocado —
/// aqui só o JUÍZO; a escrita mora no elite-install-stage).
pub fn juizo_boot(cmdline: &str) -> Vec<String> {
    [
        "mitigations=off",
        "nowatchdog",
        "amdgpu.ppfeaturemask=0xffffffff",
    ]
    .iter()
    .map(|p| {
        if cmdline_tem(cmdline, p) {
            format!("boot: {p} PRESENTE")
        } else {
            format!("boot: {p} AUSENTE")
        }
    })
    .collect()
}

// ═════════════════════════════════════════════════════════════════════════
// F11 (1.0-130) — O PAPEL DO DUMP É TEXTO PURO (a prova do
// dump-129-profundo.txt: 26.584 linhas com `IHDR`/`IDAT` do avatar.png
// e do wall-blur.png no meio dos logs — o consolidado nascia ilegível e
// os logs recentes ficavam atrás do binário)
// ═════════════════════════════════════════════════════════════════════════

/// F11 — O BLOQUEIO ESTRITO (a porta dos testes): o nome do arquivo de
/// ~/.cache/elite pode viajar no papel? Imagens (png/jpg/jpeg/webp/
/// ico), binários (.bin), locks (.lock) e os dois binários nomeados da
/// casa (avatar.png, wall-blur.png) NUNCA entram; os .bak* de era
/// idem.
pub fn arquivo_de_papel(nome: &str) -> bool {
    let n = nome.trim().to_ascii_lowercase();
    if n.is_empty() || n.contains(".bak") {
        return false;
    }
    for ext in [".png", ".jpg", ".jpeg", ".webp", ".ico", ".bin", ".lock"] {
        if n.ends_with(ext) {
            return false;
        }
    }
    !(n == "avatar.png" || n == "wall-blur.png")
}

/// F11 — O TEXTO VÁLIDO (a porta dos testes): um byte NUL, um número
/// demais de bytes de controle (fora \t \n \r) ou um MAGIC de imagem
/// (PNG/JPEG/GIF/WebP/BMP) no começo = NÃO é papel — o arquivo é nomeado
/// e pulado, nunca despejado.
pub fn texto_valido(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return true; // vazio é texto vazio (nomeado, sem conteúdo)
    }
    const MAGIC: [&[u8]; 5] = [
        b"\x89PNG",
        b"\xff\xd8\xff",
        b"GIF8",
        b"RIFF",
        b"BM",
    ];
    if MAGIC.iter().any(|m| bytes.starts_with(m)) {
        return false;
    }
    if bytes.contains(&0u8) {
        return false;
    }
    let controles = bytes
        .iter()
        .filter(|&&b| b < 0x20 && b != b'\t' && b != b'\n' && b != b'\r')
        .count();
    controles * 100 <= bytes.len() // mais de 1% de controle é binário
}

/// F11 — A JANELA RECENTE (a porta dos testes): as últimas N linhas do
/// texto (o `tail -n 120` do papel — o log de 1.697 linhas do
/// dump-129 enterrava os últimos minutos atrás de dias de história).
pub fn ultimas_linhas(texto: &str, n: usize) -> Vec<&str> {
    let todas: Vec<&str> = texto.lines().collect();
    if todas.len() > n {
        todas[todas.len() - n..].to_vec()
    } else {
        todas
    }
}

/// F11 — O TETO DA JANELA (as últimas 120 linhas de cada .log)
pub const JANELA_LOG: usize = 120;

// ═════════════════════════════════════════════════════════════════════════
// F35 (1.0-155) — A GEOMETRIA REAL DAS JANELAS XWAYLAND (a perícia dos
// jogos "tortos": o relato do laboratório — a janela 1920x1080 do jogo
// nascia DESLOCADA no XWayland; a windowRule de 1.0-104 declarava
// serverDecoration ao cliente que pedia a tela inteira e a moldura do
// servidor comia a faixa de cima). O xorg-xwininfo viaja na dose e o
// dump colhe `xwininfo -root -tree` NA SESSÃO do dono: o papel passa a
// dizer a âncora ABSOLUTA e o tamanho de cada janela X11 — quem nasce
// fora da âncora pedida é o réu nomeado (o parser é std-only e testado).
// ═════════════════════════════════════════════════════════════════════════

/// UMA janela X11 do `xwininfo -root -tree` (a linha de dado: o id, o
/// título, a classe, o tamanho, a âncora RELATIVA à mãe e a ABSOLUTA).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JanelaX11 {
    pub id: String,
    pub titulo: String,
    pub classe: String,
    pub largura: u32,
    pub altura: u32,
    pub x: i32,
    pub y: i32,
}

/// O parser do `xwininfo -root -tree` (puro): cada linha com um id e as
/// DUAS geometrias (`LARGxALT+X+Y` relativa e `+X+Y` ABSOLUTA) vira uma
/// janela — as linhas de cabeçalho (a raiz, a contagem de filhos, o
/// Parent) ficam de fora. O título é o texto entre as primeiras aspas e
/// o `": (` do par (res_name, res_class); sem nome (has no name) o
/// título é vazio e a classe é vazia — o id e a geometria seguem.
pub fn parse_xwininfo_tree(papel: &str) -> Vec<JanelaX11> {
    let mut janelas = Vec::new();
    for linha in papel.lines() {
        let l = linha.trim_start();
        // o id é o primeiro token e hex com 0x
        let Some((id, resto)) = l.split_once(char::is_whitespace) else {
            continue;
        };
        if !id.starts_with("0x") || id.len() <= 2 || !id[2..].chars().all(|c| c.is_ascii_hexdigit()) {
            continue;
        }
        let Some((cabeca, cauda)) = resto.rsplit_once(char::is_whitespace) else {
            continue;
        };
        // a cauda é a âncora ABSOLUTA (+X+Y ou -X+Y); a cabeça guarda a
        // geometria RELATIVA como último token
        let Some((abs, geom)) = parse_ancora_absoluta(cabeca, cauda) else {
            continue;
        };
        let (titulo, classe) = titulo_e_classe(resto);
        janelas.push(JanelaX11 {
            id: id.to_string(),
            titulo,
            classe,
            largura: geom.0,
            altura: geom.1,
            x: abs.0,
            y: abs.1,
        });
    }
    janelas
}

/// as DUAS geometrias no fim da linha: `LxH+X+Y` (relativa, o penúltimo
/// token) e `+X+Y` (ABSOLUTA — o xwininfo repete a âncora no último).
fn parse_ancora_absoluta(cabeca: &str, cauda: &str) -> Option<((i32, i32), (u32, u32))> {
    let abs = parse_mais_menos(cauda)?;
    let geom = cabeca
        .trim_end()
        .rsplit_once(char::is_whitespace)
        .map(|(_, g)| g)
        .unwrap_or(cabeca.trim_end());
    let (tamanho, _) = geom.split_once(['+', '-'])?;
    let (l, a) = tamanho.split_once('x')?;
    Some((abs, (l.parse().ok()?, a.parse().ok()?)))
}

/// `+X+Y` / `-X+Y` / `+X-Y` (os sinais viajam grudados nos números).
fn parse_mais_menos(t: &str) -> Option<(i32, i32)> {
    let b = t.as_bytes();
    if b.is_empty() || (b[0] != b'+' && b[0] != b'-') {
        return None;
    }
    let segundo = b
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, &c)| c == b'+' || c == b'-')
        .map(|(i, _)| i)?;
    let x: i32 = t[1..segundo].parse().ok()?;
    let y: i32 = t[segundo + 1..].parse().ok()?;
    Some((if b[0] == b'-' { -x } else { x }, y))
}

/// o título e a classe da linha (`0x400001 "Título": ("res_name" "res_class")`):
/// o título é o texto entre a PRIMEIRA aspa e o `": (` do par; a classe é
/// a ÚLTIMA palavra entre aspas (sem nome: os dois vazios).
fn titulo_e_classe(resto: &str) -> (String, String) {
    let ate = resto.trim_end();
    let classe = ate
        .rmatch_indices('"')
        .next()
        .and_then(|(fecho, _)| {
            ate[..fecho]
                .rmatch_indices('"')
                .next()
                .map(|(abre, _)| ate[abre + 1..fecho].to_string())
        })
        .unwrap_or_default();
    let titulo = match (ate.find('"'), ate.rfind("\": (")) {
        (Some(abre), Some(fecho)) if fecho > abre => ate[abre + 1..fecho].to_string(),
        _ => String::new(),
    };
    (titulo, classe)
}

/// F35 — A JANELA NASCEU NA ÂNCORA PEDIDA? (puro): o cliente X11 pede
/// a tela inteira em (0,0); a âncora ABSOLUTA do servidor que diverge
/// é o réu da moldura (o serverDecoration de era) — some +0+0 é a
/// janela na âncora.
pub fn janela_fora_da_ancora(j: &JanelaX11, x: i32, y: i32) -> bool {
    j.x != x || j.y != y
}

/// F35 — O DISPLAY do chão (o XWayland do labwc deixa o socket em
/// /tmp/.X11-unix/X<n>; o menor n é o display da sessão — ":0" de
/// fábrica). Puro (o diretório entra por parâmetro — a porta dos
/// testes); sem socket: None honesto (o rig sem app X11 não tem o que
/// colher).
pub fn display_no_dir(dir: &std::path::Path) -> Option<String> {
    let mut menor: Option<u32> = None;
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let nome = e.file_name();
        let Some(nome) = nome.to_str() else { continue };
        let Some(n) = nome.strip_prefix('X').and_then(|d| d.parse::<u32>().ok()) else {
            continue;
        };
        menor = Some(match menor {
            Some(m) if m <= n => m,
            _ => n,
        });
    }
    menor.map(|n| format!(":{n}"))
}

/// F35 — A JANELA DO TAMANHO DA TELA FORA DA ÂNCORA? (puro — a suspeita
/// do jogo "torto"): quem tem o tamanho de uma tela cheia (≥1900×1000 —
/// o 1080p, o 1200p, o 1440p e o 4K cabem) e NÃO nasceu em (0,0) é o
/// réu em potencial (a moldura do servidor deslocando o cliente X11).
pub fn tela_cheia_fora_da_ancora(j: &JanelaX11) -> bool {
    j.largura >= 1900 && j.altura >= 1000 && (j.x != 0 || j.y != 0)
}

/// v170.5 — O ANALISADOR DO `$` CRU NO RUN (a perícia do dump 1.0-170.4:
/// o systemd-udevd 262 recusou a regra inteira — `char 63: invalid
/// substitution type` — porque o `$h` do loop sh vivia CRU no valor do
/// RUN; a coluna que ele cobra é DENTRO DO VALOR, não da linha
/// inteira). Devolve (linha 1-based, coluna 1-based dentro do valor,
/// token) para o primeiro `$<ident>` que não é fuga (`$$`) nem
/// substituição conhecida do udev — o papel nomeia o réu com o MESMO
/// número que o journal fala (o "char 63" do udevd é 1-based no valor).
pub fn run_dolar_suspeito(conteudo: &str) -> Vec<(usize, usize, String)> {
    const CONHECIDAS: [&str; 15] = [
        "devnode", "major", "minor", "subsystem", "driver", "attr",
        "kernel", "devtype", "devpath", "id", "parent", "name", "links",
        "root", "env",
    ];
    let mut achados: Vec<(usize, usize, String)> = Vec::new();
    for (i, linha) in conteudo.lines().enumerate() {
        // só linhas com RUN e comentário fora (a regra de era vivia
        // comentada? comentário não executa — o juiz olha a viva)
        let tr = linha.trim();
        if tr.starts_with('#') || !linha.contains("RUN{") {
            continue;
        }
        // o VALOR é o primeiro segmento entre aspas depois do RUN{
        let Some(pos_run) = linha.find("RUN{") else { continue };
        let Some(pos_abre) = linha[pos_run..].find('"') else { continue };
        let inicio_valor = pos_run + pos_abre + 1;
        // o FENAMENTO do valor respeita o \" escapado (as aspas internas
        // do sh -c '...' são \" na regra — cortar na primeira cortaria
        // ANTES do réu: o $h do dump vivia DEPOIS delas)
        let resto = &linha[inicio_valor..];
        let bytes_l = resto.as_bytes();
        let mut fim_rel = None;
        let mut k = 0usize;
        while k < bytes_l.len() {
            if bytes_l[k] == b'\\' {
                k += 2;
                continue;
            }
            if bytes_l[k] == b'"' {
                fim_rel = Some(k);
                break;
            }
            k += 1;
        }
        let Some(fim_rel) = fim_rel else { continue };
        // o VALOR DESSESCAPADO (o journal do udevd imprime o valor PARSED
        // — as \" viraram aspas — e o "char 63" dele conta sobre ESTE
        // valor: o réu é nomeado na MESMA régua que o journal fala)
        let mut valor = String::with_capacity(fim_rel);
        {
            let raw = &resto.as_bytes()[..fim_rel];
            let mut k = 0usize;
            while k < raw.len() {
                if raw[k] == b'\\' && k + 1 < raw.len() {
                    valor.push(raw[k + 1] as char);
                    k += 2;
                    continue;
                }
                valor.push(raw[k] as char);
                k += 1;
            }
        }
        let bytes = valor.as_bytes();
        let mut j = 0usize;
        while j < bytes.len() {
            if bytes[j] == b'%' {
                // as substituições % são o outro dialeto do udev (sempre
                // válidas): salta o par
                j += 2;
                continue;
            }

            if bytes[j] != b'$' {
                j += 1;
                continue;
            }
            // `$` seguido de `$` = fuga literal (válido)
            if j + 1 < bytes.len() && bytes[j + 1] == b'$' {
                j += 3; // $$ + o ident que segue (a letra viva)
                continue;
            }
            // `$<ident>`: conhecida = válida; desconhecida = réu
            let fim = bytes[j + 1..]
                .iter()
                .position(|b| !(b.is_ascii_lowercase() || *b == b'_'))
                .map(|p| j + 1 + p)
                .unwrap_or(bytes.len());
            let ident = &valor[j + 1..fim];
            if !ident.is_empty() && !CONHECIDAS.contains(&ident) {
                achados.push((i + 1, j + 1, format!("${ident}")));
                break; // uma denúncia por linha basta (o réu é a regra)
            }
            j = fim.max(j + 1);
        }
    }
    achados
}

// ═══════════════════════════════════════════════════════════════════════
// v170.6 — A PERÍCIA DOS CRASHES (o SIGSEGV Firefox/Hydra do dump
// 170.4 sem workaround: o dump da dose passa a nomear QUEM caiu, COMO
// caiu e ONDE a pilha parou — o software vs hardware/RAM se decide com
// papel, não com palpite) + a TELEMETRIA DO BT (a desconexão do Pro
// Controller que não reconecta — o journal do bluetoothd da sessão é o
// juiz).
// ═══════════════════════════════════════════════════════════════════════

/// v170.6 — A DATA CIVIL PURA (a porta dos testes): dias desde a época
/// (1970-01-01 = 0) → "YYYY-MM-DD" gregoriano (a matemática de Hinnant,
/// sem dependência de processo nem TZ — a prova é o teste).
pub fn data_de_dias_epoca(dias: i64) -> String {
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

/// v170.6 — O --since DO COREDUMPCTL (a janela rolante de N dias atrás,
/// "YYYY-MM-DD" — a data UTC de agora menos n; a seção de crashes do
/// dump fica ENXUTA por janela, não por tamanho de arquivo).
pub fn dias_atras_data(n: u32) -> String {
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let dias = (agora / 86_400) as i64 - n as i64;
    data_de_dias_epoca(dias)
}

/// v170.6 — OS PIDs DA LISTA DO COREDUMPCTL (puro): em cada linha da
/// lista, o PID é o PRIMEIRO token puramente numérico — o dia da
/// semana é letra, a data e a hora carregam `-`/`:`, o tz `-03` carrega
/// o traço; o SIG/UID/GID que são puros vêm DEPOIS do PID na coluna, e
/// o primeiro puro da linha é sempre ele.
pub fn pids_da_lista(saida: &str) -> Vec<u32> {
    saida
        .lines()
        .filter_map(|l| {
            l.split_whitespace().find_map(|tok| {
                if !tok.is_empty()
                    && tok.chars().all(|c| c.is_ascii_digit())
                    && tok.len() <= 10
                {
                    tok.parse::<u32>().ok()
                } else {
                    None
                }
            })
        })
        .collect()
}

/// v170.6 — O RESUMO DO CRASH (puro, a porta dos testes): do `coredumpctl
/// info <pid>` extraem-se as linhas do JUÍZO — o Signal (o número e o
/// nome), o Executable (quem caiu), o Command Line (com que argv) e os
/// TRÊS primeiros frames da pilha (o módulo do topo — o réu de software
/// vs hardware se lê AQUI). O papel fica ENXUTO: o coredump inteiro
/// nunca entra no dump (o teto da dose).
pub fn crash_resumo(info: &str) -> Vec<String> {
    let mut linhas: Vec<String> = Vec::new();
    let mut frames = 0usize;
    for l in info.lines() {
        let t = l.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with("Signal:") || t.starts_with("Executable:") || t.starts_with("Command Line:") {
            linhas.push(t.to_string());
            continue;
        }
        // os frames da pilha: '#N 0x...' — os TRÊS do topo bastam
        if t.starts_with('#') {
            if frames < 3 {
                linhas.push(t.to_string());
            }
            frames += 1;
        }
        if linhas.len() >= 7 {
            break; // o teto do resumo (o papel da dose não estoura)
        }
    }
    linhas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f35_o_display_do_chao_e_o_menor_socket_x() {
        let dir = std::env::temp_dir().join(format!("elite-dump-f35-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(display_no_dir(&dir), None, "sem socket X: sem display (nomeado, não inventado)");
        std::fs::write(dir.join("X1"), b"").unwrap();
        std::fs::write(dir.join("X0"), b"").unwrap();
        std::fs::write(dir.join("Xorg.lock"), b"").unwrap();
        assert_eq!(display_no_dir(&dir), Some(":0".into()), "o MENOR socket é o display da sessão");
        std::fs::remove_file(dir.join("X0")).unwrap();
        assert_eq!(display_no_dir(&dir), Some(":1".into()));
        assert_eq!(display_no_dir(&dir.join("ausente")).as_deref(), None::<&str>, "o diretório ausente é o None honesto");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn f35_a_tela_cheia_fora_da_ancora_e_o_reu_da_moldura() {
        let janela = |l: u32, a: u32, x: i32, y: i32| JanelaX11 {
            largura: l,
            altura: a,
            x,
            y,
            ..Default::default()
        };
        assert!(!tela_cheia_fora_da_ancora(&janela(1920, 1080, 0, 0)), "o jogo na âncora é o quadro de sempre");
        assert!(tela_cheia_fora_da_ancora(&janela(1920, 1080, 0, 40)), "a tela inteira em +0+40 é o réu (a barra de título comeu a faixa)");
        assert!(tela_cheia_fora_da_ancora(&janela(2560, 1440, -2560, 0)), "a segunda mesa conta como fora da âncora (o relato nomeia)");
        assert!(!tela_cheia_fora_da_ancora(&janela(800, 600, 10, 10)), "a janela comum fora da âncora não é réu (o dono a pôs lá)");
        // a tela cheia MENOS a barra (1920x1040) em +0+40 também é réu: o
        // cliente que já descontou a moldura é o mesmo sintoma nomeado
        assert!(tela_cheia_fora_da_ancora(&janela(1920, 1040, 0, 40)), "1920x1040 fora da âncora segue o mesmo sintoma");
        // e na âncora (0,0) a janela menor não acusa ninguém
        assert!(!tela_cheia_fora_da_ancora(&janela(1920, 1040, 0, 0)));
    }

    #[test]
    fn f35_o_xwininfo_vira_janelas_com_a_ancora_absoluta() {
        let papel = concat!(
            "xwininfo: Window id: 0x4e2 (the root window) (has no name)", "\n",
            "", "\n",
            "Root window id: 0x4e2 (the root window) (has no name)", "\n",
            "Parent window id: 0x0 (none)", "\n",
            "     3 children:", "\n",
            "     0x400001 \"steam_app_1172410\": (\"steam_app_1172410\" \"steam_app_1172410\")  1920x1080+0+0  +0+0", "\n",
            "     0x600002 \"Jogo Torto\": (\"jogo\" \"jogo.exe\")  1920x1040+0+40  +0+40", "\n",
            "     0x600003 (has no name): ()  10x10+5+5  +1920+0", "\n",
            "     0x400009 \"Com Acento Café\": (\"foot\" \"foot\")  800x600-1920+10  -1920+10", "\n",
            "", "\n"
        );
        let j = parse_xwininfo_tree(papel);
        assert_eq!(j.len(), 4, "as linhas de cabeçalho não são janelas");
        assert_eq!(j[0].classe, "steam_app_1172410");
        assert_eq!(j[0].titulo, "steam_app_1172410");
        assert_eq!((j[0].largura, j[0].altura, j[0].x, j[0].y), (1920, 1080, 0, 0));
        // o JOGO TORTO: a moldura do servidor comeu 40px e desceu a âncora
        assert_eq!(j[1].titulo, "Jogo Torto");
        assert_eq!(j[1].classe, "jogo.exe", "a classe é a ÚLTIMA aspas do par");
        assert_eq!((j[1].altura, j[1].x, j[1].y), (1040, 0, 40));
        assert!(janela_fora_da_ancora(&j[1], 0, 0), "a janela que pediu (0,0) e nasceu em +0+40 é o réu");
        assert!(!janela_fora_da_ancora(&j[0], 0, 0));
        // sem nome: título e classe vazios, a geometria segue
        assert_eq!((j[2].titulo.as_str(), j[2].classe.as_str()), ("", ""));
        assert_eq!((j[2].x, j[2].y), (1920, 0));
        // o título com ACENTO e a âncora NEGATIVA (a mesa à esquerda da principal)
        assert_eq!(j[3].titulo, "Com Acento Café");
        assert_eq!((j[3].largura, j[3].altura, j[3].x, j[3].y), (800, 600, -1920, 10));
        // o papel vazio e a árvore sem filhos: lista vazia (o silêncio honesto)
        assert!(parse_xwininfo_tree("").is_empty());
        assert!(parse_xwininfo_tree("xwininfo: Window id: 0x4e2 (the root window) (has no name)\n     0 children:\n").is_empty());
    }

    #[test]
    fn o_legado_e_nomeado_e_nada_mais() {
        for l in ["waybar", "craft-audio", "craft-bars", "craft-connect"] {
            assert!(e_legado(l), "{l} tem que ser legado");
        }
        assert!(!e_legado("craft-dock-rs"), "a dock é a casa, não legado");
        assert!(!e_legado("craft-bar-rs"), "a barra é a casa");
        assert!(!e_legado("elite-daemon"), "o daemon é a casa");
        // 2.0: o roteador python TAMBÉM aposentou (o audio.rs do daemon
        // é o roteador — a diretriz §7 na carne)
        assert!(e_legado("craft-audio-route"), "o roteador python é legado da 2.0");
    }

    #[test]
    fn servico_presente_le_o_list_unit_files_de_verdade() {
        let saida = "\
craft-dock-rs.service                        enabled         enabled
coolercontrold.service                       enabled         enabled
scx-lavd.service                             enabled         enabled
systemd-networkd.service                     enabled         enabled
systemd-resolved.service                     enabled         enabled
iwd.service                                  enabled         enabled
bluetooth.service                            enabled         enabled
";
        for u in SERVICOS_CRITICOS {
            assert!(servico_presente(saida, u), "{u} presente na saída");
        }
        assert!(!servico_presente(saida, "paccache"));
        // v160 — a LEI DO MARCADOR na carne da lista: o coolercontrold é
        // default-off por desenho (ausente = política, opt-in pelo
        // marcador) — NUNCA mais membro da família crítica
        assert!(
            !SERVICOS_CRITICOS.contains(&"coolercontrold"),
            "v160: o coolercontrold saiu da lista crítica (default-off é política, não doença)"
        );
        // a linha do serviço ausente vira réu nomeado (a FUNÇÃO segue
        // julgando qualquer unit pelo nome — o coolercontrold da saída
        // de mentira prova o parse sem ser membro da lista)
        assert!(linha_servico(saida, "coolercontrold").contains("PRESENTE"));
        assert!(linha_servico(saida, "fatorial").contains("AUSENTE"));
    }

    #[test]
    fn cmdline_julga_parametro_e_nao_prefixo_aleatorio() {
        let cmd = "quiet splash mitigations=off nowatchdog amdgpu.ppfeaturemask=0xffffffff ntsync=1";
        assert!(cmdline_tem(cmd, "mitigations=off"));
        assert!(cmdline_tem(cmd, "nowatchdog"));
        assert!(cmdline_tem(cmd, "amdgpu.ppfeaturemask"));
        assert!(cmdline_tem(cmd, "amdgpu.ppfeaturemask=0xffffffff"));
        assert!(!cmdline_tem(cmd, "mitigations=100"), "valor diferente não casa");
        assert!(!cmdline_tem(cmd, "mitigation"), "prefixo solto não é o parâmetro");
        let juizo = juizo_boot(cmd);
        assert!(juizo.iter().all(|l| l.contains("PRESENTE")));
        let juizo = juizo_boot("quiet splash");
        assert!(juizo.iter().all(|l| l.contains("AUSENTE")));
    }

    #[test]
    fn e201_f4a_o_censo_do_sigterm_do_swaync() {
        // o papel da sessão com a assinatura da era (~129s) CONTA as
        // mortes por SIGTERM; o papel do guard de posse é ZERO
        let papel_doente = "elite-daemon supervise: swaync SAIU signal: 15 (SIGTERM) (viveu 129s) — relança em 4s\n\
elite-daemon supervise: swaync SAIU signal: 15 (SIGTERM) (viveu 130s) — relança em 4s";
        assert_eq!(swaync_sigterm_reinicios(papel_doente), 2, "a assinatura da era conta");
        let papel_saudavel = "elite-daemon supervise: swaync SAIU exit status: 0 (viveu 4200s)\n\
elite-daemon session: a ceifa do swaync CALA (o lock resident-swaync.lock está PRESO — um supervisor vivo é o dono da vaga; E201 F4a)";
        assert_eq!(swaync_sigterm_reinicios(papel_saudavel), 0, "saída limpa e guard de posse são ZERO reinícios");
        assert_eq!(swaync_sigterm_reinicios(""), 0);
    }

    #[test]
    fn f3_a2_o_censo_do_swaync_e_recortado_do_boot_corrente() {
        // A FOTO DO DUMP-121: 7 mortes de 27-28/nov no arquivo + o boot
        // corrente LIMPO — o censo de arquivo inteiro jurava "7 no boot";
        // o recorte do MARCADOR devolve o ZERO do boot vivo
        let boot_vivo = "aaaa1111-2222-3333-4444-555566667777";
        let boot_velho = "zzzz9999-8888-7777-6666-555544443333";
        let mut papel = String::new();
        // a história de 27-28/nov (o boot VELHO com as 7 mortes de era)
        papel.push_str(&format!(
            "elite-daemon session: boot {boot_velho} — o papel do boot corrente começa aqui (F3 A-2)\n"
        ));
        for _ in 0..7 {
            papel.push_str("elite-daemon supervise: swaync SAIU signal: 15 (SIGTERM) (viveu 129s) — relança em 4s\n");
        }
        // o boot CORRENTE: marcador vivo + sessão limpa
        papel.push_str(&format!(
            "elite-daemon session: boot {boot_vivo} — o papel do boot corrente começa aqui (F3 A-2)\n"
        ));
        papel.push_str("elite-daemon supervise: swaync SAIU exit status: 0 (viveu 9000s) — relança em 2s\n");
        assert_eq!(swaync_sigterm_reinicios_do_boot(&papel, boot_vivo), Some(0),
            "o boot corrente LIMPO devolve ZERO (as 7 de era ficam no histórico, FORA do censo)");
        // o boot VELHO conta as DELE no recorte LINEAR (a fronteira é o
        // boot_id — a história de era é a prova forense que segue viva)
        assert_eq!(swaync_sigterm_reinicios_do_boot(&papel, boot_velho), Some(7),
            "o recorte do boot VELHO conta as 7 de era (a perícia de história segue viva)");
        // a morte NO boot corrente conta
        papel.push_str("elite-daemon supervise: swaync SAIU signal: 15 (SIGTERM) (viveu 10s) — relança em 2s\n");
        assert_eq!(swaync_sigterm_reinicios_do_boot(&papel, boot_vivo), Some(1),
            "a morte DEPOIS do marcador do boot vivo é a única que conta");
        assert_eq!(swaync_sigterm_reinicios_do_boot(&papel, boot_velho), Some(8),
            "o arquivo é LINEAR: o recorte do boot velho vê até o fim do papel");
        // papel de era (sem marcador): None honesto — quem chama nomeia
        assert_eq!(swaync_sigterm_reinicios_do_boot("swaync SAIU signal: 15 (SIGTERM)", boot_vivo), None,
            "sem marcador o papel não inventa fronteira");
        assert_eq!(swaync_sigterm_reinicios_do_boot("", boot_vivo), None);
    }

    #[test]
    fn f3_a5_o_rotulo_do_audio_do_fio_distingue_o_radio() {
        use elite_core::AudioState;
        let base = |bt: bool, an: bool| AudioState {
            sink_volume: 61,
            sink_muted: false,
            source_muted: false,
            source_volume: 0,
            sink_name: Some("HB200".into()),
            analog_preferred: an,
            sink_bluetooth: bt,
            play_multi: false,
        };
        // A FOTO DO DUMP-121: 'saída HB200 (61 · analógica prioritária)'
        // — o fone BT com o rótulo do fio; agora o rádio veste o NOME
        assert_eq!(rotulo_audio(&base(true, true)), " · Bluetooth");
        assert_eq!(rotulo_audio(&base(true, false)), " · Bluetooth");
        assert_eq!(rotulo_audio(&base(false, true)), " · analógica prioritária");
        assert_eq!(rotulo_audio(&base(false, false)), "");
    }

    #[test]
    fn f3_o_ini_e_o_veredito_do_escuro() {
        let ini = "[Settings]\ngtk-theme-name = Catppuccin-Mocha-Standard-Mauve-Dark\ngtk-application-prefer-dark-theme = true\n";
        assert_eq!(ini_valor(ini, "gtk-application-prefer-dark-theme").as_deref(), Some("true"));
        assert_eq!(ini_valor(ini, "gtk-theme-name").as_deref(), Some("Catppuccin-Mocha-Standard-Mauve-Dark"));
        assert_eq!(ini_valor(ini, "gtk-icon-theme-name"), None, "a chave ausente é None");
        assert_eq!(ini_valor("", "x"), None);
        // os QUATRO vereditos (a foto do dump-121: dconf 'default' com
        // o rice escuro no ini — o DIVERGE que nomeia o réu)
        assert!(veredito_escuro(Some("'prefer-dark'"), Some(true)).starts_with("CONFERE"));
        assert!(veredito_escuro(Some("'prefer-dark'"), Some(false)).starts_with("DIVERGE"));
        assert!(veredito_escuro(Some("'default'"), Some(true)).starts_with("DIVERGE"),
            "a foto do dump-121: dconf claro com o ini escuro");
        assert!(veredito_escuro(None, None).starts_with("SEM escuro"));
    }

    #[test]
    fn f3_o_fio_x_o_pipewire_no_papel() {
        assert_eq!(classe_do_nome_do_sink("bluez_output.00_11_22"), "bluetooth");
        assert_eq!(classe_do_nome_do_sink("alsa_output.pci-0000_14_0"), "analógica");
        assert_eq!(classe_do_nome_do_sink("alsa_output.pci-0000_0c_0.3.hdmi-stereo"), "hdmi");
        // o fio espelha o chão (a classe bate — o mesmo rádio dos dois lados)
        assert!(veredito_fio_audio(Some("bluez_output.00_11"), Some("HB200"), true, None, None, None, false).starts_with("CONFERE"));
        assert!(veredito_fio_audio(Some("alsa_output.pci-1"), Some("Starship"), false, None, None, None, false).starts_with("CONFERE"));
        // o fio MENTE (o chão é rádio e o fio diz fio — estado velho)
        assert!(veredito_fio_audio(Some("bluez_output.00_11"), Some("Starship"), false, None, None, None, false).starts_with("DIVERGE"));
        // o fio calado com o chão vivo (o daemon engasgado)
        assert!(veredito_fio_audio(Some("alsa_output.pci-1"), None, false, None, None, None, false).starts_with("DIVERGE"));
        // sem pactl o papel nomeia, não inventa
        assert!(veredito_fio_audio(None, Some("x"), false, None, None, None, false).starts_with("SEM pactl"));
    }

    #[test]
    fn v176_o_fio_x_o_pipewire_confere_o_volume_e_o_mudo() {
        // A PROVA DO FECHAMENTO-175: a classe batia (o rádio dos dois
        // lados) e o veredito dizia CONFERE com o fio PRESO em 66 e o
        // chão do wpctl em 0.50 — o número agora entra no juízo
        let congelado = veredito_fio_audio(
            Some("bluez_output.ED_25_F0_0E_B7_A4.1"),
            Some("HB200"),
            true,
            Some(50),
            None,
            Some(66),
            false,
        );
        assert!(congelado.starts_with("DIVERGE"), "o fio 66 contra o chão 50 é VELHO — o congelado do pro-audio nomeado");
        assert!(congelado.contains("VOLUME"), "o veredito nomeia o VOLUME velho");
        // o número vivo na tolerância de 1% segue CONFERE
        assert!(veredito_fio_audio(Some("bluez_output.ED_25"), Some("HB200"), true, Some(50), None, Some(51), false).starts_with("CONFERE"));
        // sem o número de um dos lados o juízo de CLASSE fala (nunca inventa)
        assert!(veredito_fio_audio(Some("bluez_output.ED_25"), Some("HB200"), true, None, None, Some(66), false).starts_with("CONFERE"));
        assert!(veredito_fio_audio(Some("bluez_output.ED_25"), Some("HB200"), true, Some(50), None, None, false).starts_with("CONFERE"));
        // o percent do wpctl (o chão do juízo): 'Volume: 0.50' → (50, false)
        assert_eq!(wpctl_volume("Volume: 0.50\n"), Some((50, false)));
        assert_eq!(wpctl_volume("Volume: 0.66 [MUTED]\n"), Some((66, true)));
        assert_eq!(wpctl_volume("Volume: 1.50\n"), Some((150, false)));
        assert_eq!(wpctl_volume("Volume: 0.457\n"), Some((46, false)), "o arredondamento é o do sempre");
        assert_eq!(wpctl_volume("sem número"), None);
        assert_eq!(wpctl_volume(""), None);
    }

    #[test]
    fn v177_o_mudo_do_chao_e_o_mutado_do_wpctl() {
        // A PROVA DO FECHAMENTO-176 (a bancada: 3 leituras DIVERGE com o
        // volume VIVO 25→21→25 e o wpctl [MUTED]): o erro de era v176
        // inferia o mudo do VOLUME (chao_mudo = chao_vol == 0 — a
        // saída a 25% E muda virava falso DIVERGE eterno); o mudo do
        // chão é o [MUTED] do wpctl e a mensagem DISTINGUE a doença:
        // volume vivo + mudo divergente = DESSINCRONIZADO, não
        // congelado
        let falso_diverge = veredito_fio_audio(
            Some("alsa_output.pci-0000_0c_00.4.pro-output-0"),
            Some("Áudio interno Pro"),
            false,
            Some(25),
            Some(true),
            Some(25),
            false,
        );
        assert!(falso_diverge.starts_with("DIVERGE"), "wpctl [MUTED] contra o fio mudo-falso é divergência de MUDO");
        assert!(falso_diverge.contains("DESSINCRONIZADO"), "a mensagem nomeia a dessincronização — nunca mais o 'congelado' de era");
        assert!(falso_diverge.contains("volume"), "a mensagem diz que o volume segue VIVO");
        // mute: true dos DOIS lados é CONFERE (a bancada do pro-audio
        // mudo a 25%: o daemon publicou certo — o réu era o juízo)
        assert!(veredito_fio_audio(
            Some("alsa_output.pci-0000_0c_00.4.pro-output-0"),
            Some("Áudio interno Pro"),
            false,
            Some(25),
            Some(true),
            Some(25),
            true,
        ).starts_with("CONFERE"), "25 [MUTED] dos dois lados: CONFERE");
        // o congelado de verdade segue nomeado pelo VOLUME
        let congelado = veredito_fio_audio(
            Some("alsa_output.pci-0000_0c_00.4.pro-output-0"),
            Some("Áudio interno Pro"),
            false,
            Some(25),
            Some(false),
            Some(66),
            false,
        );
        assert!(congelado.contains("VOLUME") && congelado.contains("congelou"), "o volume velho é o réu do congelamento");
    }

    #[test]
    fn f171_clientcount_parseia_o_tipo_e_valor_de_busctl() {
        assert_eq!(parse_busctl_i32("i 0"), Some(0));
        assert_eq!(parse_busctl_i32("i 17\n"), Some(17));
        assert_eq!(parse_busctl_i32("u 17"), None);
        assert_eq!(parse_busctl_i32("i não"), None);
    }

    #[test]
    fn f3_l6_os_residuais_da_whitelist_sem_os_adotados() {
        // o chão do rig de era (waybar + connman vivos, o resto limpo)
        let qq = "bash\nwaybar\nconnman\nfirefox\ncups\nsystem-config-printer\nsimple-scan\nsane-airscan\ngnome-disk-utility\noctopi-cachecleaner\n";
        let r = residuais_instalados(qq);
        // F5 — a linha de impressão ENTRA nos fósseis esperados (saiu da
        // dose: o rig de era carrega e o debloat despeja no upgrade);
        // F10 — o gnome-disk-utility e o octopi-cachecleaner idem
        assert_eq!(
            r,
            vec!["waybar", "connman", "cups", "system-config-printer", "simple-scan", "sane-airscan", "gnome-disk-utility", "octopi-cachecleaner"],
            "só os fósseis da whitelist contam (na ordem da lei)"
        );
        // A TRAVA L-1 em carne: os ADOTADOS da packages.add VIVA JAMAIS
        // são marcados — nem instalados eles entram na lista de réus
        // F29 — o xarchiver é ADOTADO de volta (extrador padrão);
        // o gufw/ufw SAÍRAM dos adotados (saíram da dose)
        for adotado in ["firefox", "iwgtk", "xarchiver", "resources", "gparted"] {
            assert!(
                !RESIDUAIS_ESPERADOS.contains(&adotado),
                "o adotado {adotado} não é residual (a trava L-1 no papel)"
            );
        }
        // o chão limpo devolve vazio
        assert!(residuais_instalados("bash\nfirefox\nzsh\n").is_empty());
        assert!(residuais_instalados("").is_empty());
    }

    // ── F29 (1.0-149) — o jogo sem contradição e os vendors do chão ──

    #[test]
    fn f29_os_vendors_do_chao_pelo_id_pci_e_vendor_id() {
        // a varredura multi-hardware: o id PCI fala, o nome do modelo cala
        assert_eq!(vendor_gpu_amigavel("0x1002"), Some("AMD"));
        assert_eq!(vendor_gpu_amigavel("0x8086"), Some("Intel"));
        assert_eq!(vendor_gpu_amigavel("0x10de"), Some("NVIDIA"));
        assert_eq!(vendor_gpu_amigavel("0x1234"), None, "vendor desconhecido é nomeado como tal — nunca chutado");
        assert_eq!(vendor_cpu_amigavel("vendor_id\t: AuthenticAMD\n"), Some("AMD"));
        assert_eq!(vendor_cpu_amigavel("vendor\t: GenuineIntel\n"), Some("Intel"));
        assert_eq!(vendor_cpu_amigavel("vendor_id\t: ARM\n"), Some("outro"));
        assert_eq!(vendor_cpu_amigavel(""), None);
    }

    #[test]
    fn f29_os_knobs_do_snapshot_da_casa() {
        // o papel da casa: UMA linha por knob — os pares de versão/quando
        // NÃO são knobs; o formato de outra casa é nomeado (vazio), nunca
        // engolido como réu
        let papel = "{\n\"versao\": 1,\n\"quando\": \"2026-12-06\",\n\"knobs\": {\n\"sys/devices/system/cpu/cpu0/cpufreq/scaling_governor\": \"schedutil\",\n\"proc/sys/kernel/split_lock_mitigate\": \"1\",\n\"sys/class/drm/card0/device/power_dpm_force_performance_level\": \"auto\"\n}\n}\n";
        let knobs = knobs_do_snapshot(papel);
        assert_eq!(knobs.len(), 3, "os knobs: {knobs:?}");
        assert_eq!(knobs[0].0, "sys/devices/system/cpu/cpu0/cpufreq/scaling_governor");
        assert_eq!(knobs[0].1, "schedutil");
        assert_eq!(knobs[2].1, "auto");
        // papel de outra gramática: silêncio honesto
        assert!(knobs_do_snapshot("{\"a\":1}").is_empty());
        assert!(knobs_do_snapshot("").is_empty());
    }

    #[test]
    fn f29_o_veredito_do_jogo_casa_o_fio_com_o_sysfs() {
        // CONFERE nas duas verdades limpas
        assert!(veredito_fio_jogo(Some(true), true).starts_with("CONFERE"));
        assert!(veredito_fio_jogo(Some(false), false).starts_with("CONFERE"));
        // DIVERGE nas duas mentiras (o fio e o chão brigam)
        assert!(veredito_fio_jogo(Some(true), false).starts_with("DIVERGE"));
        assert!(veredito_fio_jogo(Some(false), true).starts_with("DIVERGE"));
        // o fio calado: o papel vivo é o fantasma do crash (nomeado)
        assert!(veredito_fio_jogo(None, true).contains("fantasma") || veredito_fio_jogo(None, true).contains("snapshot VIVO"));
        assert!(veredito_fio_jogo(None, false).starts_with("SEM ESTADO"));
    }

    #[test]
    fn f3_o_resumo_do_polkit_no_papel() {
        let linhas = polkit_resumo(34, 2, &["org.archcraft.elite.update.policy".into()]);
        assert!(linhas[0].contains("34 action(s)"));
        assert!(linhas[1].contains("org.archcraft.elite.update.policy"));
        let vazio = polkit_resumo(0, 0, &[]);
        // v176 — a frase precisa: zero .policy é o DESENHO da casa (as
        // .rules autorizam policykit.exec/login1.*/GameMode.*)
        assert!(vazio[1].contains("nenhuma action .policy da CASA"));
        assert!(vazio[1].contains(".rules"));
    }

    #[test]
    fn e190_o_ntsync_do_kernel_vivo_vale_sem_o_token_do_loader() {
        // E190 T4 — o ntsync PRESENTE não depende mais SÓ do cmdline:
        // o módulo vivo (/sys/module/ntsync) ou o device aberto
        // (/dev/ntsync) provam o ntsync MESMO sem o token do grub (a
        // regra udev da casa carrega o módulo no evento do device)
        assert!(ntsync_presente("quiet splash", true, false), "o módulo vivo prova");
        assert!(ntsync_presente("quiet splash", false, true), "o device aberto prova");
        assert!(ntsync_presente("quiet ntsync=1", false, false), "o token do loader ainda prova");
        assert!(
            !ntsync_presente("quiet splash", false, false),
            "sem token, sem módulo e sem device = AUSENTE honesto"
        );
    }
}

// ── 2.0 Fase 2 — A COLETA PELO FIO (o bus vivo é a fonte da verdade) ─────

// ── O FIO VIVO — o diagnóstico de 3 estados (1.0-94: o "MORTO" da
//    1.0-93 escondia DOIS réus distintos — o fóssil sem dono e o
//    daemon engasgado que aceita o connect e nunca responde) ─────────

/// O veredito do fio: VIVO (o daemon atendeu), CALADO (conectou e não
/// respondeu — o daemon está engasgado: o núcleo/despacho travado é o
/// réu nomeado), RECUSADO (o connect falhou — fóssil de sessão morta
/// ou dono caído: ninguém escuta o caminho).
#[derive(Debug, Clone, PartialEq)]
pub enum ColheitaBus {
    /// o snapshot vivo (o daemon falou) — Boxed: a variante grande não
    /// engorda as irmãs no stack (1.0-103, a lente da auditoria)
    Vivo(Box<BusColheita>),
    /// conectou, 2s sem uma linha (o réu: o núcleo do daemon engasgado)
    Calado,
    /// o connect recusou (o réu: o arquivo sem dono — fóssil ou queda)
    Recusado,
}

/// O snapshot de boas-vindas: conecta, pede, colhe (o veredito tipado
/// nomeia o réu — o papel nunca mente, nunca esconde a diferença entre
/// "ninguém escuta" e "escuta e não fala").
pub fn colhe_do_bus(caminho: &std::path::Path) -> ColheitaBus {
    let Some((cli, rx)) = elite_core::bus::BusClient::connect(caminho, "craft-dump") else {
        return ColheitaBus::Recusado;
    };
    let _ = cli.send_req(elite_core::BusReq::Snapshot);
    // as boas-vindas + o snapshot chegam em sequência; o teto de 2s é o
    // juízo (o daemon vivo responde em ms; morto não responde nunca)
    let prazo = std::time::Duration::from_secs(2);
    let mut colheita = BusColheita::default();
    let mut falou = false;
    let inicio = std::time::Instant::now();
    while inicio.elapsed() < prazo {
        match rx.recv_timeout(std::time::Duration::from_millis(200)) {
            Ok(elite_core::BusMsg::Windows { windows }) => {
                falou = true;
                colheita.janelas = windows.len() as u32;
                colheita.titulo = windows
                    .iter()
                    .find(|w| w.focused)
                    .and_then(|w| w.title.clone());
            }
            Ok(elite_core::BusMsg::Workspace(ws)) => {
                falou = true;
                colheita.mesa = Some(ws);
            }
            Ok(elite_core::BusMsg::Media(m)) => {
                falou = true;
                colheita.midia = Some(m);
            }
            Ok(elite_core::BusMsg::GameMode(g)) => {
                falou = true;
                colheita.jogo = Some(g);
            }
            Ok(elite_core::BusMsg::Audio(a)) => {
                falou = true;
                colheita.audio = Some(a);
            }
            Ok(elite_core::BusMsg::Ack { .. }) => {
                // o eco do Snapshot: a colheita já nasceu (as boas-vindas
                // precedem) — fecha o papel
                return ColheitaBus::Vivo(Box::new(colheita));
            }
            Ok(_) => {}
            Err(_) => return ColheitaBus::if_calado(falou, colheita),
        }
    }
    ColheitaBus::if_calado(falou, colheita)
}

impl ColheitaBus {
    /// a linha do prazo: falou algo = VIVO (mesmo sem Ack — o estado
    /// parcial é verdade); mudo no teto = CALADO (o réu nomeado).
    fn if_calado(falou: bool, colheita: BusColheita) -> ColheitaBus {
        if falou {
            ColheitaBus::Vivo(Box::new(colheita))
        } else {
            ColheitaBus::Calado
        }
    }
}

/// o que o bus entregou (a cara do estado vivo da sessão).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct BusColheita {
    pub janelas: u32,
    pub titulo: Option<String>,
    pub mesa: Option<elite_core::WorkspaceInfo>,
    pub midia: Option<elite_core::MediaState>,
    pub jogo: Option<elite_core::GameModeState>,
    pub audio: Option<elite_core::AudioState>,
}

/// O PAPEL do bus (as linhas pt_BR do bloco "sessão viva").
pub fn linhas_bus(c: &BusColheita) -> Vec<String> {
    let mut out = Vec::new();
    out.push(format!("bus: {} janela(s) na sessão", c.janelas));
    match &c.titulo {
        Some(t) => out.push(format!("bus: janela focada — {t}")),
        None => out.push("bus: nenhuma janela focada (desktop puro)".into()),
    }
    if let Some(ws) = &c.mesa {
        out.push(format!(
            "bus: mesa {}/{}{}",
            ws.current,
            ws.count,
            ws.label.as_deref().map(|l| format!(" ({l})")).unwrap_or_default()
        ));
    }
    match &c.midia {
        // F25 (1.0-145) — o quadro da F25: `active` + `status` estrito +
        // título/artista como string (vazio = ausente)
        Some(m) if m.active => out.push(format!(
            "bus: mídia {} — {}{}",
            match m.status {
                elite_core::MediaStatus::Playing => "tocando",
                elite_core::MediaStatus::Paused => "pausada",
                elite_core::MediaStatus::Stopped => "parada",
            },
            m.title,
            if m.artist.is_empty() {
                String::new()
            } else {
                format!(" — {}", m.artist)
            }
        )),
        Some(_) => out.push("bus: sem mídia (nenhum player MPRIS no ar)".into()),
        None => out.push("bus: mídia — SEM ESTADO no fio (o daemon fala?)".into()),
    }
    match &c.jogo {
        // F24 (1.0-144) — o quadro é a verdade que EXISTE: o nome do
        // jogo (fóssil do detector automático) e o `gpu_performance`
        // (cópia de `active`) saíram do contrato — o papel não reza
        // campo morto
        Some(g) if g.active => out.push(format!(
            "bus: modo de jogo ATIVO — perfil base {}",
            match g.profile {
                elite_core::PowerProfile::Performance => "performance",
                elite_core::PowerProfile::Balanced => "balanceado",
                elite_core::PowerProfile::Economy => "economia",
            }
        )),
        Some(_) => out.push("bus: modo de jogo inativo".into()),
        None => out.push("bus: modo de jogo — SEM ESTADO no fio".into()),
    }
    if let Some(a) = &c.audio {
        out.push(format!(
            "bus: áudio — saída {} ({}{})",
            a.sink_name.as_deref().unwrap_or("?"),
            a.sink_volume,
            rotulo_audio(a)
        ));
    }
    out
}

/// 1.0-122 F3 (A-5) — o RÓTULO da saída no papel do fio: o rádio veste
/// o NOME PRÓPRIO (o dump-121 fotografou 'saída HB200 (61 · analógica
/// prioritária)' — um fone BLUETOOTH com o rótulo do fio); a
/// analógica prioritária é do fio de verdade; o HDMI veste nada.
/// Puro — a porta dos testes.
pub fn rotulo_audio(a: &elite_core::AudioState) -> &'static str {
    if a.sink_bluetooth {
        " · Bluetooth"
    } else if a.analog_preferred {
        " · analógica prioritária"
    } else {
        ""
    }
}

/// O PARSER do pactl info (a linha "Default Sink:" — o juízo puro).
pub fn pactl_default_sink(texto: &str) -> Option<String> {
    texto
        .lines()
        .find(|l| l.trim_start().starts_with("Default Sink:"))
        .map(|l| l.split_once(':').map(|(_, v)| v.trim().to_string()).unwrap_or_default())
        .filter(|s| !s.is_empty())
}

// ── 1.0-93 — A TELEMETRIA PROFUNDA (a ordem do dono: o papel volta a
//    se conhecer DE VERDADE — hardware/GPU/VRAM, cmdline, sysctl,
//    RSS/CPU% dos processos, PipeWire, journal, pacman) ──────────────

/// O MODELO da CPU (a primeira linha "model name" do /proc/cpuinfo).
pub fn cpu_model(cpuinfo: &str) -> Option<String> {
    cpuinfo
        .lines()
        .find(|l| l.trim_start().starts_with("model name"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// (total, disponível) em GiB do /proc/meminfo (kB → GiB).
pub fn meminfo_gib(meminfo: &str) -> Option<(f64, f64)> {
    let val = |nome: &str| -> Option<f64> {
        meminfo
            .lines()
            .find(|l| l.trim_start().starts_with(nome))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<f64>().ok())
            .map(|kb| kb / 1_048_576.0)
    };
    Some((val("MemTotal:")?, val("MemAvailable:")?))
}

/// A VRAM da GPU amdgpu em MiB (o sysfs `mem_info_vram_total` em bytes;
/// None = arquivo ausente — GPU de outro driver, nomeada honesta).
pub fn vram_mib(bytes: &str) -> Option<u64> {
    bytes.trim().parse::<u64>().ok().map(|b| b / 1_048_576)
}

/// O cmdline do `/proc/<pid>/cmdline` (NUL → espaço; o recorte de
/// controle vira ponto — o papel é texto legível).
pub fn cmdline_junta(cmdline: &str) -> String {
    cmdline
        .replace('\u{0}', " ")
        .chars()
        .map(|c| if c.is_control() { '·' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

/// (cpu%, rss_mib) de um processo: o `/proc/<pid>/stat` (utime+stime em
/// ticks desde o boot — o CPU% é o CUMULATIVO do processo contra o
/// uptime; honesto e barato, sem amostragem dupla) e o VmRSS do status.
pub fn proc_cpu_rss(stat: &str, status: &str, uptime_s: f64, hz: f64) -> (f64, f64) {
    // os campos do stat após o comm (que pode ter espaço — o parêntese
    // fecha o campo 2; os ticks são os campos 14+15 contados de lá)
    let ticks: f64 = stat
        .rsplit(')')
        .next()
        .map(|depois| {
            let c: Vec<&str> = depois.split_whitespace().collect();
            // comm) state(1º) ppid... utime = c[11], stime = c[12]
            let ut: f64 = c.get(11).and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let st: f64 = c.get(12).and_then(|v| v.parse().ok()).unwrap_or(0.0);
            ut + st
        })
        .unwrap_or(0.0);
    let cpu = if uptime_s > 0.0 && hz > 0.0 {
        (ticks / hz / uptime_s * 100.0).min(999.0)
    } else {
        0.0
    };
    let rss_mib = status
        .lines()
        .find(|l| l.starts_with("VmRSS:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse::<f64>().ok())
        .map(|kb| kb / 1024.0)
        .unwrap_or(0.0);
    (cpu, rss_mib)
}

/// O nome do dono pelo uid do SUDO_UID (o dump sobe pelo pkexec — o
/// uid RAIZ colheria a sessão de ninguém; None = sem /etc/passwd).
pub fn nome_do_uid(uid: u32, passwd: &str) -> Option<String> {
    passwd
        .lines()
        .find(|l| {
            let c: Vec<&str> = l.split(':').collect();
            c.get(2).and_then(|u| u.parse::<u32>().ok()) == Some(uid)
        })
        .and_then(|l| l.split(':').next().map(|s| s.to_string()))
}

/// 1.0-94 — O HOME do dono pelo uid (o dump sobe como raiz pelo pkexec:
/// o $HOME da corrida é /root e os papéis da SESSÃO — bars.log,
/// idle.conf, o cache — moram no home de QUEM pediu; None = sem passwd).
pub fn home_do_uid(uid: u32, passwd: &str) -> Option<String> {
    passwd
        .lines()
        .find(|l| {
            let c: Vec<&str> = l.split(':').collect();
            c.get(2).and_then(|u| u.parse::<u32>().ok()) == Some(uid)
        })
        .and_then(|l| l.split(':').nth(5).map(|s| s.to_string()))
        .filter(|s| !s.is_empty())
}

// ── F29 (1.0-149) · OS VENDORS DO CHÃO + O ESTADO DO JOGO SEM MENTIRA ─────

/// F29 — O VENDOR DA GPU PELO id do PCI (o /sys/class/drm/card*/device/
/// vendor): 0x1002 AMD · 0x8086 Intel · 0x10de NVIDIA — a varredura
/// multi-hardware do Modo de Jogo da casa fala essa língua.
pub fn vendor_gpu_amigavel(id_pci: &str) -> Option<&'static str> {
    match id_pci.trim() {
        "0x1002" => Some("AMD"),
        "0x8086" => Some("Intel"),
        "0x10de" => Some("NVIDIA"),
        _ => None,
    }
}

/// F29 — O VENDOR DA CPU pela linha vendor_id do /proc/cpuinfo (a casa
/// deteca pelo subsistema, nunca pelo nome do modelo).
pub fn vendor_cpu_amigavel(cpuinfo: &str) -> Option<&'static str> {
    let linha = cpuinfo
        .lines()
        .find(|l| l.starts_with("vendor_id") || l.starts_with("vendor"))?;
    let valor = linha.split(':').nth(1)?.trim();
    match valor {
        "AuthenticAMD" => Some("AMD"),
        "GenuineIntel" => Some("Intel"),
        _ => Some("outro"),
    }
}

/// F29 — OS KNOBS DO SNAPSHOT DO JOGO (o /run/elite/game-state.json da
/// casa: UMA linha por knob no formato '"sys/...": "valor",'): devolve
/// os pares (chave, valor) que o papel fala — o dump conta e NOMEIA o
/// estado exato que a saída do jogo devolve (zero pares = papel morto
/// ou de outra casa — nomeado, nunca engolido).
pub fn knobs_do_snapshot(papel: &str) -> Vec<(String, String)> {
    let mut pares = Vec::new();
    for ln in papel.lines() {
        // a gramática da casa: "sys/caminho": "valor", — os pares de
        // "versao"/"quando" NÃO são knobs (não começam com sys/ ou proc/)
        if !ln.starts_with('"') {
            continue;
        }
        let Some((chave, resto)) = ln.trim_end_matches(',').split_once("\": ") else {
            continue;
        };
        let chave = chave.trim().trim_matches('"');
        let valor = resto.trim().trim_matches('"');
        if (chave.starts_with("sys/") || chave.starts_with("proc/")) && !chave.is_empty() {
            pares.push((chave.to_string(), valor.to_string()));
        }
    }
    pares
}

/// F29 — O VEREDITO DO JOGO (a semântica SEM contradição entre o fio e o
/// sysfs): o bus.sock diz ativo/inativo e o snapshot em /run/elite/game-
/// state.json diz se o chão está vestido — CONFERE quando os dois falam
/// a MESMA língua, DIVERGE quando o papel mente (a diretriz da frente
/// 29: o dump não narra, PERICIA).
pub fn veredito_fio_jogo(bus_ativo: Option<bool>, snapshot_vivo: bool) -> String {
    match bus_ativo {
        None => {
            if snapshot_vivo {
                "SEM ESTADO NO BUS · snapshot VIVO — o daemon caiu com o jogo vestido (a próxima dose devolve o chão exato)".to_string()
            } else {
                "SEM ESTADO NO BUS · chão limpo (o daemon não fala do jogo)".to_string()
            }
        }
        Some(true) => {
            if snapshot_vivo {
                "CONFERE — o jogo ATIVO com o chão vestido e o snapshot vivo (a volta é exata)".to_string()
            } else {
                "DIVERGE — o fio diz ATIVO e o chão está SEM snapshot (o modo manual do dono — ok — ou o papel morreu no crash)".to_string()
            }
        }
        Some(false) => {
            if snapshot_vivo {
                "DIVERGE — o fio diz INATIVO e o snapshot VIVE no /run (fantasma de crash: a próxima dose RESTAURA e mata o papel)".to_string()
            } else {
                "CONFERE — o jogo inativo com o chão limpo".to_string()
            }
        }
    }
}

// ── F23 (1.0-143) · O JUÍZO SEMÂNTICO DO rc.xml CONTRA O labwc ───────────
// A EVIDÊNCIA DO DUMP-141: o papel dizia 'rc.xml: VÁLIDO (juiz embutido
// da casa)' com o labwc acenando o BANNER VERMELHO de configuração na
// sessão — o juiz de era só via a SINTAXE (xml_bem_formado), e as ações
// de era do Openbox que o labwc NÃO fala passavam pelo portão. A
// blacklist abaixo é CERTIFICADA por evidência de runtime (a
// certificação de sempre era por ausência no labwc-config(5) — nada de
// palpite: ação FORA da lista é intocada e VÁLIDA de sempre; a F28
// adiciona os dois fósseis de centralização que o journal da 1.0-147
// PROVOU com 'Invalid action: MoveToCenter' ×8). A lista de PRUNE do
// F22-b do elite-post-upgrade segue MENOR de propósito: o Center e o
// MoveToCenter migram para o MoveTo canônico pela F28-a (apodecer na
// poda seria perder a regra inteira — a migração CONSERVA o efeito).

/// F23 — as AÇÕES do Openbox que o labwc NÃO fala (blacklist estrita
/// certificada — a lista gêmea da poda F22-b do elite-post-upgrade).
/// F28 (1.0-148) — OS DOIS FÓSSEIS DE CENTRALIZAÇÃO ENTRAM: o journal
/// da 1.0-147 registrou 'Invalid action: MoveToCenter' ×8 (a F27 trocou
/// o "Center" de era por OUTRO fóssil); a lista aqui vira a gêmea da
/// ACOES_INVALIDAS_LABWC do craft-tools — o dump aponta o réu na hora.
pub const ACOES_ERA_LABWC: &[&str] = &[
    "Desktop", "DesktopLeft", "DesktopRight", "DesktopUp", "DesktopDown",
    "DesktopLast", "AddDesktop", "RemoveDesktop", "ToggleDock",
    "DirectionalFocus", "DirectionalTargetWindow", "MoveRelative",
    "ResizeRelative", "ShadeRelative", "UnshadeRelative", "SetDecor",
    "Center", "MoveToCenter",
];

/// F23 — os CONTEXTOS de era (o labwc fala 'Root' onde o Openbox falava
/// 'Desktop' — o contexto do papel de parede).
pub const CONTEXTOS_ERA_LABWC: &[&str] = &["Desktop"];

/// F23 — o atributo cru de uma tag (`<action name="X">` → "X"; aspas
/// duplas OU simples — o rc.xml da casa fala duplas, o simples é
/// tolerado). Std puro, a lei do núcleo de sempre.
fn attr_da_tag(tag: &str, attr: &str) -> Option<String> {
    for aspas in ['"', '\''] {
        let chave = format!("{attr}={aspas}");
        if let Some(i) = tag.find(&chave) {
            let inicio = i + chave.len();
            let fim = tag[inicio..].find(aspas)? + inicio;
            return Some(tag[inicio..fim].to_string());
        }
    }
    None
}

/// F31 — o papel SEM comentários (o juiz nunca lê o cabeçalho: a casa
/// DOCUMENTA os fósseis mortos nos comentários do rc.xml mestre — o
/// cabeçalho v1.9 narra o `<action name="MoveTo" x="center"...` de era
/// para o dono entender a história; documentar NÃO é vestir. O juiz de
/// quick-xml do craft-audit nunca viu comentário — o juiz do dump
/// agora veste a MESMA lei: o veredito mora nas TAGS, o cabeçalho é
/// história). O comentário sem fecho deixa o resto fora do juízo — o
/// juiz SINTÁTICO de sempre é quem acusa o papel malformado.
fn sem_comentarios(texto: &str) -> String {
    let mut out = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(i) = resto.find("<!--") {
        out.push_str(&resto[..i]);
        match resto[i..].find("-->") {
            Some(j) => resto = &resto[i + j + 3..],
            None => {
                // comentário aberto: o que sobra é o cabeçalho doente —
                // o xml_bem_formado de sempre é o juiz, aqui o silêncio
                resto = "";
            }
        }
    }
    out.push_str(resto);
    out
}

/// F23 → F29 (1.0-149) — O JUÍZO SEMÂNTICO do rc.xml contra o labwc:
/// devolve os achados CERTIFICADOS (`action:MoveRelative`,
/// `context:Desktop`, `move-to:acentos`…) — vazio = o arquivo é falável
/// PELO LABWC (sintaxe à parte, julgada pelo xml_bem_formado de sempre;
/// o veredito de papel veste os DOIS juízes e JAMAIS diz VÁLIDO pro
/// arquivo que o labwc recusa — ou que o labwc ACEITA e veste ao
/// contrário do que o papel promete: o F29 nomeia o MoveTo de acento
/// não-inteiro, que o labwc parse como 0,0 e MOVE a janela para o
/// canto — o fóssil silencioso que o journal NUNCA acusa).
/// F31 — OS COMENTÁRIOS FORA DO JUÍZO (a cura do falso positivo do
/// v1.9: o cabeçalho que DOCUMENTA o fóssil morto não pode vestir o
/// réu — o juiz lê só as TAGS vivas, a MESMA gramática do quick-xml
/// do craft-audit).
pub fn erros_semanticos_labwc(texto: &str) -> Vec<String> {
    let sem_coment = sem_comentarios(texto);
    let texto: &str = &sem_coment;
    let mut achados: Vec<String> = Vec::new();
    let mut resto = texto;
    while let Some(abre) = resto.find('<') {
        let Some(fim_rel) = resto[abre..].find('>') else {
            break; // tag sem fecho: o juiz SINTÁTICO de sempre acusa
        };
        let tag = &resto[abre..abre + fim_rel + 1];
        let nome = attr_da_tag(tag, "name").unwrap_or_default();
        if tag.starts_with("<action") && ACOES_ERA_LABWC.contains(&nome.as_str()) {
            let achado = format!("action:{nome}");
            if !achados.contains(&achado) {
                achados.push(achado);
            }
        }
        // F29 (1.0-149) — O MoveTo DE ACENTO NÃO-INTEIRO é réu CERTIFICADO:
        // o labwc ACEITA a ação e o parse do "center" vira 0,0 (o atoi da
        // string não-numérica) — a regra "válida" MOVE a janela para o
        // canto; o juiz nomeia o fóssil silencioso que o journal nunca acusa
        if tag.starts_with("<action") && nome == "MoveTo" {
            let x_ruim = attr_da_tag(tag, "x")
                .map(|v| v.parse::<i64>().is_err())
                .unwrap_or(false);
            let y_ruim = attr_da_tag(tag, "y")
                .map(|v| v.parse::<i64>().is_err())
                .unwrap_or(false);
            if x_ruim || y_ruim {
                let achado = "move-to:acentos".to_string();
                if !achados.contains(&achado) {
                    achados.push(achado);
                }
            }
        }
        if tag.starts_with("<context") && CONTEXTOS_ERA_LABWC.contains(&nome.as_str()) {
            let achado = format!("context:{nome}");
            if !achados.contains(&achado) {
                achados.push(achado);
            }
        }
        resto = &resto[abre + fim_rel + 1..];
    }
    achados
}

/// F23 — o SOCKET wayland VIVO do uid (o primeiro `wayland-N` de
/// verdade no runtime dele — o `.lock` de era é arquivo, não socket).
fn wayland_do_uid(uid: u32) -> Option<String> {
    use std::os::unix::fs::FileTypeExt;
    let dir = std::fs::read_dir(format!("/run/user/{uid}")).ok()?;
    let mut sockets: Vec<String> = dir
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_socket()).unwrap_or(false))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with("wayland-") && !n.ends_with(".lock"))
        .collect();
    sockets.sort_unstable();
    sockets.into_iter().next()
}

/// F23 (1.0-143) — A SESSÃO WAYLAND DO CHÃO (a cura da falsa negativa
/// do sudo: o pkexec LIMPA XDG_RUNTIME_DIR/WAYLAND_DISPLAY e o dump de
/// raiz nascia CEGO — 'DP-1: tela ausente no wlr-randr' com o monitor
/// ACESO na cara do dono; o chão é quem fala: o SUDO_UID do chamador
/// vence quando o socket DELE está vivo, senão o primeiro uid com
/// socket wayland de verdade em /run/user, resolvido pro nome no
/// /etc/passwd). Devolve (uid, user, wayland-N) — None honesto sem
/// sessão gráfica viva no chão.
pub fn sessao_wayland_do_chao(sudo_uid: Option<u32>, passwd: &str) -> Option<(u32, String, String)> {
    if let Some(uid) = sudo_uid {
        if uid != 0 {
            if let Some(wl) = wayland_do_uid(uid) {
                if let Some(user) = nome_do_uid(uid, passwd) {
                    return Some((uid, user, wl));
                }
            }
        }
    }
    let dir = std::fs::read_dir("/run/user").ok()?;
    let mut uids: Vec<u32> = dir
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|n| n.parse::<u32>().ok())
        .filter(|u| *u != 0)
        .collect();
    uids.sort_unstable();
    for uid in uids {
        if let Some(wl) = wayland_do_uid(uid) {
            if let Some(user) = nome_do_uid(uid, passwd) {
                return Some((uid, user, wl));
            }
        }
    }
    None
}

/// 1.0-94 — A ANOTAÇÃO DOS ERROS CONHECIDOS do boot (a ordem do dono:
/// o papel curto NÃO pode virar alarme falso — as linhas benignas do
/// kernel/hardware ganham o veredito NA CARA; None = linha sem perícia
/// conhecida, segue crua como sempre).
pub fn anota_conhecido(linha: &str) -> Option<&'static str> {
    // 1.0-110 T6 — O PORTAL GTK QUE NÃO INIBE (a evidência do bars.log
    // do rig: `Cannot get portal org.freedesktop.portal.Inhibit` — o
    // app GTK pede o portal de inibição de ocioso e o xdg-desktop-
    // portal-gtk não o serve; a app segue VIVA sem inibir, o erro é do
    // lado DO PORTAL — benigno, nomeado, nunca alarme. v169: com o
    // org.freedesktop.ScreenSaver do elite-daemon no ar o caminho do
    // portal-gtk VESTE (o Inhibit chega ao daemon) — a linha só sobra
    // no rig com o portal de ERA de pé)
    if linha.contains("Cannot get portal org.freedesktop.portal.Inhibit") {
        return Some(
            "→ conhecido: o portal GTK não serve a interface Inhibit (o app \
             pede inibição de ocioso ao portal e ele recusa — o app segue \
             vivo sem inibir; benigno do portal; v169: o ScreenSaver do \
             elite-daemon cobre o caminho novo)",
        );
    }
    if linha.contains("bluetoothd")
        && (linha.contains("Refusing input device connect")
            || linha.contains("Refusing connection from"))
    {
        return Some(
            "→ conhecido: o bluetoothd recusando a reconexão antes do \
             pareamento assentar no boot — o áudio BT conecta depois (benigno)",
        );
    }
    if linha.contains("bluetoothd") && linha.contains("Fallback profile connection failed") {
        return Some(
            "→ conhecido: corrida bluetoothd×PipeWire no arranque (Device busy) \
             — o perfil cai e o roteador da casa religa depois (benigno)",
        );
    }
    if linha.contains("multicast RX registrations are not supported") {
        return Some(
            "→ conhecido: o driver sem registro multicast RX no nl80211 — o \
             wpa_supplicant segue funcional (benigno do driver)",
        );
    }
    if linha.contains("couldn't find an input interrupt endpoint") {
        return Some(
            "→ conhecido: interface de controle USB sem endpoint de \
             interrupção (dispositivo composto, p.ex. o microfone) — o \
             dispositivo segue funcional (benigno)",
        );
    }
    if linha.contains("TDX not supported") {
        return Some(
            "→ conhecido: a sonda Intel TDX em CPU AMD — ruído do kernel \
             (benigno em Ryzen)",
        );
    }
    if linha.contains("Overdrive is enabled") {
        return Some(
            "→ esperado: o amdgpu.ppfeaturemask=0xffffffff da casa acende o \
             overdrive (a lei do tuning, não defeito)",
        );
    }
    None
}

/// 1.0-94 — A LINHA DO SCX (o interplay nomeado): unit presente +
/// sched_ext ausente no kernel = o lavd DORME por desenho (a Condition
/// pula; o BO/EEVDF do kernel CachyOS segue mandando — o papel não deixa
/// o leitor achar que o escalonador quebrou).
pub fn linha_scx(sched_ext_ok: bool, unit_presente: bool) -> Option<&'static str> {
    if !sched_ext_ok && unit_presente {
        return Some(
            "  scx-lavd: DORME neste kernel (sem sched_ext a Condition pula a \
             unit — o escalonador do kernel segue; não é defeito da casa)"
        );
    }
    None
}

// ═════════════════════════════════════════════════════════════════════════
// E150 — A AUDITORIA SISTÊMICA (a ordem do dono, base 1.0-98: o dump
// conectado a TODOS os subsistemas ativos — um relatório único). Tudo
// aqui é PURO sobre o texto colhido (free/zramctl/pacman/wlr-randr/
// displays.conf/procfs): a mão que colhe mora no main, o juízo mora AQUI.
// ═════════════════════════════════════════════════════════════════════════

/// E150 — o parse do `free -m` (MiB): devolve (total, used, buff_cache,
/// available, swap_total, swap_used) — o consumo GLOBAL que o dono lê.
pub fn parse_free_m(texto: &str) -> Option<(u64, u64, u64, u64, u64, u64)> {
    let mut mem = None;
    let mut swap = None;
    for linha in texto.lines() {
        let c: Vec<&str> = linha.split_whitespace().collect();
        if c.first() == Some(&"Mem:") && c.len() >= 7 {
            // total used free shared buff/cache available
            mem = Some((
                c[1].parse().ok()?, c[2].parse().ok()?, c[5].parse().ok()?, c[6].parse().ok()?,
            ));
        } else if c.first() == Some(&"Swap:") && c.len() >= 4 {
            swap = Some((c[1].parse().ok()?, c[2].parse().ok()?));
        }
    }
    let (t, u, bc, a) = mem?;
    let (st, su) = swap.unwrap_or((0, 0));
    Some((t, u, bc, a, st, su))
}

/// E150 — os campos do `zramctl` (a linha de dados): devolve
/// (disksize, data, total) — o zram VIVO comprimindo ou None honesto.
pub fn zramctl_campos(texto: &str) -> Option<(String, String, String)> {
    // cabeça: NAME DISKSIZE DATA COMPR TOTAL STREAMS MOUNTPOINT
    let linha = texto.lines().nth(1)?;
    let c: Vec<&str> = linha.split_whitespace().collect();
    if c.len() < 5 {
        return None;
    }
    Some((c[1].to_string(), c[2].to_string(), c[4].to_string()))
}

/// E150 — o RSS (KiB) de um `/proc/<pid>/status` (0 = zumbi/kernel thread).
pub fn rss_kib_do_status(status: &str) -> u64 {
    status
        .lines()
        .find(|l| l.starts_with("VmRSS:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// E150 — o ranking RSS (desc, empate pelo pid; n primeiros): a lista
/// de (pid, comm, rss_kib) vira o top do papel.
pub fn rank_rss(mut v: Vec<(u32, String, u64)>, n: usize) -> Vec<(u32, String, u64)> {
    v.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

/// E150 — a contagem de pacotes (as linhas não-vazias do pacman -Q/-Qe/-Qm).
/// E201 F4a — o censo dos reinícios por SIGTERM do swaync (a checagem
/// do craft-dump: o ciclo de ~129s da 1.0-116 — timer do keyring →
/// pacman -Sy → hook → pkill às cegas — assinava CADA morte com
/// `swaync SAIU signal: 15 (SIGTERM)` no papel da sessão; o guard de
/// posse do lock (E199 F0.3 + E201 F4a) veste quando a contagem é
/// ZERO — contagem > 0 nomeia o réu vivo com a assinatura exata).
pub fn swaync_sigterm_reinicios(papel: &str) -> usize {
    papel
        .lines()
        .filter(|l| {
            l.contains("swaync") && l.contains("SAIU") && l.contains("SIGTERM")
        })
        .count()
}

/// 1.0-122 F3 (A-2) — o censo do boot CORRENTE: o bars.log é
/// append-only com teto e carrega a HISTÓRIA de dias/boots — contar o
/// ARQUIVO INTEIRO era o falso-positivo da perícia (a foto do dump:
/// "7 reinícios por SIGTERM no boot" com os 7 sendo fósseis de
/// 27-28/nov e o boot vivo em ZERO). O marcador
/// `elite-daemon session: boot <id> — o papel do boot corrente começa
/// aqui (F3 A-2)` nasce no arranque de cada sessão: o recorte é do
/// PRIMEIRO marcador com o boot_id VIVO até o fim do papel. Some(n) =
/// marcador achado, n = mortes do BOOT; None = papel sem marcador (o
/// rig de era antes da dose — quem chama nomeia e cai na contagem de
/// sempre com voz no papel). Puro — a porta dos testes.
pub fn swaync_sigterm_reinicios_do_boot(papel: &str, boot_id: &str) -> Option<usize> {
    let marca = format!("boot {boot_id} ");
    let inicio = papel
        .lines()
        .position(|l| l.contains("elite-daemon session:") && l.contains(&marca))?;
    Some(
        papel
            .lines()
            .skip(inicio)
            .filter(|l| {
                l.contains("swaync") && l.contains("SAIU") && l.contains("SIGTERM")
            })
            .count(),
    )
}

// ── 1.0-122 F3 — A AUDITORIA PROFUNDA NO PRÓPRIO BINÁRIO (A-2/L-1/L-6:
//    as seções que a perícia rodava NA MÃO viram código — gsettings ×
//    ini, o fio × o PipeWire, polkit por read_dir e os residuais da
//    whitelist; Rust puro, zero shell com glob desprotegido) ─────────

/// 1.0-122 F3 (C-3 espelho) — o VALOR de uma chave de um INI (a linha
/// `chave=valor`, sem seção — a gramática do settings.ini do GTK;
/// None = chave ausente). Puro — a porta dos testes.
pub fn ini_valor(texto: &str, chave: &str) -> Option<String> {
    texto.lines().find_map(|l| {
        let l = l.trim();
        l.strip_prefix(chave)
            .and_then(|r| r.trim_start().strip_prefix('='))
            .map(|v| v.trim().to_string())
    })
}

/// 1.0-122 F3 (C-3 espelho) — O VEREDITO DO ESCURO (gsettings × ini):
/// a libadwaita lê o `color-scheme` do dconf (o gsettings é a porta),
/// o GTK3 lê o `gtk-application-prefer-dark-theme` do settings.ini —
/// os DOIS lados no papel com o veredito CONFERE/DIVERGE (o dump-121
/// fotografou o color-scheme 'default' com o rice escuro no chão).
/// Puro — a porta dos testes.
pub fn veredito_escuro(color_scheme: Option<&str>, ini_dark: Option<bool>) -> &'static str {
    let gsettings_escuro = color_scheme.map(|c| c.contains("prefer-dark")).unwrap_or(false);
    let ini_escuro = ini_dark.unwrap_or(false);
    match (gsettings_escuro, ini_escuro) {
        (true, true) => "CONFERE — o escuro de ponta a ponta (dconf + ini)",
        (true, false) => "DIVERGE — o dconf é escuro e o ini não (o GTK3 de era abre claro; o tune 8c veste o ini)",
        (false, true) => "DIVERGE — o ini é escuro e o dconf NÃO (o libadwaita abre claro — a foto do dump-121; o §10/heal veste no próximo arranque)",
        (false, false) => "SEM escuro em nenhum dos lados (rig fora do rice — nomeado, não inventado)",
    }
}

/// 1.0-122 F3 (L-1 espelho) — a CLASSE de um NOME de sink do pactl
/// (sem as propriedades do JSON — o papel curto só tem o nome):
/// "bluetooth" (bluez_output.*) · "hdmi" · "analógica". Puro.
pub fn classe_do_nome_do_sink(nome: &str) -> &'static str {
    let n = nome.to_lowercase();
    if n.starts_with("bluez_output") {
        "bluetooth"
    } else if n.contains("hdmi") || n.contains("displayport") {
        "hdmi"
    } else {
        "analógica"
    }
}

/// `busctl get-property` prefixes the value with its D-Bus type.
pub fn parse_busctl_i32(texto: &str) -> Option<i32> {
    let mut campos = texto.split_whitespace();
    if campos.next()? != "i" {
        return None;
    }
    campos.next()?.parse().ok()
}

/// 1.0-122 F3 (L-1 espelho) — O VEREDITO DO FIO × PIPEWIRE: o default
/// do pactl (o chão) contra o estado publicado no bus.sock (o fio) —
/// a classe do sink tem que BATER (o fio que mente é o daemon
/// engasgado publicando estado velho).
/// v176 — O VOLUME E O MUDO ENTRAM NO JUÍZO.
/// v177 — O MUDO DO CHÃO É O [MUTED] DO WPCTL (a bancada do
/// fechamento-176 provou o erro de era v176: `chao_mudo = chao_vol == 0`
/// inferia o mudo do VOLUME — a saída a 25% E muda virava DIVERGE
/// eterno; o par do wpctl carrega o mudo VERDADEIRO e a mensagem
/// distingue o DOENÇA: volume vivo + mudo divergente = MUDO
/// DESINCRONIZADO (um campo só atrasou); volume divergente = o
/// snapshot CONGELOU (o daemon engasgado). Puro — a porta dos testes.
pub fn veredito_fio_audio(
    pactl_default: Option<&str>,
    bus_sink: Option<&str>,
    bus_bluetooth: bool,
    pactl_volume: Option<u8>,
    pactl_mudo: Option<bool>,
    bus_volume: Option<u8>,
    bus_mudo: bool,
) -> &'static str {
    let Some(pactl) = pactl_default else {
        return "SEM pactl (rig de prova — nomeado, não inventado)";
    };
    if bus_sink.is_none() {
        return "DIVERGE — o pactl tem default e o fio NÃO publica áudio (o daemon engasgado? o censo do bus acima fala)";
    }

    let chao = classe_do_nome_do_sink(pactl);
    let fio = if bus_bluetooth { "bluetooth" } else { "analógica" };
    if chao != fio {
        if chao == "bluetooth" || fio == "bluetooth" {
            return "DIVERGE — o fio e o chão discordam no RÁDIO (o estado publicado é velho: o daemon reinicia no próximo evento)";
        }
        return "DIVERGE — o fio e o chão discordam (o estado publicado é velho)";
    }
    // v177 — o VOLUME é o juiz do CONGELAMENTO (a classe bate e o
    // número não: o snapshot inteiro parou)
    if let (Some(chao_vol), Some(fio_vol)) = (pactl_volume, bus_volume) {
        if (chao_vol as i16 - fio_vol as i16).abs() > 1 {
            return "DIVERGE — a classe bate mas o VOLUME do fio está VELHO (o snapshot congelou: o daemon engasgado — o parse do áudio no papel)";
        }
    }
    // v177 — o MUDO é o juiz da DESSINCRONIZAÇÃO (o volume está VIVO e
    // só o mudo diverge: um campo atrasou, o daemon NÃO está congelado
    // — a bancada do fechamento-176: bus 25 vivo + wpctl [MUTED])
    if let Some(chao_mudo) = pactl_mudo {
        if chao_mudo != bus_mudo {
            return "DIVERGE — a classe e o volume batem mas o MUDO do fio está DESSINCRONIZADO (o volume segue vivo — o campo mute atrasou no parse/publicação, não o daemon inteiro)";
        }
    }
    "CONFERE — o fio espelha o PipeWire (a mesma classe de saída E o volume vivo)"
}

/// 1.0-122 F3 (L-6) — A LISTA DE RESIDUAIS da casa: a whitelist do
/// debloat (elite-post-transaction, 1.0-120 F1) espelhada AQUI — quem
/// está NELA e instalado é fóssil de era a colher. Os ADOTADOS
/// (cups, system-config-printer, simple-scan, sane-airscan,
/// gnome-disk-utility — packages.add E200 F3) NUNCA entram: a trava
/// L-1 de código espelhada no papel (o dump não marca cidadão como
/// fóssil). Sincronizada com o FORMA-FINAL §3a/§4.
/// F16.1 — O PAR XORG SAIU DA LISTA (a prova do dump-135: o sddm
/// 0.21.0 de \[extra\] tem depends= DURA em xorg-server, e o xorg-server
/// depende de xf86-input-libinput — o -Rns combinado do worker era
/// RECUSADO inteiro "could not satisfy dependencies" e os 10 fósseis
/// seguiam no chão em toda dose; o par NÃO é fóssil, é a REDE DE
/// SEGURANÇA do greeter documentada no 10-elite-wayland.conf).
pub const RESIDUAIS_ESPERADOS: [&str; 28] = [
    "waybar",
    "udiskie",
    "networkmanager",
    "networkmanager-openvpn",
    "nm-connection-editor",
    "brave-origin",
    "connman",
    "connman-gtk",
    // F29 (1.0-149) — O FIREWALL E O GERENCIADOR GNOME viram fósseis
    // esperados (saíram da dose: o par de rede-que-filtra pela curadoria
    // — sob demanda como a impressão; o gerenciador de arquivos de
    // GNOME pela troca de coroa do extrador — o gerenciador LEVE da
    // casa é depends= da dose agora e SAIU daqui)
    "gufw",
    "ufw",
    "file-roller",
    "wpa_supplicant",
    "python-pywal",
    // F5 (1.0-124) — A LINHA DE IMPRESSÃO/SCANNER na migração: saiu da
    // dose e vira fóssil esperado nos rigs de era (o debloat despeja no
    // upgrade — quem imprime instala sob demanda e sai da lista)
    "cups",
    "cups-filters",
    "system-config-printer",
    "simple-scan",
    "sane",
    "sane-airscan",
    "colord-sane",
    "python-pycups",
    // F10 (1.0-129) — O ENXUGAMENTO DE REDUNDÂNCIAS saiu da dose e vira
    // fóssil esperado nos rigs de era (o debloat despeja no upgrade: o
    // GParted é o gestor de discos ÚNICO e o craft-clean cobre o cache)
    "gnome-disk-utility",
    "octopi-cachecleaner",
    // F11 (1.0-130) → F16.1 — a auditoria cruzada: os diagnósticos sem
    // chamador seguem fósseis; o par xorg-server/xf86-input-libinput
    // SAIU (depends= dura do sddm — rede de segurança do greeter, ver
    // o comentário da constante)
    // v156 (Commit 6) — O XCUR2PNG E O VULKAN-TOOLS SAÍRAM (os rc=1
    // repetidos das transações do pacman: a remoção combinada era
    // recusada inteira e os fósseis seguiam no chão em toda dose; o
    // espelho perde o par no mesmo gesto que a whitelist do worker —
    // a lista daqui é a MESMA do worker ou é mentira)
    "downgrade",
    "jasper",
    "pv",
    "tcpdump",
    // F29 (1.0-149) — o vigia de snapshots SAIU daqui (a evidência do
    // dump de 3h50: o papel marcava fóssil o que o worker NUNCA ceifa —
    // o inotify-tools é depends= DURA da dose desde a F16.2 (o
    // inotifywait do grub-btrfsd); a lista daqui é a MESMA do worker
    // ou é mentira — a fonte única é a lei)
    "mesa-utils",
];

/// 1.0-122 F3 (L-6) — os residuais INSTALADOS (a saída do `pacman -Qq`
/// filtra a whitelist: quem sobrou é fóssil de era no chão). Puro — a
/// porta dos testes.
pub fn residuais_instalados(pacman_qq: &str) -> Vec<&'static str> {
    let instalados: std::collections::HashSet<&str> = pacman_qq
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    RESIDUAIS_ESPERADOS
        .iter()
        .filter(|r| instalados.contains(**r))
        .copied()
        .collect()
}

/// v176 — O PERCENT DO WPCTL (o chão do veredito do fio): o
/// `wpctl get-volume @DEFAULT_AUDIO_SINK@` responde 'Volume: 0.45' ou
/// 'Volume: 0.45 [MUTED]' — o parse casa o primeiro número (0..1.5 →
/// percent 0..150) e a marca do mudo; None honesto em qualquer falha.
/// Puro — a porta dos testes.
pub fn wpctl_volume(texto: &str) -> Option<(u8, bool)> {
    let mudo = texto.contains("[MUTED]");
    let vol = texto
        .split_whitespace()
        .find_map(|tok| tok.parse::<f64>().ok())?;
    Some(((vol.clamp(0.0, 1.5) * 100.0).round() as u8, mudo))
}

/// 1.0-122 F3 (L-1 espelho) — O RESUMO do censo polkit (a contagem de
/// .policy/.rules do read_dir + as AÇÕES da casa): o papel nomeia o
/// chão do polkit sem shell nenhum (a perícia de era usava glob zsh
/// desprotegido — aqui é fs::read_dir no chamador e este papel puro).
pub fn polkit_resumo(n_actions: usize, n_rules: usize, casa: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    out.push(format!(
        "polkit: {n_actions} action(s) .policy · {n_rules} rule(s) .rules no chão"
    ));
    if casa.is_empty() {
        // v176 — a frase precisa (a bancada do fechamento-175: a casa
        // NÃO tem .policy próprio — autoriza por REGRAS: o policykit.exec
        // dos motores (49-elite), o login1.* do sono/energia
        // (50-elite-power) e o GameMode.* (50-elite-gamemode); zero
        // .policy da casa é o desenho, não furo do rig)
        out.push("polkit: nenhuma action .policy da CASA (o desenho da casa fala por .rules — policykit.exec dos motores, login1.* do sono/energia e GameMode.*; zero .policy próprio)".into());
    } else {
        let lista = casa.join(" · ");
        out.push(format!("polkit: as actions da CASA — {lista}"));
    }
    out
}

pub fn conta_linhas(texto: &str) -> usize {
    texto.lines().filter(|l| !l.trim().is_empty()).count()
}

/// E150 — o modo ATUAL de cada output no wlr-randr (a marca "(current)"
/// da 0.5 — o mesmo parser de verdade do craft-display, agora no papel):
/// devolve (nome_do_output, "WxH@RATE") por tela viva.
/// 1.0-110 T6 — A CABEÇA INDENTADA (o falso-positivo "DP-1: tela
/// ausente no wlr-randr" do rig: o wlr-randr de família nova INDENTA
/// a cabeça de output — a linha `DP-1 "AOC" (connected)` chega com
/// espaços e o parser de era só via cabeça na COLUNA ZERO: nenhum
/// output era reconhecido, TODO mode caía fora da lista e o dump
/// mentia ausência); a cabeça é RECONHECIDA MESMO INDENTADA pelo
/// padrão de NOME (DP-1 · HDMI-A-1 · eDP-1 — letras, dígitos, hífen,
/// sufixo numérico; o modo WxH@RATE nunca casa).
/// E194 T2 — A GRAMÁTICA COMPLETA DO MODO ATUAL (o FALSO-POSITIVO
/// "tela ausente" com DP-1 ATIVO do dump 1.0-111: o wlr-randr VIVO
/// imprime o modo atual em TRÊS gramáticas — o token único
/// "WxH@RATE (current)", o par da lista de modos "WxH px, RATE Hz
/// (current)" e a linha "Current mode: WxH@RATE Hz" — o parser de
/// era só via a PRIMEIRA: toda tela ativa sumia do papel e o veredito
/// mentia "tela ausente no wlr-randr"): as TRÊS vestem o modo
/// COMPLETO com a taxa (a taxa NUNCA fica de fora do papel).
pub fn randr_modos_atuais(randr: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut atual = String::new();
    for linha in randr.lines() {
        // a CABEÇA vale INDENTADA ou NÃO (trim_start + padrão de nome:
        // o primeiro token da linha arrumada é um nome de output — o
        // token de modo `WxH@RATE` e os rótulos `Make:`/`Model:` NUNCA
        // casam o padrão)
        let arranjo = linha.trim_start();
        if let Some(nome) = arranjo.split_whitespace().next() {
            if e_cabeca_output(nome) {
                atual = nome.to_string();
                continue;
            }
        }
        // E194 T2 — o modo atual vive na linha da lista de modos com a
        // marca "(current)" OU na linha "Current mode:" da família
        // antiga (indentada ou não): as TRÊS gramáticas passam pelo
        // mesmo compositor de WxH + taxa
        let tem_current = linha.contains("(current)");
        let e_current_mode = arranjo.starts_with("Current mode:");
        if tem_current || e_current_mode {
            // a gramática do token único "WxH@RATE" vence na hora; as
            // outras (o par "px, Hz" e o token único da linha Current)
            // vestem o compositor de baixo
            let modo = linha
                .split_whitespace()
                .find(|t| modo_parece(t))
                .map(|t| t.to_string())
                .or_else(|| modo_da_linha(linha));
            if let Some(tok) = modo {
                if !atual.is_empty() {
                    out.push((atual.clone(), tok));
                }
            }
        }
    }
    out
}

/// o token é o lado WxH de um modo? (dígitos puros nos dois lados —
/// "1920x1080"; a taxa e os rótulos NUNCA casam)
fn wh_parece(t: &str) -> bool {
    let Some((w, h)) = t.split_once('x') else { return false };
    !w.is_empty()
        && !h.is_empty()
        && w.bytes().all(|b| b.is_ascii_digit())
        && h.bytes().all(|b| b.is_ascii_digit())
}

/// o token é a TAXA de um modo? (dígitos e ponto — "200.000000")
fn taxa_parece(t: &str) -> bool {
    !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

/// E194 T2 — O COMPOSITOR do modo completo de UMA linha do wlr-randr em
/// QUALQUER gramática viva: "WxH px, RATE Hz" (a lista de modos real),
/// "Current mode: WxH@RATE Hz" (o token único da família nova) e
/// "Current mode: WxH RATE Hz" (o legado de dois tokens) — devolve
/// "WxH@RATE" quando os DOIS lados existem na linha (a taxa NUNCA fica
/// de fora; os rótulos "px"/"Hz"/"(current)"/"mode:" são ruído comido).
fn modo_da_linha(linha: &str) -> Option<String> {
    let mut wh: Option<&str> = None;
    let mut rate: Option<&str> = None;
    for tok in linha.split(|c: char| c == ',' || c == '(' || c == ')' || c.is_whitespace()) {
        let tok = tok.trim();
        if tok.is_empty() || tok == "px" || tok == "Hz" {
            continue;
        }
        if let Some((w, r)) = tok.split_once('@') {
            if wh_parece(w) && taxa_parece(r) {
                return Some(tok.to_string());
            }
            continue;
        }
        if wh_parece(tok) {
            if wh.is_none() {
                wh = Some(tok);
            }
        } else if taxa_parece(tok) && rate.is_none() {
            rate = Some(tok);
        }
    }
    match (wh, rate) {
        (Some(w), Some(r)) => Some(format!("{w}@{r}")),
        _ => None,
    }
}

/// 1.0-110 T6 — o token é o NOME de uma cabeça de output? (o padrão
/// da casa: `DP-1` · `HDMI-A-1` · `eDP-1` — começa em LETRA, veste
/// letras/dígitos/hífen e TERMINA em hífen+número; o dois-pontos dos
/// rótulos `Make:`/`Current:` e o `x`/`@` dos modos descartam na porta)
fn e_cabeca_output(tok: &str) -> bool {
    let Some((nome, num)) = tok.rsplit_once('-') else { return false };
    if num.is_empty() || !num.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let mut chars = nome.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() => {}
        _ => return false,
    }
    !nome.is_empty()
        && nome
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// o token parece um modo? (WxH@RATE — os dígitos conferidos)
fn modo_parece(t: &str) -> bool {
    let Some((wh, r)) = t.split_once('@') else { return false };
    let Some((w, h)) = wh.split_once('x') else { return false };
    !w.is_empty()
        && !h.is_empty()
        && !r.is_empty()
        && w.bytes().all(|b| b.is_ascii_digit())
        && h.bytes().all(|b| b.is_ascii_digit())
}

/// E150 — os modos SALVOS do displays.conf (linha canônica
/// `NOME|mode:WxH@RATE|…` — o mesmo formato que o do_save escreve).
pub fn displays_conf_modos(conf: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for linha in conf.lines() {
        let t = linha.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let c: Vec<&str> = t.split('|').collect();
        if c.len() < 2 || c[0].is_empty() {
            continue;
        }
        let modo = c[1].strip_prefix("mode:").unwrap_or("-");
        out.push((c[0].to_string(), modo.to_string()));
    }
    out
}

/// E150 — O CASAMENTO DA PERSISTÊNCIA (o juízo do '60 Hz sempre volta'):
/// cada modo SALVO no displays.conf contra o VIVO do wlr-randr — CONFERE
/// (os Hz do dono de pé), DIVERGE (o apply/boot re-estabelece) ou
/// AUSENTE (tela desplugada / randr calado). Conf vazio = nada salvo.
pub fn veredito_display(conf: &str, randr: &str) -> Vec<String> {
    let salvos = displays_conf_modos(conf);
    if salvos.is_empty() {
        return vec![
            "persistência: displays.conf vazio/ausente (nada salvo — o EDID manda; o menu do craft-display guarda o primeiro arranjo)".into(),
        ];
    }
    let vivos = randr_modos_atuais(randr);
    let mut linhas = Vec::new();
    for (nome, salvo) in salvos {
        if salvo == "-" {
            linhas.push(format!(
                "  {nome}: conf DOENTE (mode:- no papel — o E108 do craft-display: o save novo cura)"
            ));
            continue;
        }
        match vivos.iter().find(|(n, _)| *n == nome) {
            Some((_, vivo)) if vivo == &salvo => linhas.push(format!(
                "  {nome}: CONFERE ({salvo} aplicado — os Hz escolhidos vivos no boot)"
            )),
            Some((_, vivo)) => linhas.push(format!(
                "  {nome}: DIVERGE (salvo {salvo} · vivo {vivo} — o apply-boot/E150 do daemon re-estabelece)"
            )),
            None => linhas.push(format!(
                "  {nome}: tela ausente no wlr-randr (desplugada ou randr calado — nomeado, não inventado)"
            )),
        }
    }
    linhas
}

/// E150 — o source padrão do pactl info (a ENTRADA de áudio da casa —
/// o papel tinha só a saída; o microfone importa na perícia).
pub fn pactl_default_source(texto: &str) -> Option<String> {
    texto
        .lines()
        .find(|l| l.starts_with("Default Source:"))
        .map(|l| l["Default Source:".len()..].trim().to_string())
}

/// Os tempos de bloqueio e suspensão; OFF_MIN legado é explicitamente
/// identificado como ignorado, nunca como um DPMS ativo.
pub fn idle_conf_tres(conf: &str) -> Vec<String> {
    let mut valores: [Option<&str>; 2] = [None, None];
    let mut off_min_legado = None;
    for linha in conf.lines() {
        for (i, chave) in ["LOCK_MIN", "SUSPEND_MIN"].iter().enumerate() {
            if let Some(v) = linha.trim().strip_prefix(&format!("{chave}=")) {
                valores[i] = Some(v.trim());
            }
        }
        if let Some(v) = linha.trim().strip_prefix("OFF_MIN=") {
            off_min_legado = Some(v.trim());
        }
    }
    let mut out = Vec::new();
    match valores[0] {
        Some("0") => out.push("  trava: NUNCA sozinha (LOCK_MIN=0 — o W-l manual manda)".to_string()),
        Some(l) => out.push(format!("  trava: LOCK_MIN={l} min de inatividade")),
        None => out.push("  trava: (LOCK_MIN ausente — a fábrica do daemon: 5)".to_string()),
    }
    if let Some(o) = off_min_legado {
        out.push(format!("  tela: OFF_MIN={o} ignorado (timer de apagar removido)"));
    }
    match valores[1] {
        Some("0") => out.push("  sono: SUSPEND_MIN=0 (desligado)".to_string()),
        Some(s) => out.push(format!("  sono: SUSPEND_MIN={s} de travado (a vigília E60)")),
        None => out.push("  sono: (SUSPEND_MIN ausente — a fábrica: 20)".to_string()),
    }
    out
}

/// E150 — os campos vivos do $XDG_RUNTIME_DIR (nome · tipo · dono): a
/// função PURA recebe a lista (nome, e_socket, e_dir) já colhida.
pub fn linhas_runtime_dir(entradas: &[(String, bool, bool)]) -> Vec<String> {
    entradas
        .iter()
        .map(|(nome, socket, dir)| {
            let tipo = if *socket {
                "socket"
            } else if *dir {
                "dir"
            } else {
                "arquivo"
            };
            format!("  {nome} · {tipo}")
        })
        .collect()
}

#[cfg(test)]
mod tests_profunda {
    use super::*;

    #[test]
    fn a_cpu_o_modelo_e_a_memoria_sao_lidos_do_papel() {
        let cpuinfo = "processor\t: 0\nvendor_id : AuthenticAMD\nmodel name\t: AMD Ryzen 7 5800X3D 8-Core Processor\nprocessor\t: 1\n";
        assert_eq!(
            cpu_model(cpuinfo).as_deref(),
            Some("AMD Ryzen 7 5800X3D 8-Core Processor")
        );
        assert!(cpu_model("nada").is_none());
        let mem = "MemTotal:       32783448 kB\nMemFree:         1234560 kB\nMemAvailable:   24567892 kB\n";
        let (tot, disp) = meminfo_gib(mem).unwrap();
        assert!((tot - 31.3).abs() < 0.2, "total: {tot}");
        assert!((disp - 23.4).abs() < 0.2, "disp: {disp}");
        assert!(meminfo_gib("lixo").is_none());
    }

    #[test]
    fn a_vram_da_amdgpu_e_o_cmdline_sao_mastigados() {
        assert_eq!(vram_mib("8589934592\n"), Some(8192));
        assert!(vram_mib("cat\n").is_none());
        let cmd = "elite-daemon\0session\0";
        assert_eq!(cmdline_junta(cmd), "elite-daemon session");
        assert_eq!(cmdline_junta("craft-bar\0-rs"), "craft-bar -rs");
    }

    #[test]
    fn o_cpu_e_rss_do_processo_pela_conta_do_stat() {
        // stat de mentira: comm com espaço (o rsplit(')') acerta);
        // utime=100 ticks, stime=100 ticks; uptime 100s, HZ 100 →
        // (100+100)/100/100*100 = 2% de CPU cumulativa
        // 1.0-94 — O CAMPO FALTANTE (a mentira tinha TRÊS zeros no
        // minflt..cmajflt — o utime comia o cmajflt e o stime o zero:
        // 100 ticks lidos, 2% nunca saía; o teste nasceu quebrado na
        // 1.0-93 e o CI nunca viu porque o Canal só COMPILA — a lição
        // de lei: o teste da conta confere a CONTA, campo por campo)
        let stat = "1234 (elite-daemon) S 1 1234 1234 0 -1 4194560 0 0 0 0 100 100 0 0 20 0 1 0";
        let status = "Name:\telite-daemon\nVmRSS:\t  10240 kB\n";
        let (cpu, rss) = proc_cpu_rss(stat, status, 100.0, 100.0);
        assert!((cpu - 2.0).abs() < 0.01, "cpu: {cpu}");
        assert!((rss - 10.0).abs() < 0.01, "rss: {rss}");
        // comm com parêntese dentro (o wine) — o rsplit ainda acerta
        // (idem 1.0-94: os QUATRO zeros do minflt..cmajflt, os 100 ticks)
        let stat2 = "99 (wine64-preload) R 1 99 99 0 -1 0 0 0 0 0 50 50 0 0 20 0 1 0";
        let (cpu2, _) = proc_cpu_rss(stat2, "VmRSS:\t1 kB\n", 100.0, 100.0);
        assert!((cpu2 - 1.0).abs() < 0.01, "cpu2: {cpu2}");
        // sem uptime: 0 honesto (nunca NaN)
        let (cpu3, _) = proc_cpu_rss(stat, "", 0.0, 100.0);
        assert_eq!(cpu3, 0.0);
    }

    #[test]
    fn o_nome_do_dono_vem_do_uid_do_sudo() {
        let passwd = "root:x:0:0:root:/root:/bin/bash\naurora:x:1000:1001::/home/aurora:/bin/zsh\n";
        assert_eq!(nome_do_uid(1000, passwd).as_deref(), Some("aurora"));
        assert_eq!(nome_do_uid(0, passwd).as_deref(), Some("root"));
        assert!(nome_do_uid(9999, passwd).is_none());
    }
}

#[cfg(test)]
mod tests_fase2 {
    use super::*;
    use elite_core::bus::{BusServer, Incoming};
    use elite_core::{BusMsg, WindowInfo};

    #[test]
    fn o_legado_da_fase_2_e_completo() {
        for l in ["craft-menu", "craft-player", "craft-drawer", "craft-power", "craft-audio-route", "craft-toplevel", "swayidle"] {
            assert!(e_legado(l), "{l} é legado da 2.0");
        }
        // a família nova NÃO é legado
        for viva in ["craft-pick", "craft-update", "elite-dose", "nwg-drawer", "hyprlock"] {
            assert!(!e_legado(viva), "{viva} é a casa viva");
        }
    }

    #[test]
    fn a_colheita_do_bus_contra_o_daemon_falso() {
        let dir = std::env::temp_dir().join(format!("dump-bus-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sock = dir.join("bus.sock");
        let (srv, rx) = BusServer::start(&sock).unwrap();
        // o daemon de mentira: boas-vindas completas + Ack
        std::thread::spawn(move || {
            for msg in rx {
                match msg {
                    Incoming::Hello { id, who } => {
                        assert!(who.starts_with("craft"));
                        srv.send_to(id, &BusMsg::Windows {
                            windows: vec![
                                WindowInfo { id: 1, app_id: "foot".into(), title: Some("foot".into()), focused: false, minimized: false, maximized: false, fullscreen: false, desk: None, on_current_workspace: None },
                                WindowInfo { id: 2, app_id: "brave-browser".into(), title: Some("Arch Wiki".into()), focused: true, minimized: false, maximized: false, fullscreen: false, desk: None, on_current_workspace: None },
                            ],
                        });
                        srv.send_to(id, &BusMsg::Workspace(elite_core::WorkspaceInfo {
                            current: 2, count: 4, label: None,
                        }));
                        srv.send_to(id, &BusMsg::Media(elite_core::MediaState {
                            active: true,
                            player_name: Some("org.mpris.MediaPlayer2.mpv".into()),
                            status: elite_core::MediaStatus::Playing,
                            title: "Stardew OST".into(),
                            artist: String::new(),
                            can_previous: true,
                            can_next: true,
                            can_play_pause: true,
                        }));
                        srv.send_to(id, &BusMsg::GameMode(elite_core::GameModeState {
                            active: true,
                            profile: elite_core::PowerProfile::Performance,
                        }));
                        srv.send_to(id, &BusMsg::Audio(elite_core::AudioState {
                            sink_volume: 40, sink_muted: false, source_muted: false, source_volume: 55,
                            sink_name: Some("Starship/Matisse".into()), analog_preferred: true,
                            sink_bluetooth: false, play_multi: false,
                        }));
                    }
                    Incoming::Req { cliente, req_id, .. } => {
                        srv.send_to(cliente, &BusMsg::Ack { id: req_id, ok: true });
                    }
                }
            }
        });
        let ColheitaBus::Vivo(c) = colhe_do_bus(&sock) else {
            panic!("o bus falso não respondeu")
        };
        assert_eq!(c.janelas, 2);
        assert_eq!(c.titulo.as_deref(), Some("Arch Wiki"));
        assert_eq!(c.mesa.as_ref().unwrap().current, 2);
        assert!(c.midia.as_ref().unwrap().status == elite_core::MediaStatus::Playing);
        assert!(c.jogo.as_ref().unwrap().active);
        assert_eq!(c.audio.as_ref().unwrap().sink_volume, 40);
        // o papel fala tudo em pt_BR
        let papel = linhas_bus(&c);
        let tudo = papel.join("\n");
        assert!(tudo.contains("2 janela(s)"));
        assert!(tudo.contains("mesa 2/4"));
        assert!(tudo.contains("tocando"));
        // F24 — o quadro novo fala o PERFIL BASE (o fóssil do nome do
        // jogo e o 3D_FULL_SCREEN saíram do contrato)
        assert!(tudo.contains("perfil base performance"));
        assert!(tudo.contains("Starship/Matisse"));
        // bus morto: RECUSADO honesto (o papel nomeia, nunca inventa)
        assert_eq!(
            colhe_do_bus(&dir.join("nao-existe.sock")),
            ColheitaBus::Recusado
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn o_papel_do_bus_vazio_e_honrado() {
        let c = BusColheita::default();
        let papel = linhas_bus(&c);
        assert!(papel[0].contains("0 janela(s)"));
        assert!(papel[1].contains("desktop puro"));
        assert!(papel.join("\n").contains("SEM ESTADO no fio"));
        assert!(papel.join("\n").contains("SEM ESTADO no fio"));
    }

    #[test]
    fn o_default_sink_do_pactl_e_cacado_na_linha_certa() {
        let papel = "Server String: /run/user/1000/pulse/native\nLibrary Protocol Version: 35\nDefault Sink: alsa_output.pci-0000_14_0.analog-stereo\nDefault Source: alsa_input.pci-0000_14_0.analog-stereo\n";
        assert_eq!(
            pactl_default_sink(papel).as_deref(),
            Some("alsa_output.pci-0000_14_0.analog-stereo")
        );
        assert!(pactl_default_sink("sem nada").is_none());
    }

    #[test]
    fn os_erros_conhecidos_do_boot_ganham_o_veredito_na_cara() {
        // 1.0-94 — o rig da 1.0-93: as linhas benignas do journal viravam
        // alarme mudo no papel curto; a perícia conhecida entra NA CARA
        assert!(anota_conhecido(
            "bluetoothd[891]: Refusing input device connect: No such file or directory (2)"
        )
        .unwrap()
            .contains("benigno"));
        assert!(anota_conhecido(
            "bluetoothd[891]: Refusing connection from ED:25:F0:0E:B7:A4: unknown device"
        )
        .is_some());
        assert!(anota_conhecido(
            "bluetoothd[891]: Fallback profile connection failed: Device or resource busy (16)"
        )
        .is_some());
        assert!(anota_conhecido(
            "wpa_supplicant[812]: nl80211: kernel reports: multicast RX registrations are not supported"
        )
        .is_some());
        assert!(anota_conhecido(
            "kernel: usbhid 3-4:1.4: couldn't find an input interrupt endpoint"
        )
        .is_some());
        assert!(anota_conhecido("kernel: virt/tdx: TDX not supported by the host platform").is_some());
        // o overdrive é a LEI da casa, não defeito
        assert!(anota_conhecido("amdgpu: Overdrive is enabled").unwrap().contains("esperado"));
        // linha desconhecida: None (segue crua — o papel não inventa)
        assert!(anota_conhecido("systemd[1]: Failed to start FancyService.service").is_none());
    }

    #[test]
    fn o_lavd_que_dorme_e_nomeado_nao_assustador() {
        // unit presente + kernel sem sched_ext = o lavd dorme por DESENHO
        assert!(linha_scx(false, true).unwrap().contains("DORME"));
        // kernel com sched_ext: nada a dizer (o lavd sobe)
        assert!(linha_scx(true, true).is_none());
        // unit ausente: o papel do serviço já nomeou
        assert!(linha_scx(false, false).is_none());
    }

    #[test]
    fn o_home_do_dono_e_resolvido_no_passwd() {
        // 1.0-94 — o dump do pkexec lê os papéis da SESSÃO de quem pediu
        let passwd = "root:x:0:0:root:/root:/bin/bash\naurora:x:1000:1000:Aurora:/home/aurora:/bin/zsh\n";
        assert_eq!(home_do_uid(1000, passwd).as_deref(), Some("/home/aurora"));
        assert_eq!(home_do_uid(0, passwd).as_deref(), Some("/root"));
        assert!(home_do_uid(999, passwd).is_none());
        // o nome segue na mesma gramática
        assert_eq!(nome_do_uid(1000, passwd).as_deref(), Some("aurora"));
    }
}

#[cfg(test)]
mod tests_e150_sistemico {
    use super::*;

    #[test]
    fn e150_o_free_m_e_parseado_nos_6_campos() {
        let papel = "               total        used        free      shared  buff/cache   available\n\
                     Mem:          15920        4510        9800         220        1610       10850\n\
                     Swap:          7679         200        7479\n";
        let (t, u, bc, a, st, su) = parse_free_m(papel).unwrap();
        assert_eq!((t, u, bc, a, st, su), (15920, 4510, 1610, 10850, 7679, 200));
        // sem Swap (rig sem zram): o zero honesto, a Mem segue
        let so_mem = "Mem: 100 10 80 1 9 90\n";
        let (t, _, _, _, st, _) = parse_free_m(so_mem).unwrap();
        assert_eq!(t, 100);
        assert_eq!(st, 0, "sem linha Swap o papel não inventa swap");
        // lixo: None
        assert!(parse_free_m("lixo total\n").is_none());
    }

    #[test]
    fn e150_o_zramctl_fala_os_campos_vivos() {
        let papel = "NAME       DISKSIZE   DATA  COMPR  TOTAL STREAMS MOUNTPOINT\n\
                     /dev/zram0     7.5G 120.4M  21.3M  32.5M      16 [SWAP]\n";
        let (disk, data, total) = zramctl_campos(papel).unwrap();
        assert_eq!((disk.as_str(), data.as_str(), total.as_str()), ("7.5G", "120.4M", "32.5M"));
        // sem zram montado (zramctl vazio): None honesto
        assert!(zramctl_campos("").is_none());
    }

    #[test]
    fn e150_o_ranking_rss_ordena_e_corta() {
        let v = vec![
            (1, "a".into(), 100u64),
            (2, "b".into(), 900u64),
            (3, "c".into(), 500u64),
        ];
        let top = rank_rss(v, 2);
        assert_eq!(top[0].0, 2, "o maior RSS primeiro");
        assert_eq!(top.len(), 2, "o corte de N");
        // empate: o pid menor na frente (estabilidade legível)
        let v2 = vec![(9, "x".into(), 50u64), (4, "y".into(), 50u64)];
        let top2 = rank_rss(v2, 5);
        assert_eq!(top2[0].0, 4);
    }

    #[test]
    fn e150_o_rss_do_status_e_o_vmrss() {
        let status = "Name: brave\nVmPeak: 1000 kB\nVmRSS: 24000 kB\n";
        assert_eq!(rss_kib_do_status(status), 24000);
        // zumbi/kernel thread: 0 (sem VmRSS)
        assert_eq!(rss_kib_do_status("Name: kworker\n"), 0);
    }

    #[test]
    fn e150_a_contagem_de_pacotas_conta_linhas_vivas() {
        assert_eq!(conta_linhas("a 1\nb 2\nc 3\n"), 3);
        assert_eq!(conta_linhas("\n\na\n\n"), 1);
        assert_eq!(conta_linhas(""), 0);
    }

    #[test]
    fn e150_os_modos_atuais_do_randr_pela_marca_current() {
        // o papel REAL do wlr-randr 0.5 (a marca da casa é "(current)",
        // isolada — a mesma gramática que o awk do craft-display casa)
        let randr = "DP-1 (AMD Radeon RX 7600 [DRM])\n  Physical: 530x300 mm\n  Enabled: yes\n  Modes:\n    1920x1080@60.000\n    1920x1080@200.000 (current) (preferred)\n  Position: 0,0\n  Transform: normal\n  Scale: 1.000000\n  Adaptive sync: enabled\n";
        let vivos = randr_modos_atuais(randr);
        assert_eq!(vivos.len(), 1);
        assert_eq!(vivos[0], ("DP-1".to_string(), "1920x1080@200.000".to_string()));
        // duas telas, uma sem modo atual: só a com marca entra
        let dois = "DP-1 (A)\n  Modes:\n    1920x1080@144.000 (current)\nHDMI-A-1 (B)\n  Modes:\n    1920x1080@60.000\n";
        assert_eq!(randr_modos_atuais(dois).len(), 1);
        // sem randr: vazio (a ausência é nomeada no main)
        assert!(randr_modos_atuais("").is_empty());
    }

    #[test]
    fn e194_a_gramatica_real_da_lista_de_modos_e_o_current_mode() {
        // E194 T2 — O FALSO-POSITIVO "tela ausente com DP-1 ATIVO" (a
        // evidência do dump 1.0-111): o wlr-randr VIVO imprime o modo
        // atual como "WxH px, RATE Hz (current)" na lista de modos E como
        // "Current mode:" — o parser de era só via o token "WxH@RATE" e
        // TODA tela ativa sumia do papel (o veredito mentia ausência)
        let real = "DP-1 \"AOC 24G42HE\" (connected)\n  Enabled: yes\n  Position: 0,0\n  Adaptive Sync: enabled\n  Modes:\n    1920x1080 px, 60.000000 Hz\n    1920x1080 px, 200.000000 Hz (current)\n";
        let vivos = randr_modos_atuais(real);
        assert_eq!(vivos.len(), 1, "a gramática REAL da lista casa o modo atual");
        assert_eq!(
            vivos[0],
            ("DP-1".to_string(), "1920x1080@200.000000".to_string())
        );
        // a família nova: o "Current mode:" em token ÚNICO WxH@RATE
        let nova = "DP-1 (A)\n  Current mode: 1920x1080@200.000000 Hz\n";
        let vivos = randr_modos_atuais(nova);
        assert_eq!(vivos.len(), 1, "o Current mode: em token único casa");
        assert_eq!(
            vivos[0],
            ("DP-1".to_string(), "1920x1080@200.000000".to_string())
        );
        // o legado de DOIS tokens: "Current mode: WxH RATE Hz" (sem px)
        let velha = "DP-1 (A)\n  Current mode: 1920x1080 200.000000 Hz\n";
        let vivos = randr_modos_atuais(velha);
        assert_eq!(vivos.len(), 1, "o Current mode: de dois tokens casa");
        assert_eq!(
            vivos[0],
            ("DP-1".to_string(), "1920x1080@200.000000".to_string())
        );
        // E150/E194 — o veredito da persistência CONFERE o salvo com o
        // vivo NA GRAMÁTICA REAL (o falso "tela ausente" morre no papel)
        let conf = "DP-1|mode:1920x1080@200.000000|pos:0,0|scale:1|transform:normal|adaptive:enabled\n";
        let v = veredito_display(conf, real);
        assert!(
            v.iter().any(|l| l.contains("CONFERE")),
            "o modo REAL aplicado confere: {v:?}"
        );
        // e o falso-positivo de NOME ("tela ausente") NÃO NASCE com a tela viva
        assert!(
            !v.iter().any(|l| l.contains("ausente")),
            "nenhuma 'tela ausente' com DP-1 ativo: {v:?}"
        );
    }

    #[test]
    fn t6_a_cabeca_de_output_indentada_e_reconhecida() {
        // A EVIDÊNCIA DO RIG DA 1.0-109: o falso-positivo "DP-1: tela
        // ausente no wlr-randr" — o wlr-randr de família nova INDENTA a
        // cabeça de output (a casa nova do upstream); o parser de era
        // só via cabeça na COLUNA ZERO e TODO output sumia do papel
        let indentado = "  DP-1 \"AOC 24G42HE\" (connected)\n    Physical: 530x300 mm\n    Modes:\n      1920x1080@144.003006 (current)\n      1920x1080@200.000\n";
        let vivos = randr_modos_atuais(indentado);
        assert_eq!(vivos.len(), 1, "a cabeça INDENTADA casa o output");
        assert_eq!(
            vivos[0],
            ("DP-1".to_string(), "1920x1080@144.003006".to_string())
        );
        // e o rótulo de campo NÃO é cabeça: o dois-pontos e o nome sem
        // o sufixo numérico descartam na porta (Make:/Model:/Current:)
        for rotulo in ["Make:", "Model:", "Current:", "Modes:", "Physical:"] {
            assert!(!e_cabeca_output(rotulo), "{rotulo} NUNCA é cabeça");
        }
        // o modo NUNCA é cabeça (o x e o @ descartam)
        assert!(!e_cabeca_output("1920x1080@144.003006"));
        // os nomes da família de sempre casam TODOS
        for nome in ["DP-1", "HDMI-A-1", "eDP-1", "Virtual-1", "HEADLESS-1"] {
            assert!(e_cabeca_output(nome), "{nome} é cabeça de output");
        }
    }

    #[test]
    fn t6_o_portal_inhibit_e_ruido_benigno_conhecido() {
        // a evidência do bars.log do rig: o app GTK pede o portal de
        // inibição de ocioso e o portal não serve — a app segue viva
        let linha = "swaync: Cannot get portal org.freedesktop.portal.Inhibit: GDBus.Error";
        let nota = anota_conhecido(linha);
        assert!(nota.is_some(), "o aviso do portal é benigno CONHECIDO");
        assert!(nota.unwrap().contains("benigno"));
        // e a linha sem perícia segue crua (None honesto)
        assert!(anota_conhecido("kernel: algo estranho aconteceu").is_none());
    }

    #[test]
    fn e150_o_veredito_da_persistencia_casa_salvo_com_vivo() {
        let conf = "# cabeça da casa\nDP-1|mode:1920x1080@200.000|pos:0,0|scale:1|transform:normal|adaptive:enabled\n";
        let conf_doente = "DP-2|mode:-|pos:0,0\n";
        let randr = "DP-1 (A)\n  Modes:\n    1920x1080@200.000 (current)\n";
        let v = veredito_display(conf, randr);
        assert!(v.iter().any(|l| l.contains("CONFERE")), "o Hz salvo aplicado: {v:?}");
        // divergiu (o 60 Hz do boot frio antes da re-aplicação)
        let randr_60 = "DP-1 (A)\n  Modes:\n    1920x1080@60.000 (current)\n";
        let v2 = veredito_display(conf, randr_60);
        assert!(v2.iter().any(|l| l.contains("DIVERGE")), "{v2:?}");
        // conf doente nomeado
        let v3 = veredito_display(conf_doente, randr);
        assert!(v3.iter().any(|l| l.contains("DOENTE")), "{v3:?}");
        // conf vazio
        assert!(veredito_display("", randr)[0].contains("vazio/ausente"));
    }

    #[test]
    fn v174_os_dois_tempos_ignorando_off_min_legado() {
        let conf = "LOCK_MIN=5\nOFF_MIN=10\nSUSPEND_MIN=20\n";
        let l = idle_conf_tres(conf);
        assert!(l.iter().any(|x| x.contains("LOCK_MIN=5")));
        assert!(l.iter().any(|x| x.contains("OFF_MIN=10") && x.contains("ignorado")));
        assert!(l.iter().any(|x| x.contains("SUSPEND_MIN=20")));
        // nunca sozinho
        let l3 = idle_conf_tres("LOCK_MIN=0\n");
        assert!(l3.iter().any(|x| x.contains("NUNCA")));
    }

    #[test]
    fn e150_o_source_padrao_do_pactl() {
        let info = "Server Name: PulseAudio (on PipeWire 1.0.0)\nDefault Sink: alsa_output.pci-0000_11_00.4.analog-stereo\nDefault Source: alsa_input.usb-Fifine_Microphone_0000\n";
        assert_eq!(
            pactl_default_source(info).as_deref(),
            Some("alsa_input.usb-Fifine_Microphone_0000")
        );
        assert!(pactl_default_source("sem nada").is_none());
    }

    #[test]
    fn e150_as_linhas_do_runtime_dir_dizem_o_tipo() {
        let l = linhas_runtime_dir(&[
            ("wayland-0".into(), true, false),
            ("pipewire-0".into(), true, false),
            ("dconf".into(), false, true),
            ("elite".into(), false, true),
        ]);
        assert!(l.iter().any(|x| x.contains("wayland-0 · socket")));
        assert!(l.iter().any(|x| x.contains("dconf · dir")));
    }
}

#[cfg(test)]
mod tests_f11_papel {
    use super::*;

    #[test]
    fn f11_o_bloqueio_estrito_dos_binarios_e_locks() {
        // A PROVA DO dump-129-profundo: avatar.png e wall-blur.png viravam
        // 1.600 linhas de IHDR/IDAT no meio do consolidado
        for nome in ["avatar.png", "wall-blur.png", "shot.jpg", "capa.jpeg", "x.webp", "i.ico", "d.bin", "clean.lock", "dock.log.bak-1", "Dock.PNG"] {
            assert!(!arquivo_de_papel(nome), "{nome} NÃO viaja no papel");
        }
        for nome in ["dock.log", "bar.log", "bars.log", "audio.log", "idle.conf", "portal-chooser.log", "display-applied"] {
            assert!(arquivo_de_papel(nome), "{nome} é papel");
        }
        assert!(!arquivo_de_papel(""), "vazio nunca");
    }

    #[test]
    fn f11_o_texto_e_validado_antes_de_despejar() {
        assert!(texto_valido(b""));
        assert!(texto_valido(b"elite-daemon: no ar\n\t tab\r\n"));
        // o NUL do binário
        assert!(!texto_valido(b"texto\0binario"));
        // os magic de imagem
        assert!(!texto_valido(b"\x89PNG\r\n\x1a\nIHDR"));
        assert!(!texto_valido(b"\xff\xd8\xff\xe0JFIF"));
        assert!(!texto_valido(b"GIF89a"));
        assert!(!texto_valido(b"RIFF\x00\x00WEBP"));
        assert!(!texto_valido(b"BM\x00\x00"));
        // a chuva de controles (um binário sem magic conhecido)
        let controle = [0x01u8; 64];
        assert!(!texto_valido(&controle));
        // texto com acentuação UTF-8 é texto
        assert!(texto_valido("elite-daemon: sessão — não
".as_bytes()));
    }

    #[test]
    fn f11_a_janela_recente_e_as_ultimas_120_linhas() {
        let texto: String = (1..=300).map(|i| format!("linha {i}\n")).collect();
        let cauda = ultimas_linhas(&texto, JANELA_LOG);
        assert_eq!(cauda.len(), 120);
        assert_eq!(cauda.first(), Some(&"linha 181"));
        assert_eq!(cauda.last(), Some(&"linha 300"));
        // curto: inteiro
        let curto = "a\nb\nc\n";
        assert_eq!(ultimas_linhas(curto, JANELA_LOG).len(), 3);
        assert!(ultimas_linhas("", JANELA_LOG).is_empty());
    }
}

// ── F23 (1.0-143) — os testes do juízo semântico contra o labwc ────────────
#[cfg(test)]
mod tests_f23 {
    use super::*;

    #[test]
    fn f23_o_rc_de_era_e_recusado_pelo_labwc() {
        // as ações do Openbox que o labwc NÃO fala (a blacklist gêmea
        // da poda F22-b) + o contexto 'Desktop' de era — o papel NUNCA
        // mais diz VÁLIDO pro arquivo que o labwc recusa na cara
        let rc_era = r#"<labwc_config>
  <keyboard>
    <keybind key="W-Left">
      <action name="DesktopLeft" />
    </keybind>
    <keybind key="A-Left">
      <action name="DirectionalFocus" direction="left" />
    </keybind>
    <keybind key="W-Right">
      <action name="MoveRelative" x="10" y="0" />
    </keybind>
  </keyboard>
  <mouse>
    <context name="Desktop">
      <mousebind button="Left" action="Press">
        <action name="Focus" />
      </mousebind>
    </context>
  </mouse>
</labwc_config>"#;
        let achados = erros_semanticos_labwc(rc_era);
        assert!(achados.contains(&"action:DesktopLeft".to_string()), "{achados:?}");
        assert!(achados.contains(&"action:DirectionalFocus".to_string()), "{achados:?}");
        assert!(achados.contains(&"action:MoveRelative".to_string()), "{achados:?}");
        assert!(achados.contains(&"context:Desktop".to_string()), "{achados:?}");
        // dedup: o mesmo nome repetido fala UMA vez
        let repetido = r#"<a><action name="MoveRelative" x="1"/><action name="MoveRelative" x="2"/></a>"#;
        let achados = erros_semanticos_labwc(repetido);
        assert_eq!(achados, vec!["action:MoveRelative".to_string()]);
    }

    #[test]
    fn f23_o_rc_falavel_passa_limpo_pelo_juizo_semantico() {
        // a gramática do labwc de verdade: GoToDesktop/Execute/Root —
        // o juiz semântico não acusa NADA (ação FORA da blacklist é
        // intocada e VÁLIDA de sempre; a sintaxe segue do juiz de era)
        let rc_bom = r#"<labwc_config>
  <keyboard>
    <keybind key="W-1">
      <action name="GoToDesktop" to="1" />
    </keybind>
    <keybind key="W-t">
      <action name="Execute" command="foot" />
    </keybind>
  </keyboard>
  <mouse>
    <context name="Root">
      <mousebind button="Left" action="Press">
        <action name="Focus" />
      </mousebind>
    </context>
  </mouse>
</labwc_config>"#;
        assert!(erros_semanticos_labwc(rc_bom).is_empty());
        // o vazio e o quase-vazio seguem limpos
        assert!(erros_semanticos_labwc("").is_empty());
        assert!(erros_semanticos_labwc("<labwc_config />").is_empty());
    }

    #[test]
    fn f23_as_aspas_simples_sao_toleradas_no_atributo() {
        // o rc de migtação pode trazer aspas simples — o juiz lê IGUAL
        let rc = "<a><action name='ToggleDock' /></a>";
        assert_eq!(erros_semanticos_labwc(rc), vec!["action:ToggleDock".to_string()]);
    }

    #[test]
    fn f29_o_moveto_de_acento_nao_inteiro_e_reu_silencioso() {
        // a regressão da 1.0-148: o labwc ACEITA o MoveTo x="center"
        // (nenhum 'Invalid action' no journal) e o parse vira 0,0 — a
        // regra "válida" MOVE a janela para o canto; o juiz nomeia
        let f28 = r#"<labwc_config><windowRules>
<windowRule identifier="gparted"><action name="MoveTo" x="center" y="center" /></windowRule>
</windowRules></labwc_config>"#;
        assert_eq!(
            erros_semanticos_labwc(f28),
            vec!["move-to:acentos".to_string()],
            "o acento não-inteiro é o fóssil silencioso"
        );
        // a gramática de verdade (F29): INTEIROS EM PIXELS — limpa
        let f29 = r#"<labwc_config><windowRules>
<windowRule identifier="gparted"><action name="MoveTo" x="520" y="320" /></windowRule>
</windowRules></labwc_config>"#;
        assert!(erros_semanticos_labwc(f29).is_empty(), "pixels inteiros vestem");
        // um acento só ruim já basta (o x="center" sozinho também vira 0)
        let so_x = r#"<a><action name="MoveTo" x="center" /></a>"#;
        assert_eq!(
            erros_semanticos_labwc(so_x),
            vec!["move-to:acentos".to_string()]
        );
        // aspas simples toleradas no acento ruim também
        let simples = "<a><action name='MoveTo' x='center' y='center' /></a>";
        assert_eq!(
            erros_semanticos_labwc(simples),
            vec!["move-to:acentos".to_string()]
        );
    }

    #[test]
    fn f31_o_cabecalho_que_documenta_o_fossil_nao_veste_o_reu() {
        // A CURA DO FALSO POSITIVO (a promessa do dump-150: "craft-dump
        // valida rc.xml com status VÁLIDO" — o cabeçalho v1.9 do mestre
        // NARRA o MoveTo x=center de era dentro de COMENTÁRIO para o
        // dono entender a história; o juiz de era lia o comentário
        // como TAG e o papel LIMPO dizia 'SEMÂNTICA INVÁLIDA'):
        // documentar NÃO é vestir — o veredito mora nas TAGS vivas
        let mestre = concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<!--\n",
            "  v1.9 (F29): o fóssil MoveTo x=\"center\" morreu.\n",
            "  v1.8 (F28 · 1.0-148): <action name=\"MoveTo\" x=\"center\" y=\"center\" />\n",
            "  (labwc-config(5): o MoveTo aceita \"center\" como alias).\n",
            "-->\n",
            "<labwc_config><windowRules>\n",
            "<windowRule identifier=\"foot\"><action name=\"MoveTo\" x=\"520\" y=\"320\" /></windowRule>\n",
            "</windowRules></labwc_config>\n",
        );
        assert!(
            erros_semanticos_labwc(mestre).is_empty(),
            "o cabeçalho que DOCUMENTA o fóssil é HISTÓRIA, não ação — o papel limpo é VÁLIDO"
        );
        // a MESMA ação FORA do comentário segue réu (a cura não cega o
        // juiz: o fóssil vivo morre do mesmo jeito)
        let com_fossil_vivo = concat!(
            "<!--\n",
            "  <action name=\"MoveTo\" x=\"center\" y=\"center\" />\n",
            "-->\n",
            "<labwc_config><windowRules>\n",
            "<windowRule identifier=\"x\"><action name=\"MoveTo\" x=\"center\" y=\"center\" /></windowRule>\n",
            "</windowRules></labwc_config>\n",
        );
        assert_eq!(
            erros_semanticos_labwc(com_fossil_vivo),
            vec!["move-to:acentos".to_string()],
            "a ação VIVA morre — o comentário não era o esconderijo, era o documento"
        );
        // comentário aberto sem fecho: o juiz cala (o xml_bem_formado
        // de sempre é o juiz do papel doente)
        let aberto = "<!-- sem fecho\n<labwc_config></labwc_config>";
        assert!(erros_semanticos_labwc(aberto).is_empty());
        // vários comentários no meio do papel: só as vivas contam
        let varios = "<!-- a --><a><!-- b --><action name='ToggleDock' /><!-- c --></a>";
        assert_eq!(
            erros_semanticos_labwc(varios),
            vec!["action:ToggleDock".to_string()],
            "o ToggleDock VIVO morre com os comentários em volta"
        );
    }
}

#[cfg(test)]
mod tests_run_dolar {
    use super::run_dolar_suspeito;

    #[test]
    fn v1705_o_dolar_cru_do_run_e_nomeado_com_a_coluna_do_valor() {
        // a regra REAL do dump 1.0-170.4 (a cura v170.5 vestiu $$ — o
        // réu aqui é a FORMA CRU de era, exatamente a linha 88 de antes)
        let de_era = r#"ACTION=="add", SUBSYSTEM=="input", RUN{program}+="/bin/sh -c 'for h in /sys%p/../../hidraw/hidraw*; do if [ -e \"$h\" ]; then udevadm test-builtin uaccess \"$h\"; fi; done'"
"#;
        let a = run_dolar_suspeito(de_era);
        assert_eq!(a.len(), 1, "o dollar-h cru é réu: {a:?}");
        let (linha, col, tok) = a[0].clone();
        assert_eq!(linha, 1, "a regra é a ÚNICA linha do conteúdo");
        assert_eq!(tok, "$h");
        // char 63 do udevd = o $ DENTRO do valor na contagem 1-based
        // (a coluna do papel fala a MESMA língua do journal)
        assert_eq!(col, 63, "a coluna 1-based dentro do valor casa o journal (char 63)");
    }

    #[test]
    fn v1705_as_fugas_e_substituicoes_validas_nao_denunciam() {
        // a cura v170.5 (o $$h escapado) é LIMPA
        let curada = r#"ACTION=="add", RUN{program}+="/bin/sh -c 'for h in /sys%p/../../hidraw/hidraw*; do if [ -e \"$$h\" ]; then udevadm test-builtin uaccess \"$$h\"; fi; done'"
"#;
        assert!(run_dolar_suspeito(curada).is_empty(), "o $$ escapado é válido");
        // as substituições conhecidas idem
        let conhecida = r#"RUN{program}+="/bin/sh -c 'echo $devnode $major $minor $kernel'"
"#;
        assert!(run_dolar_suspeito(conhecida).is_empty(), "as substituições do udev não são réu");
        // comentário e linha sem RUN: fora
        let ruido = r#"# RUN{program}+="$h"
ENV{X}="$h"
"#;
        assert!(run_dolar_suspeito(ruido).is_empty(), "comentário e linha sem RUN não julgam");
    }
}

#[cfg(test)]
mod tests_v1706_crashes {
    use super::{crash_resumo, data_de_dias_epoca, dias_atras_data, pids_da_lista};

    #[test]
    fn v1706_a_data_civil_fala_o_gregoriano() {
        // a matemática pura: a época é 1970-01-01, a virada de 2024 é o
        // dia 19723 (54 anos com os bissextos — o teste prova o algoritmo)
        assert_eq!(data_de_dias_epoca(0), "1970-01-01");
        assert_eq!(data_de_dias_epoca(1), "1970-01-02");
        assert_eq!(data_de_dias_epoca(364), "1970-12-31");
        assert_eq!(data_de_dias_epoca(365), "1971-01-01");
        assert_eq!(data_de_dias_epoca(19_723), "2024-01-01");
        assert_eq!(data_de_dias_epoca(19_722), "2023-12-31");
        // o bissexto do século: 2024-02-29 = 19723 + 59
        assert_eq!(data_de_dias_epoca(19_782), "2024-02-29");
        // a janela rolante: 7 dias atrás é a data pura menos 7 (o
        // --since do coredumpctl da seção de crashes)
        let hoje = dias_atras_data(0);
        let sete = dias_atras_data(7);
        assert!(sete < hoje, "a janela de 7 dias é anterior à de hoje: {sete} < {hoje}");
        assert_eq!(sete.len(), 10, "o formato é YYYY-MM-DD");
    }

    #[test]
    fn v1706_os_pids_da_lista_core_dumpctl_nascem_da_linha() {
        // a lista REAL do coredumpctl (com tz e sem tz — as duas formas
        // que o systemd fala): o primeiro puro da linha é o PID
        let com_tz = "Time                         PID  UID   GID SIG Corefile  Exe\n\
                      ter 2026-12-22 19:32:40 -03  24189 1000  1000  11 present /usr/lib/firefox/firefox\n\
                      ter 2026-12-22 21:19:29 -03  31202 1000  1000  11 present /usr/bin/hydra\n";
        assert_eq!(pids_da_lista(com_tz), vec![24_189, 31_202]);
        let sem_tz = "seg 2026-12-21 10:00:00  771 1000 1000 6 present /usr/bin/hydra\n";
        assert_eq!(pids_da_lista(sem_tz), vec![771]);
        let vazia = "Time                         PID  UID   GID SIG Corefile  Exe\n";
        assert!(pids_da_lista(vazia).is_empty(), "o cabeçalho não tem puro nenhum antes do PID... (o PID é a coluna — o cabeçalho não é linha de crash)");
    }

    #[test]
    fn v1706_o_resumo_do_crash_e_enxuto_e_nomeia_o_topo_da_pilha() {
        let info = "\
           PID: 24189 (firefox)\n\
           UID: 1000 (aurora)\n\
        Signal: 11 (SEGV)\n\
     Timestamp: ter 2026-12-22 19:32:40 -03 (5 minutes ago)\n\
  Command Line: /usr/lib/firefox/firefox -contentproc\n\
    Executable: /usr/lib/firefox/firefox\n\
 Control Group: /user.slice/user-1000.slice\n\
        Warning: Coredump truncated to 512M\n\
     Stack Trace of Thread 24189 (Web Content):\n\
         #0  0x00007f2c1a2b3c4d n/a (libxul.so + 0x1234ab)\n\
         #1  0x00007f2c1a2b3c5e n/a (libxul.so + 0x1234cd)\n\
         #2  0x00007f2c1a2b3c6f n/a (libc.so.6 + 0x9abcd)\n\
         #3  0x00007f2c1a2b3c7a n/a (libxul.so + 0x1234ef)\n\
         #4  0x00007f2c1a2b3c8b n/a (n/a)\n\
ELF section(s):\n\
";
        let r = crash_resumo(info);
        // o papel do dump: Signal + Command Line + Executable + 3 frames
        assert!(r.iter().any(|l| l.starts_with("Signal: 11 (SEGV)")), "o sinal nomeia o crash: {r:?}");
        assert!(r.iter().any(|l| l.starts_with("Executable: /usr/lib/firefox/firefox")));
        assert!(r.iter().any(|l| l.starts_with("Command Line:")));
        let frames: Vec<&String> = r.iter().filter(|l| l.starts_with('#')).collect();
        assert_eq!(frames.len(), 3, "os TRÊS frames do topo bastam — o coredump inteiro nunca entra: {r:?}");
        assert!(frames[0].contains("libxul.so"), "o módulo do topo da pilha é o réu nomeado");
        // o teto do resumo (7 linhas) — o papel da dose não estoura
        assert!(r.len() <= 7, "o teto vale: {}", r.len());
    }
}
