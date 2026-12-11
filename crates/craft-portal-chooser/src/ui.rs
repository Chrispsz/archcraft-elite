// ═════════════════════════════════════════════════════════════════════════
// craft-portal-chooser · ui.rs (F33) — A JANELA DO SELETOR DO PORTAL
// ═════════════════════════════════════════════════════════════════════════
// A pele da escolha: uma janela de camada Overlay CENTRALIZADA (a mesma
// escola do craft-pick — Layer::Overlay, SEM âncoras: o layer-shell
// centraliza sozinho no output) com o teclado EXCLUSIVO dela (a
// diferença do pick: o seletor do portal nasce DE UM PEDIDO do app —
// o Esc, as setas e o texto digitado são da janela POR DESENHO) e o
// card da casa na mão: a folha mestra embutida (elite-core::
// THEME_CSS) com o override LIVRE do dono (~/.config/elite/
// portal-chooser.css — a mestra nunca sai, o override soma por baixo
// do cascade, o dono vence em empate).
//
// O QUE O DONO VÊ: o filtro de sempre no topo (digita e a lista afina
// na hora — Enter confirma, Esc cancela), a lista de fontes com o
// ícone de 36px de cada uma (monitores vestem a escada do display,
// janelas vestem o ícone REAL do app resolvido pelo título →
// .desktop) e o rodapé de AÇÃO: Gravar Tela / Gravar Janela com o
// estado vivo da gravação no rótulo — quando um gsr já roda, os
// botões viram "Parar gravação" e o rótulo mostra o arquivo em curso
// (a gravação e o compartilhamento moram na MESMA janela: o pedido de
// compartilhar e o gesto de gravar são UM movimento só do dono).
// ═════════════════════════════════════════════════════════════════════════

use std::rc::Rc;
use std::sync::mpsc::Sender;

use gtk4::prelude::*;

use crate::{
    casa_filtro, gravacao_ativa, home_dir, icone_para_titulo, inicia_gravacao, para_gravacao,
    pidfile_gravacao, varre_desktops_icones, EntradaPortal,
};

/// A largura do card (a régua do pick de lista longa — 560px).
const LARGURA: i32 = 560;
/// O tamanho do ícone de cada linha (36px — o pedido da frente).
const ICONE: i32 = 36;

/// O veredito da janela para o main (o canal é a ÚNICA ponte — o
/// processo decide o exit code DELE, nunca o GTK): a linha ESCOLHIDA
/// viaja verbatim para a stdout; a ação de gravação NÃO imprime nada
/// (o portal fica sem resposta — o pedido do app falha LIMPO, que é
/// a escolha explícita do dono); o cancelar é a ausência de resposta.
pub(super) enum Acao {
    /// a fonte escolhida (a linha original, byte a byte) → stdout + 0.
    Escolheu(String),
    /// um botão de gravação agiu: true = a ação nasceu (exit 0),
    /// false = a ação FALHOU com voz no stderr (exit 1 — o papel
    /// nunca mente o desfecho).
    Gravou(bool),
    /// Esc/clique fora/fecho — o cancelar de contrato (exit 1).
    Cancelou,
}

/// A PORTA DO MAIN: monta o app, corre o loop e MORRE com o código
/// do veredito (nenhum caminho espera o GTK — a lição E150 do pick:
/// o processo nunca fica zumbi pendurado na janela esquecida).
pub fn abre(entradas: &[EntradaPortal]) -> ! {
    let app = gtk4::Application::new(
        Some("elite.craft.PortalChooser"),
        gtk4::gio::ApplicationFlags::NON_UNIQUE,
    );
    let (tx, rx) = std::sync::mpsc::channel::<Acao>();
    {
        let tx = tx.clone();
        let entradas = entradas.to_vec();
        app.connect_activate(move |app| build(app, &entradas, &tx));
    }
    // os argumentos são do SELETOR, não do GLib (a lição 1.0-108 do
    // pick: o parser do GLib recusaria o que a casa já consumiu)
    let codigo = app.run_with_args::<&str>(&[]);
    // o veredito com PRAZO CURTO (a resposta nasce ANTES do close da
    // janela — quando o run() devolve, o canal já tem o que houver; o
    // teto de 250ms é a rede da corrida de escalonamento. Sem ele, o
    // app que MORREU NA PORTA (sem display GDK o run volta SEM ativar
    // nenhuma janela) deixava o recv() esperando PARA SEMPRE — o
    // zumbi de headless que a casa não perdoa; o código != 0 do run
    // selha o exit 1 do lado de cá)
    let resposta = rx.recv_timeout(std::time::Duration::from_millis(250)).ok();
    if resposta.is_none() {
        // o ExitCode do glib fala por get() (o valor cru diz o basta)
        let rc = codigo.get();
        eprintln!("craft-portal-chooser: a janela não nasceu (run rc={rc}; display/Wayland ausente?)");
    }
    match resposta {
        Some(Acao::Escolheu(linha)) => {
            // o contrato do portal: a linha escolhida VERBATIM na stdout
            println!("{linha}");
            std::process::exit(0);
        }
        Some(Acao::Gravou(true)) => std::process::exit(0),
        Some(Acao::Gravou(false)) => std::process::exit(1),
        Some(Acao::Cancelou) | None => std::process::exit(1),
    }
}

/// A PELE AUTOCONTIDA (a MESMA gramática do craft-dock: a folha
/// mestra do elite-core embutida + o override LIVRE do dono somado —
/// ~/.config/elite/portal-chooser.css — a mestra nunca sai, o dono
/// vence em empate, a casa nunca fica pelada).
fn carrega_css() {
    let mestra = elite_core::THEME_CSS;
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| home_dir().join(".config"));
    let css = std::fs::read_to_string(base.join("elite/portal-chooser.css"))
        .map(|extra| format!("{mestra}\n{extra}"))
        .unwrap_or_else(|_| mestra.to_string());
    let provider = gtk4::CssProvider::new();
    provider.load_from_data(&css);
    if let Some(disp) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &disp,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_USER,
        );
    }
}

/// A ESCADA DO ÍCONE (a gramática da dock, versão seletor): o
/// PRIMEIRO nome que o TEMA do display conhece veste; o
/// use_fallback do Image cobre o resto (o glifo de imagem ausente é
/// mais honesto que um retângulo vazio).
fn veste_escada(img: &gtk4::Image, tema: Option<&gtk4::IconTheme>, escada: &[&str]) {
    img.set_use_fallback(true);
    if let Some(tema) = tema {
        for nome in escada {
            if tema.has_icon(nome) {
                img.set_icon_name(Some(nome));
                return;
            }
        }
    }
    // nenhum da escada no tema: o primeiro mesmo assim (o fallback
    // interno do Image pinta o glifo honesto de imagem ausente)
    img.set_icon_name(Some(escada[0]));
}

/// O ícone da LINHA: monitores vestem a família do display; janelas
/// vestem o ícone REAL do app (o título → .desktop → Icon=; a escada
/// do glifo executável cobre quem não resolve).
fn icone_da_linha(
    entrada: &EntradaPortal,
    tema: Option<&gtk4::IconTheme>,
    mapa_desktops: &[(String, String)],
) -> gtk4::Image {
    let img = gtk4::Image::new();
    img.set_pixel_size(ICONE);
    if entrada.eh_monitor {
        veste_escada(
            &img,
            tema,
            &[
                "video-display-symbolic",
                "video-display",
                "preferences-desktop-display",
                "computer",
            ],
        );
        return img;
    }
    // a janela: o título resolve o app de verdade…
    if let Some(icone) = icone_para_titulo(&entrada.titulo, mapa_desktops) {
        if tema.is_some_and(|t| t.has_icon(&icone)) {
            img.set_icon_name(Some(&icone));
            return img;
        }
        // o nome não está no tema mas pode ser CAMINHO (o ícone extraído
        // do AppImage do craft-appimage viaja ABSOLUTO no Icon=)
        let p = std::path::Path::new(&icone);
        if p.is_file() {
            img.set_from_file(Some(p));
            return img;
        }
    }
    // …e a escada do glifo honesto cobre quem não veste nada
    veste_escada(&img, tema, &["application-x-executable"]);
    img
}

/// O BOTÃO DO RODAPÉ DE AÇÃO (a cara compartilhada dos dois): o
/// ícone da escada + o rótulo do verbo, SEM moldura — o card é quem
/// veste, o botão é o gesto.
fn botao_de_acao(tema: Option<&gtk4::IconTheme>, escada: &[&str], rotulo: &str) -> gtk4::Button {
    let botao = gtk4::Button::new();
    // a classe da casa (a pele do rodapé: o gesto do dono com o
    // hover de UM degrau — ver #portalwin button.acoes na mestra)
    botao.add_css_class("acoes");
    let caixa = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let img = gtk4::Image::new();
    veste_escada(&img, tema, escada);
    caixa.append(&img);
    let texto = gtk4::Label::new(Some(rotulo));
    caixa.append(&texto);
    botao.set_child(Some(&caixa));
    botao.set_hexpand(true);
    botao
}

/// O ESTADO VIVO da lista (as linhas na ordem do portal, o índice da
/// linha .selecionado das setas — o filtro esconde linhas, o índice
/// anda SÓ pelas visíveis).
struct Estado {
    linhas: Vec<gtk4::ListBoxRow>,
    entradas: Vec<EntradaPortal>,
    escolhido: usize,
}

/// A CONSTRUÇÃO da janela (o build do pick, vestida para o portal).
fn build(app: &gtk4::Application, entradas: &[EntradaPortal], tx: &Sender<Acao>) {
    carrega_css();
    let win = gtk4::ApplicationWindow::new(app);
    win.set_widget_name("portalwin");
    win.set_title(Some("Compartilhar tela — Archcraft Elite"));
    if gtk4_layer_shell::is_supported() {
        use gtk4_layer_shell::LayerShell;
        win.init_layer_shell();
        win.set_layer(gtk4_layer_shell::Layer::Overlay);
        // SEM âncoras: o layer-shell CENTRALIZA a superfície no output
        // (a lição do pick/calendário — âncora nenhuma é o centro)
        win.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::Exclusive);
        win.set_namespace(Some("craft-portal-chooser"));
    }

    // a altura teto: 60% do monitor (o pedido da frente — a lista
    // longa ROLA dentro do card, a janela jamais engole a tela)
    let mut altura = 480;
    if let Some(disp) = gtk4::gdk::Display::default() {
        let lista = disp.monitors();
        if let Some(mon) = lista.item(0).and_downcast::<gtk4::gdk::Monitor>() {
            let geo = mon.geometry();
            let teto = (geo.height() * 60 / 100).max(240);
            altura = teto.min(560);
        }
    }
    win.set_default_size(LARGURA, altura);

    // o corpo do card
    let corpo = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    corpo.set_margin_top(12);
    corpo.set_margin_bottom(12);
    corpo.set_margin_start(12);
    corpo.set_margin_end(12);

    // o FILTRO: o foco nasce AQUI (o dedo do dono já digita)
    let busca = gtk4::Entry::new();
    busca.set_placeholder_text(Some("Digite para filtrar — Enter compartilha, Esc cancela"));

    // a LISTA das fontes (a ordem que o portal escreveu — o dono vê
    // primeiro o que o portal listou primeiro, nada é reordenado)
    let lista = gtk4::ListBox::new();
    lista.set_selection_mode(gtk4::SelectionMode::None);
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_child(Some(&lista));
    scroll.set_hscrollbar_policy(gtk4::PolicyType::Never);
    scroll.set_propagate_natural_width(true);
    scroll.set_vexpand(true);

    // o índice nome→ícone dos .desktops da casa (o ícone REAL das
    // janelas — varre o disco UMA vez, na mão do build)
    let mapa_desktops = varre_desktops_icones(&home_dir());
    let tema = gtk4::gdk::Display::default()
        .as_ref()
        .map(gtk4::IconTheme::for_display);

    let estado = Rc::new(std::cell::RefCell::new(Estado {
        linhas: Vec::new(),
        entradas: entradas.to_vec(),
        escolhido: 0,
    }));

    // ── OS GESTOS DA JANELA (Esc, foco perdido, fecho) ───────────────
    let ja_respondeu = Rc::new(std::cell::Cell::new(false));
    let nasceu = Rc::new(std::cell::RefCell::new(std::time::Instant::now()));

    // a PORTA ÚNICA de resposta (quem responde primeiro fecha a casa —
    // o Esc, o clique-fora, o fecho e o Enter nunca disputam a saída)
    let responde = {
        let tx = tx.clone();
        let ja = ja_respondeu.clone();
        let win = win.clone();
        Rc::new(move |acao: Acao| {
            if ja.get() {
                return;
            }
            ja.set(true);
            let _ = tx.send(acao);
            win.close();
        })
    };

    // ── as LINHAS: uma por fonte, com o ícone, o rótulo e o CLIQUE
    //    (a gramática do pick: o botão DE DENTRO da linha é o gesto —
    //    o clique escolhe DIRETO, o mouse é a primeira classe da casa)
    for entrada in entradas {
        let botao = gtk4::Button::new();
        botao.set_has_frame(false);
        botao.set_hexpand(true);
        let caixa = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
        caixa.set_margin_start(4);
        caixa.set_margin_end(4);
        caixa.append(&icone_da_linha(entrada, tema.as_ref(), &mapa_desktops));
        let rotulo = gtk4::Label::new(Some(&entrada.titulo));
        rotulo.set_halign(gtk4::Align::Start);
        rotulo.set_hexpand(true);
        rotulo.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        caixa.append(&rotulo);
        botao.set_child(Some(&caixa));
        // o CLIQUE escolhe: a linha ORIGINAL no stdout (o contrato
        // verbatim do portal — nem o descasque do id vaza na ponta)
        {
            let responde = responde.clone();
            let original = entrada.original.clone();
            botao.connect_clicked(move |_| {
                responde(Acao::Escolheu(original.clone()));
            });
        }
        let row = gtk4::ListBoxRow::new();
        row.set_child(Some(&botao));
        lista.append(&row);
        estado.borrow_mut().linhas.push(row);
    }

    // A SELEÇÃO VISUAL (a classe da casa — só UMA linha por vez; o
    // None repinta o índice corrente SEM mover — o filtro usa isso
    // depois de vestir a primeira linha viva)
    let pinta_selecionado = {
        let estado = estado.clone();
        let scroll = scroll.clone();
        Rc::new(move |novo: Option<usize>| {
            let mut st = estado.borrow_mut();
            if st.linhas.is_empty() {
                return;
            }
            if let Some(novo) = novo {
                if let Some(row) = st.linhas.get(st.escolhido) {
                    row.remove_css_class("selecionado");
                }
                st.escolhido = novo.min(st.linhas.len() - 1);
            }
            if let Some(row) = st.linhas.get(st.escolhido) {
                row.add_css_class("selecionado");
                // a linha escolhida FICA À VISTA (a lista longa rola
                // atrás dela — o ajuste do scroll é o juiz manual, o
                // ListBox do 0.11 não tem scroll_to da casa)
                let adj = scroll.vadjustment();
                let al = row.allocation();
                let y = al.y() as f64;
                let h = al.height() as f64;
                let topo = adj.value();
                let fim = topo + adj.page_size();
                if y < topo {
                    adj.set_value(y);
                } else if y + h > fim {
                    adj.set_value(y + h - adj.page_size());
                }
            }
        })
    };
    pinta_selecionado(Some(0));

    // ── o rodapé de AÇÃO: gravar TELA / gravar JANELA / estado ─────
    let sep = gtk4::Separator::new(gtk4::Orientation::Horizontal);
    let rodape = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let gravando = gravacao_ativa(&pidfile_gravacao());
    // os DOIS botões vestem a MESMA cara quando um gsr já roda (o
    // verbo dos dois é PARAR — o dono não caça qual botão é o certo:
    // QUALQUER um colhe o recorde)
    let (botao_tela, botao_janela) = if gravando.is_some() {
        (
            botao_de_acao(tema.as_ref(), &["media-playback-stop-symbolic", "media-playback-stop"], "Parar gravação"),
            botao_de_acao(tema.as_ref(), &["media-playback-stop-symbolic", "media-playback-stop"], "Parar gravação"),
        )
    } else {
        (
            botao_de_acao(
                tema.as_ref(),
                &["media-record-symbolic", "media-record", "media-playback-record"],
                "Gravar Tela",
            ),
            botao_de_acao(
                tema.as_ref(),
                &["media-record-symbolic", "media-record", "media-playback-record"],
                "Gravar Janela",
            ),
        )
    };
    let estado_rotulo = gtk4::Label::new(None);
    // a classe da casa (o DIM da informação — o estado da gravação é
    // notícia, não grito: ver #portalwin label.estado na mestra)
    estado_rotulo.add_css_class("estado");
    match &gravando {
        Some(arquivo) => estado_rotulo.set_text(&format!("gravando… {arquivo}")),
        None => estado_rotulo.set_text("gravar não responde ao app — só ao dono"),
    }
    estado_rotulo.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    estado_rotulo.set_hexpand(true);

    // o ESC, as SETAS e o ENTER no FILTRO (o foco mora na busca — o
    // teclado do dono é dela por desenho): as setas andam o
    // .selecionado PELA LISTA VISÍVEL (o filtro manda; a linha
    // escondida nunca recebe o destaque), o Enter confirma a
    // selecionada (ou a primeira viva — o dmenu de sempre da casa)
    {
        let estado = estado.clone();
        let pinta = pinta_selecionado.clone();
        let responde = responde.clone();
        let ec = gtk4::EventControllerKey::new();
        ec.connect_key_pressed(move |_, key, _, _| {
            match key {
                gtk4::gdk::Key::Escape => {
                    responde(Acao::Cancelou);
                    gtk4::glib::Propagation::Stop
                }
                gtk4::gdk::Key::Up | gtk4::gdk::Key::Down => {
                    let visiveis: Vec<usize> = {
                        let st = estado.borrow();
                        st.linhas
                            .iter()
                            .enumerate()
                            .filter(|(_, r)| r.is_visible())
                            .map(|(i, _)| i)
                            .collect()
                    };
                    if let Some(pos) = visiveis
                        .iter()
                        .position(|i| *i == estado.borrow().escolhido)
                    {
                        let alvo = match key {
                            gtk4::gdk::Key::Up => pos.saturating_sub(1),
                            _ => (pos + 1).min(visiveis.len() - 1),
                        };
                        pinta(Some(visiveis[alvo]));
                    } else if let Some(primeiro) = visiveis.first() {
                        pinta(Some(*primeiro));
                    }
                    gtk4::glib::Propagation::Stop
                }
                gtk4::gdk::Key::Return | gtk4::gdk::Key::KP_Enter => {
                    let st = estado.borrow();
                    let alvo = if st
                        .linhas
                        .get(st.escolhido)
                        .is_some_and(gtk4::ListBoxRow::is_visible)
                    {
                        st.escolhido
                    } else {
                        match st.linhas.iter().position(gtk4::ListBoxRow::is_visible) {
                            Some(i) => i,
                            None => {
                                drop(st);
                                responde(Acao::Cancelou); // nada vivo: o cancelar honesto
                                return gtk4::glib::Propagation::Stop;
                            }
                        }
                    };
                    match st.entradas.get(alvo).map(|e| e.original.clone()) {
                        Some(linha) => {
                            drop(st);
                            responde(Acao::Escolheu(linha));
                        }
                        None => {
                            drop(st);
                            responde(Acao::Cancelou);
                        }
                    }
                    gtk4::glib::Propagation::Stop
                }
                _ => gtk4::glib::Propagation::Proceed, // o texto digitado segue para o entry
            }
        });
        busca.add_controller(ec);
    }

    // o ESC da JANELA (a segunda porta do mesmo contrato: o foco pode
    // estar numa linha — o fecho é IMEDIATO desde qualquer lugar)
    {
        let responde = responde.clone();
        let ec = gtk4::EventControllerKey::new();
        ec.connect_key_pressed(move |_, key, _, _| {
            if key == gtk4::gdk::Key::Escape {
                responde(Acao::Cancelou);
                return gtk4::glib::Propagation::Stop;
            }
            gtk4::glib::Propagation::Proceed
        });
        win.add_controller(ec);
    }

    // O CLIQUE FORA = cancelar (a diretriz da frente): a janela de
    // escolha não sobrevive ao palco de outra — a guarda is-active é
    // a VERDADE do compositor e FALSE depois da carência do
    // present() (300ms — o frame 0 do labwc é cortesia, a lição
    // 1.0-108 do pick) é o dono clicando EM OUTRO LUGAR.
    {
        let responde = responde.clone();
        let nasceu = nasceu.clone();
        win.connect_notify_local(Some("is-active"), move |w, _| {
            if w.is_active() {
                return;
            }
            if nasceu.borrow().elapsed() < std::time::Duration::from_millis(300) {
                return; // a carência do present() (o frame 0 é cortesia)
            }
            responde(Acao::Cancelou);
        });
    }

    // o FECHO da janela (o X do teclado do compositor, o alt-f4): sem
    // resposta ainda é o CANCELAR de contrato (stdout calada, exit 1)
    {
        let responde = responde.clone();
        win.connect_close_request(move |_| {
            responde(Acao::Cancelou);
            gtk4::glib::Propagation::Proceed
        });
    }

    // O FILTRO INSTANTÂNEO (a lista afina na hora, case-insensitive
    // pela casa): a linha que não casa SOME; a seleção volta para a
    // primeira viva (o Enter nunca confirma uma linha escondida)
    {
        let estado = estado.clone();
        let pinta = pinta_selecionado.clone();
        busca.connect_changed(move |e| {
            let filtro = e.text().to_string();
            let mut st = estado.borrow_mut();
            for (entrada, row) in st.entradas.iter().zip(st.linhas.iter()) {
                row.set_visible(casa_filtro(&entrada.titulo, &filtro));
            }
            if let Some(primeira) = st.linhas.iter().position(gtk4::ListBoxRow::is_visible) {
                st.escolhido = primeira;
            }
            drop(st);
            pinta(None); // repinta o índice corrente (a primeira viva)
        });
    }

    // OS BOTÕES DE GRAVAÇÃO: não imprimem NADA na stdout (o pedido do
    // app falha limpo — a escolha explícita do dono); a ação nasce no
    // clique e o processo sai com o veredito DELA (0 nasceu, 1 falhou
    // com voz no stderr — o papel nunca mente o desfecho). O estado
    // do gsr é lido UMA vez (o booleano Copy — os DOIS botões vestem)
    let gravando_agora = gravando.is_some();
    {
        let responde = responde.clone();
        botao_tela.connect_clicked(move |_| {
            let ok = if gravando_agora {
                para_gravacao().is_ok()
            } else {
                inicia_gravacao(true).is_ok()
            };
            if !ok {
                eprintln!("craft-portal-chooser: ✖ a ação de gravação da TELA falhou");
            }
            responde(Acao::Gravou(ok));
        });
    }
    {
        let responde = responde.clone();
        botao_janela.connect_clicked(move |_| {
            let ok = if gravando_agora {
                para_gravacao().is_ok()
            } else {
                // o -w focused é o gsr julgando SOZINHO quem tinha o
                // foco — o botão é HONESTO sobre isso no --help
                inicia_gravacao(false).is_ok()
            };
            if !ok {
                eprintln!("craft-portal-chooser: ✖ a ação de gravação da JANELA falhou");
            }
            responde(Acao::Gravou(ok));
        });
    }

    // A MONTAGEM do card
    corpo.append(&busca);
    corpo.append(&scroll);
    corpo.append(&sep);
    rodape.append(&botao_tela);
    rodape.append(&botao_janela);
    rodape.append(&estado_rotulo);
    corpo.append(&rodape);
    win.set_child(Some(&corpo));

    // o foco nasce na BUSCA (o dedo do dono já digita) e o present
    // carimba o nascimento (a carência da guarda is-active)
    busca.grab_focus();
    *nasceu.borrow_mut() = std::time::Instant::now();
    win.present();
}
