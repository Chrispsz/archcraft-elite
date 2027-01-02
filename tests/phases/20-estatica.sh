#!/usr/bin/env bash
# tests/phases/20-estatica.sh — FASE 2: os contratos sobre os ARQUIVOS reais
# (tuning sagrado, configs, pacotes da diretriz, legado ausente, qualidade)
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 2 · ESTÁTICA REAL — os contratos na árvore ──"

AIROOTFS="elite/airootfs"

# ══ O TUNING SAGRADO (§7: nada de template genérico; só se SOMA) ══
file_has "sysctl: swappiness 180 (a casa zram)" "$AIROOTFS/etc/sysctl.d/99-elite-performance.conf" 'vm.swappiness = 180'
file_has "sysctl: vfs_cache_pressure 50" "$AIROOTFS/etc/sysctl.d/99-elite-performance.conf" 'vm.vfs_cache_pressure = 50'
# F16 — a chave MUDOU DE CASA: o runtime de jogo mora no mestre dedicado
# 99-elite-gaming.conf (um dono por chave; o 2147483642 de era cedeu ao
# 1048576 das referências EAC Linux v2 — CachyOS/Fedora/Ubuntu)
file_has "sysctl F16: max_map_count 1048576 no MESTRE DEDICADO do gaming" "$AIROOTFS/etc/sysctl.d/99-elite-gaming.conf" 'vm.max_map_count = 1048576'
file_has "sysctl F16: unprivileged_userns_clone 1 (Steam/Flatpak sandboxes)" "$AIROOTFS/etc/sysctl.d/99-elite-gaming.conf" 'kernel.unprivileged_userns_clone = 1'
file_has "sysctl F16: o performance NÃO é mais dono do max_map_count (um dono por chave — o ponteiro documenta a mudança)" "$AIROOTFS/etc/sysctl.d/99-elite-performance.conf" 'vm.max_map_count MUDOU DE CASA (F16' 
file_has "sysctl F16: a lei única do tune escreve o gaming JUNTO (write_elite_sysctl regenera os DOIS)" "elite/airootfs/usr/local/bin/elite-tune" 'wfile /etc/sysctl.d/99-elite-gaming.conf'
file_has "sysctl F16: a vigília do post-transaction cobre o gaming (o drift de jogo vale no -Syu)" "elite/airootfs/usr/local/bin/elite-post-transaction" 'ELITE_SYSCTL_GAMING=/etc/sysctl.d/99-elite-gaming.conf' 
file_has "sysctl: BBR + fq (a rede da casa)" "$AIROOTFS/etc/sysctl.d/99-elite-performance.conf" 'net.ipv4.tcp_congestion_control = bbr'
file_has "sysctl v176: o qdisc fq veste o prefixo '-' (a escrita do NOME dispara autoload do sch_fq e o hook da transação grita ENOENT — a mitigação documentada do systemd-sysctl)" "$AIROOTFS/etc/sysctl.d/99-elite-performance.conf" '-net.core.default_qdisc = fq'
file_has "udev: a regra zram da casa vence o vendor (SYSCTL 180)" "$AIROOTFS/etc/udev/rules.d/99-elite-zram.rules" 'SYSCTL{vm.swappiness}="180"'
file_has "udev: ntsync destravado (o proton da casa)" "$AIROOTFS/etc/udev/rules.d/60-ntsync.rules" 'ntsync'
file_has "modprobe: powersave de dispositivos (E38)" "$AIROOTFS/etc/modprobe.d/99-elite-powersave.conf" 'snd_hda_intel power_save=1'
file_has "modprobe: iwlwifi powersave" "$AIROOTFS/etc/modprobe.d/99-elite-powersave.conf" 'iwlwifi power_save=1'

# ── o par da diretriz 2.0 no boot (SOMA idempotente nos 2 ramos de GPU) ──
N_MIT="$(grep -c 'mitigations=off' "$AIROOTFS/usr/local/bin/elite-install-stage" 2>/dev/null || true)"
N_WDOG="$(grep -c 'nowatchdog' "$AIROOTFS/usr/local/bin/elite-install-stage" 2>/dev/null || true)"
N_PP="$(grep -c 'amdgpu.ppfeaturemask=0xffffffff' "$AIROOTFS/usr/local/bin/elite-install-stage" 2>/dev/null || true)"
if [ "$N_MIT" -ge 2 ]; then t_ok "grub: mitigations=off nos 2 ramos (AMD+NVIDIA, $N_MIT ocorrências)"
else t_fail "grub: mitigations=off nos 2 ramos" "achado $N_MIT (< 2)"; fi
if [ "$N_WDOG" -ge 2 ]; then t_ok "grub: nowatchdog nos 2 ramos ($N_WDOG)"
else t_fail "grub: nowatchdog nos 2 ramos" "achado $N_WDOG (< 2)"; fi
if [ "$N_PP" -ge 2 ]; then t_ok "grub: ppfeaturemask preservado nos 2 ramos ($N_PP)"
else t_fail "grub: ppfeaturemask preservado" "achado $N_PP (< 2)"; fi

# ══ OS CONFIGS DA SESSÃO (a interface nativa) ══
xml_ok "menu.xml nasce bem-formado" "$AIROOTFS/etc/skel/.config/labwc/menu.xml"
menu_ok "menu.xml nasce SEM texto órfão fora de tag (E146 — a gramática da casa)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml"
xml_ok "rc.xml nasce bem-formado" "$AIROOTFS/etc/skel/.config/labwc/rc.xml"
# F33 (1.0-153) — o fuzzel.ini MORREU COM O FUZZEL (o skel não planta
# config de fantasma); o INI da vez é o do seletor do portal da casa
ini_ok "portal: o config do seletor nasce com seção (a lição E137 na casa nova)" "$AIROOTFS/etc/skel/.config/xdg-desktop-portal-wlr/config"
file_absent "portal: o config do launcher de era MORREU no skel (o binário saiu da casa — nada planta config de fantasma)" "$AIROOTFS/etc/skel/.config/fuzzel/fuzzel.ini"

# 1.0-108 — O SONO E O ENCERRAR PELAS PORTAS DA CASA (o systemctl nu e o
# labwc --exit nu saem das telas: o craft-suspend espera o lock MAPEAR
# antes do freeze, o craft-logout encerra a família em ORDEM)
file_has "menu: o Suspender é verbo de primeira classe (1.0-108: pela porta do craft-suspend)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'craft-suspend'
file_has "menu: o Encerrar sessão veste o encerrar ORDEIRO (craft-logout)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'craft-logout'
file_has "menu: o Desligar é direto" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'systemctl poweroff'
file_has "menu: o Reiniciar é direto" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'systemctl reboot'
file_hasnt "menu: o ITEM da gaveta de era não volta (comentário de era é história)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'label="Apps da dock"'
file_has "rc.xml: W-n é a porta ÚNICA da rede (elite-abre-rede — a ferramenta da comunidade)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'elite-abre-rede'
file_has "rc.xml: W-S-b é o blueman-manager (a tela dedicada)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'blueman-manager'
file_has "rc.xml: o mixer é o pwvucontrol" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'pwvucontrol'
file_has "rc.xml: o editor é o gnome-text-editor" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'gnome-text-editor'
file_hasnt "rc.xml: o mousepad legado não volta" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'mousepad'
# F19 (1.0-138) — O CORE DO COMPOSITOR VESTE O JOGO: adaptiveSync e
# allowTearing em fullscreen (VRR/FreeSync LIGADO só na janela em tela
# cheia — o desktop segue em refresh fixo sem flicker de VRR em cena
# estática; o tearing SÓ na tela cheia que PEDE via wp-tearing-control —
# o desktop segue tear-free). O <keyboard> segue INTOCÁVEL nesta frente
# (a fronteira com a irmã).
file_has "rc.xml F19: o VRR veste fullscreen (labwc-config(5) §CORE — o desktop em refresh fixo, o jogo no refresh variável)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<adaptiveSync>fullscreen</adaptiveSync>'
file_has "rc.xml F19: o tearing veste fullscreen (wp-tearing-control-v1 — só a tela cheia que pede)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<allowTearing>fullscreen</allowTearing>'
file_hasnt "rc.xml F19: o adaptiveSync auto de era não volta" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<adaptiveSync>auto'
file_hasnt "rc.xml F19: o allowTearing no de era não volta" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<allowTearing>no<'
file_has "rc.xml F19: a rede de fósseis do rice ganha o pré-F19 (1e692f2a — quem segura a velha renova)" "elite/airootfs/usr/local/bin/craft-rice" '1e692f2ab58c39841169b594e7502ebb8e47386ce959ed770b04c4635cd9ecce'
# ══ F16.2 (1.0-139) — O SISTEMA E O TECLADO CONSOLIDADOS (a frente da
#     dose: o grub-btrfsd vivo, o gamemode autorizado no rig, o chaveiro
#     sem contradição, o escudo D-Bus único, os fósseis .bak coletados e
#     o teclado de uma voz só) ══
file_has "build F16.2→v156: o inotify-tools é depends= duro (o inotifywait do grub-btrfsd — o daemon não morre no boot; F33: o gpu-screen-recorder do botão de gravação herda o posto de cauda; v156: o cliphist aposentou com o W-v — o wl-clipboard segue de carriage do craft-shot)" ".ci/build.sh" 'inotify-tools rtkit wl-clipboard power-profiles-daemon)'
file_hasnt "packages F16.2: o inotify-tools NÃO volta ao debloat (a dose o entrega na transação)" "elite/packages.remove" '^inotify-tools$'
file_has "build F16.2: a regra polkit do gamemode no pacote (/etc/polkit-1/rules.d)" ".ci/build.sh" '50-elite-gamemode.rules" "${pkgdir}/etc/polkit-1/rules.d/50-elite-gamemode.rules'
file_has "build v170.5: o GRUPO polkitd no pacote (o Qkk compara o NOME — o GID incorreto do dump-comp morre)" ".ci/build.sh" 'install -dm750 -o root -g polkitd "${pkgdir}/etc/polkit-1/rules.d"'
file_has "build v170.5: as regras do pacote vestem root:polkitd (49/50-power/50-gamemode no mesmo grupo)" ".ci/build.sh" 'install -m644 -o root -g polkitd "${startdir}/files/etc/polkit-1/rules.d/49-elite.rules"'
if grep -q 'install -m644 "${startdir}/files/etc/modules-load.d/elite-sensors.conf"' ".ci/build.sh" 2>/dev/null; then
    t_fail "build v170.5: o elite-sensors.conf não volta ao rastreamento estático (o arquivo é GERADO pela sonda E106/5b a cada dose — o Qkk flagrava mtime/tamanho/sha em TODO dose)"
else
    t_ok "build v170.5: o elite-sensors.conf fora do pacote (o probe é o dono; o airootfs da ISO segue com os candidatos)"
fi
file_has "build F16.2: a regra polkit do gamemode no cinto (mestre para o post-upgrade)" ".ci/build.sh" '50-elite-gamemode.rules" "${pkgdir}/usr/local/share/elite/polkit/50-elite-gamemode.rules'
file_has "dose F16.2: o post-upgrade entrega a regra do gamemode pela escola E150 (ausente nasce, divergente renova)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '_PKGM_SRC="/usr/local/share/elite/polkit/50-elite-gamemode.rules"'
file_hasnt "dose F16.2: o gnome-keyring NÃO volta à higiene E132 (o chaveiro é da casa desde a F16)" "elite/airootfs/usr/local/bin/elite-dose" 'impala gnome-keyring mousepad'
file_has "dose F16.2: o PAM do sddm casa pela âncora TOLERANTE (qualquer largura de espaço — o contrato sobrevive ao papel do upstream)" "elite/airootfs/usr/local/bin/elite-post-upgrade" "^[[:space:]]*session[[:space:]]+include[[:space:]]+system-login"
file_has "dose F16.2: o override gêmeo do playerctld é COLETADO do rig (uma porta, uma fechadura — só o escudo Exec=/usr/bin/false veste)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '_pc_ovr="/usr/local/share/dbus-1/services/org.mpris.MediaPlayer2.playerctld.service"'
file_has "dose F16.2: o coolercontrold é REINICIADO na dose com a prova is-active no journal" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'systemctl restart coolercontrold.service'
file_has "dose F16.2: a varredura dos fósseis .bak (pam.d/sddm/labwc/elite — originais intocados)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '/etc/sddm.conf.bak-elite-inputmethod'
file_has "clean F16.2: a fase 1 coleta os fósseis .bak da casa (o mestre no lugar é a prova)" "elite/airootfs/usr/local/bin/elite-clean" '/etc/pam.d/*.bak-*'
file_has "wake F16.2: o banner do apply na LEI PURA 1.0-108 (alinhado ao status de sempre)" "elite/airootfs/usr/local/bin/craft-wake-guard" '(1.0-108 — a LEI PURA: todo USB dorme'
file_hasnt "wake F16.2: o banner 1.0-107.2 de era não volta (dizia a política velha)" "elite/airootfs/usr/local/bin/craft-wake-guard" '1.0-107.2 — todo USB dorme'
file_has "rc.xml F16.2: a rede de fósseis do rice ganha o pré-F16.2 (d316ae06 — quem segura a velha renova)" "elite/airootfs/usr/local/bin/craft-rice" 'd316ae06e55543b93a0fa42e0cd094c8cb0d61f487306a1d18722125b4324b13'
file_has "ci F16.2: o molde da mensagem viaja no repo (a lei §6.1 na cara de quem escreve)" ".gitmessage" 'Co-Authored-By'
file_has "agents F16.2: a lei do commit sem Co-authored-by na cara de quem escreve (a faxina do 1.0-174 vestiu a constituição de 1442 linhas no molde curto)" "AGENTS.md" 'Commits sem trailer `Co-authored-by:`'
file_has "ci F16.2: tests.yml sem credencial persistida (a higiene do checkout)" ".github/workflows/tests.yml" 'persist-credentials: false'
file_absent "ci PR1: workflow de manutenção mensal removido" ".github/workflows/maintenance.yml"
file_has "ci F16.2: verify-install.yml sem credencial persistida" ".github/workflows/verify-install.yml" 'persist-credentials: false'
# ══ F20 (1.0-140) — O SHELL RUST MADURO (o gerenciador central de ══
#     overlays com hierarquia rígida, o arraste dos pins por movimento
#     6px/250ms, o luto E101 do guard E88 e o player com título-foco) ══
file_has "bus F20→v186: a mensagem do fecho cruzado no fio veste o cards (o gerenciador central de overlays — quem abre avisa a casa)" "crates/elite-core/src/lib.rs" 'cards: bool,'
file_has "bar F20→v186: a abertura EXCLUSIVA dos menus pelo verbo único do daemon (a gaveta desce por SIGTERM no daemon — nunca pelo toggle do craft-apps)" "crates/craft-bar-rs/src/ui.rs" 'fn abre_exclusivo('
file_has "bar F20→v186: o comando de abertura fecha os irmãos pelo verbo do daemon (pede_fecho_universal)" "crates/craft-bar-rs/src/ui.rs" 'fn pede_fecho_universal('
file_has "daemon v178→v186: a gaveta desce pelo SIGTERM do comm no daemon (o cliente não segura pkill)" "crates/elite-daemon/src/main.rs" 'sinal_para_comms(&["nwg-drawer"], libc::SIGTERM)'
file_has "bar F20: o lança-externa fecha tudo (pwvucontrol/blueman/elite-abre-rede — a janela nova nasce à vista)" "crates/craft-bar-rs/src/ui.rs" 'fn fecha_overlays_da_barra('
file_has "bar F20: o TÍTULO do player é botão de FOCO (clicar no título traz o reprodutor à frente e fecha overlays)" "crates/craft-bar-rs/src/ui.rs" 'btn_titulo.connect_clicked'
file_has "bar F20: o cross-dismiss pelo fio (outra superfície abriu — os menus descem; o who livra o autor)" "crates/craft-bar-rs/src/ui.rs" 'if who != "craft-bar-rs"'
file_has "dock F20: abrir o menu de contexto desce a gaveta E avisa a casa pelo fio (a hierarquia rígida)" "crates/craft-dock-rs/src/ui.rs" 'fn abre_menu_dock'
file_has "dock F20: o fecho cruzado pelo fio na dock (os menus dela descem quando outra superfície assume)" "crates/craft-dock-rs/src/ui.rs" 'if who != "craft-dock-rs"'
file_has "dock F20→v186: o fecho cruzado veste o verbo único do daemon (a janela nasce à vista de TODAS as superfícies)" "crates/craft-dock-rs/src/ui.rs" 'fn fecha_overlays_cruzados('
file_has "dock F20: o limiar de ARRASTO 6px (o gesto de movimento — a tolerância do clique de sempre re-vestida)" "crates/craft-dock-rs/src/ui.rs" 'const ARRASTO_PX: f64 = 6.0;'
# F32 (1.0-152) → F33 (1.0-153) — O DND EXTERNO MORREU COM A PROVA DO COMPOSITOR:
#     o wl_data_device.start_drag do DragSource era DESCARTADO pelo labwc
#     (sem foco ativo de seat no Layer::Top com KeyboardMode::None, em
#     conflito com o próprio GtkButton) — a F33 veste o GestureDrag
#     IN-PROCESS: o gesto NUNCA sai do processo (zero protocolo Wayland),
#     o LIMIAR de 8px da casa arma o arraste (o clique curto segue
#     clique, o direito segue menu) e o alvo é julgado pelo ponteiro
#     DENTRO da pílula (o juízo puro alvo_do_arraste em main.rs).
file_has "dock F33: o GestureDrag IN-PROCESS no pin (o DnD externo do Wayland morre — o gesto nunca sai do processo)" "crates/craft-dock-rs/src/ui.rs" 'gtk::GestureDrag::new()'
file_has "dock F33: o LIMIAR de 8px arma o arraste (o clique curto JAMAIS vira arraste; o eco de 6px de era cede ao 8 da diretriz)" "crates/craft-dock-rs/src/main.rs" 'const ARRASTO_DOCK_PX: f64 = 8.0;'
file_has "dock F33: o juízo puro do alvo pelo ponteiro (a geometria dos pins + a metade do alvo — o antes/depois é matemática testável)" "crates/craft-dock-rs/src/main.rs" 'pub fn alvo_do_arraste('
file_has "dock F33: o limiar EUCLIDIANO puro do armar (a hipotenusa > 8px — o teste de unidade julga a matemática, não o olho)" "crates/craft-dock-rs/src/main.rs" 'pub fn arrasto_valido('
file_has "dock F33: o fim do gesto ALIMENTA o drop pela IDENTIDADE (a reordenação por linha inteira preserva comentário e hint)" "crates/craft-dock-rs/src/ui.rs" 'aplica_drop'
file_has "dock F20→F33: a classe canônica .dragging no pin puxado (a borda mauve 2px — a linguagem visual de sempre no arraste in-process)" "crates/craft-dock-rs/src/ui.rs" 'add_css_class("dragging")'
file_has "css F20: a borda mauve SÓLIDA 2px no .dragging (o acento #cba6f7 da casa)" "crates/elite-core/assets/theme.css" 'border: 2px solid #cba6f7;'
file_has "css F20: os vizinhos deslizam (transição transform+margin de 150ms — o reorder vira movimento suave)" "crates/elite-core/assets/theme.css" 'transition: transform 150ms ease, margin 150ms ease;'
file_has "css F20: o botão do TÍTULO do player veste a pele chata (zero moldura — a porta existe sem gritar)" "crates/elite-core/assets/theme.css" '#barbox #playerbtn button {'
file_has "dock F20→F29: o LUTO E101 de 3s no guard E88 (o prazo + o EXIT STATUS — o single-instance limpo aposenta calado)" "crates/craft-dock-rs/src/ui.rs" 'luto: HashMap<String, (Instant, bool)>' 
file_has "dock F20: o julgamento do luto no tick (mapeou no prazo = aposenta em silêncio; venceu = libera honesto)" "crates/craft-dock-rs/src/ui.rs" 'guard aposentado: {k} mapeou NO LUTO E101'
file_has "daemon F20/E33: o comentário do acordar fala a PILHA NATIVA (iwd+networkd — o ConnMan aposentou na E200, o papel não mente)" "crates/elite-daemon/src/main.rs" 'o ConnMan APOSENTOU'
# ══ F21 (1.0-141) — O EAC VESTE SOZINHO E A GPU SEM PALPITE (a frente ══
#     da dose: o traje EAC Linux v2 automático pela dose + hook de
#     launcher, o gpu_device dinâmico pela sonda sysfs — a lei F16
#     intacta: nenhuma chave/NVRAM de Secure Boot tocada) ══
file_exists "eac F21: o binário elite-eac nasce na casa (o ensuredor do traje Linux v2)" "elite/airootfs/usr/local/bin/elite-eac"
file_has "eac F21: o ensure é idempotente por pacman -Qq + sonda de entrada (a escola E129)" "elite/airootfs/usr/local/bin/elite-eac" 'pacman -S --needed --noconfirm'
file_has "eac F21: o gate do gatilho (sem launcher e sem traje parcial o ensure CALA — nada de kernel dedicado em máquina sem jogo)" "elite/airootfs/usr/local/bin/elite-eac" 'sem launcher e sem traje parcial'
file_has "eac F21: o eac-setup com stdin fechado e timeout (a transação do pacman NUNCA pendura)" "elite/airootfs/usr/local/bin/elite-eac" 'timeout 180 eac-setup </dev/null'
file_has "eac F21: a LEI DO db.lck (a dose corre no lock preso — o worker systemd-run desacoplado veste com o banco livre)" "elite/airootfs/usr/local/bin/elite-eac" 'elite-eac-veste'
file_has "eac F21: o colar anti-recursão do worker (o pacman dele re-convoca os hooks — o colar mata a re-entrada)" "elite/airootfs/usr/local/bin/elite-eac" 'ELITE_EAC_CHILD'
file_has "eac F21: o reboot para a entrada EAC NUNCA corre sozinho (o eac-setup boot é escolha do momento de jogar)" "elite/airootfs/usr/local/bin/elite-eac" 'eac-setup boot` (o reboot para a'
file_has "eac F21: o --status é READ-ONLY e nomeia as pendências sem julgar (a lei E90)" "elite/airootfs/usr/local/bin/elite-eac" 'o retrato READ-ONLY'
file_has "eac F21: o LIVE não é cliente (chaves e entradas pertencem ao disco instalado)" "elite/airootfs/usr/local/bin/elite-eac" '/run/archiso'
file_has "dose F21: o post-upgrade convoca o ensure em TODA dose (a constituição §4 contra o manual de jogo)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '/usr/local/bin/elite-eac --ensure'
file_has "hook F21: o elite-eac-launcher.hook nasce no build (steam/heroic/lutris na transação = traje no mesmo fôlego)" ".ci/build.sh" 'elite-eac-launcher.hook'
file_has "build F21: o hook do EAC entra no pacote (usr/share/libalpm/hooks — o gatilho estreito de verdade)" ".ci/build.sh" 'elite-eac-launcher.hook" "${pkgdir}/usr/share/libalpm/hooks/elite-eac-launcher.hook'
file_has "status F21: a linha do traje EAC v2 no bloco boot & gaming do elite-tune" "elite/airootfs/usr/local/bin/elite-tune" 'traje EAC v2:'
file_has "doctor F21: o render_boot_gaming ganha os fatos EAC (kernel + entrada — a auditoria instantânea em Rust tipado)" "crates/elite-daemon/src/doctor.rs" 'eac_kernel: bool'
file_has "doctor F21: a sonda EAC lê o kernel dedicado em /usr/lib/modules (zero fork)" "crates/elite-daemon/src/doctor.rs" 'ends_with("-eac")'
file_has "gamemode v170.2: o mestre mínimo fala o DONO ÚNICO do sysfs (o elite-power com snapshot EXATO)" "elite/airootfs/etc/gamemode.ini" 'DONO UNICO DO SYSFS DE PERFORMANCE: O ELITE-POWER'
file_hasnt "gpu F21: o PALPITE fixo gpu_device=1 não volta ao overlay (verdade no rig da casa, mentira nas outras máquinas)" "elite/airootfs/etc/gamemode.ini" 'gpu_device=1'
file_has "gamemode v170.2→v178: o post-transaction COLHE as linhas de GPU de era do rig (o desiredgov SAI da colheita — voltou ao mestre como SILENCIADOR do cpugovctl)" "elite/airootfs/usr/local/bin/elite-post-transaction" 'for _gm_ln in softrealtime apply_gpu_optimisations amd_performance_level gpu_device; do'
file_has "gamemode v178: O SILENCIADOR DO CPUGOVCTL no mestre (o desiredgov=powersave casa o desejo com o driver — o gamemoded NEM chama o pkexec, o 'Not authorized' do journal morre na fonte)" "elite/airootfs/etc/gamemode.ini" 'desiredgov=powersave'
file_has "gamemode v178: o silenciador veste o RIG VIVO na transação (a chave ausente nasce no [general])" "elite/airootfs/usr/local/bin/elite-post-transaction" 'a desiredgov=powersave'
if grep -q '^desiredgov=performance' "elite/airootfs/etc/gamemode.ini" 2>/dev/null; then
    t_fail "gamemode v170.2→v178: o desiredgov=performance de era NÃO volta (só o powersave silenciador vive no mestre)" "a linha desiredgov=performance AINDA no mestre"
else
    t_ok "gamemode v170.2→v178: o desiredgov de era morreu (o powersave de v178 é o silenciador, não um segundo dono do sysfs)"
fi
file_has "gamemode v171: o GameMode não altera split-lock (o elite-power permanece dono exclusivo)" "elite/airootfs/etc/gamemode.ini" 'disable_splitlock=0'
file_hasnt "gamemode v171: nenhuma chamada procsysctl fica no mestre" "elite/airootfs/etc/gamemode.ini" 'procsysctl'
file_has "gamemode v171: a fixture AMD exige governor powersave no perfil balanceado" "tests/phases/59-jogo-rig.sh" 'perfil AMD: o balanceado veste powersave'
file_has "gamemode v171: a fixture AMD exige EPP balance_performance" "tests/phases/59-jogo-rig.sh" 'perfil AMD: o balanceado preserva EPP balance_performance'
file_hasnt "chooser v171: o popover não mantém idle_add contínuo" "crates/craft-portal-chooser/src/ui.rs" 'glib::idle_add'
file_has "chooser v171: as respostas cruzadas voltam pelo contexto GTK" "crates/craft-portal-chooser/src/ui.rs" 'contexto.invoke'
file_has "dump v171: ClientCount lê propriedade via get-property e valida o tipo i" "crates/craft-dump-rs/src/main.rs" 'parse_busctl_i32'
file_has "dump v171: o parser ClientCount rejeita tipo inesperado" "crates/craft-dump-rs/src/lib.rs" 'f171_clientcount_parseia_o_tipo_e_valor_de_busctl'
file_has "dump v171: o teto vivo de nofile é 1048576" "crates/craft-dump-rs/src/main.rs" 'a casa: 1048576'
file_has "dump v171: processos usam /usr/bin/ps e não o alias procs" "crates/craft-dump-rs/src/main.rs" 'vec!["/usr/bin/ps", "aux", "--sort=-rss"]'
file_has "dump v171: ausência de privilégio nomeia o requisito sudo" "crates/craft-dump-rs/src/main.rs" 'polkit: (requer sudo)'
file_has "dump v171: pacman -Qkk polkit é executado apenas como root" "crates/craft-dump-rs/src/main.rs" 'args(["-Qkk", "polkit"])'
file_hasnt "dump v171: caudas de log não são repetidas na seção curta" "crates/craft-dump-rs/src/main.rs" 'as caudas da sessão (~/.cache/elite'
# v175 — O SIGABRT DO CRAFT-DUMP (a perícia do dump-174 §15: o core de
# 63.3K de 23/dez 17:26 — o panic=abort da casa virava o pânico do
# println! no cano fechado em abort + coredump; o SIGPIPE de volta é a
# morte limpa do Unix)
file_has "dump v175: o SIGPIPE volta ao default do Unix (o pânico de stdout no cano fechado morre com o sinal, não com abort+core)" "crates/craft-dump-rs/src/main.rs" 'libc::signal(libc::SIGPIPE, libc::SIG_DFL)'
file_has "gamemode v170.5: a perícia do dump documentada no mestre (a cura polkit nomeada)" "elite/airootfs/etc/gamemode.ini" 'A cura em duas'
file_has "daemon v170.5: a cerca do gamepad no le_cabo (o Battery de periférico scope Device não veste o cabo)" "crates/elite-daemon/src/game.rs" 'v170.5 — A CERCA DO GAMEPAD'
file_has "gpu F21: a função ensure_gpu_device_dynamic no tune (firstboot e interativo — a sonda única dos DOIS modos)" "elite/airootfs/usr/local/bin/elite-tune" 'ensure_gpu_device_dynamic() {'
file_has "gamemode v170.2: o convite da limpeza no tune (o [gpu] de era sai dos DOIS modos do tune)" "elite/airootfs/usr/local/bin/elite-tune" 'O GAMEMODE PERDE O [gpu]'
file_has "doc F21: o §6 da doc da frente 16 fala o caminho AUTOMÁTICO (a dose veste — o manual de 4 comandos morre)" "docs/SECUREBOOT-GAMING.md" 'veste sozinho'
file_has "build v184.0: pkgrel 184.0 acompanha os Lotes 2/3/4 da auditoria (lei E41 no mesmo commit)" ".ci/build.sh" 'pkgrel=186.0'
# F19 — O RUNTIME DE JOGO NA SESSÃO (BLOCO 5 do environment): o par
# Proton/SDL veste a mesa (wayland misto + ntsync nativo + SDL
# wayland-first com x11 de queda); o Qt/Electron seguem as leis de era
# do Bloco 3 (determinística da casa vence o template genérico).
# v170.1 — O PROTON_ENABLE_WAYLAND GLOBAL SAIU (opt-in por jogo:
# `PROTON_ENABLE_WAYLAND=1 %command%` no launch do Steam — o global
# prendia mouse/teclado no Alt+Tab e travava o F11 dos jogos XWayland).
file_has "environment F19: a versão v2.4.0 (o BLOCO 5 nasce)" "$AIROOTFS/etc/skel/.config/labwc/environment" 'v2.4.0'
if grep -q '^PROTON_ENABLE_WAYLAND=' "$AIROOTFS/etc/skel/.config/labwc/environment" 2>/dev/null; then
    t_fail "environment v170.1: o PROTON_ENABLE_WAYLAND global NÃO veste a sessão (opt-in por jogo)" "a linha de atribuição de era AINDA no environment"
else
    t_ok "environment v170.1: o PROTON_ENABLE_WAYLAND global NÃO veste a sessão (opt-in por jogo)"
fi
file_has "environment v170.1: a nota do opt-in POR JOGO está no papel" "$AIROOTFS/etc/skel/.config/labwc/environment" 'OPT-IN POR JOGO'
file_has "environment F19: PROTON_USE_NTSYNC=1 (o ntsync do kernel 6.14+ — módulo no boot, /dev 0666)" "$AIROOTFS/etc/skel/.config/labwc/environment" 'PROTON_USE_NTSYNC=1'
file_has "environment F19: SDL_VIDEODRIVER wayland-first com x11 de queda (o SDL2 de fábrica é x11-first)" "$AIROOTFS/etc/skel/.config/labwc/environment" 'SDL_VIDEODRIVER=wayland,x11'
file_has "environment F19: o bloco de entrega pros rigs vivos existe (8f — a mesma escola 8b/8e)" "elite/airootfs/usr/local/bin/elite-tune" '8f. F19 (1.0-138)'
file_has "tune v170.1: o 8f NÃO veste mais o PROTON_ENABLE_WAYLAND (a lista da F19 é NTSYNC+SDL)" "elite/airootfs/usr/local/bin/elite-tune" "for _f19v in 'PROTON_USE_NTSYNC=1' 'SDL_VIDEODRIVER=wayland,x11'; do"
file_has "tune v170.1: o 8f CURA o global de era (a linha sai do environment vivo)" "elite/airootfs/usr/local/bin/elite-tune" 'PROTON_ENABLE_WAYLAND global sai do environment'
file_has "tune F19: o cache de shader veste 12G (o 2G de era mal segurava a segunda partida)" "elite/airootfs/usr/local/bin/elite-tune" 'MESA_SHADER_CACHE_MAX_SIZE=12G'
file_has "tune F19: a migração 2G→12G dos rigs de era (sed ancorado — zero chave duplicada)" "elite/airootfs/usr/local/bin/elite-tune" 'MESA_SHADER_CACHE_MAX_SIZE=2G$'
# F19 — O FÓSSIL DO REGEN: o post-upgrade não replanta o
# vm.max_map_count=2147483642 (a chave é do 99-elite-gaming.conf desde
# a F16 — um dono por chave; o regen só atingia rigs velhos e mentia a
# lei em cada passada)
file_has "post-upgrade F19: o regen aponta o dono novo do max_map_count (o comentário-âncora)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'vm.max_map_count: MUDOU DE CASA (F16'
file_hasnt "post-upgrade F19: o fóssil 2147483642 do regen não volta" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'vm.max_map_count = 2147483642'
# POL 04-12 (área 2 · elite-tune) — O SECO VESTE O SECO E O GATE E126
# VESTE O ENXERTO: dry é seco no corpo INTEIRO do apply_grub_tokens (os
# seds/printf do grub descem pelo run()/guard — o --dry-run não grava
# nada) e as 2 masks do interativo vestem o run() do espelho firstboot;
# o lactd do enxerto interativo ganha o gate de vendor (a MESMA lei nos
# DOIS caminhos — revisar um caminho É revisar o outro, E37/E126).
file_has "tune POL: o timeout do GRUB só desce pelo run (dry é seco no corpo do apply_grub_tokens)" "elite/airootfs/usr/local/bin/elite-tune" "run sed -i -E 's/^GRUB_TIMEOUT=.*/GRUB_TIMEOUT=2/' /etc/default/grub"
file_has "tune POL: o printf do timeout veste o guard explícito (run+redirecionamento carregaria o eco do plano junto)" "elite/airootfs/usr/local/bin/elite-tune" "(( DRY )) || printf 'GRUB_TIMEOUT=2"
file_has "tune POL: a normalização das aspas desce pelo run" "elite/airootfs/usr/local/bin/elite-tune" 'run sed -i "s|^GRUB_CMDLINE_LINUX_DEFAULT=.*|GRUB_CMDLINE_LINUX_DEFAULT=\"${_vnorm}\"|'
file_has "tune POL: a dedup do splash desce pelo run" "elite/airootfs/usr/local/bin/elite-tune" 'run sed -i "s|^GRUB_CMDLINE_LINUX_DEFAULT=.*|GRUB_CMDLINE_LINUX_DEFAULT=\"${_novo}\"|'
file_has "tune POL: a remoção do thp=always desce pelo run" "elite/airootfs/usr/local/bin/elite-tune" "run sed -i -E 's/transparent_hugepage=always"
file_hasnt "tune POL: o sed NU do timeout não volta (o run é a porta do seco)" "elite/airootfs/usr/local/bin/elite-tune" "      sed -i -E 's/^GRUB_TIMEOUT="
file_hasnt "tune POL: a mask NUA do interativo não volta (o espelho firstboot veste run)" "elite/airootfs/usr/local/bin/elite-tune" 'systemctl mask NetworkManager-wait-online.service >/dev/null'
# F35: a FUNÇÃO ÚNICA lact_veredito é chamada pelos DOIS caminhos (o gate
# de era virou função — a lei E37 de sempre: revisar um É revisar o outro)
N_GATE="$(grep -cE '^[[:space:]]*lact_veredito[[:space:]]*$' "$AIROOTFS/usr/local/bin/elite-tune" 2>/dev/null || true)"
if [ "$N_GATE" -ge 2 ]; then t_ok "tune POL: o gate E126 do lactd veste os DOIS caminhos (firstboot + enxerto interativo — $N_GATE ocorrências)"
else t_fail "tune POL: o gate E126 do lactd veste os DOIS caminhos" "achado $N_GATE (< 2)"; fi
file_has "tune POL→F35: o gate de AMD mora na FUNÇÃO ÚNICA (o notebook sem dGPU desliga — a MESMA lei nos DOIS caminhos)" "elite/airootfs/usr/local/bin/elite-tune" 'if [ "${VENDOR:-}" != "amd" ]; then'
file_has "tune F35: a certificação lista o power-profiles-daemon na mesa de serviços" "elite/airootfs/usr/local/bin/elite-tune" 'coolercontrold power-profiles-daemon; do'
file_has "autostart: o orquestrador ÚNICO é o elite-daemon session" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'elite-daemon session'
file_hasnt "autostart: o craft-bars não volta (a cola sh morreu)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'craft-bars &'
file_hasnt "autostart: nenhuma spawn direta de waybar" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'waybar &'
# o autostart é o berço do FRAME 0 — o AMBIENTE no D-Bus (labwc:wlroots),
# os ALICERCES que não dependem do supervisor (swaybg, agente polkit com
# guard pgrep, fix-keys) e UM SÓ orquestrador (elite-daemon session no
# bloco BEGIN/END). O daemon doente de 1.0-107.3 levava o berço junto —
# agora o frame 0 nasce de pé por conta própria. v156: o cliphist deixou
# de ser alicerce (o historiador de clipboard aposentou com o W-v).
file_has "autostart: o AMBIENTE no D-Bus antes de tudo (labwc:wlroots da diretriz)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'XDG_CURRENT_DESKTOP=labwc:wlroots'
file_has "autostart: o swaybg é alicerce de frame 0 (não depende do motor)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'swaybg -m fill'
file_has "autostart F4: o agente polkit nasce com guard pgrep do COMM TRUNCADO (UM só na sessão — o kernel corta em 15 chars)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'pgrep -x lxqt-policykit-'
file_has "autostart: o automount é EVENTO do daemon (E190 T4 — o udiskie APOSENTOU)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'ouvidor UDisks2'
file_has "autostart: o keyring de sempre (craft-fix-keys)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'craft-fix-keys'
file_hasnt "autostart v156: o watcher do cliphist MORREU do skel (o historiador de clipboard aposentou com o W-v — o fechamento da v156)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'cliphist store'
file_has "autostart: o bloco gerenciado do orquestrador (E146)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'BEGIN ELITE-DAEMON-SESSION'
# PROIBIDO no autostart (linha VIVA): o swaync é do SUPERVISOR (a lei
# 1.0-107 — o elite-daemon session é o ÚNICO dono da central), o
# udiskie/blueman-applet/nm-applet são APOSENTADOS (E190 T4 — o automount
# é evento do ouvidor UDisks2 do daemon; o Bluetooth é da barra; a rede é
# do ConnMan + elite-abre-rede SOB DEMANDA, E195 T2) e o
# resto é fóssil de era; o corpo congelado de dose antiga é fóssil que
# o elite-heal-sessao reconstrói do mestre
_nao_residente="$(grep -vE '^[[:space:]]*(#|$)' "$AIROOTFS/etc/skel/.config/labwc/autostart" 2>/dev/null \
    | grep -cE '(^|[[:space:]/])(swaync|swayosd-server|polkit-gnome|waybar|craft-bars|craft-toplevel|swayidle|udiskie|blueman-applet|nm-applet)([[:space:]]|&|$)' || true)"
if [ "${_nao_residente:-0}" -eq 0 ]; then
    t_ok "autostart: ZERO residente proibido em linha viva (o swaync é do supervisor; o automount/bluetooth/rede são do daemon — 1.0-108/E190/E193)"
else
    t_fail "autostart: ZERO residente proibido em linha viva" \
        "$_nao_residente spawn(s) fóssil(is) — o swaync/swayosd são do supervisor, os outros são de era morta"
fi
unset _nao_residente

# ══ O PACOTE (as ferramentas dedicadas da diretriz, o debloat) ══
# 2.0 Fase 2 — o swayidle APOSENTOU (a vigília é do elite-daemon nativo)
PKG="elite/packages.add"
# E200 F2/F3 → F29 — A SUÍTE OFICIAL DA AUDITORIA (os mirrors falaram:
# o connman/cmst/iwgtk são AUR-only e o brave-origin aposentou na E199 —
# a família de [extra]/[cachyos] veste a dose: pilha de rede nativa e as
# ferramentas dedicadas do menu; F29: o par ufw/gufw e o file-roller
# SAÍRAM (curadoria — sob demanda/zero redundância) e o EXTRATOR
# PADRÃO completo + o gamemode + o ffmpegthumbnailer ENTRAM)
for p in iwd blueman pwvucontrol coolercontrol nwg-drawer gnome-text-editor papers firefox swayosd lxqt-policykit xarchiver thunar-archive-plugin unzip unrar zstd ffmpegthumbnailer gamemode resources paru cachyos-packageinstaller; do
    file_line_exact "packages.add: a ferramenta dedicada $p" "$PKG" "$p"
done
# v161 — A PILHA DA LOJA E A PONTE DE CLIPBOARD (a dose fecha a conta do
# dump-profundo-v160: xclip ausente matava a ponte, paru ausente matava a
# porta AUR da Loja v2.0.2, o espelho sem grade e o yay duplicando o posto)
for p in xclip paru cachyos-rate-mirrors flatpak octopi; do
    file_line_exact "packages.add v161: a pilha da Loja/ponte $p" "$PKG" "$p"
done
# v163 — O MIRRORLIST QUE O GRADE LÊ (a evidência do dump-profundo-v162 §5:
# a Loja morria no erro 255 ao classificar espelhos — o cachyos-rate-mirrors
# lê o /etc/pacman.d/cachyos-mirrorlist que SÓ o pacote cachyos-mirrorlist
# entrega) E O TRIO REDUNDANTE SAI DA FÁBRICA (o yay duplicava o paru, o
# reflector é o grade do ARCH puro e o rate-mirrors genérico duplicava o
# grade da casa — o debloat colhe dos rigs e a lista veda a volta)
file_line_exact "packages.add v163: o cachyos-mirrorlist alimenta o grade (o erro 255 da Loja morre)" "$PKG" 'cachyos-mirrorlist'
file_line_exact "packages.remove v163: o yay de fora (o paru é o ÚNICO ajudante AUR)" "elite/packages.remove" 'yay'
file_line_exact "packages.remove v163: o reflector de fora (o grade é o cachyos-rate-mirrors)" "elite/packages.remove" 'reflector'
file_hasnt "packages.remove v163→v165: o rate-mirrors SAIU da lista de fábrica (é DEPENDÊNCIA do cachyos-rate-mirrors — a âncora do elite-update; o grade da casa precisa dele)" "elite/packages.remove" '^rate-mirrors$'
file_line_absent "packages.add v161: o yay NÃO volta (o paru é o ÚNICO ajudante AUR da casa)" "$PKG" '^yay$'
# E190 T4 — O AUTOMOUNT É EVENTO DO DAEMON (zero residentes legados):
# o udiskie Python APOSENTOU de novo e AGORA de verdade (o ouvidor
# UDisks2 do elite-daemon monta no evento) — a linha sai do packages.add
# de volta e o debloat da pós-transação colhe o rig vivo
file_line_absent "packages.add: o udiskie NÃO volta (E190 — o automount é evento do daemon)" "$PKG" 'udiskie'
file_line_absent "packages.add F29: o ufw NÃO volta (o firewall é sob demanda — a curadoria)" "$PKG" '^ufw$'
file_line_absent "packages.add F29: o gufw NÃO volta (o par saiu junto — zero GUI sem pedido)" "$PKG" '^gufw$'
file_line_absent "packages.add F29: o file-roller NÃO volta (o xarchiver é o gerenciador — zero redundância)" "$PKG" '^file-roller$'
file_line_exact "packages.add: o adwaita-icon-theme garante o cursor do greeter (CursorTheme=Adwaita)" "$PKG" 'adwaita-icon-theme'
file_line_absent "packages.add: o hyprpolkitagent NÃO volta (o polkit é ÚNICO)" "$PKG" 'hyprpolkitagent'
file_line_exact "packages.remove: o xorg-server aposentado (o greeter veste wayland — E151)" "elite/packages.remove" 'xorg-server'
file_line_exact "packages.remove: o udiskie APOSENTADO de verdade (E190 T4 — o automount é evento do daemon)" "elite/packages.remove" 'udiskie'
file_line_exact "packages.remove: o hyprpolkitagent aposentado (o lxqt-policykit é o ÚNICO)" "elite/packages.remove" 'hyprpolkitagent'

# ══ E200 F2/F3 — OS CONTRATOS DO FECHAMENTO (a reconciliação da       ══
# ══ auditoria dos mirrors: zero esquizofrenia add∩remove, a suíte     ══
# ══ completa presente e a impressão FORA da dose (F5 — sob demanda)  ══
# ZERO INTERSEÇÃO add∩remove (a esquizofrenia que a porteira caça: um
# nome NAS DUAS listas é a dose prometendo e removendo o mesmo pacote)
_e200_inter=$(comm -12 <(grep -E '^[a-z0-9][a-z0-9._+-]*\+?-[0-9]' /dev/null 2>/dev/null; grep -E "^[a-z0-9][a-z0-9._+-]*$" "$PKG" | sort -u) \
    <(grep -E "^[a-z0-9][a-z0-9._+-]*$" "elite/packages.remove" | sort -u))
if [ -z "$_e200_inter" ]; then
    t_ok "porteira E200: ZERO interseção packages.add ∩ packages.remove (nenhum pacote prometido e removido na mesma dose)"
else
    t_fail "porteira E200: ZERO interseção packages.add ∩ packages.remove" "na AMBAS as listas: $_e200_inter"
fi
unset _e200_inter
# A SUÍTE COMPLETA PRESENTE (os mestres da pilha nativa + a regra polkit)
file_exists "suíte E200: o main.conf do iwd na árvore (o rádio sem DHCP — o networkd é o dono do IP)" "elite/airootfs/etc/iwd/main.conf"
file_exists "suíte E200 F2: o 10-wired.network na árvore (TODO fio com DHCP+RA — 1.0-121 F2 A-1: o prefixo 10-* é a precedência lexical da fusão)" "elite/airootfs/etc/systemd/network/10-wired.network"
file_exists "suíte E200 F2: o 10-wireless.network na árvore (TODO rádio — o par do iwd; o 10-* vence os 20-* do cachyos-settings na fila da fusão)" "elite/airootfs/etc/systemd/network/10-wireless.network"
file_exists "suíte E200: a regra polkit da rede (o networkctl sem senha no wheel)" "elite/airootfs/etc/polkit-1/rules.d/50-elite-network.rules"
# F29 (1.0-149) — O PAR ufw/gufw SAIU DA DOSE: o ufw.conf de era é FÓSSIL
# vedado na árvore (a curadoria — o firewall gerenciado é sob demanda)
[ ! -f "elite/airootfs/etc/ufw/ufw.conf" ] && t_ok "suíte F29: o ufw.conf FOSSIL saiu da árvore (o firewall é sob demanda — a curadoria)" \
    || t_fail "suíte F29: o ufw.conf fossil saiu da árvore" "o arquivo de era ainda viaja"
# F5 (1.0-124) — A IMPRESSÃO FORA DA DOSE INTEIRA (a diretriz da frente 5:
# nem pacote, nem socket na nascença — quem imprime instala sob demanda)
file_hasnt "customize F5: o cups.socket NÃO veste a nascença (a impressão é sob demanda)" "elite/fragments/elite-customize.sh" 'sockets.target.wants/cups.socket'
# OS REIS DE ERA VEDADOS NO BOOT (connman/NM/wpa — um supplicant só: o iwd)
file_has "customize E200: o connman.service FORA do wants da nascença (o fóssil de era nunca renasce no boot)" "elite/fragments/elite-customize.sh" 'for _e200_r in connman.service NetworkManager.service'
# F29 — O UFW NUNCA ACORDA NA NASCENÇA (o wants de era é ceifado — o par
# saiu da dose; a instalação é sob demanda)
file_has "customize F29: o wants do ufw.service ceifado na nascença (o firewall é sob demanda)" "elite/fragments/elite-customize.sh" 'wants/ufw.service'
file_hasnt "customize F29: o ufw --force enable de era MORREU (nenhuma política de pacote ausente)" "elite/fragments/elite-customize.sh" 'ufw --force enable'
# OS REMOVIDOS DA DOSE (packages.remove com voz — a lista da tarefa E200)
# F29 — o xarchiver SAIU dos vedados (o extrador padrão voltou à dose);
# o par ufw/gufw ENTRA nos vedados (a curadoria da frente 29)
for _e200_v in connman cmst wpa_supplicant ufw gufw; do
    file_line_exact "porteira E200→F29: o rei de era $_e200_v vedado da ISO (packages.remove — a auditoria sepulta)" "elite/packages.remove" "$_e200_v"
done
unset _e200_v
# O MENU VESTE AS FERRAMENTAS DEDICADAS (entradas curtas ≤ 16 — a lei E136)
file_has "menu E200→v156: Monitor abre o resources DIRETO (a execução direta é a lei — o parser do labwc veste argv puro)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'command="resources"'
file_has "menu E200→v156: Discos abre o GParted pelo craft-root-gui DIRETO (a execução direta é a lei)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'command="craft-root-gui gparted"'
file_hasnt "menu F10: o gnome-disks não volta ao cardápio (o gnome-disk-utility saiu da dose)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'gnome-disks'
# F4 (1.0-123) — OS ATALHOS ESPORÁDICOS SAEM do cardápio rápido (os
# PACOTES seguem no sistema: gufw pela porta craft-root-gui do terminal,
# system-config-printer pela gaveta — a F4 enxuta o menu de rotina)
if grep -q 'command="craft-root-gui gufw"' "elite/airootfs/etc/skel/.config/labwc/menu.xml" 2>/dev/null; then
    t_fail "menu F4: o atalho do Firewall FORA do menu rápido (o app saiu da dose na F29 — atalho morto é dívida)" "item Firewall ainda no cardápio"
else
    t_ok "menu F4: zero atalho Firewall no cardápio rápido (F29: o par ufw/gufw saiu da dose — a instalação é sob demanda)"
fi
if grep -q 'command="system-config-printer"' "elite/airootfs/etc/skel/.config/labwc/menu.xml" 2>/dev/null; then
    t_fail "menu F4: o atalho de Impressoras FORA do menu rápido (a porta é a gaveta)" "item Impressoras ainda no cardápio"
else
    t_ok "menu F4: zero atalho Impressoras no cardápio rápido (o system-config-printer segue instalado — a gaveta lança)"
fi
file_hasnt "menu F5: o item Scanner SAIU (a linha de impressão é sob demanda — atalho morto é dívida)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'simple-scan'
# O CRAFT-EXTRACT NUNCA MORRE POR DIÁLOGO (a pendência E199 fechada)
file_has "bin E199 F4: o zenity é OPCIONAL no craft-extract (a extração sem diálogo corre com o log de sempre)" "$AIROOTFS/usr/local/bin/craft-extract" 'TEM_GUI=1'
# A REDE NA BARRA FALA A LÍNGUA NOVA (iwctl/networkctl — o direito E200)
file_has "bar F24: o direito do rádio pede o VERBO no bus (WifiRadio — o Powered do iwd veste no D-Bus pelo daemon, o LED apaga de verdade)" "crates/craft-bar-rs/src/ui.rs" 'BusReq::WifiRadio { on }'
file_has "bar F24: o alvo do direito nasce do NÚCLEO PURO (alvo_radio — o Powered REAL do quadro decide, o silêncio nunca bloqueia o gesto)" "crates/craft-bar-rs/src/state.rs" 'pub fn alvo_radio'
file_has "packages.remove: os legados i3-wm/feh/openbox/i3status vedados (a faxina E151)" "elite/packages.remove" 'feh'
file_line_exact "packages.remove: o swayidle aposentado (a vigília é do daemon)" "elite/packages.remove" 'swayidle'
file_line_exact "packages.remove: o craft-toplevel aposentado (o C de 3 gerações)" "elite/packages.remove" 'craft-toplevel'
file_has "packages.remove: o mousepad fica fora (gnome-text-editor é o editor)" "elite/packages.remove" 'mousepad'
file_line_exact "packages.remove: o kernel stock continua fora (BORE único)" "elite/packages.remove" 'linux'

# ══ 1.0-103 — A ERRADICAÇÃO DO PYTHON (a radiografia de linguagens) ══
BS=".ci/build.sh"
# o repo NÃO carrega mais NENHUM arquivo .py (o último foi o gate do
# Calamares — portado ao juiz de casa craft-audit). A lista é do INDEX do
# git (E35.1/E39: a árvore de trabalho pode carregar fósseis de fora —
# o repo é o que o git rastreia):
PY_FILES="$(git ls-files '*.py' 2>/dev/null || true)"
if [ -z "$PY_FILES" ]; then
    t_ok "repo: ZERO arquivo .py no index (o gate do Calamares agora é craft-audit calamares)"
else
    t_fail "repo: ZERO arquivo .py no index" "fósseis: $(printf '%s' "$PY_FILES" | head -3 | tr '\n' ' ')"
fi
# e nenhum CÓDIGO python embutido nos scripts da casa (os comentários que
# NARRAM a morte do python são legítimos; heredoc python e invocação
# inline com -c = réu; as duas quedas opcionais gated do post-upgrade
# F14/F22 ficam nomeadas à parte até a fila própria):
PY_HD="$(grep -rnE "<<'PY|python3 -c|python3[[:space:]]+-c" elite/airootfs tests .ci/build.sh scripts 2>/dev/null | grep -v 'PYE50\|PYE57' | grep -vE '^elite/airootfs/usr/local/bin/elite-post-upgrade:[0-9]+:[[:space:]]*if python3 -c ' | head -3 || true)"
if [ -z "$PY_HD" ]; then
    t_ok "repo: ZERO python inline vivo (heredoc ou -c — o juiz é o craft-audit de casa)"
else
    t_fail "repo: ZERO python inline vivo" "réus: $PY_HD"
fi
# o heredoc do molde PKGBUILD agora é COTADO com @marcas@ (o f-string morreu):
file_has "build.sh: o molde PKGBUILD é sh puro com marcas" "$BS" "<<'MOLDE_PKGBUILD'"
file_has "build.sh: a substituição do molde é expansão de parâmetro" "$BS" 'linha="${linha//@$marca@/$esc}"'
file_has "build.sh E195→F29→F35: o juiz craft-audit e o OSD craft-osd embarcam com a família de bins (F35: o craft-pick SAIU da fila — é wrapper de casa pelo MANIFEST)" "$BS" 'craft-update craft-clean craft-help craft-dump craft-audit craft-osd; do'
# o juiz de casa existe e fala todos os verbos:
file_has "craft-audit: o núcleo do juiz vive no craft-tools" "crates/craft-tools/src/audit.rs" 'pub fn xml_bem_formado'
file_has "craft-audit: a gramática E146 do menu" "crates/craft-tools/src/audit.rs" 'pub fn menu_sem_orfao'
file_has "craft-audit: o gate do Calamares portado" "crates/craft-tools/src/audit.rs" 'pub fn calamares_confere'
file_has "craft-audit: o aperto de mão do bus.sock" "crates/craft-tools/src/audit.rs" 'pub fn hello_bus'
file_has "craft-audit: a resolução de Execute da fase 40" "crates/craft-tools/src/audit.rs" 'pub fn resolve_exec'
file_has "craft-audit: o bin da linha de comando" "crates/craft-tools/src/bin/craft-audit.rs" 'exec-resolve'

# ══ O MOLDE DO PACOTE (a ponte crates/ → elite-system) ══
BS=".ci/build.sh"
file_has "build.sh: o estágio Rust fala /work/crates" "$BS" 'tar -C /work/crates'
file_has "build.sh: elite-core entra na família" "$BS" 'RUST_CRATES="elite-core elite-daemon"'
file_has "build.sh: craft-dump-rs entra se presente" "$BS" 'craft-dump-rs'
file_has "build.sh E195→F29→v153→F35: o MANIFEST nasce dos bins reais (2.0: os bins COMPILADOS pulam o overlay — F33: o craft-portal-chooser entra na fila; F35: o craft-pick sai da fila e viaja como script da casa)" "$BS" 'craft-update|craft-clean|craft-help|craft-dump|craft-audit|craft-osd|elite-daemon|craft-bar-rs|craft-dock-rs|craft-portal-chooser) continue'
file_has "build.sh: o CoolerControl viaja com o override --disable-gpu" "$BS" 'org.coolercontrol.CoolerControl.desktop'
file_has "guard-pkgrel: o Rust é conteúdo do elite-system (a entrada 'crates' no delta — a lei E41 pega a fundação)" ".ci/guard-pkgrel.sh" "'crates'"

# ══ O LEGADO AUSENTE (a varredura nos caminhos ATIVOS) ══
scan_vivo() { # scan_vivo <regex> — só linhas de CÓDIGO (não comentário),
    # fora dos peritos/ceifadores nomeados (craft-dump noma fósseis;
    # elite-post-upgrade e os motores elite-dose/elite-clean os CEIFAM
    # — migração, não uso; os nomes mudaram na 2.0, a função continua.
    # 1.0-102 — o elite-heal-sessao entra na lista: o juízo do FÓSSIL DE
    # SPAWN NOMEA os fósseis para os CAÇAR no autostart doente — o
    # grep dele é a perícia, nunca o uso)
    # 1.0-110 — o elite-post-transaction entra na lista: o debloat
    # CEIFA o waybar no hook pós-transação (a remoção é a migração —
    # o hook NUNCA lança nada)
    grep -rnE "$1" "$AIROOTFS/usr/local/bin" 2>/dev/null \
        | awk -F: '$0 !~ /craft-dump|elite-session-probe|elite-post-upgrade|elite-post-transaction|elite-dose|elite-clean|craft-bgapps|elite-heal-sessao/ {
            line=$3; gsub(/^[ \t]+/, "", line)
            if (line !~ /^#/) print $1":"$2
        }'
}
legacy_hits="$(scan_vivo 'craft-bars|craft-connect|craft-pin-pick|craft-dock-gui')"
[ -z "$legacy_hits" ] && t_ok "bins: ZERO chamada de código vivo aos fósseis (craft-bars/connect/pin-pick/dock-gui)" \
    || t_fail "bins: ZERO chamada de código vivo aos fósseis" "réus: $legacy_hits"
# 2.0 Fase 2 — os 12 chamadores do craft-menu APOSENTARAM (a diretriz:
# popovers nativos + ferramentas dedicadas; o picker é o craft-pick).
# 1.0-108 — o craft-logout SAIU da era do craft-menu: renasce como o
# ENCODER ORDEIRO da dose (contrato próprio, âncoras acima)
menu_hits="$(scan_vivo 'craft-menu |craft-menu$|craft-menu --|craft-player|craft-power|craft-drawer|craft-audio-route')"
[ -z "$menu_hits" ] && t_ok "bins: ZERO chamada viva ao craft-menu e sua era (player/power/drawer/audio-route)" \
    || t_fail "bins: ZERO chamada viva ao craft-menu e sua era" "réus: $menu_hits"
waybar_hits="$(scan_vivo 'pgrep -x waybar|exec waybar|(^|[ &])waybar(&|[ ])')"
[ -z "$waybar_hits" ] && t_ok "bins: ZERO spawn vivo de waybar (o perito e as ceifas de migração são legítimos)" \
    || t_fail "bins: ZERO spawn vivo de waybar" "réus: $waybar_hits"
file_absent "skel: a pasta waybar não volta" "$AIROOTFS/etc/skel/.config/waybar"

# ══ A QUALIDADE (o shellcheck da casa — 0 avisos warning+, a lei §3) ══
# O MESMO CONTRATO DA ERA ANTERIOR (2bbca8c, 20-static): -S warning (o
# SC2016 info é história da casa, não réu) + shebang python fora do escopo
# 1.0-107.3 — O GATE LOCAL VESTE A CASA INTEIRA (o MESMO recorte do gate
# do build.yml: a família elite-*, os hooks de system-sleep, o exo-open e
# o log do calamares entram — o gate que não vê o que o CI julga é
# contrato morto; a varredura local é o espelho fiel da esteira)
if command -v shellcheck >/dev/null 2>&1; then
    # C5/M6 — O MESMO RECORTE DO build.yml (fonte única: a lista copiada
    # do job lint — scripts/, .ci/, fragments/, bins da casa, hooks,
    # autostart, profile.d, tests/ e rigs). O gate local que não vê o que
    # o CI julga é contrato morto.
    sh_ok=1
    sh_out=""
    shopt -s nullglob
    for _sh_f in scripts/*.sh .ci/*.sh elite/fragments/*.sh \
                elite/airootfs/usr/local/bin/elite-* \
                elite/airootfs/usr/local/bin/craft-* \
                elite/airootfs/usr/local/bin/exo-open \
                elite/airootfs/usr/local/bin/calamares-elite-log \
                elite/airootfs/usr/lib/systemd/system-sleep/elite-* \
                elite/airootfs/etc/skel/.config/labwc/autostart \
                elite/airootfs/etc/profile.d/*.sh \
                tests/*.sh tests/phases/*.sh tests/hardware/run.sh \
                tests/session_smoke/run.sh tests/iso-qemu/run.sh; do
        [ -f "$_sh_f" ] || continue
        if ! _sh_one="$(shellcheck -S warning -x "$_sh_f" 2>&1)"; then
            sh_ok=0
            sh_out="$sh_out $_sh_one"
        fi
    done
    shopt -u nullglob
    unset _sh_f _sh_one
    if [ "$sh_ok" = 1 ]; then
        t_ok "shellcheck (-S warning): 0 avisos no recorte EXATO do build.yml (scripts, .ci, fragments, bins, hooks, autostart, profile.d, tests)"
    else
        t_fail "shellcheck (-S warning): 0 avisos no recorte EXATO do build.yml" "$(printf '%s' "$sh_out" | head -4 | tr '\n' ' ')"
    fi
else
    t_skip "shellcheck" "toolchain ausente no ambiente (o CI instala)"
fi

# ══ 1.0-93 · A LEI DO COMMIT PURO EXECUTADA (§6.1: nenhum commit recente
#    carrega o TRAILER Co-Authored-By: — o grep é ÂNCORADO em início de
#    linha porque a MENÇÃO da lei no corpo de um commit de cura é texto
#    legítimo, não trailer; o push de commit contaminado morre NA
#    PORTEIRA, antes do Canal) ══
_coauth="$(git log -40 --pretty=%B 2>/dev/null | grep -c '^[[:space:]]*Co-Authored-By:' || true)"
if [ "${_coauth:-0}" -eq 0 ]; then
    t_ok "git: nenhum trailer Co-Authored-By nos últimos 40 commits (a lei §6.1)"
else
    t_fail "git: nenhum trailer Co-Authored-By nos últimos 40 commits (a lei §6.1)" "achado $_coauth trailer(s) — amend antes do push"
fi

# ══ 1.0-93 · OS NOVOS CONTRATOS DO PACOTE (scx-lavd direto, sudoers limpo,
#    a paleta unificada na folha mestra) ══
file_has "unit: o scx-lavd.service DIRETO (ExecStart=/usr/bin/scx_lavd)" "$AIROOTFS/etc/systemd/system/scx-lavd.service" 'ExecStart=/usr/bin/scx_lavd'
file_has "unit: o scx-lavd só com sched_ext (PULADA, nunca FAILED)" "$AIROOTFS/etc/systemd/system/scx-lavd.service" 'ConditionPathExists=/sys/kernel/sched_ext'
file_has "sudoers: os insults do sudo saem da casa" "$AIROOTFS/etc/sudoers.d/99-elite-clean" 'Defaults !insults'
# ══ v162 — O NOTEBOOK COMPLETO + TELA: VRR opt-in com toggle, bateria
#    com % real, brilho, touchpad e sinal real Wi-Fi/BT (a diretriz de
#    design: NUNCA forçar troca de perfil no plug do carregador —
#    balanceado por padrão — e VRR desligado por padrão com toggle) ══
file_has "display v162: o toggle de VRR no menu do craft-display (Ativar — o opt-in explícito)" "$AIROOTFS/usr/local/bin/craft-display" "'Ativar VRR (Adaptive Sync)'*)"
file_has "display v162: o toggle de VRR no menu do craft-display (Desativar — o tear-free de sempre)" "$AIROOTFS/usr/local/bin/craft-display" "'Desativar VRR (Adaptive Sync)'*)"
file_has "display v162: o estado VIVO do VRR no título do menu (o dono lê o estado SEM vestir nada)" "$AIROOTFS/usr/local/bin/craft-display" 'VRR $_vrr_agora'
file_has "switch v162→170.4: o toggle de VRR no menu rápido (W-p — com OU sem segunda tela; o case veste o VERBO da folha)" "$AIROOTFS/usr/local/bin/craft-display-switch" "vrr_on|vrr_off)"
file_has "switch v162: o toggle do menu rápido persiste pelo save (o displays.conf é a fonte única de sempre)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'craft-display save'
file_has "core v162: o SINAL REAL no contrato do rádio (Option + serde default — a barra velha lê o quadro novo sem quebrar)" "crates/elite-core/src/lib.rs" 'pub sinal: Option<u8>'
file_has "core v162: a BATERIA BT no contrato do bluetooth (org.bluez.Battery1 — Option de sempre)" "crates/elite-core/src/lib.rs" 'pub bateria_bt: Option<u8>'
file_has "daemon v163: o sinal real pelo D-Bus do iwd (o StationDiagnostic.GetDiagnostics — o WEXT do /proc/net/wireless morre com o warning do kernel Wi-Fi 7)" "crates/elite-daemon/src/network.rs" 'net.connman.iwd.StationDiagnostic'
file_has "daemon v163: a escala dBm do iwgtk (>= -55 = 4/4 · -65 = 3/4 · -75 = 2/4 · < -75 = 1/4 — os degraus casam a escada do glifo)" "crates/elite-daemon/src/network.rs" 'pub fn sinal_do_dbm'
file_has "daemon v163: o cache do sinal morre na troca da ConnectedNetwork (o sinal cheio da rede anterior nunca sobrevive à troca)" "crates/elite-daemon/src/network.rs" 'pub fn sinal_do_cache'
file_hasnt "daemon v163: o /proc/net/wireless MORREU do daemon (a leitura era A PRÓPRIA interface WEXT que o kernel aposenta no Wi-Fi 7)" "crates/elite-daemon/src/network.rs" '/proc/net/wireless'
file_has "daemon v163: a bateria BT lida no censo (o Percentage do Battery1 do CONECTADO)" "crates/elite-daemon/src/bluetooth.rs" '"org.bluez.Battery1" && conectado_este'
file_has "daemon v162: o Percentage mudou = recenso (o tooltip veste a nova na hora)" "crates/elite-daemon/src/bluetooth.rs" '"org.bluez.Battery1" => dict.contains_key("Percentage")'
file_has "bar v162: a escada do glifo Wi-Fi veste o GRAU do sinal (weak/ok/good/excellent — o excellent estático de era morre)" "crates/craft-bar-rs/src/state.rs" '"network-wireless-signal-weak-symbolic"'
file_has "bar v162: o tooltip com o sinal na primeira linha (Casa · sinal 69% — o dono lê sem abrir nada)" "crates/craft-bar-rs/src/state.rs" 'pub fn tooltip_rede_sinal'
file_has "bar v162: a bateria BT no tooltip do bluetooth (o % do dispositivo SEM poluir a faixa)" "crates/craft-bar-rs/src/ui.rs" 'bateria do dispositivo {b}%'
file_has "bar v162: o ícone do wifi lê o sinal do contrato (a escada acorda pelo WifiEstado.sinal)" "crates/craft-bar-rs/src/ui.rs" 'wifi.as_ref().and_then(|w| w.sinal)'
# ══ v165 — O OUVIDOR DE CLIPBOARD WAYLAND ORIENTADO A EVENTO (a ══
#    evidência do dump-unificado-v164 §5: o wl-paste --list-types da
#    bancada listava OITO MIME types enquanto o xclip -t TARGETS da
#    ponte morria com 'target TARGETS not available' — a interoperabili-
#    dade Wayland ↔ Xwayland é do PRÓPRIO labwc/wlroots; a ponte de
#    v161–v164 (sonda X de 200ms/1s, espelho bidirecional, retenção por
#    posse e a escada XAUTHORITY) MORRE inteira) ══
file_has "daemon v165: o ouvidor de evento puro (wl-paste --watch — zero CPU em repouso, a lei E135)" "crates/elite-daemon/src/clipboard.rs" '"--watch",'
file_hasnt "daemon v165: a sonda X de era NÃO volta (zero xclip no código, zero polling — a interop é do compositor)" "crates/elite-daemon/src/clipboard.rs" 'Command::new("xclip")'
file_hasnt "daemon v165: o espelho/retenção de era NÃO volta (nada reescreve a seleção)" "crates/elite-daemon/src/clipboard.rs" 'Command::new("wl-copy")'
file_hasnt "daemon v165: a escada XAUTHORITY de era NÃO volta (o cookie só existia para o xclip)" "crates/elite-daemon/src/clipboard.rs" 'fn xauthority_x11'
file_has "daemon v165: o filho wl-paste encerra com a sessão (o comm do /proc é a prova antes do sinal)" "crates/elite-daemon/src/clipboard.rs" 'pub fn encerra()'
file_has "daemon v165: o supervisor limpo chama o encerra do ouvidor" "crates/elite-daemon/src/supervise.rs" 'crate::clipboard::encerra();'
file_has "daemon v165: o fim da sessão chama o encerra do ouvidor (o cinto imediato por comm)" "crates/elite-daemon/src/main.rs" 'clipboard::encerra();'
# v175 — O LEFT-OVER DO pactl SUBSCRIBE (a perícia do dump-174 §16: o
# 'Found left-over process (pactl) in control group' no restart da unit
# — o ouvidor de áudio ficava vivo no cgroup com o KillMode=process)
file_has "daemon v175: o filho pactl subscribe encerra com a sessão (o comm do /proc é a prova antes do sinal — a gramática v165)" "crates/elite-daemon/src/audio.rs" 'pub fn encerra()'
file_has "daemon v175: o PID do subscribe nasce no papel ANTES da leitura bloquear (o encerra alcança o filho mesmo sem evento do PipeWire)" "crates/elite-daemon/src/audio.rs" 'SUBSCRIBE_PID.store(filho.id() as i32'
file_has "daemon v175: o supervisor limpo chama o encerra do ouvidor de áudio" "crates/elite-daemon/src/supervise.rs" 'crate::audio::encerra();'
file_has "daemon v175: o fim da sessão chama o encerra do ouvidor de áudio (o left-over do cgroup morre)" "crates/elite-daemon/src/main.rs" 'audio::encerra();'
# v178+ — O LEFT-OVER DO swaync-client -cp (o filho do fecho do painel
# em voo ficava no cgroup da unit com KillMode=process no stop — a
# mesma gramática do wl-paste/pactl: PID no papel + comm do /proc)
file_has "daemon v178+: o swaync-client -cp em voo encerra com a sessão (o comm do /proc é a prova antes do sinal)" "crates/elite-daemon/src/main.rs" 'pub(crate) fn encerra_swaync_cp()'
file_has "daemon v178+: o supervisor limpo chama o encerra do fecho do swaync" "crates/elite-daemon/src/supervise.rs" 'crate::encerra_swaync_cp();'
file_has "daemon v178+: o fim da sessão chama o encerra do fecho do swaync" "crates/elite-daemon/src/main.rs" 'encerra_swaync_cp();'
# ══ v163 — A MESA REAL NOS RIGS DE ERA (a evidência da bancada 1.0-162: ══
#    o Super+2/Super+3 e o clique na dock voltavam o foco para a mesa 1
#    — o rc.xml de rig antigo carregava o Execute SEM o GoToDesktop
#    nativo ao lado; a migração veste o gesto do COMPOSITOR) ══
file_has "skel v163: o W-1..W-4 com o GoToDesktop NATIVO (a troca de mesa é o gesto do compositor — o Execute é o cinto idempotente)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<action name="GoToDesktop" to="2" />'
file_has "upgrade v163: a migração das mesas reais (o GoToDesktop nativo veste os binds W-<n> de era — backup, juiz de XML e labwc-actions, escrita atômica)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v163_mesas_reais'
file_has "upgrade v163: a porta do juiz da mesa real (a CI pericia o papel do rig de mentira)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'juiz-v163mesa'
# ══ v162 — O CAMINHO CRÍTICO DO BOOT CORTA ~350ms (a evidência do
#    dump-profundo-v161: ldconfig +144ms, plymouth-quit +121ms, iwd
#    travando o network.target do user-sessions +52ms, upower +88ms no
#    desktop sem bateria e o warning do wireplumber) ══
file_has "boot v162: o systemd-user-sessions DA CASA sem o After=network.target (o login gráfico sobe em paralelo com o rádio — a aresta de pacote só sai com o arquivo inteiro em /etc)" "$AIROOTFS/etc/systemd/system/systemd-user-sessions.service" 'After=remote-fs.target nss-user-lookup.target home.mount'
file_hasnt "boot v162: a linha After= de FÁBRICA (com network.target) MORREU da cópia da casa" "$AIROOTFS/etc/systemd/system/systemd-user-sessions.service" 'After=remote-fs.target nss-user-lookup.target network.target home.mount'
file_has "boot v162: o drop-in do plymouth-quit veste Type=exec (a morte do splash deixa de ser trava SÍNCRONA de 121ms no caminho do sddm)" "$AIROOTFS/etc/systemd/system/plymouth-quit.service.d/20-elite-boot.conf" 'Type=exec'
file_has "boot v162: o drop-in do plymouth-quit-WAIT veste Type=exec (o --wait de era bloqueava na frente do display manager)" "$AIROOTFS/etc/systemd/system/plymouth-quit-wait.service.d/20-elite-boot.conf" 'Type=exec'
file_has "boot v162: o cinto do sddm (o greeter renasce no meio segundo — a mesma lei do daemon)" "$AIROOTFS/etc/systemd/system/sddm.service.d/20-elite-boot.conf" 'Restart=on-failure'
# v163 — OS SELOS DA SYSINIT FORA DO PACMAN (a evidência do
# dump-profundo-v162 §7: os selos de v162 NUNCA vestiram na bancada —
# o guard `command -v systemd-update-done` morria calado com o binário
# FORA do PATH e o touch cedo perdia a corrida para os hooks irmãos
# que renovam o /usr DEPOIS; o worker da fronteira espera o db.lck
# sumir e veste o par ldconfig + carimbos DEPOIS de todo mundo —
# -156ms de sysinit, o boot desce para sub-1.4s)
file_has "boot v163: os selos da DOSE pelo BINÁRIO DE CAMINHO CHEIO (o guard `command -v` de v162 morria calado — o systemd-update-done mora em /usr/lib/systemd/, FORA do PATH)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/usr/lib/systemd/systemd-update-done'
file_has "boot v163: o ldconfig corre no fim da DOSE (o cache fresco + o selo = o serviço PULA inteiro no boot)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'ldconfig 2>/dev/null || true'
file_has "boot v163: o WORKER DA FRONTEIRA dos selos na DOSE (o scriptlet corre DENTRO da transação — o db.lck é a fronteira)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'elite-selos-sysinit'
file_has "boot v163: os selos da TRANSAÇÃO pelo caminho cheio (a transação renova o /etc — o selo acompanha DEPOIS dos hooks irmãos)" "$AIROOTFS/usr/local/bin/elite-post-transaction" '/usr/lib/systemd/systemd-update-done'
file_has "boot v163: o ldconfig corre no fim da TRANSAÇÃO (a transação renova o /etc — o selo acompanha)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'ldconfig 2>/dev/null || true'
file_has "boot v163: o WORKER DA FRONTEIRA dos selos na TRANSAÇÃO (o db.lck solto é a fronteira — os hooks irmãos renovam o /usr DEPOIS do hook, o touch cedo de v162 perdia a corrida)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'elite-selos-sysinit'
file_has "boot v163: os carimbos /etc/.updated + /var/.updated no worker (o ConditionNeedsUpdate=/etc não dispara no boot seguinte)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'touch /etc/.updated /var/.updated'
# v163 — O RÁDIO E O REGDOMAIN FORA DA FILA (+103ms do caminho crítico:
# os drop-ins limpam as ordens After=/Before= — os serviços seguem
# puxados pelo wants, só perdem o lugar na FILA)
file_has "boot v163: o drop-in do iwd LIMPA a ordem Before= de fábrica (o rádio acorda PARALELO ao boot — a rede é EVENTO, E132)" "$AIROOTFS/etc/systemd/system/iwd.service.d/50-elite-boot.conf" 'Before='
file_has "boot v163: o drop-in do iwd limpa o After= também (o serviço só perde o lugar na FILA, nunca o chão)" "$AIROOTFS/etc/systemd/system/iwd.service.d/50-elite-boot.conf" 'After='
file_has "boot v163: o drop-in do regdomain idem (o par do cachyos-settings sai da frente do rádio)" "$AIROOTFS/etc/systemd/system/cachyos-iw-set-regdomain.service.d/50-elite-boot.conf" 'Before='
# v165 — O AVISO DO UPower CALA NA PORTA CERTA (a evidência do
# dump-unificado-v164 §7: a chave 'bluez5.enable-upower' NÃO EXISTE no
# WirePlumber 0.5.21 nem no PipeWire 1.6.12 — o gatilho é o
# upower_register INCONDICIONAL do backend-native; o conf fantasma de
# v163/v164 MORRE e a cura é a ATIVAÇÃO D-Bus sob demanda no ExecStartPre)
file_exists "boot v165: o drop-in do wireplumber.service com a ativação do UPower existe (o nome no bus ANTES do ExecStart)" "$AIROOTFS/etc/systemd/user/wireplumber.service.d/51-elite-upower.conf"
file_has "boot v165: o ExecStartPre ativa o upowerd pelo D-Bus (a chamada de MÉTODO no nome bem-conhecido — o backend-native veste sem NameHasNoOwner)" "$AIROOTFS/etc/systemd/user/wireplumber.service.d/51-elite-upower.conf" 'busctl --system call org.freedesktop.UPower'
file_has "boot v165: o colo do '|| true' (sem busctl/UPower o áudio segue)" "$AIROOTFS/etc/systemd/user/wireplumber.service.d/51-elite-upower.conf" '|| true'
file_absent "boot v165: o conf FANTASMA de v163/v164 MORREU (a chave inexistente no /etc)" "$AIROOTFS/etc/wireplumber/wireplumber.conf.d/51-elite-desktop.conf"
file_absent "boot v165: o conf FANTASMA de v163/v164 MORREU (o mestre do reconcile idem)" "$AIROOTFS/usr/local/share/elite/wireplumber/51-elite-desktop.conf"
file_has "boot v165: o zero-touch devolve o ~/.config/wireplumber ao dono (o root:root de era morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '"$_hdir/.config/wireplumber"'
file_has "boot v165: o heal de sessão reconcilia o dono do wireplumber (chown -R pelo DONO do home)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'chown -R "$DONO" "$_wp_dir"'
file_has "boot v163: o reconcile de chassi do WirePlumber na dose (BAT* = o conf SAI — o percentual do fone é lei no portátil)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '51-elite-desktop.conf'
# ── v164 — O GRUB DO CACHE, O CRAFT-UPDATE SÍNCRONO, O BSDTAR DO TAP E O RÁDIO ──
file_has "grub v164: a restauração VESTE DO CACHE pelo bsdtar (a evidência do dump-v163 §2: o pacman -S de v163 corria DENTRO do hook com o db.lck seguro — o tema seguia ausente em toda dose)" "elite/airootfs/usr/local/bin/elite-grub-theme" 'bsdtar -xpf'
file_has "grub v164: o cache do pacman é a primeira porta (sem rede, sem db.lck — o hook e o worker vestem igual)" "elite/airootfs/usr/local/bin/elite-grub-theme" '/var/cache/pacman/pkg/'
file_has "grub v164: o worker da fronteira re-executa o restaurador pós-db.lck (a queda pacman devolve ao rig sem cache)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '/usr/local/bin/elite-grub-theme 2>&1 || true'
file_has "update v164: o craft-update ESPERA a fronteira antes da contagem do reboot (o worker pós-transação morria no meio — o dump §2)" "crates/craft-tools/src/bin/craft-update.rs" 'fn espera_fronteira'
file_has "update v164: o juízo puro da fronteira (o db.lck + o is-active dos workers — a porta dos testes)" "crates/craft-tools/src/bin/craft-update.rs" 'pub fn fronteira_livre_juizo'
file_has "update v164: a contagem de 5s só acorda com a fronteira QUIETA (a espera veste antes do sleep)" "crates/craft-tools/src/bin/craft-update.rs" 'espera_fronteira(180);'
file_has "tap v164: o bsdtar --no-same-permissions é o EXTRATOR PRIMÁRIO (o motor do pacman — zero GUI no caminho)" "elite/airootfs/usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap" 'bsdtar --no-same-permissions -xf'
file_has "tap v164: as quedas 7z/unzip seguem o primário (o motor certo para o archive certo)" "elite/airootfs/usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap" 'unzip -o -q'
file_has "boot v164: a regra do rádio puxa o iwd pelo DISPOSITIVO (SYSTEMD_WANTS na interface wlan — a unidade de device NÃO trava o alvo)" "$AIROOTFS/etc/udev/rules.d/61-elite-radio.rules" 'ENV{SYSTEMD_WANTS}+="iwd.service"'
file_has "boot v164: o customize NÃO habilita mais o iwd no multi-user (o networkd/resolved seguem — o rádio é do udev agora)" "elite/fragments/elite-customize.sh" 'for _e200_p in systemd-networkd.service systemd-resolved.service; do'
file_has "boot v164: a ceifa do fóssil do iwd no wants é idempotente no customize" "elite/fragments/elite-customize.sh" 'rm -f /etc/systemd/system/multi-user.target.wants/iwd.service'
file_has "boot v164: o reconcile do rádio na dose (o fóssil do wants sai + a regra veste + o udev re-trigger)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v164_boot_radio() {'
file_has "build v164: a regra do rádio viaja no pacote com o mestre para o reconcile" ".ci/build.sh" 'usr/local/share/elite/udev/61-elite-radio.rules'
file_has "boot v163: o staging do par de drop-ins + o conf do WirePlumber no pacote" ".ci/build.sh" 'iwd.service.d/50-elite-boot.conf'
file_has "boot v163: o MOLDE dos arquivos de boot v163 (install -Dm644 no pkgdir)" ".ci/build.sh" 'MOLDE[boot163_install]'
file_has "boot v162: o UPOWER sob demanda na dose (sem BAT* o serviço desliga do boot — os 88ms e o gatilho do warning do wireplumber morrem juntos)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl disable upower.service'
file_has "boot v162: o UPOWER ativo no notebook (bateria presente — a telemetria dele é de always)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl enable upower.service'
file_has "boot v162: o daemon-reload no fim da dose (o PID 1 vivo veste as units novas do pacote)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl daemon-reload >/dev/null 2>&1 || true'
file_has "boot v162: o staging das units de boot no pacote (a cópia /etc + os três drop-ins viajam)" ".ci/build.sh" '/work/elite/airootfs/etc/systemd/system/systemd-user-sessions.service'
file_has "boot v162: o staging dos drop-ins do plymouth (a trava síncrona morre na instalação)" ".ci/build.sh" 'plymouth-quit.service.d/20-elite-boot.conf'
file_has "boot v162: a dose convoca o boot rápido (v162_boot_rapido na sequência)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v162_boot_rapido'
# BLOCO 3 (1.0-98) — A PALETA OFICIAL DO GUIA 02 substitui os 4 hexes da
# era 1.0-93 (os antigos #13111c/#9d7cd8/#bb9af7/#e6e4f0 MORREM — os
# novos são os 7 tokens medidos WCAG da Diretriz Mestre; a substituição
# é 4 por 4 — o GO continua COM mais prova, não menos)
file_has "css: a base oficial #11111b (guia 02 — superfície elevada)" "crates/elite-core/assets/theme.css" '#11111b'
file_has "css: o acento primário #a855f7 (purple-500)" "crates/elite-core/assets/theme.css" '#a855f7'
file_has "css: o acento suave #cba6f7 (mauve)" "crates/elite-core/assets/theme.css" '#cba6f7'
file_has "css: o texto nítido #f8fafc (relógio/títulos)" "crates/elite-core/assets/theme.css" '#f8fafc'
file_has "bar: o CenterBox (o relógio exatamente no centro)" "crates/craft-bar-rs/src/ui.rs" 'CenterBox'
file_has "bar: o relógio LOCAL (o glib now_local — o UTC morre)" "crates/craft-bar-rs/src/ui.rs" 'now_local'
file_has "bar: o calendário GTK4 do hover" "crates/craft-bar-rs/src/ui.rs" 'gtk::Calendar'
# E147 — A RECONSTRUÇÃO DA UI: os contratos novos substituem os da era
# E149 — O MAPA DIRETO: o ESQUERDO abre a FERRAMENTA de verdade, o
# DIREITO é a AÇÃO RÁPIDA sem janela (a era popover customizado morre —
# os 3 contratos da central/painel/seletor de popover são SUBSTITUÍDOS)
file_has "bar: o mapa E149 do áudio — o ESQUERDO abre o pwvucontrol" "crates/craft-bar-rs/src/ui.rs" 'pwvucontrol'
file_has "bar: o mute RÁPIDO no direito (wpctl set-mute na hora, sem janela)" "crates/craft-bar-rs/src/ui.rs" 'set-mute'
file_has "bar: o mapa E149 do bluetooth — o ESQUERDO abre o blueman-manager" "crates/craft-bar-rs/src/ui.rs" 'blueman-manager'
# E195 T2 — o esquerdo da rede é a FERRAMENTA COMPLETA DA COMUNIDADE
# (connman-gtk presente abre ELE; ausente o connmanctl oficial no foot)
file_has "bar E195-b: o esquerdo da rede abre a PORTA ÚNICA elite-abre-rede (a MESMA porta do W-n e da gaveta — um endereço só)" "crates/craft-bar-rs/src/ui.rs" 'solta(&["elite-abre-rede"])'
file_has "bar E195-b T1: o MEIO SELECIONADO persiste no net-mode (a escolha do dono sobrevive ao boot — escrita atômica da fundação)" "crates/craft-bar-rs/src/ui.rs" 'join("net-mode")'
file_has "bar E195-b T1: o SCROLL TROCA Cabo e Wi-Fi com debounce de 350ms (a roda dispara vários eventos — o freio veste a troca UMA vez)" "crates/craft-bar-rs/src/ui.rs" 'NET_TROCA_MS: u64 = 350'
file_has "bar E195-b T1: a TROCA veste o net-mode e o ícone NA HORA (Msg::NetModo — o glifo do meio novo acende opaco até o fio confirmar)" "crates/craft-bar-rs/src/ui.rs" 'entrega(Msg::NetModo(outra))'
file_has "bar E195-b T1: o TOAST ÚNICO da rede (notify-send -r 9102 — cliques repetidos não empilham cartões no swaync)" "crates/craft-bar-rs/src/ui.rs" '"9102",'
file_has "bar E195-b T1: o ícone é do MEIO SELECIONADO (cabo ethernet/wifi — aceso no vivo, opaco no resto; a prioridade veste na CHEGADA do fio)" "crates/craft-bar-rs/src/state.rs" 'fn icone_rede_modo'
file_has "bar E195-b T1: o juízo da PRIORIDADE AO CABO (o modo de quem acordou — cabo vence, sem cabo o sem fio veste)" "crates/craft-bar-rs/src/state.rs" 'fn modo_preferido'
# E200 F2 — OS PARSERS DO connmanctl MORRERAM COM O CONNMAN (o estado
# da barra agora vem EXCLUSIVAMENTE do bus: o ouvidor iwd/networkd do
# daemon publica o EstadoRede por evento — zero fork de CLI no assento)
file_has "bar E200: o juízo do modo preferido veste o EstadoRede do bus (a prioridade do meio sem parser de CLI)" "crates/craft-bar-rs/src/state.rs" 'fn modo_preferido'
file_has "bar E200: o tooltip da rede fala iface/rede/IP pelo EstadoRede publicado (a foto do daemon — zero censo local)" "crates/craft-bar-rs/src/state.rs" 'fn tooltip_rede'
file_has "bar E195-b T2: o scroll do BLUETOOTH conecta/desconecta o ÚLTIMO PAREADO (toast único -r 9104 com o nome)" "crates/craft-bar-rs/src/ui.rs" 'fn troca_device_bluetooth'
file_has "bar E195-b T2: o parser do device do bluetoothctl (o MAC e o nome — a porta dos testes do scroll)" "crates/craft-bar-rs/src/state.rs" 'fn primeiro_device'
file_has "bar F5: o scroll do MODO DE JOGO pede o PERFIL PELO FIO (BusReq::Profile — o daemon aplica no sysfs, ZERO powerprofilesctl)" "crates/craft-bar-rs/src/ui.rs" 'fn pede_perfil_energia'
file_has "bar F5: o juízo do anel de perfis (Performance → Balanceado → Economia — o giro tem sentido)" "crates/craft-bar-rs/src/state.rs" 'fn perfil_passo'
file_has "bar E195-b T2: o DIREITO do relógio COPIA data/hora (wl-copy + toast discreto — o clipboard sempre tem a hora)" "crates/craft-bar-rs/src/ui.rs" 'fn copia_relogio'
file_has "bar E195-b T2: o scroll da MÍDIA com debounce de 300ms (a simetria dos 3 gestos — o eco da roda não pula faixa dupla)" "crates/craft-bar-rs/src/ui.rs" 'from_millis(300)'
file_has "bar E195-b T2: o ganho do MIC no passo de 5% (a simetria com a saída — o 3% de era era meio-gesto)" "crates/craft-bar-rs/src/ui.rs" 'dy < 0.0, 5, "@DEFAULT_AUDIO_SOURCE@"'
file_has "agents: a lei E41 do carimbo vive na lei da casa (uma dose de conteúdo = um bump de pkgrel NO MESMO commit — o registro vivo de era saiu com a constituição; a LEI segue)" "AGENTS.md" 'lei E41'
file_has "docs E195-b T4: a seção E195-b no doc de release (a rede inteligente, os 3 gestos, a auditoria e o rustdoc no MESMO 113 — quarentena: o histórico 1.0-001..114 mora no docs/archive/releases)" "docs/archive/releases/1.0-113.md" '## E195-b — O Complemento'
file_has "docs E200: o README reflete a arquitetura FINAL da rede (a pilha nativa iwd + systemd-networkd na porta — o ConnMan de era saiu)" "README.md" 'iwd + systemd-networkd + systemd-resolved'
file_has "docs E195-b T4 → E198 T1: o Btrfs Assistant no README do Snapshots (o par do snapper — ZERO código próprio na ponta, nascido na MESMA dose)" "README.md" 'Btrfs Assistant'
file_has "docs E195-b T4: o núcleo puro da barra documentado em rustdoc (a lei do degrau — o módulo //!)" "crates/craft-bar-rs/src/state.rs" '//! O NÚCLEO PURO da barra'
file_has "docs E195-b T4: a fundação documentada em rustdoc (os contratos que cruzam o bus.sock)" "crates/elite-core/src/lib.rs" '//! elite-core'
file_has "net: o toggle de 1 clique do jogo veste o MESMO motor do CLI (governador + GPU + inibidor)" "crates/craft-bar-rs/src/ui.rs" 'solta(&["craft-game", "toggle"])'
file_has "bar F24: o fork do iwctl de era NÃO volta no direito (o verbo do bus veste — a placa fala pelo D-Bus do daemon)" "crates/craft-bar-rs/src/ui.rs" 'WifiRadio { on }'
file_has "bar F24→F31: o DIREITO fala SÓ com o meio que o ícone veste (isolamento estrito — o outro meio jamais é tocado)" "crates/craft-bar-rs/src/ui.rs" 'alvo_meio(s.net_mode, s.rede, s.wifi.as_ref().map(|w| w.powered))' 
file_has "bar v174: o botão de sessão abre o cartão unificado (o toggle é do alterna do seletor — o MESMO gesto fecha o card aberto)" "crates/craft-bar-rs/src/ui.rs" 'solta(&["craft-idle", "menu"]);'
file_has "bar: o ícone por NOME GTK (o glifo Nerd quebrado morre)" "crates/craft-bar-rs/src/ui.rs" 'audio-volume-high-symbolic'
file_has "bar: o juízo do ícone de volume pelo estado (o núcleo nomeia)" "crates/craft-bar-rs/src/state.rs" 'audio-volume-muted-symbolic'
file_hasnt "bar: o bgapps NÃO VOLTA (a ordem do dono: fora da interface e do código)" "crates/craft-bar-rs/src/ui.rs" 'craft-bgapps'
file_hasnt "bar: NENHUM glifo Nerd Font no label (a fonte GTK não os tem)" "crates/craft-bar-rs/src/ui.rs" '\\u{f027}'
file_hasnt "daemon: o ouvidor bus bgapps não volta (nenhum emissor do +9)" "crates/elite-daemon/src/main.rs" 'thread_bus_bgapps'
file_has "post-upgrade: o fóssil craft-bgapps morre com voz" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'craft-bgapps'
file_has "post-upgrade: a sincronização de peles do skel" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'sync_skel'
file_has "bar: o botão Aplicativos com ícone GTK" "crates/craft-bar-rs/src/ui.rs" 'view-app-grid-symbolic'
file_hasnt "bar: as pílulas da mesa não voltam (o scroll/atalho do labwc manda)" "crates/craft-bar-rs/src/ui.rs" 'wsbtn'
file_hasnt "bar: o título ativo não volta (a moldura da janela manda)" "crates/craft-bar-rs/src/ui.rs" 'titulolbl'
file_has "ipc: o lock da sessão no tmpfs do dono" "crates/elite-core/src/lib.rs" 'session_lock_path'
file_has "ipc: o teto de 500ms na conexão (a classe dos 49s morre)" "crates/elite-core/src/ipc.rs" 'IPC_CONNECT_TETO_MS'
file_has "daemon: o session usa o lock privado" "crates/elite-daemon/src/supervise.rs" 'session_lock_path'
file_has "dock: o queue_draw no evento do toplevel (o fantasma morre)" "crates/craft-dock-rs/src/ui.rs" 'queue_draw'
file_has "dump: o upload do termbin (o --upload)" "crates/craft-dump-rs/src/main.rs" 'termbin'
file_has "dump: o SUDO_UID resolvido (o dono, não o root)" "crates/craft-dump-rs/src/main.rs" 'SUDO_UID'
file_has "dump: o journal de erros do boot" "crates/craft-dump-rs/src/main.rs" 'journalctl'
file_has "display: o verbo icc (perfis registrados, fronteira nomeada)" "$AIROOTFS/usr/local/bin/craft-display" '    icc)'
# E146 — A CURA DOS ARQUIVOS DE SESSÃO: a âncora antiga (migração por
# append) foi SUBSTITUÍDA — o heal detecta corrupção (nº de lançadores
# ≠ 1, XML órfão) e reconstrói do mestre com prova pós-escrita.
file_has "post-upgrade: a cura dos arquivos de sessão mora no heal" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'elite-heal-sessao'
file_has "heal: o bin da cura existe (E146)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'BEGIN ELITE-DAEMON-SESSION'
file_has "heal: o julgamento estrito do menu (texto órfão é defeito)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'menu_ok'
file_has "heal: a rotação dos backups (1 por base)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'saneia_baks'
file_has "rice: o backup único (a rotação E146)" "$AIROOTFS/usr/local/bin/craft-rice" 'bak_unica'
file_has "rice: o xmllint é o juiz principal do XML" "$AIROOTFS/usr/local/bin/craft-rice" 'xmllint --noout'
file_has "dump: o modo --full (o consolidado limpo E146)" "crates/craft-dump-rs/src/main.rs" 'modo_full'
file_has "post-transaction: o debloat DESACOPLADO do processo ALPM (1.0-120 F1: o hook corre DENTRO do pacman com o db.lck PRESO — a prova do dump-119: as 8 remoções de era morriam no mesmo segundo 18:10:11; o worker systemd-run espera o lock sumir e veste a invocação única FORA dele)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'systemd-run --unit=elite-debloat --collect'
file_has "post-transaction: o pacman-init mascarado no sistema instalado (−4,35s de boot; a Live preservada pelo /run/archiso)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'pacman-init.service'
file_hasnt "post-upgrade: o pacman -Rns DO DEBLOAT NÃO volta ao scriptlet (v161: o modo pacotes é o ÚNICO portador — UM alvo fixo, o yay de era, e SÓ no worker da fronteira db.lck FORA do processo ALPM)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'pacman -Rns --noconfirm $_deb'
file_has "post-upgrade v171: o worker continua no modo pacotes após a fronteira segura" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'set -- pacotes --agora "${3:-0}"'
file_has "post-upgrade: mitigations=off no GRUB da dose" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'mitigations=off'
file_has "tune: o scx-lavd direto também no painel" "$AIROOTFS/usr/local/bin/elite-tune" 'scx-lavd.service'
file_has "probe: o lock privado também no probe da sessão" "$AIROOTFS/usr/local/bin/elite-session-probe" 'session.lock'

# ══ 1.0-94 (E145 — A DOSE DOS TESTES REAIS DA 1.0-93) ══
# a ARMADURA RT: o intervalo real-time INTEIRO handled no 1º instante
file_has "bar: a armadura RT (o 'real-time event N' não mata mais a barra)" "crates/craft-bar-rs/src/ui.rs" 'fn arma_rt'
file_has "dock: a armadura RT (a instabilidade visual morre na classe)" "crates/craft-dock-rs/src/ui.rs" 'fn arma_rt'
# o DONO ÚNICO do bus: o modo game vira CLIENTE publicante
file_has "daemon: a publicação é broadcast do dono do bus (o fio do núcleo de sempre)" "crates/elite-daemon/src/nucleo.rs" 'e.bus.broadcast(msg)'
# F5 (1.0-124) — o CLI do jogo manda o VERBO e lê a verdade (o game-notify
# de era — um processo por clique — morreu com o modo externo)
file_has "daemon F5: o CLI do jogo é a PORTA do verbo (elite-daemon game on|off|toggle|status)" "crates/elite-daemon/src/main.rs" 'Some("game") =>'
file_hasnt "daemon F5: o game-notify de era MORREU (nenhum cli.publish de GameMode no main)" "crates/elite-daemon/src/main.rs" 'cli.publish(&elite_core::BusMsg::GameMode'
file_has "bus: a publicação de cliente retransmitida (sem eco ao remetente)" "crates/elite-core/src/bus.rs" 'fn publish'
# o craft-clean sobe como raiz de verdade (o pkexec na frente)
file_has "tools: o pkexec na frente do elite-clean (a porta --as-root é de raiz)" "crates/craft-tools/src/lib.rs" '"pkexec".to_string()'
# o probe nunca mais CRIA o bars.lock do dono
# os menus abrem PAINÉIS, não CLIs mudos — E106/2: a execução é
# NATIVA (o craft-pick é a ÚNICA janela; o foot preto de era, com o
# aviso de portal e o hangup no fechar, morre da porta do dono)
# E191 T2 — O ITEM DO JOGO SAI DO MENU (o interruptor é o PRÓPRIO botão da
# barra: 1 clique liga/desliga — o menu fica o cardápio de AÇÕES)
file_hasnt "menu: o item Modo de jogo SAI (o toggle de 1 clique vive na barra)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'craft-game menu'
# E194-b T4 → E195 T3 — o Snapshots ganha A FERRAMENTA OFICIAL (o
# btrfs-assistant de era era AUR ausente e o item falhava SILENCIOSAMENTE;
# o timeshift de [extra] decide NA
# HORA: o assistente instalado abre pelo craft-root-gui, o padrão lista o
# snapper real, a raiz não-Btrfs ganha aviso claro)
file_has "menu E195→v156: Snapshots abre o BTRFS-ASSISTANT pelo craft-root-gui DIRETO (a execução direta é a lei)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'command="craft-root-gui btrfs-assistant"'
file_hasnt "menu E198: o timeshift de era NÃO VOLTA ao cardápio (a coroa trocou de mão)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'timeshift'
file_hasnt "menu v174: Projeção é a única entrada para configurar telas" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'label="Telas"'
file_has "menu v174: Projeção é a entrada única para modos de tela" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'label="Projeção"'
file_hasnt "menu v174: Sessão substitui a entrada duplicada Auto-suspensão" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'label="Auto-suspensão"'
# 1.0-105 — a forma do foot (com espaço) é a bandeira do seletor: o -T
# com ESPAÇO no craft-pick e nos wrappers da casa (o --title= colado morre)
file_has "idle v170.4: o verbo menu existe (o POPOVER energia da casa — a folha rápida sem busca, sem contador, sem tutorial)" "$AIROOTFS/usr/local/bin/craft-idle" '"$POPOVER" --popover energia --prompt "$_titulo"'
# E149 — A FÁBRICA DA VAGA AUTOMÁTICA E DA TRAVA (a diretriz: o modo
# jogo volta a nascer ligado; o skel cobre a ISO nova, o post_upgrade
# cobre o rig que antecedeu a dose)
file_absent "jogo: o game.conf morreu com o modo automático (o manual é o único)" "elite/airootfs/etc/skel/.config/elite/game.conf"
file_has "trava: a fábrica do idle trava em 5 (LOCK_MIN da casa)" "elite/airootfs/etc/skel/.config/elite/idle.conf" 'LOCK_MIN=5'
file_hasnt "idle v174: a configuração nova não ativa o timer DPMS removido" "elite/airootfs/etc/skel/.config/elite/idle.conf" 'OFF_MIN='
# a gaveta com memória
file_line_exact "apps: o craft-apps é bin da casa (a gaveta com toggle)" "$AIROOTFS/usr/local/bin/craft-apps" '#!/bin/sh'
file_has "apps: o toggle mata a gaveta DO DONO pelo comm" "$AIROOTFS/usr/local/bin/craft-apps" 'nwg-drawer'
file_has "rc: o W-d vira o craft-apps (o toggle de primeira classe)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" 'command="craft-apps"'
# v156 (1.0-156) — A CURADORIA DA GAVETA (zero configuração exposta): a
# denylist NATIVA no craft-apps (o filtro vive no código da casa e
# re-planta os overrides a cada W-d — permanente contra os updates do
# pacman) + os overrides XDG estáticos no skel (o usuário novo já nasce
# curado; o rig vivo converge no primeiro W-d depois da dose)
file_has "apps v156: a DENYLIST nativa da gaveta (auxiliares/administrativas nunca listadas)" "$AIROOTFS/usr/local/bin/craft-apps" 'APPS_DENY="thunar-settings thunar-bulk-rename btrfs-assistant'
if grep -q 'APPS_DENY=' "$AIROOTFS/usr/local/bin/craft-apps" && grep -A3 'APPS_DENY=' "$AIROOTFS/usr/local/bin/craft-apps" | grep -qw 'gparted'; then
    t_fail "apps v170.5: o gparted NÃO volta à denylist da gaveta (o filtro re-escrevia o NoDisplay por cima da cura v170.1 — o ciclo sombra-remove→re-esconde escondia o app a cada abertura)"
else
    t_ok "apps v170.5: o gparted fora da denylist (a gaveta lista pelo override craft-root-gui da casa)"
fi
file_has "apps v156: o filtro planta override NoDisplay na frente XDG do usuário" "$AIROOTFS/usr/local/bin/craft-apps" "NoDisplay=true"
file_has "apps v156: o filtro copia a FONTE íntegra (nome/ícone/Exec preservados — o menu.xml segue chamando as MESMAS ferramentas)" "$AIROOTFS/usr/local/bin/craft-apps" "sed '/^NoDisplay=/d'"
file_hasnt "apps v156: o filtro NUNCA apaga arquivo de terceiro (a gramática E134 — só o override do usuário nasce)" "$AIROOTFS/usr/local/bin/craft-apps" 'rm -f /usr/share/applications'
for _v156_dsk in thunar-settings thunar-bulk-rename btrfs-assistant wdisplays blueman-manager pwvucontrol; do
    file_has "skel v156: o override NoDisplay de $_v156_dsk.desktop nasce com o usuário novo" "$AIROOTFS/etc/skel/.local/share/applications/$_v156_dsk.desktop" 'NoDisplay=true'
done
# (o gparted saiu da lista — o skel dele é o override VISÍVEL v170.1; a
# checagem ancorada dele mora no bloco v170.1 adiante)
unset _v156_dsk
unset _v156_dsk
# v162 (Commit 5) — O ÓRFÃO lwgtk MORRE (o inventário do dump v161: o app
# NUNCA morou na packages.add — o override NoDisplay de v156 sombreava um
# app que a distro não entrega; o fóssil sai do skel, do pacote, das
# listas da casa E da denylist do craft-apps — o juiz de órfãos da fase
# 10 veta o nome para sempre)
[ ! -e "$AIROOTFS/etc/skel/.local/share/applications/lwgtk.desktop" ] && t_ok "skel v162: o lwgtk.desktop MORREU (app fora da packages.add — override de app inexistente é órfão)" || t_fail "skel v162: o lwgtk.desktop morre do skel" "override de app que a distro não entrega"
file_hasnt "gaveta v162: o lwgtk SAI da denylist do craft-apps (nome morto não governa a gaveta)" "$AIROOTFS/usr/local/bin/craft-apps" 'lwgtk'
file_hasnt "skel v162: o lwgtk SAI da lista de entrega do posup (o nome morto não circula)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'pwvucontrol lwgtk'
file_has "skel v156: o override do gparted PRESERVA a rota da casa (o craft-root-gui do menu Discos — a substituição XDG é inteira, o Exec viaja junto)" "$AIROOTFS/etc/skel/.local/share/applications/gparted.desktop" 'Exec=/usr/local/bin/craft-root-gui gparted %f'
# o dump v2.1: os 3 estados do bus + a perícia dos benignos + as caudas
file_has "dump: o bus de 3 estados (MORTO ≠ CALADO — dois réus distintos)" "crates/craft-dump-rs/src/lib.rs" 'pub enum ColheitaBus'
file_has "dump: a perícia dos erros conhecidos do boot" "crates/craft-dump-rs/src/lib.rs" 'pub fn anota_conhecido'
file_has "dump: as caudas de logs aparecem uma vez no consolidado" "crates/craft-dump-rs/src/main.rs" 'LOGS RECENTES (~/.cache/elite'
file_has "dump: o consolidado limita cada log às linhas recentes" "crates/craft-dump-rs/src/main.rs" 'ultimas_linhas(&txt, craft_dump_rs::JANELA_LOG)'
file_has "dump: o pactl veste o runtime do dono (o pkexec vê o PipeWire)" "crates/craft-dump-rs/src/main.rs" 'fn colhe_com_runtime'
# o respawn visual nas trocas de monitor
file_has "daemon: o DRM uevent re-sinaliza a dock/barra (o refresh de pele)" "crates/elite-daemon/src/main.rs" 'craft-dock-rs'
# as permissões dos dirs casam com o distro (o aviso do pacman cala)
file_has "build.sh: o sudoers.d veste 750 (o aviso de permissão cala)" "$BS" 'install -dm750 "${pkgdir}/etc/sudoers.d"'
file_has "build.sh: o polkit rules.d veste 750 root:polkitd (v170.5 — o nome do grupo é portável e o Qkk cala)" "$BS" 'install -dm750 -o root -g polkitd "${pkgdir}/etc/polkit-1/rules.d"'
# E195 T6 — O SONO SEM SENHA DO WHEEL (a evidência do dump: 'o Suspend do
#      logind falhou — a queda honesta veste o systemctl suspend')
file_exists "polkit E195: a 50-elite-power.rules mora na árvore (o wheel ativo suspende sem prompt)" "elite/airootfs/etc/polkit-1/rules.d/50-elite-power.rules"
file_has "polkit E195: as DUAS ações do sono (suspend + suspend-multiple-sessions)" "elite/airootfs/etc/polkit-1/rules.d/50-elite-power.rules" 'org.freedesktop.login1.suspend-multiple-sessions'
file_has "polkit E195: o julgamento é o grupo WHEEL ativo (a mesma gramática da 49)" "elite/airootfs/etc/polkit-1/rules.d/50-elite-power.rules" 'subject.isInGroup("wheel")'
file_has "build E195: a regra do sono VIAJA no pacote (pk_install veste o arquivo)" "$BS" 'files/etc/polkit-1/rules.d/50-elite-power.rules'
file_has "build E195: o MESTRE do sono viaja idem (o cinto E150 do rig vivo)" "$BS" 'files/usr/local/share/elite/polkit/50-elite-power.rules'
file_has "belt E195: o post-upgrade ENTREGA a regra do sono (ausente nasce · divergente renova · igual no-op)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_PK50_SRC'
# E195 T6 — o acabamento da janela Auto-suspensão + o toast do print
file_has "pick E195→E198→F35: a janela da lista CURTA segue a altura do conteúdo (o --lines segue a contagem — o vazio de era nunca volta)" "$AIROOTFS/usr/local/bin/craft-pick" '[ "$_ck_linhas" -le 12 ] || _ck_linhas=12'
file_has "shot E195: o toast discreto do print (ID fixo -r + o app da casa no -a)" "$AIROOTFS/usr/local/bin/craft-shot" "-r 7474"
# F29 T5/T6 — O OSD NÃO-INTRUSIVO + A PROVA DO ARQUIVO
file_has "osd F29: o craft-osd NASCE com KeyboardMode::None (nunca rouba o foco de teclado)" "crates/craft-tools/src/bin/craft-osd.rs" 'set_keyboard_mode(gtk4_layer_shell::KeyboardMode::None)'
file_has "osd F29: a REGIÃO DE ENTRADA VAZIA veste o click-through (o ponteiro atravessa o OSD)" "crates/craft-tools/src/bin/craft-osd.rs" 'set_input_region(Some(&regiao))'
file_has "shot F29: o craft-shot FALA com o OSD na cara do dono (o aviso visível da captura)" "$AIROOTFS/usr/local/bin/craft-shot" 'craft-osd "$1" camera-photo-symbolic'
file_has "shot F29: a PROVA DO ARQUIVO (exit 0 sem PNG é falha nomeada — o desfecho nunca mente)" "$AIROOTFS/usr/local/bin/craft-shot" '[ -s "$file" ]'
file_has "shot v177: a pasta veste o XDG de verdade (xdg-user-dir PICTURES/Prints — a escada honesta cobre o mundo sem o bin)" "$AIROOTFS/usr/local/bin/craft-shot" 'xdg-user-dir PICTURES'
# F29 T8 — O BUS SEM AÇOQUE
file_has "bus F29: o juiz hello sobe o teto para 8s com RE-TENTATIVA única (o dump 148 provou o timed out com o bus vivo)" "crates/craft-tools/src/audit.rs" 'hello_bus_tentativa(sock, Duration::from_secs(8))'
# F29 T3→R3 — O GUFW SAI DA CASA (a curadoria de pacotes: o par
# ufw/gufw deixou a dose — a limpeza F29 ceifa os fósseis dos rigs e o
# debloat veda a volta silenciosa; o ventoy segue pelo lançador único)
[ ! -e "$AIROOTFS/usr/local/bin/elite-gufw" ] && t_ok "gufw F29: o elite-gufw MORREU no pacote (a curadoria — o par saiu da dose)" || t_fail "gufw F29: o elite-gufw morreu no pacote" "o fóssil ainda viaja no airootfs"
[ ! -e "$AIROOTFS/usr/local/share/applications/gufw.desktop" ] && t_ok "gufw F29: o gufw.desktop MORREU no pacote (sem lançador de app que saiu)" || t_fail "gufw F29: o gufw.desktop morreu no pacote" "o lançador fóssil ainda viaja"
file_hasnt "gufw F29: o craft-root-gui PERDEU a regra do gufw (o alvo não existe mais)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'elite-gufw'
file_has "gufw F29: a LIMPEZA da dose ceifa os fósseis dos rigs de era (o seam ELITE_SYSROOT veste o galpão da CI)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '"$_f29_r/usr/local/bin/elite-gufw"'
file_has "gufw F29: o DEBLOAT veda a volta (o par entra na whitelist dos legados)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'connman-gtk gufw ufw file-roller'
file_has "ventoy F29: o loop do post-transaction cobre o id REAL do .desktop (ventoy.desktop — o Exec aponta ventoygui)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'for _app in gparted ventoy ventoygui gsmartcontrol partitionmanager timeshift-launcher; do'
file_has "ventoy F29: o loop do post-upgrade idem (a dose e o hook falam a MESMA lista)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for _app in gparted ventoy ventoygui gsmartcontrol partitionmanager timeshift-launcher; do'
# F29 T4 → v158 → v162 (Commit 5) — O GEARLEVER FECHA A CONTA (a colheita
# v162 ceifou o yay E o gearlever — o paru é o único ajudante AUR e o
# AppImage abre pela própria mão da Loja; o lançador .desktop de v158
# apontava para um app que a casa DESINSTALA — o órfão nomeado do
# inventário do dump-profundo-v161; as curas F22/F29 de era morrem
# com o app e o Bazaar segue aposentado desde a v156)
[ ! -e "$AIROOTFS/usr/local/share/applications/it.mijorus.gearlever.desktop" ] && t_ok "gearlever v162: o lançador órfão MORREU do airootfs (o app foi ceifado — o .desktop apontava para um app desinstalado)" || t_fail "gearlever v162: o lançador órfão morre do airootfs" "it.mijorus.gearlever.desktop ainda viaja — lançador de app ceifado é órfão"
file_hasnt "gearlever v162: NENHUM provisionamento de fábrica (o E23 para de instalar — a Loja cobre o AppImage)" "elite/fragments/elite-customize.sh" '_e23_apps='
file_has "lojas v162: a dose COLHE o gearlever dos DOIS escopos (presente em qualquer escopo = sai, com voz)" "$AIROOTFS/usr/local/bin/elite-dose" 'flatpak uninstall --system --noninteractive it.mijorus.gearlever'
file_has "lojas v162: a dose COLHE o gearlever do --user também (o escopo do dono converge junto)" "$AIROOTFS/usr/local/bin/elite-dose" 'flatpak uninstall --user --noninteractive it.mijorus.gearlever'
file_has "lojas v162: o posup COLHE o gearlever --system (a 2ª mão da dose — best-effort de sempre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak uninstall --system --noninteractive it.mijorus.gearlever'
file_has "lojas v162: o posup COLHE o gearlever --user idem" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak uninstall --user --noninteractive it.mijorus.gearlever'
file_hasnt "lojas v162: a dose NUNCA mais INSTALA o gearlever (a era v158 morreu com a colheita)" "$AIROOTFS/usr/local/bin/elite-dose" 'flatpak install --system --noninteractive --or-update flathub'
file_hasnt "lojas v162: o posup NUNCA mais reconcilia o gearlever (a instalação de era morreu)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak install -y --system --noninteractive flathub it.mijorus.gearlever'
file_has "lojas v158: a dose SÓ ceifa o Bazaar além do gearlever (o id direto nos dois escopos)" "$AIROOTFS/usr/local/bin/elite-dose" 'flatpak uninstall --system --noninteractive io.github.kolunmi.Bazaar'
file_hasnt "lojas v158: o laço de item único do Bazaar MORREU (o SC2043 do shellcheck — a ceifa fala o id direto)" "$AIROOTFS/usr/local/bin/elite-dose" 'for nome in "Bazaar:io.github.kolunmi.Bazaar"; do'
file_has "lojas v158: a DOSE idem no post-upgrade (só o Bazaar sai dos rigs vivos — o id DIRETO nos dois escopos)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak uninstall --system --noninteractive io.github.kolunmi.Bazaar'
file_hasnt "lojas v158: o laço de item único do Bazaar MORREU do post-upgrade (o SC2043 — o id fala direto)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for _loja_id in io.github.kolunmi.Bazaar; do'
file_hasnt "lojas v162: o E23 da ISO NÃO pré-instala o Bazaar (aposentado na v156 — a Loja cobre o mundo Flatpak)" "elite/fragments/elite-customize.sh" 'io.github.kolunmi.Bazaar'
file_hasnt "build v162: o MOLDE de install do gearlever MORREU (o pacote não embala lançador de app ceifado)" ".ci/build.sh" 'MOLDE[gl_install]'
file_has "build v162: o cinto gl_rm colhe o fóssil do gearlever do chão do rig (o pacote novo não carrega o morto)" ".ci/build.sh" 'MOLDE[gl_rm]'
file_hasnt "build v162: o staging do pacote NÃO copia mais o gearlever.desktop (o cp de v158 morreu)" ".ci/build.sh" 'files/usr/local/share/applications/it.mijorus.gearlever.desktop'
file_has "lojas v156: o override GSK do gearlever no post-upgrade SEGUE morto (a cura mora no .desktop da casa — nada de dois donos)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak uninstall --system --noninteractive io.github.kolunmi.Bazaar'
file_hasnt "lojas v156: o override GSK de era não renasce no post-upgrade (a cura morava no Exec do .desktop)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak override --system --env=GSK_RENDERER=gl it.mijorus.gearlever'
# v158 (E44) — A DEDUPLICAÇÃO DO TOUCHPAD NO rc.xml VIVO (a bancada real
# fotografou o duplo <device category="touchpad">: o da v157 com
# clickfinger + o legado da F35 sem — o legado sai, UM fica)
file_has "posup v158: a deduplicação do touchpad mora no post-upgrade (o bloco legado duplicado morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v158_dedup_touchpad()'
# v158 (E44) — o needle é a LINHA INTEIRA da porta (as aspas de era
#       quebravam o quoting: o bash truncava no <device e o contrato
#       casava SÓ o prefixo por acidente — o SC2154 do gate apontou;
#       agora o '\'' veste a linha literal completa, com o "$_v158_rc")
file_has "posup v158: o portão da dedup exige DOIS blocos (um bloco só = intocado)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_v158_n="$(grep -c '\''<device category="touchpad">'\'' "$_v158_rc" 2>/dev/null || echo 0)"'
file_has "posup v158: o DONO é o bloco com clickMethod (o primeiro que veste fica)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for (i = 1; i <= nb; i++) if (bcm[i]) { dono = i; break }'
file_has "posup v158: o backup da dedup é o .bak-elite-v158 (o único ao lado do rc.xml)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '.bak-elite-v158'
file_has "posup v158: a dedup corre na dose de produção (depois do renovo v157 — a ordem importa)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v158_dedup_touchpad /home'
file_has "posup v158: a porta juiz-v158 existe (a CI pericia o papel em rig de mentira)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'juiz-v158'
file_has "rig v158: o rig da dedup mora na fase 45 (dois blocos em carne + idempotência)" "tests/phases/45-rig-home.sh" 'juiz-v158'
# v158 — O SKEL menu.xml É O V3 DO CRAFT-RICE (as contas novas do Calamares
# herdam /etc/skel: a fonte casa com a pele-mestra do pacote POR CONSTRUÇÃO
# — o cp do build é a lei; as referências v1.7 de era são PROIBIDAS)
file_has "skel v158: o menu.xml do skel é o v3 do craft-rice (a pele-mestra das contas novas)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'PERFIL ELITE (v3)'
file_hasnt "skel v158: a gaveta v1.7 craft-drawer NÃO mora no menu do skel (a gaveta da casa é o craft-apps)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'craft-drawer'
file_hasnt "skel v158: o seletor v1.7 craft-pin-pick NÃO mora no menu do skel" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'craft-pin-pick'
file_hasnt "skel v158: o craft-power v1.7 NÃO mora no menu do skel (a energia é o elite-select)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'craft-power'
file_hasnt "skel v158: o thunar de era NÃO mora no menu do skel (os programas vivem na gaveta — E107)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'thunar'
file_has "build v158: o pacote copia o menu do SKEL (a fonte única — skel e pelle-mestra casam por construção)" ".ci/build.sh" 'cp -p /work/elite/airootfs/etc/skel/.config/labwc/menu.xml'
# v158 — O CERCO DO CLIPHIST FECHA NO CHÃO (a v156 ceifou o historiador
# dos rigs vivos; a v158 veda a volta: a política + a whitelist)
file_has "debloat v158: o cliphist entra na whitelist _deb_legado (o pacote sai do chão na próxima transação)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'downgrade jasper pv tcpdump mesa-utils cliphist'
file_has "debloat v158: o cliphist entra na política do packages.remove (a volta é vedada na fábrica)" "elite/packages.remove" 'cliphist'
# v159 (Fase 0) — O DEBLOAT DA AUDITORIA: murrine/codecs fora, fósseis
# banidos, libs puras VEDADAS de virar explícitas
# v159 (Fase 0) — O HARDWARE UNIVERSAL: storage, Calamares interativo,
# psk do iwd, units de live e o lactd do dono
file_has "calamares v159: o locale SUGERE pt_BR/Sao_Paulo (a tela segue editável — a escolha é do dono)" "elite/fragments/elite-customize.sh" 's|^lang:.*|lang: pt_BR.UTF-8|'
file_has "calamares v159: a checagem de internet é INFORMATIVA (a instalação é offline-first — o dkms vem pré-compilado)" "elite/fragments/elite-customize.sh" 'required: false'
file_has "calamares v159: o seletor de filesystem veste btrfs + ext4 (a escolha limpa do ext4 segue)" "elite/fragments/elite-customize.sh" 'availableFileSystems: [ "btrfs", "ext4" ]'
file_has "calamares v159: SEM partição de swap no automático (o zram é o swap da casa — E151)" "elite/fragments/elite-customize.sh" 'userSwapChoice: none'
file_has "stage v159: o install-stage liga o paccache SEMPRE e o fstrim pelo ROTA (o juiz é o /sys/block)" "elite/airootfs/usr/local/bin/elite-install-stage" 'systemctl enable paccache.timer'
file_has "stage v159: o fstrim do alvo desliga no HD mecânico (TRIM não é de disco girante)" "elite/airootfs/usr/local/bin/elite-install-stage" 'systemctl disable fstrim.timer'
file_has "stage v159: o fstab veste as opções da CLASSE (HD: zstd:3+autodefrag SEM discard; SSD: zstd:1+discard=async)" "elite/airootfs/usr/local/bin/elite-install-stage" 'noatime,compress=zstd:3,space_cache=v2,autodefrag,commit=60'
file_has "stage v159: o fstab do flash veste o TRIM contínuo do kernel (discard=async + zstd:1 leve)" "elite/airootfs/usr/local/bin/elite-install-stage" 'noatime,compress=zstd:1,space_cache=v2,discard=async,commit=60'
file_has "stage v159: a retenção do snapper no HD mecânico limita a timeline (o girante não infla)" "elite/airootfs/usr/local/bin/elite-install-stage" 'TIMELINE_LIMIT_HOURLY="2"'
file_has "stage v159: as units exclusivas do LiveCD SAEM do alvo (choose-mirror/pacman-init — a mídia não é sistema)" "elite/airootfs/usr/local/bin/elite-install-stage" 'for _v159_u in choose-mirror.service pacman-init.service; do'
file_has "stage v159: o .desktop do instalador não sobrevive no alvo (o firstboot ceifa o pacote inteiro)" "elite/airootfs/usr/local/bin/elite-install-stage" 'calamares.desktop'
file_has "stage v159: o Wi-Fi do live ACOMPANHA o dono (os .psk do iwd migram para o alvo)" "elite/airootfs/usr/local/bin/elite-install-stage" '/var/lib/iwd/*.psk'
# v162 (Commit 5) — A LIMPEZA DO LIVE NO ÚLTIMO PASSO DO CALAMARES (a ordem
# do dono: o instalado NASCE sem resíduos de instalação — pacotes, usuários
# e arquivos exclusivos do Live CD saem na etapa FINAL, não no primeiro
# boot; o firstboot segue como 2ª camada para rigs de era)
file_has "limpeza v162: o módulo shellprocess_limpeza nasce no cirurgião do Calamares (dontChroot — opera o ALVO)" "elite/fragments/elite-customize.sh" 'command: "/usr/local/bin/elite-limpeza-live ${ROOT}"'
file_has "limpeza v162: o módulo entra ANTES do umount (o último passo upstream — a âncora de sempre)" "elite/fragments/elite-customize.sh" 's|^  - umount$|  - id: elite_limpeza'
file_has "limpeza v162: o pacote calamares SAI do alvo na instalação (mídia ≠ sistema — o Rns do chroot)" "elite/airootfs/usr/local/bin/elite-limpeza-live" 'pacman -Rns --noconfirm calamares'
file_has "limpeza v162: o liveuser NÃO atravessa a instalação (userdel -r com fallback manual das bases)" "elite/airootfs/usr/local/bin/elite-limpeza-live" 'userdel -r liveuser'
file_has "limpeza v162: os arquivos exclusivos do Live saem do disco (calamares/abif/backstage — cada rm nomeado)" "elite/airootfs/usr/local/bin/elite-limpeza-live" '"$ROOT/usr/local/bin/elite-install-stage"'
file_has "limpeza v162: o cache do drawer nasce limpo (a lição E106 — a 1ª gaveta nunca indexa o instalador)" "elite/airootfs/usr/local/bin/elite-limpeza-live" 'nwg-drawer/cache.db'
file_has "limpeza v162: o [Autologin] só cai quando é do liveuser (o autologin que o DONO pediu é sagrado)" "elite/airootfs/usr/local/bin/elite-limpeza-live" 'if ($0 ~ /^User=liveuser/) alvo=1'
file_has "limpeza v162: a limpeza é best-effort por desenho (a instalação JÁ acabou — falha é aviso, nunca abort)" "elite/airootfs/usr/local/bin/elite-limpeza-live" 'exit 0'
# v162 (Commit 5) — A BLINDAGEM DO CÓDIGO MORTO NA CI (todo compile da
# suíte veste -D dead_code -D unused_imports; o allow EXPLÍCITO do fonte
# vence o -D da linha — só o morto SEM VOZ morre)
file_has "ci v162: o Test Suite compila com RUSTFLAGS endurecidos (-D dead_code -D unused_imports)" ".github/workflows/tests.yml" 'RUSTFLAGS: "-D dead_code -D unused_imports"'
file_has "ci v162: o Canal testing veste a MESMA blindagem (a 2ª porta da suíte)" ".github/workflows/build.yml" 'RUSTFLAGS: "-D dead_code -D unused_imports"'
# v162 (Commit 5) — A DOCUMENTAÇÃO VIVA (a fila de bancada + os contratos
# invariantes da distro — o mapa do que a bancada do dono valida)
file_exists "docs v162: a FILA DE VERIFICAÇÃO mora na árvore (AGUARDANDO_BANCADA com critérios objetivos)" "docs/VERIFY-QUEUE.md"
file_has "docs v162: a fila registra a v162 AGUARDANDO_BANCADA (o dump-profundo-v162 é o juiz)" "docs/VERIFY-QUEUE.md" 'AGUARDANDO_BANCADA'
file_has "docs v162: a fila nomeia o dump da dose (o critério objetivo da bancada)" "docs/VERIFY-QUEUE.md" 'dump-profundo-v162'
file_exists "docs v162: os CONTRATOS DO SISTEMA moram na árvore (os invariantes consolidados)" "docs/SYSTEM-CONTRACTS.md"
file_has "docs v162: os contratos vedam o Center no rc.xml (a F28 — a lei do snap)" "docs/SYSTEM-CONTRACTS.md" 'MoveToCenter'
file_has "docs v162: os contratos cravam o pkgrel NO MESMO commit (a E41 — o guard cobra)" "docs/SYSTEM-CONTRACTS.md" 'E41'
file_has "docs v162: os contratos vedam o .py no repo (a erradicação do python)" "docs/SYSTEM-CONTRACTS.md" '.py'
file_has "tune v159: o firstboot converge o storage dos rigs de era (o MESMO juízo do stage)" "elite/airootfs/usr/local/bin/elite-tune" 'run systemctl enable paccache.timer'
file_has "lact v159: o daemon é do DONO (o app fica na gaveta; o belt de era que ligava em todo AMD morre)" "elite/fragments/elite-customize.sh" 'lactd DESLIGADO de fábrica'
file_has "lact v159: o veredito do elite-tune vira default-off com voz (o gesto do dono acorda)" "elite/airootfs/usr/local/bin/elite-tune" 'sudo systemctl enable --now lactd'
file_has "lact v159: o posup desliga UMA vez com o marcador .lact-dono (a mão do dono nunca é re-tocada)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '/var/lib/elite/.lact-dono'
# v163 — A CASA PRÓPRIA DO MENSAL (a evidência do dump-profundo-v162: a
# PR1 — UMA PORTA DE ISO: dispatch manual ou tag estável; sem publicação
# mensal, artefato/release paralelo ou workflows agendados duplicados.
file_exists "ci: o Test Suite de PR continua presente" ".github/workflows/tests.yml"
file_has "ci: a ISO pode ser construída manualmente" ".github/workflows/build.yml" 'workflow_dispatch:'
file_has "ci: a ISO estável nasce por tag v*" ".github/workflows/build.yml" "tags: ['v*']"
file_has "ci: a ISO mantém Verify Install reutilizável" ".github/workflows/build.yml" './.github/workflows/verify-install.yml'
for _workflow_pr1 in iso-monthly.yml maintenance.yml maintenance-cron.yml publish-artifact.yml; do
    file_absent "ci PR1: workflow redundante removido ($_workflow_pr1)" ".github/workflows/$_workflow_pr1"
done
unset _workflow_pr1
file_hasnt "lact v159: o posup NUNCA mais liga o lactd (o belt enable de era morreu)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'systemctl enable --now lactd.service'
file_hasnt "debloat v159: o gtk-engine-murrine SAIU da fábrica (engine de GTK2 sem um app GTK2 na casa — a Fase 0 nomeou)" "elite/packages.add" 'gtk-engine-murrine'
file_has "debloat v159: os codecs de era do upstream saem (libdv/libmpeg2/schroedinger/xvidcore — sem consumidor desde a era GTK2)" "elite/packages.remove" 'libdv'
file_has "debloat v159: o schroedinger idem (a família inteira dos reprodutores de era)" "elite/packages.remove" 'schroedinger'
file_has "t-act v159→v165: a ceifa dos fósseis da Fase 0 mora NO WORKER da fronteira db.lck (o scriptlet NUNCA roda pacman — a lei F26; v165: o qt5-virtualkeyboard SAIU da whitelist — é dependência do archcraft-sddm-theme)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'cliphist archcraft-cursor-qogirr gtk-engine-murrine"'
file_has "audit v159: o PACOTES_BANIDOS nasce no juiz desktop-resolve (a lista que nomeia um banido é réu)" "crates/craft-tools/src/audit.rs" 'const PACOTES_BANIDOS'
# AS LIBS PURAS VEDADAS: nunca explícitas (nem casa, nem upstream) — a
# transitividade do pacman é a única porta
for _lib159 in cairomm-1.16 glibmm-2.68 pangomm-2.48 libsigc++-3.0 libmpeg2 libdv schroedinger xvidcore re2 capstone protobuf minizip editorconfig-core-c; do
    file_hasnt "libs puras v159: $_lib159 NUNCA é pacote explícito da casa (a transitividade do pacman decide)" "elite/packages.add" "$_lib159"
done
unset _lib159
file_hasnt "fósseis v159: o qt5-virtualkeyboard REAL nunca é explícito (a ISO carrega o STUB de solver — zero runtime Qt5)" "elite/packages.add" 'qt5-virtualkeyboard'
file_hasnt "debloat v158: o cliphist NUNCA é cidadão da fábrica (o clipboard da casa é o elite-select)" "elite/packages.add" 'cliphist'
# v158 — O XORG-XWININFO RECONCILIADO (a perícia das janelas XWayland do
# craft-dump: o rig que perdeu o pacote reconverge pela ADOCAO da dose)
file_has "dose v158: o xorg-xwininfo entra na fila ADOCAO (o rig vivo reconcilia — pacman -S --needed --asexplicit)" "$AIROOTFS/usr/local/bin/elite-dose" 'xorg-xwininfo coolercontrol'
# v158 — O MODO DO /etc/bluetooth (o aviso ConfigurationDirectoryMode do
# systemd morre: tmpfiles no boot + chmod na dose)
file_has "tmpfiles v158: o elite-bluetooth.conf veste o z 0755 root root (o ajuste roda ANTES do bluetooth.service)" "elite/airootfs/etc/tmpfiles.d/elite-bluetooth.conf" 'z /etc/bluetooth 0755 root root -'
file_has "build v158: o tmpfiles do bluetooth viaja no pacote (o molde kmod_install)" ".ci/build.sh" 'files/etc/tmpfiles.d/elite-bluetooth.conf'
file_has "build v158: o cp do staging do tmpfiles do bluetooth" ".ci/build.sh" '/tmp/elite-src/elite-system/files/etc/tmpfiles.d/elite-bluetooth.conf'
file_has "posup v158: o chmod 0755 do /etc/bluetooth na dose (o rig vivo converge NA HORA — idempotente)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'chmod 0755 /etc/bluetooth'
file_has "posup v158: o Bazaar sozinho na rotina flatpak do post-upgrade (o Gear Lever nunca mais sai — a restauração da v158)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak info --user io.github.kolunmi.Bazaar'
# v159 — A LOJA VESTE O BIN DE VERDADE (o binário upstream é o cachyos-pi)
file_exists "loja v159: o override vira cachyos-pi.desktop (o nome do desktop ID upstream — o bin real)" "$AIROOTFS/usr/local/share/applications/cachyos-pi.desktop"
file_has "loja v159: o Exec fala o binário REAL (cachyos-pi — o project() do CMakeLists upstream)" "$AIROOTFS/usr/local/share/applications/cachyos-pi.desktop" 'Exec=cachyos-pi'
file_has "loja v159: o StartupWMClass casa a janela do bin real (o botão da dock acerta)" "$AIROOTFS/usr/local/share/applications/cachyos-pi.desktop" 'StartupWMClass=cachyos-pi'
file_has "loja v159: as categorias ganham o Settings (o seletor de sistema da gaveta)" "$AIROOTFS/usr/local/share/applications/cachyos-pi.desktop" 'Categories=System;Settings;PackageManager;'
file_has "loja v159: o ícone system-software-install segue (o glifo freedesktop do Papirus — a v158 resolveu o fantasma)" "$AIROOTFS/usr/local/share/applications/cachyos-pi.desktop" 'Icon=system-software-install'
file_absent "loja v159: o cachyos-packageinstaller.desktop MORREU do airootfs (um desktop ID só — o nome de era não volta)" "$AIROOTFS/usr/local/share/applications/cachyos-packageinstaller.desktop"
file_has "build v159: o molde loja_install entrega o cachyos-pi.desktop (o nome novo no pacote)" ".ci/build.sh" 'cachyos-pi.desktop'
file_has "build v159: o loja_rm ceifa os DOIS nomes (o novo e o resquício de era dos rigs)" ".ci/build.sh" 'for _loja_d in /usr/local/share/applications/cachyos-pi.desktop /usr/local/share/applications/cachyos-packageinstaller.desktop; do'
file_has "posup v159: o resquício do desktop de era sai do rig e o BANCO renova (update-desktop-database)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'update-desktop-database /usr/local/share/applications'
file_has "audit v159: o mapa BINS_DE_PACOTE casa o bin de nome próprio ao pacote (o cachyos-pi resolve pelo cachyos-packageinstaller)" "crates/craft-tools/src/audit.rs" '("cachyos-pi", "cachyos-packageinstaller")'
file_hasnt "posup v162: o posup NUNCA mais reconcilia o gearlever (a era v158 morreu — a colheita v162 é a lei)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak install -y --system --noninteractive flathub it.mijorus.gearlever'
file_has "posup v162: o posup COLHE o gearlever --system (a 2ª mão da dose — best-effort)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak uninstall --system --noninteractive it.mijorus.gearlever'
# v159 — O TOUCHPAD ÚNICO (a contagem do skel pelo awk: UM device
# touchpad, UM clickMethod clickfinger DENTRO dele — o xml_ok de linha 43
# já prova o parse; aqui é a Gramática do bloco, na linguagem da casa)
_TP159="$(awk '
    /<device category="touchpad">/ { tp++; dentro = 1 }
    dentro && /<clickMethod>/ { cm++ }
    dentro && /<\/device>/ { dentro = 0 }
    END { printf "%d/%d", tp + 0, cm + 0 }
' "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 2>/dev/null || true)"
if [ "${_TP159:-}" = "1/1" ]; then
    t_ok "labwc v159: o skel rc.xml tem EXATAMENTE 1 device touchpad com UM clickfinger (o awk é o juiz — zero bloco obsoleto)"
else
    t_fail "labwc v159: o touchpad único do skel" "devices/clickMethod = ${_TP159:-?} (esperado 1/1)"
fi
if grep -q '<clickMethod>clickfinger</clickMethod>' "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 2>/dev/null; then
    t_ok "labwc v159: o clickMethod do skel é clickfinger (o clickpad PROP=5 sem botões físicos)"
else
    t_fail "labwc v159: o clickfinger do skel" "o <clickMethod>clickfinger</clickMethod> não está no papel"
fi
unset _TP159
file_has "loja v159: o override veste o nome da casa (o cachyos-pi lê-se como Loja na gaveta/dock)" "$AIROOTFS/usr/local/share/applications/cachyos-pi.desktop" 'Name=Loja de Aplicativos'
file_has "loja v159: o ícone da Loja resolve de VERDADE (o glifo freedesktop do Papirus — a v158 matou o fantasma em branco)" "$AIROOTFS/usr/local/share/applications/cachyos-pi.desktop" 'Icon=system-software-install'
file_hasnt "loja v159: o pedido do ícone fantasma MORREU (o pacote upstream não entrega ícone com o próprio nome)" "\$AIROOTFS/usr/local/share/applications/cachyos-pi.desktop" 'Icon=cachyos-packageinstaller'
file_has "audit v158: o system-software-install é da família do TEMA no juiz desktop-resolve (o Papirus entrega em todos os tamanhos)" "crates/craft-tools/src/audit.rs" '"system-software-install",'
file_hasnt "audit v158: a lápide do pacote da Loja no mapa ícone→pacote MORREU (o nome não é mais pedido por nenhum .desktop)" "crates/craft-tools/src/audit.rs" '("cachyos-packageinstaller", "cachyos-packageinstaller")'
file_has "environment F29: a export de usuário do flatpak veste NO AUTOSTART (o $HOME expande no boot da sessão)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'F29-BLOCO-11'
file_has "dose v162: o juízo da dose fala os DOIS escopos do flatpak na COLHEITA do gearlever (--system E --user)" "$AIROOTFS/usr/local/bin/elite-dose" 'flatpak uninstall --user --noninteractive it.mijorus.gearlever'
# F29 R4 — O JUIZ DOS LANÇADORES (a validação BLOQUEANTE de .desktop: TODO
# lançador VISÍVEL com Exec/TryExec que resolve e Icon= real — o juiz
# NATIVO da casa, o mesmo verbo que o craft-audit entrega ao rig)
if [ -n "${ELITE_JUDGE:-}" ] && [ -x "$ELITE_JUDGE" ]; then
    _f29_dsk_out="$("$ELITE_JUDGE" desktop-resolve "$AIROOTFS" "$AIROOTFS/usr/local/bin" "elite/packages.add" 2>/dev/null)"
    if printf '%s\n' "$_f29_dsk_out" | grep -q '^CLEAN$'; then
        t_ok "desktop F29: TODO lançador visível casa (Exec/TryExec bin real · Icon resolvendo — $(printf '%s\n' "$_f29_dsk_out" | sed -n 's/^DESKTOP=//p') julgados pelo juiz)"
    else
        t_fail "desktop F29: o juiz dos lançadores acusa réus (Exec morto / TryExec mentiroso / Icon fantasma)" "$(printf '%s\n' "$_f29_dsk_out" | grep -v '^DESKTOP=' | tr '\n' ' ' | cut -c1-200)"
    fi
    unset _f29_dsk_out
else
    t_skip "desktop F29: o juiz dos lançadores (Exec/TryExec/Icon)" "sem o bin craft-audit construído (ELITE_JUDGE ausente)"
fi

# ══ F29 (1.0-149) · A RODADA DO DUMP DE 3h50 — as seis curas da sessão real ══

# (R1) O CABO PELO FIO: o verbo novo no contrato, o handler do daemon e o
# juízo do botão (o direito alterna o MEIO ATIVO — o dump provou o dono
# preso no cabo morto segurando a rota)
file_has "core F29-R1: o verbo Ethernet no contrato do fio (o toggle do cabo)" "crates/elite-core/src/lib.rs" 'Ethernet { on: bool },'
file_has "daemon F29-R1: o set_ethernet veste o networkctl down/up (o polkit manage-links autoriza o wheel)" "crates/elite-daemon/src/network.rs" 'pub fn set_ethernet(on: bool) -> bool'
file_has "nucleo F29-R1: o verbo Ethernet roteado no despacho do bus" "crates/elite-daemon/src/nucleo.rs" 'BusReq::Ethernet { on } => crate::network::set_ethernet(on),'
file_has "bar F31-R1: o juízo puro do MEIO SELECIONADO (a porta dos testes do direito — o net_mode decide o alvo)" "crates/craft-bar-rs/src/state.rs" 'pub fn alvo_meio('
file_has "bar F29-R1: o direito pede o verbo do MEIO (cabo vivo → Ethernet{false}: a rota cai, o Wi-Fi assume)" "crates/craft-bar-rs/src/ui.rs" 'AcaoMeio::Ethernet(on) => {'
file_hasnt "bar F29-R1: o tooltip de era 'só o rádio' MORREU (o direito é do meio ativo)" "crates/craft-bar-rs/src/ui.rs" 'direito: ligar/desligar o rádio Wi-Fi'

# (R2) O TETO DE ARQUIVOS ABERTOS: o drop-in no system E no user (a cura
# dos segfaults Discord/steamwebhelper/Firefox do ulimit 2048)
# v160 (Commit 3) — O TETO SOBE PARA A ERA EAC: soft 65536 → 1048576 (o
# piso do esync é 524288; o alvo da casa é 1048576 — o MESMO número do
# max_map_count, um número só para a era do jogo)
file_has "nofile v160: o DefaultLimitNOFILE=1048576:2097152 no gerenciador de SISTEMA" "elite/airootfs/etc/systemd/system.conf.d/50-elite-nofile.conf" 'DefaultLimitNOFILE=1048576:2097152'
file_has "nofile v160: o drop-in no gerenciador de USUÁRIO (a sessão do dono)" "elite/airootfs/etc/systemd/user.conf.d/50-elite-nofile.conf" 'DefaultLimitNOFILE=1048576:2097152'
file_has "nofile v160: o belt no pacote (a migração entrega aos rigs — e o posup reconcilia o VALOR no carimbo velho)" "elite/airootfs/usr/local/share/elite/limits/50-elite-nofile.conf" 'DefaultLimitNOFILE=1048576:2097152'
file_hasnt "nofile v160: o valor de era 65536:2097152 MORREU no drop-in de sistema" "elite/airootfs/etc/systemd/system.conf.d/50-elite-nofile.conf" '65536:2097152'
file_hasnt "nofile v160: o valor de era 65536:2097152 MORREU no drop-in de usuário" "elite/airootfs/etc/systemd/user.conf.d/50-elite-nofile.conf" '65536:2097152'
file_hasnt "nofile v160: o valor de era 65536:2097152 MORREU no belt do pacote" "elite/airootfs/usr/local/share/elite/limits/50-elite-nofile.conf" '65536:2097152'
file_has "build F29-R2: o belt do nofile viaja no depends do pacote (install limits)" ".ci/build.sh" 'MOLDE[limits_install]'
file_has "dose F29-R2: a migração veste o nofile nos DOIS gerenciadores absent-only" "elite/airootfs/usr/local/bin/elite-post-upgrade" '/etc/systemd/user.conf.d/50-elite-nofile.conf'
file_has "dose v160: o posup reconcilia o VALOR — o carimbo VELHO da casa (65536:2097152 + cabeçalho F29) sobe para a era EAC" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'DefaultLimitNOFILE=65536:2097152'
file_has "dose v160: o arquivo do dono que diverge fica INTOCADO com voz no papel" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'diverge do carimbo da casa'

# (R3) O SMU DA RDNA3: o MODE1 do dump era o reset de SUSPEND (o kernel
# acena 'OOM killer disabled'); a mitigação é o ECO — o write idempotente
file_has "power F29-R3: o juízo de eco do SMU (só escreve quando o valor DIFERE)" "elite/airootfs/usr/local/bin/elite-power" 'veste_no() {'
file_has "power F29-R3: o DPM da AMD veste pelo veste_no (a rajada high↔auto do dump era o réu)" "elite/airootfs/usr/local/bin/elite-power" 'veste_no "$_f" "$DPM"'
file_has "power F29-R3: o pp_mode cala o eco (o modo ativo com o * não re-veste)" "elite/airootfs/usr/local/bin/elite-power" 'grep -qE "^$1[[:space:]][^*]*\*[[:space:]]*$"'

# (R4) O DEBLOAT: o lock do worker + a re-checagem (os 6 pacman -Rns
# duplicados das 12:02:36/58 do pacman.log) e o inotify-tools sai dos
# fósseis (a fonte única do worker)
file_has "debloat F29-R4: o flock do worker serializa os irmãos de transações coladas" "elite/airootfs/usr/local/bin/elite-post-transaction" 'flock -w 90 8'
file_has "debloat F29-R4: a re-checagem deduplica (só viaja o que AINDA vive no chão)" "elite/airootfs/usr/local/bin/elite-post-transaction" 'debloat F29: a re-checagem deduplicou'
file_hasnt "dump F29-R4: o inotify-tools NÃO é fóssil (depends= da dose desde a F16.2 — o papel casa com o worker)" "crates/craft-dump-rs/src/lib.rs" '"inotify-tools",'

# (R5) O GUARD DA DOCK: o luto rastreia o EXIT STATUS — o single-instance
# que sai 0 limpo aposenta em silêncio (o falso 'morreu sem mapear' do
# firefox vivo e focado)
file_has "dock F29-R5: o luto carrega o exit status (saiu_limpo viaja no prazo)" "crates/craft-dock-rs/src/ui.rs" 'luto: HashMap<String, (Instant, bool)>,'
file_has "dock F29-R5: o rc≠0 nomeia o luto SUJO (o honesto segue com voz)" "crates/craft-dock-rs/src/ui.rs" 'o lançador morreu SUJO (rc'
file_has "dock F29-R5: o luto limpo aposenta em SILÊNCIO (o single-instance não é falha)" "crates/craft-dock-rs/src/ui.rs" 'O LUTO LIMPO APOSENTA EM SILÊNCIO'
file_hasnt "dock F29-R5: o log de era 'morreu sem mapear' sem veredito de rc MORREU" "crates/craft-dock-rs/src/ui.rs" 'luto E101 de 3s vencido — nenhuma janela nasceu, o log é honesto agora)'

# (R6) O DEBOUNCE DA RAJADA + A HIGIENE DO JUÍZ
file_has "bar F29-R6: o coalescedor da rajada de items-changed (a bandeira pendente + 250ms)" "crates/craft-bar-rs/src/ui.rs" 'O DEBOUNCE DA RAJADA'
file_has "bar F29-R6: o log da re-afirmação narra o gesto ÚNICO da F29" "crates/craft-bar-rs/src/ui.rs" 'a rajada veste UM gesto'
file_has "audit F29-R6: o juiz sem verbo é PEDIDO DE AJUDA (o rc 0 da mão estendida — o 'indisponível' do colecionador de era morre)" "crates/craft-tools/src/bin/craft-audit.rs" 'ZERO argumentos é PEDIDO DE AJUDA'
file_has "dump F29-R6: o papel PROVA o ulimit vivo da sessão (a telemetria do teto)" "crates/craft-dump-rs/src/main.rs" 'ulimit nofile da sessão'
file_has "dump F29-R6: o censo de coredumps no papel (quem caiu e quando)" "crates/craft-dump-rs/src/main.rs" 'coredumps ('
file_has "dump F29-R6→v170.6: o coredumpctl tenta a janela de 7 dias (--since) e o fallback é a lista inteira NOMEADA (a queda honesta da flag que não veste)" "crates/craft-dump-rs/src/main.rs" 'janela de 7 dias (--since'
file_has "dump v170.6: o resumo do crash é CURTO (Signal + Executable + os 3 frames do topo da pilha — o software vs hardware/RAM se decide com papel)" "crates/craft-dump-rs/src/main.rs" 'coredumpctl info {pid} (o resumo da casa)'
file_has "dump v170.6: a telemetria do gamepad no papel (os pareados + o journal do bluetoothd da sessão — a queda/reconexão do Pro Controller fala)" "crates/craft-dump-rs/src/main.rs" 'bluetooth: os pareados (a cerca do gamepad veste aqui)'
# F29 T6 — O PLAY MULTI
file_has "core F29: o verbo PlayMulti nasce no fio (o sink combinado pelo bus)" "crates/elite-core/src/lib.rs" 'PlayMulti { on: bool }'
file_has "daemon F29: o verbo ON carrega o module-combine-sink do PipeWire" "crates/elite-daemon/src/audio.rs" 'module-combine-sink'
file_has "daemon F29: a CEIFA do órfão no arranque (o crash de era deixava o combine no grafo)" "crates/elite-daemon/src/main.rs" 'audio::play_multi_ceifa_orfao'
file_has "bar F29: o MEIO do botão de áudio pede o PlayMulti pelo bus" "crates/craft-bar-rs/src/ui.rs" 'BusReq::PlayMulti { on }'
# F29 T9 — A SUÍTE DE SIMULAÇÃO
file_has "simula F29: a suíte confere o bus pelo juiz craft-audit (o teto de 8s da casa — nunca o açoque de era)" "$AIROOTFS/usr/local/bin/elite-simula-e-dump" 'craft-audit hello'
file_has "simula F29: a suíte RESTAURA o estado do dono no fim (a foto pré-teste é o contrato de volta)" "$AIROOTFS/usr/local/bin/elite-simula-e-dump" 'A RESTAURAÇÃO DO ESTADO DO DONO'
file_has "simula F29: a suíte FECHA as janelas que abriu (o pid guardado na lançada — nunca pgrep de nome)" "$AIROOTFS/usr/local/bin/elite-simula-e-dump" 'PIDS_ABERTOS'
# T6 (herança): o verbo nativo Suspend(false) + o lock no retorno já são lei
file_has "suspend E190/E195: o verbo nativo Suspend(false) com a queda honesta systemctl (a regra do sono veste o CAMINHO)" "crates/elite-daemon/src/idle.rs" '"Suspend", &(false)'

# ══ BLOCO 4 (1.0-98) — LOCK + GREETER NA PALETA OFICIAL (docs/skills/02) ══
# A LOCK SKIN v8: os tokens oficiais substituem a aproximação da era v5/v7
# (a paleta antiga do theme.conf do SDDM) — os rgba velhos MORREM do código:
file_has "lock v8: o foco/digitação veste o acento #a855f7" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'rgba(168, 85, 247'
file_has "lock v8: o erro veste o #f38ba8 (elite-danger)" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'rgba(243, 139, 168'
file_has "lock v8: o relógio veste o nítido #f8fafc" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'rgba(248, 250, 252'
file_has "lock v8: a borda inativa veste o grafite #262637" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'rgba(38, 38, 55'
file_has "lock v8: o campo veste a ilha #181825" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'rgba(24, 24, 37'
file_has "lock v8: o raio de canto é O RAIO DA DOCK (rounding = 20)" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'rounding = 20'
file_hasnt "lock v8: a paleta antiga do greeter MORRE do código (a era #D8D8D8 não volta)" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'rgba(216, 216, 216'
file_hasnt "lock v8: o azul de validação da era antiga não volta (#5294E2)" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'rgba(82, 148, 226'
# A PELE DO GREETER (theme.conf override do tema archcraft do SDDM — o
# stack NATIVO, zero daemon/dep nova):
file_has "greeter: a pele override veste a BORDA ROXA ATIVA em foco" "$AIROOTFS/usr/share/sddm/themes/archcraft/theme.conf" 'HighlightBorderColor="#a855f7"'
file_has "greeter: o relógio do login veste o nítido #f8fafc" "$AIROOTFS/usr/share/sddm/themes/archcraft/theme.conf" 'TimeTextColor="#f8fafc"'
file_has "greeter: a data veste o #cdd6f4" "$AIROOTFS/usr/share/sddm/themes/archcraft/theme.conf" 'DateTextColor="#cdd6f4"'
file_has "greeter: o erro do login veste o #f38ba8" "$AIROOTFS/usr/share/sddm/themes/archcraft/theme.conf" 'WarningColor="#f38ba8"'
file_has "greeter: os campos veste o raio da dock (RoundCorners 20)" "$AIROOTFS/usr/share/sddm/themes/archcraft/theme.conf" 'RoundCorners="20"'
file_has "greeter: o blur leve está ligado (FullBlur true, custo só do instante)" "$AIROOTFS/usr/share/sddm/themes/archcraft/theme.conf" 'FullBlur="true"'
file_has "greeter: ZERO saudação (HeaderText vazio — uma voz por tela)" "$AIROOTFS/usr/share/sddm/themes/archcraft/theme.conf" 'HeaderText=""'
file_has "greeter: o hover NUNCA inverte para claro (acento suave #cba6f7)" "$AIROOTFS/usr/share/sddm/themes/archcraft/theme.conf" 'HoverSessionButtonTextColor="#cba6f7"'
# A SESSÃO DE ENTRADA + O CHÃO TÉCNICO 1.0-108 (99-elite.conf — as três
# chaves da diretriz: InputMethod vazio, CursorTheme=Bibata (F14: o
# MESMO ponteiro do desktop — o Adwaita de era era o piso da base e a
# F13 só comentou, o valor real veste na 1.0-133), ReuseSession=false;
# um dono por chave — o elite.conf segue dono SÓ do Current):
file_has "greeter 99: o InputMethod vazio (o stub do teclado virtual de era morre)" "$AIROOTFS/etc/sddm.conf.d/99-elite.conf" 'InputMethod='
file_has "greeter 99: o cursor veste o Bibata (o MESMO do desktop — o Adwaita de era NÃO volta)" "$AIROOTFS/etc/sddm.conf.d/99-elite.conf" 'CursorTheme=Bibata'
file_has "greeter 99: o ReuseSession=false (a sessão reciclada das dores de relogin morre)" "$AIROOTFS/etc/sddm.conf.d/99-elite.conf" 'ReuseSession=false'
file_has "greeter: o elite.conf segue dono SÓ do Current (um dono por chave)" "$AIROOTFS/etc/sddm.conf.d/elite.conf" 'Current=elite'
file_hasnt "greeter: o elite.conf NÃO veste mais o chão do 99 (dois donos pela mesma chave não)" "$AIROOTFS/etc/sddm.conf.d/elite.conf" 'InputMethod='
file_has "greeter: a sessão do autologin é labwc (sem ruído de seletor)" "$AIROOTFS/etc/sddm.conf.d/kde_settings.conf" 'Session=labwc'
file_has "build.sh: o mestre 99-elite.conf viaja no pacote" "$BS" '/usr/local/share/elite/sddm/99-elite.conf'
file_has "post-upgrade: o 99-elite.conf chega ao rig vivo na dose (escola E150)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/etc/sddm.conf.d/99-elite.conf'
file_line_absent "packages.add: o archcraft-cursor-qogirr não volta (pacote órfão aposentado)" "$PKG" 'archcraft-cursor-qogirr'
# A ENTREGA (uma fonte, dois veículos — ISO via overlay, rig via mestre):
file_has "build.sh: o mestre do greeter viaja no pacote (elite/sddm)" "$BS" '/usr/local/share/elite/sddm/theme.conf'
file_has "build.sh: o mestre do greeter nasce DA MESMA FONTE do overlay" "$BS" '/work/elite/airootfs/usr/share/sddm/themes/archcraft/theme.conf'
file_has "post-upgrade: a pele do greeter chega ao rig vivo na dose" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/usr/share/sddm/themes/archcraft/theme.conf'
file_has "rice: o fóssil da v7 na rede do lock (quem adotou a v7 renova à v8)" "$AIROOTFS/usr/local/bin/craft-rice" '6e4597244cb625dde1ed33f419afabb8bf9270230a4218311c9c4acf9919b0ea'
# O MOLDE veste o pkgrel 107.3 (lei E41 — o guard compara versão)
# (1.0-107.3 — a auditoria total dos pacotes: pkgrel com ponto, o 108
#  fica reservado ao ciclo pós-validação no hardware; a âncora viva
#  sobe junto NO MESMO COMMIT do conteúdo)
# 1.0-109 §2.1 — A ESCADA DE CAMADAS FECHA A DOSE (a última peça de
# conteúdo da Etapa 2 carrega o número, lei E41: o 109 veste a dose
# COMPLETA — o terminal inteligente · o rótulo Auto-suspensão · o player
# reativo · os menus em janelas Overlay SEMPRE acima da gaveta)
# 1.0-111 — O CICLO COMPLETO EM 4 COMMITS (E190–E193 — o Commit 4/4 carrega
# o número da dose COMPLETA, lei E41: os Commits 1/4..3/4 mantiveram o 110
# para o canal testing NUNCA publicar pacote pela metade; o 111 veste
# E190+E191+E192+E193 — boot extremo · swaync dono único · suspensão real ·
# zero residentes legados · vídeo no relume · chaveiro à prova de falha ·
# ponteiro flat + VRR · craft-prefs · os orçamentos e as travas)
file_has "build.sh: pkgrel=184.0 para os Lotes 2/3/4 da auditoria (E41 no mesmo commit)" "$BS" 'pkgrel=186.0'
file_has "release v171.0: o registro do Lote A existe" "docs/releases/1.0-171.0.md" 'Release `elite-system 1.0-171.0`'
if grep -q 'pkgrel=170.4' "$BS" 2>/dev/null; then
    t_fail "build.sh: o pkgrel 170.4 de era NÃO sobrevive (a lei E41: a dose nova veste a decimal seguinte)" "pkgrel=170.4 AINDA no build.sh"
else
    t_ok "build.sh: zero pkgrel=170.4 (a dose avança)"
fi

# ══ 1.0-107.3 — A PERÍCIA DO CONJUNTO FINAL DA ISO (as 4 redundâncias
#    que a debloat de eras não via + o backend de portais que faltava) ══
file_has "packages.remove: o pavucontrol vedado (o mixer é o pwvucontrol GTK4 — DOIS mixers é duplicação)" "elite/packages.remove" 'pavucontrol'
file_has "packages.remove: o pulsemixer vedado (TUI sem chamador na casa zero-TUI)" "elite/packages.remove" 'pulsemixer'
file_has "packages.remove: o network-manager-applet vedado (a higiene o tira dos rigs — a ISO não nasce com ele)" "elite/packages.remove" 'network-manager-applet'
file_has "packages.remove: o xf86-input-libinput vedado (DDX de input do xorg-server que a E151 aposentou)" "elite/packages.remove" 'xf86-input-libinput'
file_line_absent "packages.add: o pavucontrol NÃO volta (o pwvucontrol é o único mixer da ISO)" "$PKG" 'pavucontrol'
file_line_absent "packages.add: o pulsemixer NÃO volta (zero TUI de fábrica)" "$PKG" 'pulsemixer'
file_line_absent "packages.add: o network-manager-applet NÃO volta (a rede é módulo nativo da barra)" "$PKG" 'network-manager-applet'
file_line_absent "packages.add: o xf86-input-libinput NÃO volta (Xwayland tem o próprio input)" "$PKG" 'xf86-input-libinput'
file_has "packages.add: o backend GTK dos portais (FileChooser para apps Flatpak — 1.0-107.3)" "$PKG" 'xdg-desktop-portal-gtk'

# ══ 1.0-107.2 — O SUPERVISOR É EVENTO (a auditoria da filosofia: o
#    tick de 1s morre — o kernel toca a campainha) ══
file_has "daemon: o self-pipe dos eventos (SIGCHLD acorda o supervisor)" "crates/elite-daemon/src/main.rs" 'libc::signal(libc::SIGCHLD, ao_chld'
file_has "daemon: a espera do supervisor é poll(2) com teto (espera_evento)" "crates/elite-daemon/src/main.rs" 'pub(crate) fn espera_evento(teto_ms: i32)'
file_has "daemon: a vigia inotify do socket do compositor (o cão vira evento)" "crates/elite-daemon/src/main.rs" 'libc::inotify_add_watch(fd, c_dir.as_ptr(), libc::IN_DELETE)'
file_has "daemon: o STOP da thread acorda o que espera (fim_da_sessao toca o pipe)" "crates/elite-daemon/src/main.rs" 'A CAMPAINHA DIRETA (o STOP nasce de uma THREAD'
file_has "supervise: o loop dorme nos eventos com o teto do respawn" "crates/elite-daemon/src/supervise.rs" 'super::espera_evento(if teto < 0 { KEEPALIVE_MS } else { teto });'
file_has "supervise: o keepalive da adoção é honesto e nomeado (15s)" "crates/elite-daemon/src/supervise.rs" 'const KEEPALIVE_MS: i32 = 15_000;'
file_has "supervise: o teto do papel do bars.log (256 KiB, rabiço 128 KiB)" "crates/elite-daemon/src/supervise.rs" 'fn cap_log(log: &std::path::Path)'
file_hasnt "supervise: o tick de 1s de era não volta (a espera é evento)" "crates/elite-daemon/src/supervise.rs" 'std::thread::sleep(Duration::from_secs(1));'

# ══ 1.0-107.2 — O DIAGNÓSTICO EM 1 COMANDO (o craft-doctor: os
#    invariantes vitais da máquina real julgados em <50ms, zero bloat) ══
file_has "doctor: o módulo do diagnóstico mora no daemon (a corrida de 1 tiro)" "crates/elite-daemon/src/doctor.rs" 'pub fn run() -> i32'
file_has "doctor: o julgo da tabela wakeup é o MESMO do elite-acpi-wakeup (uma lei só)" "crates/elite-daemon/src/doctor.rs" 'pub fn julga_wakeup'
file_has "doctor: o relatório nomeia o réu com o código de saída honesto" "crates/elite-daemon/src/doctor.rs" 'pub fn relatorio(diags: &[Diag]) -> (String, i32)'
file_has "doctor: o handshake do bus.sock usa o teto da fundação (zero thread)" "crates/elite-daemon/src/doctor.rs" 'connect_bus'
file_has "doctor: o pactl SÓ nasce com o socket do PipeWire no chão (o stat antes do fork)" "crates/elite-daemon/src/doctor.rs" 'pipewire-0'
file_has "doctor: o agente polkit é lido em /proc comm (zero fork de pgrep)" "crates/elite-daemon/src/doctor.rs" 'lxqt-policykit-'
file_has "doctor: a porta doctor do elite-daemon" "crates/elite-daemon/src/main.rs" 'Some("doctor") => {'
file_has "doctor: o elo craft-doctor chega pelo argv0 (o symlink do pacote)" "crates/elite-daemon/src/main.rs" 'argv0 == Some("craft-doctor")'
# 1.0-107.2 → E190-c — A POSSE ANTES DO BUS (a corrida que voltou pela
# janela do liga_bus-de-era + o suicídio do reexec no próprio guarda:
# o guarda AGORA ADQUIRE o flock ANTES do bind e o reexecado veste a
# posse herdada DIRETO — ver guarda_bus)
file_has "daemon: o guarda ADQUIRE a porta ANTES do liga_bus (false = recusa e saída 0)" "crates/elite-daemon/src/main.rs" 'if !supervise::guarda_bus() {'
file_has "supervise: o guarda existe e escreve o papel da recusa" "crates/elite-daemon/src/supervise.rs" 'pub fn guarda_bus() -> bool'
file_has "supervise E190-c: a posse vive ANTES do bind (o fd não cai — into_raw_fd + ELITE_LOCK_FD)" "crates/elite-daemon/src/supervise.rs" 'f.into_raw_fd()'
file_has "supervise E190-c: o reexecado veste a posse herdada DIRETO (o guarda não julga o próprio dono)" "crates/elite-daemon/src/supervise.rs" 'a porta session já é DESTA carne'
file_has "supervise E190-c: o trono ADOTA o fd da posse (reexec OU 1ª instância — zero segunda abertura)" "crates/elite-daemon/src/supervise.rs" 'ADOTADO pelo fd da posse'
# A CURA DO CANAL VERMELHO (#45632905510 — o E0599 pela 2ª era): o gdk4
# 0.11.5 NÃO gera monitor-added/removed/monitors-changed (deprecated desde
# o GTK 4.16, fora de DisplayExt) — a via viva é o items-changed do
# GListModel de monitors(); o comentário da era que dizia 'o 0.11 o
# entrega sem aviso' MENTIA (a classe E33 morre junto):
file_hasnt "monitor: o trio morto do gdk4 0.11 não volta (connect_monitor_added é E0599)" "crates/craft-bar-rs/src/ui.rs" 'connect_monitor_added'
file_hasnt "monitor: o trio morto do gdk4 0.11 não volta (dock idem)" "crates/craft-dock-rs/src/ui.rs" 'connect_monitor_added'
file_has "monitor: o ouvidor vivo é o items-changed do GListModel (barra)" "crates/craft-bar-rs/src/ui.rs" 'connect_items_changed'
file_has "monitor: o ouvidor vivo é o items-changed do GListModel (dock)" "crates/craft-dock-rs/src/ui.rs" 'connect_items_changed'

# ══ 1.0-106 — A CENTRAL DE NOTIFICAÇÕES MORREU, O CENSO MPRIS E O
#    BLUETOOTH INICIAL NO ARRANQUE ══
# o swaync MORREU por ordem do dono (o relógio é hora/calendário; a
# casa não carrega notificador NENHUM): AUSENTE da árvore, do pacote e
# do fluxo vivo do build:
file_exists "skel: o skel swaync VOLTOU com dono único (o style.css existente mata o COULD NOT FIND CSS FILE!)" "elite/airootfs/etc/skel/.config/swaync/style.css"
file_has "pkg: o molde swc_install volta ao PKGBUILD (os mestres da central com dono único)" "$BS" 'MOLDE[swc_install]' 
file_hasnt "daemon: o residente swaync NÃO volta à fila (RESIDENTES_DEFAULT limpa)" "crates/elite-daemon/src/supervise.rs" '("swaync",'
file_hasnt "heal: a cura do swaync NÃO volta (o morto não se cura)" "elite/airootfs/usr/local/bin/elite-heal-sessao" 'cura_swaync'
# o censo MPRIS no arranque: a thread NASCE com os nomes do bus
# (ListNames → GetNameOwner) e o estado inicial vestido (GetAll), com
# o título/autor lidos por CHAVE dentro do dict Metadata:
file_has "mpris: o censo de arranque varre os nomes do bus (ListNames)" "crates/elite-daemon/src/mpris.rs" 'ListNames'
file_has "mpris: a posse do nome é o GetNameOwner (o censo adota, não duplica)" "crates/elite-daemon/src/mpris.rs" 'GetNameOwner'
file_has "mpris: o estado inicial vem do GetAll (o contrato nasce vestido)" "crates/elite-daemon/src/mpris.rs" '"GetAll"'
file_has "mpris: o título/autor moram por chave no dict Metadata (xesam:title)" "crates/elite-daemon/src/mpris.rs" '"xesam:title"'
file_has "mpris: o artista veste a lista de era (xesam:artist — o brave manda array)" "crates/elite-daemon/src/mpris.rs" '"xesam:artist"'
# o bluetooth inicial consultado no arranque (o D-Bus nativo veste o
# Powered do adaptador — zero bluetoothctl de 10s no daemon):
file_exists "bluetooth: o estado inicial é módulo da casa (bluetooth.rs)" "crates/elite-daemon/src/bluetooth.rs"
file_has "bluetooth: o Powered do adaptador no D-Bus nativo (o ícone nasce certo)" "crates/elite-daemon/src/bluetooth.rs" '"Powered"'
# E195 T2 — O ENTERRO DO CRAFT-NET COM TRAVA ANTI-REGRESSÃO (a diretriz
#      do princípio 2: interface de rede é ferramenta da COMUNIDADE —
#      o wrapper caseiro, o nm-connection-editor, o nmcli e o
#      last-net.state de era saíram da árvore no mesmo gesto)
file_has "bar E200 F2: o clique abre a porta ÚNICA (elite-abre-rede com o iwgtk e a queda iwctl/foot — nunca popover caseiro)" "crates/craft-bar-rs/src/ui.rs" 'iwgtk'
file_hasnt "bar E195: o LANÇAMENTO do craft-net NÃO VOLTA (o wrapper caseiro morreu — a porta é da comunidade)" "crates/craft-bar-rs/src/ui.rs" 'Command::new("craft-net")'
file_hasnt "bar E195: o FORK do nmcli NÃO VOLTA na barra (o NetworkManager saiu inteiro da casa)" "crates/craft-bar-rs/src/ui.rs" 'Command::new("nmcli")'
file_hasnt "bar E195: o last-net.state de era NÃO VOLTA (o par de device/conexão era do NM)" "crates/craft-bar-rs/src/ui.rs" 'last-net.state'
file_has "bar E195: o toggle da rede fala powered do connmanctl (a foto do gesto — nunca belt)" "crates/craft-bar-rs/src/ui.rs" 'connmanctl'
file_has "bar E200: o juízo do meio vivo mora no NÚCLEO PURO (state.rs — testável sem gui, o EstadoRede do bus é a única fonte)" "crates/craft-bar-rs/src/state.rs" 'fn modo_vivo'
file_has "bar E195: o gesto da rede notifica no swaync (a confirmação da diretriz de sempre)" "crates/craft-bar-rs/src/ui.rs" '"Elite · Rede"'
file_hasnt "core E195: o módulo rede.rs de era NÃO VOLTA (o julgamento mora no ouvidor ConnMan do daemon)" "crates/elite-core/src/lib.rs" 'pub mod rede'
file_has "daemon E195: o ouvidor é o net.connman no system bus (o censo nasce no arranque, cada sinal vale censo novo)" "crates/elite-daemon/src/network.rs" 'net.connman'
file_has "daemon E200 F2: o censo lê os LINKS do systemd-networkd (ListLinks — a foto do link é do dono do IP)" "crates/elite-daemon/src/network.rs" 'links_do_networkd'
file_has "daemon E200 F2: o juízo puro veste o link routable do networkd (o estado operacional é do dono do link)" "crates/elite-daemon/src/network.rs" 'fn julga_links'
file_has "daemon E200 F2: a FOTO do Wi-Fi nasce do ObjectManager do iwd (a Station viva — estado e SSID)" "crates/elite-daemon/src/network.rs" 'fn foto_wifi_iwd'
file_has "bin E200 F2: a porta única elite-abre-rede (iwgtk → iwctl no foot de queda honesta — a ferramenta da comunidade nas duas portas)" "$AIROOTFS/usr/local/bin/elite-abre-rede" 'exec iwgtk'
file_has "bin E200 F2: a queda honesta é o iwctl OFICIAL do iwd no foot (a MESMA ferramenta da comunidade)" "$AIROOTFS/usr/local/bin/elite-abre-rede" 'exec foot -T Redes -e iwctl'
file_hasnt "tree E195: o craft-net.rs NÃO VOLTA (o bin morreu com o wrapper)" "crates/craft-tools/src/bin" 'craft-net.rs'
file_hasnt "toml E195: o [[bin]] craft-net NÃO VOLTA na esteira" "crates/craft-tools/Cargo.toml" 'name = "craft-net"'
file_hasnt "tree E195: o override nm-connection-editor.desktop NÃO VOLTA (o editor de NM morreu com ele)" "elite/airootfs/usr/local/share/applications" 'nm-connection-editor.desktop'
file_hasnt "tree E195: o craft-net.desktop NÃO VOLTA na gaveta" "elite/airootfs/usr/local/share/applications" 'craft-net.desktop'
# E195 T2 — a TRANSIÇÃO nos ganchos: connman enabled, NM disabled,
# sobe na hora quando nenhum NM segura o link; fósseis da gaveta colhidos
file_has "hook E200 F2→v165: a pilha nativa veste na TRANSAÇÃO (networkd/resolved/ufw no wants — o iwd SAIU: o rádio é do udev pela regra 61-elite-radio, a briga da casa consigo mesma morre)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'for _e200_u in systemd-networkd.service systemd-resolved.service'
file_hasnt "hook E200 v165: o iwd NÃO VOLTA ao enable incondicional do hook (o symlink de 4s depois da ceifa era a contradição)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'iwd.service; do'
file_hasnt "hook E200 v165: o iwd NÃO VOLTA ao wants da dose de upgrade idem" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'iwd.service ufw.service; do'
file_has "hook E200 F2: o HANDOVER SEM QUEDA na transação (a pilha sobe primeiro, o dono de era desce depois — a rede nunca cai)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'HANDOVER COMPLETO'
file_has "hook E200 F2: os fósseis de era saem do wants na transação (connman/NM/wpa — um supplicant só: o iwd)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'for _e200_r in connman.service NetworkManager.service'
file_has "hook E195: os FÓSSEIS da gaveta de era colhidos na transação (craft-net/nm-connection-editor)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'for _fossil in craft-net.desktop nm-connection-editor.desktop'
file_has "hook E200 F2→v165: a dose de upgrade veste o MESMO cinto (os wants da pilha SEM o iwd — o rádio é evento do udev)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for _e200_u in systemd-networkd.service systemd-resolved.service'
file_has "hook E200 F2→F29: a stack de era entra na WHITELIST explícita do debloat (connman junto do NM — 1.0-120 F1: um pacote SÓ sai se está NA LISTA; o iwgtk NÃO está: porta do dono; F29: o trio ufw/gufw/file-roller entra e o gerenciador de arquivos de era SAI)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'brave-origin connman connman-gtk gufw ufw file-roller'
# E195 T2 — o pacote: connman de repo oficial entra, a stack NM sai
file_line_exact "pkg E200 F2: o iwd de [extra] entra na ISO (o Supplicant Wi-Fi da casa — a pilha nativa)" "$PKG" 'iwd'
file_line_exact "pkg E195: o NetworkManager sai da ISO INTEIRO (packages.remove com voz)" "elite/packages.remove" 'networkmanager'
file_line_exact "pkg E195: o applet do NM sai junto" "elite/packages.remove" 'network-manager-applet'
file_line_absent "pkg E200 F2: o iwgtk NÃO é removido (AUR-only pela auditoria: PORTA OPCIONAL via yay — a higiene nunca promete remover o que o dono pode querer)" "elite/packages.remove" 'iwgtk'
file_has "depends F29: a pilha nativa + o EXTRATOR completo são depends= SEM a linha de impressão e SEM o par ufw/gufw/file-roller (a curadoria)" ".ci/build.sh" 'btrfs-assistant iwd xarchiver thunar-archive-plugin unzip unrar tar xz zstd gzip bzip2 ffmpegthumbnailer'
file_has "container E195: o cinto do canal instala o connman (o nm-applet de era sai do container)" ".ci/build.sh" 'connman'
file_hasnt "build E195: o network-manager-applet NÃO VOLTA no cinto do canal" ".ci/build.sh" 'network-manager-applet'
# 1.0-108 — A EVIDÊNCIA DO RIG 1.0-107.3: o botão Aplicativos abria o
# LAUNCHER enquanto a tecla Windows abria a grade do craft-apps (a casa
# tem UMA gaveta), e o relógio abria o calendário ao PASSAR O MOUSE:
file_has "bar: o botão de aplicativos dispara o CRAFT-APPS (a MESMA porta da tecla Windows)" "crates/craft-bar-rs/src/ui.rs" 'solta(&["craft-apps"])'
file_hasnt "bar F34: o help da barra NÃO promete mais o lançador de era no botão de apps (a gaveta é o craft-apps)" "crates/craft-bar-rs/src/main.rs" '(o lançador da casa)'
file_has "bar: o relógio é HORA/CALENDÁRIO (o clique abre o card da casa)" "crates/craft-bar-rs/src/ui.rs" 'abre_calendario'
file_hasnt "bar: o hover do relógio MORREU (nenhum enter/leave abre o calendário — só o clique)" "crates/craft-bar-rs/src/ui.rs" 'connect_enter'
# v174 — as ações imediatas vivem no cartão de energia, não em um menu
# independente da barra.
file_has "idle v174: o cartão encaminha Encerrar sessão ao craft-logout" "$AIROOTFS/usr/local/bin/craft-idle" "'acao sessao')"
file_has "idle v174: o cartão oferece as cinco ações imediatas" "crates/craft-portal-chooser/src/ui.rs" '"acao desligar"'
file_hasnt "bar: o atalho MODO DE JOGO NÃO volta ao cardápio (o endereço é o craft-game)" "crates/craft-bar-rs/src/ui.rs" '"Modo de jogo", '
file_hasnt "bar: o atalho AUTO-SUSPENSÃO NÃO volta ao cardápio (o endereço é o craft-idle)" "crates/craft-bar-rs/src/ui.rs" '"Auto-suspensão", '
file_hasnt "bar: o rótulo cravado de Hz NÃO volta (o 'Monitores (120 Hz)' mentia o monitor)" "crates/craft-bar-rs/src/ui.rs" 'Monitores ('
file_hasnt "bar: o ATUALIZAR NÃO volta ao cardápio (o endereço é o craft-update)" "crates/craft-bar-rs/src/ui.rs" '"Atualizar sistema", '
file_hasnt "bar: o LIMPAR NÃO volta ao cardápio (o endereço é o craft-clean)" "crates/craft-bar-rs/src/ui.rs" '"Limpar sistema", '
file_hasnt "bar: o SNAPSHOTS NÃO voltam ao cardápio (o endereço é o craft-rollback)" "crates/craft-bar-rs/src/ui.rs" '"Snapshots (Rollback)", '
file_has "idle v174: o fallback da suspensão usa craft-suspend quando necessário" "$AIROOTFS/usr/local/bin/craft-idle" 'command -v craft-suspend'
# v177 — O CONTRATO VIROU DA ERA VIVA: a central do swaync É a porta do
# relógio (a era que vedava o notificador morreu com a integração — o
# card do calendário segue NO ESQUERDO, a central no DIREITO, a cópia no MEIO)
# o conflito do /etc/default/scx morre (o caminho é do scx-scheds oficial):
file_hasnt "pkg: o /etc/default/scx NÃO viaja no pacote (o caminho é do scx-scheds — zero conflito)" ".ci/build.sh" 'files/etc/default/scx'
file_absent "airootfs: o /etc/default/scx não existe mais (o dono é o scx-scheds)" "elite/airootfs/etc/default/scx"
file_has "tune: o scheduler via DROP-IN do scx.service (nunca o arquivo do alheio)" "elite/airootfs/usr/local/bin/elite-tune" 'scx.service.d/override.conf'
# o TOPLEVEL_COUNT lê o bus VIVO (o toplevel.sock de era morreu):
file_has "probe: o TOPLEVEL_COUNT drena o snapshot do bus (craft-audit windows)" "elite/airootfs/usr/local/bin/elite-session-probe" 'craft-audit windows'
file_has "audit: o juiz de casa conta as janelas do snapshot de boas-vindas" "crates/craft-tools/src/audit.rs" 'pub fn conta_janelas'
file_has "probe: o contador de era craft-toplevel NÃO volta (o fio vivo é o bus)" "elite/airootfs/usr/local/bin/elite-session-probe" 'tp_count=0'

# ══ 1.0-105 — A FORMA DO FOOT (-T COM ESPAÇO), A DOCK SEM ANEL ROXO E O
#    FULLSCREEN DO COMPOSITOR EM PRIMEIRA CLASSE ══
# o seletor da casa fala a forma do foot (-T "título" COM ESPAÇO — o
# --title=VALOR colado morre nos wrappers da casa):
file_has "pick: o parser do seletor veste a forma do foot (-T título)" "$AIROOTFS/usr/local/bin/craft-pick" '--title|-T)'
file_has "pick: o parser da forma longa de sempre segue viva (--title=)" "$AIROOTFS/usr/local/bin/craft-pick" '--title=*) TITULO="${_ck_a#--title=}"'
# E106/2 — o título do foot fica nas janelas de TERMINAL do menu (update/
# clean seguem no foot — os painéis nativos vestem o -T do craft-pick)
file_has "menu: as janelas de terminal do menu nascem com TÍTULO (foot -T — agora com aspas duplas dentro do sh -c)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'foot -T &quot;Atualizar o sistema&quot; -e craft-update'
# a dock JAMAIS rouba o foco de teclado (o primeiro clique abre o app —
# não acorda a dock) e o anel roxo de foco morre no CSS:
file_has "dock: o teclado NUNCA é da dock (KeyboardMode::None — 1.0-105)" "crates/craft-dock-rs/src/ui.rs" 'KeyboardMode::None'
# 1.0-109 — A CONEXÃO PERSISTENTE ÚNICA (a evidência do dump 1.0-108:
# bus.cliente 3..7 — um ToplevelClient NOVO por clique, cada round-trip
# de até 1s BLOQUEANDO a main thread do GTK; a diretriz: uma única
# conexão persistente, zero IPC bloqueante no clique):
file_has "dock: o fio persistente nasce no bus (a thread de fundo entrega o Arc à UI)" "crates/craft-dock-rs/src/ui.rs" 'Bus(std::sync::Arc<elite_core::bus::BusClient>)'
file_has "dock: os VERBOS viajam pelo fio persistente (fire-and-forget — nunca round-trip)" "crates/craft-dock-rs/src/ui.rs" 'fn pede_verbo'
file_has "dock: o eco do verbo chega pelo MESMO fio (o Ack nomeado no papel)" "crates/craft-dock-rs/src/ui.rs" 'Msg::Ack { ok }'
file_has "dock: o snapshot do clique é o PUSH (o round-trip de LIST de era morre)" "crates/craft-dock-rs/src/ui.rs" 'A PROVA NO CLIQUE É O PUSH'
file_has "dock: o Estado guarda o fio único (bus: Option<Arc<BusClient>>)" "crates/craft-dock-rs/src/ui.rs" 'bus: Option<std::sync::Arc<elite_core::bus::BusClient>>'
file_hasnt "dock: o ToplevelClient por clique MORREU (o réu do bus.cliente 3..7)" "crates/craft-dock-rs/src/sock.rs" 'pub struct ToplevelClient'
file_hasnt "dock: NENHUM with_client abre fio no clique" "crates/craft-dock-rs/src/ui.rs" 'fn with_client'

file_has "css: o ANEL ROXO de foco da dock morre (outline/box-shadow none)" "crates/elite-core/assets/theme.css" '#dockbox button:focus-visible'
# o servidor/cliente do terminal nunca poluem os ícones abertos:
file_has "dock: o foot-server/footclient na DENYLIST (a ponte não é app)" "crates/craft-dock-rs/src/icons.rs" '"foot-server"'
# o fullscreen DO COMPOSITOR é de primeira classe (os jogos
# Proton/XWayland com ignoreConfigureRequest pedem o atalho real):
file_has "rc.xml: o W-f é o ToggleFullscreen DO COMPOSITOR (1.0-105)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" '<keybind key="W-f">'
file_has "rc.xml F16.2: o F11 é a tecla UNIVERSAL de tela cheia (herda o posto do A-F11/A-Return de era)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" '<keybind key="F11">'
file_has "rc.xml F16.2: o Thunar veste o W-e (o combo de UM modificador — o C-A-f de era saiu)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" '<keybind key="W-e">'
file_has "rc.xml F16.2: o editor veste o C-A-e (gnome-text-editor)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" '<keybind key="C-A-e">'
file_has "rc.xml F16.2: o mixer veste o C-A-m (pwvucontrol — o W-a é da gaveta agora)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" '<keybind key="C-A-m">'
file_has "rc.xml F16.2: a gaveta veste o W-a (o W-d/Super_L de era saiu)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" '<keybind key="W-a">'
file_has "rc.xml F16.2: o W-Up é ToggleMaximize (o par de UM modificador com o W-m)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" '<keybind key="W-Up">'
file_has "rc.xml F16.2: o Print/S-Print NATIVO de captura (região/tela inteira)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" '<keybind key="Print">'
file_hasnt "rc.xml F16.2: o bind isolado Super_L não volta (todo toque solto na tecla Windows nascia gaveta)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" 'key="Super_L"'
file_hasnt "rc.xml F16.2: os aliases duplicados não voltam (um verbo, uma porta)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" 'key="A-Return"'
# o resolvedor de ícones vestem o Hydra de ~/.config/hydra e o cache
# unificado ~/.cache/elite/icons (a extração PE serve para sempre):
file_has "dock: o resolvedor busca os ícones no ~/.config/hydra do dono" "crates/craft-dock-rs/src/icons.rs" '".config/hydra"'
file_has "dock: o cache dos ícones de .exe veste o caminho da dose (~/.cache/elite/icons)" "crates/craft-dock-rs/src/main.rs" 'fn exeicon_cache_lookup'

# ══ E106/3 — O ÍNDICE NÃO ROUBA A IDENTIDADE DO DONO E O SEM-NOME FIXA ══
# o .desktop AUXILIAR (o bulk-rename que carrega o MESMO StartupWMClass,
# os *-settings, a família exo-*) nunca fica com a chave do app de
# verdade — thunar.desktop vence para WMClass Thunar:
file_has "dock: o índice ignora o .desktop AUXILIAR (o bulk-rename não rouba o WMClass)" "crates/craft-dock-rs/src/icons.rs" 'pub fn desktop_eh_auxiliar'
# o OCULTO (NoDisplay do foot-server da casa, que ordena ANTES no
# /usr/local) nunca rouba a chave do VISÍVEL (a chave "foot" é do
# foot.desktop do terminal — nunca do daemon):
file_has "dock: o OCULTO nunca rouba a chave do VISÍVEL (foot → foot.desktop)" "crates/craft-dock-rs/src/icons.rs" 'oculto(&entries[j]) && !oculto(e)'
# o SEM-NOME fixa gerando .desktop LOCAL no ~/.local do dono (Elite
# nunca escreve no sistema) e o desafixar apaga SÓ o que a casa gerou:
file_has "dock: o raw FIXA gerando .desktop local (elite-<chave>.desktop)" "crates/craft-dock-rs/src/ui.rs" 'fn fixa_raw'
file_has "dock: o corpo do .desktop do sem-nome é puro e testado (Name/Exec/WMClass)" "crates/craft-dock-rs/src/icons.rs" 'pub fn desktop_do_raw'
file_has "dock: o desafixar do raw apaga SÓ o .desktop gerado pela casa" "crates/craft-dock-rs/src/ui.rs" 'fn remove_desktop_gerado'
file_has "dock: a prova de origem do sem-nome é o mesmo Exec da fixação (argv0 → AppImage)" "crates/craft-dock-rs/src/procapp.rs" 'pub fn raw_exec_provavel'
file_has "dock: a re-indexação na hora (o pin do .desktop novo nasce resolve)" "crates/craft-dock-rs/src/ui.rs" 'fn reindexa_desktops'
# o log de arranque fala o fio REAL (bus.sock com BusClient persistente
# — o toplevel.sock de era é história narrada, nunca presente mentido):

# ══ E150 — A ONDA FINAL 1/2 (base 1.0-98): RELOGIN LIMPO, BOOT FRIO DOS
# HZ, SDDM/GRUB REAIS, DUMP SISTÊMICO, GAVETA E PALCO, PAUSAS E 126 ══
# O RELOGIN LIMPO (o SIGHUP da sessão velha + a colheita do órfão + a
# espera do compositor + a re-aplicação do monitor no boot frio):
file_has "relogin: o SIGHUP veste a saída limpa (o flock não fica retido)" "crates/elite-daemon/src/main.rs" 'libc::signal(libc::SIGHUP'
file_has "relogin: a colheita do irmão órfão (o lock traz o PID do dono)" "crates/elite-daemon/src/supervise.rs" 'pub fn colhe_relogin'
file_has "relogin: o pid da vaga gravado no lock (a identidade do dono)" "crates/elite-daemon/src/supervise.rs" 'std::process::id()'
file_has "relogin: a sessão espera o WAYLAND_DISPLAY registrar (teto 10s)" "crates/elite-daemon/src/main.rs" 'fn espera_wayland'
file_has "relogin: o fóssil de crash varrido antes do liga_bus" "crates/elite-daemon/src/supervise.rs" 'display-'
# o vídeo pós-suspensão e o idle que renasce no despertar:
file_has "resume: o wlopm --on religa as saídas no despertar" "crates/elite-daemon/src/main.rs" 'wlopm'
file_has "resume: o idle renasce no PrepareForSleep(false)/Unlock" "crates/elite-daemon/src/wayland.rs" 'pub fn reseta_idle'
# ══ E106/5a — O S3 DEEP, OS GATILHOS ESPÚRIOS E A RECUPERAÇÃO DE VÍDEO ══
# o deep hardware-aware nos TRÊS caminhos da casa (install-stage, tune e
# a dose do post-upgrade — o mesmo juízo: /sys/power/mem_sleep com deep):
file_has "grub: o S3 deep hardware-aware no install-stage (o único sono do rig sem LPS0)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'mem_sleep_default=deep'
file_has "grub: o S3 deep hardware-aware no tune (deep no /sys/power/mem_sleep)" "$AIROOTFS/usr/local/bin/elite-tune" 'mem_sleep_default=deep'
file_has "grub: o S3 deep chega ao rig na dose (post-upgrade _ensure_token)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'mem_sleep_default=deep'
# a varredura dos gatilhos: A LEI PURA 1.0-108 (ler a tabela DIRETAMENTE
# e alternar TODO *enabled FORA da allowlist — GP12/GP13/SWUS/SWDS/XHC*/
# PTXH e qualquer nome novo; a lista FIXA de família de era morreu com
# os fora-da-lista acordados; o PS2K ausente do hardware é pulo, nunca
# erro — a MESMA allowlist universal do craft-wake-guard e do doctor):
file_has "acpi: a allowlist universal é a MÃO do dono (PWRB/SLPB/PBTN/PS2K/LID)" "$AIROOTFS/usr/local/bin/elite-acpi-wakeup" 'MANTEM="PWRB SLPB PBTN PS2K LID"'
file_hasnt "acpi: a fila FIXA de família de era não volta (a lei PURA cobre TODO nome novo)" "$AIROOTFS/usr/local/bin/elite-acpi-wakeup" 'GPP0 GPP8 XHC0 XHC1 XHCI PTXH'
file_has "acpi: o TOGGLE só escreve quem está fora da lei (idempotente por desenho)" "$AIROOTFS/usr/local/bin/elite-acpi-wakeup" 'printf '
file_has "wake-guard: a MESMA allowlist universal (uma lei só na casa)" "$AIROOTFS/usr/local/bin/craft-wake-guard" 'MANTEM_ALLOW="PWRB SLPB PBTN PS2K LID"'
file_has "wake-guard: a lei PURA na tabela (todo *enabled fora da allowlist dorme)" "$AIROOTFS/usr/local/bin/craft-wake-guard" 'fora da mão do dono'
file_has "acpi: a unit nasce DEPOIS do wake-guard (a política do teclado vence)" "$AIROOTFS/etc/systemd/system/elite-acpi-wakeup.service" 'After=elite-wake-guard.service'
file_exists "acpi: o wants do multi-user liga a varredura no primeiro boot" "$AIROOTFS/etc/systemd/system/multi-user.target.wants/elite-acpi-wakeup.service"
file_has "acpi: a varredura habilitada na dose (enable idempotente do post-upgrade)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'elite-acpi-wakeup.service'
# o sono NO TEMPO CONFIGURADO (o relógio rearma com o QUE FALTA):
file_has "idle: o relógio rearma com o QUE FALTA (o sono aos SUSPEND_MIN de ociosidade)" "crates/elite-daemon/src/idle.rs" 'pub fn faltam_ms'
file_has "idle: o tipo-2 (o sono) armado com o resto do relógio" "crates/elite-daemon/src/wayland.rs" 'faltam_ms(conf.suspend_min, conf.lock_min)'
file_hasnt "idle E194-b: o APAGAR separado MORREU COM O CORTE DPMS (o lock é VISÍVEL — nenhuma arma nasce com o udata 1)" "crates/elite-daemon/src/wayland.rs" 'faltam_ms(conf.off_min, conf.lock_min)'
file_has "vigil: o olho do journal cobre o InhibitDelayMaxSec da casa (8 sondagens)" "$AIROOTFS/usr/local/bin/craft-vigil" '_esp" -le 8'
file_hasnt "vigil: o verbo MORTO craft-idle screenon não volta (caía no cycle dos presets)" "$AIROOTFS/usr/local/bin/craft-vigil" 'craft-idle screenon'
# a recuperação de vídeo DINÂMICA (o DP sem sinal do pós-resume/pós-unlock):
file_has "display: o recover é verbo da casa (a rede do DP sem sinal)" "$AIROOTFS/usr/local/bin/craft-display" '    recover) do_recover; exit 0 ;;'
file_has "display: a varredura DAS saídas é DINÂMICA (nada hardcoded — DP-*/HDMI-*/eDP-*)" "$AIROOTFS/usr/local/bin/craft-display" 'todas_saidas()'
file_has "display: o modo do recover vem do displays.conf persistido" "$AIROOTFS/usr/local/bin/craft-display" 'modo_do_conf()'
file_has "display: o guard de 10s do recover (um dono por veredito entre as redes)" "$AIROOTFS/usr/local/bin/craft-display" 'display-recover-guard'
file_has "display: o ciclo do recover veste o MODO DEPOIS do --on (v160 — a chamada atômica de era morreu)" "$AIROOTFS/usr/local/bin/craft-display" 'off→1s→on→0.3s→mode'
file_has "lock: o pós-unlock dispara o recover (a rede da imagem na porta da senha)" "$AIROOTFS/usr/local/bin/craft-lock" 'craft-display recover'
file_has "vigil: a volta do sono dispara o recover (a rede de imagem)" "$AIROOTFS/usr/local/bin/craft-vigil" 'craft-display recover'
file_has "hook: o resume-display dispara o recover por usuário (com o modo salvo)" "elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-display" 'craft-display recover'
file_has "daemon: o despertar dispara o recover (PrepareForSleep(false)/Unlock — 1.0-110: BLOQUEANTE antes do apply)" "crates/elite-daemon/src/main.rs" '.arg("recover")'
# o áudio pós-resume sem o fone BT (o HDMI do monitor nunca fica mudo):
file_has "audio: o juízo do resume é PURO (o BT morto no sono não deixa o HDMI)" "crates/elite-daemon/src/audio.rs" 'pub fn julga_resume'
file_has "audio: o auto_null preso NÃO reafirma o HDMI do monitor (a lei E140)" "crates/elite-daemon/src/audio.rs" 'pub fn julga_autonull'
# a vigília armada DE VERDADE (o notifier atravessa o spawn):
file_has "idle: o notifier atravessa o spawn (a vigília nasce armada)" "crates/elite-daemon/src/wayland.rs" 'IDLE_CTL'
file_has "idle: o APAGAR é tempo próprio (a fábrica 5/10 no daemon)" "crates/elite-daemon/src/idle.rs" 'off_min'
# o wallpaper é vaga da sessão (UM lançador — a lei E137):
file_has "wallpaper: o swaybg é vaga supervisionada da sessão" "crates/elite-daemon/src/supervise.rs" 'swaybg -m fill'
file_hasnt "autostart: NENHUM spawn/comentário de era (o waybar morreu)" "elite/airootfs/etc/skel/.config/labwc/autostart" 'waybar'
file_hasnt "autostart: o craft-bars de era não volta nem em comentário" "elite/airootfs/etc/skel/.config/labwc/autostart" 'craft-bars'

# ══ 1.0-102 — O CICLO DE VIDA DO RELOGIN (audit 102 + dump 094140) ══
# o Broken pipe do fio Wayland não pode mais deixar o dono vivo no lock:
file_has "daemon: o fim_da_sessao desce a casa no EPIPE/EOF do compositor" "crates/elite-daemon/src/main.rs" 'fn fim_da_sessao'
file_has "daemon: o fio Wayland chama o fim da sessão no erro do dispatch" "crates/elite-daemon/src/wayland.rs" 'fim_da_sessao'
# o julgamento do órfão pela IDENTIDADE da sessão (o wayland-0 de mesmo
# nome não mente mais):
file_has "daemon: o relogin julga o órfão pela identidade (XDG_SESSION_ID)" "crates/elite-daemon/src/supervise.rs" 'julga_orfao_relogin'
file_has "daemon C6: o lock do órfão teimoso é recusa nomeada (lock em uso NUNCA é deslinkado)" "crates/elite-daemon/src/supervise.rs" 'recusa nomeada (lock em uso nunca é deslinkado; C6)'
file_hasnt "daemon C6: o unlink do lock de sessão não volta (a corrida de dois daemons em inodes distintos morreu)" "crates/elite-daemon/src/supervise.rs" 'remove_file(&lock)'
# 1.0-104 — O PROBE LÊ O LOCK VIVO (o SUPERVISOR_LOCK reflete o
# session.lock do elite-daemon — o bars.lock fóssil nunca mais mente):
file_has "probe: o SUPERVISOR_LOCK julga pelo session.lock do elite-daemon" "elite/airootfs/usr/local/bin/elite-session-probe" 'elite/session.lock'
# o heal ganha o juízo do FÓSSIL DE SPAWN (o corpo congelado de dose
# antiga com residente de era nascendo é reconstruído do mestre):
# a DOCK ATÔMICA (a duplicação transitória do pin morre no mesmo ciclo):
file_has "dock: a reconciliação do rebuild_pins (pin · dinâmico · indicador no MESMO ciclo)" "crates/craft-dock-rs/src/ui.rs" 'fn rebuild_pins'
file_has "dock: os dinâmicos resolvem pelos app_ids das JANELAS (a régua unificada)" "crates/craft-dock-rs/src/ui.rs" 'fn sync_dynamic'
# a gaveta desce com o palco (o overlay nunca fica por cima da casa):
file_has "gaveta: o daemon desce o nwg-drawer quando outra janela ganha foco" "crates/elite-daemon/src/wayland.rs" 'gaveta_desce'
file_has "gaveta: o sinal do daemon colhe o drawer do uid" "crates/elite-daemon/src/main.rs" 'pub(crate) fn gaveta_desce'
# o seletor nunca vira zumbi (~24 MB): perdeu o foco = exit imediato
file_has "pick: o TERM do assassino desce ao filho do seletor (zero zumbi pendurado — a escola do is-active do pick de era)" "$AIROOTFS/usr/local/bin/craft-pick" '_ck_repasse'
file_has "pick F35: cada pedido é UM processo sobre a MESMA janela do seletor universal (o --pauta no --prompt do título)" "$AIROOTFS/usr/local/bin/craft-pick" '"$CHOOSER" --pauta --prompt "$TITULO"'
# 1.0-108 — A EVIDÊNCIA DO RIG 1.0-107.3: `craft-pick -T "Teste"` morreu
# com "opção -T desconhecida" no binário de ERA e deixou 22 processos
# presos (~530 MB) — o parser agora aceita as QUATRO formas e a flag
# inválida é exit 2 ANTES do GTK (zero processo vivo), e o FALSE do
# primeiro frame do labwc (o GTK4 dispara is-active=false antes de
# ativar a janela) não mata mais o menu dos chamadores:
file_has "pick: as QUATRO formas do título (-T T · -TT · --title T · --title=T — o parser da casa, a interface CLI inteira)" "$AIROOTFS/usr/local/bin/craft-pick" '--title=*) TITULO="${_ck_a#--title=}"'
file_has "pick: a flag inválida é ERRO NOMEADO (nunca item fantasma do zumbi)" "$AIROOTFS/usr/local/bin/craft-pick" 'craft-pick: opção desconhecida: %s'
file_has "pick: o exit 2 fecha a porta ANTES de qualquer janela (o juiz antes do seletor — o uso errado nunca veste)" "$AIROOTFS/usr/local/bin/craft-pick" 'uso 2'
file_has "pick F35: a lista VAZIA é o silêncio honesto (exit 0 sem janela — nada a escolher nunca foi erro)" "$AIROOTFS/usr/local/bin/craft-pick" '[ "${#ITENS[@]}" -gt 0 ] || exit 0'
file_has "pick F35: o verbo de ajuda vale em QUALQUER posição (o pede_ajuda da família — o -h é seguro até colado no título)" "$AIROOTFS/usr/local/bin/craft-pick" 'case "$_ck_a" in -h|--help|uso) uso 0 ;; esac'
# 1.0-109 — A EVIDÊNCIA DO DUMP 1.0-108: 24 craft-pick presos em
# background e NENHUM menu na tela do labwc (o GtkApplicationWindow
# comum não recebe sobreposição nem foco) — o pick veste A CAMADA (a
# diretriz, palavra por palavra) e a instância única veste o toggle:
file_has "pick: a janela veste o gtk4-layer-shell (a cura dos 24 pick invisíveis)" "crates/craft-tools/src/lib.rs" 'init_layer_shell'
file_has "pick: a camada é a de SOBREPOSIÇÃO (acima de qualquer janela — a gramática do calendário)" "crates/craft-tools/src/lib.rs" 'Layer::Overlay'
file_hasnt "pick E194-b: o Exclusive dos seletores MORREU (o clique fora é invisível para o Exclusive — o OnDemand devolve o teclado no primeiro clique)" "crates/craft-tools/src/lib.rs" 'KeyboardMode::Exclusive'
file_has "pick: o namespace da camada é o da casa" "crates/craft-tools/src/lib.rs" 'set_namespace(Some(namespace))'
file_has "pick F35: a camada de sobreposição é a do craft-portal-chooser (a MESMA #portalwin — um dono pela janela)" "crates/craft-portal-chooser/src/ui.rs" 'win.set_namespace(Some("craft-portal-chooser"))'
file_has "pick: o gtk4-layer-shell é dependência da gui (o par provado da bar/dock)" "crates/craft-tools/Cargo.toml" 'gtk4-layer-shell'
file_has "pick: o pidfile da instância única mora no XDG_RUNTIME_DIR/elite (a diretriz)" "$AIROOTFS/usr/local/bin/craft-pick" 'elite/craft-pick.pid'
file_has "pick: o MESMO título vivo é toggle (fecha o velho e sai limpo)" "$AIROOTFS/usr/local/bin/craft-pick" 'if [ "$_ck_titulo_velho" = "$TITULO" ]; then'
file_has "pick: OUTRO menu vivo é substituição na hora (o velho cai e o novo veste)" "$AIROOTFS/usr/local/bin/craft-pick" 'mata_o_pick_velho "$_ck_pidfile"'
file_has "pick: a saída única colhe o pidfile do dono (nenhum invisível captura ponteiro)" "$AIROOTFS/usr/local/bin/craft-pick" 'sai() { # sai <código>'
# 1.0-109 — OS ARGUMENTOS SÃO DA CASA, NÃO DO GLIB (a descoberta da
# prova executiva local: o app.run() de era passava o argv inteiro ao
# g_application_run e o parser do GLib RECUSAVA o '-T' ("Unknown
# option -T" — o menu morria na porta do GTK); o parser da casa já
# consumiu tudo — ao GLib sobra SOMENTE a palavra do processo):
file_has "pick F35: o argv é da CASA (o parser consome tudo — ao seletor chegam só a stdin e o --prompt)" "$AIROOTFS/usr/local/bin/craft-pick" '"${ITENS[@]}" | "$CHOOSER" --pauta'
file_has "pick F35: a largura da janela é do wrapper (a costura CRAFT_PICK_WIDTH do rig de papel)" "$AIROOTFS/usr/local/bin/craft-pick" 'LARGURA="${CRAFT_PICK_WIDTH:-560}"'
# o ESC sai LIMPO (exit 0 — a diretriz da instância única): os
# chamadores julgam pelo CONTEÚDO (vazio = cancelado benigno)
file_has "rollback: a descrição vazia é cancelamento benigno (o juízo é o conteúdo)" "$AIROOTFS/usr/local/bin/craft-rollback" 'descrição vazia/cancelada'
file_has "game: a escolha vazia é o cancelamento benigno (nenhum despacho corre)" "$AIROOTFS/usr/local/bin/craft-game" 'fechado sem escolha'
# as flags reais do craft-pick --help (a cura do 'Opção --title=... desconhecida'
# — 1.0-105: a forma do foot -T com espaço é a bandeira da casa):
file_has "pick: o craft-game sonda o --help antes do -T (idem)" "$AIROOTFS/usr/local/bin/craft-game" 'craft-pick --help'
file_has "idle v170.4: o menu SEM buscador (o craft-pick morreu nos menus rápidos — a ordem do dono)" "$AIROOTFS/usr/local/bin/craft-idle" 'CRAFT_IDLE_POPOVER'
# E106/2 — o pick calado no stderr (os avisos de portal do GTK não mancham
# a sessão nativa; o contrato 0/1 do exit code segue INTACTO — o juiz é
# o rc, nunca o eco)
file_has "game: o pick do jogo desce calado no stderr (contrato 0/1 intacto)" "$AIROOTFS/usr/local/bin/craft-game" 'craft-pick -T "$1" 2>/dev/null'
file_has "idle v170.4: a queda honesta do sem-seletor veste o cycle (a função nunca morre — a porta CLI)" "$AIROOTFS/usr/local/bin/craft-idle" 'exec "$0" cycle'
# E106/2 — o DND morreu por ordem do dono: o corpo do jogo NÃO toca na
# central de notificações (o 'manual: ON/OFF' do papel vem ANTES do fio
# do pill roxo — o estado nunca fica devendo a porta estranha nenhuma)
file_hasnt "game: o swaync-client MORREU do corpo do jogo (o DND de era não volta)" "$AIROOTFS/usr/local/bin/craft-game" 'swaync-client'
file_hasnt "game: a lembrança do DND não volta nem em comentário" "$AIROOTFS/usr/local/bin/craft-game" 'game-dnd-antes'
file_has "game: o estado manual assinado ANTES do fio do pill (bus_notifica depois do glog)" "$AIROOTFS/usr/local/bin/craft-game" 'glog "manual: ON'
# E106/2 — a lista do seletor veste a pele escura de verdade: o botão do
# item ganha hover/ativo escuros e o nó REAL do GtkListBox veste as
# linhas (o listview de era casava com NADA — o fundo claro do tema
# externo era o réu da lista branca do rig)
file_has "css: o item do seletor veste o hover escuro (R3 no botão da lista)" "crates/elite-core/assets/theme.css" '#pickwin button:hover'
file_has "css: a lista do seletor veste o nó real do ListBox (o listview de era casava com nada)" "crates/elite-core/assets/theme.css" '#pickwin list row:hover'
# as pausas do foot -e (o terminal do menu não some com o veredito):
file_has "terminal: o craft-help pausa no Enter (o mapa não some)" "crates/craft-tools/src/bin/craft-help.rs" 'Pressione Enter para fechar'
file_has "terminal: o craft-update pausa no Enter (o veredito não some)" "crates/craft-tools/src/bin/craft-update.rs" 'Pressione Enter para fechar'
# o cancelamento do pkexec é silêncio (o 126 não é erro):
# E192 T1 — o lançador único é o craft-root-gui (o elite-gparted vira ponte
# fina; o contrato da gramática do rc mora no mecanismo único)
file_has "pkexec: o rc 126 (senha cancelada) sai calado (o toast de era morreu)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'ne 126'
file_has "pkexec: o elite-gparted é a PONTE FINA do lançador único (E192 — um mecanismo só)" "$AIROOTFS/usr/local/bin/elite-gparted" 'exec /usr/local/bin/craft-root-gui gparted'
# o greeter REAL no rig (cmp manda, sem trava de SHA único) + o cursor:
file_has "greeter: o juízo é POR CONTEÚDO (cmp — o SHA único morreu)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'cmp -s "$_GREET_SRC" "$_GREET_DST"'
file_has "greeter: o kde_settings.conf do Bibata viaja no pacote" "$BS" '/usr/local/share/elite/sddm/kde_settings.conf'
file_has "greeter: a dose entrega o cursor no /etc/sddm.conf.d (preservando o papel do dono)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/etc/sddm.conf.d/kde_settings.conf'
# O TEMA GRUB → v162: O BOOT LIMPO (a ordem do dono sobre a evidência do
# dump-profundo-v161: o tema 9-slice archcraft-elite SAI do repo, do
# pacote e do chão; o TEMA ORIGINAL do pacote archcraft-grub-theme volta
# quando o pacote o entrega — ressincronizado quando o diretório foi
# removido — e o GRUB PADRÃO LIMPO E LEGÍVEL veste no resto; a saga F4
# → F5 → F28-c → F31 → v153 TERMINA no boot sem imposição):
if [ -d "grub-theme" ]; then
    t_fail "grub v162: o diretório do tema 9-slice MORREU do repo (a ordem do dono — o archcraft-elite não viaja mais)" "grub-theme/ ainda vive na árvore"
else
    t_ok "grub v162: o diretório do tema 9-slice MORREU do repo (o archcraft-elite sai do repo, do pacote e do chão)"
fi
file_hasnt "grub v162: o pacote NÃO embarca mais o tema (o molde grubtheme_install morreu)" "$BS" 'MOLDE[grubtheme_install]'
file_hasnt "grub v162: o staging NÃO copia mais o tema do repo (o /work/grub-theme é história)" "$BS" '/work/grub-theme/archcraft-elite'
file_has "grub v156: o depends veste o gravador da casa SEM o tema de fábrica e SEM o cliphist (o archcraft-grub-theme aposentou; o historiador de clipboard aposentou com o W-v)" "$BS" 'inotify-tools rtkit wl-clipboard power-profiles-daemon)'
file_absent "grub F28: o tema CUSTOMIZADO de ERA da Elite MORREU da árvore (o castelo themes/elite é fóssil)" "elite/airootfs/usr/share/grub/themes/elite/theme.txt"
file_hasnt "grub F28: o pacote NÃO carrega o theme.txt de era da Elite (o molde grub_install morreu)" "$BS" 'files/usr/share/grub/themes/elite'
file_has "grub: o GRUB_DISTRIBUTOR da casa (os títulos batizados)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'GRUB_DISTRIBUTOR="Archcraft ELITE"'
file_has "grub F28-c: a dose CEIFA o castelo do tema Elite DE ERA dos rigs (os DOIS endereços — o fóssil é da casa agora)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for _grub_castelo in /boot/grub/themes/elite /usr/share/grub/themes/elite'
file_has "grub v162: O RESTAURADOR nasce na casa (a ceifa do 9-slice, o ORIGINAL do pacote, a linha comentada — UM binário, o trajeto inteiro)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'verbo_restaura()'
file_has "grub v162: o verbo --list enumera o guarda-roupa do /boot (o vestido marcado)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'verbo_list()'
file_has "grub v162: o verbo --check pericia o estado (original, 9-slice, linha)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'verbo_check()'
file_has "grub v162: o verbo --set veste a mão do dono (tema validado antes do papel)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'if [ -n "${2:-}" ]; then verbo_set "$2"; fi'
file_has "grub v162: o restaurador honra a lei E130 (o grub.cfg SÓ quando mudou)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'grub-mkconfig -o /boot/grub/grub.cfg'
file_has "grub v162: o restaurador CEIFA o 9-slice dos DOIS endereços (o /boot e o /usr/share de era)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'for _r_castelo in "$BOOT_THEMES/archcraft-elite" "$SHARE_THEMES/archcraft-elite"'
file_has "grub v162: o restaurador LÊ os arquivos do PACOTE (o pacman -Ql nomeia o theme.txt original do criador)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'pacman -Ql "$PACOTE_TEMA"'
file_has "grub v163: o restaurador (RE)INSTALA quando o theme.txt do criador está ausente (o pacman -S --noconfirm veste o pacote fora do chão E o instalado com diretório perdido)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'pacman -S --noconfirm "$PACOTE_TEMA"'
file_has "grub v163: o AUSENTE do /usr/share é a ORDEM de reinstalação (a evidência do dump-profundo-v162 §4 — sem portão pacman -Qq)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'if [ ! -f "$SHARE_THEMES/archcraft/theme.txt" ]; then'
file_has "grub v163: o /usr/share SINCRONIZA para /boot/grub/themes/archcraft (o prefixo que o GRUB lê de verdade)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'restaurador v163: /usr/share/grub/themes/archcraft SINCRONIZADO'
file_has "grub v162: o restaurador APONTA o tema ORIGINAL do pacote (a linha GRUB_THEME veste o theme.txt do criador)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'veste_linha "$_r_tema"'
file_has "grub v162: o restaurador COMENTA a linha quando não há original (o GRUB padrão limpo e legível veste)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'comenta_linha()'
file_has "grub v162: o token GRUB_THEME segue na mão do restaurador (o caminho que o GRUB lê)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'GRUB_THEME'
file_has "grub v159: o GFXMODE é o AUTO DO GOP (a moda nativa do painel — os degraus rígidos de profundidade que derrubavam o menu para 1024x768 morrem)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'GRUB_GFXMODE="auto"'
file_hasnt "grub v159: NENHUM modo x32 na escada do GFXMODE (o sufixo de profundidade falha no UEFI GOP de firmware moderno)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'x32,'
file_hasnt "grub v159: o install-stage também NÃO carrega modo x32 (o auto veste desde a instalação)" "elite/airootfs/usr/local/bin/elite-install-stage" 'x32'
file_has "grub v162: a dose CONVOCA o restaurador (o trajeto inteiro na mão dele)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/usr/local/bin/elite-grub-theme'
file_has "grub v162: a dose NARRA a linha de era nas mãos do restaurador (o archcraft-elite/archcraft/elite de era é fóssil)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'themes/(archcraft-elite|archcraft|elite)/'
file_has "grub v162: a TRANSAÇÃO veste o restaurador no hook (o gatilho da dose — SEMPRE, idempotente)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'if [ -x /usr/local/bin/elite-grub-theme ]; then'
file_has "grub v162: o STAGE ceifa o castelo 9-slice do ALVO (o boot do disco novo nasce limpo)" "$AIROOTFS/usr/local/bin/elite-install-stage" '"${ROOT}/boot/grub/themes/archcraft-elite" "${ROOT}/usr/share/grub/themes/archcraft-elite"'
file_has "grub v162: o STAGE comenta a linha de era e veste o ORIGINAL quando o pacote vive no alvo" "$AIROOTFS/usr/local/bin/elite-install-stage" 'GRUB_THEME do alvo aponta o TEMA ORIGINAL'
file_hasnt "grub v162: o STAGE NÃO copia mais o 9-slice pro /boot do alvo (a imposição morreu)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'cp -a "${ROOT}/usr/share/grub/themes/archcraft-elite"'
file_hasnt "grub v162: o STAGE NÃO gera mais fonte no chão do alvo (o grub-mkfont de era saiu com o tema)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'grub-mkfont'
file_has "grub: o REBUILD automático quando o GRUB vive (a lei E130 de sempre — o menu restaurado vale no próximo boot)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'grub-mkconfig -o /boot/grub/grub.cfg'
file_hasnt "grub F5: o tune NÃO toca no tema (os tokens de kernel seguem de sempre)" "$AIROOTFS/usr/local/bin/elite-tune" 'GRUB_THEME'
# O DUMP SISTÊMICO (a ordem do dono: todos os subsistemas no papel curto):
file_has "dump: o consumo GLOBAL (free -m parseado nos 6 campos)" "crates/craft-dump-rs/src/lib.rs" 'pub fn parse_free_m'
file_has "dump: o zramctl vivo no papel" "crates/craft-dump-rs/src/main.rs" 'zramctl'
file_has "dump: o top RSS ranqueado (rank_rss puro)" "crates/craft-dump-rs/src/lib.rs" 'pub fn rank_rss'
file_has "dump: o top RSS do sistema E da interface no papel" "crates/craft-dump-rs/src/main.rs" 'top RSS'
file_has "dump: timers e unidades failed do systemd" "crates/craft-dump-rs/src/main.rs" 'list-timers'
file_has "dump: o total de pacotes (instalados/explícitos/locais)" "crates/craft-dump-rs/src/main.rs" 'pacotes:'
file_has "dump: o veredito da persistência do monitor (displays.conf × wlr-randr)" "crates/craft-dump-rs/src/lib.rs" 'pub fn veredito_display'
file_has "dump: os sockets do XDG_RUNTIME_DIR com o tipo" "crates/craft-dump-rs/src/lib.rs" 'pub fn linhas_runtime_dir'
file_has "dump: a ENTRADA de áudio (default source) no papel" "crates/craft-dump-rs/src/lib.rs" 'pub fn pactl_default_source'
file_has "dump: os três tempos da vigília no papel" "crates/craft-dump-rs/src/lib.rs" 'pub fn idle_conf_tres'
file_has "dump: o wake-guard audita a política de despertar" "crates/craft-dump-rs/src/main.rs" 'craft-wake-guard'
file_has "dump: o veredito de XML no papel CURTO (não só no --full)" "crates/craft-dump-rs/src/main.rs" 'XML da sessão'
# as últimas falhas do journal com as unidades failed nomeadas:
file_has "dump: as unidades failed nomeadas antes do journal" "crates/craft-dump-rs/src/main.rs" '--failed'

# ══ E151 — A ONDA FINAL 2/2: A IDENTIDADE OBSIDIANA DA UI ══
# UMA superfície escura entre barra e dock (a ordem do dono), a barra
# 28px, Áudio e Microfone separados, foco de tema morto e calendário
# legível:
file_has "css: a barra veste a obsidiana #0d0d12 (a ilha do dono)" "crates/elite-core/assets/theme.css" 'rgba(13, 13, 18'
file_has "css: a dock veste a MESMA obsidiana da barra (1.0-104 — os tokens alinhados)" "crates/elite-core/assets/theme.css" 'background: @elite-bg;'
file_has "css: a borda interna de luz da dock (1px rgba(255,255,255,0.12) — ícones escuros não somem)" "crates/elite-core/assets/theme.css" 'rgba(255, 255, 255, 0.12)'
file_has "css: a borda sutil mauve rgba(203, 166, 247, 0.16)" "crates/elite-core/assets/theme.css" 'rgba(203, 166, 247, 0.16)'
# 1.0-109 §2.1 — o MenuButton morreu: o ⏻ é BOTÃO PURO e o cardápio é a janela de camada Overlay (o MenuCamada)
file_hasnt "css: o MenuButton de era não volta à folha (o ⏻ é botão puro)" "crates/elite-core/assets/theme.css" '#barbox menubutton'
file_hasnt "bar: o MenuButton de era morre no corpo (o cardápio é a janela de camada)" "crates/craft-bar-rs/src/ui.rs" 'gtk::MenuButton::new()'
file_hasnt "bar: o PopoverMenu de era morre no corpo (o card do calendário é a janela de camada)" "crates/craft-bar-rs/src/ui.rs" 'gtk::Popover'
file_has "bar: o card do calendário veste a janela Overlay (o MenuCamada da fundação)" "crates/craft-bar-rs/src/ui.rs" 'fn abre_calendario'
file_has "bar v174: o botão ⏻ abre o cartão unificado" "crates/craft-bar-rs/src/ui.rs" 'solta(&["craft-idle", "menu"]);'
file_hasnt "bar v174: a sessão não mantém um segundo menu próprio" "crates/craft-bar-rs/src/ui.rs" 'menu_power'
file_has "bar: o clique FORA fecha os menus SEM engolir o clique (o gesto em CAPTURA na janela)" "crates/craft-bar-rs/src/ui.rs" 'set_propagation_phase(gtk::PropagationPhase::Capture)'
file_has "css: o calendário veste a MESMA pele na janela do menu (os seletores migraram do popover)" "crates/elite-core/assets/theme.css" '#menuwin calendar'
file_has "css: o cabeçalho do calendário veste o #f8fafc (mês e ano legíveis)" "crates/elite-core/assets/theme.css" 'calendar > header'
file_has "css: o relógio veste tabular-nums (os dígitos não dançam)" "crates/elite-core/assets/theme.css" 'font-variant-numeric: tabular-nums'
# ══ 1.0-107.3 — A AUDITORIA DE CSS MORTO (seletor a seletor: a E149
#    enterrou os popovers customizados e a folha seguiu vestindo fantasmas) ══
file_hasnt "css: os rótulos de popover da E147 mortos não voltam (nenhum label.title na folha)" "crates/elite-core/assets/theme.css" 'popover > contents label.title'
file_hasnt "css: os switches de popover mortos não voltam (o customizado morreu com a E149)" "crates/elite-core/assets/theme.css" 'popover > contents switch'
file_hasnt "css: o scale de popover morto não volta (o slider era da central de áudio)" "crates/elite-core/assets/theme.css" 'popover > contents scale'
file_hasnt "css: o headerbar do pick morto não volta (a janela é ApplicationWindow nua)" "crates/elite-core/assets/theme.css" '#pickwin headerbar'
file_hasnt "css: o button.destructive de era não volta (sem consumidor na árvore)" "crates/elite-core/assets/theme.css" 'button.destructive'
file_hasnt "swaync: a grade de botões morta não volta (o config veste title/dnd/notifications)" "elite/airootfs/etc/skel/.config/swaync/style.css" '.widget-buttons-grid'
file_has "bar: a faixa é 28px (a proporção obsidiana do dono)" "crates/craft-bar-rs/src/ui.rs" 'const ALTURA: i32 = 28'
file_has "bar: o microfone é ASSENTO PRÓPRIO (o fim do clique do meio escondido)" "crates/craft-bar-rs/src/ui.rs" 'set_widget_name("micbtn")'
file_has "bar: o ícone do mudo do MIC é o próprio do microfone" "crates/craft-bar-rs/src/state.rs" 'microphone-sensitivity-muted-symbolic'
file_has "bar: o foco do tema morre nos botões (focus_on_click false)" "crates/craft-bar-rs/src/ui.rs" 'set_focus_on_click(false)'
file_has "bar: a pálida do foco corre na árvore pronta (apaga_foco_da_barra)" "crates/craft-bar-rs/src/ui.rs" 'apaga_foco_da_barra'
# o relógio de era do painel morreu com a central (1.0-106): o clique
# abre o CALENDÁRIO NATIVO (a âncora mora no bloco 1.0-106 acima)
file_has "skel: a pele da barra é a MESTRA NO BINÁRIO (o override SOMA — 1.0-104)" "elite/airootfs/etc/skel/.config/elite/bar.css" 'SOMA POR BAIXO do cascade'
file_has "skel: a pele da dock é a MESTRA NO BINÁRIO (o override SOMA — 1.0-104)" "elite/airootfs/etc/skel/.config/elite/dock.css" 'SOMA POR BAIXO do cascade'
file_has "post-upgrade: a pele de fábrica 1.0-98 sai do home (a E151 veste embaixo)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'elite/bar.css:rgba(17, 17, 27, 0.96'
file_has "dock: o flush ÚNICO da superfície (todo evento comita no frame)" "crates/craft-dock-rs/src/ui.rs" 'fn flush_superficie'
file_has "dock: o dreno comita o flush em TODA rodada (flags não esperam outra ação)" "crates/craft-dock-rs/src/ui.rs" 'recalcula_superficie(st);'
file_hasnt "dock: o clique do MEIO não encerra (o Fechar mora no menu completo)" "crates/craft-dock-rs/src/ui.rs" '2 => on_middle'

# ══ E151-c — O DEBLOAT EXTREMO NA ÁRVORE (o greeter wayland, o polkit
# ÚNICO, o automount sem daemon e o motor da dose ágil) ══
file_exists "sddm F10: o drop-in wayland da casa existe no overlay com o nome que ordena a chave (10-)" "$AIROOTFS/etc/sddm.conf.d/10-elite-wayland.conf"
file_has "sddm: o DisplayServer é WAYLAND (o fim do Xorg ocioso)" "$AIROOTFS/etc/sddm.conf.d/10-elite-wayland.conf" 'DisplayServer=wayland'
file_has "sddm: o compositor do greeter é o LABWC (zero pacote novo)" "$AIROOTFS/etc/sddm.conf.d/10-elite-wayland.conf" 'CompositorCommand=labwc'
file_absent "sddm F10: o drop-in legado elite_wayland.conf não volta (dois donos da mesma chave é o SDDM lendo só um)" "$AIROOTFS/etc/sddm.conf.d/elite_wayland.conf"
file_has "post-upgrade: o drop-in wayland só desce com o labwc no disco (a rede anti-tela-preta)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/usr/bin/labwc'
# 1.0-108 — O AUTOMOUNT VOLTOU AO ARRANQUE LIMPO (a reversão da E151 pela
# diretriz do dono: o udiskie --automount --notify --no-tray é alicoe de
# frame 0; o par udev oneshot de era APOSENTOU — um dono por domínio, a
# colheita dos fósseis na dose com voz)
file_absent "automount: a regra udev 91 de era APOSENTOU (o udiskie é o dono)" "$AIROOTFS/usr/lib/udev/rules.d/91-elite-automount.rules"
file_absent "automount: a unit oneshot de era APOSENTOU" "$AIROOTFS/etc/systemd/system/elite-automount@.service"
file_absent "automount: o helper elite-automount de era APOSENTOU (nada de fóssil na árvore)" "$AIROOTFS/usr/local/bin/elite-automount"
file_has "post-upgrade: os fósseis do par udev de era COLHIDOS na dose (com voz)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'fóssil de era $_fossil_automount'
file_has "post-transaction F29: o debloat na whitelist 1.0-120 F1 com o trio ufw/gufw/file-roller junto do NM (a lista EXPLÍCITA com trava L-1 — o iwgtk FORA: porta do dono; o gerenciador de arquivos de era SAIU: é depends= de novo)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'brave-origin connman connman-gtk gufw ufw file-roller'
file_has "daemon: o udiskie segue FORA da fila do supervisor (o autostart é o dono)" "crates/elite-daemon/src/supervise.rs" 'RESIDENTES_DEFAULT'
file_hasnt "daemon: o residente udiskie não volta à fila (o arranque limpo é o dono)" "crates/elite-daemon/src/supervise.rs" '("udiskie",'
file_has "daemon: a mordaca do autostart duplicado do agente (Hidden=true por usuário)" "crates/elite-daemon/src/supervise.rs" 'entrega_mordaca_polkit'
file_has "skel: o supressor XDG do agente duplicado nasce na casa" "$AIROOTFS/etc/skel/.config/autostart/lxqt-policykit-agent.desktop" 'Hidden=true'
# 1.0-108 — O AGENTE POLKIT É DO ARRANQUE (a vaga do daemon morreu — o
# frame 0 não depende do motor; o daemon só entrega a mordaca)
file_hasnt "daemon: a VAGA policykit morreu (o agente é do autostart — o guard pgrep manda)" "crates/elite-daemon/src/supervise.rs" 'nome: "policykit".to_string()'
file_has "daemon: o swayosd veste o --style do $HOME (o COULD NOT FIND CSS FILE! morre)" "crates/elite-daemon/src/supervise.rs" 'swayosd-server --style'
file_has "daemon: o teto ignora a vaga ADOTADA (a cura do spin de 95,6% de CPU)" "crates/elite-daemon/src/supervise.rs" '|| v.adotada'
file_has "bus: o atendente lê por POLL, nunca timeout de leitura no meio do quadro" "crates/elite-core/src/bus.rs" 'poll(pfd.as_mut_ptr(), 1, 500)'
file_has "bus: o fio envenenado morre LIMPO (shutdown no erro de escrita)" "crates/elite-core/src/bus.rs" 'w.shutdown(std::net::Shutdown::Both)'
file_has "daemon: o fd morto sai do poll e do chão (POLLERR/POLLHUP/POLLNVAL)" "crates/elite-daemon/src/main.rs" 'POLLERR | libc::POLLHUP | libc::POLLNVAL'
# 1.0-109 — O DOCTOR HONESTO PARA O DESKTOP AM4 (a evidência do dump: o
# falso positivo em `wakeup` — o botão físico de ligar é ACPI Fixed
# Hardware e o /proc/acpi/wakeup fica SEM *enabled com os espúrios
# desligados) e o AMBIENTE pela canônica da diretriz (systemctl
# primeiro, propriedade D-Bus de queda):
file_has "doctor: o ambiente valida via systemctl --user show-environment (a canônica da diretriz)" "crates/elite-daemon/src/doctor.rs" '"--user", "show-environment"'
file_has "doctor: a PROPRIEDADE Environment do D-Bus é a QUEDA (não mais a frente)" "crates/elite-daemon/src/doctor.rs" 'or_else(|_| ambiente_do_dbus(c))'
file_has "doctor: a saúde do despertar aceita o botão do KERNEL (o ACPI Fixed Hardware do AM4)" "crates/elite-daemon/src/doctor.rs" 'pub fn wakeup_saudavel'
file_has "doctor: o driver do botão mora em /sys/bus/acpi/drivers/button (o caminho do kernel)" "crates/elite-daemon/src/doctor.rs" '"/sys/bus/acpi/drivers/button"'
file_has "doctor: o botão de hardware fixo também mora em /proc/acpi/button/power" "crates/elite-daemon/src/doctor.rs" '"/proc/acpi/button/power"'
file_has "polkit: a regra 49-elite.rules autoriza OS MOTORES da casa sem senha" "$AIROOTFS/etc/polkit-1/rules.d/49-elite.rules" 'elite-acpi-wakeup'
file_has "polkit: a regra casa pelo lookup EXATO do programa (sem wildcard)" "$AIROOTFS/etc/polkit-1/rules.d/49-elite.rules" 'action.lookup("program")'
file_has "polkit: o wheel ATIVO é o juiz" "$AIROOTFS/etc/polkit-1/rules.d/49-elite.rules" 'subject.isInGroup("wheel") && subject.active'
file_absent "polkit: a regra 50-elite-wheel de era saiu da árvore (um dono por regra)" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-wheel.rules"
file_has "qt: o QT_QPA_PLATFORMTHEME veste o qt6ct (o Oxygen de fallback morre)" "$AIROOTFS/etc/skel/.config/labwc/environment" 'QT_QPA_PLATFORMTHEME=qt6ct'
file_has "qt: o esquema ESCURO da casa viaja no pacote (custom_palette + scheme)" "$AIROOTFS/usr/local/share/elite/qt6ct/qt6ct.conf" 'color_scheme_path=/usr/local/share/elite/qt6ct/elite-dark.conf'
file_exists "qt: o esquema elite-dark.conf existe (a paleta Catppuccin-Mocha do Qt)" "$AIROOTFS/usr/local/share/elite/qt6ct/elite-dark.conf"
file_has "update: a GUARDA do pkexec órfão veste o craft-update (HUP/INT/TERM)" "crates/craft-tools/src/lib.rs" 'pub fn corre_com_guarda'
file_has "heal: a linha 178 curada (_sb_vistas nasce vazio — set -u nunca aborta)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" '_sb_vistas=""'
file_has "heal: o fóssil de spawn veste a lei (swaync NUNCA; o udiskie aposentou E190 — swaybg/polkit são os alicerces)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'swayosd|swaync|swaync-client'
file_has "post-upgrade: o _sh/_suid nascem na PORTA do loop (o aborto de era morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_sh="$_hdir"'
file_has "post-upgrade: o ZERO-TOUCH devolve o cache/config ao dono (chown -R uid:gid)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'chown -R "$_auid:$_agid"'
file_has "clean: o papel podado herda o dono do original (chown --reference)" "$AIROOTFS/usr/local/bin/elite-clean" 'herda_dono'
# v159 — O ESCALONADOR POR CLASSE (a regra 60-elite-iosched substitui a
# 99-elite-io de era: o HD mecânico ganha BFQ — a fluidez do desktop)
file_has "io v159: o NVMe veste none (a fila do hardware já é paralela — pedágio zero)" "$AIROOTFS/etc/udev/rules.d/60-elite-iosched.rules" 'KERNEL=="nvme[0-9]*n[0-9]*", ATTR{queue/scheduler}="none"'
file_has "io v159: o SSD SATA veste mq-deadline (o default sadio, sem starvation)" "$AIROOTFS/etc/udev/rules.d/60-elite-iosched.rules" 'ATTR{queue/rotational}=="0", ATTR{queue/scheduler}="mq-deadline"'
# ── v164 — O HARDWARE DA SESSÃO (uaccess + BlueZ + agente + Flatpak) ───
file_has "udev v164: a regra uaccess nativa existe (o 8BitDo de era morria com o /dev/input/js0 sem ACL do dono)" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'ENV{ID_INPUT_JOYSTICK}=="1", TAG+="uaccess"'
file_has "udev v164: o uinput/uhid da injeção ganha MODE 0660 + GROUP input + uaccess (a injeção do jogo não morre na primeira tecla)" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'KERNEL=="uinput", MODE="0660", GROUP="input", TAG+="uaccess"'
file_has "udev v168: O HIDRAW GENÉRICO MORRE (o endurecimento: dongles de teclado/mouse/mic seguem SEM uaccess — só controle entra)" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'KERNELS=="0005:054c:*", TAG+="uaccess"'
file_has "udev v168: os gamepads Sony/MS pelo nome do kernel Bluetooth (0005:VID:PID — o ENV de era NUNCA casava no hidraw)" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'KERNELS=="0005:045e:*", TAG+="uaccess"'
file_has "udev v168→170.5: a perseguição genérica do joystick aos hidraw irmãos (a gramática do 60-steam-input — o clone de qualquer vendor; v170.5: o \$\$h ESCAPADO veste — o \$h cru era substituição inválida e o udevd 262 RECUSAVA a regra inteira, char 63 do dump)" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'udevadm test-builtin uaccess \"$$h\"'
file_has "udev v170.5: o guard if-fi segue (o exit 1 espúrio do sh sem irmão não volta)" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'do if [ -e \"$$h\" ]; then udevadm test-builtin uaccess \"$$h\"; fi; done'
file_hasnt "udev v170.5: o \$h CRU não sobrevive no RUN (o invalid substitution type de era morre)" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'do if [ -e "$h" ]'
# o SCANNER do $ cru em TODO o chão de regras (a lei da porteira: nenhum
# $<ident> não-conhecido no segmento do RUN — a mesma gramática do
# run_dolar_suspeito do craft-dump-rs, em bash juiz de casa; o SEGMENTO
# inteiro depois do RUN é varrido — as aspas escapadas do valor não
# truncam a varredura, o réu do dump vivia DEPOIS delas)
_scanner_rules=0
_scanner_reus=0
for _sc_r in "$AIROOTFS"/etc/udev/rules.d/*.rules "$AIROOTFS"/usr/lib/udev/rules.d/*.rules; do
    [ -f "$_sc_r" ] || continue
    _scanner_rules=$((_scanner_rules + 1))
    while IFS= read -r _sc_l; do
        case "$_sc_l" in \#*) continue ;; esac
        case "$_sc_l" in *RUN*) ;; *) continue ;; esac
        _sc_seg="${_sc_l#*RUN}"
        _sc_i=0
        while [ "$_sc_i" -lt "${#_sc_seg}" ]; do
            _sc_c="${_sc_seg:_sc_i:1}"
            if [ "$_sc_c" = '$' ]; then
                _sc_n="${_sc_seg:$((_sc_i + 1)):1}"
                if [ "$_sc_n" = '$' ]; then _sc_i=$((_sc_i + 3)); continue; fi
                _sc_ident="$(printf '%s' "${_sc_seg:$((_sc_i + 1))}" | grep -oE '^[a-z_]+' || true)"
                case "$_sc_ident" in
                    devnode|major|minor|subsystem|driver|attr|kernel|devtype|devpath|id|parent|name|links|root|env) 
                        _sc_i=$((_sc_i + 1 + ${#_sc_ident}))
                        continue ;;
                    '')
                        _sc_i=$((_sc_i + 1))
                        continue ;;
                    *)
                        _scanner_reus=$((_scanner_reus + 1))
                        printf '  RUN $ cru: %s — ident %s (o udevd de hoje recusa a regra: invalid substitution type)\n' "$(basename "$_sc_r")" "${_sc_ident:-?}"
                        _sc_i=$((_sc_i + 1 + ${#_sc_ident}))
                        continue ;;
                esac
            fi
            _sc_i=$((_sc_i + 1))
        done
    done < "$_sc_r"
done
if [ "$_scanner_reus" -gt 0 ]; then
    t_fail "udev v170.5: o scanner do $ cru no RUN varreu $_scanner_rules regras e achou $_scanner_reus réu(s)" "a substituição inválida recusa a REGRA INTEIRA no udevd 262 (o dump 170.4 nomeou: char 63)"
else
    t_ok "udev v170.5: o scanner do $ cru no RUN varreu $_scanner_rules regras — zero réu (as fugas \$\$ e as substituições conhecidas são a lei)"
fi
unset _scanner_rules _scanner_reus _sc_r _sc_l _sc_val _sc_i _sc_c _sc_n _sc_ident
file_has "udev v168: o evento input do joystick segue com uaccess (a régua do gatilho sem root)" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'SUBSYSTEM=="input", ENV{ID_INPUT_JOYSTICK}=="1", TAG+="uaccess"'
file_has "udev v164: o Android USB do adb/fastboot/scrcpy (o vendor 18d1 do AOSP)" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'ATTR{idVendor}=="18d1", TAG+="uaccess"'
file_has "bluez v164: o input.conf desbloqueia o HID clássico (UserspaceHID=true — a evidência do dump-v163 §6)" "$AIROOTFS/etc/bluetooth/input.conf" 'UserspaceHID=true'
file_has "bluez v164: o ClassicBondedOnly=false (o '!bonded device' de era que negava o 8BitDo pareado)" "$AIROOTFS/etc/bluetooth/input.conf" 'ClassicBondedOnly=false'
file_has "daemon v164: o agente org.bluez.Agent1 da casa (NoInputNoOutput — o 'Authentication attempt without agent' morre)" "crates/elite-daemon/src/bluetooth.rs" 'struct AgenteElite'
file_has "daemon v164: o registro do agente no AgentManager1 (o pareamento sem blueman aberto)" "crates/elite-daemon/src/bluetooth.rs" 'pub fn registra_agente'
file_has "daemon v164: a autorização do serviço HID sem diálogo (a porta dos testes)" "crates/elite-daemon/src/bluetooth.rs" 'pub fn autoriza_servico'
file_has "upgrade v164: o reconcile do hardware (a regra udev + o reload/trigger do udevadm na MESMA dose)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v164_hardware() {'
file_has "upgrade v166: o bluetooth.service SÓ renasce quando as chaves MUDAM (o applier por chave sobre o arquivo vivo — o tlog é o gatilho)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'o bluetooth.service RENASCEU com as chaves novas'
file_has "upgrade v164: o flatpak override --system --device=all (Nightcap/Sober/Heroic leem o uinput e o hidraw)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'flatpak override --system --device=all'
file_hasnt "fila v165: o game-devices-udev SAIU da fila do modo pacotes (NÃO EXISTE nos repos — a regra uaccess da casa cobre cada réu)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'flatpak octopi game-devices-udev; do'
file_hasnt "fila v165: o game-devices-udev SAIU do filtro do post-transaction idem" "elite/airootfs/usr/local/bin/elite-post-transaction" 'flatpak octopi game-devices-udev; do'
file_has "build v164: a regra uaccess viaja no pacote com o mestre para o reconcile" ".ci/build.sh" 'usr/local/share/elite/udev/60-elite-hardware-uaccess.rules'
# ══ v165 — O BLUETOOTH/DEVEM-EMPACOTADO-DE-FATO (a evidência do ══
#    dump-unificado-v164 §3/§6: as regras v164 ficavam no STAGING sem
#    nenhuma linha de INSTALL — os rigs por pacote nunca recebiam; o
#    main.conf vazio, o adaptador 8087:07dc em autosuspend, o HB200
#    sem Trusted e o blueman duplicado) ══
file_has "build v165: O INSTALL QUE FALTAVA (as regras uaccess/radio + o input.conf/main.conf viram ARQUIVOS DO PACOTE)" ".ci/build.sh" 'MOLDE[bluetooth_install]'
file_has "build v165: o marcador do bluetooth viaja no package()" ".ci/build.sh" '@udev_install@@bluetooth_install@'
file_has "build v165: o main.conf viaja no staging com o mestre para o reconcile" ".ci/build.sh" 'usr/local/share/elite/bluetooth/main.conf'
# ══ v166 — O HOTFIX DO CONFLITO DE FICHEIROS (a bancada abortou o ══
#    pacman -Syu INTEIRO: '/etc/bluetooth/{input,main}.conf existe no
#    sistema de arquivos (pertence a bluez)' — a auditoria da API de
#    ficheiros do Arch confirmou o bluez dono dos DOIS caminhos e o
#    tumbler dono de /etc/xdg/tumbler/tumbler.rc) ══
file_hasnt "hotfix v166: o pacote NÃO reivindica o /etc/bluetooth/input.conf (o dono é o bluez — dois donos é transação abortada)" ".ci/build.sh" '${pkgdir}/etc/bluetooth/input.conf'
file_hasnt "hotfix v166: o pacote NÃO reivindica o /etc/bluetooth/main.conf idem" ".ci/build.sh" '${pkgdir}/etc/bluetooth/main.conf'
file_hasnt "hotfix v166: o staging files/etc/bluetooth MORREU (o mestre é a única via)" ".ci/build.sh" 'files/etc/bluetooth/input.conf'
file_hasnt "hotfix v166: o /etc/bluetooth SAI do bluetooth_rm (remover ficheiro de DONO ALHEIO suja o banco do pacman)" ".ci/build.sh" 'bluetooth_rm.*bluetooth/main.conf'
file_hasnt "hotfix v166: o pacote NÃO reivindica o /etc/xdg/tumbler/tumbler.rc (o dono é o tumbler)" ".ci/build.sh" '${pkgdir}/etc/xdg/tumbler/tumbler.rc'
file_has "hotfix v166: o mestre do bluetooth viaja (o worker veste as chaves a partir dele)" ".ci/build.sh" 'usr/local/share/elite/bluetooth/main.conf'
file_has "hotfix v166: o mestre do tumbler viaja no pacote" ".ci/build.sh" 'usr/local/share/elite/tumbler/tumbler.rc'
file_has "hotfix v166: o E57 CALA o /etc/bluetooth no overlay da ISO (o bluez do pacstrap é o dono — o pacstrap morreria em 'exists in filesystem')" ".ci/build.sh" '"${PD_E57%profiledef.sh}"airootfs/etc/bluetooth/main.conf'
file_has "hotfix v166: o post-upgrade veste as chaves SOBRE o arquivo vivo do bluez (o arquivo AUSENTE é dono ausente = sem gesto — o ficheiro sem dono nunca nasce)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'if [ -f "$_v166h_bt" ] && [ -r /usr/local/share/elite/bluetooth/input.conf ]'
file_has "hotfix v166: o post-upgrade veste o main.conf POR SEÇÃO ([General]/[Policy] — o append do arquivo inteiro de era morre)" "elite/airootfs/usr/local/bin/elite-post-upgrade" "sed -i '/^\\[General\\]/a FastConnectable = true'"
file_has "hotfix v166: o post-transaction RE-VESTI as chaves (o hook corre após TODO pacman — o update do bluez é o re-gatilho natural)" "elite/airootfs/usr/local/bin/elite-post-transaction" '_v166_bt_in="/etc/bluetooth/input.conf"'
file_has "hotfix v166: o post-transaction re-veste o tumbler.rc SOBRE o vivo (backup .bak-elite ÚNICO ao lado)" "elite/airootfs/usr/local/bin/elite-post-transaction" '/etc/xdg/tumbler/tumbler.rc.bak-elite'
file_has "bluetooth v165: o input.conf ganha o IdleTimeout=0 (o HID de jogo nunca cai por ócio)" "$AIROOTFS/etc/bluetooth/input.conf" 'IdleTimeout=0'
file_exists "bluetooth v165: o main.conf nasce no pacote (as seções vazias do rig de era)" "$AIROOTFS/etc/bluetooth/main.conf"
file_has "bluetooth v165: o FastConnectable do [General] (a chave validada no BlueZ 5.88)" "$AIROOTFS/etc/bluetooth/main.conf" 'FastConnectable = true'
file_has "bluetooth v165: o AutoEnable do [Policy] (todo adaptador acorda Powered)" "$AIROOTFS/etc/bluetooth/main.conf" 'AutoEnable = true'
file_has "bluetooth v165: a reconexão rápida com backoff (ReconnectAttempts + Intervals)" "$AIROOTFS/etc/bluetooth/main.conf" 'ReconnectAttempts = 7'
file_has "udev v165: o autosuspend do rádio USB MORRE pela classe e0:01:01 (o -110/tx-timeout do 8087:07dc)" "$AIROOTFS/etc/udev/rules.d/99-elite-power.rules" 'ATTR{bDeviceClass}=="e0", ATTR{bDeviceSubClass}=="01", ATTR{bDeviceProtocol}=="01", ATTR{power/control}="on"'
file_has "udev v165: o 8087:07dc EXPLÍCITO na regra do power (o réu nomeado do dump)" "$AIROOTFS/etc/udev/rules.d/99-elite-power.rules" 'ATTR{idVendor}=="8087", ATTR{idProduct}=="07dc", ATTR{power/control}="on"'
file_has "udev v165: o Nintendo Switch Pro (057e) na cerca do uaccess" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'ATTRS{idVendor}=="057e", TAG+="uaccess"'
file_has "udev v165: o 8BitDo (2dc8) na cerca do uaccess" "$AIROOTFS/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'ATTRS{idVendor}=="2dc8", TAG+="uaccess"'
file_has "daemon v165: o agente veste Trusted=yes no pareamento legítimo (o HB200 de era nascia sem Trusted)" "crates/elite-daemon/src/bluetooth.rs" 'fn veste_trusted'
file_has "daemon v165: o AuthorizeService aceito veste o Trusted junto" "crates/elite-daemon/src/bluetooth.rs" 'proxy.set_property("Trusted", true)'
file_has "heal v165: o autostart DUPLICADO do blueman-applet sai (o /etc/xdg é a única voz)" "elite/airootfs/usr/local/bin/elite-heal-sessao" 'blueman-applet.desktop'
file_has "heal v165: o plugin X11-only desligado pela VIA OFICIAL (o plugin-list do GSettings do blueman)" "elite/airootfs/usr/local/bin/elite-heal-sessao" "'!GameControllerWakelock'"
file_has "upgrade v166: o reconcile do main.conf POR SEÇÃO na dose (o bluetooth.service só renasce quando muda)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'as chaves do /etc/bluetooth/main.conf VESTIRAM por seção'
# ══ v168 — O MODO CONSOLE UNIVERSAL + A DOCK QUE TROCA DE MESA (o ══
#    dump-v167-completo lido de ponta a ponta: o DEVTYPE inválido do
#    rádio, o chase da interface do BT, o typo do sed do blueman, o
#    @as [] do gsettings, o applet de 137 MB, o fuzzel de era, a
#    lib32 do gaming — e o pedido do dono: o Big Picture universal e a
#    dock que troca de mesa)
file_has "radio v168: a chave é ENV{DEVTYPE} (o 'Invalid key' do journal matava a regra inteira — o puxão do iwd nunca vestia)" "$AIROOTFS/etc/udev/rules.d/61-elite-radio.rules" 'ENV{DEVTYPE}=="wlan", TAG+="systemd", ENV{SYSTEMD_WANTS}+="iwd.service"'
file_has "blueman v168: o typo do parêntese do sed MORREU (o _bl_limpo nascia vazio e o GVariant inválido morria calado)" "elite/airootfs/usr/local/bin/elite-post-upgrade" "s/'GameControllerWakelock',[[:space:]]*//"
file_hasnt "blueman v168: o parêntese sobrado do sed de v167 não volta" "elite/airootfs/usr/local/bin/elite-post-upgrade" "s/'GameControllerWakelock'),"
file_has "blueman v168: o @as do gsettings sai da frente na dose (o rig responde '@as []' — a anotação de tipo)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '_bl_at="${_bl_at#@as }"'
file_has "blueman v168: a voz do erro do gsettings set (o silêncio de era mascarava o typo)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'RECUSOU o set'
file_has "blueman v168: o mask da unit user do applet (o bluetooth.target do usuário não o puxa mais)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'systemctl --user mask blueman-applet.service'
file_has "keyring v168: o guard do daemon já vivo no frame 0 (o PAM é o dono do nascimento — o autostart é o fallback)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'pgrep -u "$(id -u)" -x gnome-keyring-d'
file_has "dose v168: o par 32-bit do gaming no lote cercado (multilib configurado + Steam presente — nunca na ADOCAO que um alvo ausente mata)" "elite/airootfs/usr/local/bin/elite-dose" 'lib32-gamemode lib32-mangohud'
file_has "pacotes v168: o fuzzel-flags do cache sai na mão do hook pós-transação (a nota E111 — sem esperar a próxima dose)" "elite/airootfs/usr/local/bin/elite-post-transaction" '.cache/elite/fuzzel-flags'
file_has "migra v168: o XAUTHORITY no §0 dos rigs vivos (o heal por assinatura nunca entregava)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v168_migra_frame0 /home'
file_has "migra v168: a função do frame 0 nasce com backup único e juiz sh -n" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v168_migra_frame0() {'
# ── v169 — O MODO CONSOLE MORREU INTEIRO (a decisão fechada do dono no
#      dump_consolidado 1.0-168: o systemd-inhibit --what=idle:lock é
#      recusado pelo logind e o script caía em <1s DERRUBANDO a Steam;
#      quem quiser o Big Picture usa o da própria Steam)
file_hasnt "console v169: o script do modo NÃO volta ao overlay" "$AIROOTFS/usr/local/bin/elite-bigpicture" '.'
file_hasnt "console v169: o gatilho do controle NÃO volta à família" "crates/elite-gamepad-trigger/src/main.rs" '.'
file_hasnt "console v169: o W-g NÃO volta ao rc do skel" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<keybind key="W-g">'
file_hasnt "console v169: a windowRule do gamescope aninhado NÃO volta" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'identifier="gamescope" skipTaskbar'
file_hasnt "console v169: o item do cardápio NÃO volta ao menu do skel" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'elite-bigpicture'
file_hasnt "console v169: o mestre da conf NÃO volta ao pacote" ".ci/build.sh" 'bigpicture/bigpicture.conf'
file_hasnt "console v169: o .desktop NÃO volta à gaveta" ".ci/build.sh" 'elite-bigpicture.desktop" "${pkgdir}'
file_hasnt "console v169: o residente NÃO volta à fila do supervisor" "crates/elite-daemon/src/supervise.rs" '("gamepad-trigger"'
file_has "console v169: a migração colhe o modo dos rigs vivos (rc + menu + fósseis)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v169_console_sai /home'
file_has "console v169: o residente de era é colhido no sistema (o TERM antes do relogin)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'pkill -x elite-gamepad-trigger'
# ── v169 — A DOCK × AS MESAS PELA RÉGUA DA MESA VIVA (o Escopo 2 do dono)
file_has "dock v169: o scroll do FUNDO da pílula pede o DeskStep (a troca REAL pelo ext_workspace_manager)" "crates/craft-dock-rs/src/ui.rs" 'BusReq::DeskStep { dir: dir.to_string() }'
file_has "dock v169: o total de mesas viaja na mensagem (o WorkspaceInfo.count)" "crates/craft-dock-rs/src/ui.rs" 'Msg::Mesa(n, total)'
file_has "dock v169: a régua pura da mesa viva no núcleo (presença + tag + minimizada — a porta dos testes)" "crates/craft-dock-rs/src/sock.rs" 'pub fn na_mesa_viva(w: &WindowEntry, mesa: u32) -> bool {'
file_has "dock v169: o guard do toggle julga pela régua da mesa viva (o unwrap_or(false) de era meia-luzava o desconhecido)" "crates/craft-dock-rs/src/ui.rs" 'sock::na_mesa_viva(w, s.mesa)'
file_has "dock v169: o toggle E89 é SÓ da mesa corrente (o clique em app de outra mesa LEVA, nunca minimiza)" "crates/craft-dock-rs/src/ui.rs" '&& na_mesa'
file_has "daemon v169: o Activate cruza pela verdade inteira (ativa_mesa — presença, tag E minimizada)" "crates/elite-daemon/src/nucleo.rs" 'BusReq::Activate { id } => crate::wayland::ativa_mesa(id),'
file_has "daemon v169: o ativa_mesa mora no wayland (a janela minimizada restaura na mesa DELA)" "crates/elite-daemon/src/wayland.rs" 'pub fn ativa_mesa(id: u32) -> bool {'
file_has "daemon v169: a presença REPUBLICA no enter/leave (o indicador congelado de era morre)" "crates/elite-daemon/src/wayland.rs" 'workspace::entra(*id, oid);'
file_has "daemon v169: o DeskSet SEM protocolo é recusa honesta (a mesa fantasma morre)" "crates/elite-daemon/src/nucleo.rs" 'DeskSet recusado'
# ── v174 — O CARTÃO ÚNICO DE SESSÃO E ENERGIA
file_has "idle v174: o papel grava apenas bloqueio e suspensão" "$AIROOTFS/usr/local/bin/craft-idle" 'LOCK_MIN=%s\nSUSPEND_MIN=%s'
file_has "idle v169: a aplicação NA HORA (o reset pelo bus — sem relogin, sem ciclo)" "$AIROOTFS/usr/local/bin/craft-idle" 'elite-daemon idle'
file_has "idle v174: a gramática do cartão contém só os dois tempos" "$AIROOTFS/usr/local/bin/craft-idle" "printf 'bloqueio %s\\nsuspender %s\\nmanter %s\\n'"
file_has "idle v174: comandos antigos de tela são recusados" "$AIROOTFS/usr/local/bin/craft-idle" 'o tempo de apagar a tela foi removido'
file_has "daemon v169: o verbo idle no CLI (o corpo curto do bus de sempre)" "crates/elite-daemon/src/main.rs" 'Some("idle") => {'
file_has "daemon v169: o BusReq::IdleReset no contrato do fio" "crates/elite-core/src/lib.rs" 'IdleReset,'
file_hasnt "daemon v174: o timer DPMS e sua recuperação por OFF_MIN foram removidos" "crates/elite-daemon/src/wayland.rs" 'fn apaga_telas() {'
file_has "chooser v169: o teclado na JANELA inteira (a navegação travada de era morre)" "crates/craft-portal-chooser/src/ui.rs" 'O TECLADO DA JANELA INTEIRA'
file_has "chooser v169: o caça-clique do fora (o pano modal da camada Top)" "crates/craft-portal-chooser/src/ui.rs" 'O CAÇA-CLIQUE DO FORA'
file_has "chooser v169: o CSS do pano invisível" "crates/elite-core/assets/theme.css" '#portalfundo { background: transparent; border: none; }'
# ── v169 — O IDLE/LOCK DA CASA (o Escopo 4 do dono)
file_has "screensaver v169: o módulo do serviço nasce no daemon (o dono do Inhibit que faltava)" "crates/elite-daemon/src/screensaver.rs" 'interface(name = "org.freedesktop.ScreenSaver")'
file_has "screensaver v169: a ceifa do dono morto (o NameOwnerChanged fecha os cookies órfãos)" "crates/elite-daemon/src/screensaver.rs" 'pub fn ceifa_dono(dono: &str) -> usize {'
file_has "screensaver v170: o juízo nomeado dos cookies vive no inibidor_segurando (o holder dito — o vídeo nunca mais trava na cara)" "crates/elite-daemon/src/idle.rs" 'crate::screensaver::resumo_vivo()'
file_has "jogo v169: a reconferência pós-aquisição mata o inibidor órfão (a corrida do dump)" "crates/elite-daemon/src/game.rs" 'o jogo desligou durante a aquisição do inibidor'
file_has "jogo v169: o reconciliador a cada ciclo do gamemoded (o cinto do fd órfão)" "crates/elite-daemon/src/game.rs" 'pub fn reconcilia() {'
file_has "vigil v169: o motor é UM só (o daemon vivo é o dono do sono — a vigília observa)" "$AIROOTFS/usr/local/bin/craft-vigil" 'o sono é do MOTOR de idle do daemon'
file_has "vigil v169: o veredito pelo vazio de parede (o freeze é a prova — a janela de journal de era mentia)" "$AIROOTFS/usr/local/bin/craft-vigil" 'VAZIO DE PAREDE'
file_has "daemon v169: a nota do MOTOR no idle.log (a linha que desmisteria os 21/22 ticks)" "crates/elite-daemon/src/idle.rs" 'pub fn nota_vigia(msg: &str) {'
file_has "daemon v169: o perfil imprime UMA vez (o 'balanced' solto de era morre)" "crates/elite-daemon/src/main.rs" 'O ESTADO IMPRIME UMA VEZ'
file_has "game v169: o cinto do perfil no CLI (o head da primeira linha)" "$AIROOTFS/usr/local/bin/craft-game" 'head -n 1'
# ── v170 — O LOGOUT ORDEIRO SOB O USERD (a cura da tela cinza) ──
file_has "unit v170: a barra veste KillMode=process (o stop/restart mata SÓ o ExecStart — o app lançado e o residente adotado sobrevivem)" "elite/airootfs/usr/lib/systemd/user/craft-bar-rs.service" 'KillMode=process'
file_has "unit v170: a dock veste KillMode=process (idem — o cgroup NUNCA é nuked de surpresa)" "elite/airootfs/usr/lib/systemd/user/craft-dock-rs.service" 'KillMode=process'
file_has "unit v170: o daemon veste KillMode=process (os residentes do supervisor sobrevivem ao restart — o gate E138 os adota)" "elite/airootfs/usr/lib/systemd/user/elite-daemon.service" 'KillMode=process'
file_has "logout v170: as units do userd param PRIMEIRO (o stop é a lei contra o Restart=always — a família não renasce no meio do logout)" "elite/airootfs/usr/local/bin/craft-logout" 'systemctl --user stop elite-daemon.service craft-bar-rs.service craft-dock-rs.service'
file_has "logout v170: o graphical-session.target desce junto (o PartOf em ação)" "elite/airootfs/usr/local/bin/craft-logout" 'systemctl --user stop graphical-session.target'
file_has "logout v170: o FAILED do crash-loop não contamina o próximo login (o reset-failed)" "elite/airootfs/usr/local/bin/craft-logout" 'systemctl --user reset-failed'
file_has "dock v170: o lançamento destacado pelo systemd-run --scope (o app NUNCA mora no cgroup da dock)" "crates/craft-dock-rs/src/ui.rs" 'systemd-run'
file_has "bar v170: o solta destacado pelo systemd-run --scope (idem — o utility/app fora do cgroup da barra)" "crates/craft-bar-rs/src/ui.rs" 'systemd-run'
file_has "daemon v170: o juízo NOMEADO da vigília (o holder é dito — ScreenSaver/MPRIS/logind — a espera anônima de era morre)" "crates/elite-daemon/src/idle.rs" 'pub fn inibidor_segurando()'
file_has "daemon v170: o papel SÓ narra TRANSIÇÃO (a linha anônima repetida a cada 30s de era morre)" "crates/elite-daemon/src/idle.rs" 'pub fn julga_e_loga'
file_has "daemon v170: o sweep do screensaver ceifa o cookie órfão mesmo sem o sinal da morte (o GetNameOwner é o juiz)" "crates/elite-daemon/src/screensaver.rs" 'fn recolhe_mortos'
# ── v169.5 — O TICK MORRE, O EVENTO FICA (a auditoria de wakeups)
file_has "gamemode v169.5: o ouvido POR EVENTO no PropertiesChanged do gamemoded (o MessageIterator dorme no read — zero tick em idle)" "crates/elite-daemon/src/gamemode.rs" 'member("PropertiesChanged")'
file_has "gamemode v169.5: o fallback CERCADO ao jogo ativo (a sonda de 2s só com o inibidor aberto — nunca no idle absoluto)" "crates/elite-daemon/src/gamemode.rs" 'fn fallback_enquanto_ativo()'
file_has "gamemode v169.5: o reconciliador em cada evento (o cinto do inibidor órfão segue de pé)" "crates/elite-daemon/src/gamemode.rs" 'game::reconcilia();'
file_has "vigil v169.5: a vigília NÃO fica residente com o daemon vivo (o dono do sono é UM)" "elite/airootfs/usr/local/bin/craft-vigil" 'a vigília NÃO fica residente'
file_has "schema v169.5: o override do blueman no /usr/share (o default do plugin-list com a negação oficial)" "elite/airootfs/usr/share/glib-2.0/schemas/zz-elite-blueman.gschema.override" "plugin-list=['!GameControllerWakelock']"
file_has "build v169.5: o override viaja no pacote (o molde gschema_install)" ".ci/build.sh" 'MOLDE[gschema_install]'
file_has "posup v169.5: o glib-compile-schemas na dose (o gschemas.compiled renasce)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v1695_gschema_blueman'
file_has "canal v169.5: o gate da versão INTEIRA na promoção (pkgrel decimal NUNCA sobe à estável)" ".github/workflows/promover-testing.yml" 'Gate da versão INTEIRA'
file_exists "dump v169.5: o script de perícia com a MEDIÇÃO REAL de idle de 30s (ctxt switches + journal/min)" "scripts/dump-v169.5-completo.sh"
file_has "dump v169.5: a fotografia dos processos da casa com o delta de ctxt switches" "scripts/dump-v169.5-completo.sh" 'ctxt_de'
# ── v169 — O JOURNAL PERSISTENTE + O DRIFT DO SKEL (Escopos 5 e 6)
file_has "journal v169: o fóssil volatile-storage.conf é colhido e o journald renasce" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v169_journald_persistente'
file_has "env v169: o fóssil v2.3.5 renova com as 10 variáveis + XDG materializado" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v169_environment_dez /home'
file_has "env v169: o skel environment sem a menção residual ao launcher de era (o Launchpad é o herdeiro)" "$AIROOTFS/etc/skel/.config/labwc/environment" 'o Launchpad acha o app'
file_has "autostart v169: os TRÊS blocos do skel migram (comentário XAUTHORITY · guard do chaveiro · blueman novo)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v169_autostart_tres /home'
file_has "autostart v169: o gsettings do blueman veste NA SESSÃO VIVA (sem esperar relogin)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'vestiu NA SESSÃO VIVA'
file_has "reconf v169: o belt do labwc-msg CONFIRMA o reconfigure (o aviso E111 de era morre)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'reconfigure CONFIRMADO pelo belt'
file_has "reconf v169: o carimbo de contexto da dose (a versão no papel — a prova do E111)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'a dose corre com o elite-system'
# ── v169 — LIB32 + BLUETOOTH (o Escopo 7)
file_has "dose v169: a evidência de Steam em qualquer morada (pacote, flatpak, casa, processo)" "elite/airootfs/usr/local/bin/elite-dose" 'pgrep -x steam'
file_has "bt v169: a tampa do Discoverable eterno (timeout 180s — o padrão BlueZ que o dono nunca viu valer)" "crates/elite-daemon/src/bluetooth.rs" 'fn tampa_discoverable'
# ══ v167 — A DOSE DO DUMP COMPLEMENTAR (o dump-complementar-v166 lido ══
#    evidência por evidência: o ciclo USB do rádio 8087:07dc com o
#    enable_autosuspend=Y do módulo, o plugin X11 do blueman carregado
#    com o nome fora da lista, o tumbler.rc ausente após o upgrade, o
#    launcher de era instalado, o VRR desligado a cada login)
file_exists "btusb v167: o modprobe do rádio Bluetooth viaja no overlay" "$AIROOTFS/etc/modprobe.d/00-elite-btusb.conf"
file_has "btusb v167: o autosuspend do btusb morre NA RAIZ (o parâmetro do módulo lido no probe)" "$AIROOTFS/etc/modprobe.d/00-elite-btusb.conf" 'options btusb enable_autosuspend=0'
file_has "build v167: o 00-elite-btusb.conf é STAGED no pacote" "$BS" 'files/etc/modprobe.d/00-elite-btusb.conf'
file_has "build v167: o diretório de staging do modprobe.d NASCE antes do cp (o Canal testing do 8994b7c morreu no cp sem diretório)" "$BS" 'files/etc/modprobe.d \'
# o mkdir -p do staging vem ANTES do cp (a ordem é o juiz: a linha do mkdir
# é a primeira menção ao diretório no build.sh — o Canal testing do 8994b7c
# morreu no cp sem diretório)
# o grep de sempre (o rig da CI não tem ripgrep — a Test Suite do b3c87a5
# caiu no 'rg: command not found' dentro deste juízo)
_l_mk="$(grep -n -F 'files/etc/modprobe.d' "$BS" | grep -v -F '00-elite-btusb' | head -1 | cut -d: -f1)"
_l_cp="$(grep -n -F 'files/etc/modprobe.d/00-elite-btusb.conf' "$BS" | head -1 | cut -d: -f1)"
if [ -n "$_l_mk" ] && [ -n "$_l_cp" ] && [ "$_l_mk" -lt "$_l_cp" ]; then
    t_ok "build v167: o mkdir -p do staging do modprobe.d ANTES do cp do btusb ($_l_mk < $_l_cp)"
else
    t_fail "build v167: o mkdir -p do staging do modprobe.d ANTES do cp do btusb" "mkdir=$_l_mk cp=$_l_cp"
fi
unset _l_mk _l_cp
file_has "build v167: o 00-elite-btusb.conf é INSTALADO com dono em /etc/modprobe.d" "$BS" '${pkgdir}/etc/modprobe.d/00-elite-btusb.conf'
file_has "build v167: o uninstall do pacote leva o modprobe junto (nenhum fóssil no chão)" "$BS" '/etc/modprobe.d/00-elite-btusb.conf; do'
file_hasnt "udev v168: as linhas da usb_interface MORRERAM (o dump-v167 provou o 'Could not chase sysfs attribute' em todo boot — a proteção mora no pai + no modprobe)" "$AIROOTFS/etc/udev/rules.d/99-elite-power.rules" 'ENV{DEVTYPE}=="usb_interface"'
file_has "udev v168: o pai usb_device segue com o control=on e o delay -1 (a proteção real do rádio)" "$AIROOTFS/etc/udev/rules.d/99-elite-power.rules" 'ACTION=="add|change", SUBSYSTEM=="usb", ATTR{idVendor}=="8087", ATTR{idProduct}=="07dc", ATTR{power/control}="on", ATTR{power/autosuspend_delay_ms}="-1"'
file_has "udev v167: a ação change (o re-bind) também veste o control=on" "$AIROOTFS/etc/udev/rules.d/99-elite-power.rules" 'ACTION=="add|change", SUBSYSTEM=="usb", ATTR{idVendor}=="8087"'
file_has "blueman v167: o autostart veste a NEGAÇÃO OFICIAL do plugin X11-only (o sed de era não desarmava nada)" "$AIROOTFS/etc/skel/.config/labwc/autostart" "'!GameControllerWakelock'"
file_has "blueman v167: o autostart não REPETE a lista negada (idempotente)" "$AIROOTFS/etc/skel/.config/labwc/autostart" '*"'\''!GameControllerWakelock'\''"*) : ;;'
file_has "blueman v167: o post-upgrade veste a MESMA negação no home vivo" "elite/airootfs/usr/local/bin/elite-post-upgrade" "'!GameControllerWakelock'"
file_has "tumbler v167: o arquivo AUSENTE com o tumbler instalado é RESTITUÍDO pelo mestre" "elite/airootfs/usr/local/bin/elite-post-transaction" 'if [ ! -e /etc/xdg/tumbler/tumbler.rc ]; then'
file_has "dose v167: o launcher de era entra na higiene (o rig de antes da F33 nunca o colheu)" "elite/airootfs/usr/local/bin/elite-dose" 'craft-toplevel fuzzel; do'  # a colheita é a menção viva de limpeza (launcher-morto.sh)
file_has "iso v167: a lista de remoção da ISO NOMEIA a morte do launcher de era (o comentário narra a evidência)" "elite/packages.remove" 'dump-complementar-v166 listava local/'  # a colheita é a menção viva de limpeza (launcher-morto.sh)
file_line_exact "iso v167: o pacote do launcher de era é a última linha viva da lista" "elite/packages.remove" 'fuzzel'  # a colheita é a menção viva de limpeza (launcher-morto.sh)
file_has "clean v167: o fóssil do cache do launcher aposentado é colhido" "elite/airootfs/usr/local/bin/elite-clean" 'elite/fuzzel-flags'
file_has "power v167: o VRR do dono sobrevive (o desliga_vrr lê o displays.conf do craft-display)" "elite/airootfs/usr/local/bin/elite-power" '.config/elite/displays.conf'
file_has "power v167: só as saídas marcadas enabled religam o adaptive-sync" "elite/airootfs/usr/local/bin/elite-power" '*"|adaptive:enabled")'
file_has "dose v167: a trava REAL da dose (flock em /run/lock antes da sentinela)" "elite/airootfs/usr/local/bin/elite-dose" 'exec 9>/run/lock/elite-dose.lock'
file_has "dose v167: a trava espera o teto da sentinela (ELITE_LOCK_WAIT)" "elite/airootfs/usr/local/bin/elite-dose" 'flock -w "$limite" 9'
file_has "dose v167: as três portas vestem a trava" "elite/airootfs/usr/local/bin/elite-dose" 'trava_dose manual manual'
file_hasnt "chooser v167: o nome de era do modo de lista MORREU na CLI" "crates/craft-portal-chooser/src/main.rs" '--dmenu'
file_hasnt "chooser v167: o identificador de era morre no Rust" "crates/craft-portal-chooser/src/ui.rs" 'dmenu'
file_has "chooser v167: o Modo::Pauta veste a janela" "crates/craft-portal-chooser/src/ui.rs" 'Pauta(Vec<ItemPauta>, OptsPauta)'
file_has "chooser v167: a ajuda nomeia a pauta" "crates/craft-portal-chooser/src/main.rs" '--pauta  = o seletor universal'
file_has "skel v167: o XAUTHORITY viaja no ambiente de ativação do frame 0 (os clientes X11 das units --user herdam)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'DISPLAY XCURSOR_THEME XCURSOR_SIZE XDG_SESSION_ID \'
file_has "skel v167: o nome XAUTHORITY segue a lista do gesto" "$AIROOTFS/etc/skel/.config/labwc/autostart" '        XAUTHORITY \'
file_has "switch v170.4: o hotplug veste o título do seletor (a pergunta aparece — a folha no evento DRM)" "elite/airootfs/usr/local/bin/craft-display-switch" 'menu_popover 1 "$_vrr" "Projeção — ${_sec} chegou"'
file_hasnt "switch v170.4: o menu_pick de era MORREU" "elite/airootfs/usr/local/bin/craft-display-switch" 'menu_pick)"'
# ══ v170.4 — OS MENUS RÁPIDOS VESTEM O POPOVER NATIVO (a ordem do dono:
#    ZERO busca, ZERO contador 0/N, ZERO texto tutorial, ZERO scroll
#    escondendo opções fixas — o buscador craft-pick/--pauta só sobrevive
#    nos BUSCADORES de verdade; a folha é ancorada à top bar e o teclado
#    SOLTA o palco no fecho — nada de OnDemand preso fora de menu aberto)
file_has "popover v170.4: o modo --popover existe no seletor universal (a folha rápida lista|energia)" "crates/craft-portal-chooser/src/main.rs" 'pub fn parse_popover_args'
file_has "popover v170.4: a stdin do cartão de energia é a gramática dos degraus (parse_energia — a fábrica 5/5/20)" "crates/craft-portal-chooser/src/main.rs" 'pub fn parse_energia'
file_has "popover v174: o protocolo de UMA linha por gesto (bloqueio 0 · suspender 30 · manter on · ações imediatas)" "crates/craft-portal-chooser/src/main.rs" 'pub fn linha_energia'
file_has "popover v170.4: a instância única da folha é o pidfile da casa (mesmo título = toggle que sai limpo)" "crates/craft-portal-chooser/src/main.rs" 'pub fn alterna_instancia_popover'
# v174 — O TOGGLE DE VERDADE E O FECHO DOS OVERLAYS (a perícia do
# dump-174: três spawns de craft-idle menu por segundo e três
# bus.cliente craft-popover novos — o ⏻ nunca fechava, só reabria)
file_has "popover v174: a identidade do toggle é a CABEÇA do título (o card de energia muda o título a cada gesto de estado — o título cru nunca casava)" "crates/craft-portal-chooser/src/main.rs" 'pub fn identidade_popover('
file_has "popover v174: o cinto do SIGTERM mora no /proc REAL (o card velho de fio morto nunca mais fica empilhado — e o juiz dos testes nunca sinaliza)" "crates/craft-portal-chooser/src/main.rs" 'fn pid_e_chooser_real('
file_has "bar v174: o ⏻ fecha SÓ os irmãos (calendário/gaveta) — o FechaOverlays de era matava o card aberto ANTES do toggle do seletor ler o pidfile (o réu do pisca-e-reabre)" "crates/craft-bar-rs/src/ui.rs" 'fn fecha_irmaos_da_barra('
file_has "popover v174: o card veste o teclado SOB DEMANDA (o Exclusive de era prendia o palco — o clique fora e o Alt+Tab nunca moviam o is-active)" "crates/craft-portal-chooser/src/ui.rs" 'win.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::OnDemand)'
file_has "camadas v174: o Alt+Tab veste o FECHO UNIVERSAL ao lado do NextWindow (a gaveta segura o teclado da camada e o toplevel já-activated nunca re-emite State — o dump-174 provou)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'command="elite-daemon overlays"'
file_has "migração v174: o A-Tab/A-S-Tab dos rigs vivos ganha o fecho universal (grep-gated · backup · atômica · juiz de contagem)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v174_altab_overlays'
# v174 — A LIMPEZA DE UI DO DUMP-174 (os três prints: o texto morto do
# gravador ausente, a busca de lista curta, a grade desalinhada e o
# card longe do botão que o chamou)
file_hasnt "chooser v174: o texto morto do gravador ausente NÃO volta ao rodapé (sem botões não há rodapé — zero diagnóstico na cara do dono)" "crates/craft-portal-chooser/src/ui.rs" 'gravador ausente'
file_hasnt "chooser v174: o rótulo de repouso do gravador NÃO volta (os botões falam por si — o rótulo só existe GRAVANDO)" "crates/craft-portal-chooser/src/ui.rs" 'gravar não responde ao app'
file_has "chooser v174: o rodapé de gravação só nasce com UI de gravação (o optdepends não vira texto morto)" "crates/craft-portal-chooser/src/ui.rs" 'mostra_gravacao {'
file_has "chooser v174: a barra de busca só nasce com lista que a mereça (o piso BUSCA_MINIMA_ITENS — o Entry segue vivo no caminho do filtro)" "crates/craft-portal-chooser/src/ui.rs" 'const BUSCA_MINIMA_ITENS: usize = 5;'
file_has "popover v174: o card ancora NO CANTO DO ⏻ (Top+Right com o respiro lateral — quem chama mora na direita da barra)" "crates/craft-portal-chooser/src/ui.rs" 'win.set_anchor(gtk4_layer_shell::Edge::Right, true);'
file_has "popover v174: a grade de ações é SIMÉTRICA (linhas homogêneas centradas — a de baixo centra sob a de cima)" "crates/craft-portal-chooser/src/ui.rs" 'linha_acoes.set_halign(gtk4::Align::Center);'
# v174 — A HIGIENE DO idle.conf E DO PORTAL (o fóssil OFF_MIN/DPMS do
# /etc/skel de era e o comentário do gsr que a distro não traz)
file_hasnt "idle v174: o fragmento órfão do comentário DPMS de era NÃO volta ao skel" "elite/airootfs/etc/skel/.config/elite/idle.conf" 're-trava antes de dormir'
file_has "build v174: o mestre do idle.conf viaja no pacote (o skel é veículo da ISO — o rig vivo renova pelo mestre)" ".ci/build.sh" 'files/usr/local/share/elite/idle.conf'
file_has "migração v174: o /etc/skel do idle.conf veste o mestre (cmp-gated · backup · atômica — o molde v1705_skel_lock)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v174_skel_idle'
file_has "migração v175: o comentário morto do gravador sai do config VIVO do portal (o cabeçalho veste o mestre de hoje, as chaves do dono seguem byte a byte — grep-gated no gsr)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v175_portal_sem_gsr'
file_has "migração v175: a prova do par [screencast]+chooser fecha o corpo do dono (o gsr colhido nunca come as chaves)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "'^chooser_cmd='"
file_hasnt "portal v174: o comentário legado do gpu-screen-recorder NÃO volta ao config (a gravação é optdepends — a distro não o traz)" "elite/airootfs/etc/skel/.config/xdg-desktop-portal-wlr/config" 'gpu-screen-recorder'
file_has "popover v170.4→v174: a folha ANCORADA à top bar (Top+Right sob o ⏻ — a zona exclusiva da barra empurra o card para baixo)" "crates/craft-portal-chooser/src/ui.rs" 'pub fn corre_popover'
file_has "popover v170.4: o pano do clique-fora veste a folha (o gesto é imediato — a escola v169)" "crates/craft-portal-chooser/src/ui.rs" '"popoverfundo"'
file_has "popover v170.4: o teclado SOLTA o palco no fecho (KeyboardMode::None ANTES do close — o alerta do Prompt 1/5)" "crates/craft-portal-chooser/src/ui.rs" 'win.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::None);'
file_has "popover v170.4: a keynav é a LEI do cartão (↑/↓/Tab troca linha, ←/→ muda valor — a grade de foco explícita)" "crates/craft-portal-chooser/src/ui.rs" 'a grade de foco é a LEI'
file_has "popover v174: o foco inicial cai no valor ativo do primeiro tempo" "crates/craft-portal-chooser/src/ui.rs" 'o FOCO INICIAL cai no valor ATIVO do primeiro tempo'
file_has "popover v174: as ações do cartão incluem bloquear e encerrar sessão" "crates/craft-portal-chooser/src/ui.rs" '"acao sessao"'
file_has "popover v174: as ações do cartão incluem reiniciar e desligar" "crates/craft-portal-chooser/src/ui.rs" '"acao desligar"'
file_hasnt "popover v174: o timer Tela saiu da folha" "crates/craft-portal-chooser/src/ui.rs" 'DEGRAUS_TELA'
file_has "popover v170.4: a pele do card veste a diretriz (superfície #181825 translúcida e borda #262637 por @define-color — a R1 viva)" "crates/elite-core/assets/theme.css" '@define-color elite-popover-surface'
file_has "popover v170.4: o raio 20px e a fonte Iosevka da diretriz" "crates/elite-core/assets/theme.css" 'border-radius: 20px'
file_has "popover v170.4: o perigo lê-se ANTES do clique (a escolha destrutiva da folha veste o token de perigo)" "crates/craft-portal-chooser/src/ui.rs" 'PERIGO_VALORES'
file_has "bar v170.4: a barra NUNCA QUER o teclado (o OnDemand preso fora de menu aberto morre — a faixa ociosa é None eterno)" "crates/craft-bar-rs/src/ui.rs" "window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::None);"
file_has "logout v170.4: a colheita é DO UID da sessão (o pgrep/pkill cru enxergava o /proc inteiro — o firefox/root vizinho pagava 4s de espera alheia)" "elite/airootfs/usr/local/bin/craft-logout" 'pkill -u "$_uid"'
file_has "uaccess v170.5: o RUN veste o GUARDE if-fi COM O ESCAPE (o && de era devolvia exit 1 espúrio; o dollar-h CRU de 170.4 era substituição inválida — o udevd 262 recusava a regra INTEIRA)" "elite/airootfs/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'do if [ -e \"$$h\" ]; then udevadm test-builtin uaccess \"$$h\"; fi; done'
file_has "tutorial v170.4: o texto Enter escolhe, Esc cancela MORREU da dica do filtro (a ordem do dono nos buscadores)" "crates/craft-portal-chooser/src/ui.rs" 'o TUTORIAL MORRE'
file_has "grub v167: o tema de emergência é simétrico (30/40/30)" "$AIROOTFS/usr/local/share/elite/grub-fallback/theme.txt" 'top = 30%'
# ══ v165 — O WORKER DA FRONTEIRA + PACOTES + GRUB AUTO-CURATIVO (a ══
#    evidência do dump-unificado-v164 §3/§4: o cachyos-mirrorlist
#    recusado em toda dose com o stderr engolido, o dispatch carimbando
#    v163, o E200 recriando o wants do iwd 4s depois da ceifa e o
#    theme.txt do GRUB ausente por dias com o pacote registrado) ══
file_has "worker v171: a espera usa a existência do lock e a morte do pacman-mãe" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'espera_fronteira_pacman()'
file_has "worker v171: timeout fecha sem executar pacman" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'operação recusada sem executar pacman'
file_has "worker v171: a transação exige ancestral pacman identificado" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'pacman_mae_pid >/dev/null 2>&1'
file_has "scx v171: pacnew órfão só é adotado se o destino não existe" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'if [ -f /etc/default/scx.pacnew ]; then'
file_has "worker v165: a recusa ganha o STDERR REAL (o rc + o rabo do mktemp — a escola F24)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '2>"$_v165p_err"'
file_has "worker v165: o despacho carimba v165 (a mensagem de v163 narrava conteúdo de v164)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'v165: o modo pacotes do post-upgrade DESPACHADO'
file_has "debloat v165: o F22 lê o Required By em LC_ALL=C (o campo traduzido do pt_BR fazia o sed casar NADA — '(ninguém)' mentindo)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'LC_ALL=C pacman -Qi'
file_hasnt "debloat v165: o qt5-virtualkeyboard SAIU da whitelist (Required By: archcraft-sddm-theme — o teclado do greeter)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'qt5-virtualkeyboard archcraft-cursor-qogirr'
file_has "vkcube v165: o Vulkan Cube sombreado com NoDisplay (o vulkan-tools é dependência do lact — a demo não é app de menu)" "$AIROOTFS/usr/local/share/applications/vkcube.desktop" 'NoDisplay=true'
file_has "vkcube v165: o Vulkan Cube PP sombreado idem" "$AIROOTFS/usr/local/share/applications/vkcubepp.desktop" 'NoDisplay=true'
file_hasnt "fábrica v165: o rate-mirrors SAIU da ceifa da lista (dependência do cachyos-rate-mirrors)" "elite/packages.remove" '^rate-mirrors$'
file_has "grub v165: o TEMA DE EMERGÊNCIA embutido no pacote (fundo sólido, zero imagem, fontes pf2 24/32)" "$AIROOTFS/usr/local/share/elite/grub-fallback/theme.txt" 'FALLBACK OFFLINE'
file_exists "grub v165: a fonte pf2 24 do fallback" "$AIROOTFS/usr/local/share/elite/grub-fallback/dejavu_sans_24.pf2"
file_exists "grub v165: a fonte pf2 32 do fallback" "$AIROOTFS/usr/local/share/elite/grub-fallback/dejavu_32.pf2"
file_has "grub v165: o fallback veste quando o tema do criador não pode (o boot nunca fica sem tema)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'grub-fallback'
file_has "grub v165: a queda pacman ADIA com o db.lck no chão (o worker da fronteira é quem tenta)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'a queda pacman ADIA'
file_has "grub v165: o AUTO-CURATIVO na própria atualização (o worker elite-grub-restaura reinstala FORA do db.lck)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'elite-grub-restaura'
file_has "build v165: o tema de emergência viaja no package() do molde" ".ci/build.sh" 'MOLDE[grubfb_install]'
file_has "build v164: o input.conf viaja no pacote com o mestre para o reconcile" ".ci/build.sh" 'usr/local/share/elite/bluetooth/input.conf'
file_has "io v159: o HD MECÂNICO veste BFQ (a latência justa do desktop sob carga de I/O — o juízo da bancada)" "$AIROOTFS/etc/udev/rules.d/60-elite-iosched.rules" 'ATTR{queue/rotational}=="1", ATTR{queue/scheduler}="bfq"'
file_absent "io v159: a regra 99-elite-io de era MORREU (um dono por lei — o 60-* veste antes dos defaults)" "$AIROOTFS/etc/udev/rules.d/99-elite-io.rules"
file_has "build v159: a regra nova viaja no pacote (o molde kmod_install)" ".ci/build.sh" 'files/etc/udev/rules.d/60-elite-iosched.rules' 
file_has "gtk: os botões de janela nascem À DIREITA (a lei da casa no GTK3)" "$AIROOTFS/etc/skel/.config/gtk-3.0/settings.ini" 'gtk-decoration-layout=:minimize,maximize,close'
file_has "gtk: os botões de janela nascem À DIREITA (idem GTK4)" "$AIROOTFS/etc/skel/.config/gtk-4.0/settings.ini" 'gtk-decoration-layout=:minimize,maximize,close'
file_has "dose: o pacman_agil sobe para 10 downloads paralelos (o -Syu ágil E151)" "$AIROOTFS/usr/local/bin/elite-dose" 'ParallelDownloads = 10'
file_has "dose: a limpeza do cache antigo após a dose (paccache -rk1)" "$AIROOTFS/usr/local/bin/elite-dose" 'cache_enxuga'
file_has "iso: o NoExtract poda doc/man/gtk-doc na ISO (o apply-overlay)" "scripts/apply-overlay.sh" 'usr/share/doc/*'
file_has "iso: a compressão da ISO é zstd alto (o profiledef)" "scripts/apply-overlay.sh" 'COMPRESSION="zstd"'
# ══ 1.0-107.2 — A AUDITORIA DA ESTEIRA (o canal testing × stable, o cache
#    máximo do cargo e a promessa E103.1 vestida de verdade) ══
file_has "iso: a compressão CALIBRADA -15 -T0 -b 512K (1.0-107.1 — o -19 pagava CPU máxima pelos últimos 2%)" "scripts/apply-overlay.sh" 'COMPRESSION_OPTIONS=(-15 -T0 -b 512K)'
file_has "canal: o gatilho do Canal veste o main DE VERDADE (a promessa E103.1 — o typo 'ain]' da E43 nunca casava nada e o GitHub ignorava o filtro inválido)" ".github/workflows/publish-packages.yml" 'branches: [main]'
file_has "canal: o cache MÁXIMO do cargo (target + registry/git juntos, chave por Cargo.lock)" ".github/workflows/publish-packages.yml" 'crates/.cargo-home'
# shellcheck disable=SC2088  # E195-b T3 — a agulha é LITERAL (o caminho do runner escrito no yml — grep não expande tilde por DESÍGNIO)
file_has "suite: o cache máximo no host (o registry do runner entra no MESMO cache)" ".github/workflows/tests.yml" '~/.cargo/registry'
file_has "build.sh: o CARGO_HOME do container (o registry/git moram no repo montado — o download das crates paga 1x)" ".ci/build.sh" 'CARGO_HOME="/work/crates/.cargo-home"'
file_has "lock: o blur é CACHE por evento (wall-blur.png — zero blur por lock)" "$AIROOTFS/usr/local/bin/craft-lock" 'wall-blur.png'
# 1.0-108 — O MAPEAMENTO INSTANTÂNEO SEM PISCADA PRETA (a evidência do rig
# 1.0-107.3: o lock nascia com uma piscada preta — o fade-in de era cobria
# o primeiro frame antes do wallpaper):
# 1.0-109 — A AUDITORIA DAS FLAGS REAIS (a evidência do dump 1.0-108:
# o idle.log registrou 'lock não nasceu em 15s — réu: o lock não mapeou'
# porque o --immediate de 1.0-108 virou INTEIRO deprecated no hyprlock
# novo (sem valor o parser morre) e o no_fade_in SAIU das chaves válidas
# — o juiz agora é o --help do PRÓPRIO binário instalado):
file_has "lock: o juiz das flags é o --help do PRÓPRIO binário instalado" "$AIROOTFS/usr/local/bin/craft-lock" 'hyprlock_flags()'
file_has "lock: o --no-fade-in só nasce quando o binário o conhece" "$AIROOTFS/usr/local/bin/craft-lock" 'case "$_ajuda" in *--no-fade-in*) HYPRFLAGS+=(--no-fade-in) ;; esac'
file_has "lock: o --grace 0 das versões novas com a queda honesta para o --immediate bool de era" "$AIROOTFS/usr/local/bin/craft-lock" '*--grace*) HYPRFLAGS+=(--grace 0)'
file_has "lock: os DOIS caminhos vestem as flags auditadas" "$AIROOTFS/usr/local/bin/craft-lock" 'hyprlock "${HYPRFLAGS[@]}" -c "$conf" 9>&-'
file_hasnt "lock: NENHUMA flag de era hard-coded (o réu do 'não mapeou' morre)" "$AIROOTFS/usr/local/bin/craft-lock" 'hyprlock --immediate'
file_hasnt "lock: a chave no_fade_in SAIU do conf (inválida nas versões novas — o parser aborta)" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'no_fade_in ='
file_has "lock: o conf veste SÓ chaves válidas em toda a família (hide_cursor)" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'hide_cursor = true'
file_has "lock: o conf mestre veste fade_on_empty = false (o campo não pisca)" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'fade_on_empty = false'
# 1.0-109 — O CHÃO GARANTIDO: a regra polkit viaja COMO MESTRE no
# pacote e o cinto do elite-post-upgrade o entrega ao rig vivo (a
# evidência do dump: o 49-elite.rules AUSENTE no rig instalado) e o
# tema de ícones é o que a MÁQUINA garante (Adwaita — o Fallback Oxygen
# do lxqt-policykit-agent no dump morre):
file_has "build.sh: o mestre polkit viaja no pacote (o cinto do post-upgrade)" "$BS" '/usr/local/share/elite/polkit/49-elite.rules'
file_has "post-upgrade: o cinto entrega o 49-elite.rules (ausente nasce · divergente renova)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_PK49_SRC="/usr/local/share/elite/polkit/49-elite.rules"'
file_has "post-upgrade: o cinto entrega com mode 0644 (a gramática do polkit)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'install -m644 "$_PK49_SRC" "$_PK49_DST"'
file_has "gtk F13: a COESÃO VISUAL TOTAL — o Papirus-Dark no GTK3 (o pacote viaja no depends da dose)" "$AIROOTFS/etc/skel/.config/gtk-3.0/settings.ini" 'gtk-icon-theme-name=Papirus-Dark'
file_has "gtk F13: a COESÃO VISUAL TOTAL — o Papirus-Dark no GTK4" "$AIROOTFS/etc/skel/.config/gtk-4.0/settings.ini" 'gtk-icon-theme-name=Papirus-Dark'
file_hasnt "gtk F13: o Adwaita de era não volta aos mestres GTK" "$AIROOTFS/etc/skel/.config/gtk-3.0/settings.ini" 'gtk-icon-theme-name=Adwaita'
file_has "heal: o ícone GARANTIDO veste a AUSÊNCIA no home (a escolha do dono vence)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'cura_gtk'
file_has "heal: o guard do ícone só veste a linha AUSENTE (idempotente)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'gtk-icon-theme-name='
# o craft-suspend espera o lock VIVO antes do freeze (a diretriz da dose):
file_has "suspend: o pgrep -x hyprlock confirma o lock ativo ANTES do systemctl suspend" "$AIROOTFS/usr/local/bin/craft-suspend" 'pgrep -x hyprlock'
file_has "lock: o cache STALE não segura o map (o ffmpeg renasce DESAPEGADO em setsid)" "$AIROOTFS/usr/local/bin/craft-lock" 'blur_fresco'
file_has "lock: o blur_passes=0 é LEI SEMPRE (nenhuma passada lenta antes do map)" "$AIROOTFS/usr/local/bin/craft-lock" 'blur_passes = 0|"'
# 1.0-110 T3 — o Suspender veste o VERBO NATIVO do E188 (o fallback é o
# craft-suspend quando o daemon está ausente):
file_has "idle v174: Suspender usa o verbo nativo do daemon" "$AIROOTFS/usr/local/bin/craft-idle" 'elite-daemon suspend'
file_has "idle v174: Suspender mantém o fallback de craft-suspend" "$AIROOTFS/usr/local/bin/craft-idle" 'craft-suspend >/dev/null 2>&1 &'
file_has "idle v174: Encerrar sessão usa o logout ordeiro" "$AIROOTFS/usr/local/bin/craft-idle" 'exec craft-logout'
# 1.0-108 — O CRAFT-SUSPEND (a ordem do dono: a superfície do lock MAPEADA
# antes do systemctl suspend):
file_exists "suspend: o craft-suspend mora na casa" "$AIROOTFS/usr/local/bin/craft-suspend"
file_has "suspend: o ciclo espera o hyprlock VIVO (pgrep no /proc)" "$AIROOTFS/usr/local/bin/craft-suspend" 'pgrep -x hyprlock'
file_has "suspend: o assento de 400ms da superfície (a lei do lock_mapeado do daemon)" "$AIROOTFS/usr/local/bin/craft-suspend" 'sleep 0.4'
file_has "suspend: o teto honesto de 3s pela superfície" "$AIROOTFS/usr/local/bin/craft-suspend" 'lt 30'
file_has "suspend: o craft-idle veste o craft-suspend no Suspender agora" "$AIROOTFS/usr/local/bin/craft-idle" 'craft-suspend'
# 1.0-108 — O CRAFT-LOGOUT (o encerrar ORDEIRO: daemon → superfícies →
# agentes, o fóssil do chão varrido antes do labwc --exit):
file_exists "logout: o craft-logout mora na casa" "$AIROOTFS/usr/local/bin/craft-logout"
file_has "logout: o ORQUESTRADOR cai primeiro (quem respawnava a família)" "$AIROOTFS/usr/local/bin/craft-logout" 'encerra elite-daemon'
file_has "logout: as SUPERFÍCIES caem na ordem (barra e dock)" "$AIROOTFS/usr/local/bin/craft-logout" 'encerra craft-bar-rs craft-dock-rs'
file_has "logout v156→170.3: os AGENTES auxiliares caem no fim (central, OSD, polkit, portal, automount, wallpaper — F4: o comm TRUNCADO do agente casa; v156: o par cliphist/wl-paste deixou de ser residente; v170.3: o portal xdg-desktop-por entra na vassoura)" "$AIROOTFS/usr/local/bin/craft-logout" 'encerra swaync swayosd-server lxqt-policykit- xdg-desktop-por udiskie swaybg'
file_has "logout: o fóssil de /run é varrido ANTES do labwc --exit" "$AIROOTFS/usr/local/bin/craft-logout" 'exec labwc --exit'
file_hasnt "logout: o labwc --exit NU não volta ao menu da casa" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'command="labwc --exit"'
# 1.0-108 — OS 120 Hz NO ARRANQUE (o craft-display apply NÃO-BLOQUEANTE na
# thread própria do arranque do elite-daemon session, sempre que houver
# perfil salvo — o do_apply reconcilia: sem conf = no-op silencioso):
file_has "display: o arranque do session re-aplica o perfil do monitor (a thread do boot frio)" "crates/elite-daemon/src/main.rs" 'fn thread_display_boot'
file_has "display: o apply da thread é o craft-display da casa (não-bloqueante na própria thread)" "crates/elite-daemon/src/main.rs" 'let ok = Command::new("/usr/local/bin/craft-display")'

# ══ E151-d — AS SKILLS PERMANENTES E A LEI DE ENTRADA ══
file_exists "skills: a filosofia extrema é guia permanente (05)" "docs/skills/05-filosofia-extrema.md"
file_exists "skills: a UI/UX obsidiana é guia permanente (06)" "docs/skills/06-ui-ux-gtk4-wayland.md"
file_has "skills: a LEI DE ENTRADA (ler docs/skills antes de editar)" "docs/skills/README.md" 'A LEI DE ENTRADA'
file_has "agents: ler docs/skills/ antes de qualquer código de UI/tema (a fundação visual é lei de entrada)" "AGENTS.md" 'docs/skills/'
file_has "skills 06: a superfície obsidiana ÚNICA documentada" "docs/skills/06-ui-ux-gtk4-wayland.md" 'rgba(13, 13, 18, 0.96)'
file_has "skills 05: o automount do arranque limpo nomeado na filosofia (1.0-108)" "docs/skills/05-filosofia-extrema.md" 'arranque limpo'
file_absent "ci PR1: a manutenção agendada não duplica os gates de PR/release" ".github/workflows/maintenance.yml"

# ══ E106/5b — A CURA DO BOOT + O GREETER pt_BR DA CASA (o journal do rig:
#      coolercontrold/liqctld, o portal sem RealtimeKit, o sddm em inglês
#      sem cursor; snapper/grub-btrfsd só no btrfs; sensores da diretriz) ══
file_has "greeter elite: a ficha do tema nomeia o Theme-Id" "$AIROOTFS/usr/share/sddm/themes/elite/metadata.desktop" 'Theme-Id=elite'
file_has "greeter elite: o Main.qml é pt_BR (Bem-vindo!)" "$AIROOTFS/usr/share/sddm/themes/elite/Main.qml" 'text: "Bem-vindo!"'
file_has "greeter elite: o rótulo do usuário é pt_BR" "$AIROOTFS/usr/share/sddm/themes/elite/Main.qml" 'text: "Usuário"'
file_has "greeter elite: o rótulo da senha é pt_BR" "$AIROOTFS/usr/share/sddm/themes/elite/Main.qml" 'text: "Senha"'
file_has "greeter elite: o botão de entrada é Entrar" "$AIROOTFS/usr/share/sddm/themes/elite/Main.qml" 'text: "Entrar"'
file_has "greeter elite: o suspender é pt_BR" "$AIROOTFS/usr/share/sddm/themes/elite/Main.qml" 'text: "Suspender"'
file_has "greeter elite: a data do topo usa o locale pt_BR nativo" "$AIROOTFS/usr/share/sddm/themes/elite/Main.qml" 'Qt.locale("pt_BR")'
file_has "greeter elite: o login fala com o sddm (sessão incluída)" "$AIROOTFS/usr/share/sddm/themes/elite/Main.qml" 'sddm.login('
file_has "greeter elite: o desligar fala com o sddm" "$AIROOTFS/usr/share/sddm/themes/elite/Main.qml" 'sddm.powerOff()'
file_has "greeter elite: o conf da casa veste o tema" "$AIROOTFS/etc/sddm.conf.d/elite.conf" 'Current=elite'
file_has "greeter elite: o cursor veste o Bibata NO VALOR (o Adwaita de era morto — a F13 comentou e a F14 veste; 1.0-108 → 1.0-133)" "$AIROOTFS/etc/sddm.conf.d/99-elite.conf" 'CursorTheme=Bibata'
file_hasnt "greeter elite: UM dono por chave (kde_settings sem a chave de tema)" "$AIROOTFS/etc/sddm.conf.d/kde_settings.conf" 'Current='
file_hasnt "greeter elite: UM dono por chave (kde_settings sem a chave de cursor)" "$AIROOTFS/etc/sddm.conf.d/kde_settings.conf" 'CursorTheme='
file_has "greeter elite: o Main.qml viaja no pacote (mestre sddm/elite)" "$BS" '/usr/local/share/elite/sddm/elite/Main.qml'
file_has "greeter elite: o drop-in elite.conf viaja no pacote" "$BS" '/usr/local/share/elite/sddm/elite.conf'
file_has "post-upgrade: o tema elite chega ao rig vivo (cmp manda)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/usr/share/sddm/themes/elite'
file_has "post-upgrade: as chaves antigas saem do kde_settings vivo (UM dono)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/^CursorTheme=/d'
file_has "coolercontrol: o liquidctl fecha quando o pacote não existe" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'liquidctl_integration = false'
file_has "coolercontrol: a cura SÓ desce sem o pacote liquidctl (o AIO do dono é respeitado)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'pacman -Qq liquidctl'
file_has "coolercontrol: a transação segue a mesma mão única (guard do pacman)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'pacman -Qq liquidctl'
file_has "rtkit: o daemon do RealtimeKit habilitado na dose (o portal sem choro)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'rtkit-daemon.service'
file_line_exact "packages.add: rtkit no boot (a prioridade realtime do áudio)" "$PKG" 'rtkit'
file_line_absent "packages v175: o goverlay SAIU da fábrica (a perícia do dump-174 §1: o pacote é ISO-only e NUNCA chegou ao rig — a GUI da casa é o elite-mangohud)" "$PKG" '^goverlay$'
file_line_exact "sensores: o candidato Nuvoton no rol da fábrica" "$AIROOTFS/etc/modules-load.d/elite-sensors.conf" 'nct6775'
file_line_exact "sensores: o candidato ITE no rol da fábrica" "$AIROOTFS/etc/modules-load.d/elite-sensors.conf" 'it87'
# E190 T1 — O VENDOR DECIDE O TERMÔMETRO: o termômetro da casa CERTA é
# autoloadado pelo udev (AMD k10temp · Intel coretemp) e o da casa ERRADA
# NUNCA é convidado pela fábrica — a sonda da dose pergunta o cpuinfo
file_line_absent "sensores: o k10temp NÃO é linha de fábrica (autoload do udev em AMD — E190)" "$AIROOTFS/etc/modules-load.d/elite-sensors.conf" 'k10temp'
file_line_absent "sensores: o coretemp NÃO é linha de fábrica (autoload do udev em Intel — E190)" "$AIROOTFS/etc/modules-load.d/elite-sensors.conf" 'coretemp'
file_has "sensores: o termômetro AMD nunca carrega em Intel e vice-versa (o vendor do cpuinfo decide — E190)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'vendor_id[[:space:]]*:[[:space:]]*AuthenticAMD'
file_has "sensores: a sonda da dose prova contra o hwmon vivo" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/sys/class/hwmon'
file_has "snapshot: o findmnt na raiz decide (a lei do btrfs)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'findmnt -n -o FSTYPE /'
file_has "snapshot: o config do root nasce guardado (idempotente)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/etc/snapper/configs/root'
file_has "snapshot: grub-btrfsd ligado SÓ no btrfs" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'grub-btrfsd.service'
file_has "snapshot: snapper-cleanup.timer vigiado no btrfs" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'snapper-cleanup.timer'


# ══ 1.0-107 — CONSOLIDAÇÃO, ESTABILIDADE E POLIMENTO (a dose nova) ══
# §2 — O BOOT DA SESSÃO: o ambiente Wayland no dbus/userd ANTES de tudo
file_has "boot: o dbus-update-activation-environment nasce ANTES da casa (o cold boot vazio morre)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'dbus-update-activation-environment --systemd'
file_has "boot: o XDG_CURRENT_DESKTOP=labwc:wlroots no ambiente exportado (a grafia da diretriz 1.0-108)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'XDG_CURRENT_DESKTOP=labwc:wlroots'
# §2 — O AGENTE POLKIT DA MÁQUINA (o lxqt primeiro, o polkit-gnome de queda)
file_has "polkit: a vaga sabe a máquina (o lxqt-policykit-agent é o agente da casa)" "crates/elite-daemon/src/supervise.rs" '/usr/bin/lxqt-policykit-agent'
file_has "polkit: o polkit-gnome clássico é a queda honesta" "crates/elite-daemon/src/supervise.rs" '/usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1'
# §2 — O DONO ÚNICO DO SWAYNC (a volta da central sem o crash-loop)
# E195 T1 — as FLAGS LONGAS E EXPLÍCITAS: a vaga aponta --config E
#      --style nos arquivos do $HOME entregues ANTES do fork (nenhuma
#      leitura implícita do binário — o 'COULD NOT FIND CSS FILE!' morre)
file_has "swaync: a vaga supervisionada sobe com --config E --style (o CSS EXISTENTE, E195 T1)" "crates/elite-daemon/src/supervise.rs" 'swaync --config {conf} --style {css}'
file_has "swaync: o gate é o nome org.freedesktop.Notifications no bus (a casa não soma centros)" "crates/elite-daemon/src/supervise.rs" 'org.freedesktop.Notifications'
file_has "swaync: o unit do systemd --user MASCARADO na dose (o start-limit-hit morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl --global mask swaync.service'
file_exists "swaync: a mask /etc/systemd/user/swaync.service → /dev/null na árvore (o pacote carrega)" "$AIROOTFS/etc/systemd/user/swaync.service"
file_has "swaync: o craft-rice entrega a pele na AUSÊNCIA (o presente é do dono)" "$AIROOTFS/usr/local/bin/craft-rice" 'swaync_skin'
file_has "swaync: o sync_skel entrega a central ao rig vivo (F33: o launcher de era saiu da lista, o xdg-desktop-portal-wlr entrou)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'gtk-3.0 gtk-4.0 nwg-drawer swayosd swaync fastfetch xdg-desktop-portal-wlr'
file_line_exact "packages.add: swaync volta com dono único (a central da casa)" "$PKG" 'swaync'
# §3 — SDDM: estabilidade técnica (o visual nativo segue)
file_has "sddm: InputMethod vazio (o stub qtvirtualkeyboard morre — o dono é o 99-elite.conf)" "$AIROOTFS/etc/sddm.conf.d/99-elite.conf" 'InputMethod='
file_has "sddm: ReuseSession=false (o logout/login nasce sessão limpa)" "$AIROOTFS/etc/sddm.conf.d/elite.conf" 'ReuseSession=false'
# §4 — O SELETOR NÃO-BLOQUEANTE
file_has "pick F35: cada pedido é UM processo sobre a MESMA janela do seletor universal (o --pauta no --prompt do título)" "$AIROOTFS/usr/local/bin/craft-pick" '"$CHOOSER" --pauta --prompt "$TITULO"'
file_has "pick: o TERM do assassino desce ao filho do seletor (zero zumbi pendurado — a escola do is-active do pick de era)" "$AIROOTFS/usr/local/bin/craft-pick" '_ck_repasse'
# §5 — OS WAKEUPS ESPÚRIOS POR PADRÃO (a família inteira, a mão do dono no allowlist)
file_hasnt "acpi: a família FIXA de era não volta (a LEI PURA 1.0-108: TODO *enabled fora da allowlist dorme)" "$AIROOTFS/usr/local/bin/elite-acpi-wakeup" 'XHC*|PTXH|GPP*|GP[0-9]*|X1[0-9]*|X1_[0-9]*'
file_hasnt "wake: o gate do teclado de era MORREU (o dongle fingidor o vencia)" "$AIROOTFS/usr/local/bin/craft-wake-guard" 'ctrl_tem_teclado'
file_hasnt "wake: a exceção de teclado USB morre com o fingidor (todo USB dorme)" "$AIROOTFS/usr/local/bin/craft-wake-guard" 'HID 01 na própria árvore'
file_has "wake: TODO o USB dorme na política nova (o despertar é da mão do dono universal — a lei PURA 1.0-108)" "$AIROOTFS/usr/local/bin/craft-wake-guard" 'despertar = power/sleep/PS2K/LID (a lei PURA 1.0-108'
# 1.0-107.2 — O ALLOWLIST UNIVERSAL (desktop E notebook em qualquer AMD/Intel)
file_has "acpi: o allowlist universal da mão do dono (PWRB/SLPB/PBTN/PS2K/LID)" "$AIROOTFS/usr/local/bin/elite-acpi-wakeup" 'MANTEM="PWRB SLPB PBTN PS2K LID"'
file_has "acpi: o cinto ARMA o allowlist dormindo de fábrica (a outra face da lei)" "$AIROOTFS/usr/local/bin/elite-acpi-wakeup" 'O CINTO DO DESPERTAR'
file_has "wake: a allowlist universal veste as DUAS grafias do power e o sleep físico" "$AIROOTFS/usr/local/bin/craft-wake-guard" 'MANTEM_ALLOW="PWRB SLPB PBTN PS2K LID"'
# §5 — A SEQUÊNCIA SEGURA DO SONO (hyprlock mapeado ANTES do wlopm --off)
file_has "sono: a espera da superfície do lock ANTES do apagar (a ordem da diretriz)" "crates/elite-daemon/src/idle.rs" 'fn lock_mapeado'
file_has "sono: o backoff do link DP/HDMI entre o wlopm --on e o recover (o amdgpu assenta)" "crates/elite-daemon/src/main.rs" 'from_millis(800)'
file_has "sono: o hyprlock renasce se morreu no sono (a tela nunca acorda nua)" "crates/elite-daemon/src/main.rs" 'não sobreviveu ao sono'
# §6 — O MODO DE JOGO MANUAL (o automático morreu inteiro)
file_hasnt "game: o watch morreu com o automático (a varredura contínua é dívida)" "$AIROOTFS/usr/local/bin/craft-game" 'gm_watch'
file_hasnt "game: o AUTO=1 morreu (o conf de era não é lido)" "$AIROOTFS/usr/local/bin/craft-game" 'AUTO='
file_hasnt "game: o filtro WINE_HELPER_PATS morreu (a heurística de /proc é de era)" "$AIROOTFS/usr/local/bin/craft-game" 'WINE_HELPER_PATS'
file_hasnt "game: o gm_whois morreu (a perícia de /proc do hook de era)" "$AIROOTFS/usr/local/bin/craft-game" 'gm_whois'
file_has "game F5→F23: o inibidor é do DAEMON (SÓ o alvo idle por fd — o portal recusa o sleep de era e o sono do dono segue LIVRE)" "crates/elite-daemon/src/game.rs" '"idle", "elite-daemon", "Modo de jogo ativo", "block"'
file_has "game: o item do menu diz o estado (Ativar/Desativar conforme o momento)" "$AIROOTFS/usr/local/bin/craft-game" 'Desativar modo de jogo'
file_hasnt "daemon: a varredura round() de /proc morreu (o scan é só o cliente GameMode)" "crates/elite-daemon/src/scan.rs" 'pub fn round'
file_hasnt "game.ini: o hook start de era não aponta mais pro craft-game" "$AIROOTFS/etc/gamemode.ini" 'craft-game hook'
# §7 — A VIGÍLIA COORDENADA (o idle.conf unificado)
file_has "idle: o Desativado zera OS DOIS (o preset escreve 0 — o sistema nunca dorme sozinho)" "$AIROOTFS/usr/local/bin/craft-idle" 'escreve 0'
file_has "idle v174: o manter acordado guarda apenas os dois tempos" "$AIROOTFS/usr/local/bin/craft-idle" 'PREV_LOCK_MIN=%s'
file_has "idle v174: o cartão oferece as cinco ações de sessão e energia" "$AIROOTFS/usr/local/bin/craft-idle" "'acao desligar')"
file_has "idle: o título veste o estado (trava E sono na mesma frase)" "$AIROOTFS/usr/local/bin/craft-idle" 'rotulo_estado'
file_has "daemon: a vigília honra o what COMPOSTO idle:sleep (split nos lados)" "crates/elite-daemon/src/idle.rs" "what.split(':')"
# §8 — O FEEDBACK HONESTO (cancelamento é silêncio, resumo é real)
file_has "tools: o cancelamento da senha é silêncio (rc 126/127 sem alarme falso)" "crates/craft-tools/src/bin/craft-update.rs" 'rc == 126 || rc == 127'
file_has "tools: o cancelamento da limpeza é silêncio idem" "crates/craft-tools/src/bin/craft-clean.rs" 'rc == 126 || rc == 127'
file_has "dose: o censo checkupdates veste o resumo REAL (N pacotes)" "$AIROOTFS/usr/local/bin/elite-dose" 'checkupdates'
file_has "dose: a conclusão notifica com o N e o conselho de reboot SÓ no kernel novo" "$AIROOTFS/usr/local/bin/elite-dose" 'Elite: atualização concluída'
file_has "clean: o resumo real notificado à sessão (o total liberado em MiB/GB)" "$AIROOTFS/usr/local/bin/elite-clean" 'Total liberado'
# §9 — O RELÓGIO SEM TOOLTIP (o calendário é do clique)
file_has "bar: o tooltip do relógio morre (o calendário é EXCLUSIVO do clique)" "crates/craft-bar-rs/src/ui.rs" 'set_has_tooltip(false)'
# §9 — a rede reavaliada no retorno do sono (sem travar o módulo)
file_has "rede E195→E200 F2: o despertar da rede é POR EVENTO da PILHA NATIVA (iwd+networkd — o fork nmcli morreu com o NM, o ConnMan aposentou; F20/E33: o papel não anuncia quem saiu)" "crates/elite-daemon/src/main.rs" 'RE-VERIFICA os links NO'
# ── 1.0-109 Etapa 2 — O TERMINAL INTELIGENTE (a diretriz §2.4: o card
#    fastfetch enxuto na abertura + os verbos rápidos em português)
# o fastfetch é DEPENDÊNCIA DURA do pacote (a instalação da dose é o depends)
file_has "pkg E200→F13→F16→F29→v153: o depends da dose (a suíte da forma final — o firefox de [extra], o papirus-icon-theme da coesão, o pacman-contrib do paccache, o cinto E75.1 do bounty: wireplumber/libpulse/playerctl/swayosd/brightnessctl e o par F16: sbctl do guiado + gnome-keyring do Secret Service, na MESMA transação; F29: o gamemode do ouvidor D-Bus; F33: o gpu-screen-recorder do seletor do portal — o archcraft-grub-theme aposentou com o tema EMBARCADO; v156: o cliphist aposentou com o W-v)" ".ci/build.sh" 'papirus-icon-theme pacman-contrib wireplumber libpulse playerctl swayosd brightnessctl sbctl gamemode gnome-keyring inotify-tools rtkit wl-clipboard power-profiles-daemon)'
# 1.0-109 — A CURA DA RUN 46097816510 (a lição E75.1 de novo: o makepkg
# do container confere o depends contra o AMBIENTE DE BUILD — sem o
# pacote no cinto do preflight, o canal morre em 'Missing dependencies')
file_has "ci: o fastfetch no cinto do container (o ramos do canal — a lição E75.1 provada de novo)" ".ci/build.sh" 'xorg-xhost xorg-xauth blueman fastfetch'
# E195 T2 — o CONNMAN veste o cinto do container (o nm-applet de era
#      morreu com o NetworkManager inteiro da casa)
file_has "ci E195: o connman no cinto do container (o dono novo do link — repo oficial [extra])" ".ci/build.sh" 'connman'
# o card enxuto: os módulos de era (host/packages/shell/colors) saem
file_has "fetch: o card da casa veste o módulo de disco na RAIZ (o juízo da diretriz §2.4)" "$AIROOTFS/usr/local/share/elite/fastfetch/config.jsonc" '"type": "disk"'
file_hasnt "fetch: o card de 17 módulos morre (o packages/shell de era saem — o card é enxuto)" "$AIROOTFS/usr/local/share/elite/fastfetch/config.jsonc" '"packages"'
file_hasnt "fetch: o bloco de cores de era sai (o retrato é minimalista)" "$AIROOTFS/usr/local/share/elite/fastfetch/config.jsonc" '"colors"'
# o preset no skel + a entrega ao rig vivo (a dose veste quem já nasceu)
file_exists "fetch: o preset do card no skel (as instalações novas nascem com ele)" "$AIROOTFS/etc/skel/.config/fastfetch/config.jsonc"
file_has "heal: o cura_fetch entrega o MESTRE do pacote ao home AUSENTE (o skel do rig é da época da instalação)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'cura_fetch'
file_has "heal: o card entregue é o mestre do pacote (sempre corrente na dose)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" '/usr/local/share/elite/fastfetch/config.jsonc'
file_has "post: o sync_skel veste o fastfetch (a mesma escola das outras peles — sem o launcher de era)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'gtk-3.0 gtk-4.0 nwg-drawer swayosd swaync fastfetch xdg-desktop-portal-wlr'
# o GUARDA TRIPLO (a diretriz: scripts, pipes, subshells e testes nunca recebem saída extra)
file_has "zsh: o guarda julga o shell INTERATIVO (o $- da diretriz — o pipe nunca vira card)" "$AIROOTFS/etc/skel/.zshrc" '[[ $- == *i* ]] && [ -t 1 ]'
file_has "zsh: a fuga honesta ELITE_NO_FETCH nasce (a diretriz da Etapa 2)" "$AIROOTFS/etc/skel/.zshrc" 'ELITE_NO_FETCH'
file_has "tune: a injeção da saudação veste o guarda novo nas homes vivas" "$AIROOTFS/usr/local/bin/elite-tune" 'elite-verbos-2'
# os verbos rápidos em português (ninguém memoriza craft-*)
file_has "zsh: o verbo ajuda abre o mapa da casa" "$AIROOTFS/etc/skel/.zshrc" "alias ajuda='craft-help'"
file_has "zsh: o verbo saude abre o doutor da casa" "$AIROOTFS/etc/skel/.zshrc" "alias saude='craft-doctor'"
file_has "zsh: o verbo atualizar abre a dose" "$AIROOTFS/etc/skel/.zshrc" "alias atualizar='craft-update'"
file_has "zsh: o verbo limpar abre a limpeza" "$AIROOTFS/etc/skel/.zshrc" "alias limpar='craft-clean'"
file_has "zsh E195: o verbo rede abre a porta ÚNICA da casa (elite-abre-rede)" "$AIROOTFS/etc/skel/.zshrc" "alias rede='elite-abre-rede'"
file_has "zsh: o verbo jogo abre o painel do modo de jogo" "$AIROOTFS/etc/skel/.zshrc" "alias jogo='craft-game'"
file_has "zsh: o verbo monitores abre o wdisplays" "$AIROOTFS/etc/skel/.zshrc" "alias monitores='wdisplays'"
# a linha única sutil abaixo do retrato
file_has "hello: a LINHA ÚNICA dos verbos rápidos abaixo do retrato (a diretriz: uma linha sutil)" "$AIROOTFS/usr/local/bin/craft-hello" 'Comandos rápidos: ajuda · saude · atualizar · limpar · rede · jogo'
file_hasnt "hello: o pointer de 3 linhas de era morre (a versão/dose não é notícia do card)" "$AIROOTFS/usr/local/bin/craft-hello" 'última dose'
# ── 1.0-109 Etapa 2 — O RÓTULO CURTO, OS GRUPOS DA FAIXA E O TEXTO HONESTO
#    (a diretriz §2.3: Auto-suspensão de 14 caracteres SEM truncar; a
#    direita em BLOCOS Mídia · Hardware · Sessão; o atualizador com o
#    resumo REAL dos pacotes antes de aplicar)
file_has "menu v174: Sessão é a entrada única para sessão e energia" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" '<menu id="elite-sessao" label="Sessão">'
file_hasnt "menu: o rótulo longo Trava automática de era morre (16 caracteres truncavam na largura monoespaçada)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" '<item label="Trava automática">'
# 1.0-110 T3 — o rótulo CURTO do §2.3 era do BLOCO LEGADO que morreu com
# o cardápio enxuto (o Auto-suspensão mora no craft-idle — o ✓ de 1.0-110
# marca a opção SALVA lá)
file_hasnt "bar: o rótulo longo Trava automática morre no menu da barra" "crates/craft-bar-rs/src/ui.rs" '"Trava automática"'
file_has "css: o divisor sutil dos grupos da faixa na folha mestra (Mídia · Hardware · Sessão)" "crates/elite-core/assets/theme.css" '#barbox separator'
file_has "bar: o divisor ENTRE mídia e hardware (a direita em BLOCOS)" "crates/craft-bar-rs/src/ui.rs" 'dir.append(&separa_grupo())'
file_has "tools v174: o texto direto do atualizador" "crates/craft-tools/src/bin/craft-update.rs" '1/2 · Sincronizando repositórios e procurando atualizações…'
file_hasnt "tools: o texto mentiroso de era morre (a senha é do diálogo do polkit)" "crates/craft-tools/src/bin/craft-update.rs" 'digite sua senha para continuar'
file_has "tools: o resumo dos pacotes ANTES de aplicar (pacman -Qu sem elevação)" "crates/craft-tools/src/bin/craft-update.rs" '"-Qu"'
# ── 1.0-109 Etapa 2 — O PLAYER DE MÍDIA MINIMALISTA E REATIVO (a
#    diretriz §2.2: o pill único 100% interativo, o ciclo de vida pelo
#    NameOwnerChanged < 200ms, o ícone de AÇÃO e o filtro anti-ruído)
file_hasnt "bar: o botão avulso ⏭ de era MORREU (o pill único reina — zero botões extras)" "crates/craft-bar-rs/src/ui.rs" 'btn_next'
file_hasnt "css: a pele do assento avulso de era sai da folha mestra" "crates/elite-core/assets/theme.css" '#nextbtn {'
file_has "bar: o scroll do pill com o DEBOUNCE (a diretriz: sem salto duplo — E195-b T2 veste os 300ms da simetria)" "crates/craft-bar-rs/src/ui.rs" 'from_millis(300)'
file_has "bar: o nome AMIGÁVEL do app (org.mpris...brave.instance15578 → 'Brave')" "crates/craft-bar-rs/src/state.rs" 'fn nome_amigavel'
file_has "bar F27: o tooltip com a LEGENDA DOS GESTOS (§2.2.5 — o direito promete o foco da janela do player)" "crates/craft-bar-rs/src/state.rs" 'Clique: Play/Pause · Scroll: Faixa · Dir.: focar a janela do player'
file_hasnt "bar: o tooltip NUNCA fala o nome técnico do bus (o org.mpris morre)" "crates/craft-bar-rs/src/state.rs" 'org.mpris.MediaPlayer2.brave.instance15578 (pausado)'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "daemon: o MERGE com o cache da faixa (a cura do ícone travado — o sinal parcial)" [crates/elite-daemon/src/mpris.rs: fn funde_track]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "daemon: o FILTRO dos títulos genéricos da diretriz (WhatsApp/Audio/Voice message)" [crates/elite-daemon/src/mpris.rs: mensagem de voz]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "daemon: o TETO do áudio curto em µs (60s — o mpris:length da ficha)" [crates/elite-daemon/src/mpris.rs: TETO_CURTO_US: i64 = 60_000_000]
file_has "daemon: a ficha da faixa lida (mpris:length + CanGoNext/CanGoPrevious)" "crates/elite-daemon/src/mpris.rs" '"CanGoNext"'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "daemon: a faixa do nome MORTO morre JUNTO (NameOwnerChanged limpa o cache)" [crates/elite-daemon/src/mpris.rs: A FAIXA DO NOME MORTO MORRE JUNTO]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "daemon: a preferência do TOCANDO (o pausado não rouba o assento de quem toca)" [crates/elite-daemon/src/mpris.rs: NÃO ROUBA O ASSENTO DE QUEM TOCA]
# ── 1.0-109 Etapa 2 — A ESCADA DE CAMADAS WAYLAND (a diretriz §2.1: os
#    menus da dock e os popups da barra vestem a camada Overlay — SEMPRE
#    acima da gaveta do craft-apps, que mora na camada top do layer-shell)
file_has "menu: a janela do menu veste a camada Overlay (a diretriz §2.1 — acima da gaveta top)" "crates/craft-tools/src/lib.rs" 'win.set_layer(gtk4_layer_shell::Layer::Overlay)'
file_has "menu: o teclado EXCLUSIVO do menu (o Esc é a porta do teclado — fecha imediato)" "crates/craft-tools/src/lib.rs" 'MenuCamada'
file_has "menu: a GUARDA DO PALCO (is-active FALSE = o clique foi PARA FORA — o menu desce)" "crates/craft-tools/src/lib.rs" 'o palco é de outro: o menu desce NO MESMO instante'
file_has "menu: o posicionamento pelas ÂNCORAS do layer-shell (nunca a janela comum absoluta)" "crates/craft-tools/src/lib.rs" 'pub fn posiciona_menu'
file_has "menu E195-b→F7→F8: a margem da base da dock é SÓ o RESPIRO_DOCK (o layer-shell já assenta a Overlay acima da zona exclusiva — o vão ~80px morre)" "crates/craft-tools/src/lib.rs" 'win.set_margin(gtk4_layer_shell::Edge::Bottom, RESPIRO_DOCK)'
file_has "css: a janela do menu veste a obsidiana com a borda sutil da casa" "crates/elite-core/assets/theme.css" '#menuwin {'
file_has "css: o botão do menu veste a escada do pick (repouso transparente · hover sobe UM degrau)" "crates/elite-core/assets/theme.css" '#menuwin button:hover'
file_has "css: o divisor sutil dos grupos do menu (a mesma régua do §2.3)" "crates/elite-core/assets/theme.css" '#menuwin separator'
# ── 1.0-109 Etapa 2 — O MENU DA DOCK VESTE A CAMADA (a diretriz §2.1:
#    o popover de era era FILHO da superfície top e a gaveta o cobria
#    inteiro; o menu agora é a janela Overlay do MenuCamada — e o clique
#    fora o desce SEM engolir o clique do ícone)
file_has "dock: o menu do direito é a JANELA DE CAMADA (o MenuCamada da fundação)" "crates/craft-dock-rs/src/ui.rs" 'fn abre_menu_dock'
file_has "dock: o conteúdo do menu do botão que chamou (Fixar/Desafixar + Nova janela + Fechar)" "crates/craft-dock-rs/src/ui.rs" 'fn monta_menu_dock'
file_has "dock: o Estado guarda o menu de camada (a MESMA janela, o conteúdo do act)" "crates/craft-dock-rs/src/ui.rs" 'menu: craft_tools::MenuCamada'
file_has "dock: o menu abre ATRÁS da mãe COM A SETA (a dock mora na BASE — o menu sobe e aponta o ícone que chamou — E194 T3)" "crates/craft-dock-rs/src/ui.rs" 'menu.abre_com_seta(btn, true,'
file_has "dock: O CLIQUE FORA SEM ENGOLIR — o gesto em CAPTURA na janela fecha o menu" "crates/craft-dock-rs/src/ui.rs" 'set_propagation_phase(gtk::PropagationPhase::Capture)'
file_has "dock v186: a Nova janela do menu desce a gaveta JUNTO pelo verbo único (a janela nova nasce À VISTA)" "crates/craft-dock-rs/src/ui.rs" 'fecha_overlays_cruzados(&st); // a gaveta desce JUNTO do fecho (§2.1)'
file_hasnt "dock: o PopoverMenu de era morre (o menu é a janela de camada — nada de popover filho)" "crates/craft-dock-rs/src/ui.rs" 'gtk::PopoverMenu::from_model'
file_hasnt "dock: o enterro do popover pendurado morre (não há popover filho de botão)" "crates/craft-dock-rs/src/ui.rs" 'fn dispensa_popovers'
file_has "apps: a gaveta mora na camada TOP (a flag -ovl que sobe NUNCA é passada)" "elite/airootfs/usr/local/bin/craft-apps" 'A GAVETA MORA NA CAMADA TOP'
file_has "apps: a invocação ÍNTEGRA sem -ovl e COM o -k de v179 (a gaveta é o degrau top do layer-shell; o keyboard on-demand devolve o A-Tab ao labwc)" "elite/airootfs/usr/local/bin/craft-apps" 'setsid nwg-drawer -k -fm thunar -term foot -is 64 -c 8 -spacing 16 -nocats'

# ── 1.0-110 Commit 1/2 — O MOTOR (a diretriz do dono: MPRIS em tempo
#    real, estado único de janelas, suspensão nativa, swaync à prova
#    de CSS, robustez de motor, reexec e boot −4,35s)
file_has "mpris: as DUAS threads independentes (o props bloqueante de era engolia o owner — pílula fantasma)" "crates/elite-daemon/src/mpris.rs" 'elite-mpris-owner'
file_has "mpris: o canal do refresco coalescido (a rajada de comandos vira UMA releitura)" "crates/elite-daemon/src/mpris.rs" 'REFRESCO_TX'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris: o FIM É FIM (Stopped OU faixa sem título fora do Playing = mídia ENCERRADA)" [crates/elite-daemon/src/mpris.rs: O FIM É FIM]
file_has "wayland: o estado ÚNICO de janelas (a corrida lista×MRU morre com UM Mutex)" "crates/elite-daemon/src/wayland.rs" 'janelas: Mutex<Janelas>'
file_has "wayland: o retry de 30s da vigília inibida (a cadeia nunca para)" "crates/elite-daemon/src/wayland.rs" 'arma_idle_ms(30_000, 0)'
file_has "wayland: o retry de 30s do sono inibido (a trava armada MANTIDA)" "crates/elite-daemon/src/wayland.rs" 'arma_idle_ms(30_000, 2)'
file_has "idle: a suspensão NATIVA (login1.Manager.Suspend — o journalctl do logind registra)" "crates/elite-daemon/src/idle.rs" 'pub fn suspende'
file_has "idle: a conexão zbus system COMPARTILHADA (proibido abrir por chamada)" "crates/elite-daemon/src/idle.rs" 'pub(crate) fn conn_system'
file_has "core: o verbo SUSPEND no bus (o item Suspender da barra e o craft-suspend mandam AQUI)" "crates/elite-core/src/lib.rs" 'Suspend,'
file_has "daemon: a porta curta suspend (o craft-suspend veste o caminho nativo)" "crates/elite-daemon/src/main.rs" 'Some("suspend") => {'
file_has "daemon: o reexec in-place no SIGUSR1 (mesmo PID, ELITE_LOCK_FD contínuo)" "crates/elite-daemon/src/main.rs" 'pub(crate) fn reexec_in_place'
file_has "daemon: o flock HERDADO do reexec (a instância renascida ADOTA o fd)" "crates/elite-daemon/src/supervise.rs" 'ELITE_LOCK_FD'
file_has "supervise: o swaync NUNCA sobe NU (o style.css nasce ATOMICAMENTE antes da vaga)" "crates/elite-daemon/src/supervise.rs" 'fn entrega_css_swaync'
file_has "supervise: o backoff EXPONENCIAL com teto (o crash-loop vira um pulso calado)" "crates/elite-daemon/src/supervise.rs" 'fn proximo_backoff'
file_has "core: a GUARDA DE SEQUÊNCIA do write_atomic (a atrasada nunca enterra a nova)" "crates/elite-core/src/persist.rs" 'fn write_atomic_seq'
file_has "daemon: o ENOBUFS ressincroniza o estado (áudio + display — nunca devolve estado velho)" "crates/elite-daemon/src/main.rs" 'RESSINCRONIZADO'
file_has "daemon: o despertar SEQUENCIAL deduplicado (recover bloqueante ANTES do apply)" "crates/elite-daemon/src/main.rs" 'Unlock+PrepareForSleep são O MESMO acordar'
file_has "bar: o volume COALESCIDO no scroll (a rajada vira UM wpctl com o total)" "crates/craft-bar-rs/src/ui.rs" 'fn acumula_volume'
file_has "dump: o LC_ALL=C da colheita (o free imprime Mem: — o parse nunca morre no pt_BR)" "crates/craft-dump-rs/src/main.rs" '.env("LC_ALL", "C")'
file_has "dump: a cabeça de output RECONHECIDA indentada (o falso-positivo DP-1 ausente morre)" "crates/craft-dump-rs/src/lib.rs" 'fn e_cabeca_output'
file_has "dump: o aviso do portal Inhibit é benigno CONHECIDO (nunca alarme falso)" "crates/craft-dump-rs/src/lib.rs" 'org.freedesktop.portal.Inhibit'
file_has "suspend: o craft-suspend veste o CAMINHO NATIVO primeiro (o verbo no bus)" "$AIROOTFS/usr/local/bin/craft-suspend" 'elite-daemon suspend'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris: o PAUSAR acorda a vigília (o contador renasce do zero)" [crates/elite-daemon/src/mpris.rs: PAUSOU: o relógio da vigília RENASCE]

# ══ E190 (1.0-110 · Commit 1/2) — O BOOT EXTREMO, A COLISÃO DO SWAYNC,
# ══ A SUSPENSÃO REAL, OS ZERO RESIDENTES LEGADOS E A PERSISTÊNCIA VIVA ══
# T1 — O BOOT EXTREMO (a auditoria do systemd-analyze do rig):
#       o probe é DA LIVE, o coolercontrold desacoplado, os serviços
#       sem ofício descem, o GRUB_TIMEOUT=2, o splash duplicado morre,
#       o noatime do btrfs veste a transação E o firstboot
file_has "boot E190: o probe da sessão é DA LIVE (ConditionPathExists=/run/archiso — o rig não paga o oneshot de 60s)" "$AIROOTFS/etc/systemd/system/elite-session-probe.service" 'ConditionPathExists=/run/archiso'
file_has "boot E190: o post-transaction desce o probe no instalado (o cinto da dose)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'elite-session-probe DESABILITADO+MASCARADO no instalado'
file_has "boot E190: o drop-in do coolercontrold desacoplado do caminho crítico (After=graphical.target)" "$AIROOTFS/etc/systemd/system/coolercontrold.service.d/10-elite-boot.conf" 'After=graphical.target'
file_has "boot E190→v160: o post-transaction muda a vaga do coolercontrold SÓ com marcador (graphical.target.wants — os 2,37s voltam pro dono)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'graphical.target.wants/coolercontrold.service'
file_has "boot E190: o choose-mirror MASCARADO no instalado (a ferramenta é da Live)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'choose-mirror DESABILITADO+MASCARADO no instalado'
file_has "boot E190: o NM-wait-online MASCARADO pela transação idem (E132 renova o manto)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'NetworkManager-wait-online DESABILITADO+MASCARADO'
file_has "boot E190: o wpa_supplicant DESABILITADO sem máscara (o ConnMan o ativa por demanda — o Wi-Fi segue)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'wpa_supplicant DESABILITADO do boot'
file_has "boot E190: o lvm2-monitor desce sem volume LVM (o vgs decide)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'lvm2-monitor DESABILITADO (nenhum volume LVM'
file_has "boot E190: o GRUB_TIMEOUT=2 no post-upgrade (o loader de 10s prendia 5,184s)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 's/^GRUB_TIMEOUT=.*/GRUB_TIMEOUT=2/'
file_has "boot E190: o GRUB_TIMEOUT=2 no tune firstboot (o espelho da instalação limpa)" "$AIROOTFS/usr/local/bin/elite-tune" 'GRUB_TIMEOUT=2'
file_has "boot E190: o splash DUPLICADO morre no post-upgrade (a dedup preserva a ordem)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'cmdline DEDUPADA'
file_has "boot E190: o splash DUPLICADO morre no tune idem (o contrato crava os DOIS lados)" "$AIROOTFS/usr/local/bin/elite-tune" 'cmdline DEDUPADA'
file_has "boot E190: o noatime do btrfs na pós-transação (backup .bak + findmnt --verify)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'findmnt --verify --fstab /etc/fstab.elite-noatime'
file_has "boot E190: o noatime do btrfs no firstboot (o espelho da ISO limpa)" "$AIROOTFS/usr/local/bin/elite-tune" 'noatime nas montagens btrfs'
file_has "boot E190: o fstab que NÃO valida é RESTAURADO (a dose nunca entrega fstab torto)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'findmnt --verify'
file_has "boot E190: a dedup dos módulos de sensor (nct6775 nunca carrega duas vezes)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'módulo duplicado saiu de'
# T2 — A COLISÃO D-BUS DO SWAYNC (o bars.log do rig: duas instâncias
#      juntas no login 15:36:38 → main.vala:60 SIGABRT):
file_has "swaync E190: a CEIFA do órfão antes da vaga (nenhum swaync de sessão passada)" "crates/elite-daemon/src/supervise.rs" 'fn ceifa_orfaos_swaync'
file_has "swaync E190: o config.json nasce ATÔMICO E VÁLIDO no MESMO gesto do CSS" "crates/elite-daemon/src/supervise.rs" 'fn entrega_conf_swaync'
file_has "swaync E190: o filho nasce com o G_DEBUG LIMPO (o fatal-warnings de era virava SIGABRT)" "crates/elite-daemon/src/supervise.rs" 'env_remove("G_DEBUG")'
file_has "swaync E190/E195: o comando é SEMPRE o par completo (--config E --style — o ramo meio vestido morreu)" "crates/elite-daemon/src/supervise.rs" 'let comando = format!("swaync --config {conf} --style {css}")'
# E195 T1 — a expurga da REDE LARGA: toda linha ativa com a palavra sai
file_has "swaync E190/E195: o autostart VIVO é EXPURGADO na dose (a linha de era colhida com backup)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'autostart $2 EXPURGADO'
file_has "swaync E195: a expurga é uma FUNÇÃO reutilizável com juízo de sintaxe (o if de era nunca quebra o dono)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'sh -n "$1"'
file_has "swaync E195: o LADO DO SISTEMA (/etc/xdg/labwc/autostart) é varrido também (o labwc lê os DOIS)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/etc/xdg/labwc/autostart'
file_has "swaync E195: o cinto da TRANSAÇÃO veste o mesmo expurgo (todo -Syu cruza a porta)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'EXPURGADO na transação'
# T3 — A SUSPENSÃO REAL (Lock + Suspend + Lock Screen ao despertar):
file_has "suspend E190: o verbo é Suspend(false) — o hardware dorme DE VERDADE (sem modo interativo)" "crates/elite-daemon/src/idle.rs" '"Suspend", &(false)'
file_has "suspend E190: a FOTO pré-sono no fluxo (o sink padrão gravado ANTES do mergulho)" "crates/elite-daemon/src/idle.rs" 'pub fn suspende'
file_has "suspend E190: o PLANO é LEI (a trava anti-regressão pura — o teste quebra antes do rig)" "crates/elite-daemon/src/idle.rs" 'pub fn plano_de_sono'
file_has "suspend E190: a MARCA de pós-sono carimbada no tmpfs da sessão" "crates/elite-daemon/src/idle.rs" 'pub fn marca_sono'
file_has "suspend E190: o acordar que só viu o Unlock veste a marca (o áudio volta à foto pré-sono)" "crates/elite-daemon/src/main.rs" 'a marca de pós-sono está FRESCA'
# T4 — ZERO RESIDENTES LEGADOS + A PERSISTÊNCIA VIVA + O DUMP PRECISO:
file_has "discos E190: o ouvidor UDisks2 do daemon (o automount por evento — o udiskie morre)" "crates/elite-daemon/src/discos.rs" 'org.freedesktop.UDisks2.Filesystem'
file_has "discos E190: o juízo puro da montagem (o disco do sistema NUNCA monta)" "crates/elite-daemon/src/discos.rs" 'pub fn deve_montar'
file_has "discos E190: o thread do daemon no ar (o mesmo desenho do NM por evento)" "crates/elite-daemon/src/main.rs" 'std::thread::spawn(discos::thread)'
file_has "blueman E190: o applet da bandeja AMORDAÇADO por usuário (o Bluetooth é da barra)" "$AIROOTFS/etc/skel/.config/autostart/blueman-applet.desktop" 'Hidden=true'
file_has "display E190: o ouvidor do wl_output NATIVO (a persistência por evento)" "crates/elite-daemon/src/wayland.rs" 'wl_output::Event::Mode'
file_has "display E190: o debounce TRAILING de 400ms (a rajada vira UM save-event)" "crates/elite-daemon/src/wayland.rs" 'from_millis(400)'
file_has "display E190: a janela de graça do arranque (a foto do boot NÃO é escolha)" "crates/elite-daemon/src/wayland.rs" 'fn arranque_recente'
file_has "display E190: o save-event na porta do craft-display (os gates de sempre vestem o evento)" "$AIROOTFS/usr/local/bin/craft-display" 'save-event)'
file_has "display E190: o wlr-randr calado no encerramento NUNCA sobrescreve o conf" "$AIROOTFS/usr/local/bin/craft-display" 'NADA grava (o conf do dono fica)'
file_has "display E190: o watch-save APOSENTADO com eco honesto (nunca mais laço)" "$AIROOTFS/usr/local/bin/craft-display" 'watch-save: APOSENTADO'
file_has "audio E190: o sink falso do Fifine AM8 nominado (o mic de gravação NUNCA é saída)" "crates/elite-daemon/src/audio.rs" 'alsa_output.usb-MV-SILICON_fifine_Microphone'
file_has "dump E190: o ntsync do KERNEL VIVO (o módulo ou o device provam SEM o token do grub)" "crates/craft-dump-rs/src/lib.rs" 'pub fn ntsync_presente'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E190: a pílula em carnes vivas (o fundido preserva o título na pausa — 1.0-110)" [crates/elite-daemon/src/mpris.rs: meta_limpa: novo.meta_limpa.or(base.meta_limpa)]


# ══ E191 (1.0-110 · Commit 2/4) — SESSÃO VIVA: VÍDEO NO RELUME, TOGGLE DE
# ══ 1 CLIQUE, MENUS ANCORADOS, FERRAMENTAS DEDICADAS E O CARD DO FOOT ══
# T1 — O VÍDEO NO Resumed + o caminho ÚNICO de suspensão:
# E194-b T6 — O CORTE DPMS MORREU COM A CAUSA (a bandeira tela_apagada e o
# relume do idle saem JUNTOS: LOCK_MIN aciona APENAS o craft-lock VISÍVEL —
# NUNCA wlopm --off antes da suspensão; a tela só apaga no sono REAL do
# logind e o DESPERTAR do main.rs religa tudo de sempre)
file_hasnt "idle E194-b: a bandeira tela_apagada MORREU (nenhum corte na vigília — o despertar do main.rs é o único religue)" "crates/elite-daemon/src/wayland.rs" 'tela_apagada: bool'
file_hasnt "idle E194-b: o relume do idle MORREU COM O CORTE (nenhum caminho morto pendurado)" "crates/elite-daemon/src/idle.rs" 'pub fn religa_telas'
file_has "idle E194-b: o SUSPEND_MIN segue o verbo real do logind (o hardware dorme — e o despertar do main.rs reaplica)" "crates/elite-daemon/src/wayland.rs" 'casa_idle::suspende()'
file_has "idle E194-b: o pré-sono trava e espera a superfície SEM cortar a saída (a tela de bloqueio segue VISÍVEL até o freeze)" "crates/elite-daemon/src/idle.rs" 'pub fn trava_pre_sono'
file_hasnt "idle E194-b: o wlopm --off NUNCA nasce na vigília (o lock é visível — sem perda de sinal)" "crates/elite-daemon/src/idle.rs" 'arg("--off")'
file_has "idle E191: o SUSPEND_MIN veste o MESMO pipeline do verbo (o tipo-2 chama o suspende do E190)" "crates/elite-daemon/src/wayland.rs" 'casa_idle::suspende()'
# T2 — O TOGGLE DE 1 CLIQUE DO MODO DE JOGO:
file_has "bar E191: o clique esquerdo do jogo é o TOGGLE (o motor do CLI: governador + GPU + inibidor)" "crates/craft-bar-rs/src/ui.rs" 'solta(&["craft-game", "toggle"])'
file_hasnt "bar E191: o menu do craft-pick NÃO volta como porta do jogo" "crates/craft-bar-rs/src/ui.rs" 'solta(&["craft-game", "menu"])'
file_has "bar E191: o assento do jogo vive SEMPRE (OFF neutro — o tooltip veste o estado real)" "crates/craft-bar-rs/src/ui.rs" 's.btn_game.set_visible(true)'
file_has "css E194→E199 F2: o ícone OFF do jogo veste o TOM UNIFORME dos assentos (@elite-text — a bancada pediu o tom dos ícones de Áudio/Mic/Energia no repouso; o .on ligado segue o acento pela regra genérica)" "crates/elite-core/assets/theme.css" '#barbox #gamebtn image { color: @elite-text; }'
# T3 — Os menus ancorados, sem foco branco e com origem:
file_has "menu v174: a superfície de energia mantém a navegação de teclado" "crates/craft-portal-chooser/src/ui.rs" 'let ec = gtk4::EventControllerKey::new();'
file_has "menu E191: o outline de :focus do #menuwin MORRE (o #pickwin conserva o seu — o filtro precisa)" "crates/elite-core/assets/theme.css" '#menuwin button:focus,'
file_hasnt "menu E191→F7: o CABEÇALHO de origem MORRE no cardápio (o ⏻ já nomeia a mãe — a diretriz da frente 7)" "crates/craft-bar-rs/src/ui.rs" '"menu-cabecalho"'
file_has "menu E191: o DISPARADOR acende .on enquanto o cardápio vive (o is-active desce o assento)" "crates/craft-bar-rs/src/ui.rs" 'btn.add_css_class("on")'
file_has "menu E191→F6: o respiro da barra veste a régua ÚNICA RESPIRO_MENU (a MESMA da dock — o 4px próprio de era morreu)" "crates/craft-tools/src/lib.rs" 'as i32 + RESPIRO_MENU)'
file_has "idle-menu v174: o título fala somente dos dois tempos ativos" "elite/airootfs/usr/local/bin/craft-idle" 'bloqueio %s · suspensão %s'
file_has "idle-menu v169: o Nunca no rótulo do tempo (o carimbo do desativado)" "elite/airootfs/usr/local/bin/craft-idle" '0)   printf'
file_has "idle-menu v170.4: o status narra o manter com a cerceta da casa (o dono lê o estado e a memória da restauração)" "elite/airootfs/usr/local/bin/craft-idle" '✓ acordado'
# T6 — O CARD DO FOOT (o logo Arch Linux do skel):
file_has "fetch E191→F7: o logo do card veste o Arch PEQUENO E INTEIRO (o triângulo de 7 linhas — o emblema sem o corte)" "$AIROOTFS/etc/skel/.config/fastfetch/config.jsonc" '"source": "arch_small"'


# ══ E192 (1.0-110 · Commit 3/4) — DEFAULTS DO SISTEMA: O ROOT QUE ABRE ══
# ══ JANELA, O CHAVEIRO À PROVA DE FALHA, O PONTEIRO FLAT + VRR E O PREFS ══
# T1 — O LANÇADOR ÚNICO (o remendo por app morre com o default de sessão):
file_has "rootgui E192: o lançador único existe (o alvo é o BINÁRIO REAL — gpartedbin antes do wrapper)" "$AIROOTFS/usr/local/bin/craft-root-gui" '/usr/bin/gpartedbin'
file_has "rootgui E192: a GDK veste o XWayland (WAYLAND_DISPLAY nunca viaja — o socket do dono é 0700)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'GDK_BACKEND=x11'
file_has "rootgui E192: o loop é recusado na porta (o alvo nunca é o próprio lançador)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'loop recusado'
file_has "rootgui E192: o .desktop da casa roteia pelo lançador único" "$AIROOTFS/usr/local/share/applications/gparted.desktop" 'Exec=/usr/local/bin/craft-root-gui gparted %f'
file_hasnt "rootgui F9: o DEFAULT de sessão do xhost MORREU no daemon (a prova do dump-127: o xhost antecipado acordava o Xorg de 89 MiB no boot — zero Xwayland até um app X11 de verdade)" "crates/elite-daemon/src/main.rs" 'std::thread::spawn(xwayland::thread)'
file_hasnt "rootgui F9: o módulo xwayland de era não volta (a autorização é SOB DEMANDA no craft-root-gui)" "crates/elite-daemon/src/main.rs" 'mod xwayland;'
file_has "rootgui F9: o xhost é +si:localuser:root SOB DEMANDA no craft-root-gui (NUNCA +all — ServerInterpreted, sem rede)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'DISPLAY="$DISP" xhost +si:localuser:root'
file_has "rootgui E192: a dose colhe o override de era no \$HOME vivo (o lançador único nunca é vencido)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'gparted.desktop de era COLHIDO'
# T2 — O CHAVEIRO À PROVA DE FALHA (o 'problema de chaves' morre na porta):
file_has "keyring E192: o populate ANTES da transação (idempotente, sem rede — as chaves instaladas semeiam)" "$AIROOTFS/usr/local/bin/elite-dose" 'pacman-key --populate archlinux cachyos'
file_has "keyring E192: a espera do lock na porta da cura (a elite-keyring-fix NUNCA colide — quem chega 2º espera)" "$AIROOTFS/usr/local/bin/elite-dose" 'garante_keyring() {'
file_has "keyring E192: o canal veste a porta (o gate antes do pacman -Sy da casa)" "$AIROOTFS/usr/local/bin/elite-dose" 'o chaveiro POVOADO antes da transação'
file_has "keyring E192: a semanal veste a porta idem (a MESMA lei das automáticas)" "$AIROOTFS/usr/local/bin/elite-dose" 'o chaveiro POVOADO antes da semanal idem'
file_has "keyring E192: a porta manual veste a porta idem (o dono nunca vê 'unknown trust' como resposta)" "$AIROOTFS/usr/local/bin/elite-dose" 'o chaveiro POVOADO antes da porta do dono'
file_has "keyring E192: o LocalFileSigLevel = Optional na ISO (o pacman -U do testing sem loop de assinatura)" "elite/fragments/elite-customize.sh" 'LocalFileSigLevel = Optional'
file_has "keyring E192: o LocalFileSigLevel no rig vivo pela transação (validado pelo pacman-conf, com backup)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'LocalFileSigLevel = Optional'
# T3 — A CALIBRAÇÃO COMPETITIVA UNIVERSAL (ponteiro flat + VRR dinâmico):
file_has "labwc E192: o ponteiro LINEAR por padrão (accelProfile flat — precisão 1:1)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<accelProfile>flat</accelProfile>'
file_has "labwc E192: o pointerSpeed fino no skel (0.0 — a base da curva morta)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<pointerSpeed>0.0</pointerSpeed>'
file_has "labwc E192: o foco NÃO segue o mouse (o clique manda — o overlay não pisca)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<followMouse>no</followMouse>'
# v161 — O PAR FOCO/STACKING UNIFICADO + O CERCO DO TTY (o dump-profundo-v160
# fotografou o foot ganhando foco de teclado ATRÁS do jogo Proton/Xwayland e
# NENHUM C-A-F* bloqueado — o C-A-F7 de distração jogava o dono no TTY preto)
file_has "rc v161: o raiseOnFocus SOBE JUNTO (quem ganha o foco ganha a frente — o teclado nunca fala com quem está escondido)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<raiseOnFocus>yes</raiseOnFocus>'
file_hasnt "rc v161: o raiseOnFocus='no' de era NÃO volta (o foco fantasma morreu com o dump v160)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<raiseOnFocus>no</raiseOnFocus>'
file_has "rc v161: o cerco do TTY veste o None no C-A-F7 (a tecla de VT que o Xorg consagrou — o atalho acidental morre)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<keybind key="C-A-F7"><action name="None" /></keybind>'
file_has "rc v161: o cerco cobre a fila INTEIRA F3..F12 (nenhum VT do kernel fica à mão sem querer)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<keybind key="C-A-F12"><action name="None" /></keybind>'
file_hasnt "rc v161: o C-A-F2 segue LIVRE (a escada de socorro do console nunca morre)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<keybind key="C-A-F2">'
file_hasnt "rc v161: o C-A-F1 segue LIVRE (a própria sessão)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<keybind key="C-A-F1">'
file_has "migra v161: a dose veste o destravamento no rc.xml vivo (o juiz-v161exe é a porta da CI)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v161_destrava_exe /home'
file_has "migra v161: o backup único da migração" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '.bak-elite-v161'
file_has "migra v161: a porta da CI para o rig de mentira" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'juiz-v161exe'
file_has "migra v161: o cerco respeita o bind DO DONO (a dose só veste a tecla SEM dono)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'a dose só veste a tecla SEM'
file_has "migra v161: o juízo SEMÂNTICO veste o papel (o labwc-actions da F28/F29 — o None passa pelo mesmo juiz)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'craft-audit labwc-actions "$_v161_tmp"'
# v161 → v165 — O OUVIDOR DE CLIPBOARD WAYLAND ORIENTADO A EVENTO (a
# ponte universal de v161–v164 MORREU com a evidência do
# dump-unificado-v164 §5: o wl-paste --list-types listava OITO MIME
# types enquanto o xclip -t TARGETS da ponte morria com 'target
# TARGETS not available' — a interop Wayland ↔ Xwayland é do PRÓPRIO
# labwc/wlroots; o cliphist segue BANIDO — zero histórico em disco)
file_has "daemon v165: o módulo do ouvidor nasce (o clipboard.rs do daemon)" "crates/elite-daemon/src/clipboard.rs" 'O OUVIDOR DE CLIPBOARD WAYLAND ORIENTADO A EVENTO'
file_has "daemon v165: o ouvidor Wayland no EVENTO do compositor (wl-paste --watch — o leitor BLOQUEIA no read, zero CPU em repouso)" "crates/elite-daemon/src/clipboard.rs" '"--watch"'
file_hasnt "daemon v165: o lado X de era NÃO volta (o xclip da dose aposentou — a interop é do compositor)" "crates/elite-daemon/src/clipboard.rs" '"-selection", "clipboard"'
file_hasnt "daemon v165: a guarda anti-loop por hash NÃO volta (nada espelha, nada ecoa)" "crates/elite-daemon/src/clipboard.rs" 'fn hash_de'
file_hasnt "daemon v165: a RETENÇÃO por posse NÃO volta (o espelho de era reescrevia cópias novas)" "crates/elite-daemon/src/clipboard.rs" 'fn espelha_para_x'
file_hasnt "daemon v165: a retomada da posse NÃO volta (a sonda de era morreu inteira)" "crates/elite-daemon/src/clipboard.rs" 'le_wayland'
file_hasnt "daemon v165: o gate X11 de era NÃO volta (a lei F9 segue sem nenhum caminho X)" "crates/elite-daemon/src/clipboard.rs" 'fn x11_vivo'
file_has "daemon v165: o ouvidor nasce com a SESSÃO (o clipboard::thread do arranque)" "crates/elite-daemon/src/main.rs" 'std::thread::spawn(clipboard::thread)'
file_hasnt "daemon v165: ZERO disco no ouvidor (o cliphist segue banido — nada é gravado)" "crates/elite-daemon/src/clipboard.rs" 'fs::write'
file_hasnt "daemon v165: o historiador banido NÃO volta (a lei E75.1 — o clipboard é o elite-select de sempre)" "crates/elite-daemon/src/clipboard.rs" 'cliphist'
# v161 — O AMBIENTE D-BUS COMPLETO ANTES DOS PORTAIS (o dump v160: os
# Flatpaks nasciam sem a identidade da sessão)
file_has "autostart v161: o XDG_SESSION_TYPE=wayland no activation environment ANTES dos portais (a identidade que o runtime do Flatpak pergunta)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'XDG_SESSION_TYPE=wayland'
file_has "autostart v161: o par WAYLAND_DISPLAY + XDG_CURRENT_DESKTOP segue no MESMO gesto (a receita de sempre inteira)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'WAYLAND_DISPLAY XDG_CURRENT_DESKTOP=labwc:wlroots'
# v161 → v162 — A PRÉ-CONFIGURAÇÃO DA LOJA NO CAMINHO REAL DO APP (a
# prova da bancada v161: o app lê CachyOS/cachyos-pi.conf e a CHAVE do
# polvo é Aur_Tool_Name — o caminho de era era um ARQUIVO MORTO)
file_has "loja v162: o pre-seed do skel nasce NO CAMINHO REAL do app (CachyOS/cachyos-pi.conf)" "$AIROOTFS/etc/skel/.config/CachyOS/cachyos-pi.conf" 'mode=dark'
file_has "loja v162: a cara da casa no pre-seed (catppuccin-mocha — o mesmo tom do rice)" "$AIROOTFS/etc/skel/.config/CachyOS/cachyos-pi.conf" 'theme=catppuccin-mocha'
file_has "loja v162: as TRÊS portas abertas no pre-seed (AUR + Flatpak + AppImage)" "$AIROOTFS/etc/skel/.config/CachyOS/cachyos-pi.conf" 'enabled=true'
file_absent "loja v162: o ARQUIVO MORTO de era sai do skel (o app nunca leu settings.conf)" "$AIROOTFS/etc/skel/.config/cachyos-packageinstaller/settings.conf"
file_has "octopi v162: o pre-seed do polvo com a CHAVE REAL (Aur_Tool_Name — a AURTool de era era morta)" "$AIROOTFS/etc/skel/.config/octopi/octopi.conf" 'Aur_Tool_Name=paru'
file_has "migra v162: a dose planta a Loja REAL nos rigs vivos (juiz-v162loja é a porta da CI)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v162_loja_cachyos_pi /home'
file_has "migra v162: a cara de FÁBRICA do app veste a da casa (mode=system→dark — a escolha EXPRESSA do dono é a lei)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 's/^mode=system[ \t]*$/mode=dark/'
file_has "migra v162: a migração do polvo na CHAVE REAL (Aur_Tool_Name=yay→paru — a duplicidade de era morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 's/^Aur_Tool_Name=yay[ \t]*$/Aur_Tool_Name=paru/'
file_has "migra v162: o ARQUIVO MORTO sai dos rigs vivos (o lixo de plantio de era)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'o ARQUIVO MORTO ~/.config/cachyos-packageinstaller'
file_has "migra v162: o modo pacotes instala UM-POR-UM fora da transação (um repo frio nunca mais mata o lote inteiro)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'pacman -S --needed --noconfirm "$_v161p_pac"'
file_has "migra v162: o reset-failed antes do systemd-run (a lição F24 — o FAILED de sessão passada recusava o worker em silêncio)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl reset-failed elite-ponte-pacotes.service'
file_has "migra v163→v165: a colheita do TRIO de era (o yay E o reflector E o gearlever — o rate-mirrors SAIU: é dependência do cachyos-rate-mirrors, a âncora do elite-update)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for _v161p_ceifa in yay reflector gearlever'
file_hasnt "migra v165: o rate-mirrors NÃO volta à ceifa (o pacman recusava a remoção com o dependente vivo em toda dose)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for _v161p_ceifa in yay reflector rate-mirrors gearlever'
file_has "migra v163: o cachyos-mirrorlist na fila do modo pacotes (o grade lê o mirrorlist que SÓ ele entrega — o erro 255 morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'cachyos-rate-mirrors cachyos-mirrorlist flatpak octopi'
file_has "hook v163: o reflector entra no filtro do despacho (o trio redundante colhe na MESMA fila)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'pacman -Qq reflector'
file_has "hook v163: o rate-mirrors entra no filtro do despacho (a duplicidade do grade morre)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'pacman -Qq rate-mirrors'
file_has "hook v163: o cachyos-mirrorlist entra no filtro (o erro 255 da Loja fecha na fronteira)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'cachyos-rate-mirrors cachyos-mirrorlist flatpak octopi'
file_has "loja v163: o resíduo do gearlever sai do ~/.local/share/applications do dono (a entrada morta sai do menu)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '.local/share/applications/it.mijorus.gearlever.desktop'
file_has "loja v163: o resíduo do gearlever sai do export --user do flatpak (o galpão do dono converge)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '.local/share/flatpak/exports/share/applications/it.mijorus.gearlever.desktop'
file_has "loja v163: o resíduo do gearlever sai do export --system do flatpak (o galpão da máquina converge)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/var/lib/flatpak/exports/share/applications/it.mijorus.gearlever.desktop'
file_has "debloat v163: o par lstopo/lstopo-no-graphics na cerca _ofan (o Hardware Locality do hwloc não é app de menu)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'xgps xgpsspeed electron lstopo lstopo-no-graphics'
file_exists "gaveta v163: o sombreador lstopo.desktop viaja no /usr/local (a frente do XDG_DATA_DIRS)" "$AIROOTFS/usr/local/share/applications/lstopo.desktop"
file_exists "gaveta v163: o sombreador lstopo-no-graphics.desktop viaja no /usr/local (a versão textual idem)" "$AIROOTFS/usr/local/share/applications/lstopo-no-graphics.desktop"
file_has "gaveta v163: o lstopo sombreado com NoDisplay (o E134 de sempre — o pacote hwloc segue intacto)" "$AIROOTFS/usr/local/share/applications/lstopo.desktop" 'NoDisplay=true'
file_has "gaveta v163: o lstopo-no-graphics sombreado com NoDisplay (a UI é que não lista)" "$AIROOTFS/usr/local/share/applications/lstopo-no-graphics.desktop" 'NoDisplay=true'
file_has "hook v162: o post-transaction despacha o modo pacotes pelo filtro -Qq (zero lock — a régua do debloat)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'elite-post-upgrade pacotes'
file_has "hook v162: o typo do colar de era MORREU (ELITE_DEBLOAD→ELITE_DEBLOAT — o furo de recursão fechado)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'if [ -z "${ELITE_DEBLOAT_CHILD:-}" ] && command -v pacman >/dev/null 2>&1 \'
file_has "hook v162: o gearlever entra no filtro da fila (a Loja abre o AppImage pela própria mão)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'pacman -Qq gearlever'
# v162 → v165 — O OUVIDOR NA MESMA SESSÃO (a fila veste o bin e a
# espera de 15s sobe o ouvidor SEM relogin)
file_has "daemon v165: a espera de 15s re-confere o bin (a MESMA sessão ganha o ouvidor quando a dose vestir o wl-clipboard)" "crates/elite-daemon/src/clipboard.rs" '15s re-confere e a MESMA sessão ganha o ouvidor'
file_has "daemon v165: o nascimento ÚNICO do ouvidor (a espera e o arranque jamais duplicam)" "crates/elite-daemon/src/clipboard.rs" 'fn veste_ponte()'
file_hasnt "daemon v165: a promessa morta da sessão segunda NÃO volta (o texto de era saiu)" "crates/elite-daemon/src/clipboard.rs" 'SESSÃO SEGUNINTE ganha a ponte)'
# v161-cura — A CI NOMEOU OS OITO RÉUS do build da onda (a run do 960600f:
# o E0433 do bitflags, os E0425 dos tipos do scanner, o E0599 do WEnum e
# o E0015 do HashMap) — a cura veste os quatro e os contrata
file_has "daemon v161-cura: o bitflags DIRETO do crate (o scanner gera os tipos bitfield com chamadas ao crate na expansão — a MESMA dep do wayland-protocols)" "crates/elite-daemon/Cargo.toml" 'bitflags = "2"'
file_has "daemon v161-cura: o WEnum desembrulhado NO braço State (só o valor CONHECIDO veste — o unknown é silêncio honesto, a cura E0599)" "crates/elite-daemon/src/wayland.rs" 'wayland_client::WEnum::Value(bits)'
file_has "daemon v161-cura: o mapa de mesas no LazyLock (o HashMap::new NÃO é const — a cura E0015 com o deref mantendo os .lock() de sempre)" "crates/elite-daemon/src/workspace.rs" 'LazyLock<Mutex<std::collections::HashMap<u32, MesaProto>>>'
file_has "daemon v161-cura2: o campo espelho `ordem` ceifado do MesaProto (a CHAVE do mapa é a ordem — o dead_code da CI não tem onde nascer)" "crates/elite-daemon/src/workspace.rs" 'a chave É a ordem'
file_hasnt "daemon v165: o primo FNV de era MORREU com a guarda anti-loop (nada espelha, nada hasheia)" "crates/elite-daemon/src/clipboard.rs" '0x0000_0100_0000_01b3'
# v161 — O SELETOR RÁPIDO DE PROJEÇÃO + O TILING NATIVO (a ordem da dose: o
# Super+P é a memória muscular do planeta e as W-setas a convenção universal)
file_exists "switch v161: o seletor de projeção nasce" "$AIROOTFS/usr/local/bin/craft-display-switch"
file_has "switch v161: os QUATRO modos canônicos no craft-pick (Estender/Duplicar/Somente segunda/Somente principal)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'Somente tela principal'
file_has "switch v161: a persistência é do craft-display save (o displays.conf é a fonte única — nunca gravado por conta própria)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'craft-display save'
file_has "switch v161: o hotplug com debounce de 1s (o EDID assenta antes da pergunta)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'sleep 1'
file_has "switch v161: o censo de nascida cala o boot configurado (o rig de DOIS monitores nunca é interrogado)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'censo de nascida'
file_has "switch v161: a recém-chegada JÁ LIGADA é arranjo restaurado (o apply do daemon vestiu o salvo — a TV com lugar marcado não pergunta)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'arranjo restaurado'
file_has "switch v161: o wlr-randr NUNCA sem timeout (a lei E126 do craft-display na ponta nova)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'RANDR_T=6'
file_has "daemon v161: o hotplug da DRM dispara o seletor (o evento netlink de sempre ganha a pergunta)" "crates/elite-daemon/src/main.rs" 'dispara("/usr/local/bin/craft-display-switch", &["hotplug"])'
file_has "rc v161: o W-p é a PROJEÇÃO (a memória muscular do Super+P — o seletor de 4 modos)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'command="craft-display-switch menu"'
file_has "rc v161: o combo de print do 75% desce para o W-S-p (a região — o gesto mais usado da E136)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<keybind key="W-S-p">'
if awk '/key="W-p"/{p=1} p && /command=/{print; exit}' "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 2>/dev/null | grep -q 'craft-display-switch'; then
    t_ok "rc v161: o W-p é a PROJEÇÃO e o print desceu para o W-S-p (o bloco inteiro do W-p fala com o seletor)"
else
    t_fail "rc v161: o W-p de era ainda é print" "$(awk '/key="W-p"/{p=1} p&&/command=/{print; exit}' "$AIROOTFS/etc/skel/.config/labwc/rc.xml")"
fi
# v162 — O SUPER+P SEMPRE RESPONSIVO + A PROJEÇÃO NO MENU DA MESA (a
# ordem do dono: o seletor NUNCA mais sai mudo com um monitor só)
# v174 — A FOLHA ENXUTA DE PROJEÇÃO (a ordem do dono no print 224642:
# com UMA tela as entradas de segunda tela NÃO nascem mais — a falta
# mora no TÍTULO, não em três linhas desabilitadas com o MESMO
# subtítulo; o sufixo de era morreu com elas)
file_has "switch v174: sem segunda tela os modos dela NÃO nascem na folha (a falta mora no título — o sufixo de era morreu)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'menu_popover "" "$_vrr" "Projeção — ${_pri}"'
file_hasnt "switch v174: o sufixo 'sem segunda tela conectada' NÃO volta ao menu (a folha enxuta não carrega linhas mortas)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'sem segunda tela conectada"'
file_has "switch v174: o VRR é o TOGGLE ÚNICO state-aware (ligado oferece desligar, desligado oferece ligar — o estado vem do censo)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'vrr_do_pri'
file_has "switch v174: o VRR do censo sem SEGUNDA leitura (a UMA leitura por gesto v170.2 é a lei)" "$AIROOTFS/usr/local/bin/craft-display-switch" 'Adaptive Sync:/'
file_has "switch v170.4: a entrada de arranjo no seletor (o wdisplays de sempre na MESMA mão — o TSV da folha veste o valor canônico)" "$AIROOTFS/usr/local/bin/craft-display-switch" '"Configurar Telas (wdisplays)"  wdisplays'
file_has "switch v162: o aviso na cara de quem pede projeção sem cabo (notify + papel, NADA muda)" "$AIROOTFS/usr/local/bin/craft-display-switch" "dnotify \"Sem segunda tela conectada"
file_has "switch v170.4: o case veste o VERBO da folha (o valor canônico — estender/espelhar/sec/pri — a identidade separada da voz)" "$AIROOTFS/usr/local/bin/craft-display-switch" "estender)  aplica_estender"
file_has "menu v162: a PROJEÇÃO no menu da área de trabalho (a mesma mão do W-p)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'command="craft-display-switch menu"'
# v174 — O SEPARADOR DUPLO DO BLOCO 4 MORREU (o bloco da vigília saiu no
# PR #17 e sobraram DOIS separadores seguidos + o comentário órfão)
file_hasnt "menu v174: o comentário do BLOCO 4 morto NÃO volta (a vigília mora no craft-idle desde o #17)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'BLOCO 4 · A VIGÍLIA'
_sep_duplo="$(awk '
    /^[[:space:]]*<separator \/>[[:space:]]*$/ {
        if (ant == "sep") dup++
        ant = "sep"; next
    }
    /^[[:space:]]*<!--/ { next }   # o comentário não quebra a consecutividade visual (o fóssil de era era sep+comentário+sep)
    { ant = "" }
    END { print dup + 0 }
' "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 2>/dev/null)"
if [ "$_sep_duplo" -eq 0 ]; then
    t_ok "menu v174: NENHUM separador duplo consecutivo (o fóssil do BLOCO 4 morto saiu)"
else
    t_fail "menu v174: zero separadores duplos" "$_sep_duplo par(es) consecutivos no menu.xml"
fi
unset _sep_duplo
# v162 — A TROCA DE MESA REAL (o activate+commit do protocolo + o papel
# no arranque — o dump v161 provou o handler mudo e o desk N/A)
file_has "daemon v162: o pedido de mesa pelo protocolo (activate no handle + commit no manager — o lote atômico)" "crates/elite-daemon/src/wayland.rs" 'pub fn pede_mesa(n: u32) -> bool'
file_has "daemon v162: o nucleo veste o CAMINHO DUPLO (define + pede_mesa — o cinto que agora veste DE VERDADE)" "crates/elite-daemon/src/nucleo.rs" 'crate::wayland::pede_mesa(to)'
file_has "daemon v162: o passo com o ALVO nomeado (o número da mesa para o activate)" "crates/elite-daemon/src/workspace.rs" 'pub fn passo_alvo(dir: &str) -> Option<u32>'
file_has "daemon v162: o papel da mesa NASCE no arranque (o N/A do dump v161 morre)" "crates/elite-daemon/src/workspace.rs" 'pub fn arranque()'
file_has "daemon v162: a sessão veste o arranque da mesa (logo após o wayland)" "crates/elite-daemon/src/main.rs" 'workspace::arranque();'
file_has "daemon v162: o manager na ponte + o commit do handshake (a gramática do ext-workspace-v1)" "crates/elite-daemon/src/wayland.rs" 'm.commit();'
file_has "daemon v162: o protocolo vivo CALA o arrasto do aprendizado (a corrente é do state.active)" "crates/elite-daemon/src/workspace.rs" 'if protocolo_vivo() {'
file_has "daemon v162: o done do manager republica o quadro da mesa no bus (a fronteira atômica)" "crates/elite-daemon/src/wayland.rs" 'E::Done => {'
file_has "daemon v162: o handle vive na ponte para o activate (o manager entrega, o mapa guarda)" "crates/elite-daemon/src/wayland.rs" 'insert(ordem, PonteMesa::Ext(workspace.clone()));'
file_has "daemon v162: o gêmeo zext com a MESMA ponte (a queda de era wlroots fala igual)" "crates/elite-daemon/src/wayland.rs" 'insert(ordem, PonteMesa::Zext(workspace.clone()));'
file_has "rc v161: o W-Left veste o SnapToEdge left (o tiling nativo com o ciclo de quadrantes de era)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<action name="SnapToEdge" direction="left" />'
file_has "rc v161: o W-Right idem (a metade direita)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<action name="SnapToEdge" direction="right" />'
file_has "rc v161: o W-Up é ToggleMaximize (a convenção universal — o par com W-m de F16.2)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<keybind key="W-Up">'
file_has "rc v161: o W-Down é o gesto Windows (maximizada? RESTAURA — o Unmaximize do query <maximized>)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<maximized>yes</maximized>'
file_has "rc v161: o W-Down comum MINIMIZA (o Iconify do else — a convenção inteira num If)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<action name="Unmaximize" />'
file_hasnt "rc v161: o ToggleSnapToEdge down de era NÃO volta (o snap de fundo segue no arraste magnético)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'ToggleSnapToEdge" direction="down'
file_has "migra v161ux: a dose veste a projeção + o W-Down nos rigs vivos (juiz-v161ux é a porta da CI)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v161_tiling_projecao /home'
file_has "migra v161ux: o backup único da migração" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '.bak-elite-v161ux'
file_has "migra v161ux: o bind DO DONO no W-p é domínio (a migração só veste o par de ERA exato)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'migração só veste o par de ERA exato'
file_has "labwc E192: a migração do ponteiro linear no rc.xml VIVO (grep-gated, com backup — o rig instalado veste a dose)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'bak-elite-flat'
file_has "display E192: o VRR PERSISTIDO lido do conf (adaptive_do_conf — o campo que o apply já veste)" "$AIROOTFS/usr/local/bin/craft-display" 'adaptive_do_conf() {'
file_has "display E192: o recover veste o VRR do dono no ciclo do link (pós-sono/OFF_MIN devolve a saída COM o VRR)" "$AIROOTFS/usr/local/bin/craft-display" 'o link re-treina com o modo E o VRR do dono'
file_has "display E192: a queda nomeada do adaptive-sync no recover (a MESMA escola E117 — o modo/link primeiro)" "$AIROOTFS/usr/local/bin/craft-display" 'invalid adaptive sync state'
# T4 — CRAFT-PREFS (as Preferências da Sessão em janela nativa):
# T4 — CRAFT-PREFS (E192 → E194 T8: A CRATE SAIU DA CASA — a diretriz da
# bancada: o ajuste fino do ponteiro e do VRR vive no craft-display e no
# elite-tune de sempre, SEM janela duplicada; a crate, o bin, o .desktop
# e o item do menu morrem — a dose sem o peso de duas portas pro mesmo
# fim; o fóssil do $HOME vivo é colhido pelo elite-post-upgrade):
[ -d crates/craft-prefs ] && t_fail "prefs E194: a crate craft-prefs MORREU (a diretriz T8)" "crates/craft-prefs ainda existe" || t_ok "prefs E194: a crate craft-prefs SAIU (o peso morto da janela duplicada morre)"
file_hasnt "prefs E194: o workspace SEM o membro morto" "crates/Cargo.toml" '"craft-prefs"'
file_hasnt "prefs E194: a esteira SEM o build do morto" ".ci/build.sh" '-p craft-prefs'
file_hasnt "prefs E194: o pacote SEM o bin do morto" ".ci/build.sh" 'craft-audit craft-prefs; do'
file_hasnt "prefs E194: o .desktop do morto saiu da gaveta" "$AIROOTFS/usr/local/share/applications" 'Exec=craft-prefs'
file_hasnt "prefs E194: o cardápio SEM o item Preferências (a janela duplicada morre de verdade)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'command="craft-prefs"'
file_hasnt "prefs E194: o mapa do craft-help SEM a promessa do morto" "crates/craft-tools/src/lib.rs" '("craft-prefs",'
file_hasnt "prefs E194: o juiz audit SEM o morto na lista de compilados" "crates/craft-tools/src/audit.rs" '"craft-prefs"'
file_has "prefs E194: o fóssil do $HOME vivo COLHIDO (o .desktop de era sai dos homes — a lei do enterro com voz)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'craft-prefs.desktop de era COLHIDO'
# T5 — A CAÇA AO FANTASMA DA 3ª CARNE (o flake rc=124 do Canal, periciado
#      em carne NO SANDBOX: o guarda caía no /tmp quando o dir elite/ não
#      existia e o trono abria o PRIVADO — DOIS locks, ZERO posse no de
#      verdade; a 2ª instância nascia SESSÃO COMPLETA com o dono vivo)
file_has "fantasma E192: O GUARDA CRIA O CHÃO DO LOCK PRIVADO (a escada nunca cai no /tmp com runtime privado — guarda e trono travam O MESMO arquivo)" "crates/elite-daemon/src/supervise.rs" 'E192-FANTASMA'
file_has "fantasma E192: o create_dir_all na porta da escada (o primeiro daemon da sessão de TODO boot — runtime dir fresco)" "crates/elite-daemon/src/supervise.rs" 'std::fs::create_dir_all(p).is_ok() || p.is_dir()'

# ══ E193 (1.0-111 · Commit 4/4) — AS TRAVAS ANTI-REGRESSÃO COMPLETAS ══
# O contrato consolidado das 9 promessas da 1.0-111 — cada entrega E190–E193
# com a trava que impede o retorno (as âncoras irmãs: suspend/resume no
# bloco E190/E191 · displays/idle no E190 T4 e E192 T3 · autostart na
# lista dos proibidos acima · swaync no E190 T2 + E192 T5 · mpris no
# 1.0-109 §2.2 + e191-b · prefs no E192 T4 · rootgui/keyring no E192
# T1/T2 · dock por mesa no 58-ipc-vivo).
# A trava 6 — os RÓTULOS SEM Hz FIXO (a lei E191: NENHUMA spec de
# máquina no rótulo — o monitor do dono decide a frequência):
_hz_rotulo="$(grep -hEc 'label="[^"]*[0-9]+ ?Hz' "$AIROOTFS/etc/skel/.config/labwc/menu.xml" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 2>/dev/null | awk '{s+=$1} END{print s+0}')"
if [ "${_hz_rotulo:-0}" -eq 0 ]; then
    t_ok "rotulos E193: NENHUM Hz fixo em rótulo do menu/rc (o monitor do dono decide — a lei E191)"
else
    t_fail "rotulos E193: nenhum Hz fixo em rótulo" "$_hz_rotulo rótulo(s) com Hz cravado — a spec de máquina NUNCA é rótulo"
fi
unset _hz_rotulo
# A trava 7 — o card do foot NASCE na saudação (o fastfetch é depends da
# dose E191; o exec é o craft-hello de sempre no shell interativo):
file_has "zsh E201: o card do terminal nasce pela LINHA CANÔNICA (o fastfetch DIRETO — o craft-hello de era cede o lugar ao binário)" "$AIROOTFS/etc/skel/.zshrc" '  fastfetch'
# A trava 2 — o save preserva o VRR por desenho (o parser do estado vivo
# lê a linha Adaptive Sync e a linha canônica grava o adaptive do dono):
file_has "display E193: o save grava o adaptive do estado vivo (o VRR do dono atravessa o save — E192 T3)" "$AIROOTFS/usr/local/bin/craft-display" '/Adaptive Sync:/ { adap=$NF }'
file_has "display E193: a linha canônica carrega o campo adaptive (a persistência que o recover relê)" "$AIROOTFS/usr/local/bin/craft-display" '|adaptive:%s\n"'
# A trava 5 (E193-b) — A SÉRIE DO CACHE VENENO-IMUNE E COMPLETA: a run do
# Canal 46218175098 provou a corrida da CHAVE REPETIDA (o_stopped ×
# o_sinal_parcial disputavam brave.instance15578) E a CASCATA do
# envenenamento (o pânico segurando a SERIE derrubava a vivo_o_player_mock
# JUNTA — uma corrida, DOIS réus):
file_has "mpris E193-b: TODO contrato do TRACKS na série veneno-imune (o pânico de um NUNCA derruba os irmãos)" "crates/elite-daemon/src/mpris.rs" 'unwrap_or_else(|e| e.into_inner())'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E193-b: o contrato da chave repetida na fila"
# // E193 — A SÉRIE DO CACHE VESTE ESTE CONTRATO TAMBÉM'

# ══ E194 (1.0-112) — A CURA INTEGRAL PÓS-BANCADA 1.0-111 ══
# T1 — OS GUIs ROOT NO DISPLAY DO DONO + O CHAVEIRO CACHYOS SEM PACOTE:
# (a evidência do dump: o XWayland do labwc sobe em :1 do DONO enquanto
# :0 pertence ao SDDM — o glob de era vestia a ponte ERRADA; e o pacote
# cachyos-keyring ausente matava o populate INTEIRO na chave mestra)
file_has "rootgui E194: o display é o socket do DONO (fstat — o :0 do SDDM nunca veste a ponte do dono)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'stat -c %u "$s"'
file_has "rootgui E194: o xhost corre NO CONTEXTO DO DONO antes do pkexec (o cinto extra sobre a autorização de sessão)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'DISPLAY="$DISP" xhost +si:localuser:root'
file_has "rootgui E194: o env da sessão exige socket VIVO (o env de sessão morta nunca veste a ponte)" "$AIROOTFS/usr/local/bin/craft-root-gui" '[ -S "$X11DIR/X$_n" ]'
file_has "keyring E194: o gnupg AUSENTE nasce (init + populate archlinux — nenhum gnupg VÁLIDO é apagado)" "$AIROOTFS/usr/local/bin/elite-dose" 'pacman-key --init'
file_has "keyring E194: o populate do cachyos é CONDICIONAL ao keyring no chão (sem o pacote, o populate de era morria inteiro)" "$AIROOTFS/usr/local/bin/elite-dose" '[ -f /usr/share/pacman/keyrings/cachyos.gpg ]'
file_has "keyring E194: a chave mestra do CachyOS semeada e assinada localmente (a seção [cachyos] fala sem o pacote)" "$AIROOTFS/usr/local/bin/elite-dose" 'pacman-key --recv-keys 882DCFE48E2051D48E2562ABF3B607488DB35A47'
file_has "keyring E194: o craft-fix-keys veste a MESMA lei (init condicional + semente da chave assinada)" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'pacman-key --lsign-key 882DCFE48E2051D48E2562ABF3B607488DB35A47'
# E195 T1 — O CHAVEIRO LEGÍVEL E ÍNTEGRO (a evidência do dump
#      bancada-112-final: pubring.kbx de 32 bytes com modo 600 — o stub
#      vazio do GnuPG passava por 'vivo' e o pacman -Si sem sudo engolia
#      o aviso de permissão): o kbx <64 bytes é AUSENTE (init+populate),
#      o anel público nasce 644 e NENHUM pubring válido é sobrescrito.
file_has "keyring E195: o pubring.kbx VAZIO (<64 bytes) é julgado AUSENTE na dose (o stub de 32 bytes nunca mais passa por vivo)" "$AIROOTFS/usr/local/bin/elite-dose" '_kbx_vazio=1'
file_has "keyring E195: o MODO 644 nasce em pubring.kbx E trustdb.gpg na dose (o pacman -Si sem sudo lê sem aviso)" "$AIROOTFS/usr/local/bin/elite-dose" 'run_root chmod 644 "$_ch"'
file_has "keyring E195→F10: o craft-fix-keys veste o MESMO juízo real do anel (a 5ª camada fala a mesma lei — a contagem de chaves)" "$AIROOTFS/usr/local/bin/craft-fix-keys" '_anel_saudavel "$_anel"'
file_has "keyring E195: o MODO 644 no timer/sessão idem (o gpg honra o modo do arquivo — a regra re-veste em qualquer skew)" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'chmod 644 "$_kb_ch"'
file_has "rootgui E194: a transação roteia os .desktop administrativos pelo lançador único (ventoygui e a família — E196: o _bin veste o binário REAL, o wrapper timeshift morre)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'Exec=/usr/local/bin/craft-root-gui ${_bin} %f'
file_has "rootgui E194: a dose de upgrade veste o MESMO cinto (a família admin inteira na sessão do dono — E196: o _bin veste o binário REAL)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'Exec=/usr/local/bin/craft-root-gui ${_bin} %f'
# T2 — A PERSISTÊNCIA DE Hz/RES/VRR NO UNLOCK+WAKE + A CURA DO 1º CLIQUE
# MORTO (a evidência do dump: DP-1 caía de 200.000000 Hz para 60.000000
# Hz com o Adaptive Sync desligado após bloquear/desbloquear e suspender
# — o displays.conf salvava o modo SEM @Hz e o unlock não re-vestia o
# arranjo; e o 1º clique na dock/barra morria após o despertar de vídeo):
file_has "display E194: o parser casa o token ÚNICO WxH@RATE da família nova do wlr-randr (a taxa nunca fica de fora do conf)" "$AIROOTFS/usr/local/bin/craft-display" '/^[0-9]+x[0-9]+@[0-9.]+$/'
file_has "display E194: o modo SEM taxa é VENENO recusado (mode:- OU mode:WxH sem @ — a linha INTEIRA WxH@TAXA ou NADA)" "$AIROOTFS/usr/local/bin/craft-display" 'mode:-\||\|mode:[0-9]+x[0-9]+\|'
file_has "display E194: o modo do conf só veste o recover COMPLETO (WxH@TAXA — meia-casa cai para o estado vivo)" "$AIROOTFS/usr/local/bin/craft-display" 'if (m ~ /^[0-9]+x[0-9]+@[0-9.]+$/) print m; exit'
file_has "lock E194: o pós-unlock veste recover + APPLY (o arranjo INTEIRO do dono volta — modo com taxa E VRR, não o que o driver devolve)" "$AIROOTFS/usr/local/bin/craft-lock" 'craft-display apply >/dev/null 2>&1 || true'
file_has "dump E194: o compositor do modo completo (a gramática REAL 'WxH px, RATE Hz (current)' do wlr-randr — o falso 'tela ausente' morre)" "crates/craft-dump-rs/src/lib.rs" 'fn modo_da_linha'
file_has "clique E194: o gesto dos botões da dock na fase de CAPTURA (o 1º clique pós-despertar/items-changed dispara NA HORA)" "crates/craft-dock-rs/src/ui.rs" 'gesture.set_propagation_phase(gtk::PropagationPhase::Capture);'
file_has "clique E194: o botão da dock NUNCA vira ativação (focus_on_click(false) — o 1º clique é VERBO, não foco)" "crates/craft-dock-rs/src/ui.rs" 'btn.set_focus_on_click(false);'
file_has "clique E194: o gesto direito/meio da barra na fase de CAPTURA (o wake não engole mais o primeiro toque)" "crates/craft-bar-rs/src/ui.rs" 'gesture.set_propagation_phase(gtk::PropagationPhase::Capture);'
# T3 — A DOCK: ISOLAMENTO ESTRITO POR MESA + O MENU COMPACTO COM SETA + A
# DIETA DE RSS (os bugs reproduzidos: o indicador ativo com o app na
# outra mesa saltando para ela ao clicar; o menu flutuando longe sem
# seta e com divisor grosso; o RSS em 206 MiB):
file_has "dock E194: a janela NOVA nasce TAGGEADA na mesa corrente (a física do labwc — o desk=None presumido visível nunca mais mente)" "crates/elite-daemon/src/wayland.rs" 'workspace::nasce(id);'
file_has "dock E194: TODO foco aprende a mesa (o gate do pulo de era morreu — a janela do clique da dock nunca era vista)" "crates/elite-daemon/src/wayland.rs" 'workspace::aprende(*id);'
file_has "dock E194: a tag morre com a janela (o mapa não guarda fantasma)" "crates/elite-daemon/src/wayland.rs" 'workspace::morre(*id);'
file_has "dock E194: o nascimento da tag no mapa da mesa (workspace::nasce — o contrato puro)" "crates/elite-daemon/src/workspace.rs" 'pub fn nasce(janela: u32) {'
file_has "dock v169: o indicador é da MESA VIVA (presença + tag + minimizada — a bolinha segue o estado REAL sem filtrar o clique)" "crates/craft-dock-rs/src/ui.rs" 'sock::na_mesa_viva(w, s.mesa)'
file_hasnt "dock v165: o FILTRO DE MESA no remonte MORREU (o botão é do app aberto, de qualquer mesa — a régua da bancada)" "crates/craft-dock-rs/src/ui.rs" 'O FILTRO DE MESA VOLTOU'
file_has "dock E194: a SETA do menu aponta o ícone (triângulo cairo puro, sem glifo de fonte — a lei E147)" "crates/craft-dock-rs/src/ui.rs" 'fn seta_do_menu()'
file_has "dock E194: a abertura com a seta pela MESMA geometria do posicionamento (colado, centrado no ícone)" "crates/craft-tools/src/lib.rs" 'pub fn abre_com_seta('
file_has "dock E194: o posicionamento devolve a geometria (uma verdade só — o menu e a seta no MESMO centro)" "crates/craft-tools/src/lib.rs" ') -> Option<(f64, i32, i32)> {'
# E195 T4 — A CURA DA DOCK (as evidências do dump bancada-112-final: 12x
#      'lançamento em voo' no dock.log por reentrância; o foot casando com
#      o io.github.flattool.Warehouse.desktop; o wdisplays preso à direita
#      do separador após fechado; o menu flutuando alto com seta invisível)
file_has "dock E195: o GUARD fala UMA VEZ por voo (o papel não é spam — o dock.log de 12 linhas vira 1)" "crates/craft-dock-rs/src/ui.rs" 'launching_falou'
file_has "dock E195: o DEBOUNCE do gesto mata a reentrância do release (um verbo por clique — a janela de 150ms engole o eco do redraw)" "crates/craft-dock-rs/src/ui.rs" 'from_millis(150)'
file_has "dock E195: o MATCHING do título veste FRONTIERA de palavra (o contains() cru que casava foot com Warehouse morre — E195-b T3: o título lazy só nasce quando o fallback pode conversar)" "crates/craft-dock-rs/src/sock.rs" 'near_match(&norm(&w.title), &name)'
file_has "dock E195: os DINÂMICOS nascem da LISTA REAL DE TOPLEVELS (o scan de comms do /proc morre com o fantasma preso)" "crates/craft-dock-rs/src/ui.rs" 'A LISTA REAL DE TOPLEVELS'
file_has "dock E195: a DENYLIST interna (craft-* · elite-* · portal — motores e diálogos da casa NUNCA vestem ícone)" "crates/craft-dock-rs/src/ui.rs" 'pub(crate) fn app_id_negado'
file_has "dock E195: a denylist mora TAMBÉM nos stems do RAW (a mesma cerca na porta de baixo)" "crates/craft-dock-rs/src/icons.rs" '"craft-",'
file_has "dock E195-b→F8: o b_pill/ancora_y de era MORRE da fórmula (a medição da pílula não soma mais a altura da dockwin)" "crates/craft-tools/src/lib.rs" 'a medição MORRE com a causa'
file_has "dock F6→F7: A SETA É EXTERNA AO CARD (a continuação da pele — base real #11111b + arestas inclinadas mauve 0.28, SEM a aresta do topo)" "crates/craft-dock-rs/src/ui.rs" 'A SETA É EXTERNA AO CARD'
file_hasnt "dock E195: o scan_user_comms NÃO VOLTA na montagem (só nos testes como a lição)" "crates/craft-dock-rs/src/ui.rs" 'scan_user_comms'
file_has "dock E194: o DIVISOR GROSSO do menu morre (espaçamento limpo — o menu da dock é UM grupo)" "crates/craft-dock-rs/src/ui.rs" 'sem separador largo'
file_has "dock v173: o indicador de janela aberta tem estilo próprio (app aberto acende, de qualquer mesa)" "crates/elite-core/assets/theme.css" '#dockbox button.running'
# T4 → E195 T2 — A REDE NATIVA NA TOP BAR (a evidência do dump de era:
# 'enp7s0:ethernet:connected' enquanto a barra mostrava o ícone de
# Wi-Fi desconectado — a diretriz E195: a FERRAMENTA da comunidade
# direto no clique, o estado POR EVENTO do ouvidor ConnMan do daemon):
file_has "rede E194/E195: o ícone LÊ a conexão ativa (.vivo iluminado · .apagado offline — a gramática R6)" "crates/elite-core/assets/theme.css" '#netbtn.vivo image'
file_has "rede E194/E195: a FOTO COMPLETA no contrato (iface + IP com serde default — o fio tolera o daemon velho)" "crates/elite-core/src/lib.rs" 'pub ip: Option<String>'
file_has "rede E200: o censo do daemon coleta a interface e o IPv4 do LINK do networkd (o tooltip fala os três)" "crates/elite-daemon/src/network.rs" 'fn parse_describe_link'
# E195 T5 — A CURA DA TOP BAR (as evidências do dump: o 255 no volume,
#      a pílula piscando nas transições, o glifo alien e o espaçador largo)
file_has "audio E195: o VOLUME REAL pelo wpctl no publica (o 255 de era era o pactl '%' multiplicado por 100 de novo)" "crates/elite-daemon/src/audio.rs" 'fn foto_wpctl'
file_has "audio E195: a GRAMÁTICA ÚNICA do f64_tol (a string 'NN%' vira FRAÇÃO na porta — o campo nasce sempre 0..1.5+)" "crates/elite-daemon/src/audio.rs" "sem.trim().parse::<f64>().map(|v| v / 100.0)"
file_has "audio E195: o MICROFONE com volume no contrato (a barra exibe '<Microfone> · <XX>%' — serde default tolera o daemon velho)" "crates/elite-core/src/lib.rs" 'pub source_volume: u8'
file_has "bar E195: o tooltip da SAÍDA com o nome do sink ('Áudio · <Saída> · <XX>%')" "crates/craft-bar-rs/src/ui.rs" 'Áudio · {saida} · {}%'
file_has "bar E195: o tooltip do MICROFONE com o percentual real ('Microfone · <XX>%')" "crates/craft-bar-rs/src/ui.rs" 'Microfone · {}%'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E195: A PÍLULA VIVE COM O DONO D-BUS (o Stopped de transição veste o ⏸ — só o dono fechando oculta)" [crates/elite-daemon/src/mpris.rs: A PÍLULA VIVE COM O DONO D-BUS]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E195: o cache SOBREVIVE ao dict vazio (o veredito LIMPA de era morre com o FIM É FIM)" [crates/elite-daemon/src/mpris.rs: O CACHE NÃO MORRE COM O STOPPED]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E195: o GetAll FUNDE com o cache (a MESMA lei do sinal — leitura única de verdade)" [crates/elite-daemon/src/mpris.rs: funde_track(player, raw)]
file_hasnt "game E195→E198: o flip otimista MORRE (o clique pede pelo BUS — só o fio GameMode veste o assento, nunca o gesto adivinha)" "crates/craft-bar-rs/src/ui.rs" 'has_css_class'
file_has "bar E195: o gamepad mora no GRUPO DO SISTEMA (depois do divisor — a pílula MPRIS imediatamente à esquerda)" "crates/craft-bar-rs/src/ui.rs" 'o gamepad abre o GRUPO DO SISTEMA'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "bar E195: a largura CONFORTÁVEL da pílula (34 chars — título/artista + contador mm:ss)" [crates/craft-bar-rs/src/state.rs: chars().count() > 34]
# T5 — O MPRIS FIXO NO CLIQUE + O CONTADOR mm:ss / AO VIVO (o bug
# reproduzido: clicar Play/Pause na pílula fazia ela SUMIR; sem mídia
# ficava um espaço vivo entre #gamebtn e o volume):
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E194/E195: O CACHE NÃO MORRE COM O STOPPED (a ficha vive até o dono D-Bus fechar — o LIMPA de era morre com o FIM É FIM)" [crates/elite-daemon/src/mpris.rs: O CACHE NÃO MORRE COM O STOPPED]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E194: o TICKER da posição (Position a cada 1s APENAS enquanto Playing — zero wakeup em idle)" [crates/elite-daemon/src/mpris.rs: fn ticker_posicao() {]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E194: o Position VIVO pelo Get (o contador cala em qualquer falha — nunca quebra)" [crates/elite-daemon/src/mpris.rs: fn le_position(player: &str) -> Option<u64> {]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E194: o TEMPO no contrato do quadro (position_us + length_us com serde default — o fio tolera o velho)" [crates/elite-core/src/lib.rs: pub length_us: u64,]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E194: o contador SEGURO (mm:ss / mm:ss · AO VIVO na live — a fronteira 1s..24h da diretriz)" [crates/craft-bar-rs/src/state.rs: pub fn tempo_da_midia(]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E194: o RESTANTE mora no tooltip (o tempo que falta — a live não fala de resto)" [crates/craft-bar-rs/src/state.rs: pub fn resto_da_midia(]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E194: o label do contador na pílula (tabular-nums — os dígitos não dançam)" [crates/elite-core/assets/theme.css: #playerbtn #playertempo {]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E194: o COLAPSO TOTAL sem mídia (o contêiner inteiro desce — nenhum espaço vivo entre jogo e volume)" [crates/craft-bar-rs/src/ui.rs: s.player_tempo.set_visible(false);]
# T6 — O MODO DE JOGO DE 1 CLIQUE REAL (o glifo nítido, o toast sem spam):
file_has "jogo E194: o GAMEPAD nítido no assento (applications-games — o controle desenhado, não o glifo fino de input)" "crates/craft-bar-rs/src/ui.rs" 'applications-games-symbolic'
file_has "jogo E194→E199 F2: o ícone do jogo no OFF pelo TOM UNIFORME (@elite-text de sempre · roxo @elite-accent no ON — a bancada suavizou o branco do repouso)" "crates/elite-core/assets/theme.css" '#barbox #gamebtn image { color: @elite-text; }'
file_has "jogo E194: o TOAST com ID fixo de SUBSTITUIÇÃO (notify-send -r — o clique nº 1 e o nº 10 vestem UMA nota, nunca uma pilha)" "elite/airootfs/usr/local/bin/craft-game" '-r "${NOTE_ID:-4711}"'
# (o clique esquerdo DIRETO em craft-game toggle segue da E191 T2; o menu
# NUNCA teve o item "Modo de jogo" — o interruptor é o ÚNICO endereço)
# T7 — O SWAYNC CSS VÁLIDO, O HOVER ÚNICO E A ANCORAGEM/FECHAMENTO DOS
# MENUS (as evidências: o swaync abortava no boot com 'COULD NOT FIND CSS
# FILE!'; os menus craft-idle pintavam DUAS cores sobrepostas no hover;
# Sessão/Calendário/Rede longe da barra e sem destaque):
file_has "swaync E194: o MESTRE do PACOTE primeiro (o caminho de era lia o /etc/skel — só existe na Live; o rig instalado caía no fallback mínimo)" "crates/elite-daemon/src/supervise.rs" '"/usr/local/share/elite/swaync/style.css", "/etc/skel/.config/swaync/style.css"'
file_has "swaync E194: o par config.json do MESMO caminho do pacote (o par completo e válido antes da vaga)" "crates/elite-daemon/src/supervise.rs" '"/usr/local/share/elite/swaync/config.json", "/etc/skel/.config/swaync/config.json"'
file_has "css E194: O HOVER ÚNICO do item (o botão DENTRO do row nunca pinta — o row é o único, sem duas cores sobrepostas)" "crates/elite-core/assets/theme.css" '#pickwin list row button:hover,'
file_has "css E194: o disparador acende .on enquanto o menu vive (a regra geral da barra — ⏻, relógio e rede)" "crates/elite-core/assets/theme.css" '#barbox button.on image { color: @elite-accent-strong; }'
file_hasnt "css E194→F7: o CABEÇALHO da Sessão MORRE na folha (a regra de era aposenta com o label — a lei do CSS morto)" "crates/elite-core/assets/theme.css" 'letter-spacing: 0.08em;'
file_hasnt "bar E194→F7: o cabeçalho da Sessão MORRE no cardápio (o ⏻ já é o destaque — a diretriz da frente 7)" "crates/craft-bar-rs/src/ui.rs" 'cab.set_halign(gtk::Align::Center);'
file_has "bar E194: o disparador do RELÓGIO acende .on enquanto o calendário vive (o mesmo assento do ⏻)" "crates/craft-bar-rs/src/ui.rs" '.menu_cal'
file_has "menu E194: Snapshots SEM falha silenciosa (o rótulo de 9 da lei dos 16 + o toast honesto do AUR)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" '<item label="Snapshots">'
file_hasnt "menu E194: o rótulo Snapshots sem o (Btrfs) de 17 (a lei dos 16 — o detalhe do sistema é do comando, não do rótulo)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'label="Snapshots (Btrfs)"'
file_has "menu E194→F7: A ORGANIZAÇÃO EM BLOCOS LÓGICOS (seis grupos com a régua própria — o cardápio de ações de sistema)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'F7 (1.0-126) — O MENU EM BLOCOS LÓGICOS LIMPOS'
# T8 — O CRAFT-PREFS FORA, O VRR AUTOMÁTICO, O FASTFETCH NO $HOME VIVO E O
# TUMBLER '#' (a diretriz da bancada: a janela duplicada morre, o VRR
# compatível nasce ligado sem mão nenhuma, a saudação chega a TODO rig):
file_has "display v162: O VRR OPT-IN por padrão (a linha sem o campo adaptive nasce DESLIGADO — a ordem do dono: adaptive-sync 100% escolha do usuário, o toggle explícito vive no menu)" "$AIROOTFS/usr/local/bin/craft-display" '--adaptive-sync off
        fi'
file_has "display E194: a CERCA LARGA da recusa (qualquer erro 'adaptive' derruba o flag — o modo/link nunca fica preso ao VRR)" "$AIROOTFS/usr/local/bin/craft-display" "grep -qi 'adaptive'"
file_has "zsh E194: a SAUDAÇÃO migra ao ~/.zshrc VIVO (a MESMA guarda tripla do skel — grep-gated, idempotente)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'a SAUDAÇÃO do terminal MIGRADA para o ~/.zshrc'
file_has "tumbler E194: o comentário '#' da casa (o ';' de era veste o '=' ASCII puro do upstream)" "$AIROOTFS/etc/xdg/tumbler/tumbler.rc" '# ===================================================================='
file_hasnt "tumbler E194: o ';' de comentário MORRE (o keyfile do upstream fala '#')" "$AIROOTFS/etc/xdg/tumbler/tumbler.rc" '^;'
file_has "boot E194: o coolercontrold DESACOPLADO do graphical.target (o drop-in sem Before — as curvas nascem DEPOIS do desktop)" "$AIROOTFS/etc/systemd/system/coolercontrold.service.d/10-elite-boot.conf" 'After=graphical.target'
file_has "boot E194: o GRUB_TIMEOUT=2 + o REBUILD automático quando o GRUB vive (o cmdline novo vale no próximo boot)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'grub-mkconfig -o /boot/grub/grub.cfg'

# ══ E194-b (1.0-112 · o COMPLEMENTO CIRÚRGICO) — O UDISKIE XDG, A ══
# ══ LIMPEZA PÓS-ATUALIZAÇÃO, O RECONFIGURE IMEDIATO, O CRAFT-SNAP ══
# T1 — O UDISKIE PYTHON DE 58,6 MiB MORRE NA PORTA XDG (o automount é
# 100% nativo no ouvidor UDisks2 do daemon, 7,3 MiB):
file_has "udiskie E194-b: a máscara do skel amordaça o autostart XDG do pacote (mesmo basename + Hidden=true vence o /etc/xdg)" "$AIROOTFS/etc/skel/.config/autostart/udiskie.desktop" 'Hidden=true'
file_has "udiskie E194-b: o cinto do HOOK neutraliza o /etc/xdg/autostart na CARA (grep-gated — idempotente por transação)" "$AIROOTFS/usr/local/bin/elite-post-transaction" '/etc/xdg/autostart/udiskie*.desktop'
file_has "udiskie E194-b: o cinto do HOOK ceifa a instância viva por uid (58,6 MiB de volta pro dono)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'CEIFADA'
file_has "udiskie E194-b: a DOSE veste o MESMO cinto (a máscara do fóssil no $HOME vivo na porta do upgrade)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'udiskie*.desktop'
# T2 — A LIMPEZA AUTOMÁTICA SEGURA PÓS-ATUALIZAÇÃO (elite-clean --post-update):
file_has "clean E194-b: a porta --post-update existe (a automação da diretriz — só lixo de sistema)" "$AIROOTFS/usr/local/bin/elite-clean" 'post_update() {'
file_has "clean E194-b: o db.lck NUNCA colide (espera curta com teto de 15s — pacman/Octopi seguem donos do momento)" "$AIROOTFS/usr/local/bin/elite-clean" '/var/lib/pacman/db.lck'
file_has "clean E194-b: o paccache -rk1 da porta (1 versão por instalado — o cache não acumula história)" "$AIROOTFS/usr/local/bin/elite-clean" 'paccache -rk1'
file_has "clean E194-b: o tarball residual da dose colhido (o /tmp/elite-system-*.pkg.tar.zst de era)" "$AIROOTFS/usr/local/bin/elite-clean" '/tmp/elite-system-*.pkg.tar.zst'
file_has "clean E194-b: o fóssil do craft-prefs colhido (a crate morreu na E194 T8 — a sobra não fica)" "$AIROOTFS/usr/local/bin/elite-clean" '/usr/local/bin/craft-prefs'
file_has "clean E194-b: a notificação única por sessão viva (o total liberado no swaync — nada de pilha)" "$AIROOTFS/usr/local/bin/elite-clean" 'Elite: limpeza pós-atualização'
file_has "clean E194-b: o navegador é TERRITÓRIO INTOCÁVEL (a fronteira declarada na porta — Brave/Chromium/Firefox jamais são varridos)" "$AIROOTFS/usr/local/bin/elite-clean" 'PROIBIDO tocar em cache de navegador'
file_has "hook E194-b: a limpeza despachada em SEGUNDO PLANO pelo hook (nohup desacoplado — o pacman segue dono)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'nohup /usr/local/bin/elite-clean --post-update'
# T3 — O RECONFIGURE IMEDIATO (a atualização sem estado misto):
file_has "reconf E194-b: o WAYLAND_DISPLAY da sessão lido do environ do PRÓPRIO labwc (nada de chute de socket)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/proc/$_labwc_pid/environ'
file_has "reconf E194-b: o labwc --reconfigure NO CONTEXTO DO DONO (rc.xml/menu.xml entram em vigor NA HORA)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'labwc --reconfigure'
file_has "reconf E194-b: o SIGUSR2 na craft-bar-rs viva (a barra relê a folha mestra no mesmo instante)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'pkill -USR2 -u "$_auid_eb" -x craft-bar-rs'
# T4 → E195 T3 — O SNAPSHOTS É O TIMESHIFT OFICIAL (a diretriz do
#      princípio 2: o craft-snap caseiro morre com o binário — o item do
#      menu abre o gerenciador GTK COMPLETO da comunidade pelo root-gui):
file_has "menu E195→v156: Snapshots abre o BTRFS-ASSISTANT DIRETO (o par do snapper — a execução direta é a lei da v156)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'command="craft-root-gui btrfs-assistant"'
file_hasnt "menu E195: o craft-snap NÃO VOLTA no item (o lançador caseiro morreu)" "elite/airootfs/etc/skel/.config/labwc/menu.xml" 'command="craft-snap"'
file_hasnt "tree E195: o craft-snap.rs NÃO VOLTA (o bin morreu com o wrapper)" "crates/craft-tools/src/bin" 'craft-snap.rs'
file_hasnt "toml E195: o [[bin]] craft-snap NÃO VOLTA na esteira" "crates/craft-tools/Cargo.toml" 'name = "craft-snap"'
file_line_exact "pkg E195→E198: o btrfs-assistant de [extra] entra na ISO (o par do snapper — o gerenciador Qt completo da comunidade)" "$PKG" 'btrfs-assistant'
file_hasnt "pkg E195: a VEDAÇÃO de timeshift NÃO VOLTA no packages.remove (o rei é o timeshift oficial)" "elite/packages.remove" '^timeshift$'
file_has "build E195→E198: o btrfs-assistant entra na ISO (packages.add veste a gaveta E o depends= entrega no rig)" "elite/packages.add" 'btrfs-assistant'
# T5 — O TECLADO SOB DEMANDA + O HOVER DE COR ÚNICA:
file_has "pick E194-b: a janela_camada dos seletores veste o ONDEMAND (a mesma guarda is-active dos menus ancorados)" "crates/craft-tools/src/lib.rs" 'pub fn janela_camada'
file_has "css E194-b: O HOVER DE COR ÚNICA com TEXTO CLARO (o grafite @elite-surface + o #f8fafc por cima — 10.26:1 AAA)" "crates/elite-core/assets/theme.css" '#pickwin list row:hover { background: @elite-surface; }'
file_has "css E194-b: o hover do item veste o TEXTO CLARO bright (o contraste sobe no hover — nunca cai)" "crates/elite-core/assets/theme.css" '#pickwin list row:hover button {'
file_has "css E194-b: a seleção segue o hover INVERTIDO da escola libadwaita (acento suave + texto escuro — 9.23:1 AAA)" "crates/elite-core/assets/theme.css" '#pickwin list row:selected {'
# T6 — O DOCK TOGGLE DO DIREITO (o carimbo do fechou_em vira consulta pública):
file_has "dock E194-b: o carimbo do último fecho é consulta PÚBLICA (o MESMO juiz do alterna da barra)" "crates/craft-tools/src/lib.rs" 'pub fn acabou_de_fechar'
file_has "dock E194-b: o 2º direito NO MESMO ícone fecha NA HORA (o toggle consulta o carimbo — sem reabrir e sem piscar)" "crates/craft-dock-rs/src/ui.rs" 'menu.acabou_de_fechar()'

# ══ E196 (1.0-114 · A AUDITORIA PRÉ-ISO) — A BLINDAGEM DA TRANSIÇÃO, ══
# ══ O LIMIAR DO GESTO, A DENYLIST DO YAD E O PAPEL HONESTO ══
# A1 — A REDE FECHA O CICLO (main.conf curado, handover SEM reboot, wpa
#      nunca mascarado, o limiar do scroll come o eco do trackpad):
# E200 F2 — A SUÍTE NATIVA NA ÁRVORE (o main.conf do iwd com o DHCP
# DESLIGADO — o networkd é o dono do IP; o par .network veste os DOIS
# meios com DHCP+RA; a gramática de entrega é o cinto E150)
file_has "conf E200: o main.conf do iwd com EnableNetworkConfiguration false (um dono por papel: o DHCP é do networkd)" "elite/airootfs/etc/iwd/main.conf" 'EnableNetworkConfiguration=false'
file_has "conf E200 F2: o 10-wired.network veste TODO fio (en* + eth* + Type=ether — o match de nome da casa com a prova do TIPO)" "elite/airootfs/etc/systemd/network/10-wired.network" 'Name=en* eth*'
file_has "net v158: o 10-wireless.network casa o rádio pelo TYPE (a identidade de verdade do link — wlo1 do VAIO FE16 E wlan0 de era, o mesmo lease)" "elite/airootfs/etc/systemd/network/10-wireless.network" 'Type=wlan'
file_hasnt "net v158: o curinga de NOME morreu do 10-wireless (o 'potentially unpredictable interface name' do networkd morre com ele — o nome do rádio é do firmware)" "elite/airootfs/etc/systemd/network/10-wireless.network" 'Name=wl*'
file_has "build E200 F2: os mestres 10-* da rede nativa NO CINTO do pacote (iwd + networkd — o cinto E150 entrega, nunca o install por cima)" ".ci/build.sh" 'usr/local/share/elite/networkd/10-wired.network'
file_has "build E200: a marca @net_install@ no molde do PKGBUILD (o belt instala os mestres no pacote)" ".ci/build.sh" '@net_install@'
file_has "build E196: a marca @cm_rm@ no pre_install do molde (o cinto sai limpo na desinstalação)" ".ci/build.sh" '@cm_rm@'
file_has "hook E200: a entrega E150 dos mestres na dose (AUSENTE nasce, DIVERGENTE renova com .bak ÚNICO — idempotente, o loop dos três)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'RENOVADO (cmp divergia do mestre'
file_has "hook E196: o HANDOVER SEM REBOOT (o connman sobe PRIMEIRO, o NM vivo desce DEPOIS na MESMA dose — um dono de dhcp só)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'HANDOVER COMPLETO'
# E200 F2 — o wpa_supplicant APOSENTOU (o supplicant é o iwd; o
# contrato veda a volta dele ao wants — nunca mask, o fóssil só sai)
file_has "hook E200: o wpa_supplicant FORA do wants na dose (o supplicant da casa é o iwd — um só, nunca dois)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for _e200_r in connman.service NetworkManager.service'
file_has "hook E196: o alias D-Bus de era do NM sai do /etc/systemd/system (o cinto fecha sozinho no upgrade solto)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'dbus-org.freedesktop.NetworkManager1.service'
file_has "bar E196: o LIMIAR do gesto vestido NO handler (o eco fracionário ~0.1 do trackpad NÃO troca o meio)" "crates/craft-bar-rs/src/ui.rs" 'dy_de_gesto(dy)'
file_has "bar E196: o LIMIAR é pub e testado no state (a fronteira abs >= 0.5 — a direção nunca decide)" "crates/craft-bar-rs/src/state.rs" 'pub fn dy_de_gesto'
file_has "bar E196: o TETO de 10s do um_longo (aliado engasgado nunca pendura a worker thread)" "crates/craft-bar-rs/src/ui.rs" 'morto pelo teto de 10s'
file_has "bar F24→F29: o toast HONESTO do daemon calado (a voz nomeia a ausência — do MEIO agora, rádio ou cabo)" "crates/craft-bar-rs/src/ui.rs" 'O daemon calado — a rede fica' 
file_has "tune E196: o alias rede aponta pra elite-abre-rede (o craft-net morto NÃO volta pelo verbos-2 nos rigs vivos)" "$AIROOTFS/usr/local/bin/elite-tune" "alias rede='elite-abre-rede'"
file_hasnt "tune E196: o craft-net morto NÃO VOLTA no elite-tune" "$AIROOTFS/usr/local/bin/elite-tune" "alias rede='craft-net'"
file_hasnt "polkit E196: a regra NetworkManager MORREU com o NM (nada julga ação fantasma na 49-desktop)" "$AIROOTFS/etc/polkit-1/rules.d/49-elite-desktop.rules" 'org.freedesktop.NetworkManager.'
# v176 — A CONSOLIDAÇÃO DA 49-ELITE-DESKTOP: o arquivo de era NUNCA
# viajou no pacote (o rig carregava o fóssil de ISO com o bloco NM
# morto) — as ações vivas migraram para a 50-elite-power.rules (a
# gramática wheel && active, MAIS ESTREITA que o local && active de
# era) e o fóssil sai da árvore E do rig (aposentado .elite-fossil
# pela dose, com voz)
if [ ! -e "$AIROOTFS/etc/polkit-1/rules.d/49-elite-desktop.rules" ]; then
    t_ok "polkit v176: o 49-elite-desktop.rules SAIU da árvore (o fóssil de ISO que nunca viajou no pacote — as ações vivas moram na 50 consolidada)"
else
    t_fail "polkit v176: o 49-elite-desktop.rules devia ter saído da árvore (a consolidação v176)" "o fóssil segue em $AIROOTFS/etc/polkit-1/rules.d/"
fi
file_has "polkit v176: a 50-elite-power consolidada cobre o power-off do wheel ativo (a ação viva migrada da 49-desktop)" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-power.rules" 'org.freedesktop.login1.power-off'
file_has "polkit v176: a 50-elite-power consolidada cobre o reboot do wheel ativo" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-power.rules" 'org.freedesktop.login1.reboot'
file_has "polkit v176: a 50-elite-power consolidada cobre o hibernate do wheel ativo" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-power.rules" 'org.freedesktop.login1.hibernate'
file_has "polkit v176: o suspend-ignore-inhibit segue coberto (o craft-suspend e a queda do idle vestem systemctl suspend -i)" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-power.rules" 'org.freedesktop.login1.suspend-ignore-inhibit'
file_has "polkit v176: o fuso/NTP timedated1.* segue coberto na 50 consolidada" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-power.rules" 'org.freedesktop.timedated1.'
file_hasnt "polkit v176: a gramática legada local&&active NÃO volta (o wheel ativo é o juiz da casa)" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-power.rules" 'subject.local'
file_has "polkit v176: a dose APOSENTA o fóssil do rig com voz (.elite-fossil, nunca apagado às cegas)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '49-elite-desktop.rules.elite-fossil'
file_has "pick E196: o W-n promete a PORTA REAL (elite-abre-rede/connman-gtk — não o editor morto de era)" "crates/craft-tools/src/lib.rs" 'as redes (elite-abre-rede'
file_has "dump E200: o censo de pacotes fala IWD (o networkmanager/connman de era reportariam ausente para sempre)" "crates/craft-dump-rs/src/main.rs" '"iwd"'
file_has "hook E196: o papel nomeia o dono de verdade do wpa (o ConnMan ativa por demanda — o NM morreu)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'o ConnMan o ativa por demanda'
# A3 — A DOCK E O GESTO (o yad fantasma, o display que degrada):
file_has "dock E196: o yad na DENYLIST interna (o diálogo do tune/appimage/flatpak NUNCA vira ícone fantasma)" "crates/craft-dock-rs/src/ui.rs" 'app_id.starts_with("yad")'
file_has "dock E196: o calamares na DENYLIST idem (o instalador da live não é app do dono)" "crates/craft-dock-rs/src/ui.rs" 'app_id.starts_with("calamares")'
file_has "dock E196: o prefixo elite. COM PONTO fechado (a janela latente dos IDs GTK da casa)" "crates/craft-dock-rs/src/ui.rs" 'app_id.starts_with("elite.")'
file_has "dock E196: o yad no RAW_DENY_STEMS (o stem cru também morre)" "crates/craft-dock-rs/src/icons.rs" '"yad",'
file_has "dock E196: o calamares no RAW_DENY_STEMS idem" "crates/craft-dock-rs/src/icons.rs" '"calamares",'
file_has "dock E196: o expect do display GDK MORREU (degradação honesta — o glifo cobre, a dock não pânica)" "crates/craft-dock-rs/src/ui.rs" 'display.as_ref().map(gtk::IconTheme::for_display)'
# A2 — O SNAPSHOTS DE PONTA A PONTA (a gaveta roteada, o fóssil colhido):
file_has "root-gui E196: o timeshift-launcher roteado pelo lançador na DOSE (o wrapper morre — o timeshift-gtk DIRETO)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_bin="timeshift-gtk"'
file_has "root-gui E196: o timeshift-launcher roteado na PORTA DA TRANSAÇÃO idem" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'timeshift-launcher'
file_has "fossil E196: o craft-snap.desktop COLHIDO dos $HOME de era (a gaveta nunca indexa o morto)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'craft-snap.desktop'
# A5 — O RUSTDOC VERDE (os argv[0] em code spans — o parser nunca engole):
file_has "doc E196: o argv[0] do procapp em code span (o rustdoc -D warnings nunca engole o bracket)" "crates/craft-dock-rs/src/procapp.rs" '`argv[0]`'

# ══ E197 (1.0-115 · O HOTFIX PÓS-BANCADA) — A CURA DOS ACHADOS DO ══
# ══ DUMP-114-COMPLETO NA RAIZ (timeshift, chaveiro 32B, swaync, autostart) ══
# T1 — O TIMESHIFT É PACOTE DO RIG (o menu Snapshots aponta pra um binário
#      que o canal nunca entregou):
file_has "build E197→E200→F13→F16→F29→v153: a suíte da forma final em depends do elite-system (o rig instala na MESMA transação da dose — zero comando manual; o cinto E75.1 do bounty veste os binários que o daemon e o rc.xml INVOCAM e o par F16 veste o guiado elite-secureboot e o autostart do Secret Service; F29: o gamemode entra para o renice do ouvidor e o file-roller saiu para o xarchiver; F33: o gpu-screen-recorder do botão de gravação entra, o archcraft-grub-theme aposenta com o tema EMBARCADO; v156: o cliphist aposentou com o W-v)" ".ci/build.sh" 'ffmpegthumbnailer resources firefox papirus-icon-theme pacman-contrib wireplumber libpulse playerctl swayosd brightnessctl sbctl gamemode gnome-keyring inotify-tools rtkit wl-clipboard power-profiles-daemon)'
file_has "ci E197: o timeshift NO CINTO do container (a lição E75.1 pela terceira vez — a run 46345786735 morreu em 'Missing dependencies: timeshift'; o makepkg confere o depends contra o AMBIENTE DE BUILD)" ".ci/build.sh" 'blueman fastfetch \'
file_has "ci F5→F29: a suíte no CINTO dos DOIS ramos do preflight SEM a linha de impressão e SEM o par ufw/gufw (o belt só carrega o que a dose pede; o extrator e o gamemode F29 entram)" ".ci/build.sh" 'meson ninja btrfs-assistant iwd'
# T2 — O CHAVEIRO JULGADO PELA SAÚDE, NÃO PELO SELO (o stub de 32 bytes
#      enganava o [ -f ] e o stamp de 24h prendia a cura para sempre):
file_hasnt "keys E197→F10: o LIMIAR de 1024 nos DOIS anéis NÃO volta (a contagem real de chaves é o juiz)" "$AIROOTFS/usr/local/bin/craft-fix-keys" '[ "$_kb_tam" -lt 1024 ]'
file_has "keys E197→F10: a SAÚDE (a contagem) julgada ANTES de qualquer selo" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'F10 — O PORTÃO DA SAÚDE REAL'
file_has "keys E197→F10: o SELO SÓ NASCE COM O ANEL REAL (≥ 5 chaves + CachyOS — o -Sy prova a REDE, nunca o ANEL)" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'F10 — O SELO SÓ NASCE COM O ANEL REAL'
file_has "keys E197→F10: o anel re-lido DEPOIS da cura local (a contagem no chão)" "$AIROOTFS/usr/local/bin/craft-fix-keys" '_anel="$(_anel_texto)"'
file_has "dose E197→E198: o LIMIAR de 1024 nos DOIS anéis no garante_keyring do elite-dose (a mesma régua, o .gpg julgado pelo tamanho)" "$AIROOTFS/usr/local/bin/elite-dose" '[ "$_kbx_tam" -lt 1024 ] && [ "$_kbg_tam" -lt 1024 ]'
# T3 — O SWAYNC 0.12.6 COM A DUPLA DEFAULT NO CHÃO (o crash-loop
#      'COULD NOT FIND CSS FILE!' mesmo com --config/--style no $HOME):
file_has "swaync E197: o /etc/xdg/swaync RESTAURADO na dose (o par default nasce do belt — a gramática E150)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'O /ETC/XDG/SWAYNC RESTAURADO'
file_has "swaync E197: o /etc/xdg/swaync RESTAURADO na transação idem (a porta que TODO pacote cruza)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'O PAR DO SWAYNC NAS DUAS PORTAS'
file_has "swaync E197: o par do $HOME nasce do belt na transação (o cinto para o login que chega antes do daemon)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'NASCEU do belt na transação'
file_has "daemon E197: o DIAGNÓSTICO honesto do /etc/xdg/swaync no supervisor (o papel nomeia — a cura é dos hooks)" "crates/elite-daemon/src/supervise.rs" 'E197 T3 — O DIAGNÓSTICO DA PORTA DE SISTEMA'
# T4 — A AUTO-CURA SINTÁTICA DO AUTOSTART (o fi/elif órfão matava a
#      sessão inteira no login):
file_has "autostart E197: a CURA SINTÁTICA na dose (sh -n juiz, a linha nomeada pelo parser sai, fallback com .bak)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'AUTO-CURA SINTÁTICA'
file_has "autostart E197: a CURA SINTÁTICA na transação idem" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'A AUTO-CURA SINTÁTICA DO AUTOSTART'
file_has "autostart E197: o /etc/xdg/labwc/autostart NASCE DO BELT na dose (o fallback tem chão — sem file-conflict com o vendor)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'install -m644 /usr/local/share/elite/labwc/autostart'
file_has "autostart E197: o /etc/xdg/labwc/autostart NASCE DO BELT na transação idem" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'install -m644 /usr/local/share/elite/labwc/autostart'
file_has "autostart E197: os blocos órfãos casados pelo parser (fi/else/elif/then — os dois formatos de erro, bash e dash)" "$AIROOTFS/usr/local/bin/elite-post-transaction" "*fi*|*elif*|*else*|*then*)"
file_has "autostart E197: a cura veste DEPOIS da expurga na dose (o fi órfão SEM palavra de residente era invisível)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'a cura sintática VESTE DEPOIS da expurga'
# T5 — O ONLINE CHECK DE UM FÔLEGO (o spam do ipv6.connman.net de 4 em 4
#      minutos morre):
file_has "conf E200: o resolv.conf é o STUB do resolved (127.0.0.53 — o DNS unificado da casa)" "elite/fragments/elite-customize.sh" 'stub-resolv.conf'
file_has "hook E200: os mestres entregues NA TRANSAÇÃO (o belt iwd/networkd veste na porta da dose — ausente nasce, sem cabeçalho renova)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'usr/local/share/elite/networkd/$_e200_n'
file_has "hook E200: o try-restart do iwd com o conf novo veste NA HORA (a dose sem reboot — blip de rádio, nunca queda de sessão)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl try-restart iwd.service'
# T6 — OS METADADOS E OS BANNERS (o Qkk cala, o xhost não acorda para o
#      display do greeter, o papel fala a verdade da era):
# E201 Complemento — a régua COMPLETA (dono E modo nos DOIS endereços) venceu
# o chgrp de era: os contratos novos vestem no bloco E201 do fim da fase
file_has "daemon F9: o obituário do default de sessão no papel do arranque (zero Xwayland no boot — a diretriz da frente 9)" "crates/elite-daemon/src/main.rs" 'F9: zero'
file_has "daemon F9: o BUS antes das superfícies (o bus.sock nasce ANTES da barra e da dock — o handshake do §12 prova o par)" "crates/elite-daemon/src/main.rs" 'O BUS ANTES DAS SUPERFÍCIES'
file_has "daemon E201: o banner fala a pilha nativa de verdade (iwd + networkd por evento — o papel não mente)" "crates/elite-daemon/src/main.rs" 'iwd+networkd por evento'
file_has "bar F17→F20: o banner 1.0-140 F20 (a dose viva no papel da barra — o gerenciador central de overlays)" "crates/craft-bar-rs/src/ui.rs" '1.0-140 F20 · o gerenciador central de overlays'
file_has "bar F17→F31: a VERSION nasce do CARGO (o drift 1.0.133→135→147 dos dumps morre — o banner é o Cargo.toml da dose)" "crates/craft-bar-rs/src/main.rs" 'pub const VERSION: &str = env!("CARGO_PKG_VERSION")'


# ══ E198 (1.0-116 · O HOTFIX DE BANCADA) — AS SEIS CURAS DO DUMP DA ══
# ══ 1.0-115: btrfs-assistant, connman-gtk, jogo/calendário, MPRIS, ══
# ══ dock/brave-origin e a higiene da top bar + o chaveiro .gpg ══

# ── T1 — O SNAPSHOTS É O BTRFS-ASSISTANT (o par do snapper) ──────────
file_has "build E198 T1: o menu.xml VIVO migra o timeshift de era na DOSE (backup .bak-elite-ba — o skel é absent-only)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'menu.xml.bak-elite-ba'
file_has "build E198 T1: a migração idem na TRANSAÇÃO (a porta que TODO -Syu cruza)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'menu.xml.bak-elite-ba'
file_has "rootgui E198 T1: o FILO DE WAYLAND do Qt (o WAYLAND_DISPLAY só viaja com o SOCKET VIVO do dono — o btrfs-assistant abre nativo)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'WAYLAND_DISPLAY=$WAYL'
file_has "rootgui E198 T1: o fio SÓ veste com o socket no chão (o env de sessão morta é mentira — a régua do DISPLAY)" "$AIROOTFS/usr/local/bin/craft-root-gui" '[ ! -S "$XDG_RUNTIME_DIR/$WAYL" ]'

# ── T2 — O CONNMAN-GTK DE FONTE PINADA (o AUR-ONLY nasce no build) ──
# E200 F1 — ZERO BUILDS PKGBUILD EXTERNOS NO CI (a auditoria fechou o
# círculo da E201 F1b: a fila do makepkg é o pin único + os shims
# vendados estritamente necessários + o pacote da casa — o pywal órfão
# saiu, o pacman -Qm da instalação limpa segue só com o pin da casa)
file_has "build E201 F1b→v160: a fila do makepkg veste a auditoria REAL (pywal órfão FORA; o binário de teclado sintético de era FORA; o shim + o pin + o pacote único)" ".ci/build.sh" 'PKG_LIST=(qt5-virtualkeyboard iwgtk elite-system)'
# v160 — O BINÁRIO DE TECLADO SINTÉTICO MORREU COM O PULO DE MESA: o daemon
# só REGISTRA a troca que o bind do rc.xml já fez (DeskSet/DeskStep) e o
# foco é nativo do protocolo — a fonte vendada, o PKGBUILD, o pacote e o
# guard do repo-local saem NO MESMO gesto (a fila encolhe, o papel também)
file_absent "build v160: a FONTE VENDADA do binário de era saiu do repo (o tarball não volta — o pulo morreu com o usuário)" "vendor/wlrctl-0.2.2.tar.gz"
file_hasnt "build v160: o build.sh NUNCA mais fala do binário de era (fonte, PKGBUILD, pacote e guard enterrados)" ".ci/build.sh" 'wlrctl'
file_hasnt "pkg v160: o pacote de teclado sintético SAIU da ISO (o foco é nativo do protocolo no elite-daemon)" "elite/packages.add" 'wlrctl'
file_has "build E201 F1b: o ramo do canal veste o PIN da Política A junto do pacote único (o PACKAGES_ONLY soma os DOIS)" ".ci/build.sh" 'PKG_LIST=(iwgtk elite-system)'
file_hasnt "build E201 F1b: o pywal órfão NÃO volta à fila (o estágio dele colhido — a fila bate com o FORMA-FINAL §3a)" ".ci/build.sh" 'mkdir -p /tmp/elite-src/python-pywal'
file_has "canal E201 F1: o db adversa o par da casa (elite-system + o iwgtk pinado da Política A — o repo-add soma os DOIS)" ".github/workflows/publish-packages.yml" 'PKGARGS="elite-system-*.pkg.tar.zst iwgtk-*.pkg.tar.zst"'
file_has "canal E201 F1: a dieta da loja cobre o par (uma versão só no ar de CADA pacote da casa)" ".github/workflows/publish-packages.yml" 'for nm in elite-system iwgtk; do'
file_has "canal E201 F1: o upload soma o pin (o iwgtk sobe junto do elite-system — a dose do rig recebe os DOIS)" ".github/workflows/publish-packages.yml" 'elite-system-*.pkg.tar.zst iwgtk-*.pkg.tar.zst'
file_has "build E198 T2.2: o pacote ÚNICO sem gêmeo -debug (a run 46354012090 pariu o par — a lei E103: o db adversa só o que embarca)" ".ci/build.sh" 'options=(!debug)'
# E200 F1 → E201 F1 — O ESTÁGIO DE GUI DE REDE é o PIN da Política A (o
# único build externo pinado; o connman-gtk de era nunca voltou)
file_has "rede E201 F1: a porta única abre o iwgtk como PADRÃO (a Política A — o pin da casa no [elite-local], nunca promessa de repo de terceiro)" "$AIROOTFS/usr/local/bin/elite-abre-rede" 'Política A E201'

# ── T3 — O MODO DE JOGO E O CALENDÁRIO HONESTOS ─────────────────────
file_has "bar E198 T3: o clique do jogo PEDE PELO BUS (o estágio real volta pelo fio GameMode — o flip otimista de era mentia)" "crates/craft-bar-rs/src/ui.rs" 'pede_jogo(&bus, elite_core::GameCmd::Toggle)'
file_has "bar F5: o DIREITO alterna COMO o esquerdo (a diretriz da reescrita: clique esquerdo OU direito — um verbo, uma verdade)" "crates/craft-bar-rs/src/ui.rs" 'pede_jogo(&bus, elite_core::GameCmd::Toggle)'
file_has "bar E198 T3: o fóssil do pill waybar MORREU na barra (a METADE do glifo duplo)" "crates/craft-bar-rs/src/ui.rs" 'O SIGRTMIN+8 MORREU'
file_has "bar E198 T3: o parser do JSON de era sepultado COM VOZ (o eco do glifo Nerd que a fonte não tinha)" "crates/craft-bar-rs/src/state.rs" 'O JSON_TEXT DO WAYBAR MORREU COM O PILL'
file_has "bar E198 T3: o calendário veste SÓ o botão do MEIO no gesture (o 1 é do clicked — o toggle duplo do capture morre)" "crates/craft-bar-rs/src/ui.rs" 'O ELSE DE ERA ENGOLIA O BOTÃO 1'

# ── T4 — O MPRIS QUE NÃO SOME NA PAUSA ───────────────────────────────
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E198 T4: o CAMPO VAZIO não vence o cache (o Previous da 1ª faixa não mata a ficha — a cascata morre)" [crates/elite-daemon/src/mpris.rs: .filter(|t| !t.is_empty())]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E198 T4: o juízo None NÃO MATA o cache (a ficha só morre com o DONO D-Bus)" [crates/elite-daemon/src/mpris.rs: O JUÍZO NONE NÃO MATA MAIS O CACHE]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E198 T4: a leitura OPACA do censo (o ERRO de caminho nunca é fim — a pausa não emite evento para re-vestir)" [crates/elite-daemon/src/mpris.rs: enum LeituraPlayer]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E198 T4: o juízo puro do censo sem candidatos (a porta dos testes da varre_players)" [crates/elite-daemon/src/mpris.rs: pub fn censo_esconde]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris E198 T4: o silêncio honesto do censo opaco (o estado de sempre fica — o papel nomeia)" [crates/elite-daemon/src/mpris.rs: erro de leitura nunca é fim]

# ── T5 — A DOCK COLADA, O BRAVE-ORIGIN E O POLIMENTO ─────────────────
file_has "dock E198 T5: UMA posição só ANTES do map (o duplo posicionamento pós-show de era piscava no lugar errado)" "crates/craft-tools/src/lib.rs" 'UMA POSIÇÃO SÓ, ANTES DO MAP'
file_has "dock E198 T5: o COLCHÃO de queda (sem geometria a janela desce na BASE — nunca o centro da tela)" "crates/craft-tools/src/lib.rs" 'fn colchao_da_base'
file_has "dock E198 T5: o CANÔNICO casa o app_id brave-origin no pin de sempre (o guard vê o mapeamento — o ícone não fica órfão)" "crates/craft-dock-rs/src/sock.rs" 'pub fn canon'
file_has "dock E198 T5: o RESSYNC da volta da mesa (o verbo Snapshot pede o quadro fresco ao daemon)" "crates/craft-dock-rs/src/ui.rs" 'pede_verbo(st, elite_core::BusReq::Snapshot)'
file_has "dock E198 T5.3: o RESSYNC SÓ NA MUDANÇA REAL (a run 8cf3bb1 flagrou o LOOP perfeito: Snapshot → boas_vindas → Workspace → Snapshot... cada volta UMA conexão nova — 79% de CPU em idle; o guard da mudança corta o ciclo)" "crates/craft-dock-rs/src/ui.rs" 'O RESSYNC SÓ NA MUDANÇA REAL DA MESA'
file_has "dock E198 T5: o índice de .desktop veste o canônico (a rota raw acha o brave-browser de sempre)" "crates/craft-dock-rs/src/icons.rs" 'let c = crate::sock::canon(key);'
file_has "pick E198 T5→F35: a largura é a régua do seletor universal (o card medido do #portalwin — os rótulos CABEM INTEIROS)" "crates/craft-portal-chooser/src/ui.rs" 'scroll.set_propagate_natural_width(true)'
file_has "pick E198 T5→F35: a altura da janela nasce do CONTEÚDO (o --lines da contagem — nunca o chute de era)" "$AIROOTFS/usr/local/bin/craft-pick" '--lines "$_ck_linhas" --width "$LARGURA"'
file_has "bar E198 T5: o divisor de sessão DESCE sem contador (o ponto azul residual entre Bluetooth e Energia morre no desktop)" "crates/craft-bar-rs/src/ui.rs" 'sep_sessao.set_visible(false)'
file_has "css E198 T5: o divisor TEM corpo (12px — LINHA, nunca o pixel solto de 1px)" "crates/elite-core/assets/theme.css" 'min-height: 12px'
file_has "bar E198 T5: o tooltip do áudio viva o NOME do sink no gesto também (o mixer de era era só número)" "crates/craft-bar-rs/src/ui.rs" 'Áudio · {} · {}%'

# ── T5 — O CHAVEIRO .GPG (a régua do tamanho veste o anel de sempre) ─
file_has "keyring E198 T5: o anel pubring.gpg julgado pelo TAMANHO na dose (a mesma régua do kbx — o .gpg de era era existência só)" "$AIROOTFS/usr/local/bin/elite-dose" '_kbg_tam="$(wc -c <"$_kbg"'
file_has "keyring E198 T5: o 0755 do gnupg na dose (a travessia do diretório — a leitura sem sudo precisa do caminho)" "$AIROOTFS/usr/local/bin/elite-dose" 'run_root chmod 0755 /etc/pacman.d/gnupg'
file_has "keyring E198 T5: o 644 veste os TRÊS anéis na dose (o .gpg de era ficava 600)" "$AIROOTFS/usr/local/bin/elite-dose" 'pubring.gpg /etc/pacman.d/gnupg/trustdb.gpg'
file_has "keyring E198 T5→F10: o anel .gpg entra na CONTAGEM do fix idem (o gpg lê os dois anéis)" "$AIROOTFS/usr/local/bin/craft-fix-keys" '--list-keys --with-colons'
file_has "keyring E198 T5→F10: o selo nasce com o anel REAL contado (o .gpg de era era invisível ao selo)" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'if _anel_saudavel "$_anel"; then'
file_has "keyring E198 T5: o 0755 + o 644 dos três anéis no fix idem" "$AIROOTFS/usr/local/bin/craft-fix-keys" '"$_GNUPG/pubring.gpg" "$_GNUPG/trustdb.gpg"'

# ══ E201 (1.0-119 · A POLÍTICA A RATIFICADA + O CI + OS DÉBITOS) ══════
# ══ O GATE PRÉ-ISO: pin, fila, cron, kernel, debloat, fastfetch, ══════
# ══ polkit — os contratos da dose que fecha a pendência de ISO ═══════

# ── F1 — O PIN DA POLÍTICA A (o ÚNICO build externo pinado) ───────────
file_has "build E201 F1: o pin do iwgtk por TAG upstream (a Política A — o build externo ÚNICO da casa)" ".ci/build.sh" 'IWGTK_PIN="v0.9"'
file_has "build E201 F1: o sha256 do tarball pinado (o determinismo da Política A — tag + sha juntos)" ".ci/build.sh" 'IWGTK_SHA256="84a82dc730fe536034a65d148840e975c1353f4114db527439170ff410583d31"'
file_has "build E201 F1: a GUARDA ALTA do pin (divergiu o tarball, a build MORRE com o réu nomeado)" ".ci/build.sh" 'política A — o tarball do iwgtk divergiu do pin'
file_has "build E201 F1: o sha256sums= do PKGBUILD do iwgtk (o mesmo selo dos bytes exatos)" ".ci/build.sh" "sha256sums=('84a82dc730fe536034a65d148840e975c1353f4114db527439170ff410583d31')"
file_has "build E201 F1: o iwgtk compila no prefix /usr (a lição E198 T1 do endereço de comunidade)" ".ci/build.sh" 'meson setup build --prefix=/usr'
file_has "build E201 F1/E201-b: o cinto do canal veste as deps do pin (qrencode + scdoc — a lei E75.1 no belt; o yay é AUR-only, FORA do belt do container Arch)" ".ci/build.sh" 'firefox papirus-icon-theme pacman-contrib qrencode scdoc'
file_has "build F13: o cinto dos DOIS ramos veste o papirus-icon-theme (o depends= novo e a lei E75.1)" ".ci/build.sh" 'resources firefox papirus-icon-theme pacman-contrib qrencode' 
file_has "build E201-b: o depends do iwgtk veste o NOME Arch da lib (qrencode — o pacote [extra] que fornece o libqrencode.pc)" ".ci/build.sh" 'depends=(gtk4 qrencode iwd)'
file_hasnt "build E201-b: o depends= do pacote único NÃO exige o yay (AUR/[cachyos]-only — a run 299 morreu nele; o RIG o recebe pelo packages.add)" ".ci/build.sh" 'firefox yay)'
if grep -qE '^iwgtk$' "elite/packages.add" 2>/dev/null; then
    t_ok "pct E201 F1: a LINHA viva do iwgtk no packages.add (a ISO nasce com ele — a Política A)"
else
    t_fail "pct E201 F1: a linha viva do iwgtk no packages.add" "a entrada iwgtk não está sozinha em linha ativa"
fi
file_has "dose E201 F1 → 1.0-120 F1: o iwgtk veste no rig pelo CORPO do worker (idempotente --needed com o banco LIVRE de verdade — fora do processo ALPM)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'pacman -S --needed --noconfirm iwgtk'
file_has "forma E201 F1: o FORMA-FINAL ratifica a Política A por escrito (§3a — o mesmo commit da dose)" "docs/FORMA-FINAL.md" 'Política A ratificada'
file_has "forma E201 F1b: a fila auditada no papel (pywal órfão fora; os shims vendados nomeados com o dependente vivo)" "docs/FORMA-FINAL.md" 'Política A ratificada — a fila `makepkg` do CI (E201)'
# a interseção add∩remove ZERO já veste pelo bloco E200 de sempre (o
# contrato da auditoria dos mirrors — o iwgtk só é prometido, nunca
# prometido E removido na mesma dose)

# ── F2 — O CI OTIMIZADO + O VIGIA DE CLI ──────────────────────────────
file_has "canal E201 F2: os grupos de log no makepkg do canal (::group:: — o olho abre só o que quebrou)" ".github/workflows/publish-packages.yml" '::group::makepkg'
file_has "canal E201 F2: a CAUSA RAIZ no resumo do canal (os últimos gritos dos logs viajam com o vermelho)" ".github/workflows/publish-packages.yml" 'Causa raiz (nas falhas'
file_has "canal E201 F2: o resumo corre MESMO em falha (if: always — o papel nunca fica mudo)" ".github/workflows/publish-packages.yml" 'if: always()'
file_has "suite E201 F2: a causa raiz no veredito da suíte (a fase que quebrou entra no resumo)" ".github/workflows/tests.yml" 'Causa raiz (a cadeia que quebrou)'
file_absent "ci PR1: o workflow agendado do vigia foi removido" ".github/workflows/maintenance-cron.yml"
file_exists "ci E201 F2: o vigia de CLI existe (o retrato da CI no terminal da bancada)" "scripts/ci-health-check.sh"
file_has "ci E201 F2: o vigia de CLI sem credencial é aviso honesto e exit 0 (nunca hard-fail)" "scripts/ci-health-check.sh" 'sem hard-fail'
# o shellcheck REAL do vigia (a lente da casa julga o script novo — o
# mesmo passo de qualidade dos irmãos de scripts/)
if command -v shellcheck >/dev/null 2>&1; then
    if shellcheck -S warning -x scripts/ci-health-check.sh >/dev/null 2>&1; then
        t_ok "ci E201 F2: o vigia de CLI nasce shellcheck-LIMPO na lente da casa (o passo de qualidade de sempre)"
    else
        t_fail "ci E201 F2: o vigia de CLI nasce shellcheck-limpo" "$(shellcheck -S warning -x scripts/ci-health-check.sh 2>&1 | head -4 | tr '\n' ' ')"
    fi
else
    t_skip "ci E201 F2: o vigia de CLI nasce shellcheck-limpo" "shellcheck ausente no ambiente (o CI instala)"
fi
file_absent "fóssil E201 F3: o check-brave de era APOSENTOU (o guard do pin do navegador morto com a E199)" "scripts/check-brave.sh"

# ── F4b — O PAR DO KERNEL NA DOSE (mitigations=off + nowatchdog) ───────
file_has "dose E201 F4b: mitigations=off veste idempotente na DOSE (o _ensure_token — entra UMA vez)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_ensure_token /etc/default/grub mitigations=off'
file_has "dose E201 F4b: nowatchdog veste idempotente idem (o par do desempenho do desktop)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_ensure_token /etc/default/grub nowatchdog'
# o install-stage segue coberto pelos contratos de sempre (N_MIT >= 2 —
# os ramos AMD+NVIDIA; o ramo Intel/desconhecida da E201 soma o par)
N_MIT3="$(grep -c 'mitigations=off' "$AIROOTFS/usr/local/bin/elite-install-stage" 2>/dev/null || true)"
if [ "$N_MIT3" -ge 3 ]; then t_ok "install-stage E201 F4b: mitigations=off nos TRÊS ramos (AMD+NVIDIA+Intel — $N_MIT3 ocorrências)"
else t_fail "install-stage E201 F4b: mitigations=off nos três ramos" "achado $N_MIT3 (< 3)"; fi
N_WDOG3="$(grep -c 'nowatchdog' "$AIROOTFS/usr/local/bin/elite-install-stage" 2>/dev/null || true)"
if [ "$N_WDOG3" -ge 3 ]; then t_ok "install-stage E201 F4b: nowatchdog nos TRÊS ramos ($N_WDOG3)"
else t_fail "install-stage E201 F4b: nowatchdog nos três ramos" "achado $N_WDOG3 (< 3)"; fi

# ── F4c → 1.0-120 F1 — A WHITELIST EXPLÍCITA DO DEBLOAT (a lista da ──
#    frente: os 11 de era + o python-pywal órfão da E201; um pacote SÓ
#    sai se está NA LISTA — e os adotados da casa JAMAIS)
_e201_deb="networkmanager networkmanager-openvpn nm-connection-editor waybar brave-origin connman connman-gtk wpa_supplicant udiskie xarchiver python-pywal"
_e201_faltam=""
for _e201_p in $_e201_deb; do
    grep -q -- "$_e201_p" "$AIROOTFS/usr/local/bin/elite-post-transaction" 2>/dev/null \
        || _e201_faltam="$_e201_faltam $_e201_p"
done
if [ -z "$_e201_faltam" ]; then
    t_ok "hook 1.0-120 F1: a whitelist explícita TODA na casa de remoção (o worker desacoplado do db.lck — a prova do dump-119)"
else
    t_fail "hook 1.0-120 F1: a whitelist explícita na casa de remoção" "faltando:$_e201_faltam"
fi
_e201_faltam2=""
for _e201_p in $_e201_deb; do
    grep -q -- "$_e201_p" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 2>/dev/null \
        || _e201_faltam2="$_e201_faltam2 $_e201_p"
done
if [ -z "$_e201_faltam2" ]; then
    t_ok "dose 1.0-120 F1: a whitelist completa no papel da migração (o ponteiro da dose — a remoção é do worker, a lista é a mesma)"
else
    t_fail "dose 1.0-120 F1: a whitelist completa no papel da migração" "faltando:$_e201_faltam2"
fi
unset _e201_deb _e201_faltam _e201_faltam2 _e201_p
# F5 (1.0-124) — A MIGRAÇÃO DA IMPRESSÃO: a linha ENTRA na whitelist do
# debloat (os rigs da dose de era despejam no upgrade — a diretriz da
# frente 5); o juízo é POR ALVO (o adotado vivo sai do alvo, o legado
# segue — o gufw nunca segura o cups de era)
_f1_lista="$(grep -A3 '_deb_legado=' "$AIROOTFS/usr/local/bin/elite-post-transaction" 2>/dev/null | sed 's/^[^=]*=//; s/"//g; s/\\//g' | tr '\n' ' ')"
_f1_faltam=""
for _f1_migra in cups cups-filters system-config-printer simple-scan sane sane-airscan colord-sane python-pycups; do
    case " $_f1_lista " in *" $_f1_migra "*) : ;; *) _f1_faltam="$_f1_faltam $_f1_migra" ;; esac
done
if [ -z "$_f1_faltam" ]; then
    t_ok "hook F5: a linha de impressão INTEIRA na whitelist da migração (cups · filters · s-c-p · simple-scan · sane · airscan · colord-sane · pycups)"
else
    t_fail "hook F5: a linha de impressão na whitelist do debloat" "faltando:$_f1_faltam"
fi
unset _f1_lista _f1_faltam _f1_migra
file_has "hook F5: a trava L-1 vira FILTRO por alvo (o adotado vivo nunca segura o legado — o gufw não trava o cups de era)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'packages.add vivo); fica'

# ── F4a — O GUARD DE POSSE DO LOCK (o SIGTERM periódico morto) ─────────
file_has "daemon E201 F4a: o julgamento PURO da ceifa (lock sem dono vivo E não-filho — o contrato do teste)" "crates/elite-daemon/src/supervise.rs" 'pub fn julga_ceifa'
file_has "daemon E201 F4a: o guard de posse do lock (flock preso = supervisor vivo dono da vaga — a ceifa CALA)" "crates/elite-daemon/src/supervise.rs" 'fn lock_da_vaga_preso'
file_has "daemon E201 F4a: o teste determinístico de ZERO SIGTERM em múltiplos ciclos (a prova do débito da 1.0-116)" "crates/elite-daemon/src/supervise.rs" 'fn e201_f4a_zero_sigterm_espurio_em_multiplos_ciclos'
file_has "dump E201 F4a: o censo dos reinícios por SIGTERM no craft-dump (0 é o contrato vivo do rig)" "crates/craft-dump-rs/src/lib.rs" 'pub fn swaync_sigterm_reinicios'
file_has "dump E201 F4a: a linha do censo no papel do dump (a assinatura dos ~129s contada)" "crates/craft-dump-rs/src/main.rs" '0 reinícios por SIGTERM no boot'

# ── Complemento — fastfetch no lar canônico + polkit alinhado ──────────
file_exists "skel E201: o config do fastfetch no lar canônico (~/.config/fastfetch)" "$AIROOTFS/etc/skel/.config/fastfetch/config.jsonc"
file_has "zsh E201: a linha canônica do fastfetch DIRETO no .zshrc do skel (o TMUX nunca dobra o card)" "$AIROOTFS/etc/skel/.zshrc" '[[ -o interactive && -z "$TMUX" && -x /usr/bin/fastfetch ]]'
file_has "dose E201: a migração do config absent-only (o do dono VENCE — lei do domínio v3)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'fastfetch E201: config.jsonc NASCEU'
file_has "dose E201: a migração da linha canônica no .zshrc vivo (backup único, sem estado misto)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'fastfetch E201: a linha canônica veste'
file_has "polkit E201: o dono e modo nos DOIS endereços na DOSE (root:polkitd 0750 — o Qkk polkit cala)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'chown -R root:polkitd'
file_has "polkit E201: o chmod 750 na DOSE (o par do dono — a régua completa)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'chmod 750'
file_has "polkit E201: o alinhamento idem na TRANSAÇÃO (transação de outro pacote pode recriar o dir)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'chown -R root:polkitd'
file_has "polkit E201: o alinhamento na NASCENÇA da ISO (o customize do build — Qkk limpo desde a instalação)" "elite/fragments/elite-customize.sh" 'chown -R root:polkitd'
file_has "forma E201: o kernel BORE documentado (o escalonador NATIVO no kernel — o lavd inativo via Condition)" "docs/FORMA-FINAL.md" 'BORE nativo no kernel'

# ── E201 F2/c — OS YAMLs DOS WORKFLOWS NASCEM VÁLIDOS (C5: ZERO python;
#    o juiz é NÃO-PYTHON — craft-audit yaml (Rust/yaml-rust2), yq ou ruby;
#    sem nenhum deles a falha é DETERMINÍSTICA, nunca um pulo mudo) ─────
_e201_yaml_modo=""
if [ -n "${ELITE_JUDGE:-}" ] && [ -x "$ELITE_JUDGE" ]; then
    _e201_yaml_modo="craft-audit"
elif command -v yq >/dev/null 2>&1; then
    _e201_yaml_modo="yq"
elif command -v ruby >/dev/null 2>&1; then
    _e201_yaml_modo="ruby"
fi
if [ -n "$_e201_yaml_modo" ]; then
    _e201_yaml_ok=1
    _e201_yaml_reu=""
    shopt -s nullglob
    for _e201_wf in .github/workflows/*.yml; do
        case "$_e201_yaml_modo" in
            craft-audit) _e201_yaml_rc=0; "$ELITE_JUDGE" yaml "$_e201_wf" >/dev/null 2>&1 || _e201_yaml_rc=$? ;;
            yq)          _e201_yaml_rc=0; yq eval '.' "$_e201_wf" >/dev/null 2>&1 || _e201_yaml_rc=$? ;;
            ruby)        _e201_yaml_rc=0; ruby -ryaml -e 'YAML.load_file(ARGV[0])' "$_e201_wf" >/dev/null 2>&1 || _e201_yaml_rc=$? ;;
        esac
        if [ "$_e201_yaml_rc" != 0 ]; then
            _e201_yaml_ok=0
            _e201_yaml_reu="$_e201_yaml_reu $_e201_wf"
        fi
    done
    shopt -u nullglob
    if [ "$_e201_yaml_ok" = 1 ]; then
        t_ok "ci E201 F2: os YAMLs dos workflows nascem válidos (juiz não-Python: $_e201_yaml_modo)"
    else
        t_fail "ci E201 F2: os YAMLs dos workflows nascem válidos (juiz $_e201_yaml_modo)" "inválidos:$_e201_yaml_reu"
    fi
    unset _e201_yaml_ok _e201_yaml_reu _e201_wf _e201_yaml_rc
else
    t_fail "ci E201 F2: os YAMLs dos workflows nascem válidos" "nenhum juiz YAML não-Python no ambiente (craft-audit/${ELITE_JUDGE:-}, yq ou ruby ausentes) — instale o juiz; python não é aceito pela lei 7"
fi
unset _e201_yaml_modo

# ══ 1.0-120 F1 — O DEBLOAT DESACOPLADO + O FIREFOX NO ENVIRONMENT + ════
# ══ O GRUB NORMALIZADO (A-4) + O SCX-LAVD COM FALLBACK CONDITION ══════
# (a) o worker fora do processo ALPM — a invocação única atômica
file_has "hook F1: o worker nasce em /run pela transação (heredoc do hook — o corpo corre FORA do processo ALPM)" "$AIROOTFS/usr/local/bin/elite-post-transaction" '/run/elite-debloat-worker.sh'
file_has "hook F1→F26: a espera honesta da fronteira COMPLETA (db.lck E o pacman-mãe morrerem — os hooks pós-transação vivem DENTRO do processo; teto 120s, NUNCA se força o banco)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'while { [ -e /var/lib/pacman/db.lck ] || _mae_vivo; } && [ "$_i" -lt 120 ]; do'
file_has "hook F1: a invocação ÚNICA atômica no corpo do worker (UMA só chamada -Rns com o banco livre — o pacman é o juiz de dependentes de sempre)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'pacman -Rns --noconfirm "$@"'
file_has "hook F1: o colar anti-recursão (o pacman do worker re-convoca o hook e o hook vê o colar — a cadeia morre na porta)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'ELITE_DEBLOAT_CHILD'
file_has "hook F1: o portão silencioso (nada pendente = nenhum worker despachado — a transação segue leve)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'zero unidade despachada'
file_has "hook F1: a whitelist EXPLÍCITA com o python-pywal órfão da E201 e o connman no papel (o dump-119 nomeou ambos)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'wpa_supplicant python-pywal'
file_hasnt "hook F1: a consulta bilíngue 'Required By' de era FORA (o juiz de dependentes da invocação única é o PRÓPRIO pacman — atomicidade)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'Necessário para'
file_hasnt "hook F1: o gpsd de era FORA da whitelist (a invocação única colhe os dependentes do waybar no MESMO gesto — um-por-um era o regime do lock preso)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'waybar gpsd udiskie'
file_has "hook F1: o worker registra no MESMO papel da casa (o /var/log/elite-post-transaction.log — a voz de sempre)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'LOG=/var/log/elite-post-transaction.log'
# (b) o firefox no /etc/environment (L-9: BROWSER=brave → firefox + MOZ)
file_has "dose F1: BROWSER=brave → firefox no /etc/environment da dose (a migração idempotente — backup único, o dono que já vestiu firefox fica intocado)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 's|^BROWSER=brave$|BROWSER=firefox|'
file_has "dose F1: o MOZ_ENABLE_WAYLAND=1 nasce se ausente (o firefox Wayland-nativo — sem ele o MOZ sobe pelo XWayland)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "printf 'MOZ_ENABLE_WAYLAND=1"
file_has "tune F1: o espelho ensure_browser_env no painel (o contrato crava os DOIS lados — a coroa veste na MESMA dose)" "$AIROOTFS/usr/local/bin/elite-tune" 'ensure_browser_env()'
file_has "tune F1: a chamada junto dos tokens de kernel (o apply_grub_tokens entrega, o browser veste)" "$AIROOTFS/usr/local/bin/elite-tune" '  ensure_browser_env'
file_has "customize F1: o E12 veste BROWSER=firefox e MOZ_ENABLE_WAYLAND=1 na NASCENÇA da ISO (o sed drift-friendly de sempre + a chave nova grep-gated)" "elite/fragments/elite-customize.sh" 'MOZ_ENABLE_WAYLAND=1'
file_hasnt "customize F1: BROWSER=brave AUSENTE do nascimento (a coroa do navegador é firefox de fábrica — L-9 nunca renasce)" "elite/fragments/elite-customize.sh" 'BROWSER=brave'
# (c) o GRUB normalizado (A-4) + o scx-lavd com fallback
file_has "dose F1: o cmdline NORMALIZADO para aspas duplas (o fóssil A-4 do dump-119 — aspas simples do upstream impediam TODO sed da casa; o splash duplicado e os tokens passam a casar de verdade)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'cmdline NORMALIZADA para aspas duplas'
file_has "tune F1: a normalização idem no painel (o contrato crava os DOIS lados)" "$AIROOTFS/usr/local/bin/elite-tune" 'cmdline NORMALIZADA para aspas duplas'
file_has "dose F1: o _ensure_token PROVA com o grep depois do sed (o papel de era jurava 'entrou' com o sed casando NADA — sem prova, sem voz)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'O SED PROMETE, O GREP PROVA'
file_has "tune F1: o ensure_cmdline_token prova idem (sem prova, sem mudança — o rebuild fantasma segue morto)" "$AIROOTFS/usr/local/bin/elite-tune" 'O SED PROMETE, O GREP PROVA'
file_has "dose F1: o scx-lavd habilitado SEM depender do kernel VIVO (a ConditionPathExists é o fallback: kernel sem sched_ext PULA no boot, o próximo kernel com sched_ext veste sozinho — o rig do dump-119 deixa de deixar a unit órfã)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'o próximo kernel com sched_ext veste sozinho'
file_has "tune F1: o enable idem no painel (unit + binário no disco = o wants nasce — o BORE segue de chão)" "$AIROOTFS/usr/local/bin/elite-tune" 'o próximo kernel com sched_ext veste sozinho'

# ══ 1.0-121 F2 — A REDE DETERMINÍSTICA (A-1) + O FOOT DECAPITADO ═════
# ══ (C-2/L-4) + O ESCURO GARANTIDO (C-3) + O FANTASMA DO RC.XML (L-5) ══
# (a) A-1 — os mestres 10-*: a precedência lexical da FUSÃO (RouteMetric
#     + RequiredForOnline explícitos, o Type fecha o match)
file_has "net F2→F26: o fio é EXIGÊNCIA de online (routable — o par do --any do wait-online; o rig wifi-off/cabo-vivo do dump nunca mais 'offline')" "elite/airootfs/etc/systemd/network/10-wired.network" 'RequiredForOnline=routable'
file_has "net F2: o rádio com RequiredForOnline=routable (o lease vestido é a exigência — a política da casa)" "elite/airootfs/etc/systemd/network/10-wireless.network" 'RequiredForOnline=routable'
file_has "net F2: a métrica do fio 100 (ganha do rádio quando os dois vivos)" "elite/airootfs/etc/systemd/network/10-wired.network" 'RouteMetric=100'
file_has "net F2: a métrica do rádio 600 (perde do fio — a rota default é a cabeada)" "elite/airootfs/etc/systemd/network/10-wireless.network" 'RouteMetric=600'
file_has "net F2: o Type=ether fecha o match do fio (fio de verdade — nada de veth colhido por engano)" "elite/airootfs/etc/systemd/network/10-wired.network" 'Type=ether'
file_has "net F2: o Type=wlan fecha o match do rádio (rádio de verdade)" "elite/airootfs/etc/systemd/network/10-wireless.network" 'Type=wlan'
# (a) A-1 — os drop-ins neutralizadores: PERSISTENTES no /etc de ADMIN
file_exists "net F2: o drop-in do 20-ethernet.network do cachyos-settings (a segunda camada — o rm seria revertido a cada -Syu)" "elite/airootfs/etc/systemd/network/20-ethernet.network.d/90-elite-f2.conf"
file_exists "net F2: o drop-in do 20-wlan.network (o valor do pacote veda divergir da casa)" "elite/airootfs/etc/systemd/network/20-wlan.network.d/90-elite-f2.conf"
file_exists "net F2: o drop-in do 20-wwan.network (o modem nunca trava o boot)" "elite/airootfs/etc/systemd/network/20-wwan.network.d/90-elite-f2.conf"
file_has "net F2→F26: o drop-in neutralizador do fio veste routable (a MESMA régua do mestre — duas camadas, um veredito)" "elite/airootfs/etc/systemd/network/20-ethernet.network.d/90-elite-f2.conf" 'RequiredForOnline=routable'
file_has "net F2: o drop-in do rádio espelha a política da casa (duas camadas, um veredito)" "elite/airootfs/etc/systemd/network/20-wlan.network.d/90-elite-f2.conf" 'RequiredForOnline=routable'
file_has "build F2: os drop-ins no CINTO do pacote (o belt planta os .d/ no rig vivo — a transação e a dose)" ".ci/build.sh" 'usr/local/share/elite/networkd/dropins/20-ethernet.conf'
# (a) A-1 — a migração nos DOIS portões: 10-* vestem, os velhos aposentam,
#      o networkctl reload veste a fusão SEM queda
file_has "hook F2: o belt da transação entrega os mestres 10-* (a precedência lexical — o loop nomeia os DOIS)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'for _e200_n in 10-wired.network 10-wireless.network'
file_has "dose F2: o belt do upgrade entrega os mesmos 10-* (os dois portões, um veredito)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '"networkd/10-wired.network" "networkd/10-wireless.network"'
file_has "hook F2: os nomes de era APOSENTAM na transação (o 20-wired/25-wireless de só deixar é fusão de duplicata — o .bak guarda a era)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'for _f2_velho in 20-wired.network 25-wireless.network'
file_has "dose F2: a aposentadoria idem na dose de upgrade" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for _f2_velho in 20-wired.network 25-wireless.network'
file_has "hook F2: os drop-ins plantados na transação (persistente contra todo -Syu — o loop dos TRÊS do cachyos-settings)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'for _f2_di in 20-ethernet 20-wlan 20-wwan'
file_has "dose F2: os drop-ins plantados idem no upgrade" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for _f2_di in 20-ethernet 20-wlan 20-wwan'
file_has "hook F2: o networkctl reload veste a fusão NA HORA na transação (quem mexe nos .network recarrega o networkd — sem queda, sem reboot)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'networkctl reload'
file_has "dose F2: o networkctl reload idem no upgrade (a migração não espera o reboot)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'networkctl reload'
# (b) C-2/L-4 — o foot.ini: [main]/[mouse] vivos, marcador, pele e cura
file_has "foot F2: a seção [main] viva no mestre (o shell zsh e a fonte Nerd 10.5 — a decapitação ain] nunca mais)" "elite/airootfs/etc/skel/.config/foot/foot.ini" 'shell = /usr/bin/zsh -l'
file_has "foot F2: a seção [mouse] viva no mestre (o hide-when-typing — a ouse] nunca mais)" "elite/airootfs/etc/skel/.config/foot/foot.ini" 'hide-when-typing = yes'
file_has "foot F2: o marcador da casa no mestre (a renovação E101 autorizada — o fóssil v1.5 do rig renova)" "elite/airootfs/etc/skel/.config/foot/foot.ini" 'entregue por craft-rice'
file_has "rice F2: a pele do terminal nasce (FOOT_SRC/FOOT_DST — o mestre viaja no cinto e chega ao home vivo)" "$AIROOTFS/usr/local/bin/craft-rice" 'FOOT_SRC='
file_has "rice F2: a rede de fósseis do foot.ini (as versões históricas do git — a nossa velha renova)" "$AIROOTFS/usr/local/bin/craft-rice" 'FOOT_FOSSILS='
file_has "rice F2: o juízo da DECAPITAÇÃO (a digital ain]/ouse] é do corruptor mecânico — prova de corrupção, não personalização)" "$AIROOTFS/usr/local/bin/craft-rice" "grep -qE '^(ain|ouse)\]$'"
file_has "rice F2: a pele do foot no fluxo (o próximo terminal nasce com a cara da casa)" "$AIROOTFS/usr/local/bin/craft-rice" 'foot_skin  || true'
file_has "rice F2: a porta --skin-adopt entrega o foot junto (TODAS as peles de verdade — 9 de 9)" "$AIROOTFS/usr/local/bin/craft-rice" 'foot_skin "adopt"'
file_has "build F2: o mestre do foot NO CINTO do pacote (o belt /usr/local/share/elite/foot — sempre corrente na dose)" ".ci/build.sh" 'usr/local/share/elite/foot/foot.ini'
file_has "dose F2: o foot AMOLED re-vestido do MESTRE DO PACOTE (o /etc/skel do rig é da época da instalação — a rede do belt é sempre corrente)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'RE-VESTIDO do mestre do pacote'
file_has "dose F2: a decapitação curada NA DOSE (backup único + re-veste — duas portas, um veredito)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'foot/foot.ini DECAPITADO curado na dose'
# (c) C-3 — o §10 completo no mestre, o heal renovando o fóssil, o 8d
#     com o bus DESCOBERTO
file_has "autostart F2: o §10 com o color-scheme prefer-dark (a libadwaita escura — a chave mestra)" "elite/airootfs/etc/skel/.config/labwc/autostart" "color-scheme prefer-dark"
file_has "autostart F13: o §10 grava SÓ quando diverge (o get barato evita o write de dconf a cada login)" "elite/airootfs/etc/skel/.config/labwc/autostart" "grava SÓ quando diverge"
file_has "autostart F2→F24: o §10 com o gtk-theme Adwaita-dark (o espelho do settings.ini — o escuro nativo dos apps de terceiro)" "elite/airootfs/etc/skel/.config/labwc/autostart" "gtk-theme Adwaita-dark"
file_has "autostart F2: o §10 com o icon-theme Papirus-Dark (a família do rice nos apps libadwaita)" "elite/airootfs/etc/skel/.config/labwc/autostart" "icon-theme Papirus-Dark"
file_has "autostart F2: o §10 com o cursor-theme Bibata (o mesmo ponteiro dos settings.ini e do greeter — F13)" "elite/airootfs/etc/skel/.config/labwc/autostart" "cursor-theme Bibata"
file_has "heal F2: o juízo do fóssil PRÉ-§10 (a casa sem o bloco do escuro RECONSTRÓI do mestre — o dump-119 fotografou o libadwaita claro)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'fóssil PRÉ-§10'
file_has "heal F2: o veredito EM ORDEM exige o §10 (a régua do heal fala do bloco do escuro no lugar)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" '§10 do escuro no lugar'
file_has "tune F2: o gate 8c veste o MARCADOR SEMÂNTICO (a mesma agulha do heal — o comentário de era apõe bloco duplicado)" "$AIROOTFS/usr/local/bin/elite-tune" 'grep -qF "color-scheme'
file_has "tune F2: o 8d DESCOBRE o bus do usuário logado (o gate [[ -S ]] — sem sessão viva o papel nomeia, não grita)" "$AIROOTFS/usr/local/bin/elite-tune" 'if [[ -S "/run/user/$uid/bus" ]]; then'
# (d) L-5 — o fantasma do rc.xml morre
file_hasnt "rc F2: o connman-gtk AUSENTE do rc.xml (o fantasma de era — a porta é o elite-abre-rede)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" 'connman-gtk'
file_has "rice F2: o fóssil 1.0-120 do rc.xml na rede (o 085d2ed — quem segura o comentário de era renova para o L-5)" "$AIROOTFS/usr/local/bin/craft-rice" '085d2ed24235af3b9407082aefae429a4c72b4c1e669c41f6a8519f5067c3d84'

# ══ 1.0-122 F3 · A AUDITORIA DOS DUMPS 1.0-120/121 VIRA CÓDIGO ═════════
# (a) O SCRIPTLET EXPLÍCITO — a raiz da frente: o post_install/post_upgrade
#     embedded de era NUNCA chegou ao rig (o /var/lib/pacman/local/
#     elite-system-*/install não existia — o pacman nunca rodou NADA no
#     -Syu e a migração autônoma inteira morria calada)
file_has "build F3: o scriptlet EXPLÍCITO no PKGBUILD (o pacman grava em /var/lib/pacman/local/<pkg>/install — a prova da próxima dose)" ".ci/build.sh" 'install=elite-system.install'
file_has "build F3: o scriptlet nasce NO STARTDIR (o makepkg lê no \$startdir e embute no .INSTALL do pacote)" ".ci/build.sh" 'cat > /tmp/elite-src/elite-system/elite-system.install'
file_has "scriptlet F3: o post_install chama o elite-post-upgrade COM fallback seguro (bin ausente = silêncio, nunca quebra a transação)" ".ci/build.sh" '/usr/local/bin/elite-post-upgrade post_install || true'
file_has "scriptlet F3: o post_upgrade chama o elite-post-upgrade COM fallback seguro" ".ci/build.sh" '/usr/local/bin/elite-post-upgrade post_upgrade || true'
file_has "build F3: o corpo de scriptlet EMBEDDED do molde APOSENTOU (a fonte única de verdade é o arquivo .install)" ".ci/build.sh" 'AS FUNÇÕES MUDAM DE CASA'
# (b) A CURA DE SESSÃO VIVA no post-upgrade — o escuro AGORA (o dump-121
#     fotografou o color-scheme 'default' DEPOIS da dose: o heal vestia o
#     autostart §10 mas a sessão VIVA seguia clara até o próximo login)
file_has "dose F3→F26: a cura de sessão VIVA por CHAVE INDEPENDENTE (a cadeia && de era matava as quatro quando a primeira recusava)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'gsettings set org.gnome.desktop.interface "${_f3_par%%|*}" "${_f3_par#*|}"'
file_has "dose F3→F24→F26: o QUARTETO do §10 no dconf vivo (o par color-scheme+gtk-theme Adwaita-dark — o espelho completo, cada chave julgada sozinha)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "for _f3_par in 'color-scheme|prefer-dark' 'gtk-theme|Adwaita-dark'"
file_has "dose F3: o gate do bus VIVO (sem sessão o papel NOMEIA, não grita 'sem dbus' — a descoberta do tune 8d)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'if [ -S "/run/user/$_auid_f3/bus" ]; then'
file_has "dose F3: o runuser desce NO CONTEXTO do dono (o DBUS_SESSION_BUS_ADDRESS do socket dele)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$_auid_f3/bus"'
# (c) O ÁUDIO BLUETOOTH (A-5) — nome próprio no juízo, rótulo próprio no
#     fio, janela de negociação orientada a evento (zero polling)
file_has "audio F3: a Classe::Bluetooth com nome próprio (o fone BT do dump-121 nunca mais 'analógica prioritária')" "crates/elite-daemon/src/audio.rs" 'Classe::Bluetooth'
file_has "audio F3: o rótulo do fio é SÓ do fio (classe_analogica — o rádio e o HDMI nunca vestem)" "crates/elite-daemon/src/audio.rs" 'pub fn classe_analogica'
file_has "audio F3: o NOME do rádio (bluez_output.* — o sink sumiu, só o nome restou para julgar)" "crates/elite-daemon/src/audio.rs" 'pub fn e_bluetooth'
file_has "audio F3: a JANELA da negociação BT (o thrash sumiu→HDMI→analógica→bluez morre pela espera orientada a evento)" "crates/elite-daemon/src/audio.rs" 'pub fn janela_negociacao_bt'
file_has "audio F3: o despertador one-shot do fim da janela (o rádio que não volta cede o trono à LEI — zero polling)" "crates/elite-daemon/src/audio.rs" 'fn agenda_revalidacao_bt'
file_has "core F3: o campo sink_bluetooth no contrato do fio (serde default — o daemon de era cruza o fio novo)" "crates/elite-core/src/lib.rs" 'pub sink_bluetooth: bool'
# (d) O CENSO RECORTADO PELO BOOT CORRENTE (A-2) — o marcador de boot_id
#     nasce no arranque da sessão; o histórico de dias para de
#     contaminar as métricas do boot vivo
file_has "daemon F3: o marcador de boot no bars.log (a fronteira do censo — o boot_id do kernel no papel)" "crates/elite-daemon/src/supervise.rs" 'pub fn marca_boot_no_papel'
file_has "daemon F3: o marcador nasce NO ARRANQUE da sessão (a primeira coisa que a sessão viva desenha no papel)" "crates/elite-daemon/src/main.rs" 'supervise::marca_boot_no_papel()'
file_has "dump F3: o censo do boot CORRENTE (Some(n) = recorte do marcador; None = papel de era, nomeado)" "crates/craft-dump-rs/src/lib.rs" 'pub fn swaync_sigterm_reinicios_do_boot'
file_has "dump F3: o censo lê o boot_id VIVO do kernel (a fronteira é o chão, nunca o relógio do papel)" "crates/craft-dump-rs/src/main.rs" '/proc/sys/kernel/random/boot_id'
file_has "dump F3: o rótulo Bluetooth no papel do fio (o 'saída HB200 (61 · analógica prioritária)' do dump-121 morre)" "crates/craft-dump-rs/src/lib.rs" 'pub fn rotulo_audio'
# (e) A AUDITORIA PROFUNDA NO BINÁRIO (L-1/L-6) — as seções que a
#     perícia rodava NA MÃO viram código (Rust puro, zero glob zsh)
file_has "dump F3: a auditoria profunda no papel CURTO (o dump que o rig lê sem shell nenhum)" "crates/craft-dump-rs/src/main.rs" 'auditoria profunda (F3'
file_has "dump F3: o veredito do ESCURO gsettings × ini (a foto do dump-121: dconf 'default' com o rice escuro)" "crates/craft-dump-rs/src/lib.rs" 'pub fn veredito_escuro'
file_has "dump F3: o veredito do FIO × PIPEWIRE (o estado publicado contra o chão do pactl)" "crates/craft-dump-rs/src/lib.rs" 'pub fn veredito_fio_audio'
file_has "dump F3: o polkit por READ_DIR puro (zero shell com glob desprotegido — a perícia de era era réu de glob)" "crates/craft-dump-rs/src/main.rs" 'std::fs::read_dir("/usr/share/polkit-1/actions")'
file_has "dump F3: o gsettings no BUS DO DONO (o dconf vivo no papel — o socket da sessão logada)" "crates/craft-dump-rs/src/main.rs" 'fn colhe_com_bus'
file_has "dump F3: os RESIDUAIS da whitelist no papel (a trava L-1 espelhada na telemetria)" "crates/craft-dump-rs/src/lib.rs" 'pub const RESIDUAIS_ESPERADOS'
file_has "dump F3: o filtro dos residuais (o pacman -Qq filtrado pela lista da casa)" "crates/craft-dump-rs/src/lib.rs" 'pub fn residuais_instalados'
# a SINCRONIA das listas — os RESIDUAIS do craft-dump são a whitelist
# REAL do elite-post-transaction (a fonte única): cada um PROCURADO nela
_f3_wl="$(grep -A3 '_deb_legado=' "$AIROOTFS/usr/local/bin/elite-post-transaction" 2>/dev/null | sed 's/^[^=]*=//; s/"//g; s/\\//g' | tr '\n' ' ')"
_f3_faltam=""
# F29 — o xarchiver SAIU da checagem (saiu da whitelist: é depends= de
# novo); o trio ufw/gufw/file-roller ENTRA (os réus novos da curadoria)
for _f3_r in waybar udiskie networkmanager networkmanager-openvpn nm-connection-editor brave-origin connman connman-gtk gufw ufw file-roller wpa_supplicant python-pywal cups cups-filters system-config-printer simple-scan sane sane-airscan colord-sane python-pycups; do
    case " $_f3_wl " in *" $_f3_r "*) ;; *) _f3_faltam="$_f3_faltam $_f3_r" ;; esac
done
if [ -z "$_f3_faltam" ]; then
    t_ok "dump F5→F11: a lista de RESIDUAIS é a whitelist REAL do hook (os 31 batem com o elite-post-transaction — a fonte única, a linha de impressão e o enxugamento F10 inclusos)"
else
    t_fail "dump F5: a lista de RESIDUAIS diverge da whitelist do hook" "faltando:$_f3_faltam"
fi
unset _f3_wl _f3_faltam _f3_r
# e os ADOTADOS da packages.add E200 F3 NUNCA vestem o papel de fóssil
# (a trava L-1 espelhada: procurados na lista de residuais do dump)
_f3_res="$(sed -n '/pub const RESIDUAIS_ESPERADOS/,/^];/p' crates/craft-dump-rs/src/lib.rs 2>/dev/null | tr -d '",' | tr '\n' ' ')"
_f3_vaza=""
for _f3_nunca in firefox iwgtk xarchiver resources gparted; do
    case " $_f3_res " in *" $_f3_nunca "*) _f3_vaza="$_f3_vaza $_f3_nunca" ;; esac
done
if [ -z "$_f3_vaza" ]; then
    t_ok "dump F3/F5: a trava L-1 no papel — NENHUM adotado da packages.add VIVA na lista de residuais (a telemetria não marca cidadão como fóssil)"
else
    t_fail "dump F3: adotado na lista de residuais" "vazando:$_f3_vaza"
fi
unset _f3_res _f3_vaza _f3_nunca

# ══ F4 (1.0-123) — O FECHAMENTO UX/UI & HARDENING (a frente 4 inteira: ══
#      a barra fala o estado, o boot é AMOLED puro, o menu enxuto, o SSD
#      global, o autostart fóssil cura SEM marcadores, o polkit é UM só
#      e o FORMA-FINAL consolida — cada correção vira contrato)
SKEL_LABWC="elite/airootfs/etc/skel/.config/labwc"

# (a) O PGREP -X DO NOME INTEIRO É VEDADO (a causa-raiz do rc=127 do
#     dump-122: o comm é TRUNCADO em 15 chars — 'lxqt-policykit-' — e o
#     nome inteiro nunca casa com NADA; guard às cegas = órfãos eternos)
if grep -rn 'pgrep -x lxqt-policykit-agent' "$AIROOTFS" 2>/dev/null | head -3 | grep -q .; then
    t_fail "polkit F4: NENHUM pgrep -x lxqt-policykit-agent na casa (o comm é truncado — nunca casa)" \
        "$(grep -rn 'pgrep -x lxqt-policykit-agent' "$AIROOTFS" 2>/dev/null | head -2 | tr '\n' ' ')"
else
    t_ok "polkit F4: ZERO pgrep -x lxqt-policykit-agent na árvore (o comm truncado 'lxqt-policykit-' é a régua)"
fi
file_has "polkit F4: o guard do autostart casa o comm TRUNCADO de verdade" "$SKEL_LABWC/autostart" 'pgrep -x lxqt-policykit-'
file_has "polkit F4: o logout encerra o agente pelo comm truncado" "$AIROOTFS/usr/local/bin/craft-logout" 'encerra swaync swayosd-server lxqt-policykit-'
file_has "polkit F4: o daemon CEIFA os órfãos e garante UM agente (julga_orfao_polkit + garante_agente_polkit)" "crates/elite-daemon/src/supervise.rs" 'fn garante_agente_polkit'
file_has "polkit F4: o julgamento puro do órfão (sessão × chão — a porta dos testes)" "crates/elite-daemon/src/supervise.rs" 'pub fn julga_orfao_polkit'

# (b) A DECORAÇÃO GLOBAL SSD NO rc.xml (a moldura do SISTEMA em TODOS os
#     programas — inclusive GTK4/libadwaita como o pwvucontrol)
file_hasnt "rc.xml F10: a chave decoration=server do core NÃO volta (a moldura é negociada — sem SSD forçado nos apps CSD)" "$SKEL_LABWC/rc.xml" '<decoration>server</decoration>'
file_hasnt "rc.xml F10: a windowRule UNIVERSAL serverDecoration=yes NÃO volta (só os clientes X11/Proton declaram a moldura)" "$SKEL_LABWC/rc.xml" '<windowRule serverDecoration="yes" />'
file_has "rc.xml F10→F35→v170.1: os clientes X11/Proton nascem em TELA CHEIA pelo compositor, SEM o veto de geometria (o ignoreConfigureRequest de era prendia re-foco/resolução/saída após Alt+Tab)" "$SKEL_LABWC/rc.xml" '<windowRule identifier="steam_app_*"><action name="ToggleFullscreen" /></windowRule>'
file_hasnt "rc v170.1: o ignoreConfigureRequest NÃO volta à regra dos jogos (a geometria é negociável de novo)" "$SKEL_LABWC/rc.xml" 'identifier="steam_app_*" ignoreConfigureRequest'
file_has "ssd F4→F10: a migração idempotente no heal APOSENTA o par de era (a cirurgia com prova)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'cura_decoracao_negociada()'
file_hasnt "heal F10: a cura_ssd de era (que INSERIA o par) não volta" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'cura_ssd()'
file_has "ssd F4: a dose chama o heal por home (a migração alcança rigs vivos)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'elite-heal-sessao'

# (c) O MENU ENXUTO ('Monitor de Recursos' · teto E136 = 20 · sem
#     Firewall/Impressoras · XML íntegro)
file_has "menu v177: 'Monitor de recursos' abre o resources (capitalização da casa — todos os rótulos em frase)" "$SKEL_LABWC/menu.xml" '<item label="Monitor de recursos">'
if grep -qE '<item label="(Firewall|Impressoras)">' "$SKEL_LABWC/menu.xml" 2>/dev/null; then
    t_fail "menu F4: Firewall/Impressoras FORA do cardápio rápido (os pacotes ficam — só o menu emagrece)" \
        "$(grep -nE '<item label="(Firewall|Impressoras)"' "$SKEL_LABWC/menu.xml" | head -2)"
else
    t_ok "menu F4: zero 'Firewall'/'Impressoras' no menu.xml (a gaveta e o terminal são as portas delas)"
fi
# o TETO E136 = 20 caracteres (o rótulo de 19 da F4 comporta; nada passa)
if [ -n "${ELITE_JUDGE:-}" ]; then
    _f4_rotulos="$("$ELITE_JUDGE" menu-labels "$SKEL_LABWC/menu.xml" 2>/dev/null || true)"
    if [ -n "$_f4_rotulos" ] && printf '%s' "$_f4_rotulos" | head -1 | grep -q '^LABELS='; then
        _f4_total="$(printf '%s\n' "$_f4_rotulos" | head -1 | cut -d= -f2)"
        _f4_longos="$(printf '%s\n' "$_f4_rotulos" | tail -n +2 | awk 'length($0) > 20' | head -3 | tr '\n' ' ')"
        if [ -z "$_f4_longos" ]; then
            t_ok "menu F4: os $_f4_total rótulos respeitam o teto E136 de 20 chars (a lei subiu com o rótulo de 19)"
        else
            t_fail "menu F4: rótulos ≤ 20 chars (o teto E136 da F4)" "$_f4_longos"
        fi
    else
        t_skip "menu F4: o teto de rótulos" "o juiz de casa não expôs menu-labels (verbo menu-labels ausente)"
    fi
    unset _f4_rotulos _f4_total _f4_longos
else
    t_skip "menu F4: o teto de rótulos" "craft-audit ausente no ambiente (cargo fora — juízo do CI)"
fi
file_has "menu F4: a migração do mestre enxuto no heal (cura_menu_enxuto)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'cura_menu_enxuto'
file_has "menu F4: a rede de fósseis do craft-rice ganha a 1.0-122 pré-F4" "$AIROOTFS/usr/local/bin/craft-rice" '8ba9d443f961457f0d82cc23b3beb8fa2666854eaea3aa49b4e0b208c26bd511'
file_has "ssd F4: a rede de fósseis do rc.xml ganha a 1.0-122 pré-F4" "$AIROOTFS/usr/local/bin/craft-rice" '6c8c5c80f53552287c36a80eade2a58bc235e123cfcf162c4e394e4ecf09b1eb'
file_has "rc.xml F10: a rede de fósseis ganha a 1.0-128 pré-F10 (o SSD forçado de era renova pelo mestre negociado)" "$AIROOTFS/usr/local/bin/craft-rice" 'daf1a8117dd10e2f2a59c2857bfeed28723f3d8d96352aec9aff982b28a6efa3'

# (d) v162 — O GRUB LIMPO (o tema 9-slice MORREU: a ordem do dono sobre
#     o dump-profundo-v161 — o boot sem imposição: o ORIGINAL do pacote
#     archcraft-grub-theme quando ele vive no rig, o padrão limpo no
#     resto; os contratos de era do theme.txt/receita/IHDR saem COM o
#     tema — a árvore não carrega mais o guarda-roupa)
if [ -e "grub-theme/archcraft-elite/theme.txt" ]; then
    t_fail "grub v162: o theme.txt do 9-slice MORREU da árvore (o tema não viaja mais)" "grub-theme/archcraft-elite/theme.txt ainda vive"
else
    t_ok "grub v162: o theme.txt do 9-slice MORREU da árvore (com a receita, os PNGs e os ícones — o guarda-roupa inteiro)"
fi
if git ls-files --error-unmatch grub-theme/ >/dev/null 2>&1 || [ -d grub-theme ]; then
    t_fail "grub v162: NENHUM arquivo do tema no índice do git (a árvore limpa de verdade)" "grub-theme/ no índice"
else
    t_ok "grub v162: NENHUM arquivo do tema no índice do git (a remoção é completa — repo, pacote e chão)"
fi
file_hasnt "grub v162: o restaurador NÃO gera mais fonte (o grub-mkfont morreu com o tema — o original do pacote traz a fonte dele)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'grub-mkfont'
file_hasnt "grub v162: o restaurador NÃO carrega mais a stamp de era (a cópia pro /boot do 9-slice morreu)" "$AIROOTFS/usr/local/bin/elite-grub-theme" '.elite-stamp'
file_hasnt "grub v162: a dose NÃO planta mais a linha GRUB_THEME (o nascimento de era morreu — o restaurador decide)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'grub v153: GRUB_THEME NASCEU'
file_has "grub v162: o restaurador respeita o chão sem GRUB (a saída 0 honesta de sempre)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'chao_vivo()'
if grep -q 'elite/grub/wallpaper.png' "$BS" 2>/dev/null; then
    t_fail "grub F4: o PACOTE não embarca wallpaper no tema (zero binário de boot)" \
        "$(grep -n 'elite/grub/wallpaper.png' "$BS" | head -2)"
else
    t_ok "grub F4: o build.sh NÃO embarca wallpaper.png no pacote do tema"
fi

# (e) O MODO DE JOGO E A REDE NA BARRA (a classe CSS ativa + os handlers)
file_has "bar F4→F5: o tooltip do jogo nasce do NÚCLEO PURO (tooltip_jogo com o PERFIL)" "crates/craft-bar-rs/src/ui.rs" 'tooltip_jogo(false, elite_core::PowerProfile::Balanced)'
file_has "bar F4→F5: o fio GameMode veste a classe on e o tooltip com o perfil vivo" "crates/craft-bar-rs/src/ui.rs" 'veste_tooltip(&s.btn_game, &tooltip_jogo(ativa, perfil))'
file_has "bar F4: a folha mestra acende o ASSENTO inteiro do gamebtn.on" "crates/elite-core/assets/theme.css" '#barbox #gamebtn.on {'
file_has "bar F4→F5: o daemon PUBLICA o GameMode após o verbo (o cinto do estado — agora no game.rs)" "crates/elite-daemon/src/game.rs" 'pub_bus(&BusMsg::GameMode'
file_has "bar F4→F29: o alvo do direito nasce do NÚCLEO PURO (alvo_meio — o juízo do MEIO ATIVO: cabo vivo solta, Wi-Fi vivo alterna o rádio, offline religa o preferido)" "crates/craft-bar-rs/src/ui.rs" 'let (meio, cli) = {' 
file_has "bar F4→F24: o efeito do direito volta PELO FIO (o PropertiesChanged do ouvidor publica a foto nova — o censo do set_radio veste na hora)" "crates/elite-daemon/src/network.rs" 'pub fn set_radio'
file_has "bar F4→F24: o direito do wifi veste o Powered pelo VERBO do bus (o daemon fala o D-Bus do iwd)" "crates/craft-bar-rs/src/ui.rs" 'BusReq::WifiRadio { on }'
file_has "bar F24: o Msg::Rede carrega a FOTO DO RÁDIO no quadro (WifiEstado — Powered/conectado/SSID, o ícone do meio lê DELA)" "crates/craft-bar-rs/src/ui.rs" 'Option<elite_core::WifiEstado>'

# (f) O AUTOSTART FÓSSIL CURA SEM MARCADORES (a perícia do dump-122: o
#     corpo pré-E146 que nenhum juízo de era via) + O FORMA-FINAL CONSOLIDADO
file_has "autostart F4: o juízo do fóssil PRÉ-MARCADORES no heal" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'fóssil PRÉ-MARCADORES'
file_has "root-gui F4: o DBUS_SESSION_BUS_ADDRESS viaja no pkexec (socket vivo)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'DBUS_SESSION_BUS_ADDRESS=$DBUS_ADDR'
file_has "root-gui F4: o xhost com RETRY da credencial (a ponte do root)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'DISPLAY="$DISP" XAUTHORITY="$_xh_xa"'
file_has "forma F4: o FORMA-FINAL.md consolida as frentes 1 a 4" "docs/FORMA-FINAL.md" 'F4 (1.0-123)'
file_has "forma F5: o FORMA-FINAL.md consolida a frente 5 (o jogo no núcleo + o fechamento UX)" "docs/FORMA-FINAL.md" 'F5 (1.0-124)'

# ══ F5 (1.0-124) — O MODO DE JOGO NO NÚCLEO · MÍDIA · MENUS · POLKIT ══
#      (a frente 5 inteira: cada correção do dump-123 vira contrato —
#      a regressão vira teste, a lei de sempre)

# (a) O MODO DE JOGO É O ESTADO DO DAEMON (game.rs + elite-power + CLI)
file_exists "jogo F5: o módulo game.rs existe (o estado mora no daemon)" "crates/elite-daemon/src/game.rs"
file_has "jogo F5: o PLANO DE FORÇA puro (jogo ativo = performance/high; inativo = o perfil escolhido)" "crates/elite-daemon/src/game.rs" 'pub fn plano_de_forca'
file_has "jogo F5: o INIBIDOR logind idle:sleep por fd (o kernel colhe no crash — zero holder de bash)" "crates/elite-daemon/src/game.rs" '"Inhibit"'
file_has "jogo F5: o despacho do verbo Profile (o scroll da barra pede pelo fio)" "crates/elite-daemon/src/nucleo.rs" 'BusReq::Profile { to } => crate::game::perfil(to)'
file_has "jogo F5: o boas-vindas veste o estado do NÚCLEO (o QueryStatus de era morreu)" "crates/elite-daemon/src/nucleo.rs" 'crate::game::estado()'
file_has "jogo F5: o verbo do jogo veste o game.rs (o fork do craft-game morreu)" "crates/elite-daemon/src/nucleo.rs" 'BusReq::Game(verb) => crate::game::verbo(verb)'
file_has "jogo F5: o contrato do perfil no fio (GameModeState.profile + PowerProfile)" "crates/elite-core/src/lib.rs" 'pub profile: PowerProfile'
file_has "jogo F5: o verbo Profile no protocolo do bus" "crates/elite-core/src/lib.rs" 'Profile { to: PowerProfile }'
file_exists "jogo F5: o AJUDANTE RAIZ elite-power existe (o escritor do sysfs)" "$AIROOTFS/usr/local/bin/elite-power"
file_has "jogo F5→F9: o elite-power só aceita plano FECHADO (modo validado — jogo|performance|balanceado|economia)" "$AIROOTFS/usr/local/bin/elite-power" 'jogo|performance|balanceado|economia'
file_has "jogo F5: o elite-power na regra 49-elite (pkexec sem senha, caminho EXATO)" "$AIROOTFS/etc/polkit-1/rules.d/49-elite.rules" '"/usr/local/bin/elite-power"'
file_has "jogo F5: o craft-game é CLIENTE do verbo (elite-daemon game — o motor de era morreu)" "$AIROOTFS/usr/local/bin/craft-game" 'elite-daemon game'
file_has "jogo F5: a queda honesta do CLI veste o MESMO elite-power (sem daemon, o sysfs veste)" "$AIROOTFS/usr/local/bin/craft-game" 'pkexec /usr/local/bin/elite-power set'
file_hasnt "jogo F5: a PORTA game-notify de era MORREU (nenhum Some(\"game-notify\") no main)" "crates/elite-daemon/src/main.rs" 'Some("game-notify")'
file_hasnt "jogo F5: o powerprofilesctl MORREU da barra (o SEM_POWERPROFILESCTL do dump-123 — nenhum fork do CLI de era)" "crates/craft-bar-rs/src/ui.rs" 'um_longo("powerprofilesctl"'
file_has "jogo F5: o anel de perfis caminhado pelo scroll (perfil_passo no uso)" "crates/craft-bar-rs/src/ui.rs" 'perfil_passo(perfil, dy < 0.0)'

# (b) A MÍDIA PERSISTENTE (guardas no daemon + trava de faixa)
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mídia F5: o guarda do Previous puro (a primeira faixa é comida com a pílula intacta)" [crates/elite-daemon/src/mpris.rs: pub fn pode_voltar]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mídia F5: o freio de faixa de 500ms puro (um giro = UMA faixa)" [crates/elite-daemon/src/mpris.rs: pub fn freio_de_faixa]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mídia F5: o guarda vestido no cmd (o verbo é julgado ANTES do D-Bus)" [crates/elite-daemon/src/mpris.rs: if !pode_voltar(can_prev, pos)]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mídia F5: os controles no contrato do fio (can_previous/can_next no MediaState)" [crates/elite-core/src/lib.rs: pub can_previous: Option<bool>]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mídia F5: os controles preenchidos no estado (o fundido veste CanGoPrevious)" [crates/elite-daemon/src/mpris.rs: can_previous: raw.can_prev]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mídia F5→F9: o freio de 500ms por faixa vive NO DAEMON (a barra veste o trailing de 180ms da F9 — o eco da roda morre nos dois portões)" [crates/elite-daemon/src/mpris.rs: from_millis(500)]

# (c) A DOCK: o arraste (F20: o movimento de 6px arma NA HORA e a
#     prensa caiu para 250ms — a espera de 1.6s de era cansava a mão) + a ordem no papel
# F32 (1.0-152) — O CONTRATO DE ERA MORREU COM O ARRASTE CASEIRO (a
#     F32 veste o DnD nativo: o rastreador motion em CAPTURA, a prensa de
#     250ms e o pulso da pílula MORRERAM com o grab caseiro que os servia
#     — o contrato vivo do gesto mora no bloco F32 do fim do arquivo):
#     "dock F5→F20: a prensa longa de 250ms arma o arraste (constante da casa — o caminho ALTERNATIVO ao movimento)" [crates/craft-dock-rs/src/ui.rs: const ARRASTE_ARMA_MS: u64 = 250]
#     "dock F5: o rastreador do arraste na pílula (motion em CAPTURA durante o grab)" [crates/craft-dock-rs/src/ui.rs: arraste_move(&st_rastreio, x)]
#     "dock F5: o modo de arraste veste as classes da folha mestra (arrastando/pulso)" [crates/elite-core/assets/theme.css: #dockbox button.arrastando]
#     "dock F5: o pulso da pílula na folha mestra (a borda mauve acende no modo)" [crates/elite-core/assets/theme.css: #dockbox.pulso]
file_has "dock F5→F33: o drop reordena os widgets vivos para o TOPO da pílula (o grab sobrevive)" "crates/craft-dock-rs/src/ui.rs" 's.pill.reorder_child_after(b, None::<&gtk::Button>)'
file_has "dock F5: a ordem nova salva no papel (reordena_linhas — a porta dos testes)" "crates/craft-dock-rs/src/main.rs" 'pub fn reordena_linhas'
file_has "dock F5: o teste da ordem do arraste (a linha inteira viaja — hint/cauda)" "crates/craft-dock-rs/src/main.rs" 'fn f5_a_ordem_do_arraste_veste_as_linhas_inteiras'

# (d) A SESSÃO ANCORADA + o pick vertical
file_has "sessão v174: o botão ⏻ abre a superfície unificada" "crates/craft-bar-rs/src/ui.rs" 'solta(&["craft-idle", "menu"]);'
file_hasnt "sessão v174: não há menu de sessão separado" "crates/craft-bar-rs/src/ui.rs" 'menu_power'
file_has "pick F5→F35: a rolagem horizontal PROIBIDA (a lista é vertical de verdade — a régua veste o seletor universal)" "crates/craft-portal-chooser/src/ui.rs" 'scroll.set_hscrollbar_policy(gtk4::PolicyType::Never)'

# (e) O POLKIT DE CARA LIMPA + o iwgtk + o logout
file_exists "polkit F5: o QSS Catppuccin Mocha da casa existe" "$AIROOTFS/usr/local/share/elite/polkit/elite-mocha.qss"
file_has "polkit F5: o agente nasce com o QSS da casa (-style de arquivo do Qt)" "$AIROOTFS/etc/skel/.config/labwc/autostart" '-style /usr/local/share/elite/polkit/elite-mocha.qss'
file_has "polkit F5: o cinto do daemon nasce com o MESMO QSS (o respawn veste a pele)" "crates/elite-daemon/src/supervise.rs" 'elite-mocha.qss'
file_exists "root F5: o braço raiz elite-root-gui existe (o env no papel do uid)" "$AIROOTFS/usr/local/bin/elite-root-gui"
file_has "root F5: o alvo SOZINHO na linha do pkexec (o diálogo lê o programa, não a cadeia de env)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'elite-root-gui "$ALVO"'
file_has "root F5: o papel do uid carrega o fio (root-gui.env, 0600)" "$AIROOTFS/usr/local/bin/craft-root-gui" 'root-gui.env'
file_has "root F5: o braço lê o papel com JUÍZO (só as chaves da casa — nada é sourced)" "$AIROOTFS/usr/local/bin/elite-root-gui" 'XDG_RUNTIME_DIR=*|XDG_SESSION_TYPE=*'
file_has "root F5: o braço na regra 49-elite (camada limpa autorizada pelo caminho exato)" "$AIROOTFS/etc/polkit-1/rules.d/49-elite.rules" '"/usr/local/bin/elite-root-gui"'
file_hasnt "iwgtk F24: as injeções de switch Mocha NÃO voltam (os apps nativos vestem o escuro DELES — só o véu de seleção fica)" "$AIROOTFS/etc/skel/.config/gtk-3.0/gtk.css" 'switch:checked'
file_has "iwgtk F5: o CSD guardado pelo gtk3-nocsd quando existe (a porta veste sozinha)" "$AIROOTFS/usr/local/bin/elite-abre-rede" 'libgtk3-nocsd.so.0'
file_has "logout F5: os residuais gráficos ceifados com TERM (o .parentlock do Firefox morre)" "$AIROOTFS/usr/local/bin/craft-logout" 'encerra firefox'

# (f) O KEYRING RÁPIDO + O DEBLOAT DA IMPRESSÃO + O CRAFT-UPDATE/CLEAN
file_has "keyring F5: o portão pacman-key --list-keys (saúde = NADA a curar — os 15.7s do dump-123 morrem)" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'pacman-key --list-keys'
file_has "update F5→F7: o DIÁLOGO da dose (a pergunta na cara antes da senha — a diretriz da frente 7)" "crates/craft-tools/src/bin/craft-update.rs" 'Aplicar estas atualizações agora?'
file_has "update F5: o 'está atualizado' só fala DEPOIS da prova (pacman -Qu pós-motor)" "crates/craft-tools/src/bin/craft-update.rs" 'fn nada_pendente'
file_has "clean F5: o resumo vira tabela por categoria" "$AIROOTFS/usr/local/bin/elite-clean" 'o que foi liberado:'
file_has "clean F5: o número do cache é do que SAIU (o 'avaliados' inflado do dump-123 morre)" "$AIROOTFS/usr/local/bin/elite-clean" 'medidos por cache'
file_has "clean F5: o cache do FIREFOX na faxina (o navegador da casa desde a E199 F1)" "$AIROOTFS/usr/local/bin/elite-clean" 'firefox/*/cache2'
file_hasnt "clean F5: o jargão 'auto-safe' sai da cara do terminal" "$AIROOTFS/usr/local/bin/elite-clean" 'echo "  --auto-safe'

# (g) A IMPRESSÃO FORA DA DOSE (packages · hook · menu · docs)
file_line_absent "debloat F5: nenhum pacote cups como linha de packages.add (a linha é sob demanda)" "elite/packages.add" "cups"
file_has "debloat F5: a linha INTEIRA no packages.remove (a ISO não carrega)" "elite/packages.remove" 'colord-sane'
file_has "debloat F5: o README documenta a instalação sob demanda" "README.md" 'Impressão e scanner sob demanda'
file_has "debloat F5: o FORMA-FINAL §3 fala o comando da linha sob demanda" "docs/FORMA-FINAL.md" 'pacman -S cups cups-filters system-config-printer simple-scan sane-airscan sane'
file_hasnt "debloat F5: o cups.socket NÃO é reerguido na transação (o ENABLE de era morreu — a diretriz do dump-123)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'cups.socket ENABLED'

# ══ F6 (1.0-125) — A RÉGUA ÚNICA DOS MENUS DE CAMADA · TOP BAR FIXA ══
#      · FOOT 105x30 (a auditoria do dump-124 vira código: cada
#      correção da frente 6 com o SEU contrato — a regressão vira teste)

# (a) O RESPIRO ÚNICO (craft-tools: a MESMA régua na dock e na barra)
file_has "respiro F6: a constante ÚNICA do menu de camada (3px — o vão flutuante alto de era morre)" "crates/craft-tools/src/lib.rs" 'pub const RESPIRO_MENU: i32 = 3'
file_has "respiro F6: a BARRA veste a MESMA régua da dock (o 4px próprio de era morre)" "crates/craft-tools/src/lib.rs" 'as i32 + RESPIRO_MENU)'
file_has "respiro F6: o teste da régua no binário (o contrato de carne — 3px na dock E na barra)" "crates/craft-tools/src/lib.rs" 'fn o_respiro_do_menu_de_camada_e_unico'

# (b) A SETA DO MENU DA DOCK (a continuação do card)
file_has "seta F6→F8: o preenchimento MAUVE VIBRANTE rgba(203, 166, 247, 0.92) — o farol que aponta o ícone clicado" "crates/craft-dock-rs/src/ui.rs" '247.0 / 255.0, 0.92'
file_has "seta F6: a aresta no lilás FORTE 0.28 (o MESMO tom da borda do #menuwin)" "crates/craft-dock-rs/src/ui.rs" 'cr.set_source_rgba(203.0 / 255.0, 166.0 / 255.0, 247.0 / 255.0, 0.28)'
file_has "seta F7: o card mora no CONTAINER interno #menu-card (o corpo transparente carrega a pele)" "crates/craft-dock-rs/src/ui.rs" 'card.set_widget_name("menu-card")'
file_has "seta F7: A SETA É EXTERNA AO CARD (a DrawingArea na base da janela, encostada na borda inferior do card — o triângulo aponta o ícone por FORA)" "crates/craft-dock-rs/src/ui.rs" 'A SETA É EXTERNA AO CARD'
file_has "seta F7: a aresta horizontal do topo da seta MORRE (a borda inferior do card fecha o triângulo — nada duplicado)" "crates/craft-dock-rs/src/ui.rs" 'nada duplicado'

# (c) O CARD #menuwin COMPACTO (a identidade base sólida + borda forte)
file_has "css F6: o token da BORDA FORTE dos menus (0.28 — o card LÊ-SE contra o fundo)" "crates/elite-core/assets/theme.css" '@define-color elite-border-strong rgba(203, 166, 247, 0.28)'
file_has "css F6→F7: o card veste a BASE sólida da casa (agora no #menu-card interno)" "crates/elite-core/assets/theme.css" 'background: @elite-base;'
file_has "css F6→F7: o card veste a BORDA FORTE (o MESMO card em toda a casa)" "crates/elite-core/assets/theme.css" 'border: 1px solid @elite-border-strong;'
file_has "css F7: o #menuwin veste TRANSPARENTE (a janela é o PALCO — border none, box-shadow none)" "crates/elite-core/assets/theme.css" 'background: transparent;'
file_has "css F7: o #menu-card veste a pele (a identidade da frente 6 no container de itens)" "crates/elite-core/assets/theme.css" '#menu-card {'
file_has "css F6: o raio do card é 11px (o 14px de era cede ao compacto)" "crates/elite-core/assets/theme.css" 'border-radius: 11px;'
file_has "css F6: os itens do menu vestem o padding compacto 5px 14px" "crates/elite-core/assets/theme.css" 'padding: 5px 14px;'
file_has "css F6: o item do menu veste a altura mínima da casa (26px)" "crates/elite-core/assets/theme.css" 'min-height: 26px;'

# (d) O CABEÇALHO DA SESSÃO INTEGRA O CARD (a régua redundante morre)
file_hasnt "sessão F7: o label 'Sessão' MORRE no cardápio (o ⏻ já identifica — os itens nascem a 3px da barra)" "crates/craft-bar-rs/src/ui.rs" 'Label::new(Some("Sessão"))'
file_hasnt "sessão F7: a regra do #menu-cabecalho MORRE na folha (zero widget veste o nome — a lei do CSS morto)" "crates/elite-core/assets/theme.css" '#menu-cabecalho {'

# (e) A IDENTIDADE UNIFICADA DO PICK
file_has "pick F6: o #pickwin veste a BASE sólida (#11111b — a MESMA dos menus de camada)" "crates/elite-core/assets/theme.css" '#pickwin { background: @elite-base; }'
file_has "pick F6→F35: as margens do card são as do seletor universal (a mesma pele do portal de tela)" "crates/craft-portal-chooser/src/ui.rs" 'corpo.set_margin_top(12)'
file_has "pick F6→F35: o espaçamento vertical do card é o do seletor universal (8px — a régua da F34)" "crates/craft-portal-chooser/src/ui.rs" 'gtk4::Orientation::Vertical, 8)'
file_has "pick F6→F35: a rolagem horizontal segue PROIBIDA no seletor universal (a lista vertical de verdade)" "crates/craft-portal-chooser/src/ui.rs" 'scroll.set_hscrollbar_policy(gtk4::PolicyType::Never)'

# (f) A ALTURA FIXA DA TOP BAR NO MODO DE JOGO
file_has "barra F6: a base dos botões veste 1px TRANSPARENTE (o .on troca COR, nunca GEOMETRIA — a raiz do crescimento vertical do dump-124)" "crates/elite-core/assets/theme.css" 'border: 1px solid transparent;'
file_has "barra F6: a faixa PRESA no piso 26px (o teto é papel da GEOMETRIA CONSTANTE — o border transparente —, nunca de propriedade do parser)" "crates/elite-core/assets/theme.css" '#barbox { padding: 1px 8px; min-height: 26px; }'
file_has "barra F6: o interruptor do jogo PRESO no piso 18px (o .on nunca empurra a barra)" "crates/elite-core/assets/theme.css" '#barbox #gamebtn { min-height: 18px; }'
file_has "barra F6: a ESPECIFICIDADE resolvida na cara (id+classe vence a regra genérica do gatilho .on)" "crates/elite-core/assets/theme.css" 'A ESPECIFICIDADE RESOLVIDA NA CARA'

# (f2) HOTFIX CI (1.0-125 · commit 1399980) — O PARSER DO GTK É O JUIZ:
# a run 46909023839 do Canal caiu no smoke de runtime com 'Theme parser
# error: No property named max-height' (<data>:81 e :168 — a folha mestra
# do craft-bar-rs/craft-dock-rs); o parser do GTK4 conhece PISO
# (min-height/min-width), NUNCA a irmã maior. O critério do CI (ZERO
# Gtk-WARNING nos logs da sessão) nasce AQUI na árvore, ANTES do push:
# a propriedade rejeitada está VEDADA na folha mestra E no CSS embutido
# da família GUI — o erro de era nunca mais atravessa a porteira.
file_hasnt "css HOTFIX: a propriedade de TETO que derrubou o CI (parser do GTK não a conhece) está VEDADA na folha mestra" "crates/elite-core/assets/theme.css" 'max-height'
file_hasnt "css HOTFIX: a irmã de LARGURA da família rejeitada pelo parser segue VEDADA (a mesma gramática)" "crates/elite-core/assets/theme.css" 'max-width'
_N_TETO="$(grep -roE 'max-(height|width)[[:space:]]*:' crates/elite-core/assets/theme.css crates/craft-bar-rs/src crates/craft-dock-rs/src crates/craft-tools/src 2>/dev/null | wc -l)"
if [ "${_N_TETO:-0}" -eq 0 ]; then
    t_ok "css HOTFIX: ZERO propriedade de teto na folha e no CSS embutido da família GUI (a gramática que o parser aceita — o critério do smoke reproduzido na porteira)"
else
    t_fail "css HOTFIX: propriedade de teto veste a folha ou o CSS embutido" "achado ${_N_TETO} ocorrência(s) — o parser do GTK vai gritar no smoke"
fi

# ══ F7 (1.0-126) — O POLIMENTO CIRÚRGICO · MENUS/AGENDA/FASTFETCH ·
#      SUSPENSÃO REAL · UPDATE INTERATIVO · GRUB · DEBLOAT · KEYRING ══
#      (cada correção da frente 7 com o SEU contrato — a regressão vira teste)

# (h) A AGENDA COMPACTA (o calendário veste o card da casa)
file_has "agenda F7: o calendar veste o #menu-card (o corpo é o palco transparente — a MESMA pele dos menus)" "crates/craft-bar-rs/src/ui.rs" 'card.set_widget_name("menu-card")'
file_hasnt "agenda F7: as margens de 8px de era MORREM (o card nasce a 3px da barra — a régua RESPIRO_MENU de sempre)" "crates/craft-bar-rs/src/ui.rs" 'corpo.set_margin_top(8)'
file_has "agenda F7: a sessão veste o card também (o cardápio do ⏻ na MESMA gramática)" "crates/craft-bar-rs/src/ui.rs" 'card.set_widget_name("menu-card")'
file_has "css F7: o calendar veste TRANSPARENTE sobre o card (a pele é do card, o widget é o conteúdo)" "crates/elite-core/assets/theme.css" '#menuwin calendar {
  background: transparent;'
file_has "css F7: as células do dia e o cabeçalho mês/ano vestem o padding compacto 2px 4px" "crates/elite-core/assets/theme.css" 'padding: 2px 4px;'
file_has "css F7: a régua mínima 24px das células e do cabeçalho do mês/ano" "crates/elite-core/assets/theme.css" 'min-width: 24px;'

# (i) O FASTFETCH INTEIRO (o logo sem corte + o módulo Elite + a migração)
file_has "fetch F7: o módulo Elite no card (a versão do elite-system lida pelo pacman)" "$AIROOTFS/etc/skel/.config/fastfetch/config.jsonc" '"key": "Elite"'
file_has "fetch F7: o comando do módulo Elite (o pacman -Q com o awk da casa)" "$AIROOTFS/etc/skel/.config/fastfetch/config.jsonc" 'pacman -Q elite-system 2>/dev/null | awk'
file_hasnt "fetch F7: o padding.top MORRE (a linha em branco acima do logo de era)" "$AIROOTFS/etc/skel/.config/fastfetch/config.jsonc" '"top": 1'
file_has "belt F7: o MESTRE do fastfetch no cinto veste a cara nova (a migração dos rigs lê o belt)" "elite/airootfs/usr/local/share/elite/fastfetch/config.jsonc" '"source": "arch_small"'
file_has "post F7: a MIGRAÇÃO do config.jsonc (fóssil renova com backup, personalizado intocável)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'config.jsonc fóssil RENOVADO'
file_has "post F7: a rede de fósseis do fastfetch (as caras históricas do git na migração)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_ff_fosseis="1f6ecc2d'

# (j) O CRAFT-UPDATE INTERATIVO (a consulta, a pergunta, o reboot)
file_has "update F7: a CONSULTA SINCRONIZADA (o checkupdates de usuário — sem root, sem db.lck)" "crates/craft-tools/src/bin/craft-update.rs" 'Command::new("checkupdates")'
file_has "update F7: a QUEDA honesta da consulta (o pacman -Qu do db corrente)" "crates/craft-tools/src/bin/craft-update.rs" 'fn pendencias_locais'
file_has "update F7: o 'Sistema atualizado' FALA A VERSÃO (elite-system X.Y-Z do pacman -Q)" "crates/craft-tools/src/bin/craft-update.rs" 'Sistema atualizado · elite-system {versao}'
file_has "update F7: a versão nasce do pacman -Q elite-system (a verdade do db local)" "crates/craft-tools/src/bin/craft-update.rs" 'fn versao_elite'
file_has "update F7: a PERGUNTA só em TERMINAL (o script/cron segue direto ao motor)" "crates/craft-tools/src/bin/craft-update.rs" 'is_terminal() && !confirma'
file_has "update F7: a recusa é explícita (Enter/S aplica — o default é a ação, o 'n' adia)" "crates/craft-tools/src/bin/craft-update.rs" 'fn confirma('
file_has "update F7: o REINÍCIO INTELIGENTE (elite-system ou kernel linux-* na lista)" "crates/craft-tools/src/bin/craft-update.rs" 'fn reinicio_pendentes'
file_has "update F7: a pergunta do reinício (a dose que veste kernel pede o reboot)" "crates/craft-tools/src/bin/craft-update.rs" 'Reiniciar agora para aplicar todas as mudanças?'
file_has "update F7: o reboot pela porta de sempre (systemctl reboot — o 'n' mantém a sessão)" "crates/craft-tools/src/bin/craft-update.rs" '"systemctl").arg("reboot")'

# (k) A SESSÃO VIVA DO POST-UPGRADE (a espera ativa + o setsid + o handshake)
file_has "post F7: a ESPERA ATIVA pelo daemon velho (o sleep 1 de palpite morre — 50 passos, teto 5s)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_daemonespera'
file_has "post F7: o RENASCIMENTO DESACOPLADO (setsid — o supervisor não morre com o pacman)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'setsid /usr/local/bin/elite-daemon session'
file_has "post F7: o HANDSHAKE provado no bus.sock (o verbo de status responde pelo fio)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'craft-game status'
file_has "post F7: a NOTIFICAÇÃO do renascimento (o dono VÊ a dose sem relogin)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'A dose vestiu a sessão viva'

# (l) A SUSPENSÃO REAL (o jogo solta, o daemon rearma, o Ack é o veredito)
file_has "daemon F7: solta_temporario (o jogo solta a inibição no sono pedido — o estado segue ATIVO)" "crates/elite-daemon/src/game.rs" 'pub fn solta_temporario()'
file_has "daemon F7: rearma_se_ativo (a vigília renasce ao acordar se o jogo segue ativo)" "crates/elite-daemon/src/game.rs" 'pub fn rearma_se_ativo()'
file_has "idle F7: o sono desce com o jogo SOLTO (a inibição cai entre a superfície e o mergulho)" "crates/elite-daemon/src/idle.rs" 'crate::game::solta_temporario();'
file_has "main F7: o jogo REARMA no acordar (PrepareForSleep(false) veste o rearma)" "crates/elite-daemon/src/main.rs" 'crate::game::rearma_se_ativo();'
file_has "idle F7: suspende devolve o VEREDITO (bool — o Ack carrega o resultado real)" "crates/elite-daemon/src/idle.rs" 'pub fn suspende() -> bool'
file_has "idle F7: a queda honesta veste o systemctl suspend -i (o -i atravessa inibidor nenhum)" "crates/elite-daemon/src/idle.rs" '"suspend", "-i"'
file_has "nucleo F7: o Ack do sono é o RESULTADO REAL (a thread colhe o veredito e devolve no fio)" "crates/elite-daemon/src/nucleo.rs" 'let ok = crate::idle::suspende();'
file_has "wayland F7: o veredito falso do sono vira VOZ no papel (a vigília re-tenta)" "crates/elite-daemon/src/wayland.rs" 'o sono NÃO desceu'
file_has "suspend F7: a queda local veste o systemctl suspend -i de verdade" "$AIROOTFS/usr/local/bin/craft-suspend" 'systemctl suspend -i'
file_hasnt "suspend F7: o comentário de era Manager.Suspend(true) MORRE (o verbo é Suspend(false) — E190)" "$AIROOTFS/usr/local/bin/craft-suspend" 'Manager.Suspend(true)'

# (m) F28-c — O TEMA GRUB VOLTA AO PADRÃO DO ARCHCRAFT (a casa sai do
#     negócio de tema de boot: quem veste é o archcraft do disco ou o
#     menu de fábrica — os gráficos de boot seguem os de sempre)
file_has "grub v159: o install-stage veste o AUTO do GOP desde a instalação (a moda nativa do painel — zero negociação de modo)" "elite/airootfs/usr/local/bin/elite-install-stage" "'GRUB_GFXMODE=auto'"
file_hasnt "grub F28: o install-stage NÃO crava mais o tema da Elite (a restauração F28-c veste)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'GRUB_THEME="/boot/grub/themes/elite/theme.txt"'
file_has "stage F28→v162: o castelo de era da Elite E o 9-slice são ceifados do ALVO na instalação" "$AIROOTFS/usr/local/bin/elite-install-stage" 'for _f28_castelo in "${ROOT}/boot/grub/themes/elite"'
file_has "stage v162: o boot do ALVO nasce LIMPO (a linha de era morre comentada; o original do pacote veste quando existe)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'GRUB_THEME do alvo aponta o TEMA ORIGINAL'
file_hasnt "build F28: o theme.txt da Elite NÃO viaja mais no pacote (o molde grub_install morreu)" "$BS" 'MOLDE[grub_install]'

# (n) O FIREFOX SSD + O DEBLOAT DO BTOP
file_has "env F7: o MOZ_GTK_TITLEBAR_DECORATION no post-upgrade (o título é a decoração do labwc)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'MOZ_GTK_TITLEBAR_DECORATION=system'
file_has "env F7: o MOZ_GTK_TITLEBAR_DECORATION no tune (a segunda porta do /etc/environment)" "$AIROOTFS/usr/local/bin/elite-tune" 'MOZ_GTK_TITLEBAR_DECORATION=system'
file_has "env F7: o MOZ_GTK_TITLEBAR_DECORATION no customize (a porta da ISO)" "elite/fragments/elite-customize.sh" 'MOZ_GTK_TITLEBAR_DECORATION=system'
_n_btop="$(grep -c '^btop$' elite/packages.add 2>/dev/null || true)"
if [ "${_n_btop:-0}" -eq 0 ]; then
    t_ok "btop F7: o btop FORA da dose (a visão de sistema é o resources GTK4 — a mesma do W-s)"
else
    t_fail "btop F7: o btop AINDA na dose" "achado ${_n_btop} linha(s) viva(s)"
fi
file_has "rc F7: o W-s abre o resources (o monitor GTK4/libadwaita da casa)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<action name="Execute" command="resources" />'
file_hasnt "rc F7: o foot -e btop de era MORRE no atalho" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'foot -e btop'
file_has "whitelist F7: o btop na lista LEGADA do post-transaction (o rig de era despeja no upgrade da dose)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'python-pycups btop'
file_has "rice F7: o fóssil do rc.xml 1.0-125 na rede (o W-s do btop renova sozinho no boot)" "$AIROOTFS/usr/local/bin/craft-rice" 'db960b36c316014e746c9c5752b2be01fc6a989be7ffd08f4fcba218e1ebd1c0'
file_has "rice F7: o fóssil do menu.xml 1.0-125 na rede (o cardápio em blocos renova sozinho no boot)" "$AIROOTFS/usr/local/bin/craft-rice" 'ba16c62a13984f151fd7631b8fcce952581011115db8e649e5a9ac049e7fbcd8'

# (o) O FAST-PATH DO KEYRING (os 15,582s pós-boot morrem)
file_hasnt "keys F7→F10: o fast-path do trustdb NÃO-VAZIO não volta (o trustdb de 1200 B vazio passava por vivo — a contagem é o juiz)" "$AIROOTFS/usr/local/bin/craft-fix-keys" '[ -s /etc/pacman.d/gnupg/trustdb.gpg ]'

# (p) A DOCUMENTAÇÃO DA FRENTE
file_has "forma F7: o FORMA-FINAL.md consolida a frente 7 (o polimento cirúrgico)" "docs/FORMA-FINAL.md" 'F7 (1.0-126)'
file_exists "forma F7: o release 1.0-126.md registra a dose" "docs/releases/1.0-126.md"

# (g) O FOOT 105x30 + A MIGRAÇÃO DO FÓSSIL
file_has "foot F6: a geometria padrão 105x30 (a janela ganha fôlego no 1080p da bancada)" "elite/airootfs/etc/skel/.config/foot/foot.ini" 'initial-window-size-chars = 105x30'
file_has "foot F6: a 88x28 de era é a 7ª da rede de fósseis (o rig vivo renova sozinho)" "elite/airootfs/usr/local/bin/craft-rice" '7e5f2f90871e661bb85db3e2573f3549728339ad93f2636175629bbf01883d20'
file_hasnt "foot F6: a 88x28 viva NÃO é mais a geometria do mestre (só o fóssil fala dela)" "elite/airootfs/etc/skel/.config/foot/foot.ini" 'initial-window-size-chars = 88x28'

# (h) A DOCUMENTAÇÃO DA FRENTE
file_has "forma F6: o FORMA-FINAL.md consolida a frente 6 (a régua única dos menus)" "docs/FORMA-FINAL.md" 'F6 (1.0-125)'
file_exists "forma F6: o release 1.0-125.md registra a dose" "docs/releases/1.0-125.md"


# ══ F8 (1.0-127) — O GRUB NA RAIZ BTRFS · A DOCK RENTE · A RAM · O MPRIS2 ══

# (a) F28-c — A RESTAURAÇÃO DO TEMA PADRÃO (o castelo de era da F8 virou
#     o FOSSIL: quem morava em /boot sai; o GRUB_THEME apontando para o
#     tema elite OU para caminho morto é restaurado ao archcraft ou
#     comentado limpo — a linha viva morta nunca mais existe)
file_has "grub F28-c: o comentário fóssil do tema elite MORRE do default/grub (expurgo textual)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'elite\/theme.txt"'
file_hasnt "grub F8-morte: o post-upgrade NÃO crava mais o GRUB_THEME da casa (a restauração veste)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'GRUB_THEME="/boot/grub/themes/elite/theme.txt"'
file_hasnt "grub F8-morte: o post-upgrade NÃO copia mais o unicode.pf2 para castelo nenhum" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/usr/share/grub/unicode.pf2'
file_has "grub v162: o posup NARRA a linha de era (archcraft-elite da v153, archcraft de F31 OU elite de F4 — o restaurador decide o destino)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'themes/(archcraft-elite|archcraft|elite)/'
file_hasnt "grub F8: o fóssil F5 do post-transaction que COMENTAVA o tema vivo MORRE" "$AIROOTFS/usr/local/bin/elite-post-transaction" 's|^GRUB_THEME=|#GRUB_THEME=|'

# (b) A DOCK RENTE (4px) + A SETA MAUVE VIBRANTE (o vão ~80px da bancada:
#     a margem de era SOMAVA a altura da dockwin por cima do chão que o
#     layer-shell já assenta acima da zona exclusiva da dock)
file_has "tools F8: o RESPIRO_DOCK de 4px (a régua própria da dock — a barra segue com o 3 de sempre)" "crates/craft-tools/src/lib.rs" 'pub const RESPIRO_DOCK: i32 = 4;'
file_has "tools F8: a margem da base da dock é SÓ o respiro (o b_pill/ancora_y de era MORRE da fórmula)" "crates/craft-tools/src/lib.rs" 'win.set_margin(gtk4_layer_shell::Edge::Bottom, RESPIRO_DOCK)'
file_hasnt "tools F8: a soma da altura da janela mãe MORRE (o vão duplicado ~80px da bancada)" "crates/craft-tools/src/lib.rs" 'raiz.height() as f32 - ancora_y'
file_has "dock F8: o preenchimento da seta veste o MAUVE VIBRANTE rgba(203, 166, 247, 0.92)" "crates/craft-dock-rs/src/ui.rs" '247.0 / 255.0, 0.92'
file_hasnt "dock F8: o preenchimento escuro de era (o triângulo que quase desaparecia) MORRE" "crates/craft-dock-rs/src/ui.rs" '17.0 / 255.0, 17.0 / 255.0'

# (c) O MÓDULO ELITE NO FASTFETCH DO DONO (injeção abaixo do kernel, o
#     card personalizado INTOCÁVEL)
file_has "fastfetch F8: o módulo Elite INJETADO no config do dono que não o tem (abaixo do kernel)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'módulo Elite INJETADO abaixo do kernel'
file_has "fastfetch F8: a injeção é grep-gated (o dono que JÁ tem o módulo é domínio dele)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '"key"[[:space:]]*:[[:space:]]*"Elite"'

# (d) O XWAYLAND SELADO NO ARRANQUE (o pid 963 de 90 MiB no boot ocioso)
_n_qt6wl="$(grep -c '^qt6-wayland$' elite/packages.add 2>/dev/null || true)"
if [ "${_n_qt6wl:-0}" -ge 1 ]; then
    t_ok "dose F8: o qt6-wayland na lista (o plugin que TODO Qt6 da casa precisa para não cair no xcb — o gatilho do Xwayland no arranque morre)"
else
    t_fail "dose F8: o qt6-wayland AINDA fora da dose" "o pid 963 do dump-126 segue vivo — greve de plugin"
fi
file_has "dose F8: o qt6-wayland na ADOCAO (o rig vivo veste na próxima dose)" "$AIROOTFS/usr/local/bin/elite-dose" 'lxqt-policykit qt6-wayland'

# (e) AS ARENAS DO GLIBC (a retenção de RAM das barras 95/93 MiB)
file_has "env F8: o MALLOC_ARENA_MAX=2 no portão do post-upgrade" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "printf 'MALLOC_ARENA_MAX=2"
file_has "env F8: o MALLOC_ARENA_MAX=2 no portão do elite-tune" "$AIROOTFS/usr/local/bin/elite-tune" "printf 'MALLOC_ARENA_MAX=2"
file_has "env F8: o MALLOC_ARENA_MAX=2 no portão do elite-customize" "elite/fragments/elite-customize.sh" 'E12/F8: MALLOC_ARENA_MAX=2 no /etc/environment'

# (f) O PLAYERCTLD MASCARADO (o fantasma do MPRIS2 nem nasce)
file_has "mpris F8: o playerctld.service MASCARADO globalmente no post-upgrade" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl --global mask playerctld.service'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F8→F10: o playerctld NEM ENTRA NO CENSO (o filtro do NOME fecha a porta de leitura)" [crates/elite-daemon/src/mpris.rs: if eh_fantasma(&n)]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F8: o playerctld nunca veste a pílula (o gate no juízo do estado)" [crates/elite-daemon/src/mpris.rs: player.contains(playerctld)]

# (g) O FAST-PATH DO KEYRING vira belt DUPLO (o reinstall de rotina morre)
file_has "keys F8→F10→F16.1: o -Sy só nasce quando o anel PEDE (--needed: sem reinstall da mesma versão; selo de 24h da TENTATIVA de rede — as 16 corridas redundantes do dump-135 morrem)" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'timeout 300 pacman -Sy --needed --noconfirm archlinux-keyring cachyos-keyring'
file_has "keys F16.1: o selo de TENTATIVA do -Sy segura a rede em 1×/dia (o timer de 6h não martela mais o banco)" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'F16.1 — O -Sy DE REDE COM --needed E O SELO DE 24h DA TENTATIVA'

# (h) O INIBIDOR IDEMPOTENTE E O ACK PRONTAMENTE (o 'elite-daemon suspend
#     indisponível' da bancada morre com a queda local duplicada)
file_has "game F8: a aquisição do INIBIDOR veste o cinto próprio (o D-Bus corre FORA do lock do INIBIDOR)" "crates/elite-daemon/src/game.rs" 'static AQUISICAO: Mutex<()>'
file_has "nucleo F8: o Ack do Suspend nasce PRONTAMENTE (a resposta nunca espera o freeze)" "crates/elite-daemon/src/nucleo.rs" 'O ACK PRONTAMENTE'
file_has "idle F8: o sono que FALHOU devolve a vigília ao jogo (sem vigília órfã)" "crates/elite-daemon/src/idle.rs" 'rearma_se_ativo'

# (i) A RECUPERAÇÃO DE RAM NO ELITE-CLEAN (sem fechar app, sem perguntar)
file_has "clean F8: o drop_caches=1 (só pagecache limpo — dentries/inodes intocados)" "$AIROOTFS/usr/local/bin/elite-clean" 'vm.drop_caches=1'
file_has "clean F8: o compact_memory desfragmeta as páginas livres" "$AIROOTFS/usr/local/bin/elite-clean" 'compact_memory'
file_has "clean F8: o MemAvailable medido ANTES/DEPOIS (o ganho exato no papel)" "$AIROOTFS/usr/local/bin/elite-clean" 'mem_available_mib()'
file_has "clean F8: o blueman-applet OCIOSO encerrado (sem blueman-manager aberto)" "$AIROOTFS/usr/local/bin/elite-clean" 'pkill -x blueman-applet'
file_has "clean F8: o ganho de RAM no RESUMO (moeda própria, nunca somada ao disco)" "$AIROOTFS/usr/local/bin/elite-clean" 'RAM disponível: %s → %s'

# (j) O MPRIS2 COM PRIVACIDADE ABSOLUTA (duas camadas) + O CLIQUE DIREITO
file_has "mpris F8: as PALAVRAS de SIGILO da camada 1 (whatsapp/telegram/discord/messenger/signal/blob)" "crates/elite-daemon/src/mpris.rs" 'pub const PALAVRAS_SIGILO'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F8: a CAMADA 1 no juízo (rejeição imediata no título/álbum/url)" [crates/elite-daemon/src/mpris.rs: pub fn vaza_sigilo]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F8: a CAMADA 2 (a allowlist de mídia do navegador)" [crates/elite-daemon/src/mpris.rs: pub fn midia_de_navegador_legitima]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F8: o piso de 45s da mídia de navegador" [crates/elite-daemon/src/mpris.rs: PISO_MIDIA_NAV_US: i64 = 45_000_000]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F8: o xesam:album e o xesam:url lidos na ficha (o mensageiro delatado na aba)" [crates/elite-daemon/src/mpris.rs: xesam:url => url = valor.downcast_ref::<String>().ok()]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F8: o NATIVO com prioridade na eleição (o mpv vence o brave)" [crates/elite-daemon/src/mpris.rs: eh_nativo(player_base(nome))]
file_has "mpris F8: o clique direito tenta o Raise do MPRIS" "crates/elite-daemon/src/mpris.rs" 'call_noreply::<_, ()>("Raise"'
file_has "mpris F8: o PID do bus_name resolvido PELO BARRAMENTO (GetConnectionUnixProcessID)" "crates/elite-daemon/src/mpris.rs" 'GetConnectionUnixProcessID'
file_has "mpris F8: o comm do /proc vira candidato de foco (o processo de verdade)" "crates/elite-daemon/src/mpris.rs" 'fn comm_do_pid'
file_has "wayland F8: a escada de candidatos do foco (Raise + entry + base + comm)" "crates/elite-daemon/src/wayland.rs" 'pub fn foca_player_multi'

# (k) A DOCUMENTAÇÃO DA FRENTE
file_has "forma F8: o FORMA-FINAL.md consolida a frente 8" "docs/FORMA-FINAL.md" 'F8 (1.0-127)'
file_exists "forma F8: o release 1.0-127.md registra a dose" "docs/releases/1.0-127.md"

# ══ F9 (1.0-128 · Frente 9) — O GRUB LIMPO, O PLAYER MPRIS2 COMPLETO, ══
# ══ O FASTFETCH "text", A SUPERVISÃO 500ms, O ZERO XWAYLAND NO BOOT E O ══
# ══ MULTI-HARDWARE AMD/INTEL/NVIDIA ══

# (a) O theme.txt DO GRUB SÓ COM CHAVES DO PARSER (a prova da bancada:
#     theme_set_string:293: unknown property 'terminal-color' na linha
#     25 — o GRUB ABRIA o castelo e MORRIA na primeira chave inválida)
file_hasnt "grub F9: a propriedade inválida terminal-color NUNCA volta (o réu 25:25 da bancada 1.0-127)" "$AIROOTFS/usr/share/grub/themes/elite/theme.txt" 'terminal-color:'
file_hasnt "grub F9: a message-color de era não volta (fora do vocabulário do gfxmenu)" "$AIROOTFS/usr/share/grub/themes/elite/theme.txt" 'message-color:'
file_hasnt "grub F9: a message-bg-color de era não volta (fora do vocabulário do gfxmenu)" "$AIROOTFS/usr/share/grub/themes/elite/theme.txt" 'message-bg-color:'
file_hasnt "grub F28-c: o theme.txt da Elite MORREU da árvore (o F9 de era aposentou com o tema)" "$AIROOTFS/usr/share/grub/themes/elite/theme.txt" 'terminal-font'
file_hasnt "grub F28-c: a sincronização de castelo por cmp MORREU com o tema (a dose não copia castelo nenhum)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'cmp -s "$_f8_fonte"'

# (b) O PLAYER MPRIS2 COMPLETO — o delta, o LKG, o relógio híbrido e a
#     carência de 4s (o dump-127-mpris inteiro vira lei)
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F9: a HIDRATAÇÃO do sem-cache (o GetAll veste o cache ANTES do merge — o delta do Play/Pause nunca esconde a pílula)" [crates/elite-daemon/src/mpris.rs: A HIDRATAÇÃO DO SEM-CACHE]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F9: o JUÍZO do ping do mensageiro (navegador + sigilo/mídia curta — a porta dos testes)" [crates/elite-daemon/src/mpris.rs: pub fn ping_de_mensageiro]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F9: o CONGELAMENTO LKG (o card válido veste Paused — título/artista/duração/posição/bus_name preservados)" [crates/elite-daemon/src/mpris.rs: pub fn congela_lkg]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F9: o card congelado veste SEM matar o congelamento (a voz interna do re-censo)" [crates/elite-daemon/src/mpris.rs: pub fn publica_interna]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F9: o OUVIDOR DO SEEKED (a régua do relógio híbrido — o evento corrige a posição)" [crates/elite-daemon/src/mpris.rs: fn on_seeked]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F9: o AVANÇO LOCAL monotônico (1s/s em Playing, preso no fim da faixa)" [crates/elite-daemon/src/mpris.rs: pub fn avanca_um_segundo]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F9: a SINCRONIA por Position quando > 0 (o 65000000 µs do dump)" [crates/elite-daemon/src/mpris.rs: pub fn sincroniza_posicao]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F9→F10: a CARÊNCIA de 5s da transição (o Stopped transitório do Firefox é ignorado — F10: 5s para o Previous da faixa 1)" [crates/elite-daemon/src/mpris.rs: CARENCIA_TRANSICAO_MS: u64 = 5_000]
file_has "bar F9: o TRAILING de 180ms no scroll de faixa (a rajada vira UM comando limpo)" "crates/craft-bar-rs/src/ui.rs" 'const MIDIA_TRAILING_MS: u64 = 180'

# (c) O playerctld no escopo --user (o '(activatable)' do dump-127 morre
#     no symlink literal da user-unit)
file_has "mpris F9: o SYMLINK /dev/null da user-unit do playerctld no post-upgrade" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'ln -sf /dev/null /etc/systemd/user/playerctld.service'
file_has "mpris F9: o SYMLINK idem no install-stage (a porta fechada no DIA 1)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'ln -sf /dev/null "${ROOT}/etc/systemd/user/playerctld.service"'

# (d) O FASTFETCH COM A CHAVE "text" (a que o parser lê de verdade)
file_has "fastfetch F9: o módulo Elite com a chave text no skel (o parser do fastfetch lê text, nunca shell)" "$AIROOTFS/etc/skel/.config/fastfetch/config.jsonc" '"text": "pacman -Q elite-system'
file_has "fastfetch F9: o módulo Elite com a chave text no mestre do belt" "$AIROOTFS/usr/local/share/elite/fastfetch/config.jsonc" '"text": "pacman -Q elite-system'
file_hasnt "fastfetch F9: a chave shell de era não volta no skel" "$AIROOTFS/etc/skel/.config/fastfetch/config.jsonc" '"shell": "pacman -Q elite-system'
file_has "fastfetch F9: a MIGRAÇÃO shell→text no rig vivo (a dose conserta o que a F8 injetou)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 's|"shell"[[:space:]]*:[[:space:]]*"pacman -Q elite-system|"text": "pacman -Q elite-system|'

# (e) A SUPERVISÃO VIVA da barra e da dock (backoff curto de 500ms)
file_has "supervisão F9: o BACKOFF_CLIENTE de 500ms para craft-bar-rs/craft-dock-rs (a dose que troca o binário devolve a superfície no meio segundo)" "crates/elite-daemon/src/supervise.rs" 'const BACKOFF_CLIENTE: Duration = Duration::from_millis(500)'
file_has "supervisão F9: o cliente de display paga o chão curto na vaga (o crash-loop segue exponencial)" "crates/elite-daemon/src/supervise.rs" 'VagaSpec { backoff_base: BACKOFF_CLIENTE, ..s }'

# (f) O MULTI-HARDWARE — elite-power modo + autostart NVIDIA + os vendors
file_has "power F9: o contrato MODO multi-hardware (jogo|performance|balanceado|economia — o verbo do daemon)" "$AIROOTFS/usr/local/bin/elite-power" 'elite-power modo jogo|performance|balanceado|economia'
file_has "power F9: o EPP da CPU (energy_performance_preference sempre que o nó existir)" "$AIROOTFS/usr/local/bin/elite-power" 'energy_performance_preference'
file_has "power F9: o driver de CPU nomeado no papel (amd-pstate/intel_pstate/acpi-cpufreq)" "$AIROOTFS/usr/local/bin/elite-power" 'scaling_driver'
file_has "power F9: o Intel min→boost no turbo (gt_min_freq_mhz/rps_min_freq_mhz ao gt_boost/gt_max)" "$AIROOTFS/usr/local/bin/elite-power" 'gt_boost_freq_mhz'
file_has "power F9→F29: o SNAPSHOT do jogo fotographa o chão ANTES (o /run/elite/game-state.json — a volta é exata)" "$AIROOTFS/usr/local/bin/elite-power" 'game-state.json'
file_has "power F29: o estado do jogo mora no /run (tmpfs: o reboot nunca herda fantasma)" "$AIROOTFS/usr/local/bin/elite-power" 'ESTADO="${ELITE_ESTADO_DIR:-${SYS}/run/elite}"'
file_has "power F29: o seam do galpão de mentira (a CI veste os rigs AMD/Intel/NVIDIA sem tocar o runner)" "$AIROOTFS/usr/local/bin/elite-power" 'SYS="${ELITE_SYSROOT:-}"' 
file_has "power F9: o NVIDIA pm best-effort (nvidia-smi -pm 1 no jogo — placas sem suporte NÃO falham)" "$AIROOTFS/usr/local/bin/elite-power" 'nvidia-smi -pm 1'
file_has "game F9: o MODO DO PLANO no daemon (a porta dos testes do verbo multi-hardware)" "crates/elite-daemon/src/game.rs" 'pub fn modo_do_plano'
file_has "game F9: o daemon chama o verbo modo do elite-power (CPU+EPP+AMD+Intel+NVIDIA num gesto)" "crates/elite-daemon/src/game.rs" '"modo".to_string()'
file_has "autostart F9: o par NVIDIA SÓ quando o módulo vive (/sys/module/nvidia_drm — AMD e Intel 100% puros)" "$AIROOTFS/etc/skel/.config/labwc/autostart" '/sys/module/nvidia_drm'
file_has "autostart F9: o WLR_NO_HARDWARE_CURSORS dentro do gate NVIDIA (nunca no AMD/Intel)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'WLR_NO_HARDWARE_CURSORS=1'
file_has "stage F9: o vendor INTEL na detecção (0x8086 — o ramo explícito da frente 9)" "$AIROOTFS/usr/local/bin/elite-install-stage" '0x8086) [ "$ELITE_GPU" = "unknown" ] && ELITE_GPU=intel'
file_has "stage F9: o i915.enable_fbc=1 do ramo Intel (a banda da iGPU)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'i915.enable_fbc=1'
file_has "stage F9: o stack Vulkan/VA-API do AMD (vulkan-radeon + libva-mesa-driver)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'vulkan-radeon libva-mesa-driver'
file_has "stage F9: o stack Vulkan/VA-API do Intel (vulkan-intel + intel-media-driver)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'vulkan-intel intel-media-driver'
file_has "stage F9: o stack NVIDIA re-afirmado (--needed — dkms/utils/lib32)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'nvidia-open-dkms nvidia-utils lib32-nvidia-utils'

# (g) O BUMP DA DOSE (E41: o pkgrel sobe NO MESMO commit)
file_has "build v179.0: o pkgrel da dose acompanha a frente (178.0→179.0 — a lei E41 no mesmo commit)" ".ci/build.sh" 'pkgrel=186.0'

# (h) A DOCUMENTAÇÃO DA FRENTE
file_has "forma F9: o FORMA-FINAL.md consolida a frente 9" "docs/FORMA-FINAL.md" 'F9 (1.0-128)'
file_exists "forma F9: o release 1.0-128.md registra a dose" "docs/releases/1.0-128.md"

# ══ F10 (1.0-129 · Frente 10) — O CHAVEIRO PERSISTENTE, A SESSÃO VIVA, ══
# ══ O SDDM WAYLAND PURO, A DOCK SEM DUPLICATA, O MPRIS2 SINCRONIZADO E ══
# ══ O MENU DO SONO SEM SCROLL & A HIGIENE DE PACOTES/CÓDIGO              ══

# (a) O CHAVEIRO PACMAN EM DISCO + A VALIDAÇÃO REAL DE CHAVES
file_has "keyring F10: o craft-fix-keys conta as chaves REAIS do anel (gpg --list-keys --with-colons · '^pub:')" "$AIROOTFS/usr/local/bin/craft-fix-keys" "--list-keys --with-colons"
file_has "keyring F10: o juízo é ≥ 5 chaves públicas + a CachyOS no anel (_anel_saudavel — a porta dos testes)" "$AIROOTFS/usr/local/bin/craft-fix-keys" '_anel_saudavel'
file_has "keyring F10: a chave CachyOS nomeada no juízo" "$AIROOTFS/usr/local/bin/craft-fix-keys" '882DCFE48E2051D48E2562ABF3B607488DB35A47'
file_has "keyring F10: init + populate sempre que falta chave (a ordem da spec)" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'pacman-key --init'
file_hasnt "keyring F10: o limiar cego de 1024 bytes NÃO volta (o trustdb de 1200 B passava por povoado)" "$AIROOTFS/usr/local/bin/craft-fix-keys" '-lt 1024'
file_hasnt "keyring F10: o fast-path de bytes do F8 não volta" "$AIROOTFS/usr/local/bin/craft-fix-keys" '_kb_f8_tam'
file_has "keyring F10: o diagnóstico do tmpfs nomeia o réu no papel" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'findmnt -n -o FSTYPE --target'
file_has "keyring F10: o post-upgrade desmonta o tmpfs sobre /etc/pacman.d/gnupg" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'umount "$_gpg_dir"'
file_has "keyring F10: o conteúdo vivo do tmpfs volta ao diretório REAL do disco" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'cp -a "$_gpg_tmp"/. "$_gpg_dir"/'
file_has "keyring F10: a unit do archiso é MASCARADA no rig (/dev/null no caminho canônico)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'ln -sf /dev/null "$_gpg_unit"'
file_has "keyring F10: a linha tmpfs do fstab é comentada com backup" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'fstab.bak-elite-f10'
file_has "keyring F10: a cura do tmpfs é só no rig INSTALADO (o live precisa do tmpfs)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '[ ! -e /run/archiso ]'
file_has "stage F10: a unit etc-pacman.d-gnupg.mount é mascarada NO ALVO (o primeiro boot não remonta o tmpfs)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'etc-pacman.d-gnupg.mount pacman-init.service'

# (b) A SESSÃO VIVA DO UPGRADE (§12)
file_has "bars F10: a identidade da sessão é colhida do /proc do daemon VIVO antes do SIGTERM" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/proc/$_opid/environ'
file_has "bars F10: o XDG_SESSION_ID viaja com o renascimento" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'XDG_SESSION_ID=$_sid'
file_has "bars F10: a espera ativa pelo velho sobe para 15s (150 passos de 100ms)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'while [ "$_daemonespera" -lt 150 ]'
file_has "bars F10: o teimoso que não solta em 15s recebe SIGKILL (o flock morre com o processo)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'pkill -KILL -u "$_uid" -x elite-daemon'
file_has "bars F10: o WAYLAND_DISPLAY é PROVADO no /proc do daemon novo" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'provado no /proc/$_npid/environ'
file_has "bars F10: o handshake espera 15s (cobre os 10s do espera_wayland do daemon)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'while [ "$_hs" -lt 150 ]'
file_hasnt "bars F10: o handshake de 5s de era não volta" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'SEM handshake no bus.sock em 5s'

# (c) O GREETER EM WAYLAND PURO (zero Xorg no boot)
file_has "greeter F10: o post-upgrade entrega o 10-elite-wayland.conf por cmp" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/etc/sddm.conf.d/10-elite-wayland.conf'
file_has "greeter F10: o legado elite_wayland.conf SAI do chão (um dono por chave)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'rm -f /etc/sddm.conf.d/elite_wayland.conf'
file_has "greeter F10: o DisplayServer= de OUTRO drop-in é expurgado com backup" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'DisplayServer='
file_has "stage F10: o install-stage entrega o drop-in no alvo SÓ com o labwc" "$AIROOTFS/usr/local/bin/elite-install-stage" '${ROOT}/etc/sddm.conf.d/10-elite-wayland.conf'
file_has "build F10: o mestre 10-elite-wayland.conf viaja no pacote" ".ci/build.sh" '/usr/local/share/elite/sddm/10-elite-wayland.conf'

# (d) A DOCK SEM ÍCONES DUPLICADOS
file_has "dock F10: o juízo canônico app_id↔desktop-id (a porta dos testes — firefox / firefox.desktop / org.mozilla.firefox)" "crates/craft-dock-rs/src/sock.rs" 'pub fn raw_duplica_pin'
file_has "dock F10: a cobertura dos pins é de TODAS as mesas (a janela em outra mesa não vira raw)" "crates/craft-dock-rs/src/ui.rs" 'A COBERTURA É DE TODAS AS MESAS'
file_has "dock F10: o cinto canônico veste no passo dos raw" "crates/craft-dock-rs/src/ui.rs" 'sock::raw_duplica_pin(&w.app_id, &pin_ids)'
file_hasnt "dock F10: o windows_of_state filtrado pela mesa não volta na cobertura dos raw" "crates/craft-dock-rs/src/ui.rs" 'covered.extend(windows_of_state(&s, &row.act, false))'

# (e) O MPRIS2 SINCRONIZADO
file_has "mpris F10: o fantasma do playerctl é ignorado POR NOME (a porta dos testes)" "crates/elite-daemon/src/mpris.rs" 'pub fn eh_fantasma'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F10: o PropertiesChanged do fantasma morre na porta" [crates/elite-daemon/src/mpris.rs: if eh_fantasma(&player) {]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F10: o Seeked do fantasma nunca corrige o relógio" [crates/elite-daemon/src/mpris.rs: o fantasma do playerctl nunca corrige o relógio]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F10: a revisão do LKG a cada 1.5s apenas enquanto o congelamento vive" [crates/elite-daemon/src/mpris.rs: pub const LKG_REVISAO_MS: u64 = 1_500]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F10: o juízo puro do destravamento (Playing OU Position avançou — a porta dos testes)" [crates/elite-daemon/src/mpris.rs: pub fn destrava_lkg]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F10: a vigia do LKG lê o PlaybackStatus e a Position REAIS pelo D-Bus" [crates/elite-daemon/src/mpris.rs: fn lkg_vigia]
file_has "mpris F10: o PlaybackStatus real pelo Properties.Get" "crates/elite-daemon/src/mpris.rs" '"PlaybackStatus"'
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F10: o LKG destravado publica com a Position real (o publica limpa o congelamento)" [crates/elite-daemon/src/mpris.rs: o card destravou com a Position real do D-Bus]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F10: a carência que PRESERVA o card no Previous da faixa 1 (a porta dos testes)" [crates/elite-daemon/src/mpris.rs: pub fn preserva_na_transicao]
# F25 (1.0-145) — O CONTRATO DE ERA MORREU COM A REESCRITA DO mpris.rs (o contrato vivo está no bloco F25 do fim do arquivo): "mpris F10: o None transitório dentro da janela não derruba o card" [crates/elite-daemon/src/mpris.rs: if preserva_na_transicao(desde, atual.as_ref())]
file_has "mpris F10: a ativação D-Bus do playerctld NEUTRALIZADA no post-upgrade" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'Exec=/usr/bin/false'
file_has "stage F10: a ativação D-Bus do playerctld neutralizada NO ALVO" "$AIROOTFS/usr/local/bin/elite-install-stage" 'Exec=/usr/bin/false'
# F16.2 — o override GÊMEO de /usr/local/share/dbus-1/services APOSENTOU
# (uma porta, uma fechadura: o escudo no .service do playerctl é o único
# dono; o fóssil dos rigs é coletado pelo post-upgrade — o contrato da
# coleta vive no bloco F16.2 acima)
file_hasnt "dbus F16.2: o MOLDE não instala mais o override gêmeo (a swcmask só veste a mask do swaync)" ".ci/build.sh" 'playerctld.service" "${pkgdir}/usr/local/share/dbus-1/services/org.mpris.MediaPlayer2.playerctld.service"'

# (f) O MENU DO SONO SEM ROLAGEM + O BLOQUEIO FIXO EM 5 MIN
file_hasnt "idle v174: o script não lê nem arma OFF_MIN" "$AIROOTFS/usr/local/bin/craft-idle" 'le_degrau OFF_MIN'
file_hasnt "idle v174: o cartão não oferece presets DPMS" "crates/craft-portal-chooser/src/main.rs" 'DEGRAUS_TELA'
file_has "idle v170.4: os presets do BLOQUEIO idem (1/5/10/15/30/∞)" "crates/craft-portal-chooser/src/main.rs" 'pub const DEGRAUS_BLOQUEIO: &[u32] = &[1, 5, 10, 15, 30, 0];'
file_has "idle v170.4: os presets do SUSPENDER idem (10/20/30/60/∞ — a diretriz do dono)" "crates/craft-portal-chooser/src/main.rs" 'pub const DEGRAUS_SUSPENDER: &[u32] = &[10, 20, 30, 60, 0];'
file_has "idle v169: o rótulo das horas humanas (60 = 1 hora, 120 = 2 horas)" "$AIROOTFS/usr/local/bin/craft-idle" '120) printf'
file_has "idle v169: o ciclo dos presets do sono segue de pé (15 → 20 → 30 → 45 → 1h → Nunca)" "$AIROOTFS/usr/local/bin/craft-idle" '45) _novo=60 ;;'
file_has "idle v174: o OFF_MIN de configurações antigas é ignorado pelo parser" "crates/elite-daemon/src/idle.rs" 'fn off_min_legado_e_ignorado()'
file_has "idle v174: o desativar zera os dois tempos ativos" "$AIROOTFS/usr/local/bin/craft-idle" 'escreve 0 0'
file_has "pick F10→F35: a lista curta do wrapper segue a contagem (zero vazio no card do sono — o --lines do seletor)" "$AIROOTFS/usr/local/bin/craft-pick" '_ck_linhas="${#ITENS[@]}"'
file_has "trava v174: a fábrica tem só bloqueio e suspensão" "elite/airootfs/etc/skel/.config/elite/idle.conf" 'SUSPEND_MIN=20'
file_hasnt "trava v174: OFF_MIN não é fornecido pela configuração nova" "elite/airootfs/etc/skel/.config/elite/idle.conf" 'OFF_MIN='

# (h) O ENXUGAMENTO DE PACOTES (GParted único · a loja é o gestor único v156)
file_line_absent "pkg F10: o gnome-disk-utility SAI da packages.add" "$PKG" 'gnome-disk-utility'
file_has "hook F10→v161: a whitelist ceifa os MÓDULOS de era do octopi (o BASE voltou a ser cidadão — o cachecleaner coberto pelo craft-clean, notifier/repoeditor da era monolítica)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'octopi-cachecleaner octopi-notifier octopi-repoeditor'
file_has "hook F29→v161: os ADOTADOS de agora (o gufw/ufw SAÍRAM da trava — saíram da dose; v161: o polvo base e a pilha da Loja entram — cidadãos de packages.add JAMAIS são alvo)" "$AIROOTFS/usr/local/bin/elite-post-transaction" '_deb_adotados="firefox iwgtk resources gparted octopi paru xclip flatpak cachyos-packageinstaller"'
file_hasnt "hook F29: o gufw NÃO volta à trava dos adotados (saiu da dose — o debloat é quem veda a volta)" "$AIROOTFS/usr/local/bin/elite-post-transaction" '_deb_adotados="firefox iwgtk gufw ufw gnome-disk-utility resources"' 
file_has "dose F10: o Warehouse é DESINSTALADO dos rigs (a loja é o gestor único da v156)" "$AIROOTFS/usr/local/bin/elite-dose" 'flatpak uninstall --system --noninteractive io.github.flattool.Warehouse'
file_hasnt "dose F10: o Warehouse não volta à lista de lojas adotadas" "$AIROOTFS/usr/local/bin/elite-dose" '"Warehouse:io.github.flattool.Warehouse"'
file_hasnt "dose v158: o Bazaar NÃO volta à lista de lojas INSTALADAS (aposentado na v156 — a Loja cobre o mundo Flatpak)" "$AIROOTFS/usr/local/bin/elite-dose" 'install --system --noninteractive --or-update flathub io.github.kolunmi.Bazaar'
file_hasnt "iso F10: o Warehouse não volta ao ecossistema Flatpak de fábrica" "elite/fragments/elite-customize.sh" 'io.github.flattool.Warehouse'
file_has "dump F10→F11→F16.1→F29→v156: os residuais esperados são 28 (o par xorg saiu — depends= do sddm; F29: o xarchiver E o inotify-tools saíram, o trio gufw/ufw/file-roller entrou — a fonte única do worker; v156: o xcur2png e o vulkan-tools saíram no mesmo gesto das TRÊS casas)" "crates/craft-dump-rs/src/lib.rs" 'pub const RESIDUAIS_ESPERADOS: [&str; 28]'
file_has "remove F10: o gnome-disk-utility comentado no packages.x86_64 upstream" "elite/packages.remove" 'gnome-disk-utility'
file_has "remove v161: o octopi-cachecleaner segue aposentado (o pacman -Sc do craft-clean cobre a limpeza)" "elite/packages.remove" 'octopi-cachecleaner'
file_line_absent "remove v161: o octopi BASE não é mais removido (a ordem da dose: o polvo volta ENXUTO — só os módulos de era seguem fora)" "elite/packages.remove" '^octopi$'
file_line_absent "remove v161: o xclip NÃO é mais ceifado (a ponte de clipboard da v161 precisa dele)" "elite/packages.remove" '^xclip$'
file_has "add v156→v161: a Loja de Aplicativos é o gerenciador oficial (repo + AUR + Flatpak + AppImage numa interface só)" "elite/packages.add" 'cachyos-packageinstaller'
file_line_exact "add v161: o octopi VOLTA ENXUTO (a GUI de curadoria ao lado da Loja — instalador é a Loja, transação é o polvo)" "$PKG" 'octopi'
file_has "dose v161: a adoção ancora a PILHA da Loja nos rigs vivos (o paru substitui o yay — UM único ajudante AUR)" "$AIROOTFS/usr/local/bin/elite-dose" 'cachyos-packageinstaller paru cachyos-rate-mirrors flatpak octopi xclip swayosd'
file_has "help v170.4: o craft-help fala do CARTÃO NATIVO da energia (o popover com o Manter acordado e o rodapé de gestos)" "crates/craft-tools/src/lib.rs" "CARTÃO NATIVO da energia"

# (i) O BUMP DA DOSE (E41: o pkgrel sobe NO MESMO commit)
file_has "build v179.0: o pkgrel da dose acompanha a frente (178.0→179.0 — a lei E41 no mesmo commit)" ".ci/build.sh" 'pkgrel=186.0'

# (j) A DOCUMENTAÇÃO DA FRENTE
file_has "forma F10: o FORMA-FINAL.md consolida a frente 10" "docs/FORMA-FINAL.md" 'F10 (1.0-129)'
file_exists "forma F10: o release 1.0-129.md registra a dose" "docs/releases/1.0-129.md"

# ══ F11 (1.0-130 · Frente 11) — A DOCK POR MESA, A AUDITORIA DE ══
# ══ PACOTES, A HIGIENE DO LANÇADOR E O CRAFT-DUMP DE TEXTO PURO      ══

# (a) A PRESENÇA NA MESA ATIVA PELO PROTOCOLO, POR toplevel_id
file_has "core F11: o WindowInfo carrega on_current_workspace (serde default — o fio tolerante)" "crates/elite-core/src/lib.rs" 'pub on_current_workspace: Option<bool>'
file_has "daemon F11: o output_enter deSTE toplevel_id é a única fonte que ACENDE" "crates/elite-daemon/src/wayland.rs" 'E::OutputEnter { output } => {'
file_has "daemon F11: o output_leave deSTE toplevel_id é a única fonte que APAGA" "crates/elite-daemon/src/wayland.rs" 'E::OutputLeave { output } => {'
file_hasnt "daemon F11: o output_enter/output_leave mudo de era não volta" "crates/elite-daemon/src/wayland.rs" 'E::OutputEnter { .. } | E::OutputLeave { .. } => {}'
file_has "daemon F11: o done da JANELA é o marco de fala do protocolo" "crates/elite-daemon/src/wayland.rs" 'workspace::falou(*id);'
file_has "daemon F11: o snapshot publica a presença por id" "crates/elite-daemon/src/wayland.rs" 'on_current_workspace: crate::workspace::presenca(*id),'
file_has "daemon F11: o juízo puro da presença (a porta dos testes)" "crates/elite-daemon/src/workspace.rs" 'pub fn presenca_de'
file_has "daemon F11: as entradas por toplevel_id (nunca por app_id)" "crates/elite-daemon/src/workspace.rs" 'entradas: HashMap<u32, HashSet<u32>>'
file_has "daemon F11: a janela morta leva a presença junto" "crates/elite-daemon/src/workspace.rs" 'mesa.entradas.remove(&janela);'
file_hasnt "dock v165: a régua estrita da mesa MORREU (nenhum filtro de mesa esconde janela — a evidência do dump-unificado-v164 §2)" "crates/craft-dock-rs/src/sock.rs" 'pub fn mesa_da_janela'
file_hasnt "dock v165: o janela_da_mesa de v164 não volta (o conjunto do clique é TODAS as janelas do app)" "crates/craft-dock-rs/src/ui.rs" 'fn janela_da_mesa'
file_hasnt "dock v164: a presença heurística de era (presenca_na_mesa) não volta" "crates/craft-dock-rs/src/sock.rs" 'pub fn presenca_na_mesa'
file_has "dock v168: o campo de presença VOLTOU à WindowEntry da dock (a verdade do wlr-foreign-toplevel para o INDICADOR — o cliques seguem sem filtro)" "crates/craft-dock-rs/src/sock.rs" 'pub on_current_workspace: Option<bool>'
file_has "dock v173: a presença do compositor decide se a janela está na mesa ativa" "crates/craft-dock-rs/src/sock.rs" 'if w.on_current_workspace == Some(false)'
file_hasnt "dock v168: a tag desk NÃO volta como régua do indicador (a lição v164: a TAG mente — só a presença do protocolo acende)" "crates/craft-dock-rs/src/ui.rs" '.and_then(|w| w.desk) == Some(s.mesa)'
file_hasnt "dock F11: o janela_da_mesa de era (só o desk) não volta" "crates/craft-dock-rs/src/ui.rs" '.and_then(|w| w.desk)'
file_hasnt "dock v165: o lançamento de segunda instância no clique com janela viva MORREU (a régua da bancada: o esquerdo foca/restaura/alterna)" "crates/craft-dock-rs/src/ui.rs" 'nova instância NA mesa atual'
file_hasnt "dock v165: o item 'Focar janela em outra mesa' MORREU (o clique esquerdo já viaja o viewport — a régua da bancada)" "crates/craft-dock-rs/src/ui.rs" 'Focar janela em outra mesa'
file_has "dock v165: o Shift+clique é o gesto explícito de nova instância (o MESMO verbo do meio e do menu)" "crates/craft-dock-rs/src/ui.rs" 'ModifierType::SHIFT_MASK'
file_has "dock v165: o conjunto do clique é TODAS as janelas do app (windows_of_state sem filtro de mesa)" "crates/craft-dock-rs/src/ui.rs" 'sock::windows_of_key(&s.snap, cands, name, strict)'
file_has "dock v165: a queda do fio é ESTADO (o tick lê o vivo() e zera o congelado)" "crates/craft-dock-rs/src/ui.rs" 'cli.vivo()'
file_has "core v165: a bandeira vivo() do BusClient (a queda acende/feneca na thread leitora)" "crates/elite-core/src/bus.rs" 'pub fn vivo(&self) -> bool'
file_has "barra v165: o belt de 5s da vida do fio (mídia e bluetooth descem no daemon morto — o congelado nunca passa por vivo)" "crates/craft-bar-rs/src/ui.rs" 'entrega(Msg::Media(elite_core::MediaState::default()))'
file_has "dock v165: o indicador de app consulta as janelas abertas do app (sem filtro de mesa)" "crates/craft-dock-rs/src/ui.rs" 'let janelas = windows_of_state(s, &row.act, false);'
# ── v164 — O CINTO DO SendToDesktop + A TRAVA DA INSTÂNCIA ÚNICA ──────
file_has "core v164: o verbo WindowDesk viaja no fio do bus (o cinto do SendToDesktop — a tabela autoritativa ganha a voz do gesto)" "crates/elite-core/src/lib.rs" 'WindowDesk { to: String }'
file_has "daemon v164: o handler do WindowDesk veste a tabela + a corrente + a republicação (registra, NUNCA pede activate)" "crates/elite-daemon/src/nucleo.rs" 'BusReq::WindowDesk { to } => {'
file_has "daemon v164: o CLI do cinto (janela-desk — o rc.xml W-S-* chama ao lado do SendToDesktop follow)" "crates/elite-daemon/src/main.rs" 'Some("janela-desk") => {'
file_has "daemon v164: a TABELA AUTORITATIVA ganha o gesto (move_janela — a janela focada mora na mesa alvo)" "crates/elite-daemon/src/workspace.rs" 'pub fn move_janela'
file_hasnt "daemon v165: a varredura em repouso MORREU (a heurística que re-taggeava visíveis na corrente — o réu do dump-unificado-v164 §2)" "crates/elite-daemon/src/workspace.rs" 'pub fn sara_mesa'
file_hasnt "daemon v165: o quadro do bus NÃO varre a mesa antes de nascer (a tag é das vozes honestas)" "crates/elite-daemon/src/wayland.rs" 'crate::workspace::sara_mesa();'
file_has "daemon v164: a janela focada é a identificação canônica do cinto (focada)" "crates/elite-daemon/src/wayland.rs" 'pub fn focada()'
file_hasnt "daemon v165: o -auth do cmdline do Xwayland de v164 NÃO volta (a escada morreu com o xclip)" "crates/elite-daemon/src/clipboard.rs" 'fn auth_do_cmdline'
file_hasnt "daemon v165: a varredura do Xwayland vivo do uid NÃO volta" "crates/elite-daemon/src/clipboard.rs" 'fn xauth_do_xwayland'
file_has "dock v164: a trava exclusiva da instância única (dock-instance.lock — duas pílulas no reexec é o bug que ela mata)" "crates/craft-dock-rs/src/main.rs" 'pub fn dock_instance_lock_path'
file_has "dock v164: o juízo da instância anterior nunca encerra inocente (o comm do /proc é a prova)" "crates/craft-dock-rs/src/main.rs" 'pub fn juizo_instancia'
file_has "dock v164: o flock veste ANTES de qualquer GTK (a janela layer-shell só abre com a trava na mão)" "crates/craft-dock-rs/src/main.rs" 'instancia_unica();'
file_has "rc.xml v164: o W-S-1 veste o cinto janela-desk ao lado do SendToDesktop follow" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'command="elite-daemon janela-desk 1"'
file_has "rc.xml v164: o W-S-Left veste o cinto janela-desk (o gesto da janela viaja com a sessão)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'command="elite-daemon janela-desk left"'
file_hasnt "rc.xml v165: o Execute desk SAIU dos binds de troca (o GoToDesktop NATIVO é a escrita ÚNICA — o fim da corrida dupla do dump-unificado-v164 §2)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'command="elite-daemon desk '
file_has "upgrade v165: a migração que arranca o Execute desk dos rigs vivos (v165_mesa_protocolo)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v165_mesa_protocolo() {'
file_has "upgrade v165: a porta do juiz da CI (juiz-v165mesa)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'juiz-v165mesa'
file_has "upgrade v165: o fóssil T6 de 1.0-110 MORREU (a inserção do cinto desk que o v165 arranca)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'O FÓSSIL DA INSERÇÃO MORREU'
file_has "upgrade v165: o F29 fica CEGO A COMENTÁRIO (o juiz tira os comentários antes de casar o MoveTo center)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '_f29_fossil_vivo'
file_has "heal v165: a cirurgia colapsa o if de corpo vazio (a sintaxe quebrada de era que reprovava a prova em toda dose)" "elite/airootfs/usr/local/bin/elite-heal-sessao" 'que ficou de CORPO VAZIO'
file_has "heal v165: a cirurgia veste a GRAMÁTICA v5 (o userd é o lançamento ativo)" "elite/airootfs/usr/local/bin/elite-heal-sessao" 'systemctl --user start elite-daemon.service'
file_has "build v165: o AUTOSTART-MESTRE é ARQUIVO DO PACOTE (o install que faltava — o heal dos rigs vivos reconstrói dele)" ".ci/build.sh" 'MOLDE[auto_install]'
file_has "build v165: o marcador do autostart viaja no package() do molde" ".ci/build.sh" '@rc_install@@auto_install@'
file_has "upgrade v164: a migração do cinto nos rigs de era (v164_janela_mesa — o awk casa o bind W-S-*)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v164_janela_mesa() {'
file_has "upgrade v164: a porta do juiz da CI (juiz-v164mesa)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'juiz-v164mesa'
file_hasnt "dock v165: o janelas_fora_da_mesa de v164 MORREU (o clique esquerdo já foca a janela de qualquer mesa — a régua da bancada)" "crates/craft-dock-rs/src/ui.rs" 'fn janelas_fora_da_mesa'
file_has "dock v164: o WindowEntry carrega a mesa da TABELA AUTORITATIVA (o campo desk do fio do bus)" "crates/craft-dock-rs/src/sock.rs" 'pub desk: Option<u32>'

# (b) A AUDITORIA DE PACOTES + A VARREDURA DE ÓRFÃOS
file_has "hook F11: o worker varre os órfãos (pacman -Qdtq → -Rns)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'pacman -Qdtq'
file_has "hook F11: o portão dos órfãos acorda o worker" "$AIROOTFS/usr/local/bin/elite-post-transaction" '_orf_falta=1'
file_has "hook F11→F16.1→F16.2→v156: os diagnósticos sem chamador seguem na whitelist (o par xorg/xf86 SAIU — depends= dura do sddm 0.21; v156: o xcur2png e o vulkan-tools SAÍRAM — os rc=1 repetidos das transações morrem com a remoção combinada recusada inteira)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'downgrade jasper pv tcpdump mesa-utils'
file_has "hook F16.1: o FALLBACK 1-a-1 do worker (a recusa combinada não congela mais os DEZ alvos no chão)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'REMOVIDO no fallback 1-a-1'
file_has "stage F11: o install-stage varre os órfãos do ALVO (zero resíduo no primeiro boot)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'pacman -Qdtq'
for _f11_pk in downgrade jasper pv tcpdump mesa-utils; do
    file_line_exact "remove F11: $_f11_pk comentado no packages.x86_64 upstream" "elite/packages.remove" "$_f11_pk"
done
file_hasnt "hook v156: o xcur2png SAIU da whitelist do worker (a assinatura de era não volta)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'xcur2png jasper pv'
file_hasnt "residuais v156: o espelho do craft-dump perde o xcur2png (a fonte única é a lei — a lista daqui é a MESMA do worker)" "crates/craft-dump-rs/src/lib.rs" '"xcur2png"'
file_hasnt "residuais v156: o espelho do craft-dump perde o vulkan-tools (o mesmo gesto do worker)" "crates/craft-dump-rs/src/lib.rs" '"vulkan-tools"'
file_line_absent "remove v156: o xcur2png NÃO volta ao packages.remove (saiu do debloat inteiro)" "elite/packages.remove" 'xcur2png'
file_line_absent "remove v156: o vulkan-tools NÃO volta ao packages.remove (saiu do debloat inteiro)" "elite/packages.remove" 'vulkan-tools'
unset _f11_pk
file_has "dump F11→F16.1: os residuais espelham a whitelist VIVA (sem o par xorg — o dump-135 provou o sddm segurando os dois)" "crates/craft-dump-rs/src/lib.rs" '"downgrade",'
file_hasnt "dump F16.1: o xorg-server NÃO é fóssil esperado (depends= dura do sddm — a rede de segurança do greeter)" "crates/craft-dump-rs/src/lib.rs" '"xorg-server",'
file_hasnt "dump F16.1: o xf86-input-libinput idem (dependência do xorg-server vivo)" "crates/craft-dump-rs/src/lib.rs" '"xf86-input-libinput",'

# (c) A HIGIENE DO LANÇADOR
# F29 — o org.gnome.FileRoller.desktop SAIU do bando (o pacote saiu da
# dose — o debloat despeja o resto nos rigs de era; sem pacote vivo não
# há lançador para ocultar)
# v156 — o octopi-cachecleaner.desktop SAIU JUNTO (o octopi INTEIRO sai
# pela whitelist do debloat; sem pacote vivo não há lançador a ocultar)
# v174 — O ÚLTIMO LANÇADOR da era do laço (o blueman-adapters.desktop
#       sozinho no `for` era o SC2043 do gate: laço de item único é
#       contrato direto, sem vestir a roupa de coleção)
file_has "lançador F11: o override NoDisplay de blueman-adapters.desktop viaja no pacote" "$AIROOTFS/usr/local/share/applications/blueman-adapters.desktop" 'NoDisplay=true'
file_has "hook F11: o hook re-veste o override de blueman-adapters.desktop nos rigs" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'blueman-adapters.desktop'
[ ! -e "$AIROOTFS/usr/local/share/applications/octopi-cachecleaner.desktop" ] && t_ok "lançador v156: o octopi-cachecleaner.desktop MORREU no pacote (o octopi inteiro saiu da casa)" || t_fail "lançador v156: o octopi-cachecleaner.desktop morreu no pacote" "o lançador do polvo fóssil ainda viaja"
[ ! -e "$AIROOTFS/usr/local/share/applications/octopi-notifier.desktop" ] && t_ok "lançador v156: o octopi-notifier.desktop MORREU no pacote" || t_fail "lançador v156: o octopi-notifier.desktop morreu no pacote" "o lançador fóssil ainda viaja"
[ ! -e "$AIROOTFS/usr/local/share/applications/octopi-repoeditor.desktop" ] && t_ok "lançador v156: o octopi-repoeditor.desktop MORREU no pacote" || t_fail "lançador v156: o octopi-repoeditor.desktop morreu no pacote" "o lançador fóssil ainda viaja"
file_hasnt "lançador F11: o gparted.desktop da casa segue VISÍVEL (sem NoDisplay)" "$AIROOTFS/usr/local/share/applications/gparted.desktop" 'NoDisplay=true'
file_has "lançador F11: o gparted.desktop roteia pelo craft-root-gui (o wrapper do elite-gparted)" "$AIROOTFS/usr/local/share/applications/gparted.desktop" 'Exec=/usr/local/bin/craft-root-gui gparted %f'

# (d) O CRAFT-DUMP DE TEXTO PURO
file_has "dump F11: o bloqueio estrito de binários/locks (a porta dos testes)" "crates/craft-dump-rs/src/lib.rs" 'pub fn arquivo_de_papel'
file_has "dump F11: a validação de texto antes de despejar (NUL, magic de imagem, chuva de controles)" "crates/craft-dump-rs/src/lib.rs" 'pub fn texto_valido'
file_has "dump F11: a janela recente de 120 linhas por .log" "crates/craft-dump-rs/src/lib.rs" 'pub const JANELA_LOG: usize = 120;'
file_has "dump F11: o --full valida o texto antes do say" "crates/craft-dump-rs/src/main.rs" 'craft_dump_rs::texto_valido(&bytes)'
file_has "dump F11: o --full veste a janela de 120 nos .log" "crates/craft-dump-rs/src/main.rs" 'craft_dump_rs::ultimas_linhas(&txt, craft_dump_rs::JANELA_LOG)'
file_hasnt "dump F11: o LOGS COMPLETOS sem truncamento de era não volta" "crates/craft-dump-rs/src/main.rs" 'LOGS COMPLETOS (~/.cache/elite — sem truncamento)'
file_has "dump F11: o inventário leve — pacman -Qqe" "crates/craft-dump-rs/src/main.rs" '"-Qqe"'
file_has "dump F11: o inventário leve — pacman -Qdtq" "crates/craft-dump-rs/src/main.rs" '"-Qdtq"'
file_has "dump F11: o inventário leve — flatpak list --app" "crates/craft-dump-rs/src/main.rs" '"flatpak", "list", "--app"'

# (e) O BUMP DA DOSE (E41: o pkgrel sobe NO MESMO commit) — os contratos
#     do build F11 acima (pkgrel=130, banner e VERSION 1.0-130)

# (f) A DOCUMENTAÇÃO DA FRENTE
file_has "forma F11: o FORMA-FINAL.md consolida a frente 11" "docs/FORMA-FINAL.md" 'F11 (1.0-130)'
file_exists "forma F11: o release 1.0-130.md registra a dose" "docs/releases/1.0-130.md"

# ══ F12 (1.0-131 · Frente 12) — A CONSOLIDAÇÃO E A LIMPEZA            ══

# (a) elite-tune --status sem fósseis
file_hasnt "status F12: o btop NÃO volta nas verificações manuais (saiu na F7)" "$AIROOTFS/usr/local/bin/elite-tune" 'Verificações manuais: btop'
file_has "status F12: as verificações manuais nomeiam o resources (o retrato de sistema da casa)" "$AIROOTFS/usr/local/bin/elite-tune" 'Verificações manuais: resources'
file_has "status F12: UMA linha por serviço (a saída do is-active capturada — o eco de era morreu)" "$AIROOTFS/usr/local/bin/elite-tune" '_st="$(systemctl is-active "$s.service" 2>/dev/null || true)"'
file_hasnt "status F12: o eco inativo duplicador de era (is-active || echo inactive) não volta" "$AIROOTFS/usr/local/bin/elite-tune" '|| echo inactive)"'
file_hasnt "status F12: o cut -c1-70 que truncava a última dose não volta no COMANDO da dose" "$AIROOTFS/usr/local/bin/elite-tune" "| cut -c1-70)"
# (b) net-mode com a quebra de linha
file_has "bar F12: o net-mode gravado COM a quebra de linha no fim" "crates/craft-bar-rs/src/ui.rs" 'format!("{}\n", net_mode_texto(modo))'
# (c) o piso da voz no fallback zerado
file_has "audio F12: o juízo puro do fallback zerado (a porta dos testes)" "crates/elite-daemon/src/audio.rs" 'pub fn julga_piso_fallback'
file_has "audio F12: o default da última rodada (a prova da troca de dono)" "crates/elite-daemon/src/audio.rs" 'static DFLT_ANTES'
file_has "audio F12: o mudo sai junto do piso" "crates/elite-daemon/src/audio.rs" '"set-sink-mute", sink, "0"'
file_has "audio F12: o piso só na troca de dono (a mão do dono no zero é a lei)" "crates/elite-daemon/src/audio.rs" 'dflt_antes == Some(dflt)'
# (d) o ícone do Qt6 alinhado ao GTK
file_has "qt6ct F13: a COESÃO VISUAL TOTAL — o Papirus-Dark no Qt6 (o MESMO dos settings.ini GTK e do §10 da libadwaita)" "$AIROOTFS/usr/local/share/elite/qt6ct/qt6ct.conf" 'icon_theme=Papirus-Dark'
file_hasnt "qt6ct F13: o Adwaita da F12 não volta ao mestre" "$AIROOTFS/usr/local/share/elite/qt6ct/qt6ct.conf" 'icon_theme=Adwaita'
file_has "post F12: o fóssil Papirus-Dark dos homes RENOVA com backup (só quando o arquivo só difere por essa linha)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'bak-elite-f12'
file_has "qt6ct F13: o post-upgrade renova o fóssil de ícone (Adwaita da F12 e Papirus de era — só quando só difere por essa linha)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'icon_theme=(Adwaita|Papirus-Dark)'
file_has "gtk F13: o post-upgrade renova o fóssil do settings.ini GTK (a mesma régua do qt6ct)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'gtk-icon-theme-name=(Adwaita|Papirus-Dark)'
file_has "qt6ct F13: os fósseis da F12/GTK3/GTK4 entraram na rede do craft-rice" "$AIROOTFS/usr/local/bin/craft-rice" 'F13 devolve o Papirus-Dark'
# (e) a limpeza dos fósseis
file_has "post F12: o comentário órfão do swaync sai do autostart (backup ao lado)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'o comentário órfão do swaync saiu'
file_has "post F12: o [Autologin] do live sai do kde_settings.conf do rig (liveuser ausente)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'User=liveuser) SAIU do kde_settings.conf'
file_has "post F12: o brave-flags.conf é fóssil nos rigs" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'fóssil F12: brave-flags.conf REMOVIDO'
file_has "hook F12: o brave-flags.conf sai do pacote e dos homes" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'brave-flags F12: o fóssil do pacote REMOVIDO'
file_hasnt "hook F12: a sincronização do brave-flags de era não volta" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'brave-flags: conf da casa sincronizado'
file_absent "árvore F12: o brave-flags.conf do skel MORREU (o Brave aposentou na E199)" "$AIROOTFS/etc/skel/.config/brave-flags.conf"
file_has "build F12: o PKGBUILD declara a SAÍDA do brave-flags.conf" ".ci/build.sh" 'F12 (1.0-131) — O CONFO DO NAVEGADOR NO PACOTE: o brave-flags.conf'
file_hasnt "build F12: o install do brave-flags.conf de era não volta ao molde" ".ci/build.sh" 'chromium-flags/brave-flags.conf" "${pkgdir}' 
file_hasnt "build F12: o cp do brave-flags.conf de era não volta" ".ci/build.sh" 'chromium-flags/brave-flags.conf"'
file_has "sddm F12: o cabeçalho do theme.conf fala o greeter Wayland/labwc" "$AIROOTFS/usr/share/sddm/themes/archcraft/theme.conf" 'greeter em WAYLAND pelo labwc'
# (f) o rc.xml fiel às tags ativas + o fóssil na rede do craft-rice
file_hasnt "rc.xml F12: o comentário de era sobre a chave decoration do core não volta" "$SKEL_LABWC/rc.xml" 'chave `decoration` do core'
file_hasnt "rc.xml F12: o comentário de era sobre a windowRule universal não volta" "$SKEL_LABWC/rc.xml" 'serverDecoration=yes'
file_has "rice F12: o fóssil 1.0-130 entra na rede (o rc.xml comentado de era renova pelo fiel)" "$AIROOTFS/usr/local/bin/craft-rice" 'F12: os comentários de era'
# (g) o craft-dump com a seção que o dump-130 cortou
file_has "dump F12: a seção GRUB, BOOT E KERNEL no --full (a lacuna do dump-130)" "crates/craft-dump-rs/src/main.rs" '8b. GRUB, BOOT E KERNEL'
file_has "dump F12: o grub.cfg root-only é NOMEADO (nunca um erro calado)" "crates/craft-dump-rs/src/main.rs" 'ROOT-ONLY — Permissão negada'
# (h) o SCRIPTS.md fiel à 1.0-131
file_has "docs F12: o SCRIPTS.md indexa o elite-daemon" "docs/SCRIPTS.md" '| `elite-daemon` |'
file_has "docs F12: o SCRIPTS.md indexa o craft-root-gui (Discos → gparted)" "docs/SCRIPTS.md" '| `craft-root-gui` |'
file_has "docs F12: o SCRIPTS.md indexa o craft-suspend" "docs/SCRIPTS.md" '| `craft-suspend` |'
file_has "docs F12: o SCRIPTS.md indexa o elite-abre-rede" "docs/SCRIPTS.md" '| `elite-abre-rede` |'
file_has "docs F12: o SCRIPTS.md indexa o elite-heal-sessao" "docs/SCRIPTS.md" '| `elite-heal-sessao` |'
file_has "docs F12: o SCRIPTS.md indexa o craft-pick" "docs/SCRIPTS.md" '| `craft-pick` |'
file_hasnt "docs F12: a linha do craft-bars (supervisor aposentado) não volta ao índice" "docs/SCRIPTS.md" '| `craft-bars` | supervisor da sessão'
file_hasnt "docs F12: o craft-connect nmcli não volta" "docs/SCRIPTS.md" 'CONTROLA O NetworkManager'
file_hasnt "docs F12: a dependência PyGObject da dock de era não volta" "docs/SCRIPTS.md" 'Depende de:** python3 + PyGObject'
file_has "docs F12→F16.2: o craft-audio está APOSENTADO e o C-A-m é o pwvucontrol" "docs/SCRIPTS.md" 'pwvucontrol` (atalho `C-A-m`'
file_has "docs F12→v161: o combo de print do 75% em minúsculas (W-S-p região — o W-p virou a projeção)" "docs/SCRIPTS.md" '`W-S-p` (região)'
file_hasnt "docs F12: o item inexistente 'Verificar atualizações' no menu não volta" "docs/SCRIPTS.md" "'Verificar atualizações' no menu"

# (i) A DOCUMENTAÇÃO DA FRENTE
file_has "forma F12: o FORMA-FINAL.md consolida a frente 12" "docs/FORMA-FINAL.md" 'F12 (1.0-131)'
file_exists "forma F12: o release 1.0-131.md registra a dose" "docs/releases/1.0-131.md"

# ══ F13 (1.0-132 · Frente 13) — A COESÃO VISUAL TOTAL E A LIMPEZA      ══

# (a) O PAPIRUS-DARK EM TODA A PILHA
for _f13_p in "$AIROOTFS/etc/skel/.config/gtk-3.0/settings.ini" "$AIROOTFS/etc/skel/.config/gtk-4.0/settings.ini" "$AIROOTFS/usr/local/share/elite/qt6ct/qt6ct.conf"; do
    file_has "coesão F13: Papirus-Dark em $_f13_p" "$_f13_p" 'Papirus-Dark'
    file_hasnt "coesão F13: nenhum Adwaita residual em $_f13_p" "$_f13_p" 'icon_theme=Adwaita'
done
unset _f13_p
file_has "coesão F13: o §10 do autostart veste o Papirus-Dark na libadwaita" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'icon-theme Papirus-Dark'
file_has "coesão F13: o greeter veste o Bibata do desktop (99-elite.conf — o cursor divergente morre)" "$AIROOTFS/etc/sddm.conf.d/99-elite.conf" 'CursorTheme=Bibata'
file_line_exact "packages.add: o papirus-icon-theme é a família de ícones da casa" "elite/packages.add" 'papirus-icon-theme'
file_has "build F13→F16→F29→v153: o papirus-icon-theme entra no depends do PKGBUILD (o tema nunca falta em NENHUM rig — e o cinto E75.1 do bounty + o par F16 do sbctl/gnome-keyring + o gamemode F29 do ouvidor seguem na mesma linha; F33: o gpu-screen-recorder veste a cauda; v156: o cliphist aposentou com o W-v)" ".ci/build.sh" 'papirus-icon-theme pacman-contrib wireplumber libpulse playerctl swayosd brightnessctl sbctl gamemode gnome-keyring inotify-tools rtkit wl-clipboard power-profiles-daemon)'
file_has "rice F13: os fósseis Adwaita/Papirus na rede do craft-rice (GTK3/GTK4/qt6ct renovam do mestre novo)" "$AIROOTFS/usr/local/bin/craft-rice" 'F13 devolve o Papirus-Dark'

# (b) A MIGRAÇÃO AUTOMÁTICA NOS RIGS (post-upgrade)
file_has "post F13: o qt6ct dos homes renova para Papirus-Dark (só quando só difere a linha do ícone)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'icon_theme=(Adwaita|Papirus-Dark)'
file_has "post F13: os settings.ini GTK dos homes renovam idem (backup .bak-elite-f13)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'gtk-icon-theme-name=(Adwaita|Papirus-Dark)'
file_hasnt "post F13: a migração reversa da F12 (Papirus→Adwaita) não volta" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'RENOVOU para Adwaita'

# (c) A AUDITORIA DE COERÊNCIA
file_has "gtk: o cursor Bibata no GTK3 (o MESMO do greeter e do XCURSOR_THEME)" "$AIROOTFS/etc/skel/.config/gtk-3.0/settings.ini" 'gtk-cursor-theme-name=Bibata'
file_has "gtk: o escuro por padrão (prefer-dark no GTK3)" "$AIROOTFS/etc/skel/.config/gtk-3.0/settings.ini" 'gtk-application-prefer-dark-theme=true'
file_has "gtk: o escuro por padrão (idem GTK4)" "$AIROOTFS/etc/skel/.config/gtk-4.0/settings.ini" 'gtk-application-prefer-dark-theme=true'
file_has "gtk: o layout À DIREITA no GTK3 (a lei E151)" "$AIROOTFS/etc/skel/.config/gtk-3.0/settings.ini" 'gtk-decoration-layout=:minimize,maximize,close'
file_has "greeter: o tema elite segue dono da chave Current" "$AIROOTFS/etc/sddm.conf.d/elite.conf" 'Current=elite'
file_has "greeter: o Wayland puro segue lei do 10-" "$AIROOTFS/etc/sddm.conf.d/10-elite-wayland.conf" 'DisplayServer=wayland'

# (d) A LIMPEZA PROFUNDA (dead code e fósseis de árvore)
file_absent "árvore F13: o BraveSoftware do skel MORREU (o Brave aposentou na E199 — nenhum skel de navegador morto)" "$AIROOTFS/etc/skel/.config/BraveSoftware/Brave-Browser/Local State"
file_has "status F13: a última dose com UM awk (o grep|tail|sed encadeado morreu)" "$AIROOTFS/usr/local/bin/elite-tune" "awk '/canal: |manual: |sistema: /"
file_has "autostart F13: o §10 grava SÓ quando diverge" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'grava SÓ quando diverge'

# (e) A DOCUMENTAÇÃO DA FRENTE
file_has "forma F13: o FORMA-FINAL.md consolida a frente 13" "docs/FORMA-FINAL.md" 'F13 (1.0-132)'
file_exists "forma F13: o release 1.0-132.md registra a dose" "docs/releases/1.0-132.md"

# ══ F14 (1.0-133 · Frente 14) — A INTEGRAÇÃO WAYLAND/PORTAIS/FIREFOX, ══
# ══ A ERGONOMIA NO LABWC, A MANUTENÇÃO SILENCIOSA E O RESUMO DA DOSE  ══

# (a) O ROTEAMENTO EXPLÍCITO DOS PORTAIS XDG (o FileChooser de Flatpaks e
#     navegador sem timeout de D-Bus; o Settings lendo o escuro da casa)
file_exists "portais F14: o labwc-portals.conf NASCE na árvore" "$AIROOTFS/usr/share/xdg-desktop-portal/labwc-portals.conf"
file_has "portais F14: o default=gtk;wlr (o GTK generalista + o wlr de tela)" "$AIROOTFS/usr/share/xdg-desktop-portal/labwc-portals.conf" 'default=gtk;wlr'
file_has "portais F14: o ScreenCast é do wlr EXPLICITAMENTE" "$AIROOTFS/usr/share/xdg-desktop-portal/labwc-portals.conf" 'org.freedesktop.impl.portal.ScreenCast=wlr'
file_has "portais F14: o Screenshot é do wlr EXPLICITAMENTE" "$AIROOTFS/usr/share/xdg-desktop-portal/labwc-portals.conf" 'org.freedesktop.impl.portal.Screenshot=wlr'
file_has "portais v186: o mestre do roteamento viaja em /usr/local/share/elite (P3 — sem posse no /usr/share do labwc)" ".ci/build.sh" 'files/usr/local/share/elite/xdg-desktop-portal/labwc-portals.conf'
file_hasnt "portais v186: o pacote não instala mais o labwc-portals.conf no /usr/share" ".ci/build.sh" 'files/usr/share/xdg-desktop-portal/labwc-portals.conf'
file_has "portais v186: o post-upgrade entrega em /etc/xdg-desktop-portal (precedência de portals.conf(5))" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/etc/xdg-desktop-portal/labwc-portals.conf'

# (b) O CURSOR ÚNICO — XWayland, Flatpaks, skel e o GREETER NO VALOR REAL
#     (a F13 mudou SÓ o comentário do 99-elite.conf: o contrato de era
#     casou no cabeçalho e o chão ficou Adwaita — o file_line_exact é o
#     juiz agora, o tropeço não se repete)
file_has "cursor F14: o default do sistema herda o Bibata" "$AIROOTFS/usr/share/icons/default/index.theme" 'Inherits=Bibata'
file_has "cursor F14: o skel herda o Bibata (o piso por usuário)" "$AIROOTFS/etc/skel/.icons/default/index.theme" 'Inherits=Bibata'
file_has "cursor F14: o mestre por usuário viaja no pacote (a escada E201)" ".ci/build.sh" 'share/elite/icons/default/index.theme'
file_hasnt "cursor v186: o pacote não disputa o /usr/share/icons/default do default-cursors (P3)" ".ci/build.sh" 'files/usr/share/icons/default/index.theme'
file_has "cursor v186: o post-upgrade entrega o index.theme do sistema a partir do mestre" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "install -Dm644 \"\$_v186_cm\" \"\$_v186_cd\""
file_line_exact "cursor F14: o greeter veste o Bibata NO VALOR (a chave real do 99-elite.conf)" "$AIROOTFS/etc/sddm.conf.d/99-elite.conf" 'CursorTheme=Bibata'
file_hasnt "cursor F14: nenhum CursorTheme=Adwaita residual no chão" "$AIROOTFS/etc/sddm.conf.d/99-elite.conf" 'CursorTheme=Adwaita'
file_has "cursor F14: o XCURSOR_THEME do environment segue Bibata (a mesma casa)" "$AIROOTFS/etc/skel/.config/labwc/environment" 'XCURSOR_THEME=Bibata'

# (c) O FIREFOX NATIVO (o navegador padrão desde a E199 F1)
file_has "firefox F14: a política XDG do file-picker nasce na ISO" "$AIROOTFS/etc/firefox/policies/policies.json" 'widget.use-xdg-desktop-portal.file-picker'
file_has "firefox F14: o mestre da política viaja no pacote (merge honesto no rig)" ".ci/build.sh" 'share/elite/firefox/policies.json'
file_has "firefox F14: o MOZ_ENABLE_WAYLAND=1 é da sessão (o Bloco 3 do environment)" "$AIROOTFS/etc/skel/.config/labwc/environment" 'MOZ_ENABLE_WAYLAND=1'
file_has "firefox F14: o post-upgrade PRESERVA as políticas existentes (merge, nunca substituição cega)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'firefox F14: a chave do portal ENTROU por merge'
file_hasnt "firefox F14: o /etc/firefox/policies NUNCA viaja direto no pacman (conflito de arquivo alheio aborta a dose)" ".ci/build.sh" 'files/etc/firefox'

# (d) A ERGONOMIA NO RC.XML — a centralização dos utilitários e o mic mute
#     F29 (1.0-149) — A SAGA DAS REGRAS DE CENTRALIZAÇÃO MORREU COMPLETA:
#     o dump da 1.0-148 fotografou os utilitários no (0,0) com as regras
#     "vestidas" e o journal CALADO — o MoveTo x="center" da F28 era o
#     FÓSSIL SILENCIOSO (o labwc ACEITA e o atoi vira 0,0: a "regra
#     válida" MOVA a janela para o canto). A centralização é do
#     COMPOSITOR de fábrica: <placement><policy>center</policy> veste
#     TODO toplevel novo — as windowRules de centralização SAEM da casa
#     e o juiz labwc-actions as acusa (move-to:acentos)
file_has "rc.xml F29: o placement center é a lei da casa (labwc-config(5) §PLACEMENT — TODO toplevel nasce centralizado)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<policy>center</policy>'
# o juízo despe os COMENTÁRIOS XML primeiro (a saga F14→F28 narrada no
# papel é memória legítima; o ELEMENTO vivo é que é fóssil)
if sed '/<!--/,/-->/d' "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 2>/dev/null | grep -qF '<action name="MoveTo" x="center"'; then
    t_fail "rc.xml F29: o fóssil silencioso MoveTo x=center NÃO volta ao mestre (o atoi da casa vira 0,0)" "um ELEMENTO MoveTo x=center vivo no windowRules"
else
    t_ok "rc.xml F29: o fóssil MoveTo x=center morto no mestre (a centralização é do placement center — os comentários que narram a saga são memória)"
fi
file_hasnt "rc.xml F29: a regra centralizadora do pwvucontrol NÃO volta (o placement veste)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'identifier="com.saivert.pwvucontrol"><action name="MoveTo"'
file_hasnt "rc.xml F29: a regra centralizadora do blueman-manager NÃO volta" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'identifier="blueman-manager"><action name="MoveTo"'
file_hasnt "rc.xml F29: a regra centralizadora do GParted NÃO volta" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'identifier="Gparted"><action name="MoveTo"'
file_hasnt "rc.xml F29: a regra centralizadora do polkit NÃO volta" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'identifier="lxqt-policykit-agent"><action name="MoveTo"'
file_hasnt "rc.xml F29: a regra centralizadora do craft-pick NÃO volta" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'identifier="elite.craft.Pick"><action name="MoveTo"'
# F29 T2 — O FOCO QUE NÃO PUXA A MESA: os navegadores com
# ignoreFocusRequest="yes" (o pedido de foco de fundo é ignorado pelo
# compositor; o clique EXPLÍCITO na dock/barra segue focando na hora)
file_has "rc.xml F29 T2: o firefox nasce maximizado E sem puxar a mesa (ignoreFocusRequest — o pedido de foco de fundo morre)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<windowRule identifier="firefox" ignoreFocusRequest="yes"><action name="Maximize" /></windowRule>'
file_has "rc.xml F29 T2: o Code idem (o Electron de fundo não rouba o foco)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<windowRule identifier="Code" ignoreFocusRequest="yes"><action name="Maximize" /></windowRule>'
# F29 — a migração do rig viva: a F29-a ARRANCA a windowRule fóssil inteira
file_has "dose F29: o post-upgrade arranca o fóssil silencioso dos rigs vivos (a windowRule do MoveTo x=center inteira)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'bak-elite-f29'
file_has "dose F29: o juiz labwc-actions valida a arrancada (os DOIS juízes de sempre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "craft-audit labwc-actions \"\$_f28_rc\""
file_has "rc.xml F14: o XF86AudioMicMute vive no corpo (a tecla do AULA F75)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'XF86AudioMicMute'
file_has "rc.xml F14: o mic alterna o OSD de ENTRADA (swayosd --input-volume mute-toggle)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'swayosd-client --input-volume mute-toggle'
file_has "rc.xml F14→F35: o mic alterna o DEFAULT_SOURCE de queda (o wpctl — a fonte do daemon e da barra)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle'
file_has "rice F14: a rede de fósseis do rc.xml ganha a 1.0-131/132 pré-F14 (quem segura a velha renova)" "$AIROOTFS/usr/local/bin/craft-rice" '6ec48ffa1154ec9e59a8b236d2c6ee854b3b3f93317f0078878a8d7eaf84f983'

# (e) A MANUTENÇÃO SILENCIOSA — os timers essenciais e a lei E75.1
#     F16.1 — o drop-in muda de paccache.TIMER.d para paccache.SERVICE.d:
#     a seção [Service] numa .timer é IGNORADA pelo systemd ("Unknown
#     section 'Service'. Ignoring." no journal do dump-135 em todo boot) —
#     o ExecStart é da SERVICE, o -k2 nunca vestiu na morada de era
# v176 — A POLÍTICA ÚNICA F26 VESTE NO TIMER TAMBÉM (-k1: a mesma régua
#     do elite-clean e da dose — o -k2 de era divergia do texto e do bin)
file_has "timers v176: o override do paccache alinhou à POLÍTICA ÚNICA -k1 (na unidade DONA do ExecStart)" "$AIROOTFS/etc/systemd/system/paccache.service.d/override.conf" 'paccache -rk1'
file_hasnt "timers v176: o -k2 de era MORREU no override do timer (a política única F26 não diverge mais do texto)" "$AIROOTFS/etc/systemd/system/paccache.service.d/override.conf" 'paccache -rk2'
file_has "timers F16.1: o drop-in é SERVICE.d de verdade (a seção [Service] na .timer de era era ignorada)" "$AIROOTFS/etc/systemd/system/paccache.service.d/override.conf" '[Service]'
file_has "timers F14→F16.1: o drop-in viaja NO PACOTE (o timer é do pacman-contrib, o -k1 é nosso)" ".ci/build.sh" 'paccache.service.d/override.conf'
file_has "timers F16.1: a .timer.d de era é REMOVIDA dos rigs pelo install do pacote" ".ci/build.sh" 'paccache.timer.d/override.conf" ] && rm -f'
file_has "timers v159: o LIVE nasce LIMPO de manutenção de disco (só o timesyncd — o NTP é da rede; os timers são do install-stage)" "elite/fragments/elite-customize.sh" 'paccache/fstrim ficam para o install-stage'
file_has "timers v159: o contracinto tira os wants de era do live (a moldura limpa)" "elite/fragments/elite-customize.sh" 'rm -f /etc/systemd/system/timers.target.wants/paccache.timer'
file_has "timers F14: o timesyncd é habilitado na ISO (o TLS não quebra após boot/suspensão)" "elite/fragments/elite-customize.sh" 'systemd-timesyncd.service'
file_has "timers v159: o post-upgrade habilita paccache + timesyncd (o fstrim é do JUÍZO de storage — o ROTA decide)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl enable paccache.timer systemd-timesyncd.service'
file_has "timers v159: o fstrim LIGA só em ROTA=0 (o /sys/block do disco da raiz é o juiz)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl enable fstrim.timer'
file_has "timers v159: o fstrim DESLIGA no HD mecânico (TRIM não é de disco girante)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl disable fstrim.timer'
N_CONTRIB="$(grep -c 'pacman-contrib' "$BS" 2>/dev/null || true)"
if [ "$N_CONTRIB" -ge 3 ]; then t_ok "E75.1: o pacman-contrib veste os TRÊS canais ($N_CONTRIB: depends= + os 2 ramos do pacman -Syu do CI + o belt)"
else t_fail "E75.1: o pacman-contrib nos TRÊS canais" "achado $N_CONTRIB (< 3)"; fi
file_has "packages.add: o pacman-contrib é da ISO desde o E96 (a linha de sempre)" "elite/packages.add" 'pacman-contrib'
file_has "E75.1: o paccache.timer é DO pacman-contrib (a lei nomeia o dono)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'pacman-contrib E75.1'

# (f) O PACOTE INTEGRO — os marcadores do PKGBUILD nunca faltam de novo
#     (a perícia da F14: foot_install/foot_rm/grub_rm/net_rm estavam
#     DEFINIDOS mas SEM marcador no template — as peles nunca chegavam
#     ao rig; o audit MOLDE×template é o juiz agora)
MOLDE_AUDIT="$(grep -o '@[a-z0-9_]*@' "$BS" 2>/dev/null | sed 's/@//g' | sort -u)"
MOLDE_MAL=""
for _m in $(grep -o 'MOLDE\[[a-z0-9_]*_install\]' "$BS" | sed 's/MOLDE\[//;s/\]//' | sort -u); do
    printf '%s' "$MOLDE_AUDIT" | grep -qxF "$_m" || MOLDE_MAL="$MOLDE_MAL $_m"
done
for _m in $(grep -o 'MOLDE\[[a-z0-9_]*_rm\]' "$BS" | sed 's/MOLDE\[//;s/\]//' | sort -u); do
    printf '%s' "$MOLDE_AUDIT" | grep -qxF "$_m" || MOLDE_MAL="$MOLDE_MAL $_m"
done
unset _m
if [ -z "$MOLDE_MAL" ]; then t_ok "MOLDE F14: TODOS os install/rm do PKGBUILD têm marcador no template (o foot.ini da F12-era nunca mais morre no caminho)"
else t_fail "MOLDE F14: marcador ausente no template" "$MOLDE_MAL"; fi
unset MOLDE_AUDIT MOLDE_MAL

# (g) O RESUMO FINAL DA DOSE E A RECARGA SEGURA DO LABWC
file_has "post F14: o RESUMO da dose fala a língua do veredito (kernel/peles/timers/firefox/sessão)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'RESUMO DA DOSE'
file_has "post F14: o resumo RECOMENDA o reinício só quando kernel/GRUB mudou" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'RECOMENDAÇÃO: reinicie a máquina'
file_has "post F14: a sessão viva recebe o reconfigure NA HORA (a lei E194-b de sempre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'labwc --reconfigure'
file_has "post F14: o cursor default nasce ABSENT-ONLY por home (o do dono vence)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'cursor F14: o default/index.theme NASCEU no home'

# (h) A DOCUMENTAÇÃO DA FRENTE
file_has "forma F14: o FORMA-FINAL.md consolida a frente 14" "docs/FORMA-FINAL.md" 'F14 (1.0-133)'
file_exists "forma F14: o release 1.0-133.md registra a dose" "docs/releases/1.0-133.md"

# ══ F15 (1.0-134 · Frente 15) — O BUG BOUNTY INTERNO: cada cura ganha ══
#    o contrato de regressão (a regra de ouro do programa: bug corrigido
#    SEM teste de regressão é bug a caminho de voltar)
# (a) BB-01 — A INJEÇÃO DO sh -c COSTURADO NA DOSE: a quarantena de
#     órfãos nunca mais monta string de shell com ELITE_BACKUP_DIR (a
#     aspa simples de era quebrava a cadeia e executava comando
#     arbitrário como root); o juízo é DOIS run_root diretos, QUOTADOS
file_hasnt "bounty BB-01: NENHUM run_root sh -c costurado com variável na dose (a injeção da quarantena nunca volta)" "$AIROOTFS/usr/local/bin/elite-dose" 'run_root sh -c "install'
file_has "bounty BB-01: a quarantena são DOIS run_root diretos (install -d + mv, cada argumento QUOTADO — nenhum shell no meio)" "$AIROOTFS/usr/local/bin/elite-dose" 'run_root install -d -- "$bdir" && run_root mv -- "$p" "$dest"'
# (b) BB-02 — A INJEÇÃO DO env $ENV_PAR NO BRAÇO RAIZ: o word-splitting
#     fazia valor com espaço virar COMANDO executado como root (o papel
#     root-gui.env é escrevível pelo próprio dono); cada linha agora é
#     UM argumento posicional (set -- quotado)
file_hasnt 'bounty BB-02: o env cru EXPANDIDO SEM ASPAS nunca mais veste o alvo (o word-splitting de era executava o pedaço como root)' "$AIROOTFS/usr/local/bin/elite-root-gui" 'env $ENV_PAR'
file_has "bounty BB-02: cada linha do papel vira UM argumento posicional (set -- quotado — sem re-splitting, sem glob)" "$AIROOTFS/usr/local/bin/elite-root-gui" 'set -- "$linha" "$@"'
# (c) BB-03/BB-04 — O SYMLINK ATTACK DA PODA + O DONO DO PAPEL: o
#     "$log.poda" previsível de era era symlink plantável (a raiz
#     escrevia o tail do dono em QUALQUER arquivo do sistema); o palco
#     nasce de mktemp (O_EXCL, nome imprevisível) e o papel podado
#     HERDA o dono (nunca mais root:root no ~/.cache/elite)
file_has "bounty BB-03: o palco da poda da DOSE nasce de mktemp (nome imprevisível — o symlink plantável de era nunca mais)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '.elite-poda.XXXXXX'
file_has "bounty BB-04: o papel podado pela DOSE herda o dono (a lição 1.0-108 do elite-clean, agora na dose também)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'chown "$_ruid:$_rgid" "$_rl_tmp"'
file_has "bounty BB-03: a poda da dose recusa symlink no caminho (~/.cache ou ~/.cache/elite do dono)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'o root nunca escreve através do link do dono'
file_has 'bounty BB-03: o palco da poda da LIMPEZA nasce de mktemp (o nome .poda previsível de era era symlink plantável no --as-root)' "$AIROOTFS/usr/local/bin/elite-clean" '.elite-poda.XXXXXX'
file_has 'bounty BB-03: o palco do clog da LIMPEZA nasce de mktemp (o nome .tmp previsível de era era symlink plantável)' "$AIROOTFS/usr/local/bin/elite-clean" '.elite-clog.XXXXXX'
file_has 'bounty BB-03: o backup único do heal nasce de mktemp (o nome carimbado .bak-stamp de era era symlink plantável)' "$AIROOTFS/usr/local/bin/elite-heal-sessao" '.elite-bak.XXXXXX'
# (d) BB-05 — O HOME DO --as-root É O LAR DO PASSWD: a porta recusa
#     caminho alheio (a lixeira/caches de raiz nunca apontam pra fora)
file_has "bounty BB-05: o --as-root confere o HOME contra o campo 6 do passwd (caminho alheio recusado)" "$AIROOTFS/usr/local/bin/elite-clean" 'não é o lar de'
# (e) BB-06 — O JULGAMENTO caminho_livre EM TODA ESCRITA DE RAIZ NO
#     $HOME: o cp/cat de era seguia symlink do dono (plantar
#     ~/.config/labwc/autostart → /etc/alvo e a cura escrevia /etc/alvo)
file_has "bounty BB-06: o julgamento caminho_livre mora na DOSE (nenhuma escrita de raiz atravessa symlink do dono)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'caminho_livre() {'
file_has "bounty BB-06: o julgamento caminho_livre mora no HEAL (a cura de sessão nunca escreve através do link)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'caminho_livre() {'
N_F15_GUARD="$(grep -c 'caminho_livre "' "$AIROOTFS/usr/local/bin/elite-post-upgrade" 2>/dev/null || echo 0)"
N_F15_GUARD=$((N_F15_GUARD + $(grep -c 'caminho_livre "' "$AIROOTFS/usr/local/bin/elite-heal-sessao" 2>/dev/null || echo 0)))
if [ "$N_F15_GUARD" -ge 10 ]; then t_ok "bounty BB-06: o julgamento veste TODAS as escritas de raiz no \$HOME ($N_F15_GUARD guardas — sync_skel/foot/rc/menu/zshrc/dock-pins/mime/heal)"
else t_fail "bounty BB-06: guardas caminho_livre insuficientes" "achado $N_F15_GUARD (< 10)"; fi
unset N_F15_GUARD
# (f) BB-07 — O FIM DO SPIN NA QUEDA DO D-Bus: o `Err(_) => continue`
#     de era queimava 100% de CPU (iterator morto devolvendo Err em
#     rajada); o juízo agora QUEBRA o for e RESPIRA antes de renascer
file_hasnt "bounty BB-07: NENHUM ouvidor engole Err com continue (o spin de 100% de CPU na queda do bus nunca mais)" "crates/elite-daemon/src/network.rs" 'let Ok(_msg) = msg else { continue }'
file_has "bounty BB-07: o ouvido da rede QUEBRA no Err e respira 2s antes de renascer" "crates/elite-daemon/src/network.rs" 'let Ok(_msg) = msg else { break }'
file_has "bounty BB-07: o ouvido da rede respira antes de renascer o ouvidor" "crates/elite-daemon/src/network.rs" 'std::thread::sleep(std::time::Duration::from_secs(2));'
file_has "bounty BB-07: o ouvido do bluetooth QUEBRA no Err (nunca continue)" "crates/elite-daemon/src/bluetooth.rs" 'let Ok(msg) = msg else { break }'
file_has "bounty BB-07: o ouvido dos discos QUEBRA no Err (nunca continue)" "crates/elite-daemon/src/discos.rs" 'let Ok(msg) = msg else { break }'
file_has "bounty BB-07: o ouvido do seeked QUEBRA no Err (nunca continue)" "crates/elite-daemon/src/mpris.rs" 'Err(_) => break'
# (g) BB-08 — AS COVEIRAS DOS ZUMBIS: o pactl do subscribe, os
#     notify-send e o agente polkit são COLHIDOS (o handle largado de
#     era deixava <defunct> pendurado no daemon)
file_has "bounty BB-08: o pactl do subscribe é COLHIDO antes do renascer (o zumbi de cada restart do pipewire nunca mais)" "crates/elite-daemon/src/audio.rs" 'let _ = filho.wait();'
file_has "audio v172: cada novo subscribe faz censo do sink já vivo" "crates/elite-daemon/src/audio.rs" 'rodada("subscribe");'
file_hasnt "audio v172: o censo inicial não é duplicado fora do subscribe" "crates/elite-daemon/src/main.rs" 'audio::rodada("start")'
file_has "bounty BB-08: a nota do áudio nasce com COVEIRA (o notify-send nunca vira defunct)" "crates/elite-daemon/src/audio.rs" 'A COVEIRA DA NOTA'
file_has "bounty BB-08: a nota dos discos nasce com COVEIRA (o notify-send nunca vira defunct)" "crates/elite-daemon/src/discos.rs" 'A COVEIRA DA NOTA'
file_has "bounty BB-08: o agente polkit nasce com COVEIRA (o handle de era era descartado no Ok(_))" "crates/elite-daemon/src/supervise.rs" 'elite-polkit-coveira'
# (h) BB-10 — O bus.sock 0600 POR LEI: o bind de era herdava o umask
#     (0755 na prática); o belt da casa é o modo FECHADO por si
file_has "bounty BB-10: o bind_bus veste o modo 0600 por lei (o umask do processo nunca mais decide)" "crates/elite-core/src/ipc.rs" 'Permissions::from_mode(0o600)'
file_has "bounty BB-10: o regresso do modo mora no cargo test (umask folgado, socket 0600)" "crates/elite-core/src/ipc.rs" 'bus_sock_nasce_0600_mesmo_com_umask_folgado'
# (i) BB-09 — O CINTO E75.1 DO BOUNTY nos DOIS ramos do belt do container
file_has "bounty BB-09: o belt do canal (PACKAGES_ONLY) veste o cinto E75.1 do bounty" ".ci/build.sh" 'qrencode scdoc \
        wireplumber libpulse playerctl swayosd brightnessctl'
file_has "bounty BB-09: o belt do build completo veste o cinto E75.1 do bounty" ".ci/build.sh" 'wlopm polkit blueman \
        wireplumber libpulse playerctl swayosd brightnessctl'
# (j) A DOCUMENTAÇÃO DA FRENTE 15
file_exists "bounty F15: o relatório do bounty 1.0-134.md registra a rodada" "docs/releases/1.0-134.md"

# ══ F16 (1.0-135) — SECURE BOOT OUT-OF-THE-BOX + DUAL-BOOT + RUNTIME ══
# (a) A ISO: o bootmode UEFI vira GRUB (a cadeia shim→GRUB→kernel exige o
#     protocolo shim_lock que o systemd-boot não fala) e os patches do
#     mkarchcraftiso vestem o shim_lock + o hook de assinatura
file_has "F16 ISO: o profiledef troca uefi.systemd-boot por uefi.grub (a cadeia shim do Secure Boot)" "scripts/apply-overlay.sh" "s|^           'uefi.systemd-boot')"
file_has "F16 ISO: o hook de assinatura é injetado entre _build_iso_base e o xorriso" "scripts/apply-overlay.sh" 'ELITE-F16: a cadeia Secure Boot da ISO'
file_has "F16 ISO: o awk ceifa o --disable-shim-lock SÓ do bloco x64 (o GRUB precisa do shim_lock p/ verificar o kernel)" "scripts/apply-overlay.sh" 'buf[i] !~ /^ *--disable-shim-lock /'
file_exists "F16 ISO: o hook de assinatura existe (scripts/iso-secureboot-hook.sh)" "scripts/iso-secureboot-hook.sh"
file_has "F16 ISO: o hook dispõe shim+grub+mmx64+elite.cer na FAT do El Torito" "scripts/iso-secureboot-hook.sh" "mcopy -o -i "
file_has "F16 ISO: o hook assina OS KERNELS da ISO9660 (o GRUB verifica via shim_lock)" "scripts/iso-secureboot-hook.sh" 'vmlinuz-*'
file_has "F16 ISO: o hook GATEIA a assinatura Microsoft do shim (binário corrompido nunca vira mídia)" "scripts/iso-secureboot-hook.sh" 'assinatura Microsoft'
file_has "F16 ISO: NUNCA fbx64.efi na mídia (a lei do caminho removível: sem fallback o shim carrega o second stage DIRETO)" "scripts/iso-secureboot-hook.sh" 'fbx64'
file_has "F16 ISO: o build pina o shim-signed por URL+sha256 (Política A — o pino do iwgtk vestido de novo)" ".ci/build.sh" 'SHIM_SHA256='
file_has "F16 ISO: o build gera a chave EFÊMERA por build (chave privada em repo público NUNCA)" ".ci/build.sh" 'openssl req -newkey rsa:2048'
file_has "F16 ISO: o container de build veste grub+sbsigntools (grub-mkstandalone do uefi.grub + sbsign do hook)" ".ci/build.sh" 'grub sbsigntools'
# (b) O DUAL-BOOT MESTRE: os-prober na ISO e o knob ativo nos TRÊS atores
#     (stage descomenta, stage+post-upgrade acrescentam a linha MESTRE à
#     prova do comentário do pacote)
file_has "F16 dual-boot: os-prober segue na ISO (o pacote do menu do Windows)" "elite/packages.add" 'os-prober'
file_has "F16 dual-boot: o install-stage descomenta o knob do pacote" "elite/airootfs/usr/local/bin/elite-install-stage" 's|^#GRUB_DISABLE_OS_PROBER=false|GRUB_DISABLE_OS_PROBER=false|'
file_has "F16 dual-boot: o install-stage acrescenta a LINHA MESTRE (à prova de upstream)" "elite/airootfs/usr/local/bin/elite-install-stage" "printf 'GRUB_DISABLE_OS_PROBER=false"
file_has "F16 dual-boot: o elite-post-upgrade veste o MESMO mestre nos rigs vivos (a dose)" "elite/airootfs/usr/local/bin/elite-post-upgrade" "printf 'GRUB_DISABLE_OS_PROBER=false"
file_has "F16 dual-boot: o customize E27 crava o knob no live (o unpackfs leva ao instalado)" "elite/fragments/elite-customize.sh" "printf 'GRUB_DISABLE_OS_PROBER=false"
# (c) O GUIADO elite-secureboot: a flag -m é LEI, o live é recusado, a
#     NVRAM nunca é tocada pela dose (a regra crítica da frente 16)
file_exists "F16 guiado: o elite-secureboot existe" "elite/airootfs/usr/local/bin/elite-secureboot"
file_has "F16 guiado: o enroll SEMPRE com -m (as Microsoft preservadas — Windows/OptionROM vivos)" "elite/airootfs/usr/local/bin/elite-secureboot" 'sbctl enroll-keys -m'
file_has "F16 guiado: o live é recusado (chaves pertencem ao disco instalado)" "elite/airootfs/usr/local/bin/elite-secureboot" '/run/archiso'
file_has "F16 guiado: o GRUB veste a receita CachyOS (tpm + sem shim lock no disco)" "elite/airootfs/usr/local/bin/elite-secureboot" '--modules="tpm" --disable-shim-lock'
file_has "F16 guiado: o verify fecha o guiado (o veredito é a assinatura, não a fé)" "elite/airootfs/usr/local/bin/elite-secureboot" 'sbctl verify'
file_has "F16 guiado: o atalho no painel de tuning (elite-tune --secureboot)" "elite/airootfs/usr/local/bin/elite-tune" 'exec elite-secureboot'
file_has "F16→F29→v153 guiado: o sbctl é depends do elite-system (E75.1 — o guiado o invoca; o gamemode do ouvidor D-Bus viaja junto; F33: o gpu-screen-recorder veste a cauda; v156: o cliphist aposentou com o W-v)" ".ci/build.sh" 'brightnessctl sbctl gamemode gnome-keyring inotify-tools rtkit wl-clipboard power-profiles-daemon)'
file_has "F16 guiado: o elite-tune --status mostra o bloco boot & gaming" "elite/airootfs/usr/local/bin/elite-tune" 'boot & gaming (F16)'
# A LEI DA NVRAM no código VIVO (o comentário da lei NOMEIA o inimigo —
# o julgamento é sobre LINHA ATIVA: nenhum enroll/create de chaves fora
# de comentário em nenhum ator da dose)
if grep -v '^[[:space:]]*#' elite/airootfs/usr/local/bin/elite-post-upgrade 2>/dev/null | grep -q 'enroll-keys\|create-keys'; then
    t_fail "F16 guiado: o elite-post-upgrade NUNCA matricula chaves (a lei da NVRAM)" "linha ATIVA com enroll/create-keys na dose"
else
    t_ok "F16 guiado: o elite-post-upgrade NUNCA matricula chaves (a lei da NVRAM — nenhuma linha ativa)"
fi
if grep -v '^[[:space:]]*#' elite/airootfs/usr/local/bin/elite-post-transaction 2>/dev/null | grep -q 'enroll-keys\|create-keys'; then
    t_fail "F16 guiado: o elite-post-transaction idem (a dose inteira é a lei)" "linha ATIVA com enroll/create-keys no hook"
else
    t_ok "F16 guiado: o elite-post-transaction idem (a transação nunca toca NVRAM)"
fi
file_has "F16 guiado: a lei da NVRAM está ESCRITA na dose (o contrato da frente 16 no papel)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'A LEI DA NVRAM'
# (d) O RUNTIME: Secret Service no frame 0 + PAM no sddm + Vulkan loaders
file_has "F16 runtime: gnome-keyring na ISO (o cofre dos launchers)" "elite/packages.add" 'gnome-keyring'
file_has "F16 runtime: o autostart sobe o Secret Service SEM prompt (frame 0)" "elite/airootfs/etc/skel/.config/labwc/autostart" 'gnome-keyring-daemon --start --components=secrets'
file_has "F16 runtime: o PAM do sddm destrava o keyring no login (post-upgrade 5c — o grep fecha o contrato)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'pam_gnome_keyring.so auto_start'
file_has "F16 runtime: o PAM do sddm na NASCENÇA da ISO (customize E26)" "elite/fragments/elite-customize.sh" 'pam_gnome_keyring.so'
file_has "F16 runtime: o loader Vulkan 64-bit é cidadão da lista (sem transitividade)" "elite/packages.add" 'vulkan-icd-loader'
file_has "F16 runtime: o loader Vulkan 32-bit acompanha (EAC/Steam 32-bit; [multilib] já vivo no conf)" "elite/packages.add" 'lib32-vulkan-icd-loader'
# (e) O DIAGNÓSTICO: o bloco informativo do doctor (efivar direto, zero
#     fork, nunca muda o rc) + os regressos no cargo test
file_has "F16 doctor: o bloco boot & gaming informativo existe" "crates/elite-daemon/src/doctor.rs" 'pub fn bloco_boot_gaming()'
file_has "F16 doctor: o byte da efivar lido DIRETO (o MESMO julgo do od -j4 do guiado)" "crates/elite-daemon/src/doctor.rs" 'pub fn le_efivar_flag'
file_has "F16 doctor: o bloco NÃO muda o rc (informativo por lei — a cura tem dono nomeado)" "crates/elite-daemon/src/doctor.rs" 'NÃO-bloqueante'
file_has "F16 doctor: o regresso do byte da efivar no cargo test" "crates/elite-daemon/src/doctor.rs" 'fn f16_o_byte_da_efivar_do_secure_boot'
file_has "F16 doctor: o regresso do render informativo no cargo test (nunca marca réu)" "crates/elite-daemon/src/doctor.rs" 'fn f16_o_bloco_boot_gaming_e_informativo_e_nomeia_a_porta'
# (f) A DOC DA FRENTE indexada nos dois mapas
file_exists "F16 doc: o guia SECUREBOOT-GAMING.md existe" "docs/SECUREBOOT-GAMING.md"
file_has "F16 doc: o guia indexado no SCRIPTS.md (o mapa dos comandos)" "docs/SCRIPTS.md" 'elite-secureboot'
file_has "F16 doc: o guia indexado no README (a tabela de features)" "README.md" 'SECUREBOOT-GAMING.md'
file_has "F16 doc: o guia viaja NO PACOTE (doc_install do MOLDE)" ".ci/build.sh" 'docs/SECUREBOOT-GAMING.md" "${pkgdir}/usr/local/share/elite/docs/SECUREBOOT-GAMING.md'
# (g) O PACOTE: o mestre de gaming viaja com backup + dono único na ISO
file_has "F16 pkg: o gaming conf é EDITÁVEL pelo dono (backup= como o performance)" ".ci/build.sh" 'backup=(etc/sysctl.d/99-elite-performance.conf etc/sysctl.d/99-elite-gaming.conf)'
file_has "F16 pkg: o kmod_install embarca o mestre de gaming" ".ci/build.sh" 'files/etc/sysctl.d/99-elite-gaming.conf" "${pkgdir}/etc/sysctl.d/99-elite-gaming.conf'
file_has "F16 pkg: a remoção E57 conta o gaming no dono único da ISO" ".ci/build.sh" 'airootfs/etc/sysctl.d/99-elite-gaming.conf'
# (h) OS DRIFTS DO UPSTREAM CURADOS PELA FRENTE (a auditoria da árvore
#     contra o profile de HOJE — 310a3cb: o overlay de era morria no
#     grep de prova da compressão e os menus nasciam doentes)
file_has "F16 drift: a compressão veste o VETOR do upstream novo (airootfs_image_tool_options zstd 15/512K)" "scripts/apply-overlay.sh" "airootfs_image_tool_options=('-comp' 'zstd' '-Xcompression-level' '15' '-b' '512K')"
file_has "F16 drift: a prova de compressão AVISA, nunca mata (o grep de era abortava o overlay ANTES do file_permissions)" "scripts/apply-overlay.sh" 'AVISO: nenhum layout de compressão casou'
file_has "F16 drift: o kernel do syslinux é ÚNICO em TODO label (o rewrite global com âncora de fim — arch/archnomodeset de era apontavam o stock ausente)" "scripts/apply-overlay.sh" 'sub(/vmlinuz-linux$/, "vmlinuz-linux-cachyos-bore")'
file_has "F16 drift: a ordem das regex do grub — o ESPECÍFICO vence o genérico (o del do archcraftos era sobrescrito pelo def de [^p])" "scripts/apply-overlay.sh" 'A ORDEM VENCE'
# (i) O RELATÓRIO DA FRENTE
file_exists "F16 doc: o relatório 1.0-135.md registra a frente" "docs/releases/1.0-135.md"

# ══ F17 (1.0-136 · Frente 17) — O ARRASTE BLINDADO DA DOCK + O BONECO ══
# ══ DO PIPEWIRE + A FOTO ÚNICA DO SONO + O DRIFT DO BANNER ══
# (a) A RAIZ DO SIGABRT DE 20:05:42 (o coredump do dump-total-135: o
#     craft-dock-rs abortado DENTRO de closure de sinal no arraste —
#     panic="abort" de E151 veste o signal 6; o índice do arraste é um
#     endereço VOLÁTIL e a remontagem dos pins trocava a Vec sob a mão)
# F32 (1.0-152) — AS GUARDAS DE ÍNDICE DE ERA MORRERAM COM O JUÍZO DE
#     SLOT (o DnD nativo reordena POR IDENTIDADE: o did viaja no
#     ContentProvider, nenhum endereço volátil mora no caminho do drop —
#     os testes de era do índice/slot morreram com as funções; a LEI F17
#     segue viva: o gesto NUNCA sobrevive aos widgets que a remontagem
#     trocou, e o fim do drag é SEMPRE entregue pelo toolkit):
#     "F17 dock: a guarda de limites do índice do arraste (a porta dos testes)" [crates/craft-dock-rs/src/main.rs: pub fn arraste_valido]
#     "F17 dock: o juízo PURO do slot (None cobre a pílula de um pin, o próprio slot E o endereço morto)" [crates/craft-dock-rs/src/main.rs: pub fn slot_mais_proximo]
#     "F17 dock: o regresso do endereço morto no cargo test (o cenário do core de 20:05)" [crates/craft-dock-rs/src/main.rs: fn f17_o_indice_velho_da_remontagem_nao_e_endereco_vivo]
#     "F17 dock: o regresso do julgamento do slot no cargo test" [crates/craft-dock-rs/src/main.rs: fn f17_o_slot_mais_proximo_calada_e_devolve_so_a_troca_real]
#     "F17 dock: o BOTÃO ARMADO no estado (a identidade que o índice velho nunca provou)" [crates/craft-dock-rs/src/ui.rs: arrasto_botao]
#     "F17 dock: o guarda de identidade no motion (limites + o botão armado é o pin do slot)" [crates/craft-dock-rs/src/ui.rs: A GUARDA DE IDENTIDADE ANTES DE TODO JUÍZO]
file_has "F17→F32 dock: o CANCELA do arraste (o antídoto do abort — o gesto nunca sobrevive aos widgets de era)" "crates/craft-dock-rs/src/ui.rs" 'fn cancela_arraste'
file_has "F17→F32 dock: a remontagem CANCELA o arraste aberto (o estado de gesto morre com os widgets)" "crates/craft-dock-rs/src/ui.rs" 'a remontagem cancelou o arraste aberto'
file_has "F33 dock: o fim do drag é SEMPRE entregue (drag-end E o cancel do gesto-base desarmam limpo)" "crates/craft-dock-rs/src/ui.rs" 'connect_cancel'
file_has "F17 dock: o DENYLIST fala UMA VEZ por sessão (as centenas de linhas do lxqt-policykit-agent do dump morrem)" "crates/craft-dock-rs/src/ui.rs" 'deny_falou'
file_has "F17→F27 dock: o cabeçalho do escopo segue a CARNE (o direito é o menu E140; o meio abre NOVA janela — F27)" "crates/craft-dock-rs/src/main.rs" 'MEIO abre NOVA JANELA do app'
# (b) O BONECO DO PIPEWIRE (a FALHA set-default-sink auto_null de TODA
#     largada do daemon — a foto do audio.log do dump-total-135)
file_has "F17 audio: o boneco nunca é destino (o auto_null sai da eleição)" "crates/elite-daemon/src/audio.rs" 'pub fn e_boneco'
file_has "F17 audio: o regresso do boneco no cargo test (a largada de era devolvia Nada, nunca Trocar)" "crates/elite-daemon/src/audio.rs" 'fn f17_o_boneco_nunca_e_destino_da_troca'
# (c) A FOTO ÚNICA DO SONO (o sleep-save DUPLICADO no mesmo epoch — o
#     eco suspende×PrepareForSleep do dump-total-135)
file_has "F17 audio: a foto pré-sono é ÚNICA por mergulho (a janela de 3s colhe o eco)" "crates/elite-daemon/src/audio.rs" 'A FOTO É ÚNICA POR SONO'
# (d) O rc.xml da sessão (o cabeçalho fóssil do W-e — a carne é o
#     gnome-text-editor E136 desde 1.0-129)
file_has "F17→F16.2 labwc: o cabeçalho fala o editor VIVO (gnome-text-editor no C-A-e — o fóssil 'nano no foot' morre; o W-e é o gerenciador de arquivos agora)" "elite/airootfs/etc/skel/.config/labwc/rc.xml" 'C-A-e → editor (gnome-text-editor'

# ══ F18 (1.0-136 · Frente 18) — A SELEÇÃO TRANSLÚCIDA DOS ARQUIVOS ══
# ══ E ITENS (a diretriz do dono: o preenchimento sólido roxo-lilás ══
# ══ — as pastas selecionadas no Thunar — vira o véu mauve 30% com
# ══ texto claro de alto contraste) ══
# (a) O GTK3 (o Thunar mora aqui: iconview da grade + treeview da
#     lista detalhada e do painel lateral)
file_has "F24 gtk3: a pele dos apps nativos (as injeções de era saem — o véu de seleção F18 fica)" "elite/airootfs/etc/skel/.config/gtk-3.0/gtk.css" 'F24 (1.0-144)'
file_has "F18 gtk3: o véu mauve translúcido no lugar da tinta sólida (a regra F5 do #cba6f7 morre)" "elite/airootfs/etc/skel/.config/gtk-3.0/gtk.css" 'rgba(203, 166, 247, 0.30)'
file_has "F18 gtk3: o texto claro de alto contraste na seleção (~9:1 — AAA)" "elite/airootfs/etc/skel/.config/gtk-3.0/gtk.css" '  color: #f8fafc;'
file_has "F18 gtk3: a grade do Thunar coberta (o iconview — o flagrante do dono)" "elite/airootfs/etc/skel/.config/gtk-3.0/gtk.css" 'iconview.view:selected'
file_has "F18 gtk3: a visão detalhada e o painel lateral cobertos (treeview)" "elite/airootfs/etc/skel/.config/gtk-3.0/gtk.css" 'treeview.view:selected, treeview:selected {'
file_has "F18 gtk3: o backdrop sussurra (janela sem foco: 14%, texto frio)" "elite/airootfs/etc/skel/.config/gtk-3.0/gtk.css" 'rgba(203, 166, 247, 0.14)'
file_has "F18 gtk3: o laço de borracha da seleção por arraste (borda mauve, corpo quase nada)" "elite/airootfs/etc/skel/.config/gtk-3.0/gtk.css" '.rubberband {'
file_has "F18 gtk3: o marcador da casa (a renovação autorizada pela gramática E91/E130)" "elite/airootfs/etc/skel/.config/gtk-3.0/gtk.css" 'entregue por craft-rice'
# (b) O GTK4 (a MESMA régua na família de seletores GTK4/libadwaita)
file_has "F24 gtk4: a pele dos apps nativos (os windowcontrols de era saem — o véu de seleção F18 fica)" "elite/airootfs/etc/skel/.config/gtk-4.0/gtk.css" 'F24 (1.0-144)'
file_has "F18 gtk4: o véu mauve translúcido (a régua do GTK3 vestida no GTK4)" "elite/airootfs/etc/skel/.config/gtk-4.0/gtk.css" 'rgba(203, 166, 247, 0.30)'
file_has "F18 gtk4: as grades e listas de arquivo GTK4 cobertas (gridview/listview)" "elite/airootfs/etc/skel/.config/gtk-4.0/gtk.css" 'gridview > child:selected'
file_has "F18 gtk4: o texto selecionado coberto (o selection do entry/textview)" "elite/airootfs/etc/skel/.config/gtk-4.0/gtk.css" 'entry > text > selection,'
file_has "F18 gtk4: o marcador da casa (a renovação autorizada pela gramática E91/E130)" "elite/airootfs/etc/skel/.config/gtk-4.0/gtk.css" 'entregue por craft-rice'
# (c) O TRAJETO ao home vivo (lição E70.1: o skel é ISO — o MESTRE
#     viaja no pacote e o craft-rice renova pela gramática)
file_has "F18 rice: os mestres gtk.css no pacote (o skel nunca alcança o rig instalado)" ".ci/build.sh" 'files/usr/local/share/elite/gtk-3.0/gtk.css'
file_has "F18 rice: o install dos mestres gtk.css no cinto do pacote único" ".ci/build.sh" '"${pkgdir}/usr/local/share/elite/gtk-4.0/gtk.css"'
file_has "F18 rice: a pele CSS na gramática do rice (marcador/fóssil/personalizado)" "elite/airootfs/usr/local/bin/craft-rice" 'GTKCSS3_SRC'
file_has "F18 rice: os fósseis do gtk.css GTK3 (a v1.6.1+F5 de 126 linhas que os rigs seguram + a de era)" "elite/airootfs/usr/local/bin/craft-rice" '612592bd4abbb3fffae6aedc4c60f59eacd8017ca355208c9c0f76e3c298d2d4'
file_has "F18 rice: os fósseis do gtk.css GTK4 (a v1.8.2 de 111 linhas + a de era)" "elite/airootfs/usr/local/bin/craft-rice" '33db00ad6a27c256c7181de52622e38525d83561f8e340007e2fc49adff570ef'
file_has "F18 rice: a pele GTK4 (gtk.css) na família do gtk_skin" "elite/airootfs/usr/local/bin/craft-rice" 'pele GTK4 (gtk.css)'
# ══ F16.1 (1.0-137) — A CURA DA TRIAGEM DO DUMP-TOTAL-135 (a frente de ══
#    sistema/infra em paralelo: cada achado com gatilho exato, cada cura
#    com contrato na árvore)
# (a) A DOSE QUE NÃO MORRE NO CURSOR — v186 (P3): o caminho é do
#     default-cursors e não entra mais no HOUSE_OVERWRITE; a entrega é
#     do post-upgrade (mestre no pacote, sem conflito de posse)
file_hasnt "dose v186: o HOUSE_OVERWRITE não força mais posse em /usr/share/icons/default (P3 — o caminho é do default-cursors)" "$AIROOTFS/usr/local/bin/elite-dose" "'--overwrite' '/usr/share/icons/default/index.theme'"
# (b) O DOCTOR DO KERNEL 7.x — o botão ACPI virou platform driver e a
#     sonda de 1.0-109 não via mais a morada (✗ wakeup mentindo)
file_has "doctor F16.1: a morada NOVA do driver do botão (o kernel 6.11+ converteu o ACPI button em platform driver)" "crates/elite-daemon/src/doctor.rs" '"/sys/bus/platform/drivers/acpi-button"'
file_has "doctor F16.1: a prova independente do /sys/class/input (o nó Power Button do PWRB/PWRF em qualquer barramento)" "crates/elite-daemon/src/doctor.rs" 'pub fn input_tem_power_button'
# (c) O CRAFT-DUMP SEM MENTIRA — sched_ext pela interface state, sem
#     duplicar o scx-lavd, o alvo 1048576 e o header do list-timers fora
#     da contagem
file_has "dump F16.1: o sched_ext lê o ARQUIVO state da interface (o read no diretório morria EISDIR e dizia AUSENTE)" "crates/craft-dump-rs/src/main.rs" '"/sys/kernel/sched_ext/state"'
file_has "dump F16.1: o alvo do max_map_count é o 1048576 da F16 (o 2147483642 de era mentia no rótulo)" "crates/craft-dump-rs/src/main.rs" 'vm.max_map_count (jogos: 1048576 — F16)'
file_has "dump F16.1: o header do list-timers NÃO é timer (o 'próximos 8' mostrava 7 de verdade)" "crates/craft-dump-rs/src/main.rs" 'o header do list-timers não é timer'
# (d) O CLUSTER DO KEYRING — a E134 aposentada (UNMASK, a
#     autocontradição com a 5c da F16) e o gkr-pam do autologin calado
file_has "keyring F16.1: o UNMASK das units de era (a máscara E134 matava o Secret Service da F16 e gritava 'is masked' na instalação)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl --global unmask gnome-keyring-daemon.service gnome-keyring-daemon.socket gcr-prompter.service'
file_has "keyring F16.1: o cinto do sddm-autologin (o upstream envia gkr-pam e o autologin não tem senha — o 'couldn't unlock' do journal -p err morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "sed -i '/pam_gnome_keyring\\.so/d' /etc/pam.d/sddm-autologin"
file_hasnt "keyring F16.1: a E134 NÃO arranca mais o pam do sddm (a 5c é a dona — a autocontradição morreu)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'for _pamd in /etc/pam.d/sddm /etc/pam.d/login'
# (e) O LIMIAR DE RAM DO CLEAN — drop_caches/compact só na escassez
file_has "clean F16.1: o limiar real de memória livre (com 20 GiB+ disponíveis o pagecache segue no chão)" "$AIROOTFS/usr/local/bin/elite-clean" 'ELITE_CLEAN_RAM_MIN_MIB'
# (f) A COVA DOS FÓSSEIS DE /etc + o 60-io de era fora da árvore
file_has "fósseis F16.1: a cova fechada nomeia cada fóssil de /etc (o 60-io conflitava com a E151, o nct6775.conf oco, os .bak de era)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'A COVA DOS FÓSSEIS DE /etc'
file_absent "udev F16.1: o 60-io-elite.rules de era NÃO existe mais na árvore (SSD none/HDD bfq contra a E151 mq-deadline)" "$AIROOTFS/etc/udev/rules.d/60-io-elite.rules"
# (g) O GAMEMODE SEM OS KNOBS DE ERA — a regra polkit dos helpers (v170.6)
file_has "polkit F16.1→v170.6: o gpu-helper segue autorizado no wheel ativo (morto pela config — o caminho é inócuo)" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-gamemode.rules" 'com.feralinteractive.GameMode.gpu-helper'
file_has "polkit v170.6: a cerca veste o NO EXPLÍCITO (a omissão silenciosa cai na auth_admin da .policy — a janela de senha em todo gamemoderun morre por RETORNO de lei)" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-gamemode.rules" 'polkit.Result.NO'
# v170.6 — A PERÍCIA DA AUDITORIA: a 170.5 removeu os ids INERTES
# (governor-helper/procsys-helper) mas deixou o cpu-helper AUTORIZADO —
# e o dump 1.0-170.4 fotografia cpugovctl E procsysctl EXECUTANDO sob a
# regra de 5 ids (a .policy real fala cpu-helper=cpugovctl e
# procsys-helper=procsysctl): a cerca de verdade veste os nomes REAIS
# no vedado com retorno NO. v176 — A BANCADA FECHOU O BYTE-EXATO: a
# .policy do gamemode 1.8.2-3.1 LIDA NO RIG fala QUATRO actions
# (governor/gpu/cpu/procsys) e o `profile-helper` de era era NOME
# INVENTADO — saiu do vedado (vedar id que a .policy não fala é INERTE)
_PK_VEDADOS=0
for _pk_id in 'com.feralinteractive.GameMode.cpu-helper' 'com.feralinteractive.GameMode.procsys-helper' 'com.feralinteractive.GameMode.governor-helper'; do
    grep -q "\"$_pk_id\"" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-gamemode.rules" 2>/dev/null && _PK_VEDADOS=$((_PK_VEDADOS + 1))
done
if [ "$_PK_VEDADOS" -eq 3 ]; then
    t_ok "polkit v176: os TRÊS ids REAIS da .policy cobertos no vedado (cpu/procsys/governor — o NO explícito é a lei; o profile-helper inventado saiu)"
else
    t_fail "polkit v176: a cerca do dono único cobre os TRÊS ids reais" "cobertos: $_PK_VEDADOS/3"
fi
file_hasnt "polkit v176: o profile-helper INVENTADO saiu do vedado (a .policy real do gamemode 1.8.2 não o fala)" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-gamemode.rules" '"com.feralinteractive.GameMode.profile-helper"'
file_has "polkit v176: a nota de bancada FECHADA (gamemoderun /usr/bin/true: Not authorized no cpugovctl, EPP intacto, Inhibit aceito)" "$AIROOTFS/etc/polkit-1/rules.d/50-elite-gamemode.rules" 'A NOTA DE BANCADA FECHADA'
# a lista do wheel-YES contém SÓ o gpu-helper (nenhum helper de
# governor/procsys volta a autorizar por omission-drift)
_PK_BLOCO_YES="$(awk '/var gamemode = \[/,/\];/' "$AIROOTFS/etc/polkit-1/rules.d/50-elite-gamemode.rules" 2>/dev/null || true)"
if printf '%s' "$_PK_BLOCO_YES" | grep -q 'gpu-helper' && ! printf '%s' "$_PK_BLOCO_YES" | grep -q 'cpu-helper\|procsys-helper\|governor-helper\|profile-helper'; then
    t_ok "polkit v170.6: a lista do wheel-YES tem SÓ o gpu-helper (a cerca não abre por omissão de terceiros)"
else
    t_fail "polkit v170.6: a lista do wheel-YES é exclusiva do gpu-helper" "$_PK_BLOCO_YES"
fi
unset _PK_VEDADOS _PK_BLOCO_YES
# (h) O SECUREBOOT COM RÓTULO INEQUÍVOCO
file_has "secureboot F16.1: o rótulo separa BINÁRIO de CHAVES na firmware (o '✓ instalado' + '✗ not installed' da mesma tela morre)" "$AIROOTFS/usr/local/bin/elite-secureboot" "o 'Installed:' dele é sobre as CHAVES"
# (i) OS TEXTOS DE WAKE ALINHADOS À 1.0-108
file_has "wake F16.1: o sleep-report fala a LEI PURA (o texto de era 'teclado acorda' morreu com a exceção E122)" "$AIROOTFS/usr/lib/systemd/system-sleep/elite-sleep-report" 'política 1.0-108 re-afirmada'
file_has "wake F16.1: a unit do wake-guard documenta a LEI PURA (o comentário E122 era a política morta)" "$AIROOTFS/etc/systemd/system/elite-wake-guard.service" 'A LEI PURA 1.0-108'
file_has "wake F16.1: a unit da varredura ACPI tem Description (a unidade sem rosto morre)" "$AIROOTFS/etc/systemd/system/elite-acpi-wakeup.service" 'Description=Elite: a varredura dos gatilhos espúrios de wake ACPI'
# (j) O RESUMO DA DOSE HONESTO — o veredito de kernel é do pós-transação
file_has "resumo F16.1: o scriptlet não declara mais 'sem kernel novo' como fato (o hook pós-transação é a autoridade — a prova 18:53:06 vs 18:53:23)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'o veredito final de reboot é do hook pós-transação'
# (k) O InputMethod do /etc/sddm.conf principal saneado
file_has "greeter F16.1: a chave InputMethod do arquivo principal comentada (um dono por chave — o 99-elite.conf)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '# F16.1 (a chave é do 99-elite.conf do conf.d)'

# ══ F22 (1.0-142) — A SESSÃO SOB O USERD + O BANNER DO labwc MORRE + ══
#     A COESÃO DO ESCURO + O RTKIT DO PORTAL (a frente da dose: o trio
#     elite-daemon/craft-bar-rs/craft-dock-rs veste UNITS --user com
#     Restart=always/RestartSec=0.5, o hook estreito relança o trio na
#     sessão viva SEM derrubar o labwc, o saneamento do rc.xml mata o
#     banner vermelho, as 4 chaves do escuro vestem o dconf NO BUS VIVO,
#     o lxqt veste Papirus-Dark, o gearlever veste GSK_RENDERER=gl e o
#     rtkit entra no depends — a evidência do dump 1.0-137→141) ══
file_exists "unit F22: a elite-daemon.service --user nasce no overlay (o orquestrador ganha dono de processos)" "$AIROOTFS/usr/lib/systemd/user/elite-daemon.service"
file_exists "unit F22: a craft-bar-rs.service --user nasce no overlay (a barra ganha dono de processos)" "$AIROOTFS/usr/lib/systemd/user/craft-bar-rs.service"
file_exists "unit F22: a craft-dock-rs.service --user nasce no overlay (a dock ganha dono de processos)" "$AIROOTFS/usr/lib/systemd/user/craft-dock-rs.service"
file_has "unit F22: o daemon sob session pela unit (a porta de sempre — o argv renasce igual)" "$AIROOTFS/usr/lib/systemd/user/elite-daemon.service" 'ExecStart=/usr/local/bin/elite-daemon session'
file_has "unit F22: a dock ordena After=elite-daemon.service (a diretriz literal do dono)" "$AIROOTFS/usr/lib/systemd/user/craft-dock-rs.service" 'After=elite-daemon.service'
file_has "unit F22: a dock veste PartOf=graphical-session.target (nunca órfã de sessão morta)" "$AIROOTFS/usr/lib/systemd/user/craft-dock-rs.service" 'PartOf=graphical-session.target'
file_has "unit F22: a dock renasce Restart=always no meio segundo (a diretriz literal do dono)" "$AIROOTFS/usr/lib/systemd/user/craft-dock-rs.service" 'Restart=always'
file_has "unit F22: a dock renasce RestartSec=0.5 (a dose F9 de sempre, agora do lado do systemd)" "$AIROOTFS/usr/lib/systemd/user/craft-dock-rs.service" 'RestartSec=0.5'
file_has "unit F22: a barra renasce Restart=always no meio segundo (a irmã da dock)" "$AIROOTFS/usr/lib/systemd/user/craft-bar-rs.service" 'Restart=always'
file_has "unit F22: o StartLimit é o cinto do crash-loop (5 subidas/10s = FAILED, o respawn do daemon veste atrás)" "$AIROOTFS/usr/lib/systemd/user/elite-daemon.service" 'StartLimitIntervalSec=10'
file_has "build F22: as units --user entram no pacote (o staging varre /usr/lib/systemd/user)" ".ci/build.sh" 'files/usr/lib/systemd/user'
file_has "build F22: o molde instala as units --user no pkgdir (a mesma dança das units de sistema)" ".ci/build.sh" 'MOLDE[userunit_install]'
file_has "build F22: o molde colhe o fóssil de ISO no pre_install (a dança da adoção)" ".ci/build.sh" 'MOLDE[userunit_rm]'
file_has "hook F22: o elite-session-restart.hook nasce no build (Target estreito do pacote único)" ".ci/build.sh" 'elite-session-restart.hook'
file_has "hook F22: o hook do recomeço entra no pacote (usr/share/libalpm/hooks — o gatilho estreito de verdade)" ".ci/build.sh" 'elite-session-restart.hook" "${pkgdir}/usr/share/libalpm/hooks/elite-session-restart.hook'
file_has "hook F22: o Exec do hook convoca o modo sessao do post-upgrade (o caminho curto — nada de migração no fim da transação)" ".ci/build.sh" 'Exec = /usr/local/bin/elite-post-upgrade sessao'
file_has "dose F22: o post-upgrade ganha o modo sessao (o caminho curto do hook)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '= "sessao" ]; then'
file_has "dose F22: o recomeço do trio via --machine (a diretriz literal: daemon-reload + restart SEM derrubar a sessão)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl --user --machine="${_rt_user}@.host" restart'
file_has "dose F22 v171: restart deduplicado pelo PID da transação" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'session-restart-pacman.pid'
file_has "dose F22 v171: worker conserva o PID pai para a deduplicação" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'sessao --agora "${3:-0}"'
file_has "dose F22: o daemon solto de era sai ANTES do restart (a prova da não-duplicata E30)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'pkill -u "$_rt_uid" -x elite-daemon'
file_has "dose F22: a migração do autostart v5 (o lançador solto vira units — grep-gated, backup ao lado)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'MIGRADO pro v5'
file_has "dose F22: o saneamento do rc.xml (a blacklist estrita de era do Openbox — o banner vermelho morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'ACOES_ERA'
file_has "dose F22: o rc.xml quebrado renova da última casa sã (.bak que parseia, mestre de queda)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'PARSE_BROKEN'
file_has "dose F22: o escuro veste o dconf NO BUS VIVO (as 4 chaves — o DIVERGE do craft-dump morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'NO BUS VIVO'
file_has "dose F22→F24: o gtk-theme no bus vivo (a 2ª chave — Adwaita-dark, o escuro nativo de terceiro)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "Adwaita-dark"
file_has "dose F22: o cursor-theme Bibata no bus vivo (a 4ª chave — o MESMO ponteiro dos settings.ini)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'cursor-theme Bibata'
file_has "dose F22: o lxqt.conf entregue ao lar absent-only (o Oxygen do fallback morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'lxqt F22: lxqt.conf entregue'
file_has "skel F22: o lxqt.conf do skel veste Papirus-Dark (a coesão do agente de senha)" "$AIROOTFS/etc/skel/.config/lxqt/lxqt.conf" 'icon_theme=Papirus-Dark'
file_has "build F22: o mestre lxqt viaja no pacote (a lição E70.1 — o skel é veículo da ISO)" ".ci/build.sh" 'files/usr/local/share/elite/lxqt/lxqt.conf'
file_has "dose F22: o rtkit habilitado no post-upgrade (os 3 erros RealtimeKit do portal morrem)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl enable rtkit-daemon.service'
# v156 → v162 (Commit 5) — o override do gearlever MORREU COM O APP (a
# colheita v162 ceifou o extrator de era — o lançador apontava para um
# app desinstalado; o molde loja_install da v156 segue — a Loja é o
# gestor único dos repos E do AppImage)
[ ! -e "$AIROOTFS/usr/local/share/applications/it.mijorus.gearlever.desktop" ] && t_ok "apps v162: o lançador órfão do gearlever MORREU do airootfs (o app foi ceifado — o inventário do dump v161 nomeou o réu)" || t_fail "apps v162: o lançador órfão do gearlever morre do airootfs" "it.mijorus.gearlever.desktop ainda vive na árvore"
file_has "build v156: o override da Loja de Aplicativos entra no pacote (a frente do XDG_DATA_DIRS — a unificação aposentou o gearlever)" ".ci/build.sh" 'MOLDE[loja_install]'
file_has "t-act F22: o config do coolercontrol NASCE quando ausente (o porteiro existe antes do primeiro grito do liqctld)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'config.toml NASCEU com liquidctl_integration=false'
file_has "t-act F22: o carcereiro no papel (o Required By nomeia quem prende o fóssil)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'Required By: ${_w_req}'
file_has "autostart F22: o §0 exporta o CONJUNTO COMPLETO pro userd (DISPLAY/XCURSOR_THEME/XCURSOR_SIZE/XDG_SESSION_ID)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'DISPLAY XCURSOR_THEME XCURSOR_SIZE XDG_SESSION_ID'
file_has "autostart F22: o trio nasce do userd em DUAS chamadas (bar+dock primeiro, o daemon depois — a adoção E138)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'systemctl --user start craft-bar-rs.service craft-dock-rs.service'
file_has "heal F22: a gramática nova conta o lançador userd (a régua julga as DUAS eras)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" 'conta_lancadores_userd() {'
file_has "depends F22→v153: o rtkit entra no depends do elite-system (o portal consulta o realtime — os 3 erros ServiceUnknown morrem; F33: o gpu-screen-recorder veste a cauda; v156: o cliphist aposentou com o W-v)" ".ci/build.sh" 'inotify-tools rtkit wl-clipboard power-profiles-daemon)'

# ══ F25 (1.0-145) — O PLAYER MPRIS REESCRITO DO ZERO (daemon + IPC + top bar) ══
# A evidência da bancada pós-1.0-143/1.0-144 (metadados congelados ao fechar
# abas de navegador, perda de informação ao pausar/trocar de faixa,
# dessincronização entre players, estados fantasmas): o mpris.rs de era
# (PropsRaw, funde_track, LKG, carência, graça, ticker) MORREU inteiro e os
# contratos de era acima viraram lápide — estes são os contratos VIVOS.
# (a) O MOTOR D-BUS REATIVO LIMPO
file_has "mpris F25: a descoberta pelo ListNames do barramento (o censo de arranque)" "crates/elite-daemon/src/mpris.rs" 'dbus.list_names()'
file_has "mpris F25: a posse do nome pelo GetNameOwner (o envelope dos sinais é o nome ÚNICO)" "crates/elite-daemon/src/mpris.rs" 'get_name_owner(bus)'
file_has "mpris F25: o estado canônico pelo Properties.GetAll da interface do player" "crates/elite-daemon/src/mpris.rs" 'proxy.call("GetAll", &(IFACE_PLAYER,))'
file_has "mpris F25: o ouvidor do NameOwnerChanged (o player que nasce entra, o que morre sai)" "crates/elite-daemon/src/mpris.rs" '.member("NameOwnerChanged")'
file_has "mpris F25: o ouvidor do PropertiesChanged de TODO player (arg0 = a interface MPRIS)" "crates/elite-daemon/src/mpris.rs" '.add_arg(IFACE_PLAYER)'
file_has "mpris F25: as duas threads independentes (o owner nunca espera o props)" "crates/elite-daemon/src/mpris.rs" '"elite-mpris-owner"'
file_has "mpris F25: a memória do player morto sai INTEIRA (NameOwnerChanged sem dono)" "crates/elite-daemon/src/mpris.rs" 'pub fn remove(&mut self, nome: &str)'
file_has "mpris F25: o delta parcial veste só o que veio (o PlaybackStatus sozinho NUNCA apaga a ficha)" "crates/elite-daemon/src/mpris.rs" 'pub struct Delta {'
file_has "mpris F25: o Metadata PRESENTE substitui a ficha INTEIRA (inclusive a vazia)" "crates/elite-daemon/src/mpris.rs" 'player.ficha = ficha.clone(); // substituição INTEGRAL (inclusive a vazia)'
file_has "mpris F25: a aba fechada do navegador — Metadata vazio ou sem título ZERA a ficha" "crates/elite-daemon/src/mpris.rs" 'Ficha::default()'
file_has "mpris F25: o mapeamento ESTRITO do PlaybackStatus (Playing/Paused/Stopped)" "crates/elite-daemon/src/mpris.rs" 'pub fn de_texto(texto: &str) -> Option<Self>'
file_has "mpris F25: o artista aceita Array<String> (unido por ', ') OU string única" "crates/elite-daemon/src/mpris.rs" 'pub fn artista_de_valor(valor: &Value<'"'"'_>) -> String'
file_has "mpris F25: o título extraído como String com trim()" "crates/elite-daemon/src/mpris.rs" '.map(|t| t.trim().to_string())'
file_has "mpris F25: a propriedade INVALIDADA manda reler (a especificação do PropertiesChanged)" "crates/elite-daemon/src/mpris.rs" 'pub fn precisa_reler(invalidadas: &[String]) -> bool'
# (b) A ARBITRAGEM DETERMINÍSTICA ENTRE PLAYERS
file_has "mpris F25: a arbitragem pura (tocando com título → pausado com título → nada)" "crates/elite-daemon/src/mpris.rs" 'pub fn elege(&self) -> Option<(&String, &Player)>'
file_has "mpris F25: entre dois tocando vence o anúncio de reprodução mais recente" "crates/elite-daemon/src/mpris.rs" '.max_by_key(|(_, p)| p.tocou_em)'
file_has "mpris F25: entre pausados vence o mais recentemente atualizado" "crates/elite-daemon/src/mpris.rs" '.max_by_key(|(_, p)| p.atualizado_em)'
file_has "mpris F25: o Parado nunca veste a pílula (a especificação: Stopped é descanso)" "crates/elite-daemon/src/mpris.rs" 'par.1.tocada == Tocada::Pausado'
file_has "mpris F25: a publicação idempotente (quadro igual não repete o broadcast)" "crates/elite-daemon/src/mpris.rs" 'static PUBLICADO: Mutex<Option<MediaState>>'
file_has "mpris F25: a época dos anúncios (os desempates comparam épocas, nunca relógios)" "crates/elite-daemon/src/mpris.rs" 'static EPOCA: AtomicU64'
file_has "mpris F25: o privacidade que sobrevive — o mensageiro do navegador nunca veste a pílula" "crates/elite-daemon/src/mpris.rs" 'pub fn ficha_sigilosa(player: &str, ficha: &Ficha) -> bool'
file_has "mpris F25: o fantasma do playerctld nunca é player da casa" "crates/elite-daemon/src/mpris.rs" 'player_base(player) == "playerctld"'
file_has "mpris F25: o base do player (prefixo MPRIS e sufixo .instanceNNNN cortados)" "crates/elite-daemon/src/mpris.rs" 'pub fn player_base(player: &str) -> &str'
# (c) OS COMANDOS ASSÍNCRONOS SEGURADOS
file_has "mpris F25: o verbo sai por thread própria (o loop do bus.sock nunca espera o player)" "crates/elite-daemon/src/mpris.rs" '"elite-mpris-verbo"'
file_has "mpris F25: o verbo vai ao bus_name do player SELECIONADO" "crates/elite-daemon/src/mpris.rs" 'let Some(player) = selecionado() else'
file_has "mpris F25: o erro do player que fechou durante a chamada é silêncio honesto" "crates/elite-daemon/src/mpris.rs" 'o player fechou ou recusou, o estado segue pelos sinais'
file_has "mpris F25: o refresco coalescido pós-comando (o Brave que não avisa o ▶/⏸ veste o estado real)" "crates/elite-daemon/src/mpris.rs" 'REFRESCO_MS: u64 = 200'
file_has "mpris F25: o clique direito mantém a escada de foco (Raise + PID + comm do /proc)" "crates/elite-daemon/src/mpris.rs" 'crate::wayland::foca_player_multi(&candidatos)'
file_has "mpris F25: a queda do barramento QUEBRA o ouvido (nunca o spin de 100% de CPU)" "crates/elite-daemon/src/mpris.rs" 'Err(_) => break'
file_hasnt "mpris F25: o PropsRaw de era MORREU (o parser JSON/dict legado não existe mais)" "crates/elite-daemon/src/mpris.rs" 'PropsRaw'
file_hasnt "mpris F25: o funde_track de era MORREU (o cache fundido por campo não existe mais)" "crates/elite-daemon/src/mpris.rs" 'funde_track'
file_hasnt "mpris F25: o LKG congelado de era MORREU" "crates/elite-daemon/src/mpris.rs" 'LKG'
file_hasnt "mpris F25: a carência e a graça de era MORRERAM (zero timer de transição)" "crates/elite-daemon/src/mpris.rs" 'CARÊNCIA'
file_hasnt "mpris F25: o ticker de posição de era MORREU (zero Get por segundo)" "crates/elite-daemon/src/mpris.rs" 'ticker_posicao'
file_hasnt "mpris F25: o parser JSON de era MORREU (o dict do zvariant é a única fonte)" "crates/elite-daemon/src/mpris.rs" 'do_json'
# (d) O CONTRATO IPC (elite-core) E O SNAPSHOT DO NÚCLEO
file_has "core F25: o quadro só com o que a pílula consome (active/player_name/status/title/artist/controles)" "crates/elite-core/src/lib.rs" 'pub player_name: Option<String>,'
file_has "core F25: o status estrito no contrato (MediaStatus Playing/Paused/Stopped em snake_case)" "crates/elite-core/src/lib.rs" 'pub enum MediaStatus {'
file_has "core F25: o título e o artista são String normalizadas (vazio = ausente)" "crates/elite-core/src/lib.rs" 'pub artist: String,'
file_has "core F25: a promessa CanPlay|CanPause viaja no quadro" "crates/elite-core/src/lib.rs" 'pub can_play_pause: bool,'
file_has "core F25: o quadro INATIVO tipado (MediaState::vazio — a pílula desce sem silêncio ambíguo)" "crates/elite-core/src/lib.rs" 'pub fn vazio() -> Self'
file_hasnt "core F25: o position_us/length_us de era MORRERAM do contrato (o ticker morreu)" "crates/elite-core/src/lib.rs" 'position_us'
file_has "daemon F25: o snapshot de boas-vindas manda SEMPRE o quadro de mídia (ativo ou vazio)" "crates/elite-daemon/src/nucleo.rs" 'BusMsg::Media(crate::mpris::estado())'
file_has "daemon F25: a vigília pergunta o estado do motor novo (tocando = Playing ativo)" "crates/elite-daemon/src/mpris.rs" 'quadro.active && quadro.status == MediaStatus::Playing'
file_has "daemon F25: o motor nasce no arranque da sessão (a thread do censo)" "crates/elite-daemon/src/main.rs" 'std::thread::spawn(mpris::thread)'
# (e) A PÍLULA NA TOP BAR
file_has "bar F25: a visibilidade limpa (inativo, título vazio ou Stopped = None: o contêiner inteiro desce)" "crates/craft-bar-rs/src/state.rs" 'm.status == MediaStatus::Stopped'
file_has "bar F25: o texto 'Título — Artista' ou só 'Título' (o artista vazio não veste o traço)" "crates/craft-bar-rs/src/state.rs" 'format!("{titulo} — {artista}")'
file_has "bar F25: o truncamento por CARACTERES UTF-8 (chars().take — acentos e emojis nunca partem)" "crates/craft-bar-rs/src/state.rs" 'texto.chars().take(max.saturating_sub(1)).collect()'
file_has "bar F25: a largura confortável da pílula em caracteres" "crates/craft-bar-rs/src/state.rs" 'pub const LARGURA_PILULA: usize = 34;'
file_has "bar F25: o estado pausado viaja na pílula (a meia-luz sutil)" "crates/craft-bar-rs/src/state.rs" 'pub pausado: bool,'
file_has "bar F25: o ícone é a ação (⏸ tocando · ▶ pausado)" "crates/craft-bar-rs/src/state.rs" 'MediaStatus::Playing => ("media-playback-pause-symbolic", false, "Tocando"),'
file_has "bar F25: o ESCAPE antes do Pango (glib::markup_escape_text — o título é dado, nunca gramática)" "crates/craft-bar-rs/src/ui.rs" 'glib::markup_escape_text(&pill.texto)'
file_has "bar F25: o rótulo da pílula é markup escapado" "crates/craft-bar-rs/src/ui.rs" 'player_label.set_use_markup(true);'
file_has "bar F25: a meia-luz do pausado acende e sai com o estado" "crates/craft-bar-rs/src/ui.rs" 's.btn_player.add_css_class("pausado");'
file_has "bar F25: o colapso total sem mídia (o contêiner inteiro desce sem espaçamento)" "crates/craft-bar-rs/src/ui.rs" 's.btn_player.set_visible(false);'
file_has "bar F25: o quadro INTEIRO chega pela mensagem (ativo ou vazio — o juízo é do state)" "crates/craft-bar-rs/src/ui.rs" 'Media(MediaState),'
file_has "bar F25: o clique esquerdo pede Play/Pause pelo bus" "crates/craft-bar-rs/src/ui.rs" 'pede_bus(&bus, elite_core::MediaCmd::PlayPause);'
file_has "bar F25: o scroll pede Next/Previous pelo bus (a rajada coalescida)" "crates/craft-bar-rs/src/ui.rs" 'acumula_faixa(&acumulado, dy < 0.0, &bus);'
file_has "css F25: a meia-luz do pausado na folha mestra (o contador de era morreu)" "crates/elite-core/assets/theme.css" '#barbox #playerbtn.pausado { opacity: 0.6; }'
file_hasnt "css F25: o label do contador de era MORREU da folha mestra" "crates/elite-core/assets/theme.css" '#playertempo'
file_hasnt "bar F25: o contador de tempo de era MORREU (tempo_da_midia não existe mais)" "crates/craft-bar-rs/src/state.rs" 'tempo_da_midia'
file_has "dump F25: o papel lê o quadro novo (active + status estrito + strings)" "crates/craft-dump-rs/src/lib.rs" 'elite_core::MediaStatus::Stopped => "parada",'
# (f) O BUMP DA DOSE (E41: o pkgrel sobe NO MESMO commit)
file_has "build F25: o molde nomeia a frente 25 no histórico do pkgrel (144→145, lei E41)" ".ci/build.sh" 'F25 (1.0-145) — O PLAYER'

# ═══ F26 (1.0-146) — A AUDITORIA FORENSE DO DUMP-145 (o fechamento
# arquitetural: a tecla morta, o sinal perdido, a fronteira do lock, o
# dconf divergente, o online mentiroso e o papel que não viaja) ═══

# (a) WP-1 · O MENU DA SESSÃO (a regressão F7: o ShowMenu apontava para
#     um elite-sessao que NUNCA foi definido — o W-Escape morto)
file_has "menu F26: o elite-sessao DEFINIDO com as quatro ações (a tecla ganha alvo)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" '<menu id="elite-sessao" label="Sessão">'
file_has "menu F26: o bloco 5 do root REFERENCIA o elite-sessao (zero duplicação: <menu id/>)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" '<menu id="elite-sessao" />'
file_has "rc F26: o comentário do W-S-d fala o binário VIVO (craft-dock-rs)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'craft-dock-rs, o binário Rust'
file_hasnt "rc F26: o comentário legado do craft-dock-gui MORREU do rc" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'dock NATIVA (craft-dock-gui)'
file_has "dock F26: o sinal casa o COMM (pkill -x — o argv[0] do spawn pelo nome nunca casou a âncora)" "$AIROOTFS/usr/local/bin/craft-dock" 'pkill -USR1 -x craft-dock-rs'
file_hasnt "dock F26: a âncora de path de era MORREU (nunca casava o cmdline real do daemon)" "$AIROOTFS/usr/local/bin/craft-dock" 'pkill -USR1 -f'
file_has "rc F26→v170.1: o alias de era A-F11/A-Return segue MORTO do comentário do XWayland (a voz única de W-f/F11 — os três aliases de era saíram)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'A-F10/A-F11/A-Return de era saíram'

# (b) WP-2 · A FRONTEIRA DO WORKER (a janela do dump: hooks às
#     12:04:23-27, -Rns às 12:04:28 — o lock pisca LIVRE antes do
#     último hook terminar; a transação-mãe segue VIVA)
file_has "hook F26: o pacman-mãe NOMEADO (a caminhada de ancestrais pelo /proc)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'PACMAN_MAE'
file_has "hook F26: o worker herda o pai (o setenv do systemd-run)" "$AIROOTFS/usr/local/bin/elite-post-transaction" '--setenv=ELITE_PACMAN_MAE="$PACMAN_MAE"'
file_has "worker F26: a fronteira COMPLETA (db.lck E o mae_vivo — o comm confere no /proc)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'while { [ -e /var/lib/pacman/db.lck ] || _mae_vivo; }'
file_has "posup v158: só o Bazaar SAI dos rigs vivos pela transação (o gestor único da loja — os DOIS escopos; o Gear Lever é da casa desde a v158)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak uninstall --system --noninteractive io.github.kolunmi.Bazaar'
file_has "posup F26: o quarteto do §10 por chave INDEPENDENTE (a cadeia && de era matava as quatro)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "for _f3_par in 'color-scheme|prefer-dark' 'gtk-theme|Adwaita-dark'"

# (c) WP-3 · O ELITE-CLEAN SEM MORTE NO MEIO (as guardas set -e + a
#     política única de cache + a higiene de pacotes centralizada na dose)
file_has "clean F26: a srun do coredump COM guarda (o set -e nunca mata o motor)" "$AIROOTFS/usr/local/bin/elite-clean" 'coredump(s) velho(s) apagado(s)" || true'
file_has "clean F26: a srun de /var/tmp COM guarda (a fase 1 nunca morre no meio)" "$AIROOTFS/usr/local/bin/elite-clean" 'Cores velhas de /var/tmp"; } || true'
file_has "clean F26: a política ÚNICA de cache (-rk1 — a mesma do --post-update e da dose)" "$AIROOTFS/usr/local/bin/elite-clean" 'if srun paccache -rk1 2>/dev/null; then'
file_hasnt "clean F26: o -rk2 de era MORREU (etapa que não vestia a política de ninguém)" "$AIROOTFS/usr/local/bin/elite-clean" 'srun paccache -rk2'
file_has "clean v174: caches Chromium/Chrome são removidos apenas com os processos fechados" "$AIROOTFS/usr/local/bin/elite-clean" 'Chromium/Chrome cache: PULADO (navegador aberto)'
file_has "clean v174: a limpeza Chromium/Chrome limita-se às pastas temporárias" "$AIROOTFS/usr/local/bin/elite-clean" 'for _name in Cache "Code Cache" GPUCache; do'
file_has "clean F26: o gtk-3.0/gtk-4.0 NA varredura .bak (o resíduo F24 colhido)" "$AIROOTFS/usr/local/bin/elite-clean" '"$_fb_h/.config/gtk-3.0" "$_fb_h/.config/gtk-4.0"'
file_hasnt "clean F26: a instalação de pacote MORREU da limpeza (a dose é a dona da higiene)" "$AIROOTFS/usr/local/bin/elite-clean" 'pacman -S --noconfirm --needed blueman'
file_hasnt "clean F26: a lista parcial de remoção MORREU (polkit-gnome/network-manager-applet → elite-dose)" "$AIROOTFS/usr/local/bin/elite-clean" 'for pkg in polkit-gnome network-manager-applet'

# (d) WP-4 · O ESPELHO DCNF × INI (a divergência Catppuccin × Adwaita-dark)
file_has "tune F26: o bloco apenso fala Adwaita-dark (o espelho F24 dos settings.ini)" "$AIROOTFS/usr/local/bin/elite-tune" "gsettings set org.gnome.desktop.interface gtk-theme 'Adwaita-dark'"
file_hasnt "tune F26: o Catppuccin de era MORREU do bloco do escuro (o dconf jamais diverge)" "$AIROOTFS/usr/local/bin/elite-tune" "gtk-theme 'Catppuccin-Mocha-Standard-Mauve-Dark'"
file_has "heal F26: o predicado da casa ALARGADO (o fóssil v2 SEM cabeçalho ganha juízo — quem lança binário da casa é entrega da casa)" "$AIROOTFS/usr/local/bin/elite-heal-sessao" '_ca_casa'

# (e) WP-6 · O ONLINE QUE SEGUE O LINK VIVO (o dump: 'offline' com o
#     enp7s0 routable e o rádio desligado pela barra)
file_has "rede F26: o fio é EXIGÊNCIA de online (routable — o par do --any)" "$AIROOTFS/etc/systemd/network/10-wired.network" 'RequiredForOnline=routable'
file_has "rede F26: o drop-in neutralizador do fio veste routable (duas camadas, um veredito)" "$AIROOTFS/etc/systemd/network/20-ethernet.network.d/90-elite-f2.conf" 'RequiredForOnline=routable'
file_has "rede F26→v183: o wait-online veste --any com CAMINHO ABSOLUTO (o 203/EXEC de era morre — o binário vive em /usr/lib/systemd)" "$AIROOTFS/etc/systemd/system/systemd-networkd-wait-online.service.d/10-elite-any.conf" 'ExecStart=/usr/lib/systemd/systemd-networkd-wait-online --any'
file_has "build F26: o override do wait-online VIAJA no pacote (o staging do files/)" ".ci/build.sh" 'systemd-networkd-wait-online.service.d/10-elite-any.conf'
file_has "udev F26→v159: a SATA veste o juiz DEVTYPE=disk (o espelho da regra NVMe de cima)" "$AIROOTFS/etc/udev/rules.d/60-elite-iosched.rules" 'ENV{DEVTYPE}=="disk", KERNEL=="sd*[a-z]|mmcblk[0-9]*"'

# (f) WP-7 · O CRAFT-DUMP v3 FORENSE (o repo, o inteiro, a seção nova)
file_has "dump F26: o repo detectado em TRÊS camadas (ELITE_REPO, rev-parse do cwd, caminhos padrão)" "crates/craft-dump-rs/src/main.rs" '"git", "rev-parse", "--show-toplevel"'
file_has "dump F26: o modo --forense nasce (as seções [1]-[9] passam a ser da casa)" "crates/craft-dump-rs/src/main.rs" 'fn modo_forense()'
file_has "dump F26: o arquivo INTEIRO no papel forense (a lei v3 — zero truncamento)" "crates/craft-dump-rs/src/main.rs" 'fn forense_arquivo('
file_has "dump F26: a seção NOVA de Filesystem & Snapshots (findmnt/subvolumes/snapper/snap-pac)" "crates/craft-dump-rs/src/main.rs" 'FILESYSTEM & SNAPSHOTS'

# (g) O JUIZ CRUZADO (a tecla morta nunca mais nasce — núcleo, porteira
#     e papel do rig)
file_has "juiz F26: menus_cruzam no núcleo (ShowMenu × menu-id, os DOIS arquivos JUNTOS)" "crates/craft-tools/src/audit.rs" 'pub fn menus_cruzam'
file_has "juiz F26: o verbo menu-xcheck no CLI do juiz" "crates/craft-tools/src/bin/craft-audit.rs" '"menu-xcheck" => cmd_menu_xcheck(&resto),'
file_has "porteira F26: a fase 4 contrata o cruzamento (o juiz de casa na 40-compositor)" "tests/phases/40-compositor.sh" 'menu-xcheck "$MENU" "$RC"'
file_has "dump F26: o veredito de XML ganha o CRUZAMENTO (o papel curto também fala)" "crates/craft-dump-rs/src/main.rs" 'menus_cruzam(&menu_txt, &rc_txt)'

# (i) WP-8 · O JUIZ RESSUSCITADO (a causa raiz da CI verde-com-buraco: o
#     prebuild de era corria cargo DA RAIZ — sem manifest nenhum — e
#     morria calado no 2>/dev/null; o juiz NUNCA subiu: o log da run 610
#     @ 1.0-145 nomeia o pulo com o rust INSTALADO no container)
file_has "porteira F26: o prebuild do juiz veste o --manifest-path do workspace (o build de era morria calado da raiz)" "tests/run-tests.sh" '--manifest-path crates/Cargo.toml -p craft-tools'
file_has "juiz F26: o fóssil FALSO do craft-logout MORRE (ele é o encerrar ordeiro VIVO — o fóssil de E143 era o menu craft-power)" "crates/craft-tools/src/audit.rs" 'CRAFT-LOGOUT SAI DA LISTA'

# ═══ F27 (1.0-147) — O DOSSIÊ V2 (os gestos completos, o foco confiável,
# o verbo de verdade e o escuro nativo de ponta a ponta) ═══

# (a) WP-1 · O SIGABRT DA DOCK MORRE DE VEZ (o core de 20:15:33: o
#     arraste por IDENTIDADE pura — o índice volátil sai do estado — e
#     o pânico de produção deixa EVIDÊNCIA antes do abort)
file_has "dock F27: o pânico deixa EVIDÊNCIA no dock.log antes do abort (o core nunca mais morre calado)" "crates/craft-dock-rs/src/ui.rs" 'PÂNICO NA DOCK'
file_has "bar F27: o pânico deixa EVIDÊNCIA no bars.log antes do abort (o mesmo cinto da dock)" "crates/craft-bar-rs/src/ui.rs" 'PÂNICO NA BARRA'
file_has "dock F27→F33: a reordenação nasce DERIVADA da identidade (o did é o endereço — o índice volátil morre no estado)" "crates/craft-dock-rs/src/main.rs" 'pub fn reordena_por_drop'
# F32 — O CONTRATO DE ERA MORREU COM O MOTION (a derivação por position()
#     do botão armado virou a IDENTIDADE pura do reordena_por_drop):
#     "dock F27: o motion deriva o alvo pelo position() do botão armado" [crates/craft-dock-rs/src/ui.rs: s.pins.iter().position(|row| row.button == btn)]
file_hasnt "dock F27: o campo arrasto_alvo MORREU do estado (nenhum índice guardado sobrevive à remontagem)" "crates/craft-dock-rs/src/ui.rs" 'arrasto_alvo'
file_has "dock F27: o MEIO abre nova janela (o verbo do item do menu, sem abrir o menu)" "crates/craft-dock-rs/src/ui.rs" '2 => on_right_antigo(&st, &act),'
file_has "dock F27: o scroll do ícone alterna as janelas do app (o anel do clique ao contrário)" "crates/craft-dock-rs/src/ui.rs" 'fn on_scroll_app'
file_has "sock F27: o anel ao contrário nasce puro (cycle_prev — a contracara do scroll)" "crates/craft-dock-rs/src/sock.rs" 'pub fn cycle_prev'
file_has "dock F27: o menu fala o plural honesto (o verbo encerra TODAS as janelas do app)" "crates/craft-dock-rs/src/ui.rs" '"Fechar janela(s)"'
file_has "dock F27: o tooltip dos pins ensina os QUATRO gestos do ponteiro" "crates/craft-dock-rs/src/ui.rs" 'meio: nova janela · scroll: alternar janelas'
file_has "dock F27: o --help conta o meio e o scroll de sempre" "crates/craft-dock-rs/src/main.rs" 'meio: nova janela do app (F27)'
file_hasnt "dock F27: o --help de era do meio-que-encerra MORREU" "crates/craft-dock-rs/src/main.rs" 'meio: encerra'

# (b) WP-2 · O FOCO CONFIÁVEL DA JANELA ISOLADA DO PLAYER (o trace do
#     dossiê: o clique só fazia o Raise — a mídia na janela isolada
#     nunca recebia foco)
file_has "mpris F27: o título da faixa é a PRIMEIRA passada da escada de foco (a janela isolada)" "crates/elite-daemon/src/mpris.rs" 'fn titulo_selecionado'
file_has "mpris F27: a passada do título veste antes da identidade do app" "crates/elite-daemon/src/mpris.rs" 'A PASSADA DO TÍTULO'
file_has "mpris F27: o título curto demais NÃO prova nada (o juízo pede prova mínima)" "crates/elite-daemon/src/mpris.rs" 't.chars().count() > 3'

# (c) WP-4 · A GAVETA DESCE EM TODA ATIVAÇÃO (o relato do dono: o
#     Alt+Tab deixa a janela no fundo com o overlay na frente)
file_has "daemon F27→v178: TODA ativação veste o FECHO UNIVERSAL (o E150 alarga da transição para o evento — e v178 soma os cards e o painel do swaync à lista)" "crates/elite-daemon/src/wayland.rs" 'TODA ativação de toplevel veste'

# (d) WP-3 → F28 · A GRAMÁTICA DE CENTRALIZAÇÃO DE VERDADE (nem o
#     Center de era NEM o MoveToCenter da F27 moram no léxico do labwc
#     0.20.3 — o journal da 1.0-147 provou o segundo fóssil com
#     'Invalid action' ×8; a forma documentada é o MoveTo com os alias)
file_has "rc F28: a gramática canônica MoveTo x=center veste no mestre (o verbo de verdade do labwc-config(5))" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<action name="MoveTo" x="center" y="center" />'
file_hasnt "rc F28: o MoveToCenter da F27 MORREU do mestre (o fóssil provado pelo journal ×8)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<action name="MoveToCenter" />'
file_hasnt "rc F28: o Center de era MORREU do mestre (nunca foi ação — a regra inerte)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<action name="Center" />'
file_has "rc F28→F35: o cabeçalho nomeia a frente (o perfil viaja datado — a v2.1 é a dose da base híbrida)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'PERFIL ELITE (v2.1)'
file_has "posup F28: a migração cobre as DUAS lendas (Center E MoveToCenter → MoveTo x=center)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 's|<action name="MoveToCenter" */ *>|<action name="MoveTo" x="center" y="center" />|g'
file_has "posup F28: a migração escreve ATÔMICA (mktemp no MESMO dir + mv -f rename)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'mktemp "${_f28_rc%/*}/.elite-f28.XXXXXX"'
file_has "posup F28: o fsync antes do rename (a lei da escrita atômica)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'sync -f "$_f28_tmp"'
file_has "posup F28: o backup é DATADO (um por carimbo — idempotência de papel)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'bak-elite-f28-$_f28_carimbo'
file_has "posup F28→F30: o papel FINAL valida no JUIZ SEMÂNTICO (craft-audit labwc-actions — a lição do no-op: o juízo semântico veste o fim da F29-a, o intermediário só o bem-formado)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'craft-audit labwc-actions'
file_has "posup F28: a porta juiz-f28 da CI (o rig de mentira da fase 45)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'juiz-f28'
file_has "audit F28: o juiz nativo fala o léxico (ACOES_INVALIDAS com os dois fósseis)" "crates/craft-tools/src/audit.rs" '"Center", "MoveToCenter",'
file_has "audit F28: o verbo CLI labwc-actions existe (a CI e o posup leem o MESMO juiz)" "crates/craft-tools/src/bin/craft-audit.rs" '"labwc-actions" =>'

# (e) WP-5 · O ESCURO NATIVO DE PONTA A PONTA (o root, o flatpak, o §10
#     do autostart fóssil e a unificação do dconf)
file_has "posup F27: o F22-c alinha o Adwaita-dark (o Catppuccin de era divergia do settings.ini)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "'gtk-theme Adwaita-dark'"
file_hasnt "posup F27: o Catppuccin do F22-c MORREU do post-upgrade (o dconf jamais diverge do ini)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'Catppuccin-Mocha-Standard-Mauve-Dark'
file_has "posup F27: o /root/.config/gtk-3.0 ganha os confs da casa (o gparted abre escuro)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_f27_rconf /root/.config/gtk-3.0/settings.ini'
file_has "posup F27: o /root/.config/gtk-4.0 espelha (apps GTK4 de manutenção)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_f27_rconf /root/.config/gtk-4.0/settings.ini'
file_has "posup F27: o /root/.config/qt6ct veste a paleta (o btrfs-assistant abre escuro)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_f27_rconf /root/.config/qt6ct/qt6ct.conf'
file_has "posup F27: o marcador genérico da casa guarda o personalizado (a gramática do rice)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "_f27_marca='^# entregue por'"
file_has "root-gui F27: a QT_QPA_PLATFORMTHEME veste de LEI no braço root (o Qt lê o conf escuro)" "$AIROOTFS/usr/local/bin/elite-root-gui" '"QT_QPA_PLATFORMTHEME=qt6ct" "$ALVO"'
file_has "root-gui F27: a porta sem papel também veste a lei do Qt escuro" "$AIROOTFS/usr/local/bin/elite-root-gui" 'exec env GDK_BACKEND=x11 QT_QPA_PLATFORMTHEME=qt6ct'
file_has "posup F27: o §10 entra APPEND-ONLY no autostart fóssil (o grep na porta — idempotente)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'cat /tmp/elite-f27-bloco10 >> "$_f27_as"'
file_has "posup F27: o flatpak veste o GTK_THEME do tema NATIVO (override --user idempotente)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'flatpak override --user --env=GTK_THEME=Adwaita-dark'

# (f) WP-6 · OS TOOLTIPS CONTAM TODOS OS GESTOS (bateria com estado,
#     bluetooth com scroll, player com o foco da janela)
file_has "bar F27: o tooltip da bateria com o ESTADO (a pureza na state — a porta dos testes)" "crates/craft-bar-rs/src/state.rs" 'pub fn tooltip_bateria'
file_has "bar F27: o tooltip do bluetooth ligado fala o SCROLL de sempre (o dinâmico herdou a dívida)" "crates/craft-bar-rs/src/ui.rs" 'desligar · scroll: conectar o último pareado'
file_has "bar F27→v157: o belt veste o tooltip da bateria VIVA a cada rodada (o nome IMPORTADO — o módulo é irmão no crate; cap · cabo · WATT · EPP na mesma respirada)" "crates/craft-bar-rs/src/ui.rs" 'btn.set_tooltip_text(Some(&tooltip_bateria('
file_has "bar F27: o tooltip do player promete o foco da janela (a escada do título)" "crates/craft-bar-rs/src/state.rs" 'Dir.: focar a janela do player'

# (g) O BUMP DA DOSE (E41: o pkgrel sobe NO MESMO commit)
file_has "build F28: o molde nomeia a frente 28 no histórico do pkgrel (147→148, lei E41)" ".ci/build.sh" 'F28 (1.0-148) —'
file_has "build v184.0: o pkgrel 184.0 da dose (Lotes 2/3/4 da auditoria — lei E41 no mesmo commit)" ".ci/build.sh" 'pkgrel=186.0'
# F31 — O CARIMBO DA DOSE NASCE DO CARGO (a lição do dump-150: o banner
# 'craft-bar-rs 1.0.147 no ar' com o pacote 1.0-150 — o literal de F17
# mentia para sempre; a barra veste a MESMA lei da dock F28: env!)
file_has "bar F31: o VERSION nasce do CARGO (o literal que jurava 1.0.147 morre)" "crates/craft-bar-rs/src/main.rs" 'VERSION: &str = env!("CARGO_PKG_VERSION")'
file_has "bar v184: o Cargo.toml veste o carimbo da dose (1.0.184)" "crates/craft-bar-rs/Cargo.toml" 'version = "1.0.185"'
file_has "dock v184: o carimbo da dose acompanha (1.0.184 — o banner do dock.log nasce DAQUI)" "crates/craft-dock-rs/Cargo.toml" 'version = "1.0.185"'

# ═════════════════════════════════════════════════════════════════════
# F31 — OS CONTRATOS DA FRENTE 31 (as 7 frentes do dump-elite-150)
# ═════════════════════════════════════════════════════════════════════

# (h1) F2 — O SIGABRT DO craft-osd (os DOIS coredumps do dump: o
#      is_supported de era corria em main ANTES do gtk_init — o macro
#      assert do gtk4-layer-shell veste pânico, o panic=abort veste
#      SIGABRT e TODO print da sessão nascia morto). O contrato: o
#      juízo de camada vive DENTRO do activate (a ordem da barra/dock)
file_has "osd F31: o juízo de camada vive NO ACTIVATE (depois do startup — o GTK já nasceu)" "crates/craft-tools/src/bin/craft-osd.rs" 'if !gtk4_layer_shell::is_supported() {'
file_has "osd F31: o pânico deixa EVIDÊNCIA no papel antes do abort (a lei da barra/dock)" "crates/craft-tools/src/bin/craft-osd.rs" 'PÂNICO NO OSD'
file_has "osd F31: a região de entrada vazia veste NO REALIZE (o realize manual de era era no-op sem superfície)" "crates/craft-tools/src/bin/craft-osd.rs" 'win.connect_realize'
file_has "osd F31: a SONDA DO SOQUETE em main (o WAYLAND_DISPLAY quebrado também é queda honesta exit 0 — o GTK termina o programa no gtk_init falho SEM volta ao Rust; o connect de UnixStream SEM GTK nenhum)" "crates/craft-tools/src/bin/craft-osd.rs" 'fn socket_wayland_vivo()'

# (h2) F4 — O FECHO UNIVERSAL DOS OVERLAYS (o verbo no protocolo, o
#      handler no daemon, a porta CLI — TODO item de menu que abre
#      janela veste a porta antes)
file_has "core F31→v186: o verbo FechaOverlays no protocolo do bus veste exceto_pid (quem fecha livra o autor)" "crates/elite-core/src/lib.rs" 'exceto_pid: Option<u32>,'
file_has "daemon F31→v178→v186: o nucleo veste o FECHO UNIVERSAL com exceto_pid/cards/painel (gaveta + cards + painel do swaync)" "crates/elite-daemon/src/nucleo.rs" 'crate::fecha_overlays_da_casa(exceto_pid, cards, painel);'
file_has "daemon F31: a porta CLI 'elite-daemon overlays' (o menu.xml veste antes do lance)" "crates/elite-daemon/src/main.rs" 'Some("overlays") =>'

# (h3) F6 — NENHUM CLIENTE DA CASA SEGURA O TECLADO DO JOGO (a lição do
#      Alt+Tab em tela cheia: o retorno ao jogo devolve 100% do input —
#      o Exclusive prende o palco da sessão inteira e a casa JURA que
#      nenhum binário de casa veste)
_excl=0
while IFS= read -r _linha_kb; do
    case "$_linha_kb" in *Exclusive*) _excl=$((_excl + 1)) ;; esac
done < <(grep -rn 'set_keyboard_mode' crates/craft-bar-rs/src crates/craft-dock-rs/src crates/craft-tools/src crates/craft-portal-chooser/src 2>/dev/null)
if [ "$_excl" -eq 0 ]; then
    t_ok "camadas F31: NENHUM cliente layer-shell da casa veste KeyboardMode::Exclusive (o input volta AO jogo no Alt+Tab)"
else
    t_fail "camadas F31: zero Exclusive nos clientes da casa" "$_excl ocorrência(s) de Exclusive no set_keyboard_mode"
fi
unset _excl _linha_kb
_kb_n=0
while IFS= read -r _linha_kb; do
    _kb_n=$((_kb_n + 1))
done < <(grep -rn 'KeyboardMode::None\|KeyboardMode::OnDemand' crates/craft-bar-rs/src crates/craft-dock-rs/src crates/craft-tools/src crates/craft-portal-chooser/src 2>/dev/null)
if [ "$_kb_n" -ge 5 ]; then
    t_ok "camadas F31: os clientes da casa falam None/OnDemand ($_kb_n sítios — a gramática de sempre)"
else
    t_fail "camadas F31: os clientes falam None/OnDemand" "só $_kb_n sítios (a barra/dock/osd/menus/pick — o conjunto esperado é ≥5)"
fi
unset _kb_n _linha_kb

# (h4) F3 — A AUTOLIMPEZA DO DOCK-PIN + A MESA QUE SOBREVIVE AO DAEMON
file_has "dock F31: a poda de fósseis do PAPEL roda em TODA remontagem (arranque·vigia·fixar)" "crates/craft-dock-rs/src/ui.rs" 'poda_fosseis_pins'
file_has "daemon F31: a mesa corrente veste PAPEL no runtime tmpfs (o trio renasce sem amnésia)" "crates/elite-daemon/src/workspace.rs" 'elite/desk'
file_has "daemon F31: TODO caminho que muda a mesa persiste (define·pulo·aprendizado)" "crates/elite-daemon/src/workspace.rs" 'fn persiste(n: u32)'

# (h5) F5 — OS GALPÕES DE ÍCONE DO FLATPAK NO TEMA DA DOCK (o cinto do
#      IconTheme::add_search_path além da busca em arquivo de sempre)
file_has "dock F31: os galpões de ícone de flatpak --user no IconTheme do display" "crates/craft-dock-rs/src/ui.rs" 'add_search_path'

# (h6) F7 — O TEMA GRUB DO CRIADOR + O TEMA GTK4 REAL
file_has "packages F31→v162: o boot LIMPO (o archcraft-grub-theme aposentou — nenhum tema de boot viaja; o gpu-screen-recorder do seletor do portal entra)" "elite/packages.add" 'gpu-screen-recorder'
if grep -q '^archcraft-grub-theme$' elite/packages.add 2>/dev/null; then
    t_fail "packages v153: o tema de fábrica do criador NÃO mora mais na ISO (a casa veste o próprio)" "linha archcraft-grub-theme ainda viva no packages.add"
else
    t_ok "packages v153: o tema de fábrica do criador APOSENTOU da ISO (o elite-system embarca o tema da casa)"
fi
file_has "build F31→v162: NENHUM tema GRUB viaja (o depends sem o tema de fábrica do criador; v156: o cliphist aposentou com o W-v; v162: o 9-slice também saiu)" ".ci/build.sh" 'inotify-tools rtkit wl-clipboard power-profiles-daemon)'
file_has "build F31: o repo [archcraft] no AMBIENTE DE BUILD (o belt/makepkg resolvem o tema)" ".ci/build.sh" '[archcraft]'
file_has "posup v162: a dose regera o menu restaurado (o mkconfig da lei E130 — o original do criador ou o padrão limpo)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'grub v162: grub-mkconfig rodou'
file_has "gtk F31: o tema GTK4 REAL é o Adwaita (o sufixo -dark é GTK3-ism sem tema no disco)" "elite/airootfs/etc/skel/.config/gtk-4.0/settings.ini" 'gtk-theme-name=Adwaita'
file_has "gtk F31: a guarda de legibilidade das abas no escuro (o texto segue o fg da janela)" "elite/airootfs/etc/skel/.config/gtk-4.0/gtk.css" 'color: @window_fg_color;'

# (h7) F7a — O ISOLAMENTO CABO×WI-FI DO DIREITO DA BARRA (o botão fala
#      SÓ com o meio que veste — o net-mode decide o alvo)
file_has "bar F31: o juízo do direito é do MEIO SELECIONADO (isolamento estrito)" "crates/craft-bar-rs/src/state.rs" 'pub fn alvo_meio('
file_has "bar F31→F33: a escada de ícone da rede (o primeiro nome que o tema TEM veste — o □ morre)" "crates/craft-bar-rs/src/state.rs" 'pub fn candidatos_icone_rede('
file_has "bar F33: o OFFLINE veste o glifo PRÓPRIO em qualquer meio (network-offline-symbolic na frente da escada — o cabo morto nunca mais veste o glifo de vivo)" "crates/craft-bar-rs/src/state.rs" 'network-offline-symbolic'
file_has "bar F33: o render confia na CADEIA DE QUEDA do GTK (use_fallback — o tema → hicolor → Adwaita; o has_icon de era MENTIA sobre o render)" "crates/craft-bar-rs/src/ui.rs" 'set_use_fallback(true)'
file_has "bar F33: o OFFLINE é o PRIMEIRO juízo da escada (o estado desligado veste antes do meio — o mapa offline não depende do scroll)" "crates/craft-bar-rs/src/state.rs" 'if e == EstadoRede::Desligado {'
file_has "daemon F33: a REVALIDAÇÃO pós-sono (o censo forçado publica mesmo sem mudança — o ícone cinza de sempre morre)" "crates/elite-daemon/src/network.rs" 'pub fn revalida_pos_sono'
file_has "daemon v172: a rede tenta uma segunda revalidação apenas após 3s" "crates/elite-daemon/src/main.rs" 'for intervalo_ms in [0u64, 3_000]'
file_has "daemon v172: a segunda sondagem depende do primeiro resultado" "crates/elite-daemon/src/main.rs" 'if pronta {'
file_hasnt "daemon v172: o carimbo de despertar não aciona censo em paralelo" "crates/elite-daemon/src/main.rs" 'ultimo-despertar'
file_has "core F33: o verbo CensoRede no fio (a barra pede, o daemon sonda — o único ouvidor de rede é o daemon, a lei E200)" "crates/elite-core/src/lib.rs" 'CensoRede'
file_hasnt "bar v172: a barra não duplica o censo de rede no despertar" "crates/craft-bar-rs/src/ui.rs" 'arma_vigia_despertar'
file_has "bar F31→F33: o render da rede consulta o tema VIVO pela escada" "crates/craft-bar-rs/src/ui.rs" 'fn veste_icone_rede('

# ══ F32 (1.0-152) → F33 (1.0-153 · Frente 33) — O ARRASTE IN-PROCESS: ══
# ══ o GestureDrag de 8px (o DnD externo era descartado pelo labwc),  ══
# ══ o feedback de inserção e a ordem que veste o papel preservando o ══
# ══ cabeçalho e o hint ══

# (a) O GESTO IN-PROCESS (o limiar é DA CASA — o clique curto JAMAIS
#     vira arraste, o direito segue menu, o meio segue nova janela:
#     um gesto por botão, zero protocolo Wayland no caminho)
file_has "dock F33: o guard local do drag no release (o gesto virado drag JAMAIS é verbo de clique)" "crates/craft-dock-rs/src/ui.rs" 'if arrastando.get() || st.borrow().arrasto_ativo.get()'

# (b) O JUÍZO PURO (a porta dos testes — os contratos unitários da dose)
file_has "dock F32→F33: o juízo do ANTES/DEPOIS no ponteiro (a metade esquerda do alvo veste ANTES — a fronteira é ANTES, zero jitter)" "crates/craft-dock-rs/src/main.rs" 'pub fn drop_antes'
file_has "dock F32→F33: a reordenação POR IDENTIDADE pura (origem/alvo por did — None é o drop honesto de nada a escrever)" "crates/craft-dock-rs/src/main.rs" 'pub fn reordena_por_drop'
file_has "dock F33: o teste do LIMIAR (a hipotenusa de 8px arma — 7.99 nunca arma)" "crates/craft-dock-rs/src/main.rs" 'fn f33_o_limiar_de_8px_arma_o_arraste_e_nao_o_clique'
file_has "dock F33: o teste do ALVO pelo ponteiro (as metades e as bordas da geometria viva)" "crates/craft-dock-rs/src/main.rs" 'fn f33_o_alvo_do_arraste_julga_as_metades_e_as_bordas'
file_has "dock F33: o teste do alvo SEM vizinho (None honesto — o pin solitário não escreve)" "crates/craft-dock-rs/src/main.rs" 'fn f33_o_alvo_do_arraste_sem_vizinho_e_none_honesto'
file_has "dock F33: o teste do FIM DO GESTO (o drag_end alimenta o drop e o papel sobrevive com comentário e hint)" "crates/craft-dock-rs/src/main.rs" 'fn f33_o_fim_do_arraste_alimenta_o_drop_e_o_papel_sobrevive'
file_has "dock F32→F33: o teste do drop no próprio lugar (None — zero escrita idempotente)" "crates/craft-dock-rs/src/main.rs" 'fn f32_o_drop_no_proprio_lugar_e_zero_escrita'
file_has "dock F32→F33: o teste da PERSISTÊNCIA (comentário de cabeçalho e hint da 2ª coluna sobrevivem ao drop)" "crates/craft-dock-rs/src/main.rs" 'fn f32_a_persistencia_do_drop_preserva_comentarios_e_hint'

# (c) O DROP VESTE A CASA (a memória NO MESMO frame + o papel atômico)
file_has "dock F32→F33: o drop veste a memória e o papel (aplica_drop: a Vec nova por identidade + a persistência atômica)" "crates/craft-dock-rs/src/ui.rs" 'fn aplica_drop'
file_has "dock F32→F33: o feedback de INSERÇÃO veste a costura (o helper do motion de sempre)" "crates/craft-dock-rs/src/ui.rs" 'fn veste_feedback_drop'
file_has "dock F33: a pílula remontada sob o gesto NÃO escreve (a memória velha nunca veste)" "crates/craft-dock-rs/src/ui.rs" 'a pílula remontou sob o gesto'

# (d) A LINGUAGEM VISUAL (a barra mauve na costura do alvo — SEM reflow)
file_has "css F32: a classe de INSERÇÃO .drop-before na folha mestra (a barra mauve à esquerda do alvo)" "crates/elite-core/assets/theme.css" '#dockbox button.drop-before'
file_has "css F32: a classe de INSERÇÃO .drop-after na folha mestra (a barra mauve à direita do alvo)" "crates/elite-core/assets/theme.css" '#dockbox button.drop-after'
file_hasnt "css F32: a classe .arrastando de era NÃO volta (o grab caseiro morreu — a folha mestra segue viva)" "crates/elite-core/assets/theme.css" '#dockbox button.arrastando'
file_hasnt "css F32: o pulso da pílula de era NÃO volta (o DnD do toolkit entrega o fim sempre)" "crates/elite-core/assets/theme.css" '#dockbox.pulso'

# ══ F33 (1.0-153 · Frente 33) — A FORENSE DO PRE-v153 EM CONTRATOS: as ══
# ══ seis curas comprovadas (menu que abre janela, arraste da dock, ícone ══
# ══ da rede + pós-sono, moldura do imv, enterro do fuzzel + seletor ══
# ══ nativo, tema GRUB próprio) e os ajustes finais da auditoria v153 ══

# (a) O MENU QUE ABRE JANELAS (a forense: o Execute do labwc NÃO corre
#     por sh — o g_shell_parse_argv do spawn_async_no_shell COLAVA o ';'
#     no verbo 'overlays;' e o elite-daemon morria rc=2 em porta
#     desconhecida: janela NENHUMA nascia. A forma provada do W-w veste)
file_hasnt "menu v156: o ponto-e-vírgola CRU fora de aspas MORREU (o parser do labwc NÃO é shell — a ferida da forense F31)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" 'command="elite-daemon overlays; '
file_hasnt "menu v156: o wrapper sh -c da F33 MORREU do mestre (a forense do dump-v155: os 13 itens que o carregavam FALHAVAM em silêncio — só os DIRETOS abriam)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" "command=\"sh -c 'elite-daemon overlays"
file_hasnt "menu v156: o Terminal NÃO expande variável (o argv puro entrega a palavra LITERAL — o foot da casa é o terminal)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" "TERMINAL:-foot"
file_has "menu v156: o Terminal veste o foot DIRETO (UM comando + SEUS argumentos — a execução direta é a lei)" "$AIROOTFS/etc/skel/.config/labwc/menu.xml" '<action name="Execute" command="foot" />'
file_has "menu v156: a dose MIGRA o menu de era (as DUAS formas — o ';' cru da F31 E o wrapper sh -c da F33 — viram o command DIRETO)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v156_migra_menu() {'
file_has "menu v156: a migração valida o papel NO JUIZ antes do mv (o xmllint/craft-audit — a migração nunca é desculpa para perder o arquivo)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'xmllint --noout "$_v156m_tmp"'
file_has "menu v156: a migração casa o ${TERMINAL:-foot} de era COM as entidades &quot; (a forma REAL da F31/F33 — exec &quot;${TERMINAL:-foot}&quot;)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v == "exec &quot;${TERMINAL:-foot}&quot;"'

# (b) A MOLDURA OBRIGATÓRIA DOS VISUALIZADORES (o print do dono: o imv
#     padrão nascia SEM titlebar, SEM borda, SEM botões — o cliente
#     Wayland que não negocia xdg-decoration fica NU no labwc)
file_has "rc F33: o imv veste a MOLDURA da casa (serverDecoration no primeiro mapa)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<windowRule identifier="imv*" serverDecoration="yes" />'
file_has "rc F33: o swayimg veste a MESMA moldura (o irmão de visualizador)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<windowRule identifier="swayimg*" serverDecoration="yes" />'
file_exists "imv F33: o config da casa nasce no skel (o par moldura+config da frente 33)" "$AIROOTFS/etc/skel/.config/imv/config"
file_has "imv F33: o fundo escuro da paleta (#11111b — o xadrez de transparência não grita)" "$AIROOTFS/etc/skel/.config/imv/config" 'background = 11111b'
file_has "imv F33: a BARRA DE STATUS legível (o overlay do rodapé na fonte da casa)" "$AIROOTFS/etc/skel/.config/imv/config" 'overlay_text'
file_has "imv F33: o mestre do imv VIAJA NO PACOTE (a paridade /etc/skel dos rigs vivos)" "$BS" 'MOLDE[imv_install]'

# (c) O ENTERRO DO FUZZEL + O SELETOR NATIVO DO PORTAL (a casa não
#     depende mais do launcher de digitação — o pedido de tela veste a
#     pele Elite com o botão de gravação na MESMA janela)
file_has "portal F33→v170.1: o chooser_cmd aponta o seletor NATIVO da casa (ABSOLUTO — o userd de PATH enxuto)" "$AIROOTFS/etc/skel/.config/xdg-desktop-portal-wlr/config" 'chooser_cmd=/usr/local/bin/craft-portal-chooser'
file_has "portal v170.5: o chooser_type=dmenu é o contrato REAL (a perícia do dump 170.4: o default é a corrente queimada wofi/rofi/mew que ignora o chooser_cmd — a stdin de Monitor:/Window: e a stdout da linha escolhida moram no dmenu)" "$AIROOTFS/etc/skel/.config/xdg-desktop-portal-wlr/config" 'chooser_type=dmenu'
if grep -q '^chooser_type=default' "$AIROOTFS/etc/skel/.config/xdg-desktop-portal-wlr/config" 2>/dev/null; then
    t_fail "portal v170.5: o chooser_type=default sobreviveu no skel (a corrente queimada que ignora o chooser_cmd — o journal do dump 170.4 nomeou)"
else
    t_ok "portal v170.5: zero chooser_type=default no skel do portal"
fi
file_exists "chooser F33: a crate do seletor nasce (Rust+GTK4, a pele da casa)" "crates/craft-portal-chooser/src/main.rs"
file_has "chooser F33: o gravador de tela no SELETOR (o gpu-screen-recorder da mesma janela)" "crates/craft-portal-chooser/src/main.rs" 'gpu-screen-recorder'
file_has "chooser F33: a crate veste o workspace da casa" "crates/Cargo.toml" '"craft-portal-chooser"'
file_has "chooser F33: o binário COMPILA no pacote (a mesma fila dos irmãos Rust)" "$BS" 'craft-portal-chooser'
file_has "chooser F33: o mestre do config do portal VIAJA NO PACOTE (a paridade herda)" "$BS" 'MOLDE[portalconf_install]'
# (o launcher ausente do packages.add e do skel é o JUIZ `launcher-morto` do bloco F34 abaixo — a regra #2)
file_hasnt "launcher F33: o BIND C-A-space MORREU com o launcher (a gaveta do W-a é a porta única; o comentário narra a morte — história é história)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'key="C-A-space"'
file_absent "launcher F33: o skel NÃO planta a pasta do launcher de era (config de fantasma é história)" "$AIROOTFS/etc/skel/.config/fuzzel"
file_has "launcher F33: o enterro no $HOME VIVO tem voz (a faxina da dose colhe o config de era)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'ENTERRADO'
file_has "launcher F33: o censista de família não lista o morto (o craft-dump segue a verdade)" "crates/craft-dump-rs/src/main.rs" 'FAMILIA_FULL'

# (d) UM DONO POR CHAVE SYSCTL (a forense: o performance.conf VIVO
#     carregava APENDIDAS as chaves do gaming — vm.max_map_count e
#     kernel.unprivileged_userns_clone idênticas às do mestre da F16)
file_hasnt "sysctl v153: o vm.max_map_count NÃO mora no performance (o dono é o gaming da F16)" "$AIROOTFS/etc/sysctl.d/99-elite-performance.conf" '^vm.max_map_count'
file_hasnt "sysctl v153: o userns_clone NÃO mora no performance (um dono por chave)" "$AIROOTFS/etc/sysctl.d/99-elite-performance.conf" '^kernel.unprivileged_userns_clone'
file_has "sysctl v153: o gaming é o MESTRE do runtime de jogo (as duas chaves moram SÓ aqui)" "$AIROOTFS/etc/sysctl.d/99-elite-gaming.conf" 'vm.max_map_count = 1048576'
file_has "sysctl v153: a DEDUP da dose (toda chave do gaming sai do performance com backup e voz)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'SAÍRAM do 99-elite-performance.conf'
file_has "sysctl v153: a DEDUP da vigia (a transação cruza os DOIS confes entre si — o juiz conf↔kernel nunca viu o duplo dono)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'A VIGÍLIA ENTRE OS DOIS CONFES'

# (e) O TIL LITERAL MORRE NOS environment(5) (a regra invulnerável da
#     v153: variáveis lidas diretamente pelo labwc recebem caminhos
#     ABSOLUTOS já expandidos — o login materializa o de usuário)
file_hasnt "env v153: o skel NÃO carrega til literal (a linha BASE veste os galpões de sistema absolutos)" "$AIROOTFS/etc/skel/.config/labwc/environment" 'XDG_DATA_DIRS=~'
file_has "env v153: o LOGIN materializa o caminho absoluto de usuário (o bloco 11 REESCREVE a linha do environment da casa)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 's|^XDG_DATA_DIRS=.*|XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:'
file_has "env v153: a migração da dose escreve o $HOME DE CADA USUÁRIO (o caminho expandido — nunca o til de era)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'XDG_DATA_DIRS=$_f31_h1/.local/share/flatpak/exports/share:'
file_has "env v153: o mestre do environment VIAJA NO PACOTE (a paridade /etc/skel herda a linha sem til)" "$BS" 'elite/labwc/environment'

# (f) O POLIMENTO DA AUDITORIA (o blueman X11 calado no boot Wayland, o
#     typo BATEMEM morto e os .bak-elite-* residuais virando pó)
file_has "blueman v153: o bloco 10b desarma o GameControllerWakelock no arranque (o plugin é X11-only)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'GameControllerWakelock'
file_has "blueman v153: a dose desarma o plugin no HOME VIVO (o gsettings no contexto do dono, o bus vivo de sempre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'plugin-list do blueman'
file_hasnt "usb v153: o typo BATEMEM morreu (o papel fala BATEM)" "$AIROOTFS/usr/lib/systemd/system-sleep/elite-resume-usb" 'BATEMEM'
file_has "usb v153: o veredito correto BATEM vive (a foto do pré-sono confere)" "$AIROOTFS/usr/lib/systemd/system-sleep/elite-resume-usb" 'presente BATEM'
file_has "bak v153: a limpeza dos backups residuais (os .bak-elite-* viram pó quando o principal está íntegro no juiz)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'COLHIDO(S)'
file_has "bak v153: o principal ÍNTEGRO é o juiz da limpeza (o xmllint da pasta antes do rm)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'xmllint --noout "$_v153_f"'

# (g) A PARIDADE /etc/skel ↔ A CASA (o invariant da v153: TODO usuário
#     novo herda a arquitetura viva — o skel de era cede o lugar)
file_has "skel v153: a paridade renova o skel da casa (o marcador é o juiz — skel do dono é intocado)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'A PARIDADE /etc/skel'
file_has "skel v153: a paridade NASCE o imv e o portal AUSENTES-APENAS (o par de novos da frente 33)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/etc/skel/.config/xdg-desktop-portal-wlr/config'
file_has "skel v153→v154: o enterro do config do launcher de era no skel (a casa não planta o que não tem binário)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'rm -rf /etc/skel/.config/fuzzel'

# ══════════════════════════════════════════════════════════════════════════
# F34 (1.0-154) · O SELETOR UNIVERSAL + OS PACOTES OFICIAIS + A FAXINA ═══
# ══════════════════════════════════════════════════════════════════════════

# (a) O MODO --pauta DO CRAFT-PORTAL-CHOOSER (a MESMA janela #portalwin)
file_has "chooser F34→v167: o verbo --pauta (o nome novo do seletor de lista — a era do nome de era morreu) veste a CLI (a stdin é a lista — a janela de sempre do portal)" "crates/craft-portal-chooser/src/main.rs" 'Some("--pauta")'
file_has "chooser F34: o TSV da casa (rótulo<TAB>valor<TAB>ícone<TAB>subtítulo) é o contrato do parser" "crates/craft-portal-chooser/src/main.rs" 'pub fn parse_pauta(papel: &str) -> Vec<ItemPauta>'
file_has "chooser F34: o filtro FUZZY sem acento (a subsequência da pauta em Rust — sem GTK)" "crates/craft-portal-chooser/src/main.rs" 'pub fn casa_fuzzy(texto: &str, filtro: &str) -> bool'
file_has "chooser F34: o filtro casa por rótulo, VALOR e subtítulo" "crates/craft-portal-chooser/src/main.rs" 'pub fn item_casa(item: &ItemPauta, filtro: &str) -> bool'
for fl in '--prompt' '--placeholder' '--lines' '--width' '--index'; do
    file_has "chooser F34: a flag $fl é julgada ANTES de qualquer GTK (exit 2 na errada)" "crates/craft-portal-chooser/src/main.rs" "\"$fl\""
done
file_has "chooser F34: o cancelar é o exit 1 limpo (stdout vazia)" "crates/craft-portal-chooser/src/ui.rs" 'Some(Acao::Cancelou) | None => std::process::exit(1)'
file_has "chooser F34: a escolha devolve o VALOR (ou o rótulo) — nunca uma stdout vazia" "crates/craft-portal-chooser/src/main.rs" 'pub fn escolha_pauta(itens: &[ItemPauta], idx: usize, index: bool) -> Option<String>'
file_has "chooser F34: o PageUp/PageDown e o Tab andam a lista pelo teclado" "crates/craft-portal-chooser/src/ui.rs" 'Key::Page_Up'
file_has "chooser F34: o hover do mouse move o .selecionado (a primeira classe do touchpad)" "crates/craft-portal-chooser/src/ui.rs" 'EventControllerMotion'
file_has "chooser F34: a rolagem é cinética (o touchpad suave)" "crates/craft-portal-chooser/src/ui.rs" 'set_kinetic_scrolling(true)'
file_has "chooser F34: a janela segue a MESMA #portalwin do portal (a pele da casa em UM card)" "crates/craft-portal-chooser/src/ui.rs" 'win.set_widget_name("portalwin")'
file_has "chooser F34: o título da janela veste o prompt do chamador" "crates/craft-portal-chooser/src/ui.rs" '"Seletor — Archcraft Elite"'
file_has "chooser F34: a fonte dos subtítulos e do prompt vive na folha mestra" "crates/elite-core/assets/theme.css" '#portalwin label.subtitulo'
file_has "chooser v184: o carimbo da dose (1.0.184)" "crates/craft-portal-chooser/Cargo.toml" 'version = "1.0.185"'
file_has "chooser F34: o protocolo do portal segue INTACTO (a linha ESCOLHIDA verbatim na stdout)" "crates/craft-portal-chooser/src/main.rs" 'pub fn parse_linhas_portal'
file_has "chooser v172: o sufixo do portal só sai quando é um hash hexadecimal de 32 caracteres" "crates/craft-portal-chooser/src/main.rs" 'fn tira_hash_portal'
file_has "chooser v172: foot, Meet, Qalculate! e Hydra casam o título contra o snapshot vivo" "crates/craft-portal-chooser/src/main.rs" 'v172_janela_escolhida_do_portal_casa_titulo_no_snapshot_vivo'
file_has "release v172.0: o registro das correções da Auditoria B existe" "docs/releases/1.0-172.0.md" 'Release `elite-system 1.0-172.0`'
file_has "chooser F34: o botão de gravação do portal segue vivo" "crates/craft-portal-chooser/src/main.rs" 'pub fn inicia_gravacao'

# (b) O WRAPPER FINO elite-select (as três portas)
SEL="$AIROOTFS/usr/local/bin/elite-select"
file_exists "elite-select: o wrapper nasce no overlay do pacote" "$SEL"
file_has "elite-select: o bin é bash da casa" "$SEL" '#!/usr/bin/env bash'
file_has "elite-select v174: áudio abre o mixer nativo" "$SEL" 'exec pwvucontrol'
file_has "elite-select v170.4: a instância única mora NO popover (o pidfile elite/craft-popover.pid — o toggle fecha a folha viva)" "crates/craft-portal-chooser/src/main.rs" 'elite/craft-popover.pid'
file_has "elite-select v174: power abre o cartão unificado" "$SEL" 'exec craft-idle menu'
file_hasnt "elite-select v156: a porta clipboard MORREU com o cliphist (o W-v do rc.xml, o watcher do autostart e o verbo aposentaram JUNTO — fechamento da v156)" "$SEL" 'cliphist decode'
file_has "elite-select v174: áudio é delegado ao mixer nativo" "$SEL" 'exec pwvucontrol'
file_hasnt "elite-select v174: não há popover próprio de seleção de áudio" "$SEL" 'aplica-sink'
file_has "elite-select v156: o verbo vol veste o gesto E o craft-osd narra o nome curto junto ao percentual (a cura do dump v156)" "$SEL" 'craft-osd'
file_has "elite-select: o help é o verbo seguro (E90 — a descoberta não abre janela)" "$SEL" '-h|--help|uso'
file_hasnt "elite-select: o wrapper NÃO reimplementa gerenciador (o mixers completo é o pwvucontrol oficial; o VOLUME segue pelo wpctl — nunca pelo pactl)" "$SEL" 'set-sink-volume'

# (c) AS DUAS TECLAS DO rc.xml (v2.0)
RC="$AIROOTFS/etc/skel/.config/labwc/rc.xml"
file_has "rc F34→v156: o cabeçalho nomeia a frente (o perfil viaja datado — a v2.1 da v156 narra a morte do W-v)" "$RC" 'v2.1 (v156 · 1.0-156): O W-v MORRE COM O CLIPHIST'
file_hasnt "rc v156: o keybind W-v MORREU do skel (a tecla volta livre — o historiador de clipboard aposentou inteiro)" "$RC" 'key="W-v"'
file_has "rc F34: a tecla XF86PowerOff veste o elite-select power (a energia dos notebooks)" "$RC" '<keybind key="XF86PowerOff">'
file_has "rc F34→v156: o power é DIRETO (a forense do dump-v155 matou o wrapper sh -c — o argv puro, a gaveta desce sozinha no primeiro foco)" "$RC" '<action name="Execute" command="elite-select power" />'
file_hasnt "rc v156: o wrapper de era NÃO volta à tecla de energia (a forense do dump-v155)" "$RC" 'overlays &gt;/dev/null 2&gt;&amp;1; exec elite-select power'
file_hasnt "rc F34: o pipe de era do clipboard MORREU (o craft-pick do W-v é história)" "$RC" 'craft-pick -T Clipboard'
file_has "rc F34: o Super SEGUE na gaveta nativa de apps (W-a é a porta — nada mudou)" "$RC" '<keybind key="W-a">'
file_has "rc F34: o Alt+F1 é a SEGUNDA tecla da mesma gaveta (a convenção freedesktop — teclado sem a tecla Windows)" "$RC" '<keybind key="A-F1">'
file_hasnt "rc F34: nenhum comentário do rc.xml carrega hífen duplo (a integridade XML — o juiz reclama do -- dentro de <!-- -->)" "$RC" 'elite-daemon overlays --' 

# (d) A TECLA DE ENERGIA É DO COMPOSITOR (o logind devolve a tecla)
PK="$AIROOTFS/etc/systemd/logind.conf.d/99-elite-power-key.conf"
file_exists "logind F34: o drop-in veste a ISO" "$PK"
file_has "logind F34: HandlePowerKey=ignore (o default poweroff desligava no primeiro toque)" "$PK" 'HandlePowerKey=ignore'
file_has "logind F34: o MESTRE viaja no belt do pacote" "$AIROOTFS/usr/local/share/elite/logind/99-elite-power-key.conf" 'HandlePowerKey=ignore'
file_has "logind F34: o PKGBUILD instala o mestre no pacote" "$BS" 'MOLDE[logind_install]'
file_has "logind F34: a migração veste o rig vivo ABSENT-ONLY e o logind relê (SIGHUP)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl kill -s HUP systemd-logind'
file_has "logind F34: a migração do rc.xml de era veste as duas teclas (o juiz-f34 é a porta da CI)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'f34_migra_rc /home'
file_has "logind F34: o rc.xml migrado só veste DEPOIS do juiz do XML (o que não parseia não veste)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'xmllint --noout "$_f34_tmp"'
file_has "posup v156: o arranque do W-v de era no rig vivo (o awk engole o keybind inteiro — o bloco de injeção morreu)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/^[ \t]*<keybind key="W-v">/'
file_has "posup v156: a ceifa do cliphist no rig vivo tem porta própria na CI (o juiz-v156)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v156_ceifa_cliphist /home'
file_has "posup v156: o watcher do autostart vivo cai pelo awk do bloco inteiro (o if que fala wl-paste E cliphist)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/wl-paste/ && /cliphist/ { _b = 1; next }'
file_has "posup v156: os fósseis do user manager (cliphist-prune) saem do home herdado" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '"$_v156_u/cliphist-prune.service"'

# (e) OS PACOTES OFICIAIS (os gerenciadores completos — zero caseiro em Rust/GTK4)
for p in pwvucontrol wireplumber blueman iwd iwgtk wl-clipboard gpu-screen-recorder; do
    file_line_exact "packages.add F34: o oficial $p veste a ISO" "$PKG" "$p"
done
file_hasnt "packages v156: o cliphist NÃO volta à ISO (o historiador de clipboard aposentou com o W-v — fechamento)" "$PKG" '^cliphist$'
file_has "depends F34→v156: o wl-clipboard segue no depends (o wl-copy é o carriage do craft-shot e do relógio da barra; o cliphist aposentou — a lei E75.1 encolhe o par ao membro que a casa invoca)" "$BS" 'rtkit wl-clipboard power-profiles-daemon)'
file_has "depends F34: o pwvucontrol e o wireplumber são depends de sempre (o mixer e o wpctl)" "$BS" 'wireplumber libpulse'
file_has "depends F34: o blueman é depends de sempre (o Bluetooth é do pacote oficial)" "$BS" 'xorg-xauth blueman fastfetch'

# (f) A REGRA INVULNERÁVEL #2 — ZERO FUZZEL NO SISTEMA: nenhuma linha de
#     CÓDIGO de pacote, script, keybind, skel, migração ou teste referencia
#     o launcher aposentado (comentário é história; o caminho de faxina
#     ~/.config/fuzzel é a limpeza que a dose faz; o juiz é o lib)
if bash "$REPO/tests/lib/launcher-morto.sh" "$REPO" >"$WORK/launcher-morto.txt" 2>&1; then
    t_ok "F34 regra #2: zero referência de CÓDIGO ao launcher aposentado em todo o sistema (elite/, crates/, tests/, scripts/, .ci/ — só a faxina e a história)"
else
    t_fail "F34 regra #2: zero referência de CÓDIGO ao launcher aposentado" "$(head -8 "$WORK/launcher-morto.txt")"
fi
# a faxina da dose: a pasta de era vira pó (sem backup) e o backup de era sai
file_has "faxina F34: o config do launcher de era no $HOME sai INTEIRO (config de binário morto é fóssil, não dado)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'rm -rf "$_f34_fzdir"'
file_has "faxina F34: o backup de era .bak-elite-f33-* do launcher morto vira pó" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/.config/fuzzel.ini.bak-elite-f33-*'
file_has "faxina F34: a limpeza dos .bak-elite-* alcança a pasta ~/.config/elite (o dock-pins íntegro é o juiz)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '"$_hdir/.config/elite"'
file_has "faxina F34: o mimeapps.list da raiz do ~/.config ganha o juiz do INI" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'craft-audit ini "$_hdir/.config/mimeapps.list"'
file_has "blueman v154: o GameControllerWakelock X11 segue desarmado no arranque" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'GameControllerWakelock'
file_has "grub v154→v159: o GFXMODE veste o AUTO do GOP (o painel 16:10 de era cedeu à moda nativa — o firmware decide)" "$AIROOTFS/usr/local/bin/elite-grub-theme" 'GRUB_GFXMODE="auto"'
file_has "help F34: o mapa fala o seletor universal e o elite-select" "crates/craft-tools/src/lib.rs" '("elite-select",'
file_has "help F34: o mapa fala a tecla de energia do seletor" "crates/craft-tools/src/lib.rs" '("XF86PowerOff",'

# ══════════════════════════════════════════════════════════════════════════
# F35 (1.0-155) — A BASE HÍBRIDA DESKTOP + NOTEBOOK E A CURA DO CANAL
# ══════════════════════════════════════════════════════════════════════════
# (a) A CURA DA RUN #361: o belt do Canal veste o que o depends= pede (a
#     lei E75.1 tem DOIS lados — o F34 vestiu cliphist/wl-clipboard no
#     depends= e o belt de F33 nunca os viu: 'Missing dependencies' com o
#     pacote INTEIRO na árvore). O PAIR é cravado: todo nome do depends=
#     de repo oficial mora no belt do PACKAGES_ONLY.
file_has "belt F35→v156: o cinto do Canal veste o wl-clipboard SEM o cliphist (a run #361 morreu em Missing dependencies — o lado que faltava da E75.1; v156: o historiador aposentou)" "$BS" 'sbctl gnome-keyring inotify-tools rtkit \
        wl-clipboard power-profiles-daemon'
file_has "belt F35→v156: o ramo ISO veste o mesmo par (a lei E75.1 vale nos DOIS ramos)" "$BS" 'sbctl gnome-keyring inotify-tools rtkit wl-clipboard power-profiles-daemon'
file_hasnt "depends F35: o gpu-screen-recorder SAIU do depends (ele é CLI-only, sem .desktop — o optdepends é o posto dele)" "$BS" 'rtkit gpu-screen-recorder cliphist'
file_hasnt "belt v156: o cliphist NÃO veste o cinto do Canal (o depends= perdeu o par de era)" "$BS" 'cliphist wl-clipboard'
file_has "optdepends F35: o gravador é opcional com a voz do porquê" "$BS" "optdepends=('gpu-screen-recorder: os botões Gravar Tela/Gravar Janela do seletor do portal de tela'"
file_has "chooser F35: os botões de gravação nascem só com o gravador NO PATH (a sonda pura)" "crates/craft-portal-chooser/src/main.rs" 'pub fn binario_no_path(binario: &str) -> bool'
file_has "chooser F35: a sonda só conta ARQUIVO EXECUTÁVEL (diretório com o nome não é ferramenta)" "crates/craft-portal-chooser/src/main.rs" 'm.is_file() && m.permissions().mode() & 0o111 != 0'
file_has "chooser F35: o rodapé de gravação segue o optdepends (uma gravação em curso segue com o Parar)" "crates/craft-portal-chooser/src/ui.rs" 'botao_de_gravacao_visivel(gsr_no_path, gravando.is_some())'
file_has "chooser F35→v174: sem o gravador e sem gravação o RODAPÉ não nasce (o optdepends nunca vira texto de diagnóstico — o print do dump-174 fechou o caso)" "crates/craft-portal-chooser/src/ui.rs" 'if opts.is_none() && mostra_gravacao {'
file_absent "pick F35: o binário craft-pick de ERA morre (o wrapper de casa o substitui — o minimalismo Rust/GTK4)" "crates/craft-tools/src/bin/craft-pick.rs"
file_hasnt "pick F35: o [[bin]] craft-pick sai do manifest do craft-tools" "crates/craft-tools/Cargo.toml" 'name = "craft-pick"'
file_hasnt "pick F35: o parser/filtro/instância do pick de era saem do lib.rs (a gramática é do wrapper)" "crates/craft-tools/src/lib.rs" 'parse_pick_args'
file_exists "pick F35: o wrapper de casa nasce em usr/local/bin" "$AIROOTFS/usr/local/bin/craft-pick"
file_hasnt "pick F35: o craft-pick não é mais binário COMPILADO do molde (viaja pelo MANIFEST)" "$BS" 'craft-help|craft-pick|craft-dump'
# (b) O SEGUIDOR DE STREAMS DO DAEMON (a ligação em andamento nunca fica
#     presa na caixinha; o microfone de mesa nunca é tocado)
file_has "daemon F35: o seguidor só age na TROCA de dono do trono (puro — a porta dos testes)" "crates/elite-daemon/src/audio.rs" 'pub fn seguidor_decide(dflt: &str, antes: &str, sinks: &[SinkData]) -> Option<(u32, String)>'
file_has "daemon F35: quem já está no destino não é movido (idempotência)" "crates/elite-daemon/src/audio.rs" 'pub fn inputs_a_mover(inputs: &[SinkInputData], destino: u32) -> Vec<u32>'
file_has "daemon F35: o move-sink-input é o efeito raro por evento (o @DEFAULT_SOURCE@ NUNCA entra)" "crates/elite-daemon/src/audio.rs" '.arg("move-sink-input")'
file_has "daemon F35: a rodada veste o seguidor DEPOIS do juízo e ANTES do snapshot (o antes é o default da rodada anterior)" "crates/elite-daemon/src/audio.rs" 'if let Some((idx, nome)) = seguidor_decide(&dflt, &antes, &sinks)'
file_has "daemon F35: a tecla do rádio é o MESMO Powered do iwd do direito da barra" "crates/elite-daemon/src/main.rs" 'Some("radio") =>'
file_has "daemon F35: o radio lê o quadro de boas-vindas (a foto do rádio viaja no quadro inteiro, F24)" "crates/elite-daemon/src/main.rs" 'Ok(elite_core::BusMsg::Network(rede)) => {'
# (c) O ROTEAMENTO DO WIREPLUMBER (o fone A2DP não cai ao HFP na chamada)
file_exists "wireplumber F35: o conf do skel nasce (o veículo da ISO)" "$AIROOTFS/etc/skel/.config/wireplumber/wireplumber.conf.d/51-elite-audio-routing.conf"
WPC="$AIROOTFS/etc/skel/.config/wireplumber/wireplumber.conf.d/51-elite-audio-routing.conf"
file_has "wireplumber F35: o fone NÃO desce ao HFP por causa da chamada (o microfone de mesa capta)" "$WPC" 'bluetooth.autoswitch-to-headset-profile = false'
file_has "wireplumber F35: o restore-target do stream é calado (quem migra é o seguidor do daemon)" "$WPC" 'node.stream.restore-target = false'
file_has "wireplumber F35: o microfone USB dedicado fica no trono da captação" "$WPC" 'priority.session = 3000'
file_has "wireplumber F35: o loopback do microfone USB nunca é o trono (o regex com o \\. do JSON)" "$WPC" 'alsa_output\\.usb-.*'
file_has "wireplumber F35: o HDMI/DP do monitor desce a 500 (a caixa de sempre vence)" "$WPC" 'alsa_output\\.pci-.*\\.hdmi-.*'
file_has "wireplumber F35: o MESTRE viaja no pacote" "$BS" 'files/usr/local/share/elite/wireplumber/51-elite-audio-routing.conf'
file_has "wireplumber F35: o PKGBUILD o instala" "$BS" 'MOLDE[wireplumber_install]'
file_has "wireplumber F35: a paridade /etc/skel nasce do mestre" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/etc/skel/.config/wireplumber/wireplumber.conf.d/51-elite-audio-routing.conf'
file_has "wireplumber F35: o lar do dono recebe ABSENT-ONLY" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'if [ ! -e "$_f35_wp" ] && [ -f /usr/local/share/elite/wireplumber/51-elite-audio-routing.conf ]'
# (d) O AUTO-MUTE DA ALSA (o fone P2 corta a saída traseira)
file_has "alsa F35: toda placa com o controle veste Enabled (o driver sem o switch pula em silêncio)" "$AIROOTFS/usr/local/bin/elite-tune" 'sset '"'"'Auto-Mute Mode'"'"' Enabled'
file_has "alsa F35: o alsactl store persiste para o alsa-restore do boot" "$AIROOTFS/usr/local/bin/elite-tune" 'run alsactl store'
file_has "alsa F35: a certificação mostra o estado do auto-mute por placa" "$AIROOTFS/usr/local/bin/elite-tune" 'alsa_automute_estado'
file_has "alsa F35: o firstboot veste o auto-mute" "$AIROOTFS/usr/local/bin/elite-tune" 'alsa_automute iso'
file_has "alsa F35: o interativo veste o auto-mute" "$AIROOTFS/usr/local/bin/elite-tune" 'alsa_automute graft'
# (e) OS JOGOS XWayland (a moldura deslocava a janela 1920x1080)
RC="$AIROOTFS/etc/skel/.config/labwc/rc.xml"
file_has "rc F35→v170.1: o steam_app_* nasce em TELA CHEIA sem o serverDecoration E sem o veto (o ToggleFullscreen do compositor no primeiro mapa)" "$RC" '<windowRule identifier="steam_app_*"><action name="ToggleFullscreen" /></windowRule>'
# v161 — O *.exe DEIXA DE SER JOGO DEDICADO (o dump-profundo-v160 provou a
# splash 400x150 do RobloxStudioBeta.exe PRESA em tela cheia: a regra
# genérica de era morre, a tela cheia automática fica SÓ do steam_app_*)
file_has "rc v161: o *.exe veste a DECORAÇÃO NORMAL da casa (serverDecoration — título, X e redimensionamento livres)" "$RC" '<windowRule identifier="*.exe" serverDecoration="yes" />'
file_has "rc v170.1: a regra dos jogos veste SEM o veto (o nascimento em tela cheia segue, a geometria volta ao jogo)" "$RC" '<windowRule identifier="steam_app_*"><action name="ToggleFullscreen" /></windowRule>'
file_hasnt "rc v161: o *.exe NÃO nasce mais em tela cheia automática (a splash 400x150 deixa de ser armadilha)" "$RC" 'identifier="*.exe" ignoreConfigureRequest'
file_hasnt "rc v161: o ToggleFullscreen NÃO volta à regra genérica *.exe (só o Steam/Proton dedica)" "$RC" 'identifier="*.exe" ignoreConfigureRequest="yes"><action name="ToggleFullscreen"'
file_hasnt "rc F35: o serverDecoration NÃO volta às regras dos jogos" "$RC" 'steam_app_*" serverDecoration="yes"'
file_hasnt "rc v170.1: o veto NÃO casa com nenhuma regra viva do mestre (só a história nos comentários)" "$RC" 'ignoreConfigureRequest="yes"><action name="ToggleFullscreen"'
file_has "migra v170.1: a dose veste os rigs vivos (a regra de era sai do veto)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v1701_jogos_sem_veto /home'
file_has "migra v170.1: o backup único da migração dos rigs" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '.bak-elite-v1701'
file_has "migra F35: a dose veste o rc.xml vivo (o juiz-f35 é a porta da CI)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'f35_migra_rc /home'
file_has "migra F35: o backup único da migração" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '.bak-elite-f35'
file_has "migra F35: a porta da CI para o rig de mentira" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'juiz-f35'
file_has "dump F35: o xwininfo do craft-dump (a geometria REAL da janela X11)" "crates/craft-dump-rs/src/main.rs" '&["xwininfo", "-root", "-tree"]'
file_has "dump F35: o parser do xwininfo é std-only e testado" "crates/craft-dump-rs/src/lib.rs" 'pub fn parse_xwininfo_tree(papel: &str) -> Vec<JanelaX11>'
file_has "dump F35: a tela cheia fora da âncora é o réu nomeado" "crates/craft-dump-rs/src/lib.rs" 'pub fn tela_cheia_fora_da_ancora(j: &JanelaX11) -> bool'
file_has "dump F35: o DISPLAY do XWayland resolve do chão" "crates/craft-dump-rs/src/lib.rs" 'pub fn display_no_dir(dir: &std::path::Path) -> Option<String>'
file_line_exact "packages F35: o xorg-xwininfo veste a ISO (a perícia das janelas XWayland)" "$PKG" 'xorg-xwininfo'
# (f) A BASE HÍBRIDA: o chassi é do HARDWARE (zero hardcode de máquina)
file_exists "chassi F35: o juiz do chassi nasce" "$AIROOTFS/usr/local/bin/elite-chassi"
file_has "chassi F35: os tipos DMI portáteis (8/9/10/11/14/31/32 — SMBIOS)" "$AIROOTFS/usr/local/bin/elite-chassi" '8|9|10|11|14|31|32) printf '"'"'notebook\n'"'"'; exit 0 ;;'
file_has "chassi F35: a bateria é a segunda testemunha (o DMI mente; o kernel não)" "$AIROOTFS/usr/local/bin/elite-chassi" 'compgen -G "$R/sys/class/power_supply/BAT*"'
file_has "tune F35: o LACT veste pela FUNÇÃO ÚNICA nos dois caminhos (notebook sem dGPU não veste)" "$AIROOTFS/usr/local/bin/elite-tune" 'if (( NOTEBOOK )) && (( ! DGPU )); then'
file_has "tune F35: a coordenação com o CoolerControl nomeia os dois donos da ventoinha" "$AIROOTFS/usr/local/bin/elite-tune" 'coordena_ventoinhas'
file_has "tune F35: o DEEP só onde é NATIVO (o default do firmware entre colchetes)" "$AIROOTFS/usr/local/bin/elite-tune" "grep -q '\[deep\]' /sys/power/mem_sleep"
file_has "tune F35: o deep migado numa máquina [s2idle] SAI com voz" "$AIROOTFS/usr/local/bin/elite-tune" 'mem_sleep_default=deep SAIU'
file_has "tune F35: o zram da casa é min(ram, 8192) MiB zstd" "$AIROOTFS/usr/local/bin/elite-tune" '(( ZMB > 8192 )) && ZMB=8192'
file_has "tune F35: o swappiness 180 e o page-cluster 0 são do ÚNICO dono (99-elite-performance.conf)" "$AIROOTFS/etc/sysctl.d/99-elite-performance.conf" 'vm.page-cluster = 0'
file_hasnt "sysctl F35: um dono por chave — o swappiness NÃO mora no gaming" "$AIROOTFS/etc/sysctl.d/99-elite-gaming.conf" 'vm.swappiness'
file_has "dose F35: o power-profiles-daemon alterna pelo chassi na transação" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'systemctl enable --now power-profiles-daemon.service'
file_exists "udev F35: a regra do perfil pelo cabo (o evento do power_supply é o relógio — zero polling)" "$AIROOTFS/etc/udev/rules.d/99-elite-power.rules"
file_has "udev F35→v157: a mudança da tomada chama o elite-daemon cabo PRIMEIRO e o elite-perfil-energia (fallback sem sessão) DEPOIS" "$AIROOTFS/etc/udev/rules.d/99-elite-power.rules" 'ENV{POWER_SUPPLY_TYPE}=="Mains", RUN+="/usr/local/bin/elite-daemon cabo", RUN+="/usr/local/bin/elite-perfil-energia"'
file_has "energia F35: na bateria é power-saver, na tomada balanced" "$AIROOTFS/usr/local/bin/elite-perfil-energia" 'if [ "$_no_cabo" = "1" ]; then perfil=power-saver; else perfil=balanced; fi'
file_has "stage F35: o notebook veste o power-profiles-daemon desde a instalação" "$AIROOTFS/usr/local/bin/elite-install-stage" 'systemctl enable power-profiles-daemon.service'
file_has "stage F35: o DEEP nativo no instalador (o notebook [s2idle] preserva o sono)" "$AIROOTFS/usr/local/bin/elite-install-stage" "grep -q '\[s2idle\]' /sys/power/mem_sleep"
file_has "dose F35: o DEEP nativo na dose (o deep colado numa máquina [s2idle] sai)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "grep -q '\[s2idle\]' /sys/power/mem_sleep"
file_has "build F35: as DUAS regras da base híbrida viajam no pacote" "$BS" 'files/etc/udev/rules.d/99-elite-touchpad.rules'
# (g) O TOUCHPAD E AS TECLAS Fn
file_has "rc F35: o touchpad ganha a regra própria (a categoria do libinput — zero hardcode de máquina)" "$RC" '<device category="touchpad">'
file_has "rc F35: tap, rolagem natural, o clique na digitação e o meio" "$RC" '<disableWhileTyping>yes</disableWhileTyping>'
file_has "rc F35: a tecla do touchpad veste o elite-touchpad" "$RC" '<keybind key="XF86TouchpadToggle">'
file_has "rc F35: a tecla do rádio veste o elite-daemon radio" "$RC" '<keybind key="XF86WLAN">'
file_has "rc F35→v156: o touchpad é DIRETO (o argv puro — zero wrapper sh -c)" "$RC" '<action name="Execute" command="elite-touchpad toggle" />'
file_has "rc F35→v156: o rádio é DIRETO (o argv puro — zero wrapper sh -c)" "$RC" '<action name="Execute" command="elite-daemon radio" />'
file_has "rc F35→v157: o brilho desce a passos de 5% pela porta elite-brightness (o passo é do script — PASSO=5)" "$RC" 'command="elite-brightness up"'
file_has "rc v156: as teclas de volume vestem o elite-select vol DIRETO (o OSD narra o nome da saída junto ao percentual)" "$RC" '<action name="Execute" command="elite-select vol raise" />'
file_hasnt "rc v156: o swayosd-client de era sai das teclas de volume (o OSD da casa narra QUAL saída está falando)" "$RC" 'swayosd-client --output-volume'
file_has "elite-select v156: o wpctl é a queda honesta do volume (a MESMA fonte do daemon e da barra — mora DENTRO do verbo vol)" "$SEL" 'set-volume -l 1.5'
file_has "barra v156: o OSD do volume no gesto (o nome curto da saída junto ao percentual — o craft-osd narra o scroll e o mudo)" "crates/craft-bar-rs/src/ui.rs" 'fn osd_volume'
file_hasnt "rc F35: o pactl de era sai do teclado" "$RC" 'pactl set-sink-volume'
file_has "rc F35: o environment segue SEM til (a regra invulnerável v153)" "$AIROOTFS/etc/skel/.config/labwc/environment" 'XDG_DATA_DIRS=/usr/local/share:/usr/share:/var/lib/flatpak/exports/share'
file_hasnt "rc F35: nenhum til literal" "$AIROOTFS/etc/skel/.config/labwc/environment" 'XDG_DATA_DIRS=~'
file_has "touchpad F35: o grab do evdev é o mecanismo (o labwc 0.20 não oferece o toggle)" "$AIROOTFS/usr/local/bin/elite-touchpad" '--grab'
file_has "touchpad F35: o dispositivo é do udev (ID_INPUT_TOUCHPAD — o nome da marca nunca é hardcode)" "$AIROOTFS/usr/local/bin/elite-touchpad" 'ID_INPUT_TOUCHPAD=1'
file_has "touchpad F35: o uaccess abre a ACL do assento" "$AIROOTFS/etc/udev/rules.d/99-elite-touchpad.rules" 'TAG+="uaccess"'
file_line_exact "packages F35: o evtest veste a ISO (o grab do touchpad)" "$PKG" 'evtest'
file_line_exact "packages F35: o power-profiles-daemon veste a ISO (o notebook hígido)" "$PKG" 'power-profiles-daemon'
file_line_exact "packages F35: o brightnessctl segue na ISO (as teclas Fn do brilho)" "$PKG" 'brightnessctl'
# (h) A HIGIENE DA SESSÃO: o ícone do LXQt no arquivo presente sem tema
file_has "lxqt F35: o lxqt.conf presente SEM icon_theme ganha o Papirus-Dark (o Oxygen do fallback morre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'icon_theme=Papirus-Dark NASCEU no lxqt.conf'
file_has "coolercontrol F35: a dose NOMEIA a disputa coolercontrold × LACT" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'DOIS donos da mesma ventoinha'
# (i) A REGRA INVULNERÁVEL #2 SEGUE (zero launcher morto no sistema)
if bash "$REPO/tests/lib/launcher-morto.sh" "$REPO" >"$WORK/launcher-morto-f35.txt" 2>&1; then
    t_ok "F35 regra #2: zero referência de CÓDIGO ao launcher aposentado depois da frente"
else
    t_fail "F35 regra #2: zero launcher aposentado" "$(head -8 "$WORK/launcher-morto-f35.txt")"
fi

# ══ v157 (E42) — O CALAMARES INTELIGENTE: btrfs @ layout, ABNT2, chassi ════
CUSTV157="elite/fragments/elite-customize.sh"
STAGE157="$AIROOTFS/usr/local/bin/elite-install-stage"
STAGE157X="$AIROOTFS/usr/local/bin/elite-install-stage"
file_has "v157 customize: o layout btrfs nomeado da casa nasce no partition.conf (E42)" "$CUSTV157" 'btrfsSubvolumes:'
for _v157_sv in '@' '@home' '@log' '@pkg' '@snapshots'; do
    file_has "v157 Calamares: o subvolume $_v157_sv no partition.conf do customize (E42)" "$CUSTV157" "subvolume: \"$_v157_sv\""
done
file_has "v157 Calamares: o @snapshots é montado em /.snapshots (o endereço do snapper/grub-btrfsd)" "$CUSTV157" 'mountPoint: /.snapshots'
file_has "v157 Calamares: o bloco btrfsSubvolumes de era é SUBSTITUÍDO, nunca duplicado (duas chaves de topo = a última cala a primeira)" "$CUSTV157" '/^btrfsSubvolumes:/{skip=1; next}'
file_has "v157 Calamares: o ext4 segue como opção (o default muda no E5f, o seletor nunca é removido)" "$CUSTV157" 'defaultFileSystemType:  "btrfs"'
file_line_exact "v157 teclado: o vconsole do live é ABNT2 (KEYMAP=br-abnt2 — o tty do live e a base do keyboard)" "$AIROOTFS/etc/vconsole.conf" 'KEYMAP=br-abnt2'
file_hasnt "v157 teclado: o vconsole NUNCA força NumLock (o estado da tecla é do hardware/dono)" "$AIROOTFS/etc/vconsole.conf" 'numlock'
file_has "v157 teclado: o 00-keyboard.conf do live nasce br/abnt2 (a pré-seleção do módulo keyboard do Calamares passa pelo localed)" "$CUSTV157" 'Option "XkbLayout" "br"'
file_has "v157 teclado: o seletor interativo segue intacto (o módulo reescreve o arquivo no alvo pela escolha)" "$CUSTV157" 'o módulo keyboard reescreve este arquivo no alvo'
file_line_exact "v157 idioma: o live de fábrica é pt_BR.UTF-8 (E31 — a pré-seleção do módulo locale)" "$AIROOTFS/etc/locale.conf" 'LANG=pt_BR.UTF-8'
file_has "v157 stage: o FILESYSTEM do alvo decide a pilha de snapshot (findmnt na raiz)" "$STAGE157" 'findmnt -no FSTYPE "$ROOT"'
file_has "v157 stage: btrfs mantém snapper + snap-pac + grub-btrfs + btrfs-assistant (--needed, idempotente)" "$STAGE157" 'pacman -S --needed --noconfirm snapper snap-pac grub-btrfs btrfs-assistant'
file_has "v157 stage: ext4/xfs REMOVE grub-btrfs + snap-pac do alvo (rollback é lei do btrfs)" "$STAGE157" 'pacman -Rns --noconfirm grub-btrfs snap-pac'
file_has "v157 stage: as units de snapshot nascem desligadas no alvo sem btrfs" "$STAGE157" 'grub-btrfsd.service snapper-timeline.timer snapper-cleanup.timer'
file_has "v157 stage: a entrada morta 'Snapshots' SAI do menu do labwc no alvo sem btrfs" "$STAGE157" '/<item label="Snapshots">'
file_has "v157 stage: a remoção do pacman recusada FICA com voz (o juiz dos dependentes é o pacman)" "$STAGE157" 'dependentes vivos do pacman'
file_has "v157 stage: o elite-chassi decide o par do notebook (brightnessctl + upower + alsa-ucm-conf)" "$STAGE157" 'pacman -S --needed --noconfirm brightnessctl upower alsa-ucm-conf'
file_has "v157 stage: o desktop perde o par do notebook (upower + alsa-ucm-conf saem do alvo)" "$STAGE157" 'pacman -Rns --noconfirm upower alsa-ucm-conf'
file_has "v157 stage: o chassi é o juiz de sempre (BAT*/DMI — nunca hardcode de máquina)" "$STAGE157" 'elite-chassi >/dev/null 2>&1'
file_line_exact "v157 packages: o upower viaja na ISO (a política de bateria do notebook)" "$PKG" 'upower'
file_line_exact "v157 packages: o alsa-ucm-conf viaja na ISO (o UCM dos codecs de notebook)" "$PKG" 'alsa-ucm-conf'
file_has "v157 rtw89: o knob ASPM L1/L1ss do módulo (RTL8852BE/BS em Ryzen)" "$STAGE157" 'options rtw89_pci disable_aspm_l1=y disable_aspm_l1ss=y'
file_has "v157 rtw89: a detecção é pelo PCI vendor/device (10ec:b852 e família) + lsmod de queda" "$STAGE157" 'lspci -nn'
file_has "v157 rtw89: o modprobe.d nasce em /etc/modprobe.d/99-elite-rtw89.conf do alvo" "$STAGE157" '99-elite-rtw89.conf'
file_hasnt "v157 PROIBIDO: intel_idle.max_cstate=0 nunca entra no stage (knob de pânico)" "$STAGE157" 'intel_idle.max_cstate'
file_hasnt "v157 PROIBIDO: processor.max_cstate=0 nunca entra no stage (knob de pânico)" "$STAGE157" 'processor.max_cstate'
file_hasnt "v157 PROIBIDO: firmware-sof-signed desnecessário nunca entra no stage" "$STAGE157" 'firmware-sof-signed'
file_has "v157→v159 grub: o GFXMODE do stage veste o AUTO (a moda nativa do GOP — zero degrau rígido x32)" "$STAGE157" "'GRUB_GFXMODE=auto'"
# a prova funcional do awk do E42: o bloco de era sai INTEIRO e as outras chaves ficam
_v157_pc="$WORK/partition-e42.conf"
printf '%s\n' 'mountPoint: /' 'defaultFileSystemType:  "btrfs"' 'btrfsSubvolumes:' '    - mountPoint: /' '      subvolume: "@"' '    - mountPoint: /home' '      subvolume: "@home"' 'btrfsSubvolumesOptions: {}' 'defaultPartitionTableType: [ "gpt", "msdos" ]' > "$_v157_pc"
awk '/^btrfsSubvolumes:/{skip=1; next} skip && /^[A-Za-z]/{skip=0} !skip' "$_v157_pc" > "$_v157_pc.out"
if ! grep -q 'subvolume:' "$_v157_pc.out" && grep -q '^btrfsSubvolumesOptions: {}' "$_v157_pc.out" && grep -q '^defaultPartitionTableType:' "$_v157_pc.out" && grep -q '^defaultFileSystemType:' "$_v157_pc.out"; then
    t_ok "v157 E42: o awk substitui o bloco btrfsSubvolumes de era INTEIRO e preserva as outras chaves do partition.conf"
else
    t_fail "v157 E42: o awk do partition.conf" "$(cat "$_v157_pc.out" | tr '\n' '|')"
fi
unset _v157_pc _v157_sv CUSTV157 STAGE157

# ══ v157 (E43) — O PERFIL UNIVERSAL DE NOTEBOOK: EPP AMD/Intel pelo cabo ══
GAME157="crates/elite-daemon/src/game.rs"
POWER157="$AIROOTFS/usr/local/bin/elite-power"
RC157S="$AIROOTFS/etc/skel/.config/labwc/rc.xml"
file_has "v157 core: o verbo PerfilCabo viaja no fio do bus (o udev chama a porta cabo)" "crates/elite-core/src/lib.rs" 'PerfilCabo,'
file_has "v157 daemon: o despacho do PerfilCabo no núcleo" "crates/elite-daemon/src/nucleo.rs" 'BusReq::PerfilCabo => crate::game::cabo()'
file_has "v157 daemon: o juízo PURO do cabo (notebook/tomada/pct → perfil; desktop = None)" "$GAME157" 'pub fn perfil_do_cabo(notebook: bool, na_tomada: bool, pct: u8) -> Option<(PowerProfile, bool)>'
file_has "v157 daemon: a crítica é SÓ abaixo de 25%" "$GAME157" 'Some((PowerProfile::Economy, pct < 25))'
file_has "v157 daemon: o modo do cabo (bateria = balance_power · low; economia = power)" "$GAME157" 'pub fn modo_do_cabo(ativo: bool, perfil: PowerProfile, critico: bool)'
file_has "v157 daemon: a leitura do /sys é universal (BAT* OU chassi DMI {8,9,10,14,31} — o elite-chassi em Rust)" "$GAME157" '"8" | "9" | "10" | "14" | "31"'
file_has "v157 daemon: a tomada é o online do Mains (o evento do cabo pelo sysfs)" "$GAME157" '"Mains" =>'
file_has "v157 daemon: o arranque nasce NO CABO no notebook (nada de balanceado cego na bateria)" "$GAME157" 'le_cabo().and_then(|(nb, t, pct)| perfil_do_cabo(nb, t, pct))'
file_has "v157 daemon: a aplicação usa o modo do cabo (CRITICO no estado vivo)" "$GAME157" 'let modo = modo_do_cabo(ativo, perfil, CRITICO.load(Ordering::SeqCst));'
file_has "v157 daemon: a mão do dono zera a crítica (a economia manual é a de sempre)" "$GAME157" 'CRITICO.store(false, Ordering::SeqCst);'
file_has "v157 daemon: o jogo ativo SEMPRE manda no cabo" "$GAME157" 'assert_eq!(modo_do_cabo(true, p, c), "jogo");'
file_has "v157 daemon: o desktop é no-op honesto com voz" "$GAME157" 'o cabo não veste nada (no-op honesto, v157)'
file_hasnt "v157 daemon: ZERO platform_profile no caminho do EPP" "$GAME157" '/sys/firmware/acpi/platform_profile'
file_has "v157 CLI: a porta cabo varre /run/user/<uid>/elite/bus.sock (o udev não tem sessão)" "crates/elite-daemon/src/main.rs" '.join("elite").join("bus.sock")'
file_has "v157 CLI: a porta cabo manda o PerfilCabo e espera o Ack" "crates/elite-daemon/src/main.rs" 'cli.send_req(elite_core::BusReq::PerfilCabo)'
file_has "v157 CLI: a porta cabo está no usage" "crates/elite-daemon/src/main.rs" 'cabo = v157 — A PORTA DO CABO'
file_has "v157 power: o modo bateria veste balance_power + DPM low (o meio termo do amd-pstate-epp E do intel_pstate)" "$POWER157" 'bateria)      GOV=schedutil;   DPM=low;  EPP=balance_power ;;'
file_has "v157 power: o help lista o modo bateria" "$POWER157" 'modo bateria:'
file_has "v157 udev: a tomada chama o elite-daemon cabo (o dono do EPP é o daemon da sessão)" "$AIROOTFS/etc/udev/rules.d/99-elite-power.rules" 'RUN+="/usr/local/bin/elite-daemon cabo"'
file_has "v157 udev: o add da BAT* também pede o cabo ao daemon" "$AIROOTFS/etc/udev/rules.d/99-elite-power.rules" 'ENV{POWER_SUPPLY_TYPE}=="Battery", RUN+="/usr/local/bin/elite-daemon cabo"'
file_has "v157 ppd: com sessão viva o elite-perfil-energia é o no-op (dois donos do mesmo EPP = corrida)" "$AIROOTFS/usr/local/bin/elite-perfil-energia" 'sessão viva no bus — o elite-daemon cabo veste o perfil (v157)'
# ── o wake-guard: a tampa/teclado/botão ACORDAM, o USB externo NÃO ──
ACPI157="$AIROOTFS/usr/local/bin/elite-acpi-wakeup"
file_has "v157 wake-guard: a allowlist mantém LID PS2K PWRB SLPB (a tampa e o teclado do notebook acordam a máquina)" "$ACPI157" 'MANTEM="PWRB SLPB PBTN PS2K LID"'
file_has "v157 wake-guard: o XHC/USB externo segue DESARMADO (o mouse esquecido não acorda o notebook na mochila)" "$ACPI157" 'XHC'
LD157="$AIROOTFS/usr/local/share/elite/laptop/50-elite-laptop.logind.conf"
UP157="$AIROOTFS/usr/local/share/elite/laptop/50-elite-laptop.upower.conf"
file_line_exact "v157 logind: fechar a tampa suspende" "$LD157" 'HandleLidSwitch=suspend'
file_line_exact "v157 logind: na tomada a tampa também suspende" "$LD157" 'HandleLidSwitchExternalPower=suspend'
file_line_exact "v157 logind: com monitor externo (dock) a mesa segue viva" "$LD157" 'HandleLidSwitchDocked=ignore'
file_line_exact "v157 upower: a política em porcentagem" "$UP157" 'UsePercentageForPolicy=true'
file_line_exact "v157 upower: 20% é o aviso" "$UP157" 'PercentageLow=20.0'
file_line_exact "v157 upower: 5% é a crítica" "$UP157" 'PercentageCritical=5.0'
file_line_exact "v157 upower: 2% dispara a ação" "$UP157" 'PercentageAction=2.0'
file_line_exact "v157 upower: a ação é o desligamento limpo (PowerOff)" "$UP157" 'CriticalPowerAction=PowerOff'
file_has "v157 build: os mestres do laptop viajam no pacote (install -m644 no belt)" "$BS" 'MOLDE[laptop_install]'
file_has "v157 build: os mestres do laptop saem com o pacote" "$BS" 'MOLDE[laptop_rm]'
file_has "v157 stage: o notebook veste o cinto no /etc do alvo" "$STAGE157X" '50-elite-laptop.logind.conf'
file_has "v157 stage: o desktop NÃO veste o cinto do notebook (o de era sai)" "$STAGE157X" 'rm -f "${ROOT}/etc/systemd/logind.conf.d/50-elite-laptop.conf"'
file_has "v157 dose: o cinto é chassi-gated (elite-chassi decide) E absent-only" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v157_laptop() {'
file_has "v157 dose: o desktop perde o cinto de era" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'o cinto do notebook não veste (nada no /etc)'
file_has "v157 dose: a porta juiz-v157l da CI" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'juiz-v157l'
file_has "v157 dose: o logind relê com SIGHUP quando o cinto veste no rig vivo" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'systemctl kill -s HUP systemd-logind'
file_has "v157 sono: o lock ANTES do sono é a lei de sempre (o PrepareForSleep trava pelo craft-lock)" "crates/elite-daemon/src/idle.rs" 'PrepareForSleep'
# ── o rc.xml do notebook: brilho vivo, clickfinger, Fn ──
file_has "v157 rc.xml: o brilho sobe pela porta elite-brightness (execução DIRETA)" "$RC157S" 'command="elite-brightness up"'
file_has "v157 rc.xml: o brilho desce pela porta elite-brightness" "$RC157S" 'command="elite-brightness down"'
file_hasnt "v157 rc.xml: o wrapper sh -c do brilho de era MORREU" "$RC157S" 'swayosd-client --brightness'
file_has "v157 rc.xml: o touchpad é clickfinger (o clickpad PROP=5 sem botões físicos)" "$RC157S" '<clickMethod>clickfinger</clickMethod>'
file_has "v157 rc.xml: o touchpad segue com tap + rolagem natural + clique na digitação" "$RC157S" '<disableWhileTyping>yes</disableWhileTyping>'
file_has "v157 rc.xml: a tecla XF86Display abre o wdisplays" "$RC157S" 'command="wdisplays"'
file_has "v157 rc.xml: a tecla XF86RFKill é o rádio (o verbo do XF86WLAN)" "$RC157S" '<keybind key="XF86RFKill">'
file_has "v157 rc.xml: o XF86TouchpadToggle segue (elite-touchpad toggle)" "$RC157S" 'command="elite-touchpad toggle"'
file_has "v157 rc.xml: o XF86AudioMicMute segue com o OSD de entrada" "$RC157S" 'swayosd-client --input-volume mute-toggle'
file_hasnt "v157 rc.xml: NENHUM NumLock forçado (nenhum numlock de era)" "$RC157S" 'numlock'
file_has "v157 rc.xml: a lei do NumLock está escrita (o estado é do hardware/dono)" "$RC157S" 'O NUMLOCK NÃO É FORÇADO'
# ── o elite-brightness: o backlight VIVO + o piso de 1% + o OSD ──
BR157="$AIROOTFS/usr/local/bin/elite-brightness"
file_line_exact "v157 brightness: a porta nasce executável no airootfs" "$BR157" 'PISO=1       # nunca 0: o piso de 1%'
file_has "v157 brightness: o nó VIVO é o de MAIOR max_brightness (o acpi_video0 fantasma perde)" "$BR157" 'if [ "$m" -gt "$max" ]; then'
file_has "v157 brightness: o brightnessctl veste por NOME na classe backlight" "$BR157" '-c backlight -d "$dev"'
file_has "v157 brightness: o piso de 1% veste quando o passo daria zero" "$BR157" 'set "${PISO}%"'
file_has "v157 brightness: o OSD narra Brilho · N% (a gramática do v156)" "$BR157" '"Brilho · ${pct}%" display-brightness-symbolic'
file_has "v157 brightness: sem enxame de OSD (um por vez no autorepeat)" "$BR157" 'pgrep -x'
file_has "v157 brightness: o seam ELITE_SYSROOT dos rigs" "$BR157" 'R="${ELITE_SYSROOT:-}"'
# ── a migração v157 do rc.xml vivo ──
POS157="$AIROOTFS/usr/local/bin/elite-post-upgrade"
file_has "v157 migra: o wrapper do brilho vira a porta direta" "$POS157" 'command=\"elite-brightness up\"'
file_has "v157 migra: o clickfinger antes do fecho do device touchpad" "$POS157" '<clickMethod>clickfinger</clickMethod>'
file_has "v157 migra: as teclas RFKill/Display nascem depois do WLAN" "$POS157" '<keybind key=\"XF86RFKill\">'
file_has "v157 migra: o backup .bak-elite-v157" "$POS157" '.bak-elite-v157'
file_has "v157 migra: a porta juiz-v157 da CI" "$POS157" 'juiz-v157'
file_has "v157 migra: a dose chama v157_migra_rc no /home de sempre" "$POS157" 'v157_migra_rc /home'
file_has "v157 migra: o reconfigure da sessão viva" "$POS157" 'o clickfinger do touchpad, as teclas XF86RFKill/XF86Display'
# ══ v157 — A CURA DA CI (o Rust sem espelho morre na luz: a run do 4f79101
#    nomeou 4 réus — o dock gui não compilava, o optics pintava BRANCO, o
#    juiz engolia &quot; e o clippy negava a divisão guardada) ═══════════
UI157="crates/craft-dock-rs/src/ui.rs"
file_has "v157 cura: a binding certa é IconPaintable::for_file (o new_for_file não existe no gtk4 0.11 — o compilador é o juiz)" "$UI157" 'IconPaintable::for_file(&file, px as i32, 1)'
file_has "v157 cura: o download pelo TextureDownloader com formato EXPLÍCITO (o R8g8b8a8 é pedido por nome, o stride vem junto)" "$UI157" 'dl.set_format(gdk::MemoryFormat::R8g8b8a8)'
file_has "v157 cura: a Image veste set_paintable (o nome da binding 0.11 — o set_from_paintable não existe)" "$UI157" 'img.set_paintable(Some(&tex))'
file_hasnt "v157 cura: o Texture::download sem stride e o format() inexistente MORRERAM" "$UI157" 'tex.download(&mut data)'
file_has "v157 cura: o un-premultiply honesto do optics (px/a já é 0..255 — o *255 de era fazia o pixel opaco nascer BRANCO)" "crates/craft-dock-rs/src/optics.rs" '(px[0] / a).round()'
file_has "v157 cura: o teste do glifo aponta o pixel DE DENTRO da caixa 80% (a coluna 6 era o squircle)" "crates/craft-dock-rs/src/optics.rs" 'let px = ((20 * 40 + 8) * 4) as usize;'
file_has "v157 cura: o command do Execute é DESCAPADO no juiz (unescape_value — o &quot; do título vira aspas, o — nunca é binário)" "crates/craft-tools/src/audit.rs" '.unescape_value()'
file_has "v157 cura: o teste de regressão do título com aspas e travessão no rig do resolve_exec" "crates/craft-tools/src/audit.rs" 'Ajuda — comandos da Elite&quot; -e craft-help'
file_has "v157 cura: o checked_div da casa (o clippy -D warnings da CI negou a divisão manual guardada)" "crates/elite-daemon/src/game.rs" 'soma.checked_div(n).unwrap_or(100)'
file_has "v157 cura2: a feature v4_10 destrava o gdk::TextureDownloader no gtk4 do dock (o gate do módulo — features não mexem no lock)" "crates/craft-dock-rs/Cargo.toml" 'features = ["v4_10"]'
file_has "v157 cura2: o teste do le_cabo veste o cabo de CADA caso (o AC ligado da prova da tomada não vaza na bateria crítica)" "crates/elite-daemon/src/game.rs" 'cada caso veste o SEU cabo'
file_hasnt "v157 cura3: a closure do connect_clicked SEMPRE recebe o argumento (o gtk-rs exige |_| — o Canal é o único juiz da camada de UI)" "crates/craft-bar-rs/src/ui.rs" 'connect_clicked(move || {'
file_has "v157 cura4: o div_ceil da stdlib no percentual do brilho (a divisão arredondada manual é réu do clippy — na barra E no dump)" "crates/craft-bar-rs/src/state.rs" '.div_ceil(max)'
file_has "v157 cura4: o dump veste o mesmo div_ceil (a mesma régua nos dois lados da casa)" "crates/craft-dump-rs/src/main.rs" '.div_ceil(max)'
unset UI157

# a PROVA FUNCIONAL do elite-brightness em rig de papel: dois backlights
# (o acpi_video0 fantasma de 100 + o amdgpu_bl1 de 255) → o nó VIVO é o de
# MAIOR max_brightness; o stub do brightnessctl grava no sysfs de papel e
# LOGA o argv; o piso de 1% veste quando o passo daria zero; o OSD narra.
BR157W="$WORK/rig-br157"
rm -rf "$BR157W"
mkdir -p "$BR157W/stub" "$BR157W/sys/class/backlight/amdgpu_bl1" "$BR157W/sys/class/backlight/acpi_video0"
printf '%s\n' 255 > "$BR157W/sys/class/backlight/amdgpu_bl1/max_brightness"
printf '%s\n' 100 > "$BR157W/sys/class/backlight/acpi_video0/max_brightness"
printf '%s\n' 128 > "$BR157W/sys/class/backlight/amdgpu_bl1/brightness"
printf '%s\n' 50  > "$BR157W/sys/class/backlight/acpi_video0/brightness"
cat > "$BR157W/stub/brightnessctl" <<'BRS'
#!/bin/sh
echo "brightnessctl $*" >> "$BR157W/log"
dev=""; val=""
while [ $# -gt 0 ]; do
    case "$1" in -d) dev="$2"; shift ;; set) val="$2"; shift ;; esac
    shift
done
max="$(cat "$BR157W/sys/class/backlight/$dev/max_brightness")"
cur="$(cat "$BR157W/sys/class/backlight/$dev/brightness")"
case "$val" in
    *%+) novo=$(( cur + max * 5 / 100 )) ;;
    *%-) novo=$(( cur - max * 5 / 100 )) ;;
    *%)  novo=$(( max * ${val%%%} / 100 )) ;;
esac
[ "$novo" -lt 0 ] && novo=0
[ "$novo" -gt "$max" ] && novo="$max"
echo "$novo" > "$BR157W/sys/class/backlight/$dev/brightness"
BRS
cat > "$BR157W/stub/craft-osd" <<'OBS'
#!/bin/sh
echo "craft-osd $*" >> "$BR157W/log"
OBS
chmod +x "$BR157W/stub/brightnessctl" "$BR157W/stub/craft-osd"
export BR157W
br157_run() { env ELITE_SYSROOT="$BR157W" BRIGHTNESSCTL="$BRW/stub/brightnessctl" CRAFTOSD="$BRW/stub/craft-osd" bash "$AIROOTFS/usr/local/bin/elite-brightness" "$@" 2>/dev/null; }
BRW="$BR157W"
_v157_g="$(br157_run get)"
[ "$_v157_g" = 51 ] \
    && t_ok "rig brightness v157: o nó VIVO é o amdgpu_bl1 (255 degraus — o acpi_video0 fantasma perde) e o get lê DELE (128/255 → 51%)" \
    || t_fail "rig brightness v157: o get do backlight vivo" "veio '$_v157_g' (esperado 51)"
br157_run up >/dev/null
sleep 0.3
if grep -q -- '-c backlight -d amdgpu_bl1 set 5%+' "$BR157W/log" 2>/dev/null \
   && [ "$(cat "$BR157W/sys/class/backlight/amdgpu_bl1/brightness")" = 140 ] \
   && [ "$(cat "$BR157W/sys/class/backlight/acpi_video0/brightness")" = 50 ] \
   && grep -q 'Brilho · 55%' "$BR157W/log" 2>/dev/null; then
    t_ok "rig brightness v157: o up veste +5% NO amdgpu_bl1 pelo brightnessctl -c backlight -d (140/255) e o OSD narra 'Brilho · 55%' (o fantasma intocado)"
else
    t_fail "rig brightness v157: o up pelo nó vivo" "$(cat "$BR157W/log" 2>/dev/null | head -3; cat "$BR157W/sys/class/backlight/amdgpu_bl1/brightness")"
fi
printf '%s\n' 5 > "$BR157W/sys/class/backlight/amdgpu_bl1/brightness"
: > "$BR157W/log"
br157_run down >/dev/null
sleep 0.3
if grep -q -- '-d amdgpu_bl1 set 1%' "$BR157W/log" 2>/dev/null \
   && ! grep -q -- 'set 5%-' "$BR157W/log" 2>/dev/null \
   && [ "$(cat "$BR157W/sys/class/backlight/amdgpu_bl1/brightness")" = 2 ]; then
    t_ok "rig brightness v157: no 2% o down veste o PISO DE 1% (nunca o zero — a tela preta de era morre)"
else
    t_fail "rig brightness v157: o piso de 1%" "$(cat "$BR157W/log" 2>/dev/null | head -3; cat "$BR157W/sys/class/backlight/amdgpu_bl1/brightness")"
fi
# sem backlight (o desktop): a tecla é no-op honesto com voz (rc 0)
mkdir -p "$BR157W/vazio/sys/class"
env ELITE_SYSROOT="$BR157W/vazio" bash "$AIROOTFS/usr/local/bin/elite-brightness" up >/dev/null 2>&1 \
    && t_ok "rig brightness v157: sem backlight o gesto é no-op honesto rc 0 (desktop sem painel — a tecla nunca trava)" \
    || t_fail "rig brightness v157: o no-op do desktop" "rc ≠ 0"
unset BR157W BRW _v157_g

# ══ v157 (E44) — OS PILLS CONDICIONAIS DA BARRA: bateria viva + brilho ══
ST157="crates/craft-bar-rs/src/state.rs"
BU157="crates/craft-bar-rs/src/ui.rs"
file_has "v157 bar: o retrato VIVO da bateria (cap · cabo · WATT — o struct BateriaViva)" "$ST157" 'pub struct BateriaViva'
file_has "v157 bar: o WATT vem do power_now em µW (a palavra direta do hardware)" "$ST157" 'power_now'
file_has "v157 bar: a queda honesta current_now × voltage_now (µA·µV = pW) quando o firmware não fala power" "$ST157" 'voltage_now'
file_has "v157 bar: o retrato completo lê a bateria pela porta path dos testes" "$ST157" 'pub fn le_bateria_viva(base: &Path) -> Option<BateriaViva>'
file_has "v157 bar: a bateria da vez é achada pelo TIPO (BAT0/BAT1/BATC — nunca o índice cravado)" "$ST157" 'pub fn acha_bateria(power_supply: &Path) -> Option<std::path::PathBuf>'
file_has "v157 bar: o EPP VIVO do cpu0 (a etiqueta da verdade — o que o sysfs veste de FATO)" "$ST157" 'pub fn le_epp(sys: &Path) -> Option<String>'
file_has "v157 bar: a etiqueta curta do EPP no assento de 28px (BAT/ECO/BAL/PERF)" "$ST157" 'pub fn epp_curto(epp: &str)'
file_has "v157 bar: o texto do pill (percentual sozinho ou com o WATT)" "$ST157" 'pub fn texto_bateria(bv: &BateriaViva) -> String'
file_has "v157 bar: o brilho pelo nó de MAIOR max_brightness (o painel de verdade — a lei do elite-brightness em Rust puro)" "$ST157" 'pub fn le_backlight_pct(backlight: &Path) -> Option<u8>'
file_has "v157 bar: o clique do pill troca o PERFIL pelo fio (o anel da casa no passo seguinte)" "$BU157" 'let alvo = perfil_passo(perfil, true);'
file_has "v157 bar: o direito do pill segue o resumo falado (craft-bat na porta de sempre)" "$BU157" 'solta(&["craft-bat"]);'
file_has "v157 bar: o scroll do pill troca o perfil (o mesmo anel do botão de jogo)" "$BU157" 'let alvo = perfil_passo(perfil, dy < 0.0);'
file_has "v157 bar: o pill do brilho nasce com nome próprio (o gate de hardware do /sys/class/backlight)" "$BU157" '"brilhobtn"'
file_has "v157 bar: o clique do brilho NARRA (o OSD do elite-brightness show — zero escrita no sysfs)" "$BU157" 'solta(&["elite-brightness", "show"]);'
file_has "v157 bar: o scroll do brilho ajusta pela porta elite-brightness (o piso de 1% é DELA)" "$BU157" 'solta(&["elite-brightness", verbo]);'
file_has "v157 bar: o belt de 30s veste os punhos DIRETO (a navegação por índice de era morre com o WATT)" "$BU157" 's.bat_img.clone()'
file_has "v157 bar: o belt renova o brilho E o tooltip do botão (o percentual do ponteiro nunca mente)" "$BU157" 's.brilho_btn.clone()'
file_has "v157 bar: o divisor desce quando o grupo da máquina está VAZIO (sem bateria E sem brilho)" "$BU157" 'if !tem_contador_bateria && !tem_backlight {'
file_has "v157 bar: a etiqueta EPP vive opaca (0.7 — o assento fala baixo)" "$BU157" 'rot_epp.set_opacity(0.7);'
file_has "v157 bar: o teste do retrato vivo (power_now · fallback µA·µV · texto do pill)" "$ST157" 'fn v157_a_bateria_viva_le_o_sys_de_papel()'
file_has "v157 bar: o teste da bateria pelo TIPO (BAT1 — o nome do fabricante varia)" "$ST157" 'fn v157_acha_bateria_le_o_tipo_nunca_o_indice()'
file_has "v157 bar: o teste do EPP curto e do brilho vivo (255 vence, 1/255 é 1%)" "$ST157" 'fn v157_o_epp_curto_e_o_backlight_vivo()'
file_has "v157 brilho: o verbo show no elite-brightness (o clique do pill — só narra)" "$AIROOTFS/usr/local/bin/elite-brightness" 'up|down|get|show)'
unset ST157 BU157

# ══ v157 (E45) — O DUMP CONDICIONAL: a seção Notebook + snapshots lei do btrfs ══
DUMP157="crates/craft-dump-rs/src/main.rs"
file_has "dump v157: a seção de snapshots é LEI DO BTRFS (ext4/xfs dorme com uma linha honesta — zero comando morto no papel)" "$DUMP157" 'os snapshots são lei do btrfs'
file_has "dump v157: o findmnt decide a seção [9] (a raiz fala, o papel obedece)" "$DUMP157" 'colhe(&["findmnt", "-no", "FSTYPE", "/"])'
file_has "dump v157: a seção NOTEBOOK condicional nasce (BAT* OU chassi portátil — o conjunto do elite-chassi é o juiz)" "$DUMP157" '### [10] NOTEBOOK'
file_has "dump v157: o NOTEBOOK narra o modo do sono (deep/s2idle — o default é o colchete)" "$DUMP157" '/sys/power/mem_sleep'
file_has "dump v157: o NOTEBOOK narra o driver + o EPP ativo da CPU (amd-pstate-epp E intel_pstate)" "$DUMP157" 'scaling_driver: {drv} · EPP: {epp}'
file_has "dump v157: o NOTEBOOK narra o backlight ATIVO (o nó de maior max_brightness)" "$DUMP157" 'o nó de maior max_brightness) ──'
file_has "dump v157: o WATT da bateria no papel forense (power_now com a queda µA·µV)" "$DUMP157" 'power_now'
file_has "dump v157: o rfkill do notebook no papel (Wi-Fi/Bluetooth — nomeado, nunca inventado)" "$DUMP157" 'rfkill'
file_has "dump v157: o chassis_type com o NOME legível (Portable/Laptop/Notebook/…)" "$DUMP157" 'chassi} ({nome_chassi})'
file_line_exact "build v184.0: o carimbo do elite-system é 184.0 (lei E41 — a DECIMAL do testing)" ".ci/build.sh" 'pkgrel=186.0'
unset DUMP157

# ══ v160 (Commit 3) — A ERA EAC v2 OUT-OF-THE-BOX: a sessão, o flip lib32 ══
#     da ISO e o domínio gaming/EAC do juiz (as camadas de config com a
#     dose reconciliando — os pacotes fluem pelo canal)

# (1) A CAMADA DE SESSÃO — o environment.d que TODO processo do usuário
# herda (os launchers nativos nascem vestidos; o mapa de camadas narra
# cada peça na casa dela — um dono por chave)
file_exists "envd v160: a camada de sessão do gaming nasce no airootfs" "$AIROOTFS/etc/environment.d/10-elite-gaming.conf"
file_has "envd v160: o WINEDEBUG=-all (o padrão da comunidade — o spam de debug do wine nativo calado)" "$AIROOTFS/etc/environment.d/10-elite-gaming.conf" 'WINEDEBUG=-all'
file_has "envd v160: o mapa de camadas narra o flatpak com honestidade (o runtime dele é dele — o kernel/device/limites é a parte flatpak-proof)" "$AIROOTFS/etc/environment.d/10-elite-gaming.conf" 'O FLATPAK empacota o runtime DELE'
file_has "envd v160: as chaves Proton/SDL seguem na casa delas (o environment do labwc — um dono por chave)" "$AIROOTFS/etc/environment.d/10-elite-gaming.conf" 'NÃO duplicadas aqui'

# (2) O FLIP LIB32 DA ISO — os MESMOS nomes do graft por vendor da casa
# (elite-tune --firstboot/interativo: AMD e Intel instalam exatamente
# estes; zero nome inventado — a lista errada quebra a build de CI)
file_line_exact "packages v160: o lib32-mesa embarca (o flip da era EAC — o MESMO nome do graft elite-tune)" "elite/packages.add" 'lib32-mesa'
file_line_exact "packages v160: o ICD 32-bit da Radeon embarca (radeon_icd.i686.json na ISO)" "elite/packages.add" 'lib32-vulkan-radeon'
file_line_exact "packages v160: o ICD 32-bit da Intel embarca (intel_icd.i686.json na ISO)" "elite/packages.add" 'lib32-vulkan-intel'
file_has "packages v160: o comentário narra o TLS/NSS com honestidade (não mora em lista NENHUMA da casa — Steam/Flatpak empacotam o runtime deles)" "elite/packages.add" 'não nasce aqui por invenção'
file_has "tune v160: o changelog narra o flip (a ISO deixa de ser 64-bit-pura SÓ na camada de jogo)" "elite/airootfs/usr/local/bin/elite-tune" 'SÓ na camada de jogo'

# (3) O MOLDE E A DOSE — o par install/rm do environment.d no pacote e o
# cinto F29-b3 re-afirmando as camadas de config no rig
file_has "build v160: o MOLDE envd_install entrega o /etc/environment.d no pacote" ".ci/build.sh" 'MOLDE[envd_install]'
file_has "build v160: o envd_rm da ADOÇÃO ceifa o environment.d de era sem dono" ".ci/build.sh" 'MOLDE[envd_rm]'
file_has "build v160: o staging do environment.d no belt (files/etc/environment.d)" ".ci/build.sh" '/tmp/elite-src/elite-system/files/etc/environment.d/10-elite-gaming.conf'
file_has "build v160: a marca @envd_install@ na lista do package() do molde" ".ci/build.sh" '@limits_install@@envd_install@@logind_install@'
file_has "build v160: a marca @envd_rm@ na ADOÇÃO pre_install do molde" ".ci/build.sh" '@limits_rm@@envd_rm@@logind_rm@'
file_has "dose v160: o bloco F29-b3 re-afirma as camadas de config do gaming (o cinto da dose)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'F29-b3'
file_has "dose v160: o environment.d ausente veste pela dose (o MESTRE é o pacote)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '/etc/environment.d/10-elite-gaming.conf'
file_has "dose v160: o cinto do sysctl carrega as DUAS chaves quando o mestre falta (max_map_count + userns_clone)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'kernel.unprivileged_userns_clone = 1'
file_has "dose v160: o cinto do ntsync carrega o par módulo + regra 0666 (o device da era EAC)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'KERNEL=="ntsync", MODE="0666"'

# (4) O DOMÍNIO GAMING/EAC DO JUIZ — os campos do retrato e os réus da
# camada quebrada (Secure Boot × Lockdown em campos SEPARADOS: o
# conflation do coolercontrold morre na porta)
file_has "audit v160: o domínio gaming/EAC nasce no juiz (a sonda das camadas da era)" "crates/craft-tools/src/audit.rs" 'pub fn gaming_eac'
file_has "audit v160: o byte da efivar SecureBoot (4 de atributos + o valor — o MESMO juízo do doctor)" "crates/craft-tools/src/audit.rs" 'pub fn byte_efivar_secureboot'
file_has "audit v160: o modo ativo do lockdown lê o token ENTRE COLCHETES do /sys/kernel/security/lockdown" "crates/craft-tools/src/audit.rs" 'pub fn modo_lockdown'
file_has "audit v160: o par soft/hard do /proc/self/limits no parser puro do juiz" "crates/craft-tools/src/audit.rs" 'pub fn parse_nofile_limits'
file_has "audit v160: o max_map_count contra o alvo da casa (1_048_576 — UE5/Proton/EAC sem ENOMEM)" "crates/craft-tools/src/audit.rs" 'n >= 1_048_576'
file_has "audit v160: o ntsync julga o MODO 0666 (a regra 60-ntsync.rules da casa)" "crates/craft-tools/src/audit.rs" 'modo == 0o666'
file_has "audit v160: o piso do esync 524288 no juízo do nofile (o réu do soft baixo)" "crates/craft-tools/src/audit.rs" 'soft < 524_288'
file_has "audit v160: o conflation do coolercontrold citado no domínio (a sonda Super-I/O morta pelo [integrity], NÃO pelo Secure Boot)" "crates/craft-tools/src/audit.rs" 'o conflation do coolercontrol morre na'
file_has "audit v160: o legacy BIOS é DESCONHECIDO, nunca 'desligado' (o falso positivo que não existe)" "crates/craft-tools/src/audit.rs" 'legacy BIOS (desconhecido'
file_has "audit v160: o verbo gaming-eac no CLI do juiz (o rig pericia com '/')" "crates/craft-tools/src/bin/craft-audit.rs" '"gaming-eac" => cmd_gaming_eac(&resto),'
file_has "audit v160: o teste do rig de mentira no domínio (o juiz é std-only testável)" "crates/craft-tools/src/audit.rs" 'fn v160_o_dominio_gaming_eac_retrata_as_camadas_e_acusa_os_reus'

# (5) A DOC — a subseção Secure Boot × Kernel Lockdown do §5 (dois bichos
# diferentes; o caso coolercontrol como estudo)
file_has "doc v160: a subseção Secure Boot × Kernel Lockdown nasce no §5 (dois bichos diferentes)" "docs/SECUREBOOT-GAMING.md" '### Secure Boot × Kernel Lockdown'
file_has "doc v160: o caso coolercontrol citado como estudo (a sonda Super-I/O bloqueada pelo [integrity])" "docs/SECUREBOOT-GAMING.md" 'bloqueada pelo LSM `[integrity]`'
file_has "doc v160: o juiz gaming-eac apontado na doc (a porta do retrato)" "docs/SECUREBOOT-GAMING.md" 'craft-audit gaming-eac /'


# ══ v160 (Commit 5) — O BOOT DE VOLTA PRO DONO: o coolercontrold ══
# ══ default-off pela LEI DO MARCADOR + a extração segura do Thunar  ══
# ══ + o banner limpo do /etc/issue e a higiene dos .desktop sombra  ══

# (1) A LEI DO MARCADOR — o autostart do coolercontrold é OPT-IN com
#     UM toque (touch /etc/elite/coolercontrol-autostart OU
#     ~/.config/elite/coolercontrol-autostart); SEM marcador o serviço
#     NUNCA acorda sozinho (os 2,286s dos 3,774s do userspace — 61% do
#     boot medidos no rig — voltam pro dono; o pacote, o .desktop e o
#     drop-in FICAM: o GUI acorda o serviço na demanda — usar É opt-in)
file_has "boot v160: o customize NASCE DESLIGADO (E202 — sem marcador na Live as DUAS vagas de wants saem)" "elite/fragments/elite-customize.sh" 'E202: coolercontrold NASCE DESLIGADO'
file_has "boot v160: o customize narra o opt-in no chão do build (o HOW-TO do marcador)" "elite/fragments/elite-customize.sh" 'touch /etc/elite/coolercontrol-autostart'
file_has "boot v160: o post-transaction obedece ao marcador (presente = o desenho E190 veste com a vaga nova)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'MARCADOR de opt-in presente — coolercontrold DESACOPLADO'
file_has "boot v160: o post-transaction SEM marcador ceifa as DUAS vagas (multi-user de era E138 + graphical de era E190 — o daemon rodando não cai)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'as vagas de wants SAÍRAM (default-off'
file_has "boot v160: o tune veste a MESMA lei no dry (os dois ramos narrados)" "$AIROOTFS/usr/local/bin/elite-tune" '[dry] coolercontrold NASCE DESLIGADO'
file_has "boot v160: o tune ceifa sem marcador (o firstboot do rig novo nasce off)" "$AIROOTFS/usr/local/bin/elite-tune" 'as vagas de wants SAÍRAM (default-off v160'
file_has "boot v160: a mesa de status mostra a POLÍTICA (default-off · marcador y/n — o estado sozinho mentiria doença)" "$AIROOTFS/usr/local/bin/elite-tune" 'default-off (v160) · marcador de opt-in'
file_has "dose v160: o posup CURA os rigs v159-e-older (sem marcador = disable + wants ceifados, com voz no papel)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'a vaga de era do coolercontrold CEIFADA'
file_has "dose v160: o posup habilita SÓ com marcador (enable + o restart com a prova is-active de sempre)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'MARCADOR de opt-in — coolercontrold habilitado na dose'
file_has "dose v160: as âncoras vivas vestem o marcador (o PACOTE é âncora de sempre, o daemon é opt-in)" "$AIROOTFS/usr/local/bin/elite-dose" 'marcador de opt-in — coolercontrold de pé NA MESMA dose'
# os literais de era BANIDOS: o enable --now nunca mais volta ungated
file_hasnt "boot v160: o enable --now do coolercontrold MORREU no posup (o marcador veste enable + start separados)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'enable --now coolercontrold.service'
file_hasnt "boot v160: o enable --now do coolercontrold MORREU na dose (idem — a âncora segue a lei)" "$AIROOTFS/usr/local/bin/elite-dose" 'enable --now coolercontrold.service'
file_hasnt "boot v160: o install-stage NUNCA fala do coolercontrold (o fato da Fase 0 virou lei)" "$AIROOTFS/usr/local/bin/elite-install-stage" 'coolercontrol'
# o dump: a política não é réu — o coolercontrold sai da família crítica
file_has "dump v160: o coolercontrold SAIU da lista crítica (ausente é POLÍTICA da casa, não doença — o opt-in é com um toque)" "crates/craft-dump-rs/src/lib.rs" 'SAIU DA LISTA CRÍTICA'
file_has "dump v160: o teste da lista crava a lei (o contains negativo — nunca mais membro)" "crates/craft-dump-rs/src/lib.rs" '!SERVICOS_CRITICOS.contains(&"coolercontrold")'
file_has "dump v160: o papel narra a política na linha do coolercontrold (nomeado, nunca réu)" "crates/craft-dump-rs/src/main.rs" 'default-off é a POLÍTICA da casa'

# (2) A EXTRAÇÃO SEGURA — o tap da elite na porta de TODA extração do
#     plugin + o Comprimir ressuscitado sem diálogo + os QUATRO verbos
file_exists "tap v160: o wrapper nasce em /usr/local/lib (a precedência de busca do plugin — vence o /usr/lib do pacote)" "$AIROOTFS/usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap"
file_has "tap v160: a delegação ao tap REAL pelo seam do rig (ELITE_SYSROOT — o mesmo idiom do posup, a porteira simula honesto)" "$AIROOTFS/usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap" 'TAP_REAL="${ELITE_SYSROOT:-}/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap"'
file_has "tap v160: os DIRETÓRIOS destravados ANTES da descida (o find em pré-ordem — o chmod -R puro esbarrava no pai 0600 sem x)" "$AIROOTFS/usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap" 'find "$1" -type d -exec chmod u+rwx'
file_has "tap v160: os ARQUIVOS da árvore vestem u+rw (o dono lê TUDO que ele extraiu — nunca vira executável o que veio de fora)" "$AIROOTFS/usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap" 'find "$1" -type f -exec chmod u+rw'
file_has "tap v160: o rc devolvido é SEMPRE o do tap REAL (o wrapper nunca inventa veredito)" "$AIROOTFS/usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap" 'exit "$_rc"'
file_has "tap v160: a porta ausente é honesta (rc=1 com voz — nada de extração fantasma)" "$AIROOTFS/usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap" 'não existe (pacote xarchiver/thunar-archive-plugin ausente?'
file_exists "compress v160: o craft-compress ressuscita (a honra da E72 SEM diálogo de formulário)" "$AIROOTFS/usr/local/bin/craft-compress"
file_has "compress v160: o nome DETERMINÍSTICO da primeira seleção (basename + .zip — o nome nasce da seleção, não de pergunta)" "$AIROOTFS/usr/local/bin/craft-compress" '_alvo="$_dir/$_stem.zip"'
file_has "compress v160: a colisão veste o sufixo -2/-3… (nunca sobrescreve — a cabeça baixa do craft-extract)" "$AIROOTFS/usr/local/bin/craft-compress" '_alvo="$_dir/$_stem-$_n.zip"'
file_has "compress v160: o motor é o xarchiver --add (a janela de progresso é DELE — a casa só entrega a seleção)" "$AIROOTFS/usr/local/bin/craft-compress" 'xarchiver --add "$_alvo" "$@"'
file_hasnt "compress v160: ZERO diálogo de GTK no bin (a lei E72 — o formulário de era morreu com o botão de era; nem comentário carrega o literal)" "$AIROOTFS/usr/local/bin/craft-compress" 'zenity'
UCAV="$AIROOTFS/etc/skel/.config/Thunar/uca.xml"
file_has "uca v160: o terminal fica (E40 — o verbo de sempre, intocado)" "$UCAV" '<unique-id>elite-open-terminal-1</unique-id>'
file_has "uca v160: o Extrair fica (E46 — o verbo da casa, intocado)" "$UCAV" '<unique-id>elite-craft-extract-1</unique-id>'
file_has "uca v160: o Comprimir… NASCE com id NOVO (elite-craft-compress-2 — a faxina [9] do tune segue ceifando SÓ o -1 de era)" "$UCAV" '<unique-id>elite-craft-compress-2</unique-id>'
file_has "uca v160: o Corrigir permissões nasce (o par da cura do tap — a mão do dono para qualquer pasta doente)" "$UCAV" '<unique-id>elite-corrigir-permissoes-1</unique-id>'
file_has "uca v160: o comando do Comprimir é o bin novo (o %F da seleção inteira)" "$UCAV" '/usr/local/bin/craft-compress %F'
file_has "uca v160: o comando do Corrigir veste o chmod + a notificação (o XML fala &amp;&amp;)" "$UCAV" 'chmod -R u+rwX %F &amp;&amp; notify-send'
file_has "uca v160: a lei E40 segue no cabeçalho (o Thunar NÃO faz merge usuário×fábrica — toda ação da casa nasce AQUI)" "$UCAV" 'Toda ação que a Elite quer no menu nasce AQUI'
file_has "uca v160: o cabeçalho narra a ressurreição com o id NOVO (a seção [9] do tune segue ceifando APENAS o fóssil -1)" "$UCAV" 'segue ceifando APENAS o fóssil -1'
file_has "tune v160: a faxina [9] mira SÓ o fóssil -1 de era (o verbo novo -2 da casa nunca é comido)" "$AIROOTFS/usr/local/bin/elite-tune" 'elite-craft-compress-1'
file_has "posup v160: o reconcile dos QUATRO verbos nasce (v160_thunar_uca — soma pelo unique-id, as ações do dono intocadas)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v160_thunar_uca()'
file_has "posup v160: a porta juiz-v160 existe (a CI pericia o reconcile + a ceifa no rig de mentira)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '"juiz-v160"'
file_has "posup v160: os bins NÃO nascem no posup (o pacote entrega FERRAMENTA pelo canal; o posup reconcilia CONFIG)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'o posup reconcilia CONFIG, o pacote entrega'
file_has "posup v160: a zona 9 do posup veste o reconcile no corpo da dose" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v160_thunar_uca /home'
# tumbler — A CHAVE CERTA (a prova do rig: o 'Disabled=true' de era era
# no-op — o journal SEGUÍA gritando pelos três plugins em falta)
file_has "tumbler v160: a chave REAL do schema (Enabled=false — a dupla-negação da gramática upstream)" "$AIROOTFS/etc/xdg/tumbler/tumbler.rc" 'Enabled=false'
file_hasnt "tumbler v160: o 'Disabled=true' de era MORREU (a no-op disfarçada de cura — o rig dump provou que ninguém lia)" "$AIROOTFS/etc/xdg/tumbler/tumbler.rc" 'Disabled=true'
# build — o tap viaja no PACOTE (a cura alcança os rigs vivos pelo canal)
file_has "build v160: o MOLDE tap_install entrega o wrapper no pacote (0755 — executável na porta do plugin)" ".ci/build.sh" 'MOLDE[tap_install]'
file_has "build v160: o tap_rm da ADOÇÃO ceifa o tap de ISO sem dono" ".ci/build.sh" 'MOLDE[tap_rm]'
file_has "build v160: o staging do tap no belt (files/usr/local/lib — o mesmo gesto da família)" ".ci/build.sh" '/tmp/elite-src/elite-system/files/usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap'
file_has "build v160: a marca @tap_install@ na lista do package() do molde (colada no tum_install)" ".ci/build.sh" '@tum_install@@tap_install@'
file_has "build v160: a marca @tap_rm@ na ADOÇÃO pre_install do molde (colada no tum_rm)" ".ci/build.sh" '@tum_rm@@tap_rm@'

# (3) O BANNER LIMPO + A HIGIENE DOS .DESKTOP SOMBRA
file_exists "issue v160: o /etc/issue da casa nasce (o banner limpo do tty — sem a ASCII gigante de era)" "$AIROOTFS/etc/issue"
file_has "issue v160: a identidade da família (Archcraft ELITE — o mesmo rosto do fastfetch e do greeter)" "$AIROOTFS/etc/issue" 'Archcraft ELITE'
file_has "issue v160: os escapes de sempre (\\r kernel · \\m arquitetura — o agetty veste na hora)" "$AIROOTFS/etc/issue" 'kernel \r · \m'
file_has "issue v160: a saudação pt-BR da casa (o mesmo Bem-vindo! do greeter)" "$AIROOTFS/etc/issue" 'Bem-vindo!'
file_has "posup v160: a ceifa das sombras .desktop nasce (v160_desktop_sombra — as SETE de era que venciam os overrides vivos)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v160_desktop_sombra()'
file_has "posup v160: a lista das SETE é O GUARDA (avahi-discover … qvidcap — os atalhos pessoais são intocáveis por construção)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'avahi-discover blueman-adapters bssh bvnc gparted qv4l2 qvidcap'
file_has "posup v160: a sombra só cai com o override VIVO no /usr/local (a precedência XDG decide — o seam do rig no mesmo gesto)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '/usr/local/share/applications/$_v160s_n.desktop'
unset UCAV

# ══════════════════════════════════════════════════════════════════════════
# v170.1 — A DOSE DO PROTON OPT-IN, DO VETO MORTO, DO GPARTED VISÍVEL,
#          DO PORTAL DONO E ABSOLUTO, DO MANGOHUD DISCRETO E DO OPTISCALER
# ══════════════════════════════════════════════════════════════════════════

# (1) O PROTON ENABLE WAYLAND OPT-IN (o global sai — opt-in por jogo)
file_has "posup v170.1: a cura do environment vivo existe (a linha de era sai dos rigs)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v1701_proton_wayland_optin()'
file_has "posup v170.1: o backup único da cura (o .bak-elite-v1701 do environment)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'PROTON_ENABLE_WAYLAND global do uid'
file_has "env.d v170.1: o mapa de camadas NÃO promete a var global (o opt-in é por jogo)" "$AIROOTFS/etc/environment.d/10-elite-gaming.conf" 'opt-in'
file_has "tune v170.1: a cura do 8f no environment vivo (o elite-tune segue a mesma lei)" "$AIROOTFS/usr/local/bin/elite-tune" "sed -i '/^PROTON_ENABLE_WAYLAND=/d'"

# (2) O GPARTED VISÍVEL (o NoDisplay sai — o GParted é conjunto padrão)
if grep -q '^NoDisplay=true' "$AIROOTFS/etc/skel/.local/share/applications/gparted.desktop" 2>/dev/null; then
    t_fail "skel v170.1: o override do gparted NÃO veste NoDisplay (o dono lança da gaveta)" "a linha de atribuição AINDA no skel"
else
    t_ok "skel v170.1: o override do gparted NÃO veste NoDisplay (o dono lança da gaveta)"
fi
file_has "skel v170.1: a nota do NoDisplay saído está no papel" "$AIROOTFS/etc/skel/.local/share/applications/gparted.desktop" 'O NoDisplay=true DE ERA SAIU'
file_has "posup v170.1: a cura do override vivo existe (o NoDisplay sai do \$HOME)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v1701_gparted_visivel()'
file_has "posup v170.1→v170.5: o juiz da cura aceita QUALQUER fonte (o grep do Exec de era saiu — a visibilidade é o ponto)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" "O GREP ACEITA O OVERRIDE DE QUALQUER FONTE"
file_has "lançador F11: o gparted.desktop do /usr/local segue SEM NoDisplay (a rota da casa)" "$AIROOTFS/usr/local/share/applications/gparted.desktop" 'Exec=/usr/local/bin/craft-root-gui gparted %f'

# (3) O PORTAL DONO E ABSOLUTO (o ownership + o caminho exato)
file_has "skel v170.1: o chooser_cmd veste ABSOLUTO (o userd de PATH enxuto não resolve o nome nu)" "$AIROOTFS/etc/skel/.config/xdg-desktop-portal-wlr/config" 'chooser_cmd=/usr/local/bin/craft-portal-chooser'
file_has "skel v170.5: o chooser_type=dmenu CONFIRMADO no papel (a stdin é o contrato do portal — o default queimado não volta)" "$AIROOTFS/etc/skel/.config/xdg-desktop-portal-wlr/config" 'chooser_type=dmenu'
file_has "posup v170.5: o migrador do gparted aceita o override de QUALQUER fonte (a cópia Exec=/usr/sbin de era também sai da sombra)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'O GREP ACEITA O OVERRIDE DE QUALQUER FONTE'
file_has "apps v170.5: o comentário do gparted na denylist nomeia a cura (a perícia do dump no papel)" "$AIROOTFS/usr/local/bin/craft-apps" 'O GPARTED SAI DA DENYLIST'
file_has "posup v170.1: o zero-touch veste o MangoHud (a lista v165 cresce)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '"$_hdir/.config/MangoHud"; do'
file_has "posup v170.1: o zero-touch veste o portal (a pasta do xdpw na lista)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '"$_hdir/.config/xdg-desktop-portal-wlr" \'
file_has "posup v170.1: a cura dedicada do dono do portal (root→dono, modo 0755, log de transição)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'devolvido ao dono ($_pdono→$_auid:$_agid, modo 0755'
file_has "posup v170.1: o mkdir da raiz veste o DONO na HORA no sync_skel (o pai nunca mais nasce root)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'o mkdir da raiz veste o DONO na HORA'
file_has "posup v170.1: o migrador do chooser_cmd absoluto existe (o config vivo de era veste)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v1701_portal_cmd_absoluto()'
file_has "posup v170.5: o migrador do dmenu existe (o config vivo com default veste a cura grep-gated)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v1705_portal_dmenu()'
file_has "posup v170.5: o migrador do dmenu é chamado nos rigs vivos (a cura corre na dose)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v1705_portal_dmenu /home'
file_has "posup v170.5: o nascimento F33 veste dmenu (o config novo já nasce certo)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'chooser_type=dmenu'
file_has "posup v170.5: o skel do lock veste o mestre (o fóssil v1.7 da ISO morre — o usuário novo nasce na pele da dose)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v1705_skel_lock()'
file_has "posup v170.5: o skel do lock é chamado na dose (o tlog da renovação no papel)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'veste o MESTRE (o fóssil v1.7 da ISO morre'

# (4) O MANGOHUD DISCRETO (o mestre no skel — 64+32 leem o mesmo conf)
file_has "mangohud v170.1: o mestre discreto nasce no skel" "$AIROOTFS/etc/skel/.config/MangoHud/MangoHud.conf" 'no_display'
file_has "mangohud v170.1: o corpo discreto é fps + frametime (zero telemetria)" "$AIROOTFS/etc/skel/.config/MangoHud/MangoHud.conf" 'frame_timing'
file_has "mangohud v170.1: o toggle é a porta do dono (Shift_R+F12)" "$AIROOTFS/etc/skel/.config/MangoHud/MangoHud.conf" 'toggle_hud=Shift_R+F12'
file_has "mangohud v170.1: o papel NÃO crava env de sessão (o opt-in é o launch do jogo)" "$AIROOTFS/etc/skel/.config/MangoHud/MangoHud.conf" 'MANGOHUD=1 %command%'
file_hasnt "mangohud v175: o goverlay NÃO é mais prometido no mestre do MangoHud (a GUI da casa é o elite-mangohud — o pacote é ISO-only e nunca chegou ao rig)" "$AIROOTFS/etc/skel/.config/MangoHud/MangoHud.conf" 'goverlay'
file_has "mangohud v175: o elite-mangohud é a voz dos presets no mestre (a GUI da casa)" "$AIROOTFS/etc/skel/.config/MangoHud/MangoHud.conf" 'elite-mangohud'
file_has "mangohud v170.1: o par 32-bit segue na dose (lib32-mangohud — a dose v168 de sempre)" "$AIROOTFS/usr/local/bin/elite-dose" 'lib32-gamemode lib32-mangohud'
file_has "mangohud v170.1: o zero-touch alcança o MangoHud (o mestre entregue nunca nasce root)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '$_hdir/.config/MangoHud'

# (5) O OPTISCALER OPT-IN POR JOGO (a auditoria v170.1 do desenho E136 —
#     o bin vigente já atende: CLI por PREFIXO, zero DLL embutida, o
#     WINEDLLOVERRIDES é SÓ da partida pelo run)
file_exists "optiscaler v170.1: o CLI E136 segue na casa (auditado)" "$AIROOTFS/usr/local/bin/elite-optiscaler"
file_has "optiscaler v170.1: a fonte é o release que o DONO baixa (zero binário de terceiro no pacote)" "$AIROOTFS/usr/local/bin/elite-optiscaler" 'o wrapper não baixa nem carrega binário de terceiro'
file_has "optiscaler v170.1: o backup 1:1 do dxgi.dll de era (o original é SAGRADO)" "$AIROOTFS/usr/local/bin/elite-optiscaler" 'dxgi.dll.elite-bak'
file_has "optiscaler v170.1: o override é SÓ da partida (nunca um WINEDLLOVERRIDES global de sessão)" "$AIROOTFS/usr/local/bin/elite-optiscaler" 'run PREFIXO -- COMANDO'
file_has "optiscaler v170.1: a fonte nomeada no papel (o projeto oficial)" "$AIROOTFS/usr/local/bin/elite-optiscaler" 'github.com/optiscaler/OptiScaler'
file_hasnt "optiscaler v170.1: NENHUM download no CLI (a casa não busca binário de terceiro)" "$AIROOTFS/usr/local/bin/elite-optiscaler" 'curl -'
file_hasnt "optiscaler v170.1: NENHUM WINEDLLOVERRIDES no environment da casa (o override é só na linha do jogo)" "$AIROOTFS/etc/environment.d/10-elite-gaming.conf" 'WINEDLLOVERRIDES'

# (6) O PRAZO DO SILÊNCIO DO GAMEMODED (o crash nunca prende o inibidor)
file_has "daemon v170.1: o juízo do silêncio nasce (o gamemoded morto devolve o chão)" "crates/elite-daemon/src/gamemode.rs" 'pub fn julga_silencio'
file_has "daemon v170.1: o prazo é o 30s da casa (15 sondas × 2s)" "crates/elite-daemon/src/gamemode.rs" 'pub const SILENCIO_MAX: u32 = 15'
file_has "daemon v170.1: a mão do dono vence o silêncio (a trava manual nunca é desvestida)" "crates/elite-daemon/src/gamemode.rs" 'a mão do dono vence o silêncio'
file_has "daemon v170.1: o fallback conta as falhas seguidas (a leitura uma vez por volta)" "crates/elite-daemon/src/gamemode.rs" 'silencio.saturating_add(1)'
file_has "daemon v170.1: o teste do juízo do silêncio (a prova da dose)" "crates/elite-daemon/src/gamemode.rs" 'v1701_o_silencio_tem_prazo_e_a_mao_do_dono_vence'

# (7) O BUMP DA DOSE (E41: o pkgrel sobe NO MESMO commit)
file_has "build v179.0: o pkgrel da rodada do fechamento-178 + higiene (a FALHA do manifesto e o ciclo — lei E41 no mesmo commit)" ".ci/build.sh" 'pkgrel=186.0'


# ══════════════════════════════════════════════════════════════════════════
# v170.2 — A DOSE DA ENERGIA: O GAMEMODE MÍNIMO SOB O DONO ÚNICO, O PAR
#          COERENTE, OS ALVOS DO CHÃO, O RESUME SEM DUPLA OFF→ON, O
#          RESUME-USB SEM MARTELO GLOBAL E O DISPLAY-SWITCH DESACOPLADO
# ══════════════════════════════════════════════════════════════════════════

# (1) O GAMEMODE.INI MÍNIMO (ASCII com ; — o inih recusa UTF-8 fora de comentário)
file_has "gamemode v170.2: o dono único DOCUMENTADO no mestre" "$AIROOTFS/etc/gamemode.ini" 'DONO UNICO DO SYSFS DE PERFORMANCE: O ELITE-POWER'
file_has "gamemode v170.2: o reaper, o renice 0 e o ioprio seguem do domínio do gamemoded" "$AIROOTFS/etc/gamemode.ini" 'reaper_freq=5'
file_has "gamemode v170.2: o inhibit_screensaver segue (o bus da casa atende)" "$AIROOTFS/etc/gamemode.ini" 'inhibit_screensaver=1'
if grep -qE '^(gpu_device|apply_gpu_optimisations|amd_performance_level|softrealtime)=' "$AIROOTFS/etc/gamemode.ini" 2>/dev/null \
    || grep -q '^desiredgov=performance' "$AIROOTFS/etc/gamemode.ini" 2>/dev/null; then
    t_fail "gamemode v170.2→v178: NENHUMA chave de GPU de era no mestre (gpu_device/apply_gpu_optimisations/amd_performance_level/softrealtime — o sysfs é do elite-power; o desiredgov=powersave de v178 é o SILENCIADOR, não chave de era)" "a linha de chave de era AINDA no mestre"
else
    t_ok "gamemode v170.2→v178: zero chave de GPU de era no mestre (o desiredgov=powersave silenciador de v178 é a ÚNICA exceção documentada)"
fi
if LC_ALL=C grep -qP '^[^;\r\n]*[^\x00-\x7F][^\r\n]*$' "$AIROOTFS/etc/gamemode.ini" 2>/dev/null; then
    t_fail "gamemode v170.2: TODO byte fora de comentário é ASCII (o inih do gamemoded recusa o UTF-8 — o error on line 1 de era morre)" "byte não-ASCII em linha de chave/valor"
else
    t_ok "gamemode v170.2: TODO byte fora de comentário é ASCII (o inih do gamemoded recusa o UTF-8 — o error on line 1 de era morre)"
fi
file_has "gamemode v170.2→v178: o tune COLHE o [gpu] de era (a limpeza no rig vivo — o desiredgov sai da colheita de v178)" "elite/airootfs/usr/local/bin/elite-tune" 'for _gm_ln in apply_gpu_optimisations amd_performance_level gpu_device softrealtime; do'

# (2) O ELITE-POWER (o par coerente, os alvos do chão, o flock com prazo)
file_has "power v170.2: o alvo do governor nasce DA LISTA do driver (schedutil nunca é escrito no amd-pstate-epp/intel_pstate)" "elite/airootfs/usr/local/bin/elite-power" 'gov_da_lista'
file_has "power v170.2: o EPP idem (a lista energy_performance_available_preferences fala)" "elite/airootfs/usr/local/bin/elite-power" 'epp_da_lista'
file_has "power v170.2: o flock veste PRAZO (o -w 5 — a transição concorrente nunca mais é engolida em silêncio)" "elite/airootfs/usr/local/bin/elite-power" 'flock -w 5 9'
file_hasnt "power v170.2: o flock -n de era MORREU (o verbo engolido rc 0 era o réu do estado antigo)" "elite/airootfs/usr/local/bin/elite-power" 'flock -n 9'
file_has "power v170.2: o par misto pedido é RECUSADO com voz (o coerente do governor veste)" "elite/airootfs/usr/local/bin/elite-power" 'o par misto'
file_has "power v170.2: o log do fim nomeia o GOVERNOR REAL vestido (não o pedido)" "elite/airootfs/usr/local/bin/elite-power" 'GOV_REAL'
file_has "power v170.2: a foto do pp é o VALOR ATIVO (a linha com o * — o 0 fixo de era morre)" "elite/airootfs/usr/local/bin/elite-power" '_pp_ativo'
file_has "power v170.2: as chamadas externas veste timeout (o nvidia-smi do wake burro não trava o modo)" "elite/airootfs/usr/local/bin/elite-power" 'timeout 5 nvidia-smi'
file_has "power v170.2: o wlr-randr do elite-power com timeout idem (a lei E126 em toda chamada)" "elite/airootfs/usr/local/bin/elite-power" 'timeout 5 runuser'
file_has "daemon v170.2: o juízo do par coerente é PURO e testado" "crates/elite-daemon/src/game.rs" 'pub fn par_coerente'
file_has "daemon v170.2: o teste do par misto (CPU performance + GPU low é o réu nomeado)" "crates/elite-daemon/src/game.rs" 'v1702_o_par_do_plano_e_coerente_nunca_misto'

# (3) O RESUME-DISPLAY (a escada do áudio + o ciclo único)
file_has "resume v170.2: a escada do áudio nasce (a precedência (A||B)&&C de era morre — o log só fala a transição)" "elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-display" 'audio_volta'
file_has "resume v170.2: a graça do BT na escada (o sink A2DP renegocia ~2s no wake — o restart cego não corta)" "elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-display" 'a graça do BT'
file_has "resume v170.2: o wireplumber renasce SOZINHO primeiro (o gerente de política — o martelo duplo morre)" "elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-display" 'systemctl --user restart wireplumber'
file_has "resume v170.2: o recover é o CICLO ÚNICO do wake escuro (a dupla off→on de era morre)" "elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-display" 'CICLO ÚNICO do wake escuro'
file_has "resume v170.2: o ciclo E75 do wlopm vira FALLBACK (sem craft-display no disco)" "elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-display" 'ciclo_recover'

# (4) O RESUME-USB (o martelo global morre — o alvejado + o lembrete bastam)
file_has "resume-usb v170.2: o rebind alvejado nomeia o que pagou (SÓ o hospedeiro do morto)" "elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-usb" 'rebind alvejado OK'
file_hasnt "resume-usb v170.2: o MARTELO GLOBAL de era NÃO desce (o unbind/bind de todos os xhci/ehci/ohci morre)" "elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-usb" 'xhci_hcd ehci_pci ohci_pci'
file_has "resume-usb v170.2: o hci PRESENTE é silêncio idempotente (zero toque no rádio sadio)" "elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-usb" 'zero toque no btusb'
file_has "resume-usb v170.2: a interface que recusa é nomeada UMA por linha" "elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-usb" 'RECUSARAM o re-assentamento'

# (5) O DISPLAY-SWITCH (o desacoplamento + o censo único)
file_has "switch v170.2: o wdisplays vive no SEU systemd --user scope (a escola v170 da família)" "elite/airootfs/usr/local/bin/craft-display-switch" 'systemd-run --user --scope --quiet wdisplays'
file_has "switch v170.2: o setsid é a queda honesta do desacoplamento" "elite/airootfs/usr/local/bin/craft-display-switch" 'setsid wdisplays'
file_has "switch v170.2: o systemd-run do desacoplamento veste timeout (a lei E126)" "elite/airootfs/usr/local/bin/craft-display-switch" 'timeout 5 systemd-run'
file_has "switch v170.2: o CENSO ÚNICO (UMA leitura do compositor por gesto — as 4-6 de era morrem)" "elite/airootfs/usr/local/bin/craft-display-switch" 'CENSO ÚNICO'

# (6) O BUMP DA DOSE (E41: o pkgrel sobe NO MESMO commit)
file_has "build v179.0: o pkgrel da dose veste a bancada (o 178.0 segue na história — lei E41 no mesmo commit)" ".ci/build.sh" 'pkgrel=186.0'

# ═══════════════════════════════════════════════════════════════════════════
# v170.3 — A DOSE DO BT/UDEV, DO HYPRLOCK, DO SKEL SEM LIXO, DO TETO DO
# COREDUMP E DO DESTINO VIVO DO ÁUDIO (prompt 4/5)
# ═══════════════════════════════════════════════════════════════════════════

# (1) O UDEV UACCESS (a cerca Bluetooth dos gamepads espelhada + o glob
#     cru do RUN morre pelo loop POSIX)
file_has "uaccess v170.3: o Nintendo BT calça a cerca 0005 (o hidraw wireless do Pro Controller)" "elite/airootfs/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'KERNELS=="0005:057e:*"'
file_has "uaccess v170.3: o 8BitDo BT idem (o hidraw wireless da casa)" "elite/airootfs/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'KERNELS=="0005:2dc8:*"'
file_has "uaccess v170.3: o RUN veste o LOOP POSIX (cada irmão hidraw REAL testado — o [ -e \$h ] cobra a existência)" "elite/airootfs/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'for h in /sys%p/../../hidraw/hidraw*'
file_has "uaccess v170.3: o RUN interno veste ESCAPE (o \\\" do parser udev — a aspa crua encerraria o valor)" "elite/airootfs/etc/udev/rules.d/60-elite-hardware-uaccess.rules" 'test-builtin uaccess \"$$h\"'
if grep -q '^ACTION=="add|change", SUBSYSTEM=="hidraw", TAG+="uaccess"$' "elite/airootfs/etc/udev/rules.d/60-elite-hardware-uaccess.rules"; then
    t_fail "uaccess v170.3: NENHUM hidraw GENÉRICO veste uaccess (teclado/mouse/microfone seguem fora — só vendor/cerca 0005/joystick)" "a regra genérica de era AINDA de pé"
else
    t_ok "uaccess v170.3: NENHUM hidraw GENÉRICO veste uaccess (teclado/mouse/microfone seguem fora — só vendor/cerca 0005/joystick)"
fi

# (2) O BTUSB (o reset=0 global é PROIBIDO para sempre; o autosuspend=0
#     da raiz é a cura única)
if grep -q '^options btusb reset=' "elite/airootfs/etc/modprobe.d/00-elite-btusb.conf"; then
    t_fail "btusb v170.3: o reset=0 global NUNCA veste (o martelo do rádio é a lei proibida)" "a linha proibida AINDA no mestre"
else
    t_ok "btusb v170.3: o reset=0 global NUNCA veste (o martelo do rádio é a lei proibida)"
fi
file_has "btusb v170.3: o enable_autosuspend=0 segue a raiz única (a cura v167 intacta)" "elite/airootfs/etc/modprobe.d/00-elite-btusb.conf" 'options btusb enable_autosuspend=0'
file_has "daemon v170.3: o BT é D-Bus NATIVO sem fork de polling (o bluetoothctl de era não volta)" "crates/elite-daemon/src/bluetooth.rs" 'Zero fork de bluetoothctl no daemon'
file_has "daemon v170.3: o Trusted veste no pareamento legítimo (o Bonded:yes/Trusted:no de era não se repete)" "crates/elite-daemon/src/bluetooth.rs" 'Trusted=yes vestido no pareamento legítimo'

# (3) O ÁUDIO (o destino vivo na hora do gesto — o race do move-sink-input)
file_has "audio v170.3: o destino do move é PURO e testado (a foto da rodada pode ter envelhecido)" "crates/elite-daemon/src/audio.rs" 'pub fn destino_vivo'
file_has "audio v170.3: o teste do race (o trono fantasma nunca recebe stream)" "crates/elite-daemon/src/audio.rs" 'v1703_o_destino_do_move_e_provido_na_hora_do_gesto'
file_has "audio v170.3: a rodada RE-CONSULTA a lista na hora do gesto (a prova do destino vivo)" "crates/elite-daemon/src/audio.rs" 'let sinks_agora = lista_sinks();'
file_has "audio v170.3: o destino morto encerra o gesto com VOZ (o réu nomeado no audio.log)" "crates/elite-daemon/src/audio.rs" 'MORREU entre a foto e o gesto'
file_has "select v174: o mixer nativo é a porta principal do áudio" "elite/airootfs/usr/local/bin/elite-select" 'if command -v pwvucontrol >/dev/null 2>&1; then'
file_has "select v174: pavucontrol só é alternativa se pwvucontrol faltar" "elite/airootfs/usr/local/bin/elite-select" 'elif command -v pavucontrol'
file_has "audio v170.3: o routing do wireplumber segue INTOCÁVEL (o autoswitch-to-headset-profile=false é a lei)" "elite/airootfs/etc/skel/.config/wireplumber/wireplumber.conf.d/51-elite-audio-routing.conf" 'bluetooth.autoswitch-to-headset-profile = false'

# (4) O HYPRLOCK (o Enter vazio não queima PAM — as chaves re-auditadas)
file_has "hyprlock v170.3: o ignore_empty_input veste o general (o Enter no campo vazio é silencioso)" "elite/airootfs/etc/skel/.config/hypr/hyprlock.conf" 'ignore_empty_input = true'
file_has "hyprlock v170.3: o hide_cursor segue (a auditoria 1.0-109 intacta)" "elite/airootfs/etc/skel/.config/hypr/hyprlock.conf" 'hide_cursor = true'

# (5) O SKEL SEM LIXO (os 14 .bak-elite-v153-* colhidos + o backup no skel morto)
file_has "skel v170.3: a migração da colheita existe (v1703_skel_sem_lixo)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v1703_skel_sem_lixo() {'
file_line_exact "skel v170.3: a migração é CHAMADA na dose (o fóssil sai do rig vivo)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v1703_skel_sem_lixo'
file_has "skel v170.3: a renovação v153 SEM backup no skel (o mestre do pacote é a fonte)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'skel não é lixeira'
if grep -q 'bak-elite-v153-\$(date' "elite/airootfs/usr/local/bin/elite-post-upgrade"; then
    t_fail "skel v170.3: NENHUM backup datado nasce no /etc/skel (a matriz não é lixeira da dose)" "a linha de backup de era AINDA no post-upgrade"
else
    t_ok "skel v170.3: NENHUM backup datado nasce no /etc/skel (a matriz não é lixeira da dose)"
fi

# (6) O TETO DO COREDUMP (o drop-in ADMIN no pacote)
file_has "coredump v170.3: o drop-in nasce com o teto do processo (256M)" "elite/airootfs/etc/systemd/coredump.conf.d/00-elite-coredump.conf" 'ProcessSizeMax=256M'
file_has "coredump v170.3: o teto do disco (512M — o coredumpctl mantém os recentes)" "elite/airootfs/etc/systemd/coredump.conf.d/00-elite-coredump.conf" 'MaxUse=512M'
file_has "coredump v170.3: o drop-in embarca NO PACOTE (a lição E126 — nada vive só na ISO)" ".ci/build.sh" 'MOLDE[cdump_install]'
file_has "coredump v170.3: a desinstalação guarda o pacman -Qo (arquivo de outro dono nunca é colhido)" ".ci/build.sh" 'MOLDE[cdump_rm]'

# (7) O LOGOUT (o portal na vassoura — o comm truncado de 15 chars)
file_has "logout v170.3: o portal entra na vassoura (o comm xdg-desktop-por casa os DOIS)" "elite/airootfs/usr/local/bin/craft-logout" 'encerra swaync swayosd-server lxqt-policykit- xdg-desktop-por udiskie swaybg'
file_has "logout v170.3: o stop do graphical-session.target segue primeiro (o PartOf das units upstream em ação)" "elite/airootfs/usr/local/bin/craft-logout" 'systemctl --user stop graphical-session.target'

# ══════════════════════════════════════════════════════════════════════════
# v176 — A HIGIENE DO FECHAMENTO-175 (o bug crítico do pro-audio + os
#        resíduos de pós-1.0-175.0: cada cura com a agulha da prova)
# ══════════════════════════════════════════════════════════════════════════
# (a) O ÁUDIO — a causa raiz do bus congelado: o pro-audio da 0c_00.4
#     entrega `active_port: null`/`ports: []`/canais aux — o serde de
#     String RECUSAVA O ARRAY INTEIRO e o censo voltava vazio CALADO
file_has "audio v176: o active_port vira Option (o null do pro-audio não derruba mais o array inteiro)" "crates/elite-daemon/src/audio.rs" 'pub active_port: Option<String>'
file_has "audio v176: a availability da porta vira Option (null E ausente mastigados)" "crates/elite-daemon/src/audio.rs" 'pub availability: Option<String>'
file_has "audio v176: o volume lê o canal que EXISTE (front-left → mono do fifine → primeiro dos aux do pro-audio)" "crates/elite-daemon/src/audio.rs" '.or_else(|| self.canais.get("mono"))'
file_has "audio v176: o parse RECUSADO nasce no papel com a causa exata (nunca mais o silêncio que congelava o bus)" "crates/elite-daemon/src/audio.rs" 'o parse RECUSOU'
file_has "audio v176: o LC_ALL=C blinda toda chamada pactl contra a vírgula decimal do pt_BR" "crates/elite-daemon/src/audio.rs" 'Command::new("pactl").env("LC_ALL", "C")'
file_has "audio v176: o teste da bancada veste o fixture pro-audio/bluez/fifine do fechamento" "crates/elite-daemon/src/audio.rs" 'fn v176_o_pro_audio_da_bancada_parseia_inteiro'
# (b) O CRAFT-DUMP — o falso CONFERE do áudio e as frases de era
file_has "dump v176: o veredito do fio confere o VOLUME contra o wpctl (o congelado 66×50 de era era CONFERE)" "crates/craft-dump-rs/src/lib.rs" 'fn wpctl_volume'
file_has "dump v176: o exit code do pacman -Qkk sem o 'exit status:' duplicado (o Display já fala)" "crates/craft-dump-rs/src/main.rs" '"    exit code: {}"'
file_has "dump v176: o texto do canal --system do flatpak nomeia o admin (o devices=all é mão de fora)" "crates/craft-dump-rs/src/main.rs" 'o override --system pede admin'
file_has "dump v176: a frase do polkit é precisa (zero .policy é o desenho — a casa fala por .rules)" "crates/craft-dump-rs/src/lib.rs" 'nenhuma action .policy da CASA'
# (c) O SYSCTL — o '-' do hook, o regen com rede e a dedup intra-arquivo
file_has "sysctl v176: o leitor de drift do post-transaction tira o prefixo '-' da chave (o sysctl -n -chave era flag)" "elite/airootfs/usr/local/bin/elite-post-transaction" 'key="${key#-}"'
file_has "sysctl v176: a limpeza do kernel sem bbr casa a linha COM o prefixo '-'" "elite/airootfs/usr/local/bin/elite-tune" '/^-?net\.(core\.default_qdisc|ipv4\.tcp_congestion_control)/d'
file_has "sysctl v176: o regen do post-upgrade volta a entregar o trio de rede (bbr-aware — o regen de era nascia SEM)" "elite/airootfs/usr/local/bin/elite-post-upgrade" '_pu_net="-net.core.default_qdisc = fq'
file_has "sysctl v176: a DEDUP dentro do próprio conf (o fq duplicado do rig era fóssil de mão de era sob backup=)" "elite/airootfs/usr/local/bin/elite-post-transaction" 'A DEDUP DENTRO DO PRÓPRIO CONF'
# (d) O PACCACHE ÚNICO — o resumo e o timer falam a MESMA política -k1
file_has "dose v176: o resumo dos timers fala -k1 (a política única F26 — o -k2 de era divergia do texto)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'paccache(-k1 — a política única F26)/fstrim/timesyncd'
file_has "dose v176: o veredito da sessão defere o reboot FINAL ao hook pós-transação (systemd/core na mesma transação)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'o VEREDITO FINAL da fila do pacman é do hook pós-transação'
# (e) O CLEAN — o narrador do que rodou e a nota pré-reboot da saúde
file_has "clean v176: o log F8 narra o que VESTIU (o pulo F16.1 não jura mais drop_caches no mesmo segundo)" "elite/airootfs/usr/local/bin/elite-clean" 'RAM_FEZ='
file_has "clean v176: a saúde distingue falha pré-reboot (o snapper-timeline de versão velha persiste até o reboot)" "elite/airootfs/usr/local/bin/elite-clean" 'falha nascida ANTES do reboot corrente'
# (f) O DISPLAY — o réu do VRR nomeado e a marca do resume no ciclo
file_has "display v176: a FALHA VRR carrega o stderr do wlr-randr (as 3 de 22:47 ficaram sem réu)" "elite/airootfs/usr/local/bin/craft-display-switch" 'rc=$_vrr_rc stderr: ${_vrr_err:-<vazio>}'
file_has "display v176: o recover escreve a MARCA do resume (o save das 14:02:45 era o unlock puro sem S3)" "elite/airootfs/usr/local/bin/craft-display" ': > "$RESUME_MARK" 2>/dev/null || true'
# (g) O DAEMON — as 2 strings de boot sem o schedutil hardcoded
file_has "daemon v176: a voz do arranque fala o governador do DRIVER (amd-pstate-epp não fala schedutil)" "crates/elite-daemon/src/game.rs" 'o governador do DRIVER'
file_has "daemon v177: o log do pkexec fala o governador REAL DO DRIVER (voz_governador lê o scaling_driver — o schedutil nominal não mente mais no amd-pstate-epp)" "crates/elite-daemon/src/game.rs" 'voz_governador(gov, &driver_cpufreq())'
# (h) O AFINADOR — o canal da casa documentado
file_has "flatpak v176: o tuner documenta o canal --user e o --system de mão de fora" "elite/airootfs/usr/local/bin/elite-flatpak-tuner" 'O CANAL DA CASA É O --USER'


# ══════════════════════════════════════════════════════════════════════════
# v177 — A RODADA DO FECHAMENTO-176 (a dock que não mapeava janelas, o
#        mute do veredito, o swaync integrado e o polimento UI/UX)
# ══════════════════════════════════════════════════════════════════════════
# (a) A DOCK — o pontinho de VERDADE: o background-image de era nunca
#     acendeu no GTK do rig; o indicador vira WIDGET pintado por
#     background: simples (o mecanismo provado do .on da barra)
file_has "dock v177: o pontinho vira WIDGET (o Overlay + #dockdot — o background-image de era nunca renderizou)" "crates/craft-dock-rs/src/ui.rs" 'fn filho_com_pill'
file_has "dock v177: o CSS do pontinho é background: SIMPLES (a gramática do .on do gamebtn — o único provado na bancada)" "crates/elite-core/assets/theme.css" '#dockbox button.running #dockdot { background: @elite-accent; }'
file_has "dock v177: a extração do ícone atravessa o Overlay (o RawRow segue com o handle vivo do IconReady)" "crates/craft-dock-rs/src/ui.rs" 'fn img_do_botao'
file_has "dock v177: o teste da bancada veste o casamento janelas×pins (firefox + 2× foot + qalculate parado + mesa)" "crates/craft-dock-rs/src/sock.rs" 'fn v177_a_bancada_do_fechamento_176_janelas_vs_pins'
# (b) O VEREDITO DO MUDO — o erro v176 (mudo inferido do volume) morre:
#     o [MUTED] do wpctl é o chão e a mensagem DISTINGUE a doença
file_has "dump v177: o mudo do chão é o [MUTED] do wpctl (o chao_mudo=vol==0 de era gerava DIVERGE eterno a 25% mudo)" "crates/craft-dump-rs/src/lib.rs" 'fn v177_o_mudo_do_chao_e_o_mutado_do_wpctl'
file_has "dump v177: o mudo do chão viaja no veredito (pactl_mudo — a assinatura nova)" "crates/craft-dump-rs/src/lib.rs" 'pactl_mudo: Option<bool>'
file_has "dump v177: a mensagem distingue DESSINCRONIZADO (volume vivo) de CONGELADO (volume velho)" "crates/craft-dump-rs/src/lib.rs" 'DESSINCRONIZADO'
file_has "dump v177: o chamador passa o par do wpctl (volume E mudo)" "crates/craft-dump-rs/src/main.rs" '.map(|(v, m)| (Some(v), Some(m)))'
# (c) O SWAYNC INTEGRADO — o relógio ganha a central e a lua do DND
file_has "bar v177: o DIREITO do relógio abre a central do swaync (a integração que faltava — 13 notificações escondidas)" "crates/craft-bar-rs/src/ui.rs" '"swaync-client", "-t", "-sw"'
file_has "bar v177: o MEIO do relógio COPIA data/hora (a cópia do direito muda de dedo — a função não morre)" "crates/craft-bar-rs/src/ui.rs" 'O MEIO COPIA DATA/HORA'
file_has "bar v177: a LUA DO DND ao lado do relógio (o indicador discreto — o leitor é o -D puro de v178)" "crates/craft-bar-rs/src/ui.rs" 'fn refresca_dnd'
file_has "bar v177: o ASSENTO DO POP-UP ABERTO (o ícone do módulo acende enquanto o chooser vive)" "crates/craft-bar-rs/src/ui.rs" 'fn acende_assento_popover'
# v178 — O W-S-n MORRE (a ordem da auditoria-178: SEM atalho de teclado
# para a central — o clique direito do relógio é a porta única)
file_hasnt "rc v178: o W-S-n NÃO EXISTE mais (sem atalho de teclado para a central — o clique direito do relógio é a porta única)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<keybind key="W-S-n">'
file_hasnt "rc v178: o Execute do swaync-client do W-S-n não fica órfão no corpo" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'swaync-client -t -sw'
# (d) O PRINT DO 75% — a tela inteira sem a tecla Print
file_has "rc v177: W-A-p é a TELA INTEIRA do Aula F75 (a lacuna do fechamento-176 — nenhum W-A-* no corpo)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" '<keybind key="W-A-p">'
file_has "rc v177: o comentário dos screenshots fala a língua nova (W-S-p região · W-A-p tela · W-p projeção)" "$AIROOTFS/etc/skel/.config/labwc/rc.xml" 'W-S-p = região, W-A-p = tela'
# (e) O CLEAN — o stdout narra o que vestiu e o lock solta no fim
file_has "clean v177: o CABEÇALHO da fase RAM fala RAM_FEZ (o stdout não jura gesto que não vestiu)" "$AIROOTFS/usr/local/bin/elite-clean" 'step "fase 1 · RAM: só a medição'
file_has "clean v177: o RESUMO final veste o narrador RAM_FEZ (a prova do fechamento-176: '+0 MiB (pagecache limpo…)' sem root)" "$AIROOTFS/usr/local/bin/elite-clean" '"${RAM_FEZ:-nada vestiu nesta passada}"'
file_has "clean v177: o LOCK SOLTA quando a limpeza acaba (o read final de era segurava o flock por 11 min)" "$AIROOTFS/usr/local/bin/elite-clean" 'flock -u 9'
# (f) O OSD COM PELE — o cartão que nascia quadrado colado no relógio
file_has "osd v177: o #osdpill TEM pele na mestra (o card nasce da família dos popovers — escuro translúcido, raio 14)" "crates/elite-core/assets/theme.css" '#osdpill {'
file_has "osd v177: o OSD desce ABAIXO da barra (margin_top 44 — o cartão de era nascia em y≈0 tapando o relógio)" "crates/craft-tools/src/bin/craft-osd.rs" 'set_margin(gtk4_layer_shell::Edge::Top, 44)'
file_has "osd v177: o --bar N acrescenta a régua do volume (o elite-select passa o percentual vivo)" "crates/craft-tools/src/bin/craft-osd.rs" 'if a == "--bar" {'
file_has "select v177: o OSD do volume veste a escada de ícones (high ≥66 · medium ≥33 · low)" "$AIROOTFS/usr/local/bin/elite-select" 'audio-volume-medium-symbolic'
file_has "select v177: o rótulo amigável do pro-audio (o sufixo 'Pro' de perfil sai — o DEVICE fala)" "$AIROOTFS/usr/local/bin/elite-select" "s/ Pro( [0-9]+)?$//"
# (g) O LOCK — o scrim mais frio e o rodapé que lê
file_has "lock v177: o scrim desce (brightness 0.5 — as faixas claras param de competir com o texto)" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'brightness = 0.500000'
file_has "lock v177: a pílula da senha MAIS opaca (o conteúdo atrás para de vazar dentro do campo)" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'rgba(24, 24, 37, 0.82)'
file_has "lock v177: o rodapé 'sessão bloqueada' ganha corpo (14px · 0.85 · sombra)" "$AIROOTFS/etc/skel/.config/hypr/hyprlock.conf" 'font_size = 14'
# (h) OS POPovers — o switch que mentia, a grade torta e a fonte mista
file_has "popover v177: o switch do Manter acordado lê-se pela TRILHA (OFF grafite · ON acento — o default claro de era parecia ligado)" "crates/elite-core/assets/theme.css" '#popoverwin switch:checked { background: @elite-accent; }'
file_has "popover v177: o ícone da linha selecionada veste o ESCURO (o branco sobre roxo claro lia-se mal)" "crates/elite-core/assets/theme.css" '#popoverwin list row.selecionado image { color: @elite-base; }'
file_has "popover v177: a família tipográfica é a da BARRA (JetBrainsMono NF — a Iosevka ausente misturava os glifos)" "crates/elite-core/assets/theme.css" '#popoverwin {'
file_has "popover v177: a grade de chips alinhada (fileira homogênea com hexpand — as bordas casam)" "crates/craft-portal-chooser/src/ui.rs" 'A GRADE ALINHADA'
file_has "popover v177: a MEIA-LUA do Suspender (a seta ⊖ de era não falava de dormir)" "crates/craft-portal-chooser/src/ui.rs" 'weather-clear-night-symbolic'
file_has "switch v177: o subtítulo do VRR completo ('aplica na tela principal') e o ícone de sincronização" "$AIROOTFS/usr/local/bin/craft-display-switch" 'emblem-synchronizing-symbolic'
# (i) O CALENDÁRIO E O MENU — o hoje que lê e o respiro horizontal
file_has "cal v177: o HOJE veste o nítido (o número do dia atual saía da cor DIM)" "crates/elite-core/assets/theme.css" 'label.today {'
file_has "menu v177: o respiro horizontal dos popovers GTK (padding.x 12)" "$SKEL_LABWC/themerc-override" 'menu.items.padding.x: 12'

# ══ v178 (1.0-178.0) · A AUDITORIA-178 — A PONTE DA DOCK, O FECHO
#    UNIVERSAL DOS OVERLAYS, A LUA QUE NÃO VIRA O DND E O DRIFT ══
# (a) P1 — A PONTE VIVA DA DOCK: o registro da mãe dos idles que NUNCA
#     foi chamado (o dock.log de era sem UMA linha do fio; TODO quadro
#     do bus caía no ESTADO_UI None — pins sem pontinho, zero separador,
#     zero app aberto, o menu que não descia no Alt+Tab e o W-S-d morto)
file_has "dock v178: A PONTE REGISTRA A MÃE DOS IDLES (o registro que faltava — TODO entrega() da dock caía no None de era)" "crates/craft-dock-rs/src/ui.rs" 'registra_estado(&st);'
file_has "dock v178: O CONTRATO DA BANCADA no fio (o payload real: firefox + 2× foot SEM StartupWMClass + wdisplays não-fixado)" "crates/craft-dock-rs/src/sock.rs" 'fn v178_o_payload_real_da_bancada_atravessa_o_fio_e_acende_a_dock'
# (b) P2 — O FECHO UNIVERSAL: a ativação de toplevel E o verbo overlays
#     vestem a LISTA COMPLETA (gaveta + cards do craft-portal-chooser +
#     painel do swaync + broadcast aos menus de camada)
file_has "daemon v178→v186: o FECHO UNIVERSAL DOS OVERLAYS DA CASA (exceto_pid/cards/painel — a função única da lista completa)" "crates/elite-daemon/src/main.rs" 'fn fecha_overlays_da_casa(exceto_pid: Option<u32>, cards: bool, painel: bool)'
file_has "daemon v178: os CARDS do Projeção/Energia descem pelo comm TRUNCADO de 15 (o kernel corta 'craft-portal-chooser')" "crates/elite-daemon/src/main.rs" '"craft-portal-ch"'
file_has "daemon v178: o PAINEL do swaync desce no fecho (-cp idempotente — o clique direito do relógio segue o dono do toggle)" "crates/elite-daemon/src/main.rs" '"/usr/bin/swaync-client", &["-cp"]'
file_has "bar F20→v186: o DIREITO do relógio desce os irmãos da barra ANTES do toggle da central (painel=false)" "crates/craft-bar-rs/src/ui.rs" 'fecha_overlays_para_central(&st);
            solta(&["swaync-client", "-t", "-sw"]);'
file_has "daemon v178→v186: o verbo overlays veste o fecho universal (o caminho do A-Tab do rc.xml)" "crates/elite-daemon/src/nucleo.rs" 'crate::fecha_overlays_da_casa(exceto_pid, cards, painel);'
file_has "daemon v178→v186: a ativação de toplevel veste o MESMO fecho (o F27 de sempre com a lista completa)" "crates/elite-daemon/src/wayland.rs" 'crate::fecha_overlays_da_casa(None, true, true);'
# v179 — A CRENÇA DE v178 MORREU COM A CURA: o EXCLUSIVE nunca foi
#     hardcoded (o upstream tem a flag -k desde ≤v0.5.0) — o contrato
#     pina a CURA: a flag veste e o fecho universal desce a gaveta no
#     primeiro A-Tab (ver a seção v179 abaixo)
file_has "gaveta v179: A FLAG -k veste (keyboard on-demand — o A-Tab chega ao labwc: a ÚNICA FALHA do manifesto da auditoria-178 morre)" "$AIROOTFS/usr/local/bin/craft-apps" 'nwg-drawer -k -fm thunar'
file_hasnt "gaveta v179: a crença de v178 'EXCLUSIVE hardcoded' NÃO volta ao papel (a limitação honesta virou cura pela flag do upstream)" "$AIROOTFS/usr/local/bin/craft-apps" 'EXCLUSIVE hardcoded'
# v178 — P4.2 — A GARANTIA DO ASSENTO .ON PARA AS OUTRAS PORTAS (o print
#     10 da auditoria abriu o popover PELO COMANDO, sem clique — o vigia
#     do pidfile acende o assento do W-p/menu.xml pelo inotify)
file_has "bar v178: o VIGIA DO PIDFILE dos popovers (o assento .on acende para o W-p e o menu.xml — a cabeça do título nomeia o dono)" "crates/craft-bar-rs/src/ui.rs" 'fn arma_vigia_popovers'
# v178-correção — A RUN 51990690687 (o primeiro Canal da 178): o closure
#     do connect_changed entrega &File, nunca Option — o and_then do
#     rascunho morreu com E0599 na ui.rs:2270 e o 178.0 NUNCA publicou.
#     O idioma do pins_watch da dock (basename().map(...)) é o que o
#     Canal já provou verde — a porteira agora pina o meneio inteiro
#     (o and_then fantasma nunca volta a compilar-verde de mentira).
file_has "bar v178: o nome do papel do vigia lê o basename do &File (o and_then de Option inexistente matou o Canal da 178 — o idioma é o da dock)" "crates/craft-bar-rs/src/ui.rs" '.basename()'
file_has "bar v178: o basename do vigia vira String pelo to_string_lossy (a prova do compile da run 51990690687)" "crates/craft-bar-rs/src/ui.rs" '.map(|b| b.to_string_lossy().into_owned())'
file_hasnt "bar v178: o and_then no &File do connect_changed NÃO volta (E0599 — a classe que só o Canal pega, agora pinada)" "crates/craft-bar-rs/src/ui.rs" '.and_then(|f| f.basename())'
# (c) P3 — A LUA DO DND QUE NÃO VIRAVA O ESTADO: o -d de v177 era o
#     --toggle-dnd do swaync 0.12.7 (a barra alternava o Não Perturbe a
#     cada 30s sozinha) — o -D é o GET; o subscribe acorda a lua nos
#     eventos de notificação e o belt cobre o toggle do painel
file_has "bar v178: a lua do DND lê o GET de verdade (o -d de era era o TOGGLE — a loteria do print 07)" "crates/craft-bar-rs/src/ui.rs" '.arg("-D")'
file_hasnt "bar v178: o TOGGLE -d da lua NÃO volta (a barra jamais vira o Não Perturbe sozinha)" "crates/craft-bar-rs/src/ui.rs" '.arg("-d")'
file_has "bar v178: a assinatura do swaync (-s add/close — a thread de fundo que renasce com a coveira)" "crates/craft-bar-rs/src/ui.rs" 'fn ouve_swaync_subscribe'
file_has "swaync v178: o horário ABSOLUTO (o 'Now'/'31 mins ago' do swaync é inglês hardcoded — sem i18n no 0.12.7)" "$AIROOTFS/etc/skel/.config/swaync/config.json" '"relative-timestamps": false'
# (h) O P4 DO SWAYNC RESOLVIDO COM PROVA + O NOME DE GENTE NA TELA
#     (v181/P4·E): o "time-format" pedido NÃO EXISTE no swaync (o esquema
#     é strict additionalProperties:false + man swaync(5) + a feature
#     request #760 aberta upstream) E o relativo é INGLÊS HARDCODED (a lei
#     v178: '31 mins ago' sem i18n numa casa pt-BR) — a resolução viaja
#     NO PAPEL: o absoluto neutro segue, a chave inexistente NUNCA
file_has "swaync v181/P4: a resolução honrada — o ABSOLUTO neutro de idioma segue (o %H:%M é a feature request #760 aberta upstream; o relativo é o inglês hardcoded da lei v178 — a fase 20 local flagrou o flip e o selo foi refeito)" "$AIROOTFS/etc/skel/.config/swaync/config.json" '"relative-timestamps": false'
file_hasnt "swaync v181/P4: a chave time-format NUNCA (inexistente no esquema do swaync — a chave cega seria config-mentira E33; upstream #760 aberta)" "$AIROOTFS/etc/skel/.config/swaync/config.json" '"time-format"'
file_has "audio v181/P4: o NOME DE GENTE na nota da troca (a régua palavra por palavra do nome_curto do elite-select — a tela nunca mais mostra alsa_output.pci-…)" "crates/elite-daemon/src/audio.rs" 'pub fn nome_amigavel'
file_has "audio v181/P4: o veredito da TROCA carrega a descricao (a boca de gente nasce na decisão pura — testada)" "crates/elite-daemon/src/audio.rs" 'Trocar { sink: String, descricao: String, motivo:'
file_has "audio v181/P4: a nota da troca veste o nome de gente (o log forense fica com o nome técnico de sempre)" "crates/elite-daemon/src/audio.rs" 'nome_amigavel(descricao, sink)'
file_has "swaync v178: a lista PLANA (o cabeçalho recolhido do agrupamento nunca vestiu a pele da casa)" "$AIROOTFS/etc/skel/.config/swaync/config.json" '"notification-grouping": false'
file_has "swaync v178: a BANDA CINZA de foco do primeiro card morre (a keynav segue viva — a PINTURA é que morreu)" "$AIROOTFS/etc/skel/.config/swaync/style.css" '.notification-row:focus'
file_has "swaync v178: o Limpar veste o texto de RÓTULO (o @red de era lia-se como perigo)" "$AIROOTFS/etc/skel/.config/swaync/style.css" 'color: @subtext0;'
# (d) P4 — O DRIFT E OS RÉUS DE ALWAYS: a migração da auditoria-178
#     (W-A-p · W-S-n · padding 12 · menu.xml · dock-pins · keyring ·
#     swaync), o fóssil do dock-pins, o guard que espera o PAM
file_has "upgrade v178: A MIGRAÇÃO DO DRIFT da auditoria-178 (grep-gated por peça · backup único · juiz de XML/JSON)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v178_migra_drift'
file_has "upgrade v178: a porta do juiz da CI (o rig de mentira da fase 45)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'juiz-v178'
file_has "upgrade v178: o W-A-p NASCE no rc.xml dos rigs (a âncora é o bloco W-S-p; sem ele o </keyboard>)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'command=\"craft-shot full\"'
file_has "upgrade v178: o W-S-n dos rigs que vestiram a v177 MORRE no drift" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'A CENTRAL DE NOTIFICAÇÕES NO W-S-n'
file_has "upgrade v178: o respiro 12 do themerc veste nos rigs (a linha exata de era)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'menu\.items\.padding\.x: 8'
file_has "upgrade v178: o fóssil brave-origin/PyGObject sai do dock-pins dos rigs" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'PyGObject lança TypeError'
file_has "upgrade v178: o guard do keyring ESPERA O PAM nos rigs (pgrep OU o socket de controle — a corrida fecha)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'O GUARD ESPERA O PAM'
file_has "autostart v178: o guard ESPERA O PAM no mestre (até 2s — o journal 'already initialized' da corrida morre)" "$AIROOTFS/etc/skel/.config/labwc/autostart" 'v178 — O GUARD ESPERA O PAM'
file_has "dock-pins v178: o fóssil brave-origin/PyGObject SAIU do skel (a dock é Rust desde a 2.0)" "$AIROOTFS/etc/skel/.config/elite/dock-pins" 'v178 — O PARÁGRAFO DE v2.1.1 SAIU'
file_hasnt "dock-pins v178: o PyGObject de era NÃO volta ao skel" "$AIROOTFS/etc/skel/.config/elite/dock-pins" 'PyGObject'

# ══ v178 (fechamento da auditoria-agente) · OS TRÊS RESTOS — o contrato
#     do skel dock.css honrado, o juiz de XML no PORTÃO e o coletor da
#     próxima auditoria sem o ruído do printf ══
file_has "dock v178-fechamento: o USR2 RELÊ A PELE junto dos pins (a promessa do skel dock.css de 1.0-104 era só comentário — o provedor antigo sai do display, o cascade nunca duplica)" "crates/craft-dock-rs/src/ui.rs" 'PROVEDOR_CSS'
file_has "dock v178-fechamento: o provedor antigo SAI do display no recarregamento (o cascade limpo — o load de era empilhava)" "crates/craft-dock-rs/src/ui.rs" 'style_context_remove_provider_for_display'
file_has "upgrade v178-fechamento: o juiz de XML NO PORTÃO da migração (a simetria com o juiz de JSON — o papel doente NUNCA veste)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" '_v178_xml_ok'
file_has "mega-diag: o coletor da casa com a gramática do printf são (a lição da auditoria-178: 21 cabeçalhos viraram ruído '-- opção inválida')" "scripts/mega-diagnostico.sh" "printf '\\n=== %s ===\\n'"
file_hasnt "mega-diag: o printf '--' de era NÃO VOLTA no coletor (o formato é SEMPRE explícito — o texto é SEMPRE argumento)" "scripts/mega-diagnostico.sh" 'printf "---'

# ══ v179 (1.0-179.0) · O FECHAMENTO DA AUDITORIA-178 + A HIGIENE DO ══
#    CICLO — a ÚNICA FALHA do manifesto morre, o isolamento por mesa
#    volta a ser verdade, os tooltips ficam enxutos e o ciclo de
#    atualização/limpeza ganha teto, rotação, sweep e gate
# (a) O ISOLAMENTO POR MESA (a prova da SECAO 17 da auditoria-178:
#     "6 na presença ativa" na mesa 1 E na mesa 2 — o labwc 0.20.3 não
#     emite o output_leave na troca de viewport e a presença F11 ficava
#     Some(true) para janela de outra mesa PARA SEMPRE): a varredura do
#     define() — a TAG é a autoridade na troca
file_has "daemon v179: A VARREDURA DA PRESENÇA NA TROCA (a tag fora da mesa nova = Some(false) — o réu da SECAO 17)" "crates/elite-daemon/src/workspace.rs" 'pub fn presenca_apos_troca_de('
file_has "daemon v179: o gancho da varredura veste no define (TODO caminho que muda a corrente atravessa ele)" "crates/elite-daemon/src/workspace.rs" 'fn varre_presenca_na_troca('
file_has "daemon v179: o contrato da varredura no rig de mentira (a janela da outra mesa perde a presença; a da mesa nova fica)" "crates/elite-daemon/src/workspace.rs" 'fn v179_a_troca_de_mesa_varre_a_presenca_das_outras_mesas'
file_has "daemon v179: a janela SEM entradas nunca é inventada (a varredura só LIMPA mentira — o None de sempre)" "crates/elite-daemon/src/workspace.rs" 'fn v179_a_varredura_respeita_a_janela_sem_entrada'
# (b) OS TOOLTIPS ENXUTOS (a SECAO 22: o bbox do tooltip da sessão
#     media 880px de largura — linha única de 80 chars; o mapa da rede
#     tinha 88 chars): duas linhas curtas, título na cara
file_has "bar v179: o tooltip da SESSÃO em duas linhas (o bbox de 880px de era morre)" "crates/craft-bar-rs/src/ui.rs" '"Sessão e energia\nBloquear'
file_has "bar v179: o MAPA DA REDE enxuto (88 chars de era em ~60 — a bolha para de esticar)" "crates/craft-bar-rs/src/state.rs" 'clique: gerenciar · direito: rádio Wi-Fi · scroll: cabo/Wi-Fi'
file_has "bar v179: o tooltip do JOGO em duas linhas (a mesma régua enxuta da rede)" "crates/craft-bar-rs/src/state.rs" 'clique: ligar · scroll: trocar perfil'
# (c) A HIGIENE DO CICLO — elite-sweep: .pacsave/.pacnew órfãos de
#     pacotes removidos (dono-ciente: o drift de pacote VIVO é do
#     dono, a casa nunca faz merge) + staging velho do [elite-local]
file_has "sweep v179: OS FÓSSEIS DE PACOTE REMOVIDO colhidos (o linux-cachyos-bore.preset.pacsave da SECAO 2 — sem dono no caminho-base)" "$AIROOTFS/usr/local/bin/elite-sweep" 'fóssil de pacote removido colhido'
file_has "sweep v179: o veredito de dono é o pacman -Qo do caminho-base (o .pacnew de pacote vivo é INTOCADO)" "$AIROOTFS/usr/local/bin/elite-sweep" 'pacman -Qo -- "$_base"'
file_has "sweep v179: o STAGING VELHO do [elite-local] colhido por vercmp (só o mais VELHO que o instalado sai; o db do file:// fica ÍNTEGRO)" "$AIROOTFS/usr/local/bin/elite-sweep" 'staging velho do elite-system colhido'
file_has "sweep v179: o fóssil do pacote MORTO elite-craft sai do staging (E50 — o replaces do elite-system já o limpa dos rigs)" "$AIROOTFS/usr/local/bin/elite-sweep" 'fóssil do pacote morto colhido'
# (d) A HIGIENE DO CICLO — elite-post-upgrade: o teto de backups e a
#     rotação dos logs da casa (a SECAO 11: 166/216/172KB append-only)
file_has "upgrade v179: A HIGIENE DO CICLO veste nos rigs (o teto dos backups + a rotação dos logs ~/.cache/elite)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v179_higiene_ciclo'
file_has "upgrade v179: a porta do juiz da CI (o rig de mentira com 5 backups e um log de 300KB)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'juiz-v179'
file_has "upgrade v179: o teto são os 3 backups .bak-elite-* MAIS RECENTES por alvo (o fóssil colhido um a um com voz no tlog)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'sort -rn | tail -n +4'
file_has "upgrade v179: a rotação é a CAUDA de 256KB in-place (tail -c sem python — a lei E35.1; o inode/dono/modo seguem os do original)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'tail -c 262144'
file_hasnt "upgrade v179: a rotação NÃO remove o arquivo do dono (a escrita é in-place pelo cat — o inode sobrevive)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'mv -f -- "$_v179_tmp" "$_v179_log"'

# (f) A COLHEITA DA v179 SAI DE TRÁS DA PORTA MORTA (v181/P3): a regra
#     morava no elite-sweep, mas a UNIT do varredor (Condition
#     !firstboot-done) nunca acende em rig maduro — o .pacsave do bore
#     sobreviveu à v179 no rig do dono; a DOSE E129 passa a convocar o
#     varredor (a lei §4: a correção veste no pacman -Syu, nada depende
#     do firstboot — e a unit segue 1×, zero trabalho novo por boot)
file_has "upgrade v181: A COLHEITA DA v179 SAI DE TRÁS DA PORTA MORTA (a unit do varredor nunca acende no rig maduro — a dose E129 convoca o varredor em toda transação)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v181_colheita_ciclo'
file_has "upgrade v181: o varredor convocado é o MESMO bin da unit (a fonte única da colheita v179 — os contratos do sweep seguem verdes) e o juiz da CI planta o dele" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'ELITE_JUIZ_SWEEP'
file_has "upgrade v181: a voz do varredor veste no PAPEL da dose (cada colheita nomeada no tlog — a evidência segue a transação, não o journal da unit)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'v181 (sweep): '
file_has "upgrade v181: a colheita na dose é idempotente (a 2ª passada sem fósseis é o no-op com linha no papel)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'linha(s) de papel'
file_has "upgrade v181: a porta do juiz da CI (o rig de mentira: órfão sai, .pacnew vivo fica, staging velho sai, db íntegro)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'juiz-v181'
# (g) A HIGIENE DOS COREDUMPS VESTE O VACUUM OFICIAL (v181/P5): o rig do
#     dono acumulava ~220MB/7d de crashes terceiros (Discord/Hydra/Steam/
#     Firefox — nenhum da casa) sem juiz de tempo oficial: o passo de era
#     apagava o ARQUIVO com find e deixava o FANTASMA no journal (o
#     coredumpctl list jurava dump que o dump não achava), o Storage= da
#     casa nunca foi PINADO (o v170.3 vestiu só os tetos) e a fileira
#     'Core dumps' da tabela do resumo era fóssil sem alimento
file_has "clean v181/P5: o coredumpctl vacuum 7d OFICIAL na fase 1 (o arquivo E o registro do journal saem juntos — o fantasma da lista morre)" "$AIROOTFS/usr/local/bin/elite-clean" 'coredumpctl vacuum 7d'
file_has "clean v181/P5: o vacuum mora no passo 'coredumps velhos' da FASE 1 (a porta automática 100% segura — a fase 2 segue interativa de sempre)" "$AIROOTFS/usr/local/bin/elite-clean" 'step "fase 1 · coredumps velhos (>7 dias)"'
file_has "clean v181/P5: o veredito do vacuum é o rc do PRÓPRIO comando no papel (o srun de raiz devolve 0 até para comando morto — o narrador v176 não mente)" "$AIROOTFS/usr/local/bin/elite-clean" '|| _cdv_rc=$?'
file_has "clean v181/P5: o vacuum é medido antes/depois e alimenta a fileira 'Core dumps' da tabela do resumo (a fileira fóssil ganha alimento — a régua do passo do journal)" "$AIROOTFS/usr/local/bin/elite-clean" 'add_mib "$_cdd" "Core dumps"'
file_has "clean v181/P5: o find de era segue de RETAGUARDA (o órfão sem registro no journal é invisível para o vacuum — e o plano B dos rigs sem o subcomando)" "$AIROOTFS/usr/local/bin/elite-clean" 'find /var/lib/systemd/coredump -type f -mtime +7 -delete'
file_has "coredump v181/P5: o Storage=external PINADO no drop-in da casa (o core vira arquivo com registro no journal — a perícia do coredumpctl dump vive)" "$AIROOTFS/etc/systemd/coredump.conf.d/00-elite-coredump.conf" 'Storage=external'
file_hasnt "coredump v181/P5: NUNCA Storage=none no drop-in da casa (a forense morre no ato — a lei do dono)" "$AIROOTFS/etc/systemd/coredump.conf.d/00-elite-coredump.conf" 'Storage=none'
file_hasnt "coredump v181/P5: NUNCA Storage=journal no drop-in da casa (o core inteiro no journal paga a conta junto com os logs de todos)" "$AIROOTFS/etc/systemd/coredump.conf.d/00-elite-coredump.conf" 'Storage=journal'
# (e) A HIGIENE DO CICLO — o GATE DE APOSENTADORIA do elite-keyring-fix:
#     o selo de saúde nasce do craft-fix-keys na PROVA (contagem real +
#     CachyOS no anel), o serviço nem nasce com ele em pé e a RE-ARMAÇÃO
#     é da transação (o gnupg mais novo que o selo o derruba — nunca
#     do relógio: um keyring novo no -Syu devolve a vigília na hora)
file_has "keyring v179: O GATE DE APOSENTADORIA na unit (o selo em pé = o serviço NEM NASCE — zero gpg, zero ruído no journal)" "$AIROOTFS/etc/systemd/system/elite-keyring-fix.service" 'ConditionPathExists=!/var/lib/elite/keyring-saudavel'
file_has "keyring v179: o selo nasce do craft-fix-keys na prova de saúde (a contraparte do gate — caminho absoluto, a lei E29.1)" "$AIROOTFS/usr/local/bin/craft-fix-keys" '_selo_saude'
file_has "keyring v179: o SELO SÓ É DO ROOT (o usuário da sessão nunca carrega o selo do sistema)" "$AIROOTFS/usr/local/bin/craft-fix-keys" 'KR_SELO="/var/lib/elite/keyring-saudavel"'
file_has "keyring v179: a RE-ARMAÇÃO é da transação (o gnupg mais novo que o selo o derruba no hook)" "$AIROOTFS/usr/local/bin/elite-post-transaction" 'find /etc/pacman.d/gnupg -newer /var/lib/elite/keyring-saudavel'

# ── v180 — O MEGA-AUDIT DA CASA NASCE NO REPO (o fechamento da versão:
#     as CINCO CURAS das rodadas 205754/210017 viram contratos de árvore)
file_exists "mega-audit v180: o instrumento de prova mora no repo (a auditoria do ciclo com MANIFESTO + SHA256SUMS)" "scripts/elite-mega-audit.sh"
file_has "mega-audit v180: a identidade da versão (v180-mega-1.2 — a cura das rodadas 205754/210017)" "scripts/elite-mega-audit.sh" 'v180-mega-1.2'
file_has "mega-audit v180 CURA 1: a ceifa do lixo stale do testes-ao-vivo ANTES de coletar (o gaveta-metricas de era carregava a rodada anterior)" "scripts/elite-mega-audit.sh" 'CURA 1: a rodada nova nasce limpa'
file_has "mega-audit v180 CURA 2: o GATE DO PROCESSO — toda foto da gaveta espera o pgrep do nwg-drawer (a foto do foot com diff 4% nunca mais vira OK cego)" "scripts/elite-mega-audit.sh" 'espera_gaveta'
file_has "mega-audit v180 CURA 3: a JANELA-SONDA da mesa 1 (presença provada, SHA distinto ou PULADO honesto)" "scripts/elite-mega-audit.sh" 'elite-sonda-mesa'
file_has "mega-audit v180 CURA 4: o keyring-fix-gate julgado pelo systemctl cat (o show engole o Condition com múltiplas diretivas)" "scripts/elite-mega-audit.sh" 'systemctl cat elite-keyring-fix.service'
file_has "mega-audit v180 CURA 5: o Secret Service diferenciado (dono REAL com PID != activatable, com probe Ping no --assistido)" "scripts/elite-mega-audit.sh" 'org.freedesktop.DBus.Peer Ping'
file_has "mega-audit v180: o ciclo completo pre/pos/limpa com estado persistente entre o reboot (session_dir + boot_id no cache da casa)" "scripts/elite-mega-audit.sh" 'mega-audit.state'
file_has "mega-audit v180: o pacote da auditoria nasce com prova criptográfica (MANIFESTO + SHA256SUMS + tar.gz)" "scripts/elite-mega-audit.sh" 'SHA256SUMS.txt'
if command -v shellcheck >/dev/null 2>&1; then
    if shellcheck -S warning -x scripts/elite-mega-audit.sh >/dev/null 2>&1; then
        t_ok "mega-audit v180: nasce shellcheck-limpo (-S warning, o mesmo passo dos irmãos de scripts/)"
    else
        t_fail "mega-audit v180: nasce shellcheck-limpo" "$(shellcheck -S warning -x scripts/elite-mega-audit.sh 2>&1 | head -4 | tr '\n' ' ')"
    fi
else
    t_skip "mega-audit v180: nasce shellcheck-limpo" "shellcheck ausente no ambiente (o CI instala)"
fi

# ══ v183 (1.0-183.0) · LOTE 1 DA AUDITORIA — boot/shell, zero-Python e ══
#    a higiene do customize/post-upgrade
CD_V183="$AIROOTFS/usr/local/bin/craft-display"
_cd_v183_mk="$(grep -n 'mkdir -p "$RUN_E"' "$CD_V183" 2>/dev/null | head -1 | cut -d: -f1)"
_cd_v183_lk="$(grep -n 'exec 8>"$APPLY_LOCK"' "$CD_V183" 2>/dev/null | head -1 | cut -d: -f1)"
if [ -n "$_cd_v183_mk" ] && [ -n "$_cd_v183_lk" ] && [ "$_cd_v183_mk" -lt "$_cd_v183_lk" ]; then
    t_ok "display v183: o apply-boot cria o RUN_E ANTES do flock (o lock nasce no diretório que pode não existir)"
else
    t_fail "display v183: o apply-boot cria o RUN_E antes do flock" "mkdir=$_cd_v183_mk lock=$_cd_v183_lk"
fi
unset _cd_v183_mk _cd_v183_lk
file_has "display v183: o save-event recusa o estado VAZIO cru (o md5 de era nunca ficava vazio — a guarda era morta)" "$CD_V183" '_estado_agora="$(state_keys 2>/dev/null)"'
file_has "display v183: a guarda do save-event finalmente compara o estado cru" "$CD_V183" '[ -z "$_estado_agora" ]'
file_hasnt "display v183: o md5sum do estado sai do save-event (a guarda volta a morder)" "$CD_V183" 'state_keys 2>/dev/null | sort | md5sum'
file_has "select v183: o parser dos sinks é o TEXTO puro do pactl (sem JSON, sem Python)" "$SEL" '"$PACTL" list sinks'
file_hasnt "select v183: ZERO python3 no seletor" "$SEL" 'python3'
file_hasnt "select v183: ZERO -f json no seletor" "$SEL" '-f json'
file_has "select v183: o corte dos separadores ' (' ',' ' —' preservado no awk" "$SEL" 'index(d, " (")'
file_hasnt "customize v183: o pacman -Rns gnome-keyring da E115 NÃO volta (a F16 é a dona — Secret Service e PAM)" "elite/fragments/elite-customize.sh" 'pacman -Rns --noconfirm gnome-keyring'
file_hasnt "customize v183: o eco de erro E115 do keyring também morre" "elite/fragments/elite-customize.sh" 'ELITE E115: gnome-keyring'
file_hasnt "upgrade v183: o bloco 1.0-93 duplicado do GRUB NÃO volta (o rebuild fantasma 4× da 1ª dose)" "$AIROOTFS/usr/local/bin/elite-post-upgrade" 'o cmdline 1.0-93 vale no PRÓXIMO boot'
_n_v183_mit="$(grep -c '_ensure_token /etc/default/grub mitigations=off' "$AIROOTFS/usr/local/bin/elite-post-upgrade" 2>/dev/null || true)"
_n_v183_wd="$(grep -c '_ensure_token /etc/default/grub nowatchdog' "$AIROOTFS/usr/local/bin/elite-post-upgrade" 2>/dev/null || true)"
if [ "$_n_v183_mit" = 1 ] && [ "$_n_v183_wd" = 1 ]; then
    t_ok "upgrade v183: mitigations=off/nowatchdog UMA vez só (o bloco GRUB duplicado saiu — 3 mkconfig na 1ª dose, não 4)"
else
    t_fail "upgrade v183: os tokens GRUB entram UMA vez (sem bloco duplicado)" "mitigations=$_n_v183_mit nowatchdog=$_n_v183_wd"
fi
unset _n_v183_mit _n_v183_wd


# ══ v184 (1.0-184.0) · LOTES 2/3/4 DA AUDITORIA — a posse/locks Rust, ══
#    os portões honestos, a hermetização, o guard/workflow do pacote
#    único e o relatório único (scripts/elite-mega-dump.sh)

# ── Lote 2 · POSSE, LOCKS E O FIO (C6–C11, C13, M5, M10) ───────────────
file_has "daemon C7: o veredito do flock distingue LIVRE/OCUPADO/ERRO (enum nomeado)" "crates/elite-daemon/src/supervise.rs" 'enum VereditoFlock {'
file_has "daemon C7: o fd herdado só vale com identidade provada (path/inode/owner/flock)" "crates/elite-daemon/src/supervise.rs" 'fn valida_fd_lock(fd: libc::c_int, caminhos: &[PathBuf]) -> bool {'
file_has "daemon C7: o CLOEXEC é restaurado no fd da posse após validar" "crates/elite-daemon/src/supervise.rs" 'fn restaura_cloexec(fd: libc::c_int) {'
file_has "daemon C7: o guarda só confia no ELITE_LOCK_FD com o marcador de reexec" "crates/elite-daemon/src/supervise.rs" 'let marcador = std::env::var("ELITE_LOCK_REEXEC").ok().as_deref() == Some("1");'
file_has "daemon C7: o reexec veste o marcador junto do fd" "crates/elite-daemon/src/main.rs" 'std::env::set_var("ELITE_LOCK_REEXEC", "1");'
file_has "daemon C7: o env do reexec é consumido (não vaza para os filhos)" "crates/elite-daemon/src/supervise.rs" 'std::env::remove_var("ELITE_LOCK_FD");'
file_has "daemon C7: o teste do fd herdado cobre identidade e CLOEXEC" "crates/elite-daemon/src/supervise.rs" 'fn c7_o_fd_herdado_so_e_posse_com_identidade_e_cloexec() {'
file_has "daemon M10: VERSION nasce do Cargo.toml (fim do literal defasado)" "crates/elite-daemon/src/main.rs" 'const VERSION: &str = env!("CARGO_PKG_VERSION");'
file_hasnt "daemon M10: o literal 2.2.0 de era não volta" "crates/elite-daemon/src/main.rs" '"2.2.0"'
file_has "dock C8: o papel da instância carrega PID + starttime" "crates/craft-dock-rs/src/main.rs" 'fn parse_papel_instancia(txt: &str) -> (Option<u32>, Option<u64>) {'
file_has "dock C8: o starttime é conferido contra o /proc vivo" "crates/craft-dock-rs/src/main.rs" 'pub fn start_confere(start_lido: Option<u64>, start_atual: Option<u64>) -> bool {'
file_has "dock C8: a irmã é revalidada (comm/uid/starttime) antes de sinalizar" "crates/craft-dock-rs/src/main.rs" 'fn irma_confirmada(pid_lido: Option<u32>, start_lido: Option<u64>, meu_pid: u32) -> Option<u32> {'
file_has "dock C8: o lock é truncado antes de gravar o papel novo" "crates/craft-dock-rs/src/main.rs" 'let _ = f.set_len(0);'
file_has "dock C8: o teste fixa starttime/PID reciclado" "crates/craft-dock-rs/src/main.rs" 'fn c8_o_papel_da_instancia_e_identidade_revalidam_starttime() {'
file_has "chooser C9: o comm do kernel do gravador é a identidade esperada" "crates/craft-portal-chooser/src/main.rs" 'pub const COMM_GRAVADOR: &str = "gpu-screen-reco";'
file_has "chooser C9: a identidade exige comm + dono + não-zumbi + starttime" "crates/craft-portal-chooser/src/main.rs" 'pub fn identidade_gravador('
file_has "chooser C9: o flock gsr.lock serializa o par clique+spawn" "crates/craft-portal-chooser/src/main.rs" 'fn trava_gravacao(pidfile: &Path) -> Result<std::fs::File, String> {'
file_has "chooser C9: o SIGINT desce pelo kill(2) direto com erro real" "crates/craft-portal-chooser/src/main.rs" 'pub fn desce_sigint(pid: i32) -> Result<(), i32> {'
file_has "chooser C9: o teste cobre a identidade do gravador" "crates/craft-portal-chooser/src/main.rs" 'fn c9_a_identidade_do_gravador_exige_comm_dono_starttime() {'
file_has "chooser C9: o stop preserva ou colhe o pidfile pelo veredito" "crates/craft-portal-chooser/src/main.rs" 'fn c9_o_stop_preserva_ou_colhe_o_pidfile_pelo_veredito_do_chao() {'
file_has "persist C10: o mapa de reservas tem teto fixo" "crates/elite-core/src/persist.rs" 'const ULTIMA_MAX: usize = 256;'
file_has "persist C10: a guarda e o rename seguram o MESMO mutex" "crates/elite-core/src/persist.rs" 'let ultima = ULTIMA.lock().unwrap_or_else(|e| e.into_inner());'
file_has "persist C10: o teste prova a poda do mapa no teto" "crates/elite-core/src/persist.rs" 'fn c10_o_mapa_de_reservas_e_podado_no_teto() {'
file_has "ipc C11: o leitor por estado completa quadros fatiados" "crates/elite-core/src/ipc.rs" 'pub struct LeitorQuadros {'
file_has "ipc C11: o leitor alimenta o buffer sem bloquear" "crates/elite-core/src/ipc.rs" 'pub fn alimenta(&mut self, dados: &[u8]) {'
file_has "ipc C11: o teste cobre o quadro fatiado sem bloquear" "crates/elite-core/src/ipc.rs" 'fn c11_leitor_por_estado_completa_quadro_fatiado_sem_bloquear() {'
file_has "bus C11: o servidor usa o LeitorQuadros por estado" "crates/elite-core/src/bus.rs" 'let mut leitor = LeitorQuadros::novo();'
file_has "network C13: erro de um DescribeLink pula SÓ aquele link" "crates/elite-daemon/src/network.rs" 'let desc: String = match manager.call("DescribeLink", &(idx)) {'
file_has "network C13: o Err do link faz continue (não apaga os demais)" "crates/elite-daemon/src/network.rs" 'Err(_) => continue,'
file_has "screensaver M5: os dois nomes de D-Bus que provam dono ausente" "crates/elite-daemon/src/screensaver.rs" 'fn nome_e_sem_dono(nome: &str) -> bool {'
file_has "screensaver M5: NameHasNoOwner é ausência provada" "crates/elite-daemon/src/screensaver.rs" '"org.freedesktop.DBus.Error.NameHasNoOwner"'
file_has "screensaver M5: ServiceUnknown é ausência provada" "crates/elite-daemon/src/screensaver.rs" '"org.freedesktop.DBus.Error.ServiceUnknown"'
file_has "screensaver M5: erro transitório não ceifa o cookie" "crates/elite-daemon/src/screensaver.rs" 'fn erro_e_nome_sem_dono(e: &zbus::Error) -> bool {'
file_has "screensaver M5: GetActiveTime nasce do hyprlock mais velho vivo" "crates/elite-daemon/src/screensaver.rs" 'fn tempo_ativo_hyprlock() -> u32 {'
file_has "screensaver M5: o teste cobre o hyprlock mais velho" "crates/elite-daemon/src/screensaver.rs" 'fn m5_o_get_active_time_nasce_do_hyprlock_mais_velho() {'

# ── Lote 3 · PORTÕES HONESTOS, HERMÉTICOS E O GUARD DO PACOTE ÚNICO ─────
file_has "smoke C4: o pacote é escolhido por versão (sort -V)" "tests/ci-runtime-smoke.sh" 'sort -V | tail -1'
file_has "smoke C4: o selo sha256sums-pacotes.txt é obrigatório" "tests/ci-runtime-smoke.sh" 'for _sum_cand in "$PKG_DIR/sha256sums-pacotes.txt" "out/pacotes/sha256sums-pacotes.txt"; do'
file_has "smoke C4: hash divergente do pacote é falha real" "tests/ci-runtime-smoke.sh" 'if [ -z "$_pkg_sum" ] || [ "$_pkg_sum" != "$_pkg_sha" ]; then'
file_has "smoke C4: a lista de --help nasce dos ELF do pacote" "tests/ci-runtime-smoke.sh" '_help_bins+=("${_bf##*/}")'
file_has "smoke C4: o doctor exige os 7 invariantes nomeados" "tests/ci-runtime-smoke.sh" 'if [ "$_doctor_nomes" = 7 ]; then'
file_has "smoke C4: a falha de build release é real, não pulo" "tests/phases/57-smoke-headless.sh" 'a falha de compilação é real, não pulo'
file_has "smoke C4: o labwc que não sobe reprova a fase 57" "tests/phases/57-smoke-headless.sh" 't_fail "smoke: a sessão headless (labwc)"'
file_has "ipc vivo C4: a falha do build release é real na fase 58" "tests/phases/58-ipc-vivo.sh" 'cargo build --release falhou ou elite-daemon ausente (falha real de build)'
file_has "ipc vivo C4: a fase 58 sai 1 quando há falha" "tests/phases/58-ipc-vivo.sh" '[ "$FAIL_COUNT" -eq 0 ] || exit 1'
file_has "yaml C5: o juiz não-Python é o craft-audit/yq/ruby" "tests/phases/20-estatica.sh" '_e201_yaml_modo="craft-audit"'
file_has "shellcheck M6: build.yml cobre fragments" ".github/workflows/build.yml" 'elite/fragments/*.sh'
file_has "shellcheck M6: build.yml cobre profile.d" ".github/workflows/build.yml" 'elite/airootfs/etc/profile.d/*.sh'
file_has "shellcheck M6: build.yml cobre tests/session_smoke" ".github/workflows/build.yml" 'tests/session_smoke/run.sh'
file_has "shellcheck M6: build.yml cobre tests/iso-qemu" ".github/workflows/build.yml" 'tests/iso-qemu/run.sh'
file_has "shellcheck M6: a fase 20 espelha fragments" "tests/phases/20-estatica.sh" 'elite/fragments/*.sh'
file_has "shellcheck M6: a fase 20 espelha profile.d" "tests/phases/20-estatica.sh" 'elite/airootfs/etc/profile.d/*.sh'
file_has "shellcheck M6: a fase 20 espelha tests/session_smoke" "tests/phases/20-estatica.sh" 'tests/session_smoke/run.sh'
file_has "shellcheck M6: a fase 20 espelha tests/iso-qemu" "tests/phases/20-estatica.sh" 'tests/iso-qemu/run.sh'
file_has "rig 45 M9: o PATH hermético usa bin-vazio" "tests/phases/45-rig-home.sh" '"$RIGP/bin-vazio"'
file_has "rig 45 M9: o seletor roda em /bin/bash com PATH selado" "tests/phases/45-rig-home.sh" '/bin/bash "$SELBIN" audio-out'
file_has "hardware M9: o /etc do sandbox é fixture sintética" "tests/hardware/run.sh" 'seed_etc() {'
file_has "hardware M9: o sysbin é allowlist do sandbox" "tests/hardware/run.sh" 'mk_sysbin() {'
file_has "hardware M9: /boot do host é bind de um vazio do sandbox" "tests/hardware/run.sh" 'mount --bind "$r/boot" /boot'
file_has "hardware M9: /usr/local/bin do host é bind de um vazio" "tests/hardware/run.sh" 'mount --bind "$r/usrlocalbin" /usr/local/bin'
file_has "guard M1: o delta do elite-system usa a lista PKG_PATHS (staging real)" ".ci/guard-pkgrel.sh" 'PKG_PATHS=('
file_has "guard M1: skel entra no delta do pkgrel" ".ci/guard-pkgrel.sh" "'elite/airootfs/etc/skel'"
file_has "guard M1: usr/local/lib entra no delta do pkgrel" ".ci/guard-pkgrel.sh" "'elite/airootfs/usr/local/lib'"
file_has "guard M1: polkit entra no delta do pkgrel" ".ci/guard-pkgrel.sh" "'elite/airootfs/etc/polkit-1/rules.d/49-elite.rules'"
file_has "guard M1: crates entra no delta do pkgrel" ".ci/guard-pkgrel.sh" "'crates'"
file_has "guard M1: docs empacotados entram no delta do pkgrel" ".ci/guard-pkgrel.sh" "'docs/SCRIPTS.md'"
file_has "guard M1: target/cargo-home ficam fora do delta" ".ci/guard-pkgrel.sh" "':(exclude)crates/target/**'"
file_has "canal M1: o filtro paths cobre skel" ".github/workflows/publish-packages.yml" "'elite/airootfs/etc/skel/**'"
file_has "canal M1: o filtro paths cobre usr/lib/systemd" ".github/workflows/publish-packages.yml" "'elite/airootfs/usr/lib/systemd/**'"
file_has "canal M1: o filtro paths cobre polkit" ".github/workflows/publish-packages.yml" "'elite/airootfs/etc/polkit-1/rules.d/49-elite.rules'"
file_has "canal M1: o filtro paths cobre docs empacotados" ".github/workflows/publish-packages.yml" "'docs/SCRIPTS.md'"
file_has "ISO M1: elite/fragments segue coberto pela tag v* do build.yml" ".github/workflows/build.yml" "tags: ['v*']"
file_has "ISO M1: o overlay é o consumidor de elite/fragments" "scripts/apply-overlay.sh" 'elite/fragments'
file_has "canal C14: a dieta escolhe por versão (sort -V)" ".github/workflows/publish-packages.yml" 'sort -V | tail -1 | xargs -r -n1 basename'
file_has "canal C14: o pkgrel é lido do bloco do elite-system (awk)" ".github/workflows/publish-packages.yml" 'index($0, "pkgname=elite-system")'
file_hasnt "canal C14: o grep -B2 em pkgdesc não volta" ".github/workflows/publish-packages.yml" 'grep -B2 "pkgdesc='
file_has "promover C14: o selo ausente/vazio é recusa dura" ".github/workflows/promover-testing.yml" 'if [ ! -s sha256sums-pacotes.txt ]; then'
file_has "promover C14: o pacote promovido é o maior por versão" ".github/workflows/promover-testing.yml" 'sel_pkg="$(ls -1 elite-system-*.pkg.tar.zst | sort -V | tail -1)"'
file_has "promover C14: releases/latest exige estável de verdade (não prerelease)" ".github/workflows/promover-testing.yml" '[ "$STABLE_PRE" != "false" ]'
file_has "promover C14: a seleção do pacote na versão usa sort -V" ".github/workflows/promover-testing.yml" 'pkg="$(ls -1 promo/elite-system-*.pkg.tar.zst | sort -V | tail -1)"'
file_has "promover C14: a dieta escolhe por versão (sort -V)" ".github/workflows/promover-testing.yml" 'sort -V | tail -1 | xargs -r -n1 basename'
file_has "promover C14: o pkgrel é lido do bloco do elite-system (awk)" ".github/workflows/promover-testing.yml" 'index($0, "pkgname=elite-system")'
file_hasnt "promover C14: o grep -B2 em pkgdesc não volta" ".github/workflows/promover-testing.yml" 'grep -B2 "pkgdesc='
file_has "dev-sync M7: o alvo default gui tem ramo próprio" "scripts/dev-sync.sh" 'gui)  CRATES_BUILD=(craft-bar-rs craft-dock-rs) ;;'
file_has "dev-sync M7: CRATES_BUILD nasce definido antes do case" "scripts/dev-sync.sh" 'CRATES_BUILD=(craft-bar-rs craft-dock-rs)'
file_has "dev-sync M7: all cobre os 7 crates (portal-chooser incluso)" "scripts/dev-sync.sh" 'all)  CRATES_BUILD=(elite-daemon craft-bar-rs craft-dock-rs craft-dump-rs craft-tools craft-portal-chooser) ;;'
file_has "dev-sync M7: craft-tools realoca craft-audit e craft-osd" "scripts/dev-sync.sh" 'craft-tools)   echo "craft-update craft-clean craft-help craft-audit craft-osd" ;;'
file_has "dev-sync M7: o portal-chooser tem BINS_DE próprio" "scripts/dev-sync.sh" 'craft-portal-chooser) echo "craft-portal-chooser" ;;'
file_has "ci-health M8: a lista única de workflows vivos" "scripts/ci-health-check.sh" 'WORKFLOWS=('
file_has "ci-health M8: promover-testing está na lista" "scripts/ci-health-check.sh" '"promover-testing.yml|Promover testing → stable"'
file_has "ci-health M8: verify-install está na lista" "scripts/ci-health-check.sh" '"verify-install.yml|Verify Install (QEMU)"'
_n_m8_loops="$(grep -c 'for item in "\${WORKFLOWS\[@\]}"; do' scripts/ci-health-check.sh 2>/dev/null || true)"
if [ "$_n_m8_loops" = 2 ]; then
    t_ok "ci-health M8: gh e REST consomem a MESMA WORKFLOWS (2 laços)"
else
    t_fail "ci-health M8: gh e REST consomem a MESMA WORKFLOWS" "laços=$_n_m8_loops (esperado 2)"
fi
unset _n_m8_loops
file_has "cargo L1: a saída fixa virou mktemp" "tests/phases/30-cargo.sh" 'SEM_UNWRAP_OUT="$(mktemp /tmp/elite-sem-unwrap-XXXXXX)"'
file_has "cargo L1: o trap limpa o mktemp" "tests/phases/30-cargo.sh" "trap 'rm -f \"\$SEM_UNWRAP_OUT\"' EXIT"
file_hasnt "cargo L1: o arquivo fixo /tmp/elite-sem-unwrap.out não volta" "tests/phases/30-cargo.sh" 'SEM_UNWRAP_OUT="/tmp/elite-sem-unwrap.out"'
file_hasnt "build L2: o wlrctl não é anunciado no release" ".github/workflows/build.yml" 'wlrctl'

# ── Lote 4 · O RELATÓRIO ÚNICO (scripts/elite-mega-dump.sh) ─────────────
file_exists "mega-dump L4: o relatório único mora no repo" "scripts/elite-mega-dump.sh"
file_has "mega-dump L4: é read-only e sem exigir sudo por desenho" "scripts/elite-mega-dump.sh" '# Depois de uma atualização ou no encerramento de sessão, coleta UM relatório'
file_has "mega-dump L4 §1: identidade e delta" "scripts/elite-mega-dump.sh" 'sec "1. IDENTIDADE E DELTA"'
file_has "mega-dump L4 §1: versão instalada do elite-system" "scripts/elite-mega-dump.sh" 'for pkg in elite-system mesa vulkan-radeon labwc wlroots; do'
file_has "mega-dump L4 §1: kernel" "scripts/elite-mega-dump.sh" 'uname -r'
file_has "mega-dump L4 §1: pacman.log recente" "scripts/elite-mega-dump.sh" '/var/log/pacman.log'
file_has "mega-dump L4 §1: diff do pacote vs esperado (Qkk)" "scripts/elite-mega-dump.sh" 'pacman -Qkk elite-system'
file_has "mega-dump L4 §2: saúde da sessão/boot" "scripts/elite-mega-dump.sh" 'sec "2. SAÚDE DA SESSÃO E DO BOOT"'
file_has "mega-dump L4 §2: units falhas (sistema/usuário)" "scripts/elite-mega-dump.sh" 'systemctl --failed --no-legend --plain'
file_has "mega-dump L4 §2: trio craft-bar-rs/craft-dock-rs/elite-daemon" "scripts/elite-mega-dump.sh" 'for proc in craft-bar-rs craft-dock-rs elite-daemon; do'
file_has "mega-dump L4 §2: rede networkd/iwd/resolved" "scripts/elite-mega-dump.sh" 'for unit in systemd-networkd iwd systemd-resolved; do'
file_has "mega-dump L4 §2: systemd-analyze" "scripts/elite-mega-dump.sh" 'systemd-analyze time'
file_has "mega-dump L4 §3: display e gráficos" "scripts/elite-mega-dump.sh" 'sec "3. DISPLAY E GRÁFICOS"'
file_has "mega-dump L4 §3: wlr-randr modos/refresh/adaptive sync" "scripts/elite-mega-dump.sh" 'ro 10 wlr-randr'
file_has "mega-dump L4 §3: adaptiveSync/allowTearing do rc.xml" "scripts/elite-mega-dump.sh" '<(adaptiveSync|allowTearing)>'
file_has "mega-dump L4 §3: estado do craft-display" "scripts/elite-mega-dump.sh" 'ro 15 craft-display status'
file_has "mega-dump L4 §3: lockfiles do display (apply.lock/applied/diverge)" "scripts/elite-mega-dump.sh" 'display-apply.lock|display-applied|display-diverge|display-resume-ticks|display-recover|display-sick)'
file_has "mega-dump L4 §3: erros/reset do amdgpu no dmesg" "scripts/elite-mega-dump.sh" 'amdgpu.*(error|fail|reset)|ring.*timeout|gpu reset'
file_has "mega-dump L4 §4: logs e crashes separados do ruído" "scripts/elite-mega-dump.sh" 'sec "4. LOGS E CRASHES"'
file_has "mega-dump L4 §4: resumo do coredumpctl + stack recente" "scripts/elite-mega-dump.sh" 'coredumpctl info --no-pager -1'
file_has "mega-dump L4 §4: journalctl -b -p err..emerg" "scripts/elite-mega-dump.sh" 'journalctl -b -p err..emerg'
file_has "mega-dump L4 §4: dmesg filtrado (segfault/oom/mce/whea/ring/gpu/call trace)" "scripts/elite-mega-dump.sh" 'segfault|sigsegv|oom|mce|whea|ring.*timeout|gpu reset|call trace'
file_has "mega-dump L4 §4: contador separado de ruído Waydroid" "scripts/elite-mega-dump.sh" 'contador separado de ruído Waydroid'
file_has "mega-dump L4 §5: hardware e memória" "scripts/elite-mega-dump.sh" 'sec "5. HARDWARE E MEMÓRIA"'
file_has "mega-dump L4 §5: free -h" "scripts/elite-mega-dump.sh" 'free -h'
file_has "mega-dump L4 §5: swapon --show (zram)" "scripts/elite-mega-dump.sh" 'swapon --show'
file_has "mega-dump L4 §5: sensors" "scripts/elite-mega-dump.sh" 'sensors (lm_sensors ausente)'
file_has "mega-dump L4 §5: uptime" "scripts/elite-mega-dump.sh" 'uptime: %s'
file_has "mega-dump L4 §5: PSI memória" "scripts/elite-mega-dump.sh" '/proc/pressure/memory'
file_has "mega-dump L4 §6: checagens seguras pós-atualização em bloco separado" "scripts/elite-mega-dump.sh" 'sec "6. CHECAGENS SEGURAS PÓS-ATUALIZAÇÃO (READ-ONLY)"'
file_has "mega-dump L4 §6: pacman -Dk (não destrutivo)" "scripts/elite-mega-dump.sh" 'ro 20 pacman -Dk'
file_hasnt "mega-dump L4: ZERO Python no relatório" "scripts/elite-mega-dump.sh" 'python'
file_hasnt "mega-dump L4: sem escrita destrutiva (rm -rf)" "scripts/elite-mega-dump.sh" 'rm -rf'
file_hasnt "mega-dump L4: sem instalar/remover pacote" "scripts/elite-mega-dump.sh" 'pacman -S'
file_hasnt "mega-dump L4: sem mutar serviços" "scripts/elite-mega-dump.sh" 'systemctl restart'
file_hasnt "mega-dump L4: sem constante do host (nct6798)" "scripts/elite-mega-dump.sh" 'nct6798'
file_hasnt "mega-dump L4: sem constante do host (A520)" "scripts/elite-mega-dump.sh" 'A520'
file_hasnt "mega-dump L4: sem modo fixo do host (DP-2)" "scripts/elite-mega-dump.sh" 'DP-2'
file_hasnt "mega-dump L4: sem refresh fixo do host (200 Hz)" "scripts/elite-mega-dump.sh" '200 Hz'
file_hasnt "mega-dump L4: sem contorno de cgroup do Waydroid" "scripts/elite-mega-dump.sh" 'cgroup'
if grep -Rqs 'nct6798' "$AIROOTFS" 2>/dev/null; then
    t_fail "airootfs L4: zero vazamento do host (nct6798) no corpo do sistema" "$(grep -Rls 'nct6798' "$AIROOTFS" | head -3 | tr '\n' ' ')"
else
    t_ok "airootfs L4: zero vazamento do host (nct6798) no corpo do sistema"
fi
if [ -x scripts/elite-mega-dump.sh ]; then
    t_ok "mega-dump L4: nasce executável (0755)"
else
    t_fail "mega-dump L4: nasce executável (0755)" "scripts/elite-mega-dump.sh sem bit +x"
fi
if command -v shellcheck >/dev/null 2>&1; then
    if shellcheck -S warning -x scripts/elite-mega-dump.sh >/dev/null 2>&1; then
        t_ok "mega-dump L4: nasce shellcheck-limpo (-S warning)"
    else
        t_fail "mega-dump L4: nasce shellcheck-limpo" "$(shellcheck -S warning -x scripts/elite-mega-dump.sh 2>&1 | head -4 | tr '\n' ' ')"
    fi
else
    t_skip "mega-dump L4: nasce shellcheck-limpo" "shellcheck ausente no ambiente (o CI instala)"
fi

# ══ v185 (1.0-185.0) · P0 DA AUDITORIA E A DEDUPLICAÇÃO DO ACTIONS ═══════
file_has "mega-dump v185: lockfiles do display por laço/glob + case (sem ls|grep)" "scripts/elite-mega-dump.sh" 'for _f in "$_run_e"/display-*; do'
file_hasnt "mega-dump v185: o ls -la | grep do SC2010 não volta" "scripts/elite-mega-dump.sh" 'ls -la "$_run_e" 2>/dev/null | grep'
file_has "daemon v185: --help/--version respondem antes do elo craft-doctor" "crates/elite-daemon/src/main.rs" '// v185 — --help/--version respondem ANTES do elo craft-doctor'
file_has "chooser v185: sem caminho o pidfile de 2 linhas é recusado" "crates/craft-portal-chooser/src/main.rs" 'ler_pidfile_gravacao("4242\n").is_none()'
file_hasnt "tests.yml v185: tag v* não duplica a suíte (gate é o suite do build.yml)" ".github/workflows/tests.yml" "tags: ['v*']"
file_hasnt "build.yml v185: paths-ignore ineficaz em tag push não volta" ".github/workflows/build.yml" 'paths-ignore:'
file_has "build.yml v185: job suite veste o cache Cargo (target + cargo-home)" ".github/workflows/build.yml" 'crates/.cargo-home'
file_has "canal v185: publicação em voo não é cancelada" ".github/workflows/publish-packages.yml" 'cancel-in-progress: false'
file_hasnt "canal v185: sem autocommit/push do bit 0755 no main" ".github/workflows/publish-packages.yml" 'git push "https://x-access-token:'
file_has "canal v185: guarda do modo falha dura julgando o índice do git" ".github/workflows/publish-packages.yml" 'git ls-files -s -- elite/airootfs/usr/local/bin scripts'
file_has "verify-install v185: concorrência separa workflow_call" ".github/workflows/verify-install.yml" 'verify-install-call-{0}'
file_has "verify-install v185: concorrência separa workflow_dispatch" ".github/workflows/verify-install.yml" 'verify-install-dispatch-{0}'

# ══ v186 (1.0-186.0) · P1 (JANELA/INDICADORES/FECHO/DND) + P3 (POSSE) ═══
# (a) P1.1 — o estado MAXIMIZADO no fio e os verbos pelo protocolo
file_has "core v186 P1.1: WindowInfo.maximized no contrato (default false no JSON de era)" "crates/elite-core/src/lib.rs" 'pub maximized: bool,'
file_has "core v186 P1.1: BusReq::Maximize no protocolo" "crates/elite-core/src/lib.rs" 'Maximize { id: u32, on: bool },'
file_has "core v186 P1.1: BusReq::Fullscreen no protocolo" "crates/elite-core/src/lib.rs" 'Fullscreen { id: u32, on: bool },'
file_has "daemon v186 P1.1: interpreta_estado lê o byte 0 como maximizado" "crates/elite-daemon/src/wayland.rs" '0 => max = true,'
file_has "daemon v186 P1.1: maximiza chama set_maximized/unset_maximized no handle" "crates/elite-daemon/src/wayland.rs" 'pub fn maximiza(id: u32, on: bool) -> bool {'
file_has "daemon v186 P1.1: tela_cheia chama set_fullscreen/unset_fullscreen no handle" "crates/elite-daemon/src/wayland.rs" 'pub fn tela_cheia(id: u32, on: bool) -> bool {'
file_has "daemon v186 P1.1: handler de Maximize no nucleo" "crates/elite-daemon/src/nucleo.rs" 'BusReq::Maximize { id, on } => crate::wayland::maximiza(id, on),'
file_has "daemon v186 P1.1: handler de Fullscreen no nucleo" "crates/elite-daemon/src/nucleo.rs" 'BusReq::Fullscreen { id, on } => crate::wayland::tela_cheia(id, on),'
file_has "daemon v186 P1.1: teste do quarteto max/min/act/full" "crates/elite-daemon/src/wayland.rs" 'fn v186_estado_do_toplevel_veste_max_min_act_full()'

# (b) P1.2 — indicadores de quatro estados e o menu de janela da dock
file_has "dock v186 P1.2: F_MAXIMIZED restaurado e mapeado do fio" "crates/craft-dock-rs/src/sock.rs" 'pub const F_MAXIMIZED: u32 = 1;'
file_has "dock v186 P1.2: os quatro estados puros do indicador (running/focused/minimized/outra-mesa)" "crates/craft-dock-rs/src/sock.rs" 'pub fn estados_indicador(snap: &Snapshot, wids: &[u64], mesa: u32)'
file_has "dock v186 P1.2: teste do F_MAXIMIZED e dos quatro estados" "crates/craft-dock-rs/src/sock.rs" 'fn v186_maximizado_veste_a_flag_e_os_quatro_estados_do_indicador()'
file_has "dock v186 P1.2: as classes do indicador vestem o botão" "crates/craft-dock-rs/src/ui.rs" 'const CLASSES_INDICADOR: [&str; 4] = ["running", "focused", "minimized", "outra-mesa"];'
file_has "dock v186 P1.2: alvo explícito do app para os verbos de janela" "crates/craft-dock-rs/src/ui.rs" 'fn alvo_do_app(st: &Rc<RefCell<State>>, act: &Act) -> Option<u64>'
file_has "dock v186 P1.2: ação de janela pelo verbo do daemon" "crates/craft-dock-rs/src/ui.rs" 'fn acao_janela(st: &Rc<RefCell<State>>, id: u64, req: elite_core::BusReq, verbo: &str)'
file_has "dock v186 P1.2: menu alterna Maximizar/Restaurar conforme o estado vivo" "crates/craft-dock-rs/src/ui.rs" 'let rotulo_max = if maximizada { "Restaurar" } else { "Maximizar" };'
file_has "dock v186 P1.2: menu alterna Tela cheia/Sair da tela cheia" "crates/craft-dock-rs/src/ui.rs" 'let rotulo_cheia = if cheia { "Sair da tela cheia" } else { "Tela cheia" };'
file_has "css v186 P1.2: tema define os estados do indicador" "crates/elite-core/assets/theme.css" '#dockbox button.focused'

# (c) P1.3/P1.4 — o fecho universal único no daemon e o fim dos pkill/publish
file_has "core v186 P1.3: BusReq::FechaOverlays veste exceto_pid (Option, aditivo)" "crates/elite-core/src/lib.rs" 'exceto_pid: Option<u32>,'
file_has "core v186 P1.3: BusReq::FechaOverlays veste painel (default true)" "crates/elite-core/src/lib.rs" 'painel: bool,'
file_has "core v186 P1.3: envia_req_avulso (Hello+Req+Ack sem thread residente)" "crates/elite-core/src/bus.rs" 'pub fn envia_req_avulso(path: &Path, who: &str, req: BusReq, teto: Duration) -> bool {'
file_has "core v186 P1.3: teste do JSON de era de FechaOverlays veste os defaults" "crates/elite-core/src/lib.rs" 'o pedido de era veste sem os campos novos'
file_has "daemon v186 P1.3: sinal_para_comms_exceto preserva o pid do card novo" "crates/elite-daemon/src/main.rs" 'pub(crate) fn sinal_para_comms_exceto('
file_has "daemon v186 P1.3: cards=false não mata o card do chooser" "crates/elite-daemon/src/main.rs" 'if cards {'
file_has "daemon v186 P1.3: painel=false não corre o -cp (o relógio é dono do toggle)" "crates/elite-daemon/src/main.rs" 'if painel {'
file_has "daemon v186 P1.3: CLI overlays usa o pedido avulso" "crates/elite-daemon/src/main.rs" 'elite_core::bus::envia_req_avulso('
file_has "daemon v186 P1.3: broadcast do fecho carrega cards" "crates/elite-daemon/src/nucleo.rs" 'bus.broadcast(&BusMsg::FechaOverlays { who, cards });'
file_has "bar v186 P1.3: porta única pede o fecho pelo fio persistente" "crates/craft-bar-rs/src/ui.rs" 'cli.send_req(elite_core::BusReq::FechaOverlays {'
file_has "bar v186 P1.3: direito do relógio pede painel=false" "crates/craft-bar-rs/src/ui.rs" 'fn fecha_overlays_para_central(st: &Rc<RefCell<State>>) {'
file_has "bar v186 P1.3: toggle do ⏻ pede cards=false" "crates/craft-bar-rs/src/ui.rs" 'pede_fecho_universal(st, false, true);'
file_hasnt "bar v186 P1.3: pkill nwg-drawer não volta aos clientes" "crates/craft-bar-rs/src/ui.rs" 'pkill", "-x", "nwg-drawer'
file_hasnt "dock v186 P1.3: pkill nwg-drawer não volta aos clientes" "crates/craft-dock-rs/src/ui.rs" 'pkill", "-x", "nwg-drawer'
file_hasnt "dock v186 P1.3: dismiss_overlays/publish avulso não voltam" "crates/craft-dock-rs/src/ui.rs" 'fn dismiss_overlays()'
file_has "chooser v186 P1.4: alterna manda o verbo avulso com exceto_pid do próprio processo" "crates/craft-portal-chooser/src/main.rs" 'exceto_pid: Some(std::process::id()),'
file_has "chooser v186 P1.4: card nasce pedindo o fecho universal pelo verbo do daemon" "crates/craft-portal-chooser/src/ui.rs" 'cli.send_req(elite_core::BusReq::FechaOverlays {'
file_has "chooser v186 P1.4: listener só cancela o card com cards=true" "crates/craft-portal-chooser/src/ui.rs" 'elite_core::BusMsg::FechaOverlays { who, cards: true }'
file_has "chooser v186 P1.4: gesto terminal converge na porta única responde" "crates/craft-portal-chooser/src/ui.rs" 'responde(Acao::Escolheu(valor));'
file_has "chooser v186 P1.4: teste v1704 emula o daemon (Ack + broadcast)" "crates/craft-portal-chooser/src/main.rs" 'let (who, cards) = match req {'

# (d) P1.5 — DND sem polling de 30s (evento + gesto + fecho universal)
if grep -A1 'glib::timeout_add_seconds_local' crates/craft-bar-rs/src/ui.rs 2>/dev/null | grep -q 'refresca_dnd'; then
    t_fail "bar v186 P1.5: o poll de 30s do DND não volta" "refresca_dnd ainda dentro de timeout_add_seconds_local"
else
    t_ok "bar v186 P1.5: o poll de 30s do DND não volta"
fi
file_has "bar v186 P1.5: o fecho cruzado re-veste a lua do DND" "crates/craft-bar-rs/src/ui.rs" 'o painel do swaync desceu com o palco; se o'
file_has "bar v186 P1.5: o gesto do relógio refresca a lua do DND" "crates/craft-bar-rs/src/ui.rs" 'glib::timeout_add_local_once(std::time::Duration::from_millis(400)'
file_has "bar v186 P1.5: a assinatura do swaync segue viva (evento)" "crates/craft-bar-rs/src/ui.rs" 'fn ouve_swaync_subscribe()'

# (e) P3 — entrega da integração desktop sem disputa de posse
file_has "dose v186 P3: a entrega da integração roda no post-upgrade" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'v186_entrega_integracao() {'
file_has "dose v186 P3: entrega em /etc/xdg-desktop-portal com backup e cmp" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'cp -p "$_v186_pd" "$_v186_pd.bak-elite-v186"'
file_has "dose v186 P3: entrega do cursor default no /usr/share (cmp-gated + backup)" "elite/airootfs/usr/local/bin/elite-post-upgrade" 'cp -p "$_v186_cd" "$_v186_cd.bak-elite-v186"'

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase20.txt"
exit 0
