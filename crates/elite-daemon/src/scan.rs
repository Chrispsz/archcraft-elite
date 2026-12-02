//! O ESCÂNER de /proc: o detector de jogo unificado (varredura sem
//! fork por tick — o comm das janelas vivas da sessão).

// ELITE · elite-daemon — scan.rs (1.0-107). A VARREDURA DE /PROC MORREU
// COM O MODO AUTOMÁTICO (a ordem do dono, diretriz 1.0-107 §6:
// "remover integralmente o modo automático… deixar o daemon LIVRE de
// varredura de processos"): a família ERE, as portas do exe/cmdline/
// environ e o bloqueio dos auxiliares do Wine (WINE_HELPER_PATS) saem
// INTEIROS com o watcher — o daemon é o orquestrador da SESSÃO (bus,
// wayland, áudio, MPRIS, vigília), nunca um detetive de processos.
// O que MORA aqui é o CLIENTE GameMode (D-Bus NATIVO — zbus blocking):
// a porta `game-notify` (o craft-game manual publica o estado REAL do
// QueryStatus no bus da sessão) e o futuro nomeado que precisar falar
// com o gamemoded SEM varrer /proc.
use zbus::blocking::Proxy;

// ── o cliente GameMode (D-Bus NATIVO — zbus blocking) ────────────────────
// F5 (1.0-124) — o gm_connect de era morreu com o game-notify: o juízo
// vivo aqui é o do DOCTOR (o gamemoded de pacote sob demanda — o estado
// do MODO DE JOGO da casa mora no game.rs, nunca neste escâner).
fn gm_proxy(c: &zbus::blocking::Connection) -> zbus::Result<Proxy<'_>> {
    Proxy::new(
        c,
        "com.feralinteractive.GameMode",
        "/com/feralinteractive/GameMode",
        "com.feralinteractive.GameMode",
    )
}

/// o veredito do gamemoded de PACOTE (o doctor pergunta): QueryStatus 1
/// = algum jogo registrado por conta própria (o modo de jogo DA CASA é
/// o AtomicBool do game.rs — este escâner é só o diagnóstico).
pub fn gm_status(c: &zbus::blocking::Connection) -> i32 {
    let Ok(p) = gm_proxy(c) else { return 0 };
    let body = (std::process::id() as i32, std::process::id() as i32, 0i32);
    p.call::<_, _, i32>("QueryStatus", &body).unwrap_or(0)
}
