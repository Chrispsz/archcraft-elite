// ═════════════════════════════════════════════════════════════════════════
// craft-portal-chooser · ui.rs (F33 · F34) — A JANELA DO SELETOR UNIVERSAL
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
//
// F34 — O SELETOR UNIVERSAL: a MESMA janela (#portalwin) serve o
// modo --pauta (ui::Modo::Pauta): o prompt acima da busca (classe
// .prompto), a dica e a largura escolhidas pelo chamador, as linhas
// com rótulo + subtítulo (classe .subtitulo) e o ícone do item, o
// filtro FUZZY sem acento (item_casa), o contador visíveis/total
// (classe .contador) no lugar do rodapé de gravação — que só existe
// no modo do portal. As setas andam, PageUp/PageDown saltam, Tab/Shift-
// Tab viram Down/Up, o hover do mouse move o .selecionado. As DUAS
// vias moram no MESMO build (um só desenho, um só card).
// ═════════════════════════════════════════════════════════════════════════

use std::rc::Rc;
use std::sync::mpsc::Sender;

use gtk4::prelude::*;

use crate::{
    altura_pauta, botao_de_gravacao_visivel, casa_filtro, escolha_pauta, gravacao_ativa,
    home_dir, icone_para_titulo, inicia_gravacao, item_casa, para_gravacao, pidfile_gravacao,
    varre_desktops_icones, EntradaPortal, ItemPauta, OptsPauta,
};

/// A largura do card (a régua do pick de lista longa — 560px).
const LARGURA: i32 = 560;
/// O tamanho do ícone de cada linha (36px — o pedido da frente).
const ICONE: i32 = 36;

/// O MODO da janela (F34): o pedido do PORTAL de sempre (as linhas
/// Monitor:/Window: e a stdout verbatim) ou o SELETOR UNIVERSAL (a
/// lista do pauta + as flags do chamador). Os dois modos vestem o MESMO
/// card #portalwin.
#[derive(Clone, Debug)]
pub enum Modo {
    /// o contrato do xdg-desktop-portal-wlr (F33 — intocado).
    Portal(Vec<EntradaPortal>),
    /// o seletor universal (F34): os itens da stdin e as opções da argv.
    Pauta(Vec<ItemPauta>, OptsPauta),
}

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
pub fn abre(modo: Modo) -> ! {
    let app = gtk4::Application::new(
        Some("elite.craft.PortalChooser"),
        gtk4::gio::ApplicationFlags::NON_UNIQUE,
    );
    let (tx, rx) = std::sync::mpsc::channel::<Acao>();
    {
        let tx = tx.clone();
        let modo = Rc::new(modo);
        app.connect_activate(move |app| build(app, &modo, &tx));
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

/// A ESCADA HONESTA de quem não veste nada (o glifo do executável —
/// a última morada do ícone de item sem rosto).
const ESCADA_EXECUTAVEL: &[&str] = &["application-x-executable"];

/// O MODELO DE ÍCONE da linha (F34 — as duas vias no mesmo molde): a
/// escada de nomes do tema (o monitor, o glifo honesto) OU o nome/
/// caminho RESOLVIDO (o ícone REAL do app da janela, o ícone do item
/// do pauta) — a vestimenta é UMA só para os dois modos.
#[derive(Clone, Debug)]
enum IconeLinha {
    /// o PRIMEIRO nome que o tema conhece veste (a escada do monitor).
    Escada(&'static [&'static str]),
    /// um nome do tema ou um caminho de arquivo já resolvido.
    Bruto(String),
}

impl IconeLinha {
    /// VESTE a linha: o nome do tema quando o tema o conhece; senão o
    /// arquivo do caminho (o ícone extraído do AppImage viaja ABSOLUTO);
    /// senão a escada honesta do executável (o use_fallback do Image
    /// cobre o que o tema não tem).
    fn veste(&self, tema: Option<&gtk4::IconTheme>) -> gtk4::Image {
        let img = gtk4::Image::new();
        img.set_pixel_size(ICONE);
        match self {
            IconeLinha::Escada(escada) => veste_escada(&img, tema, escada),
            IconeLinha::Bruto(nome) => {
                if tema.is_some_and(|t| t.has_icon(nome)) {
                    img.set_icon_name(Some(nome));
                    return img;
                }
                let p = std::path::Path::new(nome);
                if p.is_file() {
                    img.set_from_file(Some(p));
                    return img;
                }
                veste_escada(&img, tema, ESCADA_EXECUTAVEL);
            }
        }
        img
    }
}

/// O ícone da LINHA do PORTAL: monitores vestem a família do display;
/// janelas vestem o ícone REAL do app (o título → .desktop → Icon=; a
/// escada do glifo executável cobre quem não resolve).
fn icone_da_linha(
    entrada: &EntradaPortal,
    mapa_desktops: &[(String, String)],
) -> IconeLinha {
    if entrada.eh_monitor {
        return IconeLinha::Escada(&[
            "video-display-symbolic",
            "video-display",
            "preferences-desktop-display",
            "computer",
        ]);
    }
    // a janela: o título resolve o app de verdade…
    match icone_para_titulo(&entrada.titulo, mapa_desktops) {
        // o nome pode não estar no tema e ser CAMINHO (o ícone extraído
        // do AppImage do craft-appimage viaja ABSOLUTO no Icon=) — o
        // Bruto julga os dois
        Some(icone) => IconeLinha::Bruto(icone),
        // …e a escada do glifo honesto cobre quem não veste nada
        None => IconeLinha::Escada(ESCADA_EXECUTAVEL),
    }
}

/// O ícone da LINHA da PAUTA (F34): o `icone` do item quando existe —
/// nome do tema, caminho de arquivo ou a escada honesta (o Bruto
/// julga os três); sem ícone é o executável de sempre.
fn icone_do_item(item: &ItemPauta) -> IconeLinha {
    match &item.icone {
        Some(icone) => IconeLinha::Bruto(icone.clone()),
        None => IconeLinha::Escada(ESCADA_EXECUTAVEL),
    }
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

/// O MODELO DA LINHA (F34 — um só molde para os dois modos): o que o
/// dono LÊ (título + subtítulo), o que a stdout DEVOLVE (a original
/// do portal verbatim; o valor do item) e o ícone vestido.
#[derive(Clone, Debug)]
struct Linha {
    /// o rótulo principal (o título da fonte / o rótulo do item).
    titulo: String,
    /// a segunda linha (só o pauta tem — None = o layout de sempre).
    subtitulo: Option<String>,
    /// a resposta do CLIQUE na linha (a original do portal; item.saida()).
    original: String,
    /// o ícone já resolvido (escada ou nome/caminho).
    icone: IconeLinha,
}

/// O ESTADO VIVO da lista (as linhas na ordem da stdin, o índice da
/// linha .selecionado das setas — o filtro esconde linhas, o índice
/// anda SÓ pelas visíveis). Em modo pauta os itens viajam inteiros (o
/// Enter confirma pela escolha_pauta — o --index é dela) e o
/// `contador` é o rótulo visíveis/total (None = o portal, sem contador).
struct Estado {
    linhas: Vec<gtk4::ListBoxRow>,
    dados: Vec<Linha>,
    /// Some = modo pauta com os itens; None = o portal de sempre.
    pauta: Option<(Vec<ItemPauta>, bool)>,
    escolhido: usize,
    /// o rótulo visíveis/total do pauta (None = o portal, sem contador).
    contador: Option<gtk4::Label>,
}

impl Estado {
    /// As linhas VISÍVEIS no instante (o filtro manda — a linha
    /// escondida nunca recebe o destaque nem a confirmação).
    fn visiveis(&self) -> Vec<usize> {
        self.linhas
            .iter()
            .enumerate()
            .filter(|(_, r)| r.is_visible())
            .map(|(i, _)| i)
            .collect()
    }

    /// O que o ENTER confirma: a .selecionada quando visível, senão a
    /// primeira viva; None = nada vivo (o cancelar honesto). No
    /// pauta a escolha_pauta decide (valor ou índice, fora de lista
    /// = None).
    fn confirma(&self) -> Option<String> {
        let alvo = if self
            .linhas
            .get(self.escolhido)
            .is_some_and(gtk4::ListBoxRow::is_visible)
        {
            self.escolhido
        } else {
            self.linhas.iter().position(gtk4::ListBoxRow::is_visible)?
        };
        match &self.pauta {
            Some((itens, index)) => escolha_pauta(itens, alvo, *index),
            None => self.dados.get(alvo).map(|d| d.original.clone()),
        }
    }
}

/// A CONSTRUÇÃO da janela (o build do pick, vestida para o portal E
/// para o pauta — um só card, um só caminho).
fn build(app: &gtk4::Application, modo: &Modo, tx: &Sender<Acao>) {
    carrega_css();
    let win = gtk4::ApplicationWindow::new(app);
    win.set_widget_name("portalwin");
    // v169 — o PANO MODAL nasce SEMPRE (a variável vive nos dois mundos;
    // sem layer-shell ele NUNCA sobe — o close de um não-mapeado é no-op)
    let fundo = gtk4::ApplicationWindow::new(app);
    fundo.set_widget_name("portalfundo");
    let com_layer = gtk4_layer_shell::is_supported();
    if com_layer {
        use gtk4_layer_shell::LayerShell;
        win.init_layer_shell();
        win.set_layer(gtk4_layer_shell::Layer::Overlay);
        // SEM âncoras: o layer-shell CENTRALIZA a superfície no output
        // (a lição do pick/calendário — âncora nenhuma é o centro)
        win.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::Exclusive);
        win.set_namespace(Some("craft-portal-chooser"));
        // v169 — O CAÇA-CLIQUE DO FORA (a denúncia do dono no dump
        // 1.0-168: "não fecha ao clicar fora" — a guarda is-active de
        // era NUNCA disparava numa janela de camada com teclado
        // exclusivo: o layer-shell NÃO participa da ativação XDG e o
        // sinal não muda). A cura é a ARQUITETURA dos launchers da
        // casa (a escola do nwg-drawer): uma SEGUNDA janela de camada
        // Top — ATRÁS do card Overlay por LEI das camadas — cobrindo a
        // tela INTEIRA, invisível, SEM teclado: o clique que NÃO cai no
        // card cai NELA e o Cancelou desce o seletor NA HORA; o card
        // Overlay segue por cima recebendo os cliques DELE. O gesto e o
        // present nascem DEPOIS da porta única de resposta (lá embaixo).
        fundo.init_layer_shell();
        fundo.set_layer(gtk4_layer_shell::Layer::Top);
        fundo.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::None);
        fundo.set_namespace(Some("craft-portal-chooser-fundo"));
        fundo.set_anchor(gtk4_layer_shell::Edge::Left, true);
        fundo.set_anchor(gtk4_layer_shell::Edge::Right, true);
        fundo.set_anchor(gtk4_layer_shell::Edge::Top, true);
        fundo.set_anchor(gtk4_layer_shell::Edge::Bottom, true);
        fundo.set_exclusive_zone(-1); // sobrepõe: é o pano modal, não empurra ninguém
    }

    // ── o modo decide o título, o prompt, a dica e a largura ────────
    // (o portal de sempre: título fixo, sem prompt, dica da casa, 560;
    // o pauta: tudo do chamador ou os padrões da casa)
    let (portal, itens, opts): (Option<&[EntradaPortal]>, Option<&[ItemPauta]>, Option<&OptsPauta>) = match modo {
        Modo::Portal(entradas) => (Some(entradas.as_slice()), None, None),
        Modo::Pauta(itens, opts) => (None, Some(itens.as_slice()), Some(opts)),
    };
    let (titulo, prompt, dica, largura, linhas) = match opts {
        // o pauta: o prompt do chamador é o TÍTULO e o rótulo acima da
        // busca; a dica e a largura são dele também (ou os padrões)
        Some(o) => (
            // o prompt VAZIO (`--prompt=`) é o prompt nenhum — o título da casa
            o.prompt.clone().filter(|p| !p.is_empty()).unwrap_or_else(|| "Seletor — Archcraft Elite".to_string()),
            o.prompt.clone().filter(|p| !p.is_empty()),
            o.placeholder.clone(),
            o.width,
            Some(o.lines),
        ),
        None => (
            "Compartilhar tela — Archcraft Elite".to_string(),
            None,
            None,
            LARGURA,
            None,
        ),
    };

    // a altura teto: 60% do monitor (o pedido da frente — a lista
    // longa ROLA dentro do card, a janela jamais engole a tela). O
    // pauta parte da altura_pauta (o campo + as linhas pedidas)
    let mut altura = match linhas {
        Some(n) => altura_pauta(n),
        None => 480,
    };
    if let Some(disp) = gtk4::gdk::Display::default() {
        let lista = disp.monitors();
        if let Some(mon) = lista.item(0).and_downcast::<gtk4::gdk::Monitor>() {
            let geo = mon.geometry();
            let teto = (geo.height() * 60 / 100).max(240);
            altura = match linhas {
                Some(_) => altura.min(teto).max(240),
                None => teto.min(560),
            };
        }
    }
    win.set_title(Some(&titulo));
    win.set_default_size(largura, altura);

    // o corpo do card
    let corpo = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    corpo.set_margin_top(12);
    corpo.set_margin_bottom(12);
    corpo.set_margin_start(12);
    corpo.set_margin_end(12);

    // o FILTRO: o foco nasce AQUI (o dedo do dono já digita)
    let busca = gtk4::Entry::new();
    busca.set_placeholder_text(Some(dica.as_deref().unwrap_or(
        if opts.is_some() {
            "Digite para filtrar — Enter escolhe, Esc cancela"
        } else {
            "Digite para filtrar — Enter compartilha, Esc cancela"
        },
    )));

    // o PROMPT do pauta (classe .prompto — a voz do chamador acima da
    // busca; None = nada extra, o portal não tem)
    if let Some(p) = &prompt {
        let rotulo = gtk4::Label::new(Some(p));
        rotulo.add_css_class("prompto");
        rotulo.set_halign(gtk4::Align::Start);
        rotulo.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        corpo.append(&rotulo);
    }
    // a BUSCA logo abaixo (o filtro de sempre — o foco nasce nela)
    corpo.append(&busca);

    // a LISTA das fontes (a ordem que a stdin escreveu — o dono vê
    // primeiro o que chegou primeiro, nada é reordenado)
    let lista = gtk4::ListBox::new();
    lista.set_selection_mode(gtk4::SelectionMode::None);
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_child(Some(&lista));
    scroll.set_hscrollbar_policy(gtk4::PolicyType::Never);
    scroll.set_propagate_natural_width(true);
    scroll.set_vexpand(true);
    // o scroll SUAVE do touchpad (o cinético do GTK — a lista escorrega
    // como o dono espera)
    scroll.set_kinetic_scrolling(true);

    // o índice nome→ícone dos .desktops da casa (o ícone REAL das
    // janelas — varre o disco UMA vez, na mão do build)
    let mapa_desktops = varre_desktops_icones(&home_dir());
    let tema = gtk4::gdk::Display::default()
        .as_ref()
        .map(gtk4::IconTheme::for_display);

    // ── as LINHAS em UMA lista só: o portal nela próprio, o pauta nos
    //    itens — o mesmo molde (título, subtítulo, resposta, ícone)
    let dados: Vec<Linha> = match (portal, itens) {
        (Some(ent), _) => ent
            .iter()
            .map(|e| Linha {
                titulo: e.titulo.clone(),
                subtitulo: None,
                original: e.original.clone(),
                icone: icone_da_linha(e, &mapa_desktops),
            })
            .collect(),
        (_, Some(itens)) => itens
            .iter()
            .map(|i| Linha {
                titulo: i.rotulo.clone(),
                subtitulo: i.subtitulo.clone(),
                original: i.saida().to_string(),
                icone: icone_do_item(i),
            })
            .collect(),
        (None, None) => Vec::new(), // irreal: um dos dois é Some
    };
    // o pauta em estado: Some = os itens + o --index (o Enter confirma
    // pela escolha_pauta); None = o portal de sempre
    let pauta = match (itens, opts) {
        (Some(i), Some(o)) => Some((i.to_vec(), o.index)),
        _ => None,
    };
    let estado = Rc::new(std::cell::RefCell::new(Estado {
        linhas: Vec::new(),
        dados,
        escolhido: 0,
        pauta,
        contador: None,
    }));
    // o CONTADOR do pauta (visíveis/total — a consciência do dono sobre
    // o tamanho da lista; o portal não tem)
    let contador = opts.map(|_| {
        let l = gtk4::Label::new(None);
        l.add_css_class("contador");
        l.set_halign(gtk4::Align::End);
        l
    });
    estado.borrow_mut().contador = contador.clone();
    if let Some(c) = &contador {
        let (visiveis, total) = {
            let st = estado.borrow();
            (st.visiveis().len(), st.dados.len())
        };
        c.set_text(&format!("{visiveis}/{total}"));
    }

    // ── OS GESTOS DA JANELA (Esc, foco perdido, fecho) ───────────────
    let ja_respondeu = Rc::new(std::cell::Cell::new(false));
    let nasceu = Rc::new(std::cell::RefCell::new(std::time::Instant::now()));

    // a PORTA ÚNICA de resposta (quem responde primeiro fecha a casa —
    // o Esc, o clique-fora, o fecho e o Enter nunca disputam a saída).
    // v169 — o PANO MODAL cai JUNTO (o caça-clique da camada Top fecha
    // no MESMO gesto do card: a sessão nunca fica com um pano invisível
    // engolindo os cliques do desktop)
    let responde = {
        let tx = tx.clone();
        let ja = ja_respondeu.clone();
        let win = win.clone();
        let fundo = fundo.clone();
        Rc::new(move |acao: Acao| {
            if ja.get() {
                return;
            }
            ja.set(true);
            let _ = tx.send(acao);
            win.close();
            fundo.close();
        })
    };

    // v169 — O GESTO DO PANO (o clique-fora é o Cancelou imediato) e o
    // nascimento DELE (o pano sobe ANTES do card: a camada Top já está
    // cobrindo quando o Overlay pinta por cima; sem layer-shell o pano
    // NUNCA mapeia — o mundo de sempre segue valendo)
    if com_layer {
        let responde_fundo = responde.clone();
        let gesto = gtk4::GestureClick::new();
        gesto.connect_pressed(move |_, _, _, _| {
            responde_fundo(Acao::Cancelou);
        });
        fundo.add_controller(gesto);
        fundo.present();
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

    // ── as LINHAS: uma por item, com o ícone, o rótulo (+ subtítulo) e
    //    o CLIQUE (a gramática do pick: o botão DE DENTRO da linha é o
    //    gesto — o clique escolhe DIRETO, o mouse é a primeira classe
    //    da casa) — e o HOVER (F34): o mouse em cima da linha move o
    //    .selecionado para ela
    let dados_linhas = estado.borrow().dados.clone();
    for (i, linha) in dados_linhas.iter().enumerate() {
        let botao = gtk4::Button::new();
        botao.set_has_frame(false);
        botao.set_hexpand(true);
        let caixa = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
        caixa.set_margin_start(4);
        caixa.set_margin_end(4);
        caixa.append(&linha.icone.veste(tema.as_ref()));
        let rotulo = gtk4::Label::new(Some(&linha.titulo));
        rotulo.set_halign(gtk4::Align::Start);
        rotulo.set_hexpand(true);
        rotulo.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        match &linha.subtitulo {
            // o subtítulo (F34): o rótulo em cima, a segunda linha por
            // baixo (classe .subtitulo) — a lista de duas linhas
            Some(sub) => {
                let texto = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
                texto.append(&rotulo);
                let abaixo = gtk4::Label::new(Some(sub));
                abaixo.add_css_class("subtitulo");
                abaixo.set_halign(gtk4::Align::Start);
                abaixo.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                texto.append(&abaixo);
                texto.set_hexpand(true);
                texto.set_valign(gtk4::Align::Center);
                caixa.append(&texto);
            }
            // sem subtítulo: o layout de sempre (o rótulo sozinho)
            None => caixa.append(&rotulo),
        }
        botao.set_child(Some(&caixa));
        // o CLIQUE escolhe: a linha ORIGINAL no stdout (o contrato
        // verbatim do portal; no pauta é o item.saida() — o valor)
        {
            let responde = responde.clone();
            let original = linha.original.clone();
            botao.connect_clicked(move |_| {
                responde(Acao::Escolheu(original.clone()));
            });
        }
        let row = gtk4::ListBoxRow::new();
        row.set_child(Some(&botao));
        // o HOVER: a linha sob o mouse vira a .selecionada (a seta do
        // teclado segue de onde o mouse parou — um só destaque)
        {
            let pinta = pinta_selecionado.clone();
            let row_hover = row.clone();
            let motion = gtk4::EventControllerMotion::new();
            motion.connect_enter(move |_, _, _| {
                if row_hover.is_visible() {
                    pinta(Some(i));
                }
            });
            row.add_controller(motion);
        }
        lista.append(&row);
        estado.borrow_mut().linhas.push(row);
    }
    pinta_selecionado(Some(0));

    // ── o rodapé de AÇÃO do PORTAL: gravar TELA / gravar JANELA /
    //    estado — NO pauta NÃO EXISTE (o contador é o único rodapé)
    if opts.is_none() {
        let sep = gtk4::Separator::new(gtk4::Orientation::Horizontal);
        let rodape = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let gravando = gravacao_ativa(&pidfile_gravacao());
        // F35 (1.0-155) — O GRAVADOR É OPTDEPENDS: os botões de gravação só
        // nascem quando o gpu-screen-recorder está NO PATH (o pacote saiu do
        // depends= — ele é CLI-only sem .desktop, o rig que não o quer não
        // carrega o motor; o botão morto em silêncio de antes morre). Uma
        // gravação EM CURSO segue com o seu Parar — mesmo o bin ausente,
        // quem gravando está não fica sem a porta de parar.
        let gsr_no_path = crate::binario_no_path("gpu-screen-recorder");
        let mostra_gravacao = botao_de_gravacao_visivel(gsr_no_path, gravando.is_some());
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
            None if mostra_gravacao => estado_rotulo.set_text("gravar não responde ao app — só ao dono"),
            None => estado_rotulo.set_text("gravador ausente — o pacote gpu-screen-recorder é opcional (optdepends)"),
        }
        estado_rotulo.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        estado_rotulo.set_hexpand(true);
        if !mostra_gravacao {
            botao_tela.set_visible(false);
            botao_janela.set_visible(false);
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

        // A MONTAGEM do rodapé de ação
        rodape.append(&botao_tela);
        rodape.append(&botao_janela);
        rodape.append(&estado_rotulo);
        corpo.append(&scroll);
        corpo.append(&sep);
        corpo.append(&rodape);
    } else {
        // o pauta: a lista + o contador (sem separador, sem gravação)
        corpo.append(&scroll);
        if let Some(c) = &contador {
            corpo.append(c);
        }
    }

    // o ESC, as SETAS, o PageUp/PageDown, o Tab e o ENTER no FILTRO (o
    // foco mora na busca — o teclado do dono é dela por desenho): as
    // setas andam o .selecionado PELA LISTA VISÍVEL (o filtro manda; a
    // linha escondida nunca recebe o destaque), o Tab é o Down (e o
    // Shift+Tab o Up — o foco NÃO foge da busca), o PageUp/PageDown
    // saltam pelo tanto de linhas visíveis, o Enter confirma a
    // selecionada (ou a primeira viva — o pauta de sempre da casa)
    {
        let estado = estado.clone();
        let pinta = pinta_selecionado.clone();
        let responde = responde.clone();
        let ec = gtk4::EventControllerKey::new();
        ec.connect_key_pressed(move |_, key, _, _| {
            use gtk4::gdk::Key;
            match key {
                Key::Escape => {
                    responde(Acao::Cancelou);
                    gtk4::glib::Propagation::Stop
                }
                Key::Up
                | Key::Down
                | Key::Page_Up
                | Key::Page_Down
                | Key::Tab
                | Key::ISO_Left_Tab => {
                    let (visiveis, escolhido) = {
                        let st = estado.borrow();
                        (st.visiveis(), st.escolhido)
                    };
                    // o salto da página: o tanto de linhas visíveis (no
                    // mínimo UMA — a lista curta nunca fica parada)
                    let salto = visiveis.len().max(1);
                    if let Some(pos) = visiveis.iter().position(|i| *i == escolhido) {
                        let alvo = match key {
                            Key::Up | Key::ISO_Left_Tab => pos.saturating_sub(1),
                            Key::Down | Key::Tab => (pos + 1).min(visiveis.len() - 1),
                            Key::Page_Up => pos.saturating_sub(salto),
                            _ => (pos + salto).min(visiveis.len() - 1),
                        };
                        pinta(Some(visiveis[alvo]));
                    } else if let Some(primeiro) = visiveis.first() {
                        pinta(Some(*primeiro));
                    }
                    gtk4::glib::Propagation::Stop
                }
                Key::Return | Key::KP_Enter => {
                    let linha = estado.borrow().confirma();
                    match linha {
                        Some(l) => responde(Acao::Escolheu(l)),
                        // nada vivo: o cancelar honesto
                        None => responde(Acao::Cancelou),
                    }
                    gtk4::glib::Propagation::Stop
                }
                _ => gtk4::glib::Propagation::Proceed, // o texto digitado segue para o entry
            }
        });
        busca.add_controller(ec);
    }

    // v169 — O TECLADO DA JANELA INTEIRA (a cura da navegação travada:
    // as setas/Enter/Tab viviam SÓ no controller da busca — o foco numa
    // linha (depois de um clique) e o teclado virava MUDO, a denúncia do
    // dono no dump 1.0-168: "navegação travada, fora do padrão fluido
    // dos outros menus"). O controller da JANELA vê o que sobra do foco
    // de qualquer filho: a busca segue com o SEU controller (para o
    // texto digitado), as linhas ganham AQUI as setas/PageUp/PageDown/
    // Tab/Enter — o Esc fecha de QUALQUER lugar (o contrato de sempre).
    {
        let estado = estado.clone();
        let pinta = pinta_selecionado.clone();
        let responde = responde.clone();
        let ec = gtk4::EventControllerKey::new();
        ec.connect_key_pressed(move |_, key, _, _| {
            use gtk4::gdk::Key;
            match key {
                Key::Escape => {
                    responde(Acao::Cancelou);
                    gtk4::glib::Propagation::Stop
                }
                Key::Up
                | Key::Down
                | Key::Page_Up
                | Key::Page_Down
                | Key::Tab
                | Key::ISO_Left_Tab => {
                    let (visiveis, escolhido) = {
                        let st = estado.borrow();
                        (st.visiveis(), st.escolhido)
                    };
                    let salto = visiveis.len().max(1);
                    if let Some(pos) = visiveis.iter().position(|i| *i == escolhido) {
                        let alvo = match key {
                            Key::Up | Key::ISO_Left_Tab => pos.saturating_sub(1),
                            Key::Down | Key::Tab => (pos + 1).min(visiveis.len() - 1),
                            Key::Page_Up => pos.saturating_sub(salto),
                            _ => (pos + salto).min(visiveis.len() - 1),
                        };
                        pinta(Some(visiveis[alvo]));
                    } else if let Some(primeiro) = visiveis.first() {
                        pinta(Some(*primeiro));
                    }
                    gtk4::glib::Propagation::Stop
                }
                Key::Return | Key::KP_Enter => {
                    let linha = estado.borrow().confirma();
                    match linha {
                        Some(l) => responde(Acao::Escolheu(l)),
                        None => responde(Acao::Cancelou),
                    }
                    gtk4::glib::Propagation::Stop
                }
                _ => gtk4::glib::Propagation::Proceed,
            }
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

    // O FILTRO INSTANTÂNEO (a lista afina na hora — o portal pela
    // substring da casa, o pauta pelo FUZZY sem acento nos textos
    // todos do item): a linha que não casa SOME; a seleção volta para
    // a primeira viva (o Enter nunca confirma uma linha escondida)
    // e o contador do pauta conta as visíveis
    {
        let estado = estado.clone();
        let pinta = pinta_selecionado.clone();
        busca.connect_changed(move |e| {
            let filtro = e.text().to_string();
            // a visibilidade nasce do empréstimo imutável (as linhas são
            // objetos do GTK — set_visible não pede o estado mutável)
            {
                let st = estado.borrow();
                for (i, row) in st.linhas.iter().enumerate() {
                    let casa = match &st.pauta {
                        Some((itens, _)) => itens.get(i).is_some_and(|item| item_casa(item, &filtro)),
                        None => st.dados.get(i).is_some_and(|d| casa_filtro(&d.titulo, &filtro)),
                    };
                    row.set_visible(casa);
                }
            }
            let mut st = estado.borrow_mut();
            if let Some(primeira) = st.linhas.iter().position(gtk4::ListBoxRow::is_visible) {
                st.escolhido = primeira;
            }
            if let Some(c) = &st.contador {
                c.set_text(&format!(
                    "{}/{}",
                    st.linhas.iter().filter(|r| r.is_visible()).count(),
                    st.dados.len()
                ));
            }
            drop(st);
            pinta(None); // repinta o índice corrente (a primeira viva)
        });
    }

    win.set_child(Some(&corpo));

    // o foco nasce na BUSCA (o dedo do dono já digita) e o present
    // carimba o nascimento (a carência da guarda is-active)
    busca.grab_focus();
    *nasceu.borrow_mut() = std::time::Instant::now();
    win.present();
}
