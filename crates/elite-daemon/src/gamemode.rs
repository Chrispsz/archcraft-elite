//! F29 (1.0-149) — O OUVIDOR DO GAMEMODED: a sincronização bidirecional.
//!
// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — gamemode.rs (F29 · 1.0-149) — O JOGO QUE PEDE SOZINHO
// ═════════════════════════════════════════════════════════════════════════
// A DIRETRIZ DA FRENTE 29: o `gamemode` de pacote segue vivo para os
// jogos — e TODO jogo que linka a libgamemode pede o GameMode AO
// `com.feralinteractive.GameMode` do D-Bus de SESSÃO. A casa agora
// OUVE: o `ClientCount` da interface é o pulso dos clientes vivos.
//
//   · ClientCount > 0 — um jogo entrou: a pilha COMPLETA do Modo de
//     Jogo veste (governor performance + EPP + boost + DPM/clocks por
//     vendor + split_lock 0 + inibidor logind), o bus.sock acende o
//     assento da top bar no MESMO gesto — o caminho é o define de
//     sempre, com o debounce de 400ms e a idempotência F28: ZERO
//     rajada de pkexec (a lição do dossiê 20:27 veste aqui também);
//
//   · ClientCount = 0 — o último cliente saiu: SEM trava manual do
//     dono na barra, o chão volta sozinho pelo snapshot EXATO do
//     elite-power (a mão humana vence: o jogo que o DONO ligou não cai
//     com o cliente do gamemoded);
//
//   · o gamemoded ausente/morto (a leitura recusa) é SILÊNCIO honesto:
//     ninguém veste nada por um mundo que não responde — o modo manual
//     da barra segue sendo a porta de sempre.
//
// A CADÊNCIA: 2s de sonda no barramento de sessão (o mesmo regime do
// refresco MPRIS de F28 — o recenso periódico que ceifa zumbis; o
// ClientCount não emite PropertiesChanged confiável, a sonda é a voz).
// ═════════════════════════════════════════════════════════════════════════

use std::sync::atomic::Ordering;
use std::time::Duration;

use zbus::zvariant::OwnedValue;

use crate::game;

/// o pulso entre sondas (o regime do refresco MPRIS de F28: barato,
/// determinístico, sem depender do sinal que o gamemoded não emite).
const SONDA_MS: u64 = 2000;

/// o nome do serviço, o caminho e a interface do GameMode da Feral.
const SERVICO: &str = "com.feralinteractive.GameMode";
const CAMINHO: &str = "/com/feralinteractive/GameMode";
const IFACE: &str = "com.feralinteractive.GameMode";

/// F29 — a thread do ouvidor (o main session a sobe junto ao MPRIS):
/// sonda o ClientCount a cada 2s e veste/devolve pelo juízo puro; a
/// leitura que falha é silêncio — o STOP da casa desce o ouvido.
pub fn thread() {
    while !crate::STOP.load(Ordering::SeqCst) {
        if let Some(count) = le_clientcount() {
            let corrente = game::estado().active;
            let manual = game::trava_manual();
            if let Some(on) = game::engate_do_clientcount(count, corrente, manual) {
                game::engate_auto(on);
            }
        }
        // v169 — O RECONCILIADOR A CADA CICLO (o cinto do inibidor órfão:
        // a corrida de aquisição que nenhuma porta devolvia morre AQUI —
        // um fd vivo com estado inativo não sobrevive DOIS ciclos)
        game::reconcilia();
        std::thread::sleep(Duration::from_millis(SONDA_MS));
    }
}

/// A LEITURA do ClientCount no D-Bus de SESSÃO (o gamemoded mora ao
/// lado do dono, não do sistema): None = o serviço não fala (morto ou
/// ausente) — silêncio honesto, nunca erro na cara do dono.
fn le_clientcount() -> Option<u32> {
    let conn = zbus::blocking::Connection::session().ok()?;
    let proxy = zbus::blocking::Proxy::new(&conn, SERVICO, CAMINHO, IFACE).ok()?;
    // o Properties.Get da interface: (iface, nome) → variant(u32)
    let (raw,): (OwnedValue,) = proxy
        .call("Get", &(IFACE, "ClientCount"))
        .ok()?;
    let n: u32 = (&raw).try_into().ok()?;
    Some(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f29_as_constantes_do_contrato_do_gamemoded() {
        // o nome do serviço da Feral é o contrato da libgamemode — o
        // caminho e a interface carimbados no papel da casa
        assert_eq!(SERVICO, "com.feralinteractive.GameMode");
        assert_eq!(CAMINHO, "/com/feralinteractive/GameMode");
        assert_eq!(IFACE, "com.feralinteractive.GameMode");
        // a sonda de 2s: o regime do refresco MPRIS (barato e firme)
        assert_eq!(SONDA_MS, 2000);
    }
}
