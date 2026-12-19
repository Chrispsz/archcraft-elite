#!/bin/sh
# ═══════════════════════════════════════════════════════════════════════════
# Archcraft ELITE · dump-v169-completo.sh — A PERÍCIA DA DOSE 1.0-169
# ═══════════════════════════════════════════════════════════════════════════
# Rode no rig depois de atualizar para a elite-system 1.0-169:
#   sh dump-v169-completo.sh > dump-v169-$(date +%Y%m%d-%H%M%S).txt 2>&1
# As curas da v169 (dump_consolidado_elite_system_1_0_168.txt lido de
# ponta a ponta) e o que ESTA coleta prova:
#   · o MODO CONSOLE morreu inteiro (bigpicture/gamepad-trigger/rc/menu);
#   · o journal PERSISTENTE voltou (volatile-storage.conf colhido, o
#     journalctl -b -1 e o --user contam a história);
#   · o org.freedesktop.ScreenSaver TEM dono (o Inhibit do navegador e
#     da Steam chega ao daemon — o lock nunca mais cai na cara do dono);
#   · a VIGÍLIA é observadora (as linhas MOTOR: no idle.log nomeiam o
#     sono do daemon; nenhuma dupla suspensão, nenhum contador fantasma);
#   · o drift do skel sarou (environment com as 10 variáveis, autostart
#     com os 3 blocos, gsettings com a negação oficial do blueman);
#   · a dock × mesas pela régua da mesa viva (presença + tag + minimizada).
# As curas da v168 seguem confirmadas (fuzzel, udev, BT autosuspend,
# ACLs, Hydra, hyprlock, monitor).
# ═══════════════════════════════════════════════════════════════════════════
set -u

sec() { printf '\n────────────────────────────────────────\n%s\n────────────────────────────────────────\n' "$1"; }
run() { printf '\n$ %s\n' "$*"; "$@" 2>&1 || printf '(rc=%s)\n' "$?"; }

sec "0. IDENTIDADE (v169 — hostname sem o pacote hostname: uname -n)"
printf 'data:      %s\n' "$(date '+%F %T %Z')"
printf 'host:      %s\n' "$(uname -n)"
printf 'elite:     %s\n' "$(pacman -Q elite-system 2>/dev/null || echo AUSENTE)"
run uname -r
run uptime

sec "1. A DOSE VESTIU (o carimbo de contexto E111 — a versão no papel)"
run grep -h "v169 contexto" /var/log/elite-post-upgrade.log 2>/dev/null
run tail -n 60 /var/log/elite-post-upgrade.log

sec "2. O MODO CONSOLE MORREU INTEIRO (v169)"
printf '%s\n' "bins (esperado: NENHUM):"
run ls -la /usr/local/bin/elite-bigpicture /usr/local/bin/elite-gamepad-trigger
printf '%s\n' "processo vivo (esperado: NENHUM):"
run pgrep -ax elite-gamepad-trigger
printf '%s\n' "mestres e fosséis (esperado: NENHUM):"
run ls -la /usr/local/share/elite/bigpicture /usr/local/share/applications/elite-bigpicture.desktop
printf '%s\n' "homes (esperado: NENHUM bigpicture):"
run grep -rn "bigpicture" "$HOME/.config/labwc/rc.xml" "$HOME/.config/labwc/menu.xml" 2>/dev/null
run ls -la "$HOME/.config/elite/bigpicture.conf" "$HOME/.local/state/elite/bigpicture.log" 2>/dev/null
printf '%s\n' "rc.xml: a tecla W-g LIVRE e a windowRule do gamescope AUSENTE:"
run grep -n 'W-g\|identifier="gamescope"' "$HOME/.config/labwc/rc.xml"

sec "3. O JOURNAL PERSISTENTE DE VOLTA (v169)"
run ls -la /etc/systemd/journald.conf.d/
run grep -v '^#' /etc/systemd/journald.conf.d/99-elite-cap.conf 2>/dev/null
printf '%s\n' "boot anterior (esperado: COM conteúdo):"
run journalctl -b -1 -n 5 --no-pager
printf '%s\n' "journal do usuário (esperado: COM conteúdo):"
run journalctl --user -b -n 5 --no-pager

sec "4. O SCREENSAVER TEM DONO (v169 — o Inhibit chega ao daemon)"
run busctl --user list | grep -i screensaver
run gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.GetNameOwner org.freedesktop.ScreenSaver
printf '%s\n' "inibidores vivos (o jogo/mídia/ScreenSaver seguram a vigília):"
run busctl call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager ListInhibitors
printf '%s\n' "cookies do screensaver no bars.log:"
run grep -i "screensaver" "$HOME/.cache/elite/bars.log" 2>/dev/null | tail -n 10

sec "5. A VIGÍLIA DE UM MOTOR SÓ (v169 — idle.log + lock.log COMPLETOS)"
run cat "$HOME/.cache/elite/idle.log" 2>/dev/null
run cat "$HOME/.cache/elite/lock.log" 2>/dev/null

sec "6. O MODO DE JOGO (o perfil ÚNICO — a linha solta de era morre)"
run craft-game status
run ls -la /run/elite/game-state.json 2>/dev/null

sec "7. O DRIFT DO SKEL SAROU (environment + autostart + gsettings)"
printf '%s\n' "DIFF COMPLETO environment (sem cortes):"
run diff /etc/skel/.config/labwc/environment "$HOME/.config/labwc/environment"
printf '%s\n' "DIFF COMPLETO autostart (sem cortes):"
run diff /etc/skel/.config/labwc/autostart "$HOME/.config/labwc/autostart"
printf '%s\n' "as 10 variáveis no papel do dono:"
run grep -E '^(GTK_CSD|GDK_BACKEND|QT_QPA_PLATFORM|QT_QPA_PLATFORMTHEME|QT_WAYLAND_DISABLE_WINDOWDECORATION|MOZ_ENABLE_WAYLAND|ELECTRON_OZONE_PLATFORM_HINT|PROTON_ENABLE_WAYLAND|PROTON_USE_NTSYNC|SDL_VIDEODRIVER)=' "$HOME/.config/labwc/environment"
printf '%s\n' "o gsettings do blueman (esperado: a lista com '!GameControllerWakelock'):"
run gsettings get org.blueman.general plugin-list

sec "8. O MENU DA ENERGIA (v169 — tempos independentes)"
run cat "$HOME/.config/elite/idle.conf" 2>/dev/null
run craft-idle status

sec "9. A DOCK × MESAS (a régua da mesa viva)"
run grep -n "mesa\|desk" "$HOME/.cache/elite/bars.log" 2>/dev/null | tail -n 15

sec "10. AS CURAS DA v168 SEGUEM DE PÉ (regressão zero)"
run pacman -Q fuzzel resvg 2>/dev/null
run ls -la "$HOME/.cache/elite/fuzzel-flags" 2>/dev/null
printf '%s\n' "udev sem 'Invalid key'/'Could not chase' no boot atual:"
run journalctl -b -g 'Invalid key|Could not chase' --no-pager | tail -n 5
printf '%s\n' "autosuspend do Bluetooth Intel (esperado: on / -1 / N):"
run cat /sys/bus/usb/devices/*/power/control 2>/dev/null | sort | uniq -c
run cat /sys/module/btusb/parameters/enable_autosuspend 2>/dev/null
printf '%s\n' "Bluetooth do controle (esperado: DiscoverableTimeout 0x000000b4 — 180s):"
run bluetoothctl show 2>/dev/null
run bluetoothctl info 2>/dev/null | grep -E 'Paired|Bonded|Trusted'
printf '%s\n' "ACLs uaccess (js/event/hidraw do controle):"
run getfacl -p /dev/input/js* /dev/input/event* /dev/hidraw* 2>/dev/null | grep -B1 'user:'
printf '%s\n' "Hydra Plus (esperado: só a versão em uso):"
run ls -d /tmp/.mount_hydra* 2>/dev/null
printf '%s\n' "hyprlock 0.9.8 (hide_cursor no general):"
run grep -n "hide_cursor" "$HOME/.config/hypr/hyprlock.conf" 2>/dev/null
printf '%s\n' "monitor alinhado ao displays.conf:"
run grep -A3 "HDMI-A-1" "$HOME/.config/elite/displays.conf" 2>/dev/null

sec "11. LIB32 DO GAMING (o par entra sozinho quando o multilib + Steam vivem)"
run grep -n "^\[multilib\]" /etc/pacman.conf
run pacman -Q gamemode lib32-gamemode mangohud lib32-mangohud 2>/dev/null
run grep -h "lib32" /var/log/elite-update.log 2>/dev/null | tail -n 6

sec "12. A SAÚDE DA SESSÃO"
run systemctl --user --failed --no-pager
run journalctl -b -p err --no-pager | tail -n 20
run systemctl --user status elite-session.target --no-pager 2>/dev/null | head -n 12

sec "13. O PAPEL DA DOSE"
run grep -h "v169" /var/log/elite-post-upgrade.log 2>/dev/null
printf '\n== fim do dump v169 ==\n'
