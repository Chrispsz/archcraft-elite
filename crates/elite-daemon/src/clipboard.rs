//! v161 (1.0-161) — A PONTE UNIVERSAL DE CLIPBOARD EM RAM
//! ─────────────────────────────────────────────────────────────────────
//! A EVIDÊNCIA do dump-profundo-v160: o Ctrl+C num app Xwayland/Flatpak
//! não chegava ao navegador, e o Ctrl+C do navegador não chegava ao app
//! X11 — a seleção de cada mundo morava na sua ilha (o xclip NEM estava
//! instalado: 'erro: o pacote "xclip" não foi encontrado'). A cura é a
//! PONTE BIDIRECIONAL residente da sessão:
//!
//!   · WAYLAND → X (EVENTO PURO): `wl-paste --no-newline --type
//!     text/plain --watch` é o ouvidor do compositor — cada troca da
//!     seleção Wayland chega NO FILO (o leitor BLOQUEIA no read(2):
//!     zero CPU em repouso, a lei E135 dos residentes). O registro
//!     separador 0x1E prefixa cada evento no fio — o texto pode ter
//!     quantos \n quiser sem ambiguidade de fronteira;
//!   · X → WAYLAND (A SONDA DE 1s): o lado X do xclip NÃO tem evento
//!     sem XFixes — a sonda acorda 1×/segundo, lê a seleção CLIPBOARD
//!     e julga pelo HASH (o texto IGUAL ao último é silêncio: um fork
//!     de xclip -o por segundo é o preço honesto documentado, zero
//!     escrita em qualquer hipótese);
//!   · O GUARDA ANTI-LOOP POR HASH EM RAM: a ponte espelha PARA OS
//!     DOIS LADOS — cada espelho dispara o ouvidor do outro lado, e o
//!     hash do ÚLTIMO espelho (FNV-1a 64, estado em RAM da thread)
//!     diz 'isto sou EU' — o eco morre na porta, nunca nasce a dança;
//!   · A RETENÇÃO EM RAM POR POSSE: espelhar é RE-POSSUIR — o wl-copy
//!     e o xclip -i forkam FILHOS RESIDENTES donos das seleções (a
//!     fonte pode FECHAR que o conteúdo segue colável; quando a
//!     seleção X morre com a fonte, a sonda re-toma a posse SE o
//!     Wayland ainda veste o MESMO texto);
//!   · ZERO DISCO (a lei E75.1 do historiador banido segue): nenhum
//!     histórico é
//!     gravado — o único estado é o hash e o último texto EM RAM;
//!   · A LEI F9 DO BOOT PURO: a ponte NUNCA acorda o Xwayland sozinha
//!     — todo caminho X (sonda E espelho) espera o SOCKET do display
//!     existir (o socket só nasce quando um app X11 de verdade abre:
//!     o boot segue com ZERO Xwayland, a diretriz da frente 9).

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// O REGISTRO SEPARADOR (ASCII 0x1E): o `sh -c "printf '\036'; cat"`
/// do --watch prefixa cada evento — o leitor fatia os registros no fio.
const SEPARADOR: u8 = 0x1e;

/// O HASH DO ÚLTIMO ESPELHO DA PONTE (a guarda anti-loop — em RAM).
static ULTIMO_HASH: OnceLock<Mutex<Option<u64>>> = OnceLock::new();

/// O ÚLTIMO TEXTO VISTO (a retomada de posse quando a fonte X morre —
/// em RAM, nada de papel).
static ULTIMO_TEXTO: OnceLock<Mutex<String>> = OnceLock::new();

/// FNV-1a 64 — o juízo barato de sempre (anti-loop e mudança).
fn hash_de(texto: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in texto.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// O bin existe no PATH da sessão? (std puro — nenhum fork para perguntar)
fn tem_bin(nome: &str) -> bool {
    let Ok(caminhos) = std::env::var("PATH") else {
        return false;
    };
    for dir in caminhos.split(':') {
        if dir.is_empty() {
            continue;
        }
        let mut p = PathBuf::from(dir);
        p.push(nome);
        if p.is_file() {
            return true;
        }
    }
    false
}

/// O MUNDO X11 ESTÁ VIVO? (a lei F9: a ponte só toca o lado X quando o
/// socket do Xwayland EXISTE — ele nasce com o PRIMEIRO app X11 de
/// verdade; a ponte nunca é quem acorda a ponte de 89 MiB)
fn x11_vivo() -> bool {
    let Some(display) = std::env::var_os("DISPLAY") else {
        return false;
    };
    let display = display.to_string_lossy();
    // o formato do DISPLAY: ":1", ":0.0" — o socket é o /tmp/.X11-unix/X<n>
    let numero: String = display
        .trim_start_matches(':')
        .split('.')
        .next()
        .unwrap_or("")
        .to_string();
    if numero.is_empty() {
        return false;
    }
    PathBuf::from("/tmp/.X11-unix")
        .join(format!("X{numero}"))
        .exists()
}

/// Escreve o texto no stdin do filho e fecha (o EOF é o comando).
fn escreve_stdin(mut filho: Child, texto: &str) -> bool {
    let Some(mut stdin) = filho.stdin.take() else {
        let _ = filho.kill();
        return false;
    };
    let ok = stdin
        .write_all(texto.as_bytes())
        .and_then(|_| stdin.flush())
        .is_ok();
    drop(stdin);
    let _ = filho.wait();
    ok
}

/// O ESPELHO PARA O X (a RETENÇÃO por posse: o xclip -i forka o filho
/// RESIDENTE dono da seleção CLIPBOARD — a fonte pode morrer que o
/// conteúdo segue colável no lado X; só veste com o mundo X11 vivo).
fn espelha_para_x(texto: &str) -> bool {
    if !x11_vivo() {
        return false;
    }
    match Command::new("xclip")
        .args(["-selection", "clipboard", "-in"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(filho) => escreve_stdin(filho, texto),
        Err(_) => false,
    }
}

/// O ESPELHO PARA O WAYLAND (a RETENÇÃO idem: o wl-copy forka o filho
/// residente dono da seleção — o conteúdo sobrevive à fonte).
fn espelha_para_wayland(texto: &str) -> bool {
    match Command::new("wl-copy")
        .args(["--type", "text/plain"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(filho) => escreve_stdin(filho, texto),
        Err(_) => false,
    }
}

/// A leitura de UM TIRO do clipboard Wayland (wl-paste).
fn le_wayland() -> String {
    Command::new("wl-paste")
        .args(["--no-newline", "--type", "text/plain"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// A leitura de UM TIRO da seleção CLIPBOARD do X (xclip -o; vazio =
/// seleção perdida com a fonte — a retomada de posse decide).
fn le_x() -> String {
    Command::new("xclip")
        .args(["-selection", "clipboard", "-o"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// O MESMO JUÍZO NAS DUAS DIREÇÕES: texto novo → hash novo → espelha
/// PARA OS DOIS LADOS (re-posse = retenção) e o hash vira a guarda —
/// o eco do próprio espelho morre na porta (anti-loop).
fn veste(texto: &str) {
    if texto.is_empty() {
        return;
    }
    let h = hash_de(texto);
    if let Some(guarda) = ULTIMO_HASH.get() {
        let mut ultimo = guarda.lock().unwrap_or_else(|e| e.into_inner());
        if *ultimo == Some(h) {
            return; // o eco da própria ponte — a dança nunca nasce
        }
        *ultimo = Some(h);
    }
    if let Some(guarda) = ULTIMO_TEXTO.get() {
        let mut ultimo = guarda.lock().unwrap_or_else(|e| e.into_inner());
        *ultimo = texto.to_string();
    }
    espelha_para_x(texto);
    espelha_para_wayland(texto);
}

/// O OUVIDOR WAYLAND (EVENTO PURO): o wl-paste --watch morre com a
/// sessão e cada troca da seleção chega no fio — o leitor BLOQUEIA no
/// read(2) (zero CPU em repouso, a lei E135; o filho sh só vive para
/// prefixar o separador de registro e devolver o gato no MESMO fio).
fn ouvidor_wayland() {
    let Ok(filho) = Command::new("wl-paste")
        .args([
            "--no-newline",
            "--type",
            "text/plain",
            "--watch",
            "sh",
            "-c",
            "printf '\\036'; cat",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };
    let Some(mut fio) = filho.stdout else {
        return;
    };
    // O ACÚMULO É EM BYTES (o texto pode ser UTF-8 multibyte — a
    // conversão só veste no fim do registro, lossy de sempre)
    let mut registro: Vec<u8> = Vec::new();
    let mut sep_visto = false;
    let mut pedaco = [0u8; 8192];
    loop {
        match fio.read(&mut pedaco) {
            Ok(0) | Err(_) => break, // a sessão caiu — o fio morreu junto
            Ok(n) => {
                for &b in &pedaco[..n] {
                    if b == SEPARADOR {
                        if sep_visto {
                            veste(&String::from_utf8_lossy(&registro));
                        }
                        registro.clear();
                        sep_visto = true;
                    } else if sep_visto {
                        registro.push(b);
                    }
                }
            }
        }
    }
}

/// A SONDA DO LADO X (1s): o xclip NÃO tem evento sem XFixes — o preço
/// honesto é o despertar de 1×/s COM o hash em RAM (o texto igual é
/// silêncio; um fork de xclip -o por segundo, zero escrita em qualquer
/// hipótese). Quando a seleção X morre COM a fonte, a retomada veste
/// SE o Wayland ainda carrega o MESMO texto (a retenção de verdade).
fn sonda_x() {
    loop {
        std::thread::sleep(Duration::from_millis(1000));
        if !x11_vivo() {
            continue; // a lei F9: a sonda nunca acorda o Xwayland
        }
        let texto = le_x();
        if texto.is_empty() {
            if let Some(guarda) = ULTIMO_TEXTO.get() {
                let ultimo = guarda
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
                if !ultimo.is_empty() && le_wayland() == ultimo {
                    espelha_para_x(&ultimo);
                }
            }
            continue;
        }
        veste(&texto);
    }
}

/// A PORTA DA SESSÃO: a ponte nasce com o arranque (ouvidor Wayland no
/// evento + sonda X de 1s) e só quando os DOIS mundos têm os bins —
/// sem Xwayland na sessão a ponte não nasce. v162 — A SONDA DE 15s
/// VESTE O PAR NA MESMA SESSÃO (a evidência do dump-profundo-v161: a
/// ponte "adiada" só vestiria na SESSÃO SEGUNTE — a fila de pacotes
/// instalava o xclip no meio da sessão e a ponte seguia morta até o
/// relogin). Hoje a espera é VIVA: a sonda re-conferiu o par a cada
/// 15s e, no instante em que a dose vestiu os bins, a ponte SOBE na
/// MESMA sessão — o Ctrl+C do navegador vira o Ctrl+V do Roblox
/// Studio sem relogin nenhum.
pub fn thread() {
    if std::env::var_os("DISPLAY").is_none() {
        return;
    }
    if tem_bin("wl-paste") && tem_bin("wl-copy") && tem_bin("xclip") {
        veste_ponte();
        return;
    }
    std::thread::Builder::new()
        .name("elite-clipboard-espera".into())
        .spawn(|| {
            let mut avisou = false;
            loop {
                if crate::STOP.load(std::sync::atomic::Ordering::Relaxed) {
                    return; // a sessão desceu — a espera morre junto
                }
                if tem_bin("wl-paste") && tem_bin("wl-copy") && tem_bin("xclip") {
                    break; // a dose vestiu o par — a ponte sobe AGORA
                }
                if !avisou {
                    avisou = true;
                    eprintln!(
                        "elite-daemon clipboard: ponte adiada (wl-clipboard/xclip ausentes — \
                         a sonda de 15s re-confere e a MESMA sessão ganha a ponte \
                         no instante em que a dose vestir o par; v162)"
                    );
                }
                std::thread::sleep(Duration::from_millis(15000));
            }
            veste_ponte();
        })
        .ok();
}

/// v162 — O NASCIMENTO ÚNICO DA PONTE (a sonda de espera e o arranque
/// direto chamam A MESMA porta: os guards em RAM vestem UMA vez só e o
/// papel narra o nascimento — nunca duas pontes no mesmo processo).
fn veste_ponte() {
    if ULTIMO_HASH.get().is_some() {
        return; // a ponte já veste (a sonda e o arranque jamais duplicam)
    }
    let _ = ULTIMO_HASH.set(Mutex::new(None));
    let _ = ULTIMO_TEXTO.set(Mutex::new(String::new()));
    eprintln!(
        "elite-daemon clipboard: ponte universal em RAM no ar \
         (Wayland ↔ Xwayland por evento no lado do compositor, sonda de 1s no \
         lado X, guarda anti-loop por hash e retenção por posse — zero disco)"
    );
    std::thread::spawn(ouvidor_wayland);
    std::thread::spawn(sonda_x);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v161_o_hash_fnv_e_deterministico() {
        assert_eq!(hash_de("elite"), hash_de("elite"));
        assert_ne!(hash_de("elite"), hash_de("elitf"));
    }

    #[test]
    fn v161_o_separador_de_registro_e_o_rs_ascii() {
        assert_eq!(SEPARADOR, 0x1e);
    }
}
