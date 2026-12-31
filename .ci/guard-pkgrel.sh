#!/usr/bin/env bash
# ═══════════════════════════════════════════════════════════════════════════
# .ci/guard-pkgrel.sh — A LEI E41 EM CADA PUSH (automatizada)
# ───────────────────────────────────────────────────────────────────────────
# A E41 (o pkgrel que não subiu) provou: pacman compara VERSÃO, nunca bytes
# — conteúdo de casa mudou e pkgrel parado = o -Syu PULA e a cura nunca
# chega a rig nenhum. A lei nasceu escrita no comentário do template; a
# partir daqui ela é EXECUTADA: push que mexe no conteúdo de UM pacote tem
# de ter subido o pkgrel DELE — comparado contra a ÚLTIMA TAG. Falhou =
# push vermelho = o mantenedor sobe o pkgrel NO MESMO commit.
#
# O mapa conteúdo→pacote (E43→E50→2.0 Fase 2→v184 — a era do PACOTE ÚNICO):
# M1 — a lista abaixo é o ESPELHO do staging real do package() em
# .ci/build.sh (não só usr/local/bin e units elite-*): entram skel, sddm,
# system-sleep, sudoers, polkit, udev, systemd/network, glib schemas,
# ícones, xdg-portal, docs empacotados, TODO o crates/ e o histórico vendor/.
# elite/fragments é ISO-only via scripts/apply-overlay.sh — não entra aqui
# (o gate de ISO é a tag v*/dispatch do build.yml).
# (o elite-craft parou na E50 e o craft-toplevel parou na 2.0 Fase 2 —
# o cliente Wayland é o próprio elite-daemon; o guard não cobra mais
# NENHUM dos dois: o replaces do elite-system limpa o par legado dos
# rigs na transição do pacman — a mesma lei do mapa antigo)
#
# Roda no publish-packages.yml (fetch-depth: 0 — precisa de história).
# Sem tag ou sem delta do pacote → sai 0 (nada a cobrar).
# ═══════════════════════════════════════════════════════════════════════════
set -euo pipefail

LAST_TAG="$(git describe --tags --abbrev=0 2>/dev/null || true)"
if [ -z "$LAST_TAG" ]; then
    echo "guard-pkgrel: nenhuma tag no repo — nada a comparar (ok)"
    exit 0
fi

pkgrel_of() { # $1 = commit/tree ("HEAD" ou tag)  $2 = pkgname → pkgrel do template no build.sh
    # index() e não $0==pkg: o template do elite-craft nasce DENTRO do
    # f-string python ('pkg = f"""pkgname=elite-craft') — linha exata nunca casa
    awk -v pkg="pkgname=$2" '
        index($0, pkg) { found=1; next }
        found && /^pkgrel=/ { sub(/^pkgrel=/, ""); print; exit }
        found && index($0, "pkgname=") && !index($0, pkg) { exit }   # entrou outro pacote: não achou
    ' < <(git show "$1:.ci/build.sh")
}

check() { # $1=pacote  $2=delta (nomes de arquivo)
    local pkg="$1" delta="$2" cur old
    [ -n "$delta" ] || { echo "guard-pkgrel: $pkg — conteúdo intocado desde $LAST_TAG (ok)"; return 0; }
    echo "guard-pkgrel: conteúdo de $pkg mudou desde $LAST_TAG:"
    while IFS= read -r f; do printf '  %s\n' "$f"; done <<< "$delta"
    cur="$(pkgrel_of HEAD "$pkg" || true)"
    old="$(pkgrel_of "$LAST_TAG" "$pkg" || true)"
    # template inexistente na tag (ex.: elite-craft nasceu depois) = 0
    cur="${cur:-0}"; old="${old:-0}"
    # 1.0-107.1 — comparação de VERSÃO (não de inteiro): o ciclo
    # intermediário usa pkgrel com ponto (107.1) — sort -V julga
    # "107.1 > 107" do jeito que o pacman lê (107.1 é uma revisão do 107).
    if [ "$cur" = "$old" ] || \
       [ "$(printf '%s\n%s\n' "$cur" "$old" | sort -V | head -n1)" = "$cur" ]; then
        echo "guard-pkgrel: FALHA — $pkg: pkgrel $cur ≤ $old (na $LAST_TAG) com conteúdo mudado."
        echo "  A LEI E41: conteúdo do pacote muda → pkgrel sobe NO MESMO commit."
        echo "  Cure: suba pkgrel= no template de $pkg em .ci/build.sh e recommita."
        return 1
    fi
    echo "guard-pkgrel: $pkg pkgrel $old → $cur ✓"
}

fail=0
# 2.0 Fase 2 — A PONTE MORREU (E143): o pacote craft-toplevel aposentou
# com o C de 3 gerações (o cliente Wayland é o elite-daemon; o toplevel.
# sock e o hook elite-adopt morreram juntos) — o check DELE sai do guard
# (a mesma aposentadoria do elite-craft E50) e o vendor/ inteiro vira
# HISTÓRIA do elite-system (a deleção da ponte conta pro ÚNICO, como a
# do listener E132). O buraco que a E142 deixou aberto fecha junto: o
# crates/ compila NO build do elite-system (a fundação E131) — Rust
# mudando sem pkgrel é a MESMA lei E41 do shell; as doses E142a–d
# passaram pelo guard porque crates/ não caía em delta NENHUM — agora
# cai no do ÚNICO (pkgrel 92 da E143 cobre a era inteira contra a tag).
# M1 — FONTE DO DELTA: os mesmos caminhos que o staging do .ci/build.sh
# copia para /tmp/elite-src/elite-system/files (mais crates/ e docs
# empacotados). O workflow do Canal espelha estes padrões no filtro paths.
PKG_PATHS=(
    'elite/airootfs/usr/local/bin'
    'elite/airootfs/usr/local/lib'
    'elite/airootfs/usr/local/share'
    'elite/airootfs/usr/lib/systemd'
    'elite/airootfs/usr/lib/udev'
    'elite/airootfs/usr/share/sddm/themes'
    'elite/airootfs/usr/share/glib-2.0/schemas'
    'elite/airootfs/usr/share/icons'
    'elite/airootfs/usr/share/xdg-desktop-portal'
    'elite/airootfs/etc/skel'
    'elite/airootfs/etc/sddm.conf.d'
    'elite/airootfs/etc/systemd'
    'elite/airootfs/etc/sudoers.d/99-elite-clean'
    'elite/airootfs/etc/polkit-1/rules.d/49-elite.rules'
    'elite/airootfs/etc/polkit-1/rules.d/50-elite-power.rules'
    'elite/airootfs/etc/polkit-1/rules.d/50-elite-network.rules'
    'elite/airootfs/etc/polkit-1/rules.d/50-elite-gamemode.rules'
    'elite/airootfs/etc/iwd/main.conf'
    'elite/airootfs/etc/environment.d/10-elite-gaming.conf'
    'elite/airootfs/etc/sysctl.d/99-elite-performance.conf'
    'elite/airootfs/etc/sysctl.d/99-elite-gaming.conf'
    'elite/airootfs/etc/udev/rules.d'
    'elite/airootfs/etc/modules-load.d/elite-ntsync.conf'
    'elite/airootfs/etc/tmpfiles.d/elite-mglru.conf'
    'elite/airootfs/etc/tmpfiles.d/elite-bluetooth.conf'
    'elite/airootfs/etc/modprobe.d/00-elite-btusb.conf'
    'elite/airootfs/etc/bluetooth'
    'elite/airootfs/etc/profile.d/10-elite-defaults.sh'
    'elite/airootfs/etc/gamemode.ini'
    'elite/airootfs/etc/xdg/tumbler/tumbler.rc'
    'docs/SCRIPTS.md'
    'docs/SECUREBOOT-GAMING.md'
    'crates'
    'vendor'
)
DELTA="$(git diff --name-only "$LAST_TAG" HEAD -- "${PKG_PATHS[@]}" \
    ':(exclude)crates/target/**' ':(exclude)crates/.cargo-home/**' | sed '/^$/d' | sort -u)"
check elite-system "$DELTA" || fail=1

exit "$fail"
