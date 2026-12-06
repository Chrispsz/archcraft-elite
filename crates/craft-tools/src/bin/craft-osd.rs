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
// ═════════════════════════════════════════════════════════════════════════

/// a duração DEFAULT (a régua do swayosd da casa: menos de 1 segundo)
#[cfg(feature = "gui")]
const MS_PADRAO: u64 = 900;

#[cfg(not(feature = "gui"))]
fn main() {
    eprintln!("craft-osd: o OSD precisa da feature 'gui' (o CI do pacote liga — a lei L6)");
    std::process::exit(1);
}

#[cfg(feature = "gui")]
fn main() {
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
    // o parse: <texto> [ícone] [--ms N] — a flag viaja em QUALQUER posição
    let mut texto = String::new();
    let mut icone = String::from("camera-photo-symbolic");
    let mut ms = MS_PADRAO;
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

    // sem Wayland/layer-shell a queda honesta (o aviso NUNCA bloqueia):
    // o texto no stderr e exit 0 — o chamador segue com o notify de sempre
    if std::env::var("WAYLAND_DISPLAY").is_err() {
        eprintln!("craft-osd: {texto}");
        return;
    }
    if !gtk4_layer_shell::is_supported() {
        eprintln!("craft-osd: {texto}");
        return;
    }

    uso_gui(texto, icone, ms);
}

/// O CORPO COM GUI: a janela Overlay não-intrusiva que morre no timer.
#[cfg(feature = "gui")]
fn uso_gui(texto: String, icone: String, ms: u64) {
    use gtk4::prelude::*;
    use gtk4_layer_shell::LayerShell;

    let app = gtk4::Application::new(
        Some("elite.craft.Osd"),
        gtk4::gio::ApplicationFlags::NON_UNIQUE,
    );
    {
        let texto = texto.clone();
        let icone = icone.clone();
        app.connect_activate(move |app| {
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
            // âncora TOP|CENTER: na cara do dono, acima da top bar (o
            // OSD é o aviso de UMA linha — o espaço da mensagem curta)
            win.set_anchor(gtk4_layer_shell::Edge::Top, true);
            win.set_anchor(gtk4_layer_shell::Edge::Left, false);
            win.set_anchor(gtk4_layer_shell::Edge::Right, false);
            win.set_anchor(gtk4_layer_shell::Edge::Bottom, false);
            win.set_exclusive_zone(-1); // não empurra ninguém: flutua
            // (2) a região de entrada VAZIA: o input_region da GdkSurface
            // vira o conjunto vazio (o cairo_region_nil do GDK — a
            // superfície pinta, o ponteiro ATRAVESSA)
            gtk4::prelude::NativeExt::realize(&win); // o 0.11 ambigua Native×Widget — o nome qualificado veste
            if let Some(gdk_win) = win.surface() {
                let regiao = gtk4::cairo::Region::create();
                gdk_win.set_input_region(Some(&regiao)); // click-through de verdade
            }

            // o CORPO: a pílula (ícone + texto) com a pele da casa
            craft_tools::load_css();
            let linha = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
            linha.set_widget_name("osdpill");
            linha.set_margin_top(10);
            linha.set_margin_bottom(10);
            linha.set_margin_start(18);
            linha.set_margin_end(18);
            let img = gtk4::Image::from_icon_name(&icone);
            img.set_icon_size(gtk4::IconSize::Large);
            linha.append(&img);
            let lbl = gtk4::Label::new(Some(&texto));
            lbl.set_widget_name("osdlabel");
            lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            lbl.set_max_width_chars(48);
            linha.append(&lbl);
            win.set_child(Some(&linha));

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
