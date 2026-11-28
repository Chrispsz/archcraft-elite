// ═════════════════════════════════════════════════════════════════════════
// ELITE · craft-prefs — AS PREFERÊNCIAS DA SESSÃO (E192 T4 — o binário)
// ═════════════════════════════════════════════════════════════════════════
// A janela nativa que ajusta e persiste SEM editar arquivo na mão:
//   1. O PERFIL DO MOUSE (rc.xml) — Linear/Competitivo (flat) vs
//      Adaptativo + pointerSpeed fino, aplicando `labwc --reconfigure`
//      NA HORA;
//   2. O VRR POR MONITOR (displays.conf) — as saídas conectadas listadas
//      DINAMICAMENTE (nenhuma spec de máquina hardcoded), o Adaptive Sync
//      alternado com aplicação imediata via craft-display apply;
//   3. OS ATALHOS — Telas (wdisplays), Auto-suspensão (craft-idle),
//      Snapshots Btrfs (btrfs-assistant SE presente — a fronteira honesta).
//
// A LEI DA ESCRITA: TODA gravação de rc.xml passa pelo VALIDADOR XML
// embutido ANTES de substituir (a escrita é atômica .tmp→rename) e o
// toast no swaync (notify-send) conta o feito.
//
// A JANELA: a pele obsidiana/roxa da folha mestra (#prefswin — os tokens
// da casa, zero drift), Layer::Overlay com KeyboardMode::OnDemand (SEM
// trava de teclado — a lição 1.0-110 T2: o primeiro clique fora devolve
// o palco), fecha com clique fora (a guarda is-active), Esc e o botão.
// ═════════════════════════════════════════════════════════════════════════

#[cfg(not(feature = "gui"))]
fn main() {
    eprintln!("craft-prefs: as preferências precisam da feature 'gui' (o CI do pacote liga — a lei L6)");
    std::process::exit(1);
}

#[cfg(feature = "gui")]
fn main() {
    use gtk4::prelude::*;

    let args: Vec<String> = std::env::args().skip(1).collect();
    // E90 — a ajuda sai ANTES de qualquer GTK (o verbo seguro da casa)
    if args.iter().any(|a| a == "-h" || a == "--help" || a == "uso") {
        println!(
            "uso: craft-prefs — as Preferências da Sessão (janela nativa)\n\
             \n\
             \x20 o perfil do mouse (Linear/Competitivo vs Adaptativo + velocidade\n\
             \x20 fino — aplicado na hora), o VRR por monitor (o Adaptive Sync de\n\
             \x20 cada saída conectada, aplicado na hora) e os atalhos (Telas,\n\
             \x20 Auto-suspensão, Snapshots Btrfs). Toda escrita passa pelo\n\
             \x20 validador XML e o toast conta o feito.\n\
             \n\
             \x20 -h | --help | uso   este papel"
        );
        return;
    }
    let app = gtk4::Application::new(Some("elite.craft.Prefs"), gtk4::gio::ApplicationFlags::NON_UNIQUE);
    app.connect_activate(build);
    // E146 — os argumentos são da CASA, não do GLib (o parser de era matava
    // o menu na porta do GTK): ao GLib sobra SOMENTE a palavra do processo
    app.run_with_args::<&str>(&[]);
}

#[cfg(feature = "gui")]
fn build(app: &gtk4::Application) {
    use gtk4::prelude::*;

    // a pele da casa: a folha mestra embutida + o override do dono
    {
        let provider = gtk4::CssProvider::new();
        let mestra = elite_core::THEME_CSS;
        let override_path = std::env::var("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| {
                std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/root".into()))
                    .join(".config")
            })
            .join("elite/tools.css");
        let css = std::fs::read_to_string(&override_path)
            .map(|extra| format!("{mestra}\n{extra}"))
            .unwrap_or_else(|_| mestra.to_string());
        provider.load_from_data(&css);
        if let Some(disp) = gtk4::gdk::Display::default() {
            gtk4::style_context_add_provider_for_display(
                &disp,
                &provider,
                gtk4::STYLE_PROVIDER_PRIORITY_USER,
            );
        }
    }

    let win = gtk4::ApplicationWindow::new(app);
    win.set_widget_name("prefswin");
    win.set_title(Some("Preferências da sessão"));
    if gtk4_layer_shell::is_supported() {
        use gtk4_layer_shell::LayerShell;
        win.init_layer_shell();
        // E192 T4 — A CAMADA SOBRE TUDO (a janela nasce acima das janelas
        // comuns, SEM prender o teclado: OnDemand recebe o Esc no map e o
        // primeiro clique fora devolve o palco — a lição 1.0-110 T2)
        win.set_layer(gtk4_layer_shell::Layer::Overlay);
        win.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::OnDemand);
        win.set_namespace(Some("craft-prefs"));
        // SEM âncoras = centralizada (a mesma gramática do craft-pick)
    }
    win.set_default_size(500, 560);

    // O ESC é a porta do teclado (a diretriz: fechar IMEDIATO)
    {
        let w = win.clone();
        let ec = gtk4::EventControllerKey::new();
        ec.connect_key_pressed(move |_, key, _, _| {
            if key == gtk4::gdk::Key::Escape {
                w.close();
                return gtk4::glib::Propagation::Stop;
            }
            gtk4::glib::Propagation::Proceed
        });
        win.add_controller(ec);
    }
    // A GUARDA DO PALCO (o clique FORA fecha — a escola do pick: o frame 0
    // do labwc é cortesia, a carência de 300ms cobre o present())
    {
        let ja = std::rc::Rc::new(std::cell::Cell::new(false));
        let nasc = std::rc::Rc::new(std::cell::RefCell::new(std::time::Instant::now()));
        let ja2 = ja.clone();
        let nasc2 = nasc.clone();
        win.connect_notify_local(Some("is-active"), move |w, _| {
            if w.is_active() {
                ja2.set(true);
                return;
            }
            if !ja2.get() {
                return;
            }
            if nasc2.borrow().elapsed() < std::time::Duration::from_millis(300) {
                return;
            }
            w.close();
        });
        let _ = (ja, nasc);
    }

    let corpo = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    corpo.set_margin_top(16);
    corpo.set_margin_bottom(16);
    corpo.set_margin_start(18);
    corpo.set_margin_end(18);

    let titulo = gtk4::Label::new(Some("Preferências da sessão"));
    titulo.add_css_class("titulo");
    corpo.append(&titulo);

    // ── 1. O PERFIL DO MOUSE (rc.xml — aplicado com o reconfigure NA HORA) ──
    corpo.append(&secao("Mouse — perfil do ponteiro"));

    let rc_caminho = caminho_rcxml();
    let perfil_atual = std::fs::read_to_string(&rc_caminho)
        .ok()
        .and_then(|texto| craft_prefs::ler_ponteiro(&texto))
        .unwrap_or_else(craft_prefs::PerfilPonteiro::padrao);

    let rb_flat = gtk4::CheckButton::with_label("Linear (competitivo) — o movimento da mão é o cursor, 1:1");
    let rb_adapt = gtk4::CheckButton::with_label("Adaptativo — a curva de aceleração do driver");
    rb_flat.set_group(Some(&rb_adapt));
    rb_flat.set_active(perfil_atual.accel == "flat");
    rb_adapt.set_active(perfil_atual.accel != "flat");
    let rb_linha = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    rb_linha.append(&rb_flat);
    rb_linha.append(&rb_adapt);
    corpo.append(&rb_linha);

    let linha_speed = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let lbl_speed = gtk4::Label::new(Some("Velocidade"));
    let spin = gtk4::SpinButton::with_range(-1.0, 1.0, 0.1);
    spin.set_value(perfil_atual.speed.trim().parse::<f64>().unwrap_or(0.0));
    spin.set_digits(1);
    spin.set_tooltip_text(Some("De -1.0 (lento) a 1.0 (rápido) — o ajuste fino do libinput"));
    linha_speed.append(&lbl_speed);
    linha_speed.append(&spin);
    corpo.append(&linha_speed);

    // o aplicar NA HORA: o radio e o spin moram juntos na mesma escolha
    {
        let rb_f = rb_flat.clone();
        let spin_c = spin.clone();
        rb_flat.connect_toggled(move |_| {
            if rb_f.is_active() {
                aplica_ponteiro("flat", &spin_c);
            }
        });
        let rb_a = rb_adapt.clone();
        let spin_c2 = spin.clone();
        rb_adapt.connect_toggled(move |_| {
            if rb_a.is_active() {
                aplica_ponteiro("adaptive", &spin_c2);
            }
        });
        spin.connect_value_changed(|s| {
            aplica_ponteiro("", s);
        });
    }

    // ── 2. O VRR POR MONITOR (displays.conf + craft-display apply NA HORA) ──
    corpo.append(&secao("VRR (Adaptive Sync) por monitor"));
    for saida in saidas_vivas() {
        let linha = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        linha.set_margin_top(2);
        let nome = gtk4::Label::new(Some(saida.nome.as_str()));
        nome.set_hexpand(true);
        nome.set_halign(gtk4::Align::Start);
        let sw = gtk4::Switch::new();
        sw.set_active(saida.adaptive == "enabled");
        sw.set_tooltip_text(Some("O Adaptive Sync da saída — aplicado e salvo na hora"));
        let s = saida.clone();
        sw.connect_state_set(move |_, on| {
            aplica_vrr(&s, on);
            gtk4::glib::Propagation::Proceed
        });
        linha.append(&nome);
        linha.append(&sw);
        corpo.append(&linha);
    }

    // ── 3. OS ATALHOS (as ferramentas dedicadas da casa) ────────────────────
    corpo.append(&secao("Atalhos"));
    let atalhos = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    for (rotulo, cmd, args) in [
        ("Telas — posição, escala e modo", "wdisplays", vec![] as Vec<&str>),
        ("Auto-suspensão — os presets da vigília", "craft-idle", vec!["menu"]),
    ] {
        let b = gtk4::Button::with_label(rotulo);
        let (cmd_c, args_c): (String, Vec<String>) =
            (cmd.to_string(), args.iter().map(|s| s.to_string()).collect());
        b.connect_clicked(move |_| {
            solta(&cmd_c, &args_c);
        });
        atalhos.append(&b);
    }
    let b_snap = gtk4::Button::with_label("Snapshots (Btrfs) — o btrfs-assistant");
    b_snap.connect_clicked(|_| {
        // a fronteira honesta: o btrfs-assistant é AUR, NUNCA no depends
        // da casa (a mesma lei do menu.xml de E191 T4 — ausente, o toast
        // nomeia; o snapper/craft-rollback seguem no terminal)
        if let Ok(qual) = std::process::Command::new("sh")
            .arg("-c")
            .arg("command -v btrfs-assistant >/dev/null 2>&1 && exec btrfs-assistant")
            .spawn()
        {
            drop(qual);
        } else {
            toast("O btrfs-assistant não está instalado (AUR) — o snapper/craft-rollback seguem no terminal");
        }
    });
    atalhos.append(&b_snap);
    corpo.append(&atalhos);

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_child(Some(&corpo));
    scroll.set_vexpand(true);
    win.set_child(Some(&scroll));
    win.present();
}

/// o cabeçalho de seção (a hierarquia visual da casa: o rótulo dim).
#[cfg(feature = "gui")]
fn secao(texto: &str) -> gtk4::Label {
    use gtk4::prelude::*;
    let l = gtk4::Label::new(Some(texto));
    l.add_css_class("secao");
    l.set_halign(gtk4::Align::Start);
    l.set_margin_top(10);
    l
}

/// o caminho do rc.xml da sessão (~/.config/labwc/rc.xml).
#[cfg(feature = "gui")]
fn caminho_rcxml() -> std::path::PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/root".into()))
                .join(".config")
        });
    base.join("labwc/rc.xml")
}

/// o caminho do displays.conf da sessão (~/.config/elite/displays.conf).
#[cfg(feature = "gui")]
fn caminho_displays() -> std::path::PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/root".into()))
                .join(".config")
        });
    base.join("elite/displays.conf")
}

/// E192 T4 — O PERFIL DO PONTEIRO APLICADO NA HORA: o rc.xml novo passa
/// PELO VALIDADOR (dentro do escreve_ponteiro) ANTES de substituir, a
/// escrita é ATÔMICA e o `labwc --reconfigure` veste a sessão no instante.
/// `perfil` vazio = manter o atual (a chamada do spin de velocidade).
#[cfg(feature = "gui")]
fn aplica_ponteiro(perfil: &str, spin: &gtk4::SpinButton) {
    let rc = std::fs::read_to_string(caminho_rcxml()).unwrap_or_default();
    let atual = craft_prefs::ler_ponteiro(&rc).unwrap_or_else(craft_prefs::PerfilPonteiro::padrao);
    let novo = craft_prefs::PerfilPonteiro {
        accel: if perfil.is_empty() { atual.accel.clone() } else { perfil.to_string() },
        speed: format!("{:.1}", spin.value()),
    };
    let texto = match craft_prefs::escreve_ponteiro(&rc, &novo) {
        Ok(t) => t,
        Err(e) => {
            toast(&format!("O mouse não foi aplicado: {e}"));
            return;
        }
    };
    if let Err(e) = craft_prefs::escreve_atomico(&caminho_rcxml(), &texto) {
        toast(&format!("O rc.xml não pôde ser escrito: {e}"));
        return;
    }
    let _ = std::process::Command::new("labwc").arg("--reconfigure").status();
    toast(&format!(
        "Mouse: {} · velocidade {} — aplicado na hora",
        if novo.accel == "flat" { "Linear (competitivo)" } else { "Adaptativo" },
        novo.speed
    ));
}

/// E192 T4 — A SAÍDA VIVA do wlr-randr (a lista é DINÂMICA: nenhum nome de
/// saída hardcoded — DP-*/HDMI-*/eDP-* e o que vier).
#[cfg(feature = "gui")]
#[derive(Clone, Debug)]
struct Saida {
    nome: String,
    modo: String,
    pos: String,
    scale: String,
    transform: String,
    adaptive: String,
}

/// o censo das saídas conectadas (o MESMO parser de duas gerações do
/// craft-display: o 'Current mode:' da 0.4 e a marca '(current)' da 0.5).
#[cfg(feature = "gui")]
fn saidas_vivas() -> Vec<Saida> {
    let Ok(out) = std::process::Command::new("wlr-randr").output() else {
        return Vec::new();
    };
    let texto = String::from_utf8_lossy(&out.stdout).to_string();
    let mut vivas: Vec<Saida> = Vec::new();
    let mut cur: Option<Saida> = None;
    for linha in texto.lines() {
        let t = linha.trim();
        if t.ends_with('"') && t.contains(' ') {
            if let Some(s) = cur.take() {
                if !s.modo.is_empty() {
                    vivas.push(s);
                }
            }
            let nome = t.split_whitespace().next().unwrap_or("").to_string();
            if !nome.is_empty() {
                cur = Some(Saida {
                    nome,
                    modo: "-".into(),
                    pos: "-".into(),
                    scale: "-".into(),
                    transform: "normal".into(),
                    adaptive: "disabled".into(),
                });
            }
            continue;
        }
        let Some(s) = cur.as_mut() else { continue };
        if let Some(v) = t.strip_prefix("Enabled:") {
            if v.trim() != "yes" {
                // a desligada não é escolha de VRR — a linha é descartada
                cur = None;
            }
        } else if t.starts_with("Current mode:") || t.contains("(current)") {
            let mut modo = String::new();
            for tok in t.split_whitespace() {
                if tok.contains('x') && tok.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                    modo = tok.trim_end_matches("px,").to_string();
                }
                if tok.contains('@') {
                    modo = format!("{modo}@{}", tok);
                }
            }
            s.modo = modo;
        } else if let Some(v) = t.strip_prefix("Position:") {
            s.pos = v.trim().to_string();
        } else if let Some(v) = t.strip_prefix("Scale:") {
            s.scale = v.trim().to_string();
        } else if let Some(v) = t.strip_prefix("Transform:") {
            s.transform = v.trim().to_string();
        } else if let Some(v) = t.strip_prefix("Adaptive sync:") {
            s.adaptive = v.trim().to_string();
        }
    }
    if let Some(s) = cur.take() {
        if !s.modo.is_empty() {
            vivas.push(s);
        }
    }
    vivas
}

/// E192 T4 — O VRR DA SAÍDA APLICADO NA HORA: a linha canônica com o novo
/// estado entra no displays.conf (substitui a linha da MESMA saída; nova
/// saída ganha linha), a escrita é ATÔMICA e o craft-display apply veste
/// TODAS as saídas no instante (o MESMO caminho do boot).
#[cfg(feature = "gui")]
fn aplica_vrr(saida: &Saida, ligado: bool) {
    let conf = std::fs::read_to_string(caminho_displays()).unwrap_or_default();
    let estado = if ligado { "enabled" } else { "disabled" };
    let linha = craft_prefs::linha_display(
        &saida.nome,
        &saida.modo,
        &saida.pos,
        &saida.scale,
        &saida.transform,
        estado,
    );
    let novo = craft_prefs::define_linha_display(&conf, &linha);
    if let Err(e) = craft_prefs::escreve_atomico(&caminho_displays(), &novo) {
        toast(&format!("O displays.conf não pôde ser escrito: {e}"));
        return;
    }
    // a aplicação imediata é o caminho CANÔNICO da casa (o apply do boot)
    let _ = std::process::Command::new("craft-display").arg("apply").status();
    toast(&format!(
        "{}: Adaptive Sync {} — aplicado e salvo nos próximos boots",
        saida.nome,
        if ligado { "ligado" } else { "desligado" }
    ));
}

/// o lançamento das ferramentas dedicadas (desapegado: o fim do prefs não
/// mata a ferramenta que abriu).
#[cfg(feature = "gui")]
fn solta(cmd: &str, args: &[String]) {
    if std::process::Command::new(cmd).args(args).spawn().is_err() {
        toast(&format!("O {cmd} não está instalado nesta máquina"));
    }
}

/// o toast da casa (o notify-send veste a central swaync da sessão).
#[cfg(feature = "gui")]
fn toast(msg: &str) {
    let _ = std::process::Command::new("notify-send")
        .args(["-a", "Elite", "-u", "normal", "-t", "5000", "Preferências", msg])
        .status();
}
