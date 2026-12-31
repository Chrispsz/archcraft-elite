//! O IPC UNIX do bus: o socket datagrama com o gate de instância
//! única, o teto de escrita e a gramática de quadros de sempre.

// ═════════════════════════════════════════════════════════════════════════
// elite-core::ipc — o protocolo do bus.sock (o fio da casa 2.0)
// ═════════════════════════════════════════════════════════════════════════
// UDS da sessão em /run/user/$UID/elite/bus.sock. O fio é simples e
// determinístico: 4 bytes little-endian de comprimento + o JSON da msg.
// Sem servidor de middleware: o elite-daemon é O dono do socket (bind),
// os módulos gráficos são clientes que assinam; o craft-dump lê por
// conexão única. Bloqueio puro do std — epoll/ZMQ viria depois de
// PROVADO que o bloqueio dói (a lei da casa: zero polling, o resto é
// evento).
// ═════════════════════════════════════════════════════════════════════════

use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;

use crate::BusMsg;

/// O comprimento máximo de um quadro (1 MiB) — o fio não é lixeira;
/// msg maior é bug de quem enviou, não cabeça para o leitor.
pub const FRAME_MAX: u32 = 1024 * 1024;

#[derive(Debug)]
pub enum IpcError {
    Io(std::io::Error),
    Json(serde_json::Error),
    /// quadro maior que o FRAME_MAX — a mensagem nunca entra
    FrameTooBig(u32),
    /// o par fechou no meio do quadro (a sessão morrendo é evento, não erro mudo)
    Truncated,
}

impl std::fmt::Display for IpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IpcError::Io(e) => write!(f, "io: {e}"),
            IpcError::Json(e) => write!(f, "json: {e}"),
            IpcError::FrameTooBig(n) => write!(f, "quadro {n} > {FRAME_MAX}"),
            IpcError::Truncated => write!(f, "quadro truncado (par morreu no meio)"),
        }
    }
}

impl std::error::Error for IpcError {}

impl From<std::io::Error> for IpcError {
    fn from(e: std::io::Error) -> Self {
        IpcError::Io(e)
    }
}

impl From<serde_json::Error> for IpcError {
    fn from(e: serde_json::Error) -> Self {
        IpcError::Json(e)
    }
}

/// Escreve um quadro completo (len LE + json).
pub fn send_frame(w: &mut impl Write, msg: &BusMsg) -> Result<(), IpcError> {
    let json = serde_json::to_vec(msg)?;
    let len = json.len() as u32;
    if len > FRAME_MAX {
        return Err(IpcError::FrameTooBig(len));
    }
    w.write_all(&len.to_le_bytes())?;
    w.write_all(&json)?;
    w.flush()?;
    Ok(())
}

/// C11 — O LEITOR DE QUADROS POR ESTADO (o antídoto do `recv_frame`
/// bloqueante depois do `poll`): os bytes que chegam do fd são
/// empilhados num buffer POR CONEXÃO; `quadro()` só devolve uma
/// mensagem quando o comprimento + o JSON INTEIRO já estão no buffer —
/// um quadro parcial (ou um par que travou no meio) NUNCA prende a
/// thread: o poll volta a cada fatia, confere a vida do servidor e
/// fecha/retoma sem perder o alinhamento do fio.
pub struct LeitorQuadros {
    buf: Vec<u8>,
}

impl LeitorQuadros {
    pub fn novo() -> Self {
        Self { buf: Vec::new() }
    }

    /// empilha bytes lidos do fd (o chamador lê o que o poll autorizou).
    pub fn alimenta(&mut self, dados: &[u8]) {
        self.buf.extend_from_slice(dados);
    }

    /// TRUE = sobrou meio quadro no buffer (o EOF nesse estado é
    /// truncamento, não fim limpo).
    pub fn tem_parcial(&self) -> bool {
        !self.buf.is_empty()
    }

    /// Extrai o próximo quadro COMPLETO do buffer; `Ok(None)` = ainda
    /// falta byte (o fio segue alinhado para a próxima leitura).
    pub fn quadro(&mut self) -> Result<Option<BusMsg>, IpcError> {
        if self.buf.len() < 4 {
            return Ok(None);
        }
        let len = u32::from_le_bytes([self.buf[0], self.buf[1], self.buf[2], self.buf[3]]);
        if len > FRAME_MAX {
            return Err(IpcError::FrameTooBig(len));
        }
        if len == 0 {
            return Err(IpcError::Truncated);
        }
        let total = 4usize.saturating_add(len as usize);
        if self.buf.len() < total {
            return Ok(None);
        }
        let msg = serde_json::from_slice::<BusMsg>(&self.buf[4..total])?;
        self.buf.drain(..total);
        Ok(Some(msg))
    }
}

/// Lê um quadro completo (len LE + json) — `Ok(None)` = o par fechou LIMPO
/// antes de qualquer byte (fim de fio legítimo).
pub fn recv_frame(r: &mut impl Read) -> Result<Option<BusMsg>, IpcError> {
    let mut len_buf = [0u8; 4];
    match r.read_exact(&mut len_buf) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    let len = u32::from_le_bytes(len_buf);
    if len > FRAME_MAX {
        return Err(IpcError::FrameTooBig(len));
    }
    if len == 0 {
        return Err(IpcError::Truncated);
    }
    let mut json = vec![0u8; len as usize];
    r.read_exact(&mut json).map_err(|_| IpcError::Truncated)?;
    Ok(Some(serde_json::from_slice(&json)?))
}

/// LIGA o socket da sessão: bind no caminho (o tmpfs da sessão já existe),
/// com o cleanup honesto do fóssil (socket órfão de sessão morta é
/// desconectado — o labwc relogin deixa o fio morto no disco).
///
/// BB-F15-10 (Frente 15 · 1.0-134) — O MODO 0600 EXPLÍCITO: o bind de
/// UnixListener herda o umask do processo (0755 & ~umask na prática) — o
/// runtime dir 0700 do systemd MITIGA, mas o belt da casa é o socket
/// FECHAR a porta por si: 0600 dono-ler-escrever, nada de grupo/outros
/// (o bus da sessão é do dono — nenhuma outra credencial conecta).
pub fn bind_bus(path: &Path) -> std::io::Result<UnixListener> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let _ = std::fs::remove_file(path); // fóssil órfão sai (errno tolerado)
    let listener = UnixListener::bind(path)?;
    // o belt do modo (best-effort: filesystems exóticos não derrubam o bus)
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    Ok(listener)
}

/// CONECTA como cliente (None = o daemon ainda não subiu — o cliente
/// honesto reaparece; a casa não inventa estado).
/// 1.0-93 — O TETO DE 500ms (a ordem do dono, rig da 1.0-92: nenhum
/// CLI/cliente da casa pode TRAVAR esperando um daemon ocupado — o
/// `connect_timeout` com o `IPC_CONNECT_TETO_MS` corta a classe dos
/// 49s no osso; o UDS local sadio conecta em µs, o teto só morde o
/// mundo doente). A ESCRITA também veste o teto: um daemon engasgado
/// com o buffer cheio recebe `WouldBlock` honesto em vez de segurar o
/// chamador para sempre (o leitor NÃO veste — o timeout de leitura
/// seria lido como QUEDA pelo BusClient e viraria churn de reconexão).
pub fn connect_bus(path: &Path) -> Option<UnixStream> {
    use std::time::Duration;
    let teto = Duration::from_millis(crate::IPC_CONNECT_TETO_MS);
    // (o std NÃO traz connect_timeout para UDS — o TcpStream tem, o
    // Unix NÃO; o teto nasce do CANAL: uma thread curta conecta e o
    // chamador espera NO MÁXIMO o teto — o UDS sadio conecta em µs, o
    // doente fica no teto sem segurar ninguém; a thread que chega
    // tarde morre sozinha com o canal fechado, a conexão órfã cai no
    // Drop dela)
    let alvo = path.to_path_buf();
    let (tx, rx) = std::sync::mpsc::channel::<UnixStream>();
    std::thread::spawn(move || {
        if let Ok(s) = UnixStream::connect(&alvo) {
            let _ = tx.send(s);
        }
    });
    let stream = rx.recv_timeout(teto).ok()?;
    let _ = stream.set_write_timeout(Some(teto));
    Some(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GameModeState, PowerProfile};
    use std::io::Cursor;

    #[test]
    fn quadro_vai_e_volta_pelo_fio() {
        let msg = BusMsg::Hello { who: "craft-bar-rs".into() };
        let mut wire = Vec::new();
        send_frame(&mut wire, &msg).unwrap();
        let mut cur = Cursor::new(wire);
        let back = recv_frame(&mut cur).unwrap().unwrap();
        assert_eq!(back, msg);
    }

    #[test]
    fn fim_de_fio_limpo_e_nenhum_menos_que_um_erro_mudo() {
        let mut cur = Cursor::new(Vec::<u8>::new());
        assert!(matches!(recv_frame(&mut cur), Ok(None)));
    }

    #[test]
    fn quadro_monstro_e_rejeitado_na_porta() {
        let len = (FRAME_MAX + 1).to_le_bytes();
        let mut cur = Cursor::new(len.to_vec());
        let err = recv_frame(&mut cur).unwrap_err();
        assert!(matches!(err, IpcError::FrameTooBig(_)));
    }

    // BB-F15-10 (Frente 15 · 1.0-134) — O REGRESSO DO MODO: o bus.sock
    // nasce 0600 MESMO com umask folgado de processo (a era herdava
    // 0755 & ~umask — o cinto era só o 0700 do runtime dir do systemd)
    #[test]
    fn bus_sock_nasce_0600_mesmo_com_umask_folgado() {
        let dir = std::env::temp_dir().join(format!("elite-ipc-modo-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sock = dir.join("bus.sock");
        let velho = umask_folgado();
        let listener = bind_bus(&sock).unwrap();
        let modo = std::fs::metadata(&sock).unwrap().permissions().mode();
        let _ = listener;
        let _ = std::fs::remove_file(&sock);
        let _ = std::fs::remove_dir(&dir);
        unsafe { libc::umask(velho) };
        assert_eq!(modo & 0o777, 0o600, "o bus.sock tem que nascer 0600 (BB-F15-10)");
    }

    // umask 022 é o folgado comum (0755 & ~022 = 0755: a era nascia
    // aberta para grupo/outros) — o teste veste EXATAMENTE ele para
    // provar que o 0600 vem do bind_bus, não do ambiente
    fn umask_folgado() -> u32 {
        unsafe { libc::umask(0o022) }
    }

    // F30 — A borda do comprimento ZERO: um quadro com len=0 não é fim de
    // fio limpo nem JSON de mentira — é o TRUNCADO nomeado (a era de um
    // `vec![0u8; 0]` no read_exact devolveria Ok de um corpo vazio no
    // parser; o contrato nomeia o réu na porta)
    #[test]
    fn quadro_de_comprimento_zero_e_o_truncado_nomeado() {
        let mut cur = Cursor::new(0u32.to_le_bytes().to_vec());
        let err = recv_frame(&mut cur).unwrap_err();
        assert!(matches!(err, IpcError::Truncated));
    }

    // F30 — A borda do PAYLOAD LIXO: comprimento válido + bytes que não
    // falam JSON nenhum — o leitor NUNCA entra em pânico, o erro é o Json
    // nomeado (o fio de mentira da sessão viva pode mandar lixo: o daemon
    // renasce o leitor, não o core dump)
    #[test]
    fn payload_lixo_e_o_erro_json_nomeado() {
        let lixo = b"nao sou json nenhum".to_vec();
        let mut wire = (lixo.len() as u32).to_le_bytes().to_vec();
        wire.extend_from_slice(&lixo);
        let mut cur = Cursor::new(wire);
        let err = recv_frame(&mut cur).unwrap_err();
        assert!(matches!(err, IpcError::Json(_)));
    }

    #[test]
    fn par_morto_no_meio_do_quadro_e_nomeado() {
        let msg = BusMsg::Hello { who: "x".into() };
        let mut wire = Vec::new();
        send_frame(&mut wire, &msg).unwrap();
        wire.pop(); // o último byte morre com o par
        let mut cur = Cursor::new(wire);
        let err = recv_frame(&mut cur).unwrap_err();
        assert!(matches!(err, IpcError::Truncated));
    }

    #[test]
    fn c11_leitor_por_estado_completa_quadro_fatiado_sem_bloquear() {
        let m1 = BusMsg::Hello { who: "craft-bar-rs".into() };
        let m2 = BusMsg::GameMode(GameModeState {
            active: false,
            profile: PowerProfile::Balanced,
        });
        let mut wire = Vec::new();
        send_frame(&mut wire, &m1).unwrap();
        send_frame(&mut wire, &m2).unwrap();
        let mut leitor = LeitorQuadros::novo();
        // byte a byte: cada alimentação incompleta devolve Ok(None) e o
        // buffer guarda o alinhamento até o fechamento do quadro
        let mut saidas = Vec::new();
        for b in &wire {
            leitor.alimenta(&[*b]);
            while let Some(msg) = leitor.quadro().unwrap() {
                saidas.push(msg);
            }
            if leitor.tem_parcial() {
                assert!(leitor.quadro().unwrap().is_none());
            }
        }
        assert_eq!(saidas, vec![m1, m2]);
        assert!(!leitor.tem_parcial(), "sem resíduo no fim dos dois quadros");
    }

    #[test]
    fn bind_e_connect_real_no_tmpfs_de_teste() {
        let dir = std::env::temp_dir().join(format!(
            "elite-bus-teste-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let sock = dir.join("bus.sock");
        let listener = bind_bus(&sock).unwrap();
        // o bind limpa o fóssil: segundo bind no MESMO caminho também nasce
        drop(listener);
        let listener2 = bind_bus(&sock).unwrap();
        let mut client = connect_bus(&sock).expect("cliente conecta no socket vivo");
        let msg = BusMsg::GameMode(GameModeState {
            active: true,
            profile: PowerProfile::Performance,
        });
        send_frame(&mut client, &msg).unwrap();
        let (mut server, _) = listener2.accept().unwrap();
        let back = recv_frame(&mut server).unwrap().unwrap();
        assert_eq!(back, msg);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
