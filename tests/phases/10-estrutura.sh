#!/usr/bin/env bash
# tests/phases/10-estrutura.sh — FASE 1: o workspace 2.0 e os moradores
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 1 · ESTRUTURA — o workspace crates/ e a casa ──"

# ── o workspace unificado (a fundação da diretriz) ──
for crate in elite-core elite-daemon craft-dock-rs craft-bar-rs craft-dump-rs craft-tools; do
    file_exists "workspace: crates/$crate mora na casa" "crates/$crate/Cargo.toml"
done
file_has "workspace E194→v153: os 7 membros no Cargo.toml (2.0: as ferramentas nativas — o craft-prefs SAIU na E194 T8; F33: o craft-portal-chooser entra)" "crates/Cargo.toml" 'members = ["elite-core", "elite-daemon", "craft-dock-rs", "craft-bar-rs", "craft-dump-rs", "craft-tools", "craft-portal-chooser"]'
file_exists "elite-core: os contratos tipados + IPC + persistência" "crates/elite-core/src/lib.rs"
file_exists "elite-core: o protocolo do bus.sock" "crates/elite-core/src/ipc.rs"
file_exists "elite-core: a persistência atômica" "crates/elite-core/src/persist.rs"
file_exists "craft-dump-rs: o núcleo puro da telemetria v2" "crates/craft-dump-rs/src/lib.rs"
file_absent "o vendor/rust aposenta (a morada é crates/)" "vendor/rust"

# ── os módulos gráficos falam a fundação (a pele única) ──
file_has "barra: a pele é a folha mestra do elite-core" "crates/craft-bar-rs/src/ui.rs" 'elite_core::THEME_CSS'
file_has "dock: a pele é a folha mestra do elite-core" "crates/craft-dock-rs/src/ui.rs" 'elite_core::THEME_CSS'
file_has "dock: os pins nascem pela persistência atômica do elite-core" "crates/craft-dock-rs/src/ui.rs" 'elite_core::persist::write_atomic'
file_has "design system: os tokens da paleta no papel único" "crates/elite-core/assets/theme.css" '@define-color elite-bg'
file_has "design system: a barra na folha" "crates/elite-core/assets/theme.css" '#barwindow'
file_has "design system: a dock na folha" "crates/elite-core/assets/theme.css" '#dockbox'
# 1.0-109 §2.1 — os popovers nativos MORRERAM (os menus são janelas de camada Overlay)
file_hasnt "design system: os popovers nativos não voltam à folha (o menu é a janela #menuwin)" "crates/elite-core/assets/theme.css" 'popover > contents'
file_has "design system: a janela do menu de camada na folha (a Overlay dos menus)" "crates/elite-core/assets/theme.css" '#menuwin {'
file_hasnt "design system: a era waybar não volta na pele" "crates/elite-core/assets/theme.css" 'waybar'

# ── o bus.sock é o fio da casa ──
file_has "elite-core: o caminho do bus é /run/user/\$UID/elite/bus.sock" "crates/elite-core/src/lib.rs" 'elite/bus.sock'
file_has "elite-core: o quadro tem teto (FRAME_MAX)" "crates/elite-core/src/ipc.rs" 'FRAME_MAX'

# ── os bins da casa (o que sobe na sessão) ──
# (os bins RUST não moram no airootfs — nascem do cargo NO build do
# pacote; os contratos deles moram no molde abaixo)
# 2.0 Fase 2 — OS BINS COMPILADOS não moram no airootfs (nascem do cargo
# NO build do pacote: craft-update/craft-clean/craft-help/craft-pick — as
# janelas nativas da diretriz — e o craft-dump v2, a telemetria que usa o
# NOME da casa de sempre); os MOTORES shell renomeados ficam na árvore
for bin in elite-dose elite-clean craft-wake-guard craft-lock craft-game craft-shot craft-idle craft-appimage craft-display craft-rollback elite-post-upgrade elite-install-stage elite-tune elite-update elite-secureboot; do
    file_exists "bin da casa: $bin presente" "elite/airootfs/usr/local/bin/$bin"
done
# F29 T9 — A SUÍTE DE SIMULAÇÃO DA CASA: o elite-simula-e-dump novo
# (bus sem açoque, janelas fechadas, estado do dono restaurado)
file_exists "bin F29: a suíte elite-simula-e-dump presente" "elite/airootfs/usr/local/bin/elite-simula-e-dump"
# F29 R2 — O AFINADOR DE FLATPAKS: o bin e as units --user na
# /usr/lib/systemd/user (o padrão F22: o PACOTE entrega — o skel de era
# não viajava aos rigs; o gufw/elite-gufw MORRERAM na curadoria da F29)
file_exists "bin F29: o afinador elite-flatpak-tuner presente" "elite/airootfs/usr/local/bin/elite-flatpak-tuner"
file_exists "units F29: a unit .path do afinador na /usr/lib (o inotify dos galpões de exportação)" "elite/airootfs/usr/lib/systemd/user/elite-flatpak-tuner.path"
file_exists "units F29: a unit .service do afinador na /usr/lib (a passada idempotente)" "elite/airootfs/usr/lib/systemd/user/elite-flatpak-tuner.service"
file_exists "units F29: o enable GLOBAL pelo default.target.wants da /usr/lib (todo userd sobe sozinho)" "elite/airootfs/usr/lib/systemd/user/default.target.wants/elite-flatpak-tuner.path"
# a família RUST OBRIGATÓRIA no molde (a fundação 2.0 no pacote):
# ── F34 (1.0-154) · O SELETOR UNIVERSAL — os moradores novos da frente ────
file_exists "estrutura F34: o wrapper elite-select mora no overlay do pacote" "elite/airootfs/usr/local/bin/elite-select"
file_exists "estrutura F34: o juiz da regra #2 mora na lib da porteira" "tests/lib/launcher-morto.sh"
file_has "estrutura v161: o carimbo da dose veste o seletor universal (1.0.161)" "crates/craft-portal-chooser/Cargo.toml" 'version = "1.0.161"'
file_has "estrutura F34: a release note da frente existe e nomeia a Frente 34" "docs/releases/1.0-154.md" 'Frente 34'
file_has "estrutura F34: o CHANGES fala a dose 1.0-154" "docs/CHANGES.md" '1.0-154 (F34'
file_has "estrutura F35: a release note da frente existe e nomeia a Frente 35" "docs/releases/1.0-155.md" 'Frente 35'
file_has "estrutura F35: o CHANGES fala a dose 1.0-155" "docs/CHANGES.md" '1.0-155 (F35'
file_has "estrutura v156: a release note da frente existe e nomeia a v156" "docs/releases/1.0-156.md" 'v156'
file_has "estrutura v156: o CHANGES fala a dose 1.0-156" "docs/CHANGES.md" '1.0-156 (v156'
file_has "estrutura v157: a release note da frente existe e nomeia a v157" "docs/releases/1.0-157.md" 'v157'
file_has "estrutura v157: o CHANGES fala a dose 1.0-157" "docs/CHANGES.md" '1.0-157 (v157'
file_has "estrutura v158: a release note da frente existe e nomeia a v158" "docs/releases/1.0-158.md" 'v158'
file_has "estrutura v158: o CHANGES fala a dose 1.0-158" "docs/CHANGES.md" '1.0-158 (v158'
file_has "estrutura v159: a release note da frente existe e nomeia a v159" "docs/releases/1.0-159.md" 'v159'
file_has "estrutura v159: o CHANGES fala a dose 1.0-159" "docs/CHANGES.md" '1.0-159 (v159'
file_has "estrutura v161: a release note da frente existe e nomeia a v161" "docs/releases/1.0-161.md" 'v161'
file_has "estrutura v161: o CHANGES fala a dose 1.0-161" "docs/CHANGES.md" '1.0-161 (v161'
file_has "mold: a família rust OBRIGATÓRIA no install (daemon/dock/bar + o seletor do portal da F33)" ".ci/build.sh" 'for b in elite-daemon craft-dock-rs craft-bar-rs craft-portal-chooser; do'
file_has "mold: a telemetria v2 compila (craft-dump-rs)" ".ci/build.sh" '-p craft-dump-rs'
file_has "mold: as ferramentas nativas compilam (craft-tools)" ".ci/build.sh" '-p craft-tools'
# 1.0-107.2 — O ELO CRAFT-DOCTOR (o diagnóstico em 1 comando: o MESMO
# binário do elite-daemon, o argv0 decide a porta — um symlink, zero
# arquivo duplicado viajando)
file_has "mold: o elo craft-doctor nasce symlink do elite-daemon" ".ci/build.sh" 'ln -sfn elite-daemon "${pkgdir}/usr/local/bin/craft-doctor"'
file_has "mold E195→F29→F35: as ferramentas + o juiz + o OSD + a telemetria v2 instalam com o nome da casa (F35: o craft-pick sai do molde — é wrapper de casa)" ".ci/build.sh" 'for b in craft-update craft-clean craft-help craft-dump craft-audit craft-osd; do'
# 2.0 Fase 2 — O C DO TOPLEVEL MORREU: nenhuma fonte vendada, nenhum pacote
file_hasnt "mold: o C do toplevel não volta (a fonte vendada morreu)" ".ci/build.sh" 'craft-toplevel.c'
file_absent "vendor: o C de 3 gerações saiu do repo" "vendor/craft-toplevel.c"
# 2.0 — os bins compilados saíram do overlay (a esteira Rust manda)
for bin in craft-update craft-clean craft-help craft-audit craft-dump; do
    file_absent "bin compilado: $bin não mora no overlay (nasce do cargo)" "elite/airootfs/usr/local/bin/$bin"
done
# 1.0-108 — O CRAFT-LOGOUT RENASCE (não é o fóssil de era do craft-menu:
# é o ENCODER ORDEIRO da dose — a família cai em ordem antes do labwc
# --exit; sai da lista dos fósseis e veste contrato próprio abaixo)
for fossil in craft-bars craft-connect craft-audio craft-pin-pick craft-dock-gui craft-menu craft-menu-dismiss craft-player craft-power craft-drawer craft-audio-route; do
    file_absent "fóssil aposentado ausente da árvore: $fossil" "elite/airootfs/usr/local/bin/$fossil"
done

# ── os esqueletos das Fases 2/3 (nomeados, nunca escondidos) ──
file_exists "session_smoke: o contrato da sessão viva nomeado" "tests/session_smoke/README.md"
file_exists "iso-qemu: o contrato da ISO booted nomeado" "tests/iso-qemu/README.md"

# ── o E41 (a lei do bump no mesmo commit) — o pkgrel do MOLDE elite-system ──
pkgrel="$(grep -B2 "pkgdesc='O sistema da Elite" .ci/build.sh | grep -oE 'pkgrel=[0-9.]+' | head -1 | cut -d= -f2)"
if [ -n "$pkgrel" ] && [ "${pkgrel%%.*}" -ge 88 ]; then
    t_ok "E41: pkgrel da era nativa ($pkgrel ≥ 88 — a dose 2.0 avançou)"
else
    t_fail "E41: pkgrel da era nativa" "pkgrel='$pkgrel' (< 88)"
fi

# ── F30 — OS BITS DO INDEX (a lição E54.1 de vestir contrato): as units,
#    drop-ins e configs da casa nascem 100644 no git index (o
#    systemd-analyze NOMEIA o unit executável; o cp -p do build e o
#    pacman entregam o modo nativo); os bins de shell nascem 100755. O
#    contrato é sobre o INDEX (o disco pode divergir sem culpa — o git é
#    a fonte que viaja) ──
_modo_index() { # _modo_index <caminho> — devolve 100644|100755|AUSENTE
    git ls-files -s -- "$1" 2>/dev/null | awk '{print $1; exit}'
}
_unidades_x=""
for _u in \
    elite/airootfs/usr/lib/systemd/user/elite-daemon.service \
    elite/airootfs/usr/lib/systemd/user/craft-bar-rs.service \
    elite/airootfs/usr/lib/systemd/user/craft-dock-rs.service \
    elite/airootfs/usr/lib/systemd/user/elite-flatpak-tuner.path \
    elite/airootfs/usr/lib/systemd/user/elite-flatpak-tuner.service \
    elite/airootfs/etc/systemd/system/elite-acpi-wakeup.service \
    elite/airootfs/etc/systemd/system/elite-firstboot.service \
    elite/airootfs/etc/systemd/system/elite-keyring-fix.service \
    elite/airootfs/etc/systemd/system/elite-keyring-fix.timer \
    elite/airootfs/etc/systemd/system/elite-session-probe.service \
    elite/airootfs/etc/systemd/system/elite-sweep.service \
    elite/airootfs/etc/systemd/system/elite-wake-guard.service \
    elite/airootfs/etc/systemd/system.conf.d/50-elite-nofile.conf \
    elite/airootfs/etc/systemd/user.conf.d/50-elite-nofile.conf \
    elite/airootfs/etc/environment.d/10-elite-gaming.conf \
    elite/airootfs/etc/skel/.config/labwc/rc.xml \
    elite/airootfs/etc/skel/.config/labwc/menu.xml \
    elite/airootfs/etc/skel/.config/labwc/environment \
    elite/airootfs/etc/skel/.config/imv/config \
    elite/airootfs/etc/skel/.config/xdg-desktop-portal-wlr/config \
    elite/airootfs/etc/systemd/logind.conf.d/99-elite-power-key.conf \
    elite/airootfs/usr/local/share/elite/logind/99-elite-power-key.conf; do
    [ "$(_modo_index "$_u")" = "100644" ] || _unidades_x="$_unidades_x $_u"
done
if [ -z "$_unidades_x" ]; then
    t_ok "index F30: as units e configs da casa nascem 100644 no git (o systemd-analyze cala e o pacote entrega o modo nativo)"
else
    t_fail "index F30: as units e configs nascem 100644 no git" "bits tortos em:$_unidades_x"
fi
unset _unidades_x _u
if [ "$(_modo_index elite/airootfs/usr/local/bin/elite-power)" = "100755" ] \
    && [ "$(_modo_index elite/airootfs/usr/local/bin/elite-post-upgrade)" = "100755" ] \
    && [ "$(_modo_index elite/airootfs/usr/local/bin/elite-grub-theme)" = "100755" ] \
    && [ "$(_modo_index elite/airootfs/usr/local/bin/elite-select)" = "100755" ] \
    && [ "$(_modo_index tests/lib/launcher-morto.sh)" = "100755" ]; then
    t_ok "index F30→v153→v154: os bins de shell da casa nascem 100755 no git (o bit executável viaja — a lição E54.1; F33: o elite-grub-theme; F34: o elite-select e o juiz launcher-morto entram na fila)"
else
    t_fail "index F30: os bins de shell nascem 100755 no git" "elite-power/elite-post-upgrade/elite-grub-theme/elite-select/launcher-morto perderam o bit no index"
fi
unset -f _modo_index

# ── v159 (Fase 0) — A AUDITORIA VIVA: o mapa de referências vira juiz ──
#     (a varredura estática da Fase 0 da v159 provou a árvore LIMPA: 58
#     bins no airootfs, TODOS com chamador ativo; 45 PNGs do tema GRUB,
#     TODOS consumidos pelos wildcards do theme.txt — as auditorias das
#     releases anteriores fizeram o ofício. O juiz agora é CONTRATO: um
#     bin órfão ou um asset morto nunca mais pousa na árvore em silêncio)
_orfaos_bins=""
while IFS= read -r _ab; do
    _abn="$(basename "$_ab")"
    # o chamador: o nome referenciado em QUALQUER arquivo do repo fora o
    # próprio bin (rc.xml, autostart, units, crates, porteira, docs — o
    # corpus inteiro; git grep é o índice de sempre)
    if ! git grep -I -l -F -- "$_abn" -- . >"$WORK/.aud-grep" 2>/dev/null \
       || ! grep -qF -vx "$_ab" "$WORK/.aud-grep" 2>/dev/null; then
        _orfaos_bins="$_orfaos_bins $_abn"
    fi
done < <(git ls-files 'elite/airootfs/usr/local/bin/*')
if [ -z "$_orfaos_bins" ]; then
    t_ok "auditoria viva v159: ZERO bins órfãos no airootfs (todo bin da casa tem chamador no repo — o mapa de referências é contrato)"
else
    t_fail "auditoria viva v159: zero bins órfãos" "sem chamador:$_orfaos_bins"
fi
unset _ab _abn _orfaos_bins

# os ASSETS do tema GRUB: TODO png da raiz do tema é consumido — pelo
# nome (background.png no desktop-image) OU por UM dos wildcards do
# theme.txt (menu_box_*, selection_*, item_*, progress_bar_*,
# progress_highlight_* — os 9-slices de prefixo multi-nível); os PNGs de
# icons/ são os ÍCONES DE CLASSE do gfxmenu (consumidos por CONVENÇÃO do
# diretório: arch/linux/windows/uefi/… mapeiam as classes do GRUB) —
# asset morto nunca entra na raiz do tema em silêncio
_tema_dir="grub-theme/archcraft-elite"
_orfaos_png=""
while IFS= read -r _ap; do
    _apn="$(basename "$_ap")"
    [ "$_apn" = "background.png" ] && continue
    _ap_casa=0
    while IFS= read -r _aw; do
        _awp="${_aw%%\**}"   # "menu_box_*.png" → "menu_box_"
        case "$_apn" in
            "$_awp"*) _ap_casa=1; break ;;
        esac
    done < <(grep -oE '"[a-z_]+_\*\.png"' "$_tema_dir/theme.txt" | tr -d '"' | sort -u)
    [ "$_ap_casa" = 1 ] || _orfaos_png="$_orfaos_png $_apn"
done < <(git ls-files "$_tema_dir/*.png" | grep -v '/icons/')
if [ -z "$_orfaos_png" ]; then
    t_ok "auditoria viva v159: ZERO PNGs órfãos no tema GRUB (todo 9-slice é consumido pelo theme.txt; os de icons/ são as classes do gfxmenu)"
else
    t_fail "auditoria viva v159: zero PNGs órfãos no tema GRUB" "sem estilo:$_orfaos_png"
fi
unset _ap _apn _ap_casa _aw _awp _orfaos_png _tema_dir

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase10.txt"
exit 0
