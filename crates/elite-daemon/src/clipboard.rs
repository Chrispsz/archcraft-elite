//! v165 — O OUVIDOR DE CLIPBOARD WAYLAND ORIENTADO A EVENTO
//! ─────────────────────────────────────────────────────────────────────
//! A EVIDÊNCIA do dump-unificado-v164 §5: a ponte de v161–v164 era uma
//! MÁQUINA DE GUERRA contra um problema que o COMPOSITOR já resolve —
//! o `wl-paste --list-types` da bancada listava OITO MIME types (a
//! seleção Wayland viva e completa) enquanto o `xclip -o -t TARGETS`
//! da ponte morria com `Error: target TARGETS not available` (o
//! xclipdaemon de posse NÃO fala a gramática de alvos do lado X). O
//! labwc/wlroots faz a interoperabilidade Wayland ↔ Xwayland NO PRÓPRIO
//! COMPOSITOR (o wlr-data-control + a ponte de seleção do Xwayland):
//! o Ctrl+C de um mundo É o Ctrl+V do outro sem NENHUM processo da
//! casa no caminho.
//!
//! O que MORREU na v165 (a régua da bancada, palavra por palavra):
//!   · A SONDA X (200ms de v163, 1s de v161 — as DUAS mensagens
//!     coexistiam no bars.log): o fork de `xclip -o` 5×/s era o preço
//!     de um espelho que o compositor não pediu — ZERO xclip de agora
//!     em diante;
//!   · A RETENÇÃO POR POSSE: o `wl-copy`/`xclip -in` que RE-POSSUÍA a
//!     seleção ao fechar o app era uma escrita CAPAZ DE REESCREVER
//!     cópias novas (a posse de era disputava o assento com o dono
//!     verdadeiro da seleção) — ZERO escrita, ZERO retenção;
//!   · O ESPELHO BIDIRECIONAL e o guarda anti-loop por hash (nada
//!     espelha, nada ecoa, nada dança);
//!   · A ESCADA XAUTHORITY/-auth do cmdline do Xwayland (o cookie só
//!     existia PARA o xclip — sem xclip, sem escada).
//!
//! O que VIVE (a persistência honesta, se a casa um dia quiser): o
//! ouvidor `wl-paste --no-newline --type text/plain --watch` — o
//! EVENTO do compositor é a única voz (zero CPU em repouso, a lei
//! E135), o texto de cada cópia mora em RAM (o doctor e o papel da
//! casa leem; NADA reescreve a seleção) e o FILHO morre com a sessão
//! (`encerra()` no caminho limpo do supervisor — o wl-paste órfão de
//! era era reparentado pro init).

use std::io::Read as _;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::Duration;

/// O separador de registro do `--watch` (0x1E, o ASCII Record
/// Separator): cada troca da seleção chega prefixada — o texto pode
/// ter quantos `\n` quiser sem ambiguidade de fronteira.
const SEPARADOR: u8 = 0x1e;
const MAX_REGISTRO: usize = 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
enum EventoRegistro {
    Nenhum,
    Completo,
    ExcedeuLimite,
}

fn acumula_byte(
    registro: &mut Vec<u8>,
    sep_visto: &mut bool,
    descartar: &mut bool,
    byte: u8,
) -> EventoRegistro {
    if byte == SEPARADOR {
        let evento = if *sep_visto && !*descartar {
            EventoRegistro::Completo
        } else {
            registro.clear();
            EventoRegistro::Nenhum
        };
        *sep_visto = true;
        *descartar = false;
        return evento;
    }
    if !*sep_visto || *descartar {
        return EventoRegistro::Nenhum;
    }
    if registro.len() == MAX_REGISTRO {
        registro.clear();
        *descartar = true;
        EventoRegistro::ExcedeuLimite
    } else {
        registro.push(byte);
        EventoRegistro::Nenhum
    }
}

/// A ÚLTIMA cópia da sessão em RAM (o registro orientado a evento —
/// nada além do evento escreve aqui; NUNCA vira seleção de novo).
static ULTIMO_TEXTO: OnceLock<Mutex<String>> = OnceLock::new();

/// v165 — O PID DO FILHO wl-paste (o `encerra()` da saída limpa da
/// sessão SIGTERMa o ouvidor órfão de era — o comm é a prova antes do
/// sinal, o PID reciclado é inocente JAMAIS encerrado).
static FILHO_PID: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// A presença do bin (sem fork — o PATH varrido na mão).
fn tem_bin(nome: &str) -> bool {
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            if dir.join(nome).is_file() {
                return true;
            }
        }
    }
    false
}

/// v165 — O REGISTRO DA CÓPIA (a única escrita da casa: a RAM). O
/// evento do compositor chega, o texto mora no papel vivo da sessão e
/// NADA mais acontece — zero espelho, zero posse, zero sonda.
fn veste(texto: &str) {
    let t = texto.trim_end_matches('\n');
    if let Some(guarda) = ULTIMO_TEXTO.get() {
        if let Ok(mut ultimo) = guarda.lock() {
            *ultimo = t.to_string();
        }
    }
}

/// O OUVIDOR WAYLAND (o evento puro do compositor): `wl-paste
/// --no-newline --type text/plain --watch` é a ÚNICA fonte — cada
/// troca da seleção chega NO FILO (o leitor BLOQUEIA no read(2):
/// zero CPU em repouso). O registro separador 0x1E prefixa cada evento
/// no fio; o filho `sh` só vive para prefixar o separador e devolver o
/// gato no MESMO fio.
/// v165 — O PID NASCE NO PAPEL (o encerra() da sessão limpa o mata
/// pelo comm: a prova do /proc antes do sinal).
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
    FILHO_PID.store(filho.id() as i32, std::sync::atomic::Ordering::Relaxed);
    let Some(mut fio) = filho.stdout else {
        return;
    };
    // O ACÚMULO É EM BYTES (o texto pode ser UTF-8 multibyte — a
    // conversão só veste no fim do registro, lossy de sempre)
    let mut registro: Vec<u8> = Vec::new();
    let mut sep_visto = false;
    let mut descartar = false;
    let mut pedaco = [0u8; 8192];
    loop {
        match fio.read(&mut pedaco) {
            Ok(0) | Err(_) => break, // a sessão caiu — o fio morreu junto
            Ok(n) => {
                for &b in &pedaco[..n] {
                    match acumula_byte(&mut registro, &mut sep_visto, &mut descartar, b) {
                        EventoRegistro::Completo => {
                            veste(&String::from_utf8_lossy(&registro));
                            registro.clear();
                        }
                        EventoRegistro::ExcedeuLimite => eprintln!(
                            "elite-daemon clipboard: cópia acima de 1 MiB descartada integralmente"
                        ),
                        EventoRegistro::Nenhum => {}
                    }
                }
            }
        }
    }
}

/// v165 — O ENCERRAMENTO LIMPO DO OUVIDOR (a evidência do
/// dump-unificado-v164 §1: o filho `wl-paste --watch` de era era
/// simplesmente ÓRFÃO no fim da sessão — reparentado pro init, vivo
/// até o compositor morrer). O caminho limpo do supervisor chama AQUI:
/// o SIGTERM só veste quando o comm do /proc é wl-paste de verdade (o
/// PID reciclado é inocente, a escola da casa de sempre).
pub fn encerra() {
    let pid = FILHO_PID.load(std::sync::atomic::Ordering::Relaxed);
    if pid <= 0 {
        return;
    }
    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .unwrap_or_default()
        .trim()
        .to_string();
    if comm == "wl-paste" {
        unsafe { libc::kill(pid, libc::SIGTERM) };
        eprintln!("elite-daemon clipboard: o ouvidor wl-paste encerrou com a sessão (o filho órfão de era morre aqui)");
    }
    FILHO_PID.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// A PORTA DA SESSÃO: o ouvidor nasce com o arranque quando o bin
/// existe (a interoperabilidade entre mundos é do COMPOSITOR — o
/// ouvidor é o registro da casa, não a ponte de era). v162 — A ESPERA
/// VIVA segue de sempre: a dose que veste o wl-clipboard no meio da
/// sessão ganha o ouvidor NO MESMO login (a sonda de 15s re-confere).
pub fn thread() {
    if tem_bin("wl-paste") {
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
                if tem_bin("wl-paste") {
                    break; // a dose vestiu o bin — o ouvidor sobe AGORA
                }
                if !avisou {
                    avisou = true;
                    eprintln!(
                        "elite-daemon clipboard: ouvidor adiado (wl-paste ausente — a espera de \
                         15s re-confere e a MESMA sessão ganha o ouvidor no instante em que a \
                         dose vestir o wl-clipboard; v165)"
                    );
                }
                std::thread::sleep(Duration::from_millis(15000));
            }
            veste_ponte();
        })
        .ok();
}

/// v162 → v165 — O NASCIMENTO ÚNICO DO OUVIDOR (a espera e o arranque
/// direto chamam A MESMA porta: o guard em RAM veste UMA vez só e o
/// papel narra o nascimento — nunca dois ouvidores no mesmo processo).
fn veste_ponte() {
    if ULTIMO_TEXTO.get().is_some() {
        return; // o ouvidor já veste (a espera e o arranque jamais duplicam)
    }
    let _ = ULTIMO_TEXTO.set(Mutex::new(String::new()));
    eprintln!(
        "elite-daemon clipboard: ouvidor Wayland orientado a evento no ar \
         (wl-paste --watch — cada cópia mora em RAM para o doctor; a interop \
         Wayland ↔ Xwayland é do PRÓPRIO labwc/wlroots; ZERO xclip, ZERO \
         sonda, ZERO espelho, ZERO retenção — o filho encerra com a sessão; v165)"
    );
    std::thread::spawn(ouvidor_wayland);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// v174 — A TRAVA DOS TESTES DO REGISTRO (a corrida nomeada pela run
    /// 51632778820 do Canal: o cargo test corre os testes em PARALELO e
    /// os dois réus disputavam o `ULTIMO_TEXTO` GLOBAL — o `veste` de um
    /// pisava o assert do outro quando o escalonador entrelaçava as
    /// threads (161 passaram, 1 falhou, e o MESMO papel corria verde no
    /// commit anterior: puro sorteio). A trava serializa os donos do
    /// registro e o juízo vira determinístico).
    static TRAVA_TESTE: Mutex<()> = Mutex::new(());

    #[test]
    fn v165_o_separador_de_registro_e_o_rs_ascii() {
        assert_eq!(SEPARADOR, 0x1e);
    }

    #[test]
    fn v165_o_registro_da_copia_e_puro_evento_em_ram() {
        // A RÉGULA da bancada: o evento do compositor é a ÚNICA voz que
        // escreve o registro — o texto mora na RAM e NADA reescreve a
        // seleção (zero espelho, zero posse, zero sonda)
        let _trava = TRAVA_TESTE.lock().unwrap_or_else(|e| e.into_inner());
        let _ = ULTIMO_TEXTO.set(Mutex::new(String::new()));
        veste("ELITE_EVENTO_2600\n");
        let atual = ULTIMO_TEXTO
            .get()
            .and_then(|g| g.lock().ok())
            .map(|g| g.clone())
            .unwrap_or_default();
        assert_eq!(atual, "ELITE_EVENTO_2600", "a cópia do evento mora na RAM (o \\n de cauda é cortado)");
        veste("ELITE_SEGUNDA_2600");
        let atual = ULTIMO_TEXTO
            .get()
            .and_then(|g| g.lock().ok())
            .map(|g| g.clone())
            .unwrap_or_default();
        assert_eq!(atual, "ELITE_SEGUNDA_2600", "a cópia NOVA substitui a VELHA (o registro é o ÚLTIMO evento)");
    }

    #[test]
    fn v171_copia_acima_de_1_mib_e_descartada_sem_substituir_a_anterior() {
        let _trava = TRAVA_TESTE.lock().unwrap_or_else(|e| e.into_inner());
        // v186 — O REGISTRO NASCE NO PRÓPRIO TESTE (o réu da run
        // 53127627507 da Suíte: o `veste("ok")` descartava a escrita
        // QUANDO este teste ganhava a `TRAVA_TESTE` primeiro — o
        // `ULTIMO_TEXTO` era `OnceLock` virgem (o `set` morava só no
        // teste irmão v165, efeito colateral de escalonador, puro
        // sorteio de threads: o MESMO papel corria verde 4× e vermelho
        // na 5ª). O teste agora inicializa o próprio registro (o
        // `set` é idempotente, `Err` ignorado se o irmão chegou antes)
        // e o juízo do :319 vira determinístico nas duas ordens.
        let _ = ULTIMO_TEXTO.set(Mutex::new(String::new()));
        let mut registro = Vec::new();
        let (mut sep_visto, mut descartar) = (false, false);
        for byte in [SEPARADOR, b'o', b'k', SEPARADOR] {
            if acumula_byte(&mut registro, &mut sep_visto, &mut descartar, byte)
                == EventoRegistro::Completo
            {
                veste(&String::from_utf8_lossy(&registro));
                registro.clear();
            }
        }
        for _ in 0..=MAX_REGISTRO {
            let evento = acumula_byte(&mut registro, &mut sep_visto, &mut descartar, b'x');
            assert!(registro.len() <= MAX_REGISTRO, "o buffer nunca ultrapassa o teto");
            if evento == EventoRegistro::ExcedeuLimite {
                assert!(registro.is_empty());
            }
        }
        assert_eq!(
            acumula_byte(&mut registro, &mut sep_visto, &mut descartar, SEPARADOR),
            EventoRegistro::Nenhum
        );
        let atual = ULTIMO_TEXTO
            .get()
            .and_then(|g| g.lock().ok())
            .map(|g| g.clone())
            .unwrap_or_default();
        assert_eq!(atual, "ok");
        assert!(registro.is_empty());
    }
}
