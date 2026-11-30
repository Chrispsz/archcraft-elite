//! O XWAYLAND: a ponte do root nos displays vivos (o socket DONO DO
//! USUÁRIO por fstat — a autorização idempotente, nunca a ponte
//! errada).

// ═════════════════════════════════════════════════════════════════════════
// ELITE · elite-daemon — xwayland.rs (E192 T1 — O ROOT VESTIDO NA SESSÃO)
// ═════════════════════════════════════════════════════════════════════════
// O BUG DE CLASSE: `pkexec gparted` pede a senha, a senha passa… e a janela
// NUNCA nasce — o Wayland bloqueia root por desenho (o wayland-0 é 0700 do
// dono) e o XWayland exige autorização do servidor X para o root. A casa
// curava isso POR APP (o remendo xhost do elite-gparted de E138 — concedia,
// esperava e REVOGAVA a cada chamada); E192 veste UM DEFAULT DE SESSÃO:
// assim que o XWayland sobe (e SEMPRE que ele renascer), o daemon aplica
// `xhost +si:localuser:root` NO EVENTO — inotify em /tmp/.X11-unix, a mesma
// gramática da vigia do socket do compositor (liga_vigia_socket). NUNCA
// `+all`: root é confiável, o resto do mundo não (ServerInterpreted:
// sem rede, sem wildcard — o SI só casa o usuário LOCAL root).
//
// O XWayland é OCIOSO por desenho (o labwc sobe a ponte só no primeiro
// cliente X11): no arranque da sessão o socket NÃO existe — o ouvidor é o
// ÚNICO que veste a autorização no instante certo, sem tick, sem polling
// (a lei §5 da constituição). GUIs root de toda a casa (o craft-root-gui)
// nascem vestidas por ESTE mecanismo — um só, não N remendos por app.
// ═════════════════════════════════════════════════════════════════════════

/// o nome de um socket X válido para autorizar: "X0" → ":0" (puro juízo —
/// a suíte testa sem socket no chão).
pub fn display_do_socket(nome: &str) -> Option<String> {
    let n = nome.strip_prefix('X')?;
    if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(format!(":{n}"))
}

/// E197 T6 — o socket é do DONO? (o fstat que o papel prometia e o
/// código de era NÃO fazia: a passada inicial autorizava TODO socket
/// do /tmp/.X11-unix, incluindo o `:0` do SDDM — o bars.log do rig
/// engolia `xhost: unable to open display ":0"` a cada arranque; o
/// socket XWayland da sessão é criado PELO usuário, o do greeter é
/// root/sddm: o dono do inode é a régua). Puro juízo, sem IO — a
/// suíte testa sem chão nenhum.
pub fn socket_e_do_dono(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.uid() == unsafe { libc::getuid() }
}

/// os displays vivos do diretório de sockets (leitura direta do chão —
/// o inotify cobre o que nasce DEPOIS; a passada inicial cobre o que já
/// subiu antes do daemon). E197 T6: SÓ os sockets DONOS DO USUÁRIO —
/// o `:0` do SDDM nunca mais acorda o xhost para recusar.
pub fn displays_do_dir(dir: &std::path::Path) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v = Vec::new();
    for e in rd.flatten() {
        let nome = e.file_name();
        let Some(nome) = nome.to_str() else { continue };
        let Some(d) = display_do_socket(nome) else { continue };
        if !e
            .metadata()
            .map(|m| socket_e_do_dono(&m))
            .unwrap_or(false)
        {
            continue;
        }
        v.push(d);
    }
    v.sort();
    v
}

/// a autorização da sessão: `xhost +si:localuser:root` — idempotente por
/// natureza (aplicar 2× = o mesmo estado). Best-effort calado: o xhost é
/// da base `[extra]` e a ausência dele não é erro da sessão (o papel nomeia
/// UMA vez; a ponte do root simplesmente segue sem o cinto — o cookie
/// XAUTHORITY do craft-root-gui é a segunda pele).
pub fn autoriza_root(display: &str) -> bool {
    let rc = std::process::Command::new("xhost")
        .arg("+si:localuser:root")
        .env("DISPLAY", display)
        .status();
    match rc {
        Ok(st) => st.success(),
        Err(_) => false,
    }
}

/// E192 T1 — O OUIDOR DO XWAYLAND: a thread da sessão. Dorme no inotify
/// (IN_CREATE de socket no dir — zero tick); cada nascimento de XWayland
/// (o primeiro OU qualquer renascimento depois de um crash) acorda a
/// autorização. Sem inotify no ambiente (container exótico): a passada
/// inicial autoriza o que já está vivo e a thread sai honesta.
pub fn thread() {
    let dir = std::path::PathBuf::from(
        std::env::var("ELITE_X11_UNIX_DIR").unwrap_or_else(|_| "/tmp/.X11-unix".into()),
    );
    // o dir da ponte pode não existir ainda (o XWayland é ocioso): a casa
    // CRIA o diretório canônico (1777 — o padrão do X11; o Xwayland só
    // escreve o socket nele) para que o inotify tenha chão de verdade.
    if !dir.is_dir() {
        if std::fs::create_dir_all(&dir).is_err() {
            return; // sem chão para o ouvidor: a ponte segue sem cinto
        }
        let _ = std::process::Command::new("chmod")
            .arg("1777")
            .arg(&dir)
            .status();
    }
    // a passada inicial: o que já subiu antes do daemon veste a autorização
    for d in displays_do_dir(&dir) {
        if autoriza_root(&d) {
            eprintln!(
                "elite-daemon xwayland: root autorizado no {d} (o default da sessão — o craft-root-gui nasce vestido)"
            );
        }
    }
    let Ok(c_dir) = std::ffi::CString::new(dir.as_os_str().as_encoded_bytes()) else {
        return;
    };
    let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC) };
    if fd < 0 {
        return; // sem inotify: o inicial segue valendo (honesto, nunca mudo)
    }
    let wd = unsafe { libc::inotify_add_watch(fd, c_dir.as_ptr(), libc::IN_CREATE) };
    if wd < 0 {
        unsafe { libc::close(fd) };
        return;
    }
    // o laço É evento: read bloqueante no inotify — a thread só acorda
    // quando o kernel fala (um socket X nasceu no chão vigiado)
    let mut buf = [0u8; 4096];
    loop {
        let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) };
        if n <= 0 {
            if n < 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            break; // fd morto: a passada inicial segue valendo, a thread desce
        }
        // os eventos do kernel: nome + máscara (struct inotify_event)
        let mut off = 0usize;
        let mut nascidos: Vec<String> = Vec::new();
        while off + std::mem::size_of::<libc::inotify_event>() <= n as usize {
            let ev: &libc::inotify_event =
                unsafe { &*(buf.as_ptr().add(off) as *const libc::inotify_event) };
            let nome_len = ev.len as usize;
            if ev.mask & libc::IN_CREATE != 0 && nome_len > 0 {
                let inicio = off + std::mem::size_of::<libc::inotify_event>();
                if inicio + nome_len <= n as usize {
                    if let Ok(nome) = std::str::from_utf8(&buf[inicio..inicio + nome_len]) {
                        if let Some(d) = display_do_socket(nome.trim_end_matches('\0')) {
                            // E197 T6 — O NASCIDO SÓ SE FOR DO DONO: o
                            // greeter do SDDM renasceu o `:0` dele
                            // durante a sessão e o ouvidor de era
                            // re-autorizava o DISPLAY de OUTRO mundo
                            // (o xhost recusava na cara do bars.log); o
                            // fstat do inode é a régua — o socket do
                            // usuário é o único que a sessão alcança
                            let do_dono = std::fs::metadata(dir.join(
                                nome.trim_end_matches('\0'),
                            ))
                            .map(|m| socket_e_do_dono(&m))
                            .unwrap_or(false);
                            if do_dono {
                                nascidos.push(d);
                            }
                        }
                    }
                }
            }
            off += std::mem::size_of::<libc::inotify_event>() + nome_len;
        }
        for d in nascidos {
            if autoriza_root(&d) {
                eprintln!(
                    "elite-daemon xwayland: XWayland renasceu no {d} — root reautorizado (idempotente, a sessão inteira)"
                );
            }
        }
    }
    unsafe { libc::close(fd) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_valido_vira_display() {
        assert_eq!(display_do_socket("X0").as_deref(), Some(":0"));
        assert_eq!(display_do_socket("X11").as_deref(), Some(":11"));
    }

    #[test]
    fn lixo_de_socket_nunca_vira_display() {
        assert!(display_do_socket("X").is_none());
        assert!(display_do_socket("Xabc").is_none());
        assert!(display_do_socket("wayland-0").is_none());
        assert!(display_do_socket("X-1").is_none());
        assert!(display_do_socket("X1 ").is_none());
    }

    #[test]
    fn o_dir_entrega_so_os_displays_validos() {
        let tmp = std::env::temp_dir().join(format!("elite-xwl-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let _ = std::fs::File::create(tmp.join("X7"));
        let _ = std::fs::File::create(tmp.join("lixo"));
        let v = displays_do_dir(&tmp);
        assert_eq!(v, vec![":7".to_string()]);
        let _ = std::fs::remove_file(tmp.join("X7"));
        let _ = std::fs::remove_file(tmp.join("lixo"));
        let _ = std::fs::remove_dir(&tmp);
    }

    #[test]
    fn e197_o_socket_do_dono_e_a_regua() {
        // o fstat prometido no papel vira contrato: um inode do PRÓPRIO
        // uid é do dono; a régua pura casa o Metadata SEM chão (o teste
        // do dir acima já prova o filtro no mundo real — os arquivos
        // nascem do uid do runner)
        let tmp = std::env::temp_dir().join(format!("elite-xwl-dono-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let f = std::fs::File::create(tmp.join("X3")).unwrap();
        let meta = f.metadata().unwrap();
        assert!(socket_e_do_dono(&meta), "o inode do próprio uid É do dono");
        let _ = std::fs::remove_file(tmp.join("X3"));
        let _ = std::fs::remove_dir(&tmp);
    }
}
