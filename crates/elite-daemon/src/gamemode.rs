//! F29 (1.0-149) → v169.5 — O OUVIDOR DO GAMEMODED: a sincronização
//! bidirecional, AGORA POR EVENTO (zero tick em idle absoluto).

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — gamemode.rs (F29 · 1.0-149 → v169.5) — O JOGO QUE PEDE SOZINHO
// ═════════════════════════════════════════════════════════════════════════
// A DIRETRIZIZ DA FRENTE 29: o `gamemode` de pacote segue vivo para os
// jogos — e TODO jogo que linka a libgamemode pede o GameMode AO
// `com.feralinteractive.GameMode` do D-Bus de SESSÃO. A casa OUVE o
// ClientCount da interface — o pulso dos clientes vivos.
//
// v169.5 — O TICK MORRE, O EVENTO FICA (a auditoria de wakeups da dose
// 1.0-169.5: a sonda periódica de 2s acordava o daemon ~1.800 vezes por
// hora EM IDLE ABSOLUTO — nenhum jogo, nenhum inibidor, nada). O desenho
// novo segue a hierarquia de execução da casa:
//
//   · A VOZ PRIMÁRIA É O SINAL: o ouvido bloqueante no
//     `PropertiesChanged` do gamemoded (a lib D-Bus entrega o ClientCount
//     no momento em que ele muda — o `MessageIterator` dorme no
//     `read(2)` do socket: ZERO wakeup enquanto nada acontece);
//   · O FALLBACK É CERCADO AO JOGO VIVO: enquanto o modo de jogo está
//     ATIVO (o inibidor está aberto — há o que proteger), a sonda de
//     2s segue de pé (o gamemoded pode MORRER sem sinal nenhum e o
//     ClientCount nunca mais falaria — a sonda é a rede do jogo vivo);
//     com o jogo desligado o fallback TERMINA e o daemon volta a dormir
//     no evento — nunca um `while true; sleep` no idle absoluto;
//   · O RECONCILIADOR (v169) corre em cada evento E em cada volta do
//     fallback — o inibidor órfão continua morrendo em ≤2s.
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
// ═════════════════════════════════════════════════════════════════════════

use std::sync::atomic::Ordering;
use std::time::Duration;

use zbus::zvariant::OwnedValue;

use crate::game;

/// v169.5 — O PASSO DO FALLBACK CERCADO (a sonda de 2s SÓ enquanto o
/// modo de jogo está ATIVO — nunca no idle absoluto; o regime é o mesmo
/// da era: barato e firme).
const SONDA_MS: u64 = 2000;

/// v170.1 — O PRAZO DO SILÊNCIO (a rede do gamemoded MORTO no jogo
/// ativo): 15 falhas seguidas × o passo de 2s = 30s de serviço sem voz
/// — depois disso o engate automático devolve o chão (o inibidor
/// logind solta, o idle/sono da casa voltam a contar; o crash do
/// gamemoded — ou o do próprio jogo que matou o serviço — nunca mais
/// prende o Modo de Jogo para sempre).
pub const SILENCIO_MAX: u32 = 15;

/// o nome do serviço, o caminho e a interface do GameMode da Feral.
const SERVICO: &str = "com.feralinteractive.GameMode";
const CAMINHO: &str = "/com/feralinteractive/GameMode";
const IFACE: &str = "com.feralinteractive.GameMode";

/// v169.5 — a thread do ouvidor POR EVENTO (o main session a sobe junto
/// ao MPRIS): o `MessageIterator` bloqueante no PropertiesChanged do
/// gamemoded acorda O daemon na hora em que o ClientCount muda; cada
/// evento veste a sonda + o juízo + o reconciliador. O fallback de 2s
/// só nasce ENQUANTO o jogo está ativo (a rede do gamemoded morto) —
/// com o jogo desligado o daemon dorme no socket: zero tick em idle.
pub fn thread() {
    let Ok(conn) = zbus::blocking::Connection::session() else {
        return; // sem bus de sessão: o modo manual da barra segue
    };
    let regra = match zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(SERVICO)
        .and_then(|r| r.interface("org.freedesktop.DBus.Properties"))
        .and_then(|r| r.member("PropertiesChanged"))
        .map(|r| r.build())
    {
        Ok(r) => r,
        Err(_) => return,
    };
    loop {
        if crate::STOP.load(Ordering::SeqCst) {
            return;
        }
        let Ok(mut iter) =
            zbus::blocking::MessageIterator::for_match_rule(regra.clone(), &conn, Some(64))
        else {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        };
        for msg in iter.by_ref() {
            if crate::STOP.load(Ordering::SeqCst) {
                return;
            }
            if msg.is_err() {
                break; // o bus caiu: respira e re-assina
            }
            // a voz do gamemoded: sonda UMA vez + o juízo de sempre
            sonda_e_julga();
            fallback_enquanto_ativo();
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

/// v169.5 — A SONDA + O JUÍZO (o corpo de sempre, sem o loop de era):
/// lê o ClientCount UMA vez e veste/devolve a pilha pelo juízo puro.
fn sonda_e_julga() {
    julga_com(le_clientcount());
}

/// v170.1 — O JUÍZO com a LEITURA NA MÃO (o fallback de era re-consultava
/// o D-Bus dentro do sonda_e_julga — duas leituras por volta; a leitura
/// chega UMA vez e alimenta o juízo E o contador de silêncio).
fn julga_com(leitura: Option<u32>) {
    if let Some(count) = leitura {
        let corrente = game::estado().active;
        let manual = game::trava_manual();
        if let Some(on) = game::engate_do_clientcount(count, corrente, manual) {
            game::engate_auto(on);
        }
    }
    // v169 — o reconciliador em cada evento (o cinto do inibidor órfão)
    game::reconcilia();
}

/// v170.1 — O JUÍZO PURO DO SILÊNCIO (a porta dos testes): leitura
/// `None` (o gamemoded não fala — morto ou sem resposta) com o jogo
/// ATIVO vestido PELO D-BUS e SEM trava manual do dono: o contador de
/// falhas seguidas fala — SILENCIO_MAX × o passo de 2s devolve o chão
/// (`Some(false)`); qualquer leitura viva, o modo manual ou o jogo nem
/// ativo é `None` (o mundo não pede nada — silêncio honesto de sempre).
pub fn julga_silencio(silencio: u32, leitura: Option<u32>, corrente: bool, manual: bool) -> Option<bool> {
    if leitura.is_some() {
        return None; // o mundo fala: nada a curar
    }
    if !corrente || manual {
        return None; // nada vestido pelo D-Bus / a mão do dono vence
    }
    (silencio >= SILENCIO_MAX).then_some(false)
}

/// v169.5 — O FALLBACK CERCADO AO JOGO VIVO: a sonda de 2s só corre
/// ENQUANTO o modo de jogo está ATIVO (o inibidor aberto — há o que
/// proteger; o gamemoded pode morrer sem sinal e o ClientCount nunca
/// mais falaria). Com o jogo desligado o loop TERMINA na hora — o
/// daemon nunca gasta tick no idle absoluto.
/// v170.1 — O SILÊNCIO TEM PRAZO: as leituras `None` seguidas contam
/// (o gamemoded morto no meio do jogo — ou morto junto com o jogo que
/// crashou na marra) e SILENCIO_MAX devolve o chão pelo engate
/// automático (o inibidor solta; a mão do dono — a trava manual —
/// NUNCA é desvestida por silêncio de serviço).
fn fallback_enquanto_ativo() {
    let mut silencio: u32 = 0;
    while game::estado().active && !crate::STOP.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(SONDA_MS));
        if crate::STOP.load(Ordering::SeqCst) {
            return;
        }
        let leitura = le_clientcount();
        silencio = match leitura {
            Some(_) => 0,
            None => silencio.saturating_add(1),
        };
        // o prazo do serviço morto (a mão do dono vence o silêncio)
        if let Some(off) = julga_silencio(silencio, leitura, game::estado().active, game::trava_manual()) {
            eprintln!(
                "elite-daemon: o gamemoded não responde há {silencio} sonda(s) — o Modo de Jogo do D-Bus devolve o chão (v170.1: o crash do serviço nunca prende o inibidor para sempre)"
            );
            game::engate_auto(off);
        }
        julga_com(leitura);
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
        // v169.5: o passo do fallback CERCADO (a sonda só com jogo vivo)
        assert_eq!(SONDA_MS, 2000);
        // v170.1: o prazo do silêncio é o 30s da casa (15 × 2s)
        assert_eq!(SILENCIO_MAX, 15);
        assert_eq!(SILENCIO_MAX as u64 * SONDA_MS, 30_000);
    }

    #[test]
    fn v1695_o_passo_do_fallback_e_o_da_era() {
        // a régua do fallback não mudou — o que mudou é ONDE ele corre
        // (só com o modo ATIVO; o idle absoluto dorme no evento)
        const { assert!(SONDA_MS >= 1000, "o fallback é espaçado — nunca um spin") };
    }

    #[test]
    fn v1701_o_silencio_tem_prazo_e_a_mao_do_dono_vence() {
        // o serviço morto no jogo ativo SEM trava manual: abaixo do
        // prazo é silêncio; no prazo (e depois) devolve o chão
        assert_eq!(julga_silencio(0, None, true, false), None);
        assert_eq!(julga_silencio(14, None, true, false), None, "14 falhas = 28s — ainda nada");
        assert_eq!(julga_silencio(SILENCIO_MAX, None, true, false), Some(false), "15 falhas = 30s — o chão devolve");
        assert_eq!(julga_silencio(99, None, true, false), Some(false), "o silêncio nunca estoura o contador");
        // a leitura VIVA (o mundo fala) nunca fala nada — o ClientCount manda
        assert_eq!(julga_silencio(99, Some(1), true, false), None);
        // a MÃO DO DONO (a trava manual) vence o silêncio do serviço
        assert_eq!(julga_silencio(99, None, true, true), None);
        // o jogo nem ativo: nada a desvestir
        assert_eq!(julga_silencio(99, None, false, false), None);
    }
}
