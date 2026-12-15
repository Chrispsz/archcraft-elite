//! O DOUTOR da sessão: os diagnósticos por leitura direta do
//! /proc (zero fork) — o agente polkit, os residentes de era, a saúde
//! do arranque.

// ELITE · elite-daemon — doctor.rs (1.0-107.2) — O DIAGNÓSTICO EM 1 COMANDO
// ═════════════════════════════════════════════════════════════════════════
// A diretriz do ciclo ("Inovação Fora da Caixa, Alto Valor, Zero Bloat"):
// uma ferramenta de verificação rápida que inspeciona e valida TODOS os
// invariantes vitais da máquina real — o dono aperta um comando e SABE se
// a sessão está inteira, sem varrer logs a olho.
//
// AS LEIS DO DESENHO:
//   · ZERO OVERHEAD EM IDLE — o doctor NÃO mora em nenhum loop: é um
//     processo de 1 tiro que nasce, julga e MORRE (a sessão não carrega
//     um único byte a mais por causa dele);
//   · <50ms de execução no caminho feliz: D-Bus persistente do zbus
//     (zero dbus-send fork), handshake do bus.sock com teto da casa
//     (IPC_CONNECT_TETO_MS), leitura DIRETA de /proc e /sys (a escola
//     do sinal_para_comms — nenhum pgrep), e o pactl SÓ quando o
//     socket do PipeWire existe no chão (um stat decide antes do fork);
//   · as duas portas: `elite-daemon doctor` e o elo `craft-doctor`
//     (mesmo binário, o argv0 decide — um symlink no pacote, zero
//     arquivo duplicado viajando);
//   · o juízo é PURO onde dá (julga_wakeup/relatório testam sem kernel;
//     as sonda de verdade só montam o Diag e reusam o mesmo render).
//
// O QUE JULGA (os invariantes vitais da casa):
//   1. o AMBIENTE WAYLAND no D-Bus (dbus-update-activation-environment —
//      WAYLAND_DISPLAY/XDG_CURRENT_DESKTOP no systemd do usuário);
//   2. o bus.sock VIVO (handshake Hello → o snapshot de boas-vindas);
//   3. o AGENTE POLKIT ativo (lxqt-policykit-agent com o polkit-gnome de
//      queda — a leitura de /proc/<pid>/comm, sem fork);
//   4. o DONO ÚNICO das notificações (org.freedesktop.Notifications com
//      dono no session bus — o swaync supervisionado da 1.0-107);
//   5. a TABELA /proc/acpi/wakeup (a família espúria dormindo, a mão do
//      dono — PWRB/SLPB/PBTN/PS2K/LID — armada);
//   6. a SAÍDA PADRÃO do PipeWire (o socket no chão + o default NUNCA
//      auto_null — o sequestro do monitor é doença nomeada);
//   7. o GAMEMODE (informativo: o gamemoded é sob demanda — o estado é
//      a notícia, não o veredito);
//   8. a MESA da sessão (v161 · informativo, paridade com o Alt+Tab):
//      a mesa corrente do snapshot do bus, o total e os NOMES do rc.xml,
//      a COBERTURA do aprendizado (janelas com mesa conhecida), a
//      presença ativa (F11 — on_current_workspace por toplevel_id) e a
//      PERGUNTA do protocolo de mesas ao registry (ext/zext_
//      workspace_manager_v1 — o rig 1.0-160 PROVOU o labwc anunciando
//      ext v1: o daemon da sessão binda e o state.active é a verdade).
use std::io::Write;
use std::path::PathBuf;

use elite_core::ipc::{connect_bus, recv_frame, send_frame};
use elite_core::{bus_sock_path, BusMsg};

/// um veredito do doctor: ok, o nome do invariante e a nota honesta.
pub struct Diag {
    pub nome: &'static str,
    pub ok: bool,
    pub nota: String,
}

/// a mão do dono (o allowlist universal da 1.0-107.2).
fn wakeup_mao(nome: &str) -> bool {
    matches!(nome, "PWRB" | "SLPB" | "PBTN" | "PS2K" | "LID")
}

/// 1.0-108 — FORA DA MÃO DO DONO (a lei nova do /proc/acpi/wakeup): a
/// família espúria FIXA de era (XHC*/PTXH/GP*) deixava nomes FORA da
/// lista (SWUS, SWDS, GP12, GP13…) ACORDADOS sem dono — a regra agora
/// é PURA: tudo que NÃO é a mão do dono é espúrio (a mesma lei do
/// `elite-acpi-wakeup`/`craft-wake-guard` — uma lei só na casa).
fn wakeup_espurio(nome: &str) -> bool {
    !wakeup_mao(nome)
}

/// O JULGO DA TABELA (PURO — a sonda de teste alimenta tabela de mentira):
/// 1.0-108 — devolve (gatilhos espúrios ARMADOS, A MÃO DO DONO ARMADA?) —
/// saúde = família espúria dormindo E PELO MENOS UMA fonte válida do
/// dono (PWRB/SLPB/PBTN/PS2K/LID) *enabled. O falso positivo de era:
/// o julgo exigia a mão TODA armada e o desktop USB-only SEM PS2K/LID
/// no hardware nascia DOENTE no papel com a mesa sã (o PS2K *disabled
/// não é réu quando o PWRB acorda a máquina).
pub fn julga_wakeup(tabela: &str) -> (Vec<String>, bool) {
    let mut espurios = Vec::new();
    let mut mao_armada = false;
    for linha in tabela.lines() {
        let campos: Vec<&str> = linha.split_whitespace().collect();
        // a gramática do /proc/acpi/wakeup: Name S-state Status Sysfs
        // (o status é o 3º campo — o 2º é o S-state do sono)
        let &[nome, _s_state, estado, ..] = campos.as_slice() else {
            continue;
        };
        if estado != "*enabled" {
            continue; // *disabled não é réu (o PS2K ausente do hardware não conta)
        }
        if wakeup_espurio(nome) {
            espurios.push(nome.to_string()); // acordado sem dono: o dongle/PCIe da era
        } else {
            mao_armada = true; // a mão do dono armada — o despertar é DELA
        }
    }
    (espurios, mao_armada)
}

/// 1.0-109 — A SAÚDE DO DESPERTAR COM O BOTÃO DO KERNEL (a evidência do
/// dump 1.0-108: o falso positivo em `wakeup` — na placa desktop AM4 o
/// botão físico de ligar é ACPI FIXED HARDWARE e deixa o /proc/acpi/
/// wakeup SEM *enabled NENHUM quando os espúrios USB/PCIe estão
/// desligados; a tabela vazia não é doença, é o botão morando em OUTRO
/// lugar do kernel). A saúde segue a LEI PURA (zero espúrios *enabled
/// fora da allowlist) e aceita a fonte do dono ARMADA na tabela OU o
/// DRIVER do botão presente no kernel (a sonda `botao_no_kernel` —
/// as moradas dele abaixo — o hardware fixo é a fonte de sempre).
pub fn wakeup_saudavel(espurios: &[String], mao_armada: bool, botao_no_kernel: bool) -> bool {
    espurios.is_empty() && (mao_armada || botao_no_kernel)
}

/// F16.1 — AS MORADAS DO DRIVER DO BOTÃO (a prova do dump-135: no kernel
/// 7.x o driver ACPI button DEIXOU o barramento acpi e virou platform
/// driver — o dmesg fotografa `input: Power Button as /devices/platform/
/// PNP0C0C:00/input/input0` + `LNXPWRBN` (o fixo); `/sys/bus/acpi/drivers/
/// button` NÃO EXISTE mais nessas kernels e o doctor de 1.0-109 dizia
/// "o kernel não tem o driver do botão" MENTINDO — a máquina acorda
/// pelo power normalmente). As moradas, da nova para a velha:
///   · /sys/bus/platform/drivers/acpi-button — a conversão platform do
///     driver (kernel 6.11+; o nome do driver é "acpi-button")
///   · /sys/bus/platform/drivers/button — a grafia sem prefixo (futuro)
///   · /sys/bus/acpi/drivers/button — a morada de ≤6.10 (built-in OU
///     módulo — o lsmod NÃO prova nada: built-in não lista)
///   · /proc/acpi/button/power — a interface procfs das kernels antigas
pub fn botao_paths_do_kernel() -> [std::path::PathBuf; 4] {
    [
        "/sys/bus/platform/drivers/acpi-button".into(),
        "/sys/bus/platform/drivers/button".into(),
        "/sys/bus/acpi/drivers/button".into(),
        "/proc/acpi/button/power".into(),
    ]
}

/// F16.1 — O BOTÃO NO /sys/class/input (a prova INDEPENDENTE da morada do
/// driver: o kernel cria um nó de input chamado "Power Button" para o
/// PWRB (dispositivo ACPI PNP0C0C) E para o fixo PWRF (LNXPWRBN) — o
/// dmesg do dump-135 fotografa os DOIS). Puro: recebe os nomes lidos de
/// /sys/class/input/input*/name e julga — a porta dos testes.
pub fn input_tem_power_button(nomes: &[String]) -> bool {
    nomes.iter().any(|n| n.contains("Power Button"))
}

/// F16.1 — a coleta dos nomes de input VIVOS (a sonda do diag: cada
/// /sys/class/input/input*/name no chão; falha de leitura = fora da
/// lista, nunca panic).
fn nomes_de_input() -> Vec<String> {
    let mut nomes = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/sys/class/input") {
        for e in rd.flatten() {
            let nome = e.path().join("name");
            if let Ok(t) = std::fs::read_to_string(&nome) {
                nomes.push(t.trim().to_string());
            }
        }
    }
    nomes
}

/// O RELATÓRIO (PURO): render alinhado + o código de saída (0 = saúde
/// inteira, 1 = invariante quebrado — o dono vê O réu, não um dump).
pub fn relatorio(diags: &[Diag]) -> (String, i32) {
    let mut saida = String::from("── craft-doctor · os invariantes vitais da sessão ──\n");
    let mut falhas = 0usize;
    for d in diags {
        let sim = if d.ok { "✓" } else { "✗" };
        saida.push_str(&format!("  {sim} {:<12} {}\n", d.nome, d.nota));
        if !d.ok {
            falhas += 1;
        }
    }
    if falhas == 0 {
        saida.push_str("── saúde INTEIRA: os 6 invariantes vitais no ar ──\n");
    } else {
        saida.push_str(&format!("── {falhas} invariante(s) QUEBRADO(S): o réu está nomeado acima ──\n"));
    }
    (saida, i32::from(falhas > 0))
}

// ── as sondas (cada uma monta UM Diag; nenhuma panica — o honesto fala) ──

/// (1) o ambiente Wayland da sessão: o `systemctl --user
/// show-environment` é a via canônica (1.0-109 — a diretriz: validar
/// via systemctl com o fallback D-Bus na PROPRIEDADE `Environment` do
/// org.freedesktop.systemd1.Manager; a 1.0-108 lia a propriedade
/// primeiro e a queda de CLI nunca rodava) — a mesma leitura, duas
/// portas, o PAPEL primeiro.
fn diag_dbus_env(conn: &Option<zbus::blocking::Connection>) -> Diag {
    let Some(c) = conn.as_ref() else {
        return Diag {
            nome: "ambiente",
            ok: false,
            nota: "sem session bus (a sessão não existe aqui?)".into(),
        };
    };
    // 1.0-109 — O PAPEL PRIMEIRO (a diretriz da dose: o systemctl é a
    // canônica — o CLI roda em QUALQUER ambiente de sessão com o
    // systemd do usuário de pé; a PROPRIEDADE D-Bus é a queda para o
    // canto onde o binário do systemctl não mora)
    let env: std::collections::HashMap<String, String> = ambiente_do_systemctl()
        .or_else(|_| ambiente_do_dbus(c))
        .unwrap_or_default();
    let wl = env.get("WAYLAND_DISPLAY").map(String::as_str).unwrap_or("");
    let desk = env.get("XDG_CURRENT_DESKTOP").map(String::as_str).unwrap_or("");
    if !wl.is_empty() && !desk.is_empty() {
        Diag { nome: "ambiente", ok: true, nota: format!("WAYLAND_DISPLAY={wl} no D-Bus (desktop: {desk})") }
    } else {
        Diag {
            nome: "ambiente",
            ok: false,
            nota: "WAYLAND_DISPLAY/XDG_CURRENT_DESKTOP AUSENTES no D-Bus (o dbus-update-activation-environment do autostart não vestiu)".into(),
        }
    }
}

/// O PAPEL DO SYSTEMCTL (o `show-environment` KEY=VALUE) vira o MESMO
/// mapa da propriedade — o PARSE é PURO (a sonda de teste alimenta papel
/// de mentira); a saída sem nada é honesta: o mapa vazio nomeia o réu.
fn le_ambiente_do_papel(papel: &str) -> std::collections::HashMap<String, String> {
    let mut env = std::collections::HashMap::new();
    for linha in papel.lines() {
        if let Some((k, v)) = linha.split_once('=') {
            env.insert(k.to_string(), v.to_string());
        }
    }
    env
}

/// A CANÔNICA DA DOSE (1.0-109): o `systemctl --user show-environment`
/// serve o ambiente do systemd do usuário — a porta que TODO rig tem.
fn ambiente_do_systemctl() -> zbus::Result<std::collections::HashMap<String, String>> {
    use std::process::Command;
    let out = Command::new("systemctl")
        .args(["--user", "show-environment"])
        .output()
        .map_err(|e| zbus::Error::Failure(format!("systemctl --user show-environment: {e}")))?;
    if !out.status.success() {
        return Err(zbus::Error::Failure(format!(
            "systemctl --user show-environment: rc {}",
            out.status.code().unwrap_or(-1)
        )));
    }
    Ok(le_ambiente_do_papel(&String::from_utf8_lossy(&out.stdout)))
}

/// A QUEDA D-BUS (a PROPRIEDADE `Environment` do org.freedesktop.systemd1.
/// Manager — o `a{ss}` do zvariant vira o MESMO mapa do papel): o
/// canto sem o binário do systemctl continua lendo a verdade.
fn ambiente_do_dbus(
    c: &zbus::blocking::Connection,
) -> zbus::Result<std::collections::HashMap<String, String>> {
    let p = zbus::blocking::Proxy::new(
        c,
        "org.freedesktop.systemd1",
        "/org/freedesktop/systemd1",
        "org.freedesktop.systemd1.Manager",
    )?;
    let val = p.get_property::<zbus::zvariant::OwnedValue>("Environment")?;
    let mut env = std::collections::HashMap::new();
    if let zbus::zvariant::Value::Dict(d) = zbus::zvariant::Value::from(val) {
        for (k, v) in d {
            if let (Ok(k), Ok(v)) = (<String>::try_from(k), <String>::try_from(v)) {
                env.insert(k, v);
            }
        }
    }
    Ok(env)
}

/// (2) o bus.sock VIVO: o handshake da casa (Hello → o snapshot de
/// boas-vindas responde) com o teto da fundação — sem thread, o doctor
/// é 1 tiro: conecta, fala, OUVE e derruba o fio.
fn diag_bus_sock() -> Diag {
    let uid = unsafe { libc::getuid() };
    let caminho = bus_sock_path(uid);
    let Some(mut s) = connect_bus(&caminho) else {
        return Diag {
            nome: "bus.sock",
            ok: false,
            nota: format!("{} não conecta (o elite-daemon session morreu?)", caminho.display()),
        };
    };
    let _ = s.set_read_timeout(Some(std::time::Duration::from_millis(elite_core::IPC_CONNECT_TETO_MS)));
    if send_frame(&mut s, &BusMsg::Hello { who: "craft-doctor".into() }).is_err() {
        return Diag { nome: "bus.sock", ok: false, nota: "o Hello não atravessou".into() };
    }
    match recv_frame(&mut s) {
        Ok(Some(_)) => Diag {
            nome: "bus.sock",
            ok: true,
            nota: "handshake vivo (o snapshot de boas-vindas respondeu)".into(),
        },
        _ => Diag {
            nome: "bus.sock",
            ok: false,
            nota: "o bus aceita o Hello mas o snapshot não volta (fio surdo)".into(),
        },
    }
}

/// (3) o agente Polkit: a leitura de `/proc/<pid>/comm` (zero fork — a
/// escola do sinal_para_comms); o lxqt da casa com o polkit-gnome de
/// queda — SEM agente, o pkexec do usuário não tem cara.
fn diag_polkit() -> Diag {
    let uid = unsafe { libc::getuid() };
    let mut achado = "";
    if let Ok(dir) = std::fs::read_dir("/proc") {
        for e in dir.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else {
                continue;
            };
            let Ok(status) = std::fs::read_to_string(format!("/proc/{pid}/status")) else { continue };
            // o dono do agente é o usuário da sessão (Uid: no topo)
            let uid_linha = status.lines().find(|l| l.starts_with("Uid:"));
            let dono = uid_linha
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(u32::MAX);
            if dono != uid {
                continue;
            }
            let Ok(comm) = std::fs::read_to_string(format!("/proc/{pid}/comm")) else { continue };
            let comm = comm.trim();
            if comm.starts_with("lxqt-policykit-") {
                achado = "lxqt-policykit-agent";
                break;
            }
            if comm.starts_with("polkit-gnome-") {
                achado = "polkit-gnome-authentication-agent-1";
                break;
            }
        }
    }
    if achado.is_empty() {
        Diag { nome: "polkit", ok: false, nota: "NENHUM agente ativo (o pkexec fica sem cara)".into() }
    } else {
        Diag { nome: "polkit", ok: true, nota: format!("{achado} no ar") }
    }
}

/// (4) o dono único das notificações: o nome tem dono no session bus (o
/// swaync supervisionado da 1.0-107; sem dono = notificação some no vácuo).
fn diag_notifications(conn: &Option<zbus::blocking::Connection>) -> Diag {
    let Some(c) = conn.as_ref() else {
        return Diag { nome: "notify", ok: false, nota: "sem session bus".into() };
    };
    let Ok(p) = zbus::blocking::Proxy::new(
        c,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    ) else {
        return Diag { nome: "notify", ok: false, nota: "o driver do bus não atende".into() };
    };
    match p.call::<_, _, bool>("NameHasOwner", &"org.freedesktop.Notifications") {
        Ok(true) => Diag {
            nome: "notify",
            ok: true,
            nota: "org.freedesktop.Notifications tem dono (swaync único)".into(),
        },
        Ok(false) => Diag {
            nome: "notify",
            ok: false,
            nota: "NENHUM dono de org.freedesktop.Notifications (as notificações caem no vácuo)".into(),
        },
        Err(e) => Diag { nome: "notify", ok: false, nota: format!("NameHasOwner falhou: {e}") },
    }
}

/// (5) a tabela /proc/acpi/wakeup: a família espúria dormindo + a mão
/// do dono armada (o julgamento PURO é o mesmo do elite-acpi-wakeup).
fn diag_wakeup() -> Diag {
    let Ok(tabela) = std::fs::read_to_string("/proc/acpi/wakeup") else {
        return Diag {
            nome: "wakeup",
            ok: false,
            nota: "/proc/acpi/wakeup não existe (container/exótico)".into(),
        };
    };
    let (espurios, mao_armada) = julga_wakeup(&tabela);
    // 1.0-109 → F16.1 — O BOTÃO DE HARDWARE FIXO do desktop AM4 (a ACPI
    // Fixed Hardware não mora no /proc/acpi/wakeup) — a sonda cobre as
    // moradas do driver NOVAS (o kernel 7.x converteu o ACPI button em
    // PLATFORM driver: /sys/bus/platform/drivers/acpi-button) E as
    // velhas, MAIS a prova independente do /sys/class/input (o nó
    // "Power Button" do PWRB/PWRF nasce em QUALQUER barramento)
    let botao_no_kernel = botao_paths_do_kernel()
        .iter()
        .any(|p| p.exists())
        || input_tem_power_button(&nomes_de_input());
    if wakeup_saudavel(&espurios, mao_armada, botao_no_kernel) {
        let de_onde = if mao_armada {
            "PWRB/SLPB/PBTN/PS2K/LID armados"
        } else {
            "o botão do kernel (ACPI Fixed Hardware do desktop — a tabela não lista o que é fixo)"
        };
        Diag {
            nome: "wakeup",
            ok: true,
            nota: format!("toda a família fora da mão do dono dormindo · {de_onde}"),
        }
    } else {
        let mut nota = String::new();
        if !espurios.is_empty() {
            nota.push_str(&format!("espúrios ACORDADOS: {}", espurios.join(",")));
        }
        if !mao_armada && !botao_no_kernel {
            if !nota.is_empty() {
                nota.push_str(" · ");
            }
            nota.push_str("NENHUMA fonte do dono (a tabela não tem PWRB/SLPB/PBTN/PS2K/LID e o kernel não tem o driver do botão em nenhuma morada — platform/acpi/procfs/input — a máquina nem com o botão físico acorda)");
        }
        Diag { nome: "wakeup", ok: false, nota }
    }
}

/// (6) a saída padrão do PipeWire: o socket no chão + o default NUNCA
/// auto_null (o sequestro do monitor é doença nomeada). O stat do socket
/// ANTES do fork é o <50ms (sem PipeWire vivo, o pactl nem nasce).
fn diag_pipewire() -> Diag {
    let uid = unsafe { libc::getuid() };
    let socket = PathBuf::from(format!("/run/user/{uid}/pipewire-0"));
    if !socket.exists() {
        return Diag {
            nome: "áudio",
            ok: false,
            nota: "o socket do PipeWire não está no chão (o servidor morreu?)".into(),
        };
    }
    let Ok(out) = std::process::Command::new("pactl").arg("get-default-sink").output() else {
        return Diag { nome: "áudio", ok: false, nota: "o pactl não executa".into() };
    };
    let sink = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if sink.is_empty() {
        return Diag { nome: "áudio", ok: false, nota: "sem default sink (o pactl calou)".into() };
    }
    if sink.starts_with("auto_null") {
        return Diag {
            nome: "áudio",
            ok: false,
            nota: "default = auto_null (a placa viva perdeu o trono — o roteador da casa decide)".into(),
        };
    }
    Diag { nome: "áudio", ok: true, nota: format!("default: {sink}") }
}

/// (7) o GameMode (INFORMATIVO: o gamemoded é sob demanda — a ausência
/// dele é a paz, não a doença; o estado é a notícia).
fn diag_gamemode(conn_sys: &Option<zbus::blocking::Connection>) -> Diag {
    let Some(c) = conn_sys.as_ref() else {
        return Diag { nome: "gamemode", ok: true, nota: "sem system bus (informativo)".into() };
    };
    let Ok(p) = zbus::blocking::Proxy::new(
        c,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    ) else {
        return Diag { nome: "gamemode", ok: true, nota: "o driver do bus não atende (informativo)".into() };
    };
    let Ok(true) = p.call::<_, _, bool>("NameHasOwner", &"com.feralinteractive.GameMode") else {
        return Diag {
            nome: "gamemode",
            ok: true,
            nota: "gamemoded sob demanda (acorda com os jogos que o invocam — a paz)".into(),
        };
    };
    match crate::scan::gm_status(c) {
        1 => Diag { nome: "gamemode", ok: true, nota: "ATIVO (um jogo registrado segurando idle:sleep)".into() },
        _ => Diag { nome: "gamemode", ok: true, nota: "gamemoded no ar, nenhum jogo segurando".into() },
    }
}

/// A CORRIDA: monta os 8 vereditos, imprime o relatório e devolve o
/// código de saída (0 = saúde inteira).
pub fn run() -> i32 {
    let conn = zbus::blocking::Connection::session().ok();
    let conn_sys = zbus::blocking::Connection::system().ok();
    let diags = vec![
        diag_dbus_env(&conn),
        diag_bus_sock(),
        diag_polkit(),
        diag_notifications(&conn),
        diag_wakeup(),
        diag_pipewire(),
        diag_gamemode(&conn_sys),
        diag_mesa(),
    ];
    let (texto, rc) = relatorio(&diags);
    let mut stdout = std::io::stdout();
    let _ = stdout.write_all(texto.as_bytes());
    // F16 (1.0-135) — O BLOCO BOOT & GAMING (informativo, NÃO-bloqueante
    // por lei da frente 16: o boot seguro e o runtime de jogo são NOTÍCIA,
    // nunca veredito — a cura de cada pendência tem dono nomeado: o
    // elite-secureboot guiado ou a BIOS; nada aqui muda o rc do doctor)
    let _ = stdout.write_all(bloco_boot_gaming().as_bytes());
    let _ = stdout.flush();
    rc
}

/// (8) a MESA da sessão (v160 informativo → v161 O PROTOCOLO BINDADO): o
/// snapshot de boas-vindas do bus dá a mesa CORRENTE e as janelas com as
/// tags (a cobertura do aprendizado e a presença ativa do protocolo
/// F11), o rc.xml vivo dá o total e os nomes, e a sonda do registry diz
/// se o compositor anuncia o protocolo de mesas (o rig 1.0-160 provou
/// que o labwc 0.20.3-2.1 ANUNCIA ext_workspace_manager_v1 v1 — o
/// daemon da sessão binda e o state.active é a verdade; o doctor de 1
/// tiro pergunta ao registry a MESMA pergunta da despachante).
fn diag_mesa() -> Diag {
    // A SONDA PRIMEIRO (a MESMA pergunta da despachante, resposta própria:
    // o doctor é processo de 1 tiro — um roundtrip do registry, zero bind)
    crate::wayland::sonda_mesa_doctor();
    let (ext, zext) = *crate::workspace::PROTOCOLOS_MESA
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let protocolo = match (ext, zext) {
        (Some(v), _) => format!("ext_workspace_manager_v1 v{v} anunciado (o daemon da sessão BINDA — o state.active veste a mesa REAL em toda troca; v161)"),
        (None, Some(v)) => format!("zext_workspace_manager_v1 v{v} anunciado (o daemon da sessão BINDA pelo gêmeo de queda; v161)"),
        (None, None) => "ext/zext ausentes (o labwc não fala — a mesa aprendida+F11 é a verdade)".into(),
    };
    // o total e os NOMES do rc.xml VIVO (o parse puro da casa)
    let total = crate::workspace::total();
    let nomes: Vec<String> = (1..=total)
        .filter_map(crate::workspace::nome)
        .collect();
    let nomes = if nomes.is_empty() {
        format!("{total} mesas (rc.xml sem <names>)")
    } else {
        format!("{} mesas: {}", nomes.len(), nomes.join("/"))
    };
    // o SNAPSHOT de boas-vindas (a mesa corrente e as janelas taggeadas
    // da casa VIVA — o mesmo handshake do bus.sock de cima, coletando)
    let uid = unsafe { libc::getuid() };
    let mut janelas: Option<Vec<elite_core::WindowInfo>> = None;
    let mut corrente: Option<u32> = None;
    if let Some(mut s) = connect_bus(&bus_sock_path(uid)) {
        let _ = s.set_read_timeout(Some(std::time::Duration::from_millis(
            elite_core::IPC_CONNECT_TETO_MS,
        )));
        if send_frame(&mut s, &BusMsg::Hello { who: "craft-doctor".into() }).is_ok() {
            for _ in 0..10 {
                match recv_frame(&mut s) {
                    Ok(Some(BusMsg::Windows { windows })) => janelas = Some(windows),
                    Ok(Some(BusMsg::Workspace(w))) => corrente = Some(w.current),
                    Ok(_) => {}
                    _ => break, // o fio calou: o que veio é a foto
                }
                if janelas.is_some() && corrente.is_some() {
                    break;
                }
            }
        }
    }
    match (corrente, &janelas) {
        (Some(atual), Some(ws)) => {
            let com_mesa = ws.iter().filter(|w| w.desk.is_some()).count();
            let ativas = ws
                .iter()
                .filter(|w| w.on_current_workspace == Some(true))
                .count();
            Diag {
                nome: "mesa",
                ok: true,
                nota: format!(
                    "atual {atual}/{total} · {nomes} · aprendidas {com_mesa}/{} janela(s) · {ativas} na presença ativa (F11) · protocolo: {protocolo}",
                    ws.len()
                ),
            }
        }
        _ => Diag {
            nome: "mesa",
            ok: false,
            nota: format!(
                "sem o snapshot do bus (o daemon não respondeu — o réu mora no bus.sock acima) · {nomes} · protocolo: {protocolo}"
            ),
        },
    }
}

// ── F16 · O BLOCO BOOT & GAMING (informativo) ──────────────────────────
// As leis do desenho herdam o doctor de sempre: ZERO fork no caminho
// feliz (efivars/sysfs/proc lidos DIRETO — od de shell nenhum), zero
// binário externo (o sbctl NÃO é chamado: o estado vivo das efivars é
// a MESMA fonte que ele leria) e a saída é NOTÍCIA (✓/!/· — nunca ✗:
// Secure Boot desligado não é doença da SESSÃO, é escolha do boot).

/// O byte de valor de uma efivar (payload = 4 bytes de atributos +
/// valor): SecureBoot-*/SetupMode-* carregam 1 byte (1 = ligado).
/// PURO — a sonda de teste alimenta bytes de mentira.
pub fn le_efivar_flag(bytes: &[u8]) -> Option<u8> {
    match bytes {
        [_, _, _, _, v, ..] => Some(*v),
        _ => None,
    }
}

/// O render do bloco (PURO — recebe os fatos, devolve o papel).
/// F21 (1.0-141): os fatos do TRAJE EAC Linux v2 entram no papel —
/// `eac_kernel` (o pacote linux-cachyos-eac no disco) e `eac_entry`
/// (a entrada de boot materializada pelo eac-setup no ESP); a dose
/// veste sozinha, o papel AUDITA (nunca julga a máquina do dono).
// 1.0-148 CI — o too_many_arguments (8/7) do juiz novo: o papel é o
// RETRATO dos fatos da máquina — cada parâmetro é um fato nomeado que
// o dono lê; encaixotá-los num struct é pedido novo sem cura real. O
// allow veste com voz (a função é pura, o teste alimenta os 8).
#[allow(clippy::too_many_arguments)]
pub fn render_boot_gaming(
    uefi: bool,
    tpm: bool,
    secure_boot: Option<u8>,
    max_map: &str,
    userns: &str,
    icds: &[String],
    eac_kernel: bool,
    eac_entry: bool,
) -> String {
    let mut s = String::from("── boot & gaming (F16 · informativo) ──\n");
    s.push_str(if uefi {
        "  · boot        UEFI (o caminho moderno — requisito do Secure Boot)\n"
    } else {
        "  · boot        BIOS/Legacy (Secure Boot é território UEFI — reinstale em UEFI para o boot seguro)\n"
    });
    s.push_str(if tpm {
        "  · TPM 2.0     presente (o measured boot que o EAC Linux v2 exige)\n"
    } else {
        "  · TPM 2.0     ausente (ligue fTPM/PTT na BIOS — EAC Linux v2 exige; o sbctl segue sem)\n"
    });
    let sb = match secure_boot {
        Some(1) => "ativado".to_string(),
        Some(0) => "desativado (o guiado veste: elite-tune --secureboot)".to_string(),
        _ => "desconhecido (efivarfs ausente?)".to_string(),
    };
    s.push_str(&format!("  · Secure Boot {sb}\n"));
    s.push_str(&format!("  · max_map_count {max_map} (alvo 1048576 — UE5/Proton/EAC)\n"));
    s.push_str(&format!("  · userns_clone  {userns}\n"));
    if icds.is_empty() {
        s.push_str("  · Vulkan ICDs  NENHUM em /usr/share/vulkan/icd.d/ (instale o driver: sudo elite-drivers --apply)\n");
    } else {
        s.push_str(&format!("  · Vulkan ICDs  {}\n", icds.join(", ")));
    }
    // F21 — A LINHA DO TRAJE EAC (a auditoria instantânea: o que a dose
    // veste sozinha, o papel confere; quem quiser o retrato completo
    // lê o elite-eac --status — aqui é o bloco de sempre, uma linha)
    let eac = if eac_kernel && eac_entry {
        "vestido (kernel EAC + entrada de boot — Fortnite/EAC pronto)"
    } else if eac_kernel {
        "kernel presente, entrada de boot pendente (a dose veste)"
    } else {
        "pendente (veste sozinho com launcher: elite-eac --status descreve)"
    };
    s.push_str(&format!("  · traje EAC v2 {eac}\n"));
    s.push_str("── a doc da frente: /usr/local/share/elite/docs/SECUREBOOT-GAMING.md ──\n");
    s
}

/// A SONDA: junta os fatos do /sys + /proc (zero fork) e renderiza.
pub fn bloco_boot_gaming() -> String {
    let uefi = std::path::Path::new("/sys/firmware/efi").exists();
    let tpm = std::path::Path::new("/dev/tpmrm0").exists();
    // SecureBoot-*: a primeira efivar que abrir (o GUID varia por fw)
    let mut sb: Option<u8> = None;
    if let Ok(dir) = std::fs::read_dir("/sys/firmware/efi/efivars") {
        for e in dir.flatten() {
            let nome = e.file_name();
            let nome = nome.to_string_lossy();
            if !nome.starts_with("SecureBoot-") {
                continue;
            }
            if let Ok(b) = std::fs::read(e.path()) {
                sb = le_efivar_flag(&b);
                break;
            }
        }
    }
    let max_map = std::fs::read_to_string("/proc/sys/vm/max_map_count")
        .map(|t| t.trim().to_string())
        .unwrap_or_else(|_| "—".into());
    let userns = std::fs::read_to_string("/proc/sys/kernel/unprivileged_userns_clone")
        .map(|t| t.trim().to_string())
        .unwrap_or_else(|_| "n/d (kernel sem a chave — userns de fábrica)".into());
    let mut icds = Vec::new();
    if let Ok(dir) = std::fs::read_dir("/usr/share/vulkan/icd.d") {
        for e in dir.flatten() {
            let nome = e.file_name();
            let nome = nome.to_string_lossy();
            if let Some(base) = nome.strip_suffix(".json") {
                icds.push(base.to_string());
            }
        }
    }
    icds.sort();
    // F21 — OS FATOS EAC (zero fork): o kernel dedicado é um diretório
    // de módulos *-eac em /usr/lib/modules; a entrada de boot é um
    // .conf do loader do ESP (os três caminhos da casa) que nomeia o
    // linux-cachyos-eac — o eac-setup materializa os dois quando veste
    let eac_kernel = std::fs::read_dir("/usr/lib/modules")
        .map(|d| {
            d.flatten().any(|e| {
                e.file_name().to_string_lossy().ends_with("-eac")
            })
        })
        .unwrap_or(false);
    let eac_entry = ["/boot/efi", "/efi", "/boot"]
        .iter()
        .any(|esp| {
            let dir = std::path::Path::new(esp).join("loader/entries");
            std::fs::read_dir(&dir)
                .map(|d| {
                    d.flatten().any(|e| {
                        let p = e.path();
                        if p.extension().is_some_and(|x| x == "conf") {
                            std::fs::read_to_string(&p)
                                .map(|c| c.contains("linux-cachyos-eac"))
                                .unwrap_or(false)
                        } else {
                            false
                        }
                    })
                })
                .unwrap_or(false)
        });
    render_boot_gaming(uefi, tpm, sb, &max_map, &userns, &icds, eac_kernel, eac_entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diag(nome: &'static str, ok: bool, nota: &str) -> Diag {
        Diag { nome, ok, nota: nota.into() }
    }

    #[test]
    fn e108_o_julgo_da_tabela_wakeup() {
        // 1.0-108 — A LEI NOVA: todo *enabled FORA da mão do dono é
        // espúrio (SWUS/SWDS/GP12/GP13 incluídos — a família fixa de era
        // deixava-os acordados) e a saúde exige PELO MENOS UMA fonte da
        // mão armada (o desktop USB-only sem PS2K/LID não é réu)
        let (e, mao) = julga_wakeup(
            "Device  S-state   Status\n\
             XHC0      S4      *disabled\n\
             SWUS      S4      *disabled\n\
             GP12      S4      *disabled\n\
             PWRB      S4      *enabled\n\
             PS2K      S3      *disabled\n",
        );
        assert!(e.is_empty() && mao, "tabela sadia: nada fora da mão acordado, o PWRB acorda a máquina (e={e:?})");
        // o falso positivo de era CURADO: o desktop USB-only SEM PS2K/LID
        // no hardware, com o PWRB armado — é SAÚDE (o PS2K *disabled não
        // é réu; a exigência da mão TODA armada era a doença)
        let (e, mao) = julga_wakeup(
            "PWRB      S4      *enabled\n\
             PS2K      S3      *disabled\n\
             LID       S3      *disabled\n",
        );
        assert!(e.is_empty() && mao, "o PS2K/LID desarmado sem hardware não é réu (o PWRB manda)");
        // os réus nomeados: o dongle USB, a ponte PCIe e as SOBRAS de era
        let (e, mao) = julga_wakeup(
            "XHC0      S4      *enabled\n\
             GP30      S4      *enabled\n\
             SWDS      S4      *enabled\n\
             GP12      S4      *enabled\n\
             PWRB      S4      *enabled\n",
        );
        assert_eq!(e, vec!["XHC0", "GP30", "SWDS", "GP12"], "todo *enabled fora da allowlist é nomeado");
        assert!(mao, "a mão armada segue armada");
        // o DESERTO: nenhuma fonte do dono armada — a máquina nem com o
        // botão acorda (o réu que a exigência da mão TODA não via)
        let (e, mao) = julga_wakeup("XHC0      S4      *disabled\nPWRB      S4      *disabled\n");
        assert!(e.is_empty() && !mao, "sem NENHUMA mão armada o sono é armadilha");
    }

    #[test]
    fn e109_a_saude_do_wakeup_aceita_o_botao_do_kernel() {
        // A EVIDÊNCIA DO DUMP 1.0-108 (a placa desktop AM4): o botão
        // físico de ligar é ACPI FIXED HARDWARE — o /proc/acpi/wakeup
        // fica SEM *enabled NENHUM com os espúrios desligados e o
        // doctor de era nomeava a mesa sã de réu. A saúde exige ZERO
        // espúrios e aceita a mão do dono NA TABELA ou o DRIVER do
        // botão NO KERNEL
        let nenhum: Vec<String> = Vec::new();
        // a mão armada na tabela: saúde de sempre
        assert!(wakeup_saudavel(&nenhum, true, false));
        // o desktop AM4 SEM fonte na tabela mas COM o driver do botão:
        // SAÚDE (o hardware fixo é a fonte de sempre)
        assert!(wakeup_saudavel(&nenhum, false, true));
        // nem a tabela nem o kernel: a máquina nem com o botão acorda
        assert!(!wakeup_saudavel(&nenhum, false, false));
        // espúrio ACORDADO: o réu segue nomeado COM ou SEM o botão
        assert!(!wakeup_saudavel(&["XHC0".to_string()], true, true));
    }

    #[test]
    fn f16_1_o_botao_do_kernel7_mora_no_platform_bus_e_no_input() {
        // A PROVA DO DUMP-135 (rig AM4, kernel 7.3.7-cachyos-bore): o
        // dmesg fotografa `input: Power Button as /devices/platform/
        // PNP0C0C:00/input/input0` e `LNXPWRBN:00/input/input1` — o
        // driver ACPI button virou PLATFORM driver e as moradas de
        // 1.0-109 (/sys/bus/acpi/drivers/button, /proc/acpi/button/power)
        // NÃO existem mais: o doctor dizia "o kernel não tem o driver
        // do botão" e o invariante nascia QUEBRADO com a mesa sã
        let paths = botao_paths_do_kernel();
        assert!(paths.contains(&"/sys/bus/platform/drivers/acpi-button".into()),
            "a morada NOVA do kernel 6.11+ (platform driver) tem de estar na sonda");
        assert!(paths.contains(&"/sys/bus/acpi/drivers/button".into()),
            "a morada VELHA (≤6.10) segue coberta — o rig antigo não regride");
        // o input do PWRB/PWRF: o nome canônico "Power Button" em
        // QUALQUER barramento é a prova independente da morada do driver
        let com_power = ["AT Translated Set 2 keyboard".to_string(), "Power Button".to_string()];
        assert!(input_tem_power_button(&com_power));
        let sem_power = ["AULA F75 Max Keyboard".to_string(), "XCTECH Wireless-Receiver Mouse".to_string()];
        assert!(!input_tem_power_button(&sem_power));
        assert!(!input_tem_power_button(&[]));
        // o rig do dump (nenhuma entrada armada na tabela) fica SAUDÁVEL
        // com o botão do kernel — o falso positivo morre
        assert!(wakeup_saudavel(&[], false, true));
    }

    #[test]
    fn e109_o_papel_do_systemctl_vira_o_mapa_do_ambiente() {
        // o PARSE PURO do `systemctl --user show-environment` (a
        // canônica da diretriz): KEY=VALUE por linha, o resto é silêncio
        let mapa = le_ambiente_do_papel(
            "WAYLAND_DISPLAY=wayland-0
XDG_CURRENT_DESKTOP=labwc:wlroots
LIXO_SEM_IGUAL
",
        );
        assert_eq!(mapa.get("WAYLAND_DISPLAY").map(String::as_str), Some("wayland-0"));
        assert_eq!(mapa.get("XDG_CURRENT_DESKTOP").map(String::as_str), Some("labwc:wlroots"));
        assert!(!mapa.contains_key("LIXO_SEM_IGUAL"), "linha sem = não é ambiente");
        assert!(le_ambiente_do_papel("").is_empty());
    }

    #[test]
    fn e1072_o_relatorio_nomes_o_reu_e_o_codigo() {
        // saúde inteira: rc 0 e o veredito fechando
        let (txt, rc) = relatorio(&[diag("ambiente", true, "ok"), diag("bus.sock", true, "vivo")]);
        assert_eq!(rc, 0);
        assert!(txt.contains("saúde INTEIRA"), "o relatório fecha com saúde: {txt}");
        assert!(txt.contains('✓'));
        // o réu nomeado: rc 1 e o invariante quebrado na primeira linha
        let (txt, rc) = relatorio(&[diag("ambiente", true, "ok"), diag("polkit", false, "sem agente")]);
        assert_eq!(rc, 1);
        assert!(txt.contains("1 invariante(s) QUEBRADO(S)"), "{txt}");
        assert!(txt.contains('✗'), "o réu veste a marca: {txt}");
    }

    #[test]
    fn e108_as_familias_do_wakeup_sao_as_das_scripts() {
        // a lei UMA: o julgo do doctor é o MESMO do elite-acpi-wakeup (o
        // espúrio é "fora da mão do dono" — a allowlist decide, não a
        // família fixa de era; SWUS/SWDS/GP12/GP13 inclusos)
        assert!(wakeup_espurio("XHC0") && wakeup_espurio("PTXH") && wakeup_espurio("GPP8"));
        assert!(wakeup_espurio("GP30") && wakeup_espurio("X161") && wakeup_espurio("X1_1"));
        assert!(wakeup_espurio("SWUS") && wakeup_espurio("SWDS") && wakeup_espurio("GP12"));
        assert!(wakeup_espurio("PS2M"));
        assert!(!wakeup_espurio("PWRB") && !wakeup_espurio("PS2K") && !wakeup_espurio("LID"));
        assert!(!wakeup_espurio("SLPB") && !wakeup_espurio("PBTN"));
        assert!(wakeup_mao("PWRB") && wakeup_mao("SLPB") && wakeup_mao("PBTN") && wakeup_mao("PS2K") && wakeup_mao("LID"));
        assert!(!wakeup_mao("XHC0") && !wakeup_mao("PS2M"));
    }

    #[test]
    fn f16_o_byte_da_efivar_do_secure_boot() {
        // o payload da efivar SecureBoot-*: 4 bytes de atributos + O byte
        // de valor (1 = ligado, 0 = desligado) — o MESMO julgo que o
        // `od -j4 -N1` do elite-secureboot faz no shell
        assert_eq!(le_efivar_flag(&[0x07, 0, 0, 0, 1]), Some(1), "atributos + 1 = Secure Boot LIGADO");
        assert_eq!(le_efivar_flag(&[0x07, 0, 0, 0, 0]), Some(0), "atributos + 0 = Secure Boot DESLIGADO");
        assert_eq!(le_efivar_flag(&[0x07, 0, 0, 0, 1, 0xAA]), Some(1), "bytes extras atrás não mudam o valor");
        // payloads CURTOS (arquivo vazio/truncado) são None — o honesto
        // fala "desconhecido", nunca adivinha
        assert_eq!(le_efivar_flag(&[]), None);
        assert_eq!(le_efivar_flag(&[0x07, 0, 0]), None);
    }

    #[test]
    fn f16_o_bloco_boot_gaming_e_informativo_e_nomeia_a_porta() {
        // a lei da frente 16: o bloco é NOTÍCIA, nunca veredito — nenhuma
        // linha com ✗ (o réu da sessão mora no relatório de cima; o
        // Secure Boot desligado é escolha do boot, a porta de cura é o
        // elite-secureboot)
        let s = render_boot_gaming(true, true, Some(1), "1048576", "1", &["radeon".into(), "intel".into()], true, true);
        assert!(s.contains("boot & gaming (F16"), "o bloco se apresenta: {s}");
        assert!(s.contains("UEFI") && s.contains("TPM 2.0     presente"), "UEFI+TPM na primeira leitura: {s}");
        assert!(s.contains("Secure Boot ativado"), "SB ligado é notícia: {s}");
        assert!(s.contains("1048576") && s.contains("userns_clone  1"), "os dois sysctl de F16: {s}");
        assert!(s.contains("radeon, intel"), "ICDs Vulkan listados: {s}");
        assert!(!s.contains('✗'), "o bloco NUNCA marca réu (informativo): {s}");
        assert!(s.contains("SECUREBOOT-GAMING.md"), "a doc da frente no papel: {s}");
        assert!(s.contains("traje EAC v2"), "a linha EAC de F21 no papel: {s}");
        assert!(s.contains("vestido (kernel EAC + entrada de boot"), "o traje completo veste o papel: {s}");
        // o rig SEM nada: BIOS + sem TPM + SB off + sem ICDs — as portas
        // de cura nomeadas, o tom segue informativo
        let s = render_boot_gaming(false, false, Some(0), "65530", "n/d", &[], false, false);
        assert!(s.contains("BIOS/Legacy") && s.contains("TPM 2.0     ausente"), "as faltas com voz: {s}");
        assert!(s.contains("desativado (o guiado veste: elite-tune --secureboot)"), "a porta de cura do SB: {s}");
        assert!(s.contains("NENHUM em /usr/share/vulkan/icd.d/"), "sem ICDs é notícia com porta: {s}");
        assert!(!s.contains('✗'), "mesmo o rig pelado não vira réu no bloco: {s}");
        assert!(s.contains("pendente (veste sozinho com launcher"), "sem traje EAC é pendência com porta, nunca réu: {s}");
        // o canto exótico (efivarfs ausente): desconhecido, nunca chute
        let s = render_boot_gaming(true, true, None, "1048576", "1", &[], false, false);
        assert!(s.contains("desconhecido (efivarfs"), "sem efivar o doctor admite: {s}");
    }

    #[test]
    fn f21_a_linha_do_traje_eac_nas_tres_vozes() {
        // F21 (1.0-141) — o render PURO do traje EAC nas três vozes:
        // vestido (kernel + entrada), meio-vestido (kernel sem entrada —
        // a dose seguinte materializa) e pendente (a máquina sem traje,
        // a linha nomeia a porta e NUNCA vira réu — informativo de lei)
        let s = render_boot_gaming(true, true, Some(1), "1048576", "1", &[], true, true);
        assert!(s.contains("vestido (kernel EAC + entrada de boot — Fortnite/EAC pronto)"), "vestido: {s}");
        let s = render_boot_gaming(true, true, Some(1), "1048576", "1", &[], true, false);
        assert!(s.contains("kernel presente, entrada de boot pendente (a dose veste)"), "meio-vestido: {s}");
        let s = render_boot_gaming(true, true, Some(1), "1048576", "1", &[], false, false);
        assert!(s.contains("pendente (veste sozinho com launcher: elite-eac --status descreve)"), "pendente com porta: {s}");
        assert!(!s.contains('✗'), "nenhuma voz EAC é réu: {s}");
    }
}
