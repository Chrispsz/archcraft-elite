#!/usr/bin/env bash
# ═══════════════════════════════════════════════════════════════════════════
# scripts/elite-mega-dump.sh — O RELATÓRIO ÚNICO DA CASA (Lote 4 da auditoria)
# ═══════════════════════════════════════════════════════════════════════════
# Depois de uma atualização ou no encerramento de sessão, coleta UM relatório
# estruturado e READ-ONLY (zero escrita no sistema, zero Python, sem exigir
# sudo). Cada seção vira evidência para a fila de verificação:
#
#   1. Identidade e delta (versão/pkgrel, kernel, mesa/vulkan/labwc/wlroots,
#      atualizações recentes do pacman.log, diferença vs o esperado)
#   2. Saúde da sessão/boot (units falhas sistema/usuário, trio, rede,
#      systemd-analyze)
#   3. Display e gráficos (modos/refresh atuais+disponíveis, adaptiveSync,
#      estado/lock do craft-display, erros/reset do amdgpu no dmesg)
#   4. Logs e crashes separados do ruído (coredumpctl, journal err, dmesg
#      filtrado, contador separado de ruído Waydroid)
#   5. Hardware e memória (free, swapon/zram, sensors, uptime, PSI memória)
#   6. Checagens seguras pós-atualização (bloco separado, não destrutivo)
#
# Uso: scripts/elite-mega-dump.sh [--help]
# Saída: relatório único na stdout (possa redirecionar para arquivo).
# ═══════════════════════════════════════════════════════════════════════════
set -uo pipefail

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ]; then
    sed -n '2,25p' "$0" | sed 's/^# \{0,1\}//'
    exit 0
fi

LC_ALL=C

sec() { printf '\n=== %s ===\n' "$1"; }
sub() { printf '\n  -- %s\n' "$1"; }
have() { command -v "$1" >/dev/null 2>&1; }
nota() { printf '  (indisponível: %s)\n' "$1"; }

ro() { # ro <segundos> <comando...> — executa leitura com teto de tempo
    local limite="$1"
    shift
    if have timeout; then
        timeout "$limite" "$@" 2>&1 || true
    else
        "$@" 2>&1 || true
    fi
}

printf '=== ELITE MEGA DUMP · relatório único (read-only, zero Python) ===\n'
printf 'gerado_em: %s\n' "$(date -Is 2>/dev/null || date)"
printf 'kernel: %s (%s)\n' "$(uname -r 2>/dev/null || echo '?')" "$(uname -m 2>/dev/null || echo '?')"
printf 'host: %s\n' "$(uname -n 2>/dev/null || echo '?')"

# ══════════════════════════════════════════════════════════════════════════
# 1. IDENTIDADE E DELTA
# ══════════════════════════════════════════════════════════════════════════
sec "1. IDENTIDADE E DELTA"

sub "versões instaladas"
if have pacman; then
    for pkg in elite-system mesa vulkan-radeon labwc wlroots; do
        linha="$(pacman -Q "$pkg" 2>/dev/null || true)"
        if [ -n "$linha" ]; then
            printf '  %s\n' "$linha"
        else
            printf '  %s: ausente (pacman -Q não achou)\n' "$pkg"
        fi
    done
else
    nota "pacman"
fi
printf '  kernel: %s\n' "$(uname -r 2>/dev/null || echo '?')"

sub "atualizações recentes (pacman.log)"
if [ -r /var/log/pacman.log ]; then
    grep -E '\[ALPM\] (upgraded|installed|removed) ' /var/log/pacman.log 2>/dev/null | tail -n 30 || true
else
    nota "/var/log/pacman.log ilegível"
fi

sub "diferença de pacote/config vs esperado"
if have pacman; then
    printf '  pendente (pacman -Qu elite-system):\n'
    pacman -Qu elite-system 2>/dev/null | sed 's/^/    /' || printf '    (nenhuma atualização pendente ou sem repo)\n'
    printf '  integridade dos arquivos do pacote (pacman -Qkk elite-system):\n'
    ro 30 pacman -Qkk elite-system | tail -n 40 | sed 's/^/    /'
else
    nota "pacman -Qkk"
fi

sub "comandos da casa esperados"
for cmd in elite-daemon craft-bar-rs craft-dock-rs craft-update craft-clean \
           craft-help craft-dump craft-audit craft-osd craft-portal-chooser \
           craft-display craft-logout craft-idle craft-game; do
    if have "$cmd"; then
        printf '  ok: %s -> %s\n' "$cmd" "$(command -v "$cmd")"
    else
        printf '  FALTA: %s\n' "$cmd"
    fi
done

sub "configs/units da casa esperados"
for f in /usr/local/share/elite/labwc/autostart \
         /etc/xdg/labwc/autostart \
         /etc/skel/.config/elite/bar.css \
         /usr/local/share/elite/skins/bar.css \
         /etc/polkit-1/rules.d/49-elite.rules \
         /etc/udev/rules.d/60-ntsync.rules \
         /etc/systemd/network/10-wired.network \
         /etc/systemd/network/10-wireless.network \
         /etc/systemd/system/elite-firstboot.service \
         /etc/systemd/system/elite-sweep.service; do
    if [ -e "$f" ]; then
        printf '  ok: %s\n' "$f"
    else
        printf '  FALTA: %s\n' "$f"
    fi
done

# ══════════════════════════════════════════════════════════════════════════
# 2. SAÚDE DA SESSÃO E DO BOOT
# ══════════════════════════════════════════════════════════════════════════
sec "2. SAÚDE DA SESSÃO E DO BOOT"

if have systemctl; then
    sub "units systemd falhas (sistema)"
    ro 10 systemctl --failed --no-legend --plain
    sub "units systemd falhas (usuário)"
    uid_now="$(id -u 2>/dev/null || echo 0)"
    if [ -z "${XDG_RUNTIME_DIR:-}" ] && [ -d "/run/user/$uid_now" ]; then
        export XDG_RUNTIME_DIR="/run/user/$uid_now"
    fi
    if [ -n "${XDG_RUNTIME_DIR:-}" ] && [ -d "${XDG_RUNTIME_DIR}" ]; then
        ro 10 systemctl --user --failed --no-legend --plain
    else
        nota "runtime do usuário ausente (sessão systemd --user não está de pé)"
    fi
else
    nota "systemctl"
fi

sub "trio da sessão"
for proc in craft-bar-rs craft-dock-rs elite-daemon; do
    if have pgrep; then
        pids="$(pgrep -x "$proc" 2>/dev/null | tr '\n' ' ' || true)"
        printf '  %s: %s\n' "$proc" "${pids:-ausente}"
    else
        nota "pgrep"
    fi
done
if have systemctl && [ -n "${XDG_RUNTIME_DIR:-}" ] && [ -d "${XDG_RUNTIME_DIR}" ]; then
    printf '  units --user: '
    for unit in craft-bar-rs craft-dock-rs elite-daemon; do
        st="$(systemctl --user is-active "$unit" 2>/dev/null || true)"
        printf '%s=%s ' "$unit" "${st:-desconhecido}"
    done
    printf '\n'
fi

sub "rede (networkd / iwd / resolved)"
if have systemctl; then
    for unit in systemd-networkd iwd systemd-resolved; do
        st="$(systemctl is-active "$unit" 2>/dev/null || true)"
        printf '  %s: %s\n' "$unit" "${st:-desconhecido}"
    done
else
    nota "systemctl"
fi

sub "systemd-analyze"
if have systemd-analyze; then
    ro 15 systemd-analyze time || true
    printf '  blame (top 15):\n'
    { ro 15 systemd-analyze blame | head -n 15; } 2>/dev/null | sed 's/^/    /'
else
    nota "systemd-analyze"
fi

# ══════════════════════════════════════════════════════════════════════════
# 3. DISPLAY E GRÁFICOS
# ══════════════════════════════════════════════════════════════════════════
sec "3. DISPLAY E GRÁFICOS"

sub "wlr-randr (modos/refresh atuais e disponíveis + adaptive sync)"
if have wlr-randr; then
    ro 10 wlr-randr || true
else
    nota "wlr-randr (fora de sessão Wayland ou ausente)"
fi

sub "adaptiveSync / allowTearing no rc.xml"
_rc_labwc="${XDG_CONFIG_HOME:-$HOME/.config}/labwc/rc.xml"
if [ -r "$_rc_labwc" ]; then
    grep -nE '<(adaptiveSync|allowTearing)>' "$_rc_labwc" 2>/dev/null || printf '  (chaves ausentes em %s)\n' "$_rc_labwc"
else
    printf '  (rc.xml não legível em %s)\n' "$_rc_labwc"
fi

sub "craft-display (estado salvo vs atual + stamp)"
if have craft-display; then
    ro 15 craft-display status || true
else
    nota "craft-display"
fi

_uid="$(id -u 2>/dev/null || echo 0)"
_run_e="${XDG_RUNTIME_DIR:-/run/user/$_uid}/elite"
sub "craft-display: runtime/lockfiles (${_run_e})"
if [ -d "$_run_e" ]; then
    for _f in "$_run_e"/display-*; do
        [ -e "$_f" ] || continue
        case "${_f##*/}" in
            display-apply.lock|display-applied|display-diverge|display-resume-ticks|display-recover|display-sick)
                ls -la "$_f" 2>/dev/null || true
                ;;
        esac
    done
    for arq in display-applied display-diverge display-resume-ticks; do
        if [ -r "$_run_e/$arq" ]; then
            printf '  %s: %s\n' "$arq" "$(cat "$_run_e/$arq" 2>/dev/null | head -n 3 | tr '\n' ' ')"
        fi
    done
else
    printf '  (%s não existe)\n' "$_run_e"
fi
_d_log="${XDG_CACHE_HOME:-$HOME/.cache}/elite/display.log"
if [ -r "$_d_log" ]; then
    sub "craft-display: últimas linhas do display.log"
    tail -n 20 "$_d_log" 2>/dev/null || true
else
    printf '  (display.log ausente em %s)\n' "$_d_log"
fi

sub "amdgpu: resets/erros no dmesg"
if have dmesg; then
    dmesg 2>/dev/null | grep -iE 'amdgpu.*(error|fail|reset)|ring.*timeout|gpu reset' | tail -n 40 || true
else
    nota "dmesg"
fi

# ══════════════════════════════════════════════════════════════════════════
# 4. LOGS E CRASHES (SEPARADOS DO RUÍDO)
# ══════════════════════════════════════════════════════════════════════════
sec "4. LOGS E CRASHES"

sub "coredumpctl: resumo (contagem/últimos) + stack recente"
if have coredumpctl; then
    _cd_n="$(ro 20 coredumpctl list --no-pager 2>/dev/null | wc -l | tr -d ' ' || true)"
    printf '  entradas no coredumpctl list: %s\n' "${_cd_n:-?}"
    printf '  últimas entradas:\n'
    ro 20 coredumpctl list --no-pager | tail -n 15 | sed 's/^/    /'
    printf '  stack recente (último dump, top 60 linhas):\n'
    ro 20 coredumpctl info --no-pager -1 | head -n 60 | sed 's/^/    /'
else
    nota "coredumpctl"
fi

sub "journalctl -b -p err..emerg (últimos 120)"
if have journalctl; then
    ro 25 journalctl -b -p err..emerg --no-pager -n 120 || true
else
    nota "journalctl"
fi

sub "dmesg filtrado (segfault/sigsegv/oom/mce/whea/ring timeout/gpu reset/call trace)"
if have dmesg; then
    if dmesg >/dev/null 2>&1; then
        dmesg 2>/dev/null | grep -iE 'segfault|sigsegv|oom|mce|whea|ring.*timeout|gpu reset|call trace' | tail -n 80 || true
    else
        nota "dmesg sem permissão de leitura (rode no grupo adm/journal ou com privilégio pontual)"
    fi
else
    nota "dmesg"
fi

sub "contador separado de ruído Waydroid"
_wd_j=0
_wd_d=0
if have journalctl; then
    _wd_j="$(ro 25 journalctl -b --no-pager 2>/dev/null | grep -ic 'waydroid' || true)"
fi
if have dmesg; then
    _wd_d="$(dmesg 2>/dev/null | grep -ic 'waydroid' || true)"
fi
printf '  journalctl -b (linhas com waydroid): %s\n' "${_wd_j:-0}"
printf '  dmesg (linhas com waydroid): %s\n' "${_wd_d:-0}"

# ══════════════════════════════════════════════════════════════════════════
# 5. HARDWARE E MEMÓRIA
# ══════════════════════════════════════════════════════════════════════════
sec "5. HARDWARE E MEMÓRIA"

sub "memória (free -h)"
if have free; then
    free -h || true
else
    nota "free"
fi

sub "swap e zram (swapon --show + zramctl/sysfs)"
if have swapon; then
    swapon --show || true
else
    nota "swapon"
fi
if have zramctl; then
    zramctl 2>/dev/null || true
else
    for node in /sys/block/zram*/disksize; do
        [ -r "$node" ] || continue
        dev="${node%/disksize}"
        printf '  %s: disksize=%s comp=%s\n' "${dev##*/}" \
            "$(cat "$node" 2>/dev/null || echo '?')" \
            "$(cat "$dev/comp_algorithm" 2>/dev/null | head -n 1 || echo '?')"
    done
fi

sub "sensores (sensors)"
if have sensors; then
    ro 10 sensors || true
else
    nota "sensors (lm_sensors ausente)"
fi

sub "uptime e carga"
printf '  uptime: %s\n' "$(uptime 2>/dev/null || echo '?')"
if [ -r /proc/loadavg ]; then
    printf '  loadavg: %s\n' "$(cat /proc/loadavg 2>/dev/null || echo '?')"
fi

sub "PSI memória (/proc/pressure/memory)"
if [ -r /proc/pressure/memory ]; then
    cat /proc/pressure/memory 2>/dev/null || true
else
    nota "/proc/pressure/memory (kernel sem PSI ou ilegível)"
fi

# ══════════════════════════════════════════════════════════════════════════
# 6. CHECAGENS SEGURAS PÓS-ATUALIZAÇÃO (BLOCO SEPARADO, NÃO DESTRUTIVO)
# ══════════════════════════════════════════════════════════════════════════
sec "6. CHECAGENS SEGURAS PÓS-ATUALIZAÇÃO (READ-ONLY)"

sub "estado geral do systemd"
if have systemctl; then
    printf '  is-system-running: %s\n' "$(systemctl is-system-running 2>/dev/null || true)"
else
    nota "systemctl"
fi

sub "cmdline do boot atual"
if [ -r /proc/cmdline ]; then
    cat /proc/cmdline 2>/dev/null || true
else
    nota "/proc/cmdline"
fi

sub "montagens da raiz/boot/home (findmnt)"
if have findmnt; then
    ro 10 findmnt -no TARGET,SOURCE,FSTYPE,OPTIONS / /boot /home | sed 's/^/  /'
else
    nota "findmnt"
fi

sub "espaço em disco (df -h)"
if have df; then
    df -h / /boot /home 2>/dev/null || true
else
    nota "df"
fi

sub "consistência do banco do pacman (pacman -Dk)"
if have pacman; then
    ro 20 pacman -Dk | tail -n 20 | sed 's/^/  /'
else
    nota "pacman -Dk"
fi

sub "módulos do kernel relevantes"
if [ -r /proc/modules ]; then
    grep -E '^(amdgpu|btrfs|zram|ntsync|iwlwifi|ath|r8169|inotify)' /proc/modules 2>/dev/null \
        | awk '{ print "  " $1 " (" $3 " bytes)" }' || printf '  (nenhum dos módulos esperados carregado)\n'
else
    nota "/proc/modules"
fi

sub "sinais de reboot pendente"
printf '  /run/reboot-required: %s\n' "$([ -e /run/reboot-required ] && echo presente || echo ausente)"
_kmod="/usr/lib/modules/$(uname -r 2>/dev/null || echo '?')"
printf '  módulos do kernel em execução (%s): %s\n' "$_kmod" "$([ -d "$_kmod" ] && echo presente || echo ausente)"
if [ -d /boot ]; then
    printf '  kernels em /boot:\n'
    ls -1 /boot/vmlinuz-* 2>/dev/null | sed 's/^/    /' || printf '    (nenhum vmlinuz-* visível)\n'
else
    printf '  (/boot ausente ou ilegível)\n'
fi

printf '\n=== fim do relatório (read-only) ===\n'
