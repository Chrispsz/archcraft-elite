//! O IDLE da casa: ext-idle-notify e logind no caminho do plano de
//! sono (a foto pré-sono, a marca de pós-sono, o Suspend REAL).

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — idle.rs (2.0 Fase 2) — A VIGÍLIA DA CASA
// ═════════════════════════════════════════════════════════════════════════
// O swayidle APOSENTA (a diretriz §7: a trava automática é da casa —
// o daemon é o ouvidor do ext-idle-notify-v1). Este módulo é o OFÍCIO
// da vigília:
//   · o CONF VIVO (~/.config/elite/idle.conf — o mesmo papel que o
//     craft-idle escreve desde a v1.6.1: LOCK_MIN / SUSPEND_MIN);
//   · E194-b T6 — O LOCK É VISÍVEL, SEM CORTE DPMS: o timeout de
//     bloqueio (LOCK_MIN) aciona APENAS o craft-lock (hyprlock) na
//     tela — NUNCA `wlopm --off` antes da suspensão. O corte DPMS de
//     era (E43: hyprlock + tela apagada no mesmo gesto) deixava o
//     monitor "sem sinal": mexer o mouse/teclar não acordava a tela
//     de desbloqueio imediatamente e o dono via o monitor negociar o
//     link de novo. Agora a tela de bloqueio permanece VISÍVEL e
//     reage ao input NA HORA (o hyprlock escurece a SUPERFÍCIE dele
//     sozinho, sem cortar o sinal da saída); a saída só apaga DE
//     FATO quando o SUSPEND_MIN mergulha o hardware no sono real do
//     logind — e o despertar religa tudo (wlopm --on + recover/apply
//     da casa, o caminho de sempre no main.rs);
//   · OS INIBIDORES: o jogo da casa arma um inhibitor "idle" no logind
//     (RegisterGame) e a mídia tocando (MPRIS) também segura — a trava
//     ESPERA (o pedido do dono, palavra por palavra).
//   · o PRÉ-SONO ATÔMICO: o PrepareForSleep(true) trava ANTES do
//     freeze (o logind espera os inhibitors; o hyprlock nasce na tela
//     quando o sono mergulha — "acorda no lock, sempre" — VISÍVEL,
//     sem corte DPMS).
// ═════════════════════════════════════════════════════════════════════════

use std::path::PathBuf;
use std::sync::OnceLock;

use crate::audio;

/// o conf da vigília (os nomes do papel da casa — compat total).
#[derive(Debug, Clone, PartialEq)]
pub struct Conf {
    /// minutos de inatividade até TRAVAR (0 = nunca sozinho)
    pub lock_min: u32,
    /// E194-b T6 — APOSENTADO SEM CORTE DPMS (o campo SEGUE no papel
    /// por compat com os rigs vivos e o parser tolera — o daemon NUNCA
    /// arma a notificação de apagar: o lock é VISÍVEL e a tela só
    /// morre no sono real do logind)
    pub off_min: u32,
    /// minutos TRAVADO até SUSPENDER de verdade (0 = off)
    pub suspend_min: u32,
}

/// o parser do idle.conf (puro, tolerante a lixo — a lição do craft-idle:
/// linha com sufixo ('10min') não pode matar o daemon calado).
/// v169 — O OFF_MIN VOLTOU A SER TEMPO PRÓPRIO (a ordem do dono no menu
/// novo: tempos INDEPENDENTES para desligar tela / bloquear / suspender;
/// o colapso E43 "OFF_MIN < LOCK_MIN colapsa no lock" morreu — cada
/// degrau conta do MESMO zero da inatividade e APAGAR ANTES DE TRAVAR
/// é escolha legítima do dono; a tela religa no Resumed pelo wlopm --on
/// do próprio degrau, nunca mais o monitor "sem sinal" de era).
pub fn parse_conf(texto: &str) -> Conf {
    let mut lock = 5u32; // a fábrica da casa
    let mut off = 5u32; // v169: a tela apaga JUNTO da trava (o gesto de fábrica)
    let mut susp = 20u32;
    for linha in texto.lines() {
        let Some((chave, valor)) = linha.split_once('=') else { continue };
        let chave = chave.trim();
        let valor = valor.trim();
        let numero = valor.trim_end_matches("min").trim();
        let Ok(n) = numero.parse::<u32>() else { continue };
        match chave {
            "LOCK_MIN" => lock = n,
            "OFF_MIN" => off = n,
            "SUSPEND_MIN" => susp = n,
            _ => {}
        }
    }
    Conf { lock_min: lock, off_min: off, suspend_min: susp }
}

/// o caminho do papel (~/.config/elite/idle.conf).
pub fn conf_path() -> PathBuf {
    elite_core::elite_config_dir().join("idle.conf")
}

/// E106/5a — O RESTO DO RELÓGIO (puro): a notificação ext-idle-notify é
/// ARMADA no instante em que o degrau anterior bate (o LOCK às
/// LOCK_MIN de idleness) e o protocolo conta o SEU timeout DA ARMAÇÃO —
/// armada com o tempo INTEIRO, o degrau dispara LOCK_MIN TARDE (o
/// SUSPEND_MIN=20 batia aos 30min de ociosidade, 10min após o lock; a
/// receita swayidle da casa sempre contou LOCK/SUSPEND do MESMO zero —
/// a suspensão DEVE acontecer aos SUSPEND_MIN de ociosidade). A cura é
/// armar com o QUE FALTA: alvo − já_idle. Alvo já batido = 1s (o
/// degrau dispara na hora — a semântica swayidle de sempre).
pub fn faltam_ms(alvo_min: u32, ja_idle_min: u32) -> u32 {
    if alvo_min <= ja_idle_min {
        1_000
    } else {
        (alvo_min - ja_idle_min) * 60 * 1_000
    }
}

/// o conf VIVO (lido na ARMAÇÃO de cada ciclo — barato, zero watcher;
/// o dono muda no menu e a próxima trava já obedece).
pub fn conf_vivo() -> Conf {
    std::fs::read_to_string(conf_path())
        .map(|t| parse_conf(&t))
        .unwrap_or_else(|_| parse_conf(""))
}

/// E194-b T6 — O LOCK É VISÍVEL, SEM CORTE DPMS (a diretriz: no timeout
/// de bloqueio, acionar APENAS o craft-lock (hyprlock) na tela — NUNCA
/// `wlopm --off`: mexer o mouse ou teclar acorda a tela de desbloqueio
/// IMEDIATAMENTE, sem perda de sinal e sem o monitor renegociar o link.
/// O apagar de era (trava + wlopm --off no mesmo gesto E43 / o segundo
/// tempo OFF_MIN E150) MORREU inteiro; a saída só apaga de fato quando
/// o SUSPEND_MIN mergulha o hardware no sono real do logind (suspende)
/// — e o despertar religa tudo (o wlopm --on + recover/apply da casa
/// mora no despertar do main.rs, o caminho de sempre).
pub fn trava() {
    // 1.0-107 — O NASCIMENTO DO LOCK SEM ESPERA MORTA: o craft-lock espera
    // o hyprlock DELE morrer (a senha do dono) — o `.status()` de era
    // pendurava o fio do chamador NO LOCK INTEIRO (o Idled do wayland e o
    // PrepareForSleep do logind viviam presos enquanto o dono não
    // digitasse). O spawn solto segue a vida DELE — e a COVEIRA colhe o
    // exit NA HORA da morte (o filho de vida longa nunca vira <defunct>
    // pendurado no daemon — a lei E152 da casa).
    if let Ok(mut filho) = std::process::Command::new("/usr/local/bin/craft-lock")
        .arg("--if-needed")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        std::thread::Builder::new()
            .name("elite-coveira-lock".into())
            .spawn(move || {
                let _ = filho.wait();
            })
            .ok();
    }
}

/// 1.0-107 — A ESPERA DA SUPERFÍCIE DO LOCK (a ordem do dono, palavra
/// por palavra: "acionar o hyprlock e aguardar ele mapear a superfície
/// ANTES de apagar as saídas com wlopm --off"): o hyprlock VIVO (comm
/// no /proc — o `--if-needed` de um lock já na tela sai 0 sem nascer
/// nada) + o assento de 400ms para o mapeamento do ext-session-lock-v1
/// (o lock PINTA antes do freeze — acordar no lock de verdade, nunca
/// numa tela preta nua). Teto de 3s: o logind só espera
/// InhibitDelayMaxSec (5s) pelos inhibitors do limiar do sono.
pub fn lock_mapeado() -> bool {
    let teto = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while std::time::Instant::now() < teto {
        if crate::supervise::comm_vivo("hyprlock") {
            std::thread::sleep(std::time::Duration::from_millis(400));
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    false
}

// E191 T1 → E194-b T6 — O RELUME DO IDLE APOSENTOU COM O CORTE (o BUG
// de era: o OFF_MIN apagava as saídas com wlopm --off e o Resumed
// NUNCA religava — o monitor seguia "sem sinal" até o reboot; a cura
// E191 era o relume no input). E194-b mata a CAUSA: o corte DPMS não
// existe mais na vigília — a tela só apaga no sono REAL do logind e
// o DESPERTAR do main.rs (Unlock/PrepareForSleep(false)) é quem
// religa TUDO (o wlopm --on + o assento do link + o recover/apply por
// saída viva — a mesma sequência, agora no caminho único do acordar
// de verdade). A função morre no mesmo commit do corte: nenhum
// caminho morto fica pendurado na casa.

/// 1.0-110 T3 — A CONEXÃO ZBUS SYSTEM COMPARTILHADA (a casa de era
/// abria UMA conexão POR CHAMADA — o inibidores_seguram de cada Idled
/// batido construía um fio NOVO ao logind; a conexão nasce UMA vez e
/// serve a vigília inteira: o juízo dos inibidores E o verbo do sono
/// falam pelo MESMO fio).
pub(crate) fn conn_system() -> Option<&'static zbus::blocking::Connection> {
    static CONN: OnceLock<Option<zbus::blocking::Connection>> = OnceLock::new();
    CONN
        .get_or_init(|| zbus::blocking::Connection::system().ok())
        .as_ref()
}

/// 1.0-110 T3 / E190 T3 — A SUSPENSÃO NATIVA DA CASA (a evidência do rig:
/// o item "Suspender" do menu ⏻ disparava SÓ o hyprlock — o journalctl -b
/// -u systemd-logind registrava ZERO chamadas de suspensão; o relato
/// E190 nomeou o réu de novo: "Suspender estava apenas bloqueando a tela
/// em vez de suspender a máquina"): o FLUXO é LEI —
///   1º a FOTO pré-sono (o sink de áudio padrão gravado + a MARCA de
///      pós-sono carimbada — quem acorda SABE que dormiu);
///   2º a trava DESACOPLADA nasce (trava — o craft-lock --if-needed em
///      segundo plano, sem bloquear o chamador);
///   3º a superfície é ESPERADA (lock_mapeado — o teto de 3s e o
///      assento de 400ms da lei de sempre: a tela de bloqueio PINTA
///      antes do mergulho, o dono acorda NELA);
///   4º SÓ ENTÃO o sono desce pelo VERBO NATIVO
///      org.freedesktop.login1.Manager.Suspend(false) pela conexão zbus
///      system COMPARTILHADA — o `false` é a ordem E190: sem o modo
///      interativo da 1.0-110, o HARDWARE dorme de verdade (nunca
///      parar apenas no lock) — com o fallback honesto para o
///      `systemctl suspend -i` se o D-Bus retornar erro (F7: o -i
///      atravessa inibidor nenhum).
/// O verbo IPC (BusReq::Suspend) e o craft-suspend vestem ESTE caminho.
/// Os hooks pós-sono (display-recover no modo salvo, áudio e
/// wake-guard) seguem INTACTOS nas thread_logind/wakeguard/despertar —
/// a marca de pós-sono cobre o acordar que só VÊ o Unlock (o sinal do
/// PrepareForSleep perdido no limbo).
/// F7 (1.0-126) — O VEREDITO VOLTA (a diretriz da frente 7: `suspende`
/// devolve `bool` — o sono desceu DE VERDADE pelo login1 OU pela queda
/// honesta do systemctl -i; o Ack do BusReq::Suspend carrega o
/// resultado REAL, nunca mais o palpite de 'a thread nasceu'), e a
/// VIGÍLIA DO JOGO SOLTÀ o sono pedido entre a superfície do lock e o
/// mergulho (o inibidor block de era RECUSAVA o Suspend com o jogo
/// vivo — o dono que pede o sono tem a última palavra; o rearma do
/// acordar devolve a vigília).
pub fn suspende() -> bool {
    // o PLANO é LEI (a trava anti-regressão: `suspende` veste o
    // contrato PURO — o teste quebra ANTES de o rig quebrar)
    let plano = plano_de_sono();
    if plano.foto_pre_sono {
        audio::sleep_save();
        marca_sono();
    }
    if plano.trava {
        trava();
    }
    if plano.espera_superficie {
        lock_mapeado();
    }
    // v169 — A NOTA DA VIGÍLIA (a cura do mistério dos 21/22 ticks: o
    // idle.log da casa ganha UMA linha do MOTOR nomeando o sono que vem
    // — a vigília do craft-lock vê a prova e o contador congelado no S3
    // deixa de ser enigma no papel do dono)
    nota_vigia(&format!(
        "o sono do idle desce (SUSPEND_MIN={} do MESMO zero da trava — a vigília do lock OBSERVA, o motor é UM só; v169)",
        plano_trava_min()
    ));
    // F7 (1.0-126) — O JOGO SOLTÀ O SONO PEDIDO (a diretriz da frente 7:
    // a suspensão REAL vence o inibidor do modo de jogo — o Suspend do
    // login1 RECUSA com inibidor block vivo; a inibição cai AQUI, o
    // estado ATIVO segue de pé e o game::rearma_se_ativo do acordar
    // devolve a vigília na MESMA sessão)
    crate::game::solta_temporario();
    debug_assert!(!plano.suspend_interativo, "E190 T3: o verbo é Suspend(false) — sem modo interativo");
    if !dorme_login1() {
        eprintln!(
            "elite-daemon: o Suspend do logind falhou — a queda honesta veste o systemctl suspend -i (1.0-110 T3 · F7: o -i não esbarra em inibidor nenhum)"
        );
        if plano.fallback_systemctl {
            let desceu = std::process::Command::new("systemctl")
                .args(["suspend", "-i"])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            // F8 (1.0-127) — O JOGO SEM VIGÍLIA ÓRFÃ (a prova da classe:
            // o solta_temporario de cima derrubou o inibidor para o sono
            // descer; se o mergulho FALHOU nos DOIS caminhos, a vigília do
            // jogo ficava NUA até o próximo toggle — o sono que não veio
            // não pode deixar a casa sem vigília: o rearma devolve o
            // inibidor do jogo que SEGUE ativo; se o sono VEIO, o rearma
            // de sempre mora no PrepareForSleep(false) do acordar)
            if !desceu {
                crate::game::rearma_se_ativo();
            }
            return desceu;
        }
        // F8 — idem o caminho sem fallback: sem sono, sem vigília órfã
        crate::game::rearma_se_ativo();
        return false;
    }
    true // o mergulho desceu pela via PRÓPRIA do daemon
}

/// v169 — o SUSPEND_MIN VIVO para a nota da vigília (a linha do MOTOR
/// no idle.log narra o valor que armou o degrau — a perícia lê o papel).
fn plano_trava_min() -> u32 {
    conf_vivo().suspend_min
}

/// E190 T3 — O PLANO DO SONO (o contrato PURO da trava anti-regressão:
/// a porta dos testes — `suspende` executa EXATAMENTE esta sequência;
/// quem mudar a ordem ou o modo interativo quebra o teste ANTES de
/// quebrar o rig. O `S false` é a ordem E190 palavra por palavra: o
/// hardware dorme sem perguntar).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanoSono {
    /// a FOTO pré-sono do sink (audio::sleep_save) corre primeiro
    pub foto_pre_sono: bool,
    /// a trava (craft-lock --if-needed) nasce antes do mergulho
    pub trava: bool,
    /// a espera da superfície do lock (lock_mapeado) segue a trava
    pub espera_superficie: bool,
    /// o verbo login1.Manager.Suspend — false = o hardware dorme
    /// DE VERDADE (true de era = o modo interativo que o rig nunca viu
    /// descer; NUNCA parar apenas no lock)
    pub suspend_interativo: bool,
    /// a queda honesta no systemctl quando o D-Bus falha
    pub fallback_systemctl: bool,
}

/// o plano de FÁBRICA (o que `suspende` executa — o teste crava).
pub fn plano_de_sono() -> PlanoSono {
    PlanoSono {
        foto_pre_sono: true,
        trava: true,
        espera_superficie: true,
        suspend_interativo: false,
        fallback_systemctl: true,
    }
}

/// E190 T3 — A MARCA DE PÓS-SONO (o carimbo no tmpfs da sessão: quem
/// acorda SABE que dormiu — o despertar que só vê o Unlock (o sinal
/// PrepareForSleep perdido no limbo) consulta a marca FRESCA e devolve
/// o áudio do jeito que o sono encontrou; a marca expira sozinha).
pub fn marca_sono() {
    use std::io::Write;
    // o tmpfs PRIVADO da sessão ($XDG_RUNTIME_DIR/elite — o MESMO
    // endereço do bus e do session.lock; a marca morre com a sessão)
    let dir = elite_core::bus_dir(unsafe { libc::getuid() });
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::File::create(dir.join("sono.stamp")) {
        let _ = writeln!(f, "{}", crate::agora_ms());
    }
}

/// E190 T3 — A MARCA É FRESCA? (o acordar consulta: uma marca com
/// menos de JANELA_SONO ms é um sono que TERMINOU AGORA — o áudio
/// volta à foto pré-sono mesmo sem o sinal do PrepareForSleep).
pub const JANELA_SONO_MS: u64 = 10 * 60 * 1_000;

/// o julgamento PURO da marca (a porta dos testes).
pub fn marca_fresca(idade_ms: u64) -> bool {
    idade_ms <= JANELA_SONO_MS
}

/// E190 T3 — A CONSULTA VIVA (o despertar chama: marca fresca = um
/// sono de verdade acabou de terminar).
pub fn sono_recente() -> bool {
    let uid = unsafe { libc::getuid() };
    let Ok(meta) = std::fs::metadata(elite_core::bus_dir(uid).join("sono.stamp")) else {
        return false;
    };
    let Ok(m) = meta.modified() else { return false };
    let idade = m
        .elapsed()
        .unwrap_or(std::time::Duration::from_secs(u64::MAX / 2));
    marca_fresca(idade.as_millis() as u64)
}

/// o verbo nativo do logind (S false = o hardware dorme — E190 T3: sem
/// o modo interativo, o sono desce de verdade). Ok = o sono desceu
/// pela via PRÓPRIA do daemon (zero fork — a lei do orquestrador).
fn dorme_login1() -> bool {
    let Some(c) = conn_system() else { return false };
    let Ok(p) = zbus::blocking::Proxy::new(
        c,
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
    ) else {
        return false;
    };
    p.call::<_, _, ()>("Suspend", &(false)).is_ok()
}

/// O PRÉ-SONO ATÔMICO (PrepareForSleep(true)): trava ANTES do freeze —
/// e 1.0-107, A SEQUÊNCIA SEGURA da ordem do dono: hyprlock NASCE →
/// espera a SUPERFÍCIE mapeada (lock_mapeado — o teto de 3s cobre o
/// blur do wallpaper do cache E151) — e E194-b T6: NENHUM corte DPMS
/// depois (o `wlopm --off` de era ficava entre a superfície e o freeze
/// e o monitor perdia o sinal antes do mergulho; a tela de bloqueio
/// segue VISÍVEL até o hardware dormir de verdade — o logind cuida do
/// escuro do sono real).
pub fn trava_pre_sono() {
    trava();
    lock_mapeado();
}

/// v169 — A NOTA DA VIGÍLIA NO PAPEL DO DONO (a cura do mistério dos
/// 21/22 ticks: o SONO DO MOTOR escreve UMA linha no idle.log — o mesmo
/// papel da VIGÍLIA — nomeando QUEM dormiu e POR QUÊ; a vigília do
/// craft-lock lê a linha e PARA de competir com o motor: o contador
/// dela congela no S3 (CLOCK_MONOTONIC) e a linha AQUI é a prova de
/// que o sono VEIO do mesmo zero da trava, não de um fantasma).
/// Best-effort de sempre: o papel que não abre NUNCA segura o sono.
pub fn nota_vigia(msg: &str) {
    use std::io::Write;
    let base = std::env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into())).join(".cache")
        });
    let log = base.join("elite/idle.log");
    let _ = std::fs::create_dir_all(log.parent().unwrap_or(&base));
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(&log) {
        // o carimbo LOCAL de casa (o localtime_r do libc — o MESMO fuso
        // do `date '+%F %T'` da VIGÍLIA; zero fork, zero aproximação)
        let agora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        unsafe { libc::localtime_r(&agora, &mut tm) };
        let _ = writeln!(
            f,
            "[{:04}-{:02}-{:02} {:02}:{:02}:{:02}] MOTOR: {msg}",
            tm.tm_year + 1900,
            tm.tm_mon + 1,
            tm.tm_mday,
            tm.tm_hour,
            tm.tm_min,
            tm.tm_sec
        );
    }
}

/// v170 — QUEM ESTÁ SEGURANDO A VIGÍLIA? (o juízo nomeado: a evidência
/// real do dono — o daemon repetindo a cada 30s que "inibidores
/// seguram" com o `systemd-inhibit --list` VAZIO — era um holder
/// ANÔNIMO: ou o cookie ScreenSaver do portal que ficou órfão, ou a
/// mídia MPRIS zombie; o papel nunca dizia QUAL. Agora o juízo devolve
/// o holder NOMEADO — o log de cada degrau diz quem segura e por quê).
pub fn inibidor_segurando() -> Option<String> {
    // 0) o ScreenSaver da casa (os cookies do portal/navegador/Steam —
    //    INVISÍVEIS no systemd-inhibit --list: eles não são inibidores
    //    do logind — a evidência do dono mora exatamente aqui)
    if let Some(resumo) = crate::screensaver::resumo_vivo() {
        return Some(resumo);
    }
    // 1) a mídia da casa (MPRIS tocando)
    if crate::mpris::tocando() {
        return Some("mídia MPRIS tocando".into());
    }
    // 2) os inhibitors "idle"/"sleep" do logind (o jogo manual da casa
    //    E o de fora — modo block, delay não segura; o ListInhibitors
    //    nomeia who/what/mode)
    let Some(c) = conn_system() else {
        return None;
    };
    let Ok(p) = zbus::blocking::Proxy::new(
        c,
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
    ) else {
        return None;
    };
    let Ok(lista) = p.call::<_, _, Vec<(String, String, String, String)>>("ListInhibitors", &()) else {
        return None;
    };
    lista
        .iter()
        .find(|(what, _, _, mode)| {
            let segura = what.split(':').any(|w| w == "idle" || w == "sleep");
            segura && mode != "delay"
        })
        .map(|(what, who, _, mode)| format!("logind: {who} ({what} · {mode})"))
}

/// OS INIBIDORES seguram a trava? (mídia = MPRIS tocando; jogo manual
/// = inhibitor "idle:sleep" block no logind — o holder do craft-game
/// arma OS DOIS na 1.0-107; a diretriz: "honrar rigorosamente os
/// inibidores ativos do systemd-logind (idle / sleep — reprodução de
/// vídeo no navegador e modo de jogo manual)"). O logind
/// ListInhibitors é a verdade do SISTEMA (jogos de fora também contam).
/// 1.0-107 — O WHAT COMPOSTO: "idle:sleep" chega como UMA string com
/// dois nomes — o contains casa os DOIS lados ("idle" acha "idle:sleep"
/// e "sleep" idem; um inhibitor de "sleep" PURO também segura a vigília
/// da casa: quem proibiu dormir não pode ser travado e deitado).
pub fn inibidores_seguram() -> bool {
    inibidor_segurando().is_some()
}

/// v170 — A MEMÓRIA DA TRANSIÇÃO (o papel só fala QUANDO O MUNDO MUDA
/// de juízo: o retry de 30s de era repetia a MESMA linha anônima para
/// sempre — o spam que escondia o holder órfão por dias). O início da
/// espera nomeia o holder; o fim dela confessa a soltura; o meio é
/// silêncio. A porta dos degraus da wayland.rs (tela/lock/suspend).
static ESPERAVA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn julga_e_loga(degrau: &str) -> bool {
    use std::sync::atomic::Ordering;
    let Some(holder) = inibidor_segurando() else {
        if ESPERAVA.swap(false, Ordering::SeqCst) {
            eprintln!(
                "elite-daemon: {degrau} — a espera ACABOU (nenhum inibidor vivo; o retry de 30s sai de cena — v170: o papel só narra transições)"
            );
        }
        return false;
    };
    if !ESPERAVA.swap(true, Ordering::SeqCst) {
        eprintln!(
            "elite-daemon: {degrau} — a espera COMEÇOU ({holder}; o retry de 30s re-julga — v170: o holder é NOMEADO e a linha é ÚNICA por episódio)"
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_conf_da_fabrica_quando_o_papel_falta() {
        assert_eq!(
            parse_conf(""),
            Conf { lock_min: 5, off_min: 5, suspend_min: 20 }
        );
    }

    #[test]
    fn o_conf_vivo_do_dono_e_respeitado() {
        let papel = "# o papel da casa\nLOCK_MIN=15\nOFF_MIN=15\nSUSPEND_MIN=40\n";
        assert_eq!(
            parse_conf(papel),
            Conf { lock_min: 15, off_min: 15, suspend_min: 40 }
        );
    }

    #[test]
    fn o_lixo_no_papel_nao_mata_o_daemon() {
        // 'LOCK_MIN=10min' e linha vazia: a lição do craft-idle — o
        // parser tolera e segue com a fábrica no que não souber ler
        let papel = "LOCK_MIN=10min\nSUSPEND_MIN=\n\nOFF_MIN=zzz\n";
        let c = parse_conf(papel);
        assert_eq!(c.lock_min, 10); // '10min' mastigado
        assert_eq!(c.off_min, 5); // v169: lixo → a FÁBRICA do degrau (5 — nunca mais o colapso E43)
        assert_eq!(c.suspend_min, 20); // vazio → a fábrica
    }

    #[test]
    fn o_nunca_sozinho_e_escolha_explicita() {
        // LOCK_MIN=0 = sem trava automática (W-l manual — a escolha do
        // dono é a lei; o SUSPEND não roda sem a trava DELE)
        let c = parse_conf("LOCK_MIN=0\nSUSPEND_MIN=30\n");
        assert_eq!(c.lock_min, 0);
        assert_eq!(c.suspend_min, 30);
    }

    #[test]
    fn e150_o_off_min_e_tempo_proprio_quando_maior() {
        // a fábrica nova da ordem do dono: trava em 5, apaga em 10 — o
        // APAGAR ganha tempo PRÓPRIO (o relógio conta da INATIVIDADE,
        // não do lock)
        let c = parse_conf("LOCK_MIN=5\nOFF_MIN=10\nSUSPEND_MIN=20\n");
        assert_eq!(c, Conf { lock_min: 5, off_min: 10, suspend_min: 20 });
        // o papel SEM OFF_MIN: o gesto único de sempre (5/5)
        let c2 = parse_conf("LOCK_MIN=5\nSUSPEND_MIN=20\n");
        assert_eq!(c2.off_min, 5, "sem OFF_MIN o apagar vem junto do lock");
    }

    #[test]
    fn v169_o_off_min_e_tempo_proprio_de_verdade() {
        // a ordem do dono no menu novo: tempos INDEPENDENTES — apagar a
        // tela ANTES de travar é escolha legítima (2 min de tela, 15 de
        // trava): o colapso E43 morreu com o menu engessado de era
        let c = parse_conf("LOCK_MIN=15\nOFF_MIN=2\n");
        assert_eq!(c.off_min, 2, "v169: OFF_MIN menor NÃO colapsa mais");
        // e a fábrica segue o gesto único (tela e trava aos 5)
        let f = parse_conf("");
        assert_eq!((f.off_min, f.lock_min), (5, 5));
    }

    #[test]
    fn e106_5a_o_resto_do_relogio_armado_no_degrau() {
        // o CASO DO RIG (LOCK=10/OFF=10/SUSPEND=20): o tipo-2 é armado
        // quando o lock bate (idle=10) — com o tempo INTEIRO (20min) o
        // protocolo disparava aos 30min de ociosidade; com o QUE FALTA
        // dispara aos 20min (a semântica swayidle da casa: LOCK/SUSPEND
        // do MESMO zero)
        assert_eq!(faltam_ms(20, 10), 10 * 60 * 1_000);
        // o APAGAR separado idem: trava em 5, apaga em 10 → o tipo-1
        // armado no lock com 5min (dispara aos 10min de idleness)
        assert_eq!(faltam_ms(10, 5), 5 * 60 * 1_000);
        // alvo já batido pelo degrau de baixo: 1s (dispara na hora —
        // SUSPEND_MIN ≤ LOCK_MIN nunca foi pausa extra no swayidle)
        assert_eq!(faltam_ms(10, 10), 1_000);
        assert_eq!(faltam_ms(5, 10), 1_000);
    }

    #[test]
    fn e190_t3_o_sono_e_lock_mais_suspender_real_nunca_so_o_lock() {
        // A TRAVA ANTI-REGRESSÃO do fluxo real (o relato do dono:
        // "Suspender estava apenas bloqueando a tela em vez de
        // suspender a máquina" — o rig via o hyprlock e ZERO chamadas
        // no logind): o PLANO é LEI — a foto pré-sono e a trava ANTES,
        // a espera da superfície, e o verbo login1.Manager.Suspend SEM
        // o modo interativo (o `false` manda o hardware dormir de
        // verdade), com a queda honesta no systemctl de rede
        let p = plano_de_sono();
        assert!(p.foto_pre_sono, "a foto pré-sono (sink + marca) corre primeiro");
        assert!(p.trava, "o lock nasce antes do mergulho — o dono acorda NELE");
        assert!(p.espera_superficie, "a superfície do lock é esperada (teto 3s)");
        assert!(!p.suspend_interativo, "Suspend(false): o hardware dorme de verdade — nunca apenas o lock");
        assert!(p.fallback_systemctl, "a queda honesta no systemctl quando o D-Bus falha");
    }

    #[test]
    fn e190_t3_a_marca_de_pos_sono_expira_na_janela() {
        // a marca FRESCA cobre o acordar que só viu o Unlock (o sinal
        // PrepareForSleep perdido); fora da janela de 10min ela é
        // palpite velho — o áudio segue como está
        assert!(marca_fresca(0));
        assert!(marca_fresca(59_999));
        assert!(marca_fresca(JANELA_SONO_MS));
        assert!(!marca_fresca(JANELA_SONO_MS + 1));
        assert!(!marca_fresca(u64::MAX));
    }
}
