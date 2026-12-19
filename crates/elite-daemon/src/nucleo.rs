//! O NÚCLEO do daemon: o bus.sock servidor, o censo de boas-vindas e
//! a publicação idempotente do estado vivo.

// ═════════════════════════════════════════════════════════════════════════
// elite-daemon — nucleo.rs (2.0 Fase 2) — O NÚCLEO DO BUS VIVO
// ═════════════════════════════════════════════════════════════════════════
// O Estado global da casa: o bus (quem liga é o `liga_bus` — a porta
// session E o modo game chamam; o segundo é no-op honesto) e a THREAD
// NÚCLEO, que fala com o mundo:
//   · Hello de cliente → o SNAPSHOT DE BOAS-VINDAS dirigido (janelas +
//     mesa + mídia + bluetooth + jogo — o frame 0 da barra e da dock
//     nasce cheio);
//   · Req → o VERBO certo no módulo certo + o Ack ecoado (o pedido
//     mora no módulo que É a verdade daquele domínio: janela no
//     wayland.rs, mídia no mpris.rs, mesa no workspace.rs, jogo no
//     motor de jogo — o craft-game CLI segue como o cérebro manual);
//   · nada de lógica de domínio AQUI (o núcleo é a mesa de despacho —
//     cada pedido nasce, é despachado e o Ack volta no mesmo giro).
//
// 1.0-94 — O DONO ÚNICO (a cura do bus.sock MORTO): `liga_bus` (o
// bind) é da porta `session` — o processo que quer falar SEM a posse
// chama o `BusClient` dele (a porta curta do game-notify, 1.0-107)
// e `pub_bus` publica PELO FIO (o servidor retransmite; o bind antigo
// fazia remove_file+bind e matava o socket do dono no caminho — o
// fóssil que o dump nomeava MORTO com os dois daemons vivos).
// ═════════════════════════════════════════════════════════════════════════

use std::sync::{Arc, OnceLock};

use elite_core::bus::{BusServer, Incoming};
use elite_core::{bus_sock_path, BusMsg, BusReq};

// 1.0-107 — O CLI curto do game-notify MORREU COM O MODO EXTERNO (a
// reescrita F5 · 1.0-124): o estado do jogo mora no `game.rs` do
// daemon — nenhum processo auxiliar conecta ao bus para publicar o
// que o dono já sabe; o craft-game CLI vira CLIENTE do verbo.

/// o estado global (o bus vivo da sessão).
pub struct Estado {
    bus: Arc<BusServer>,
}

static STATE: OnceLock<Estado> = OnceLock::new();

/// liga o bus da sessão (a porta session e o modo game chamam; o
/// segundo chamador é no-op — UMA instância é a lei de sempre).
/// 1.0-94 — O DONO É UM SÓ: o modo game com SESSÃO viva NÃO chama aqui
/// (o game-notify publica pelo BusClient dele); o bind rebinda o caminho e mataria o fio do
/// dono (a classe do bus.sock MORTO do rig da 1.0-93).
pub fn liga_bus() {
    if STATE.get().is_some() {
        return;
    }
    let uid = unsafe { libc::getuid() };
    let caminho = bus_sock_path(uid);
    let Ok((bus, rx)) = BusServer::start(&caminho) else {
        eprintln!("elite-daemon: o bus.sock não ligou em {caminho:?} (a sessão segue sem fio — honesto no papel)");
        return;
    };
    STATE.set(Estado { bus: Arc::clone(&bus) }).ok();
    eprintln!("elite-daemon: bus VIVO no ar ({})", caminho.display());
    std::thread::Builder::new()
        .name("elite-nucleo".into())
        .spawn(move || despacho(bus, rx))
        .ok();
}


/// PUBLICA de qualquer thread da casa (a via curta dos módulos: o bus
/// ausente é silêncio honesto — a sessão sem fio não trava ninguém).
/// 1.0-107 — o lado CLIENTE morreu com o daemon_loop de era (o
/// game-notify publica pelo BusClient DELE, curto como o desk); o bus
/// ausente segue silêncio honesto.
pub fn pub_bus(msg: &BusMsg) {
    if let Some(e) = STATE.get() {
        e.bus.broadcast(msg);
    }
}

/// o SNAPSHOT DE BOAS-VINDAS (o frame 0 do cliente nasce cheio).
fn boas_vindas(bus: &BusServer, cliente: u32) {
    bus.send_to(cliente, &BusMsg::Windows { windows: crate::wayland::windows_mru() });
    bus.send_to(cliente, &BusMsg::Workspace(elite_core::WorkspaceInfo {
        current: crate::workspace::atual(),
        count: crate::workspace::total(),
        label: crate::workspace::nome(crate::workspace::atual()),
    }));
    // F25 (1.0-145) — A MÍDIA VESTE SEMPRE no frame 0: o quadro INTEIRO
    // do motor MPRIS novo (o eleito com título, ou o inativo tipado)
    // hidrata a pílula na hora — a barra que conecta ou reconecta nunca
    // espera o próximo sinal D-Bus para saber a verdade
    bus.send_to(cliente, &BusMsg::Media(crate::mpris::estado()));
    // 1.0-106 — o BLUETOOTH no snapshot (o ícone da barra nasce com a
    // verdade do adaptador — o Powered do BlueZ consultado no arranque;
    // None = BlueZ calado, a barra conserva o cinto próprio dela)
    if let Some(bt) = crate::bluetooth::estado() {
        bus.send_to(cliente, &BusMsg::Bluetooth(bt));
    }
    // 1.0-110 T1 — O ÁUDIO E A REDE NO FRAME 0 (a barra sem belts:
    // TODO estado chega por PUSH do daemon — o boas-vindas é o frame 0
    // honesto, o ícone nasce com a verdade do pactl e do NM sem fork
    // nenhum do lado de lá)
    if let Some(audio) = crate::audio::estado() {
        bus.send_to(cliente, &BusMsg::Audio(audio));
    }
    if let Some(rede) = crate::network::estado() {
        bus.send_to(cliente, &BusMsg::Network(rede));
    }
    // F5 (1.0-124) — O MODO DE JOGO DA CASA MORA NO DAEMON: o estado é
    // o AtomicBool do `game.rs` (um clique, um verbo, uma verdade — o
    // QueryStatus de era e o game-notify externo morreram com a reescrita;
    // o boas-vindas veste o estado REAL do núcleo no frame 0)
    bus.send_to(cliente, &BusMsg::GameMode(crate::game::estado()));
}

/// a mesa de despacho (um pedido nasce, vai ao módulo certo, o Ack volta).
fn despacho(bus: Arc<BusServer>, rx: std::sync::mpsc::Receiver<Incoming>) {
    for msg in rx {
        match msg {
            Incoming::Hello { id, who } => {
                eprintln!("elite-daemon: bus.cliente {id} = {who} (a sessão ganhou olhos)");
                boas_vindas(&bus, id);
            }
            Incoming::Req { cliente, req_id, req } => {
                // F7 (1.0-126) → F8 (1.0-127) — O SONO TEM A THREAD
                // PRÓPRIA E O ACK PRONTAMENTE (a bancada 1.0-126 provou
                // o defeito de era: o `elite-daemon suspend` CLI esperava
                // 3s pelo Ack, o Ack de F7 só voltava DEPOIS do mergulho
                // inteiro — o lock, a superfície, o Suspend do login1 QUE
                // SÓ RESPONDE NO RESUME — e o CLI expirava: o
                // craft-suspend registrava 'elite-daemon suspend
                // indisponível' e descia a QUEDA LOCAL DUPLICADA (o
                // segundo systemctl -i por cima do sono já despachado).
                // A régua F8: a resposta NUNCA bloqueia — o Ack nasce NO
                // NASCIMENTO da thread (ok = o caminho único do sono
                // vestiu), o VEREDITO REAL do mergulho continua colhido
                // PELA thread e vira VOZ no bars.log (dorme_login1 OU a
                // queda systemctl -i — a fila do bus segue livre, o CLI
                // segue curto, o sono segue único)
                if matches!(req, BusReq::Suspend) {
                    let nasceu = std::thread::Builder::new()
                        .name("elite-suspende".into())
                        .spawn(move || {
                            let ok = crate::idle::suspende();
                            // F8 — o veredito REAL vira VOZ no papel da
                            // casa (o Ack já foi: a resposta nunca esperou
                            // o freeze — o journal do logind e o bars.log
                            // continuam sendo a perícia do mergulho)
                            let veredito = if ok {
                                "desceu de verdade"
                            } else {
                                "FALHOU — o log acima nomeia o réu"
                            };
                            eprintln!(
                                "elite-daemon: sono {veredito} (o veredito do mergulho pela thread própria — F8: o Ack prontamente já vestiu o caminho único)"
                            );
                        })
                        .is_ok();
                    if !nasceu {
                        // a thread nem nasceu: o Ack honesto do fracasso
                        bus.send_to(cliente, &BusMsg::Ack { id: req_id, ok: false });
                    } else {
                        // F8 — O ACK PRONTAMENTE: o caminho único vestiu,
                        // o CLI morre CURTO (zero queda local duplicada)
                        bus.send_to(cliente, &BusMsg::Ack { id: req_id, ok: true });
                    }
                    continue;
                }
                let ok = match req {
                    // v169 — O CLIQUE QUE CRUZA A MESA (a reescrita do gate de
                    // era: o `ativa_mesa` julga pela VERDADE INTEIRA — a
                    // presença do protocolo E a tag autoritativa E a janela
                    // minimizada; o clique da dock em janela de OUTRA mesa
                    // leva o viewport à mesa CERTA no MESMO gesto, e a
                    // minimizada RESTAURA na mesa dela — a evidência do
                    // dump_consolidado 1.0-168: "clicar em um app aberto
                    // em outra área pela dock falha em levar/focar a
                    // janela existente").
                    BusReq::Activate { id } => crate::wayland::ativa_mesa(id),
                    BusReq::Minimize { id } => crate::wayland::minimiza(id),
                    BusReq::Close { id } => crate::wayland::fecha(id),
                    // v169 — O RESET DA VIGÍLIA PELO FIO (o craft-idle pede
                    // depois de escrever o idle.conf: os timers de
                    // TELA/TRAVA/SONO renascem com os valores NOVOS no
                    // MESMO instante — o menu novo vale na hora, SEM
                    // relogin e SEM esperar o próximo ciclo do compositor)
                    BusReq::IdleReset => {
                        crate::wayland::reseta_idle();
                        true
                    }
                    BusReq::Snapshot => {
                        boas_vindas(&bus, cliente);
                        true
                    }
                    BusReq::Media(verb) => crate::mpris::cmd(verb),
                    // F5 (1.0-124) — O JOGO PELO NÚCLEO: o verbo veste o
                    // AtomicBool do game.rs (aplica sysfs + inibidor logind
                    // + publica no MESMO gesto — o fork do craft-game de
                    // era e o game-notify morto nasceram exatamente daqui)
                    BusReq::Game(verb) => crate::game::verbo(verb),
                    // F5 (1.0-124) — O PERFIL DE ENERGIA pelo fio (o scroll
                    // do botão de jogo da barra pede AQUI: o daemon guarda,
                    // aplica pelo sysfs e publica — zero powerprofilesctl)
                    BusReq::Profile { to } => crate::game::perfil(to),
                    // v157 — O CABO PELO FIO (o udev 99-elite-power.rules
                    // chama `elite-daemon cabo` no plug/unplug): o daemon
                    // lê o /sys (bateria/tomada/pct), guarda o perfil do
                    // notebook e veste pelo elite-power — o EPP do
                    // amd-pstate-epp/intel_pstate + o DPM do amdgpu, zero
                    // platform_profile; o desktop é no-op honesto.
                    BusReq::PerfilCabo => crate::game::cabo(),
                    // F24 (1.0-144) — O RÁDIO Wi-Fi PELO FIO (o DIREITO do
                    // botão de rede da barra): o Powered do Device do iwd
                    // veste no D-Bus (o LED apaga de verdade — rfkill
                    // interno) e o estado volta pelo ouvido do censo
                    BusReq::WifiRadio { on } => crate::network::set_radio(on),
                    // F29 (1.0-149) — O CABO PELO FIO (o DIREITO da barra
                    // quando o meio ativo é o cabo): o networkctl down/up
                    // na interface cabeada — a rota cai com o link, o
                    // Wi-Fi assume na hora; o polkit da casa autoriza o
                    // wheel sem senha (a action manage-links)
                    BusReq::Ethernet { on } => crate::network::set_ethernet(on),
                    // F29 T6 (1.0-149) — O PLAY MULTI PELO FIO (a pílula
                    // de áudio da barra pede AQUI): o combine nasce/cai no
                    // PipeWire, o default veste/volta e o AudioState novo
                    // publica no MESMO gesto (o publicador do ouvidor de
                    // evento veste o estado no próximo tick — o pactl
                    // subscribe fala do sink novo na hora)
                    BusReq::PlayMulti { on } => {
                        let ok = if on {
                            crate::audio::play_multi_on()
                        } else {
                            crate::audio::play_multi_off()
                        };
                        // o re-snapshot do estado (o fio veste a verdade
                        // na hora — sem esperar o evento do PipeWire)
                        crate::audio::republica_estado();
                        ok
                    }
                    // F33 (1.0-153) — O CENSO DA REDE PEDIDO PELO FIO (a
                    // barra viu a marca de pós-despertar do daemon e
                    // PERGUNTA: o acordar do sono não gera
                    // PropertiesChanged no iwd/networkd quando a visão do
                    // link atravessou o sono inalterada — o ícone da
                    // barra ficava CINZENTO com o fio de pé). O daemon é
                    // o ÚNICO ouvidor de rede da casa (E200 F2: a barra
                    // pede, o daemon sonda e publica); a conexão de
                    // system bus é FRESCA do giro (a convenção dos
                    // verbos de rede da casa) e o revalida_pos_sono veste
                    // o censo + a publicação INCONDICIONAL — o quadro
                    // Network novo acende o ícone no mesmo instante
                    BusReq::CensoRede => {
                        match zbus::blocking::Connection::system() {
                            Ok(c) => {
                                crate::network::revalida_pos_sono(&c);
                                true
                            }
                            Err(_) => false,
                        }
                    }
                    // F31 — O FECHO UNIVERSAL DOS OVERLAYS (a lição do
                    // dump-150: o item do menu.xml abria a janela nova com
                    // a GAVETA travada aberta em cima — o Execute do labwc
                    // não passa pela barra E o nwg-drawer não é cliente do
                    // bus: ninguém descia nada). O pedido veste o caminho
                    // COMPLETO AQUI: a gaveta desce pelo SIGTERM do
                    // gaveta_desce e o broadcast FechaOverlays desce os
                    // menus de camada/popovers de TODAS as barras/docks no
                    // mesmo instante (o who livra o autor do eco — a
                    // escola do cross-dismiss da casa).
                    BusReq::FechaOverlays { who } => {
                        crate::gaveta_desce();
                        bus.broadcast(&BusMsg::FechaOverlays { who });
                        true
                    }
                    // 1.0-100 → v162 — O SYNC + O PEDIDO ATIVO DA MESA (o
                    // audit 99 §4 vestiu o registro; o dump-profundo-v161
                    // provou que SÓ o registro deixava a casa MUDA — o
                    // labwc seguia na mesa dele). Hoje o pedido veste O
                    // CAMINHO DUPLO: o define registra/persiste/publica
                    // E o pede_mesa veste o activate+commit no compositor
                    // (a gramática atômica do ext-workspace-v1); o eco
                    // state.active que volta confirma e o define
                    // idempotente engole o próprio eco. O GoToDesktop do
                    // rc.xml segue como o caminho primário do teclado — o
                    // pedido da casa é o CINTO (dock/CLI/qualquer porta do
                    // bus) que agora veste DE VERDADE.
                    BusReq::DeskSet { to } => {
                        // v169 — O GUARD DO PROTOCOLO MORTO (a cura da mesa
                        // fantasma: sem o ext_workspace_manager o define
                        // vestia SÓ o papel — a dock lia uma mesa que o
                        // compositor NUNCA trocou e o mundo inteiro mentia;
                        // sem protocolo o pedido é RECUSA honesta, o teclado
                        // GoToDesktop do rc.xml segue sendo o caminho)
                        if !crate::workspace::protocolo_vivo() {
                            eprintln!(
                                "elite-daemon: DeskSet recusado — o ext_workspace_manager não está no ar (a mesa fantasma morre aqui)"
                            );
                            bus.send_to(cliente, &BusMsg::Ack { id: req_id, ok: false });
                            continue;
                        }
                        let ok = crate::workspace::define(to);
                        if ok {
                            crate::wayland::pede_mesa(to);
                        }
                        ok
                    }
                    BusReq::DeskStep { dir } => {
                        // v169 — o MESMO guard do DeskSet (o scroll da pílula
                        // sem protocolo não veste papel de mentira)
                        if !crate::workspace::protocolo_vivo() {
                            eprintln!(
                                "elite-daemon: DeskStep recusado — o ext_workspace_manager não está no ar"
                            );
                            bus.send_to(cliente, &BusMsg::Ack { id: req_id, ok: false });
                            continue;
                        }
                        match crate::workspace::passo_alvo(&dir) {
                            Some(alvo) => {
                                let ok = crate::workspace::define(alvo);
                                if ok {
                                    crate::wayland::pede_mesa(alvo);
                                }
                                ok
                            }
                            None => false,
                        }
                    }
                    // v164 — O CINTO DO SendToDesktop (a evidência do
                    // dump-profundo-v163 §3: o wlr-foreign-toplevel NÃO
                    // carrega metadado de workspace e a janela enviada
                    // seguia com a tag VELHA — a dock de outra mesa via
                    // a janela "na mesa de era" e o activate puxava o
                    // compositor DE VOLTA). O rc.xml W-S-* chama
                    // `elite-daemon janela-desk N` ao lado do
                    // SendToDesktop follow=yes: (1) a janela FOCADA
                    // mora na mesa alvo a partir de AGORA (a TABELA
                    // AUTORITATIVA — move_janela); (2) a corrente veste
                    // o alvo (o follow do labwc levou o viewport — o
                    // define registra/persiste/publica); (3) o quadro
                    // de janelas REPUBLICA no mesmo gesto (a dock fica
                    // sabendo ONDE cada janela mora no frame seguinte).
                    // NUNCA pede activate/pede_mesa: o gesto do
                    // compositor já fez o feito — o cinto REGISTRA.
                    BusReq::WindowDesk { to } => {
                        // o alvo segue a MESMA gramática do desk: número
                        // direto OU o passo relativo da casa (left/right/
                        // occupied — o passo calcula da corrente de AGORA,
                        // o cinto é o ÚNICO Execute do bind W-S-*)
                        let alvo = match to.parse::<u32>() {
                            Ok(n) => Some(n),
                            Err(_) => crate::workspace::passo_alvo(&to),
                        };
                        match alvo {
                            // a faixa viva é o juiz de entrada (a tag da
                            // casa nunca mente — fora dela, recusa honesta)
                            Some(alvo) if (1..=crate::workspace::total()).contains(&alvo) => {
                                // (1) a tabela: a janela focada MORA na mesa alvo
                                let janela = crate::wayland::focada();
                                if let Some(j) = janela {
                                    crate::workspace::move_janela(j, alvo);
                                }
                                // (2) a corrente veste o alvo (o follow levou o
                                // viewport; o idempotente de sempre engole o eco
                                // do protocolo que chega em seguida)
                                let ok = crate::workspace::define(alvo);
                                // (3) o quadro NOVO na hora (a dock isola por
                                // mesa NO MESMO frame — zero indicadores de era)
                                if janela.is_some() {
                                    crate::wayland::republica_janelas();
                                }
                                janela.is_some() || ok
                            }
                            _ => false,
                        }
                    }
                    // 1.0-110 T3 → F7 — O VERBO DA SUSPENSÃO NATIVA (o
                    // item "Suspender" da barra E o craft-suspend mandam
                    // AQUI): veste a thread própria com o Ack REAL (o
                    // ramo de cima; o braço abaixo é inalcançável — a
                    // guarda do matches! segura a gramática do enum)
                    BusReq::Suspend => unreachable!("o sono veste a thread própria com Ack real (F7)"),
                };
                bus.send_to(cliente, &BusMsg::Ack { id: req_id, ok });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use elite_core::bus::BusClient;
    // F26 — o MediaState é do QUADRO do snapshot (só o teste consome o
    // tipo importado: no bin de produção o fluxo é BusMsg::Media de
    // mpris::estado — o import de era sobrava no build sem testes)
    use elite_core::MediaState;

    /// F25 (1.0-145) — A BARRA QUE (RE)CONECTA RECEBE O SNAPSHOT DE MÍDIA
    /// VIVO NO FRAME 0: a pílula hidrata na hora, sem esperar o próximo
    /// sinal D-Bus — e a mesa sem mídia manda o quadro INATIVO tipado
    /// (nunca silêncio ambíguo).
    #[test]
    fn f25_o_snapshot_de_boas_vindas_veste_a_midia_viva_na_hora() {
        let _serie = crate::mpris::SERIE.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("elite-nucleo-midia-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sock = dir.join("bus.sock");
        let (srv, rx_nucleo) = BusServer::start(&sock).unwrap();
        let (_cli, rx_bar) = BusClient::connect(&sock, "craft-bar-rs").unwrap();
        let Ok(Incoming::Hello { id, who }) = rx_nucleo.recv_timeout(std::time::Duration::from_secs(2)) else {
            panic!("a barra não se apresentou")
        };
        assert_eq!(who, "craft-bar-rs");

        // a mídia VIVA da mesa (um mpv pausado com título)
        crate::mpris::semeia_para_teste(
            "org.mpris.MediaPlayer2.mpv",
            crate::mpris::Tocada::Pausado,
            crate::mpris::Ficha { titulo: "Stardew OST".into(), artista: String::new() },
        );
        boas_vindas(&srv, id);
        let media = colhe_midia(&rx_bar).expect("o frame 0 não trouxe o quadro de mídia");
        assert!(media.active);
        assert_eq!(media.player_name.as_deref(), Some("org.mpris.MediaPlayer2.mpv"));
        assert_eq!(media.status, elite_core::MediaStatus::Paused);
        assert_eq!(media.title, "Stardew OST");
        assert!(media.artist.is_empty());

        // a mesa SEM mídia: o frame 0 traz o vazio tipado (a pílula desce)
        crate::mpris::semeia_para_teste("org.mpris.MediaPlayer2.mpv", crate::mpris::Tocada::Parado, crate::mpris::Ficha::default());
        boas_vindas(&srv, id);
        let vazia = colhe_midia(&rx_bar).expect("o frame 0 não trouxe o quadro vazio");
        assert!(!vazia.active && vazia.title.is_empty() && vazia.player_name.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// o primeiro quadro de mídia do canal (os outros domínios vêm antes)
    fn colhe_midia(rx: &std::sync::mpsc::Receiver<BusMsg>) -> Option<MediaState> {
        for _ in 0..8 {
            if let Ok(BusMsg::Media(m)) = rx.recv_timeout(std::time::Duration::from_secs(2)) {
                return Some(m);
            }
        }
        None
    }
}
