//! O MODO DE JOGO DA CASA — o estado mora NO DAEMON (F5 · 1.0-124).
//!
// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — game.rs (1.0-124 · F5) — O PODER QUE MORA NO NÚCLEO
// ═════════════════════════════════════════════════════════════════════════
// A PERÍCIA DO DUMP 1.0-123 FECHOU O VEREDITO DUAS VEZES:
//   · o `bars.log` fotografou `bus.cliente 3..14 = elite-daemon-game` —
//     DOZE processos auxiliares nascidos dos cliques do botão, todos
//     mortos em silêncio, o estado NUNCA mudou (`bus: modo de jogo
//     inativo` no dump corrente);
//   · o `SEM_POWERPROFILESCTL` da Seção 1: o scroll do perfil de energia
//     chamava um binário que o pacote da casa NÃO instala — o gesto
//     nascia morto.
// A REESCRITA: ZERO processo externo frágil no caminho do gesto. O
// estado `game_mode` é UM AtomicBool do daemon (o toggle é atômico por
// construção — um clique, um verbo, uma verdade); o PERFIL de energia
// (Performance/Balanceado/Economia) é um Mutex ao lado; o governor de
// CPU e o nível DPM da GPU vestem PELO SYSFS no ajudante raiz
// `elite-power` (UMA invocação por mudança, autorizada sem senha pela
// regra 49-elite da casa — o caminho exato, jamais wildcard); e a
// inibição de idle/sono enquanto ativo é UM fd do logind
// (org.freedesktop.login1.Manager.Inhibit "idle:sleep" mode block)
// SEGURADO pelo próprio daemon — o `inibidores_seguram` da vigília JÁ
// consulta o ListInhibitors: o jogo ativo segura o lock E o sono pelo
// MESMO juízo de sempre, e se o daemon morrer o kernel FECHA o fd e o
// inibidor cai sozinho (crash-safety por desenho, sem cleanup nenhum).
// O CINTO do estado: TODO desfecho publica o GameMode no bus — o
// assento da barra acende/ergue no MESMO gesto, o tooltip carrega o
// perfil, e o gamemoded de pacote segue vivo para os JOGOS que o
// invocam por conta própria (a casa nunca foi o procurador deles).
// ═════════════════════════════════════════════════════════════════════════

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use elite_core::{BusMsg, GameCmd, GameModeState, PowerProfile};

use crate::nucleo::pub_bus;

/// o interruptor da casa (um clique = um verbo = UMA verdade).
static ATIVO: AtomicBool = AtomicBool::new(false);

/// F29 (1.0-149) — A TRAVA MANUAL DO DONO (a mão que vence o gamemoded):
/// true quando o dono LIGOU o jogo pela barra (On/Toggle); o ClientCount
/// do gamemoded que cai a 0 NUNCA desliga o jogo da mão do dono — só o
/// engate automático do jogo do D-Bus devolve o chão sozinho. O verbo
/// Off limpa a trava (a próxima rodada de GameMode volta a ter voz).
static MANUAL: AtomicBool = AtomicBool::new(false);

/// F23 (1.0-143) — O PEDIDO EM ESPERA do debounce (o último modo que a
/// janela de 400ms veste: os cliques rápidos do dono NÃO nascem um
/// pkexec cada — a evidência do bars.log 15:21:03/05/06, TRÊS
/// `pkexec elite-power modo jogo` colados de um gesto só).
static PENDENTE: Mutex<Option<String>> = Mutex::new(None);

/// F23 — a BANDEIRA da vigia única (uma thread de aplicação por vez:
/// a que acorda veste o ÚLTIMO pedido da janela e as próximas
/// 400ms seguintes — a fila de cliques vira UM verbo raiz).
static VIGIA: AtomicBool = AtomicBool::new(false);

/// F28 (1.0-148) — A CONTAGEM DAS FUSÕES (a prova do log honesto: o
/// "debounce de 400ms fundiu os cliques da janela" de era era UMA
/// FRASE FIXA impressa DEPOIS de cada pkexec — ela "provava" fusão que
/// NUNCA aconteceu (a janela de 400ms funde pedidos COLADOS, não a
/// rajada espaçada de 2s do dossiê: 4 pedidos espaçados nasciam 4
/// pkexec, CADA UM logando "fundiu" sem fundir NADA). Agora o contador
/// nomeia a verdade: cada pedido SUPERSEDED na fila soma 1, o log diz
/// QUANTOS fundiu de verdade — ou cala a palavra "fundiu").
static FUNDIDOS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// F23 — O DEBOUNCE DA CASA (a porta dos testes): 400ms — a janela que
/// funde os cliques rápidos do power/game da barra num ÚNICO pkexec
/// (a evidência: 3 invocações em 3s de um gesto; o polkit e o journal
/// agradecem — o modo final é o ÚLTIMO pedido, nunca a soma).
pub const DEBOUNCE_MS: u64 = 400;

/// o perfil de energia ESCOLHIDO (sobrevive ao jogo: veste no desligar).
static PERFIL: Mutex<PowerProfile> = Mutex::new(PowerProfile::Balanced);

/// v157 — A BATERIA CRÍTICA (abaixo de 25%): com o perfil Economia vestido
/// pelo CABO, a crítica troca o modo `bateria` (EPP balance_power) pelo
/// `economia` de sempre (EPP power) — o notebook termina o dia antes do
/// prazo. A mão do dono (verbo Profile) ZERA a crítica: a economia manual
/// é a de sempre; o próximo evento do cabo devolve a verdade do /sys.
static CRITICO: AtomicBool = AtomicBool::new(false);

/// F5 — O FD DO INIBIDOR logind ("idle:sleep", block): segurado AQUI.
/// Fechar = soltar; o processo morrendo fecha sozinho (a vigília da casa
/// lê o ListInhibitors — o jogo ativo cala o lock E o sono da hora).
static INIBIDOR: Mutex<Option<zbus::zvariant::OwnedFd>> = Mutex::new(None);

/// F8 (1.0-127) — O CINTO DA AQUISIÇÃO (a prova do dump-126: o
/// `elite-daemon suspend` registrou "indisponível" com o jogo vivo —
/// a aquisição de ERA segurava o lock do INIBIDOR DURANTE a chamada
/// D-Bus do Inhibit: o `solta_temporario` do caminho do sono ficava
/// PRESO atrás do mesmo mutex e a resposta do BusReq travava em
/// cadeia). A aquisição agora veste um mutex PRÓPRIO: o INIBIDOR
/// nunca espera o barramento, o solta do sono nunca espera a
/// aquisição — e a aquisição é IDEMPOTENTE por construção (o segundo
/// chamador espera o cinto, re-confere e sai sem empilhar fd).
static AQUISICAO: Mutex<()> = Mutex::new(());

/// F5 — O PLANO DE FORÇA (função PURA, a porta dos testes): o jogo
/// ATIVO sobrepõe o perfil (performance + high, o contrato do gesto);
/// inativo, o perfil ESCOLHIDO veste — Performance (performance/high),
/// Balanceado (schedutil/auto, o default da casa), Economia
/// (powersave/low). Devolve (governador de CPU, nível DPM da GPU).
/// v170.2 — O PAR COERENTE É A LEI (um dono, um estado): o governor e o
/// DPM de cada perfil casam SEMPRE (performance↔high, schedutil↔auto,
/// powersave↔low) — o estado misto (CPU performance + GPU low) morre no
/// desenho; o elite-power recusa o par misto do verbo `set` legado e
/// veste o coerente do governor.
pub fn plano_de_forca(ativo: bool, perfil: PowerProfile) -> (&'static str, &'static str) {
    if ativo {
        return ("performance", "high");
    }
    match perfil {
        PowerProfile::Performance => ("performance", "high"),
        PowerProfile::Balanced => ("schedutil", "auto"),
        PowerProfile::Economy => ("powersave", "low"),
    }
}

/// v170.2 — O JUÍZO PURO DO PAR COERENTE (a porta dos testes): o par
/// (governor, DPM) só é legítimo quando casa na escada da casa —
/// performance→high, schedutil→auto, powersave→low. Qualquer outro par é
/// o ESTADO MISTO do relato (CPU performance + GPU low) e o elite-power
/// recusa na cara (o coerente do governor veste).
pub fn par_coerente(gov: &str, dpm: &str) -> bool {
    matches!(
        (gov, dpm),
        ("performance", "high") | ("schedutil", "auto") | ("powersave", "low")
    )
}

/// F9 (1.0-128) — O MODO DO PLANO (função PURA, a porta dos testes): o
/// nome do modo que o `elite-power` MULTI-HARDWARE veste (CPU + EPP +
/// AMD + Intel + NVIDIA em um verbo) — o jogo ativo é SEMPRE "jogo" (a
/// sobreposição de sempre: o turbo de TODOS os vendors); inativo, o
/// perfil escolhido fala (o balanceado é o default da casa).
pub fn modo_do_plano(ativo: bool, perfil: PowerProfile) -> &'static str {
    if ativo {
        return "jogo";
    }
    match perfil {
        PowerProfile::Performance => "performance",
        PowerProfile::Balanced => "balanceado",
        PowerProfile::Economy => "economia",
    }
}

/// v157 — O JUÍZO PURO DO CABO (a porta dos testes): quem decide é o /sys
/// — notebook (BAT*/chassi portátil) na tomada → Balanceado (EPP
/// balance_performance · DPM auto); na bateria → Economia com a crítica
/// ligada SÓ abaixo de 25% (EPP power; acima dela o modo `bateria` veste
/// balance_power · DPM low). O desktop é None: no-op honesto, nada veste.
pub fn perfil_do_cabo(notebook: bool, na_tomada: bool, pct: u8) -> Option<(PowerProfile, bool)> {
    if !notebook {
        return None;
    }
    if na_tomada {
        return Some((PowerProfile::Balanced, false));
    }
    Some((PowerProfile::Economy, pct < 25))
}

/// v157 — O MODO DO CABO (função PURA, a porta dos testes): o jogo ativo
/// é SEMPRE jogo (a sobreposição de sempre); a economia crítica (bateria
/// < 25%) é o `economia` de sempre (powersave · low · power); a economia
/// de cabo é o `bateria` novo do elite-power (schedutil · low ·
/// balance_power — o nó é o energy_performance_preference do amd-pstate-epp
/// E do intel_pstate, sem platform_profile no caminho); o resto é o plano
/// de sempre.
pub fn modo_do_cabo(ativo: bool, perfil: PowerProfile, critico: bool) -> &'static str {
    if ativo {
        return "jogo";
    }
    match (perfil, critico) {
        (PowerProfile::Economy, true) => "economia",
        (PowerProfile::Economy, false) => "bateria",
        _ => modo_do_plano(ativo, perfil),
    }
}

/// v157 — A LEITURA DO /sys (ELITE_SYSROOT é o seam dos rigs de papel):
/// devolve (notebook, na_tomada, pct). O notebook é o elite-chassi de
/// sempre (BAT* em /sys/class/power_supply OU chassi DMI
/// {8,9,10,14,31}); a tomada é o `online` de qualquer Mains; o pct é a
/// média da `capacity` das baterias (0 quando o hardware não fala).
pub fn le_cabo() -> Option<(bool, bool, u8)> {
    let r = std::env::var("ELITE_SYSROOT").unwrap_or_default();
    let raiz = std::path::PathBuf::from(&r);
    let ps = raiz.join("sys/class/power_supply");
    let mut bateria = false;
    let mut na_tomada = false;
    let mut soma = 0u32;
    let mut n = 0u32;
    let ents = std::fs::read_dir(&ps).ok()?;
    for e in ents.flatten() {
        let tipo = std::fs::read_to_string(e.path().join("type"))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        match tipo.as_str() {
            "Battery" => {
                // v170.5 — A CERCA DO GAMEPAD (o modo bateria indevido do
                // relato 1.0-170.4): o nó Battery do /sys/class/power_supply
                // fala por DOIS mundos — a bateria do NOTEBOOK (scope System,
                // nome BAT*) e o COMBUSTÍVEL DOS PERIFÉRICOS: o Pro Controller
                // conectado no Bluetooth nasce um nó Battery (hid-nintendo) e
                // a regra udev 99-elite-power chama `elite-daemon cabo` NELE —
                // o rig sem Mains algum vestia economia/bateria INDEVIDO
                // (powersave + GPU low) só porque o controle plugou. Quem
                // decide o plano do chassi é a bateria de SISTEMA: scope
                // System (o ACPI fala) ou, quando o scope não existe,
                // o nome BAT* de sempre — combustível de gamepad (scope
                // Device, nomes nintendo/sony/hidpp) fica FORA do juízo.
                let escopo = std::fs::read_to_string(e.path().join("scope"))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                let nome = e.file_name().to_string_lossy().to_string();
                let eh_do_chassi = escopo == "System" || (escopo.is_empty() && nome.starts_with("BAT"));
                if eh_do_chassi {
                    bateria = true;
                    if let Ok(v) = std::fs::read_to_string(e.path().join("capacity")) {
                        if let Ok(p) = v.trim().parse::<u32>() {
                            soma += p;
                            n += 1;
                        }
                    }
                    // a carga fala também: bateria de chassi carregando/cheia
                    // SEM nó Mains é tomada na prática (os netbooks sem AC
                    // node) — "sem descarga" não veste economia/bateria
                    if let Ok(s) = std::fs::read_to_string(e.path().join("status")) {
                        match s.trim() {
                            "Charging" | "Full" => na_tomada = true,
                            _ => {}
                        }
                    }
                }
            }
            "Mains" => {
                if let Ok(v) = std::fs::read_to_string(e.path().join("online")) {
                    if v.trim() == "1" {
                        na_tomada = true;
                    }
                }
            }
            _ => {}
        }
    }
    if !bateria {
        // sem BAT*: o chassi DMI decide (notebook sem bateria visível)
        let tipo = std::fs::read_to_string(raiz.join("sys/class/dmi/id/chassis_type"))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if matches!(tipo.as_str(), "8" | "9" | "10" | "14" | "31") {
            bateria = true;
        }
    }
    if !bateria {
        return Some((false, na_tomada, 0));
    }
    // v157 — o checked_div da casa (o clippy -D warnings da CI é juiz:
    // a divisão manual guardada por `if n > 0` era o `manual_checked_div`)
    let pct = soma.checked_div(n).unwrap_or(100).min(100) as u8;
    Some((true, na_tomada, pct))
}

/// v157 — O VERBO DO CABO pelo fio (o udev chama `elite-daemon cabo`): o
/// /sys decide o perfil, o jogo ativo segue mandando (o perfil fica
/// GUARDADO — o contrato do verbo Profile) e a barra lê a verdade no
/// MESMO gesto. O desktop é no-op com voz: nada veste, nada muda.
pub fn cabo() -> bool {
    let lido = le_cabo();
    let Some((notebook, na_tomada, pct)) = lido else {
        eprintln!("elite-daemon cabo: o /sys/class/power_supply não abriu — o perfil segue como está (nada veste)");
        publica();
        return true;
    };
    match perfil_do_cabo(notebook, na_tomada, pct) {
        None => {
            eprintln!("elite-daemon cabo: desktop (sem bateria/chassi portátil) — o cabo não veste nada (no-op honesto, v157)");
        }
        Some((p, c)) => {
            *PERFIL.lock().unwrap_or_else(|e| e.into_inner()) = p;
            CRITICO.store(c, Ordering::SeqCst);
            eprintln!(
                "elite-daemon cabo: notebook {} — o perfil veste {:?}{} (pct {}%) e o plano {} veste pelo elite-power",
                if na_tomada { "na tomada" } else { "na bateria" },
                p,
                if c { " CRÍTICA" } else { "" },
                pct,
                modo_do_cabo(ATIVO.load(Ordering::SeqCst), p, c)
            );
        }
    }
    aplica();
    publica();
    true
}

/// F23 (1.0-143) — O ARRANQUE DA SESSÃO VESTE O DEFAULT (a diretriz
/// literal: o daemon nasce `balanceado` — schedutil +
/// balance_performance + GPU auto — NUNCA o desktop idle com a RX 7600
/// presa no dpm high de um jogo de era que morreu sem desligar; o
/// estado nasce inativo/balanceado por construção e AGORA o sysfs
/// VESTE essa verdade na subida — o rig que renasce após um crash em
/// jogo acorda com a GPU respirando auto de novo).
/// F29 (1.0-149) — A SUBIDA É CRASH-SAFE PELO PAPEL: o `modo balanceado`
/// do arranque, com o snapshot do jogo VIVO em /run/elite/game-state.json
/// (daemon que caiu no meio do jogo), RESTAURA os valores exatos de antes
/// pelo lado de cá (o elite-power vê o papel e devolve o chão) — o
/// fantasma do crash nunca atravessa o reboot (tmpfs) nem o arranque.
pub fn veste_arranque() {
    // v157 — O NOTEBOOK NASCE NO CABO: o arranque lê o /sys (bateria,
    // tomada, pct) e o perfil nasce do hardware — na bateria o EPP
    // balance_power (power < 25%) com o DPM low, na tomada o balanceado de
    // sempre; o desktop segue nascendo balanceado por construção.
    // v176 — O GOVERNADOR É DO DRIVER (a varredura do fechamento-175:
    // o rig do dono fala amd-pstate-epp com performance/powersave — o
    // schedutil hardcoded de era mentia no journal do boot; o
    // elite-power veste o coerente do driver (powersave + EPP no
    // amd-pstate-epp/intel_pstate, schedutil no acpi-cpufreq))
    let mut voz = "o plano de força veste o default balanceado (o governador do DRIVER: powersave+EPP balance_performance no amd-pstate-epp/intel_pstate, schedutil no acpi-cpufreq · GPU auto · VRR desligado — o jogo de era não atravessa o crash; o snapshot vivo do F29 devolve o chão exato)".to_string();
    if let Some((p, c)) = le_cabo().and_then(|(nb, t, pct)| perfil_do_cabo(nb, t, pct)) {
        *PERFIL.lock().unwrap_or_else(|e| e.into_inner()) = p;
        CRITICO.store(c, Ordering::SeqCst);
        voz = format!(
            "notebook no cabo (v157): o perfil nasce {:?}{} — o elite-power veste o EPP do amd-pstate-epp/intel_pstate e o DPM da GPU pelo /sys, zero platform_profile",
            p,
            if c { " CRÍTICO" } else { "" }
        );
    }
    eprintln!("elite-daemon: arranque — {voz}");
    aplica();
    publica();
}

/// F5 — o verbo do jogo pelo fio (o botão da barra e o craft-game CLI
/// pedem AQUI): On/Off/Toggle mudam o estado atomicamente, Status só
/// re-publica a verdade. TODO desfecho publica no bus no MESMO gesto.
/// F29 — o verbo do DONO marca a TRAVA MANUAL: o jogo da mão humana
/// não cai quando o gamemoded do jogo sai (o ClientCount não manda na
/// mão do dono — só nos jogos que ele mesmo vestiu).
pub fn verbo(cmd: GameCmd) -> bool {
    match cmd {
        GameCmd::On => {
            MANUAL.store(true, Ordering::SeqCst);
            define(true)
        }
        GameCmd::Off => {
            MANUAL.store(false, Ordering::SeqCst);
            define(false)
        }
        GameCmd::Toggle => {
            let alvo = !ATIVO.load(Ordering::SeqCst);
            MANUAL.store(alvo, Ordering::SeqCst);
            define(alvo)
        }
        GameCmd::Status => {
            publica();
            true
        }
    }
}

/// F29 — O JUÍZO PURO DO ENGATE AUTOMÁTICO (a porta dos testes): o
/// ClientCount do gamemoded fala — >0 veste a pilha (se não vestida),
/// 0 devolve o chão (se o jogo é DO GAMEMODED, sem trava manual do
/// dono); todo o resto é None (o mundo não pede nada — silêncio).
pub fn engate_do_clientcount(count: u32, corrente: bool, manual: bool) -> Option<bool> {
    if count > 0 && !corrente {
        Some(true)
    } else if count == 0 && corrente && !manual {
        Some(false)
    } else {
        None
    }
}

/// F29 — A TRAVA MANUAL LIDA (o ouvidor do gamemoded consulta: a mão
/// do dono vence o ClientCount — o jogo manual não cai sozinho).
pub fn trava_manual() -> bool {
    MANUAL.load(Ordering::SeqCst)
}

/// F29 — O ENGATE AUTOMÁTICO DO GAMEMODED (a mão do D-Bus): o jogo que
/// pede o GameMode pela biblioteca veste a pilha COMPLETA da casa — o
/// mesmo define de sempre (inibidor + sysfs + bus, o debounce de 400ms
/// e a idempotência F28 garantem ZERO rajada de pkexec) — SEM marcar a
/// trava manual: quando o último cliente sai (ClientCount=0) e a mão
/// do dono nunca chegou, o chão volta sozinho pelo snapshot EXATO.
pub fn engate_auto(on: bool) {
    let corrente = ATIVO.load(Ordering::SeqCst);
    if corrente == on {
        return; // o eco do mundo não veste duas vezes (o juízo de sempre)
    }
    eprintln!(
        "elite-daemon: o gamemoded do jogo falou — a pilha do Modo de Jogo {} pelo ClientCount (F29: o mesmo verbo, sem rajada de pkexec)",
        if on { "vestiu" } else { "devolveu o chão" }
    );
    ATIVO.store(on, Ordering::SeqCst);
    inibe(on);
    aplica();
    publica();
}

/// F5 — o perfil de energia pelo fio (o SCROLL do botão de jogo): o
/// perfil escolhido veste NA HORA quando o jogo está inativo; com o
/// jogo ATIVO o plano segue performance (o perfil fica GUARDADO e veste
/// no desligar — o pedido nunca é perdido, só adiado pelo contrato).
pub fn perfil(to: PowerProfile) -> bool {
    *PERFIL.lock().unwrap_or_else(|e| e.into_inner()) = to;
    // v157 — a mão do dono zera a crítica do cabo: a economia MANUAL é a
    // de sempre (power · low); o próximo evento do cabo devolve o /sys.
    CRITICO.store(false, Ordering::SeqCst);
    aplica();
    publica();
    true
}

/// F5 — o estado vivo (o snapshot de boas-vindas e o censo do dump).
/// F24 (1.0-144) — os campos mortos saíram: o `game` era o fóssil do
/// detector automático (morto na 1.0-107 — o modo é MANUAL, a lei) e o
/// `gpu_performance` era cópia de `active`; o quadro é a verdade que
/// a barra LÊ: ativo + o perfil base escolhido (nada mais).
pub fn estado() -> GameModeState {
    let ativo = ATIVO.load(Ordering::SeqCst);
    GameModeState {
        active: ativo,
        profile: *PERFIL.lock().unwrap_or_else(|e| e.into_inner()),
    }
}

/// F5 — o cinto de sempre: TODO desfecho veste o fio (o assento da
/// barra acende no MESMO gesto — a lição F4 sem o game-notify de era).
pub fn publica() {
    pub_bus(&BusMsg::GameMode(estado()));
}

/// F28 (1.0-148) — O JUÍZO PURO DA IDEMPOTÊNCIA (a porta dos testes):
/// o verbo repetido — o alvo É o estado corrente — é ECO, nunca spawn.
/// A rajada do dossiê (4× `pkexec elite-power modo jogo` em 2s às
/// 20:27 do dump) nasceu de pedidos On que chegavam com o jogo JÁ
/// ATIVO: o define de era vestia TODOS (4 enfileiramentos, 4 polkit);
/// com o juízo, o PRIMEIRO veste e os ecos são silêncio com voz.
pub fn verbo_veste_spawn(alvo: bool, corrente: bool) -> bool {
    alvo != corrente
}

fn define(on: bool) -> bool {
    // F28 — A IDEMPOTÊNCIA ANTES DE QUALQUER EFEITO (o debounce de era
    // corria DEPOIS do spawn: a janela de 400ms fundia só os pedidos
    // COLADOS; a rajada espaçada de 20:27 passava INTEIRA — cada On
    // nascia um pkexec com o jogo já ativo). O alvo == corrente é eco:
    // ZERO inhibitor, ZERO pkexec — o estado re-publica (a barra lê a
    // verdade) e o log nomeia o eco
    let corrente = ATIVO.load(Ordering::SeqCst);
    if !verbo_veste_spawn(on, corrente) {
        eprintln!(
            "elite-daemon: verbo de jogo repetido (alvo já é o estado corrente) — ECO sem spawn (F28: o modo é manual e idempotente)"
        );
        publica();
        return true;
    }
    ATIVO.store(on, Ordering::SeqCst);
    inibe(on);
    aplica();
    publica();
    true
}

/// F5 — A APLICAÇÃO NO SYSFS: uma thread curta veste o plano pelo
/// ajudante raiz `elite-power` (pkexec com a regra 49-elite da casa —
/// caminho EXATO, sem senha para o wheel ativo; a invocação ÚNICA por
/// mudança, rc honesto no papel de sempre). F9 (1.0-128) — o verbo é o
/// `modo` MULTI-HARDWARE: o elite-power veste CPU+EPP+AMD+Intel+NVIDIA
/// de UM jeito (o plano_de_forca segue como a voz do papel AMD de
/// sempre). A aplicação é MELHOR ESFORÇO: o estado do daemon é a
/// verdade da UI, o sysfs é o efeito — a falha ganha VOZ no bars.log,
/// nunca silêncio (a lição do rc=127).
/// F23 (1.0-143) — O DEBOUNCE DE 400ms (a evidência do bars.log do
/// dump-141: 15:21:03/05/06, TRÊS `pkexec elite-power modo jogo` de UM
/// gesto do dono — a barra ecoava o clique em rajada e cada eco nascia
/// UM pkexec). O pedido entra na fila PENDENTE e a VIGIA única veste o
/// ÚLTIMO depois da janela: os cliques rápidos viram UM verbo raiz, o
/// modo final é o do último clique (a soma de era nunca vestiu nada
/// diferente — só pagou o polkit três vezes).
fn aplica() {
    let ativo = ATIVO.load(Ordering::SeqCst);
    let perfil = *PERFIL.lock().unwrap_or_else(|e| e.into_inner());
    // v157 — o modo do CABO: a economia vinda da bateria veste `bateria`
    // (balance_power · low) ou `economia` na crítica (< 25%); o resto é o
    // plano de sempre — a vigia RECALCULA pelo estado vivo quando veste.
    let modo = modo_do_cabo(ativo, perfil, CRITICO.load(Ordering::SeqCst));
    // F29 T7 — o gov/dpm NÃO viajam mais na closure da vigia (eram o
    // plano do PRIMEIRO pedido que abriu a janela — o dump 148 provou
    // o papel mentindo 'modo balanceado (CPU performance · GPU high)';
    // o sysfs sempre vestiu certo: o elite-power decide PELO MODO);
    // a vigia RECALCULA o plano_do_forca do estado vivo quando o
    // pedido VENCEDOR veste — a voz do papel é a verdade do pkexec.
    // F28 — a contagem honesta: superseder um pedido NA FILA é a
    // ÚNICA fusão de verdade (a janela de 400ms absorve o que chegou
    // colado; a frase de era narrava fusão que nunca aconteceu)
    {
        let mut fila = PENDENTE.lock().unwrap_or_else(|e| e.into_inner());
        if fila.is_some() {
            FUNDIDOS.fetch_add(1, Ordering::SeqCst);
        }
        *fila = Some(modo.to_string());
    }
    if VIGIA.swap(true, Ordering::SeqCst) {
        return; // a vigia de sempre já está de plantão: o ÚLTIMO pedido veste
    }
    let nasceu = std::thread::Builder::new()
        .name("elite-jogo-aplica".into())
        .spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_millis(DEBOUNCE_MS));
            let pedido = PENDENTE.lock().unwrap_or_else(|e| e.into_inner()).take();
            let Some(modo) = pedido else {
                // a fila esvaziou: a bandeira desce com o re-check — um
                // pedido pode ter chegado ENTRE o take e a baixada (a
                // corrida de µs não existe para o dono, a honestidade sim)
                VIGIA.store(false, Ordering::SeqCst);
                if PENDENTE.lock().unwrap_or_else(|e| e.into_inner()).is_some() && !VIGIA.swap(true, Ordering::SeqCst) {
                    continue; // chegou no vão: a MESMA vigia segue
                }
                break;
            };
            // F28 — a fusão com NÚMERO (a prova do dossiê: a frase de
            // era narrava "fundiu" DEPOIS de cada pkexec sem fundir
            // nada — o pedido espaçado de 2s passava inteiro; aqui só
            // fala quem fundiu DE VERDADE, e diz quantos)
            let fundiu = FUNDIDOS.swap(0, Ordering::SeqCst);
            if fundiu > 0 {
                eprintln!(
                    "elite-daemon: debounce fundiu {fundiu} pedido(s) na janela de {DEBOUNCE_MS}ms (o ÚLTIMO modo veste — F28 conta a verdade)"
                );
            }
            // F29 T7 — O PLANO DO MODO VENCEDOR: o gov/dpm de era era o
            // do PRIMEIRO pedido (capturado quando a vigia NASCEU) — o
            // dump 148 fotografou 'modo balanceado (CPU performance ·
            // GPU high)': o sysfs vestia certo (o elite-power decide
            // PELO MODO), mas o PAPEL mentia com o plano do pedido
            // falecido. O gov/dpm agora nasce do modo que VENCEU a
            // janela (o plano_de_forca é PURO — a mesma voz do papel).
            let (atual_ativo, atual_perfil) = estado_da_fila();
            let (gov, dpm) = plano_de_forca(atual_ativo, atual_perfil);
            roda_pkexec(&modo, gov, dpm);
            // a volta do giro: se um pedido NOVO entrou durante a
            // execução, a próxima janela o veste (a vigia segue de plantão)
        })
        .is_ok();
    if !nasceu {
        // a vigia nem nasceu: a bandeira desce e o pedido morre com VOZ
        VIGIA.store(false, Ordering::SeqCst);
        eprintln!(
            "elite-daemon: a vigia do pkexec não nasceu — o modo {modo} ficou na fila (honesto no papel)"
        );
    }
}

/// v177 — A VOZ DO GOVERNADOR REAL DO DRIVER (a bancada do
/// fechamento-176: o boot ainda imprimia 'plano nominal CPU schedutil'
/// no amd-pstate-epp — o driver NÃO FALA schedutil; o elite-power veste
/// o coerente e o papel precisa dizer O QUE VESTIU). Puro — a porta dos
/// testes: o nominal 'schedutil' no driver pstate vira 'powersave+EPP'
/// (o par coerente que o elite-power veste); o resto segue o nominal.
pub fn voz_governador(nominal: &str, driver: &str) -> String {
    if nominal == "schedutil" && driver.contains("pstate") {
        format!("powersave+EPP (o driver {driver} não fala schedutil — o elite-power veste o coerente)")
    } else {
        nominal.to_string()
    }
}

/// v177 — o driver de cpufreq do chão (a leitura barata do /sys; vazio
/// quando o nó não existe — a voz cai no nominal de sempre).
fn driver_cpufreq() -> String {
    std::fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_driver")
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// F23 — A CORRIDA ÚNICA do pkexec (o corpo de sempre da aplica, agora
/// desmontado da fila: a vigia chama com o modo que VENCEU a janela).
fn roda_pkexec(modo: &str, gov: &str, dpm: &str) {
    // v170.2 — O PAR COERENTE É A LEI NA PORTA DO SYSFS (a última linha
    // de defesa antes do pkexec): o par misto que chegasse aqui é o réu
    // nomeado COM VOZ — o elite-power recusa o par misto e veste o
    // coerente do governor (o chão nunca fica CPU performance + GPU low)
    if !par_coerente(gov, dpm) {
        eprintln!(
            "elite-daemon: o par {gov}/{dpm} do modo {modo} é MISTO — o elite-power recusa e veste o coerente do governor (v170.2: um dono, um estado)"
        );
    }
    let alvo = [
        "/usr/local/bin/elite-power".to_string(),
        "modo".to_string(),
        modo.to_string(),
    ];
    let alvo: Vec<&str> = alvo.iter().map(|s| s.as_str()).collect();
    // o pkexec resolve o caminho da casa; SEM ele (ambiente de
    // teste, container) a tentativa direta veste quando o daemon
    // já corre com poder — nunca mais que UMA tentativa honesta
    let saida = std::process::Command::new("pkexec")
        .args(&alvo)
        .output()
        .or_else(|_| {
            std::process::Command::new("/usr/local/bin/elite-power")
                .args(&alvo[1..])
                .output()
        });
    match saida {
        Ok(o) if o.status.success() => {
            eprintln!(
                // v177 — O GOVERNADOR DA VOZ É O DO DRIVER (a bancada do
                // fechamento-176: 'plano nominal CPU schedutil' no
                // amd-pstate-epp mentia o sysfs — o elite-power veste
                // powersave+EPP no pstate; a voz lê o scaling_driver e
                // fala o que VESTIU de verdade)
                "elite-daemon: jogo/perfil aplicado — modo {modo} (CPU {} · GPU {dpm} — o sysfs multi-hardware vestiu)",
                voz_governador(gov, &driver_cpufreq())
            );
        }
        Ok(o) => {
            eprintln!(
                "elite-daemon: elite-power terminou rc={} — o modo {modo} NÃO vestiu (honesto no papel)",
                o.status.code().unwrap_or(-1)
            );
        }
        Err(e) => {
            eprintln!(
                "elite-daemon: pkexec/elite-power indisponível ({e}) — o estado segue, o sysfs fica"
            );
        }
    }
}

/// F29 T7 — O ESTADO VIVO LIDO PELA VIGIA (o plano do pedido VENCEDOR:
/// gov/dpm recalculados no instante do pkexec — nunca o retrato do
/// pedido falecido que abriu a janela).
fn estado_da_fila() -> (bool, PowerProfile) {
    (
        ATIVO.load(Ordering::SeqCst),
        *PERFIL.lock().unwrap_or_else(|e| e.into_inner()),
    )
}

/// F5 — O INIBIDOR DO LOGIND: Inhibit("idle:sleep", block) devolve UM
/// fd; o daemon SEGURA o fd enquanto o jogo vive e o FECHA ao desligar
/// (drop do OwnedFd = close(2) = inibidor solto). O processo morrendo
/// fecha o fd sozinho — o modo de jogo JAMAIS trava o sono de um rig
/// com o daemon morto. Falha de caminho é VOZ no papel, não aborto (o
/// jogo segue: o governor e o assento não dependem do logind).
/// F8 (1.0-127) — IDEMPOTENTE E SEM BLOQUEIO (a aquisição veste o
/// cinto próprio AQUISICAO: o chamado D-Bus do Inhibit corre FORA do
/// lock do INIBIDOR — o `solta_temporario` do caminho do sono nunca
/// espera a aquisição — e o chamador que chega JUNTO espera o cinto,
/// re-confere o INIBIDOR já vestido e sai SEM empilhar um segundo fd
/// na mesma sessão; duas aquisições nunca correm soltas).
fn inibe(on: bool) {
    if !on {
        // o drop do OwnedFd fecha o fd — o inibidor cai no mesmo gesto
        *INIBIDOR.lock().unwrap_or_else(|e| e.into_inner()) = None;
        return;
    }
    if INIBIDOR.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
        return; // já segurado — o verbo repetido não empilha fds
    }
    // F8 — o cinto serializa as aquisições; o D-Bus corre FORA do
    // INIBIDOR (o solta do sono nunca espera o barramento)
    let _cinto = AQUISICAO.lock().unwrap_or_else(|e| e.into_inner());
    if INIBIDOR.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
        return; // o primeiro da fila vestiu — o eco sai calado
    }
    if let Some(fd) = pede_inibidor() {
        // v169 — A RECONFERÊNCIA DA CORRIDA (a evidência do dump 1.0-168:
        // o inibidor "Modo de jogo ativo" VIVO com o estado INATIVO no
        // bus — o `Off` de outra thread caía ENTRE a checagem de cima e o
        // store AQUI: o fd nascia ÓRFÃO de estado e NENHUM caminho o
        // devolvia; o julgamento AGORA é DEPOIS da aquisição — o jogo
        // desligou no meio da espera? o fd MORRE na hora)
        if !ATIVO.load(Ordering::SeqCst) {
            eprintln!(
                "elite-daemon: o jogo desligou durante a aquisição do inibidor — o fd cai SEM vestir (a corrida do inibidor órfão morre; v169)"
            );
            return; // o drop do fd devolve o logind no mesmo gesto
        }
        *INIBIDOR.lock().unwrap_or_else(|e| e.into_inner()) = Some(fd);
        eprintln!("elite-daemon: inibidor logind (idle:sleep · block) segurado pelo jogo");
    }
}

/// F8 — A CHAMADA PURA DO LOGIND (a aquisição sem estado: Inhibit devolve
/// o fd ou None honesto com VOZ no papel — o jogo segue: o governor e o
/// assento não dependem do logind).
fn pede_inibidor() -> Option<zbus::zvariant::OwnedFd> {
    let conn = crate::idle::conn_system()?;
    let proxy = zbus::blocking::Proxy::new(
        conn,
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
    )
    .ok()?;
    match proxy.call::<_, _, zbus::zvariant::OwnedFd>(
        "Inhibit",
        // F23 (1.0-143) — SÓ O ALVO "idle" (a evidência do journal do
        // dump-141: o portal recusa qualquer inibição que não seja
        // idle — `Inhibiting other than idle not supported` 3×/boot;
        // o "sleep" de era era um pedido que o mundo moderno não fala;
        // o sono do dono segue LIVRE por desenho: quem pede o sono tem
        // a última palavra, o jogo cala a TELA, nunca o botão)
        &("idle", "elite-daemon", "Modo de jogo ativo", "block"),
    ) {
        Ok(fd) => Some(fd),
        Err(e) => {
            eprintln!("elite-daemon: o Inhibit do logind recusou ({e}) — o jogo segue, a vigília decide");
            None
        }
    }
}

/// F7 (1.0-126) — A VIGÍLIA SOLTÀ O SONO PEDIDO (a diretriz da frente 7:
/// a suspensão REAL vence o inibidor do jogo — o dono que pede o sono
/// tem a última palavra): a inibição cai TEMPORARIAMENTE (o fd fecha,
/// o logind dorme) entre a superfície do lock e o mergulho, e o estado
/// ATIVO segue DE PÉ — o jogo não se desliga sozinho, só solta a
/// vigília pelo tempo do sono; SEM este solta o `Suspend` do login1
/// RECUSA (inibidor block) e o sono de era não descia com o jogo vivo.
pub fn solta_temporario() {
    let mut guarda = INIBIDOR.lock().unwrap_or_else(|e| e.into_inner());
    // o drop do OwnedFd fecha o fd — o inibidor cai no mesmo gesto
    *guarda = None;
}

/// F7 — O REARME AO ACORDAR (PrepareForSleep(false)): se o jogo SEGUE
/// ativo depois do sono, a inibição RENASCE — a vigília de antes do
/// mergulho volta ao dono na MESMA sessão, como se o sono não tivesse
/// acontecido; inativo, nada a rearmar (o verbo Off de sempre segue
/// sendo a única porta de saída).
pub fn rearma_se_ativo() {
    if !ATIVO.load(Ordering::SeqCst) {
        return; // o jogo desligou (ou nunca ligou): a vigília segue de sempre
    }
    inibe(true);
}

/// v169 — O RECONCILIADOR DO INIBIDOR (o juízo de sanidade que o
/// ouvidor do gamemoded roda a cada ciclo de 2s: um fd VIVO com o
/// estado INATIVO é a corrida de era que NENHUM caminho devolvia — o
/// dump 1.0-168 fotografou o "Modo de jogo ativo" preso por horas sem
/// Steam, gamescope ou jogo vivo; o reconciliador CEIFA o órfão e a
/// voz no papel nomeia o feito). Puro para a porta dos testes.
pub fn reconcilia_inibidor(ativo: bool, inibidor_vivo: bool) -> bool {
    !ativo && inibidor_vivo // true = o fd órfão deve cair
}

/// v169 — A PASSADA DO RECONCILIADOR (chamada pelo poller do gamemoded:
/// barato, um load e um lock por ciclo de 2s).
pub fn reconcilia() {
    if reconcilia_inibidor(
        ATIVO.load(Ordering::SeqCst),
        INIBIDOR.lock().unwrap_or_else(|e| e.into_inner()).is_some(),
    ) {
        *INIBIDOR.lock().unwrap_or_else(|e| e.into_inner()) = None;
        eprintln!(
            "elite-daemon: o reconciliador CEIFOU o inibidor órfão (estado inativo + fd vivo — a corrida de era morre; v169)"
        );
    }
}

#[cfg(test)]
mod tests {
    // v170.5 — A TRAVA DOS RIGS DE PAPEL (o ELITE_SYSROOT é env de
    // PROCESSO e os testes correm em fios paralelos: quem veste o /sys
    // de mentira segura a trava — o rig de um nunca é lido pelo outro)
    static RIG_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    use super::*;

    #[test]
    fn v169_o_reconciliador_ceifa_so_o_orfao() {
        // estado INATIVO + fd VIVO = o órfão de era (o dump 1.0-168:
        // "Modo de jogo ativo" preso sem jogo vivo) — CAI
        assert!(reconcilia_inibidor(false, true), "o fd órfão cai");
        // os TRÊS estados saudáveis NUNCA são tocados
        assert!(!reconcilia_inibidor(true, true), "jogo ativo com fd é o contrato");
        assert!(!reconcilia_inibidor(false, false), "nada vivo, nada a fazer");
        assert!(!reconcilia_inibidor(true, false), "o rearma cuida do ativo sem fd");
    }

    // ── F5 (1.0-124) — o plano de forca do modo de jogo ──

    #[test]
    fn v1702_o_par_do_plano_e_coerente_nunca_misto() {
        // a LEI v170.2 (um dono, um estado): TODO par do plano casa na
        // escada — performance↔high, schedutil↔auto, powersave↔low
        for (gov, dpm) in [
            plano_de_forca(true, PowerProfile::Balanced),
            plano_de_forca(false, PowerProfile::Performance),
            plano_de_forca(false, PowerProfile::Balanced),
            plano_de_forca(false, PowerProfile::Economy),
        ] {
            assert!(par_coerente(gov, dpm), "o par {gov}/{dpm} é misto — a lei v170.2 recusa");
        }
        // os pares MISTOS do relato são recusados pelo juízo puro
        assert!(!par_coerente("performance", "low"), "CPU performance + GPU low é o estado misto do relato");
        assert!(!par_coerente("performance", "auto"), "performance + auto é misto");
        assert!(!par_coerente("schedutil", "high"), "schedutil + high é misto");
        assert!(!par_coerente("powersave", "high"), "powersave + high é misto");
        assert!(par_coerente("performance", "high"));
        assert!(par_coerente("schedutil", "auto"));
        assert!(par_coerente("powersave", "low"));
    }

    #[test]
    fn f5_o_plano_de_forca_do_jogo_ativo_e_sempre_performance_high() {
        for perfil in [PowerProfile::Performance, PowerProfile::Balanced, PowerProfile::Economy] {
            assert_eq!(
                plano_de_forca(true, perfil),
                ("performance", "high"),
                "o jogo ATIVO sobrepõe o perfil {perfil:?}"
            );
        }
    }

    #[test]
    fn f5_o_plano_de_forca_inativo_veste_o_perfil_escolhido() {
        assert_eq!(plano_de_forca(false, PowerProfile::Performance), ("performance", "high"));
        assert_eq!(plano_de_forca(false, PowerProfile::Balanced), ("schedutil", "auto"));
        assert_eq!(plano_de_forca(false, PowerProfile::Economy), ("powersave", "low"));
    }

    #[test]
    fn v177_a_voz_do_governador_fala_o_driver() {
        // A BANCADA DO FECHAMENTO-176: o boot imprimia 'plano nominal
        // CPU schedutil' num rig amd-pstate-epp (governors:
        // performance/powersave — schedutil NÃO EXISTE lá); a voz lê o
        // driver e fala o coerente que o elite-power vesteu de verdade
        assert_eq!(
            voz_governador("schedutil", "amd-pstate-epp"),
            "powersave+EPP (o driver amd-pstate-epp não fala schedutil — o elite-power veste o coerente)"
        );
        assert_eq!(voz_governador("schedutil", "intel_pstate"), "powersave+EPP (o driver intel_pstate não fala schedutil — o elite-power veste o coerente)");
        // o acpi-cpufreq FALA schedutil: a voz segue o nominal
        assert_eq!(voz_governador("schedutil", "acpi-cpufreq"), "schedutil");
        // o jogo veste performance (o driver tem — a voz nunca muda)
        assert_eq!(voz_governador("performance", "amd-pstate-epp"), "performance");
        assert_eq!(voz_governador("powersave", "amd-pstate-epp"), "powersave");
        // o /sys ausente (vazio) cai no nominal honesto
        assert_eq!(voz_governador("schedutil", ""), "schedutil");
    }

    #[test]
    fn f9_o_modo_do_plano_multi_hardware() {
        // F9 (1.0-128) — o verbo do elite-power multi-hardware: o jogo
        // ATIVO é SEMPRE "jogo" (o turbo de todos os vendors); inativo,
        // o perfil escolhido fala — o balanceado é o default da casa
        for perfil in [PowerProfile::Performance, PowerProfile::Balanced, PowerProfile::Economy] {
            assert_eq!(modo_do_plano(true, perfil), "jogo", "o jogo sobrepõe {perfil:?}");
        }
        assert_eq!(modo_do_plano(false, PowerProfile::Performance), "performance");
        assert_eq!(modo_do_plano(false, PowerProfile::Balanced), "balanceado");
        assert_eq!(modo_do_plano(false, PowerProfile::Economy), "economia");
    }

    #[test]
    fn f23_o_debounce_da_casa_e_a_janela_do_gesto_rapido() {
        // F23 — a constante do contrato: 400ms veste o gesto em rajada
        // da barra (3 pkexec de era → 1 de verdade); a janela nunca é
        // tão longa que o clique ISOLADO do dono espere pelo sysfs
        assert_eq!(DEBOUNCE_MS, 400);
    }

    #[test]
    fn f28_o_verbo_repetido_e_eco_nunca_spawn() {
        // a rajada do dossiê-unificado (20:27: 4× `pkexec elite-power
        // modo jogo` em 2s com o jogo JÁ ativo): o alvo == corrente é
        // eco — o juízo puro nega o spawn para TODOS os ecos
        assert!(verbo_veste_spawn(true, false), "o PRIMEIRO On veste");
        assert!(!verbo_veste_spawn(true, true), "o On repetido é eco (zero pkexec)");
        assert!(verbo_veste_spawn(false, true), "o primeiro Off veste");
        assert!(!verbo_veste_spawn(false, false), "o Off repetido é eco");
    }

    #[test]
    fn f29_o_juizo_do_clientcount_veste_devolve_e_cala() {
        // F29 — o gamemoded fala pela casa inteira: o jogo que PEDE o
        // GameMode veste a pilha (count>0 com o jogo caído); o último
        // cliente que sai devolve o chão (count=0, jogo VIVO, sem a
        // trava manual); TODO o resto é silêncio — o eco não veste
        // duas vezes e a mão do dono não cai sozinha
        assert_eq!(engate_do_clientcount(1, false, false), Some(true), "o primeiro cliente veste");
        assert_eq!(engate_do_clientcount(3, false, false), Some(true), "qualquer count>0 veste");
        assert_eq!(engate_do_clientcount(0, true, false), Some(false), "o último cliente devolve o chão");
        // os silêncios: o eco do mundo e a trava do dono
        assert_eq!(engate_do_clientcount(0, true, true), None, "a trava manual vence o ClientCount");
        assert_eq!(engate_do_clientcount(1, true, false), None, "o jogo já vivo não re-veste");
        assert_eq!(engate_do_clientcount(1, true, true), None, "o jogo manual segue manual");
        assert_eq!(engate_do_clientcount(0, false, false), None, "o chão já é o chão");
        assert_eq!(engate_do_clientcount(0, false, true), None, "a trava com o jogo caído é só papel");
    }

    #[test]
    fn f5_o_estado_comeca_inativo_e_balanceado_e_o_verbo_status_nao_mexe() {
        // o estado vivo do daemon nasce inativo/balanceado (o boot da
        // casa nunca acorda com o jogo ligado); o Status só consulta —
        // a prova do verbo repetido NÃO empilha mudança nenhuma
        let antes = estado();
        assert!(!antes.active);
        assert_eq!(antes.profile, PowerProfile::Balanced);
        assert!(verbo(GameCmd::Status));
        assert_eq!(estado(), antes, "o Status é consulta, nunca mutação");
    }

    #[test]
    fn f29_o_plano_do_modo_vencedor_e_a_verdade_do_papel() {
        // A PROVA DO DUMP 148: o bars.log fotografou 'jogo/perfil
        // aplicado — modo balanceado (CPU performance · GPU high)' — o
        // gov/dpm de era viajavam NA closure da vigia com o retrato do
        // PRIMEIRO pedido (o jogo), enquanto o MODO vencedor era o do
        // ÚLTIMO (balanceado). O plano recalculado do estado VIVO veste:
        // o papel fala a MESMA verdade do elite-power.
        // o modo balanceado com o jogo INATIVO veste schedutil/auto
        let (ativo, perfil) = estado_da_fila();
        assert!(!ativo);
        assert_eq!(perfil, PowerProfile::Balanced);
        assert_eq!(plano_de_forca(ativo, perfil), ("schedutil", "auto"));
        // a dupla de dummies da prova: modo_do_plano e plano_de_forca
        // concordam para TODO (ativo, perfil) — o modo vencedor e o
        // plano são a MESMA verdade
        for a in [true, false] {
            for p in [PowerProfile::Performance, PowerProfile::Balanced, PowerProfile::Economy] {
                let (gov, dpm) = plano_de_forca(a, p);
                let modo = modo_do_plano(a, p);
                let esperado = match modo {
                    "jogo" => ("performance", "high"),
                    "performance" => ("performance", "high"),
                    "balanceado" => ("schedutil", "auto"),
                    "economia" => ("powersave", "low"),
                    _ => panic!("modo desconhecido: {modo}"),
                };
                assert_eq!((gov, dpm), esperado, "modo {modo} com jogo ativo={a} perfil {p:?}");
            }
        }
    }

    // ══ v157 — O CABO (as funções PURAS: o /sys decide, a mão do dono segue) ══
    #[test]
    fn v157_desktop_e_no_op_honesto() {
        assert_eq!(perfil_do_cabo(false, true, 80), None);
        assert_eq!(perfil_do_cabo(false, false, 10), None);
    }

    #[test]
    fn v157_na_tomada_o_notebook_veste_balanceado() {
        assert_eq!(perfil_do_cabo(true, true, 10), Some((PowerProfile::Balanced, false)));
        assert_eq!(modo_do_cabo(false, PowerProfile::Balanced, false), "balanceado");
    }

    #[test]
    fn v157_na_bateria_o_epp_e_balance_power_acima_de_25() {
        assert_eq!(perfil_do_cabo(true, false, 25), Some((PowerProfile::Economy, false)));
        assert_eq!(perfil_do_cabo(true, false, 80), Some((PowerProfile::Economy, false)));
        assert_eq!(modo_do_cabo(false, PowerProfile::Economy, false), "bateria");
    }

    #[test]
    fn v157_bateria_critica_abaixo_de_25_veste_o_power() {
        assert_eq!(perfil_do_cabo(true, false, 24), Some((PowerProfile::Economy, true)));
        assert_eq!(perfil_do_cabo(true, false, 0), Some((PowerProfile::Economy, true)));
        assert_eq!(modo_do_cabo(false, PowerProfile::Economy, true), "economia");
    }

    #[test]
    fn v157_o_jogo_ativo_sempre_manda_no_cabo() {
        for p in [PowerProfile::Performance, PowerProfile::Balanced, PowerProfile::Economy] {
            for c in [true, false] {
                assert_eq!(modo_do_cabo(true, p, c), "jogo");
            }
        }
    }

    #[test]
    fn v1705_o_combustivel_do_gamepad_nao_veste_o_cabo() {
        // a perícia do dump 1.0-170.4: o Pro Controller (hid-nintendo)
        // conectado no BT nasce um nó Battery com scope Device e a regra
        // udev chama `elite-daemon cabo` NELE — o rig sem Mains vestia
        // economia INDEVIDO. A cerca: só scope System (ou BAT* sem scope)
        // decide o chassi; e a bateria carregando/cheia sem Mains é tomada.
        let rig = std::env::temp_dir().join(format!("elite-v1705-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&rig);
        let ps = rig.join("sys/class/power_supply");
        std::fs::create_dir_all(rig.join("sys/class/dmi/id")).unwrap();
        std::fs::write(rig.join("sys/class/dmi/id/chassis_type"), "3\n").unwrap();
        // (a) o desktop com SÓ o gamepad plugado: nó Battery de periférico
        // (scope Device) — NÃO é bateria de chassi: desktop no-op
        std::fs::create_dir_all(ps.join("nintendo_switch_controller_battery")).unwrap();
        std::fs::write(ps.join("nintendo_switch_controller_battery/type"), "Battery\n").unwrap();
        std::fs::write(ps.join("nintendo_switch_controller_battery/scope"), "Device\n").unwrap();
        std::fs::write(ps.join("nintendo_switch_controller_battery/capacity"), "60\n").unwrap();
        let _tuta = RIG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        std::env::set_var("ELITE_SYSROOT", &rig);
        assert_eq!(le_cabo().map(|(nb, t, p)| perfil_do_cabo(nb, t, p)), Some(None));
        // (b) a bateria de CHASSI com scope System: notebook na bateria
        std::fs::create_dir_all(ps.join("BAT0")).unwrap();
        std::fs::write(ps.join("BAT0/type"), "Battery\n").unwrap();
        std::fs::write(ps.join("BAT0/scope"), "System\n").unwrap();
        std::fs::write(ps.join("BAT0/capacity"), "40\n").unwrap();
        std::fs::write(ps.join("BAT0/status"), "Discharging\n").unwrap();
        assert_eq!(le_cabo(), Some((true, false, 40)));
        // (c) a mesma bateria CHEIA sem Mains nenhum: a carga fala — tomada
        std::fs::write(ps.join("BAT0/status"), "Full\n").unwrap();
        assert_eq!(
            le_cabo().map(|(nb, t, p)| perfil_do_cabo(nb, t, p)),
            Some(Some((PowerProfile::Balanced, false)))
        );
        // (d) o gamepad com o notebook DE CABO: o combustível não derruba
        // o juízo da tomada
        std::fs::write(ps.join("BAT0/status"), "Charging\n").unwrap();
        assert_eq!(le_cabo(), Some((true, true, 40)));
        std::env::remove_var("ELITE_SYSROOT");
        let _ = std::fs::remove_dir_all(&rig);
    }

    #[test]
    fn v157_a_critica_nao_vaza_para_os_outros_perfis() {
        assert_eq!(modo_do_cabo(false, PowerProfile::Performance, true), "performance");
        assert_eq!(modo_do_cabo(false, PowerProfile::Balanced, true), "balanceado");
    }

    #[test]
    fn v157_le_cabo_le_o_sys_de_papel() {
        // o fluxo MOLDADO no espelho (a lição da run 0f5bde9: o AC ligado
        // na prova (b) seguia ligado na (c) — o perfil era Balanceado com
        // a bateria a 12% e o assert mentia; cada caso veste o SEU cabo)
        let _tuta = RIG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let rig = std::env::temp_dir().join(format!("elite-v157-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&rig);
        let ps = rig.join("sys/class/power_supply");
        std::fs::create_dir_all(ps.join("BAT0")).unwrap();
        std::fs::create_dir_all(ps.join("AC")).unwrap();
        std::fs::write(ps.join("BAT0/type"), "Battery\n").unwrap();
        std::fs::write(ps.join("BAT0/capacity"), "40\n").unwrap();
        std::fs::write(ps.join("AC/type"), "Mains\n").unwrap();
        std::fs::write(ps.join("AC/online"), "0\n").unwrap();
        // o seam do rig: a leitura respeita o ELITE_SYSROOT (a leitura do
        // env é por chamada — cada caso escreve o seu papel antes de ler)
        std::env::set_var("ELITE_SYSROOT", &rig);
        // (a) na bateria: (notebook, na_tomada, 40)
        assert_eq!(le_cabo(), Some((true, false, 40)));
        // (b) na tomada: o perfil veste Balanceado (balance_performance)
        std::fs::write(ps.join("AC/online"), "1\n").unwrap();
        assert_eq!(le_cabo().map(|(nb, t, p)| perfil_do_cabo(nb, t, p)), Some(Some((PowerProfile::Balanced, false))));
        // (c) a bateria crítica: o cabo VOLTA a 0 antes da leitura (12% < 25
        // → Economy + a crítica do EPP power)
        std::fs::write(ps.join("AC/online"), "0\n").unwrap();
        std::fs::write(ps.join("BAT0/capacity"), "12\n").unwrap();
        assert_eq!(le_cabo().map(|(nb, t, p)| perfil_do_cabo(nb, t, p)), Some(Some((PowerProfile::Economy, true))));
        // (d) o desktop: sem BAT* e sem chassi portátil → no-op
        std::fs::remove_dir_all(ps.join("BAT0")).unwrap();
        std::fs::create_dir_all(rig.join("sys/class/dmi/id")).unwrap();
        std::fs::write(rig.join("sys/class/dmi/id/chassis_type"), "3\n").unwrap();
        assert_eq!(le_cabo().map(|(nb, t, p)| perfil_do_cabo(nb, t, p)), Some(None));
        // (e) o notebook sem BAT* visível: o chassi DMI {8,9,10,14,31}
        // decide — na TOMADA (online=1) o perfil é o Balanceado
        std::fs::write(rig.join("sys/class/dmi/id/chassis_type"), "10\n").unwrap();
        std::fs::write(ps.join("AC/online"), "1\n").unwrap();
        assert_eq!(le_cabo().map(|(nb, t, p)| perfil_do_cabo(nb, t, p)), Some(Some((PowerProfile::Balanced, false))));
        std::env::remove_var("ELITE_SYSROOT");
        let _ = std::fs::remove_dir_all(&rig);
    }
}
