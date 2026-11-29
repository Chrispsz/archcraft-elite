// ═════════════════════════════════════════════════════════════════════════
// craft-snap (E194-b T4) — O SNAPSHOTS QUE ABRE DE VERDADE.
// A EVIDÊNCIA DO RIG: clicar em "Snapshots" no menu.xml chamava o
// btrfs-assistant — AUSENTE nos repos oficiais (é AUR, nunca no depends
// da casa) — e falhava SILENCIOSAMENTE sem abrir NADA. Este é o
// lançador nativo leve da diretriz, palavra por palavra:
//
//   1. o btrfs-assistant INSTALADO abre DIRETO pelo craft-root-gui (a
//      GUI root na sessão do dono — o display dinâmico + o xhost da
//      casa; o dono que o instalou do AUR comprou a ferramenta COMPLETA);
//   2. o PADRÃO oficial é a LISTA REAL do snapper (`snapper -c root
//      list` — o MESMO censo do craft-rollback de terminal, colhido
//      por pkexec em THREAD — o GTK nunca espera): a janela limpa da
//      casa lista ID, data/hora e descrição de CADA snapshot, com o
//      botão "Criar snapshot agora" (a descrição INLINE na própria
//      janela, a escola da senha INLINE do craft-net) e a ação
//      "Restaurar snapshot selecionado" (a CONFIRMAÇÃO explícita na
//      cara + o verbo pkexec snapper rollback da escola do
//      craft-rollback + a notificação no swaync: "REINICIE para
//      finalizar");
//   3. a raiz que NÃO é Btrfs ganha o AVISO CLARO na janela (o snapper
//      mora numa raiz Btrfs — a restauração de emergência mora no
//      GRUB; nunca o silêncio de era).
//
// A JANELA veste a MESMA camada do pick (Overlay · OnDemand ·
// centralizada — a gramática do calendário da top bar), a instância
// única mora no elite/craft-snap.pid (MESMO título = toggle que sai
// limpo), Escape fecha IMEDIATO e o clique fora (papel de parede ou
// janela) desce a janela na hora — a guarda is-active dos menus
// ancorados da casa (E194-b T5).
// ═════════════════════════════════════════════════════════════════════════

#[cfg(not(feature = "gui"))]
fn main() {
    eprintln!("craft-snap: os snapshots precisam da feature 'gui' (o CI do pacote liga — a lei L6)");
    std::process::exit(1);
}

#[cfg(feature = "gui")]
fn main() {
    use gtk4::prelude::*;

    if craft_tools::pede_ajuda(
        &[],
        "uso: craft-snap — os snapshots do sistema (snapper) em janela nativa\n\
         \x20     — o lançador do item Snapshots do menu\n\
         \x20  o btrfs-assistant instalado abre DIRETO pelo craft-root-gui; o\n\
         \x20  padrão oficial lista os snapshots REAIS do snapper (ID, data e\n\
         \x20  descrição) com o criar agora e o restaurar selecionado (com\n\
         \x20  confirmação e notificação); raiz não-Btrfs ganha aviso claro.",
    ) {
        return;
    }
    // 1. O BTRFS-ASSISTANT INSTALADO ABRE DIRETO (a diretriz: é AUR, o
    //    dono que o instalou comprou a ferramenta COMPLETA — ela abre
    //    vestida pela GUI root da casa, no display do DONO)
    if let Some(_bin) = acha_bin("btrfs-assistant") {
        let _ = std::process::Command::new("/usr/local/bin/craft-root-gui")
            .arg("btrfs-assistant")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        std::process::exit(0);
    }

    // A INSTÂNCIA ÚNICA (a mesma lei do pick: o MESMO menu vivo é toggle
    // que fecha e sai limpo — acionar de novo o item do menu desce a
    // janela na hora)
    let pidfile = snap_pid_path();
    match std::fs::read_to_string(&pidfile)
        .map(|papel| craft_tools::decide_instancia(&papel, snap_do_pid_vivo, "Snapshots"))
        .unwrap_or(craft_tools::InstanciaPick::Livre)
    {
        craft_tools::InstanciaPick::Toggle => {
            mata_o_snap_velho(&pidfile);
            sai(0);
        }
        craft_tools::InstanciaPick::Substitui => mata_o_snap_velho(&pidfile),
        craft_tools::InstanciaPick::Livre => {}
    }
    if let Some(pai) = pidfile.parent() {
        let _ = std::fs::create_dir_all(pai);
    }
    let _ = std::fs::write(&pidfile, format!("{}\nSnapshots", std::process::id()));

    let app = gtk4::Application::new(
        Some("elite.craft.Snap"),
        gtk4::gio::ApplicationFlags::NON_UNIQUE,
    );
    app.connect_activate(|app| build(app));
    // os argumentos são da CASA (o argv do processo NUNCA vai ao parser
    // do GLib — a lei E90 de sempre)
    let _ = app.run_with_args::<&str>(&[]);
    sai(1); // o app terminou sem gesto: a saída única colhe o pidfile
}

/// o binário existe no chão do sistema? (PATH + os porões da casa —
/// zero chute: o mesmo juízo do command -v, nativo)
#[cfg(feature = "gui")]
fn acha_bin(nome: &str) -> Option<std::path::PathBuf> {
    let mut poroes = vec![
        std::path::PathBuf::from("/usr/local/bin"),
        std::path::PathBuf::from("/usr/bin"),
    ];
    if let Ok(path) = std::env::var("PATH") {
        for p in path.split(':') {
            if !p.is_empty() {
                poroes.push(std::path::PathBuf::from(p));
            }
        }
    }
    poroes
        .into_iter()
        .find_map(|d| {
            let c = d.join(nome);
            c.is_file().then_some(c)
        })
}

/// a raiz é Btrfs? (o /proc/mounts é a verdade do kernel — zero fork:
/// a linha do ponto de montagem / com fstype btrfs é a prova)
#[cfg(feature = "gui")]
fn raiz_e_btrfs() -> bool {
    std::fs::read_to_string("/proc/mounts")
        .map(|t| mounts_tem_raiz_btrfs(&t))
        .unwrap_or(false)
}

/// o julgamento PURO do /proc/mounts (a porta dos testes): a linha do
/// ponto de montagem / com fstype btrfs é a prova da casa.
#[cfg(any(feature = "gui", test))]
fn mounts_tem_raiz_btrfs(texto: &str) -> bool {
    texto.lines().any(|l| {
        let c: Vec<&str> = l.split_whitespace().collect();
        c.len() >= 3 && c[1] == "/" && c[2] == "btrfs"
    })
}

/// A FOTO da lista (tudo colhido em THREAD — o pkexec nunca segura o
/// GTK): SemSnapper (o binário ausente), NaoBtrfs (o aviso claro da
/// diretriz) ou a LISTA REAL do snapper com ID, data e descrição.
#[cfg(feature = "gui")]
enum Foto {
    NaoBtrfs,
    SemSnapper,
    Lista(Vec<Snapshot>),
}

/// um snapshot REAL do snapper (ID · data/hora · descrição).
#[cfg(any(feature = "gui", test))]
#[derive(Clone)]
struct Snapshot {
    id: String,
    data: String,
    desc: String,
}

/// o parse UNIVERSAL da tabela do snapper (o HEADER manda: os índices
/// de #, Date e Description são LIDOS da própria linha de cabeçalho —
/// a coluna Used existe em famílias novas e não existe nas velhas, o
/// chute de índice de era mentia com a cara limpa). Puro — a porta
/// dos testes (compila SEM a gui: o contrato do parser não depende de
/// janela nenhuma).
#[cfg(any(feature = "gui", test))]
fn parse_snapper(texto: &str) -> Vec<Snapshot> {
    let mut col_id = 1usize;
    let mut col_data = 4usize;
    let mut col_desc = 7usize;
    let mut saida = Vec::new();
    for linha in texto.lines() {
        let campos: Vec<String> = linha
            .split('|')
            .map(|c| c.trim())
            .map(|c| c.trim_matches('*'))
            .map(str::to_string)
            .collect();
        // o cabeçalho ensina as colunas da família instalada
        if campos.iter().any(|c| c == "#") {
            for (i, c) in campos.iter().enumerate() {
                match c.as_str() {
                    "#" => col_id = i,
                    "Date" => col_data = i,
                    "Description" => col_desc = i,
                    _ => {}
                }
            }
            continue;
        }
        // a linha de dados: o ID é numérico (a linha 0 "current" e os
        // traços de separação ficam fora — só o REAL entra)
        let id = campos.get(col_id).cloned().unwrap_or_default();
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) || id == "0" {
            continue;
        }
        let data = campos.get(col_data).cloned().unwrap_or_default();
        let desc = campos.get(col_desc).cloned().unwrap_or_default();
        saida.push(Snapshot { id, data, desc });
    }
    saida
}

/// A COLHEITA (em thread): o censo `pkexec snapper --no-dbus -c root
/// list` — o MESMO verbo do craft-rollback (a escola da casa: a senha
/// é pedida UMA vez pelo agente polkit da sessão).
#[cfg(feature = "gui")]
fn colhe_foto() -> Foto {
    if !raiz_e_btrfs() {
        return Foto::NaoBtrfs;
    }
    if acha_bin("snapper").is_none() {
        return Foto::SemSnapper;
    }
    let ok = std::process::Command::new("pkexec")
        .args(["snapper", "--no-dbus", "-c", "root", "list"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string());
    match ok {
        Some(t) => Foto::Lista(parse_snapper(&t)),
        None => Foto::Lista(Vec::new()), // censo calado: a lista vazia honesta
    }
}

#[cfg(feature = "gui")]
fn build(app: &gtk4::Application) {
    use gtk4::prelude::*;

    craft_tools::load_css();
    let win = craft_tools::janela_camada(app, "pickwin", "Snapshots", "craft-snap");
    win.set_default_size(600, 460);

    let corpo = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    corpo.set_margin_top(14);
    corpo.set_margin_bottom(14);
    corpo.set_margin_start(16);
    corpo.set_margin_end(16);

    // o estado na cabeça da janela (o feedback honesto de sempre)
    let status = gtk4::Label::new(Some("Consultando o snapper… (a senha pode ser pedida)"));
    status.set_halign(gtk4::Align::Start);
    corpo.append(&status);

    let scroll = gtk4::ScrolledWindow::new();
    let lista = gtk4::ListBox::new();
    lista.set_selection_mode(gtk4::SelectionMode::Single);
    scroll.set_child(Some(&lista));
    scroll.set_min_content_height(240);
    scroll.set_vexpand(true);
    scroll.set_max_content_height(380);

    // O ESC fecha IMEDIATO (o gesto do dono não é erro)
    {
        let win_c = win.clone();
        let ec = gtk4::EventControllerKey::new();
        ec.connect_key_pressed(move |_, key, _, _| {
            if key == gtk4::gdk::Key::Escape {
                win_c.close();
                return gtk4::glib::Propagation::Stop;
            }
            gtk4::glib::Propagation::Proceed
        });
        win.add_controller(ec);
    }
    // PERDEU O PALCO após mapeado = fecha (a guarda is-active dos menus
    // ancorados da casa: o clique no papel de parede ou em QUALQUER
    // janela desce a lista na hora — E194-b T5)
    {
        let ja_teve_foco = std::rc::Rc::new(std::cell::Cell::new(false));
        let nasceu = std::rc::Rc::new(std::cell::RefCell::new(std::time::Instant::now()));
        let ja = ja_teve_foco.clone();
        let nasc = nasceu.clone();
        win.connect_notify_local(Some("is-active"), move |w, _| {
            if w.is_active() {
                ja.set(true);
                return;
            }
            if !ja.get() {
                return; // o primeiro frame é cortesia
            }
            if nasc.borrow().elapsed() < std::time::Duration::from_millis(300) {
                return; // a carência do present()
            }
            sai(1); // o palco é de outro: nenhum invisível captura ponteiro
        });
    }

    // A FOTO nasce em THREAD (o pkexec do censo nunca segura o GTK);
    // a chegada é o cinto de 60ms de try_recv — a thread do GTK acorda
    // SÓ até a foto chegar, zero polling eterno (a escola do craft-net)
    let (tx_foto, rx_foto) = std::sync::mpsc::channel::<Foto>();
    std::thread::spawn(move || {
        let _ = tx_foto.send(colhe_foto());
    });
    {
        let lista = lista.clone();
        let status = status.clone();
        let win = win.clone();
        let mut montada = false;
        gtk4::glib::timeout_add_local(std::time::Duration::from_millis(60), move || {
            if montada {
                return gtk4::glib::ControlFlow::Break; // um tiro só
            }
            match rx_foto.try_recv() {
                Ok(foto) => {
                    montada = true;
                    monta_a_janela(&lista, &status, &win, foto);
                    gtk4::glib::ControlFlow::Break
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    gtk4::glib::ControlFlow::Continue // a foto ainda vem
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    montada = true;
                    gtk4::glib::ControlFlow::Break // a thread morreu calada
                }
            }
        });
    }

    corpo.append(&scroll);
    win.set_child(Some(&corpo));
    win.present();
}

/// A JANELA MONTADA (a foto é UM tiro): o aviso claro da raiz não-Btrfs
/// OU a lista REAL do snapper com o criar agora (descrição INLINE) e o
/// restaurar selecionado (confirmação na cara + notificação no swaync).
#[cfg(feature = "gui")]
fn monta_a_janela(
    lista: &gtk4::ListBox,
    status: &gtk4::Label,
    win: &gtk4::ApplicationWindow,
    foto: Foto,
) {
    use gtk4::prelude::*;

    match foto {
        Foto::NaoBtrfs => {
            // a diretriz: aviso CLARO — nunca mais o silêncio de era
            status.set_label(
                "A raiz do sistema NÃO é Btrfs — os snapshots do snapper moram\n\
                 numa raiz Btrfs (a restauração de emergência mora no GRUB\n\
                 com o grub-btrfs).",
            );
            let vazio = gtk4::Label::new(Some(
                "Nada quebrou: o sistema segue inteiro — apenas a camada de\n\
                 snapshots não tem chão aqui.",
            ));
            vazio.set_halign(gtk4::Align::Start);
            lista.append(&vazio);
        }
        Foto::SemSnapper => {
            status.set_label("O snapper não está instalado — o gerenciador de snapshots da casa.");
            let vazio = gtk4::Label::new(Some(
                "Instale-o com: sudo pacman -S snapper\n\
                 (o craft-rollback do terminal segue disponível para o que houver).",
            ));
            vazio.set_halign(gtk4::Align::Start);
            lista.append(&vazio);
        }
        Foto::Lista(snaps) => {
            for s in &snaps {
                let rot = gtk4::Label::new(Some(&format!(
                    "#{} · {} — {}",
                    s.id,
                    s.data,
                    if s.desc.is_empty() { "(sem descrição)" } else { &s.desc }
                )));
                rot.set_halign(gtk4::Align::Start);
                lista.append(&rot);
            }
            if snaps.is_empty() {
                let vazio = gtk4::Label::new(Some(
                    "Nenhum snapshot ainda — crie um antes de mexer em algo arriscado.",
                ));
                vazio.set_halign(gtk4::Align::Start);
                lista.append(&vazio);
            }
            status.set_label(&format!(
                "{} snapshot(s) do snapper (root) — clique seleciona · restaurar pede confirmação",
                snaps.len()
            ));

            // ── os BOTÕES do rodapé (o criar agora + o restaurar
            //    selecionado — os verbos da diretriz na janela limpa)
            let rodape = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
            rodape.set_homogeneous(true);

            // CRIAR AGORA: a descrição INLINE na própria janela (a
            // escola da senha INLINE do craft-net — nada de diálogo
            // modal, nada de menu a mais)
            let btn_criar = gtk4::Button::with_label("Criar snapshot agora");
            {
                let win = win.clone();
                let lista = lista.clone();
                btn_criar.connect_clicked(move |_| {
                    pede_descricao(&win, &lista);
                });
            }
            rodape.append(&btn_criar);

            // RESTAURAR SELECIONADO: a CONFIRMAÇÃO na cara (o selo de
            // sempre da casa: "CONFIRMAR o retorno") + o verbo pkexec
            // snapper rollback da escola do craft-rollback + a
            // notificação no swaync
            let btn_restaura = gtk4::Button::with_label("Restaurar snapshot selecionado");
            {
                let win = win.clone();
                let lista = lista.clone();
                let status = status.clone();
                let snaps = snaps.clone();
                btn_restaura.connect_clicked(move |_| {
                    pede_confirmacao(&win, &lista, &status, &snaps);
                });
            }
            rodape.append(&btn_restaura);

            let grade = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
            grade.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));
            grade.append(&rodape);
            lista.append(&grade);
        }
    }
}

/// A LINHA INLINE da descrição (o criar agora): o campo + os dois
/// botões LOGO ABAIXO da lista — a descrição vazia veste o padrão da
/// casa ("Snapshot do Archcraft Elite" com a data).
#[cfg(feature = "gui")]
fn pede_descricao(win: &gtk4::ApplicationWindow, lista: &gtk4::ListBox) {
    use gtk4::prelude::*;

    let linha = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    linha.set_margin_start(14);
    let campo = gtk4::Entry::new();
    campo.set_placeholder_text(Some("Descrição do snapshot (opcional)"));
    campo.set_hexpand(true);
    let btn_ok = gtk4::Button::with_label("Criar");
    let btn_cancelar = gtk4::Button::with_label("Cancelar");
    linha.append(&campo);
    linha.append(&btn_ok);
    linha.append(&btn_cancelar);
    {
        let win = win.clone();
        let campo = campo.clone();
        btn_ok.connect_clicked(move |_| {
            let desc = campo.text().to_string();
            let desc = if desc.trim().is_empty() {
                format!("Snapshot do Archcraft Elite {}", chrono_curta())
            } else {
                desc.trim().to_string()
            };
            win.close();
            cria_em_thread(&desc);
            sai(0);
        });
    }
    {
        // o CANCELAR recolhe a linha (a lista segue — o criar fica a um
        // clique de novo)
        let lista = lista.clone();
        let linha_c = linha.clone();
        btn_cancelar.connect_clicked(move |_| {
            lista.remove(&linha_c);
        });
    }
    lista.append(&linha);
    campo.grab_focus();
}

/// A CONFIRMAÇÃO explícita do retorno (o selo de sempre da casa — o
/// craft-rollback pede "CONFIRMAR o retorno"): a linha INLINE com o
/// snapshot nomeado NA CARA + os dois botões; sem seleção, o status
/// convida (nunca o silêncio).
#[cfg(feature = "gui")]
fn pede_confirmacao(
    win: &gtk4::ApplicationWindow,
    lista: &gtk4::ListBox,
    status: &gtk4::Label,
    snaps: &[Snapshot],
) {
    use gtk4::prelude::*;

    // o selecionado (o índice da linha casa o vetor da foto — UM tiro)
    let sel = lista
        .selected_row()
        .and_then(|r| r.index())
        .filter(|i| *i >= 0 && (*i as usize) < snaps.len())
        .map(|i| &snaps[i as usize]);
    let Some(s) = sel else {
        status.set_label("Selecione um snapshot da lista primeiro — o clique marca, o restaurar confirma.");
        return;
    };
    let id = s.id.clone();
    let linha = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    linha.set_margin_start(14);
    let rotulo = gtk4::Label::new(Some(&format!(
        "CONFIRMAR o retorno ao snapshot #{}? (o REBOOT finaliza)",
        id
    )));
    rotulo.set_hexpand(true);
    rotulo.set_halign(gtk4::Align::Start);
    let btn_ok = gtk4::Button::with_label("CONFIRMAR o retorno");
    let btn_cancelar = gtk4::Button::with_label("Cancelar");
    linha.append(&rotulo);
    linha.append(&btn_ok);
    linha.append(&btn_cancelar);
    {
        let win = win.clone();
        let id = id.clone();
        btn_ok.connect_clicked(move |_| {
            win.close();
            restaura_em_thread(&id);
            sai(0);
        });
    }
    {
        let lista = lista.clone();
        let linha_c = linha.clone();
        btn_cancelar.connect_clicked(move |_| {
            lista.remove(&linha_c);
        });
    }
    lista.append(&linha);
}

/// a data curta do dia (a descrição padrão da casa — sem dependência
/// nova: o date do sistema no fio de fundo).
#[cfg(feature = "gui")]
fn chrono_curta() -> String {
    std::process::Command::new("date")
        .arg("+%F %H:%M")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

/// o pkexec roda em THREAD (a senha do polkit é GUI — o GTK nunca
/// espera) e a notificação mora no swaync (a escola do notify da casa).
#[cfg(feature = "gui")]
fn cria_em_thread(desc: &str) {
    let desc = desc.to_string();
    std::thread::spawn(move || {
        let ok = std::process::Command::new("pkexec")
            .args(["snapper", "--no-dbus", "-c", "root", "create"])
            .arg("--description")
            .arg(&desc)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        nota(
            if ok {
                format!("Snapshot criado: {desc}")
            } else {
                "Não deu para criar o snapshot — a senha ou o snapper disseram não.".to_string()
            },
            !ok,
        );
        std::process::exit(0);
    });
}

/// o verbo do retorno (a escola do craft-rollback: pkexec snapper
/// rollback + a notificação com o REBOOT na cara).
#[cfg(feature = "gui")]
fn restaura_em_thread(id: &str) {
    let id = id.to_string();
    std::thread::spawn(move || {
        let ok = std::process::Command::new("pkexec")
            .args(["snapper", "--no-dbus", "-c", "root", "rollback"])
            .arg(&id)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            nota(format!("Sistema restaurado ao snapshot #{id} — REINICIE para finalizar."), false);
        } else {
            nota("Não deu para restaurar — a senha ou o snapshot disseram não.".to_string(), true);
        }
        std::process::exit(0);
    });
}

/// a notificação no swaync (o notify da casa — best-effort, nunca mudo
/// quando o notify-send mora no disco).
#[cfg(feature = "gui")]
fn nota(corpo: String, erro: bool) {
    let urg = if erro { "critical" } else { "normal" };
    let _ = std::process::Command::new("notify-send")
        .args(["-a", "Elite · Snapshots", "-u", urg, "-t", "10000", "Snapshots"])
        .arg(corpo)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

// ── a instância única (a mesma lei do pick, o pidfile próprio) ──────

#[cfg(feature = "gui")]
fn snap_pid_path() -> std::path::PathBuf {
    let dir = std::env::var("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("/tmp"));
    dir.join("elite/craft-snap.pid")
}

#[cfg(feature = "gui")]
fn snap_do_pid_vivo(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .map(|c| c.trim() == "craft-snap")
        .unwrap_or(false)
}

#[cfg(feature = "gui")]
fn mata_o_snap_velho(pidfile: &std::path::Path) {
    let Ok(papel) = std::fs::read_to_string(pidfile) else { return };
    let Some((pid_linha, _)) = papel.split_once('\n') else { return };
    let Ok(pid) = pid_linha.trim().parse::<i32>() else { return };
    unsafe {
        libc::kill(pid, libc::SIGTERM);
    }
    for _ in 0..25 {
        if !snap_do_pid_vivo(pid as u32) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let _ = std::fs::remove_file(pidfile);
}

/// A SAÍDA ÚNICA (o pidfile sai com o dono).
#[cfg(feature = "gui")]
fn sai(codigo: i32) -> ! {
    let pidfile = snap_pid_path();
    if let Ok(papel) = std::fs::read_to_string(&pidfile) {
        if papel.lines().next() == Some(std::process::id().to_string().as_str()) {
            let _ = std::fs::remove_file(&pidfile);
        }
    }
    std::process::exit(codigo);
}

// ── o contrato PURO do parse (a porta dos testes — o header manda) ──

#[cfg(test)]
mod tests {
    use super::*;

    // o parser é PURO e vive sem a gui (a porta dos testes — o contrato
    // não depende de janela nenhuma, a mesma lei do núcleo da casa)

    #[test]
    fn e194b_o_header_manda_as_colunas_da_familia_instalada() {
        // a família COM o Used (a tabela nova): o Description mora no
        // índice 7 — o chute de índice fixo mentia com a cara limpa
        let tabela_nova = " # | Type   | Pre # | Date                        | User | Used  | Cleanup | Description    | Userdata\n\
             ---+--------+-------+-----------------------------+------+-------+---------+-----------------+---------\n\
             0  | single |       |                             | root |       |         | current         |\n\
             1* | single |       | seg 2026-11-23 14:22:10 -03 | root | 2.30M |         | timeline        |\n\
             7  | pre    | 6     | sáb 2026-11-28 09:00:00 -03 | root | 1.10G | number  | antes do driver | important=yes\n";
        let snaps = parse_snapper(tabela_nova);
        assert_eq!(snaps.len(), 2, "a linha current (id 0) e os traços ficam fora");
        assert_eq!(snaps[0].id, "1");
        assert_eq!(snaps[0].data, "seg 2026-11-23 14:22:10 -03");
        assert_eq!(snaps[0].desc, "timeline");
        assert_eq!(snaps[1].id, "7");
        assert_eq!(snaps[1].desc, "antes do driver");
    }

    #[test]
    fn e194b_a_familia_velha_sem_o_used_e_lida_idem() {
        // a tabela SEM o Used (a família velha do rig): o Description
        // mora no índice 6 — o HEADER da própria tabela ensina, nenhum
        // índice é chutado
        let tabela_velha = " # | Type   | Pre # | Date                        | User | Cleanup | Description | Userdata\n\
             ---+--------+-------+-----------------------------+------+---------+-------------+---------\n\
             3  | single |       | ter 2026-11-24 10:00:00 -03 | root |         | pós-jogo   |\n";
        let snaps = parse_snapper(tabela_velha);
        assert_eq!(snaps.len(), 1);
        assert_eq!(snaps[0].id, "3");
        assert_eq!(snaps[0].data, "ter 2026-11-24 10:00:00 -03");
        assert_eq!(snaps[0].desc, "pós-jogo");
    }

    #[test]
    fn e194b_a_raiz_e_julgada_pelo_kernel() {
        // o /proc/mounts é a verdade: a linha do / com fstype btrfs é a
        // prova — /boot ext4 não interfere, / ext4 NÃO é a casa do snapper
        let btrfs = "PARTUUID=abcd / btrfs rw,noatime 0 0\n\
                     /dev/nvme0n1p1 /boot ext4 rw 0 0";
        assert!(mounts_tem_raiz_btrfs(btrfs));
        assert!(!mounts_tem_raiz_btrfs("/dev/sda1 / ext4 rw 0 0"));
        assert!(!mounts_tem_raiz_btrfs("/dev/nvme0n1p2 /home btrfs rw 0 0"),
            "/home em btrfs NÃO prova NADA da raiz — o snapper root mora no /");
    }
}
