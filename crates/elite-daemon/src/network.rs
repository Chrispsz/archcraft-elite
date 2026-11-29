//! A REDE no fio: o ouvidor net.connman (GetServices por ordem de
//! prioridade + sinais) — a ethernet viva vence, o offline é tipado,
//! a barra só assina o push.

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — network.rs (E195 T2) — A REDE NO FIO, POR EVENTO: CONNMAN
// ═════════════════════════════════════════════════════════════════════════
// A DIRETRIZ E195 (1.0-113 · PRINCÍPIO 2): substituir o wrapper próprio
// (craft-net) e o NetworkManager inteiro pela ferramenta COMPLETA mantida
// pela comunidade Linux — o ConnMan (connman 2.0, repo oficial [extra]) +
// o connman-gtk de porta GUI. O daemon segue o ÚNICO ouvidor do estado
// (a mesma escola de sempre: o censo NASCE no arranque e cada sinal do
// mundo externo vale um censo NOVO — a barra e a dock só assinam o push
// do bus; ZERO polling, ZERO belt de fork).
//
// O CONNMAN no fio (net.connman · system bus):
//   · Manager.GetServices() → [(object_path, dict)] — os serviços EM
//     ORDEM DE PRIORIDADE do próprio daemon (a ethernet é o serviço de
//     menor dúvida por desenho DELE — a lei do cabo da casa é a lei
//     DELE); as props da casa: Type ("ethernet"/"wifi") · State
//     ("online" = conectado COM internet · "ready" = conectado com IP,
//     sem veredito de gateway · o resto é trânsito) · Name (o SSID ou
//     "Wired") · Strength (0..100 do wifi) · IPv4 dict (Address) ·
//     Ethernet dict (Interface — o tooltip fala 'enp7s0');
//   · OS SINAIS: match rule do SENDER net.connman (sem filtro de
//     interface — o ServicesChanged do manager é o nascimento/morte/
//     reordenação de serviços; o PropertyChanged é o estado de
//     tecnologia; o TechnologyAdded/Removed é o rádio nascendo/mor-
//     rendo). Sinal relevante → censo NOVO → publica SE MUDOU (o
//     idempotente cala o chatty).
//
// O JUÍZO é PURO (a porta dos testes): o censo devolve a lista de
// serviços (tipo · estado · rótulo · interface · ip) e
// `julga_servicos` veste o contrato tipado SEM saber de D-Bus — a
// ethernet online/ready vence (a lei de sempre: cabo é o caminho de
// menor dúvida), senão o Wi-Fi online/ready, senão o Offline tipado
// (o botão NUNCA some — offline é um estado, não ausência).
// ═════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;

use elite_core::{BusMsg, NetworkKind, NetworkState};
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

/// o estado vivo (None = o ConnMan nunca falou — sem snapshot, sem mentira).
static NET: std::sync::Mutex<Option<NetworkState>> = std::sync::Mutex::new(None);

/// o estado para o snapshot de boas-vindas (None = ConnMan ausente/calado).
pub fn estado() -> Option<NetworkState> {
    NET.lock().unwrap().clone()
}

/// Um serviço do censo (a forma PURA que o juízo veste — sem D-Bus no
/// tipo, os testes alimentam a lista direta).
#[derive(Debug, Clone, PartialEq)]
pub struct ServicoConnman {
    /// "ethernet" | "wifi" (o resto não é a rede do ícone da casa)
    pub tipo: String,
    /// "online" | "ready" | "idle" | "association" | "configuration" |
    /// "disconnect" | "failure" (a gramática connman-service(7))
    pub estado: String,
    /// o rótulo humano (o SSID no Wi-Fi; "Wired" ou o nome da eth no cabo)
    pub rotulo: Option<String>,
    /// a interface do serviço ('enp7s0'/'wlp5s0' — o TOOLTIP fala, o
    /// ícone NUNCA veste o nome cru de hardware)
    pub iface: Option<String>,
    /// o primeiro IPv4 do serviço (o tooltip real do dono)
    pub ip: Option<String>,
}

/// E195 T2 — OS ESTADOS VIVOS do ConnMan (connman-service(7)): "online"
/// é conectado COM o veredito de internet; "ready" é conectado COM IP
/// (DHCP vestido, gateway sem confirmação — para o ÍCONE da casa é
/// REDE VIVA do mesmo jeito: o dono lê o cabo aceso); o resto é
/// trânsito de conexão (association/configuration/idle/disconnect/
/// failure) — nunca veste ícone de conectado.
pub fn estado_vivo(estado: &str) -> bool {
    matches!(estado, "online" | "ready")
}

/// O JUÍZO PURO (a porta dos testes): a lista de serviços do ConnMan
/// (EM ORDEM DE PRIORIDADE dele) vira o contrato tipado. A ETHERNET
/// viva vence (a lei da dose — cabo é o caminho de menor dúvida, o
/// Wi-Fi não rouba o assento de quem tem fio), senão o PRIMEIRO Wi-Fi
/// vivo veste o SSID no rótulo, senão o Offline tipado (o botão NUNCA
/// desaparece — estado offline é um estado).
pub fn julga_servicos(svc: &[ServicoConnman]) -> NetworkState {
    let mut wifi: Option<&ServicoConnman> = None;
    for s in svc {
        if !estado_vivo(&s.estado) {
            continue; // trânsito de conexão não é rede do ícone
        }
        if s.tipo == "ethernet" {
            // a ETHERNET vence NA HORA (a lei: cabo > sem fio) — o
            // rótulo "Wired" do ConnMan vira o nome humano da casa
            return NetworkState {
                kind: NetworkKind::Cabo,
                label: s.rotulo.clone().filter(|r| !r.is_empty()),
                iface: s.iface.clone().filter(|r| !r.is_empty()),
                ip: s.ip.clone().filter(|r| !r.is_empty()),
            };
        }
        if s.tipo == "wifi" && wifi.is_none() {
            wifi = Some(s);
        }
    }
    match wifi {
        Some(s) => NetworkState {
            kind: NetworkKind::Wifi,
            label: s.rotulo.clone().filter(|r| !r.is_empty()),
            iface: s.iface.clone().filter(|r| !r.is_empty()),
            ip: s.ip.clone().filter(|r| !r.is_empty()),
        },
        None => NetworkState {
            kind: NetworkKind::Offline,
            label: None,
            iface: None,
            ip: None,
        },
    }
}

/// publica o estado no bus (e guarda para o snapshot da boas-vindas).
fn publica(st: NetworkState) {
    *NET.lock().unwrap() = Some(st.clone());
    crate::nucleo::pub_bus(&BusMsg::Network(st));
}

/// o CENSO: os serviços vivos do ConnMan viram o contrato (None =
/// ConnMan ausente/bus calado — o mundo sem connman é honesto no papel,
/// nunca palpite).
fn censo(c: &zbus::blocking::Connection) -> Option<NetworkState> {
    let manager = zbus::blocking::Proxy::new(
        c,
        "net.connman",
        "/",
        "net.connman.Manager",
    )
    .ok()?;
    let servicos: Vec<(OwnedObjectPath, HashMap<String, OwnedValue>)> =
        manager.call("GetServices", &()).ok()?;
    let mut lista: Vec<ServicoConnman> = Vec::new();
    for (_, props) in servicos {
        let Some(s) = servico_de_props(&props) else {
            continue;
        };
        lista.push(s);
    }
    Some(julga_servicos(&lista))
}

/// UM serviço do dict do ConnMan (o parser PURO da porta dos testes —
/// o dict vive no tipo HashMap<String, OwnedValue>, os testes montam o
/// mesmo shape sem D-Bus).
fn servico_de_props(props: &HashMap<String, OwnedValue>) -> Option<ServicoConnman> {
    let tipo = props
        .get("Type")
        .and_then(|v| v.downcast_ref::<String>().ok())
        .unwrap_or_default();
    if tipo != "ethernet" && tipo != "wifi" {
        return None; // bluetooth/vpn/gadget/p2p não são o ícone da casa
    }
    let estado = props
        .get("State")
        .and_then(|v| v.downcast_ref::<String>().ok())
        .unwrap_or_default();
    let rotulo = props
        .get("Name")
        .and_then(|v| v.downcast_ref::<String>().ok())
        .filter(|n| !n.is_empty());
    // o IPv4 dict (Method/Address/Netmask/Gateway) — só nos vivos (o
    // Address de trânsito é mentira de meio-caminho)
    let (iface, ip) = if estado_vivo(&estado) {
        (
            campo_do_dict(props.get("Ethernet"), "Interface"),
            campo_do_dict(props.get("IPv4"), "Address"),
        )
    } else {
        (None, None)
    };
    Some(ServicoConnman {
        tipo,
        estado,
        rotulo,
        iface,
        ip,
    })
}

/// UM campo String de um dict variant do ConnMan (o IPv4/Ethernet do
/// serviço são dict<string,variant> — o campo da casa é uma String).
fn campo_do_dict(v: Option<&OwnedValue>, campo: &str) -> Option<String> {
    let dict = v?.downcast_ref::<zbus::zvariant::Dict>().ok()?;
    // o K da gramática do zvariant 4 é &String (a chave vira Value por
    // TryInto — o &str crus não veste o genérico)
    let chave = campo.to_string();
    let valor: Option<String> = dict.get(&chave).ok().flatten();
    valor.filter(|s| !s.is_empty())
}

/// A THREAD: o ouvidor ConnMan. Nasce com o CENSO (o frame 0 da barra
/// já veste a verdade) e dorme nos sinais do system bus (o serviço
/// subindo/caindo, o rádio nascendo, a tecnologia mudando — cada sinal
/// do net.connman vale um censo NOVO e o publica SE MUDOU — o
/// idempotente cala o chatty).
pub fn thread() {
    let Ok(c) = zbus::blocking::Connection::system() else {
        return; // sem system bus o mundo é honesto: nenhum snapshot
    };
    if let Some(st) = censo(&c) {
        publica(st);
    }
    // a MALHA do ouvidor: TODO sinal do ConnMan (o remetente é a
    // cerca — ServicesChanged do manager é a vida/morte/reordenação
    // dos serviços; TechnologyAdded/Removed é o rádio; o
    // PropertyChanged é o estado de tecnologia).
    let regra = match zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("net.connman")
        .map(|r| r.build())
    {
        Ok(r) => r,
        Err(_) => return,
    };
    let Ok(mut iter) = zbus::blocking::MessageIterator::for_match_rule(regra, &c, Some(16)) else {
        return;
    };
    loop {
        if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        for msg in iter.by_ref() {
            let Ok(msg) = msg else { continue };
            // só as notícias da REDE valem censo (ServicesChanged é a
            // vida inteira; TechnologyAdded/Removed é o rádio; o
            // PropertyChanged de tecnologia idem — o resto do ConnMan
            // é ruído interno de sessão)
            let membro = msg
                .header()
                .member()
                .map(|m| m.to_string())
                .unwrap_or_default();
            let noticiavel = matches!(
                membro.as_str(),
                "ServicesChanged" | "TechnologyAdded" | "TechnologyRemoved" | "PropertyChanged"
            );
            if !noticiavel {
                continue;
            }
            if let Some(nova) = censo(&c) {
                let mudou = *NET.lock().unwrap() != Some(nova.clone());
                if mudou {
                    publica(nova);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svc(tipo: &str, estado: &str, rotulo: Option<&str>) -> ServicoConnman {
        ServicoConnman {
            tipo: tipo.to_string(),
            estado: estado.to_string(),
            rotulo: rotulo.map(str::to_string),
            iface: None,
            ip: None,
        }
    }

    fn svc_foto(
        tipo: &str,
        estado: &str,
        rotulo: Option<&str>,
        iface: Option<&str>,
        ip: Option<&str>,
    ) -> ServicoConnman {
        ServicoConnman {
            tipo: tipo.to_string(),
            estado: estado.to_string(),
            rotulo: rotulo.map(str::to_string),
            iface: iface.map(str::to_string),
            ip: ip.map(str::to_string),
        }
    }

    #[test]
    fn a_ethernet_viva_vence_o_wifi_online() {
        // a LEI da dose: cabo é o caminho de menor dúvida — mesmo com o
        // Wi-Fi tocando, o ícone é o DA CABO (e o rótulo é o do cabo)
        let st = julga_servicos(&[
            svc("wifi", "online", Some("MinhaRede")),
            svc("ethernet", "online", Some("Wired")),
        ]);
        assert_eq!(st.kind, NetworkKind::Cabo);
    }

    #[test]
    fn o_ready_e_rede_viva_do_mesmo_jeito() {
        // E195 T2 — o "ready" do ConnMan (IP vestido, gateway sem
        // veredito) é REDE VIVA para o ícone: o dono lê o cabo aceso
        // — só o trânsito de conexão é silêncio
        let st = julga_servicos(&[svc("ethernet", "ready", Some("Wired"))]);
        assert_eq!(st.kind, NetworkKind::Cabo);
        // e o wifi ready idem
        let st = julga_servicos(&[svc("wifi", "ready", Some("MinhaRede"))]);
        assert_eq!(st.kind, NetworkKind::Wifi);
        assert_eq!(st.label.as_deref(), Some("MinhaRede"));
    }

    #[test]
    fn o_transito_de_conexao_nao_e_rede_viva() {
        // association/configuration/idle/disconnect/failure: nenhum
        // veste ícone de conectado (o botão não mente meio-caminho)
        for estado in ["idle", "association", "configuration", "disconnect", "failure"] {
            let st = julga_servicos(&[svc("ethernet", estado, Some("Wired"))]);
            assert_eq!(st.kind, NetworkKind::Offline, "estado {estado} não é vivo");
        }
    }

    #[test]
    fn sem_cabo_o_wifi_veste_o_ssid_no_rotulo() {
        let st = julga_servicos(&[
            svc("ethernet", "idle", None), // cabo fora (sem serviço vivo)
            svc("wifi", "online", Some("Vivo:Fibra")),
        ]);
        assert_eq!(st.kind, NetworkKind::Wifi);
        assert_eq!(st.label.as_deref(), Some("Vivo:Fibra"));
    }

    #[test]
    fn o_offline_e_um_estado_tipado_nao_um_botao_sumido() {
        let st = julga_servicos(&[
            svc("ethernet", "idle", None),
            svc("wifi", "idle", None),
        ]);
        assert_eq!(st.kind, NetworkKind::Offline);
        assert!(st.label.is_none());
        // a lista vazia idem (o ConnMan calado nunca mente estado)
        assert_eq!(julga_servicos(&[]).kind, NetworkKind::Offline);
    }

    #[test]
    fn o_rotulo_vazio_e_honestamente_none() {
        // o ConnMan às vezes entrega Name vazio — o contrato não mente
        let st = julga_servicos(&[svc("ethernet", "online", Some(""))]);
        assert_eq!(st.kind, NetworkKind::Cabo);
        assert!(st.label.is_none(), "rótulo vazio vira None (nunca '')");
    }

    #[test]
    fn o_bluetooth_e_a_vpn_nao_sao_a_rede_do_icone() {
        // o parser FILTROU no coletor (só ethernet/wifi entram na lista)
        // — o juízo prova que o tipo alheio nunca veste nada sozinho
        let st = julga_servicos(&[svc("bluetooth", "online", Some("Pareamento"))]);
        assert_eq!(st.kind, NetworkKind::Offline);
        let st = julga_servicos(&[svc("vpn", "ready", Some("Trabalho"))]);
        assert_eq!(st.kind, NetworkKind::Offline);
    }

    #[test]
    fn e195_a_foto_completa_do_vencedor_iface_e_ip_no_tooltip() {
        // o tooltip do dono fala INTERFACE, REDE e IP: o vencedor do
        // juízo carrega a foto completa do serviço vivo
        let st = julga_servicos(&[
            svc_foto("wifi", "online", Some("MinhaRede"), Some("wlp5s0"), Some("192.168.1.42")),
            svc_foto(
                "ethernet",
                "online",
                Some("Wired"),
                Some("enp7s0"),
                Some("192.168.0.10"),
            ),
        ]);
        assert_eq!(st.kind, NetworkKind::Cabo);
        assert_eq!(st.iface.as_deref(), Some("enp7s0"));
        assert_eq!(st.ip.as_deref(), Some("192.168.0.10"));
        // sem cabo, o Wi-Fi veste a foto DELE
        let st = julga_servicos(&[svc_foto(
            "wifi",
            "online",
            Some("MinhaRede"),
            Some("wlp5s0"),
            Some("192.168.1.42"),
        )]);
        assert_eq!(st.kind, NetworkKind::Wifi);
        assert_eq!(st.iface.as_deref(), Some("wlp5s0"));
        assert_eq!(st.ip.as_deref(), Some("192.168.1.42"));
        // offline: sem foto nenhuma (o tooltip fala menos, nunca mente)
        let st = julga_servicos(&[svc_foto("ethernet", "idle", None, Some("enp7s0"), None)]);
        assert_eq!(st.kind, NetworkKind::Offline);
        assert!(st.iface.is_none() && st.ip.is_none());
    }

    #[test]
    fn e195_o_parser_do_dict_do_servico_veste_o_contrato() {
        // o parser PURO: o dict do ConnMan (Type/State/Name + os dicts
        // IPv4/Ethernet) vira o ServicoConnman — os testes montam o
        // MESMO shape do bus sem D-Bus
        let mut props: HashMap<String, OwnedValue> = HashMap::new();
        props.insert(
            "Type".to_string(),
            zbus::zvariant::Value::from("wifi".to_string()).try_into().unwrap(),
        );
        props.insert(
            "State".to_string(),
            zbus::zvariant::Value::from("online".to_string()).try_into().unwrap(),
        );
        props.insert(
            "Name".to_string(),
            zbus::zvariant::Value::from("MinhaRede".to_string()).try_into().unwrap(),
        );
        // os dicts aninhados (IPv4/Ethernet) nascem Value::Dict
        let mut ipv4: HashMap<String, zbus::zvariant::Value> = HashMap::new();
        ipv4.insert(
            "Address".to_string(),
            zbus::zvariant::Value::from("192.168.1.42".to_string()),
        );
        props.insert("IPv4".to_string(), ipv4.into());
        let mut eth: HashMap<String, zbus::zvariant::Value> = HashMap::new();
        eth.insert(
            "Interface".to_string(),
            zbus::zvariant::Value::from("wlp5s0".to_string()),
        );
        props.insert("Ethernet".to_string(), eth.into());
        let s = servico_de_props(&props).unwrap();
        assert_eq!(s.tipo, "wifi");
        assert_eq!(s.estado, "online");
        assert_eq!(s.rotulo.as_deref(), Some("MinhaRede"));
        assert_eq!(s.ip.as_deref(), Some("192.168.1.42"));
        assert_eq!(s.iface.as_deref(), Some("wlp5s0"));
        // o tipo alheio é None (não é a rede do ícone)
        let mut alheio: HashMap<String, OwnedValue> = HashMap::new();
        alheio.insert(
            "Type".to_string(),
            zbus::zvariant::Value::from("bluetooth".to_string()).try_into().unwrap(),
        );
        assert!(servico_de_props(&alheio).is_none());
    }
}
