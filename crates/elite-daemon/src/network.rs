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

use elite_core::{BusMsg, NetworkKind, NetworkState};
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

/// o estado vivo (None = o mundo nunca falou — sem snapshot, sem mentira).
static NET: std::sync::Mutex<Option<NetworkState>> = std::sync::Mutex::new(None);

/// o estado para o snapshot de boas-vindas (None = rede ausente/calada).
pub fn estado() -> Option<NetworkState> {
    NET.lock().unwrap().clone()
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
#[derive(Debug, Clone, PartialEq)]
pub struct WifiFoto {
    /// o State da Station iwd: "connected" | "disconnected" |
    /// "connecting" | "disconnecting" | "roaming"
    pub estado: String,
    /// o SSID da rede conectada (None = sem rede conectada)
    pub ssid: Option<String>,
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
    for l in links {
        if l.tipo == TipoLink::Cabo && link_vivo(&l.operacional) {
            // a ETHERNET vence NA HORA (a lei: cabo > sem fio)
            return NetworkState {
                kind: NetworkKind::Cabo,
                label: None,
                iface: non_empty(&l.nome),
                ip: l.ip.clone(),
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
        };
    }
    NetworkState {
        kind: NetworkKind::Offline,
        label: None,
        iface: None,
        ip: None,
    }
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
    *NET.lock().unwrap() = Some(st.clone());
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
    // a STATION viva (a primeira — o desktop de casa tem um rádio)
    let mut foto = WifiFoto {
        estado: String::new(),
        ssid: None,
    };
    let mut conectada: Option<OwnedObjectPath> = None;
    for (path, ifaces) in &objs {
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
                let mudou = *NET.lock().unwrap() != Some(nova.clone());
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
