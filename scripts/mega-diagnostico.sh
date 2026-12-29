#!/bin/sh
# ═══════════════════════════════════════════════════════════════════════════
# Archcraft ELITE · mega-diagnostico.sh — O COLETOR UNIVERSAL DA CASA
# ═══════════════════════════════════════════════════════════════════════════
# A perícia de rodada em UM passe, para QUALQUER rig (zero acoplamento a
# monitor, GPU, fone ou paths locais — tudo lê do sistema vivo e degrada
# em silêncio quando a peça não existe). Roda no rig depois de atualizar:
#
#   sh scripts/mega-diagnostico.sh > mega-diagnostico-$(date +%Y%m%d-%H%M%S).txt 2>&1
#
# A LIÇÃO DA AUDITORIA-178: o coletor de era chamava o printf de
# cabeçalho com a string de traços DIRETO no lugar do formato — o printf
# do bash lia os traços iniciais como OPÇÃO inválida e CADA cabeçalho de
# seção virava duas linhas de ruído (21× no dump 178). A gramática da
# casa é UMA: `printf '%s\n' "..."` — o formato SEMPRE explícito, o
# texto SEMPRE argumento (o contrato provado pela porteira: o printf de
# era com traços NÃO EXISTE mais neste arquivo).
#
# As seções VIVAS (lançar app, mexer no volume, alternar o DND, abrir
# overlays) são OPT-IN e restauram o estado ao fim:
#   MEGA_VIVO=1 sh scripts/mega-diagnostico.sh > mega-....txt 2>&1
# Sem MEGA_VIVO o coletor é 100% passivo (só leituras — seguro em
# qualquer sessão, inclusive com apps abertos).
# ═══════════════════════════════════════════════════════════════════════════
set -u

# ── a gramática da casa (o printf SEMPRE com formato explícito) ───────────
sec() { printf '\n=== %s ===\n' "$1"; }
cab() { printf '\n-- %s\n' "$1"; }
run() { printf '\n$ %s\n' "$*"; "$@" 2>&1 || printf '(rc=%s)\n' "$?"; }
tem() { command -v "$1" >/dev/null 2>&1; }

VIVO="${MEGA_VIVO:-0}"
OUT="${MEGA_OUT:-prints-mega-$(date +%Y%m%d-%H%M%S)}"
PRINT_N=0

# o print da casa: grim se existir; senão PULA honesto (o coletor não
# inventa ferramenta que o rig não tem)
printa() { # printa <nome>
    PRINT_N=$((PRINT_N + 1))
    if tem grim && [ -n "${WAYLAND_DISPLAY:-}" ]; then
        if mkdir -p "$OUT" 2>/dev/null && grim "$OUT/$(printf '%02d' "$PRINT_N")-$1.png" 2>/dev/null; then
            printf '  [OK] print salvo: %s/%s-%s.png\n' "$OUT" "$(printf '%02d' "$PRINT_N")" "$1"
        else
            printf '  [PULO] print %s (diretório não gravável)\n' "$1"
        fi
    else
        printf '  [PULO] print %s (sem grim ou sem Wayland)\n' "$1"
    fi
}

# o caminho do pacote e da home (lidos do vivo — nunca hardcode de rig)
PKG_LABWC="/usr/local/share/elite/labwc"
PKG_SWAYNC="/usr/local/share/elite/swaync"
PKG_HYPRLOCK="/usr/local/share/elite/hyprlock/hyprlock.conf"
HOME_LABWC="${XDG_CONFIG_HOME:-$HOME/.config}/labwc"
HOME_SWAYNC="${XDG_CONFIG_HOME:-$HOME/.config}/swaync"
HOME_HYPRLOCK="${XDG_CONFIG_HOME:-$HOME/.config}/hypr/hyprlock.conf"
HOME_ELITE="${XDG_CONFIG_HOME:-$HOME/.config}/elite"

# ═══ 0. IDENTIDADE ═════════════════════════════════════════════════════════
sec "0. IDENTIDADE"
printf 'data:        %s\n' "$(date '+%F %T %z')"
printf 'host:        %s | kernel: %s\n' "$(uname -n)" "$(uname -r)"
printf 'elite:       %s\n' "$(pacman -Q elite-system 2>/dev/null || echo AUSENTE)"
printf 'locale:      LANG=%s LC_TIME=%s\n' "${LANG:-?}" "${LC_TIME:-${LANG:-?}}"
printf 'sessao:      XDG_RUNTIME_DIR=%s WAYLAND_DISPLAY=%s\n' "${XDG_RUNTIME_DIR:-?}" "${WAYLAND_DISPLAY:-?}"
printf 'vivas:       MEGA_VIVO=%s (0 = coletor passivo)\n' "$VIVO"
printf 'automacao:   ptr=%s kbd=%s | grim=%s\n' \
    "$(tem wlrctl && echo ok || echo none)" \
    "$(tem wtype && echo ok || echo none)" \
    "$(tem grim && echo ok || echo none)"

# ═══ 1. PACOTES-CHAVE + BINÁRIOS DA CASA ═══════════════════════════════════
sec "1. VERSÕES DOS PACOTES-CHAVE + BINÁRIOS DA CASA"
run pacman -Q labwc swaync nwg-drawer hyprlock gamemode pipewire wireplumber \
    pipewire-pulse gtk4 gtk4-layer-shell gtk3 foot firefox \
    xdg-desktop-portal xdg-desktop-portal-wlr xdg-desktop-portal-gtk \
    grim slurp wlrctl wlr-randr libnotify playerctl
cab "os binários da casa (elite-* + craft-*)"
for _b in /usr/local/bin/elite-* /usr/local/bin/craft-*; do
    [ -e "$_b" ] && printf '  %s\n' "${_b##*/}"
done
unset _b

# ═══ 2. SAÚDE GERAL ════════════════════════════════════════════════════════
sec "2. SAÚDE GERAL (SYSTEMD, COREDUMPS, ERROS DO BOOT)"
cab "unidades failed do sistema"
systemctl --failed --no-legend 2>/dev/null || printf '  (systemctl indisponível)\n'
cab "unidades failed do usuário"
systemctl --user --failed --no-legend 2>/dev/null || printf '  (sem bus de usuário)\n'
cab "journal do boot em err"
journalctl -b -p err --no-pager 2>/dev/null | tail -n 40 || printf '  (journal indisponível)\n'
cab "journal do boot em warning"
journalctl -b -p warning --no-pager 2>/dev/null | tail -n 40 || printf '  (journal indisponível)\n'
cab "coredumps (janela de 7 dias)"
if tem coredumpctl; then
    coredumpctl list --since "7 days ago" --no-pager 2>/dev/null | tail -n 15
else
    printf '  (coredumpctl indisponível)\n'
fi

# ═══ 3. SESSÃO, PROCESSOS E TECLADO ════════════════════════════════════════
sec "3. SESSÃO, PROCESSOS E TECLADO (ALT+TAB / OVERLAYS)"
cab "a família nativa viva (comm · rss · cpu)"
ps -eo comm,rss,%cpu,args --no-headers 2>/dev/null \
    | grep -E 'elite-daemon|craft-(dock|bar|portal|osd|dump|idle|display)' \
    | grep -v grep || printf '  (ninguém da casa no ar)\n'
cab "o runtime da sessão (locks, desk, pids)"
ls -la "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/elite/" 2>/dev/null \
    || printf '  (runtime da elite ausente)\n'
printf 'desk atual: %s\n' "$(cat "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/elite/desk" 2>/dev/null || echo '?')"
cab "os binds de janela/overlay do rc.xml do DONO"
if [ -f "$HOME_LABWC/rc.xml" ]; then
    grep -n 'A-Tab\|W-Tab\|W-S-n\|W-A-p\|W-S-p\|W-p\|W-a\|windowSwitcher' \
        "$HOME_LABWC/rc.xml" 2>/dev/null | head -n 20
else
    printf '  (rc.xml ausente)\n'
fi
cab "o game-state da casa (o retrato F29)"
cat /run/elite/game-state.json 2>/dev/null || printf '  (sem retrato — nenhum modo vestiu)\n'

# ═══ 4. A DOCK E O BUS ═════════════════════════════════════════════════════
sec "4. A DOCK E O BUS (PINS · JANELAS · APP NÃO FIXADO)"
cab "os pins do dono"
cat "$HOME_ELITE/dock-pins" 2>/dev/null || printf '  (sem dock-pins — a dock nasce limpa)\n'
cab "o bus da sessão pelo juiz da casa (craft-dump)"
run craft-dump
if [ "$VIVO" = "1" ]; then
    cab "teste ao vivo: um app NÃO fixado nasce e morre"
    _cand=""
    for _a in wdisplays foot mousepad; do
        if tem "$_a" && ! grep -qx "$_a.desktop" "$HOME_ELITE/dock-pins" 2>/dev/null; then
            _cand="$_a"
            break
        fi
    done
    if [ -n "$_cand" ]; then
        printf '  app escolhido: %s\n' "$_cand"
        printa dock-antes
        "$_cand" >/dev/null 2>&1 &
        _pid=$!
        sleep 2
        printa dock-com-nao-fixado
        cab "o bus com o app no ar"
        run craft-dump windows
        if tem wlrctl; then
            wlrctl window close "app_id:$_cand" 2>/dev/null || true
        fi
        kill "$_pid" 2>/dev/null || true
        wait "$_pid" 2>/dev/null || true
        sleep 1
        printa dock-apos-fechar
    else
        printf '  [PULO] nenhum candidato disponível fora dos pins\n'
    fi
else
    printf '  [PULO] teste ao vivo (MEGA_VIVO=1 para vestir)\n'
fi

# ═══ 5. ÁUDIO + OSD ════════════════════════════════════════════════════════
sec "5. ÁUDIO + OSD (o sink ATIVO — cabo, USB ou Bluetooth)"
if tem wpctl; then
    run wpctl get-volume @DEFAULT_AUDIO_SINK@
    cab "os perfis de todos os cards (wireplumber)"
    run wpctl status
else
    printf '  (wpctl indisponível)\n'
fi
if [ "$VIVO" = "1" ] && tem wpctl && tem elite-select; then
    cab "teste ao vivo do OSD (restaura ao fim)"
    _vol_ini="$(wpctl get-volume @DEFAULT_AUDIO_SINK@ 2>/dev/null)"
    printf '  estado inicial: %s\n' "${_vol_ini:-?}"
    elite-select vol lower >/dev/null 2>&1 || true
    sleep 1
    printa osd-lower
    printf '  apos lower: %s\n' "$(wpctl get-volume @DEFAULT_AUDIO_SINK@ 2>/dev/null)"
    elite-select vol mute >/dev/null 2>&1 || true
    sleep 1
    printa osd-mute
    printf '  apos mute: %s\n' "$(wpctl get-volume @DEFAULT_AUDIO_SINK@ 2>/dev/null)"
    elite-select vol raise >/dev/null 2>&1 || true
    # a restauração honesta: o volume e o mudo EXATOS do início
    case "$_vol_ini" in
        *MUTED*) wpctl set-mute @DEFAULT_AUDIO_SINK@ 1 >/dev/null 2>&1 || true ;;
        *) wpctl set-mute @DEFAULT_AUDIO_SINK@ 0 >/dev/null 2>&1 || true ;;
    esac
    _vol_n="$(printf '%s' "$_vol_ini" | sed -n 's/.*Volume: \([0-9.]*\).*/\1/p')"
    [ -n "$_vol_n" ] && wpctl set-volume @DEFAULT_AUDIO_SINK@ "$_vol_n" >/dev/null 2>&1 || true
    printf '  restaurado: %s\n' "$(wpctl get-volume @DEFAULT_AUDIO_SINK@ 2>/dev/null)"
    unset _vol_ini _vol_n
fi

# ═══ 6. SWAYNC + DND ═══════════════════════════════════════════════════════
sec "6. SWAYNC + DND (o painel, a contagem e a lua)"
if tem swaync-client; then
    _dnd_ini="$(swaync-client -D 2>/dev/null || echo '?')"
    printf 'estado inicial: count=%s dnd=%s\n' \
        "$(swaync-client -c 2>/dev/null || echo '?')" "$_dnd_ini"
    if [ "$VIVO" = "1" ]; then
        cab "teste ao vivo (restaura ao fim)"
        swaync-client -dn >/dev/null 2>&1 || true
        sleep 1
        printa barra-dnd-on
        printf '  dnd apos -dn (+1s): %s\n' "$(swaync-client -D 2>/dev/null || echo '?')"
        swaync-client -op >/dev/null 2>&1 || true
        sleep 1
        printa swaync-painel
        timeout 3 swaync-client -cp >/dev/null 2>&1 || true
        case "$_dnd_ini" in
            true) swaync-client -dn >/dev/null 2>&1 || true ;;
            false) swaync-client -df >/dev/null 2>&1 || true ;;
        esac
        printf '  restaurado: count=%s dnd=%s\n' \
            "$(swaync-client -c 2>/dev/null || echo '?')" "$(swaync-client -D 2>/dev/null || echo '?')"
    fi
    unset _dnd_ini
else
    printf '  (swaync-client indisponível)\n'
fi

# ═══ 7. OVERLAYS + O FECHO UNIVERSAL ═══════════════════════════════════════
sec "7. OVERLAYS + O FECHO UNIVERSAL (Projeção · Energia · o verbo overlays)"
if [ "$VIVO" = "1" ]; then
    if tem craft-display-switch; then
        craft-display-switch menu >/dev/null 2>&1 || true
        sleep 1
        printa projecao
    fi
    if tem craft-idle; then
        craft-idle menu >/dev/null 2>&1 || true
        sleep 1
        printa energia
    fi
    cab "o fecho universal desce TUDO (elite-daemon overlays)"
    run elite-daemon overlays
    sleep 1
    printa apos-o-fecho
    cab "nenhum card sobreviveu (o comm de 15)"
    ps -eo comm --no-headers 2>/dev/null | grep -E 'craft-portal|nwg-drawer' | grep -v grep \
        || printf '  (limpo — nenhum overlay vivo)\n'
else
    printf '  [PULO] teste ao vivo (MEGA_VIVO=1 para vestir)\n'
fi

# ═══ 8. GOVERNOR / EPP / GAMEMODE ══════════════════════════════════════════
sec "8. GOVERNOR / EPP / GAMEMODE (qualquer CPU — o nó que existe é o nó lido)"
_cpu0="/sys/devices/system/cpu/cpu0/cpufreq"
printf 'driver:  %s\n' "$(cat "$_cpu0/scaling_driver" 2>/dev/null || echo '?')"
printf 'gov:     %s\n' "$(cat "$_cpu0/scaling_governor" 2>/dev/null || echo '?')"
printf 'epp:     %s\n' "$(cat "$_cpu0/energy_performance_preference" 2>/dev/null || echo '(sem nó EPP — o driver não fala EPP)')"
printf 'sched_ext: %s\n' "$(cat /sys/kernel/sched_ext/state 2>/dev/null || echo '(ausente)')"
if tem gamemoded; then
    run gamemoded --status
fi
printf 'gamemode.ini (desiredgov do rig): %s\n' \
    "$(grep '^desiredgov' /etc/gamemode.ini 2>/dev/null || echo '(sem chave — o de era)')"
if [ "$VIVO" = "1" ] && tem gamemoderun; then
    cab "teste ao vivo de 8s (o EPP é do elite-power — o gamemoded NÃO mexe)"
    gamemoderun sleep 8 >/dev/null 2>&1 &
    _gm=$!
    sleep 1
    printf '  durante (+1s):  epp=%s\n' "$(cat "$_cpu0/energy_performance_preference" 2>/dev/null || echo '?')"
    sleep 4
    printf '  durante (+5s):  epp=%s\n' "$(cat "$_cpu0/energy_performance_preference" 2>/dev/null || echo '?')"
    wait "$_gm" 2>/dev/null || true
    sleep 1
    printf '  depois:         epp=%s gov=%s\n' \
        "$(cat "$_cpu0/energy_performance_preference" 2>/dev/null || echo '?')" \
        "$(cat "$_cpu0/scaling_governor" 2>/dev/null || echo '?')"
    unset _gm
fi
unset _cpu0

# ═══ 9. ELITE-CLEAN + LOGS DA CASA ═════════════════════════════════════════
sec "9. ELITE-CLEAN (sem root) + LOGS RECENTES DA CASA"
if tem elite-clean; then
    run elite-clean
fi
cab "os logs da casa (as últimas 25 linhas de cada)"
for _log in "$HOME_ELITE"/*.log "$HOME/.cache/elite"/*.log; do
    [ -f "$_log" ] || continue
    printf '\n── %s (tail 25)\n' "$_log"
    tail -n 25 "$_log" 2>/dev/null || true
done
unset _log
cab "o log do post-upgrade (a dose que vestiu)"
tail -n 30 /var/log/elite-post-upgrade.log 2>/dev/null || printf '  (indisponível sem root)\n'

# ═══ 10. CRAFT-DUMP COMPLETO ═══════════════════════════════════════════════
sec "10. CRAFT-DUMP COMPLETO (a fotografia inteira da casa)"
run craft-dump

# ═══ 11. DIFFS HOME × PACOTE ═══════════════════════════════════════════════
sec "11. DIFFS HOME × PACOTE (a convergência dos mestres)"
diffa() { # diffa <rotulo> <pkg> <home>
    if [ ! -f "$2" ]; then
        printf '  %-22s (mestre do pacote ausente — rig de Live?)\n' "$1"
    elif [ ! -f "$3" ]; then
        printf '  %-22s (home sem o arquivo)\n' "$1"
    else
        _d="$(diff -u "$2" "$3" 2>/dev/null | wc -l)"
        printf '  %-22s %s linhas\n' "$1" "$_d"
        [ "$_d" != "0" ] && diff -u "$2" "$3" 2>/dev/null | head -n 60
    fi
}
diffa "rc.xml"            "$PKG_LABWC/rc.xml"            "$HOME_LABWC/rc.xml"
diffa "menu.xml"          "$PKG_LABWC/menu.xml"          "$HOME_LABWC/menu.xml"
diffa "themerc-override"  "$PKG_LABWC/themerc-override"  "$HOME_LABWC/themerc-override"
diffa "autostart"         "$PKG_LABWC/autostart"         "$HOME_LABWC/autostart"
diffa "swaync-config"     "$PKG_SWAYNC/config.json"      "$HOME_SWAYNC/config.json"
diffa "swaync-style"      "$PKG_SWAYNC/style.css"        "$HOME_SWAYNC/style.css"
diffa "hyprlock.conf"     "$PKG_HYPRLOCK"                "$HOME_HYPRLOCK"
cab "dock-pins (home-ONLY por desenho — nenhum mestre no pacote)"
cat "$HOME_ELITE/dock-pins" 2>/dev/null || printf '  (sem pins)\n'
unset -f diffa

printf '\n=== FIM DO MEGA DIAGNÓSTICO (%s prints em %s) ===\n' "$PRINT_N" "$OUT"
