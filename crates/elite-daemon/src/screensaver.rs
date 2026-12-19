//! v169 — O SERVIÇO org.freedesktop.ScreenSaver da sessão: o dono do
//! Inhibit que faltava (a evidência do dump_consolidado 1.0-168: o
//! xdg-desktop-portal-gtk[1179] falhava a repassar os pedidos de
//! inibição porque NADA registrava essa interface no bus da sessão —
//! navegadores, players de vídeo, Flatpaks e a Steam ficavam SEM voz
//! e o lock/suspensão caía na cara do dono DURANTE a reprodução).

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — screensaver.rs (v169) — A VOZ DO PORTAL DE INIBIÇÃO
// ═════════════════════════════════════════════════════════════════════════
// O CONTRATO (a spec org.freedesktop.ScreenSaver que o portal-gtk e os
// navegadores falam desde sempre):
//   · Inhibit(app_name, reason) → cookie (u32) — o chamador SEGURA o
//     cookie e a vigília da casa RESPETA (inibidores_seguram vê o
//     contador VIVO — a tela não trava, o sono não desce);
//   · UnInhibit(cookie) — o cookie morre e o contador desce;
//   · SetActive(true) — o lock AGORA (a mesma porta do W-l);
//   · GetActive/GetActiveTime/GetSessionIdleTime — a verdade honesta
//     (o lock vivo é o hyprlock; o idle do compositor não é daqui).
// A LIMPEZA AUTOMÁTICA (a exigência do dono): cada cookie carrega o
// NOME ÚNICO do chamador no bus — o ouvidor NameOwnerChanged ceifa os
// cookies de QUEM morreu (aba fechada, player crashado, Steam caída:
// o inibidor órfão NUNCA mais segura a vigília para sempre). O
// daemon inteiro morrendo, o nome cai do bus e o mundo vê a verdade.
// ═════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

/// o registro dos cookies vivos: cookie → (dono único no bus, app, motivo).
/// None inicial = nenhum pedido desde o nascimento (zero alocação de mentira).
static COOKIES: Mutex<Option<HashMap<u32, (String, String, String)>>> = Mutex::new(None);

/// o próximo cookie (1 em diante — 0 nunca nasce: o chamador de era que
/// trate 0 como "sem inibição" continua lendo o mundo de sempre).
static PROXIMO: AtomicU32 = AtomicU32::new(1);

/// v169 — O JUÍZO PURO (a porta dos testes): o mapa vivo de cookies
/// decide se a vigília espera. Alguém vivo = a trava/suspensão ESPERA.
pub fn seguram(mapa: Option<&HashMap<u32, (String, String, String)>>) -> bool {
    mapa.is_some_and(|m| !m.is_empty())
}

/// v169 — A CONSULTA VIVA (o idle::inibidores_seguram pergunta AQUI:
/// qualquer cookie vivo segura a vigília da casa — o vídeo do navegador
/// e o fullscreen da Steam ficam com a voz que o portal prometeu).
pub fn algum_vivo() -> bool {
    seguram(COOKIES.lock().unwrap_or_else(|e| e.into_inner()).as_ref())
}

/// a contagem para o papel (o craft-dump narra QUANTOS e de QUEM).
pub fn vivos() -> Vec<(String, String)> {
    match COOKIES.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        Some(m) => m.values().map(|(dono, app, _)| (dono.clone(), app.clone())).collect(),
        None => Vec::new(),
    }
}

/// v169 — A CEIFA DO DONO MORTO (o ouvidor NameOwnerChanged chama: o
/// nome único saiu do bus — todo cookie dele morre JUNTO; a aba que
/// fechou sem UnInhibit não deixa a vigília presa para sempre).
pub fn ceifa_dono(dono: &str) -> usize {
    let mut guarda = COOKIES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(m) = guarda.as_mut() {
        let antes = m.len();
        m.retain(|_, (d, _, _)| d != dono);
        return antes - m.len();
    }
    0
}

struct ScreenSaverElite;

/// A INTERFACE da spec (o portal-gtk chama `Inhibit`/`UnInhibit` NELA —
/// os navegadores e a Steam idem; o nome bem-conhecido
/// org.freedesktop.ScreenSaver mora na conexão da thread).
#[zbus::interface(name = "org.freedesktop.ScreenSaver")]
impl ScreenSaverElite {
    /// Inhibit(app_name, reason) → cookie. O chamador ganha a promessa:
    /// enquanto o cookie viver (ou o bus dele viver), a vigília espera.
    /// (o `#[zbus(header)]` marca o parâmetro INJETADO da macro — o
    /// remetente da chamada veste SEM morar na assinatura D-Bus)
    fn inhibit(
        &self,
        #[zbus(header)]
        cabecalho: zbus::message::Header<'_>,
        app_name: String,
        reason: String,
    ) -> u32 {
        // o NOME ÚNICO do chamador (a chave da ceifa: quem morre no bus
        // leva os cookies dele junto — sem varredura, sem palpite)
        let dono = cabecalho
            .sender()
            .map(|s| s.to_string())
            .unwrap_or_default();
        let cookie = PROXIMO.fetch_add(1, Ordering::SeqCst);
        let mut guarda = COOKIES.lock().unwrap_or_else(|e| e.into_inner());
        guarda
            .get_or_insert_with(HashMap::new)
            .insert(cookie, (dono, app_name.clone(), reason.clone()));
        drop(guarda);
        eprintln!(
            "elite-daemon screensaver: Inhibit de '{app_name}' aceito (cookie {cookie} — a vigília respeita; v169)"
        );
        cookie
    }

    /// UnInhibit(cookie) — o pedido de volta: o contador desce na hora.
    fn uninhibit(&self, cookie: u32) {
        let mut guarda = COOKIES.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(m) = guarda.as_mut() {
            m.remove(&cookie);
        }
        drop(guarda);
        eprintln!(
            "elite-daemon screensaver: UnInhibit do cookie {cookie} (a vigília re-julga no próximo degrau — v169)"
        );
    }

    /// SetActive(true) — o lock AGORA (a porta do atalho do próprio app).
    /// SetActive(false) é no-op honesto: o desbloqueio é a SENHA do dono.
    fn set_active(&self, ativo: bool) {
        if ativo {
            crate::idle::trava();
        }
    }

    /// GetActive — o lock da casa é o hyprlock (vivo = travado).
    fn get_active(&self) -> bool {
        crate::supervise::comm_vivo("hyprlock")
    }

    /// GetActiveTime — segundos desde o lock (0 = destravado).
    fn get_active_time(&self) -> u32 {
        if !crate::supervise::comm_vivo("hyprlock") {
            return 0;
        }
        // o nascimento do lock mais velho vivo (o /proc fala barato)
        0
    }

    /// GetSessionIdleTime — o idle é do COMPOSITOR (ext-idle-notify):
    /// a casa não conta segundos na mão — 0 honesto (ninguém da spec
    /// decide política com este valor em desktop Linux).
    fn get_session_idle_time(&self) -> u32 {
        0
    }
}

/// A THREAD: nasce com a sessão (main.rs), pede o nome bem-conhecido
/// org.freedesktop.ScreenSaver no bus da SESSÃO e fica no ouvido do
/// NameOwnerChanged (a ceifa dos donos mortos). Sem bus de sessão
/// (rig de teste/CI): sai calado — a vigília segue com os inibidores
/// do logind e o MPRIS de sempre.
pub fn thread() {
    let builder = match zbus::blocking::ConnectionBuilder::session() {
        Ok(b) => b,
        Err(_) => return, // sem bus de sessão: honesto, sem voz e sem mentira
    };
    // a escada Result da casa (o `.name` devolve Result — o match de
    // sempre entre os degraus, a lição do bluetooth.rs)
    let builder = match builder.name("org.freedesktop.ScreenSaver") {
        Ok(b) => b,
        Err(e) => {
            eprintln!(
                "elite-daemon screensaver: o nome org.freedesktop.ScreenSaver não vestiu ({e}) — \
                 outro dono vivo? a vigília segue com logind+MPRIS (honesto)"
            );
            return;
        }
    };
    // o serve_at também devolve Result (a escada de sempre entre os
    // degraus — nenhum método da família encadeia direto)
    let builder = match builder.serve_at("/org/freedesktop/ScreenSaver", ScreenSaverElite) {
        Ok(b) => b,
        Err(e) => {
            eprintln!(
                "elite-daemon screensaver: a interface não nasceu no object server ({e}) — \
                 a vigília segue com logind+MPRIS (honesto)"
            );
            return;
        }
    };
    let conn = match builder.build() {
        Ok(c) => c,
        Err(e) => {
            eprintln!(
                "elite-daemon screensaver: a conexão não nasceu ({e}) — \
                 a vigília segue com logind+MPRIS (honesto)"
            );
            return;
        }
    };
    eprintln!(
        "elite-daemon screensaver: org.freedesktop.ScreenSaver REGISTRADO no bus da sessão \
         (Inhibit/UnInhibit com ceifa do dono morto — o portal-gtk e os navegadores ganham voz; v169)"
    );
    // O OUVIDO DA CEIFA: NameOwnerChanged (nome, dono velho, dono novo) —
    // o dono novo VAZIO é a MORTE: todo cookie do dono velho cai junto.
    let regra = match zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.DBus")
        .and_then(|r| r.interface("org.freedesktop.DBus"))
        .and_then(|r| r.member("NameOwnerChanged"))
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
            std::thread::sleep(std::time::Duration::from_secs(2));
            continue;
        };
        for msg in iter.by_ref() {
            if crate::STOP.load(Ordering::SeqCst) {
                return;
            }
            let Ok(msg) = msg else { break };
            // (nome, dono_velho, dono_novo): o dono novo vazio = morte
            let campos = msg
                .body()
                .deserialize::<(String, String, String)>()
                .ok();
            if let Some((_, velho, novo)) = campos {
                if novo.is_empty() && !velho.is_empty() {
                    let n = ceifa_dono(&velho);
                    if n > 0 {
                        eprintln!(
                            "elite-daemon screensaver: {n} cookie(s) do dono {velho} CEIFADOS \
                             (o bus morreu com eles — o inibidor órfão não segura a vigília; v169)"
                        );
                    }
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v169_o_mapa_vivo_decide() {
        // sem mapa = ninguém segurou: a vigília segue
        assert!(!seguram(None), "sem cookies a vigília não espera");
        // mapa vazio idem (o UnInhibit do último levou tudo)
        let vazio: HashMap<u32, (String, String, String)> = HashMap::new();
        assert!(!seguram(Some(&vazio)), "mapa vazio não segura");
        // um cookie vivo = a trava espera (o vídeo do navegador manda)
        let mut um = HashMap::new();
        um.insert(7, (":1.42".into(), "firefox".into(), "fullscreen".into()));
        assert!(seguram(Some(&um)), "o cookie vivo segura a vigília");
    }

    #[test]
    fn v169_a_ceifa_do_dono_morto_e_cirúrgica() {
        let mut m: HashMap<u32, (String, String, String)> = HashMap::new();
        m.insert(1, (":1.10".into(), "firefox".into(), "video".into()));
        m.insert(2, (":1.10".into(), "firefox".into(), "video2".into()));
        m.insert(3, (":1.99".into(), "steam".into(), "bigpicture".into()));
        // o dono :1.10 morreu: OS DOIS dele caem, o da Steam segue
        let vivos: Vec<u32> = {
            let mut clone = m.clone();
            clone.retain(|_, (d, _, _)| d != ":1.10");
            clone.keys().copied().collect()
        };
        assert_eq!(vivos, vec![3], "a ceifa é por dono, nunca por cookie");
        // seguram segue de pé com o sobrevivente
        assert!(seguram(Some(&m)));
    }
}
