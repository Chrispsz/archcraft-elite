// ═════════════════════════════════════════════════════════════════════════
// craft-audit — O JUIZ NATIVO NA LINHA DE COMANDO (1.0-103)
// ═════════════════════════════════════════════════════════════════════════
// A cara CLI do núcleo `craft_tools::audit`: cada verbo que já viveu em
// heredoc python agora é um verbo NATIVO — o juiz viaja NO PACOTE (o rig
// nunca mais acorda "SEM JUIZ no sistema"; o xmllint segue como juiz
// primário onde existe, este é o juiz EMBUTIDO de sempre).
//
//   craft-audit xml <arquivo>                       — bem-formado?
//   craft-audit menu <arquivo>                      — nenhum texto fora de tag
//   craft-audit ini [--estrito] [--secoes a,b,c] <f> — INI com seção(s)
//   craft-audit yaml <arquivo>                      — YAML bem-formado
//   craft-audit calamares <raiz>                     — confs + sequência
//   craft-audit hello <bus.sock>                    — o daemon responde?
//   craft-audit windows <bus.sock>                   — quantas janelas abertas?
//   craft-audit brave-bg <Local State>               — background_mode=false
//   craft-audit binds-osd <rc.xml>                   — as 5 reescritas E74
//   craft-audit exec-resolve <menu> <rc> <bindir> <packages> <build.sh>
//   craft-audit menu-labels <menu.xml>               — os rótulos na ordem (o teto E136 = 20 da F4)
//   craft-audit menu-xcheck <menu.xml> <rc.xml>      — TODO ShowMenu tem <menu id> (F26)
//   craft-audit gaming-eac <raiz>                    — as camadas da era EAC v2 (v160:
//                                                     kernel/ntsync/sysctl/limites/scx/
//                                                     runtimes/SecureBoot × Lockdown)
//
// Contratos de saída (a suíte e os scripts da casa leem ESTES códigos):
//   xml/menu/ini/yaml/hello  → 0 válido · 1 inválido
//   windows                 → stdout = a contagem · 0 com lista · 1 calado
//   calamares               → 0 com o resumo · 1 com o réu
//   brave-bg                → 1 já curado · 2 patch aplicado · 3 sem tocar
//   binds-osd               → 0 (n/5 reescritos, o número no stdout) · 3 zero
//   exec-resolve            → stdout "EXECUTED=n" + réus/CLEAN · 0 limpo · 1 réu
// ═════════════════════════════════════════════════════════════════════════

use std::path::Path;

fn uso() -> String {
    "uso: craft-audit <verbo> [argumentos]
  xml <arquivo>            XML bem-formado
  menu <arquivo>           gramática estrita: nenhum texto fora de tag
  ini [--estrito] [--secoes a,b,c] <arquivo>
                           INI com seção (estrito: duplicatas são réu)
  yaml <arquivo>           YAML bem-formado
  calamares <raiz>         todos os confs do Calamares + a sequência
  hello <bus.sock>          o bus.sock responde ao Hello
  windows <bus.sock>        quantas janelas abertas (o snapshot do bus)
  brave-bg <Local State>   background_mode.enabled=false (idempotente)
  binds-osd <rc.xml>        as 5 reescritas E74 (swayosd com fallback)
  exec-resolve <menu> <rc> <bindir> <packages.add> <build.sh>
                           TODO Execute aponta para binário real
  menu-labels <menu.xml>   os rótulos na ordem (o teto E136 = 20 da F4)
  menu-xcheck <menu.xml> <rc.xml>
                           TODO ShowMenu aponta para <menu id> definido
  labwc-actions <rc.xml>   TODO <action name> veste o léxico do labwc
                           (Center/MoveToCenter = 'Invalid action' — F28)
  desktop-resolve <airootfs> <bindir> <packages.add>
                           TODO .desktop visível: Exec/TryExec bin real
                           e Icon resolvendo (a lição do gearlever — F29)
  gaming-eac <raiz>        as camadas da era EAC v2 out-of-the-box (v160):
                           kernel, /dev/ntsync 0666, max_map_count, ulimit,
                           scx-lavd, runtimes 32/64, Secure Boot × Lockdown
                           (o rig vivo pericia com '/' — dois bichos
                           diferentes, o conflation do coolercontrol morre)"
        .to_string()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if craft_tools::pede_ajuda(&args, &uso()) {
        return;
    }
    let Some(verbo) = args.first().map(String::as_str) else {
        // F29 (1.0-149) — ZERO argumentos é PEDIDO DE AJUDA (a lei E90
        // veste o eco: a chamada nua do dump de 3h50 voltava 'usage'
        // no stderr com rc 2 e o colecionador jurava 'indisponível' —
        // o juiz estava LÁ, vivo, calado por um contrato torto; agora
        // a mão estendida responde o mapa NO STDOUT com rc 0)
        println!("{}", uso());
        return;
    };
    let resto: Vec<String> = args[1..].to_vec();
    let codigo = match verbo {
        "xml" => cmd_le_arquivo(&resto, craft_tools::audit::xml_bem_formado),
        "menu" => cmd_le_arquivo(&resto, craft_tools::audit::menu_sem_orfao),
        "yaml" => cmd_le_arquivo(&resto, craft_tools::audit::yaml_valido),
        "ini" => cmd_ini(&resto),
        "calamares" => cmd_calamares(&resto),
        "hello" => cmd_hello(&resto),
        "windows" => cmd_windows(&resto),
        "brave-bg" => cmd_brave_bg(&resto),
        "binds-osd" => cmd_binds_osd(&resto),
        "exec-resolve" => cmd_exec_resolve(&resto),
        "menu-labels" => cmd_menu_labels(&resto),
        "menu-xcheck" => cmd_menu_xcheck(&resto),
        "labwc-actions" => cmd_labwc_actions(&resto),
        "desktop-resolve" => cmd_desktop_resolve(&resto),
        "gaming-eac" => cmd_gaming_eac(&resto),
        _ => {
            eprintln!("verbo desconhecido: {verbo}");
            eprintln!("{}", uso());
            2
        }
    };
    std::process::exit(codigo);
}

// o juiz simples: lê UM arquivo e devolve o veredito da função pura
fn cmd_le_arquivo(args: &[String], julga: impl Fn(&str) -> bool) -> i32 {
    let Some(caminho) = args.first() else {
        eprintln!("uso: <arquivo>");
        return 2;
    };
    let Ok(texto) = std::fs::read_to_string(caminho) else {
        eprintln!("{caminho}: ilegível/ausente");
        return 1;
    };
    if julga(&texto) {
        0
    } else {
        1
    }
}

// F4 (1.0-123) — os RÓTULOS do menu na ordem (o teto E136 = 20: a suíte
// lê `LABELS=n` + a lista e aponta o rótulo que passar do teto)
fn cmd_menu_labels(args: &[String]) -> i32 {
    let Some(caminho) = args.first() else {
        eprintln!("uso: menu-labels <menu.xml>");
        return 2;
    };
    let Ok(texto) = std::fs::read_to_string(caminho) else {
        eprintln!("{caminho}: ilegível/ausente");
        return 1;
    };
    let rotulos = craft_tools::audit::rotulos_menu(&texto);
    println!("LABELS={}", rotulos.len());
    for r in &rotulos {
        println!("{r}");
    }
    0
}

fn cmd_ini(args: &[String]) -> i32 {
    let mut estrito = false;
    let mut exigidas: Vec<String> = Vec::new();
    let mut arquivo: Option<&String> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--estrito" => estrito = true,
            "--secoes" => match args.get(i + 1) {
                Some(lista) => {
                    exigidas = lista
                        .split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                        .collect();
                    i += 1;
                }
                None => {
                    eprintln!("--secoes pede a lista (a,b,c)");
                    return 2;
                }
            },
            outro => {
                if arquivo.replace(&args[i]).is_some() || outro.starts_with("--") {
                    eprintln!("uso: ini [--estrito] [--secoes a,b,c] <arquivo>");
                    return 2;
                }
            }
        }
        i += 1;
    }
    let Some(caminho) = arquivo else {
        eprintln!("uso: ini [--estrito] [--secoes a,b,c] <arquivo>");
        return 2;
    };
    let Ok(texto) = std::fs::read_to_string(caminho) else {
        eprintln!("{caminho}: ilegível/ausente");
        return 1;
    };
    if craft_tools::audit::ini_confere(&texto, estrito, &exigidas) {
        0
    } else {
        1
    }
}

fn cmd_calamares(args: &[String]) -> i32 {
    let Some(raiz) = args.first() else {
        eprintln!("uso: calamares <raiz-do-sistema>");
        return 2;
    };
    match craft_tools::audit::calamares_confere(Path::new(raiz)) {
        Ok((confs, seq)) => {
            println!("✔ Calamares: {confs} confs YAML válidos · {seq} entradas de sequência resolúveis");
            0
        }
        Err(reu) => {
            println!("✖ {reu}");
            1
        }
    }
}

fn cmd_hello(args: &[String]) -> i32 {
    let Some(sock) = args.first() else {
        eprintln!("uso: hello <bus.sock>");
        return 2;
    };
    if craft_tools::audit::hello_bus(Path::new(sock)) {
        0
    } else {
        1
    }
}

/// 1.0-105 — a contagem de janelas abertas do bus vivo (o TOPLEVEL_COUNT
/// do probe lê AQUI — o socket legado toplevel.sock morreu com o C de 3
/// gerações): stdout = o número, exit 0; daemon calado = exit 1.
fn cmd_windows(args: &[String]) -> i32 {
    let Some(sock) = args.first() else {
        eprintln!("uso: windows <bus.sock>");
        return 2;
    };
    match craft_tools::audit::conta_janelas(Path::new(sock)) {
        Some(n) => {
            println!("{n}");
            0
        }
        None => 1,
    }
}

fn cmd_brave_bg(args: &[String]) -> i32 {
    let Some(caminho) = args.first() else {
        eprintln!("uso: brave-bg <Local State>");
        return 2;
    };
    // o veredito do contrato é o exit code (1/2/3 — o chamador narra)
    craft_tools::audit::brave_bg_patch(Path::new(caminho)) as i32
}

fn cmd_binds_osd(args: &[String]) -> i32 {
    let Some(caminho) = args.first() else {
        eprintln!("uso: binds-osd <rc.xml>");
        return 2;
    };
    let Ok(texto) = std::fs::read_to_string(caminho) else {
        eprintln!("{caminho}: ilegível/ausente");
        return 3;
    };
    let (novo, n) = craft_tools::audit::binds_osd_reescreve(&texto);
    if n == 0 {
        return 3; // nada a reescrever: o rc já é da era nova
    }
    if std::fs::write(caminho, &novo).is_err() {
        return 3;
    }
    println!("E74: {n}/5 binds reescritos");
    0
}

// F26 — o cruzamento ShowMenu × menu-id (a tecla morta do dump-forense:
// stdout "SHOWMENUS=n" + CLEAN/réus · 0 limpo · 1 réu)
fn cmd_menu_xcheck(args: &[String]) -> i32 {
    if args.len() != 2 {
        eprintln!("uso: menu-xcheck <menu.xml> <rc.xml>");
        return 2;
    }
    let Ok(menu) = std::fs::read_to_string(&args[0]) else {
        eprintln!("{}: ilegível/ausente", args[0]);
        return 1;
    };
    let Ok(rc) = std::fs::read_to_string(&args[1]) else {
        eprintln!("{}: ilegível/ausente", args[1]);
        return 1;
    };
    let (total, reus) = craft_tools::audit::menus_cruzam(&menu, &rc);
    println!("SHOWMENUS={total}");
    if reus.is_empty() {
        println!("CLEAN");
        0
    } else {
        for r in &reus {
            println!("{r}");
        }
        1
    }
}

// F28 (1.0-148) — O JUÍZO SEMÂNTICO dos <action> contra o léxico do
// labwc 0.20.3 (a prova do journal da 1.0-147: 'Invalid action:
// MoveToCenter' ×8 — a F27 trocou um fóssil por outro): stdout
// "ACTIONS=n" + CLEAN/réus · 0 limpo · 1 réu. A CI (fase 40) aponta
// ESTE juiz para o rc.xml mestre; o elite-post-upgrade F28 valida o
// papel renovado do rig com o MESMO juiz antes de entregar.
// F29 (1.0-149) — O JUIZ DOS LANÇADORES .desktop da árvore (a diretiva da
// frente 29: TODO .desktop VISÍVEL com Exec/TryExec que resolve e Icon= em
// arquivo real): stdout "DESKTOP=n" + CLEAN/réus · 0 limpo · 1 réu. A CI
// (fase 20 estática) aponta ESTE juiz para o airootfs da casa — o
// lançador morto (a lição do gearlever) nunca mais viaja no pacote.
fn cmd_desktop_resolve(args: &[String]) -> i32 {
    if args.len() != 3 {
        eprintln!("uso: desktop-resolve <airootfs> <bindir> <packages.add>");
        return 2;
    }
    let (raiz, bindir, pkgfile) =
        (Path::new(&args[0]), Path::new(&args[1]), Path::new(&args[2]));
    let (total, reus) = craft_tools::audit::desktop_resolve(raiz, bindir, pkgfile);
    println!("DESKTOP={total}");
    if reus.is_empty() {
        println!("CLEAN");
        0
    } else {
        for r in &reus {
            println!("{r}");
        }
        1
    }
}

fn cmd_labwc_actions(args: &[String]) -> i32 {
    let Some(caminho) = args.first() else {
        eprintln!("uso: labwc-actions <rc.xml>");
        return 2;
    };
    let Ok(texto) = std::fs::read_to_string(caminho) else {
        eprintln!("{caminho}: ilegível/ausente");
        return 1;
    };
    let reus = craft_tools::audit::acoes_invalidas_labwc(&texto);
    println!("ACTIONS={}", reus.len());
    if reus.is_empty() {
        println!("CLEAN");
        0
    } else {
        for r in &reus {
            println!("{r}");
        }
        1
    }
}

fn cmd_exec_resolve(args: &[String]) -> i32 {
    if args.len() != 5 {
        eprintln!("uso: exec-resolve <menu.xml> <rc.xml> <bindir> <packages.add> <build.sh>");
        return 2;
    }
    let (menu, rc, bindir, pkgfile, buildfile) = (
        Path::new(&args[0]),
        Path::new(&args[1]),
        Path::new(&args[2]),
        Path::new(&args[3]),
        Path::new(&args[4]),
    );
    let (total, reus) = craft_tools::audit::resolve_exec(menu, rc, bindir, pkgfile, buildfile);
    println!("EXECUTED={total}");
    if reus.is_empty() {
        println!("CLEAN");
        0
    } else {
        for r in &reus {
            println!("{r}");
        }
        1
    }
}

// v160 (Commit 3) — O DOMÍNIO GAMING/EAC na linha de comando (a era EAC
// Linux v2 out-of-the-box): stdout "GAMING=n" + os campos do retrato
// (kernel/ntsync/max_map_count/ulimit/scx-lavd/runtimes/Secure Boot ×
// Kernel Lockdown — os DOIS últimos são campos SEPARADOS: o conflation
// do coolercontrol morre na porta) + CLEAN/réus · 0 limpo · 1 réu. O
// rig vivo pericia com `craft-audit gaming-eac /` — a árvore da CI não
// é um kernel: os campos n/d são honestos, o domínio é do rig.
fn cmd_gaming_eac(args: &[String]) -> i32 {
    let Some(raiz) = args.first() else {
        eprintln!("uso: gaming-eac <raiz-do-sistema>");
        return 2;
    };
    let (campos, reus) = craft_tools::audit::gaming_eac(Path::new(raiz));
    println!("GAMING={}", campos.len());
    for c in &campos {
        println!("{c}");
    }
    if reus.is_empty() {
        println!("CLEAN");
        0
    } else {
        for r in &reus {
            println!("{r}");
        }
        1
    }
}
