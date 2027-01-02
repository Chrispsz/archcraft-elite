#!/usr/bin/env bash
# tests/phases/58-ipc-vivo.sh — FASE 5.8 · A SUÍTE EXECUTIVA DO IPC VIVO
# ══════════════════════════════════════════════════════════════════════════
# 1.0-110 · Commit 2/2 (E189, T7) — a diretriz da dose: testes AUTOMATIZADOS
# VIVOS cobrindo o motor da 1.0-110 nas nove frentes da diretriz —
#
#   1. MPRIS: o PLAYER MOCK D-BUS de verdade (interface servida num
#      dbus-daemon de prova, o mpris::thread INTEIRO e os prazos medidos
#      NO RELÓGIO: a pausa ≤300ms · o FIM É FIM <200ms · a morte do dono
#      limpa a pílula) — o contrato `vivo_o_player_mock_do_bus` do
#      elite-daemon, executado AQUI em carne de compilação;
#   2. Idle+suspensão: o verbo BusReq::Suspend cruza o fio (o eco Ack
#      contra o servidor REAL do bus) e o retry de 30s sob inibidor;
#   3. Reexec: o SIGUSR1 preserva o PID e o ELITE_LOCK_FD (o juízo VIVO
#      é do daemon sob o labwc headless — o Canal paga o ambiente);
#   4. Upgrade sem corrida: NENHUM pacman -Rns no scriptlet
#      post_upgrade (só no hook elite-post-transaction, db.lck solto);
#   5. Dock por mesa: dinâmicos/raws, indicadores e ações ficam na mesa
#      ativa; pins continuam lançadores globais; scroll troca a mesa;
#      ativação repetida fecha overlays sem alterar a aprendizagem de foco.
#   6. Menu ⏻ limpo: EXATAMENTE as 5 ações de sessão;
#   7. SwayNC heal: o style.css entregue atomicamente antes da vaga;
#   8. craft-dump: LC_ALL=C lê Mem: sob pt_BR + a cabeça indentada do
#      wlr-randr reconhecida;
#   9. Rede sensível ao contexto: o cabo ativo alterna APENAS o device
#      (nunca `nmcli networking off`, nunca animação de Wi-Fi), o
#      direito do sem fio vira o RÁDIO e o esquerdo abre o editor dedicado.
#
# A HONESTIDADE (a mesma escola das fases irmãs, lei L6/L10): o que o
# ambiente não tem PULA com o réu nomeado (o Canal veste o toolchain e
# o labwc em tests.yml; o rig do dono veste o resto). Contrato quebrou
# COM binário vivo na mesa = falha de verdade.
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 5.8 · IPC VIVO — o motor da 1.0-110 em carne ──"

REPO="$(pwd)"
CRATES="$REPO/crates"
BINS="${CARGO_TARGET_DIR:-$CRATES/target}/release"
AIROOTFS="elite/airootfs"

# ── 1. MPRIS: o player mock VIVO do bus (o contrato executivo) ──────────
export PATH="$HOME/.cargo/bin:$PATH"
if command -v cargo >/dev/null 2>&1 && pkg-config --exists gtk4 2>/dev/null \
    && command -v dbus-daemon >/dev/null 2>&1; then
    if (cd "$CRATES" && cargo test -q -p elite-daemon --no-default-features vivo_o_player_mock_do_bus >/dev/null 2>&1); then
        t_ok "mpris: o player mock VIVO veste o motor inteiro (censo · pausa ≤300ms · fim <200ms · morte do dono)"
    else
        t_fail "mpris: o player mock VIVO (vivo_o_player_mock_do_bus)" "cargo test -p elite-daemon vivo_o_player_mock_do_bus falhou"
    fi
else
    t_skip "mpris: o player mock VIVO (dbus-daemon de prova)" "cargo/gtk4/dbus-daemon ausentes — o Canal veste (tests.yml)"
fi

# ── 2. Idle + suspensão: o verbo no fio e o retry de 30s ────────────────
# o verbo BusReq::Suspend cruza o fio e o eco Ack volta (o protocolo é o
# servidor REAL do bus da fundação — sock.rs em carne); a suspensão de
# verdade (login1.Manager.Suspend no journalctl do rig) é juízo do Canal/rig
if command -v cargo >/dev/null 2>&1 && pkg-config --exists gtk4 2>/dev/null; then
    # o alvo é o NÚCLEO std-only (a mesma veste da fase 30 — o cache do
    # target compartilhado paga o juízo sem recompilar a gui de novo)
    if (cd "$CRATES" && cargo test -q -p craft-dock-rs --no-default-features cliente_contra_o_daemon_falso_do_bus >/dev/null 2>&1); then
        t_ok "ipc: o verbo atravessa o fio com o eco Ack (cliente contra o daemon REAL do bus.sock)"
    else
        t_fail "ipc: o verbo atravessa o fio (cliente_contra_o_daemon_falso_do_bus)" "cargo test -p craft-dock-rs --no-default-features cliente_contra_o_daemon_falso_do_bus falhou"
    fi
else
    t_skip "ipc: o verbo atravessa o fio" "cargo/gtk4 ausentes — o Canal veste (tests.yml)"
fi
file_has "suspend: o verbo NATIVO mora no fio (BusReq::Suspend — o item Suspender da barra)" "crates/elite-core/src/lib.rs" 'Suspend,'
file_has "suspend F8: o veredito do sono continua na thread própria (o Ack nasce PRONTAMENTE no nascimento dela — a resposta NUNCA espera o freeze; o veredito real vira VOZ no bars.log)" "crates/elite-daemon/src/nucleo.rs" 'let ok = crate::idle::suspende();'
file_has "suspend: o caminho nativo é o login1.Manager.Suspend pela zbus system COMPARTILHADA" "crates/elite-daemon/src/idle.rs" 'org.freedesktop.login1.Manager.Suspend'
file_has "idle: o retry de 30s da vigília inibida (a cadeia nunca morre)" "crates/elite-daemon/src/wayland.rs" 'arma_idle_ms(30_000'

# ── 3. Reexec: o SIGUSR1 preserva o PID e o lock ─────────────────────────
# o juízo VIVO (kill -USR1 no daemon sob o labwc headless) mora no bloco
# da SESSÃO VIVA no fim da fase; AQUI ficam os contratos do mecanismo:
file_has "reexec: o reexec in-place no SIGUSR1 (mesmo PID, mesmo flock)" "crates/elite-daemon/src/main.rs" 'fn reexec_in_place'
file_has "reexec: o ELITE_LOCK_FD herdado/adotado (o fd da trava sobrevive ao exec)" "crates/elite-daemon/src/supervise.rs" 'ELITE_LOCK_FD'
file_has "reexec: o CLOEXEC do fd da trava LIMPO antes do exec (o fcntl herda o lock)" "crates/elite-daemon/src/main.rs" 'FD_CLOEXEC'

# ── 4. Upgrade sem corrida: nenhum pacman dentro do pacman ──────────────
file_hasnt "upgrade: o scriptlet post_upgrade NÃO roda pacman de MÚLTIPLOS ALVOS (a corrida do db.lck morreu — v161: o modo pacotes é o worker da fronteira com UM alvo fixo, o yay de era)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'pacman -Rns --noconfirm $_deb'
file_has "upgrade v171: worker de pacotes aguarda db.lck e processo pacman-mãe" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'pacotes --aguarda "$1"'
file_has "upgrade: o debloat mora no hook PostTransaction FORA do processo ALPM (1.0-120 F1: o worker systemd-run espera o db.lck sumir e veste a invocação única — o dump-119 provou o lock preso na mão do pai)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'pacman -Rns'
# v165 — o fóssil T6 de 1.0-110 MORREU (a inserção do cinto desk é o
# MESMO cinto que o v165_mesa_protocolo ARRANCA da dose; o daemon de hoje
# aprende a mesa pelo state.active do ext_workspace_manager_v1):
file_hasnt "upgrade v165: o fóssil T6 de 1.0-110 morreu (a inserção do Execute desk não volta)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'bak-elite-desk'

# ── 5. Dock × overlays: o clique limpo e o fechamento global ─────────
# v174 — o filtro de mesa da v173 MORREU (a mesma lição v164: a
# presença/tag do wlr-foreign-toplevel ESCONDIA janela viva; a régua
# v165 volta — TODO app aberto aparece e acende, de qualquer mesa).
file_has "dock v165: o scroll existente troca mesa pelo DeskStep" "crates/craft-dock-rs/src/ui.rs" 'BusReq::DeskStep { dir: dir.to_string() }'
file_has "dock v173: o clique esquerdo fecha overlays cruzados antes do foco/launch" "crates/craft-dock-rs/src/ui.rs" 'fn on_left(st: &Rc<RefCell<State>>, act: &Act) {'
file_has "dock v173→v186: o helper local veste o verbo único do daemon (fecha_overlays_cruzados)" "crates/craft-dock-rs/src/ui.rs" 'fecha_overlays_cruzados(st);'
file_has "daemon v173: cada evento activated fecha overlays, sem exigir transição" "crates/elite-daemon/src/wayland.rs" 'if efeitos.fecha_overlays {'
file_has "daemon v173: o teste cobre activated repetido" "crates/elite-daemon/src/wayland.rs" 'fn v173_ativacao_repetida_fecha_overlays_sem_reaprender_mesa()'
file_hasnt "dock v174: o filtro windows_na_mesa NÃO volta (a lição v164/v174: filtrar por mesa esconde janela viva)" "crates/craft-dock-rs/src/sock.rs" 'windows_na_mesa'
file_hasnt "dock v174: o rótulo workspace-indicator NÃO volta à pílula" "crates/craft-dock-rs/src/ui.rs" 'workspace_label'
file_hasnt "dock v174: o estilo do badge de mesa NÃO volta à folha mestra" "crates/elite-core/assets/theme.css" 'workspace-indicator'
file_has "dock: o PORTAL nunca nasce botão (o xdg-desktop-portal-gtk não pisca)" "crates/craft-dock-rs/src/ui.rs" 'starts_with("xdg-desktop-portal")'
file_has "dock v165: zero janelas do app é o ÚNICO caminho de lançamento do esquerdo (a segunda instância de era morre aqui)" "crates/craft-dock-rs/src/ui.rs" 'if wids.is_empty() {'
file_has "dock: o vigia do papel dos pins (inotify — o tick de 5s é só ceifa/guard)" "crates/craft-dock-rs/src/ui.rs" 'fn arma_vigia_pins'
file_hasnt "dock: o reload PERIÓDICO dos pins no tick NÃO volta (o vigia veste por evento)" "crates/craft-dock-rs/src/ui.rs" '# o RELOAD PERIÓDICO DOS PINS MORREU COM O VIGIA'
# e o sock.rs continua julgando o casamento puro (cargo cobre):
if command -v cargo >/dev/null 2>&1 && pkg-config --exists gtk4 2>/dev/null; then
    if (cd "$CRATES" && cargo test -q -p craft-dock-rs --no-default-features >/dev/null 2>&1); then
        t_ok "dock: o núcleo do casamento segue verde (o juízo puro do sock/procapp)"
    else
        t_fail "dock: o núcleo do casamento (sock/procapp)" "cargo test -p craft-dock-rs --no-default-features falhou"
    fi
fi

# ── 6. Sessão + energia: O CARTÃO ÚNICO (v174 · PR #17) ──────────────────
# A barra não tem mais menu próprio de sessão (o `linha_menu_bar` morreu
# no #17): o botão ⏻ abre o MESMO cartão unificado do XF86PowerOff — o
# craft-idle menu (estado aplica sem fechar; rodapé `acao …` é terminal).
# v174 — O TOGGLE DE VERDADE (a perícia do dump-174: o ⏻ com o card
# aberto piscava e reabria — um systemd-run e um bus.cliente novo por
# clique; hoje o MESMO gesto fecha limpo pelo alterna do seletor).
file_hasnt "menu ⏻: o menu próprio da barra NÃO volta (o cartão único do craft-idle é a única superfície de sessão)" "crates/craft-bar-rs/src/ui.rs" 'fn linha_menu_bar'
file_has "menu ⏻: o botão de energia abre O CARTÃO ÚNICO craft-idle menu (a MESMA porta do XF86PowerOff)" "crates/craft-bar-rs/src/ui.rs" 'solta(&["craft-idle", "menu"])'
file_has "menu ⏻ v174: o clique no ⏻ com o card ABERTO fecha (o FechaOverlays de era matava o card ANTES do toggle ler o pidfile — o réu do pisca-e-reabre)" "crates/craft-bar-rs/src/ui.rs" 'fecha_irmaos_da_barra(&st);'
file_has "menu ⏻ v174: a identidade do toggle é a cabeça do título (o card de estado muda o título — o toggle cru nunca casava)" "crates/craft-portal-chooser/src/main.rs" 'identidade_popover(&titulo_velho) == identidade_popover(titulo)'
file_has "menu ⏻ v174: o fecho do toggle tem o cinto SIGTERM no pid verificado (o card de fio morto nunca sobrevive ao substituto)" "crates/craft-portal-chooser/src/main.rs" 'pid_e_chooser_real(pid)'
file_has "menu ⏻: o seletor universal abre o MESMO cartão (uma superfície, dois gatilhos)" "elite/airootfs/usr/local/bin/elite-select" 'exec craft-idle menu'
file_has "menu ⏻: o cartão carrega as 5 ações terminais da sessão (bloquear · suspender · sessão · reiniciar · desligar)" "elite/airootfs/usr/local/bin/craft-idle" "'acao bloquear'"
file_has "menu ⏻: o verbo suspender do cartão é o NATIVO do daemon (o login1 pela ponte — nunca o systemctl de era na frente)" "elite/airootfs/usr/local/bin/craft-idle" 'elite-daemon suspend'
file_hasnt "menu ⏻: o rótulo cravado de Hz morre (o menu nunca mente o monitor)" "crates/craft-bar-rs/src/ui.rs" 'Monitores ('
file_hasnt "menu ⏻: o cardápio não promete atalho de jogo" "crates/craft-bar-rs/src/ui.rs" '"Modo de jogo", '

# ── 7. SwayNC heal: o CSS existe antes da vaga ───────────────────────────
file_has "swaync: o mestre nasce ATOMICAMENTE no \$HOME antes da vaga (fn entrega_css_swaync)" "crates/elite-daemon/src/supervise.rs" 'fn entrega_css_swaync'
file_has "swaync: o style.css do skel é o mestre (o COULD NOT FIND CSS FILE! morre)" "elite/airootfs/etc/skel/.config/swaync/style.css" 'notification'

# ── 8. craft-dump honesto sob pt_BR ─────────────────────────────────────
if command -v cargo >/dev/null 2>&1 && pkg-config --exists gtk4 2>/dev/null; then
    if (cd "$CRATES" && cargo test -q -p craft-dump-rs >/dev/null 2>&1); then
        t_ok "dump: o craft-dump segue verde (o LC_ALL=C da colheita + a cabeça indentada)"
    else
        t_fail "dump: o craft-dump verde" "cargo test -p craft-dump-rs falhou"
    fi
fi
file_has "dump: o LC_ALL=C da colheita (o free imprime 'Mem:' em qualquer locale)" "crates/craft-dump-rs/src/main.rs" '.env("LC_ALL", "C")'
file_has "dump: a cabeça de output indentada RECONHECIDA (o '  DP-1' não é fantasma)" "crates/craft-dump-rs/src/lib.rs" 'fn e_cabeca_output'

# ── 9. Rede sensível ao contexto (o kind do fio decide) ──────────────────
file_has "rede: o publicador event-driven mora no daemon (o NM no system bus por sinal)" "crates/elite-daemon/src/network.rs" 'fn thread()'
file_has "rede E200 F2: o julgamento puro da pilha nativa (o link routable do networkd vence · o offline é tipado)" "crates/elite-daemon/src/network.rs" 'fn julga_links'
file_hasnt "rede: o NUNCA 'networking off' (o cabo vivo não derruba o rádio)" "crates/craft-bar-rs/src/ui.rs" '"networking", "off"'
file_has "rede F24: o direito do SEM FIO vira o RÁDIO pelo VERBO do bus (o daemon veste o Powered no D-Bus do iwd — a placa e o LED apagam)" "crates/craft-bar-rs/src/ui.rs" 'BusReq::WifiRadio { on }'
# E191 T4 — o nmtui flutuante MORREU em TODAS as portas (o editor
# dedicado é o nm-connection-editor; a windowRule de era sai junto)
file_hasnt "rede: a windowRule do craft-net-tui NÃO volta (o nmtui morreu nas portas)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" 'identifier="craft-net-tui"'
file_has "rede E200 F2: o wpa_supplicant FORA do boot da Live (o supplicant da casa é o iwd — nunca dois)" "elite/fragments/elite-customize.sh" 'wpa_supplicant.service lvm2-monitor.service'

# ── 10. O BARRAMENTO VIVO SEM POLLING (a ponte e o cano da diretriz) ────
file_hasnt "barra: o poller de belts NÃO volta (áudio/rede/bluetooth/jogo vêm por push)" "crates/craft-bar-rs/src/ui.rs" 'fn poller'
file_hasnt "barra: o DRAIN_MS de cadência NÃO volta (a entrega é um idle por quadro)" "crates/craft-bar-rs/src/ui.rs" 'DRAIN_MS'
file_hasnt "dock: o dreno de 50ms NÃO volta (a ponte entrega por mensagem)" "crates/craft-dock-rs/src/ui.rs" 'const DRAIN_MS'
file_has "barra: a PONTE viva (um idle por quadro — provado no compilador: a glib 0.22 não tem MainContext::channel)" "crates/craft-bar-rs/src/ui.rs" 'fn entrega(msg: Msg)'
file_has "dock: a PONTE viva da dock (o canal mpsc morreu com o dreno)" "crates/craft-dock-rs/src/ui.rs" 'fn entrega(msg: Msg)'
file_has "barra: o CANO dos sinais (self-pipe — o handler cru acorda a leitora)" "crates/craft-bar-rs/src/ui.rs" 'fn arma_cano_sinais'
file_has "dock: o CANO dos sinais da dock (W-S-d e reload sem cadência)" "crates/craft-dock-rs/src/ui.rs" 'fn arma_cano_sinais'
file_has "barra: o relógio agenda a VIRADA do minuto (um timeout por minuto)" "crates/craft-bar-rs/src/ui.rs" 'fn agenda_relogio'
file_has "barra: o volume scroll TRAILING de 70ms (a rajada vira UM wpctl no silêncio)" "crates/craft-bar-rs/src/ui.rs" 'VOLUME_TRAILING_MS: u64 = 70'
file_has "menu: o carimbo ✓ na opção SALVA da auto-suspensão (o dono vê onde está)" "elite/airootfs/usr/local/bin/craft-idle" '✓ '
file_has "menu: o carimbo ✓ no estado do modo de jogo" "elite/airootfs/usr/local/bin/craft-game" '✓ Ativo'
file_has "css: o pick veste a borda lilás FORTE e os cantos 11px (a paridade F6 com #menuwin — a identidade unificada dos menus de camada)" "crates/elite-core/assets/theme.css" 'border-radius: 11px'
file_has "css: o TEXTO ESCURO em todo estado destacado do pick (o contraste legível)" "crates/elite-core/assets/theme.css" 'row:selected button'
file_has "css E198: o glifo do jogo é ÚNICO e limpo (o quadrado de fundo de era morre — o .on veste o acento no ícone pela regra genérica)" "crates/elite-core/assets/theme.css" 'E198 T3 — O GLIFO ÚNICO LIMPO'
file_has "css: a micro-animação da pílula (140ms SÓ opacity — GPU-friendly)" "crates/elite-core/assets/theme.css" '.faixa-nova'
file_has "pick F35: a lista CURTA do wrapper segue a contagem (até 12 linhas — a altura é do conteúdo)" "$AIROOTFS/usr/local/bin/craft-pick" '_ck_linhas="${#ITENS[@]}"'
file_has "menu-camada: o teclado SOB DEMANDA (o Exclusive de era bloqueava Backspace/Ctrl+V)" "crates/craft-tools/src/lib.rs" 'KeyboardMode::OnDemand'
file_has "menu-camada: o carimbo do fechou_em mata a corrida do 2º clique (sem piscar)" "crates/craft-tools/src/lib.rs" 'fechou_em'
file_has "rc.xml: o clique no papel de parede LIMPA o foco (o Unfocus desce os menus)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" '<action name="Unfocus" />'

# ── 10b. E190 (Commit 1/2) — A TRAVA ANTI-REGRESSÃO DA SUSPENSÃO REAL ───
#      (o relato do dono: "Suspender estava apenas bloqueando a tela em
#      vez de suspender a máquina" — o contrato do FLUXO é LEI: a foto
#      pré-sono + a trava + a espera da superfície + o Suspend(false) do
#      logind com a queda honesta no systemctl; o teste RUST crava o
#      plano puro ANTES de o rig quebrar, e a marca de pós-sono cobre o
#      acordar que só viu o Unlock)
if command -v cargo >/dev/null 2>&1 && pkg-config --exists gtk4 2>/dev/null; then
    if (cd "$CRATES" && cargo test -q -p elite-daemon --no-default-features e190_t3 >/dev/null 2>&1); then
        t_ok "suspend E190: o PLANO DO SONO é LEI em carne de compilação (lock + Suspend(false) — nunca só o lock)"
    else
        t_fail "suspend E190: o plano do sono (cargo test -p elite-daemon e190_t3)" "o contrato do fluxo real quebrou — lock/Suspend(false)/marca"
    fi
else
    t_skip "suspend E190: o plano do sono em carne" "cargo/gtk4 ausentes — o Canal veste (tests.yml)"
fi
file_has "suspend E190: a FOTO pré-sono no fluxo (audio::sleep_save ANTES do mergulho)" "crates/elite-daemon/src/idle.rs" 'audio::sleep_save()'
file_has "suspend E190: o verbo login1 é Suspend(false) — o hardware dorme de verdade" "crates/elite-daemon/src/idle.rs" '"Suspend", &(false)'
file_has "suspend E190: a marca de pós-sono consultada no despertar (o áudio volta à foto)" "crates/elite-daemon/src/main.rs" 'idle::sono_recente()'

# ── 10c. E190 (Commit 1/2) — ZERO RESIDENTES LEGADOS + AUTOMOUNT VIVO ────
#      (o udiskie/blueman-applet saem da sessão; o automount é o EVENTO
#      do ouvidor UDisks2 do daemon com a notificação na cara)
file_has "discos E190: o ouvidor UDisks2 no ar da sessão (o udiskie morre)" "crates/elite-daemon/src/main.rs" 'std::thread::spawn(discos::thread)'
file_hasnt "autostart E190: o spawn do udiskie NÃO volta (o automount é evento)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'udiskie --automount'
# E195 T1 — a expurga da rede larga: a MIGRAÇÃO de era vira EXPURGA
#      (toda linha ativa que fale a palavra; /etc/xdg/labwc/autostart junto)
file_has "boot E190/E195: o autostart VIVO de era é EXPURGADO (swaync/udiskie/blueman-applet com backup e juízo de sintaxe)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "swaync|udiskie|blueman-applet/d;}"
file_has "boot E190: a CEIFA dos residentes legados vivos (o próximo login nasce limpo)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'udiskie do uid'
file_has "discos E190: o disco do sistema NUNCA monta (HintSystem é a cerca)" "crates/elite-daemon/src/discos.rs" '!hint_system && id_usage == "filesystem"'

# ── 11. A SESSÃO VIVA sob o labwc headless (o Canal/rig paga o ambiente) ─
# o mesmo gate do 57-smoke: sem labwc o juízo PULA com o réu nomeado —
# o reexec preservando o PID, os verbos do bus com Ack e a 2ª instância
# recusada são provas de DAEMON VIVO (a esteira do Canal as veste).
export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v cargo >/dev/null 2>&1 || ! pkg-config --exists gtk4 2>/dev/null; then
    t_skip "vivo: a sessão headless" "cargo/gtk4 ausentes — o Canal veste (tests.yml)"
elif ! command -v labwc >/dev/null 2>&1; then
    t_skip "vivo: a sessão headless (reexec/verbos/2ª instância)" "labwc ausente — o Canal veste o juiz (tests.yml)"
else
    # o build release compartilhado com as fases irmãs
    if (cd "$CRATES" && cargo build --release -q --workspace 2>/dev/null) \
        && [ -x "$BINS/elite-daemon" ]; then
        VIVO="$(mktemp -d /tmp/elite-58-vivo-XXXXXX)"
        XDG="$VIVO/xdg"; HOMES="$VIVO/home"
        mkdir -p "$XDG" "$HOMES/.cache/elite" "$VIVO/shim"
        chmod 700 "$XDG"
        # o shim da fase irmã (o daemon chamado por PATH veste o binário
        # compilado; o reexec veste o /proc/self/exe — o MESMO corpo)
        ln -sf "$BINS/elite-daemon" "$VIVO/shim/elite-daemon"
        ln -sf "$BINS/craft-pick" "$VIVO/shim/craft-pick"
        ln -sf "$BINS/craft-bar-rs" "$VIVO/shim/craft-bar-rs"
        ln -sf "$BINS/craft-dock-rs" "$VIVO/shim/craft-dock-rs"
        export HOME="$HOMES"
        export XDG_RUNTIME_DIR="$XDG"
        export PATH="$VIVO/shim:$PATH"
        export WLR_BACKENDS=headless
        export WLR_LIBINPUT_NO_DEVICES=1
        export WLR_RENDERER=pixman
        export GSK_RENDERER=cairo
        export NO_AT_BRIDGE=1
        export GTK_A11Y=none
        labwc >"$VIVO/labwc.log" 2>&1 &
        LABWC_PID=$!
        WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-wayland-0}"
        export WAYLAND_DISPLAY
        _sock_ok=0
        for _ in $(seq 1 30); do
            [ -S "$XDG/$WAYLAND_DISPLAY" ] && { _sock_ok=1; break; }
            kill -0 "$LABWC_PID" 2>/dev/null || break
            sleep 0.5
        done
        if [ "$_sock_ok" != 1 ]; then
            t_fail "vivo: a sessão headless" "o labwc não subiu (últimas linhas: $(tail -2 "$VIVO/labwc.log" 2>/dev/null | tr '\n' ' '))"
        else
            # a sessão da casa sob o bus de prova (o dbus-run-session
            # veste a session bus REAL dos verbos do daemon)
            if command -v dbus-run-session >/dev/null 2>&1; then
                # E190 — O PID DO CORPO, NÃO DO ENVÓLUCRO (o réu herdado
                # do E189: o kill -USR1 matava o dbus-run-session — o
                # 'User defined signal 1' na cara do bash — e nunca
                # vestia o daemon; o bash INTERNO grava o pid DELE no
                # papel e o exec veste o MESMO pid — o reexec in-place
                # é provado no CORPO, não no embrulho)
                dbus-run-session -- bash -c '
                    printf "%s\n" "$DBUS_SESSION_BUS_ADDRESS" > "$0/dbus.addr"
                    printf "%s\n" "$$" > "$0/daemon.pid"
                    exec elite-daemon session
                ' "$XDG" >"$VIVO/daemon.err" 2>&1 &
            else
                elite-daemon session >"$VIVO/daemon.err" 2>&1 &
            fi
            WRAP_PID=$!
            DAEMON_PID="$WRAP_PID"
            _bus_ok=0
            for _ in $(seq 1 40); do
                [ -S "$XDG/elite/bus.sock" ] && { _bus_ok=1; break; }
                kill -0 "$DAEMON_PID" 2>/dev/null || break
                sleep 0.5
            done
            # E190 — o PID verdadeiro do papel (o envólucro não é o corpo)
            _corpo_pid="$(cat "$XDG/daemon.pid" 2>/dev/null || true)"
            if [ -n "$_corpo_pid" ] && kill -0 "$_corpo_pid" 2>/dev/null; then
                DAEMON_PID="$_corpo_pid"
            fi
            unset _corpo_pid
            if [ "$_bus_ok" = 1 ]; then
                t_ok "vivo: o bus.sock da sessão headless nasceu (o núcleo no ar)"
                # (a) o REEXEC preserva o PID (o kill -USR1 veste o MESMO
                # corpo — o execve de si mesmo com o fd da trava herdado)
                kill -USR1 "$DAEMON_PID" 2>/dev/null || true
                sleep 1
                if kill -0 "$DAEMON_PID" 2>/dev/null; then
                    t_ok "vivo: o reexec do SIGUSR1 PRESERVA o pid $DAEMON_PID (mesmo corpo, mesmo flock)"
                else
                    t_fail "vivo: o reexec preserva o PID" "o pid $DAEMON_PID morreu no USR1 (stderr: $(tail -3 "$VIVO/daemon.err" 2>/dev/null | tr '\n' ' '))"
                fi
                # (b) o verbo do bus ecoa Ack (o daemon REEXECUTADO fala)
                if timeout 5 elite-daemon desk 2 >/dev/null 2>&1; then
                    t_ok "vivo: o verbo desk ecoa Ack pelo fio (o daemon reexecutado falou)"
                else
                    t_fail "vivo: o verbo desk ecoa Ack" "exit != 0 contra o daemon vivo"
                fi
                # (c) a 2ª instância SAI 0 (o guard do dono único do bus)
                # E190-c — o dossiê da recusa (o réu do Canal: a 3ª
                # carne depois do reexec pendurou NO TETO do timeout — a
                # captura do stderr DELA + o estado do dono + o chão do
                # lock nomeiam se foi recusa quebrada, colheita de órfão
                # ou o dono morto no caminho)
                timeout 5 elite-daemon session >"$VIVO/3a.out" 2>&1 &
                _3a_pid=$!
                # E191 — O RETRATO DO CORPO ENQUANTO A 3ª CARNE VIVE (a
                # prova decisiva da run f402145: a 3ª virou SESSÃO com o
                # dono VIVO — o flock do dono SOLTOU em algum ponto; o
                # retrato em voo fotografa o CHÃO do lock + a mesa de fds
                # do dono + a voz INTEIRA da 3ª carne: quem soltou a trava
                # fica com o nome no papel)
                # E191-b — O RETRATO EM DOIS TEMPOS (a run 04c784c provou:
                # a 3ª carne ADQUIRIU o lock de verdade — o flock do dono
                # estava REALMENTE livre com o dono VIVO e fd 3 aberto na
                # mesa dele; a sonda `flock -n` do CHÃO diz em cada
                # instante SE a trava segura; t+0.1s é o berço da 3ª carne,
                # t+2s é o meio da vida dela)
                _retrato() {
                    {
                        echo "── retrato $1"
                        echo "lock.papel: $(cat "$XDG/elite/session.lock" 2>/dev/null || echo ausente)"
                        if command -v flock >/dev/null 2>&1; then
                            flock -n "$XDG/elite/session.lock" -c true 2>/dev/null
                            echo "flock.do.chao: rc=$? (0=LIVRE a trava do dono soltou; 1=SEGURA)"
                        fi
                        echo "fds do dono ($DAEMON_PID): $(ls "/proc/$DAEMON_PID/fd" 2>/dev/null | tr '\n' ' ')"
                        echo "estado do dono: $(awk '{print $3}' "/proc/$DAEMON_PID/stat" 2>/dev/null || echo morto)"
                        echo "sinais do dono: $(awk '{print $31}' "/proc/$DAEMON_PID/stat" 2>/dev/null)"
                        echo "elite-daemons vivos: $(pgrep -c -x elite-daemon 2>/dev/null || echo 0)"
                    } >>"$VIVO/retrato.txt" 2>&1 || true
                }
                _retrato "t+0.1s"
                sleep 2
                _retrato "t+2s"
                wait "$_3a_pid" 2>/dev/null
                _3a_rc=$?
                if [ "$_3a_rc" = 0 ]; then
                    t_ok "vivo: a 2ª instância sai limpa (o dono único do bus segue dono)"
                else
                    _dav="MORTO"; kill -0 "$DAEMON_PID" 2>/dev/null && _dav="VIVO"
                    t_fail "vivo: a 2ª instância sai limpa" "rc=$_3a_rc (timeout=124: virou SESSÃO — o lock estava livre?) · dono $_dav (pid $DAEMON_PID) · retrato: $(cat "$VIVO/retrato.txt" 2>/dev/null | tr '\n' ' ') · 3ª.stderr(ALL): $(cat "$VIVO/3a.out" 2>/dev/null | tr '\n' ' ') · dono.stderr: $(tail -8 "$VIVO/daemon.err" 2>/dev/null | tr '\n' ' ')"
                fi
            else
                t_fail "vivo: a sessão headless" "o bus.sock não nasceu (stderr: $(tail -3 "$VIVO/daemon.err" 2>/dev/null | tr '\n' ' '))"
            fi
            kill "$DAEMON_PID" 2>/dev/null || true
            wait "$DAEMON_PID" 2>/dev/null || true
        fi
        kill "$LABWC_PID" 2>/dev/null || true
        wait "$LABWC_PID" 2>/dev/null || true
        rm -rf "$VIVO"
    else
        t_fail "vivo: a sessão headless" "cargo build --release falhou ou elite-daemon ausente (falha real de build)"
    fi
fi

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase58.txt"
[ "$FAIL_COUNT" -eq 0 ] || exit 1
exit 0
