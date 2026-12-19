#!/bin/sh
# ═══════════════════════════════════════════════════════════════════════════
# Archcraft ELITE · dump-v169.5-completo.sh — A PERÍCIA DA DOSE + A MEDIDA
# ═══════════════════════════════════════════════════════════════════════════
# Rode no rig depois de atualizar para a elite-system 1.0-169.5 (compatível
# com a 1.0-169):
#   sh dump-v169.5-completo.sh > dump-v169.5-$(date +%Y%m%d-%H%M%S).txt 2>&1
# A novidade da 1.0-169.5 é a MEDIÇÃO REAL DE IDLE (30s parado): wakeups
# (delta de voluntary/nonvoluntary ctxt switches), %CPU, RSS e linhas/min
# do journal — a prova objetiva de que o tick do gamemode (~1.800/h) e a
# residência da vigília (120/h por lock) MORRERAM.
# ═══════════════════════════════════════════════════════════════════════════
set -u

sec() { printf '\n────────────────────────────────────────\n%s\n────────────────────────────────────────\n' "$1"; }
run() { printf '\n$ %s\n' "$*"; "$@" 2>&1 || printf '(rc=%s)\n' "$?"; }

# a fotografia dos processos da casa (comun: nome-iké substring)
fotografa() { # $1 = rótulo
    ps -eo pid,comm,%cpu,rss,nlwp,cputimes --no-headers 2>/dev/null \
        | grep -E 'elite-|craft-|labwc|swayosd|blueman|hyprlock' \
        | grep -v grep
}

ctxt_de() { # $1 = pid → soma voluntary+nonvoluntary (0 se ausente)
    awk '/ctxt_switches/ {s+=$2} END {print s+0}' "/proc/$1/status" 2>/dev/null || echo 0
}

sec "0. IDENTIDADE E CANAL (v169.5)"
printf 'data:      %s\n' "$(date '+%F %T %Z')"
printf 'host:      %s\n' "$(uname -n)"
printf 'elite:     %s\n' "$(pacman -Q elite-system 2>/dev/null || echo AUSENTE)"
printf 'labwc:     %s\n' "$(labwc --version 2>/dev/null | head -1 || echo ausente)"
printf 'kernel:    %s\n' "$(uname -r)"
printf 'canal:     %s\n' "$(grep -A2 '^\[elite-local\]' /etc/pacman.conf 2>/dev/null | grep Server | head -1 | sed 's/^ *//')"
printf 'multilib:  %s\n' "$(grep -c '^\[multilib\]' /etc/pacman.conf 2>/dev/null || echo 0) repo(s)"
run pacman -Q gamemode lib32-gamemode mangohud lib32-mangohud 2>/dev/null
run vercmp 1.0-169 1.0-169.5 2>/dev/null
run vercmp 1.0-169.5 1.0-170 2>/dev/null

sec "1. A DOSE VESTIU (o carimbo de contexto — a versão no papel)"
run grep -h "v169" /var/log/elite-post-upgrade.log 2>/dev/null
run tail -n 50 /var/log/elite-post-upgrade.log

sec "2. MEDIÇÃO REAL DE IDLE — 30s PARADO (a prova do tick morto)"
printf '%s\n' "Deixe a máquina QUIETA por 30 segundos (nenhum mouse/teclado)…"
FOTO1="$(mktemp 2>/dev/null || echo /tmp/.dump-foto1)"
fotografa > "$FOTO1" 2>/dev/null
# os pids da casa + os ctxt switches iniciais
PIDS="$(awk '{print $1}' "$FOTO1" 2>/dev/null | tr '\n' ' ')"
CTX1=""
for p in $PIDS; do CTX1="$CTX1 $p:$(ctxt_de "$p")"; done
J1="$(journalctl -b --no-pager 2>/dev/null | wc -l || echo 0)"
sleep 30
FOTO2="$(mktemp 2>/dev/null || echo /tmp/.dump-foto2)"
fotografa > "$FOTO2" 2>/dev/null
J2="$(journalctl -b --no-pager 2>/dev/null | wc -l || echo 0)"
printf '%s\n' "── processo                 pid   %cpu   rss(KiB)  Δctxt(30s)"
for p in $PIDS; do
    c2="$(ctxt_de "$p")"
    c1="$(printf '%s' "$CTX1" | tr ' ' '\n' | grep "^$p:" | cut -d: -f2)"
    linha="$(grep "^ *$p " "$FOTO2" 2>/dev/null | head -1)"
    [ -n "$linha" ] && printf '%s  Δctxt=%s\n' "$linha" "$((c2 - ${c1:-c2}))"
done
printf 'journal: +%s linhas em 30s (%s linhas/min)\n' "$((J2 - J1))" "$(( (J2 - J1) * 2 ))"
printf '%s\n' "── LEITURA: Δctxt ≈ 0–3 por processo = o tick morreu (o daemon dorme no evento)."
rm -f "$FOTO1" "$FOTO2" 2>/dev/null || true

sec "3. O JOURNAL PERSISTENTE (a cura v169 segue de pé)"
run ls -la /etc/systemd/journald.conf.d/
printf '%s\n' "boot anterior (esperado: COM conteúdo):"
run journalctl -b -1 -n 5 --no-pager
printf '%s\n' "journal do usuário (esperado: COM conteúdo):"
run journalctl --user -b -n 5 --no-pager
printf '%s\n' "linhas/min por unidade (top 15 do boot):"
journalctl -b --no-pager -o json 2>/dev/null \
    | sed -n 's/.*"_SYSTEMD_UNIT":"\([^"]*\)".*/\1/p' \
    | sort | uniq -c | sort -rn | head -15 || true

sec "4. OS INIBIDORES E OS PAIS DA VIGÍLIA"
run systemd-inhibit --list
run craft-game status
run cat "$HOME/.cache/elite/idle.log" 2>/dev/null
run cat "$HOME/.cache/elite/lock.log" 2>/dev/null
printf '%s\n' "── a vigília NÃO mora mais com o daemon vivo (a linha v169.5 no idle.log)"
run grep -h "v169.5" "$HOME/.cache/elite/idle.log" 2>/dev/null

sec "5. HARDWARE/DRIVERS — CPU"
run grep -m1 'model name' /proc/cpuinfo
run pacman -Q amd-ucode intel-ucode 2>/dev/null
run cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_driver 2>/dev/null
run cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null
run cat /sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference 2>/dev/null
run cat /sys/devices/system/cpu/intel_pstate/no_turbo 2>/dev/null
run cat /sys/devices/system/cpu/cpufreq/boost 2>/dev/null
run systemctl is-enabled thermald.service 2>/dev/null

sec "6. HARDWARE/DRIVERS — GPU / VULKAN / VA-API / DISPLAY"
run lspci -nn -d '10de:' -d '1002:' -d '8086:' 2>/dev/null
run ls /sys/class/drm/card*/device/vendor 2>/dev/null
run vulkaninfo --summary 2>/dev/null | grep -E 'deviceName|driverName' | head -6
run pacman -Q mesa vulkan-radeon vulkan-intel nvidia-utils nvidia-open-dkms nvidia-dkms intel-media-driver 2>/dev/null
run ls /sys/module/nvidia_drm 2>/dev/null
run cat /sys/module/nvidia_drm/parameters/modeset 2>/dev/null
run wlr-randr 2>/dev/null
run cat "$HOME/.config/elite/displays.conf" 2>/dev/null

sec "7. MEMÓRIA / ARMAZENAMENTO / SCHEDULER"
run zramctl 2>/dev/null
run cat /etc/systemd/zram-generator.conf 2>/dev/null
run sysctl vm.swappiness vm.page-cluster vm.watermark_scale_factor 2>/dev/null
run cat /sys/block/*/queue/scheduler 2>/dev/null
for b in /sys/block/nvme* /sys/block/sd*; do
    [ -e "$b" ] || continue
    printf '%s: rota=%s sched=%s\n' "${b##*/}" "$(cat "$b/queue/rotational" 2>/dev/null)" "$(cat "$b/queue/scheduler" 2>/dev/null)"
done
run systemctl is-enabled fstrim.timer 2>/dev/null
run systemctl is-enabled systemd-oomd.service earlyoom.service 2>/dev/null
run ls -la /dev/ntsync 2>/dev/null
run cat /proc/sys/kernel/unprivileged_userns_clone 2>/dev/null

sec "8. FIRMWARE / ÁUDIO / BLUETOOTH"
run pacman -Q linux-firmware sof-firmware pipewire wireplumber bluez 2>/dev/null
run bluetoothctl show 2>/dev/null
run getfacl -p /dev/input/js* /dev/hidraw* 2>/dev/null | grep -B1 'user:' | head -10
run journalctl -b -g 'Invalid key|Could not chase' --no-pager 2>/dev/null | tail -3

sec "9. A SAÚDE DA SESSÃO"
run systemctl --failed --no-pager
run systemctl --user --failed --no-pager
run systemctl --user list-units --type=service --state=running --no-pager 2>/dev/null | head -20
run journalctl -b -p err --no-pager 2>/dev/null | tail -n 15

sec "10. OS PAIS DA CASA (diffs sem corte — skel vs home)"
run diff /etc/skel/.config/labwc/autostart "$HOME/.config/labwc/autostart" 2>/dev/null
run diff /etc/skel/.config/labwc/environment "$HOME/.config/labwc/environment" 2>/dev/null
run diff /etc/skel/.config/labwc/rc.xml "$HOME/.config/labwc/rc.xml" 2>/dev/null
run diff /etc/skel/.config/labwc/menu.xml "$HOME/.config/labwc/menu.xml" 2>/dev/null

printf '\n== fim do dump v169.5 ==\n'
