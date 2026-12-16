//! A REDE no fio: o ouvidor iwd + systemd-networkd (D-Bus puro, POR
//! EVENTO) — a ethernet viva vence, o offline é tipado, a barra só
//! assina o push.

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — network.rs (E195 T2 → E200 F2) — A REDE NATIVA DA CASA
// ═════════════════════════════════════════════════════════════════════════
// A DIRETRIZ E200 (1.0-118 · arquitetura de serviços da ISO): a rede é
// 100% do userspace do systemd + iwd — pacotes de repo oficial, ZERO
// daemon de terceiro na pilha (o ConnMan e o wpa_supplicant aposentam
// da mesma forma que o NetworkManager de era). O daemon segue o ÚNICO
// ouvidor do estado (a mesma escola de sempre: o censo NASCE no arranque
// e cada sinal do mundo externo vale um censo NOVO — a barra e a dock
// só assinam o push do bus; ZERO polling, ZERO belt de fork).
//
// OS DOIS DONOS DE VERDADE no system bus:
//   · iwd (serviço "net.connman.iwd" — o nome de bus é histórico, o
//     dono é o iwd): o rádio Wi-Fi. ObjectManager.GetManagedObjects
//     no "/" devolve as Stations (net.connman.iwd.Station: State =
//     connected/disconnected/connecting/disconnecting/roaming ·
//     ConnectedNetwork = object path) e as Networks (Name = o SSID).
//     O iwd NÃO faz DHCP na casa (main.conf: EnableNetworkConfiguration
//     = false) — quem veste IP é o networkd;
//   · systemd-networkd ("org.freedesktop.network1"): o link e o IP.
//     Manager.ListLinks() → a(iso) (ifindex · ifname · path) e
//     Manager.DescribeLink(ifindex) → s JSON (Name · OperationalState ·
//     Addresses[] com Family==2 = IPv4) — o MESMO contrato que o
//     networkctl --json bebe, documentado no vtable do networkd-bus.
//
// OS SINAIS (a malha do ouvido): DUAS match rules, uma por remetente —
// TODO PropertiesChanged do iwd (a station conectando, a rede nascendo)
// e do networkd (o link ganhando carrier, o DHCP vestindo o endereço,
// o OperationalState mudando) vale um censo NOVO → publica SE MUDOU (o
// idempotente cala o chatty).
//
// O JUÍZO é PURO (a porta dos testes): o censo devolve a lista de
// links (nome · tipo · estado operacional · ip) + a foto do Wi-Fi do
// iwd (estado · SSID) e `julga_links` veste o contrato tipado SEM saber
// de D-Bus — a ethernet routable/degraded vence (a lei de sempre: cabo
// é o caminho de menor dúvida), senão o Wi-Fi conectado com link vivo,
// senão o Offline tipado (o botão NUNCA some — offline é um estado, não
// ausência).
// ═════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;

use elite_core::{BusMsg, NetworkKind, NetworkState, WifiEstado};
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

/// o estado vivo (None = o mundo nunca falou — sem snapshot, sem mentira).
static NET: std::sync::Mutex<Option<NetworkState>> = std::sync::Mutex::new(None);

/// o estado para o snapshot de boas-vindas (None = rede ausente/calada).
pub fn estado() -> Option<NetworkState> {
    NET.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// O TIPO do link pelo NOME da interface (a classificação de kernel:
/// `en*`/`eth*` é cabo, `wl*` é o sem fio — o resto não é a rede do
/// ícone da casa).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoLink {
    Cabo,
    Wifi,
}

/// UM link do networkd (a forma PURA que o juízo veste — sem D-Bus no
/// tipo, os testes alimentam a lista direta).
#[derive(Debug, Clone, PartialEq)]
pub struct LinkFoto {
    /// o nome da interface ('enp7s0'/'wlp5s0' — o TOOLTIP fala, o ícone
    /// NUNCA veste o nome cru de hardware)
    pub nome: String,
    /// a classificação pelo nome (cabo | sem fio)
    pub tipo: TipoLink,
    /// o OperationalState do networkd (networkctl(1)): "routable" =
    /// rota viva · "degraded" = IP sem gateway · "carrier" = L2 sem IP
    /// · "off"/"no-carrier"/"dormant" = silêncio
    pub operacional: String,
    /// o primeiro IPv4 do DescribeLink (None = sem IP vestido)
    pub ip: Option<String>,
}

/// A FOTO do Wi-Fi do iwd (a Station viva: o estado de conexão + o SSID
/// da rede conectada — a forma PURA dos testes).
/// F24 (1.0-144) — O RÁDIO DE VERDADE: o `powered` é o
/// net.connman.iwd.Device.Powered (o LED da placa — o juízo do ícone do
/// MEIO SELECIONADO lê daqui, mesmo com o cabo vencendo o assento).
#[derive(Debug, Clone, PartialEq)]
pub struct WifiFoto {
    /// o State da Station iwd: "connected" | "disconnected" |
    /// "connecting" | "disconnecting" | "roaming"
    pub estado: String,
    /// o SSID da rede conectada (None = sem rede conectada)
    pub ssid: Option<String>,
    /// F24 — o Powered do Device (None = o objeto Device não falou:
    /// rig sem rádio ou iwd de era — a barra não palpite)
    pub powered: Option<bool>,
    /// v162 — O SINAL REAL 0-100 da interface conectada (o /proc/net/
    /// wireless lido pelo NOME do Device; None sem leitura)
    pub sinal: Option<u8>,
}

/// E200 F2 — o link do networkd está VIVO? ("routable" = rota vestida;
/// "degraded" = IP sem gateway confirmado — para o ÍCONE da casa é
/// REDE VIVA do mesmo jeito: o dono lê o cabo aceso; "carrier" é L2
/// sem IP — meio-caminho, nunca veste ícone de conectado).
pub fn link_vivo(operacional: &str) -> bool {
    matches!(operacional, "routable" | "degraded")
}

/// O JUÍZO PURO (a porta dos testes): a lista de links do networkd + a
/// foto do Wi-Fi do iwd viram o contrato tipado. A ETHERNET viva vence
/// (a lei da dose — cabo é o caminho de menor dúvida, o Wi-Fi não rouba
/// o assento de quem tem fio), senão o Wi-Fi da iwd CONECTADO com link
/// vivo veste o SSID no rótulo, senão o Offline tipado (o botão NUNCA
/// desaparece — estado offline é um estado).
pub fn julga_links(links: &[LinkFoto], wifi: Option<&WifiFoto>) -> NetworkState {
    // F24 — A FOTO DO RÁDIO viaja NO QUADRO INTEIRO (a evidência do
    // dump-143: cabo E Wi-Fi vivos ao mesmo tempo — o vencedor Cabo
    // deixava o glifo do MEIO Wi-Fi mentindo 'desligado' para um rádio
    // LIGADO e conectado; o Powered/SSID da foto é do RÁDIO, nunca do
    // vencedor do assento)
    let radio = wifi_estado(wifi);
    for l in links {
        if l.tipo == TipoLink::Cabo && link_vivo(&l.operacional) {
            // a ETHERNET vence NA HORA (a lei: cabo > sem fio)
            return NetworkState {
                kind: NetworkKind::Cabo,
                label: None,
                iface: non_empty(&l.nome),
                ip: l.ip.clone(),
                wifi: radio,
            };
        }
    }
    // o Wi-Fi: a station do iwd CONECTADA + o link wl do networkd vivo
    // (sem a foto do link o veredito do iwd veste sozinho — o juízo
    // nunca esconde a rede que o rádio já confirmou)
    let wifi_vivo = match wifi {
        Some(w) if w.estado == "connected" => {
            let wl = links.iter().find(|l| l.tipo == TipoLink::Wifi);
            match wl {
                Some(l) => link_vivo(&l.operacional),
                None => true,
            }
        }
        _ => false,
    };
    if wifi_vivo {
        let wl = links.iter().find(|l| l.tipo == TipoLink::Wifi);
        return NetworkState {
            kind: NetworkKind::Wifi,
            // o rótulo vazio é AUSENTE no juízo puro (o iwd às vezes
            // entrega Name = "" — o contrato nunca mente, qualquer que
            // seja a porta que montou a foto)
            label: wifi.and_then(|w| w.ssid.as_deref()).and_then(non_empty),
            iface: wl.map(|l| l.nome.clone()).filter(|n| !n.is_empty()),
            ip: wl.and_then(|l| l.ip.clone()),
            wifi: radio,
        };
    }
    NetworkState {
        kind: NetworkKind::Offline,
        label: None,
        iface: None,
        ip: None,
        wifi: radio,
    }
}

/// F24 — A FOTO DO RÁDIO no contrato (None sem rádio/sem iwd: a barra
/// nunca palpite o que o mundo não falou).
/// v162 — O SINAL REAL no bolso: quando a station está conectada, o
/// /proc/net/wireless do kernel veste a régua 0-100 (link/70 do
/// cfg80211 — a leitura mais barata e mais universal da casa; o
/// StationDiagnostic do iwd é a via chatty de sempre).
fn wifi_estado(wifi: Option<&WifiFoto>) -> Option<WifiEstado> {
    wifi.map(|w| {
        let conectado = w.estado == "connected";
        WifiEstado {
            powered: w.powered.unwrap_or(false),
            conectado,
            ssid: w.ssid.clone(),
            sinal: if conectado { w.sinal } else { None },
        }
    })
}

/// v162 — O SINAL REAL da interface conectada (0-100): o /proc/net/
/// wireless do kernel em texto puro (a coluna de link quality "n/70"
/// do cfg80211 — o parse é o juízo PURO testado; None sem linha/sem
/// leitura — o ícone da barra cai na escada de era, nunca mente).
pub fn sinal_do_proc(texto: &str, iface: &str) -> Option<u8> {
    for linha in texto.lines().skip(2) {
        // "wlp3s0: 0000   48.  -62.  -96." — o nome cola o ':' e a
        // qualidade vive na 2ª coluna como "n." (o /70 implícito do
        // cfg80211 — a régua wext de sempre)
        let mut campos = linha.split_whitespace();
        let nome = campos.next()?;
        if nome.trim_end_matches(':') != iface {
            continue;
        }
        let _status = campos.next();
        let qualidade = campos.next()?;
        let n: f64 = qualidade.trim_end_matches('.').parse().ok()?;
        // a régua da casa: link/70 clampado em 0-100 (a escada do
        // cfg80211 de sempre — 70 é o teto mágico do wext)
        let pct = (n / 70.0 * 100.0).round();
        if !pct.is_finite() || pct < 0.0 || pct > 100.0 {
            return None;
        }
        return Some(pct as u8);
    }
    None
}

/// v162 — A LEITURA viva do sinal da interface (None quando o kernel
/// não fala — o /proc/net/wireless sem linha da iface é silêncio).
fn le_sinal(iface: &str) -> Option<u8> {
    sinal_do_proc(&std::fs::read_to_string("/proc/net/wireless").ok()?, iface)
}

/// string vazia vira None (o contrato não mente com "")
fn non_empty(s: &str) -> Option<String> {
    if s.is_empty() {
        None
    } else {
        Some(s.to_string())
    }
}

/// publica o estado no bus (e guarda para o snapshot da boas-vindas).
fn publica(st: NetworkState) {
    *NET.lock().unwrap_or_else(|e| e.into_inner()) = Some(st.clone());
    crate::nucleo::pub_bus(&BusMsg::Network(st));
}

/// o CENSO: os links do networkd + a station do iwd viram o contrato
/// (cada fonte calada contribui com a parte dela — o mundo sem iwd ou
/// sem networkd é honesto no que viu, nunca palpite).
fn censo(c: &zbus::blocking::Connection) -> Option<NetworkState> {
    let links = links_do_networkd(c).unwrap_or_default();
    let wifi = foto_wifi_iwd(c);
    Some(julga_links(&links, wifi.as_ref()))
}

/// F33 (1.0-153) — A REVALIDAÇÃO PÓS-SONO (a cura do ícone CINZENTO do
/// despertar: depois do suspend/resume o PropertiesChanged do iwd/
/// networkd pode NÃO disparar — o networkd atravessou o sono com a
/// visão do link INALTERADA, o fio cabeado está de pé mas NINGUÉM
/// republica, e a barra segue com o Offline pré-sono no assento). A
/// revalidação força o CENSO + a PUBLICAÇÃO INCONDICIONAL (a
/// idempotência calada é da ESCUTA de `ouve` — aqui QUEM manda é o
/// despertar: o quadro viaja MESMO igual, a barra ressincroniza o
/// assento na hora). Cada chamador abre a PRÓPRIA conexão de system
/// bus (a convenção dos fios de rede da casa — nada de conexão
/// atravessando o sono de ninguém).
pub fn revalida_pos_sono(c: &zbus::blocking::Connection) {
    if let Some(st) = censo(c) {
        eprintln!(
            "elite-daemon: rede revalidada pós-sono ({} — o quadro republica INCONDICIONAL e o ícone da barra ressincroniza; F33)",
            match st.kind {
                NetworkKind::Cabo => "cabo vivo",
                NetworkKind::Wifi => "Wi-Fi vivo",
                NetworkKind::Offline => "offline",
            }
        );
        publica(st);
    }
}

/// OS LINKS do systemd-networkd: ListLinks (a(iso) — ifindex · ifname ·
/// path) + DescribeLink(ifindex) → JSON (Name · OperationalState ·
/// Addresses[Family==2] = o IPv4 do tooltip). Err = networkd ausente no
/// system bus (rig de fora da dose: a foto fica com o iwd sozinho).
fn links_do_networkd(c: &zbus::blocking::Connection) -> Option<Vec<LinkFoto>> {
    let manager = zbus::blocking::Proxy::new(
        c,
        "org.freedesktop.network1",
        "/org/freedesktop/network1",
        "org.freedesktop.network1.Manager",
    )
    .ok()?;
    let lista: Vec<(i32, String, OwnedObjectPath)> =
        manager.call("ListLinks", &()).ok()?;
    let mut fotos = Vec::new();
    for (idx, nome, _) in lista {
        let tipo = if nome.starts_with("en") || nome.starts_with("eth") {
            TipoLink::Cabo
        } else if nome.starts_with("wl") {
            TipoLink::Wifi
        } else {
            continue; // lo/veth/docker/VM não são a rede do ícone
        };
        // o DescribeLink devolve o JSON do networkctl --json: o MESMO
        // contrato documentado do vtable (a casa não inventa parser)
        let desc: String = manager.call("DescribeLink", &(idx)).ok()?;
        let (operacional, ip) = parse_describe_link(&desc);
        fotos.push(LinkFoto {
            nome,
            tipo,
            operacional,
            ip,
        });
    }
    Some(fotos)
}

/// UM campo do JSON do DescribeLink: OperationalState (s) + o primeiro
/// IPv4 de Addresses (Family==2 — os bytes viram o texto do tooltip).
fn parse_describe_link(desc: &str) -> (String, Option<String>) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(desc) else {
        return (String::new(), None);
    };
    let operacional = v
        .get("OperationalState")
        .and_then(|o| o.as_str())
        .unwrap_or_default()
        .to_string();
    let ip = v.get("Addresses").and_then(|a| a.as_array()).and_then(|arr| {
        arr.iter().find_map(|end| {
            let familia = end.get("Family").and_then(|f| f.as_i64())?;
            if familia != 2 {
                return None; // AF_INET só (o IPv6 não é o tooltip de sempre)
            }
            let bytes = end.get("Address").and_then(|b| b.as_array())?;
            let oct: Option<Vec<u8>> =
                bytes.iter().map(|o| o.as_u64().map(|n| n as u8)).collect();
            let oct = oct?;
            if oct.len() != 4 {
                return None;
            }
            Some(format!("{}.{}.{}.{}", oct[0], oct[1], oct[2], oct[3]))
        })
    });
    (operacional, ip)
}

/// A FOTO do Wi-Fi do iwd: GetManagedObjects no "/" (o ObjectManager
/// DELE) — a Station com State + ConnectedNetwork, a Network conectada
/// com Name (o SSID). None = iwd ausente (rig só-cabo: honesto).
fn foto_wifi_iwd(c: &zbus::blocking::Connection) -> Option<WifiFoto> {
    let objs: HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>> =
        zbus::blocking::Proxy::new(
            c,
            "net.connman.iwd",
            "/",
            "org.freedesktop.DBus.ObjectManager",
        )
        .ok()?
        .call("GetManagedObjects", &())
        .ok()?;
    // a STATION viva (a primeira — o desktop de casa tem um rádio) + o
    // DEVICE dela (F24: o Powered do rádio mora no net.connman.iwd.Device
    // — o LED da placa que o ícone do meio selecionado lê)
    let mut foto = WifiFoto {
        estado: String::new(),
        ssid: None,
        powered: None,
        sinal: None,
    };
    let mut conectada: Option<OwnedObjectPath> = None;
    // v162 — o NOME do Device (a interface do kernel: a chave do
    // /proc/net/wireless — o sinal real da foto)
    let mut nome_iface: Option<String> = None;
    for (path, ifaces) in &objs {
        if let Some(device) = ifaces.get("net.connman.iwd.Device") {
            if let Some(p) = device.get("Powered").and_then(|v| v.downcast_ref::<bool>().ok()) {
                foto.powered = Some(p);
            }
            if let Some(n) = device.get("Name").and_then(|v| v.downcast_ref::<String>().ok()) {
                nome_iface = Some(n.clone());
            }
        }
        let Some(station) = ifaces.get("net.connman.iwd.Station") else {
            continue;
        };
        if let Some(estado) = station.get("State").and_then(|v| v.downcast_ref::<String>().ok()) {
            foto.estado = estado.clone();
        }
        if let Some(rede) = station.get("ConnectedNetwork") {
            // o path EMPRESTADO do Value veste o Owned (o zvariant só
            // downcasta o ObjectPath<'_> — a conversão é do dono); o Str
            // é o fallback dos firmwares que mandam o path como string
            if let Ok(p) = rede.downcast_ref::<zbus::zvariant::ObjectPath>() {
                conectada = Some(OwnedObjectPath::from(p.clone()));
            } else if let Ok(s) = rede.downcast_ref::<zbus::zvariant::Str>() {
                conectada = Some(OwnedObjectPath::try_from(s.as_str()).ok()?);
            }
        }
        let _ = path;
    }
    if foto.estado.is_empty() {
        return None; // sem station (rig sem rádio) — não é rede, é silêncio
    }
    // o SSID da rede conectada (a Network apontada pela station)
    if let Some(rede) = conectada {
        if let Some(ifaces) = objs.get(&rede) {
            if let Some(network) = ifaces.get("net.connman.iwd.Network") {
                if let Some(nome) = network.get("Name").and_then(|v| v.downcast_ref::<String>().ok())
                {
                    foto.ssid = Some(nome.clone()).filter(|n| !n.is_empty());
                }
            }
        }
    }
    // v162 — O SINAL REAL da interface conectada (o kernel fala no
    // /proc/net/wireless pelo nome do Device — a régua 0-100 da casa)
    if foto.estado == "connected" {
        if let Some(nome) = nome_iface.as_deref() {
            foto.sinal = le_sinal(nome);
        }
    }
    Some(foto)
}

/// UM ouvido (a match rule de UM remetente): TODO sinal do dono vale
/// censo NOVO — o idempotente cala o chatty (a publicação só veste na
/// mudança REAL do contrato).
///
/// BB-F15-07 (Frente 15 · 1.0-134) — O FIM DO SPIN NA QUEDA DO BUS: a era
/// engolia o Err do iterator com `continue` DENTRO do for — quando o
/// system bus caía (iwd/networkd reiniciando) o iterator devolvia Err
/// em rajada e o fio queimava 100% de CPU num loop apertado SEM SONO.
/// O juízo agora: Err QUEBRA o for, o fio RESPIRA 2s e RENASCE o
/// ouvidor INTEIRO (conexão nova + match rule nova — o serviço que
/// voltou é atendido de novo, não só silenciado).
fn ouve(remetente: &str) {
    let regra = match zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(remetente)
        .map(|r| r.build())
    {
        Ok(r) => r,
        Err(_) => return,
    };
    loop {
        if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let Ok(c) = zbus::blocking::Connection::system() else {
            std::thread::sleep(std::time::Duration::from_secs(2));
            continue;
        };
        let Ok(mut iter) =
            zbus::blocking::MessageIterator::for_match_rule(regra.clone(), &c, Some(16))
        else {
            std::thread::sleep(std::time::Duration::from_secs(2));
            continue;
        };
        for msg in iter.by_ref() {
            if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                return;
            }
            // BB-F15-07 — a queda do bus QUEBRA o ouvido (nunca `continue`:
            // o Err em rajada era o spin de 100% de CPU de era)
            let Ok(_msg) = msg else { break };
            // TODO sinal do dono daquela match rule é notícia de rede
            // (o PropertiesChanged do iwd é a station conectando; o do
            // networkd é o DHCP vestindo — nenhum filtro de membro:
            // censo completo, o idempotente publica SÓ a mudança)
            if let Some(nova) = censo(&c) {
                let mudou = *NET.lock().unwrap_or_else(|e| e.into_inner()) != Some(nova.clone());
                if mudou {
                    publica(nova);
                }
            }
        }
        // o bus caiu (EOF/Err): respira ANTES de renascer — o spin de
        // era nascia exatamente AQUI, no re-entro imediato do for morto
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}

/// A THREAD: o ouvidor da rede nativa. Nasce com o CENSO (o frame 0 da
/// barra já veste a verdade) e abre DOIS ouvidos — um por remetente
/// (iwd e networkd), cada sinal do mundo vale censo NOVO e o publica
/// SE MUDOU (o idempotente cala o chatty; zero polling, zero fork).
pub fn thread() {
    let Ok(c) = zbus::blocking::Connection::system() else {
        return; // sem system bus o mundo é honesto: nenhum snapshot
    };
    if let Some(st) = censo(&c) {
        publica(st);
    }
    // DOIS ouvidos, DOIS fios: cada match rule bloqueia no próprio
    // iterator — o iwd e o networkd nunca esperam um ao outro (cada
    // ouvido cria a PRÓPRIA conexão no loop de renascimento BB-F15-07)
    std::thread::Builder::new()
        .name("rede-iwd".into())
        .spawn(move || ouve("net.connman.iwd"))
        .ok();
    ouve("org.freedesktop.network1");
}

/// F24 (1.0-144) — O RÁDIO PELO FIO: Powered = false/true no
/// net.connman.iwd.Device DIRETO no D-Bus (a mesma porta que o iwctl
/// usa — o LED da placa apaga DE VERDADE: o iwd veste o rfkill
/// interno, a associação paralela morre na hora). O estado novo volta
/// SOZINHO pelo PropertiesChanged do ouvido (o censo publica a foto
/// nova SEM snapshot pedido — o ícone veste no mesmo gesto). Err =
/// SEM PALPITE (a falha ganha VOZ no papel do chamador, o rádio fica).
pub fn set_radio(on: bool) -> bool {
    let Ok(c) = zbus::blocking::Connection::system() else {
        return false;
    };
    // o Device do GetManagedObjects (a primeira interface
    // net.connman.iwd.Device do censo — o desktop de casa tem um rádio)
    let objs: HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>> =
        match zbus::blocking::Proxy::new(
            &c,
            "net.connman.iwd",
            "/",
            "org.freedesktop.DBus.ObjectManager",
        ) {
            Ok(p) => match p.call("GetManagedObjects", &()) {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("elite-daemon: o rádio não vestiu — o iwd não respondeu ({e})");
                    return false;
                }
            },
            Err(e) => {
                eprintln!("elite-daemon: o rádio não vestiu — proxy do iwd ({e})");
                return false;
            }
        };
    let device = objs.iter().find(|(_, ifaces)| ifaces.contains_key("net.connman.iwd.Device"));
    let Some((path, _)) = device else {
        eprintln!("elite-daemon: o rádio não vestiu — nenhum net.connman.iwd.Device no ar (rig sem Wi-Fi?)");
        return false;
    };
    // o Properties.Set no Device (Powered bool — o contrato do iwd)
    let props = match zbus::blocking::Proxy::new(
        &c,
        "net.connman.iwd",
        path.as_ref(),
        "org.freedesktop.DBus.Properties",
    ) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("elite-daemon: o rádio não vestiu — proxy das properties ({e})");
            return false;
        }
    };
    let valor: zbus::zvariant::Value = zbus::zvariant::Value::Bool(on);
    match props.call::<_, _, ()>("Set", &("net.connman.iwd.Device", "Powered", valor)) {
        Ok(()) => {
            eprintln!(
                "elite-daemon: rádio Wi-Fi {} pelo D-Bus do iwd (Powered={} — o LED veste de verdade)",
                if on { "LIGADO" } else { "DESLIGADO" },
                on
            );
            // o censo NA HORA (o PropertiesChanged chega pelo ouvido,
            // mas o dono não espera o eco: a foto nova publica já)
            if let Some(nova) = censo(&c) {
                publica(nova);
            }
            true
        }
        Err(e) => {
            eprintln!("elite-daemon: o iwd recusou o Powered do rádio ({e}) — o rádio segue como está");
            false
        }
    }
}

/// F29 (1.0-149) — O CABO PELO FIO (o DIREITO da barra quando o meio
/// ativo é o cabo — a evidência do dump de 3h50: a internet caía no
/// fio e a interface SEGURAVA a rota padrão sem porta de saída). O
/// verbo é o `networkctl down/up` do systemd-networkd na interface
/// cabeada: a rota cai com o link (o Wi-Fi assume NA HORA — o juízo
/// de sempre do censo re-veste o assento) e o `up` devolve o fio ao
/// ar. O CAMINHO: o daemon corre como o DONO da sessão — o polkit
/// 50-elite-network.rules autoriza a action manage-links para o
/// wheel ativo SEM senha (o networkctl veste sem agente). A INTERFACE
/// alvo nasce do chão: down = o link cabo VIVO do estado corrente (o
/// que segura a rota); up = o PRIMEIRO link cabo do ListLinks (o que
/// está no chão, mesmo caído — o nome não muda entre up/down). O
/// estado volta SOZINHO pelos eventos do networkd (o ouvidor do
/// censo); o censo explícito de cortesia veste a foto nova já.
pub fn set_ethernet(on: bool) -> bool {
    let Ok(c) = zbus::blocking::Connection::system() else {
        return false;
    };
    // o alvo: o link CABO do chão (o vivo primeiro — é quem segura a
    // rota; senão QUALQUER cabo do ListLinks — o up devolve o fio)
    let links = links_do_networkd(&c).unwrap_or_default();
    let alvo = {
        // o estado corrente tem o cabo vivo? (o iface da rota)
        let vivo = NET
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .filter(|st| st.kind == NetworkKind::Cabo)
            .and_then(|st| st.iface.clone());
        match vivo {
            Some(iface) => Some(iface),
            None => links
                .iter()
                .find(|l| l.tipo == TipoLink::Cabo)
                .map(|l| l.nome.clone()),
        }
    };
    let Some(iface) = alvo else {
        eprintln!(
            "elite-daemon: o cabo não vestiu — nenhum link cabeado no chão do networkd (rig sem fio?)"
        );
        return false;
    };
    // o verbo do networkctl (o polkit da casa autoriza o wheel sem
    // senha — a action manage-links; sem o binário a falha ganha VOZ)
    let verbo = if on { "up" } else { "down" };
    let saida = std::process::Command::new("networkctl")
        .args([verbo, &iface])
        .output();
    match saida {
        Ok(o) if o.status.success() => {
            eprintln!(
                "elite-daemon: cabo {verbo} pelo networkctl na {iface} ({} — a rota segue o link: o Wi-Fi assume/na hora; os eventos do networkd re-vestem o ícone)",
                if on { "o fio voltou ao ar" } else { "a rota caiu com o link" }
            );
            // o censo de cortesia (os eventos do networkd chegam pelo
            // ouvidor — o idempotente publica SÓ a mudança)
            if let Some(nova) = censo(&c) {
                publica(nova);
            }
            true
        }
        Ok(o) => {
            eprintln!(
                "elite-daemon: networkctl {verbo} {iface} terminou rc={} (o polkit 50-elite-network recusou? — o cabo segue como está)",
                o.status.code().unwrap_or(-1)
            );
            false
        }
        Err(e) => {
            eprintln!("elite-daemon: networkctl indisponível ({e}) — o cabo segue como está");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── v162 — O SINAL REAL (o juízo puro do /proc/net/wireless) ──────

    #[test]
    fn v162_o_sinal_do_proc_veste_a_regua_0_100() {
        // o papel clássico do kernel: 2 linhas de cabeçalho + a iface
        // com a qualidade "48." (o /70 implícito do cfg80211)
        let papel = "Inter-| sta-|   Quality        |   Discarded packets               | Missed | WE\n\
                     face | tus | link level noise |  nwid  crypt   frag  retry   misc | beacon | 22\n\
                     wlp3s0: 0000   48.  -62.  -96.       0      0      0      0      0        0\n";
        assert_eq!(sinal_do_proc(papel, "wlp3s0"), Some(69), "48/70 ≈ 69%");
        // a régua clampa no teto (70/70 == 100%)
        let cheio = "a b c d\n0 0 0 0\nwlan0: 0000   70.  -40.  -95.  0 0 0 0 0 0\n";
        assert_eq!(sinal_do_proc(cheio, "wlan0"), Some(100));
        // a interface ERRADA é silêncio (a linha do outro nome não veste)
        assert_eq!(sinal_do_proc(papel, "wlan0"), None, "sem linha da iface = None honesto");
        // o lixo numérico é silêncio (nunca palpite)
        let lixo = "a b\n0 0\nwlp3s0: 0000   abc.  -62.  -96.\n";
        assert_eq!(sinal_do_proc(lixo, "wlp3s0"), None);
        // o vazio é silêncio
        assert_eq!(sinal_do_proc("", "wlp3s0"), None);
        // o sinal SÓ viaja CONECTADO (a foto desconectada não carrega
        // leitura nenhuma — o wifi_estado veste o None)
        let foto = WifiFoto {
            estado: "disconnected".into(),
            ssid: Some("Casa".into()),
            powered: Some(true),
            sinal: Some(80),
        };
        let st = julga_links(&[], Some(&foto));
        assert_eq!(st.wifi.unwrap().sinal, None, "desconectado = sem sinal no contrato");
    }

    fn link(nome: &str, tipo: TipoLink, operacional: &str) -> LinkFoto {
        LinkFoto {
            nome: nome.to_string(),
            tipo,
            operacional: operacional.to_string(),
            ip: None,
        }
    }

    fn link_ip(nome: &str, tipo: TipoLink, operacional: &str, ip: Option<&str>) -> LinkFoto {
        LinkFoto {
            nome: nome.to_string(),
            tipo,
            operacional: operacional.to_string(),
            ip: ip.map(str::to_string),
        }
    }

    fn wifi(estado: &str, ssid: Option<&str>) -> WifiFoto {
        WifiFoto {
            estado: estado.to_string(),
            ssid: ssid.map(str::to_string),
            powered: Some(true),
            sinal: None,
        }
    }

    /// F24 — a foto com o rádio APAGADO (Powered=false: o LED da placa
    /// desligado — o ícone do meio Wi-Fi lê DAQUI, nunca do vencedor)
    fn wifi_radio(powered: bool, estado: &str, ssid: Option<&str>) -> WifiFoto {
        WifiFoto {
            estado: estado.to_string(),
            ssid: ssid.map(str::to_string),
            powered: Some(powered),
            sinal: None,
        }
    }

    #[test]
    fn a_ethernet_viva_vence_o_wifi_conectado() {
        // a LEI da dose: cabo é o caminho de menor dúvida — mesmo com o
        // Wi-Fi conectado, o ícone é o DA CABO (e a foto é a do cabo)
        let st = julga_links(
            &[
                link("wlp5s0", TipoLink::Wifi, "routable"),
                link("enp7s0", TipoLink::Cabo, "routable"),
            ],
            Some(&wifi("connected", Some("MinhaRede"))),
        );
        assert_eq!(st.kind, NetworkKind::Cabo);
        assert_eq!(st.iface.as_deref(), Some("enp7s0"));
    }

    #[test]
    fn o_degraded_e_rede_viva_do_mesmo_jeito() {
        // E200 F2 — o "degraded" do networkd (IP vestido, gateway sem
        // veredito) é REDE VIVA para o ícone: o dono lê o cabo aceso
        // — só o carrier (L2 sem IP) é meio-caminho
        let st = julga_links(&[link("enp7s0", TipoLink::Cabo, "degraded")], None);
        assert_eq!(st.kind, NetworkKind::Cabo);
        // o carrier NÃO veste ícone de conectado (sem IP não é rede)
        let st = julga_links(&[link("enp7s0", TipoLink::Cabo, "carrier")], None);
        assert_eq!(st.kind, NetworkKind::Offline);
        let st = julga_links(&[link("enp7s0", TipoLink::Cabo, "off")], None);
        assert_eq!(st.kind, NetworkKind::Offline);
    }

    #[test]
    fn sem_cabo_o_wifi_conectado_veste_o_ssid_no_rotulo() {
        let st = julga_links(
            &[link("wlp5s0", TipoLink::Wifi, "routable")],
            Some(&wifi("connected", Some("Vivo:Fibra"))),
        );
        assert_eq!(st.kind, NetworkKind::Wifi);
        assert_eq!(st.label.as_deref(), Some("Vivo:Fibra"));
        assert_eq!(st.iface.as_deref(), Some("wlp5s0"));
    }

    #[test]
    fn o_wifi_conectando_nao_e_rede_viva() {
        // connecting/disconnecting/roaming: nenhum veste ícone (o
        // botão não mente meio-caminho — a mesma lei do trânsito de era)
        for estado in ["disconnected", "connecting", "disconnecting", "roaming"] {
            let st = julga_links(
                &[link("wlp5s0", TipoLink::Wifi, "off")],
                Some(&wifi(estado, Some("MinhaRede"))),
            );
            assert_eq!(st.kind, NetworkKind::Offline, "estado {estado} não é vivo");
        }
    }

    #[test]
    fn o_wifi_do_iwd_sem_link_do_networkd_veste_sozinho() {
        // o juízo nunca esconde a rede que o RÁDIO confirmou: station
        // connected + nenhum link wl na foto do networkd (DescribeLink
        // calado) = Wi-Fi vivo do mesmo jeito
        let st = julga_links(&[], Some(&wifi("connected", Some("MinhaRede"))));
        assert_eq!(st.kind, NetworkKind::Wifi);
        assert_eq!(st.label.as_deref(), Some("MinhaRede"));
    }

    #[test]
    fn o_wifi_com_link_morto_do_networkd_nao_mente() {
        // station connected mas o link wl do networkd em 'off': o rádio
        // disse conectado, o link não tem IP — o ícone não mente rede
        let st = julga_links(
            &[link("wlp5s0", TipoLink::Wifi, "off")],
            Some(&wifi("connected", Some("MinhaRede"))),
        );
        assert_eq!(st.kind, NetworkKind::Offline);
    }

    #[test]
    fn o_offline_e_um_estado_tipado_nao_um_botao_sumido() {
        let st = julga_links(&[], None);
        assert_eq!(st.kind, NetworkKind::Offline);
        assert!(st.label.is_none() && st.iface.is_none() && st.ip.is_none());
        // o link morto + wifi desconectado idem
        let st = julga_links(
            &[link("enp7s0", TipoLink::Cabo, "no-carrier")],
            Some(&wifi("disconnected", None)),
        );
        assert_eq!(st.kind, NetworkKind::Offline);
    }

    #[test]
    fn e200_a_foto_completa_do_vencedor_iface_e_ip_no_tooltip() {
        // o tooltip do dono fala INTERFACE, REDE e IP: o vencedor do
        // juízo carrega a foto completa do DescribeLink
        let st = julga_links(
            &[
                link_ip("wlp5s0", TipoLink::Wifi, "routable", Some("192.168.1.42")),
                link_ip("enp7s0", TipoLink::Cabo, "routable", Some("192.168.0.10")),
            ],
            Some(&wifi("connected", Some("MinhaRede"))),
        );
        assert_eq!(st.kind, NetworkKind::Cabo);
        assert_eq!(st.iface.as_deref(), Some("enp7s0"));
        assert_eq!(st.ip.as_deref(), Some("192.168.0.10"));
        // sem cabo, o Wi-Fi veste a foto DELE
        let st = julga_links(
            &[link_ip("wlp5s0", TipoLink::Wifi, "degraded", Some("192.168.1.42"))],
            Some(&wifi("connected", Some("MinhaRede"))),
        );
        assert_eq!(st.kind, NetworkKind::Wifi);
        assert_eq!(st.ip.as_deref(), Some("192.168.1.42"));
    }

    #[test]
    fn e200_o_parser_do_describe_link_veste_o_contrato_do_networkctl() {
        // o JSON do DescribeLink é o MESMO do networkctl --json: o
        // parser casa OperationalState + o primeiro IPv4 (Family==2)
        let json = r#"{"AddressState":"routable","AdministrativeState":"configured",
            "CarrierState":"carrier","Name":"enp7s0","OperationalState":"routable",
            "Addresses":[{"Family":2,"Address":[192,168,0,10],"PrefixLength":24},
                         {"Family":10,"Address":[254,128,0,0,0,0,0,0],"PrefixLength":64}]}"#;
        let (op, ip) = parse_describe_link(json);
        assert_eq!(op, "routable");
        assert_eq!(ip.as_deref(), Some("192.168.0.10"));
        // JSON quebrado: honesto (vazio + None — nunca palpite)
        let (op, ip) = parse_describe_link("{");
        assert_eq!(op, "");
        assert!(ip.is_none());
        // sem IPv4: None (o IPv6 não é o tooltip de sempre)
        let (op, ip) = parse_describe_link(
            r#"{"OperationalState":"carrier","Addresses":[{"Family":10,"Address":[32,1],"PrefixLength":8}]}"#,
        );
        assert_eq!(op, "carrier");
        assert!(ip.is_none());
    }

    #[test]
    fn e200_o_rotulo_do_wifi_vazio_e_honestamente_none() {
        // o iwd às vezes entrega Name vazio — o contrato não mente
        let st = julga_links(
            &[link("wlp5s0", TipoLink::Wifi, "routable")],
            Some(&wifi("connected", Some(""))),
        );
        assert_eq!(st.kind, NetworkKind::Wifi);
        assert!(st.label.is_none(), "rótulo vazio vira None (nunca '')");
    }

    #[test]
    fn e200_o_ethernet_nao_leva_rotulo_a_casa_fala() {
        // o tooltip da casa já abre com "Rede cabeada" — o label do
        // contrato é None (nunca "Wired" de era, nunca o nome cru)
        let st = julga_links(&[link("enp7s0", TipoLink::Cabo, "routable")], None);
        assert_eq!(st.kind, NetworkKind::Cabo);
        assert!(st.label.is_none());
    }

    // ── F24 (1.0-144) — o rádio de verdade no quadro ──

    #[test]
    fn f24_o_radio_vivo_viaja_no_quadro_mesmo_com_o_cabo_vencendo() {
        // A EVIDÊNCIA do dump-143: cabo E Wi-Fi conectados ao mesmo
        // tempo — o vencedor Cabo, MAS a foto do rádio viaja INTEIRA
        // (o ícone do MEIO Wi-Fi da barra lê daqui: ligado E
        // conectado, nunca o 'desligado' mentiroso de era)
        let st = julga_links(
            &[link("enp7s0", TipoLink::Cabo, "routable")],
            Some(&wifi("connected", Some("Natalya Dias"))),
        );
        assert_eq!(st.kind, NetworkKind::Cabo, "o cabo vence o assento");
        let radio = st.wifi.expect("a foto do rádio no quadro mesmo com o cabo");
        assert!(radio.powered, "o rádio está LIGADO (Powered=true)");
        assert!(radio.conectado, "a station está connected");
        assert_eq!(radio.ssid.as_deref(), Some("Natalya Dias"));
    }

    #[test]
    fn f24_o_radio_desligado_e_false_no_quadro_e_o_juizo_nao_mente() {
        // Powered=false (o LED apagado): a foto fala FALSE — o ícone do
        // meio Wi-Fi acende o glifo de rádio DESLIGADO e o tooltip
        // diz a verdade (sem rede E sem rádio)
        let st = julga_links(
            &[link("enp7s0", TipoLink::Cabo, "routable")],
            Some(&wifi_radio(false, "disconnected", None)),
        );
        assert_eq!(st.kind, NetworkKind::Cabo);
        let radio = st.wifi.unwrap();
        assert!(!radio.powered);
        assert!(!radio.conectado);
        // sem Powered falado (Device calado): powered=false honesto —
        // a barra nunca palpite `true` que o mundo não disse
        let calado = WifiFoto { estado: "disconnected".into(), ssid: None, powered: None, sinal: None };
        let st = julga_links(&[], Some(&calado));
        let radio = st.wifi.unwrap();
        assert!(!radio.powered, "Device calado = false honesto (nunca palpite)");
    }

    #[test]
    fn f24_sem_foto_do_wifi_o_quadro_e_none_nao_palpite() {
        // rig sem iwd/sem rádio: o quadro viaja SEM a foto (None) —
        // a barra trata o meio Wi-Fi como desconhecido, nunca ligado
        let st = julga_links(&[link("enp7s0", TipoLink::Cabo, "routable")], None);
        assert_eq!(st.kind, NetworkKind::Cabo);
        assert!(st.wifi.is_none());
    }
}
