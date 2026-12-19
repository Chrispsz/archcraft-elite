//! O Bluetooth no fio: o Powered do BlueZ consultado no arranque e
//! vestido a cada PropertiesChanged do adaptador.

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — bluetooth.rs (1.0-106) — O ESTADO DO BLUETOOTH NO FIO
// ═════════════════════════════════════════════════════════════════════════
// A FERIDA (rig do dono, dose 1.0-106): o ícone do Bluetooth na barra
// nascia CORTADO mesmo com o adaptador LIGADO — o estado inicial era
// mentiroso por construção (a barra vestia o "disabled" de fábrica e
// só re-vestia no cinto de 10s do bluetoothctl). A cura é o daemon
// ser a FONTE: consultar o BlueZ NO ARRANQUE (GetManagedObjects no
// SYSTEM bus — o Powered de cada adaptador + os dispositivos
// conectados), publicar o BluetoothState PELO BUS (o snapshot de
// boas-vindas carrega o estado — o ícone da barra nasce com a
// VERDADE no primeiro frame) e seguir ouvindo o PropertiesChanged
// do org.bluez (o adaptador liga/desliga → publica no mesmo
// instante). Zero fork de bluetoothctl no daemon — D-Bus NATIVO,
// a lei de sempre da casa 2.0.
// ═════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;
use std::sync::Mutex;

use elite_core::{BluetoothState, BusMsg};
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

// ── v164 — O AGENTE org.bluez.Agent1 DA CASA (NoInputNoOutput) ─────────
//      A EVIDÊNCIA do dump-profundo-v163 §6: o controle 8BitDo conectava
//      no rádio e MORRIA na porta — o journal do bluetoothd carregava
//      'Authentication attempt without agent': o pareamento/confiança
//      HID precisa de UM agente registrado no AgentManager1 do BlueZ e a
//      casa não tinha NENHUM (o blueman-manager só registra o dele com a
//      janela aberta). O agente da casa é o fallback SEM diálogo:
//      NoInputNoOutput (o pareamento Just Works dos controles), autoriza
//      o serviço HID na hora e nunca pede confirmação na cara do dono.

/// v164 — o caminho D-Bus do agente da casa no object server.
pub const CAMINHO_AGENTE: &str = "/org/bluez/elite/agent";

/// v164 — a CAPACIDADE do agente (NoInputNoOutput: o pareamento Just
/// Works — o BlueZ só pergunta o que esta capacidade sabe responder).
pub const CAPACIDADE_AGENTE: &str = "NoInputNoOutput";

/// v164 — O JUÍZO PURO DA AUTORIZAÇÃO (a porta dos testes): o agente da
/// casa aceita TODO serviço que o dono conectou (o HID do controle
/// 00001124-0000-1000-8000-00805f9b34fb, o áudio A2DP, o SPP do
/// debug) — o controle de jogo NÃO tem tela para confirmar nada e o
/// dono de UMA conta não precisa de diálogo para o que ele mesmo
/// pareou. A palavra é SIM para tudo (o NoInputNoOutput da casa).
pub fn autoriza_servico(_uuid: &str) -> bool {
    true
}

/// v164 — o objeto do agente (as caras do org.bluez.Agent1: Release,
/// os pedidos de PIN/passkey com a recusa honesta da capacidade
/// NoInputNoOutput — o BlueZ nunca os pergunta a quem não os oferece —
/// as confirmações/exibições que CALAM e as autorizações que VESTEM).
struct AgenteElite;

#[zbus::interface(name = "org.bluez.Agent1")]
impl AgenteElite {
    /// Release — o BlueZ despede o agente (o registro cai com a conexão)
    fn release(&self) {}

    /// RequestPinCode — a recusa honesta da capacidade: o agente sem
    /// teclado NUNCA inventa PIN (o BlueZ não pergunta a NoInputNoOutput)
    fn request_pin_code(
        &self,
        _dispositivo: OwnedObjectPath,
    ) -> zbus::fdo::Result<String> {
        Err(zbus::fdo::Error::NotSupported(
            "o agente da casa é NoInputNoOutput — o PIN é do pareamento Just Works".into(),
        ))
    }

    /// RequestPasskey — idem (a recusa honesta: nunca inventa número)
    fn request_passkey(&self, _dispositivo: OwnedObjectPath) -> zbus::fdo::Result<u32> {
        Err(zbus::fdo::Error::NotSupported(
            "o agente da casa é NoInputNoOutput — a passkey é do pareamento Just Works".into(),
        ))
    }

    /// DisplayPinCode — a exibição cala (não há tela para mostrar)
    fn display_pin_code(&self, _dispositivo: OwnedObjectPath, _pin: &str) {}

    /// DisplayPasskey — idem (a exibição cala; o entered acompanha)
    fn display_passkey(
        &self,
        _dispositivo: OwnedObjectPath,
        _passkey: u32,
        _entrado: u16,
    ) {
    }

    /// RequestConfirmation — o pareamento Just Works aceita na hora
    /// (v165: o dispositivo legitimamente pareado veste Trusted=yes NO
    /// MESMO gesto — o HB200 de era nascia Paired sem Trusted e a
    /// reconexão caía na autorização)
    fn request_confirmation(
        &self,
        dispositivo: OwnedObjectPath,
        _passkey: u32,
    ) -> zbus::fdo::Result<()> {
        veste_trusted(&dispositivo);
        Ok(())
    }

    /// RequestAuthorization — o pareamento do controle é a hora: aceita
    /// (v165: o Trusted veste junto — ver request_confirmation)
    fn request_authorization(&self, dispositivo: OwnedObjectPath) -> zbus::fdo::Result<()> {
        veste_trusted(&dispositivo);
        Ok(())
    }

    /// AuthorizeService — o serviço que o dono conectou VESTE (o HID do
    /// controle conecta SEM diálogo — a evidência do 8BitDo morto na
    /// porta com 'Authentication attempt without agent'; v165: o
    /// Trusted veste junto no serviço aceito)
    fn authorize_service(
        &self,
        dispositivo: OwnedObjectPath,
        uuid: &str,
    ) -> zbus::fdo::Result<()> {
        if autoriza_servico(uuid) {
            veste_trusted(&dispositivo);
            Ok(())
        } else {
            Err(zbus::fdo::Error::AccessDenied(
                "o serviço fora da casa da sessão".into(),
            ))
        }
    }
}

/// v165 — O TRUSTED NO PAREAMENTO LEGÍTIMO (a evidência do
/// dump-unificado-v164 §6: o HB200 da bancada nascia Paired: yes /
/// Bonded: yes com Trusted: NO — a reconexão caía na autorização que
/// ninguém respondia; o repareamento do 8BitDo E4:17:D8:47:0A:CD
/// morria rejeitado). O agente da casa que ACEITA um pedido veste
/// `org.bluez.Device1.Trusted = true` NO MESMO gesto (a conexão
/// secundária do sistema — o método do agente mora na thread do
/// object server, o Set pelo fio próprio nunca trava o agente): o
/// dispositivo pareado pela casa NUNCA mais pergunta.
fn veste_trusted(dispositivo: &zbus::zvariant::OwnedObjectPath) {
    let Ok(c) = zbus::blocking::Connection::system() else {
        return; // sem bus do sistema o Trusted fica para a próxima porta
    };
    let Ok(proxy) = zbus::blocking::Proxy::new(
        &c,
        "org.bluez",
        dispositivo.as_str(),
        "org.bluez.Device1",
    ) else {
        return;
    };
    if proxy.set_property("Trusted", true).is_ok() {
        eprintln!(
            "elite-daemon bluetooth: Trusted=yes vestido no pareamento legítimo ({dispositivo} — \
             o dispositivo da casa nunca mais pergunta; v165)"
        );
    }
}

/// v164 — O REGISTRO DO AGENTE NO AgentManager1 (o objeto nasce no
/// object server da conexão do sistema e o BlueZ é APRESENTADO a ele;
/// RequestDefaultAgent veste o agente da casa como o DEFAULT da
/// sessão — o pareamento sem blueman aberto). Idempotente: o `at` de
/// um objeto que já vive é no-op e o registro repetido engole o eco.
pub fn registra_agente(c: &zbus::blocking::Connection) -> bool {
    let Ok(caminho) = zbus::zvariant::ObjectPath::try_from(CAMINHO_AGENTE) else {
        return false;
    };
    // o objeto no server da PRÓPRIA conexão (o método responde por ela)
    if c.object_server().at(CAMINHO_AGENTE, AgenteElite).is_err() {
        return false;
    }
    let Ok(proxy) = zbus::blocking::Proxy::new(
        c,
        "org.bluez",
        "/org/bluez",
        "org.bluez.AgentManager1",
    ) else {
        return false;
    };
    if proxy
        .call::<_, _, ()>("RegisterAgent", &(caminho.clone(), CAPACIDADE_AGENTE))
        .is_err()
    {
        return false;
    }
    // o DEFAULT da sessão (o pareamento sem agente de GUI nenhum)
    let _ = proxy.call::<_, _, ()>("RequestDefaultAgent", &(caminho,));
    true
}

/// o estado vivo (None = o BlueZ nunca falou — sem snapshot, sem mentira).
static BT: Mutex<Option<BluetoothState>> = Mutex::new(None);

/// o estado para o snapshot de boas-vindas (None = BlueZ ausente/calado).
pub fn estado() -> Option<BluetoothState> {
    BT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// O JUÍZO PURO (a porta dos testes): a árvore de objetos do BlueZ (o
/// GetManagedObjects: caminho → interface → propriedade → valor) vira o
/// contrato tipado. O ADAPTADOR é o objeto com org.bluez.Adapter1 (o
/// Powered decide o ícone); o CONECTADO é o org.bluez.Device1 com
/// Connected=true (o número do tooltip).
/// v162 — A BATERIA DO DISPOSITIVO: o objeto CONECTADO pode carregar a
/// interface org.bluez.Battery1 (o Percentage 0-100 que o BlueZ expõe
/// para fones/mouses/teclados) — a leitura viaja no contrato e o
/// TOOLTIP da barra narra SEM poluir a faixa (o primeiro conectado com
/// bateria veste; None = ninguém expõe).
pub fn julga_arvore(
    arvore: &HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>,
) -> BluetoothState {
    let mut radio_on = false;
    let mut connected = 0u8;
    let mut bateria_bt: Option<u8> = None;
    for ifaces in arvore.values() {
        // v162 — o Percentage do Battery1 SÓ conta no objeto CONECTADO
        // (o fone na gaveta não veste bateria nenhuma no contrato)
        let conectado_este = ifaces
            .get("org.bluez.Device1")
            .and_then(|d| d.get("Connected"))
            .and_then(|v| v.downcast_ref::<bool>().ok()).unwrap_or(false);
        for (iface, props) in ifaces {
            if iface == "org.bluez.Adapter1" {
                if let Some(on) = props.get("Powered").and_then(|v| v.downcast_ref::<bool>().ok()) {
                    radio_on |= on;
                }
            }
            if iface == "org.bluez.Device1" && conectado_este {
                connected = connected.saturating_add(1);
            }
            if iface == "org.bluez.Battery1" && conectado_este && bateria_bt.is_none() {
                if let Some(p) = props.get("Percentage").and_then(|v| v.downcast_ref::<u8>().ok()) {
                    bateria_bt = Some(p);
                }
            }
        }
    }
    BluetoothState { radio_on, connected, bateria_bt }
}

/// E156 (1.0-107.3) — O JUÍZO DO RECENSO PURO (a porta dos testes): qual
/// PropertiesChanged do BlueZ vale um censo de novo? O de era só vestia o
/// `Powered` do adaptador — a RECONEXÃO de um fone após suspend/resume
/// (Device1 `Connected` true→false→true) passava em branco e o `connected`
/// do estado dormia mentiroso até o próximo ciclo do rádio (a A2DP volta
/// ao trono do áudio pelo pactl, mas o CONTAGEM do estado morria velha).
/// A regra: `Powered` do Adapter1 OU `Connected` do Device1 — o resto é
/// ruído de pareamento (o censo é um giro de D-Bus por evento, nunca laço).
/// v162 — O `Percentage` do Battery1 também vale (a bateria do fone
/// cai e o tooltip da barra veste a nova na hora — o PropertiesChanged
/// do BlueZ fala por ele).
pub fn vale_recenso(iface: &str, dict: &HashMap<String, OwnedValue>) -> bool {
    match iface {
        "org.bluez.Adapter1" => dict.contains_key("Powered"),
        "org.bluez.Device1" => dict.contains_key("Connected"),
        "org.bluez.Battery1" => dict.contains_key("Percentage"),
        _ => false,
    }
}

/// publica o estado no bus (e guarda para o snapshot da boas-vindas).
fn publica(st: BluetoothState) {
    *BT.lock().unwrap_or_else(|e| e.into_inner()) = Some(st.clone());
    crate::nucleo::pub_bus(&BusMsg::Bluetooth(st));
}

/// o censo: a árvore de objetos do BlueZ julgada (None = bus/BlueZ
/// ausente — o mundo sem adaptador é honesto no papel, nunca palpite).
fn censo(c: &zbus::blocking::Connection) -> Option<BluetoothState> {
    let proxy = zbus::blocking::Proxy::new(
        c,
        "org.bluez",
        "/",
        "org.freedesktop.DBus.ObjectManager",
    )
    .ok()?;
    let arvore = proxy
        .call::<_, _, HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>>(
            "GetManagedObjects",
            &(),
        )
        .ok()?;
    Some(julga_arvore(&arvore))
}

/// v169 — A TAMPA DO DISCOVERABLE ETERNO (o ajuste seguro do dono: TODO
/// adaptador com DiscoverableTimeout == 0 ganha os 180s do padrão BlueZ
/// — o rádio para de gritar "pareie comigo" para o quarteirão inteiro
/// para sempre; o Set é idempotente e best-effort, a falha é silêncio
/// honesto no papel — o pareamento segue funcionando pela janela).
fn tampa_discoverable(c: &zbus::blocking::Connection) {
    let Ok(proxy) = zbus::blocking::Proxy::new(
        c,
        "org.bluez",
        "/",
        "org.freedesktop.DBus.ObjectManager",
    ) else {
        return;
    };
    let Ok(arvore) = proxy
        .call::<_, _, HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>>(
            "GetManagedObjects",
            &(),
        )
    else {
        return;
    };
    for (caminho, ifaces) in arvore.iter() {
        let Some(props) = ifaces.get("org.bluez.Adapter1") else { continue };
        let timeout_zero = props
            .get("DiscoverableTimeout")
            .and_then(|v| v.downcast_ref::<u32>().ok())
            .is_some_and(|t| *t == 0);
        if !timeout_zero {
            continue;
        }
        let Ok(adaptador) = zbus::blocking::Proxy::new(
            c,
            "org.bluez",
            caminho.as_str(),
            "org.bluez.Adapter1",
        ) else {
            continue;
        };
        if adaptador.set_property("DiscoverableTimeout", 180u32).is_ok() {
            eprintln!(
                "elite-daemon bluetooth: DiscoverableTimeout 0 → 180s no {caminho} (o discoverable eterno morre — a janela de pareamento fecha sozinha; v169)"
            );
        }
    }
}

/// A THREAD: o ouvidor BlueZ. Nasce com o CENSO (o frame 0 da barra já
/// veste a verdade) e dorme no PropertiesChanged do org.bluez (o
/// Powered do adaptador muda → o estado sobe no fio no mesmo instante).
pub fn thread() {
    // o BlueZ mora no SYSTEM bus (o barramento dos daemons de hardware)
    let Ok(c) = zbus::blocking::Connection::system() else {
        return;
    };
    if let Some(st) = censo(&c) {
        publica(st);
    }
    // v169 — O DISCOVERABLE ETERNO MORRE (a evidência do dump 1.0-168:
    // o adaptador vivia Discoverable: yes com DiscoverableTimeout
    // 0x00000000 — visível PARA SEMPRE no 2.4 GHz, competindo com os
    // dongles Aula/XCTECH do dono pelos IMU drops do hid-nintendo. O
    // ajuste SEGURO da casa: timeout 180s (o padrão do BlueZ que o
    // dono nunca viu valer) — quem pareia pela janela tem 3 minutos de
    // janela ABERTA e o rádio fecha sozinho; a reconexão do controle
    // NÃO passa pelo discoverable (Pairable+Trusted mandam nela)
    tampa_discoverable(&c);
    // v164 — O AGENTE DA CASA NO AR (o 8BitDo de era morria na porta
    // com 'Authentication attempt without agent': o pareamento/confiança
    // HID precisa de UM agente no AgentManager1 e a casa não tinha)
    if registra_agente(&c) {
        eprintln!(
            "elite-daemon bluetooth: o agente org.bluez.Agent1 ({CAPACIDADE_AGENTE}) REGISTRADO no AgentManager1 (o pareamento/confiança HID aceita sem diálogo — o controle conecta na porta de verdade; v164)"
        );
    }
    let regra = match zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.bluez")
        .and_then(|r| r.interface("org.freedesktop.DBus.Properties"))
        .and_then(|r| r.member("PropertiesChanged"))
        .map(|r| r.build())
    {
        Ok(r) => r,
        Err(_) => return,
    };
    // BB-F15-07 (Frente 15 · 1.0-134) — O FIM DO SPIN NA QUEDA DO BUS: o
    // `continue` no Err do iterator de era queimava 100% de CPU quando o
    // system bus caía — o juízo agora QUEBRA o for, RESPIRA 2s e RENASCE
    // o ouvidor (conexão nova + match rule nova: o bluez que voltou é
    // atendido de novo)
    loop {
        if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let Ok(c) = zbus::blocking::Connection::system() else {
            std::thread::sleep(std::time::Duration::from_secs(2));
            continue;
        };
        // v164 — o agente RENASCE com o bus (o BlueZ que voltou não
        // conhece o agente da conexão morta — a apresentação é de casa)
        let _ = registra_agente(&c);
        let Ok(mut iter) =
            zbus::blocking::MessageIterator::for_match_rule(regra.clone(), &c, Some(8))
        else {
            std::thread::sleep(std::time::Duration::from_secs(2));
            continue;
        };
        for msg in iter.by_ref() {
            if crate::STOP.load(std::sync::atomic::Ordering::SeqCst) {
                return;
            }
            // BB-F15-07 — a queda do bus QUEBRA o ouvido (nunca `continue`)
            let Ok(msg) = msg else { break };
            let Ok((iface, dict, _invalidadas)) = msg
                .body()
                .deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>()
            else {
                continue;
            };
            if iface != "org.bluez.Adapter1" && iface != "org.bluez.Device1" {
                continue; // só o Powered do adaptador e o Connected do
                          // dispositivo são notícia daqui (E156)
            }
            // E156 — o RECENSO pela regra pura: o rádio ligando OU o fone
            // reconectando (o connected pós-resume deixa de dormir velho)
            if vale_recenso(&iface, &dict) {
                // o censo de novo (os conectados contam junto — a árvore
                // inteira num giro, o juízo é sempre o MESMO)
                if let Some(st) = censo(&c) {
                    publica(st);
                }
            }
        }
        // o bus caiu: respira ANTES de renascer (nunca re-entrar no for morto)
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arvore_de(
        adaptador: Option<bool>,
        conectados: usize,
    ) -> HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>> {
        let mut arvore = HashMap::new();
        if let Some(on) = adaptador {
            let mut props = HashMap::new();
            props.insert("Powered".to_string(), OwnedValue::from(on));
            let mut ifaces = HashMap::new();
            ifaces.insert("org.bluez.Adapter1".to_string(), props);
            arvore.insert(
                OwnedObjectPath::try_from("/org/bluez/hci0").unwrap(),
                ifaces,
            );
        }
        for i in 0..conectados {
            let mut props = HashMap::new();
            props.insert("Connected".to_string(), OwnedValue::from(true));
            // o Powered do adaptador é vizinho no Device — o juízo não se
            // confunde (a interface é a cerca)
            props.insert("Powered".to_string(), OwnedValue::from(true));
            let mut ifaces = HashMap::new();
            ifaces.insert("org.bluez.Device1".to_string(), props);
            arvore.insert(
                OwnedObjectPath::try_from(format!("/org/bluez/hci0/dev_{i}")).unwrap(),
                ifaces,
            );
        }
        arvore
    }

    #[test]
    fn e156_o_recenso_veste_a_reconexao_do_fone() {
        // a RECONEXÃO pós-resume: o Device1 Connected mudou — o estado
        // dormia velho até o próximo ciclo do rádio. Agora vale censo.
        let mut d = HashMap::new();
        d.insert("Connected".to_string(), OwnedValue::from(true));
        assert!(
            vale_recenso("org.bluez.Device1", &d),
            "fone reconectado = censo NO INSTANTE"
        );
        // o rádio ligando continua valendo (a lei de 1.0-106 intacta)
        let mut a = HashMap::new();
        a.insert("Powered".to_string(), OwnedValue::from(true));
        assert!(vale_recenso("org.bluez.Adapter1", &a));
        // o ruído NÃO vale: propriedade alheia no iface certo, iface alheia
        let mut outra = HashMap::new();
        outra.insert("Discovering".to_string(), OwnedValue::from(true));
        assert!(!vale_recenso("org.bluez.Adapter1", &outra), "Discovering é ruído");
        assert!(!vale_recenso("org.bluez.Device1", &outra), "Discovering no device é ruído");
        assert!(!vale_recenso("org.freedesktop.DBus.Properties", &a), "iface alheia é ruído");
        // e o Powered NO DEVICE não é o rádio (a cerca de sempre vira a regra)
        let mut pd = HashMap::new();
        pd.insert("Powered".to_string(), OwnedValue::from(true));
        assert!(!vale_recenso("org.bluez.Device1", &pd), "Powered de Device não vale recenso (o ícone é do ADAPTADOR)");
    }


    // ── v162 — A BATERIA DO DISPOSITIVO (org.bluez.Battery1) ────────────

    #[test]
    fn v162_a_bateria_do_fone_conectado_veste_no_contrato() {
        // o fone CONECTADO com Battery1.Percentage=75 — a bateria viaja
        // no contrato (o tooltip da barra narra SEM poluir a faixa)
        let mut arvore = arvore_de(Some(true), 1);
        let chave = OwnedObjectPath::try_from("/org/bluez/hci0/dev_0").unwrap();
        // a interface Battery1 é VIZINHA da Device1 no MESMO objeto (a
        // cerca é a interface — nunca substitui o que já vive)
        let mut bprops = HashMap::new();
        bprops.insert("Percentage".to_string(), OwnedValue::from(75u8));
        if let Some(ifaces) = arvore.get_mut(&chave) {
            ifaces.insert("org.bluez.Battery1".to_string(), bprops);
        }
        let st = julga_arvore(&arvore);
        assert_eq!(st.connected, 1);
        assert_eq!(st.bateria_bt, Some(75), "o Percentage do CONECTADO veste");
        // o Percentage mudou = recenso (o tooltip veste a nova na hora)
        let mut bp = HashMap::new();
        bp.insert("Percentage".to_string(), OwnedValue::from(74u8));
        assert!(vale_recenso("org.bluez.Battery1", &bp), "a bateria caindo vale censo");
    }

    #[test]
    fn v162_a_bateria_do_fone_na_gaveta_nao_veste() {
        // o objeto com Battery1 mas SEM Device1.Connected (o fone
        // pareado, guardado na gaveta): a bateria NÃO viaja — só o
        // conectado alimenta o contrato
        let mut arvore = arvore_de(Some(true), 0);
        let mut ifaces = HashMap::new();
        let mut dprops = HashMap::new();
        dprops.insert("Connected".to_string(), OwnedValue::from(false));
        ifaces.insert("org.bluez.Device1".to_string(), dprops);
        let mut bprops = HashMap::new();
        bprops.insert("Percentage".to_string(), OwnedValue::from(90u8));
        ifaces.insert("org.bluez.Battery1".to_string(), bprops);
        arvore.insert(
            OwnedObjectPath::try_from("/org/bluez/hci0/dev_gaveta").unwrap(),
            ifaces,
        );
        let st = julga_arvore(&arvore);
        assert_eq!(st.connected, 0);
        assert_eq!(st.bateria_bt, None, "o fone na gaveta não veste bateria (só o CONECTADO)");
        // sem ninguém com Battery1: None honesto de sempre
        let limpa = julga_arvore(&arvore_de(Some(true), 2));
        assert_eq!(limpa.bateria_bt, None, "sem Battery1 no mundo = None");
    }
    // ── v164 — O AGENTE org.bluez.Agent1 DA CASA ────────────────────────

    #[test]
    fn v164_o_agente_autoriza_o_hid_do_controle_sem_dialogo() {
        // A EVIDÊNCIA do dump-profundo-v163 §6: o 8BitDo conectava e o
        // bluetoothd negava o canal HID com 'Authentication attempt
        // without agent' — o agente da casa autoriza o serviço que o
        // dono conectou (o HID clássico 00001124, o A2DP do fone, o SPP
        // do debug): a palavra é SIM (o NoInputNoOutput da casa)
        assert!(autoriza_servico("00001124-0000-1000-8000-00805f9b34fb"), "o HID do controle conecta SEM diálogo");
        assert!(autoriza_servico("0000110b-0000-1000-8000-00805f9b34fb"), "o A2DP do fone idem");
        assert!(autoriza_servico("00001101-0000-1000-8000-00805f9b34fb"), "o SPP do debug idem");
        // a capacidade do agente é a palavra do BlueZ (Just Works)
        assert_eq!(CAPACIDADE_AGENTE, "NoInputNoOutput");
        assert_eq!(CAMINHO_AGENTE, "/org/bluez/elite/agent");
    }

    #[test]
    fn o_adaptador_ligado_e_o_radio_on_da_verdade() {
        // o cenário do rig: o adaptador Powered=true — o radio_on ACENDE
        let st = julga_arvore(&arvore_de(Some(true), 1));
        assert!(st.radio_on, "Powered=true = o ícone da barra é o ATIVO");
        assert_eq!(st.connected, 1, "um Device com Connected=true conta");
    }

    #[test]
    fn o_adaptador_desligado_nao_e_radio_on() {
        let st = julga_arvore(&arvore_de(Some(false), 0));
        assert!(!st.radio_on, "Powered=false = o ícone cortado é a VERDADE");
        assert_eq!(st.connected, 0);
    }

    #[test]
    fn sem_arvore_e_sem_adaptador_honesto() {
        // o BlueZ sem adaptador (rig de desktop sem dongle): a árvore vazia
        // é o OFF honesto, nunca palpite
        let st = julga_arvore(&HashMap::new());
        assert!(!st.radio_on);
        assert_eq!(st.connected, 0);
        // e o Device Powered NÃO é o rádio (a interface é a cerca: só o
        // org.bluez.Adapter1 decide o ícone)
        let so_device = arvore_de(None, 2);
        let st = julga_arvore(&so_device);
        assert!(!st.radio_on, "Device Powered não é o rádio do adaptador");
        assert_eq!(st.connected, 2);
    }
}
