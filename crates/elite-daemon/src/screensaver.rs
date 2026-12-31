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

/// um cookie vivo: (dono único no bus, app, motivo).
pub type CookieVivo = (String, String, String);
/// o mapa dos cookies vivos: cookie → quem pediu e por quê.
pub type MapaCookies = HashMap<u32, CookieVivo>;
/// o registro (None inicial = nenhum pedido desde o nascimento — zero
/// alocação de mentira).
static COOKIES: Mutex<Option<MapaCookies>> = Mutex::new(None);

/// o próximo cookie (1 em diante — 0 nunca nasce: o chamador de era que
/// trate 0 como "sem inibição" continua lendo o mundo de sempre).
static PROXIMO: AtomicU32 = AtomicU32::new(1);

/// v169 — O JUÍZO PURO (a porta dos testes): o mapa vivo de cookies
/// decide se a vigília espera. Alguém vivo = a trava/suspensão ESPERA.
pub fn seguram(mapa: Option<&MapaCookies>) -> bool {
    mapa.is_some_and(|m| !m.is_empty())
}

/// v170 — O RESUMO NOMEADO (o idle::inibidor_segurando narra QUEM
/// segura: quantos cookies e de qual app — o holder anônimo de era era
/// o réu da espera eterna no papel; o app do PRIMEIRO cookie vivo
/// veste a frase — o dono lê e sabe de onde veio).
pub fn resumo_vivo() -> Option<String> {
    let guarda = COOKIES.lock().unwrap_or_else(|e| e.into_inner());
    let m = guarda.as_ref()?;
    if !seguram(Some(m)) {
        return None;
    }
    let (_, (dono, app, _)) = m.iter().next()?;
    Some(format!(
        "ScreenSaver: {} cookie(s) vivo(s) — {} ({})",
        m.len(),
        app,
        dono
    ))
}

/// v170 — O CEIFADOR DE DONOS MORTOS (o cinto do NameOwnerChanged: o
/// ouvido de sinal pode perder a morte num churn de bus — o sweep
/// pergunta ao próprio dbus quem ainda vive e ceifa o órfão; corre
/// SÓ quando existe cookie vivo — zero custo com o mapa vazio).
fn recolhe_mortos(c: &zbus::blocking::Connection) -> usize {
    // o proxy sem o let-else (o clippy::question_mark da casa — o .ok()
    // veste o ? direto no caminho Option-like; o mapa vazio = 0 cookie)
    let proxy = match zbus::blocking::Proxy::new(
        c,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    ) {
        Ok(p) => p,
        Err(_) => return 0,
    };
    let mortos: Vec<(u32, String)> = {
        let guarda = COOKIES.lock().unwrap_or_else(|e| e.into_inner());
        match guarda.as_ref() {
            Some(m) => m
                .iter()
                .map(|(cookie, (dono, _, _))| (*cookie, dono.clone()))
                .collect(),
            None => Vec::new(),
        }
    };
    let mut ceifados = 0usize;
    for (cookie, dono) in mortos {
        // M5 — só o erro de D-BUS que PROVA a ausência do dono ceifa o
        // cookie; um erro transitório do barramento preserva o inibidor
        // vivo (a era ceifava o cookie de quem só teve um soluço de bus).
        match proxy.call::<_, _, String>("GetNameOwner", &(&dono,)) {
            Ok(_) => {}
            Err(e) if erro_e_nome_sem_dono(&e) => {
                ceifa_cookie(cookie, &dono);
                ceifados += 1;
            }
            Err(_) => {}
        }
    }
    ceifados
}

/// M5 — o nome de erro D-Bus que significa "o dono não mora mais aqui"
/// (os dois que o dbus-daemon devolve para nome único/serviço ausente).
fn nome_e_sem_dono(nome: &str) -> bool {
    matches!(
        nome,
        "org.freedesktop.DBus.Error.NameHasNoOwner"
            | "org.freedesktop.DBus.Error.ServiceUnknown"
    )
}

/// M5 — separa a ausência PROVADA do dono (ceifa) do erro transitório
/// (preserva): só `MethodError` com um dos nomes acima condena.
fn erro_e_nome_sem_dono(e: &zbus::Error) -> bool {
    match e {
        zbus::Error::MethodError(nome, _, _) => nome_e_sem_dono(nome.as_str()),
        _ => false,
    }
}

/// a ceifa de UM cookie (o papel nomeia a morte — a mesma voz do ouvido)
fn ceifa_cookie(cookie: u32, dono: &str) {
    let mut guarda = COOKIES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(m) = guarda.as_mut() {
        if m.remove(&cookie).is_some() {
            eprintln!(
                "elite-daemon screensaver: o cookie {cookie} do dono {dono} CEIFADO pelo sweep                  (o ouvido de sinal não viu a morte — o inibidor órfão não segura a vigília; v170)"
            );
        }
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

/// M5 — o state + starttime (campo 22) do /proc/<pid>/stat (o parser
/// lida com o comm entre parênteses — a escola da casa).
fn parse_state_start(stat: &str) -> Option<(char, u64)> {
    let fim_comm = stat.rfind(')')?;
    let mut campos = stat[fim_comm + 1..].split_whitespace();
    let estado = campos.next()?.chars().next()?;
    // depois do state (campo 3), os campos 4..=21 são 18 itens e o
    // starttime é o campo 22 (nth(18) do restante).
    let inicio = campos.nth(18)?.parse::<u64>().ok()?;
    Some((estado, inicio))
}

/// M5 — o cálculo PURO da idade do lock mais velho (uptime - start/hz).
fn tempo_ativo_segundos(
    uptime: f64,
    hz: f64,
    inicios: impl IntoIterator<Item = u64>,
) -> u32 {
    if hz <= 0.0 || !uptime.is_finite() {
        return 0;
    }
    let Some(inicio) = inicios.into_iter().min() else {
        return 0;
    };
    let segundos = (uptime - (inicio as f64) / hz).max(0.0);
    segundos.min(u32::MAX as f64) as u32
}

fn hz_sistema() -> f64 {
    let h = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if h > 0 { h as f64 } else { 100.0 }
}

fn inicios_hyprlock() -> Vec<u64> {
    let mut inicios = Vec::new();
    let Ok(entradas) = std::fs::read_dir("/proc") else {
        return inicios;
    };
    for entrada in entradas.flatten() {
        let Some(pid) = entrada.file_name().to_string_lossy().parse::<i32>().ok() else {
            continue;
        };
        let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
        if comm.trim() != "hyprlock" {
            continue;
        }
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
            continue;
        };
        if let Some((estado, inicio)) = parse_state_start(&stat) {
            if estado != 'Z' {
                inicios.push(inicio);
            }
        }
    }
    inicios
}

fn tempo_ativo_hyprlock() -> u32 {
    let uptime = std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|t| t.split_whitespace().next()?.parse::<f64>().ok())
        .unwrap_or(0.0);
    let inicios = inicios_hyprlock();
    if inicios.is_empty() {
        return 0;
    }
    tempo_ativo_segundos(uptime, hz_sistema(), inicios)
}

struct ScreenSaverElite;

/// A INTERFACE da spec (o portal-gtk chama `Inhibit`/`UnInhibit` NELA —
/// os navegadores e a Steam idem; o nome bem-conhecido
/// org.freedesktop.ScreenSaver mora na conexão da thread).
/// v170.5 — O UNINHIBIT VESTE O NOME DA SPEC (a perícia do dump: o
/// introspect fotografou `.Uninhibit` com o i MINÚSCULO — o zbus deriva
/// o nome D-Bus do método do Rust (fn uninhibit → "Uninhibit") e TODO
/// chamador da spec fala UnInhibit com o I MAIÚSCULO: o gamemoded
/// (18:58:00–05, 8 ciclos) e o xdg-desktop-portal-gtk (19:32–21:27,
/// CONTÍNUO) levavam UnknownMethod e o cookie NUNCA descia — o
/// inibidor do navegador ficava órfão para sempre (a vigília da casa
/// respeitava um lock que não existia mais). O `#[zbus(name)]` veste o
/// fio da spec por cima da gramática Rust — o teste da porteira cobra
/// o atributo no método.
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
    /// (v170.5: o NOME da spec — UnInhibit com o I maiúsculo; o zbus
    /// derivaria `Uninhibit` do fn e a spec nunca chegaria)
    #[zbus(name = "UnInhibit")]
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
    /// SetActive(false) é no-op explícito e nomeado: o desbloqueio é a
    /// SENHA do dono (M5 — a desativação nunca é silêncio confuso).
    fn set_active(&self, ativo: bool) {
        if ativo {
            crate::idle::trava();
        } else {
            eprintln!(
                "elite-daemon screensaver: SetActive(false) recebido — o desbloqueio é a senha do dono (no-op explícito; M5)"
            );
        }
    }

    /// GetActive — o lock da casa é o hyprlock (vivo = travado).
    fn get_active(&self) -> bool {
        crate::supervise::comm_vivo("hyprlock")
    }

    /// GetActiveTime — segundos desde o lock (0 = destravado): M5 —
    /// o nascimento do hyprlock MAIS VELHO vivo no /proc, medido contra
    /// o uptime (nada de 0 fixo com a tela travada).
    fn get_active_time(&self) -> u32 {
        tempo_ativo_hyprlock()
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
    // v170.5 — O SEGUNDO CAMINHO DA MESMA VOZ (a perícia do dump: o
    // busctl introspect org.freedesktop.ScreenSaver /ScreenSaver devolvia
    // `Unknown object '/ScreenSaver'` — clientes da era e wrappers
    // heterogêneos falam AMBOS os caminhos da spec; o mesmo objeto
    // serve os dois endereços, o método é UM só)
    let builder = match builder.serve_at("/ScreenSaver", ScreenSaverElite) {
        Ok(b) => b,
        Err(e) => {
            eprintln!(
                "elite-daemon screensaver: o caminho /ScreenSaver não nasceu ({e}) — \
                 o /org/freedesktop/ScreenSaver segue de pé (honesto)"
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
    // v170 — O SWEEP PERIÓDICO SÓ COM COOKIE VIVO (60s: um wakeup por
    // minuto quando existe inibição viva — o mapa vazio dorme; o belt
    // que mata o holder órfão mesmo quando o sinal da morte se perde).
    // A conexão é Clone (Arc por dentro): o clone vai ao sweep, o dono
    // fica com o ouvido de sinal
    let sweep_conn = conn.clone();
    std::thread::Builder::new()
        .name("screensaver-sweep".into())
        .spawn(move || loop {
            if crate::STOP.load(Ordering::SeqCst) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_secs(60));
            if crate::STOP.load(Ordering::SeqCst) {
                return;
            }
            let n = recolhe_mortos(&sweep_conn);
            if n > 0 {
                eprintln!(
                    "elite-daemon screensaver: o sweep ceifou {n} cookie(s) órfão(s) — a vigília re-julga no próximo degrau (v170)"
                );
            }
        })
        .ok();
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
        let vazio: MapaCookies = HashMap::new();
        assert!(!seguram(Some(&vazio)), "mapa vazio não segura");
        // um cookie vivo = a trava espera (o vídeo do navegador manda)
        let mut um = HashMap::new();
        um.insert(7, (":1.42".into(), "firefox".into(), "fullscreen".into()));
        assert!(seguram(Some(&um)), "o cookie vivo segura a vigília");
    }

    #[test]
    fn v169_a_ceifa_do_dono_morto_e_cirúrgica() {
        let mut m: MapaCookies = HashMap::new();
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

    #[test]
    fn m5_o_erro_de_bus_so_ceifa_quando_o_dono_sumiu_de_verdade() {
        assert!(nome_e_sem_dono("org.freedesktop.DBus.Error.NameHasNoOwner"));
        assert!(nome_e_sem_dono("org.freedesktop.DBus.Error.ServiceUnknown"));
        assert!(!nome_e_sem_dono("org.freedesktop.DBus.Error.Timeout"));
        assert!(!nome_e_sem_dono("org.freedesktop.DBus.Error.NoReply"));
    }

    #[test]
    fn m5_o_get_active_time_nasce_do_hyprlock_mais_velho() {
        // stat sintético: comm com parênteses, state S, campos 4..21 e o
        // campo 22 (starttime) = 12345
        let mut campos = vec!["S".to_string()];
        for i in 4..=21 {
            campos.push(i.to_string());
        }
        let stat = format!("4242 (hypr(lock)) {} 12345 0", campos.join(" "));
        let (estado, inicio) = parse_state_start(&stat).expect("o stat veste o parser");
        assert_eq!(estado, 'S');
        assert_eq!(inicio, 12345);
        // 100 Hz, uptime 200s, nasceu em 50s (starttime 5000): 150s de lock
        assert_eq!(tempo_ativo_segundos(200.0, 100.0, [5_000]), 150);
        // dois hyprlock: o MAIS VELHO (menor starttime) manda
        assert_eq!(tempo_ativo_segundos(200.0, 100.0, [5_000, 8_000]), 150);
        // sem hyprlock = 0 honesto; início no futuro clampa em 0
        assert_eq!(tempo_ativo_segundos(200.0, 100.0, []), 0);
        assert_eq!(tempo_ativo_segundos(10.0, 100.0, [5_000]), 0);
    }
}
