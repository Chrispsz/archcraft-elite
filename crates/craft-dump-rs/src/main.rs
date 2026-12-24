//! O CLI do dump: a montagem do retrato (runtime, áudio, rede,
//! displays, residentes) com a saída em papel legível.

// ═════════════════════════════════════════════════════════════════════════
// craft-dump v2 — A MÃO QUE COLHE (o núcleo puro mora no lib.rs).
// FASE 2 COMPLETA: o papel que se conhece DE VERDADE — identidade do
// boot, kernel vivo (cmdline + sysctl + zram), serviços críticos,
// família nativa de pé, LEGADO ausente (a lista 2.0 inteira), o FIO
// vivo (bus.sock: janelas, mesa, mídia, jogo, áudio) e o áudio da
// mesa (o default do PipeWire).
// E150 — A AUDITORIA SISTÊMICA (a ordem do dono, base 1.0-98): o dump
// conectado a TODOS os subsistemas ativos — consumo GLOBAL de RAM/zram
// (free/swapon/zramctl), top RSS do sistema E da interface, timers e
// unidades failed do systemd, contagem total de pacotes, sockets do
// $XDG_RUNTIME_DIR, o CASAMENTO da persistência do monitor (displays.
// conf × wlr-randr com veredito), a ENTRADA de áudio (default source),
// os três tempos da vigília, o wake-guard e o veredito de XML do
// menu/rc no papel CURTO (não só no --full).
// 1.0-93 — A TELEMETRIA PROFUNDA DE VOLTA (a ordem do dono, rig da
// 1.0-92): hardware (CPU/memória/GPU/VRAM), o cmdline e o RSS/CPU%
// dos processos da sessão, o sysctl vivo, o scx-lavd REAL, os
// sinks/sources do PipeWire, o wlr-randr, os erros do journal do
// boot, o pacman recente, o SUDO_UID resolvido (o dump do pkexec
// colhe a sessão do DONO, não do root) e o --upload (termbin.com —
// PÚBLICO, avisado antes de subir).
// 1.0-95 — O MODO --full (E146/D: o relato do dono — o script de
// dump AD-HOC que rodava no rig concatenava *.bak-*, perfil do
// navegador e até PNGs BINÁRIOS como "linhas", 16 mil linhas de
// lixo que enterravam os logs de verdade; o modo --full é o
// CONSOLIDADO LIMPO da casa: filtro estrito (SÓ configs ativas),
// logs completos sem truncar, journal user+system, veredito de XML
// e um ÚNICO .txt + .tar.gz no fim).
// Roda no RIG e na sessão de prova — sem systemd/bus o papel NOMEIA
// as ausências, nunca mente.
// ═════════════════════════════════════════════════════════════════════════
use std::io::Write as _;

fn main() {
    // v175 — O SIGPIPE DE VOLTA AO UNIX (a perícia do dump-174 §15: o
    // craft-dump de 23/dez 17:26 morreu SIGABRT com core de 63.3K — o
    // panic=abort da casa (E151) transforma QUALQUER pânico em abort e o
    // único caminho de pânico da main thread deste bin (zero unwrap, zero
    // indexação) é o println!/print! FALHANDO na stdout: o Rust ignora o
    // SIGPIPE de fábrica e o consumidor que fecha o cano (| head, terminal
    // morto, tee interrompido) devolve EPIPE → pânico → abort + coredump.
    // O restauro do default faz o processo morrer pelo SINAL do Unix
    // (SIGPIPE, 50 anos de semântica de CLI) em vez de abortar no chão.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    let args: Vec<String> = std::env::args().collect();
    // a lei E90 — a descoberta antes de qualquer colheita (o papel do
    // contrato 35-ajuda: 100% do mapa responde verbo seguro)
    if args.iter().any(|a| a == "-h" || a == "--help" || a == "uso") {
        println!(
            "uso: craft-dump [--full] [--forense] [--upload] — o papel que se conhece (telemetria v2)\n\
             \n\
             \x20  (sem argumentos)  o retrato rápido da sessão (read-only)\n\
             \x20  --full            o consolidado limpo — configs ativas, logs\n\
             \x20                    completos, um .txt + um .tar.gz no fim\n\
             \x20  --forense         o dump de auditoria COMPLETO (v3/F26): as\n\
             \x20                    seções [1]-[9] com o repo DETECTADO em\n\
             \x20                    três camadas, arquivo INTEIRO (zero\n\
             \x20                    truncamento) e Filesystem & Snapshots\n\
             \x20  --upload          sobe o papel no termbin.com (PÚBLICO —\n\
             \x20                    avisado antes de subir)\n\
             \x20  -h | --help | uso  este papel"
        );
        return;
    }
    if args.iter().any(|a| a == "--forense") {
        modo_forense();
        return;
    }
    if args.iter().any(|a| a == "--full") {
        modo_full();
        return;
    }
    let quer_upload = args.iter().any(|a| a == "--upload");
    let mut papel = String::new();
    let mut say = |linha: &str| {
        println!("{linha}");
        papel.push_str(linha);
        papel.push('\n');
    };
    if quer_upload {
        say("AVISO: o --upload sobe o papel NO termbin.com — PÚBLICO (redes sem\nsenhas vêm nomeadas; nada de segredo em papel de perícia).");
        say("");
    }

    // 1.0-93 — O UID DO DONO (o SUDO_UID do pkexec vence: o dump de
    // raiz colhe a SESSÃO de quem pediu, não a do root)
    let (uid, dono) = uid_e_dono();
    say(&format!(
        "═ ARCHCRAFT ELITE · craft-dump v2 · era nativa 2.0 (v{}) ═",
        env!("CARGO_PKG_VERSION")
    ));
    say(&format!(
        "sessão: bus.sock em {:?} (uid {uid}{}) · estado do dono em {:?}",
        elite_core::bus_sock_path(uid),
        dono.as_deref().map(|d| format!(" · {d}")).unwrap_or_default(),
        elite_core::elite_config_dir()
    ));
    // 1.0-93 — a versão do pacote da casa (o pacman fala; sem ele, calado)
    if let Some(versao) = colhe(&["pacman", "-Q", "elite-system"]) {
        say(&format!("pacote: {}", versao.trim()));
    }

    // ── HARDWARE (1.0-93): CPU, memória, GPU e VRAM ─────────────────────
    // F29 (1.0-149) — OS VENDORS DETECTADOS (a detecção multi-hardware do
    // Modo de Jogo: o CPU pelo vendor_id do cpuinfo e CADA GPU pelo id
    // PCI do /sys/class/drm/card*/device/vendor — o dump nomeia o chão
    // que o elite-power veste)
    say("");
    say("hardware:");
    if let Ok(cpuinfo) = std::fs::read_to_string("/proc/cpuinfo") {
        if let Some(modelo) = craft_dump_rs::cpu_model(&cpuinfo) {
            say(&format!("  cpu: {modelo}"));
        }
        if let Some(vendor) = craft_dump_rs::vendor_cpu_amigavel(&cpuinfo) {
            say(&format!("  cpu vendor: {vendor} (a varredura do Modo de Jogo fala por aqui)"));
        }
    }
    {
        let mut vendors: Vec<String> = Vec::new();
        if let Ok(dir) = std::fs::read_dir("/sys/class/drm") {
            for e in dir.flatten() {
                let nome = e.file_name();
                let Some(nome) = nome.to_str() else { continue };
                if !nome.starts_with("card") || nome.contains('-') {
                    continue;
                }
                if let Ok(v) = std::fs::read_to_string(e.path().join("device/vendor")) {
                    if let Some(amigavel) = craft_dump_rs::vendor_gpu_amigavel(&v) {
                        vendors.push(format!("{nome}: {amigavel}"));
                    }
                }
            }
        }
        if !vendors.is_empty() {
            say(&format!("  gpu vendor(es): {} (o plano veste por id PCI — zero hardcode)", vendors.join(" · ")));
        }
    }
    if let Ok(mem) = std::fs::read_to_string("/proc/meminfo") {
        if let Some((tot, disp)) = craft_dump_rs::meminfo_gib(&mem) {
            say(&format!(
                "  memória: {tot:.1} GiB no total · {disp:.1} GiB disponível"
            ));
        }
    }
    if let Some(lspci) = colhe(&["lspci"]) {
        for linha in lspci.lines().filter(|l| {
            l.contains("VGA compatible") || l.contains("3D controller") || l.contains("Display")
        }) {
            say(&format!("  gpu: {}", linha.trim()));
        }
    }
    // a VRAM do amdgpu (o sysfs de cada card; GPU de outro driver é
    // NOMEADA honesta — o lspci acima já falou o modelo)
    if let Ok(dir) = std::fs::read_dir("/sys/class/drm") {
        for e in dir.flatten() {
            let nome = e.file_name();
            let Some(nome) = nome.to_str() else { continue };
            if !nome.starts_with("card") || nome.contains('-') {
                continue;
            }
            if let Ok(b) =
                std::fs::read_to_string(e.path().join("device/mem_info_vram_total"))
            {
                if let Some(mib) = craft_dump_rs::vram_mib(&b) {
                    say(&format!("  vram: {nome} · {mib} MiB (amdgpu)"));
                }
            }
        }
    }

    // ── BOOT: o cmdline do kernel vivo + o tuning vivo (sysctl/proc) ────
    let cmdline = std::fs::read_to_string("/proc/cmdline").unwrap_or_default();
    say("");
    say("boot (cmdline do kernel vivo):");
    for linha in craft_dump_rs::juizo_boot(&cmdline) {
        say(&format!("  {linha}"));
    }
    // E190 T4 — O NTSYNC DO KERNEL VIVO (não apenas o /proc/cmdline):
    // o módulo carregado (/sys/module/ntsync — a regra udev da casa
    // veste no evento do device) ou o device aberto (/dev/ntsync)
    // provam o PRESENTE mesmo sem o token do grub
    if craft_dump_rs::ntsync_presente(
        &cmdline,
        std::path::Path::new("/sys/module/ntsync").exists(),
        std::path::Path::new("/dev/ntsync").exists(),
    ) {
        say("  boot: ntsync PRESENTE");
    } else {
        say("  boot: ntsync AUSENTE");
    }
    say("sysctl vivo:");
    for (chave, rotulo) in [
        ("/proc/sys/vm/swappiness", "vm.swappiness (a lei da casa: 180)"),
        ("/proc/sys/vm/max_map_count", "vm.max_map_count (jogos: 1048576 — F16)"),
        (
            "/proc/sys/net/ipv4/tcp_congestion_control",
            "tcp_congestion_control (a casa: bbr)",
        ),
    ] {
        let valor = std::fs::read_to_string(chave)
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "?".into());
        say(&format!("  {rotulo} = {valor}"));

    }
    // ── F29 (1.0-149) · O TETO DE ARQUIVOS ABERTOS + OS CRASHES ────────
    // a evidência do dump de 3h50: ulimit -Sn=2048 segfaultou
    // Discord/steamwebhelper/Firefox em sessão longa — o papel do dump
    // PROVA o limite vivo da sessão (o drop-in 50-elite-nofile veste
    // 65536:2097152 no próximo login) e nomeia os crashes com o
    // coredumpctl.
    // v170.6 — A PERÍCIA DO SIGSEGV VESTE O PAPEL (o Firefox/Hydra do
    // dump 170.4 seguiam sem diagnóstico: a seção enxuta nova roda
    // `coredumpctl list --since <7 dias>` (o fallback honesto para a
    // lista inteira quando a flag não veste) + `coredumpctl info` CURTO
    // dos últimos crashes (o Signal, o Executable e os 3 frames do topo
    // da pilha — o software vs hardware/RAM se decide com papel) — SEM
    // estourar o tamanho do dump.
    {
        let limites = std::fs::read_to_string("/proc/self/limits").unwrap_or_default();
        let nofile = limites
            .lines()
            .find(|l| l.starts_with("Max open files"))
            .map(|l| l.split_whitespace().nth(3).unwrap_or("?"))
            .unwrap_or("?");
        say(&format!(
            "  ulimit nofile da sessão: {nofile} (a casa: 1048576 · o drop-in 50-elite-nofile veste no próximo login — F29)"
        ));
        // (o coredumpctl de casa NÃO fala todas as flags do journalctl —
        // o dump de 3h50 provou o '-b' rejeitado; o --since v170.6 é
        // tentado e a queda é a lista inteira com a nota honesta)
        let desde = craft_dump_rs::dias_atras_data(7);
        let janela = colhe(&["coredumpctl", "list", "--since", &desde, "--no-pager"])
            .filter(|txt| txt.lines().any(|l| l.contains("present") || l.contains("missing")));
        let (lista_txt, nota_janela) = match janela {
            Some(txt) => (txt, format!("janela de 7 dias (--since {desde})")),
            None => (
                colhe(&["coredumpctl", "list", "--no-pager"]).unwrap_or_default(),
                "lista inteira (o --since não veste no coredumpctl desta máquina — nomeado, não inventado)".to_string(),
            ),
        };
        let linhas: Vec<&str> = lista_txt
            .lines()
            .filter(|l| {
                let t = l.trim();
                !t.is_empty() && !t.starts_with("TIME") && !t.starts_with("Time")
            })
            .collect();
        if linhas.is_empty() {
            say("  coredumps: nenhum na janela (ou o coredumpctl calado — nomeado, não inventado)");
        } else {
            say(&format!(
                "  coredumps ({}): {} crash(es) — os últimos:",
                nota_janela,
                linhas.len()
            ));
            for l in linhas.iter().rev().take(6).rev() {
                say(&format!("    · {}", l.trim()));
            }
            // v170.6 — o resumo CURTO dos últimos 3 crashes (o Signal, o
            // Executable e os 3 frames do topo — o módulo réu da pilha)
            let pids = craft_dump_rs::pids_da_lista(&lista_txt);
            for pid in pids.iter().rev().take(3).rev() {
                if let Some(info) = colhe(&["coredumpctl", "info", &pid.to_string(), "--no-pager"]) {
                    say(&format!("    ── coredumpctl info {pid} (o resumo da casa):"));
                    for l in craft_dump_rs::crash_resumo(&info) {
                        say(&format!("      · {l}"));
                    }
                }
            }
        }
    }
    if let Ok(zram) = std::fs::read_to_string("/sys/block/zram0/disksize") {
        if zram.trim() != "0" {
            say(&format!("  tuning: zram0 vivo ({})", zram.trim()));
        } else {
            say("  tuning: zram0 de tamanho 0 (o réu nomeado: o módulo existe, a casa não armou)");
        }
    } else {
        say("  tuning: zram0 AUSENTE (o réu nomeado no papel)");
    }

    // ── E150 · O CONSUMO GLOBAL (free/swapon/zramctl — o mundo inteiro,
    //    não só a família): a RAM usada/cache/disponível, o swap com
    //    swapon e o zramctl VIVO (comprimindo de verdade?) ─────────────
    say("");
    say("consumo global (free -m · swapon · zramctl):");
    if let Some(free) = colhe(&["free", "-m"]) {
        if let Some((t, u, bc, a, st, su)) = craft_dump_rs::parse_free_m(&free) {
            say(&format!(
                "  RAM: {u} MiB usados · {bc} MiB cache · {a} MiB disponíveis (de {t} MiB)"
            ));
            if st > 0 {
                say(&format!(
                    "  swap: {su} MiB em uso de {st} MiB (o zram da casa, swappiness 180)"
                ));
            } else {
                say("  swap: NENHUM ativo (sem zram montado — nomeado, não inventado)");
            }
        } else {
            say("  free: formato inesperado (o papel cru segue calado — não mente)");
        }
    } else {
        say("  free indisponível (rig real julga)");
    }
    if let Some(sw) = colhe(&["swapon", "--show", "--bytes"]) {
        for linha in sw.lines() {
            say(&format!("  swapon: {linha}"));
        }
    }
    if let Some(zc) = colhe(&["zramctl"]) {
        match craft_dump_rs::zramctl_campos(&zc) {
            Some((disk, data, total)) => say(&format!(
                "  zramctl: disksize {disk} · dados {data} · comprimido em {total} (o zram trabalhando)"
            )),
            None => say("  zramctl: sem zram vivo (a colheita acima do sysfs nomeia o réu)"),
        }
    }

    // ── SERVIÇOS: o systemctl colhido cru ──────────────────────────────
    let saida = colhe(&["systemctl", "--no-legend", "--all", "list-unit-files"])
        .unwrap_or_default();
    if saida.is_empty() {
        say("serviços: systemctl indisponível aqui — o papel não mente (rig real julga)");
    } else {
        say("");
        say("serviços críticos:");
        // 1.0-93 — o scx-lavd REAL entra na lista (a unit nova da casa)
        for unit in craft_dump_rs::SERVICOS_CRITICOS {
            say(&format!("  {}", craft_dump_rs::linha_servico(&saida, unit)));
        }
        // v160 — o coolercontrold SAIU da família crítica (default-off
        // por lei do marcador: ausente é política da casa, não doença);
        // o estado REAL dele segue no papel — narrado, nunca réu
        if craft_dump_rs::servico_presente(&saida, "coolercontrold") {
            say("  serviço: coolercontrold PRESENTE (v160: default-off — o marcador do dono ou o GUI na demanda)");
        } else {
            say("  serviço: coolercontrold ausente (v160: default-off é a POLÍTICA da casa — opt-in: touch /etc/elite/coolercontrol-autostart)");
        }
        // o ESTADO vivo do escalonador (a unit ligada ≠ o daemon ativo)
        // F16.1 — UMA chamada só: o scx-lavd é MEMBRO da SERVICOS_CRITICOS
        // desde a 1.0-93 e a chamada explícita de era DUPLICAVA a linha
        // "serviço: scx-lavd PRESENTE" no papel (a prova do dump-135)
        if let Some(ativo) = colhe(&["systemctl", "is-active", "scx-lavd"]) {
            say(&format!("  scx-lavd.service: {}", ativo.trim()));
        }
        // F16.1 — sched_ext: a interface do kernel 6.12+ mora no ARQUIVO
        // /sys/kernel/sched_ext/state ("enabled"/"disabled") — o
        // read_to_string no DIRETÓRIO /sys/kernel/sched_ext morria com
        // EISDIR e o papel dizia "AUSENTE" em kernel COM sched_ext (a
        // prova do dump-135: scx_lavd ATIVO no journal e o dump mentindo
        // "DORME neste kernel")
        if let Ok(state) = std::fs::read_to_string("/sys/kernel/sched_ext/state") {
            let s = state.trim();
            let veredito = if s == "enabled" {
                "DISPONÍVEL (state=enabled)".to_string()
            } else {
                format!("presente (state={s})")
            };
            say(&format!("  sched_ext: {veredito}"));
        } else if std::path::Path::new("/sys/kernel/sched_ext").exists() {
            // a interface existe sem o arquivo state (kernel de
            // transição): presente — o estado vivo é o serviço acima
            say("  sched_ext: DISPONÍVEL (a interface no chão — o estado vivo é o scx-lavd.service acima)");
        } else {
            say("  sched_ext: AUSENTE (kernel sem a interface)");
            // 1.0-94 — o interplay nomeado: unit presente + kernel sem
            // sched_ext = o lavd DORME por desenho (não é defeito)
            if let Some(linha) = craft_dump_rs::linha_scx(false, true) {
                say(linha);
            }
        }
    }

    // ── E150 · TIMERS E FALHAS DO SYSTEMD (a ordem do dono: serviços E
    //    timers RODANDO + as unidades failed nomeadas) ─────────────────
    //    F16.1 — o HEADER do list-timers ("NEXT LEFT LAST UNIT...") não
    //    começa com espaço e era CONSUMIDO como 1º item: o papel dizia
    //    "os próximos 8" e só mostrava 7 de verdade (a prova do
    //    dump-135: 7 timers no rig, o header contado às escondidas)
    if !saida.is_empty() {
        say("");
        if let Some(timers) = colhe(&["systemctl", "list-timers", "--all", "--no-pager"]) {
            let mut n = 0;
            for linha in timers.lines() {
                if linha.starts_with(' ') || linha.is_empty() {
                    continue; // as rodapés alinhados não são timers
                }
                if linha.starts_with("NEXT") {
                    continue; // o header do list-timers não é timer (F16.1)
                }
                if n == 0 {
                    say("timers da casa (list-timers · os próximos):");
                }
                say(&format!("  {linha}"));
                n += 1;
                if n >= 8 {
                    break;
                }
            }
            if n == 0 {
                say("timers da casa (list-timers · os próximos): NENHUM agendado");
            }
        } else {
            say("timers da casa (list-timers · os próximos): list-timers indisponível (nomeado, não inventado)");
        }
        if let Some(failed) = colhe(&["systemctl", "--failed", "--no-legend", "--plain"]) {
            let n_fail = failed.lines().filter(|l| !l.trim().is_empty()).count();
            if n_fail == 0 {
                say("unidades failed: NENHUMA (o boot limpo de sempre)");
            } else {
                say(&format!("unidades failed: {n_fail} (os réus: \u{2014} o journal abaixo conta o porquê)"));
                for linha in failed.lines() {
                    say(&format!("  {linha}"));
                }
            }
        }
    }

    // ── A FAMÍLIA NATIVA + O LEGADO (com RSS/CPU%/cmdline — 1.0-93) ─────
    say("");
    say("família nativa 2.0 (comms vivos · RSS · CPU% cumulativa · cmdline):");
    let uptime = uptime_segundos();
    let hz = 100.0f64; // USER_HZ do Linux (x86_64 — o valor de sempre)
    let mut comms: Vec<String> = Vec::new();
    let mut pids_familia: Vec<(u32, String)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/proc") {
        for entry in rd.flatten() {
            let pid = match entry.file_name().to_string_lossy().parse::<u32>() {
                Ok(p) => p,
                Err(_) => continue,
            };
            let Ok(comm) = std::fs::read_to_string(format!("/proc/{pid}/comm")) else {
                continue;
            };
            let comm = comm.trim().to_string();
            if comm.is_empty() {
                continue;
            }
            if !comms.contains(&comm) {
                comms.push(comm.clone());
            }
            if craft_dump_rs::FAMILIA_SESSAO.contains(&comm.as_str()) {
                pids_familia.push((pid, comm));
            }
        }
    }
    for membro in craft_dump_rs::FAMILIA_SESSAO {
        if comms.iter().any(|c| c == membro) {
            say(&format!("  {membro} DE PÉ"));
        } else {
            say(&format!("  {membro} AUSENTE (a sessão não é 2.0 ou não subiu)"));
        }
    }
    for (pid, comm) in pids_familia {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
        let cmdline_p =
            std::fs::read_to_string(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        let (cpu, rss) = craft_dump_rs::proc_cpu_rss(&stat, &status, uptime, hz);
        say(&format!(
            "  · pid {pid} ({comm}): RSS {rss:.0} MiB · CPU {cpu:.1}% · cmdline: {}",
            craft_dump_rs::cmdline_junta(&cmdline_p)
        ));
    }
    let legados_vivos: Vec<&str> = comms
        .iter()
        .filter(|c| craft_dump_rs::e_legado(c))
        .map(|c| c.as_str())
        .collect();
    if legados_vivos.is_empty() {
        say("legado: NENHUMA era antiga viva (a lista 2.0 inteira limpa)");
    } else {
        say(&format!(
            "legado: AINDA VIVO — {legados_vivos:?} (o réu nomeado; a cura é a dose)"
        ));
    }

    // ── E150 · O TOP RSS (a ordem do dono: interface E sistema — o
    //    consumo que importa, ranqueado; 2 coletas: TODOS os processos
    //    e os do UID da SESSÃO) ─────────────────────────────────────
    say("");
    {
        let mut sistema: Vec<(u32, String, u64)> = Vec::new();
        let mut interface: Vec<(u32, String, u64)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir("/proc") {
            for entry in rd.flatten() {
                let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
                    continue;
                };
                let Ok(comm) = std::fs::read_to_string(format!("/proc/{pid}/comm")) else {
                    continue;
                };
                let comm = comm.trim().to_string();
                if comm.is_empty() {
                    continue;
                }
                let status =
                    std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
                let rss = craft_dump_rs::rss_kib_do_status(&status);
                if rss == 0 {
                    continue; // zumbi/kernel thread não paga RAM de usuário
                }
                sistema.push((pid, comm.clone(), rss));
                // a INTERFACE: os processos do DONO da sessão (o uid de
                // cima — o mesmo juízo da família: sessão de quem pediu)
                let uid_dele = status
                    .lines()
                    .find(|l| l.starts_with("Uid:"))
                    .and_then(|l| l.split_whitespace().nth(1))
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(u32::MAX);
                if uid_dele == uid {
                    interface.push((pid, comm, rss));
                }
            }
        }
        say("top RSS · o SISTEMA inteiro (os 10 maiores):");
        for (pid, comm, rss) in craft_dump_rs::rank_rss(sistema, 10) {
            say(&format!("  · pid {pid:>6} ({comm}): {:.0} MiB", rss as f64 / 1024.0));
        }
        say("top RSS · a INTERFACE (os processos do dono, os 10 maiores):");
        for (pid, comm, rss) in craft_dump_rs::rank_rss(interface, 10) {
            say(&format!("  · pid {pid:>6} ({comm}): {:.0} MiB", rss as f64 / 1024.0));
        }
    }

    // ── O FIO VIVO: o bus.sock (a fonte da verdade da sessão) ───────────
    // 1.0-94 — O VEREDITO DE 3 ESTADOS (o "MORTO" da 1.0-93 escondia
    // DOIS réus: o fóssil sem dono e o daemon engasgado)
    say("");
    let caminho = elite_core::bus_sock_path(uid);
    let arquivo_existe = caminho.exists();
    let colheita_bus = craft_dump_rs::colhe_do_bus(&caminho);
    match &colheita_bus {
        craft_dump_rs::ColheitaBus::Vivo(colheita) => {
            say(&format!("bus.sock VIVO ({}):", caminho.display()));
            for linha in craft_dump_rs::linhas_bus(colheita) {
                say(&format!("  {linha}"));
            }
        }
        craft_dump_rs::ColheitaBus::Calado => {
            say(&format!(
                "bus.sock CALADO em {} — conectou e o daemon NÃO respondeu \
                 (o núcleo do elite-daemon está engasgado: o SIGTERM dele \
                 renasce a sessão limpa; as caudas abaixo contam)",
                caminho.display()
            ));
        }
        craft_dump_rs::ColheitaBus::Recusado => {
            if arquivo_existe {
                say(&format!(
                    "bus.sock MORTO em {} — o arquivo existe mas NINGUÉM \
                     atende (fóssil de sessão morta ou o dono caiu — o \
                     relogin renasce o fio)",
                    caminho.display()
                ));
            } else {
                say(&format!(
                    "bus.sock AUSENTE em {} — o daemon nunca ligou o fio \
                     nesta sessão (nomeado, não inventado)",
                    caminho.display()
                ));
            }
        }
    }

    // ── F29 (1.0-149) · O ESTADO DO MODO DE JOGO SEM CONTRADIÇÃO ────────
    // o fio (bus.sock) diz ativo/inativo; o papel (/run/elite/game-state
    // .json) diz se o chão está VESTIDO — o veredito casa os dois (a
    // diretriz da frente 29: o dump PERICIA, não narra); os knobs do
    // snapshot contam o EXATO que a saída devolve
    {
        let jogo_do_bus = match &colheita_bus {
            craft_dump_rs::ColheitaBus::Vivo(c) => c.jogo.as_ref().map(|g| g.active),
            _ => None,
        };
        let papel = std::fs::read_to_string("/run/elite/game-state.json").unwrap_or_default();
        let knobs = craft_dump_rs::knobs_do_snapshot(&papel);
        let snapshot_vivo = !papel.is_empty() && !knobs.is_empty();
        say("");
        say("modo de jogo (F29 — o fio × o sysfs):");
        say(&format!("  {}", craft_dump_rs::veredito_fio_jogo(jogo_do_bus, snapshot_vivo)));
        if snapshot_vivo {
            say(&format!("  snapshot vivo: {} knob(s) em /run/elite/game-state.json (a saída devolve EXATO)", knobs.len()));
            for (chave, valor) in knobs.iter().take(6) {
                say(&format!("    · {chave} = {valor}"));
            }
            if knobs.len() > 6 {
                say(&format!("    · … e mais {}", knobs.len() - 6));
            }
        }
        // o gamemoded de pacote: o processo vivo e o ClientCount do D-Bus
        // de sessão (o ouvidor F29 do daemon engata por aqui)
        let gamemoded_vivo = std::fs::read_dir("/proc")
            .map(|rd| {
                rd.flatten().any(|e| {
                    e.file_name().to_str().map(|n| n.parse::<u32>().is_ok()).unwrap_or(false)
                        && std::fs::read_to_string(format!("/proc/{}/comm", e.file_name().to_str().unwrap_or("")))
                            .map(|c| c.trim() == "gamemoded")
                            .unwrap_or(false)
                })
            })
            .unwrap_or(false);
        let clientcount = colhe_da_sessao(&[
            "busctl",
            "--user",
            "get-property",
            "com.feralinteractive.GameMode",
            "/com/feralinteractive/GameMode",
            "com.feralinteractive.GameMode",
            "ClientCount",
        ])
        .as_deref()
        .and_then(craft_dump_rs::parse_busctl_i32);
        match (gamemoded_vivo, &clientcount) {
            (true, Some(n)) => {
                say(&format!("  gamemoded: VIVO · ClientCount = {n} (o ouvidor F29 veste/devolve por aqui)"));
            }
            (true, _) => say("  gamemoded: VIVO · ClientCount sem resposta (o D-Bus de sessão não falou — nomeado, não inventado)"),
            (false, _) => say("  gamemoded: AUSENTE (nenhum jogo pediu o GameMode de pacote — o modo manual da barra segue sendo a porta)"),
        }
    }

    // ── F29 (1.0-149) · OS OVERRIDES DO AFINADOR DE FLATPAKS ─────────────
    // o elite-flatpak-tuner veste pelo --show (idempotente): o dump lê o
    // papel DO DONO nos dois canais — o que vestiu fica nomeado
    {
        say("");
        say("flatpak (os overrides do afinador F29):");
        let user = colhe_da_sessao(&["flatpak", "override", "--user", "--show"]);
        let system = colhe_da_sessao(&["flatpak", "override", "--system", "--show"]);
        let mut falou = 0;
        for (canal, out) in [("--user", &user), ("--system", &system)] {
            let Some(txt) = out else { continue };
            let linhas: Vec<&str> = txt
                .lines()
                .filter(|l| {
                    l.contains("MESA_SHADER_CACHE_MAX_SIZE")
                        || l.contains("GameMode")
                        || l.contains("AMD_VULKAN_ICD")
                        || l.contains("SDL_VIDEODRIVER")
                        || l.contains("input")
                })
                .map(str::trim)
                .collect();
            if linhas.is_empty() {
                if canal == "--system" {
                    // v176 — o texto certo do canal (a bancada do
                    // fechamento-175: o --system do rig carrega só o
                    // devices=all de mão de fora — o afinador nunca
                    // escreveu lá: o override --system pede ADMIN e as
                    // units do tuner correm como o DONO; o canal da
                    // casa é o --user)
                    say(&format!("  {canal}: nada do afinador (o override --system pede admin — as units do tuner correm como o dono e o canal da casa é o --user; linha estranha como devices=all é mão de fora, não do afinador)"));
                } else {
                    say(&format!("  {canal}: nada do afinador (a passada ainda não vestiu — o .path acorda na instalação)"));
                }
            } else {
                falou += 1;
                say(&format!("  {canal}:"));
                for l in linhas {
                    say(&format!("    · {l}"));
                }
            }
        }
        if user.is_none() && system.is_none() {
            say("  flatpak ausente na sessão do dono (nomeado — o tuner veste quando o flatpak existir)");
        } else if falou == 0 {
            // nada a dizer além do que já foi dito
        }
    }

    // ── ÁUDIO DA MESA: o default + os sinks/sources do PipeWire ─────────
    // 1.0-94 — O PACTL VESTE O RUNTIME DO DONO (o rig da 1.0-93: o dump
    // do pkexec vinha RAIZ e o pactl ficava SEM RESPOSTA — o socket do
    // PipeWire mora em /run/user/<uid>; o XDG_RUNTIME_DIR da corrida
    // aponta pro dono certo e o áudio aparece no papel de raiz também)
    // F23 (1.0-143) — A MESA INTEIRA NA SESSÃO DO DONO (o wpctl é a
    // língua NATIVA do PipeWire — o pactl info é a queda honesta; os
    // DOIS correm como o DONO pelo runuser: o runtime E o usuário
    // certos, a falsa negativa do sudo morre no áudio também)
    say("");
    let pactl_info = colhe_da_sessao(&["pactl", "info"]);
    let pactl_sink: Option<String> = pactl_info
        .as_deref()
        .and_then(craft_dump_rs::pactl_default_sink);
    match &pactl_sink {
        Some(sink) => say(&format!("áudio: default do PipeWire = {sink}")),
        None => say("áudio: pactl indisponível/sem resposta (rig real julga)"),
    }
    // F23 — A MESA COMPLETA pela ferramenta nativa (wpctl status — a
    // vista de áudio do PipeWire; sem ele o pactl info de sempre fala)
    if let Some(wpctl) = colhe_da_sessao(&["wpctl", "status"]) {
        for linha in wpctl.lines().take(16) {
            say(&format!("  wpctl: {linha}"));
        }
    } else if let Some(info) = pactl_info.as_deref() {
        for linha in info.lines().filter(|l| l.starts_with("Default")).take(4) {
            say(&format!("  pactl: {linha}"));
        }
    }
    if let Some(sinks) = colhe_com_runtime(&["pactl", "list", "short", "sinks"], uid) {
        for linha in sinks.lines().take(8) {
            say(&format!("  sink: {linha}"));
        }
    }
    if let Some(sources) = colhe_com_runtime(&["pactl", "list", "short", "sources"], uid) {
        for linha in sources.lines().take(8) {
            say(&format!("  source: {linha}"));
        }
    }
    // E150 — a ENTRADA padrão também importa (o microfone da perícia:
    // o default source do pactl info, o mesmo parser da saída)
    let pactl_default_source = pactl_info
        .as_deref()
        .and_then(craft_dump_rs::pactl_default_source);
    match pactl_default_source {
        Some(source) => say(&format!("áudio: default de ENTRADA = {source}")),
        None => say("áudio: default de entrada indisponível (o pactl acima fala o resto)"),
    }

    // ── F35 (1.0-155) · A GEOMETRIA REAL DAS JANELAS XWAYLAND (o jogo
    //    "torto" do laboratório tem o réu no papel: o xwininfo -root
    //    -tree corre NA SESSÃO do dono e cada janela X11 aparece com o
    //    tamanho e a âncora ABSOLUTA — a tela inteira que nasce fora de
    //    (0,0) é nomeada). Sem XWayland no ar: a ausência é nomeada.
    say("");
    match craft_dump_rs::display_no_dir(std::path::Path::new("/tmp/.X11-unix")) {
        None => say("janelas X11: nenhum XWayland vivo (sem socket em /tmp/.X11-unix — nomeado, não inventado)"),
        Some(display) => match colhe_da_sessao(&["xwininfo", "-root", "-tree"]) {
            Some(papel) => {
                let janelas = craft_dump_rs::parse_xwininfo_tree(&papel);
                if janelas.is_empty() {
                    say(&format!("janelas X11 (display {display}): nenhuma janela X11 viva"));
                } else {
                    say(&format!("janelas X11 (display {display} · xwininfo -root -tree): {}", janelas.len()));
                    for j in janelas.iter().take(12) {
                        let suspeita = if craft_dump_rs::tela_cheia_fora_da_ancora(j) {
                            "  ← SUSPEITA: o tamanho de uma tela cheia FORA da âncora (0,0) — a moldura do servidor desloca o cliente X11? (v2.1 da F35: a windowRule do jogo declara só o ignoreConfigureRequest)"
                        } else {
                            ""
                        };
                        let nome = if j.titulo.is_empty() { "(sem nome)" } else { &j.titulo };
                        let classe = if j.classe.is_empty() { "(sem classe)" } else { &j.classe };
                        say(&format!(
                            "  janela X11: {classe} · '{nome}' {}x{} em {},{}{suspeita}",
                            j.largura, j.altura, j.x, j.y
                        ));
                    }
                    if janelas.len() > 12 {
                        say(&format!("  janelas X11: ... e mais {} (o papel corta em 12 — o xwininfo de mão fala o resto)", janelas.len() - 12));
                    }
                }
            }
            None => say(&format!("janelas X11 (display {display}): xwininfo indisponível ou sem resposta (o pacote xorg-xwininfo viaja na dose — nomeado, não inventado)")),
        },
    }

    // ── 1.0-122 F3 · A AUDITORIA PROFUNDA NO PRÓPRIO BINÁRIO (A-2/L-1/L-6
    //    espelhos — as seções que a perícia dos dumps rodava NA MÃO
    //    viram código: networkd, o escuro gsettings×ini, o fio × o
    //    PipeWire, o polkit por read_dir e os residuais da whitelist;
    //    Rust puro, zero shell com glob desprotegido) ──────────────────
    // 1.0-94 — O HOME DO DONO resolve ANTES (o dump do pkexec colhe a
    //    sessão de QUEM pediu — o ini do escuro e os papéis abaixo são
    //    do dono, nunca do root)
    let passwd = std::fs::read_to_string("/etc/passwd").unwrap_or_default();
    let home_dono = craft_dump_rs::home_do_uid(uid, &passwd)
        .or_else(|| std::env::var("HOME").ok())
        .unwrap_or_else(|| "/root".into());
    say("");
    say("auditoria profunda (F3 · o papel que o rig lê sem shell nenhum):");
    // (a) networkd — o juízo do link no papel CURTO (o "Online State:
    //     partial" da A-1/F2 era o retrato que faltava no retrato)
    if let Some(n) = colhe(&["networkctl", "status"]) {
        for linha in n
            .lines()
            .filter(|l| {
                l.contains("Online State") || l.contains("Required For Online") || l.contains("Link File")
            })
            .take(10)
        {
            say(&format!("  networkd: {linha}"));
        }
    } else {
        say("  networkd: networkctl indisponível (rig de prova — nomeado, não inventado)");
    }
    // (b) O ESCURO DE PONTA A PONTA — o gsettings (o dconf do dono, o
    //     bus vivo da sessão) contra o settings.ini do gtk-4 (o papel
    //     do GTK de sempre): a foto do dump-121 era o 'default' com o
    //     rice escuro no chão — o veredito CONFERE/DIVERGE nomeia o réu
    let ini_gtk4 = std::path::PathBuf::from(&home_dono)
        .join(".config/gtk-4.0/settings.ini");
    let ini_dark = std::fs::read_to_string(&ini_gtk4)
        .ok()
        .and_then(|t| craft_dump_rs::ini_valor(&t, "gtk-application-prefer-dark-theme"))
        .map(|v| v.contains("true"));
    let color_scheme = colhe_com_bus(
        &["gsettings", "get", "org.gnome.desktop.interface", "color-scheme"],
        uid,
    )
    .map(|s| s.trim().to_string());
    match &color_scheme {
        Some(cs) => say(&format!("  escuro: gsettings color-scheme = {cs} (o dconf do dono — o bus vivo)")),
        None => say("  escuro: gsettings sem resposta (sem bus do dono — nomeado, não inventado)"),
    }
    match ini_dark {
        Some(v) => say(&format!(
            "  escuro: ini gtk-4 gtk-application-prefer-dark-theme = {v} ({:?})",
            ini_gtk4
        )),
        None => say(&format!(
            "  escuro: ini gtk-4 sem a chave ({:?} — o tune 8c veste o ini)",
            ini_gtk4
        )),
    }
    say(&format!("  escuro: {}", craft_dump_rs::veredito_escuro(color_scheme.as_deref(), ini_dark)));
    // (c) O FIO × O PIPEWIRE — o default do pactl (o chão) contra o
    //     áudio publicado no bus.sock (o fio): o estado velho do daemon
    //     engasgado é o DIVERGE que o papel nomeia.
    //     v176 — O VOLUME TAMBÉM CONFERE (a prova do fechamento-175: a
    //     CLASSE batia com o fio congelado em 66 e o chão em 0.50 — o
    //     wpctl do DEFAULT_SINK é o número do chão no MESMO veredito)
    let (bus_sink, bus_bt, bus_vol, bus_mudo) = match &colheita_bus {
        craft_dump_rs::ColheitaBus::Vivo(c) => (
            c.audio.as_ref().and_then(|a| a.sink_name.clone()),
            c.audio.as_ref().map(|a| a.sink_bluetooth).unwrap_or(false),
            c.audio.as_ref().map(|a| a.sink_volume),
            c.audio.as_ref().map(|a| a.sink_muted).unwrap_or(false),
        ),
        _ => (None, false, None, false),
    };
    let (chao_vol, chao_mudo) = colhe_da_sessao(&["wpctl", "get-volume", "@DEFAULT_AUDIO_SINK@"])
        .and_then(|s| craft_dump_rs::wpctl_volume(&s))
        .map(|(v, m)| (Some(v), Some(m)))
        .unwrap_or((None, None));
    say(&format!(
        "  fio × pipewire: {}",
        craft_dump_rs::veredito_fio_audio(
            pactl_sink.as_deref(),
            bus_sink.as_deref(),
            bus_bt,
            chao_vol,
            chao_mudo,
            bus_vol,
            bus_mudo,
        )
    ));
    // (d) O POLKIT NO CHÃO — read_dir puro (a perícia de era usava glob
    //     zsh desprotegido; aqui é o fs do binário): as .policy, as
    //     .rules e as AÇÕES da casa nomeadas
    if !processo_e_root() {
        say("  polkit: (requer sudo) execute o craft-dump elevado para ler as regras e validar os arquivos do pacote");
        say("  pacman -Qkk polkit: (requer sudo)");
    } else {
        let mut n_actions = 0usize;
        let mut casa: Vec<String> = Vec::new();
        let actions = std::fs::read_dir("/usr/share/polkit-1/actions");
        let rules = std::fs::read_dir("/etc/polkit-1/rules.d");
        match (actions, rules) {
            (Ok(rd_actions), Ok(rd_rules)) => {
                for e in rd_actions.flatten() {
                    let nome = e.file_name().to_string_lossy().to_string();
                    if nome.ends_with(".policy") {
                        n_actions += 1;
                        if nome.contains("elite") || nome.contains("archcraft") {
                            casa.push(nome);
                        }
                    }
                }
                let n_rules = rd_rules
                    .flatten()
                    .filter(|e| e.file_name().to_string_lossy().ends_with(".rules"))
                    .count();
                for linha in craft_dump_rs::polkit_resumo(n_actions, n_rules, &casa) {
                    say(&format!("  {linha}"));
                }
            }
            (Err(e), _) | (_, Err(e)) => {
                say(&format!("  polkit: auditoria indisponível ({e})"));
            }
        }
        say("  pacman -Qkk polkit:");
        match std::process::Command::new("/usr/bin/pacman")
            .args(["-Qkk", "polkit"])
            .stdin(std::process::Stdio::null())
            .output()
        {
            Ok(out) => {
                // v176 — o Display do ExitStatus JÁ fala 'exit status: N'
                // (o formato de era imprimia 'exit status: exit status: 1'
                // — a prova do fechamento-175); o código cru é o número
                say(&format!("    exit code: {}", out.status.code().unwrap_or(-1)));
                let texto = format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
                if texto.trim().is_empty() {
                    say("    [sem saída]");
                } else {
                    for linha in texto.lines().take(30) {
                        say(&format!("    {linha}"));
                    }
                }
            }
            Err(e) => say(&format!("    [pacman indisponível: {e}]")),
        }
    }
    // (e) OS RESIDUAIS DA WHITELIST — o pacman -Qq do chão filtrado
    //     pela lista da casa (os ADOTADOS nunca entram — a trava L-1
    //     espelhada no papel)
    match colhe(&["pacman", "-Qq"]) {
        Some(qq) => {
            let residuais = craft_dump_rs::residuais_instalados(&qq);
            if residuais.is_empty() {
                say("  residuais: ZERO fósseis da whitelist no chão (o debloat F1 venceu — a trava L-1 segue)");
            } else {
                say("  residuais: o(s) fóssil(is) de era ainda no chão (o worker do debloat F1 colhe na próxima dose):");
                for r in residuais {
                    say(&format!("    · {r}"));
                }
            }
        }
        None => say("  residuais: pacman indisponível (rig de prova — nomeado, não inventado)"),
    }

    // ── A VIGÍLIA: o conf vivo (o daemon arma com ESTES valores) ─────────
    // 1.0-94 — O CONF É DO DONO (o rig da 1.0-93: o dump do pkexec lia
    // o idle.conf de /root e dizia "ausente"; o papel agora resolve o
    // home de QUEM pediu). E150 — os TRÊS tempos no papel (LOCK/OFF/
    // SUSPEND — a fábrica 5/10/20 e o gesto separado; o 0 é NUNCA)
    let conf_idle = std::path::PathBuf::from(&home_dono)
        .join(".config/elite/idle.conf");
    say("");
    say("vigília (idle.conf do dono · os três tempos):");
    match std::fs::read_to_string(&conf_idle) {
        Ok(papel_conf) => {
            for linha in craft_dump_rs::idle_conf_tres(&papel_conf) {
                say(&linha);
            }
            say(&format!("  conf: {conf_idle:?} (o daemon relê a cada armação)"));
        }
        Err(_) => say("  idle.conf ausente (a fábrica do daemon: trava 5 · apaga 10 · suspende 20)"),
    }

    // ── 1.0-94 · OS MONITORES (o wlr-randr cru) + E150 · O CASAMENTO DA
    //    PERSISTÊNCIA (displays.conf × wlr-randr — o juízo do '60 Hz
    //    sempre volta': CONFERE / DIVERGE / AUSENTE por tela) ─────────
    // F23 (1.0-143) — O WLR-RANDR NA SESSÃO DO DONO (a falsa negativa
    // do sudo morre: o runuser veste o runtime E o display do chão)
    let randr = colhe_da_sessao(&["wlr-randr"]).unwrap_or_default();
    if !randr.is_empty() {
        say("");
        say("monitores (wlr-randr · os primeiros 30):");
        for linha in randr.lines().take(30) {
            say(&format!("  {linha}"));
        }
    }
    say("");
    say("persistência do monitor (displays.conf × wlr-randr):");
    let conf_display = std::path::PathBuf::from(&home_dono)
        .join(".config/elite/displays.conf");
    let papel_display = std::fs::read_to_string(&conf_display).unwrap_or_default();
    if !papel_display.is_empty() {
        for linha in papel_display.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            say(&format!("  salvo: {linha}"));
        }
        for linha in craft_dump_rs::veredito_display(&papel_display, &randr) {
            say(&linha);
        }
        // o stamp do apply (a máquina de estados do craft-display)
        let stamp = std::path::PathBuf::from(format!("/run/user/{uid}/elite/display-applied"));
        match std::fs::read_to_string(&stamp) {
            Ok(s) => say(&format!("  stamp: {} ({:?})", s.trim(), stamp)),
            Err(_) => say("  stamp: ausente (o apply desta sessão ainda não escreveu — nomeado)"),
        }
    } else {
        for linha in craft_dump_rs::veredito_display("", &randr) {
            say(&linha);
        }
    }

    // ── E150 · O WAKE-GUARD (a política de despertar — a vista do
    //    próprio bin da casa; teclado acorda, o resto dorme) ─────────
    say("");
    say("wake-guard (a política de quem acorda a máquina):");
    if let Some(wg) = colhe(&["/usr/local/bin/craft-wake-guard", "status"]) {
        for linha in wg.lines().take(12) {
            say(&format!("  {linha}"));
        }
    } else {
        say("  craft-wake-guard status indisponível (rig de prova sem o bin — nomeado)");
    }

    // ── E150 · OS SOCKETS DO $XDG_RUNTIME_DIR (o chão da sessão: wayland,
    //    pipewire, o elite/ da casa — o fóssil que mente é réu nomeado) ─
    say("");
    say(&format!("runtime da sessão ($XDG_RUNTIME_DIR = /run/user/{uid}):"));
    {
        let dir = std::path::PathBuf::from(format!("/run/user/{uid}"));
        let mut entradas: Vec<(String, bool, bool)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let nome = e.file_name().to_string_lossy().to_string();
                let (sock, is_dir) = match e.metadata() {
                    Ok(m) => {
                        use std::os::unix::fs::FileTypeExt;
                        (m.file_type().is_socket(), m.is_dir())
                    }
                    Err(_) => (false, false),
                };
                entradas.push((nome, sock, is_dir));
            }
        }
        if entradas.is_empty() {
            say("  ausente/vazio (sessão de prova sem systemd — nomeado, não inventado)");
        } else {
            entradas.sort();
            for linha in craft_dump_rs::linhas_runtime_dir(&entradas) {
                say(&linha);
            }
        }
    }

    // ── 1.0-93 · OS ERROS DO BOOT (journalctl -p err -b) ─────────────────
    // 1.0-94 — A PERÍCIA CONHECIDA NA CARA (o rig da 1.0-93 lia as linhas
    // benignas do bluetoothd/wpa/tdx como alarme mudo; as anotações
    // separam o benigno do réu de verdade)
    if let Some(journal) = colhe(&["journalctl", "-p", "err", "-b", "--no-pager", "-n", "30"]) {
        say("");
        say("erros do boot (journalctl -p err -b, os últimos 30 · os → são a perícia):");
        for linha in journal.lines() {
            say(&format!("  {linha}"));
            if let Some(nota) = craft_dump_rs::anota_conhecido(linha) {
                say(&format!("  {nota}"));
            }
        }
    }

    // ── E201 F4a · O CENSO DO SIGTERM DO SWAYNC (o débito da 1.0-116:
    //    o ciclo de ~129s — timer do keyring → pacman -Sy → hook →
    //    pkill às cegas — assinava cada morte no papel da sessão; o
    //    guard de posse do lock veste ZERO na contagem do bars.log +
    //    journal do usuário no boot corrente — réu nomeado quando conta)
    // 1.0-122 F3 (A-2) — O RECORTA DO BOOT CORRENTE: o bars.log carrega a
    //    HISTÓRIA de dias/boots e a contagem de arquivo inteiro era o
    //    FALSO-POSITIVO da perícia (a foto do dump: "7 no boot" com as 7
    //    sendo fósseis de 27-28/nov). O marcador de boot (nascido no
    //    arranque da sessão pelo elite-daemon — F3 A-2) desenha a
    //    fronteira: o censo conta SÓ o boot vivo; sem marcador (rig de
    //    era antes da dose) o papel nomeia o recorte e cai na contagem
    //    de sempre. O journal segue -b (boot corrente por natureza).
    {
        let bars = std::path::PathBuf::from(&home_dono)
            .join(".cache/elite/bars.log");
        let bars_txt = std::fs::read_to_string(&bars).unwrap_or_default();
        let boot_id = std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .unwrap_or_default()
            .trim()
            .to_string();
        let journal = colhe(&[
            "journalctl",
            &format!("_UID={uid}"),
            "-b",
            "--no-pager",
            "-n",
            "200",
        ])
        .unwrap_or_default();
        let n_journal = craft_dump_rs::swaync_sigterm_reinicios(&journal);
        say("");
        if boot_id.is_empty() {
            // sem boot_id (container de prova): a contagem de sempre
            let n = craft_dump_rs::swaync_sigterm_reinicios(&bars_txt) + n_journal;
            if n == 0 {
                say("swaync: 0 reinícios por SIGTERM no boot (o guard de posse do lock veste — E201 F4a; a era dos ~129s morreu)");
            } else {
                say(&format!(
                    "swaync: {n} reinício(s) por SIGTERM no boot (A ASSINATURA DO CICLO DE ~129s — o réu é uma ceita às cegas de fora: ver o guard de posse do lock E201 F4a e o elite-post-transaction)"
                ));
            }
        } else {
            match craft_dump_rs::swaync_sigterm_reinicios_do_boot(&bars_txt, &boot_id) {
                Some(n_bars) => {
                    let n = n_bars + n_journal;
                    if n == 0 {
                        say("swaync: 0 reinícios por SIGTERM no boot CORRENTE (o recorte do marcador F3 A-2 + o journal -b; o guard de posse do lock veste — E201 F4a)");
                    } else {
                        say(&format!(
                            "swaync: {n} reinício(s) por SIGTERM no boot CORRENTE (o recorte do marcador F3 A-2 + o journal -b — A ASSINATURA DO CICLO DE ~129s: ver o guard de posse do lock E201 F4a e o elite-post-transaction)"
                        ));
                    }
                }
                None => {
                    // rig de era (papel sem marcador): contagem de sempre
                    // COM VOZ — o papel nunca mente o recorte que fez
                    let n = craft_dump_rs::swaync_sigterm_reinicios(&bars_txt) + n_journal;
                    if n == 0 {
                        say("swaync: 0 reinícios por SIGTERM (rig de era SEM marcador de boot no bars.log — o arquivo INTEIRO contou; a próxima dose escreve o marcador F3 A-2 e o censo passa a recortar o boot vivo)");
                    } else {
                        say(&format!(
                            "swaync: {n} reinício(s) por SIGTERM (rig de era SEM marcador de boot no bars.log — o ARQUIVO INTEIRO contou, histórico de dias incluso; a próxima dose escreve o marcador F3 A-2 e o censo passa a recortar o boot vivo)"
                        ));
                    }
                }
            }
        }
    }

    // ── 1.0-93 · O PACMAN RECENTE (as doses que chegaram) + E150 · O
    //    TOTAL DE PACOTES (o retrato do sistema: instaladas, explícitas,
    //    locais — a contagem que o dono lê) ─────────────────────────
    say("");
    {
        let q = colhe(&["pacman", "-Q"]).unwrap_or_default();
        let qe = colhe(&["pacman", "-Qe"]).unwrap_or_default();
        let qm = colhe(&["pacman", "-Qm"]).unwrap_or_default();
        if q.is_empty() {
            say("pacotes: pacman indisponível (rig de prova — nomeado)");
        } else {
            say(&format!(
                "pacotes: {} instalados · {} explícitos · {} locais/AUR",
                craft_dump_rs::conta_linhas(&q),
                craft_dump_rs::conta_linhas(&qe),
                craft_dump_rs::conta_linhas(&qm)
            ));
            // F11 (1.0-130) — O INVENTÁRIO LEVE (a auditoria de pacotes
            // lê o papel: os órfãos nomeados um a um — vazio = zero
            // resíduo — e os flatpaks da casa)
            let orfaos = colhe(&["pacman", "-Qdtq"]).unwrap_or_default();
            if orfaos.trim().is_empty() {
                say("pacotes órfãos (pacman -Qdtq): NENHUM (zero resíduo)");
            } else {
                say("pacotes órfãos (pacman -Qdtq — candidatas ao debloat):");
                for l in orfaos.lines().filter(|l| !l.trim().is_empty()) {
                    say(&format!("  {l}"));
                }
            }
            if let Some(f) = colhe(&["flatpak", "list", "--app", "--columns=application"]) {
                let n = craft_dump_rs::conta_linhas(&f);
                say(&format!("flatpaks (flatpak list --app): {n} app(s)"));
                for l in f.lines().filter(|l| !l.trim().is_empty()) {
                    say(&format!("  {l}"));
                }
            }
        }
    }
    // F28 (1.0-148) — 80 LINHAS (a ordem da missão: a dose
    // pós-reboot tem que ser LEGÍVEL no papel — 15 linhas enterravam a
    // execução do elite-post-upgrade no meio das outras transações; 80
    // cobre a dose inteira com o arranque do boot de antes)
    if let Ok(log_pacman) = std::fs::read_to_string("/var/log/pacman.log") {
        say("pacman (as 80 linhas recentes — a dose de antes e a de agora):");
        for linha in log_pacman.lines().rev().take(80).collect::<Vec<_>>() {
            say(&format!("  {linha}"));
        }
    }

    // ── E150 · O VEREDITO DE XML no papel CURTO (o menu.xml/rc.xml do
    //    dono: o juiz EMBUTIDO da casa julga DENTRO do binário; o labwc
    //    REJEITA o menu inteiro quando o XML quebra) ─────────
    say("");
    say("XML da sessão (rc.xml · menu.xml):");
    for f in ["rc.xml", "menu.xml"] {
        let caminho = std::path::PathBuf::from(&home_dono)
            .join(".config/labwc")
            .join(f);
        if !caminho.exists() {
            say(&format!("  {f}: AUSENTE (o skel entrega na próxima dose)"));
            continue;
        }
        // 1.0-103 — O JUIZ EMBUTIDO (a erradicação do python: o fallback
        // ElementTree morre; o craft_tools::audit julga DENTRO do binário —
        // zero subprocesso, o juiz viaja NO pacote)
        // F23 (1.0-143) — O SEGUNDO JUÍZ: A SEMÂNTICA DO labwc (a
        // evidência do dump-141: o papel dizia VÁLIDO com o labwc
        // acenando o banner vermelho — a ação de era que o Openbox
        // falava e o labwc NÃO fala passava pelo juiz de SINTAXE;
        // o veredito agora veste os DOIS e o VÁLIDO só nasce se o
        // labwc também fala o arquivo)
        match std::fs::read_to_string(&caminho) {
            Ok(texto) if craft_tools::audit::xml_bem_formado(&texto) => {
                let erros = craft_dump_rs::erros_semanticos_labwc(&texto);
                if erros.is_empty() {
                    say(&format!("  {f}: VÁLIDO (sintaxe E semântica labwc — o juiz embutido da casa)"));
                } else {
                    say(&format!(
                        "  {f}: SEMÂNTICA INVÁLIDA pro labwc — {} (a migração F29-a/F31 do elite-post-upgrade recolhe na próxima dose)",
                        erros.join(", ")
                    ));
                }
            }
            Ok(_) => {
                say(&format!("  {f}: INVÁLIDO — o heal E146 renova do mestre na próxima dose"));
            }
            Err(_) => {
                say(&format!("  {f}: ILEGÍVEL — o heal E146 renova do mestre na próxima dose"));
            }
        }
    }
    // F26 — O CRUZAMENTO ShowMenu × menu-id (a prova do dump-forense
    // 1.0-145: o W-Escape apontava para o elite-sessao que a reescrita F7
    // nunca definiu — a tecla morta que o 'VÁLIDO' de sintaxe nunca viu;
    // o juiz cruzado olha os DOIS arquivos JUNTOS, como o labwc)
    {
        let dir_labwc = std::path::PathBuf::from(&home_dono).join(".config/labwc");
        if let (Ok(rc_txt), Ok(menu_txt)) = (
            std::fs::read_to_string(dir_labwc.join("rc.xml")),
            std::fs::read_to_string(dir_labwc.join("menu.xml")),
        ) {
            let (total, reus) = craft_tools::audit::menus_cruzam(&menu_txt, &rc_txt);
            if reus.is_empty() {
                say(&format!("  cruzamento: {total} ShowMenu, TODOS com <menu id> definido (o teclado nunca aponta para o nada)"));
            } else {
                say(&format!("  cruzamento: RÉUS — {} (o heal renova o mestre na próxima dose)", reus.join(" · ")));
            }
        }
    }

    say("═ fim do papel — a sessão é o juiz, o papel é a testemunha ═");

    // ── 1.0-93 · O UPLOAD (termbin.com — PÚBLICO, avisado no topo) ──────
    if quer_upload {
        match sobe_termbin(&papel) {
            Ok(url) => {
                println!("upload: {url}");
            }
            Err(e) => {
                println!("upload: FALHOU ({e}) — o papel completo está acima, nada se perdeu");
                std::process::exit(1);
            }
        }
    }
}

/// O uid REAL do processo (procfs — a casa não simula identidade) +
/// o nome do dono quando o /etc/passwd fala.
fn uid_e_dono() -> (u32, Option<String>) {
    // 1.0-93 — O SUDO_UID VENCE: o dump sobe pelo pkexec (raiz); a
    // SESSÃO que interessa é a do DONO que pediu, não a do root
    if let Ok(sudo) = std::env::var("SUDO_UID") {
        if let Ok(uid) = sudo.trim().parse::<u32>() {
            let passwd = std::fs::read_to_string("/etc/passwd").unwrap_or_default();
            return (uid, craft_dump_rs::nome_do_uid(uid, &passwd));
        }
    }
    let uid = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        })
        .unwrap_or(1000);
    (uid, None)
}

fn processo_e_root() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u32>().ok())
        })
        == Some(0)
}

/// Colhe UM comando (stdout cru; None honesto em qualquer engasgo —
/// a ausência é nomeada, nunca inventada).
/// 1.0-110 T6 — O LC_ALL=C DA COLHEITA (a evidência do rig: sob
/// pt_BR.UTF-8 o `free -m` imprime `Mem.:` em vez de `Mem:` — o
/// parse_free_m devolvia None e o papel dizia "formato inesperado"
/// para um free PERFEITO; o C é o contrato do PARSE, o papel continua
/// na língua do dono).
fn colhe(argv: &[&str]) -> Option<String> {
    let out = std::process::Command::new(argv[0])
        .args(&argv[1..])
        .env("LC_ALL", "C")
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// F23 (1.0-143) — A COLHEITA NA SESSÃO GRÁFICA DO DONO (a cura da
/// falsa negativa do sudo: o pkexec LIMPA XDG_RUNTIME_DIR e
/// WAYLAND_DISPLAY — o wlr-randr de raiz nascia CEGO ('DP-1: tela
/// ausente' com o monitor aceso) e o wpctl/pactl ficavam mudos; a
/// sessão é resolvida DO CHÃO pelo `sessao_wayland_do_chao` e o
/// comando corre COMO O DONO pelo `runuser` com o runtime E o display
/// reconstruídos — o LC_ALL=C do parse viaja no MESMO env). Sem
/// sessão viva no chão: None honesto (o papel nomeia, nunca inventa);
/// já rodando COMO o dono, o ambiente vive e a colheita é a de sempre.
fn colhe_da_sessao(argv: &[&str]) -> Option<String> {
    let e_raiz = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|u| u.parse::<u32>().ok()))
        })
        .map(|u| u == 0)
        .unwrap_or(false);
    if !e_raiz {
        return colhe(argv); // o dono corre: o ambiente dele já vive
    }
    let passwd = std::fs::read_to_string("/etc/passwd").unwrap_or_default();
    let sudo_uid = std::env::var("SUDO_UID")
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok());
    let Some((uid, user, wl)) = craft_dump_rs::sessao_wayland_do_chao(sudo_uid, &passwd) else {
        return None; // sem sessão gráfica viva: a ausência é nomeada
    };
    let runtime = format!("/run/user/{uid}");
    let mut env = vec![
        format!("XDG_RUNTIME_DIR={runtime}"),
        format!("WAYLAND_DISPLAY={wl}"),
    ];
    // F35 (1.0-155) — O DISPLAY DO XWAYLAND (o xwininfo da seção das
    // janelas X11 fala com o servidor X embutido do labwc; sem o socket
    // em /tmp/.X11-unix o comando que precisa dele cai na ausência
    // nomeada — o papel nunca inventa janela)
    if let Some(d) = craft_dump_rs::display_no_dir(std::path::Path::new("/tmp/.X11-unix")) {
        env.push(format!("DISPLAY={d}"));
    }
    env.push("LC_ALL=C".to_string());
    let out = std::process::Command::new("runuser")
        .args(["-u", &user, "--", "env"])
        .args(&env)
        .args(argv)
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// 1.0-94 — a colheita COM O RUNTIME DO DONO (o pactl como raiz sem o
/// XDG_RUNTIME_DIR não vê o PipeWire de ninguém — o socket mora em
/// `/run/user/<uid>` do dono da sessão).
fn colhe_com_runtime(argv: &[&str], uid: u32) -> Option<String> {
    let out = std::process::Command::new(argv[0])
        .args(&argv[1..])
        .env("XDG_RUNTIME_DIR", format!("/run/user/{uid}"))
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// 1.0-122 F3 — a colheita NO BUS DA SESSÃO do dono (o gsettings fala
/// com o D-Bus do usuário logado: o XDG_RUNTIME_DIR aponta o runtime e
/// o DBUS_SESSION_BUS_ADDRESS aponta o socket — o gate é do chamador,
/// que só tenta com o bus VIVO no chão).
fn colhe_com_bus(argv: &[&str], uid: u32) -> Option<String> {
    let out = std::process::Command::new(argv[0])
        .args(&argv[1..])
        .env("XDG_RUNTIME_DIR", format!("/run/user/{uid}"))
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path=/run/user/{uid}/bus"),
        )
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// O uptime do sistema em segundos (/proc/uptime — a conta do CPU%).
fn uptime_segundos() -> f64 {
    std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse().ok()))
        .unwrap_or(0.0)
}

/// Sobe o papel no termbin.com via curl (stdin → URL curta na stdout;
/// o papel nunca toca o disco — nada de fóssil de perícia em /tmp).
fn sobe_termbin(papel: &str) -> Result<String, String> {
    use std::process::{Command, Stdio};
    let mut filho = Command::new("curl")
        .args(["--data-binary", "@-", "-s", "--max-time", "20", "https://termbin.com"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("o curl não nasceu: {e}"))?;
    if let Some(mut entrada) = filho.stdin.take() {
        entrada
            .write_all(papel.as_bytes())
            .map_err(|e| format!("o papel não coube no fio: {e}"))?;
    }
    let saida = filho
        .wait_with_output()
        .map_err(|e| format!("o curl morreu: {e}"))?;
    let url = String::from_utf8_lossy(&saida.stdout).trim().to_string();
    if url.starts_with("http") {
        Ok(url)
    } else {
        Err("o termbin não devolveu URL".into())
    }
}

// ═════════════════════════════════════════════════════════════════════════
// 1.0-95 · O MODO --full (E146/D) — O CONSOLIDADO LIMPO
// ═════════════════════════════════════════════════════════════════════════
// A FERIDA (o relato do dono): o dump ad-hoc do rig concatenava 28 arquivos
// .bak-*, o perfil do Brave INTEIRO e até wallpaper.png/avatar.png como
// "linhas" — 16.241 linhas de lixo que enterravam os logs reais antes da
// metade. A LEI daqui (item por item do pedido):
//   1. IGNORA ESTRITAMENTE *.bak*, *.old, dirs de navegador e binários;
//   2. COLETA SÓ as configs ativas (labwc + elite);
//   3. INTEIRO e sem truncar: git log -n 15 do repo (quando existe no
//      disco), processos da sessão (com os <defunct> NOMADOS — a coveira
//      E146/C é a cura, o papel é a prova), ~/.cache/elite/*.log COMPLETO,
//      journalctl system + user err..warning, veredito XML;
//   4. UM arquivo consolidado + UM .tar.gz (o tar da casa, sem dep).
/// A família que o papel do --full fotografa (processos da sessão).
const FAMILIA_FULL: &[&str] = &[
    "labwc",
    "elite-daemon",
    "craft-bar-rs",
    "craft-dock-rs",
    "swaync",
    "swaync-client",
    "waybar",
    "swayidle",
    "swaybg",
    "nwg-drawer",
    "swayosd",
    "swayosd-server",
    "udiskie",
    "pipewire",
    "wireplumber",
    "pipewire-pulse",
    "lxqt-policykit-agent",
    "craft-display",
    "craft-shot",
    "brave",
    "craft-portal-chooser",
];

/// As configs ativas que viajam no papel (whitelist — nada além entra).
const CONFIGS_ATIVAS: &[&str] = &[
    "labwc/rc.xml",
    "labwc/menu.xml",
    "labwc/autostart",
    "labwc/environment",
    "labwc/themerc-override",
    "elite/idle.conf",
    "elite/dock-pins",
    "elite/dock.css",
    "elite/bar.css",
    "elite/displays.conf",
];

fn modo_full() {
    let (uid, dono) = uid_e_dono();
    let home_dono = craft_dump_rs::home_do_uid(uid, &std::fs::read_to_string("/etc/passwd").unwrap_or_default())
        .or_else(|| std::env::var("HOME").ok())
        .unwrap_or_else(|| "/root".into());
    let mut p = String::new();
    let mut say = |l: &str| {
        p.push_str(l);
        p.push('\n');
    };

    say("═ ARCHCRAFT ELITE · craft-dump --full · o consolidado limpo (1.0-95/E146) ═");
    say(&format!("gerado: {}", agora_iso()));
    say(&format!("uid corrente: {} · sessão do dono: uid {uid} ({})", uid_corrente(), dono.as_deref().unwrap_or("?")));

    // ── 1. IDENTIDADE & VERSÃO ──────────────────────────────────────────
    say("");
    say("═ 1. IDENTIDADE & VERSÃO ═");
    say(&format!("kernel: {}", std::fs::read_to_string("/proc/version").unwrap_or_default().trim()));
    // E200 F2 — o censo veste a pilha nativa (o connman aposentou: iwd + networkd + resolved)
    // F33 — o launcher de era SAIU do censo com a morte dele (o seletor do
    // portal que o substitui é BINÁRIO DA CASA: o craft-portal-chooser
    // entra na família de processos de cima; o pacote do launcher não existe
    // mais para o censo dos REPOS perguntar)
    for pkg in ["elite-system", "labwc", "swaync", "pipewire", "wireplumber", "bluez", "iwd"] {
        if let Some(v) = colhe(&["pacman", "-Q", pkg]) {
            say(&format!("pacote: {}", v.trim()));
        }
    }
    say("uptime:");
    say(&format!("  {}", std::fs::read_to_string("/proc/uptime").unwrap_or_default().trim()));

    // o git do repo (rastreabilidade — quando o clone mora no disco)
    // F26 — a detecção de TRÊS camadas do v3 (o env ELITE_REPO, o
    // rev-parse do cwd e os caminhos padrão): o papel do --full nunca
    // mais perde o repo por ter corrido FORA do clone
    say("git do repo (git log -n 15 --oneline):");
    if let Some(cand) = repo_detectado(&home_dono) {
        if let Some(log) = colhe(&["git", "-C", &cand, "log", "-n", "15", "--oneline"]) {
            say(&format!("  repo: {cand}"));
            for l in log.lines() {
                say(&format!("  {l}"));
            }
        } else {
            say("  clone do repo AUSENTE no disco (a versão acima é do pacman — a fronteira honesta)");
        }
    } else {
        say("  clone do repo AUSENTE no disco (a versão acima é do pacman — a fronteira honesta)");
    }

    // ── 2. PROCESSOS DA SESSÃO (com os zumbis nomados) ──────────────────
    say("");
    say("═ 2. PROCESSOS DA SESSÃO (ps filtrado · <defunct> é réu nomeado) ═");
    let processos = processes_full();
    for (pid, ppid, st, comm, cmdline) in &processos {
        say(&format!(
            "  pid {pid:>6} · ppid {ppid:>6} · {comm}{}",
            if cmdline.is_empty() { String::new() } else { format!(" · {cmdline}") },
        ));
        if *st == 'Z' {
            say("    ↑ ZUMBI (a coveira E146/C da barra colhe os filhos: o binário novo não gera mais)");
        }
    }

    // ── 3. RUNTIME + 4. SOCKETS ─────────────────────────────────────────
    say("");
    say("═ 3. RUNTIME DA SESSÃO (/run/user/<uid>/elite) ═");
    let run = format!("/run/user/{uid}/elite");
    if let Ok(rd) = std::fs::read_dir(&run) {
        for e in rd.flatten() {
            let nome = e.file_name().to_string_lossy().to_string();
            match e.metadata() {
                Ok(m) => say(&format!("  {nome} · {} bytes", m.len())),
                Err(_) => say(&format!("  {nome} · (metadata indisponível)")),
            }
        }
    } else {
        say("  ausente (o daemon nunca abriu o tmpfs da sessão)");
    }
    say("");
    say("═ 4. SOCKETS ═");
    if let Some(ss) = colhe(&["ss", "-xlnp"]) {
        for l in ss.lines().filter(|l| l.contains("elite") || l.contains("wayland") || l.contains("bus.sock")) {
            say(&format!("  {l}"));
        }
    } else {
        say("  ss indisponível (a casa não inventa socket)");
    }

    // ── 5. CONFIGS ATIVAS (whitelist — .bak/old/binário JAMAIS) ────────
    say("");
    say("═ 5. CONFIGS ATIVAS (whitelist estrita: sem *.bak*, sem navegador) ═");
    let conf_base = std::path::Path::new(&home_dono).join(".config");
    for rel in CONFIGS_ATIVAS {
        let caminho = conf_base.join(rel);
        say(&format!(">>> {} <<<", caminho.display()));
        // binário não é papel: NUL = não-texto (a lei do filtro E146)
        if let Ok(bytes) = std::fs::read(&caminho) {
            if bytes.contains(&0u8) {
                say("  [ARQUIVO BINÁRIO — não viaja no papel (a lei do filtro E146)]");
                continue;
            }
            let txt = String::from_utf8_lossy(&bytes);
            for l in txt.lines() {
                say(&format!("  {l}"));
            }
        } else {
            say("  [AUSENTE]");
        }
    }

    // ── 6. LOGS RECENTES (~/.cache/elite — a janela de 120 linhas) ─────
    //    F11 (1.0-130) — O PAPEL É TEXTO PURO: o dump-129-profundo
    //    fotografou 1.600 linhas de IHDR/IDAT (avatar.png, wall-blur.png)
    //    no meio dos logs e 1.697 linhas do bars.log de DIAS de história
    //    enterrando os últimos minutos. A lei de agora: (a) o bloqueio
    //    estrito dos binários/locks (arquivo_de_papel) + a validação de
    //    texto (texto_valido) ANTES de despejar; (b) a JANELA RECENTE de
    //    120 linhas por .log (ultimas_linhas) — o consolidado nunca mais
    //    é truncado por um binário nem por um histórico gigante.
    say("");
    say("═ 6. LOGS RECENTES (~/.cache/elite — as últimas 120 linhas de cada .log · sem binários) ═");
    let cache = std::path::Path::new(&home_dono).join(".cache/elite");
    if let Ok(rd) = std::fs::read_dir(&cache) {
        let mut arquivos: Vec<_> = rd
            .flatten()
            .filter(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                craft_dump_rs::arquivo_de_papel(&n)
            })
            .collect();
        arquivos.sort_by_key(|e| e.file_name().to_string_lossy().to_string());
        for e in arquivos {
            let nome = e.file_name().to_string_lossy().to_string();
            let Ok(bytes) = std::fs::read(e.path()) else {
                continue;
            };
            if !craft_dump_rs::texto_valido(&bytes) {
                say(&format!(">>> {cache:?}/{nome} <<< [BINÁRIO/lock — não viaja no papel (F11)]"));
                say("");
                continue;
            }
            let txt = String::from_utf8_lossy(&bytes);
            let total = txt.lines().count();
            let eh_log = nome.to_ascii_lowercase().ends_with(".log");
            let linhas: Vec<&str> = if eh_log {
                craft_dump_rs::ultimas_linhas(&txt, craft_dump_rs::JANELA_LOG)
            } else {
                txt.lines().collect()
            };
            say(&format!(">>> {cache:?}/{nome} (linhas: {total} · no papel: {}) <<<", linhas.len()));
            for l in linhas {
                say(l);
            }
            say("");
        }
    } else {
        say("  ~/.cache/elite ausente");
    }

    // ── 6b. O INVENTÁRIO LEVE DE PACOTES (F11 — a auditoria futura
    //    lê o papel sem rodar um comando: explícitos, órfãos e flatpaks)
    say("");
    say("═ 6b. INVENTÁRIO DE PACOTES (pacman -Qqe · pacman -Qdtq · flatpak list --app) ═");
    for (rotulo, argv) in [
        ("explícitos (pacman -Qqe)", vec!["pacman", "-Qqe"]),
        ("órfãos (pacman -Qdtq — vazio = zero resíduo)", vec!["pacman", "-Qdtq"]),
        ("flatpaks (flatpak list --app --columns=application)", vec!["flatpak", "list", "--app", "--columns=application"]),
    ] {
        match colhe(&argv) {
            Some(out) => {
                say(&format!("── {rotulo} ──"));
                for l in out.lines().filter(|l| !l.trim().is_empty()) {
                    say(l);
                }
            }
            None => say(&format!("── {rotulo} ── [indisponível]")),
        }
    }

    // ── 7. JOURNAL (system + user) ──────────────────────────────────────
    say("═ 7. JOURNAL DO BOOT (err..warning · system + sessão do dono) ═");
    say("── journalctl -b -p err..warning --no-pager (system) ──");
    if let Some(j) = colhe(&["journalctl", "-b", "-p", "err..warning", "--no-pager"]) {
        for l in j.lines() {
            say(l);
        }
    } else {
        say("  [journalctl indisponível]");
    }
    say(&format!("── journalctl _UID={uid} -b -p err..warning --no-pager (sessão do dono) ──"));
    if let Some(j) = colhe(&["journalctl", &format!("_UID={uid}"), "-b", "-p", "err..warning", "--no-pager"]) {
        for l in j.lines() {
            say(l);
        }
    } else {
        say("  [journalctl indisponível]");
    }

    // ── 8. VEREDITO DE XML (o juiz embutido da casa — a prova do heal) ─
    say("");
    say("═ 8. VEREDITO DE XML (rc.xml · menu.xml) ═");
    for f in ["rc.xml", "menu.xml"] {
        let caminho = conf_base.join("labwc").join(f);
        say(&format!("── {caminho:?} ──"));
        if !caminho.exists() {
            say("  [AUSENTE]");
            continue;
        }
        // 1.0-103 — O JUIZ EMBUTIDO (o mesmo da sessão: zero subprocesso,
        // o python ET aposenta com a erradicação da dose)
        // F23 (1.0-143) — o MESMO segundo juiz da sessão (a semântica
        // do labwc: o rc de era passa na SINTAXE e o labwc recusa —
        // aqui o consolidado também fala a verdade DO COMPOSITOR)
        match std::fs::read_to_string(&caminho) {
            Ok(texto) if craft_tools::audit::xml_bem_formado(&texto) => {
                let erros = craft_dump_rs::erros_semanticos_labwc(&texto);
                if erros.is_empty() {
                    say("  VÁLIDO (sintaxe E semântica labwc — sem erros)");
                } else {
                    say(&format!(
                        "  SEMÂNTICA INVÁLIDA pro labwc — {} (a migração F29-a/F31 recolhe na próxima dose)",
                        erros.join(", ")
                    ));
                }
            }
            Ok(_) => {
                say("  INVÁLIDO — o heal E146 renova do mestre na próxima dose");
            }
            Err(_) => {
                say("  [ILEGÍVEL — o heal E146 renova do mestre na próxima dose]");
            }
        }
    }
    // F26 — O CRUZAMENTO ShowMenu × menu-id no consolidado (a tecla morta
    // que o 'VÁLIDO' de sintaxe nunca viu — os DOIS arquivos JUNTOS)
    if let (Ok(rc_txt), Ok(menu_txt)) = (
        std::fs::read_to_string(conf_base.join("labwc/rc.xml")),
        std::fs::read_to_string(conf_base.join("labwc/menu.xml")),
    ) {
        let (total, reus) = craft_tools::audit::menus_cruzam(&menu_txt, &rc_txt);
        if reus.is_empty() {
            say(&format!("  cruzamento ShowMenu × menu-id: {total} refs, TODAS com <menu id> definido (CLEAN)"));
        } else {
            say("  cruzamento ShowMenu × menu-id: RÉUS (o heal renova o mestre na próxima dose)");
            for r in &reus {
                say(&format!("    ✖ {r}"));
            }
        }
    }

    // ── 8b. GRUB, BOOT E KERNEL (F12 — a lacuna do dump-130: a perícia
    //    ad-hoc do dono morria no `head /boot/grub/grub.cfg` — Permissão
    //    negada — e o relatório que ele lia cortava na Seção 6. O
    //    consolidado da casa nasce com ESTA seção: tudo o que é legível
    //    sem root (cmdline, /etc/default/grub, o castelo do tema, o
    //    modules-load e o sysctl da casa) entra; o grub.cfg é root-only e
    //    é NOMEADO como tal (nunca um erro calado) — com root ele entra
    //    inteiro.
    say("");
    say("═ 8b. GRUB, BOOT E KERNEL ═");
    say("── /proc/cmdline ──");
    say(std::fs::read_to_string("/proc/cmdline").unwrap_or_default().trim());
    for (rotulo, caminho) in [
        ("/etc/default/grub", "/etc/default/grub"),
        ("/etc/modules-load.d/elite-bbr.conf", "/etc/modules-load.d/elite-bbr.conf"),
        ("/etc/sysctl.d/99-elite-performance.conf", "/etc/sysctl.d/99-elite-performance.conf"),
        // F16 — o mestre do gaming no papel (max_map_count + userns_clone:
        // o rig de jogo se denuncia quando a dose não veste)
        ("/etc/sysctl.d/99-elite-gaming.conf", "/etc/sysctl.d/99-elite-gaming.conf"),
        ("/etc/mkinitcpio.conf (HOOKS)", "/etc/mkinitcpio.conf"),
    ] {
        say(&format!("── {rotulo} ──"));
        match std::fs::read_to_string(caminho) {
            Ok(t) if caminho == "/etc/mkinitcpio.conf" => {
                for l in t.lines().filter(|l| l.starts_with("HOOKS=") || l.starts_with("MODULES=")) {
                    say(l);
                }
            }
            Ok(t) => {
                for l in t.lines() {
                    say(l);
                }
            }
            Err(_) => say("  [AUSENTE ou ilegível]"),
        }
    }
    // F28 (1.0-148) — OS CASTELOS DE TEMAS LISTADOS (a ordem da missão:
    // a restauração do tema PADRÃO do Archcraft precisa ser PERICIÁVEL —
    // quem mora em /boot/grub/themes/ e /usr/share/grub/themes/ entra no
    // papel: o tema elite de era é o fóssil que a F28-c ceifa, o
    // archcraft é o padrão que veste; GRUB_THEME morto vira réu legível)
    for base in ["/boot/grub/themes", "/usr/share/grub/themes"] {
        say(&format!("── {base}/ (os castelos de tema no disco) ──"));
        match std::fs::read_dir(base) {
            Ok(entries) => {
                let mut nomes: Vec<String> = entries
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect();
                nomes.sort();
                if nomes.is_empty() {
                    say("  [vazio]");
                }
                for n in &nomes {
                    let castelo = format!("{base}/{n}");
                    let n_arquivos = std::fs::read_dir(&castelo)
                        .map(|d| d.flatten().count())
                        .unwrap_or(0);
                    say(&format!("  {n}/ ({n_arquivos} arquivo(s))"));
                }
            }
            Err(_) => say("  [AUSENTE ou ilegível]"),
        }
    }
    say("── /var/log/pacman.log (as 80 linhas recentes — o elite-post-upgrade de antes e o de agora) ──");
    if let Ok(t) = std::fs::read_to_string("/var/log/pacman.log") {
        for linha in t.lines().rev().take(80).collect::<Vec<_>>() {
            say(&format!("  {linha}"));
        }
    } else {
        say("  [AUSENTE ou ilegível]");
    }
    say("── /boot/grub/grub.cfg (menuentries) ──");
    match std::fs::read_to_string("/boot/grub/grub.cfg") {
        Ok(t) => {
            for l in t.lines().filter(|l| l.trim_start().starts_with("menuentry ") || l.contains("linux")) {
                say(l);
            }
        }
        Err(_) => say("  [ROOT-ONLY — Permissão negada: rode `pkexec craft-dump --full` para o grub.cfg entrar inteiro; o resto do consolidado segue completo]"),
    }
    say("── o kernel vivo ──");
    say(&format!("  {}", std::fs::read_to_string("/proc/version").unwrap_or_default().trim()));
    for m in ["tcp_bbr", "ntsync", "zram"] {
        let vivo = std::path::Path::new(&format!("/sys/module/{m}")).exists();
        say(&format!("  módulo {m}: {}", if vivo { "vivo" } else { "ausente" }));
    }

    // ── 9. DISPLAY / ÁUDIO / BLUETOOTH / REDE ───────────────────────────
    say("");
    say("═ 9. DISPLAY, ÁUDIO, BLUETOOTH & REDE ═");
    // F23 (1.0-143) — o wlr-randr e o áudio NA SESSÃO DO DONO (o
    // runuser do chão — a falsa negativa do sudo morre no --full)
    if let Some(r) = colhe_da_sessao(&["wlr-randr"]) {
        for l in r.lines() {
            say(l);
        }
    } else {
        say("  [wlr-randr indisponível na sessão do dono]");
    }
    say("");
    // F23 — o wpctl status NATIVO com a queda honesta pro pactl
    if let Some(w) = colhe_da_sessao(&["wpctl", "status"]) {
        for l in w.lines().take(20) {
            say(l);
        }
    } else if let Some(a) = colhe_da_sessao(&["pactl", "info"]) {
        for l in a.lines() {
            say(l);
        }
    }
    if let Some(s) = colhe_com_runtime(&["pactl", "list", "short", "sinks"], uid) {
        for l in s.lines() {
            say(l);
        }
    }
    say("");
    if let Some(b) = colhe(&["bluetoothctl", "show"]) {
        for l in b.lines() {
            say(l);
        }
    }
    // v170.6 — A TELEMETRIA DO GAMEPAD (a desconexão do Pro Controller
    // que não reconecta sem parear: os PAREADOS com o estado de cada um
    // — Paired/Trusted/Connected — e o journal do bluetoothd DA SESSÃO,
    // onde a queda e a recusa de reconexão falam; teto de linhas, o
    // papel da dose não estoura)
    say("");
    if let Some(p) = colhe(&["bluetoothctl", "devices", "Paired"]) {
        say("── bluetooth: os pareados (a cerca do gamepad veste aqui) ──");
        for l in p.lines().take(12) {
            say(&format!("  {l}"));
            // o info CURTO de cada pareado (Paired/Trusted/Connected)
            if let Some(mac) = l.split_whitespace().nth(1) {
                if let Some(info) = colhe(&["bluetoothctl", "info", mac]) {
                    for il in info
                        .lines()
                        .filter(|x| {
                            let t = x.trim();
                            t.starts_with("Name:")
                                || t.starts_with("Paired:")
                                || t.starts_with("Trusted:")
                                || t.starts_with("Connected:")
                        })
                        .take(4)
                    {
                        say(&format!("      {il}"));
                    }
                }
            }
        }
    }
    if let Some(j) = colhe(&["journalctl", "-b", "-u", "bluetooth", "--no-pager"]) {
        say("── bluetooth: o journal da sessão (a queda e a reconexão falam) ──");
        let linhas: Vec<&str> = j.lines().filter(|l| !l.trim().is_empty()).collect();
        let inicio = linhas.len().saturating_sub(30);
        for l in &linhas[inicio..] {
            say(&format!("  {l}"));
        }
    }
    say("");
    // E195 T2 → E200 F2 — o censo de rede fala a LÍNGUA da pilha nativa
    // (o nmcli morreu com o NetworkManager, o connmanctl morreu com o
    // ConnMan — a telemetria veste o iwctl do iwd e o networkctl do
    // systemd-networkd: os donos novos do link)
    if let Some(n) = colhe(&["networkctl", "status"]) {
        for l in n.lines() {
            say(l);
        }
    }
    if let Some(n) = colhe(&["iwctl", "station", "list"]) {
        for l in n.lines() {
            say(l);
        }
    }

    say("═ fim do consolidado — a sessão é o juiz, o papel é a testemunha ═");

    // ── O ARQUIVO ÚNICO + O TAR.GZ ──────────────────────────────────────
    let stamp = stamp_agora();
    let txt = format!("/tmp/elite-dump-full-{stamp}.txt");
    let tgz = format!("/tmp/elite-dump-full-{stamp}.tar.gz");
    if std::fs::write(&txt, &p).is_err() {
        println!("dump: FALHOU ao gravar {txt} (o consolidado completo segue no stdout)");
        print!("{p}");
        std::process::exit(1);
    }
    // o empacote é o tar da casa (gzip nativo do runner — zero dep nova)
    let ok = std::process::Command::new("tar")
        .args(["-czf", &tgz, "-C", "/tmp", &format!("elite-dump-full-{stamp}.txt")])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    // o dono lê o próprio papel (o pkexec roda como root — o chown devolve)
    if let Some(d) = &dono {
        let _ = colhe(&["chown", &format!("{d}:{d}"), &txt]);
        if ok {
            let _ = colhe(&["chown", &format!("{d}:{d}"), &tgz]);
        }
    }
    println!("dump --full: {txt}");
    if ok {
        println!("dump --full: {tgz} (o consolidado ÚNICO — sem .bak, sem navegador)");
    } else {
        println!("dump --full: o tar falhou — o .txt acima é o consolidado completo");
    }
}

/// A hora local em ISO-ish (sem dep: os dígitos de /etc/localtime via `date`).
fn agora_iso() -> String {
    colhe(&["date", "+%Y-%m-%dT%H:%M:%S%:z"]).unwrap_or_else(|| "sem date no PATH".into()).trim().to_string()
}

fn stamp_agora() -> String {
    colhe(&["date", "+%Y%m%d-%H%M%S"])
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "sem-data".into())
}

fn uid_corrente() -> u32 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        })
        .unwrap_or(0)
}

/// A tabela de processos da sessão (pid, ppid, state, comm, cmdline) —
/// a família + os zumbis pendurados nela (o ps aux filtrado da casa).
fn processes_full() -> Vec<(u32, u32, char, String, String)> {
    let mut v = Vec::new();
    let Ok(rd) = std::fs::read_dir("/proc") else {
        return v;
    };
    for e in rd.flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
            continue;
        };
        // comm está entre parênteses (o parser honesto: o ÚLTIMO par)
        let Some(abre) = stat.rfind('(') else { continue };
        let Some(fecha) = stat[abre..].find(')') else { continue };
        let comm = stat[abre + 1..abre + fecha].to_string();
        let resto = &stat[abre + fecha + 2..];
        let mut campos = resto.split_whitespace();
        let state = campos.next().unwrap_or("?").chars().next().unwrap_or('?');
        let ppid = campos.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let familia = FAMILIA_FULL.contains(&comm.as_str());
        let zumbi = state == 'Z';
        if familia || zumbi {
            let cmdline = std::fs::read_to_string(format!("/proc/{pid}/cmdline"))
                .map(|c| c.replace('\0', " ").trim().to_string())
                .unwrap_or_default();
            let comm_exib = if zumbi { format!("[{comm}] <defunct>") } else { comm };
            v.push((pid, ppid, state, comm_exib, cmdline));
        }
    }
    v.sort_by_key(|(pid, _, _, _, _)| *pid);
    v
}

// ═════════════════════════════════════════════════════════════════════════
// F26 (1.0-146) · craft-dump v3 — O MODO --forense (a evolução da dose:
// o dump de auditoria COMPLETO passa a ser DA CASA — as seções que a
// perícia ad-hoc de era montava à mão, com as TRÊS curas da diretriz:
// o repo DETECTADO em três camadas (a seção da árvore nunca sai vazia),
// o arquivo INTEIRO (zero truncamento por desenho — o elite-dose de
// 1784 linhas viaja completo, binário é nomeado e pulado) e a seção
// NOVA de Filesystem & Snapshots)
// ═════════════════════════════════════════════════════════════════════════

/// F26 — O REPO DETECTADO em três camadas: o env `ELITE_REPO` (o dono
/// aponta o clone), o `git rev-parse --show-toplevel` do cwd (o repo em
/// QUALQUER profundidade acima de onde o dump correu — a cura do "rode
/// fora do repo e a seção [4] nasce vazia") e os caminhos padrão do
/// projeto. None = nomeado com a dica honesta no papel.
fn repo_detectado(home: &str) -> Option<String> {
    if let Ok(r) = std::env::var("ELITE_REPO") {
        let r = r.trim().to_string();
        if !r.is_empty() && std::path::Path::new(&r).join(".git").exists() {
            return Some(r);
        }
    }
    if let Some(top) = colhe(&["git", "rev-parse", "--show-toplevel"]) {
        let top = top.trim().to_string();
        if !top.is_empty() {
            return Some(top);
        }
    }
    // 1.0-148 CI — a cura do réu único da fase 30: o clippy -D warnings
    // nomeou o manual_find de era (o for que só devolve o primeiro
    // candidato vivo) — o Iterator::find do lab veste a mesma ordem,
    // a mesma semântica, zero pedidos novos.
    [
        format!("{home}/archcraft-elite"),
        format!("{home}/.local/src/archcraft-elite"),
        format!("{home}/src/archcraft-elite"),
        "/root/archcraft-elite".to_string(),
        "/srv/archcraft-elite".to_string(),
        "/work/archcraft-elite".to_string(),
    ]
    .into_iter()
    .find(|cand| std::path::Path::new(cand).join(".git").exists())
}

/// despeja UM arquivo no papel forense: INTEIRO quando é texto (a lei
/// v3 — ZERO truncamento; o fóssil de era cortava o elite-dose no meio),
/// nomeado e pulado quando é binário (a lei do papel é texto).
fn forense_arquivo(say: &mut dyn FnMut(&str), caminho: &std::path::Path) {
    say(&format!("=== FILE: {} ===", caminho.display()));
    say("========================================================================");
    let Ok(bytes) = std::fs::read(caminho) else {
        say("  [AUSENTE/ILEGÍVEL]");
        say("");
        return;
    };
    if !craft_dump_rs::texto_valido(&bytes) {
        say(&format!(
            "=== [BINARY SKIPPED]: {} ({} bytes — a lei do papel é texto) ===",
            caminho.display(),
            bytes.len()
        ));
        say("");
        return;
    }
    let txt = String::from_utf8_lossy(&bytes);
    for l in txt.lines() {
        say(l);
    }
    say("");
}

/// a lista ORDENADA e deduplicada de arquivos da casa nos territórios de
/// sistema (a seção [5]: drop-ins, regras, units, network, sleep…).
fn forense_territorios(say: &mut dyn FnMut(&str)) {
    let padroes = [
        "*elite*", "*ntsync*", "scx*", "*coolercontrol*",
        "10-wired*", "10-wireless*", "20-wlan*", "20-ethernet*", "20-wwan*",
        "zram-generator*", "gamemode.ini",
    ];
    let territorios = [
        "/etc/sysctl.d", "/etc/udev/rules.d", "/usr/lib/udev/rules.d",
        "/etc/systemd/system", "/etc/systemd/network", "/etc/systemd/sleep.conf.d",
        "/etc/modules-load.d", "/etc/modprobe.d", "/etc/polkit-1/rules.d",
        "/etc/sddm.conf.d", "/etc/profile.d", "/usr/lib/systemd/user",
        "/usr/lib/systemd/system-sleep",
    ];
    let mut achados: Vec<String> = Vec::new();
    for dir in territorios {
        // o find casa CADA padrão no território (maxdepth 3: o .wants/
        // do systemd tem os symlinks — o -type f colhe o ARQUIVO de
        // verdade, nunca o link duas vezes)
        let mut argv: Vec<&str> = vec!["find", dir, "-maxdepth", "3", "-type", "f", "("];
        for (i, p) in padroes.iter().enumerate() {
            if i > 0 {
                argv.push("-o");
            }
            argv.push("-name");
            argv.push(p);
        }
        argv.push(")");
        if let Some(out) = colhe(&argv) {
            for l in out.lines() {
                let l = l.trim();
                if !l.is_empty() && !achados.contains(&l.to_string()) {
                    achados.push(l.to_string());
                }
            }
        }
    }
    // o iwd da casa (main.conf não carrega nome de elite — caminho certo)
    if std::path::Path::new("/etc/iwd/main.conf").is_file() {
        achados.push("/etc/iwd/main.conf".into());
    }
    achados.sort();
    if achados.is_empty() {
        say("  (nenhum drop-in/regra da casa no chão — rig sem a dose vestida)");
        say("");
        return;
    }
    for a in &achados {
        forense_arquivo(say, std::path::Path::new(a));
    }
    // v170.5 — O JUÍZO DO $ CRU NO RUN (a perícia do dump 1.0-170.4: o
    // systemd-udevd 262 recusou a regra INTEIRA — `char 63: invalid
    // substitution type` — porque o $h do loop sh vivia cru no valor;
    // o analisador da casa varre cada regra coletada e nomeia o réu com
    // a MESMA coluna que o journal fala — limpo = silêncio honesto)
    let mut suspeitas = 0usize;
    for a in &achados {
        if !a.ends_with(".rules") {
            continue;
        }
        let Ok(txt) = std::fs::read_to_string(a) else { continue };
        for (linha, col, tok) in craft_dump_rs::run_dolar_suspeito(&txt) {
            suspeitas += 1;
            say(&format!(
                "=== RUN DOLAR CRU: {a}:{linha} col {col} no valor — '{tok}' não é fuga ($$) nem substituição do udev (o udevd de hoje RECUSA a regra inteira: char {col}: invalid substitution type) ==="
            ));
        }
    }
    if suspeitas == 0 {
        say("=== RUN DOLAR: nenhuma regra com $ cru no valor (as fugas $$ e as substituições conhecidas são a lei) ===");
    }
    say("");
}

fn modo_forense() {
    let (uid, dono) = uid_e_dono();
    let home_dono = craft_dump_rs::home_do_uid(uid, &std::fs::read_to_string("/etc/passwd").unwrap_or_default())
        .or_else(|| std::env::var("HOME").ok())
        .unwrap_or_else(|| "/root".into());
    let mut p = String::new();
    let mut say = |l: &str| {
        p.push_str(l);
        p.push('\n');
    };

    // ── O CABEÇALHO (o repo nomeado: detectado ou a dica honesta) ──────
    let repo = repo_detectado(&home_dono);
    say("========================================================================");
    say("ARCHCRAFT ELITE — FULL FORENSIC & SOURCE CODE AUDIT DUMP (craft-dump v3 · F26)");
    say(&format!(
        "DATA: {} | REPO DETECTADO: {}",
        agora_iso(),
        repo.as_deref().unwrap_or("NAO_ENCONTRADO (rode dentro do clone, exporte ELITE_REPO=caminho ou guarde-o em ~/archcraft-elite)")
    ));
    say("========================================================================");

    // ── [1] O PAPEL NATIVO (o retrato v2 inteiro — o mesmo binário) ────
    say("");
    say("### [1] CRAFT-DUMP NATIVO ###");
    if let Ok(exe) = std::env::current_exe() {
        let exe = exe.to_string_lossy().to_string();
        if let Some(papel) = colhe(&[&exe]) {
            for l in papel.lines() {
                say(l);
            }
        } else {
            say("  [o papel nativo recusou correr — rode `craft-dump` à mão]");
        }
    }

    // ── [2] HARDWARE, KERNEL, GPU, VULKAN & MESA ───────────────────────
    say("");
    say("### [2] HARDWARE, KERNEL, GPU, VULKAN & MESA ###");
    for (rotulo, argv) in [
        ("uname -a", vec!["uname", "-a"]),
        ("lscpu", vec!["lscpu"]),
        ("free -m", vec!["free", "-m"]),
        ("swapon --show --bytes", vec!["swapon", "--show", "--bytes"]),
        ("zramctl", vec!["zramctl"]),
        ("vulkaninfo --summary", vec!["vulkaninfo", "--summary"]),
    ] {
        say(&format!("── {rotulo} ──"));
        match colhe(&argv) {
            Some(out) => {
                for l in out.lines() {
                    say(l);
                }
            }
            None => say("  [indisponível]"),
        }
        say("");
    }
    // o sysfs da GPU (cada card da casa: o perfil vivo, a VRAM, o duty)
    if let Ok(rd) = std::fs::read_dir("/sys/class/drm") {
        let mut cards: Vec<String> = rd
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.starts_with("card") && !n.contains('-'))
            .collect();
        cards.sort();
        for c in &cards {
            let base = format!("/sys/class/drm/{c}/device");
            say(&format!("--- /sys/class/drm/{c}/device ---"));
            for attr in [
                "power_dpm_force_performance_level",
                "mem_info_vram_total",
                "mem_info_vram_used",
                "gpu_busy_percent",
            ] {
                if let Ok(v) = std::fs::read_to_string(format!("{base}/{attr}")) {
                    say(&format!("/{attr}:{}", v.trim_end()));
                }
            }
        }
        say("");
    }

    // ── [3] PROCESSOS, SYSTEMD, REDE, AUDIO & ERROS ────────────────────
    say("### [3] PROCESSOS (TOP RSS), SYSTEMD, REDE, AUDIO & ERROS ###");
    for (rotulo, argv) in [
        ("ps aux --sort=-rss (top 40)", vec!["/usr/bin/ps", "aux", "--sort=-rss"]),
        ("systemctl --user list-units --type=service", vec!["systemctl", "--user", "list-units", "--type=service", "--no-pager"]),
        ("systemctl list-units --failed (o sistema)", vec!["systemctl", "list-units", "--failed", "--no-pager"]),
        ("journalctl -p err -b -n 30 (as últimas 30 do boot)", vec!["journalctl", "-p", "err", "-b", "-n", "30", "--no-pager"]),
        ("networkctl (o mapa dos links)", vec!["networkctl"]),
        ("networkctl status (todos os links)", vec!["networkctl", "status"]),
        ("wpctl status", vec!["wpctl", "status"]),
        // v170.5 — O CGROUP DO DAEMON NOMEADO (a perícia: TasksCurrent=72
        // com KillMode=process — threads do daemon ou filhos vivos? o
        // cgls fala o CHÃO: cada processo/fio do cgroup, um por linha)
        ("systemd-cgls --user-unit=elite-daemon.service (as threads e filhos reais do cgroup)", vec!["systemd-cgls", "--user-unit=elite-daemon.service", "--no-pager"]),
        ("ps -eLf do daemon (os fios um a um)", vec!["sh", "-c", "/usr/bin/ps -eLf | grep -E 'elite-daemon|PID|COMMAND' | head -80"]),
        ("gsettings get-recursively org.gnome.desktop.interface", vec!["gsettings", "get-recursively", "org.gnome.desktop.interface"]),
    ] {
        say(&format!("── {rotulo} ──"));
        match colhe(&argv) {
            Some(out) => {
                let linhas: Vec<&str> = out.lines().collect();
                if linhas.len() > 60 {
                    for l in &linhas[..60] {
                        say(l);
                    }
                    say(&format!("  … (janela de 60 linhas de {} — comando vivo, o inteiro mora no rig)", linhas.len()));
                } else {
                    for l in linhas {
                        say(l);
                    }
                }
            }
            None => say("  [indisponível]"),
        }
        say("");
    }

    // ── [4] A ÁRVORE COMPLETA DO REPOSITORIO (nunca mais vazia) ───────
    say("### [4] ARVORE COMPLETA DO REPOSITORIO ###");
    match &repo {
        Some(r) => {
            say(&format!("repo: {r}"));
            if let Some(files) = colhe(&["git", "-C", r, "ls-files"]) {
                let n = files.lines().filter(|l| !l.trim().is_empty()).count();
                say(&format!("── git ls-files ({n} arquivos rastreados) ──"));
                for l in files.lines() {
                    say(l);
                }
            }
            if let Some(log) = colhe(&["git", "-C", r, "log", "-n", "15", "--oneline"]) {
                say("── git log -n 15 --oneline ──");
                for l in log.lines() {
                    say(l);
                }
            }
            if let Some(st) = colhe(&["git", "-C", r, "status", "--short"]) {
                say("── git status --short (a árvore viva vs HEAD) ──");
                for l in st.lines() {
                    say(l);
                }
                if st.trim().is_empty() {
                    say("  (árvore limpa)");
                }
            }
        }
        None => {
            say("  NAO_ENCONTRADO — a árvore não viaja neste papel (a dica do");
            say("  cabeçalho cura: rode dentro do clone, exporte ELITE_REPO ou");
            say("  guarde o clone em ~/archcraft-elite)");
        }
    }
    say("");

    // ── [5] DROP-INS DE SISTEMA & REGRAS ───────────────────────────────
    say("### [5] DROP-INS DE SISTEMA & REGRAS ###");
    forense_territorios(&mut say);

    // ── [6] CONFIGS DE SESSÃO (labwc + gtk + elite; .bak é PROVA) ──────
    say("### [6] CONFIGS DE SESSAO (LABWC, GTK, ELITE) ###");
    for base in ["labwc", "gtk-3.0", "gtk-4.0", "elite"] {
        let dir = std::path::Path::new(&home_dono).join(".config").join(base);
        say(&format!("── ~/.config/{base} ──"));
        if let Ok(rd) = std::fs::read_dir(&dir) {
            let mut nomes: Vec<String> = rd
                .flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            nomes.sort();
            if nomes.is_empty() {
                say("  (vazio)");
            }
            for n in &nomes {
                // o .bak-* ENTRA: resíduo de renovação é EVIDÊNCIA forense
                forense_arquivo(&mut say, &dir.join(n));
            }
        } else {
            say("  [AUSENTE]");
        }
        say("");
    }

    // ── [7] BINÁRIOS/SCRIPTS DE /usr/local/bin (INTEIROS — lei v3) ─────
    // v170.5 — O CAMINHO CERTO DO SLEEP-REPORT (a perícia: o arquivo
    // NUNCA morou em /usr/local/bin — ele é hook de systemd-sleep, o
    // chão dele é /usr/lib/systemd/system-sleep/, já coletado pela
    // seção dos territórios; a nota nomeada mata o caminho errado)
    say("### [7] BINARIOS/SCRIPTS NATIVOS EM /usr/local/bin (o elite-sleep-report NÃO mora aqui — é /usr/lib/systemd/system-sleep/) ###");
    if let Ok(rd) = std::fs::read_dir("/usr/local/bin") {
        let mut nomes: Vec<String> = rd
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        nomes.sort();
        say(&format!("── {} arquivo(s) no diretório ──", nomes.len()));
        for n in &nomes {
            forense_arquivo(&mut say, &std::path::Path::new("/usr/local/bin").join(n));
        }
    } else {
        say("  [/usr/local/bin ausente]");
    }
    say("");

    // ── [8] O CÓDIGO-FONTE COMPLETO (linha a linha, sem truncar) ──────
    say("### [8] CODIGO-FONTE COMPLETO DO REPOSITORIO (LINHA A LINHA) ###");
    match &repo {
        Some(r) => {
            if let Some(files) = colhe(&["git", "-C", r, "ls-files"]) {
                let lista: Vec<&str> = files.lines().filter(|l| !l.trim().is_empty()).collect();
                say(&format!("── {} arquivo(s) rastreados, texto INTEIRO (binário nomeado e pulado) ──", lista.len()));
                for f in &lista {
                    forense_arquivo(&mut say, &std::path::Path::new(r).join(f));
                }
            }
        }
        None => {
            say("  NAO_ENCONTRADO — o código-fonte não viaja neste papel (a dica");
            say("  do cabeçalho cura a detecção)");
        }
    }
    say("");

    // ── [9] FILESYSTEM & SNAPSHOTS (a seção NOVA da diretriz F26) ─────
    say("### [9] FILESYSTEM & SNAPSHOTS ###");
    // v157 (E45) — A SEÇÃO É LEI DO BTRFS: em ext4/xfs a pilha de snapshot
    // NÃO veste (o install-stage ceifa grub-btrfs/snap-pac, as units nascem
    // desligadas e a entrada do menu morre — o Calamares inteligente) — a
    // seção dorme com UMA linha honesta, zero comando morto no papel
    let raiz_fs = colhe(&["findmnt", "-no", "FSTYPE", "/"])
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    if raiz_fs != "btrfs" {
        say(&format!(
            "  [raiz em {} — os snapshots são lei do btrfs: a pilha não veste aqui e a seção dorme]",
            if raiz_fs.is_empty() { "?" } else { &raiz_fs }
        ));
        say("");
    } else {
        for (rotulo, argv) in [
            ("findmnt -no FSTYPE,OPTIONS /", vec!["findmnt", "-no", "FSTYPE,OPTIONS", "/"]),
            ("findmnt -l -t btrfs (as montagens btrfs vivas)", vec!["findmnt", "-l", "-t", "btrfs"]),
            ("btrfs subvolume list / (pede root — sem ele, nomeado)", vec!["btrfs", "subvolume", "list", "/"]),
            ("snapper list (o motor dos snapshots)", vec!["snapper", "list"]),
            ("systemctl list-timers 'snapper*'", vec!["systemctl", "list-timers", "snapper*", "--no-pager"]),
        ] {
            say(&format!("── {rotulo} ──"));
            match colhe(&argv) {
                Some(out) => {
                    for l in out.lines() {
                        say(l);
                    }
                }
                None => say("  [indisponível no contexto (root? snapper?) — nomeado, nunca inventado]"),
            }
            say("");
        }
        // os últimos snapshots no chão (/.snapshots — o subvolume do snapper)
        say("── /.snapshots (os 12 mais recentes) ──");
        if let Ok(rd) = std::fs::read_dir("/.snapshots") {
            let mut ids: Vec<String> = rd
                .flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| n.parse::<u32>().is_ok())
                .collect();
            ids.sort_by_key(|n| std::cmp::Reverse(n.parse::<u32>().unwrap_or(0)));
            if ids.is_empty() {
                say("  (vazio — nenhum snapshot no chão)");
            }
            for i in ids.iter().take(12) {
                // a descrição do snapshot é prova: o XML info.xml carrega o
                // carimbo e a descrição (pre/post pacman dos hooks snap-pac)
                let desc = std::fs::read_to_string(format!("/.snapshots/{i}/info.xml"))
                    .ok()
                    .and_then(|x| {
                        x.lines()
                            .find(|l| l.contains("<description>"))
                            .map(|l| l.trim().to_string())
                    })
                    .unwrap_or_else(|| "(sem info.xml)".into());
                say(&format!("  /{i}: {desc}"));
            }
        } else {
            say("  [/.snapshots ausente — raiz sem o par do snapper]");
        }
        say("");
        // os hooks snap-pac no chão (o par pré/pós-pacman) + as unidades
        say("── os hooks snap-pac no chão (/usr/share/libalpm/hooks) ──");
        if let Ok(rd) = std::fs::read_dir("/usr/share/libalpm/hooks") {
            let mut hooks: Vec<String> = rd
                .flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| n.contains("snap-pac"))
                .collect();
            hooks.sort();
            if hooks.is_empty() {
                say("  (nenhum hook snap-pac — o pacote não vestiu)");
            }
            for h in &hooks {
                say(&format!("  {h}"));
            }
        } else {
            say("  [/usr/share/libalpm/hooks ausente]");
        }
        say("");
        say("── as unidades de snapshot (is-enabled) ──");
        for u in ["grub-btrfsd.service", "snapper-timeline.timer", "snapper-cleanup.timer"] {
            let estado = colhe(&["systemctl", "is-enabled", u])
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| "indisponível/unit ausente".into());
            say(&format!("  {u}: {estado}"));
        }
        say("");

    }

    // ── [10] NOTEBOOK (v157 · E45): a seção SÓ veste no chassi portátil ──
    //     (BAT* OU chassis_type do conjunto do elite-chassi — {8,9,10,11,
    //     14,31,32}: Portable/Laptop/Notebook/Handheld/Sub Notebook/
    //     Convertible/Detachable; o desktop de mesa não lê uma linha de
    //     notebook morto no papel forense — o gate é o MESMO juiz da casa)
    let chassi = std::fs::read_to_string("/sys/class/dmi/id/chassis_type")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let nome_chassi = match chassi.as_str() {
        "8" => "Portable",
        "9" => "Laptop",
        "10" => "Notebook",
        "11" => "Handheld",
        "14" => "Sub Notebook",
        "31" => "Convertible",
        "32" => "Detachable",
        _ => "Desktop",
    };
    let mut tem_bateria = false;
    if let Ok(rd) = std::fs::read_dir("/sys/class/power_supply") {
        for e in rd.flatten() {
            if let Ok(t) = std::fs::read_to_string(e.path().join("type")) {
                if t.trim() == "Battery" {
                    tem_bateria = true;
                }
            }
        }
    }
    if tem_bateria || matches!(chassi.as_str(), "8" | "9" | "10" | "11" | "14" | "31" | "32") {
        say("### [10] NOTEBOOK (o chassi portátil — v157) ###");
        say(&format!("── chassis_type: {chassi} ({nome_chassi}) ──"));
        // as fontes de energia (BAT*/ADP* — carga, estado e o CONSUMO em W:
        // power_now em µW com a queda honesta current_now × voltage_now)
        say("── /sys/class/power_supply (carga · estado · consumo) ──");
        if let Ok(rd) = std::fs::read_dir("/sys/class/power_supply") {
            let mut fontes: Vec<String> = rd
                .flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            fontes.sort();
            if fontes.is_empty() {
                say("  (vazio)");
            }
            for f in fontes {
                let base = std::path::Path::new("/sys/class/power_supply").join(&f);
                let le = |n: &str| -> Option<String> {
                    std::fs::read_to_string(base.join(n))
                        .ok()
                        .map(|s| s.trim().to_string())
                };
                let tipo = le("type").unwrap_or_default();
                match tipo.as_str() {
                    "Battery" => {
                        let cap = le("capacity").unwrap_or_else(|| "?".into());
                        let st = le("status").unwrap_or_else(|| "?".into());
                        let watts = match le("power_now").and_then(|v| v.parse::<i64>().ok()) {
                            Some(v) => {
                                format!("{:.1} W", v.unsigned_abs() as f32 / 1_000_000.0)
                            }
                            None => {
                                match (
                                    le("current_now").and_then(|v| v.parse::<i64>().ok()),
                                    le("voltage_now").and_then(|v| v.parse::<i64>().ok()),
                                ) {
                                    (Some(i), Some(v)) => format!(
                                        "{:.1} W",
                                        i.unsigned_abs() as f32 * v.unsigned_abs() as f32
                                            / 1_000_000_000_000.0
                                    ),
                                    _ => "? W".into(),
                                }
                            }
                        };
                        say(&format!("  {f} (Battery): {cap}% · {st} · {watts}"));
                    }
                    "Mains" => {
                        let on = le("online").unwrap_or_else(|| "?".into());
                        say(&format!("  {f} (Mains/ADP): online={on}"));
                    }
                    _ => say(&format!("  {f} ({tipo})")),
                }
            }
        }
        say("");
        // o modo do sono (deep/s2idle — o default do firmware é o [colchete])
        say("── /sys/power/mem_sleep (o modo do sono — o default é o [colchete]) ──");
        match std::fs::read_to_string("/sys/power/mem_sleep") {
            Ok(v) => say(&format!("  {}", v.trim())),
            Err(_) => say("  [ausente]"),
        }
        say("");
        // a CPU: o driver + o EPP ativo (amd-pstate-epp E intel_pstate — o
        // nó é o MESMO energy_performance_preference do perfil pelo cabo)
        say("── a CPU: driver + energy_performance_preference ativo ──");
        let drv = std::fs::read_to_string(
            "/sys/devices/system/cpu/cpu0/cpufreq/scaling_driver",
        )
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "[ausente]".into());
        let epp = std::fs::read_to_string(
            "/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference",
        )
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "[ausente]".into());
        say(&format!("  scaling_driver: {drv} · EPP: {epp}"));
        say("");
        // o backlight ATIVO (o nó de maior max_brightness — a mesma lei do
        // elite-brightness: amdgpu_bl1/intel_backlight, nunca o fantasma)
        say("── o backlight ativo (o nó de maior max_brightness) ──");
        let mut melhor: Option<(u64, u64, String)> = None;
        if let Ok(rd) = std::fs::read_dir("/sys/class/backlight") {
            for e in rd.flatten() {
                let base = e.path();
                let le = |n: &str| -> Option<u64> {
                    std::fs::read_to_string(base.join(n))
                        .ok()?
                        .trim()
                        .parse()
                        .ok()
                };
                if let (Some(max), Some(cur)) = (le("max_brightness"), le("brightness")) {
                    if max == 0 {
                        continue;
                    }
                    let troca = match &melhor {
                        Some((m, _, _)) => max > *m,
                        None => true,
                    };
                    if troca {
                        melhor =
                            Some((max, cur, e.file_name().to_string_lossy().to_string()));
                    }
                }
            }
        }
        match melhor {
            Some((max, cur, nome)) => {
                // v157 — o div_ceil da stdlib (o clippy -D warnings da CI é
                // o juiz: a divisão arredondada manual era o réu nomeado)
                say(&format!("  {nome}: {cur}/{max} ({}%)", (cur * 100).div_ceil(max)))
            }
            None => say("  [nenhum backlight — painel externo?]"),
        }
        say("");
        // o rfkill (Wi-Fi/Bluetooth — o estado do rádio do notebook)
        say("── rfkill (Wi-Fi/Bluetooth) ──");
        match colhe(&["rfkill", "list"]) {
            Some(out) => {
                for l in out.lines() {
                    say(l);
                }
            }
            None => say("  [rfkill indisponível — nomeado, nunca inventado]"),
        }
        say("");
    }

    say("═ fim do papel forense — a sessão é o juiz, o papel é a testemunha ═");

    // ── O ARQUIVO ÚNICO + O TAR.GZ (a mesma lei do --full) ─────────────
    let stamp = stamp_agora();
    let txt = format!("/tmp/elite-forense-{stamp}.txt");
    let tgz = format!("/tmp/elite-forense-{stamp}.tar.gz");
    if std::fs::write(&txt, &p).is_err() {
        println!("dump --forense: FALHOU ao gravar {txt} (o papel completo segue no stdout)");
        print!("{p}");
        std::process::exit(1);
    }
    let ok = std::process::Command::new("tar")
        .args(["-czf", &tgz, "-C", "/tmp", &format!("elite-forense-{stamp}.txt")])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if let Some(d) = &dono {
        let _ = colhe(&["chown", &format!("{d}:{d}"), &txt]);
        if ok {
            let _ = colhe(&["chown", &format!("{d}:{d}"), &tgz]);
        }
    }
    println!("dump --forense: {txt}");
    if ok {
        println!("dump --forense: {tgz} (o consolidado forense ÚNICO — repo + sistema + código, sem truncamento)");
    } else {
        println!("dump --forense: o tar falhou — o .txt acima é o consolidado completo");
    }
}
