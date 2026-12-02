// ═════════════════════════════════════════════════════════════════════════
// craft-update (E149) — A DOSE DIRETO NO TERMINAL.
// A diretriz do dono: execução direta e ágil, sem janela intermediária —
// o bin sobe o MOTOR já provado em campo (elite-update) pelo pkexec da
// regra 49-elite com stdio HERDADO: o output do motor corre VIVO
// no terminal e o exit code é a verdade (o papel segue em
// ~/.cache/elite/update.log — a memória do motor não muda).
// ═════════════════════════════════════════════════════════════════════════

const USO: &str = "uso: craft-update — a atualização do sistema, direto no terminal\n\
\n\
\x20  (sem argumentos)  roda a atualização AGORA (pkexec elite-update — o diálogo pergunta UMA vez)\n\
\x20  -h | --help | uso  este papel\n\
\n\
\x20  O MOTOR é o elite-update já provado em campo; este bin é a porta direta —\n\
\x20  o exit code dele é a verdade (0 = a atualização concluiu; o papel do motor\n\
\x20  mora em ~/.cache/elite/update.log).\n";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if craft_tools::pede_ajuda(&args, USO) {
        return; // a ajuda sai ANTES de qualquer elevação (lei E90)
    }
    let argv = craft_tools::args_atualizacao();
    // F5 (1.0-124) — AS ETAPAS NUMERADAS (a diretriz da frente 5: o dono
    // LÊ onde a dose está — 1/3 sincroniza, 2/3 mostra os pacotes com
    // versão antiga → nova, 3/3 aplica; o texto de era era UMA linha
    // longa sem progresso nenhum).
    println!("ELITE · Atualização do Sistema");
    println!("  1/3 · Sincronizando repositórios e verificando pacotes…");
    // 1.0-109 §2.3 — O RESUMO DOS PACOTES ANTES DE APLICAR (a diretriz:
    // o dono VÊ o que a dose veste — o pacman -Qu do usuário lista o
    // que o db CORRENTE conhece; a sync de verdade é do motor
    // privilegiado a seguir, o resumo é o retrato de agora; rc 1 do
    // pacman = 'nada novo' — a casa sabe ler o silêncio; pacman
    // ausente = sem resumo, a dose segue).
    resumo_pacotes();
    println!("  3/3 · Aplicando a atualização (a senha é do diálogo do sistema)…");
    // 1.0-108 — A GUARDA DO PKEXEC ÓRFÃO: o terminal que morrer no meio
    // (HUP/INT/TERM) leva o pkexec filho JUNTO — o diálogo branco do
    // polkit nunca mais fica travado na tela (ver craft_tools::corre_com_guarda)
    let rc = craft_tools::corre_com_guarda(&argv, "craft-update");
    // 1.0-107 — O CANCELAMENTO É SILÊNCIO (a diretriz §8: "se o usuário
    // cancelar ou fechar a janela de senha do Polkit (rc=126 ou 127),
    // encerrar silenciosamente sem exibir alerta de falha" — a senha
    // fechada não é erro, é o dono mudando de ideia): nada na tela,
    // nada de pausa — o terminal fecha na hora, zero falso alarme.
    if rc == 0 {
        // F5 — O 'ESTÁ ATUALIZADO' SÓ FALA DEPOIS DA PROVA (a diretriz:
        // a saída de era jurava 'o sistema está atualizado' com pacotes
        // PENDENTES na mesa — o rc 0 do motor não é veredito do repo;
        // o pacman -Qu de DEPOIS é: vazio = atualizado de verdade,
        // lista = os pendentes FALADOS na cara, com o caminho do papel)
        if nada_pendente() {
            println!("ELITE · o sistema está atualizado.");
        } else {
            println!("ELITE · a atualização terminou, mas estes pacotes seguem disponíveis:");
            lista_pendentes();
            println!("  (o motor pode ter segurado atualizações parciais — o papel mora em ~/.cache/elite/update.log)");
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

/// 1.0-109 §2.3 — o resumo dos pacotes disponíveis ANTES de aplicar (a
/// diretriz: "exibir o resumo dos pacotes disponíveis (pacman -Qu) antes
/// de aplicar"). O pacman -Qu roda SEM elevação (a leitura do db é de
/// usuário); a saída é "nome 1.2-3 -> 1.3-1" por linha — o N e a lista
/// vestem o terminal antes do motor subir. rc≠0 e saída vazia = nada
/// novo no db corrente (o pacman devolve 1 quando não há novidade); o
/// binário ausente cala o resumo SEM matar a dose (a porta é honesta).
fn resumo_pacotes() {
    let Ok(out) = std::process::Command::new("pacman").arg("-Qu").output() else {
        return; // sem pacman na mesa (ISO exótica/juizo): sem resumo, a dose segue
    };
    let texto = String::from_utf8_lossy(&out.stdout);
    let linhas: Vec<&str> = texto.lines().filter(|l| !l.trim().is_empty()).collect();
    if linhas.is_empty() {
        println!("  2/3 · nenhum pacote novo no db corrente (o motor sincroniza antes de aplicar)");
        return;
    }
    // F5 — o N e as versões (antiga → nova) na etapa 2/3
    println!("  2/3 · {} pacote(s) disponíveis (versão atual → nova):", linhas.len());
    for l in &linhas {
        println!("    {l}");
    }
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
