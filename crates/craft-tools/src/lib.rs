//! craft-tools — A FAMÍLIA COMPARTILHADA: o juiz de XML/INI/YAML, o
//! MenuCamada de sobreposição e as portas comuns dos bins da casa.

// ═════════════════════════════════════════════════════════════════════════
// craft-tools — lib.rs (E149). O NÚCLEO PURO das ferramentas nativas
// da casa: os argumentos, os filtros e o MAPA que o craft-help veste.
// std-only e testado em qualquer lugar (a lei do degrau — a pele GTK4
// mora no craft-osd e na janela_camada atrás da feature "gui").
//
// A DIRETRIZ QUE ESTE CRATE CUMPRE AGORA (E149 — a simplificação radical):
// ajuda, atualização e limpeza são EXECUÇÃO DIRETA no terminal (o
// `craft-update`/`craft-clean`/`craft-help` SEM argumentos disparam a
// tarefa na hora — stdio herdado, exit code honesto; o `-h`/`--help`
// segue o contrato E90). As janelas GUI intermediárias morreram — o
// motor é o mesmo já provado em campo (elite-update/elite-clean pelo
// pkexec da regra 49-elite). F35 (1.0-155): o bin craft-pick SAIU do
// toolchain — a janela de seletor da casa é UMA (o craft-portal-chooser
// --pauta da F34) e a gramática pauta dos chamadores é o wrapper de
// casa elite/airootfs/usr/local/bin/craft-pick (os filtros, o parser e
// a instância única do pick de era saíram junto).
// ═════════════════════════════════════════════════════════════════════════

// 1.0-103 — O JUIZ NATIVO DA CASA: todo julgamento/parsing de config
// (XML/INI/YAML/JSON), o aperto de mão do bus.sock e a resolução de
// Execute do menu/rc que viviam em heredocs python moram AQUI — std-only
// (a lei do degrau), com contratos cravados em teste.
pub mod audit;

/// A LEI E90 das ferramentas (a descoberta não depende de biblioteca
/// gráfica): `-h`/`--help`/`uso` imprime o uso e devolve true — o main
/// imprime e sai 0 ANTES de qualquer GTK (o craft-help é janela, mas o
/// terminal do dono nunca fica sem resposta; o contrato da suíte 35-ajuda
/// cobra o verbo seguro em 100% do mapa).
pub fn pede_ajuda(args: &[String], uso: &str) -> bool {
    if args.iter().any(|a| a == "-h" || a == "--help" || a == "uso") {
        println!("{uso}");
        true
    } else {
        false
    }
}

/// O pedido de update que o TERMINAL executa (o construtor dos
/// argumentos é puro — os testes provam o caminho certo).
pub fn args_atualizacao() -> Vec<String> {
    // a porta canônica da constituição §5: o pkexec elite-update (a
    // regra da casa libera EXATAMENTE este caminho para o wheel local
    // ativo — sem senha na cara do dono, com o diálogo gráfico do
    // lxqt-policykit-agent da sessão)
    vec!["/usr/local/bin/elite-update".to_string()]
}

/// O pedido de limpeza que o TERMINAL executa (a FASE 1 AUTO-SEGURA —
/// sem pergunta nenhuma: journal vacuum, paccache, órfãos de link,
/// lixeira e caches regeneráveis; a fase 2 avançada é CLI de pé no
/// terminal — `elite-clean menu`).
/// 1.0-94 — O PKEXEC ENTRA NA FRENTE (o réu do rig da 1.0-93: a GUI
/// chamava elite-clean --as-root DIRETO como usuário comum — a porta
/// --as-root é de RAIZ e recusava na primeira linha, "Limpeza não
/// completou" para sempre). A escalada é a MESMA do elite-update: a
/// regra 49-elite libera EXATAMENTE o caminho para o wheel local
/// ativo — o diálogo gráfico da sessão (lxqt-policykit-agent) pergunta
/// UMA vez, o motor sobe como raiz com o DONO CERTO por argumento.
pub fn args_limpeza(usuario: &str, home: &str) -> Vec<String> {
    vec![
        "pkexec".to_string(),
        "/usr/local/bin/elite-clean".to_string(),
        "--as-root".to_string(),
        usuario.to_string(),
        home.to_string(),
        "--auto-safe".to_string(),
    ]
}

// ── 1.0-108 — A GUARDA DO PKEXEC ÓRFÃO (a diretriz do hardware) ──────────
// O RELATO DO RIG: fechar o terminal de Atualizar/Limpar SEM digitar a
// senha deixava o `pkexec` filho ÓRFÃO — o diálogo branco do
// lxqt-policykit-agent travado na tela até o logout. O trap
// `pkill -P $$ … EXIT HUP INT TERM` da casa veste o binário: o pid do
// filho mora num atomic e o handler de SIGHUP/SIGINT/SIGTERM mata o
// pkexec NA HORA e desce calado (o "EXIT" do trap é o próprio exit do
// processo — o filho já morreu antes; a transação do pacman, se já
// corria, segue até o fim pelo motor raiz — nunca morta no meio).

/// o pid do filho privilegiado (-1 = nenhum vivo).
static FILHO_PRIV: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

extern "C" fn ao_sinal_priv(_sig: libc::c_int) {
    let pid = FILHO_PRIV.load(std::sync::atomic::Ordering::SeqCst);
    if pid > 0 {
        unsafe {
            libc::kill(pid, libc::SIGTERM);
        }
    }
    // o handler desce O PROCESSO na hora (o exit do trap de sempre): o
    // filho órfão morreu ANTES de qualquer saída
    std::process::exit(0);
}

/// A CORRIDA COM GUARDA (a porta dos bins craft-update/craft-clean):
/// instala os handlers de SIGHUP/SIGINT/SIGTERM, sobe o motor e espera
/// a verdade dele — o terminal que morrer no meio leva o pkexec JUNTO.
/// Devolve o exit code do filho (127 = o motor nem nasceu, com a voz
/// do chamador no eprintln de `nasceu_falhou`).
pub fn corre_com_guarda(argv: &[String], quem: &str) -> i32 {
    unsafe {
        libc::signal(libc::SIGHUP, ao_sinal_priv as *const () as usize);
        libc::signal(libc::SIGINT, ao_sinal_priv as *const () as usize);
        libc::signal(libc::SIGTERM, ao_sinal_priv as *const () as usize);
    }
    match std::process::Command::new(&argv[0]).args(&argv[1..]).spawn() {
        Ok(mut filho) => {
            FILHO_PRIV.store(filho.id() as i32, std::sync::atomic::Ordering::SeqCst);
            let st = filho.wait();
            FILHO_PRIV.store(-1, std::sync::atomic::Ordering::SeqCst);
            match st {
                Ok(s) => s.code().unwrap_or(1),
                Err(_) => 1,
            }
        }
        Err(e) => {
            eprintln!("{quem}: o motor não nasceu ({e}) — o binário viaja no pacote da casa");
            127
        }
    }
}

/// O MAPA DOS COMANDOS da casa 2.0 (o conteúdo que o craft-help veste —
/// a família viva, sem fóssil: o craft-menu/craft-player/craft-drawer
/// de era NÃO moram mais no papel; a janela de seletor da casa é o
/// craft-portal-chooser — o craft-pick é a gramática pauta por cima).
/// (seção, [(comando, descrição)]).
pub fn mapa_comandos() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    vec![
        (
            "A sessão (a família 2.0)",
            vec![
                ("elite-daemon", "o orquestrador único: janelas Wayland nativas, vigília/trava, roteamento de áudio, MPRIS, modo de jogo e o bus.sock da sessão"),
                ("craft-bar-rs", "a top bar nativa (relógio pt_BR, mesa, título ativo, mídia pelo fio, áudio, rede, bluetooth, sessão)"),
                ("craft-dock-rs", "a dock nativa (fixa, cicla, fecha — os pins atômicos em ~/.config/elite/dock-pins)"),
                ("craft-dump", "o papel que se conhece (telemetria v2 — a prova da sessão)"),
            ],
        ),
        (
            "As ferramentas (as portas de 1 clique)",
            vec![
                ("craft-update", "a dose direto no terminal (o elite-update corre vivo na tela; o diálogo de senha pergunta UMA vez)"),
                ("craft-clean", "a limpeza direto no terminal (a fase 1 auto-segura; a avançada é elite-clean menu)"),
                ("craft-help", "este mapa — os comandos da casa em pt_BR (direto no terminal)"),
                ("craft-pick", "o seletor da casa em ação (a gramática pauta dos chamadores — wrapper fino sobre o craft-portal-chooser --pauta: -T título, itens por argv ou stdin, Enter devolve + exit 0, Esc exit 1)"),
                ("craft-idle", "a auto-suspensão (os minutos no ~/.config/elite/idle.conf — 'craft-idle menu' veste o CARTÃO NATIVO da energia ancorado à top bar: Tela/Bloqueio/Suspensão independentes, o interruptor Manter acordado que guarda e restaura os degraus e o rodapé Bloquear·Suspender·Sessão — v170.4; 'craft-idle 20' crava o sono em 20 min na hora)"),
                ("craft-game", "o modo de jogo MANUAL (status/on/off/toggle/menu — o ESTADO vive no elite-daemon: governor + GPU + inibidor de sono aplicados por ele no MESMO clique, o botão da barra acende pelo fio; sem daemon a queda honesta veste o sysfs direto)"),
                ("craft-apps", "a gaveta de aplicativos com toggle (W-d abre · W-d de novo fecha — o nwg-drawer da casa com memória)"),
                ("craft-portal-chooser", "o seletor universal da casa (o pedido do portal de tela com o botão de gravação, o modo --pauta com filtro fuzzy e o POPOVER NATIVO --popover lista|energia — a folha rápida dos QUATRO menus da casa ancorada à top bar: zero busca, zero tutorial, todas as opções à vista)"),
                ("elite-select", "o seletor em ação — power (a energia no XF86PowerOff) · audio-out (a troca da saída padrão do PipeWire) — os DOIS vestem a folha rápida nativa (v170.4)"),
            ],
        ),
        (
            "O socorro (CLI de pé)",
            vec![
                ("craft-display", "o arranjo do monitor (apply/watch/save — a persistência dos Hz entre boots)"),
                ("craft-rollback", "os snapshots do sistema (criar/restaurar)"),
                ("craft-flatpak", "o CLI do Flatpak (instalar/remover/limpar sem terminal — a GUI mora na Loja de Aplicativos: o cachyos-packageinstaller da v156)"),
                ("craft-appimage", "o CLI do AppImage (o registrador da casa: extrai .desktop e ícone de DENTRO do arquivo — o gerenciador GUI mora na Loja)"),
                ("craft-lock", "travar a tela agora (W-l — o mapeamento é instantâneo, sem piscada preta)"),
                ("craft-suspend", "o sono SEGURO: trava a tela e SÓ suspende com o lock PINTADO (a superfície mapeada antes do freeze)"),
                ("craft-logout", "o encerrar ORDEIRO: elite-daemon, barra, dock e agentes caem em ordem ANTES do labwc --exit"),
                ("craft-shot", "captura de tela (W-p região · W-S-p tela)"),
                ("craft-bat", "o resumo falado da bateria"),
                ("elite-update", "a porta canônica da dose (pkexec sem senha para o wheel)"),
                ("elite-tune", "o painel de tuning do sistema"),
                ("elite-status", "o retrato do sistema em uma tela"),
                ("elite-chassi", "o juiz do chassi (F35: notebook|desktop pelo DMI/bateria — quem decide o perfil de energia, o LACT e o sono)"),
                ("elite-perfil-energia", "o perfil de energia pelo cabo (F35: power-saver na bateria · balanced na tomada — a udev chama)"),
                ("elite-touchpad", "a tecla do touchpad (F35: toggle/on/off/status pelo grab do evdev)"),
            ],
        ),
        (
            "Os atalhos do teclado (o rc.xml da casa — F16.2: uma voz só)",
            vec![
                ("W-a / A-F1", "a gaveta de aplicativos (craft-apps — abre · W-a de novo fecha; Alt+F1 é a segunda tecla da mesma gaveta)"),
                ("W-1..4", "as mesas de trabalho"),
                ("W-l", "travar a tela"),
                ("W-Escape", "o menu da sessão (bloquear, suspender, sair)"),
                ("C-A-m", "o mixer de verdade (pwvucontrol)"),
                ("W-n", "as redes (elite-abre-rede: iwgtk/iwctl)"),
                ("W-S-b", "o bluetooth (blueman-manager)"),
                ("XF86PowerOff", "a energia no seletor universal (elite-select power: bloquear · suspender · reiniciar · desligar · encerrar sessão)"),
                ("XF86TouchpadToggle", "o touchpad liga/desliga (o elite-touchpad segura o grab do evdev — a base híbrida dos notebooks, F35)"),
                ("XF86WLAN", "o rádio Wi-Fi liga/desliga (o elite-daemon radio — o MESMO Powered do iwd do botão de rede da barra, F35)"),
                ("W-f / F11", "tela cheia — o ToggleFullscreen DO COMPOSITOR (os jogos Proton/XWayland incluídos; 1.0-105)"),
                ("W-e", "o gerenciador de arquivos (thunar) · C-A-e o editor (gnome-text-editor)"),
                ("W-p / W-S-p", "projeção / captura de região (o W-p veste o seletor de projeção v161 — a memória muscular do Super+P; a captura segue nas teclas NATIVAS Print/S-Print e no W-S-p do teclado compacto)"),
            ],
        ),
    ]
}

// ── 1.0-109 — A GUI COMPARTILHADA DOS SELETORES (pick e net vestem a
// MESMA janela de camada: a folha mestra, o override do dono, a
// sobreposição layer-shell e o namespace da casa) ────────────────────────

/// E149 — A PELE AUTOCONTIDA dos seletores (o padrão bar/dock): a folha
/// mestra do elite-core embutida + o override LIVRE do dono somado
/// (~/.config/elite/tools.css — a mestra nunca sai, o load_from_data é
/// a via sempre-presente do gtk4-rs 0.11).
#[cfg(feature = "gui")]
pub fn load_css() {
    let mestra = elite_core::THEME_CSS;
    let provider = gtk4::CssProvider::new();
    let css = std::fs::read_to_string(css_override_path())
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

/// o caminho do override (~/.config/elite/tools.css — o dono veste).
#[cfg(feature = "gui")]
pub fn css_override_path() -> std::path::PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/root".into()))
                .join(".config")
        });
    base.join("elite/tools.css")
}

/// A JANELA DE CAMADA DOS SELETORES (1.0-109 — a diretriz: Layer::
/// Overlay, SEM âncoras = centralizada, igual ao calendário da top
/// bar): exibição imediata acima de qualquer janela e captura direta
/// de Escape/setas/Enter. Sem layer-shell no compositor a janela comum
/// segue (honesto, nunca mudo).
/// E194-b T5 — O TECLADO SOB DEMANDA (a diretriz do craft-idle: a mesma
/// guarda is-active dos menus ancorados): o Exclusive de era prendia o
/// palco PARA SEMPRE — o clique no papel de parede ou em QUALQUER
/// janela nunca tirava o teclado da superfície exclusiva e a guarda
/// is-active nunca via o palco mudar (o seletor de rede e o de
/// auto-suspensão ficavam abertos até o Esc, o clique fora era
/// INVISÍVEL para o fechamento). OnDemand é o equilíbrio comprovado na
/// FONTE do labwc (src/layers.c: uma superfície Overlay sob demanda
/// RECEBE o teclado no map E o devolve no primeiro clique fora — o
/// papel de parede pelo Unfocus do rc.xml conta como clique) — o
/// primeiro clique fora fecha o seletor E devolve o teclado a quem o
/// dono clicou, SEM o sequestro da sessão inteira.
#[cfg(feature = "gui")]
pub fn janela_camada(
    app: &gtk4::Application,
    widget_name: &str,
    titulo: &str,
    namespace: &str,
) -> gtk4::ApplicationWindow {
    use gtk4::prelude::*;
    let win = gtk4::ApplicationWindow::new(app);
    win.set_widget_name(widget_name);
    win.set_title(Some(titulo));
    if gtk4_layer_shell::is_supported() {
        use gtk4_layer_shell::LayerShell;
        win.init_layer_shell();
        win.set_layer(gtk4_layer_shell::Layer::Overlay);
        win.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::OnDemand);
        win.set_namespace(Some(namespace));
    }
    win
}

/// 1.0-109 §2.1 — O MENU DE CAMADA (a diretriz: o menu do clique direito
/// da dock e os popups da barra vestem a camada Overlay — SEMPRE acima
/// da gaveta do craft-apps, que mora na camada top do layer-shell). O
/// popover de era era FILHO da superfície top da mãe: a gaveta que
/// nascia DEPOIS cobria o menu inteiro (a evidência do dump 1.0-108 —
/// o menu escondido atrás da gaveta, o 1º clique engolido pelo grab do
/// popover). A janela do menu é UMA superfície Overlay PRÓPRIA: nasce
/// acima da gaveta e de qualquer janela — e como cobre SÓ o retângulo
/// do menu, o clique destinado aos ícones da mãe passa DIRETO.
///
/// AS PORTAS DE FECHO (a diretriz: o 1º clique externo OU o Esc): o Esc
/// mora no teclado exclusivo do menu; o clique FORA mora na GUARDA DO
/// PALCO (notify::is-active — a escola dos seletores da casa: outra
/// janela tomou o teclado = o palco é de outro = o menu desce no mesmo
/// instante) e no gesto de CAPTURA da superfície mãe (a casa chama
/// `fecha` no press ANTES do ícone — o clique na mãe fecha o menu SEM
/// ser engolido: o gesto de captura nunca reclama a sequência).
#[cfg(feature = "gui")]
#[derive(Clone)]
pub struct MenuCamada {
    win: gtk4::Window,
    ja: std::rc::Rc<std::cell::Cell<bool>>,
    nasc: std::rc::Rc<std::cell::RefCell<std::time::Instant>>,
    /// 1.0-110 T2 — O INSTANTE DO ÚLTIMO FECHO (a cura da corrida
    /// foco-sai-fecha → clique-reabre: o clique no botão-âncora com o
    /// menu aberto TIRA o palco do menu ANTES do `clicked` chegar ao
    /// botão — o alterna de era lia `aberto()==false` e REABRIA no
    /// MESMO gesto (o menu piscava/reabria ao clicar de novo no ícone).
    /// O alterna agora CONSULTA o carimbo: fechou há menos de 200ms é
    /// O GESTO DE FECHAR se consumando — o 2º clique fecha LIMPO, sem
    /// reabrir e sem piscar.
    fechou_em: std::rc::Rc<std::cell::RefCell<std::time::Instant>>,
}

#[cfg(feature = "gui")]
impl MenuCamada {
    /// A JANELA NASCE UMA VEZ (as guardas de Esc e do palco moram nela
    /// para sempre); o conteúdo troca por `conteudo` a cada abertura —
    /// a mesma janela, o menu do botão que chamou.
    pub fn novo(namespace: &str) -> Self {
        use gtk4::prelude::*;
        let win = gtk4::Window::new();
        win.set_widget_name("menuwin");
        if gtk4_layer_shell::is_supported() {
            use gtk4_layer_shell::LayerShell;
            win.init_layer_shell();
            win.set_layer(gtk4_layer_shell::Layer::Overlay);
            // 1.0-110 T2 — O TECLADO SOB DEMANDA (a cura do réu real do rig:
            // com Exclusive o menu SEGURAVA o teclado da sessão INTEIRA —
            // Backspace/Ctrl+V mortos nas janelas de fundo enquanto o
            // popup vivesse, e o clique fora NUNCA movia o foco (o guard
            // is-active não via o palco mudar) porque o exclusive BLOQUEIA
            // qualquer outra superfície de tomar o teclado no labwc).
            // OnDemand é o equilíbrio comprovado na FONTE do labwc
            // (src/layers.c, commit 155c153: uma superfície Overlay
            // sob demanda RECEBE o teclado no map — o Esc mora nela e o
            // clique em QUALQUER janela/dock da volta o tira na hora, a
            // guarda do palco veste) SEM o sequestro: o primeiro clique
            // numa janela de fundo fecha o popup E devolve o teclado a
            // quem o dono clicou (o Exclusive de era prendia o palco para
            // sempre).
            win.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::OnDemand);
            win.set_namespace(Some(namespace));
        }
        let ja = std::rc::Rc::new(std::cell::Cell::new(false));
        let nasc = std::rc::Rc::new(std::cell::RefCell::new(std::time::Instant::now()));
        let fechou_em =
            std::rc::Rc::new(std::cell::RefCell::new(std::time::Instant::now()
                - std::time::Duration::from_secs(10)));
        // O ESC é a porta do teclado (a diretriz: fechar IMEDIATO)
        {
            let w = win.clone();
            let fechou_em = fechou_em.clone();
            let ec = gtk4::EventControllerKey::new();
            ec.connect_key_pressed(move |_, key, _, _| {
                if key == gtk4::gdk::Key::Escape {
                    w.set_visible(false);
                    *fechou_em.borrow_mut() = std::time::Instant::now();
                    return gtk4::glib::Propagation::Stop;
                }
                gtk4::glib::Propagation::Proceed
            });
            win.add_controller(ec);
        }
        // A GUARDA DO PALCO (a escola do pick: o is-active FALSE depois
        // do foco REAL é o clique que foi PARA FORA — outra janela tomou
        // o teclado; o frame 0 do labwc é cortesia, a carência de 300ms
        // cobre o present()). 1.0-110 T2 — a guarda agora FECHA DE
        // VERDADE: com OnDemand o menu SOLTARA o teclado no primeiro
        // clique fora (janela, dock, barra, papel de parede pelo Unfocus
        // do rc.xml) e o is-active desce NO MESMO instante
        //
        // F31 — A CARÊNCIA É O ÚNICO BLINDADO (a lição do dump-150: a
        // exigência do TRUE primeiro deixava o menu que NASCEU sem
        // palco ABERTO PARA SEMPRE — o clique fora dos primeiros
        // instantes não gerava evento NENHUM depois e o dono ficava
        // preso ao Esc; a era do `if !ja { return; }` eterno morre
        // aqui): o frame 0 do labwc (FALSE antes do TRUE) vive DENTRO da
        // carência de 300ms do present; DEPOIS dela, TODO FALSE é o
        // palco indo PARA OUTRO — com o TRUE vivido ou não, o menu
        // desce NO MESMO instante (o fechamento instantâneo no clique
        // fora desde o primeiro frame do dono)
        {
            let ja = ja.clone();
            let nasc = nasc.clone();
            let fechou_em = fechou_em.clone();
            win.connect_notify_local(Some("is-active"), move |w, _| {
                if w.is_active() {
                    ja.set(true);
                    return;
                }
                if nasc.borrow().elapsed() < std::time::Duration::from_millis(300) {
                    return; // a carência do present() (o frame 0 é cortesia)
                }
                w.set_visible(false); // o palco é de outro: o menu desce NO MESMO instante
                *fechou_em.borrow_mut() = std::time::Instant::now();
            });
        }
        Self { win, ja, nasc, fechou_em }
    }

    /// a janela crua (para `add_controller` e o que a mãe precisar).
    pub fn win(&self) -> &gtk4::Window {
        &self.win
    }

    /// o conteúdo da abertura corrente (substitui o filho da janela).
    pub fn conteudo(&self, c: &impl gtk4::prelude::IsA<gtk4::Widget>) {
        use gtk4::prelude::*;
        self.win.set_child(Some(c));
    }

    /// o menu está na tela?
    pub fn aberto(&self) -> bool {
        use gtk4::prelude::*;
        self.win.is_visible()
    }

    /// a porta comum de fecho (o item escolhido, o clique na mãe, o Esc
    /// de outra janela — quem chama fecha por AQUI). 1.0-110 T2 — TODO
    /// fecho CARIMBA o instante: o alterna consulta o carimbo contra a
    /// corrida do 2º clique no botão-âncora.
    pub fn fecha(&self) {
        use gtk4::prelude::*;
        self.win.set_visible(false);
        *self.fechou_em.borrow_mut() = std::time::Instant::now();
    }

    /// A ABERTURA POSICIONADA: o menu nasce ACIMA/ABAIXO da superfície
    /// mãe, centrado no botão que o chamou — `no_fundo`: true = a mãe
    /// mora na BASE (a dock: o menu sobe); false = a mãe mora no TOPO
    /// (a barra: o menu desce).
    pub fn abre(&self, ancora: &impl gtk4::prelude::IsA<gtk4::Widget>, no_fundo: bool) {
        use gtk4::prelude::*;
        posiciona_menu(&self.win, ancora.upcast_ref(), no_fundo);
        self.ja.set(false); // a guarda do palco rearma a cada nascimento
        *self.nasc.borrow_mut() = std::time::Instant::now();
        self.win.set_visible(true);
    }

    /// E194 T3 → F6 — A ABERTURA COM A SETA INDICADORA (a diretriz do menu de
    /// contexto da dock: colado RESPIRO_MENU acima do ícone, CENTRADO nele, com o
    /// indicador visual apontando o item que o abriu): o posicionamento
    /// veste o menu (abre de sempre) e a SETA ganha a margem que casa o
    /// CENTRO do botão-âncora dentro da largura medida — o triângulo é
    /// desenhado pelo chamador (um DrawingArea puro, sem glifo de fonte)
    /// e alinhado aqui pela MESMA geometria que posicionou o menu.
    pub fn abre_com_seta(
        &self,
        ancora: &impl gtk4::prelude::IsA<gtk4::Widget>,
        no_fundo: bool,
        seta: &gtk4::Widget,
    ) {
        use gtk4::prelude::*;
        // E198 T5 — UMA POSIÇÃO SÓ, ANTES DO MAP (a bancada 1.0-115
        // fotografou o menu de contexto flutuando com vão no meio da
        // tela: o abre de era posicionava, DAVA show() e o
        // posiciona_menu de cima re-vestia âncoras/margens COM A
        // SUPERFÍCIE JÁ MAPEADA — o layer-shell re-configurava a vivo
        // e a janela nascia/piscava no lugar errado, colada em nada).
        // A ordem nova: posiciona UMA vez (pré-map, atômico), a SETA
        // alinha pela MESMA geometria, o show() nasce NO LUGAR — o
        // menu cola no ícone que o chamou.
        if let Some((cx, ml, larg)) =
            posiciona_menu(&self.win, ancora.upcast_ref(), no_fundo)
        {
            // o CENTRO do botão dentro do menu (a seta aponta o ícone)
            let desloc = cx - ml as f64 - 7.0;
            let teto = ((larg - 22).max(8)) as f64;
            seta.set_margin_start(desloc.round().clamp(8.0, teto) as i32);
        }
        self.ja.set(false); // a guarda do palco rearma a cada nascimento
        *self.nasc.borrow_mut() = std::time::Instant::now();
        self.win.set_visible(true);
    }

    /// o clique no botão que é a âncora do menu (o relógio, o ícone da
    /// dock): aberto FECHA, fechado ABRE — o toggle de sempre.
    /// 1.0-110 T2 — A CORRIDA MORTA (o bug real do rig: o clique no
    /// botão-âncora TIRA o palco do menu ANTES do `clicked` chegar — o
    /// is-active fecha, o alterna vê `!aberto()` e REABRIA no MESMO
    /// gesto: o menu piscava e voltava). O carimbo do fechou_em é o
    /// juiz: fechou há menos de 200ms é o MESMO gesto de fechar se
    /// consumando — o clique não reabre NADA (o 2º clique no relógio
    /// ou no ⏻ fecha LIMPO, sem piscar).
    pub fn alterna(&self, ancora: &impl gtk4::prelude::IsA<gtk4::Widget>, no_fundo: bool) {
        if self.aberto() {
            self.fecha();
        } else if self.fechou_em.borrow().elapsed()
            >= std::time::Duration::from_millis(200)
        {
            self.abre(ancora, no_fundo);
        }
    }

    /// E194-b T6 — o carimbo do ÚLTIMO FECHO vira consulta PÚBLICA: o
    /// toggle do clique direito da dock (o menu com a seta, que monta o
    /// conteúdo antes de abrir e não pode usar o `alterna` pronto)
    /// consulta O MESMO juiz — fechou há menos de 200ms é o gesto de
    /// fechar se consumando (a guarda is-active desceu o menu porque o
    /// clique da dock tomou o palco): o 2º direito NO MESMO ícone fecha
    /// LIMPO, sem reabrir e sem piscar.
    pub fn acabou_de_fechar(&self) -> bool {
        self.fechou_em.borrow().elapsed() < std::time::Duration::from_millis(200)
    }
}

/// A POSIÇÃO DO MENU (a geometria layer-shell: âncoras + margens no
/// monitor — nunca o posicionamento absoluto da janela comum). O botão
/// mora numa superfície mãe: a dock (só a base, CENTRADA no eixo livre)
/// ou a barra (topo+lados, a faixa INTEIRA da tela). O menu ancora na
/// MESMA borda da mãe, centrado no botão pela margem esquerda medida
/// NO MONITOR.
/// E194 T3 — a função agora DEVOLVE a geometria (centro do botão no
/// monitor, margem esquerda medida, largura do conteúdo) para a seta
/// indicadora do menu da dock alinhar ao MESMO centro — o
/// posicionamento é UMA verdade só.
/// E198 T5 — O COLCHÃO DE QUEDA DO MENU (a bancada 1.0-115: sem a
/// geometria da âncora — botão sem mãe, bounds indisponíveis, monitor
/// perdido — o layer-shell CENTRA a superfície no MEIO da tela por
/// desenho, o 'vão flutuante' do dono; o colchão ancora a janela na
/// BASE da tela, PERTO da mãe que chamou, com 8px de respiro: a queda
/// honesta SEMPRE mora ao lado do chamador, nunca no centro). Devolve
/// None com o réu nomeado no papel (eprintln do chamador).
#[cfg(feature = "gui")]
fn colchao_da_base(win: &gtk4::Window) -> Option<(f64, i32, i32)> {
    use gtk4_layer_shell::LayerShell;
    win.set_anchor(gtk4_layer_shell::Edge::Top, false);
    win.set_anchor(gtk4_layer_shell::Edge::Left, false);
    win.set_anchor(gtk4_layer_shell::Edge::Right, false);
    win.set_anchor(gtk4_layer_shell::Edge::Bottom, true);
    win.set_margin(gtk4_layer_shell::Edge::Bottom, 8);
    eprintln!(
        "[craft-tools] menu: sem geometria da âncora — o COLCHÃO da base veste (E198 T5: nunca o centro da tela)"
    );
    None
}

/// F6 (1.0-125) — O RESPIRO ÚNICO DO MENU DE CAMADA (a diretriz da
/// frente 6: 3px entre o botão-âncora e o `#menuwin` — o MESMO respiro
/// na dock e na barra; o vão de era era DOIS arranjos (6px na dock,
/// 4px na barra) onde a casa pede UMA régua só: o menu nasce COCADO no
/// ícone que o chamou, sem o vão flutuante alto da bancada 1.0-124).
pub const RESPIRO_MENU: i32 = 3;

/// F8 (1.0-127) — O RESPIRO DA DOCK (a diretriz da frente 8: 4px entre
/// a PONTA da seta e o TOPO VISÍVEL da pílula — a régua própria da
/// dock; a barra segue com o RESPIRO_MENU de 3px de sempre). A prova da
/// bancada 1.0-126 (shot-20261202-133513): o balão abria ~80px acima
/// da dock porque a margem SOMAVA a altura da janela da dock (o
/// `raiz.height()` de era media do CHÃO da tela até o topo da dockwin
/// — e o layer-shell já assenta a camada Overlay ACIMA da zona
/// exclusiva da dock: a pílula + o vão transparente JÁ contam na
/// geometria do compositor); a régua F8 DESCONTA qualquer
/// padding/altura transparente da janela da dock da margem — o
/// Edge::Bottom do `#menuwin` nasce a 4px do TOPO VISÍVEL da pílula,
/// com a seta apontando o ícone clicado.
pub const RESPIRO_DOCK: i32 = 4;

#[cfg(feature = "gui")]
pub fn posiciona_menu(
    win: &gtk4::Window,
    ancora: &gtk4::Widget,
    no_fundo: bool,
) -> Option<(f64, i32, i32)> {
    use gtk4::prelude::*;
    if !gtk4_layer_shell::is_supported() {
        return None; // janela comum: sem camada, sem âncoras (honesto)
    }
    use gtk4_layer_shell::LayerShell;
    // E198 T5 — AS SAÍDAS PRECOCES VESTEM O COLCHÃO (a bancada 1.0-115:
    // sem geometria de âncora o layer-shell CENTRA a janela no MEIO da
    // tela por desenho — o vão flutuante; o colchão ancora o menu na
    // BASE, PERTO da mãe que o chamou, e devolve None com o réu
    // nomeado: a posição deixa de ser silêncio, nunca mais centro)
    let native = match ancora.native() {
        Some(n) => n,
        None => return colchao_da_base(win),
    };
    let mae: gtk4::glib::Object = native.upcast_ref::<gtk4::glib::Object>().clone();
    let raiz = match mae.downcast_ref::<gtk4::Window>() {
        Some(r) => r,
        None => return colchao_da_base(win),
    };
    // os limites do botão no espaço da mãe (a âncora da margem)
    let b = match ancora.compute_bounds(raiz) {
        Some(b) => b,
        None => return colchao_da_base(win),
    };
    // o monitor da mãe (as margens são medidas NO OUTPUT dela)
    // a queda honesta do monitor: o 1º do display (a mãe sem superfície
    // ainda não mapeou — o menu segue o display dela)
    let mon = match raiz
        .surface()
        .and_then(|s| s.display().monitor_at_surface(&s))
        .or_else(|| {
            gtk4::gdk::Display::default().and_then(|d| {
                let lista = d.monitors();
                lista
                    .item(0)
                    .and_then(|m| m.downcast::<gtk4::gdk::Monitor>().ok())
            })
        }) {
        Some(m) => m,
        None => return colchao_da_base(win),
    };
    let geo = mon.geometry();
    // a origem da mãe no monitor: a barra é a faixa INTEIRA (0, 0); a
    // dock CENTRADA no eixo livre do layer-shell
    let px = if no_fundo {
        (geo.width() - raiz.width()) / 2
    } else {
        0
    };
    let cx = px as f64 + b.x() as f64 + b.width() as f64 / 2.0;
    // F7 (1.0-126) — a ÂNCORA VERTICAL de era (b_pill/ancora_y) media a
    // pílula para SOMAR a altura da dockwin na margem — o F8 PROVOU que
    // a soma era o vão duplicado (o layer-shell já assenta a Overlay
    // acima da zona exclusiva da dock) e a régua nova é SÓ o
    // RESPIRO_DOCK; a medição MORRE com a causa (o CENTRO do botão
    // acima segue sendo a âncora da seta no abre_com_seta)
    // a largura NATURAL do conteúdo mede a margem ANTES de mapear (o
    // menu centra no botão; o clamp segura as bordas do monitor)
    let (_, larg, _, _) = win
        .child()
        .map(|c| c.measure(gtk4::Orientation::Horizontal, -1))
        .unwrap_or((0, 0, 0, 0));
    let ml = (cx - larg as f64 / 2.0).round() as i32;
    let ml = ml.clamp(8, (geo.width() - larg - 8).max(8));
    win.set_anchor(gtk4_layer_shell::Edge::Left, true);
    win.set_margin(gtk4_layer_shell::Edge::Left, ml);
    if no_fundo {
        // E195 T4 → F7 → F8 (1.0-127) — A DOCK RENTE DE VERDADE (a
        // diretriz da frente 8, palavra por palavra: "ancore o
        // Edge::Bottom do #menuwin diretamente na altura visível da
        // pílula da dock + margem inferior da dock + 4px, descontando
        // qualquer padding/altura transparente da janela da dock").
        // A BANCADA 1.0-126 (shot-20261202-133513) PROVOU A CAUSA: o
        // balão abria ~80px acima da dock porque a margem de ERA SOMAVA
        // `raiz.height() - ancora_y` — a altura INTEIRA da dockwin
        // (pílula + vão transparente) — por cima de um chão que o
        // layer-shell JÁ assenta ACIMA da zona exclusiva da dock: a
        // pílula visível + a margem inferior da dockwin contam na
        // GEOMETRIA do compositor, e somá-los de novo era o vão
        // duplicado (~altura da dock + seta + respiro ≈ 80px). A régua
        // F8: a margem da base é SÓ o RESPIRO_DOCK (4px) do topo
        // visível da pílula — o card cola rente, a seta aponta o ícone
        // e a dock lê-se o chão de sempre; o b_pill/ancora_y de era
        // segue medindo o CENTRO horizontal do botão-âncora (a seta
        // alinha por ELE, lá em cima no abre_com_seta)
        win.set_anchor(gtk4_layer_shell::Edge::Bottom, true);
        win.set_margin(gtk4_layer_shell::Edge::Bottom, RESPIRO_DOCK);
    } else {
        // a barra mora no TOPO: o menu desce ABAIXO do botão que o
        // chamou (o fundo do botão + o respiro ÚNICO da casa — F6: a
        // MESMA régua RESPIRO_MENU da dock, o 4px próprio de era morre
        // com o vão flutuante — a margem é arranjo fino, não layout)
        win.set_anchor(gtk4_layer_shell::Edge::Top, true);
        win.set_margin(gtk4_layer_shell::Edge::Top, (b.y() + b.height()) as i32 + RESPIRO_MENU);
    }
    Some((cx, ml, larg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_respiro_do_menu_de_camada_e_unico() {
        // F6 (1.0-125) — a régua ÚNICA: 3px na dock E na barra (o vão
        // flutuante alto da bancada 1.0-124 — 6px na dock × 4px na
        // barra — morre; a constante é a ÚNICA fonte da margem)
        assert_eq!(RESPIRO_MENU, 3, "o respiro do menu de camada é A régua da casa — 3px na dock e na barra");
    }

    #[test]
    fn f8_o_respiro_da_dock_e_4px_da_ponta_da_seta() {
        // F8 (1.0-127) — a régua própria da dock (a diretriz da frente
        // 8: o Edge::Bottom do #menuwin nasce a 4px do TOPO VISÍVEL da
        // pílula — a margem de ERA somava a altura inteira da dockwin
        // por cima do chão que o layer-shell JÁ assenta acima da zona
        // exclusiva da dock: o vão duplicado ~80px da bancada
        // 1.0-126 morre; QUALQUER padding/altura transparente da
        // janela da dock fica FORA da margem — a constante é a ÚNICA
        // fonte)
        assert_eq!(RESPIRO_DOCK, 4, "o respiro da dock é 4px da ponta da seta ao topo visível da pílula (F8)");
    }

    #[test]
    fn o_verbo_de_ajuda_e_seguro_em_qualquer_bin() {
        // -h/--help/uso devolvem true (o main imprime e sai 0)
        for verbo in ["-h", "--help", "uso"] {
            assert!(pede_ajuda(&[verbo.to_string()], "uso: teste"), "o verbo {verbo} não acordou a ajuda");
        }
        // qualquer outro argumento: false (o fluxo normal segue)
        assert!(!pede_ajuda(&["--title=x".to_string()], "uso: teste"));
        assert!(!pede_ajuda(&[], "uso: teste"));
        // nada explode com argv vazio
        assert!(!pede_ajuda(&[], ""));
    }

    #[test]
    fn os_args_das_ferramentas_sao_os_caminhos_da_regra() {
        // o update: a porta canônica (a regra 49-elite casa EXATO)
        let up = args_atualizacao();
        assert_eq!(up, vec!["/usr/local/bin/elite-update".to_string()]);
        // a limpeza: o pkexec na frente + o elite-clean --as-root com o
        // dono E o home dele (1.0-94 — sem o pkexec a porta --as-root
        // recusava como usuário comum: "não completou" para sempre)
        let lim = args_limpeza("aurora", "/home/aurora");
        assert_eq!(
            lim,
            vec![
                "pkexec".to_string(),
                "/usr/local/bin/elite-clean".to_string(),
                "--as-root".to_string(),
                "aurora".to_string(),
                "/home/aurora".to_string(),
                "--auto-safe".to_string(),
            ]
        );
    }

    #[test]
    fn o_mapa_do_help_fala_a_familia_viva_sem_fossil() {
        let mapa = mapa_comandos();
        assert!(mapa.len() >= 4, "as seções do mapa");
        let tudo: String = mapa
            .iter()
            .flat_map(|(_, itens)| itens.iter())
            .map(|(c, _)| *c)
            .collect::<Vec<_>>()
            .join(" ");
        // a família 2.0 presente
        for vivo in ["elite-daemon", "craft-bar-rs", "craft-dock-rs", "craft-update", "craft-pick", "craft-idle", "craft-apps"] {
            assert!(tudo.contains(vivo), "o mapa não fala {vivo}");
        }
        // os fósseis NÃO voltam ao papel (a faxina da diretriz)
        for fossil in ["craft-menu", "craft-player", "craft-drawer", "craft-audio", "craft-bars", "craft-connect", "swayidle", "craft-toplevel"] {
            assert!(!tudo.contains(fossil), "o mapa respira o fóssil {fossil}");
        }
        // as descrições em pt_BR (L10 — a face do dono)
        assert!(tudo.contains("elite-daemon"));
        let descricao = mapa[0].1[0].1;
        assert!(descricao.contains("orquestrador"), "a descrição fala a língua da casa");
    }
}
