// ═════════════════════════════════════════════════════════════════════════
// craft-osd (F29 T5 · 1.0-149) — O OSD NÃO-INTRUSIVO DA CASA.
// O RELATO DO DUMP 148: o craft-shot gravava o arquivo em ~/Pictures
// (shot-*.png) com exit 0 e o dono NÃO VIA NADA na tela — o notify-send
// da casa depende da central swaync (a notificação de 2s some no bolso
// das janelas), nenhum aviso VISUAL na cara do dono.
//
// O CONTRATO (a diretriz do dono, palavra por palavra — o ajuste 2 do
// plano F29): a janela layer-shell do OSD usa KeyboardMode::None E a
// REGIÃO DE ENTRADA VAZIA (input region) — o OSD NUNCA rouba o foco de
// teclado NEM bloqueia cliques na tela durante a captura (click-through
// de verdade: o ponteiro atravessa a superfície do OSD como se ela não
// existisse; o teclado NUNCA chega — o None do layer-shell é a lei do
// protocolo, a região vazia é a lei do ponteiro).
//
// A GRAMÁTICA:
//   uso: craft-osd <texto> [ícone] [--ms N]
//   · <texto>     a mensagem de UMA linha (o aviso da captura)
//   · [ícone]     o nome do ícone GTK (default: camera-photo-symbolic)
//   · --ms N      a duração em ms (default 900 — menos de 1 segundo,
//                 a mesma régua do swayosd da casa)
//   A janela nasce na camada Overlay, âncora TOP|CENTER (acima da top
//   bar, na cara do dono), pinta o texto com o Design System da casa
//   e MORRE sozinha no timer (nenhum clique, nenhum Esc, nenhum foco —
//   o processo sai limpo).
//
// O COMPOSITOR é o juiz: sem layer-shell (ou sem Wayland) o processo
// veste a queda honesta — o texto no stderr e exit 0 (o aviso NUNCA
// bloqueia o chamador; o craft-shot segue com o notify de sempre).
//
// F31 — A LIÇÃO DO Coredump DUPLO (dump-elite-150: SIGABRT às
// 17:05:07 e 17:06:12 — TODO print da sessão do dono nascia morto):
// o is_supported() de era corria em main ANTES do GtkApplication
// inicializar o GTK — o macro assert_initialized_main_thread do
// gtk4-layer-shell veste PÂNICO, o panic="abort" (E151) veste SIGABRT
// e o coredump caía no journal SEM janela nenhuma. Os irmãos que nunca
// morreram (barra/dock) o chamam DENTRO do activate, DEPOIS do startup
// do GtkApplication (que inicializa o GTK); a casa veste a MESMA ordem:
// em main só o juízo BARATO do env (WAYLAND_DISPLAY), o juízo de
// camada vive no primeiro instante em que ele é LEGAL — o activate.
// ═════════════════════════════════════════════════════════════════════════

/// a duração DEFAULT (a régua do swayosd da casa: menos de 1 segundo)
#[cfg(feature = "gui")]
const MS_PADRAO: u64 = 900;

/// F31 — o papel da casa para o pânico de produção (~/.cache/elite/
/// osd.log): com panic="abort" (E151) TODO pânico veste SIGABRT sem réu
/// no papel — o hook escreve a localização ANTES do abort (a MESMA
/// gramática da barra e da dock: set_hook não impede o abort, ele o
/// DOCUMENTA — o próximo core nasce com o backtrace da casa escrito).
#[cfg(feature = "gui")]
fn log_linha(msg: &str) {
    use std::io::Write;
    let base = std::env::var("XDG_CACHE_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::path::PathBuf::from(
                std::env::var("HOME").unwrap_or_else(|_| "/root".into()),
            )
            .join(".cache")
        });
    let _ = std::fs::create_dir_all(base.join("elite"));
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(base.join("elite/osd.log"))
    {
        let agora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{agora}] {msg}");
    }
}

#[cfg(not(feature = "gui"))]
fn main() {
    eprintln!("craft-osd: o OSD precisa da feature 'gui' (o CI do pacote liga — a lei L6)");
    std::process::exit(1);
}

#[cfg(feature = "gui")]
fn main() {
    // F31 — a evidência antes de tudo: o pânico de produção deixa a
    // localização no papel ANTES do abort (a lição dos DOIS coredumps
    // mudos do dump-150: SIGABRT no journal, réu em lugar nenhum)
    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log_linha(&format!(
            "PÂNICO NO OSD (o abort segue — F31 veste a evidência): {info}"
        ));
        anterior(info);
    }));

    let args: Vec<String> = std::env::args().skip(1).collect();
    if craft_tools::pede_ajuda(
        &args,
        "uso: craft-osd <texto> [ícone] [--ms N] — o OSD não-intrusivo da casa\n\
         \x20  a janela Overlay nasce TOP|CENTER com KeyboardMode::None e região\n\
         \x20  de entrada VAZIA (click-through de verdade: o OSD nunca rouba o\n\
         \x20  foco de teclado nem bloqueia cliques) e morre no timer (--ms,\n\
         \x20  default 900ms — a régua do swayosd da casa).\n\
         \x20  -h | --help | uso  este papel",
    ) {
        return;
    }
    // o parse: <texto> [ícone] [--ms N] [--bar N] — as flags viajam em
    // QUALQUER posição. v177 — o --bar N (0..150) acrescenta a BARRA DE
    // PROGRESSO sob o texto (a régua do volume: o elite-select vol passa
    // o percentual vivo — o OSD do volume lê-se como barra, não só número)
    let mut texto = String::new();
    let mut icone = String::from("camera-photo-symbolic");
    let mut ms = MS_PADRAO;
    let mut barra: Option<f64> = None;
    let mut i = 0usize;
    while i < args.len() {
        let a = &args[i];
        if a == "--ms" {
            if let Some(v) = args.get(i + 1) {
                if let Ok(n) = v.trim().parse::<u64>() {
                    ms = n.clamp(200, 60_000);
                    i += 2;
                    continue;
                }
            }
            eprintln!("craft-osd: --ms pede um número (200..60000)");
            std::process::exit(2);
        }
        if let Some(resto) = a.strip_prefix("--ms=") {
            if let Ok(n) = resto.trim().parse::<u64>() {
                ms = n.clamp(200, 60_000);
                i += 1;
                continue;
            }
            eprintln!("craft-osd: --ms= pede um número (200..60000)");
            std::process::exit(2);
        }
        if a == "--bar" {
            if let Some(v) = args.get(i + 1) {
                if let Ok(n) = v.trim().parse::<f64>() {
                    barra = Some(n.clamp(0.0, 150.0));
                    i += 2;
                    continue;
                }
            }
            eprintln!("craft-osd: --bar pede um número (0..150 — o percentual do volume)");
            std::process::exit(2);
        }
        if let Some(resto) = a.strip_prefix("--bar=") {
            if let Ok(n) = resto.trim().parse::<f64>() {
                barra = Some(n.clamp(0.0, 150.0));
                i += 1;
                continue;
            }
            eprintln!("craft-osd: --bar= pede um número (0..150)");
            std::process::exit(2);
        }
        if texto.is_empty() {
            texto = a.clone();
        } else if icone == "camera-photo-symbolic" {
            icone = a.clone();
        }
        i += 1;
    }
    if texto.is_empty() {
        eprintln!("craft-osd: falta o texto (uso: craft-osd <texto> [ícone] [--ms N])");
        std::process::exit(2);
    }

    // o juízo BARATO que nunca toca GTK: o env de Wayland (sem display o
    // Application levantaria GTK à toa para cair no stderr — a porta de
    // era segue valendo em main)
    if std::env::var("WAYLAND_DISPLAY").is_err() {
        eprintln!("craft-osd: {texto}");
        return;
    }
    // F31 — O SOQUETE QUE NÃO EXISTE também é queda honesta (o cinto da
    // prova da porteira: WAYLAND_DISPLAY de valor QUEBRADO não passa o
    // Application adiante — o startup do GTK abriria o display à toa,
    // falharia no 'cannot open display' e o processo morreria em exit 1
    // (o GTK termina o programa no gtk_init falho — sem NENHUM caminho
    // de volta ao Rust). A sonda é de SOQUETE puro: o caminho absoluto
    // é julgado direto, o nome relativo vive no XDG_RUNTIME_DIR de
    // quem logou (a gramática do Wayland de sempre) — o connect de
    // UnixStream SEM GTK nenhum: o display morto cai no stderr com
    // exit 0 (o aviso NUNCA bloqueia o chamador)
    if !socket_wayland_vivo() {
        eprintln!("craft-osd: {texto}");
        return;
    }

    uso_gui(texto, icone, ms, barra);
}

/// F31 — a sonda do soquete do compositor SEM tocar GTK: `true` = o
/// WAYLAND_DISPLAY responde na porta de sempre (o Application pode
/// nascer); `false` = display morto (queda honesta em main, exit 0).
/// Um connect de UnixStream fecha na hora (o Wayland fala "oi" ao
/// conectar) — sem tempo de espera, sem dependência, sem pânico.
#[cfg(feature = "gui")]
fn socket_wayland_vivo() -> bool {
    use std::os::unix::net::UnixStream;
    let Ok(nome) = std::env::var("WAYLAND_DISPLAY") else {
        return false;
    };
    if nome.is_empty() {
        return false;
    }
    let caminho = if nome.starts_with('/') {
        std::path::PathBuf::from(&nome)
    } else {
        let Ok(base) = std::env::var("XDG_RUNTIME_DIR") else {
            return false;
        };
        if base.is_empty() {
            return false;
        }
        std::path::PathBuf::from(base).join(&nome)
    };
    UnixStream::connect(&caminho).is_ok()
}

/// O CORPO COM GUI: a janela Overlay não-intrusiva que morre no timer.
/// v177 — A POSIÇÃO É ABAIXO DA BARRA (a prova do fechamento-176: o OSD
/// colado em y≈10 TAPAVA o relógio da top bar — a âncora Top + a margem
/// de 44px desce o cartão para o vão LIMPO entre a barra e as janelas)
/// e o --bar N acrescenta a régua de progresso do volume.
#[cfg(feature = "gui")]
fn uso_gui(texto: String, icone: String, ms: u64, barra: Option<f64>) {
    use gtk4::prelude::*;
    use gtk4_layer_shell::LayerShell;

    let app = gtk4::Application::new(
        Some("elite.craft.Osd"),
        gtk4::gio::ApplicationFlags::NON_UNIQUE,
    );
    {
        let texto = texto.clone();
        let icone = icone.clone();
        let barra = barra.clone();
        app.connect_activate(move |app| {
            // F31 — O JUÍZO DE CAMADA VIVE NO ACTIVATE (a cura dos
            // coredumps do dump-150): o is_supported() aqui corre
            // DEPOIS do startup do GtkApplication — o GTK já está de pé
            // e o macro assert do gtk4-layer-shell cala. A barra e a
            // dock (os irmãos que nunca morreram) seguem ESTA ordem;
            // sem layer-shell a queda honesta de sempre: o texto no
            // stderr e o quit limpo (o aviso NUNCA bloqueia o chamador)
            if !gtk4_layer_shell::is_supported() {
                eprintln!("craft-osd: {texto}");
                app.quit();
                return;
            }
            let win = gtk4::ApplicationWindow::new(app);
            win.set_widget_name("osdwin");
            // ── AS DUAS LEIS DO NÃO-INTRUSIVO (o ajuste 2 do plano F29) ──
            // (1) KeyboardMode::None: a superfície NUNCA recebe teclado —
            //     o layer-shell entrega o teclado ao cliente focado de
            //     sempre (o protocolo wlr-layer-shell: None = o input de
            //     teclado não passa por ESTA superfície EM NENHUM
            //     instante; o foco do dono segue onde estava);
            // (2) A REGIÃO DE ENTRADA VAZIA: o input region da superfície
            //     é o conjunto VAZIO (cairo_region de nada) — o ponteiro
            //     ATRAVESSA a janela do OSD como se ela não existisse:
            //     click-through de verdade (o clique da captura que segue
            //     o OSD nunca é engolido pela pílula de aviso).
            win.init_layer_shell();
            win.set_layer(gtk4_layer_shell::Layer::Overlay);
            win.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::None);
            win.set_namespace(Some("craft-osd"));
            // âncora TOP|CENTER ABAIXO DA BARRA (v177: o margin_top de
            // 44px desce o cartão do relógio — a barra da casa mede ~28px
            // e o respiro de 16px segue a régua RESPIRO_MENU)
            win.set_anchor(gtk4_layer_shell::Edge::Top, true);
            win.set_anchor(gtk4_layer_shell::Edge::Left, false);
            win.set_anchor(gtk4_layer_shell::Edge::Right, false);
            win.set_anchor(gtk4_layer_shell::Edge::Bottom, false);
            win.set_margin(gtk4_layer_shell::Edge::Top, 44);
            win.set_exclusive_zone(-1); // não empurra ninguém: flutua
            // (2) a região de entrada VAZIA veste NO REALIZE DE VERDADE
            // (F31 — a lição do mesmo dump: o realize MANUAL de era —
            // gtk_native_realize direto — é um no-op ANTES do surface
            // existir: o C cria a superfície no realize DO WIDGET, não
            // no realize do Native; o de era avisava no stderr e a
            // região nunca era aplicada — o click-through de papel).
            // No sinal 'realize' o class-handler JÁ criou a superfície:
            // o handler da casa veste o conjunto vazio no instante
            // certo de cada nascimento (re-realize incluído)
            win.connect_realize(move |w| {
                if let Some(gdk_win) = w.surface() {
                    let regiao = gtk4::cairo::Region::create();
                    gdk_win.set_input_region(Some(&regiao)); // click-through de verdade
                }
            });

            // o CORPO: a pílula (ícone + texto [+ régua]) com a pele da
            // casa — v177: o CARTÃO é a COLUNA (a régua nasce DENTRO da
            // pele, a linha de cima carrega o par ícone+rótulo)
            craft_tools::load_css();
            let coluna = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
            coluna.set_widget_name("osdpill");
            coluna.set_margin_top(10);
            coluna.set_margin_bottom(10);
            coluna.set_margin_start(18);
            coluna.set_margin_end(18);
            let linha = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
            let img = gtk4::Image::from_icon_name(&icone);
            img.set_icon_size(gtk4::IconSize::Large);
            linha.append(&img);
            let lbl = gtk4::Label::new(Some(&texto));
            lbl.set_widget_name("osdlabel");
            lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            lbl.set_max_width_chars(48);
            linha.append(&lbl);
            coluna.append(&linha);
            // v177 — A RÉGUA DO VOLUME (o --bar N do elite-select: o
            // progresso 0..100 com o teto de 150 respeitado — acima de
            // 100 a régua enche e o número segue no rótulo)
            if let Some(pct) = barra {
                let regua = gtk4::ProgressBar::new();
                regua.set_widget_name("osdbar");
                regua.set_fraction((pct / 100.0).clamp(0.0, 1.0));
                regua.set_show_text(false);
                regua.set_hexpand(true);
                regua.set_valign(gtk4::Align::Center);
                coluna.append(&regua);
            }
            win.set_child(Some(&coluna));

            // o TIMER: a janela morre sozinha (nenhum clique, nenhum Esc,
            // nenhum foco — o processo sai limpo no mesmo instante). O
            // quit mora NO PRÓPRIO main loop do GTK (a main thread de
            // sempre — o timer acorda na mesma thread do activate e o
            // app cai com o unmap limpo; o processo sai com o exit code
            // do run_with_args)
            {
                let app_para_quitar = app.clone();
                gtk4::glib::timeout_add_local_once(
                    std::time::Duration::from_millis(ms),
                    move || {
                        app_para_quitar.quit();
                    },
                );
            }
            win.present();
        });
    }
    // o app roda NA MAIN THREAD de sempre (a lei do GTK): o run devolve
    // quando o timer mandou o quit — o processo morre com o unmap limpo
    let _ = app.run_with_args::<&str>(&[]);
    std::process::exit(0);
}
