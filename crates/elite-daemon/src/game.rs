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

/// F23 (1.0-143) — O ARRANQUE DA SESSÃO VESTE O DEFAULT (a diretriz
/// literal: o daemon nasce `balanceado` — schedutil +
/// balance_performance + GPU auto — NUNCA o desktop idle com a RX 7600
/// presa no dpm high de um jogo de era que morreu sem desligar; o
/// estado nasce inativo/balanceado por construção e AGORA o sysfs
/// VESTE essa verdade na subida — o rig que renasce após um crash em
/// jogo acorda com a GPU respirando auto de novo).
pub fn veste_arranque() {
    eprintln!(
        "elite-daemon: arranque — o plano de força veste o default balanceado (schedutil · balance_performance · GPU auto · VRR desligado — o jogo de era não atravessa o crash)"
    );
    aplica();
    publica();
}

/// F5 — o verbo do jogo pelo fio (o botão da barra e o craft-game CLI
/// pedem AQUI): On/Off/Toggle mudam o estado atomicamente, Status só
/// re-publica a verdade. TODO desfecho publica no bus no MESMO gesto.
pub fn verbo(cmd: GameCmd) -> bool {
    match cmd {
        GameCmd::On => define(true),
        GameCmd::Off => define(false),
        GameCmd::Toggle => define(!ATIVO.load(Ordering::SeqCst)),
        GameCmd::Status => {
            publica();
            true
        }
    }
}

/// F5 — o perfil de energia pelo fio (o SCROLL do botão de jogo): o
/// perfil escolhido veste NA HORA quando o jogo está inativo; com o
/// jogo ATIVO o plano segue performance (o perfil fica GUARDADO e veste
/// no desligar — o pedido nunca é perdido, só adiado pelo contrato).
pub fn perfil(to: PowerProfile) -> bool {
    *PERFIL.lock().unwrap_or_else(|e| e.into_inner()) = to;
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
    let (gov, dpm) = plano_de_forca(ativo, perfil);
    let modo = modo_do_plano(ativo, perfil);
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

/// F23 — A CORRIDA ÚNICA do pkexec (o corpo de sempre da aplica, agora
/// desmontado da fila: a vigia chama com o modo que VENCEU a janela).
fn roda_pkexec(modo: &str, gov: &str, dpm: &str) {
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
                "elite-daemon: jogo/perfil aplicado — modo {modo} (CPU {gov} · GPU {dpm} — o sysfs multi-hardware vestiu)"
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

#[cfg(test)]
mod tests {
    use super::*;

    // ── F5 (1.0-124) — o plano de forca do modo de jogo ──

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
}
