//! O WAYLAND: o cliente foreign-toplevel-management (as janelas por
//! EVENTO — o snapshot só na montagem e no SIGUSR2 de troca de
//! monitor).

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — wayland.rs (2.0 Fase 2) — O CLIENTE WAYLAND NATIVO
// ═════════════════════════════════════════════════════════════════════════
// O craft-toplevel.c (o C de 3 gerações) MORRE AQUI: o daemon é AGORA o
// cliente nativo do labwc — fala zwlr-foreign-toplevel-management-v1
// (v2 — a lição E95: o v3 só somava o evento parent, a churn dos
// diálogos transitórios) e ext-idle-notify-v1 (a vigília e a trava
// automática — o swayidle aposenta).
//
// O QUE ESTE MÓDULO É:
//   · A SESSÃO DE JANELAS para TODA a casa: cada toplevel vira um
//     `WindowInfo` com id PRÓPRIO (contador da casa — o id do protocolo
//     nunca vaza), app_id, título, flags e a POSIÇÃO no anel MRU;
//     cada mudança PUBLICA `BusMsg::Windows` no bus (a ORDEM é o anel —
//     índice 0 = a mais recentemente focada; a dock v2 deriva o rank
//     daí). A janela que FECHA sai do snapshot NO MESMO evento — a
//     dock remove o botão no mesmo frame (zero espaços pretos).
//   · OS VERBOS por id de OUTRAS threads: activate / minimize / close
//     saem por request DIRETO no handle (o WM_DELETE gracioso — o app
//     confirma se tiver o que salvar) + flush. Os proxies são Send —
//     o pedido viaja SEM fila de comandos e SEM fork (o foco é NATIVO
//     do protocolo desde a 2.0 — a era do binário externo de foco
//     morreu com o wlrctl na v160: nada de subprocesso no caminho).
//   · A VIGÍLIA (ext-idle-notify): notificação única em LOCK_MIN →
//     hyprlock + tela apagada (wlopm) NO MESMO GESTO (a lei E43 do
//     idle.conf); SUSPEND_MIN de TRAVADO → systemctl suspend (a
//     vigília E60); RESPEITA os inibidores — o jogo da casa arma um
//     inhibitor "idle" no logind e a mídia tocando (MPRIS) também
//     segura a mão (o pedido do dono: "respeitando inibidores de
//     jogos/mídia").
//   · A MESA REAL DO PROTOCOLO (v161): o binding de
//     ext_workspace_manager_v1 (zext de queda) — o `state.active` de
//     cada workspace_handle crava a mesa corrente em TODA troca
//     (GoToDesktop, SendToDesktop, scroll, OSD, client-menu); o
//     aprendizado por foco segue como queda honesta para o compositor
//     que não fala o protocolo (E194 — o cinto dos binds `<default/>`
//     que a casa não vê) e o registry SONDA os globals
//     (workspace::PROTOCOLOS_MESA — a sonda da v160 virou o bind).
//
// O FIO: UMA thread despachante (blocking_dispatch — o event queue
// dela), os pedidos de verbo chegam por request thread-safe e o flush
// segue na hora. Sem GTK, sem polling, sem fork por janela.
// ═════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use wayland_client::protocol::{wl_output, wl_registry};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::ext::idle_notify::v1::client as idle_mod;
use wayland_protocols::ext::workspace::v1::client as ws_mod;
use wayland_protocols_wlr::foreign_toplevel::v1::client as tl_mod;

// ── v161 — O ZEXT DE QUEDA (o gêmeo de era wlroots do ext-workspace): ──
//      o protocolo vive no repo (protocols/zext-workspace-v1.xml — o
//      MESMO conteúdo do staging com os três nomes `zext_`) e o código
//      nasce AQUI pelo wayland-scanner (o caminho resolve pelo
//      CARGO_MANIFEST_DIR do crate — a MESMA via que o wayland-protocols
//      usa internamente). A estrutura espelha a do macro upstream
//      (o módulo __interfaces + o código cliente em cima).
pub mod zext {
    #![allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables)]
    #![allow(non_upper_case_globals, non_snake_case, unused_imports, missing_docs, clippy::all)]
    use wayland_client;
    use wayland_client::protocol::*;

    pub mod __interfaces {
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/zext-workspace-v1.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_client_code!("protocols/zext-workspace-v1.xml");
}

use elite_core::{BusMsg, WindowInfo, WorkspaceInfo};

use crate::{idle as casa_idle, workspace};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EfeitosAtivacao {
    fecha_overlays: bool,
    aprende_mesa: bool,
}

fn efeitos_ativacao(ativada: bool, era_focada: bool) -> EfeitosAtivacao {
    EfeitosAtivacao {
        fecha_overlays: ativada,
        aprende_mesa: ativada && !era_focada,
    }
}

/// o contador dos ids da casa (o mesmo id que cruza o bus).
fn proximo_id() -> u32 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

static NEXT_ID: AtomicU32 = AtomicU32::new(1);

// ── E190 T4 — O OUIDOR DO WL_OUTPUT (a persistência dos 200 Hz por ────
// EVENTO, o último polling de shell da casa morreu): o laço de 4s do
// craft-display watch-save cedeu o lugar ao PROTOCOLO — cada
// Mode/Scale do wl_output (a escolha do dono por QUALQUER porta:
// wdisplays, wlr-randr, o menu) acorda o DEBOUNCE TRAILING de 400ms;
// a rajada de eventos de UMA troca vira UM `craft-display save-event`
// no silêncio do gesto (os gates de sempre — resume fresco, transição,
// stamp — vestem o evento lá dentro; o estado VAZIO do encerramento
// nunca sobrescreve o conf).
static OUTPUT_EVENTOS: AtomicU64 = AtomicU64::new(0);
static OUTPUT_SAVE_CORRENDO: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// E190 T4 — O DEBOUNCE TRAILING de 400ms (o MESMO juízo do volume da
/// barra: cada passo rearma a janela, o gesto vira UM fork no
/// silêncio).
fn agenda_save_display() {
    OUTPUT_EVENTOS.fetch_add(1, Ordering::Relaxed);
    if OUTPUT_SAVE_CORRENDO
        .compare_exchange(false, true, Ordering::Relaxed, Ordering::Relaxed)
        .is_err()
    {
        return; // o poupador já está de pé e acordará com a geração NOVA
    }
    std::thread::Builder::new()
        .name("elite-display-save".into())
        .spawn(|| {
            let mut ultima = OUTPUT_EVENTOS.load(Ordering::Relaxed);
            loop {
                std::thread::sleep(std::time::Duration::from_millis(400));
                let agora = OUTPUT_EVENTOS.load(Ordering::Relaxed);
                if agora == ultima {
                    // o silêncio do gesto chegou: UM save-event
                    crate::dispara("/usr/local/bin/craft-display", &["save-event"]);
                    OUTPUT_SAVE_CORRENDO.store(false, Ordering::Relaxed);
                    // a corrida da última hora: um evento que chega
                    // ENTRE o store e a saída re-acorda o poupador
                    if OUTPUT_EVENTOS.load(Ordering::Relaxed) != agora
                        && OUTPUT_SAVE_CORRENDO
                            .compare_exchange(false, true, Ordering::Relaxed, Ordering::Relaxed)
                            .is_ok()
                    {
                        ultima = OUTPUT_EVENTOS.load(Ordering::Relaxed);
                        continue;
                    }
                    return;
                }
                ultima = agora;
            }
        })
        .ok();
}

// ── E150 — A VIGÍLIA REARMÁVEL DE FORA ────────────────────────────
// O ouvido externo (logind: PrepareForSleep(false) e Unlock) precisa
// RENASCER o relógio de idle sem esperar evento do compositor: o
// tempo DORMIDO contava como inatividade e o desktop acordava para
// travar na cara do dono. O CONTROLE vive aqui: o notifier/seat/qh
// registados pela despachante + o registro das notificações VIVAS —
// o reset desarma TODAS (destroy honesto, sem fóssil de objeto) e
// arma a do LOCK de novo. As requisições wayland são thread-safe
// (o backend trava sozinho); o flush acorda o fio na hora.
struct IdleCtl {
    notifier: idle_mod::ext_idle_notifier_v1::ExtIdleNotifierV1,
    seat: wayland_client::protocol::wl_seat::WlSeat,
    qh: QueueHandle<Estado>,
}

static IDLE_CTL: OnceLock<IdleCtl> = OnceLock::new();

/// o registro das notificações VIVAS (lock/off/suspend — quem arma,
/// registra; quem dispara, desarma a sua; quem reseta, desarma todas).
static IDLE_ARMAS: Mutex<Vec<idle_mod::ext_idle_notification_v1::ExtIdleNotificationV1>> =
    Mutex::new(Vec::new());

/// E150 — arma UMA notificação (timeout em ms; tipo 0=lock 1=off
/// 2=suspend) e registra no controle. Ok=false = sem despachante (o
/// daemon de teste/probe — a vigília mora na sessão de verdade).
fn arma_idle_ms(timeout_ms: u32, tipo: u8) -> bool {
    let Some(ctl) = IDLE_CTL.get() else { return false };
    let notif = ctl
        .notifier
        .get_idle_notification(timeout_ms, &ctl.seat, &ctl.qh, tipo);
    IDLE_ARMAS.lock().unwrap_or_else(|e| e.into_inner()).push(notif);
    if let Some(sh) = SHARED.get() {
        let _ = sh.conn.flush();
    }
    true
}

/// E150 — O RESET DA VIGÍLIA (a porta do logind: acordou do sono OU o
/// hyprlock encerrou): desarma TUDO que contava (o sono não é
/// inatividade — o contador antigo travava a cara do dono no despertar)
/// e rearma a cadeia do LOCK do zero. Conf 0 (nunca sozinho) desarma
/// e cala — a escolha do dono é a lei.
/// v169 — O DEGRAU DA TELA VOLTOU (o menu novo: tempos INDEPENDENTES —
/// OFF_MIN>0 arma o tipo-1 que APAGA a saída no timeout com o
/// `wlopm --off '*'` pelo protocolo wlr-output-power-management; o
/// RESUMED do próprio degrau religa com `wlopm --on '*'` NA HORA do
/// input — a tela acorda no primeiro gesto do dono, nunca o
/// "sem sinal" de era: quem APAGOU pelo protocolo RELIGA pelo protocolo).
pub fn reseta_idle() {
    if IDLE_CTL.get().is_none() {
        return; // sem despachante não há relógio (honesto)
    }
    {
        let mut armas = IDLE_ARMAS.lock().unwrap_or_else(|e| e.into_inner());
        for n in armas.drain(..) {
            n.destroy();
        }
    }

    let conf = casa_idle::conf_vivo();
    if conf.off_min > 0 {
        arma_idle_ms(conf.off_min * 60 * 1000, 1);
    }
    if conf.lock_min > 0 {
        arma_idle_ms(conf.lock_min * 60 * 1000, 0);
    }
}

/// desarma UMA notificação (o dono do evento desarma a sua — o registro
/// nunca aponta para objeto morto).
fn desarma_idle(notif: &idle_mod::ext_idle_notification_v1::ExtIdleNotificationV1) {
    let id = notif.id();
    IDLE_ARMAS.lock().unwrap_or_else(|e| e.into_inner()).retain(|n| n.id() != id);
    notif.destroy();
}

/// Um toplevel vivo da sessão (o handle mora MUDO aqui dentro).
struct Rec {
    handle: tl_mod::zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1,
    app_id: String,
    title: String,
    minimized: bool,
    focused: bool,
    fullscreen: bool,
}

/// o lado compartilhado entre a despachante e as threads de verbo.
/// 1.0-110 T2 — O ESTADO ÚNICO DE JANELAS: `windows` e `mru` de era
/// eram DOIS Mutexes independentes — todo leitor pegava UM e DEPOIS o
/// outro (a corrida lista×MRU: a janela fechava ENTRE os dois locks e o
/// anel apontava para id sem Rec, ou o anel novo nascia com a lista
/// velha; o foca_player e o aprende_mesa fotografavam estados que
/// NUNCA existiram juntos). UM `Mutex<Janelas>` — todo leitor e todo
/// escritor pega o MESMO lock: a lista e o anel nunca divergem, o
/// snapshot do bus é UMA foto atômica.
struct Wl {
    conn: Connection,
    seat: wayland_client::protocol::wl_seat::WlSeat,
    janelas: Mutex<Janelas>,
}

/// 1.0-110 T2 — a tabela e o anel MORAM JUNTOS (a mesma foto).
#[derive(Default)]
struct Janelas {
    windows: HashMap<u32, Rec>,
    /// o anel MRU (índice 0 = a mais recentemente focada)
    mru: Vec<u32>,
}

static SHARED: OnceLock<Arc<Wl>> = OnceLock::new();

/// v170.5 — O NASCIMENTO NO ANEL (a porta dos testes): a janela que o
/// compositor enumera entra na CAUDA do anel MRU — o foco de sempre
/// continua subindo para o TOPO (o insert(0) do State act é intocado).
/// A PERÍCIA DO DUMP 1.0-170.4 (o dock que não mapeava programas
/// abertos): o `windows_mru` itera SÓ o anel e o anel só recebia quem
/// FOCA — janela nunca focada (enumerada no arranque, de outra mesa,
/// XWayland de fundo, o foobar2000 do Wine) morava na HashMap mas NUNCA
/// saía no bus: pin fixado sem bolinha, dinâmico ausente, raw perdido e
/// o restart da dock/daemon entregava pílula vazia até cada janela ser
/// focada. Dedup: a re-enumeração não duplica.
fn anel_no_nascimento(mru: &mut Vec<u32>, id: u32) {
    if !mru.contains(&id) {
        mru.push(id);
    }
}

/// O ponto de vista do bus: os windows em ORDEM MRU (índice 0 = topo).
/// 1.0-100 — cada janela leva a MESA APRENDIDA (workspace::mesa_da_janela
/// — None quando a casa nunca a viu focar; o dock veste .outra-mesa
/// só com mesa CONHECIDA ≠ a corrente: o desconhecido é presumido vivo).
/// v164 → v165 — A TABELA SEM VARNEDURA: o quadro de v164 nascia
/// "saraado" (workspace::sara_mesa re-taggeava as VISÍVEIS na corrente
/// — a heurística que MENTIA com o wlr-foreign-toplevel sem metadado
/// de mesa, a evidência do dump-unificado-v164 §2). v165: a tag é das
/// VOZES HONESTAS (nascimento, cinto janela-desk, foco e o
/// state.active do ext_workspace_manager_v1) e NENHUM consumidor
/// filtra janela por mesa — a dock foca/restaura/alterna entre as
/// janelas ABERTAS do app, de qualquer mesa.
pub fn windows_mru() -> Vec<WindowInfo> {
    let Some(sh) = SHARED.get() else { return Vec::new() };
    // 1.0-110 T2 — UM lock só: a lista e o anel são a MESMA foto (a
    // corrida lista×MRU morre com o estado único)
    let j = sh.janelas.lock().unwrap_or_else(|e| e.into_inner());
    j.mru
        .iter()
        .filter_map(|id| {
            j.windows.get(id).map(|r| WindowInfo {
                id: *id,
                app_id: r.app_id.clone(),
                title: if r.title.is_empty() { None } else { Some(r.title.clone()) },
                focused: r.focused,
                minimized: r.minimized,
                fullscreen: r.fullscreen,
                desk: crate::workspace::mesa_da_janela(*id),
                // F11 — a presença na mesa ativa é a verdade do PROTOCOLO
                // por toplevel_id (output_enter/output_leave); None = o
                // done inicial ainda não chegou (a dock cai no desk)
                on_current_workspace: crate::workspace::presenca(*id),
            })
        })
        .collect()
}

/// OS VERBOS por id (qualquer thread — o request + flush na hora):
/// · ativa: focar E restaurar (o 1º clique da dock);
/// · minimiza: o toggle do 2º clique;
/// · fecha: o WM_DELETE gracioso (o clique do meio da dock).
/// id desconhecido = false honesto (janela já foi — o cliente segue o
/// snapshot seguinte, nunca estado de mentira).
pub fn ativa(id: u32) -> bool {
    aplica(id, |h, seat| {
        h.unset_minimized();
        h.activate(seat);
    })
}

pub fn minimiza(id: u32) -> bool {
    aplica(id, |h, _| h.set_minimized())
}

/// v164 — A JANELA FOCADA DA SESSÃO (o alvo do cinto `janela-desk`: o
/// gesto SendToDesktop do rc.xml move a janela QUE ESTAVA FOCADA — o
/// anel MRU índice 0 com a bandeira `focused` é a identificação
/// canônica da casa; None honesto sem sessão Wayland viva ou sem
/// janela focada — o cinto cala, nunca inventa janela).
pub fn focada() -> Option<u32> {
    let sh = SHARED.get()?;
    let j = sh.janelas.lock().unwrap_or_else(|e| e.into_inner());
    j.windows.iter().find(|(_, r)| r.focused).map(|(id, _)| *id)
}

/// v164 — A REPUBLICAÇÃO DO QUADRO DE JANELAS de qualquer thread (o
/// cinto `janela-desk` veste a TAG da janela focada na TABELA
/// AUTORITATIVA e o quadro NOVO tem que chegar à dock NO MESMO gesto
/// — o activate de janela de outra mesa morre na porta de uma dock
/// que JÁ SABE onde cada janela mora).
pub fn republica_janelas() {
    crate::nucleo::pub_bus(&BusMsg::Windows { windows: windows_mru() });
}

pub fn fecha(id: u32) -> bool {
    aplica(id, |h, _| h.close())
}

/// v169 — O ACTIVATE QUE CRUZA A MESA PELA VERDADE INTEIRA (a cura do
/// "clique não faz nada": o gate de era exigia presença == Some(false)
/// — a janela MINIMIZADA (que sai do viewport por natureza) e a de
/// protocolo calado (None) ficavam FORA da travessia e o clique da dock
/// pedia o activate de uma janela que o compositor não trazia). A régua
/// nova em DOIS juízos, na ordem:
///   · presença Some(true) = a janela está NO viewport: activate PURO
///     (o compositor foca; nenhum pedido de mesa nasce);
///  · nos OUTROS casos a TAG autoritativa decide: mesa conhecida ≠ a
///     corrente E o protocolo vivo → o activate veste JUNTO o
///     `pede_mesa` da mesa da janela (minimizada restaura E atravessa;
///     a de outra mesa cruza; a desconhecida fica com o activate de
///     sempre — honesto, sem palpite de mesa).
pub fn ativa_mesa(id: u32) -> bool {
    let ok = ativa(id);
    if !ok {
        return false;
    }
    if crate::workspace::presenca(id) == Some(true) {
        return ok; // no viewport: o compositor já focou
    }
    if let Some(destino) = crate::workspace::mesa_da_janela(id) {
        if destino != crate::workspace::atual() && crate::workspace::protocolo_vivo() {
            pede_mesa(destino);
        }
    }
    ok
}

/// v169 — O DEGRAU DA TELA APAGA (o tipo-1 do OFF_MIN: `wlopm --off '*'`
/// pelo wlr-output-power-management — o MESMO protocolo do despertar
/// da casa; best-effort de sempre, a falha ganha VOZ no papel).
fn apaga_telas() {
    if let Err(e) = std::process::Command::new("wlopm")
        .args(["--off", "*"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        eprintln!("elite-daemon: o wlopm --off não nasceu ({e}) — a tela segue acesa (honesto)");
    }
}

/// v169 — O DEGRAU DA TELA RELIGA (o Resumed do tipo-1 no primeiro
/// input do dono — o par do apaga_telas; a rede de sempre do despertar
/// do main.rs segue cobrindo o sono REAL do logind).
fn acende_telas() {
    if let Err(e) = std::process::Command::new("wlopm")
        .args(["--on", "*"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        eprintln!("elite-daemon: o wlopm --on não nasceu ({e}) — o despertar do main.rs segue de cinto");
    }
}

/// Acordar de OFF_MIN também precisa retreinar o link DP/HDMI e reaplicar
/// o modo salvo; acender apenas o painel deixa a RX 7600 sem sinal.
fn recupera_off_min() {
    static ULTIMO: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    {
        let mut ultimo = ULTIMO.lock().unwrap_or_else(|e| e.into_inner());
        if ultimo.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(3)) {
            return;
        }
        *ultimo = Some(std::time::Instant::now());
    }
    if let Err(e) = std::thread::Builder::new()
        .name("elite-display-off-min-recover".into())
        .spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(800));
            let recover = std::process::Command::new("/usr/local/bin/craft-display")
                .arg("recover")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
            if !matches!(recover, Ok(ref s) if s.success()) {
                eprintln!("elite-daemon: craft-display recover falhou após OFF_MIN (o display.log contém o diagnóstico)");
                return;
            }
            let apply = std::process::Command::new("/usr/local/bin/craft-display")
                .arg("apply")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
            if !matches!(apply, Ok(ref s) if s.success()) {
                eprintln!("elite-daemon: craft-display apply falhou após OFF_MIN (o display.log contém o diagnóstico)");
            }
        })
    {
        eprintln!("elite-daemon: o worker de recover OFF_MIN não nasceu: {e}");
    }
}

fn aplica(
    id: u32,
    verbo: impl FnOnce(
        &tl_mod::zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1,
        &wayland_client::protocol::wl_seat::WlSeat,
    ),
) -> bool {
    let Some(sh) = SHARED.get() else { return false };
    let handle = {
        let j = sh.janelas.lock().unwrap_or_else(|e| e.into_inner());
        j.windows.get(&id).map(|r| r.handle.clone())
    };
    let Some(handle) = handle else { return false };
    verbo(&handle, &sh.seat);
    sh.conn.flush().is_ok()
}

/// F8 (1.0-127) — A ESCADA DE CANDIDATOS (a diretriz da frente 8: o
/// clique direito da pílula resolve o PID do bus_name pelo BARRAMENTO,
/// o DesktopEntry e o comm do /proc — o foco casa pela ficha MAIS
/// RICA: o primeiro candidato que veste UMA janela ganha o palco; o
/// match é o MESMO benigno de sempre — só foca, nunca fecha).
pub fn foca_player_multi(candidatos: &[String]) -> bool {
    let Some(sh) = SHARED.get() else { return false };
    let alvos: Vec<String> = candidatos
        .iter()
        .map(|c| c.trim().to_lowercase())
        .filter(|c| !c.is_empty())
        .collect();
    if alvos.is_empty() {
        return false;
    }
    let id = {
        // 1.0-110 T2 — UM lock: o anel e a lista na MESMA foto (o match
        // de era atravessava DOIS mundos que podiam divergir)
        let j = sh.janelas.lock().unwrap_or_else(|e| e.into_inner());
        j.mru.iter()
            .filter_map(|id| j.windows.get(id).map(|r| (*id, r)))
            .find(|(_, r)| {
                let a = r.app_id.to_lowercase();
                let t = r.title.to_lowercase();
                alvos.iter().any(|alvo| {
                    (!a.is_empty()
                        && (a.contains(alvo.as_str())
                            || alvo.contains(a.as_str())
                            || a
                                .split(['.', '-'])
                                .any(|p| !p.is_empty() && alvo.contains(p))))
                        || (!t.is_empty() && t.contains(alvo.as_str()))
                })
            })
            .map(|(id, _)| id)
    };
    match id {
        Some(id) => ativa(id),
        None => false,
    }
}

// ── A THREAD DESPACHANTE (o event queue dela; o mundo entra por request)

/// Liga o cliente Wayland NATIVO. `None` honesto quando não há sessão
/// Wayland ou o compositor não fala foreign-toplevel (o --once de
/// teste, o rig sem display — o daemon segue vivo para as outras
/// portas).
pub fn start() -> Option<()> {
    if SHARED.get().is_some() {
        return Some(()); // já subiu (a sessão chama duas vezes por cinto)
    }
    let conn = Connection::connect_to_env().ok()?;
    let display = conn.display();
    let mut queue = conn.new_event_queue::<Estado>();
    let qh = queue.handle();
    let _registry = display.get_registry(&qh, ());
    let mut estado = Estado::default();
    queue.roundtrip(&mut estado).ok()?;
    let manager = estado.manager.clone()?;
    let seat = estado.seat.clone()?;
    // E150 — O NOTIFIER E O SEAT ATRAVESSAM O SPAWN: a era perdia os dois
    // no `..Default::default()` (a despachante nascia SEM o ouvido do
    // ext-idle-notify — a armação era um no-op eterno e a trava
    // automática da casa nunca armou de verdade; o pre-sleep do logind
    // era a única trava que o dono via). Agora a vigília nasce ARMADA.
    let notifier = estado.notifier.clone()?;
    let shared = Arc::new(Wl {
        conn: conn.clone(),
        seat: seat.clone(),
        janelas: Mutex::new(Janelas::default()),
    });
    SHARED.set(Arc::clone(&shared)).ok()?;
    let mut arma_inicial = true;
    std::thread::Builder::new()
        .name("elite-wayland".into())
        .spawn(move || {
            // E150 — o CONTROLE da vigília registra AQUI (notifier + seat
            // + qh): o reseta_idle de FORA (logind) arma por estes
            // punhos — as requisições são thread-safe e o flush acorda
            // a despachante.
            IDLE_CTL
                .set(IdleCtl {
                    notifier: notifier.clone(),
                    seat: seat.clone(),
                    qh: qh.clone(),
                })
                .ok();
            let mut estado = Estado {
                manager: Some(manager),
                seat: Some(seat),
                notifier: Some(notifier),
                ..Default::default()
            };
            loop {
                if crate::STOP.load(Ordering::SeqCst) {
                    return;
                }
                if arma_inicial {
                    arma_inicial = false;
                    reseta_idle();
                }
                match queue.blocking_dispatch(&mut estado) {
                    Ok(_) => {}
                    Err(e) => {
                        // 1.0-102 — O COMPOSITOR CAIU (EPIPE/Broken pipe,
                        // EOF, desconexão): o fio morria "honesto" e o
                        // CORPO seguia vivo segurando o session.lock — o
                        // audit 102 fotografou o relogin vazio (a sessão
                        // nova batia no flock do morto-vivo e saía 0). O
                        // erro do fio agora é a SENTENÇA da sessão: o
                        // fim_da_sessao acende o STOP, encerra os filhos
                        // gerenciados (bar, dock, swayosd, polkit,
                        // wallpaper, jogo), remove o session.lock do chão
                        // e finaliza (exit 0) — o relogin nasce LIMPO.
                        crate::fim_da_sessao(&format!("wayland dispatch {e}"));
                        return;
                    }
                }
            }
        })
        .ok()?;
    eprintln!("elite-daemon: cliente Wayland NATIVO no ar (foreign-toplevel + idle-notify + mesas ext-workspace)");
    Some(())
}

/// o estado da thread despachante (os globais + o ofício de cada evento).
#[derive(Default)]
struct Estado {
    manager: Option<tl_mod::zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1>,
    seat: Option<wayland_client::protocol::wl_seat::WlSeat>,
    notifier: Option<idle_mod::ext_idle_notifier_v1::ExtIdleNotifierV1>,
    /// v161 — O MANAGER DE MESAS ext (o bind real: quem chega primeiro
    /// veste — o zext de queda NUNCA binda junto com o ext)
    mesas_ext: Option<ws_mod::ext_workspace_manager_v1::ExtWorkspaceManagerV1>,
    /// v161 — o grupo de mesas ext (o labwc planta UM para tudo)
    mesas_grupo: Option<ws_mod::ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1>,
    /// v161 — O MANAGER DE MESAS zext (a queda de era wlroots)
    zext_mesas: Option<zext::zext_workspace_manager_v1::ZextWorkspaceManagerV1>,
    /// v161 — o grupo zext (o par do de cima)
    zext_grupo: Option<zext::zext_workspace_group_handle_v1::ZextWorkspaceGroupHandleV1>,
    /// a trava da vigília está acesa (a 2ª notificação conta DE travado)
    trava_armada: bool,
    // E194-b T6 — A BANDEIRA tela_apagada MORREU COM O CORTE: o lock é
    // VISÍVEL (LOCK_MIN aciona APENAS o craft-lock — NUNCA `wlopm --off`:
    // mexer o mouse/teclar acorda a tela de desbloqueio IMEDIATAMENTE,
    // sem perda de sinal) e a tela só apaga de fato no sono REAL do
    // logind — o despertar do main.rs religa e reaplica tudo
}

/// v170.6 — O CENSO DAS SAÍDAS NO FIO (o botão de Projeção da barra
/// com visibilidade dinâmica — a diretriz: ele aparece SO com 2+ saídas
/// no ar): o conjunto dos globals `wl_output` VIVOS que ESTE cliente
/// viu no registry (o compositor cria/destrói o global com o
/// enable/disable da saída). A publicação é POR EVENTO e SÓ na mudança
/// (o fio não fala o mesmo quadro duas vezes — a lei da casa).
/// fix(ci): o HashSet::new NÃO é const em static (E0015 — a mesma
/// perícia do mapa de mesas v161): a cura veste o LazyLock da casa e o
/// deref mantém os .lock() de sempre.
static OUTPUTS_VIVOS: std::sync::LazyLock<Mutex<std::collections::HashSet<u32>>> =
    std::sync::LazyLock::new(|| Mutex::new(std::collections::HashSet::new()));

/// v170.6 — O JUÍZO PURO DA MUDANÇA (a porta dos testes): entra o total
/// JÁ PUBLICADO e o total ATUAL — Some(n) quando mudou, None quando o
/// quadro é o mesmo (idempotência do fio: o fio não fala o mesmo
/// quadro duas vezes).
pub fn mudanca_de_outputs(publicado: u32, atual: usize) -> Option<u32> {
    let n = atual as u32;
    (publicado != n).then_some(n)
}

/// v170.6 — O TOTAL JÁ PUBLICADO no fio (0 = nunca — o arranque com
/// saídas publica no primeiro Global do registry).
static OUTPUTS_PUBLICADO: AtomicU32 = AtomicU32::new(0);

/// v170.6 — A PUBLICAÇÃO DO CENSO (chamada nos dois braços do registry:
/// Global com a interface wl_output e GlobalRemove) — só na mudança.
fn publica_outputs() {
    let n = OUTPUTS_VIVOS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .len();
    if let Some(v) = mudanca_de_outputs(OUTPUTS_PUBLICADO.load(Ordering::Relaxed), n) {
        OUTPUTS_PUBLICADO.store(v, Ordering::Relaxed);
        crate::nucleo::pub_bus(&BusMsg::Outputs { vivos: v });
    }
}

impl Estado {
    fn publica(&mut self) {
        crate::nucleo::pub_bus(&BusMsg::Windows { windows: windows_mru() });
        crate::nucleo::pub_bus(&BusMsg::Workspace(WorkspaceInfo {
            current: workspace::atual(),
            count: workspace::total(),
            label: workspace::nome(workspace::atual()),
        }));
        // (o censo das saídas v170.6 NÃO mora aqui: ele publica no
        // registry — Global/GlobalRemove de wl_output — e o arranque
        // fala no primeiro Global; o fio não repete o mesmo quadro a
        // cada janela)
    }

    // E194 T3 — o APRENDE_MESA MORREU COM O GATE DO PULO (o buraco de
    // era: o aprendizado só corria quando a BARRA sintetizava o pulo —
    // a janela aberta pelo clique da DOCK nunca era vista): TODO foco
    // aprende a mesa no próprio evento (E::State → workspace::aprende),
    // a janela NOVA nasce taggeada (E::Toplevel → workspace::nasce) e a
    // janela que morre leva a tag junto (E::Closed → workspace::morre).

    // A VIGÍLIA mora no controle global (E150): `reseta_idle` arma a
    // cadeia com o conf VIVO de qualquer thread (o dono muda LOCK_MIN
    // no menu — o próximo reset/Resumed já obedece; o conf é barato de
    // ler, zero watcher). O método por-Estado morreu com o no-op da era
    // (o notifier nunca atravessava o spawn — ver start()).
}

impl Dispatch<wl_registry::WlRegistry, ()> for Estado {
    fn event(
        estado: &mut Estado,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _data: &(),
        _conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global { name, interface, version } = event {
            match interface.as_str() {
                // E95 — o manager NASCE em v2 (o v3 só somava o parent)
                "zwlr_foreign_toplevel_manager_v1" => {
                    let v = version.min(2);
                    let m = registry.bind::<
                        tl_mod::zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1,
                        _, _,
                    >(name, v, qh, ());
                    estado.manager = Some(m);
                }
                "ext_idle_notifier_v1" => {
                    let n = registry.bind::<
                        idle_mod::ext_idle_notifier_v1::ExtIdleNotifierV1,
                        _, _,
                    >(name, version, qh, ());
                    estado.notifier = Some(n);
                }
                "wl_seat" => {
                    let s = registry.bind::<
                        wayland_client::protocol::wl_seat::WlSeat,
                        _, _,
                    >(name, version.min(1), qh, ());
                    estado.seat = Some(s);
                }
                // v161 — O BINDING REAL DO PROTOCOLO DE MESAS (a sonda
                // de era REGISTRAVA e a mesa aprendida seguia de verdade
                // — o dump-profundo-v160 fotografou o rig anunciando
                // ext_workspace_manager_v1 v1 com o desk N/A e a dock
                // mostrando dots de outras mesas). O labwc 0.20.3 planta
                // UM grupo com um workspace_handle por desktop do rc.xml
                // (name = o <name> do <desktops>) e troca o bit
                // `state.active` em CADA GoToDesktop/SendToDesktop (a
                // fonte workspaces.c dele veste set_active na troca —
                // SEM exceção): o bind é a MESA REAL de qualquer porta
                // (teclado, scroll da barra, OSD, client-menu). O zext é
                // a queda de era wlroots (o MESMO conteúdo, nomes
                // próprios) — quem aparecer primeiro veste; NUNCA os dois.
                "ext_workspace_manager_v1" => {
                    workspace::sonda_mesa(Some(version), None);
                    if estado.mesas_ext.is_none() && estado.zext_mesas.is_none() {
                        let m = registry.bind::<
                            ws_mod::ext_workspace_manager_v1::ExtWorkspaceManagerV1,
                            _, _,
                        >(name, version.min(1), qh, ());
                        *workspace::PROTOCOLO_BINDADO
                            .lock()
                            .unwrap_or_else(|e| e.into_inner()) = "ext".into();
                        estado.mesas_ext = Some(m.clone());
                        // v162 — O MANAGER NA PONTE + O COMMIT DO HANDSHAKE
                        // (a gramática do ext-workspace-v1: o cliente que
                        // termina de mandar pedidos fecha o lote com
                        // commit — o lote VAZIO do arranque é o handshake
                        // honesto que deixa o pipe pronto para o
                        // activate+commit da casa)
                        *PONTE_MANAGER
                            .lock()
                            .unwrap_or_else(|e| e.into_inner()) =
                            Some(PonteManager::Ext(m.clone()));
                        m.commit();
                        eprintln!(
                            "mesa: ext_workspace_manager_v1 v{version} BINDADO — o state.active de cada handle veste a mesa REAL e o activate+commit da casa veste o pedido NO compositor (o papel $XDG_RUNTIME_DIR/elite/desk nasce no arranque; a dock isola por mesa em toda troca; v162)"
                        );
                    }
                }
                "zext_workspace_manager_v1" => {
                    workspace::sonda_mesa(None, Some(version));
                    if estado.mesas_ext.is_none() && estado.zext_mesas.is_none() {
                        let m = registry.bind::<
                            zext::zext_workspace_manager_v1::ZextWorkspaceManagerV1,
                            _, _,
                        >(name, version.min(1), qh, ());
                        *workspace::PROTOCOLO_BINDADO
                            .lock()
                            .unwrap_or_else(|e| e.into_inner()) = "zext".into();
                        estado.zext_mesas = Some(m.clone());
                        // v162 — o gêmeo idem: a ponte + o commit do handshake
                        *PONTE_MANAGER
                            .lock()
                            .unwrap_or_else(|e| e.into_inner()) =
                            Some(PonteManager::Zext(m.clone()));
                        m.commit();
                        eprintln!(
                            "mesa: zext_workspace_manager_v1 v{version} BINDADO (o gêmeo de era wlroots — a MESMA verdade pelo caminho de queda; v162)"
                        );
                    }
                }
                // E190 T4 — O WL_OUTPUT NO FIO (a persistência dos 200 Hz
                // por evento: cada Mode/Scale do protocolo acorda o
                // debounce de 400ms — o polling de shell morreu)
                // v170.6 — O CENSO DAS SAÍDAS (o nome do global entra no
                // conjunto e a mudança publica no fio — o botão de
                // projeção da barra veste SO com 2+ saídas no ar)
                "wl_output" => {
                    {
                        let mut vivos = OUTPUTS_VIVOS
                            .lock()
                            .unwrap_or_else(|e| e.into_inner());
                        vivos.insert(name);
                    }
                    publica_outputs();
                    registry.bind::<wl_output::WlOutput, _, _>(
                        name,
                        version.min(3),
                        qh,
                        (),
                    );
                }
                _ => {}
            }
        } else if let wl_registry::Event::GlobalRemove { name } = event {
            // v170.6 — O CENSO DAS SAÍDAS (o global que morre sai do
            // conjunto — o disable/hotplug-out veste o fio na hora)
            {
                let mut vivos = OUTPUTS_VIVOS
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                vivos.remove(&name);
            }
            publica_outputs();
        }
    }
}

// ── v160 — A SONDA DO DOUTOR (o processo de 1 tiro faz a MESMA ────────
//      pergunta que a despachante de sempre: o compositor anuncia os
//      globals de mesa? Uma conexão CURTA, um roundtrip do registry,
//      zero bind — o doctor relata o que o rig fala, nunca um chute).

/// v160 — o estado mínimo da sonda do doctor (as versões anunciadas).
struct SondaMesa {
    ext: Option<u32>,
    zext: Option<u32>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for SondaMesa {
    fn event(
        estado: &mut SondaMesa,
        _registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global { name: _, interface, version } = event {
            match interface.as_str() {
                "ext_workspace_manager_v1" => estado.ext = Some(version),
                "zext_workspace_manager_v1" => estado.zext = Some(version),
                _ => {}
            }
        }
    }
}

/// v160 — A SONDA DE MESA DO DOUTOR: conecta no display da sessão,
/// enumera o registry UMA vez e registra as versões anunciadas em
/// `workspace::PROTOCOLOS_MESA` (None/None = o compositor não fala o
/// protocolo — o labwc 0.20.3 de sempre; sem sessão Wayland idem, o
/// honesto do processo de 1 tiro). Zero bind, zero fork, ~1ms.
pub fn sonda_mesa_doctor() {
    let Ok(conn) = Connection::connect_to_env() else { return };
    let display = conn.display();
    let mut queue = conn.new_event_queue::<SondaMesa>();
    let qh = queue.handle();
    let _registry = display.get_registry(&qh, ());
    let mut sonda = SondaMesa { ext: None, zext: None };
    if queue.roundtrip(&mut sonda).is_ok() {
        workspace::sonda_mesa(sonda.ext, sonda.zext);
    }
}

/// E190 T4 — O ARRANQUE DO FIO (a janela de graça do bind): cada
/// wl_output bindado ENTREGA o estado inicial do protocolo (Geometry→
/// Mode→Scale→Done por saída) — a rajada de arranque NÃO é escolha do
/// dono, é a foto do boot (gravá-la seria o envenenamento que o gate
/// E107 matou de era: o conf recém-nascido com o default de 60 Hz).
/// A janela de 5s cobre o apply-boot e o assento do link — depois
/// dela TODO evento é gesto do dono (a MESMA gramática do laço de
/// era: a base inicial era fotografada e só MUDANÇA gravava).
fn arranque_recente() -> bool {
    static ARRANQUE: OnceLock<std::time::Instant> = OnceLock::new();
    let inicio = ARRANQUE.get_or_init(std::time::Instant::now);
    inicio.elapsed() < std::time::Duration::from_secs(5)
}

/// E190 T4 — O OUIDOR DO WL_OUTPUT: cada Mode/Scale é a ESCOLHA do
/// dono em carne de protocolo (a escolha por QUALQUER porta — o
/// wdisplays, o wlr-randr, o menu da casa — atravessa o MESMO
/// evento); o debounce de 400ms veste a rajada da troca em UM
/// save-event. A Geometry/Name/Description (posição e rótulo) não são
/// escolha persistida — o displays.conf guarda MODO.
impl Dispatch<wl_output::WlOutput, ()> for Estado {
    fn event(
        _estado: &mut Estado,
        _output: &wl_output::WlOutput,
        event: wl_output::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            wl_output::Event::Mode { .. } | wl_output::Event::Scale { .. }
                if !arranque_recente() =>
            {
                agenda_save_display();
            }
            _ => {}
        }
    }
}

// ═════════════════════════════════════════════════════════════════════════
// v161 — O PROTOCOLO DE MESAS (o binding real: ext em pé, zext de queda)
// ═════════════════════════════════════════════════════════════════════════
// A GRAMÁTICA DO PROTOCOLO (ext-workspace-v1 — o zext fala o mesmo):
//   manager → `workspace_group` (o grupo nasce por evento) e cada
//   workspace_handle nasce por `workspace_enter` NO GRUPO (o `workspace`
//   do manager anuncia o handle antes do grupo); cada handle fala
//   `name` (o <name> do rc.xml no labwc), `state` (o bitfield com
//   `active`) e `removed`. A CASA escuta: o `name` planta o mapa, o
//   `active` veste a mesa REAL (workspace::protocolo_ativa — o papel, o
//   sync e a publicação no MESMO evento) e o `removed` esquece a mesa.
// A ordem de chegada (o u32 do udata de cada handle) é o cinto do
// index para o nome que o rc.xml vivo não conhece — a MESMA lei do
// juízo puro testado no workspace.rs.

/// v161 — a próxima ordem de chegada (o udata dos workspace_handles).
fn proxima_ordem_mesa() -> u32 {
    workspace::PROTO_ORDEM.fetch_add(1, Ordering::Relaxed) as u32 + 1
}

// ── v162 — AS PONTES DE MESA (os proxies VIVOS do lado ATIVO do ────────
//      protocolo — a evidência do dump-profundo-v161: o handler de era
//      só ESCUTAVA (o state.active vestia o papel) e nenhum pedido da
//      casa efetivava a ativação NO COMPOSITOR — o DeskSet do bus
//      registrava a mesa no papel enquanto o labwc seguia na mesa dele.
//      A gramática ATIVA do ext-workspace-v1: `activate()` no handle da
//      mesa alvo + `commit()` no manager fecha o lote ATÔMICO — o
//      pedido da casa (dock, CLI, qualquer porta do bus) agora veste a
//      troca DE VERDADE; o eco `state.active` que volta confirma e o
//      protocolo_ativa idempotente engole o próprio eco (a mesma mesa
//      não move nada — a dança nunca nasce).

/// v162 — o manager de mesas que a casa tem NA MÃO (ext ou zext — o
/// dono do `commit()` que fecha todo lote de ativação).
#[derive(Clone)]
enum PonteManager {
    Ext(ws_mod::ext_workspace_manager_v1::ExtWorkspaceManagerV1),
    Zext(zext::zext_workspace_manager_v1::ZextWorkspaceManagerV1),
}

/// v162 — um workspace_handle VIVO (o dono do `activate()` da mesa dele).
#[derive(Clone)]
enum PonteMesa {
    Ext(ws_mod::ext_workspace_handle_v1::ExtWorkspaceHandleV1),
    Zext(zext::zext_workspace_handle_v1::ZextWorkspaceHandleV1),
}

/// v162 — o manager bindado (None até o registry entregar o global).
static PONTE_MANAGER: std::sync::LazyLock<
    std::sync::Mutex<Option<PonteManager>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(None));

/// v162 — os handles vivos por ordem de chegada (a MESMA chave do mapa
/// MESAS_PROTO — o juízo de index casa o handle da mesa ALVO).
static PONTES_MESA: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<u32, PonteMesa>>,
> = std::sync::LazyLock::new(|| {
    std::sync::Mutex::new(std::collections::HashMap::new())
});

/// v162 — O PEDIDO DE MESA PELO PROTOCOLO (o activate + commit da casa):
/// o DeskSet/DeskStep do bus veste O CAMINHO ATIVO — o handle da mesa
/// alvo (o MESMO juízo de index do protocolo_ativa: o nome contra o
/// rc.xml vivo, a ordem de chegada como cinto) veste `activate()` e o
/// manager fecha o lote com `commit()` (a gramática atômica do
/// ext-workspace-v1). O rc honesto: false quando o protocolo não está
/// bindado ou a mesa alvo não tem handle — a queda é o GoToDesktop do
/// próprio rc.xml (o pedido da casa é o CINTO, nunca o único caminho).
pub fn pede_mesa(n: u32) -> bool {
    let nomes = workspace::nomes_vivos();
    let alvo: Option<PonteMesa> = {
        let protos = workspace::MESAS_PROTO
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let pontes = PONTES_MESA
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        pontes
            .iter()
            .find(|(ordem, _)| {
                let nome = protos.get(ordem).and_then(|m| m.nome.clone());
                workspace::index_do_protocolo(nome.as_deref(), **ordem, &nomes) == Some(n)
            })
            .map(|(_, ponte)| ponte.clone())
    };
    let Some(ponte) = alvo else {
        eprintln!(
            "mesa: o pedido da mesa {n} SEM handle no protocolo (a queda é o bind do rc.xml — honesto no papel)"
        );
        return false;
    };
    let manager = PONTE_MANAGER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let Some(manager) = manager else {
        return false; // o protocolo caiu no caminho (o removed levou o dono)
    };
    match (&ponte, &manager) {
        (PonteMesa::Ext(h), PonteManager::Ext(m)) => {
            h.activate();
            m.commit();
        }
        (PonteMesa::Zext(h), PonteManager::Zext(m)) => {
            h.activate();
            m.commit();
        }
        // ext com zext NUNCA coexistem (o bind de um nega o outro)
        _ => return false,
    }
    eprintln!(
        "mesa: activate+commit vestiu no compositor (a mesa {n} pedida PELO PROTOCOLO — o lote atômico da casa; v162)"
    );
    true
}

impl Dispatch<ws_mod::ext_workspace_manager_v1::ExtWorkspaceManagerV1, ()> for Estado {
    // o grupo e os handles nascem de EVENTO do servidor (o udata do
    // handle é a ordem de chegada — o cinto do index)
    wayland_client::event_created_child!(Estado, ws_mod::ext_workspace_manager_v1::ExtWorkspaceManagerV1, [
        ws_mod::ext_workspace_manager_v1::EVT_WORKSPACE_GROUP_OPCODE => (ws_mod::ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1, ()),
        ws_mod::ext_workspace_manager_v1::EVT_WORKSPACE_OPCODE => (ws_mod::ext_workspace_handle_v1::ExtWorkspaceHandleV1, proxima_ordem_mesa()),
    ]);

    fn event(
        _estado: &mut Estado,
        _manager: &ws_mod::ext_workspace_manager_v1::ExtWorkspaceManagerV1,
        event: ws_mod::ext_workspace_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // v162 — O LADO ATIVO DO MANAGER: cada `workspace` que nasce é
        // uma PONTE guardada (o proxy do handle vive para o activate()
        // da casa) e o `done` fecha um lote atômico do compositor — o
        // quadro da mesa republica NO BUS na mesma fronteira.
        use ws_mod::ext_workspace_manager_v1::Event as E;
        match event {
            E::Workspace { workspace } => {
                if let Some(ordem) = workspace.data::<u32>().copied() {
                    if ordem > 0 {
                        PONTES_MESA
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(ordem, PonteMesa::Ext(workspace.clone()));
                    }
                }
            }
            E::Done => {
                workspace::republica();
            }
            _ => {}
        }
    }
}

impl Dispatch<ws_mod::ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1, ()> for Estado {
    wayland_client::event_created_child!(Estado, ws_mod::ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1, [
        ws_mod::ext_workspace_group_handle_v1::EVT_WORKSPACE_ENTER_OPCODE => (ws_mod::ext_workspace_handle_v1::ExtWorkspaceHandleV1, proxima_ordem_mesa()),
    ]);

    fn event(
        estado: &mut Estado,
        grupo: &ws_mod::ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1,
        event: ws_mod::ext_workspace_group_handle_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use ws_mod::ext_workspace_group_handle_v1::Event as E;
        match event {
            E::WorkspaceEnter { workspace } => {
                if estado.mesas_grupo.is_none() {
                    estado.mesas_grupo = Some(grupo.clone());
                }
                let ordem = workspace.data::<u32>().copied().unwrap_or(0);
                if ordem == 0 {
                    return; // sem ordem não há contrato (nunca devia)
                }
                let mut g = workspace::MESAS_PROTO
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                g.entry(ordem)
                    .or_insert_with(|| workspace::MesaProto { nome: None });
            }
            // o grupo morreu: o estado esquece a referência (o mapa
            // segue coerente pelo `removed` de cada handle) — a guarda
            // da arma veste o if (a cura collapsible_match da CI v161)
            E::Removed
                if estado.mesas_grupo.as_ref().map(|g| g.id()) == Some(grupo.id()) =>
            {
                estado.mesas_grupo = None;
            }
            _ => {}
        }
    }
}

impl Dispatch<ws_mod::ext_workspace_handle_v1::ExtWorkspaceHandleV1, u32> for Estado {
    fn event(
        _estado: &mut Estado,
        _handle: &ws_mod::ext_workspace_handle_v1::ExtWorkspaceHandleV1,
        event: ws_mod::ext_workspace_handle_v1::Event,
        ordem: &u32,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use ws_mod::ext_workspace_handle_v1::Event as E;
        match event {
            E::Name { name } => {
                let mut g = workspace::MESAS_PROTO
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                let e = g.entry(*ordem).or_insert_with(|| workspace::MesaProto {
                    nome: None,
                });
                e.nome = Some(name);
            }
            E::State {
                // O BIT `active` É A MESA REAL (o labwc troca em CADA
                // GoToDesktop/SendToDesktop — o dump v160 provou a falta
                // que a sonda passiva deixava). O arg nasce WEnum e o
                // pattern COLAPSADO com a guarda veste os DOIS juízos de
                // uma vez: só o valor CONHECIDO com o bit Active conta
                // (o unknown do servidor cai no _ — silêncio honesto,
                // a cura E0599/collapsible da CI v161)
                state: wayland_client::WEnum::Value(bits),
            } if bits.contains(ws_mod::ext_workspace_handle_v1::State::Active) => {
                let nome = workspace::MESAS_PROTO
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get(ordem)
                    .and_then(|m| m.nome.clone());
                workspace::protocolo_ativa(nome.as_deref(), *ordem);
            }
            E::Removed => {
                workspace::protocolo_morre(*ordem);
                PONTES_MESA
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(ordem);
            }
            _ => {} // capabilities/coordinates/id: a casa não pede nada
        }
    }
}

// ── v161 — O ZEXT DE QUEDA (os MESMOS braços com os tipos do gêmeo) ─────

impl Dispatch<zext::zext_workspace_manager_v1::ZextWorkspaceManagerV1, ()> for Estado {
    wayland_client::event_created_child!(Estado, zext::zext_workspace_manager_v1::ZextWorkspaceManagerV1, [
        zext::zext_workspace_manager_v1::EVT_WORKSPACE_GROUP_OPCODE => (zext::zext_workspace_group_handle_v1::ZextWorkspaceGroupHandleV1, ()),
        zext::zext_workspace_manager_v1::EVT_WORKSPACE_OPCODE => (zext::zext_workspace_handle_v1::ZextWorkspaceHandleV1, proxima_ordem_mesa()),
    ]);

    fn event(
        _estado: &mut Estado,
        _manager: &zext::zext_workspace_manager_v1::ZextWorkspaceManagerV1,
        event: zext::zext_workspace_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // v162 — o gêmeo idem: a ponte do handle + o done do lote
        use zext::zext_workspace_manager_v1::Event as E;
        match event {
            E::Workspace { workspace } => {
                if let Some(ordem) = workspace.data::<u32>().copied() {
                    if ordem > 0 {
                        PONTES_MESA
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(ordem, PonteMesa::Zext(workspace.clone()));
                    }
                }
            }
            E::Done => {
                workspace::republica();
            }
            _ => {}
        }
    }
}

impl Dispatch<zext::zext_workspace_group_handle_v1::ZextWorkspaceGroupHandleV1, ()> for Estado {
    wayland_client::event_created_child!(Estado, zext::zext_workspace_group_handle_v1::ZextWorkspaceGroupHandleV1, [
        zext::zext_workspace_group_handle_v1::EVT_WORKSPACE_ENTER_OPCODE => (zext::zext_workspace_handle_v1::ZextWorkspaceHandleV1, proxima_ordem_mesa()),
    ]);

    fn event(
        estado: &mut Estado,
        grupo: &zext::zext_workspace_group_handle_v1::ZextWorkspaceGroupHandleV1,
        event: zext::zext_workspace_group_handle_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use zext::zext_workspace_group_handle_v1::Event as E;
        match event {
            E::WorkspaceEnter { workspace } => {
                if estado.zext_grupo.is_none() {
                    estado.zext_grupo = Some(grupo.clone());
                }
                let ordem = workspace.data::<u32>().copied().unwrap_or(0);
                if ordem == 0 {
                    return;
                }
                let mut g = workspace::MESAS_PROTO
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                g.entry(ordem)
                    .or_insert_with(|| workspace::MesaProto { nome: None });
            }
            // o gêmeo idem: a guarda da arma (a cura collapsible_match)
            E::Removed
                if estado.zext_grupo.as_ref().map(|g| g.id()) == Some(grupo.id()) =>
            {
                estado.zext_grupo = None;
            }
            _ => {}
        }
    }
}

impl Dispatch<zext::zext_workspace_handle_v1::ZextWorkspaceHandleV1, u32> for Estado {
    fn event(
        _estado: &mut Estado,
        _handle: &zext::zext_workspace_handle_v1::ZextWorkspaceHandleV1,
        event: zext::zext_workspace_handle_v1::Event,
        ordem: &u32,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use zext::zext_workspace_handle_v1::Event as E;
        match event {
            E::Name { name } => {
                let mut g = workspace::MESAS_PROTO
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                let e = g.entry(*ordem).or_insert_with(|| workspace::MesaProto {
                    nome: None,
                });
                e.nome = Some(name);
            }
            E::State {
                // o MESMO pattern colapsado do gêmeo ext: o WEnum::Value
                // conhecido com o bit Active na GUARDA — o unknown do
                // servidor cai no _ de sempre (a cura E0599/collapsible
                // da CI v161)
                state: wayland_client::WEnum::Value(bits),
            } if bits.contains(zext::zext_workspace_handle_v1::State::Active) => {
                let nome = workspace::MESAS_PROTO
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get(ordem)
                    .and_then(|m| m.nome.clone());
                workspace::protocolo_ativa(nome.as_deref(), *ordem);
            }
            E::Removed => {
                workspace::protocolo_morre(*ordem);
                PONTES_MESA
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(ordem);
            }
            _ => {}
        }
    }
}

impl Dispatch<tl_mod::zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1, ()> for Estado {
    // o toplevel nasce de EVENTO do servidor: o id da casa vira o udata
    // no MESMO instante da criação (a macro é a via oficial da casa)
    wayland_client::event_created_child!(Estado, tl_mod::zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1, [
        tl_mod::zwlr_foreign_toplevel_manager_v1::EVT_TOPLEVEL_OPCODE => (tl_mod::zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1, proximo_id()),
    ]);

    fn event(
        _estado: &mut Estado,
        _manager: &tl_mod::zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1,
        event: tl_mod::zwlr_foreign_toplevel_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let tl_mod::zwlr_foreign_toplevel_manager_v1::Event::Toplevel { toplevel } = event {
            let id = toplevel.data::<u32>().copied().unwrap_or(0);
            if id == 0 {
                return; // sem id não há contrato (nunca devia acontecer)
            }
            let Some(sh) = SHARED.get() else { return };
            {
                // 1.0-110 T2 — UM lock: a lista e o anel vestem JUNTOS
                // (v170.5: a janela enumerada entra no anel — ver
                // anel_no_nascimento; a dock enxerga a janela no PRIMEIRO
                // Done do protocolo, com foco ou sem)
                let mut j = sh.janelas.lock().unwrap_or_else(|e| e.into_inner());
                j.windows.insert(id, Rec {
                    handle: toplevel,
                    app_id: String::new(),
                    title: String::new(),
                    minimized: false,
                    focused: false,
                    fullscreen: false,
                });
                anel_no_nascimento(&mut j.mru, id);
            }
            // E194 T3 — A JANELA NOVA NASCE NA MESA CORRENTE (a física do
            // labwc: todo toplevel mapeia na mesa ativa) — a tag nasce NO
            // INSTANTE do nascimento, sem esperar o foco. FORA do arranque:
            // os primeiros toplevels do fio são a ENUMERAÇÃO da sessão
            // (janelas de outras mesas inclusas) — a janela de arranque
            // fica sem tag (presumida viva, o honesto de sempre) e o foco
            // que chegar aprende a mesa dela.
            if !arranque_recente() {
                crate::workspace::nasce(id);
            }
        }
    }
}

impl Dispatch<tl_mod::zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1, u32> for Estado {
    fn event(
        estado: &mut Estado,
        handle: &tl_mod::zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1,
        event: tl_mod::zwlr_foreign_toplevel_handle_v1::Event,
        id: &u32,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use tl_mod::zwlr_foreign_toplevel_handle_v1::Event as E;
        let Some(sh) = SHARED.get() else { return };
        match event {
            E::AppId { app_id } => {
                if let Some(r) = sh.janelas.lock().unwrap_or_else(|e| e.into_inner()).windows.get_mut(id) {
                    r.app_id = app_id;
                }
            }
            E::Title { title } => {
                if let Some(r) = sh.janelas.lock().unwrap_or_else(|e| e.into_inner()).windows.get_mut(id) {
                    r.title = title;
                }
            }
            // o estado vem como ARRAY DE BYTES (0=max 1=min 2=act 3=full)
            E::State { state } => {
                let mut min = false;
                let mut act = false;
                let mut full = false;
                for byte in state {
                    match byte {
                        1 => min = true,
                        2 => act = true,
                        3 => full = true,
                        _ => {}
                    }
                }
                let efeitos;
                {
                    // 1.0-110 T2 — UM lock: a flag, o anel MRU e a lista
                    // mudam JUNTOS (o estado único)
                    let mut j = sh.janelas.lock().unwrap_or_else(|e| e.into_inner());
                    let Some(r) = j.windows.get_mut(id) else { return };
                    let era_focado = r.focused;
                    r.minimized = min;
                    r.focused = act;
                    r.fullscreen = full;
                    efeitos = efeitos_ativacao(act, era_focado);
                    if act {
                        // o anel MRU: quem ganha foco sobe para o TOPO
                        j.mru.retain(|x| *x != *id);
                        j.mru.insert(0, *id);
                    }
                }
                if efeitos.fecha_overlays {
                    // F27 (1.0-147) — A GAVETA DESCE EM TODA ATIVAÇÃO (o
                    // alargamento do E150: a evidência do dono — Alt+Tab
                    // (NextWindow) com a gaveta viva deixa a janela no
                    // FUNDO e o nwg-drawer na frente; com o gaveta_desce
                    // de era preso na TRANSIÇÃO de foco (`focou`), o
                    // cenário em que o toplevel JÁ vinha "activated" no
                    // estado do protocolo (o labwc pode conservar a
                    // bandeira enquanto o layer-shell da gaveta segura o
                    // teclado) não disparava NINGUÉM — a janela era
                    // re-ativada sem transição e o overlay ficava. Hoje
                    // TODO evento de ativação de um toplevel colhe a
                    // gaveta: idempotente por construção (o SIGTERM só
                    // veste quem está vivo — sem gaveta, zero efeito,
                    // o /proc de sempre é a única moeda).
                    crate::gaveta_desce();
                    crate::nucleo::pub_bus(&BusMsg::FechaOverlays {
                        who: format!("elite-daemon-focus:{id}"),
                    });
                }
                if efeitos.aprende_mesa {
                    // E194 T3 — TODO FOCO APRENDE A MESA (o buraco de era:
                    // o aprendizado só corria atrás do PULO sintetizado da
                    // barra — a janela aberta pelo clique da DOCK nunca era
                    // vista e TODO app ficava desk=None, "presumido na
                    // mesa corrente" para sempre: o indicador mentia e o
                    // clique saltava de mesa). O sync_fresco de sempre
                    // julga a tag da janela que SEGUE o dono; sem sync, a
                    // tag conhecida da janela focada é a prova da mesa
                    // corrente (o compositor focou = a mesa dela é a ativa)
                    workspace::aprende(*id);
                }
            }
            // o marco de consistência: publica o snapshot do momento.
            // F11 — o done da JANELA é o marco de fala do protocolo: a
            // partir daqui um conjunto de entradas vazio é "fora do
            // viewport" (a janela em outra mesa) — nunca antes
            // v170.6 — A RECONCILIAÇÃO DO desk=None: a janela enumerada
            // no arranque (sem tag) que o protocolo diz VISÍVEL mora na
            // mesa corrente a partir do PRIMEIRO done dela (o foco/visi-
            // bilidade seguinte reconcilia o resto — ver workspace.rs)
            E::Done => {
                workspace::falou(*id);
                workspace::reconcilia(*id);
                estado.publica();
            }
            // a janela FECHOU: sai do snapshot NO MESMO evento (a dock
            // remove o botão no mesmo frame — zero espaço preto)
            E::Closed => {
                {
                    // 1.0-110 T2 — UM lock: a janela sai da lista E do
                    // anel no MESMO gesto (o fantasma do anel morto)
                    let mut j = sh.janelas.lock().unwrap_or_else(|e| e.into_inner());
                    j.windows.remove(id);
                    j.mru.retain(|x| *x != *id);
                }
                // E194 T3 — a TAG da mesa morre com a janela (o mapa não
                // guarda fantasma de sessão passada)
                workspace::morre(*id);
                handle.destroy();
                estado.publica();
            }
            // F11 (1.0-130) — A PRESENÇA NA MESA ATIVA PELA JANELA: o
            // output_enter/output_leave deSTE toplevel_id é a única
            // fonte da presença (nenhum callback de state/done herda ou
            // reatribui o estado entre janelas do mesmo app_id — a cura
            // do teletransporte entre mesas da 1.0-129)
            E::OutputEnter { output } => {
                let oid = output.id().protocol_id();
                workspace::entra(*id, oid);
                // v169 — A PRESENÇA REPUBLICA NA HORA (a cura do indicador
                // congelado: o enter/leave mudava a presença da janela e
                // NINGUÉM publicava — a dock só via o quadro novo no done
                // seguinte e o marcador de app aberto mentia até lá; a
                // troca de mesa agora veste o quadro NO MESMO evento)
                estado.publica();
            }
            E::OutputLeave { output } => {
                let oid = output.id().protocol_id();
                workspace::sai(*id, oid);
                // v169 — idem o enter: o leave é a METADE da verdade
                estado.publica();
            }
            _ => {}
        }
    }
}

impl Dispatch<idle_mod::ext_idle_notifier_v1::ExtIdleNotifierV1, ()> for Estado {
    fn event(
        _estado: &mut Estado,
        _notifier: &idle_mod::ext_idle_notifier_v1::ExtIdleNotifierV1,
        _event: idle_mod::ext_idle_notifier_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

/// udata da notificação (E150 — a cadeia agora tem DOIS tempos vivos):
/// 0 = o LOCK (LOCK_MIN) · 2 = o SUSPEND de travado (E60). O tipo-1
/// (o APAGAR separado do OFF_MIN) APOSENTOU INTEIRO na E194-b T6: o
/// lock é VISÍVEL sem corte DPMS — nenhuma arma nasce mais com o
/// udata 1 e o ramo morto saiu junto (nenhum caminho morto fica
/// pendurado na casa).
impl Dispatch<idle_mod::ext_idle_notification_v1::ExtIdleNotificationV1, u8> for Estado {
    fn event(
        estado: &mut Estado,
        notif: &idle_mod::ext_idle_notification_v1::ExtIdleNotificationV1,
        event: idle_mod::ext_idle_notification_v1::Event,
        tipo: &u8,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            idle_mod::ext_idle_notification_v1::Event::Idled => match tipo {
                // v169 — O DEGRAU DA TELA (o OFF_MIN independente do menu
                // novo): APAGA as saídas pelo wlr-output-power-management
                // (o MESMO protocolo do despertar da casa — quem apaga por
                // ele religa por ele no Resumed do próprio degrau). Os
                // inibidores seguram como TODO degrau (o vídeo do navegador
                // pelo ScreenSaver novo, o jogo pelo logind — a tela NUNCA
                // apaga na cara de quem assiste/joga); o retry de 30s
                // re-julga o mundo a cada meia volta.
                1 => {
                    // v170 — O JUÍZO NOMEADO E A TRANSIÇÃO (o holder
                    // anônimo de era era o réu da espera eterna)
                    if casa_idle::julga_e_loga("tela") {
                        arma_idle_ms(30_000, 1);
                    } else {
                        eprintln!(
                            "elite-daemon: o degrau da TELA bateu (OFF_MIN) — as saídas apagam pelo wlr-output-power-management (o Resumed do degrau religa no primeiro input)"
                        );
                        apaga_telas();
                    }
                    desarma_idle(notif);
                }
                0 => {
                    // A VIGÍLIA BATEU (LOCK_MIN): os inibidores de
                    // jogo/mídia seguram (a espera é a lei); sem eles:
                    // E194-b T6 — O LOCK É VISÍVEL, SEM CORTE DPMS:
                    // APENAS o craft-lock (hyprlock) na tela — NUNCA o
                    // `wlopm --off` (o corte de era deixava o monitor
                    // sem sinal: mexer o mouse/teclar NÃO acordava a
                    // tela de desbloqueio na hora e o link renegociava;
                    // o hyprlock escurece a SUPERFÍCIE dele sozinho, sem
                    // cortar a saída). A tela só apaga de fato no sono
                    // REAL do SUSPEND_MIN (tipo 2) — e o despertar do
                    // main.rs religa tudo (o caminho de sempre).
                    // v170 — O JUÍZO NOMEADO E A TRANSIÇÃO (idem o degrau
                    // da tela: o holder NOMEADO, a linha ÚNICA por episódio)
                    if casa_idle::julga_e_loga("lock") {
                        // 1.0-110 T3 — O RETRY DE 30s (a cadeia NUNCA
                        // para: de era o inibido só LOGAVA e DESARMAVA —
                        // o lock morria junto e o dono que pausasse o
                        // jogo/mídia ficava SEM vigília nenhuma até o
                        // próximo Resumed; o relógio de 30s re-julga o
                        // mundo a cada meia volta)
                        arma_idle_ms(30_000, 0);
                    } else {
                        casa_idle::trava();
                        estado.trava_armada = true;
                        // o degrau de sempre: SUSPEND_MIN de travado (E60) —
                        // armado com o QUE FALTA, o sono acontece aos
                        // SUSPEND_MIN de OCIOSIDADE (a semântica swayidle
                        // da casa — LOCK/SUSPEND do MESMO zero; o rig
                        // provou: SUSPEND_MIN=20 com LOCK_MIN=10 nunca
                        // dormia aos 20min)
                        let conf = casa_idle::conf_vivo();
                        if conf.suspend_min > 0 {
                            arma_idle_ms(casa_idle::faltam_ms(conf.suspend_min, conf.lock_min), 2);
                        }
                    }
                    desarma_idle(notif);
                    // NÃO rearma o LOCK aqui: o timer já passou do
                    // limite — a rearmação nasce do RESUMED (o input do
                    // dono zera o relógio do compositor) ou do reset
                    // externo (E150); rearmar no Idled seria o loop
                    // imediato do lock na cara do dono.
                }
                _ => {
                    // TRAVADO há SUSPEND_MIN: dorme de verdade (E60) —
                    // 1.0-110 T3: o inibido REARMA o retry de 30s COM
                    // a trava viva (de era só desarmava calado: a
                    // cadeia MORRIA no inibidor — o dono que pausasse
                    // a mídia travado nunca mais dormia)
                    // v170 — O JUÍZO NOMEADO E A TRANSIÇÃO (o sono de
                    // travado também narra QUEM segura e SÓ na mudança)
                    if estado.trava_armada && casa_idle::julga_e_loga("sono") {
                        arma_idle_ms(30_000, 2);
                        desarma_idle(notif);
                        return; // trava_armada MANTIDA — a cadeia segue
                    }
                    if estado.trava_armada {
                        eprintln!(
                            "elite-daemon: vigília E60 — travado {}min, dormindo",
                            casa_idle::conf_vivo().suspend_min
                        );
                        // 1.0-110 T3 — A SUSPENSÃO NATIVA (o fork do
                        // systemctl morre: o journalctl -b -u
                        // systemd-logind de era registrava ZERO chamadas
                        // de suspensão — o verbo login1.Manager.Suspend
                        // desce pela conexão COMPARTILHADA, com o hyprlock
                        // DESACOPLADO e MAPEADO antes do freeze)
                        // F7 (1.0-126) — o veredito vira VOZ: o bool do
                        // suspende fala no papel quando o mergulho NÃO
                        // desceu (a vigília re-arma e o próximo ciclo
                        // re-tenta o sono)
                        if !casa_idle::suspende() {
                            eprintln!(
                                "elite-daemon: vigília E60 — o sono NÃO desceu (o veredito do suspende é falso — o próximo ciclo re-tenta)"
                            );
                        }
                    }
                    desarma_idle(notif);
                    estado.trava_armada = false;
                }
            },
            // VOLTOU da inatividade (o input acordou): o relógio do
            // compositor zera — a cadeia RENASCE inteira do LOCK (o
            // reset desarma o resto que contava velho). E194-b T6 — o
            // RELUME do Resumed morreu com o corte: a vigília NUNCA
            // apagou saída nenhuma, o DESPERTAR do main.rs (o sono de
            // verdade do logind) é quem religa tudo (o wlopm --on + o
            // assento do link + o recover/apply de sempre).
            idle_mod::ext_idle_notification_v1::Event::Resumed => {
                // v169 — O RELUME DO DEGRAU DA TELA: o input do dono acordou
                // o mundo — quem apagou pelo protocolo RELIGA pelo protocolo
                // (wlopm --on '*'; o despertar do main.rs segue como a rede
                // de sempre do sono real — ESTA aqui é a do degrau OFF_MIN)
                if *tipo == 1 {
                    acende_telas();
                    recupera_off_min();
                }
                if *tipo == 0 {
                    estado.trava_armada = false;
                }
                desarma_idle(notif);
                reseta_idle();
            }
            _ => {}
        }
    }
}

impl Dispatch<wayland_client::protocol::wl_seat::WlSeat, ()> for Estado {
    fn event(
        _estado: &mut Estado,
        _seat: &wayland_client::protocol::wl_seat::WlSeat,
        _event: wayland_client::protocol::wl_seat::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use super::anel_no_nascimento;
    use super::efeitos_ativacao;
    use super::EfeitosAtivacao;
    use super::mudanca_de_outputs;
    use crate::workspace::reconcilia_de;

    /// v170.5 — A JANELA ENUMERADA APARECE SEM FOCAR (a cura do dock que
    /// não mapeava programas abertos — o relato do dump 1.0-170.4): o
    /// anel recebe a cauda no nascimento, o foco de sempre segue no topo,
    /// a re-enumeração não duplica.
    #[test]
    fn v1705_a_janela_enumerada_entra_no_anel_sem_foco() {
        let mut anel = vec![7u32]; // a focada de sempre (topo)
        anel_no_nascimento(&mut anel, 9);
        assert_eq!(anel, vec![7, 9], "a enumerada entra na CAUDA — o focado segue no topo");
        anel_no_nascimento(&mut anel, 9);
        assert_eq!(anel, vec![7, 9], "a re-enumeração não duplica o id");
        anel_no_nascimento(&mut anel, 3);
        anel_no_nascimento(&mut anel, 21);
        assert_eq!(anel, vec![7, 9, 3, 21], "a ordem de enumeração fica preservada na cauda");
        // o foco de sempre (o State act com insert(0) — o contrato antigo
        // é intocado): a focada nova sobe para o topo por cima das caudas
        anel.retain(|x| *x != 21);
        anel.insert(0, 21);
        assert_eq!(anel, vec![21, 7, 9, 3], "o foco sobe para o topo SEM tocar o anel novo");
    }

    /// v170.6 — O CENSO DAS SAÍDAS SÓ FALA NA MUDANÇA (o fio não repete
    /// o mesmo quadro — o botão de projeção da barra veste a visibilidade
    /// por EVENTO).
    #[test]
    fn v1706_o_censo_das_saidas_so_fala_na_mudanca() {
        assert_eq!(mudanca_de_outputs(0, 1), Some(1), "o primeiro global publica");
        assert_eq!(mudanca_de_outputs(1, 1), None, "o mesmo quadro é silêncio");
        assert_eq!(mudanca_de_outputs(1, 2), Some(2), "a segunda tela pluga — o fio fala");
        assert_eq!(mudanca_de_outputs(2, 1), Some(1), "a segunda tela desce — o fio fala");
        assert_eq!(mudanca_de_outputs(3, 0), Some(0), "a sessão sem saída fala o zero");
    }

    #[test]
    fn v173_ativacao_repetida_fecha_overlays_sem_reaprender_mesa() {
        assert_eq!(
            efeitos_ativacao(true, true),
            EfeitosAtivacao {
                fecha_overlays: true,
                aprende_mesa: false,
            },
            "Alt+Tab fecha overlays mesmo se o compositor repetir activated"
        );
        assert_eq!(
            efeitos_ativacao(true, false),
            EfeitosAtivacao {
                fecha_overlays: true,
                aprende_mesa: true,
            },
            "a transição real também fecha overlays e aprende a mesa"
        );
        assert_eq!(
            efeitos_ativacao(false, false),
            EfeitosAtivacao {
                fecha_overlays: false,
                aprende_mesa: false,
            },
            "estado sem ativação não deve fechar overlays"
        );
    }

    /// v170.6 — A RECONCILIAÇÃO DO desk=None DE ARRANQUE (a lacuna da
    /// auditoria v170.5): sem tag + visível agora = a tag nasce; a
    /// taggeada e a fora do viewport NUNCA são tocadas (a casa não
    /// inventa mesa de janela escondida).
    #[test]
    fn v1706_a_reconciliacao_da_arrancada_nao_inventa_mesa() {
        assert!(
            reconcilia_de(None, Some(true)),
            "sem tag + visível: mora na mesa corrente"
        );
        assert!(
            !reconcilia_de(Some(3), Some(true)),
            "janela JÁ taggeada: nenhuma heurística reescreve (a lei v165)"
        );
        assert!(
            !reconcilia_de(None, Some(false)),
            "fora do viewport: a casa não inventa mesa (o foco/visibilidade seguinte reconcilia)"
        );
        assert!(
            !reconcilia_de(None, None),
            "o protocolo ainda não falou: nada a reconciliar"
        );
    }
}
