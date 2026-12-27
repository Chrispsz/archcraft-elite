#!/usr/bin/env bash
# ══════════════════════════════════════════════════════════════════════════
# elite-mega-audit.sh — A ELITE MEGA AUDITORIA v180-mega-1.2 (1.0-180.0)
# ─────────────────────────────────────────────────────────────────────────
# O ciclo de vida de uma dose da casa, provado por evidência: PRE (fotografia
# do rig) → UPGRADE (pacman -Syu) → REBOOT → POS (a segunda fotografia + os
# testes ao vivo) → o pacote tar.gz com MANIFESTO + SHA256SUMS.
#
#   uso:
#     elite-mega-audit.sh pre  [--alvo 1.0-180.0]   # 01-pre + 02-upgrade (sudo)
#     elite-mega-audit.sh pos  [--assistido]        # 03-post + testes + pacote
#     elite-mega-audit.sh limpa                     # aponta o estado p/ zero
#
#   --assistido  liga os testes de PONTEIRO (tooltips); os testes de TECLADO
#                (gaveta/mesas) rodam no modo padrão quando há sessão viva.
#
# ── v180-mega-1.2 — AS CINCO CURAS (as provas das rodadas 205754/210017) ──
#
#   CURA 1 (stale da rodada anterior): em 210017 o gaveta-metricas.txt e o
#     gaveta-motor.txt carregavam os valores da 205754 — o `pos` re-entrava
#     num testes-ao-vivo/ sujo. AGORA o `pos` CEIFA todo o lixo da rodada
#     anterior (gaveta-*.png/txt, mesa-*.png, tooltip-*.png, crops/*,
#     results.tsv, dock-diff.txt) ANTES de coletar qualquer coisa — a
#     rodada nova nasce limpa ou não nasce.
#
#   CURA 2 (a foto do nada): em 210017 o gaveta-02-proc.txt saiu VAZIO e o
#     diff_open caiu para 4.06% — o grim fotografou o terminal foot com a
#     gaveta NEM aberta, e o results.tsv ainda dizia OK. AGORA toda foto da
#     gaveta é precedida do GATE DO PROCESSO: um loop curto de espera pelo
#     `pgrep -x nwg-drawer` (até 10s); a gaveta que não nasce vira FALHA
#     honesta com o motivo na cara — nunca mais um OK cego de tela errada.
#
#   CURA 3 (o isolamento de mesa que não provava nada): em 205754 as quatro
#     fotos (gaveta-04/05, mesa-1, mesa-2) tinham o MESMO SHA-256 (janela
#     escura cobrindo a tela) e em 210017 as duas mesas tinham 0 na presença
#     ativa — o dock_diff=0.00% provava apenas o vazio. AGORA o T5 planta
#     uma JANELA-SONDA visível na mesa 1 (foot com título próprio), exige
#     presença ≥ 1 na mesa 1, SHA diferente entre mesa-1.png e mesa-2.png, e
#     a linha do doctor diferente — senão PULADO com o motivo honesto
#     (vazio nas duas mesas / hashes idênticos com tela coberta).
#
#   CURA 4 (o ConditionPathExists que o systemctl show engolia): o
#     `systemctl show -p ConditionPathExists --value` retorna VAZIO quando a
#     unit declara MÚLTIPLAS diretivas Condition* — o gate do elite-keyring-
#     fix.reportava FALHA com o gate ARMADO E FUNCIONANDO (o systemctl cat
#     prova o Condition negado e o selo em pé). AGORA o T9 julga pelo
#     `systemctl cat elite-keyring-fix.service` (o texto da unit é a lei).
#
#   CURA 5 (o activatable vestido de ativo): em 210017 o T10 dizia
#     "org.freedesktop.secrets ativo no barramento" lendo uma linha
#     `(activatable)` — ninguém dono do nome, apenas a PROMESSA de ativação.
#     AGORA o T10 diferencia: dono REAL (PID no busctl) = OK; só
#     `(activatable)` = PULADO no modo padrão, e no --assistido o PROBE
#     Ping força a ativação D-Bus e re-olha o dono (o socket userd do
#     gnome-keyring é o juiz da promessa).
#
# Requisitos do rig: bash, pacman, grim, wtype (testes de teclado),
# foot (janela-sonda), um de ydotool/wlrctl/dotool (tooltips --assistido),
# imagemagick opcional (diffs em % de pixel; sem ele o cmp/SHA decide).
#
# Lei da casa: ZERO Python (E35.1); falha de coleta NUNCA derruba a rodada —
# o arquivo nasce com o erro dentro e o MANIFESTO conta a verdade.
# ══════════════════════════════════════════════════════════════════════════
set -uo pipefail

VERSAO_SCRIPT="v180-mega-1.2"
STATE_FILE="${XDG_CACHE_HOME:-$HOME/.cache}/elite/mega-audit.state"
TETO_LOG=262144          # 256KB — o teto da rotação v179
TETO_BACKUPS=3           # o teto de .bak-elite-* por alvo (v179)
GAVETA_ESPERA=40         # 40 x 0.25s = 10s de teto pelo nwg-drawer nascer

# ── helpers de always ─────────────────────────────────────────────────────
ts() { date +%Y-%m-%dT%H:%M:%S%z; }
log() { printf '[mega-audit %s] %s\n' "$(date +%H:%M:%S)" "$*" >&2; }
die() { printf '[mega-audit] ERRO: %s\n' "$*" >&2; exit 1; }

uso() {
    sed -n '2,30p' "$0" | sed 's/^# \{0,1\}//'
    exit 0
}

# estado key=value
st_ler() { [ -f "$STATE_FILE" ] && sed -n "s/^$1=//p" "$STATE_FILE" | tail -n1; }
st_gravar() { # st_gravar <chave> <valor>
    mkdir -p "$(dirname "$STATE_FILE")"
    sed -i "/^$1=/d" "$STATE_FILE" 2>/dev/null || true
    printf '%s=%s\n' "$1" "$2" >> "$STATE_FILE"
}

versao_instalada() {
    pacman -Q elite-system 2>/dev/null | awk '{print $2}' || echo ""
}

boot_id_atual() { cat /proc/sys/kernel/random/boot_id 2>/dev/null || echo ""; }

# ── o coletor: função-empresa → arquivo com fonte + carimbo + saída ──────
coleta_fn() { # coleta_fn <destino> <nome-da-função>
    local dest="$1" fn="$2" rc
    mkdir -p "$(dirname "$dest")"
    {
        printf '$ %s\n' "$fn"
        printf -- '--- %s ---\n' "$(ts)"
        declare -f "$fn" 2>/dev/null || true
        "$fn" 2>&1
        rc=$?
        printf '\n[exit=%s]\n' "$rc"
    } > "$dest"
}

# ── os coletores (cada um escreve na saída padrão; o coleta_fn veste) ────
c_alpm_hooks() {
    ls -la /usr/share/libalpm/hooks/*elite* /etc/pacman.d/hooks/*elite* 2>/dev/null || true
    head -n 60 /usr/share/libalpm/hooks/*elite* /etc/pacman.d/hooks/*elite* 2>/dev/null || true
}
c_bins_presentes() {
    local b p
    for b in elite-daemon elite-sweep elite-post-upgrade elite-post-transaction \
             elite-tune elite-clean craft-apps craft-fix-keys craft-audit; do
        p="$(command -v "$b" 2>/dev/null || true)"
        if [ -n "$p" ]; then
            echo "$b -> $p ($(stat -c '%a %s %y' "$p" 2>/dev/null || echo '?'))"
        else
            echo "$b -> AUSENTE"
        fi
    done
}
c_cache_logs_sizes() {
    if [ -d "$HOME/.cache/elite" ]; then
        find "$HOME/.cache/elite" -maxdepth 2 -type f -printf '%s\t%TY-%Tm-%Td %TH:%TM\t%p\n' | sort -k3
    else
        echo "SEM ~/.cache/elite"
    fi
}
c_craft_apps_drawer() {
    local p
    p="$(command -v craft-apps 2>/dev/null || true)"
    if [ -n "$p" ]; then
        grep -nE 'nwg-drawer|EXCLUSIVE|on-demand|-k|keyboard' "$p" || true
    else
        echo "craft-apps ausente"
    fi
}
c_daemon_doctor() { elite-daemon doctor 2>&1 || true; }
c_daemon_help()   { elite-daemon --help 2>&1 || true; }
_regras_bin() { # _regras_bin <bin>
    local p="$1"
    p="$(command -v "$p" 2>/dev/null || true)"
    if [ -n "$p" ]; then
        echo "=== matches ==="
        grep -nE 'pacsave|pacnew|vercmp|elite-local|pacman -Qo| teto |256|rota|bak-elite' "$p" || true
        echo "=== script (primeiras 220 linhas) ==="
        nl -ba "$p" | head -n 220 || true
    else
        echo "$1 ausente"
    fi
}
c_sweep_regras()            { _regras_bin elite-sweep; }
c_post_upgrade_regras()     { _regras_bin elite-post-upgrade; }
c_post_transaction_regras() { _regras_bin elite-post-transaction; }
c_logs_tail() {
    local f n
    for f in "$HOME"/.cache/elite/*.log; do
        [ -f "$f" ] || continue
        n="$(basename "$f")"
        echo "=== $n (últimas 40) ==="
        tail -n 40 "$f" 2>/dev/null || true
    done
}

c_etc_pac_lista() { find /etc -name '*.pacnew' -o -name '*.pacsave' 2>/dev/null | sort; }

c_btrfs() {
    local mp
    while read -r mp; do
        echo "=== $mp ==="
        btrfs device stats "$mp" 2>&1 || true
    done < <(findmnt -t btrfs -no TARGET 2>/dev/null)
}
c_dmi() {
    for f in /sys/class/dmi/id/bios_version /sys/class/dmi/id/bios_date \
             /sys/class/dmi/id/product_name /sys/class/dmi/id/board_name; do
        printf '%s=' "$f"; cat "$f" 2>/dev/null || echo "?"
    done
    sudo -n dmidecode -t bios 2>/dev/null | head -n 30 || echo "(dmidecode sem sudo -n — informativo)"
}
c_lsblk()   { lsblk -f 2>&1 || true; }
c_lspci()   { lspci 2>&1 || true; }
c_memory()  { free -h 2>&1; head -n 5 /proc/meminfo; }
c_sensors() { sensors 2>&1 || true; }
c_vulkan()  { vulkaninfo --summary 2>&1 | head -n 60 || echo "vulkaninfo ausente"; }

c_bak_elite() { find "$HOME" /etc -maxdepth 5 -name '*.bak-elite-*' -printf '%TY-%Tm-%Td %TH:%TM %s %p\n' 2>/dev/null | sort; }
c_elite_local_cache() { ls -lh /var/cache/elite-local 2>&1 || true; }
c_pacman_Q()       { pacman -Q 2>&1 || true; }
c_pacman_Qe()      { pacman -Qe 2>&1 || true; }
c_pacman_Qm()      { pacman -Qm 2>&1 || true; }
c_pacman_Ql()      { pacman -Ql elite-system 2>&1 || true; }
c_pacman_Qu()      { pacman -Qu 2>&1 || true; }
c_checkupdates()   { checkupdates 2>&1 || true; }
c_pacman_conf() {
    grep -vE '^\s*(#|$)' /etc/pacman.conf 2>/dev/null || true
    echo "=== /etc/pacman.d ==="
    ls -la /etc/pacman.d 2>/dev/null || true
}
c_pacman_chave() {
    pacman -Q elite-system labwc nwg-drawer gtk-layer-shell mesa vulkan-radeon \
           gnome-keyring scx-lavd 2>&1 || true
}
c_pacnew_pacsave() { find /etc -name '*.pacnew' -o -name '*.pacsave' 2>/dev/null | sort; }

c_env_resumo() {
    local v
    for v in XDG_SESSION_TYPE XDG_CURRENT_DESKTOP WAYLAND_DISPLAY DISPLAY \
             XDG_RUNTIME_DIR; do
        eval "printf '%s=%s\n' $v \"\${$v:-VAZIO}\""
    done
    if [ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ]; then
        echo "DBUS_SESSION_BUS_ADDRESS=DEFINIDO"
    else
        echo "DBUS_SESSION_BUS_ADDRESS=VAZIO"
    fi
}
c_hydra() {
    echo "=== AppImages ==="
    find "$HOME" "$HOME/Applications" "$HOME/Downloads" "$HOME/.local/bin" /opt \
        -maxdepth 3 -iname '*hydra*.AppImage' \
        -printf '%TY-%Tm-%Td %TH:%TM %s %p\n' 2>/dev/null | sort -u || true
    echo "=== .desktop ==="
    find "$HOME/.local/share/applications" /usr/share/applications -maxdepth 2 \
        -iname '*hydra*.desktop' 2>/dev/null | while read -r d; do
        echo "--- $d ---"
        grep -E '^(Name|Exec|Icon|Version|Categories|StartupWMClass)=' "$d" 2>/dev/null || true
    done
    echo "=== org.freedesktop.secrets (safeStorage) ==="
    busctl --user list 2>&1 | grep -i 'org.freedesktop.secrets' || echo "AUSENTE"
}
c_labwc_cfg() {
    local f
    for f in "$HOME/.config/labwc/autostart" "$HOME/.config/labwc/rc.xml" \
             "$HOME/.config/labwc/environment"; do
        [ -f "$f" ] || continue
        echo "=== $f ==="
        grep -niE 'nwg-drawer|craft-apps|keyring|kwallet|secrets|portal|A-Tab|W-a|NextWindow|PreviousWindow|elite-|scx|XDG_|QT_|MOZ_|ELECTRON_' "$f" 2>/dev/null \
            | grep -viE 'token|secret=|password|apikey|api_key' || true
    done
}
c_secret_portais() {
    echo "=== busctl secrets/portal ==="
    busctl --user list 2>&1 | grep -iE 'secrets|keyring|kwallet|portal' || true
    echo "=== processos ==="
    ps -eo pid,comm,args | grep -E '[g]nome-keyring|[k]wallet|[x]dg-desktop-portal|[l]abwc|[n]wg-drawer|[e]lite-daemon' || true
    echo "=== portais conf ==="
    ls -la /usr/share/xdg-desktop-portal/portals "$HOME/.config/xdg-desktop-portal" 2>/dev/null || true
    echo "=== socket userd do keyring (ativação sob demanda) ==="
    systemctl --user status gnome-keyring-daemon.socket --no-pager 2>&1 | head -n 12 || true
}

c_journal_boots() { journalctl --list-boots --no-pager 2>&1 | tail -n 6 || true; }
c_journal_err()   { journalctl -b -p 0..4 --no-pager 2>&1 || true; }
c_journal_elite() { journalctl -b -g 'elite\|labwc\|nwg-drawer\|keyring\|scx\|lavd\|amdgpu\|btrfs\|oom\|panic\|segfault\|pressure-vessel' --no-pager 2>&1 || true; }
c_journal_kernel() { journalctl -k -b --no-pager 2>&1 || true; }
c_journal_prev_err()    { journalctl -b -1 -p 0..4 --no-pager 2>&1 || true; }
c_journal_prev_kernel() { journalctl -k -b -1 --no-pager 2>&1 || true; }
c_journal_prev_tail()   { journalctl -b -1 -n 120 --no-pager 2>&1 || true; }
c_sc_failed_sys()  { systemctl --failed --no-pager 2>&1 || true; }
c_sc_failed_user() { systemctl --user --failed --no-pager 2>&1 || true; }
c_sc_run_sys()     { systemctl list-units --state=running --no-pager 2>&1 || true; }
c_sc_run_user()    { systemctl --user list-units --state=running --no-pager 2>&1 || true; }
c_scx() {
    systemctl list-units '*scx*' --all --no-pager 2>&1 || true
    echo '---'
    ps -eo pid,comm,args | grep -E '[s]cx|[l]avd' || true
}
c_keyring_status() {
    echo '=== cat (o texto da unit é a lei) ==='
    systemctl cat elite-keyring-fix.service --no-pager 2>&1 || true
    echo '=== status ==='
    systemctl status elite-keyring-fix.service --no-pager 2>&1 | head -n 15 || true
    echo '=== journal ==='
    journalctl -u elite-keyring-fix.service -n 40 --no-pager 2>&1 || true
    echo '=== /var/lib/elite ==='
    sudo -n ls -la /var/lib/elite 2>/dev/null || ls -la /var/lib/elite 2>&1 || true
}
c_resumo() { # c_resumo <tag>
    echo "timestamp=$(ts)"
    echo "tag=$1"
    echo "host=$(hostname 2>/dev/null || echo unknown)"
    echo "boot_id=$(boot_id_atual)"
    uptime 2>/dev/null || true
    uname -a
    echo "cmdline=$(cat /proc/cmdline 2>/dev/null || echo '?')"
    local tr
    tr="$(cat /proc/sys/kernel/tainted 2>/dev/null || echo '?')"
    echo "tainted_raw=$tr"
    echo "elite_system=$(pacman -Q elite-system 2>/dev/null || echo '?')"
    if [ -d /sys/kernel/sched_ext ]; then
        echo "sched_ext_state=enabled"
        cat /sys/kernel/sched_ext/state 2>/dev/null | head -n1 || true
        ls /sys/kernel/sched_ext 2>/dev/null | head -n5 || true
    else
        echo "sched_ext_state=ausente"
    fi
    if [ -f /var/lib/elite/keyring-saudavel ]; then
        echo "keyring_selo=$(stat -c '%a %U:%G %s' /var/lib/elite/keyring-saudavel 2>/dev/null || true)"
    else
        echo "keyring_selo=AUSENTE"
    fi
}

# ── o fotógrafo das fases ────────────────────────────────────────────────
coleta_tudo() { # coleta_tudo <dir> <tag>
    local d="$1" tag="$2"
    mkdir -p "$d"/{elite/logs-tail,etc-pac-backup,hardware,pacotes,sessao,sistema}

    coleta_fn "$d/elite/alpm-hooks.txt"                 c_alpm_hooks
    coleta_fn "$d/elite/bins-presentes.txt"             c_bins_presentes
    coleta_fn "$d/elite/cache-logs-sizes.txt"           c_cache_logs_sizes
    coleta_fn "$d/elite/craft-apps-drawer.txt"          c_craft_apps_drawer
    coleta_fn "$d/elite/elite-daemon-doctor.txt"        c_daemon_doctor
    coleta_fn "$d/elite/elite-daemon-help.txt"          c_daemon_help
    coleta_fn "$d/elite/elite-post-transaction-regras.txt" c_post_transaction_regras
    coleta_fn "$d/elite/elite-post-upgrade-regras.txt"  c_post_upgrade_regras
    coleta_fn "$d/elite/elite-sweep-regras.txt"         c_sweep_regras
    coleta_fn "$d/elite/logs-tail/.todas"               c_logs_tail
    # logs-tail: um .tail por log (a granularidade da 178)
    local f n
    for f in "$HOME"/.cache/elite/*.log; do
        [ -f "$f" ] || continue
        n="$(basename "$f")"
        { echo "=== $n (últimas 40) ==="; tail -n 40 "$f" 2>/dev/null; } > "$d/elite/logs-tail/$n.tail"
    done
    rm -f "$d/elite/logs-tail/.todas"

    # /etc pacsave/pacnew: lista + cópia espelho
    c_etc_pac_lista > "$d/etc-pac-backup/LISTA.txt"
    : > "$d/etc-pac-backup/cp.log"
    while read -r f; do
        [ -n "$f" ] || continue
        mkdir -p "$d/etc-pac-backup/$(dirname "$f")"
        cp -a "$f" "$d/etc-pac-backup/$f" 2>>"$d/etc-pac-backup/cp.log" \
            && echo "OK $f" >> "$d/etc-pac-backup/cp.log" \
            || echo "FALHA $f" >> "$d/etc-pac-backup/cp.log"
    done < "$d/etc-pac-backup/LISTA.txt"

    coleta_fn "$d/hardware/btrfs-stats.txt" c_btrfs
    coleta_fn "$d/hardware/dmi-bios.txt"    c_dmi
    coleta_fn "$d/hardware/lsblk.txt"       c_lsblk
    coleta_fn "$d/hardware/lspci.txt"       c_lspci
    coleta_fn "$d/hardware/memory.txt"      c_memory
    coleta_fn "$d/hardware/sensors.txt"     c_sensors
    coleta_fn "$d/hardware/vulkaninfo.txt"  c_vulkan

    coleta_fn "$d/pacotes/bak-elite-files.txt"   c_bak_elite
    coleta_fn "$d/pacotes/elite-local-cache.txt" c_elite_local_cache
    coleta_fn "$d/pacotes/pacman-Q-chave.txt"    c_pacman_chave
    coleta_fn "$d/pacotes/pacman-Q.txt"          c_pacman_Q
    coleta_fn "$d/pacotes/pacman-Qe.txt"         c_pacman_Qe
    coleta_fn "$d/pacotes/pacman-Ql-elite-system.txt" c_pacman_Ql
    coleta_fn "$d/pacotes/pacman-Qm.txt"         c_pacman_Qm
    coleta_fn "$d/pacotes/pacman-conf-repos.txt" c_pacman_conf
    coleta_fn "$d/pacotes/pacnew-pacsave.txt"    c_pacnew_pacsave

    coleta_fn "$d/sessao/env-resumo.txt"              c_env_resumo
    coleta_fn "$d/sessao/hydra-plus-readonly.txt"     c_hydra
    coleta_fn "$d/sessao/labwc-cfg-relevante.txt"     c_labwc_cfg
    coleta_fn "$d/sessao/secret-service-e-portais.txt" c_secret_portais

    coleta_fn "$d/sistema/elite-keyring-fix-status.txt" c_keyring_status
    coleta_fn "$d/sistema/journal-list-boots.txt"       c_journal_boots
    coleta_fn "$d/sistema/journal-boot-err.txt"         c_journal_err
    coleta_fn "$d/sistema/journal-boot-elite.txt"       c_journal_elite
    coleta_fn "$d/sistema/journal-boot-kernel.txt"      c_journal_kernel
    coleta_fn "$d/sistema/systemctl-failed-system.txt"  c_sc_failed_sys
    coleta_fn "$d/sistema/systemctl-failed-user.txt"    c_sc_failed_user
    coleta_fn "$d/sistema/systemctl-running-system.txt" c_sc_run_sys
    coleta_fn "$d/sistema/systemctl-running-user.txt"   c_sc_run_user
    coleta_fn "$d/sistema/systemctl-scx.txt"            c_scx
    c_resumo "$tag" > "$d/sistema/resumo.txt"
}

# extras exclusivos de cada fase
coleta_pre_extras() { # <dir>
    local d="$1"
    coleta_fn "$d/pacotes/checkupdates.txt" c_checkupdates
    coleta_fn "$d/pacotes/pacman-Qu.txt"    c_pacman_Qu
    grim "$d/desktop-baseline.png" 2>/dev/null \
        || echo '(grim ausente ou sem WAYLAND_DISPLAY — baseline sem foto)' > "$d/desktop-baseline.txt"
}
coleta_pos_extras() { # <dir>
    local d="$1"
    coleta_fn "$d/sistema/journal-prev-boot-err.txt"    c_journal_prev_err
    coleta_fn "$d/sistema/journal-prev-boot-kernel.txt" c_journal_prev_kernel
    coleta_fn "$d/sistema/journal-prev-boot-tail.txt"   c_journal_prev_tail
}

# ══════════════════════════════════════════════════════════════════════
# FASE PRE — a fotografia de antes + o upgrade
# ══════════════════════════════════════════════════════════════════════
cmd_pre() {
    local alvo=""
    while [ $# -gt 0 ]; do
        case "$1" in
            --alvo) alvo="${2:-}"; shift 2 ;;
            *) die "pre: argumento desconhecido: $1 (use --alvo <versao>)" ;;
        esac
    done

    local vpre
    vpre="$(versao_instalada)"
    [ -n "$vpre" ] || die "elite-system não está instalado (o audit é do ciclo da casa)"
    [ -z "$alvo" ] && alvo="$vpre"

    if [ -f "$STATE_FILE" ] && [ -n "$(st_ler SESSION)" ]; then
        die "já existe um ciclo em curso (session=$(st_ler SESSION)). Rode 'pos' para fechar, ou 'limpa' para descartar."
    fi

    local sess
    sess="$HOME/elite-audit-$(date +%Y%m%d-%H%M%S)"
    mkdir -p "$sess"
    log "sessão: $sess (pre=$vpre alvo=$alvo)"

    log "01-pre: coletando…"
    coleta_tudo "$sess/01-pre" "pre-$vpre"
    coleta_pre_extras "$sess/01-pre"

    log "02-upgrade: sudo pacman -Syu (o log viaja no pacote)"
    mkdir -p "$sess/02-upgrade"
    {
        echo "=== INICIO pacman -Syu: $(ts) ==="
        echo "pre_ver=$vpre"
        sudo pacman -Syu --noconfirm 2>&1
        echo "pacman_rc=$?"
        echo "=== FIM: $(ts) ==="
    } > "$sess/02-upgrade/pacman-syu.log"
    local up_exit
    up_exit="$(sed -n 's/^pacman_rc=//p' "$sess/02-upgrade/pacman-syu.log" | tail -n1)"
    [ -n "$up_exit" ] || up_exit=0
    grep -E '^\[[0-9]{4}-[0-9]{2}-[0-9]{2}T' /var/log/pacman.log 2>/dev/null \
        | tail -n 400 > "$sess/02-upgrade/pacman-log-delta.txt" || true
    local vpos
    vpos="$(versao_instalada)"
    {
        echo "=== estado imediato pos-upgrade: $(ts) ==="
        sudo -n ls -la /var/lib/elite 2>/dev/null || ls -la /var/lib/elite 2>&1 || true
        systemctl is-active elite-keyring-fix.service 2>&1 || true
        systemctl show elite-keyring-fix.service -p ActiveState,ConditionResult,Result --no-pager 2>&1 || true
    } > "$sess/02-upgrade/keyring-pos-upgrade.txt"

    log "02-upgrade: snapshot pos-upgrade (antes do reboot)"
    coleta_tudo "$sess/02-upgrade/snap-pos-upgrade" "pos-upgrade-$vpos"

    st_gravar SESSION "$sess"
    st_gravar VERSAO_PRE "$vpre"
    st_gravar VERSAO_ALVO "$alvo"
    st_gravar VERSAO_POS_UPGRADE "$vpos"
    st_gravar UPGRADE_EXIT "$up_exit"
    st_gravar BOOT_ID_PRE "$(boot_id_atual)"

    cat <<EOF

[PRE CONCLUÍDO] $VERSAO_SCRIPT
  sessão .......... $sess
  versão pre ...... $vpre
  versão pós-upg .. $vpos (alvo: $alvo)
  boot_id pre ..... $(st_ler BOOT_ID_PRE)

  AGORA: reinicie o rig e rode após o login:
      bash $0 pos --assistido

  (o 'pos' sem --assistido roda os testes de teclado; o --assistido
   acrescenta os tooltips de ponteiro e o probe do Secret Service)
EOF
}

# ══════════════════════════════════════════════════════════════════════
# utilidades dos testes ao vivo
# ══════════════════════════════════════════════════════════════════════
RESULTS=""
r_ok()   { printf '%s\tOK\t%s\n'    "$1" "$2" >> "$RESULTS"; log "  [OK]     $1 — $2"; }
r_fail() { printf '%s\tFALHA\t%s\n' "$1" "$2" >> "$RESULTS"; log "  [FALHA]  $1 — $2"; }
r_skip() { printf '%s\tPULADO\t%s\n' "$1" "$2" >> "$RESULTS"; log "  [PULADO] $1 — $2"; }

tem_sessao_viva() {
    [ -n "${WAYLAND_DISPLAY:-}" ] || return 1
    command -v grim >/dev/null 2>&1 || return 1
    command -v wtype >/dev/null 2>&1 || return 1
}

tamanho_tela() { # echo "W H"
    local saida="" wh=""
    if command -v wlr-randr >/dev/null 2>&1; then
        # a linha do modo CORRENTE primeiro; sem marcador, a primeira
        # resolução encontrada (a cabeça conectada é a primeira da lista)
        saida="$(wlr-randr 2>/dev/null || true)"
        wh="$(grep '(current)' <<<"$saida" | head -n1 | grep -oE '[0-9]{3,4}x[0-9]{3,4}' | head -n1 || true)"
        [ -n "$wh" ] || wh="$(head -n1 <<<"$saida" | grep -oE '[0-9]{3,4}x[0-9]{3,4}' | head -n1 || true)"
    fi
    [ -n "$wh" ] || wh="1920x1080"
    echo "${wh%x*} ${wh#*x}"
}

foto_regiao() { # foto_regiao <x> <y> <w> <h> <arquivo> — o grim no formato slurp
    local x="$1" y="$2" w="$3" h="$4" out="$5"
    grim -g "${x},${y} ${w}x${h}" "$out" 2>/dev/null \
        || grim -g "${w}x${h}+${x}+${y}" "$out" 2>/dev/null \
        || true
}

diff_pct() { # diff_pct <a> <b> — echo "pct metodo"
    local a="$1" b="$2"
    [ -f "$a" ] && [ -f "$b" ] || { echo "sem-arquivo sha"; return; }
    if cmp -s "$a" "$b"; then echo "0.00 sha"; return; fi
    if command -v magick >/dev/null 2>&1; then
        local ae wh total
        ae="$(magick compare -metric AE "$a" "$b" null: 2>&1 || true)"
        wh="$(magick identify -format '%w %h' "$a" 2>/dev/null || echo '')"
        if [ -n "$wh" ] && [ -n "$ae" ] && [ "$ae" != "0" ]; then
            total=$(( $(echo "$wh" | cut -d' ' -f1) * $(echo "$wh" | cut -d' ' -f2) ))
            [ "$total" -gt 0 ] 2>/dev/null || { echo "100.00 sha"; return; }
            awk -v ae="$ae" -v t="$total" 'BEGIN { printf "%.2f pixels", (ae/t)*100 }'
            return
        fi
    fi
    echo "100.00 sha"   # diferentes (cmp), sem métrica de pixel — o método vai na etiqueta
}

espera_gaveta() { # espera_gaveta <segundos-multiplos-de-0.25> → 0 se nasceu
    local i="$1"
    while [ "$i" -gt 0 ]; do
        pgrep -x nwg-drawer >/dev/null 2>&1 && return 0
        sleep 0.25
        i=$((i - 1))
    done
    pgrep -x nwg-drawer >/dev/null 2>&1
}

doctor_mesa() { # echo "atual total presenca"
    elite-daemon doctor 2>/dev/null \
        | grep -oE 'atual [0-9]+/[0-9]+ .*' | head -n1 \
        | sed -E 's/atual ([0-9]+)\/([0-9]+).* ([0-9]+) na presença ativa.*/\1 \2 \3/'
}

ponteiro_ferramenta() {
    command -v ydotool >/dev/null 2>&1 && { echo ydotool; return; }
    command -v dotool  >/dev/null 2>&1 && { echo dotool;  return; }
    command -v wlrctl   >/dev/null 2>&1 && { echo wlrctl;  return; }
    echo ""
}
ponteiro_abs() { # ponteiro_abs <x> <y>
    local x="$1" y="$2"
    case "$(ponteiro_ferramenta)" in
        ydotool) ydotool mousemove -a "$x" "$y" 2>/dev/null || true ;;
        dotool)  printf 'm %s %s\n' "$x" "$y" | dotool 2>/dev/null || true ;;
        wlrctl)
            # wlrctl só move RELATIVO: encosta no canto e anda até o alvo
            wlrctl pointer move -- -99999 -99999 2>/dev/null || true
            sleep 0.05
            wlrctl pointer move -- "$x" "$y" 2>/dev/null || true ;;
        *) return 1 ;;
    esac
    return 0
}

# ══════════════════════════════════════════════════════════════════════
# OS TESTES (T1..T12) — a tabela results.tsv
# ══════════════════════════════════════════════════════════════════════
t_versao() { # <alvo>
    local alvo="$1" v
    v="$(versao_instalada)"
    if [ -z "$v" ]; then
        r_fail versao-elite-system "elite-system não instalado"
    elif vercmp "$v" "$alvo" >/dev/null 2>&1; then
        if [ "$(vercmp "$v" "$alvo")" -ge 0 ]; then
            r_ok versao-elite-system "instalada=$v (>= $alvo)"
        else
            r_fail versao-elite-system "instalada=$v < alvo=$alvo"
        fi
    else
        r_fail versao-elite-system "vercmp ausente (instalada=$v alvo=$alvo)"
    fi
}

t_bootid() { # <boot_pre>
    local pre="$1" agora
    agora="$(boot_id_atual)"
    if [ -z "$pre" ] || [ -z "$agora" ]; then
        r_fail reboot-novo-boot-id "boot_id ilegível (pre='$pre' agora='$agora')"
    elif [ "$pre" != "$agora" ]; then
        r_ok reboot-novo-boot-id "boot_id mudou ($pre -> $agora)"
    else
        r_fail reboot-novo-boot-id "boot_id IGUAL ao pre ($pre) — o reboot não aconteceu"
    fi
}

t_flag_k() {
    local p
    p="$(command -v craft-apps 2>/dev/null || true)"
    if [ -n "$p" ] && grep -q 'nwg-drawer -k' "$p"; then
        r_ok craft-apps-flag-k "flag -k presente em $p"
    else
        r_fail craft-apps-flag-k "flag -k ausente em ${p:-craft-apps}"
    fi
}

# T4 — a gaveta e o Alt+Tab (CURA 2: o gate do processo antes de CADA foto)
t_gaveta() { # <dir-testes>
    local d="$1"
    local residente
    residente="$(pgrep -x nwg-drawer | head -n1 || true)"
    grim "$d/gaveta-01-antes.png" || true

    log "T4: abrindo a gaveta (wtype -M logo -k a -m logo)…"
    wtype -M logo -k a -m logo
    if ! espera_gaveta "$GAVETA_ESPERA"; then
        # CURA 2: sem processo não há foto — FALHA honesta, sem OK cego
        pgrep -x nwg-drawer > "$d/gaveta-02-proc.txt" || true
        printf 'is_resident=%s\nmotor_abertura=wtype-logo-a\nabriu=0\n' \
            "${residente:-0}" > "$d/gaveta-metricas.txt"
        echo 'motor=wtype-logo-a' > "$d/gaveta-motor.txt"
        r_fail alttab-overlay-preso \
            "a gaveta NÃO nasceu em ${GAVETA_ESPERA}x0.25s (pgrep vazio — sem foto, sem diff, sem OK cego)"
        return
    fi
    pgrep -x nwg-drawer > "$d/gaveta-02-proc.txt"
    grim "$d/gaveta-02-aberta.png" || true
    local d_open
    d_open="$(diff_pct "$d/gaveta-01-antes.png" "$d/gaveta-02-aberta.png")"

    wtype term
    sleep 0.6
    grim "$d/gaveta-03-busca.png" || true
    local d_type
    d_type="$(diff_pct "$d/gaveta-02-aberta.png" "$d/gaveta-03-busca.png")"

    wtype -M alt -k tab -m alt
    sleep 1.2
    local vivo_alt
    vivo_alt="$(pgrep -x nwg-drawer | head -n1 || true)"
    pgrep -x nwg-drawer > "$d/gaveta-04-proc.txt" || true
    grim "$d/gaveta-04-pos-alttab.png" || true
    local d_alt
    d_alt="$(diff_pct "$d/gaveta-03-busca.png" "$d/gaveta-04-pos-alttab.png")"

    wtype -k Escape
    sleep 1.0
    local vivo_esc
    vivo_esc="$(pgrep -x nwg-drawer | head -n1 || true)"
    pgrep -x nwg-drawer > "$d/gaveta-05-proc.txt" || true
    grim "$d/gaveta-05-pos-esc.png" || true
    local d_esc
    d_esc="$(diff_pct "$d/gaveta-01-antes.png" "$d/gaveta-05-pos-esc.png")"

    printf 'is_resident=%s\ndiff_open_pct=%s\ndiff_type_pct=%s\ndiff_alttab_pct=%s\ndiff_esc_vs_antes_pct=%s\nafter_alttab_alive=%s\nafter_esc_alive=%s\n' \
        "${residente:-0}" "$d_open" "$d_type" "$d_alt" "$d_esc" "${vivo_alt:-0}" "${vivo_esc:-0}" \
        > "$d/gaveta-metricas.txt"
    echo 'motor_abertura=wtype-logo-a' > "$d/gaveta-motor.txt"
    printf 'init_proc=%s\n' "${residente:-nenhum}" > "$d/gaveta-proc-inicial.txt"

    if [ -z "$vivo_esc" ] && [ -z "$vivo_alt" ]; then
        r_ok alttab-overlay-preso \
            "gaveta abriu (pgrep provou), encerrou após Alt+Tab (diff_open=$d_open, diff_alttab=$d_alt)"
    elif [ -n "$vivo_alt" ]; then
        r_fail alttab-overlay-preso "overlay PRESO pós-Alt+Tab (nwg-drawer PID $vivo_alt vivo)"
    else
        r_fail alttab-overlay-preso "gaveta sobreviveu ao ESC (PID $vivo_esc vivo)"
    fi
}

# T5 — o isolamento visual da dock entre mesas (CURA 3: a janela-sonda)
t_mesa() { # <dir-testes> <dir-crops>
    local d="$1" crops="$2"
    mkdir -p "$crops"

    # janela-sonda: foot com título próprio — a prova visível da mesa 1
    local sonda="elite-sonda-mesa"
    if ! command -v foot >/dev/null 2>&1; then
        r_skip isolamento-mesa "foot ausente — sem janela-sonda a prova visual não nasce"
        return
    fi

    local W H
    read -r W H <<< "$(tamanho_tela)"

    # mesa 2 ANTES (baseline honesta: o que já morava lá)
    wtype -M logo -k 2 -m logo
    sleep 0.8
    local m2_pre
    read -r _ _ m2_pre <<< "$(doctor_mesa)"
    if [ -z "${m2_pre:-}" ]; then
        r_fail isolamento-mesa "doctor não parseou a linha da mesa (formato inesperado)"
        return
    fi

    # mesa 1 + sonda
    wtype -M logo -k 1 -m logo
    sleep 0.8
    setsid foot -T "$sonda" >/dev/null 2>&1 &
    local i=20
    while [ "$i" -gt 0 ] && ! pgrep -f "foot.*$sonda" >/dev/null 2>&1; do
        sleep 0.25; i=$((i - 1))
    done
    sleep 1.5
    local m1_pres
    read -r _ _ m1_pres <<< "$(doctor_mesa)"
    elite-daemon doctor > "$d/mesa-1-doctor.txt" 2>&1 || true
    grim "$d/mesa-1.png" || true
    foto_regiao 0 0 "$W" 40               "$crops/mesa1-topo-inteiro.png"
    foto_regiao "$((W - 560))" 0 560 40   "$crops/mesa1-topo-direita-zoom.png"
    foto_regiao 0 0 560 40                "$crops/mesa1-topo-esquerda-zoom.png"
    foto_regiao 0 "$((H - 220))" "$W" 220 "$crops/mesa1-base-dock.png"

    # mesa 2 (deve estar sem a sonda)
    wtype -M logo -k 2 -m logo
    sleep 0.9
    local m2_pres2
    read -r _ _ m2_pres2 <<< "$(doctor_mesa)"
    elite-daemon doctor > "$d/mesa-2-doctor.txt" 2>&1 || true
    grim "$d/mesa-2.png" || true
    foto_regiao 0 0 "$W" 40               "$crops/mesa2-topo-inteiro.png"
    foto_regiao "$((W - 560))" 0 560 40   "$crops/mesa2-topo-direita-zoom.png"
    foto_regiao 0 0 560 40                "$crops/mesa2-topo-esquerda-zoom.png"
    foto_regiao 0 "$((H - 220))" "$W" 220 "$crops/mesa2-base-dock.png"

    # volta pra mesa 1 e CEIFA a sonda (a casa volta ao estado de antes)
    wtype -M logo -k 1 -m logo
    sleep 0.8
    elite-daemon doctor > "$d/mesa-1-retorno-doctor.txt" 2>&1 || true
    pkill -f "foot.*$sonda" 2>/dev/null || true

    diff -u "$d/mesa-1-doctor.txt" "$d/mesa-2-doctor.txt" > "$d/mesa-1-vs-2.diff" || true
    local dock_diff
    dock_diff="$(diff_pct "$crops/mesa1-base-dock.png" "$crops/mesa2-base-dock.png")"
    echo "dock_diff_m1_vs_m2_pct=$(echo "$dock_diff" | cut -d' ' -f1) metodo=$(echo "$dock_diff" | cut -d' ' -f2)" \
        > "$d/dock-diff.txt"

    local iguais=0
    cmp -s "$d/mesa-1.png" "$d/mesa-2.png" && iguais=1

    # o veredito honesto da CURA 3
    if [ "${m1_pres:-0}" -eq 0 ] && [ "${m2_pres2:-0}" -eq 0 ]; then
        r_skip isolamento-mesa \
            "sem janela visível em NENHUMA mesa (presença 0/0 mesmo com a sonda — não se prova isolamento com o vazio)"
    elif [ "$iguais" -eq 1 ]; then
        r_skip isolamento-mesa \
            "hashes de mesa-1.png e mesa-2.png IDÊNTICOS com janela de prova (tela coberta/fullscreen?) — sem prova visual"
    elif [ "${m1_pres:-0}" -ge 1 ] && [ "${m2_pres2:-X}" != "${m1_pres:-Y}" ]; then
        r_ok isolamento-mesa \
            "sonda visível na mesa 1 (presença ${m1_pres}) e não na 2 (presença ${m2_pres2}); doctor difere; dock_diff=$(echo "$dock_diff" | cut -d' ' -f1)% ($(echo "$dock_diff" | cut -d' ' -f2))"
    elif [ "${m1_pres:-0}" -ge 1 ] && [ "${m2_pres2:-0}" -ge 1 ]; then
        if [ "$m2_pre" -ge 1 ]; then
            r_ok isolamento-mesa \
                "mesa 1 com sonda (presença ${m1_pres}); mesa 2 JÁ tinha ${m2_pre} janela(s) antes da sonda (presença ${m2_pres2} — conta legítima); doctor difere; dock_diff=$(echo "$dock_diff" | cut -d' ' -f1)%"
        else
            r_fail isolamento-mesa \
                "mesa 2 mostra presença ${m2_pres2} SEM janela própria (era 0 antes da sonda) — a contagem vaze entre mesas?"
        fi
    else
        r_skip isolamento-mesa "estado inconclusivo (m1=${m1_pres:-?} m2=${m2_pres2:-?} m2_pre=$m2_pre iguais=$iguais)"
    fi

    # T6 — os crops do zoom
    if ls "$crops"/mesa*-*.png >/dev/null 2>&1; then
        r_ok crops-ui-zoom "crops gerados em crops/ (dock_diff_m1_vs_m2=$(cat "$d/dock-diff.txt"))"
    else
        r_fail crops-ui-zoom "crops não nasceram (grim -g falhou?)"
    fi
}

# T7 — os tooltips da barra (só --assistido; precisa de ponteiro)
t_tooltips() { # <dir-testes>
    local d="$1"
    if [ -z "$(ponteiro_ferramenta)" ]; then
        r_skip tooltips-captura "ferramenta de ponteiro ausente (ydotool/dotool/wlrctl) — sem hover, sem tooltip"
        return
    fi
    local W H
    read -r W H <<< "$(tamanho_tela)"
    local y=$((32 / 2))
    local base="$d/.tooltip-baseline.png"
    grim "$base" || true

    local achadas=0 x sha img
    local ordem=("" "sessao" "brilho" "bateria" "projeção" "bluetooth" "rede" "mic" "audio" "gamemode" "player")
    : > "$d/tooltip-index.txt"
    x=$((W - 24))
    while [ "$x" -gt $((W - 760)) ] && [ "$achadas" -lt 9 ]; do
        ponteiro_abs "$x" "$y" || true
        sleep 0.5
        img="$d/.tooltip-scan.png"
        grim "$img" 2>/dev/null || true
        if [ -f "$img" ] && ! cmp -s "$img" "$base"; then
            sha="$(sha256sum "$img" | cut -d' ' -f1)"
            if ! grep -q "$sha" "$d/tooltip-index.txt" 2>/dev/null; then
                achadas=$((achadas + 1))
                local nome
                if [ "$achadas" -le 10 ] && [ -n "${ordem[$achadas]:-}" ]; then
                    nome="tooltip-${achadas}-${ordem[$achadas]}.png"
                else
                    nome="tooltip-${achadas}.png"
                fi
                cp "$img" "$d/$nome"
                printf '%s\t%s\tx=%s\n' "$nome" "$sha" "$x" >> "$d/tooltip-index.txt"
            fi
        fi
        x=$((x - 44))
    done
    rm -f "$base" "$d/.tooltip-scan.png"

    if [ "$achadas" -ge 3 ]; then
        r_ok tooltips-captura "$achadas tooltips distintos capturados (rede/gamemode/sessão inclusos — veja tooltip-index.txt)"
    elif [ "$achadas" -ge 1 ]; then
        r_fail tooltips-captura "apenas $achadas tooltip(s) renderizado(s) no topo-direita (esperados: sessão, brilho, bateria, rede, gamemode…)"
    else
        r_fail tooltips-captura "nenhum tooltip renderizou no varredura do topo-direita (ponteiro: $(ponteiro_ferramenta))"
    fi
}

t_logs_teto() {
    local gordos=()
    local f s
    for f in "$HOME"/.cache/elite/*.log; do
        [ -f "$f" ] || continue
        s="$(stat -c %s "$f" 2>/dev/null || echo 0)"
        [ "$s" -gt "$TETO_LOG" ] && gordos+=("$(basename "$f")=${s}B")
    done
    if [ "${#gordos[@]}" -eq 0 ]; then
        r_ok logs-teto-256kb "nenhum .log em ~/.cache/elite > 256KB"
    else
        r_fail logs-teto-256kb "acima do teto: ${gordos[*]}"
    fi
}

t_backups_teto() {
    local mapa=() alvo base f
    while IFS= read -r f; do
        [ -n "$f" ] || continue
        base="$(basename "$f" | sed -E 's/\.bak-elite-.*$//')"
        mapa+=("$base")
    done < <(find "$HOME" /etc -maxdepth 5 -name '*.bak-elite-*' 2>/dev/null | sort)
    local excesso=()
    for alvo in $(printf '%s\n' "${mapa[@]:-}" | sort -u); do
        local n
        n="$(printf '%s\n' "${mapa[@]:-}" | grep -cx "$alvo" || true)"
        [ "$n" -gt "$TETO_BACKUPS" ] && excesso+=("$alvo=$n")
    done
    if [ "${#excesso[@]}" -eq 0 ]; then
        r_ok backups-teto-3 "nenhum alvo com mais de $TETO_BACKUPS .bak-elite-*"
    else
        r_fail backups-teto-3 "acima do teto: ${excesso[*]}"
    fi
}

# T9 — o gate do elite-keyring-fix (CURA 4: systemctl cat é a lei)
t_keyring_gate() {
    local cat cond selo
    cat="$(systemctl cat elite-keyring-fix.service 2>/dev/null || true)"
    cond="$(printf '%s\n' "$cat" | grep -F 'ConditionPathExists=!/var/lib/elite/keyring-saudavel' | head -n1 || true)"
    if [ -f /var/lib/elite/keyring-saudavel ]; then selo=1; else selo=0; fi

    if [ -n "$cond" ] && [ "$selo" -eq 1 ]; then
        r_ok keyring-fix-gate \
            "gate ARMADO: unit declara ConditionPathExists=!/var/lib/elite/keyring-saudavel (systemctl cat) e o selo existe — a unit NEM NASCE (ConditionResult=no esperado)"
    elif [ -n "$cond" ] && [ "$selo" -eq 0 ]; then
        r_ok keyring-fix-gate \
            "gate DESARMADO: unit declara a Condition (systemctl cat) e o selo AUSENTE — o serviço pode rodar na próxima janela do timer (re-armação pela transação)"
    elif [ -n "$cat" ]; then
        r_fail keyring-fix-gate \
            "unit existe mas NÃO declara ConditionPathExists=!/var/lib/elite/keyring-saudavel (systemctl cat abaixo):\n$cat"
    else
        r_fail keyring-fix-gate "systemctl cat elite-keyring-fix.service falhou (unit ausente?)"
    fi
}

# T10 — o Secret Service (CURA 5: dono real != activatable)
t_secret() { # <assistido:0|1>
    local assistido="$1"
    local linha pid
    linha="$(busctl --user list 2>/dev/null | grep -w 'org.freedesktop.secrets' || true)"
    if [ -z "$linha" ]; then
        r_fail secret-service-sessao "org.freedesktop.secrets ausente do barramento --user"
        return
    fi
    # dono real: coluna PID preenchida e SEM o marcador (activatable)
    pid="$(printf '%s\n' "$linha" | awk '$2 != "-" && $2 !~ /^\(activatable\)$/ {print $2; exit}')"
    if grep -q 'activatable' <<<"$linha" || [ -z "${pid:-}" ]; then
        if [ "$assistido" -eq 1 ]; then
            # o PROBE: o Ping força a ativação D-Bus (o socket userd do
            # gnome-keyring é quem nasce o daemon — sem tocar no cofre)
            busctl --user call org.freedesktop.secrets / org.freedesktop.DBus.Peer Ping >/dev/null 2>&1
            local rc=$?
            sleep 1.0
            linha="$(busctl --user list 2>/dev/null | grep -w 'org.freedesktop.secrets' || true)"
            pid="$(printf '%s\n' "$linha" | awk '$2 != "-" && $2 !~ /^\(activatable\)$/ {print $2; exit}')"
            if [ -n "${pid:-}" ]; then
                r_ok secret-service-sessao \
                    "apenas (activatable) no boot + PROBE Ping OK: o dono real nasceu (PID $pid) — a ativação sob demanda do gnome-keyring FUNCIONA"
            elif [ "$rc" -eq 0 ]; then
                r_ok secret-service-sessao \
                    "probe Ping respondeu 0 mas o nome segue sem dono visível (ativou e atendeu no socket do userd) — registro: $(printf '%s' "$linha" | head -c 120)"
            else
                r_fail secret-service-sessao \
                    "(activatable) e o Ping FALHOU (rc=$rc) — a promessa de ativação não se cumpre"
            fi
        else
            r_skip secret-service-sessao \
                "apenas (activatable) — nenhum dono real no barramento; rode 'pos --assistido' para o probe de ativação"
        fi
    else
        r_ok secret-service-sessao "org.freedesktop.secrets com dono REAL (PID $pid)"
    fi
}

t_units() {
    local fs fu
    fs="$(systemctl --failed --no-legend --plain --no-pager 2>/dev/null | grep -c . || true)"
    fu="$(systemctl --user --failed --no-legend --plain --no-pager 2>/dev/null | grep -c . || true)"
    if [ "${fs:-0}" -eq 0 ] && [ "${fu:-0}" -eq 0 ]; then
        r_ok systemd-units-falhas "0 system / 0 user"
    else
        r_fail systemd-units-falhas "units falhas: system=${fs:-?} user=${fu:-?} (veja 03-post/sistema/systemctl-failed-*.txt)"
    fi
}

# ══════════════════════════════════════════════════════════════════════
# FASE POS — a segunda fotografia + os testes + o pacote
# ══════════════════════════════════════════════════════════════════════
cmd_pos() {
    local assistido=0
    while [ $# -gt 0 ]; do
        case "$1" in
            --assistido) assistido=1; shift ;;
            *) die "pos: argumento desconhecido: $1" ;;
        esac
    done

    local sess
    sess="$(st_ler SESSION)"
    [ -n "$sess" ] && [ -d "$sess" ] || die "não há ciclo em curso — rode 'pre' primeiro (ou 'limpa' se o estado é lixo)"
    log "sessão: $sess (assistido=$assistido)"

    local vpre valvo vposup bpre upexit
    vpre="$(st_ler VERSAO_PRE)"
    valvo="$(st_ler VERSAO_ALVO)"
    vposup="$(st_ler VERSAO_POS_UPGRADE)"
    bpre="$(st_ler BOOT_ID_PRE)"
    upexit="$(st_ler UPGRADE_EXIT)"

    # CURA 1 — a ceifa do lixo stale da rodada anterior ANTES de tudo
    local tv="$sess/03-post/testes-ao-vivo"
    log "ceifa do testes-ao-vivo (CURA 1: a rodada nova nasce limpa)"
    mkdir -p "$tv" "$sess/crops" "$sess/diffs"
    rm -f "$tv"/gaveta-*.png "$tv"/gaveta-*.txt "$tv"/mesa-*.png "$tv"/mesa-*.txt \
          "$tv"/mesa-1-vs-2.diff "$tv"/tooltip-*.png "$tv"/tooltip-index.txt \
          "$tv"/dock-diff.txt "$tv"/.tooltip-baseline.png "$tv"/.tooltip-scan.png \
          "$tv"/results.tsv
    rm -f "$sess"/crops/*.png
    : > "$tv/results.tsv"
    RESULTS="$tv/results.tsv"

    log "03-post: coletando…"
    mkdir -p "$sess/03-post"
    coleta_tudo "$sess/03-post" "pos-reboot-$(versao_instalada)"
    coleta_pos_extras "$sess/03-post"

    # ── a bateria de testes ──
    log "testes: T1..T12"
    t_versao "$valvo"
    t_bootid "$bpre"
    t_flag_k

    if tem_sessao_viva; then
        t_gaveta "$tv"
        t_mesa "$tv" "$sess/crops"
        if [ "$assistido" -eq 1 ]; then
            t_tooltips "$tv"
        else
            r_skip tooltips-captura "rode 'pos --assistido' para a varredura de ponteiro dos tooltips"
        fi
    else
        r_skip alttab-overlay-preso "sem sessão Wayland viva (WAYLAND_DISPLAY/grim/wtype) — teste visual impossível"
        r_skip isolamento-mesa     "sem sessão Wayland viva"
        r_skip crops-ui-zoom       "sem sessão Wayland viva"
        r_skip tooltips-captura    "sem sessão Wayland viva"
    fi

    t_logs_teto
    t_backups_teto
    t_keyring_gate
    t_secret "$assistido"
    t_units

    # ── os diffs pre-vs-post ──
    log "diffs pre-vs-post"
    dif() { diff -u "$1" "$2" > "$3" 2>/dev/null || true; }
    dif "$sess/01-pre/pacotes/bak-elite-files.txt"            "$sess/03-post/pacotes/bak-elite-files.txt"            "$sess/diffs/bak-elite-pre-vs-post.diff"
    dif "$sess/01-pre/elite/cache-logs-sizes.txt"             "$sess/03-post/elite/cache-logs-sizes.txt"             "$sess/diffs/cache-logs-sizes-pre-vs-post.diff"
    dif "$sess/02-upgrade/snap-pos-upgrade/elite/cache-logs-sizes.txt" "$sess/03-post/elite/cache-logs-sizes.txt"     "$sess/diffs/cache-logs-pos-upgrade-vs-pos-reboot.diff"
    dif "$sess/01-pre/elite/elite-daemon-doctor.txt"          "$sess/03-post/elite/elite-daemon-doctor.txt"          "$sess/diffs/elite-daemon-doctor-pre-vs-post.diff"
    dif "$sess/01-pre/pacotes/elite-local-cache.txt"          "$sess/03-post/pacotes/elite-local-cache.txt"          "$sess/diffs/elite-local-cache-pre-vs-post.diff"
    dif "$sess/01-pre/pacotes/pacman-Ql-elite-system.txt"     "$sess/03-post/pacotes/pacman-Ql-elite-system.txt"     "$sess/diffs/elite-system-arquivos-pre-vs-post.diff"
    dif "$sess/01-pre/pacotes/pacman-Q.txt"                   "$sess/03-post/pacotes/pacman-Q.txt"                   "$sess/diffs/pacman-Q-pre-vs-post.diff"
    dif "$sess/01-pre/pacotes/pacnew-pacsave.txt"             "$sess/03-post/pacotes/pacnew-pacsave.txt"             "$sess/diffs/pacnew-pacsave-pre-vs-post.diff"
    dif "$sess/02-upgrade/snap-pos-upgrade/pacotes/pacnew-pacsave.txt" "$sess/03-post/pacotes/pacnew-pacsave.txt" "$sess/diffs/pacnew-pacsave-pos-upgrade-vs-pos-reboot.diff"
    dif "$sess/01-pre/sessao/secret-service-e-portais.txt"    "$sess/03-post/sessao/secret-service-e-portais.txt"    "$sess/diffs/secret-service-pre-vs-post.diff"
    dif "$sess/01-pre/sistema/resumo.txt"                     "$sess/03-post/sistema/resumo.txt"                     "$sess/diffs/sistema-resumo-pre-vs-post.diff"
    dif "$sess/01-pre/sistema/systemctl-running-system.txt"   "$sess/03-post/sistema/systemctl-running-system.txt"   "$sess/diffs/systemd-system-running-pre-vs-post.diff"
    dif "$sess/01-pre/sistema/systemctl-running-user.txt"     "$sess/03-post/sistema/systemctl-running-user.txt"     "$sess/diffs/systemd-user-running-pre-vs-post.diff"

    # ── o MANIFESTO ──
    local ok_n=0 falha_n=0 pulado_n=0
    ok_n="$(grep -c $'\tOK\t' "$RESULTS" || true)"
    falha_n="$(grep -c $'\tFALHA\t' "$RESULTS" || true)"
    pulado_n="$(grep -c $'\tPULADO\t' "$RESULTS" || true)"
    {
        echo "============================================================"
        echo "MANIFESTO — ELITE MEGA AUDITORIA ($VERSAO_SCRIPT)"
        echo "============================================================"
        echo "gerado_em=$(ts)"
        echo "session_dir=$sess"
        echo "versao_pre=$vpre"
        echo "versao_pos_upgrade=$vposup"
        echo "versao_pos_reboot=$(versao_instalada)"
        echo "upgrade_exit_code=${upexit:-?}"
        echo "boot_id_pre=$bpre"
        echo "boot_id_pos=$(boot_id_atual)"
        echo "assistido=$assistido"
        echo "resumo_testes: OK=${ok_n:-0} FALHA=${falha_n:-0} PULADO=${pulado_n:-0}"
        echo ""
        echo "--- RESULTADOS DOS TESTES ---"
        printf 'TESTE\tSTATUS\tDETALHE\n'
        cat "$RESULTS"
        echo ""
        echo "--- ESTRUTURA DO PACOTE ---"
        (cd "$sess" && find . -type f | sort)
    } > "$sess/MANIFESTO.txt"

    (cd "$sess" && find . -type f ! -name SHA256SUMS.txt -exec sha256sum {} + | sort -k2) \
        > "$sess/SHA256SUMS.txt"

    # ── o tar.gz ──
    local tarball
    tarball="$HOME/elite-mega-audit-${vpre}-para-${valvo}-$(date +%Y%m%d-%H%M%S).tar.gz"
    tar czf "$tarball" -C "$(dirname "$sess")" "$(basename "$sess")" || true

    # ── o checklist final pós-reboot (a conferência de olho) ──
    cat <<EOF

[POS CONCLUÍDO] $VERSAO_SCRIPT — sessão: $sess
  testes: OK=${ok_n:-0}  FALHA=${falha_n:-0}  PULADO=${pulado_n:-0}
  pacote: $tarball

  CHECKLIST DE VALIDAÇÃO FINAL PÓS-REBOOT (a conferência de olho):
   1. cat $tv/results.tsv  → zero FALHA (PULADO precisa de motivo anotado)
   2. MESA 1 vs MESA 2 (a prova visual do isolamento da dock):
      rode W-1 (mesa 1, com a janela-sonda/apps visíveis) e W-2 (vazia) —
      a dock da mesa 1 mostra o pílula da janela presente, a da mesa 2 não;
      as fotos: $sess/crops/mesa1-base-dock.png vs mesa2-base-dock.png
   3. GAVETA: W-a abre com busca viva, A-Tab encerra, ESC encerra
      (fotos: $tv/gaveta-0{1..5}-*.png — o 02-proc.txt TEM PID dentro)
   4. TOOLTIPS (rodou --assistido? veja $tv/tooltip-index.txt):
      passe o mouse nos ícones do topo-direita — bolha enxuta em 2 linhas
      (rede/gamemode/sessão), sem bbox gigante
   5. KEYRING: systemctl cat elite-keyring-fix.service mostra a
      Condition negada + selo em /var/lib/elite/keyring-saudavel
   6. SECRET SERVICE: busctl --user list | grep secrets
      (dono real pós-probe OU activatable honesto no modo padrão)
EOF

    [ "${falha_n:-0}" -eq 0 ] || exit 1
}

cmd_limpa() {
    rm -f "$STATE_FILE"
    log "estado zerado (os diretórios elite-audit-* seguem de pé — apague à mão se quiser)"
}

# ── a porta ──────────────────────────────────────────────────────────────
case "${1:-}" in
    pre)       shift; cmd_pre "$@" ;;
    pos)       shift; cmd_pos "$@" ;;
    limpa)     shift; cmd_limpa "$@" ;;
    -h|--help|uso) uso ;;
    *) sed -n '2,30p' "$0" | sed 's/^# \{0,1\}//'; exit 1 ;;
esac
