// ═════════════════════════════════════════════════════════════════════════
// craft-update (E149 → F7 · 1.0-126) — A DOSE TRANSPARENTE E INTERATIVA.
// A diretriz do dono: execução direta e ágil, sem janela intermediária —
// o bin sobe o MOTOR já provado em campo (elite-update) pelo pkexec da
// regra 49-elite com stdio HERDADO: o output do motor corre VIVO
// no terminal e o exit code é a verdade (o papel segue em
// ~/.cache/elite/update.log — a memória do motor não muda).
//
// F7 (1.0-126) — O DIÁLOGO DA DOSE (a diretriz da frente 7: o dono VÊ o
// que a dose veste e ESCOLHE antes da senha):
//   1. a CONSULTA sincronizada (checkupdates do pacman-contrib — o db
//      temp de USUÁRIO, sem root e sem db.lck; sem ele, o pacman -Qu
//      do db corrente, o retrato de agora);
//   2. NADA pendente = "Sistema atualizado · elite-system X.Y-Z" e fim
//      (zero diálogo de senha para nada aplicar — a porta só acorda
//      quando há dose);
//   3. COM pendências: a LISTA por pacote (versão atual → nova), a
//      pergunta "Aplicar estas atualizações agora? [S/n]" (SÓ quando o
//      stdin é terminal — o script/cron segue direto ao motor de
//      sempre), e a transação pelo motor pkexec de sempre;
//   4. o REINÍCIO INTELIGENTE: elite-system ou kernel (linux-*) na
//      lista = "Reiniciar agora para aplicar todas as mudanças?
//      [S/n]" — Enter/S reboot na hora, 'n' mantém a sessão intacta.
//      v164 — A ESPERA DA FRONTEIRA antes da contagem (a evidência do
//      dump-profundo-v163 §2: o craft-update iniciava a contagem de 5s
//      para reiniciar ANTES de o worker pós-db.lck terminar — o reboot
//      matava a fila no meio e o yay/reflector/rate-mirrors seguiam
//      instalados com o cachyos-mirrorlist ausente): a contagem agora
//      ESPERA o db.lck soltar E os workers da fronteira
//      (elite-ponte-pacotes · elite-debloat · elite-selos-sysinit)
//      terminarem, quietos por 2s seguidos, com o teto honesto de 180s.
// ═════════════════════════════════════════════════════════════════════════

const USO: &str = "uso: craft-update — a atualização do sistema, direto no terminal\n\
\n\
\x20  (sem argumentos)  consulta, pergunta e aplica (pkexec elite-update — o diálogo\n\
\x20                    pergunta UMA vez, SÓ quando há atualizações)\n\
\x20  -h | --help | uso  este papel\n\
\n\
\x20  A CONSULTA de pendências vem do checkupdates (db temporário de\n\
\x20  usuário — sem root, sem db.lck; sem ele, o pacman -Qu corrente).\n\
\x20  Sem pendências: \"Sistema atualizado · elite-system X.Y-Z\" e fim.\n\
\x20  O MOTOR é o elite-update de sempre; o exit code dele é a verdade\n\
\x20  (o papel do motor mora em ~/.cache/elite/update.log).\n";

fn main() {
    use std::io::IsTerminal;
    let args: Vec<String> = std::env::args().skip(1).collect();
    if craft_tools::pede_ajuda(&args, USO) {
        return; // a ajuda sai ANTES de qualquer elevação (lei E90)
    }
    let argv = craft_tools::args_atualizacao();
    println!("ELITE · Atualização do Sistema");
    // F7 — 1/2 · A CONSULTA SINCRONIZADA (o db temporário do
    // checkupdates responde SEM root; a queda honesta é o pacman -Qu
    // do db corrente — o resumo é o retrato, a sync de verdade é do
    // motor privilegiado a seguir, como sempre foi)
    println!("  1/2 · Sincronizando repositórios e verificando pacotes…");
    let pendentes = consulta_pendentes();
    let versao = versao_elite();
    if pendentes.is_empty() {
        // F7 — o 'Sistema atualizado' FALA A VERSÃO e encerra SEM tocar
        // o diálogo de senha (nada pendente = nada a elevar; a porta de
        // era pedia a senha MESMO com o repo parado)
        println!("ELITE · Sistema atualizado · elite-system {versao}");
        pausa_enter();
        std::process::exit(0);
    }
    // F7 — 2/2 · A LISTA INTEIRA NA CARA (pacote: versão_atual →
    // versão_nova, um por linha — o dono VÊ o que a dose veste antes
    // de responder qualquer senha)
    println!("  2/2 · {} pacote(s) disponíveis (versão atual → nova):", pendentes.len());
    for l in &pendentes {
        println!("    {l}");
    }
    // F7 — A PERGUNTA DA TRANSAÇÃO (SÓ em terminal: o script e o cron
    // seguem direto ao motor de sempre; Enter/S = aplica, n = a dose
    // espera — a sessão segue intacta, nada rodou, nada gastou)
    if std::io::stdin().is_terminal() && !confirma("Aplicar estas atualizações agora?") {
        println!("ELITE · atualização ADIADA (nada aplicado — rode de novo quando quiser; a lista segue acima)");
        pausa_enter();
        std::process::exit(0);
    }
    println!("  Aplicando a atualização (a senha é do diálogo do sistema)…");
    // 1.0-108 — A GUARDA DO PKEXEC ÓRFÃO: o terminal que morrer no meio
    // (HUP/INT/TERM) leva o pkexec filho JUNTO — o diálogo branco do
    // polkit nunca mais fica travado na tela (ver craft_tools::corre_com_guarda)
    let rc = craft_tools::corre_com_guarda(&argv, "craft-update");
    // 1.0-107 — O CANCELAMENTO É SILÊNCIO (a diretriz §8: rc=126/127 =
    // a janela de senha fechada — o dono mudou de ideia): nada na tela,
    // o terminal fecha na hora, zero falso alarme.
    if rc == 0 {
        if nada_pendente() {
            println!("ELITE · o sistema está atualizado.");
        } else {
            println!("ELITE · a atualização terminou, mas estes pacotes seguem disponíveis:");
            lista_pendentes();
            println!("  (o motor pode ter segurado atualizações parciais — o papel mora em ~/.cache/elite/update.log)");
        }
        // F7 — O REINÍCIO INTELIGENTE (a diretriz da frente 7: a dose
        // que veste elite-system ou kernel pede o reboot para valer
        // INTEIRA — o verbo só nasce quando ELES estavam na lista; a
        // pergunta é em terminal de sempre, Enter/S desce, n mantém a
        // sessão viva intacta)
        if reinicio_pendentes(&pendentes) && std::io::stdin().is_terminal() {
            if confirma("Reiniciar agora para aplicar todas as mudanças?") {
                // v164 — A FRONTEIRA PRIMEIRO (a fila pós-transação tem
                // que CONCLUIR antes do reboot: o worker que instala a
                // pilha da Loja e ceifa os de era morria no meio quando a
                // contagem de 5s vencia primeiro — a evidência do dump-
                // profundo-v163 §2, o yay 13.1.0-1 ainda no chão)
                espera_fronteira(180);
                println!("ELITE · reiniciando em 5s (Ctrl+C cancela)…");
                let _ = std::process::Command::new("sleep").arg("5").status();
                let _ = std::process::Command::new("systemctl").arg("reboot").status();
            } else {
                println!("ELITE · a sessão segue viva (reinicie quando quiser para a dose valer inteira)");
            }
        }
        pausa_enter();
    } else if rc == 126 || rc == 127 {
        // o exit 0 é a verdade do cancelamento (nada rodou, nada falhou —
        // o dono fechou a janela da senha)
        std::process::exit(0);
    } else {
        eprintln!(
            "ELITE · a atualização NÃO concluiu (rc={rc}) — a verdade acima é do motor; o papel em ~/.cache/elite/update.log."
        );
        pausa_enter();
    }
    std::process::exit(rc);
}

/// F7 — A CONSULTA SINCRONIZADA DE PENDÊNCIAS (checkupdates primeiro: o
/// pacman-contrib sincroniza um db TEMPORÁRIO de usuário — sem root, sem
/// db.lck, a lista é a verdade FRESCA do repo; rc 1 = nada novo; o binário
/// ausente cala a consulta fresca e o pacman -Qu do db corrente veste —
/// o retrato de agora, com a voz de sempre na etapa).
fn consulta_pendentes() -> Vec<String> {
    if let Ok(out) = std::process::Command::new("checkupdates").output() {
        let linhas: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|s| s.to_string())
            .collect();
        if !linhas.is_empty() {
            return linhas; // rc 0: a lista FRESCA do repo
        }
        // rc 1 = NADA novo no repo fresco; rc >= 2 = a consulta FALHOU
        // (rede, espelho) — a queda honesta veste o retrato local
        if out.status.success() || out.status.code() == Some(1) {
            return Vec::new();
        }
    }
    // a queda honesta: o db corrente do usuário (a sync de verdade é do
    // motor privilegiado — a lista é o retrato de agora)
    pendencias_locais()
}

/// o pacman -Qu do db CORRENTE (sem elevação — a leitura do db é de
/// usuário; rc≠0 e saída vazia = nada novo; binário ausente = lista
/// vazia com a dose seguindo pelo motor de sempre).
fn pendencias_locais() -> Vec<String> {
    let Ok(out) = std::process::Command::new("pacman").arg("-Qu").output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|s| s.to_string())
        .collect()
}

/// F7 — A VERSÃO DO PACOTE DA CASA (o pacman -Q elite-system — a palavra
/// 'Sistema atualizado · elite-system X.Y-Z' nasce da VERDADE do db
/// local; pacman ausente = a palavra de sempre, sem versão).
fn versao_elite() -> String {
    if let Ok(out) = std::process::Command::new("pacman").args(["-Q", "elite-system"]).output() {
        if out.status.success() {
            // "elite-system 1.0-126" → "1.0-126"
            let texto = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if let Some((_nome, ver)) = texto.split_once(' ') {
                return ver.to_string();
            }
        }
    }
    String::from("(versão no pacman -Q)")
}

/// F7 — O REINÍCIO PRECISA DE MOTIVO (elite-system ou kernel linux-* na
/// lista de pendências — a dose que mexe NO SISTEMA ou NO KERNEL pede o
/// reboot para valer inteira; a de pacotes comuns dispensa o verbo).
fn reinicio_pendentes(pendentes: &[String]) -> bool {
    pendentes.iter().any(|l| {
        let nome = l.split_whitespace().next().unwrap_or("");
        nome == "elite-system" || nome.starts_with("linux-")
    })
}

/// F7 — A PERGUNTA DE SIM/NÃO DA CASA (o prompt `[S/n]` com Enter = SIM —
/// o default é a ação, a recusa é explícita: 'n'/'N'; EOF/lixo = a
/// recusa honesta — quem não respondeu não autorizou).
fn confirma(pergunta: &str) -> bool {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    print!("{pergunta} [S/n] ");
    let _ = std::io::stdout().flush();
    let mut s = String::new();
    if std::io::stdin().read_line(&mut s).is_err() {
        return false; // o stdin morreu: sem resposta, sem autorização
    }
    let r = s.trim();
    r.is_empty() || r.eq_ignore_ascii_case("s") || r.eq_ignore_ascii_case("sim")
}

/// F5 (1.0-124) — A PROVA DO FIM: o pacman -Qu DEPOIS do motor (o rc 0
/// não é veredito do repo — a leitura fresca é). Pacman ausente = a
/// palavra de sempre (o rc do motor veste).
fn nada_pendente() -> bool {
    let Ok(out) = std::process::Command::new("pacman").arg("-Qu").output() else {
        return true;
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .all(|l| l.trim().is_empty())
}

/// F5 — os pendentes FALADOS (a lista honesta de depois do motor).
fn lista_pendentes() {
    if let Ok(out) = std::process::Command::new("pacman").arg("-Qu").output() {
        for l in String::from_utf8_lossy(&out.stdout).lines().filter(|l| !l.trim().is_empty()) {
            println!("    {l}");
        }
    }
}

/// v164 — O JUÍZO PURO DA FRONTEIRA (a porta dos testes): o db.lck no
/// chão E o veredito do `systemctl is-active` nos workers da casa
/// decidem se a fila pós-transação AINDA vive. O lock é o fato bruto (o
/// pacman de QUALQUER um — o motor, o worker, o octopi do dono); o
/// is-active nomeia os workers desacoplados da casa (transient units
/// da escola F28-b: elite-ponte-pacotes instala/ceifa a pilha,
/// elite-debloat ceifa fósseis, elite-selos-sysinit veste os carimbos
/// do boot) — "active" em QUALQUER linha = a fila segue viva; vazio
/// (systemctl ausente/recusado) = o lock sozinho decide (honesto).
pub fn fronteira_livre_juizo(db_lck_existe: bool, systemctl_stdout: &str) -> bool {
    if db_lck_existe {
        return false; // um pacman vivo segura a fronteira
    }
    !systemctl_stdout
        .lines()
        .any(|l| l.trim() == "active")
}

/// v164 — A FRONTEIRA ESTÁ LIVRE? (o fato do chão: o db.lck existe E o
/// is-active dos workers da casa — sem systemctl o lock sozinho veste).
fn fronteira_livre() -> bool {
    let db_lck = std::path::Path::new("/var/lib/pacman/db.lck").exists();
    let systemctl = std::process::Command::new("systemctl")
        .args([
            "is-active",
            "elite-ponte-pacotes.service",
            "elite-debloat.service",
            "elite-selos-sysinit.service",
        ])
        .output();
    let voz = match systemctl {
        Ok(o) => String::from_utf8_lossy(&o.stdout).into_owned(),
        Err(_) => String::new(),
    };
    fronteira_livre_juizo(db_lck, &voz)
}

/// v164 — A ESPERA DA FRONTEIRA: a fila pós-transação precisa CONCLUIR
/// antes do reboot (a contagem de 5s de era matava o worker no meio — o
/// dump-profundo-v163 §2 provou o yay/reflector/rate-mirrors sobrevivendo
/// a TODA dose). A régua: fronteira QUIETA por 2s SEGUIDOS (o worker
/// entre dois pacmans solta o lock por um instante — o quieto duplo
/// fecha a janela), com o teto honesto: vencido, a VOZ nomeia e a
/// contagem segue (o reboot do dono nunca fica refém de um worker
/// doente — a próxima dose re-tenta a fila de sempre).
fn espera_fronteira(teto_s: u64) {
    let inicio = std::time::Instant::now();
    let mut quietos = 0u8;
    println!("ELITE · aguardando a fila pós-transação concluir (instalações e limpezas fora do pacman)…");
    while quietos < 2 {
        if fronteira_livre() {
            quietos = quietos.saturating_add(1);
        } else {
            quietos = 0;
        }
        if inicio.elapsed() >= std::time::Duration::from_secs(teto_s) {
            println!("ELITE · a fila pós-transação ainda vive (teto de {teto_s}s) — o reboot segue e a próxima dose re-tenta");
            return;
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    println!("ELITE · a fila pós-transação concluída (o lock da fronteira está livre)");
}

/// E150 — a pausa do terminal do menu (TTY = `foot -e`; pipe = segue).
fn pausa_enter() {
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() {
        return;
    }
    println!("Pressione Enter para fechar…");
    let mut s = String::new();
    let _ = std::io::stdin().read_line(&mut s);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v164_a_fronteira_pelo_lock_e_pelos_workers() {
        // A EVIDÊNCIA do dump-profundo-v163 §2: o reboot da contagem de
        // 5s matava o worker da fronteira no meio (o yay 13.1.0-1
        // seguia instalado) — o juízo puro da espera:
        // (a) o db.lck no chão = um pacman VIVO segura a fronteira
        assert!(!fronteira_livre_juizo(true, "inactive\ninactive\ninactive"));
        // (b) o lock livre e os workers calados = a fronteira está LIVRE
        assert!(fronteira_livre_juizo(false, "inactive\ninactive\ninactive"));
        // (c) UM worker vivo (o elite-ponte-pacotes instalando a pilha)
        // segura a fronteira mesmo com o lock solto no instante
        assert!(!fronteira_livre_juizo(false, "active\ninactive\ninactive"));
        assert!(!fronteira_livre_juizo(false, "inactive\nactive\ninactive"));
        assert!(!fronteira_livre_juizo(false, "inactive\ninactive\nactive"));
        // (d) o systemctl ausente/recusado (vazio): o lock sozinho veste
        // (a queda honesta — a espera nunca inventa worker)
        assert!(fronteira_livre_juizo(false, ""));
        assert!(!fronteira_livre_juizo(true, ""));
        // (e) o lixo do is-active (failed/not-found do unit de era)
        // NÃO é vida: só o "active" segura
        assert!(fronteira_livre_juizo(false, "failed\nnot-found\ninactive"));
        // (f) o whitespace da linha não engana (o trim de sempre)
        assert!(!fronteira_livre_juizo(false, "  active  \ninactive"));
    }
}
