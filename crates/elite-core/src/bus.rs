//! O BUS da casa: o cliente do socket de comando
//! (`/run/user/UID/elite/bus.sock`) — pede verbos ao daemon e assina o
//! push do estado por MENSAGEM (a ponte acorda o main loop, nunca poll).

// ═════════════════════════════════════════════════════════════════════════
// elite-core::bus — o BUS VIVO da sessão 2.0 (servidor + cliente)
// ═════════════════════════════════════════════════════════════════════════
// A Fase 2 da reconstrução: o bus.sock deixa de ser desenho no papel e
// ganha os dois lados do fio —
//
//   · `BusServer` (o lado do elite-daemon): aceita clientes no
//     `/run/user/$UID/elite/bus.sock`, registra quem chegou (o `Hello`
//     de apresentação é obrigatório — o daemon nomeia no papel do
//     dump), RECEBE os pedidos (`BusReq`) num canal para o núcleo do
//     daemon e PUBLICA os estados (`broadcast`) para todos de uma vez.
//     Cliente morto sai da lista sem drama (EPIPE é evento, não erro).
//
//   · `BusClient` (o lado da barra/dock/telemetria): UMA thread de
//     fundo que conecta, se apresenta e lê QUADROS PARA SEMPRE; cada
//     mensagem vira item de um `Receiver<BusMsg>` que a UI drena no
//     idle (a mesma lei do canal mpsc da casa — a thread NUNCA toca
//     GTK). A reconexão é com backoff exponencial 5→20→100ms (a lição
//     E135: o daemon pode renascer; o cliente honesto reaparece —
//     nunca estado inventado no vácuo). Pedidos (`send_req`) viajam
//     pela MESMA conexão (full-duplex: o leitor é dono da ponta de
//     leitura via try_clone, o escritor da de escrita).
//
// 1.0-94 — O DONO ÚNICO E A PUBLICAÇÃO DE CLIENTE (a cura do bus.sock
// MORTO do rig da 1.0-93): o bind do servidor é de UM processo só — a
// porta `session` do elite-daemon; o modo game (o CLI `game-notify` do
// craft-game manual — 1.0-107: o watcher de era morreu) NÃO rebinda (o
// bind antigo fazia
// remove_file+bind e MATIA o socket do dono da sessão no caminho — o
// fóssil que o dump nomeava MORTO com o daemon vivo). Em vez disso o
// processo sem posse PUBLICA pelo fio: `BusClient::publish` envia um
// quadro de ESTADO e o servidor RETRANSMITE a todos (o contrato antes
// mudo agora fala: publicação de cliente é broadcast da casa).
//
// Leis que este módulo carrega:
//   · std-first: nada de GTK, nada de async — a UI drena o Receiver;
//   · o fio é o quadro do ipc.rs (4B LE + JSON, FRAME_MAX 1 MiB);
//   · o `Hello` é o PRIMEIRO quadro de todo cliente (o sem quadrado
//     do servidor não fala com anônimos — mas não desconecta: só
//     ignora até a apresentação; o cliente honesto sempre apresenta);
//   · Ack é dirigido (send_to) — nunca broadcast de veredito alheio.
// ═════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::io::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::ipc::{bind_bus, recv_frame, send_frame, LeitorQuadros};
use crate::{BusMsg, BusReq};

/// O que chega ao núcleo do daemon pela porta do bus.
#[derive(Debug)]
pub enum Incoming {
    /// um cliente se apresentou (o snapshot de boas-vindas é pedido da
    /// porta — o núcleo manda o estado atual dirigido a ELE)
    Hello { id: u32, who: String },
    /// um cliente pediu um verbo da casa (o eco do Ack é dever do
    /// núcleo: o req_id volta cru no Ack — a correlação é do cliente)
    Req { cliente: u32, req_id: u32, req: BusReq },
}

/// A ficha de um cliente conectado (a ponta de escrita + a identidade).
struct Ficha {
    stream: Mutex<UnixStream>,
    who: String,
}

/// O SERVIDOR do bus (o lado do elite-daemon). Barato de clonar: tudo
/// mora em Arc — o núcleo publica e o accept-loop alimenta a lista.
pub struct BusServer {
    inner: Arc<Inner>,
}

struct Inner {
    clientes: Mutex<HashMap<u32, Arc<Ficha>>>,
    tx_incoming: Sender<Incoming>,
    path: PathBuf,
    /// contadores vivos para o papel do dump (conectados/desconectados)
    n_ligacoes: AtomicU32,
    n_quadros_enviados: AtomicU32,
    /// a vida do servidor: false no Drop — os atendentes fecham os
    /// fios e saem (a morte do bus é EVENTO para os clientes, nunca
    /// um socket aberto apontando para ninguém)
    viva: AtomicBool,
}

impl BusServer {
    /// Liga o bus no caminho e devolve (servidor, canal do núcleo).
    /// A thread de accept nasce AQUI e vive enquanto o servidor viver.
    pub fn start(path: &Path) -> std::io::Result<(Arc<BusServer>, Receiver<Incoming>)> {
        let listener = bind_bus(path)?;
        let (tx, rx) = std::sync::mpsc::channel::<Incoming>();
        let inner = Arc::new(Inner {
            clientes: Mutex::new(HashMap::new()),
            tx_incoming: tx,
            path: path.to_path_buf(),
            n_ligacoes: AtomicU32::new(0),
            n_quadros_enviados: AtomicU32::new(0),
            viva: AtomicBool::new(true),
        });
        let srv = Arc::new(BusServer { inner: Arc::clone(&inner) });
        std::thread::Builder::new()
            .name("elite-bus-accept".into())
            .spawn({
                let listener = listener;
                let inner = inner;
                move || {
                    let mut next_id = 1u32;
                    for conn in listener.incoming() {
                        let Ok(conn) = conn else { continue };
                        let _ = conn.set_read_timeout(Some(Duration::from_secs(120)));
                        let id = next_id;
                        next_id += 1;
                        let inner = Arc::clone(&inner);
                        std::thread::Builder::new()
                            .name(format!("elite-bus-client-{id}"))
                            .spawn(move || atende(inner, id, conn))
                            .ok();
                    }
                }
            })?;
        Ok((srv, rx))
    }

    /// PUBLICA para TODOS os clientes conectados (o fio é serializado
    /// UMA vez; quem morreu no meio sai da lista com voz nenhuma — EPIPE
    /// é evento de sessão, não erro para o núcleo).
    pub fn broadcast(&self, msg: &BusMsg) {
        if let Ok(json) = serde_json::to_vec(msg) {
            transmite(&self.inner, &json, None);
        }
    }

    /// Dirige UMA mensagem a UM cliente (o Ack e o snapshot de boas-
    /// vindas nunca são algazarra coletiva). Cliente id ausente = noop
    /// silencioso (morreu entre o pedido e a resposta — o estado
    /// público seguinte é a fonte da verdade).
    pub fn send_to(&self, id: u32, msg: &BusMsg) {
        let json = match serde_json::to_vec(msg) {
            Ok(j) => j,
            Err(_) => return,
        };
        let guard = self.inner.clientes.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ficha) = guard.get(&id) {
            let mut w = ficha.stream.lock().unwrap_or_else(|e| e.into_inner());
            if write_quadro_cru(&mut *w, &json).is_ok() {
                self.inner.n_quadros_enviados.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Os clientes vivos agora (nomes — o papel do dump pergunta).
    pub fn clientes(&self) -> Vec<String> {
        self.inner
            .clientes
            .lock().unwrap_or_else(|e| e.into_inner())
            .values()
            .map(|f| f.who.clone())
            .collect()
    }

    /// As contagens vivas (o papel do dump pergunta).
    pub fn contadores(&self) -> (u32, u32) {
        (
            self.inner.n_ligacoes.load(Ordering::Relaxed),
            self.inner.n_quadros_enviados.load(Ordering::Relaxed),
        )
    }

    /// O caminho do fio (o dump nomeia).
    pub fn path(&self) -> &Path {
        &self.inner.path
    }
}

impl Drop for BusServer {
    fn drop(&mut self) {
        // a morte do bus é EVENTO: os atendentes fecham os fios das
        // clientes na próxima fatia (≤500ms) — a reconexão delas é
        // para ISSO (o socket aberto apontando para ninguém nunca
        // existiu por desenho)
        self.inner.viva.store(false, Ordering::Relaxed);
    }
}

/// A tarefa por cliente: espera o `Hello` (primeiro quadro), registra
/// a ficha, avisa o núcleo e vira o LEITOR dos pedidos até o fim do
/// fio. O fim limpo é rotina (relogin/exit); o truncado é nomeado no
/// papel e o cliente sai da lista — nunca mistério mudo. O servidor
/// morrendo (viva=false) FECHA os fios: a morte do bus é evento para
/// o cliente (a reconexão E135 é para ISSO).
///
/// 1.0-108 — A LEITURA É POLL, NUNCA TIMEOUT DE FATO (a perícia da
/// dock reconectando — `bus.cliente 3..24` no bars.log): o leitor de
/// era vestia `set_read_timeout(500ms)` e chamava `recv_frame` — o
/// `read_exact` do CORPO do quadro mapeia QUALQUER erro (inclusive
/// WouldBlock/TimedOut) para `Truncated`: um quadro que atravessou
/// o fio FATIADO sob starvation de CPU (o daemon em spin de 95,6%
/// afogando a mesa) tinha o header lido, o corpo cortado no meio pelo
/// teto de fatia — os bytes lidos MORRIAM com o read_exact, o resto
/// do quadro virava LIXO DE ALINHAMENTO (o len seguinte era lixo
/// aleatório > FRAME_MAX) e o `FrameTooBig` fechava o fio: a dock
/// renascia (backoff ≤100ms), pedia de novo, e o próximo quadro
/// fatiado recomeçava a contagem (`bus.cliente 3..24`). A leitura
/// agora é `poll(2)`: SÓ lê quando o KERNEL tem bytes completos à
/// espera (POLLIN — o `read_exact` completa sem teto nenhum no
/// meio); a fatia de 500ms vira o re-conferir da vida do servidor,
/// nunca uma faca no meio do quadro.
fn atende(inner: Arc<Inner>, id: u32, mut conn: UnixStream) {
    // o Hello tem teto de 30s (a porta não conversa com calado)
    let _ = conn.set_read_timeout(Some(Duration::from_secs(30)));
    let hello = match recv_frame(&mut conn) {
        Ok(Some(BusMsg::Hello { who })) => who,
        _ => return, // anônimo ou fio morto: a porta não fala
    };
    let Ok(out) = conn.try_clone() else {
        return; // sem clone não há full-duplex honesto
    };
    // 1.0-108 — O TETO DE ESCRITA DA FICHA (o congelamento silencioso):
    // o `transmite` de era escrevia SEM teto nenhum segurando o lock
    // da lista de clientes — um cliente surdo (leitor morto, buffer do
    // socket cheio) congelava o `write_all` PARA SEMPRE com TODO o bus
    // atrás do lock (bar e dock publicando nada, Ack nunca voltando).
    // O teto de 500ms é o mesmo da fatia de leitura: cliente que não
    // bebe o quadro é REMOVIDO da lista (a transmite já ceifa o morto).
    let _ = out.set_write_timeout(Some(Duration::from_millis(500)));
    let ficha = Arc::new(Ficha {
        stream: Mutex::new(out),
        who: hello.clone(),
    });
    // (a ponta de leitura segue sendo a `conn`; a ficha ficou com o clone)
    inner
        .clientes
        .lock().unwrap_or_else(|e| e.into_inner())
        .insert(id, Arc::clone(&ficha));
    inner.n_ligacoes.fetch_add(1, Ordering::Relaxed);
    let _ = inner.tx_incoming.send(Incoming::Hello { id, who: hello });
    // o LEITOR de pedidos (o mesmo fio, ponta oposta da ficha): BLOQUEIO
    // puro + poll decide a fatia — ver o cabeçalho 1.0-108 acima (o
    // timeout de leitura de era FATIAVA quadros e virava lixo)
    let _ = conn.set_read_timeout(None);
    let fd = conn.as_raw_fd();
    // C11 — o poll autoriza O QUE CHEGOU; o leitor por estado completa
    // o quadro sem `read_exact` bloqueante (um parcial não prende a
    // thread nem perde o alinhamento — o próximo giro continua dele).
    let mut leitor = LeitorQuadros::novo();
    let mut buf = [0u8; 65_536];
    'conexao: loop {
        if !inner.viva.load(Ordering::Relaxed) {
            break; // o servidor morreu: o fio fecha com ele
        }
        let mut pfd = [libc::pollfd { fd, events: libc::POLLIN, revents: 0 }];
        let rc = unsafe { libc::poll(pfd.as_mut_ptr(), 1, 500) };
        if rc < 0 {
            let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
            if errno == libc::EINTR {
                continue; // o sino não é veredito: pergunta de novo
            }
            break; // erro real no fd: o fio fecha honesto
        }
        if rc == 0 {
            continue; // fatia sem evento: a vida é re-conferida no giro
        }
        if pfd[0].revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0
            && pfd[0].revents & libc::POLLIN == 0
        {
            break; // o par morreu no chão do kernel: EOF/erro na hora
        }
        if pfd[0].revents & libc::POLLIN == 0 {
            continue; // acordou sem bytes legíveis: o próximo giro julga
        }
        // blocking UDS devolve o disponível (não espera o quadro inteiro)
        match conn.read(&mut buf) {
            Ok(0) => break, // fim de fio limpo
            Ok(n) => leitor.alimenta(&buf[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
        loop {
            match leitor.quadro() {
                Ok(Some(BusMsg::Req { id: req_id, req })) => {
                    if inner
                        .tx_incoming
                        .send(Incoming::Req { cliente: id, req_id, req })
                        .is_err()
                    {
                        break 'conexao; // o núcleo morreu: o fio inteiro cai junto
                    }
                }
                // 1.0-94 — A PUBLICAÇÃO DE CLIENTE (o contrato que era mudo
                // agora fala): um quadro de ESTADO de quem não é o dono do
                // servidor vira broadcast da casa — o modo game publica as
                // transições pelo fio em vez de roubar o bind. O REMETENTE
                // fica FORA da retransmissão (o eco de volta ao leitor dele
                // renasceria a publicação em loop infinito — a lição é do
                // próprio desenho). Hello/Ack de cliente não são publicação
                // (o Hello já foi dito na porta; o Ack é eco do servidor).
                Ok(Some(msg)) => {
                    if !matches!(msg, BusMsg::Hello { .. } | BusMsg::Ack { .. }) {
                        if let Ok(json) = serde_json::to_vec(&msg) {
                            transmite(&inner, &json, Some(id));
                        }
                    }
                }
                Ok(None) => break, // ainda falta byte: o poll traz o resto
                Err(_) => {
                    // quadro truncado/json inválido: o fio perdeu o
                    // alinhamento de verdade (o par morreu no MEIO do quadro)
                    // — fecha e o cliente honesto renasce pela reconexão E135
                    break 'conexao;
                }
            }
        }
    }
    inner.clientes.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
}

/// A TRANSMISSÃO de um quadro já serializado a TODOS os vivos (o corpo
/// comum do broadcast do servidor E da retransmissão das publicações de
/// cliente — 1.0-94: a escrita é UMA, a lista fala a verdade). O
/// `exceto` tira UM cliente da rota (o remetente da publicação — sem
/// eco, sem loop).
fn transmite(inner: &Arc<Inner>, json: &[u8], exceto: Option<u32>) {
    let mut mortos: Vec<u32> = Vec::new();
    {
        let guard = inner.clientes.lock().unwrap_or_else(|e| e.into_inner());
        for (id, ficha) in guard.iter() {
            if Some(*id) == exceto {
                continue; // o remetente não bebe o próprio eco
            }
            let mut w = ficha.stream.lock().unwrap_or_else(|e| e.into_inner());
            if write_quadro_cru(&mut *w, json).is_err() {
                mortos.push(*id);
            }
        }
    }
    if !mortos.is_empty() {
        let mut guard = inner.clientes.lock().unwrap_or_else(|e| e.into_inner());
        for id in mortos {
            guard.remove(&id);
        }
    }
    inner.n_quadros_enviados.fetch_add(1, Ordering::Relaxed);
}

/// O quadro cru (len + json já serializado — a serialização Única do
/// broadcast; o ipc::send_frame serve quem tem a BusMsg inteira).
fn write_quadro_cru(w: &mut impl Write, json: &[u8]) -> std::io::Result<()> {
    let len = json.len() as u32;
    if len > crate::ipc::FRAME_MAX {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "quadro acima do teto",
        ));
    }
    w.write_all(&len.to_le_bytes())?;
    w.write_all(json)?;
    w.flush()
}

// ── O CLIENTE (a barra, a dock, a telemetria, o modo game) ─────────────

/// O cliente do bus da sessão: uma thread de fundo lê quadros para
/// sempre (com reconexão honesta) e entrega cada `BusMsg` no Receiver.
/// Os PEDIDOS viajam pelo MESMO fio (a escrita é serializada por Mutex;
/// a leitura mora na thread — full-duplex de UnixStream).
pub struct BusClient {
    out: Mutex<UnixStream>,
    next_req_id: AtomicU32,
    path: PathBuf,
    who: String,
    /// v165 — A VIDA DO FIO (a evidência do dump-unificado-v164 §2:
    /// o daemon morto deixava a dock/bar com os ícones CONGELADOS no
    /// último quadro — o canal da UI nunca fecha porque a thread
    /// leitora reconecta para sempre, e a UI nunca ficava sabendo da
    /// queda). A bandeira é da PONTA da thread leitora: `false` no
    /// instante em que o fio cai, `true` quando o daemon responde de
    /// novo (o boas-vindas da reconexão repõe o quadro inteiro na
    /// hora — a UI lê `vivo()` no tick dela e veste o estado morto
    /// em vez do congelado).
    vivo: AtomicBool,
}

impl BusClient {
    /// v165 — O FIO ESTÁ VIVO AGORA? (a queda acende/feneca na thread
    /// leitora; a UI pergunta no tick — o estado morto é VESTIDO, o
    /// quadro congelado de era nunca mais passa por vivo).
    pub fn vivo(&self) -> bool {
        self.vivo.load(Ordering::Relaxed)
    }

    /// Conecta, se apresenta e devolve (cliente, canal das mensagens).
    /// `None` honesto quando o daemon ainda não existe (o chamador
    /// reaparece — a casa não inventa estado no vácuo).
    pub fn connect(
        path: &Path,
        who: &str,
    ) -> Option<(Arc<BusClient>, Receiver<BusMsg>)> {
        let mut stream = crate::ipc::connect_bus(path)?;
        send_frame(&mut stream, &BusMsg::Hello { who: who.to_string() }).ok()?;
        let out = stream.try_clone().ok()?;
        // 1.0-93 — o teto da casa veste a ponta de escrita do clone
        // também (o try_clone não herda os timeouts do original; o
        // set_write_timeout pede Option — o None seria SEM teto)
        let _ = out.set_write_timeout(Some(Duration::from_millis(crate::IPC_CONNECT_TETO_MS)));
        let (tx, rx) = std::sync::mpsc::channel::<BusMsg>();
        let cli = Arc::new(BusClient {
            out: Mutex::new(out),
            next_req_id: AtomicU32::new(1),
            path: path.to_path_buf(),
            who: who.to_string(),
            vivo: AtomicBool::new(true),
        });
        // a thread leitora: vive no fio, reconecta com backoff (a lição
        // E135 da dock: 5 → 20 → 100ms; o daemon pode renascer)
        {
            let cli = Arc::clone(&cli);
            let stream = stream;
            std::thread::Builder::new()
                .name("elite-bus-leitor".into())
                .spawn(move || {
                    let mut s = stream;
                    let mut back = 5u64;
                    'conexao: loop {
                        // C11 — a thread leitora também para de depender do
                        // `recv_frame` bloqueante: poll autoriza os bytes,
                        // o leitor por estado completa o quadro; o fio que
                        // cai no meio de um parcial sai no giro (e reconecta)
                        let fd = s.as_raw_fd();
                        let mut leitor = LeitorQuadros::novo();
                        let mut buf = [0u8; 65_536];
                        'fio: loop {
                            let mut pfd = [libc::pollfd { fd, events: libc::POLLIN, revents: 0 }];
                            let rc = unsafe { libc::poll(pfd.as_mut_ptr(), 1, 500) };
                            if rc < 0 {
                                let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
                                if errno == libc::EINTR {
                                    continue;
                                }
                                break;
                            }
                            if rc == 0 {
                                continue;
                            }
                            if pfd[0].revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0
                                && pfd[0].revents & libc::POLLIN == 0
                            {
                                break;
                            }
                            if pfd[0].revents & libc::POLLIN == 0 {
                                continue;
                            }
                            match s.read(&mut buf) {
                                Ok(0) => break,
                                Ok(n) => leitor.alimenta(&buf[..n]),
                                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                                Err(_) => break,
                            }
                            loop {
                                match leitor.quadro() {
                                    Ok(Some(msg)) => {
                                        if cli.envia_canal(&tx, msg).is_err() {
                                            return; // a UI foi embora: fim
                                        }
                                    }
                                    Ok(None) => break,
                                    Err(_) => break 'fio,
                                }
                            }
                        }
                        // v165 — o fio CAIU: a UI fica sabendo no próximo
                        // tick dela (o congelado de era nunca mais passa
                        // por vivo — a queda é ESTADO, não silêncio)
                        cli.vivo.store(false, Ordering::Relaxed);
                        // reconexão honesta: o fio renasce quando o
                        // daemon renascer (nunca estado inventado)
                        loop {
                            std::thread::sleep(Duration::from_millis(back));
                            back = (back * 4).min(100);
                            if let Some(mut nova) = crate::ipc::connect_bus(&cli.path) {
                                if send_frame(
                                    &mut nova,
                                    &BusMsg::Hello { who: cli.who.clone() },
                                )
                                .is_ok()
                                {
                                    // a ponta de escrita troca junto
                                    if let Ok(clone) = nova.try_clone() {
                                        // (idem: o clone veste o teto)
                                        let _ = clone.set_write_timeout(
                                            Some(Duration::from_millis(crate::IPC_CONNECT_TETO_MS)),
                                        );
                                        *cli.out.lock().unwrap_or_else(|e| e.into_inner()) = clone;
                                    }
                                    s = nova;
                                    back = 5;
                                    // v165 — o daemon RESPONDEU de novo: a
                                    // bandeira acende ANTES do quadro de
                                    // boas-vindas (a UI veste o vivo na
                                    // hora e o snapshot repõe o estado)
                                    cli.vivo.store(true, Ordering::Relaxed);
                                    continue 'conexao;
                                }
                            }
                        }
                    }
                })
                .ok()?;
        }
        Some((cli, rx))
    }

    fn envia_canal(&self, tx: &Sender<BusMsg>, msg: BusMsg) -> Result<(), ()> {
        tx.send(msg).map_err(|_| ())
    }

    /// Envia um pedido ao daemon. O `id` do Ack é o retorno (o eco cru
    /// — a correlação é dever de quem pediu). `None` = fio morto AGORA
    /// (a reconexão vem; o chamador decide repetir ou esperar estado).
    /// 1.0-108 — O FIO ENVENENADO MORRE LIMPO: a escrita que morre no
    /// MEIO (teto de 500ms/EPIPE) deixa o stream DESALINHADO — o
    /// servidor leria o resto do quadro como um len de lixo e fecharia
    /// o fio mais tarde (churn de reconexão sem dono). O `shutdown`
    /// fecha o socket NO INTEIRO: o leitor de fundo vê o EOF na hora,
    /// a reconexão E135 renasce a conexão LIMPA — o erro vira evento,
    /// nunca lixo alheio no protocolo.
    pub fn send_req(&self, req: BusReq) -> Option<u32> {
        let id = self.next_req_id.fetch_add(1, Ordering::Relaxed);
        let msg = BusMsg::Req { id, req };
        let mut w = self.out.lock().unwrap_or_else(|e| e.into_inner());
        if send_frame(&mut *w, &msg).is_err() {
            let _ = w.shutdown(std::net::Shutdown::Both);
            return None;
        }
        Some(id)
    }

    /// 1.0-94 — PUBLICA um estado pelo fio (o modo game sem posse do
    /// servidor fala AQUI): o quadro cruza a MESMA conexão e o dono do
    /// bus retransmite aos demais clientes (o eco NÃO volta — o
    /// remetente já sabe o que publicou). `false` = fio morto agora.
    pub fn publish(&self, msg: &BusMsg) -> bool {
        // 1.0-108 — o MESMO veneno do send_req: escrita morta no meio
        // envenena o alinhamento; o shutdown entrega o EOF ao leitor e
        // a reconexão nasce limpa (ver send_req)
        let mut w = self.out.lock().unwrap_or_else(|e| e.into_inner());
        if send_frame(&mut *w, msg).is_err() {
            let _ = w.shutdown(std::net::Shutdown::Both);
            return false;
        }
        true
    }
}

/// v186 (P1.3) — O PEDIDO AVULSO DE UM TIRO: abre um fio curto (Hello +
/// Req), espera o Ack até `teto` e fecha — sem thread leitora residente
/// (o `BusClient` de vida longa é da barra/dock/daemon; o card do toggle
/// e o CLI `elite-daemon overlays` só precisam disparar UM verbo e sair).
/// `true` = Ack recebido (daemon cuidou); `false` = daemon ausente, fio
/// morto ou Ack fora do teto (o chamador decide a rede de baixo).
pub fn envia_req_avulso(path: &Path, who: &str, req: BusReq, teto: Duration) -> bool {
    let Some(mut stream) = crate::ipc::connect_bus(path) else {
        return false;
    };
    if send_frame(&mut stream, &BusMsg::Hello { who: who.to_string() }).is_err() {
        return false;
    }
    let msg = BusMsg::Req { id: 1, req };
    if send_frame(&mut stream, &msg).is_err() {
        return false;
    }
    let prazo = std::time::Instant::now() + teto;
    let mut leitor = LeitorQuadros::novo();
    let mut buf = [0u8; 4096];
    loop {
        let resta = prazo.saturating_duration_since(std::time::Instant::now());
        if resta.is_zero() {
            return false;
        }
        let fd = stream.as_raw_fd();
        let mut pfd = [libc::pollfd { fd, events: libc::POLLIN, revents: 0 }];
        let ms = resta.as_millis().min(i32::MAX as u128) as i32;
        let rc = unsafe { libc::poll(pfd.as_mut_ptr(), 1, ms) };
        if rc < 0 {
            if std::io::Error::last_os_error().raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return false;
        }
        if rc == 0 {
            return false;
        }
        match stream.read(&mut buf) {
            Ok(0) => return false,
            Ok(n) => leitor.alimenta(&buf[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return false,
        }
        loop {
            match leitor.quadro() {
                Ok(Some(BusMsg::Ack { ok, .. })) => return ok,
                Ok(Some(_)) => continue,
                Ok(None) => break,
                Err(_) => return false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BusMsg, BusReq, GameModeState, PowerProfile, WindowInfo};
    use std::path::PathBuf;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "elite-bus-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn o_bus_vivo_completo_hello_broadcast_req_ack() {
        // O CIRCUITO INTEIRO da Fase 2: o daemon liga o bus, dois
        // clientes se apresentam, o daemon PUBLICA para os dois, um
        // cliente PEDE, o núcleo ecoa o Ack dirigido — e o papel
        // nomeia os clientes vivos.
        let dir = tmpdir("circuito");
        let sock = dir.join("bus.sock");
        let (srv, rx_nucleo) = BusServer::start(&sock).unwrap();

        // os DOIS clientes (barra e dock)
        let (bar, rx_bar) = BusClient::connect(&sock, "craft-bar-rs").unwrap();
        let (_dock, rx_dock) = BusClient::connect(&sock, "craft-dock-rs").unwrap();

        // o núcleo vê os dois Hellos (com identidade — o id é do
        // SERVIDOR; quem é quem mora no `who`, nunca na ordem de chegada)
        let mut ids = HashMap::new();
        let mut esperando = 2;
        while esperando > 0 {
            match rx_nucleo.recv_timeout(Duration::from_secs(2)).unwrap() {
                Incoming::Hello { id, who } => {
                    assert!(!who.is_empty());
                    ids.insert(who, id);
                    esperando -= 1;
                }
                Incoming::Req { .. } => panic!("pedido antes da hora"),
            }
        }
        let id_bar = *ids.get("craft-bar-rs").expect("a barra se apresentou");
        // o snapshot de boas-vindas é DIRIGIDO (send_to, nunca broadcast)
        srv.send_to(id_bar, &BusMsg::Windows { windows: vec![] });
        let Ok(BusMsg::Windows { windows }) = rx_bar.recv_timeout(Duration::from_secs(2))
        else {
            panic!("a barra não recebeu o snapshot dirigido")
        };
        assert!(windows.is_empty());
        assert!(
            rx_dock.recv_timeout(Duration::from_millis(50)).is_err(),
            "o snapshot dirigido não vaza para a dock"
        );

        // o BROADCAST alcança os DOIS no mesmo instante
        srv.broadcast(&BusMsg::GameMode(GameModeState {
            active: true,
            profile: PowerProfile::Performance,
        }));
        for rx in [&rx_bar, &rx_dock] {
            let msg = rx.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(matches!(msg, BusMsg::GameMode(_)), "chegou {msg:?}");
        }

        // o PEDIDO da dock cruza e o Ack DIRIGIDO volta
        let id_ack = bar.send_req(BusReq::Close { id: 42 }).unwrap();
        match rx_nucleo.recv_timeout(Duration::from_secs(2)).unwrap() {
            Incoming::Req { cliente, req_id, req: BusReq::Close { id: janela } } => {
                assert_eq!(janela, 42);
                assert_eq!(id_ack, req_id);
                srv.send_to(cliente, &BusMsg::Ack { id: req_id, ok: true });
            }
            other => panic!("o pedido não chegou como esperado: {other:?}"),
        }
        let msg = rx_bar.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(msg, BusMsg::Ack { id: id_ack, ok: true });

        // o papel nomeia os clientes vivos
        let mut nomes = srv.clientes();
        nomes.sort();
        assert_eq!(nomes, vec!["craft-bar-rs".to_string(), "craft-dock-rs".to_string()]);

        // contadores vivos (o dump pergunta)
        let (lig, quadros) = srv.contadores();
        assert!(lig >= 2 && quadros >= 3, "contadores: {lig}/{quadros}");
        assert!(srv.path().ends_with("bus.sock"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_publicacao_do_cliente_vira_broadcast_sem_eco() {
        // 1.0-94 — o modo game (cliente SEM posse do servidor) publica
        // GameMode pelo fio; a barra (outro cliente) recebe o estado;
        // o game NÃO bebe o próprio eco (o eco re-publicado em loop
        // infinito nasceria aí — o remetente fica fora da rota).
        let dir = tmpdir("publica");
        let sock = dir.join("bus.sock");
        let (srv, rx_nucleo) = BusServer::start(&sock).unwrap();
        let (game, rx_game) = BusClient::connect(&sock, "game").unwrap();
        let (_bar, rx_bar) = BusClient::connect(&sock, "bar").unwrap();
        // os dois Hellos assentam no servidor
        let mut faltam = 2;
        while faltam > 0 {
            if let Ok(Incoming::Hello { .. }) = rx_nucleo.recv_timeout(Duration::from_secs(2)) {
                faltam -= 1;
            }
        }
        // as boas-vindas (snapshot dirigido) assentam nos DOIS canais
        std::thread::sleep(Duration::from_millis(150));
        while rx_game.try_recv().is_ok() {}
        while rx_bar.try_recv().is_ok() {}
        // o game publica; a barra recebe; o game não
        assert!(game.publish(&BusMsg::GameMode(GameModeState {
            active: true,
            profile: PowerProfile::Performance,
        })));
        let msg = rx_bar.recv_timeout(Duration::from_secs(2)).expect("a publicação não alcançou a barra");
        match msg {
            BusMsg::GameMode(g) => assert!(g.active, "chegou {g:?}"),
            other => panic!("a publicação não veio como estado: {other:?}"),
        }
        assert!(
            rx_game.recv_timeout(Duration::from_millis(200)).is_err(),
            "o eco voltou ao remetente — o loop infinito nasceria aí"
        );
        let _ = srv;
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cliente_morre_e_o_broadcast_segue_para_os_vivos() {
        // a barra cai (relogin): EPIPE é evento; o broadcast seguinte
        // alcança quem ficou e a lista de vivos fala a verdade
        let dir = tmpdir("morte");
        let sock = dir.join("bus.sock");
        let (srv, rx_nucleo) = BusServer::start(&sock).unwrap();
        let (bar, rx_bar) = BusClient::connect(&sock, "bar").unwrap();
        {
            let (_dock, _rx) = BusClient::connect(&sock, "dock").unwrap();
            // os Hellos assentam no servidor ANTES do broadcast (o
            // registro é assíncrono: quem ainda não se apresentou ao
            // núcleo não está na lista — o contrato do fio vivo)
            let mut faltam = 2;
            while faltam > 0 {
                if let Ok(Incoming::Hello { .. }) = rx_nucleo.recv_timeout(Duration::from_secs(2)) {
                    faltam -= 1;
                }
            }
            srv.broadcast(&BusMsg::Workspace(crate::WorkspaceInfo {
                current: 1,
                count: 4,
                label: None,
            }));
            let _ = rx_bar.recv_timeout(Duration::from_secs(2)).unwrap();
            // a dock cai AQUI (o escopo fecha): o fio morre com ela
        }
        // deixa a morte assentar no leitor do servidor
        std::thread::sleep(Duration::from_millis(100));
        // v160 — O VARIANTE MORTO `BusMsg::Window(WindowInfo)` SAIU DO FIO
        // (nunca foi produzido pelo daemon: o snapshot viaja INTEIRO no
        // `Windows`; o broadcast de prova veste o variante VIVO — a
        // WindowInfo de sempre mora na LISTA, nunca sozinha)
        srv.broadcast(&BusMsg::Windows {
            windows: vec![WindowInfo {
                id: 1,
                app_id: "foot".into(),
                title: None,
                focused: false,
                minimized: false,
                maximized: false,
                fullscreen: false,
                desk: None,
                on_current_workspace: None,
            }],
        });
        assert!(rx_bar.recv_timeout(Duration::from_secs(2)).is_ok());
        let _ = bar; // a barra segue viva até aqui
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn o_anonimo_sem_hello_e_ignorado_sem_misterio() {
        // o contrato: o primeiro quadro é o Hello; quem fala outra
        // coisa primeiro não entra na lista (a porta não conversa com
        // anônimos) — o fio simplesmente não registra ninguém
        let dir = tmpdir("anonimo");
        let sock = dir.join("bus.sock");
        let (srv, rx_nucleo) = BusServer::start(&sock).unwrap();
        let mut s = crate::ipc::connect_bus(&sock).unwrap();
        send_frame(
            &mut s,
            &BusMsg::Req { id: 1, req: BusReq::Activate { id: 99 } },
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(120));
        assert!(srv.clientes().is_empty(), "anônimo registrado!?");
        assert!(rx_nucleo.try_recv().is_err(), "pedido de anônimo aceito!?");
        // e o fio do anônimo morre sozinho (o servidor corta na 1ª msg)
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cliente_reconecta_quando_o_daemon_renasce() {
        // A LIÇÃO E135: o daemon cai (relogin do bus), o cliente volta
        // com o MESMO canal para a UI — a reconexão é transparente para
        // quem drena o Receiver
        let dir = tmpdir("reconecta");
        let sock = dir.join("bus.sock");
        let (srv, rx1) = BusServer::start(&sock).unwrap();
        let (_bar, rx_bar) = BusClient::connect(&sock, "bar").unwrap();
        // o Hello assenta no servidor antes da 1ª publicação (o registro
        // é assíncrono — mesmo contrato dos outros testes)
        assert!(matches!(
            rx1.recv_timeout(Duration::from_secs(2)),
            Ok(Incoming::Hello { .. })
        ));
        srv.broadcast(&BusMsg::Workspace(crate::WorkspaceInfo {
            current: 2,
            count: 4,
            label: None,
        }));
        assert!(rx_bar.recv_timeout(Duration::from_secs(2)).is_ok());
        // o daemon MORRE: o servidor cai inteiro (threads e clientes)
        drop(srv);
        drop(rx1);
        std::thread::sleep(Duration::from_millis(150));
        // o daemon RENASCE no MESMO caminho
        let (srv2, rx2) = BusServer::start(&sock).unwrap();
        // o cliente reaparece sozinho (backoff ≤100ms) e o Hello chega
        let mut achou = false;
        for _ in 0..40 {
            if let Ok(Incoming::Hello { who, .. }) = rx2.try_recv() {
                assert_eq!(who, "bar");
                achou = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(achou, "o cliente não reconectou no daemon novo");
        // e o broadcast do daemon novo alcança o cliente velho (mesmo
        // canal rx_bar — a UI nunca soube do intervalo)
        srv2.broadcast(&BusMsg::Media(crate::MediaState {
            active: true,
            player_name: Some("org.mpris.MediaPlayer2.mpv".into()),
            status: crate::MediaStatus::Playing,
            title: "Stardew OST".into(),
            artist: String::new(),
            can_previous: true,
            can_next: true,
            can_play_pause: true,
        }));
        assert!(rx_bar.recv_timeout(Duration::from_secs(2)).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
