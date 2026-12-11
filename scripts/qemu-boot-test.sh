#!/usr/bin/env bash
# =====================================================================
#  qemu-boot-test.sh — loop local RÁPIDO de boot da ISO (sem runner)
#
#  O gate `verify` do CI boota a ISO no QEMU TCG (runner público não tem
#  KVM) e espera até ~55 min. Numa máquina com KVM o MESMO teste fecha em
#  ~1-2 min. Este script replica o gate com fidelidade:
#    · extrai a cmdline REAL da entrada default (syslinux) da ISO —
#      a lição da build #43: nunca inventar cmdline própria
#    · só ajusta observabilidade (sem quiet/splash, loglevel=7, serial)
#    · veredito: mesmas classes do gate do CI (boot/emergência/203/timeout
#      + sessão gráfica viva: waybar, dock, toplevel, socket, BARS_EXITS,
#      gaveta + seletor do portal — F33 trocou o gate do fuzzel morto
#      pela família VIVA: nwg-drawer + craft-portal-chooser + a conf
#      do portal apontando pro seletor da casa)
#
#  Uso:  scripts/qemu-boot-test.sh <caminho/para/archcraft-elite.iso>
#  Requer: qemu-system-x86_64, 7z (p7zip-full), root NÃO necessário.
#  Saída: serial salvo em /tmp/elite-serial.log + exit 0/1 (gate).
# =====================================================================
set -uo pipefail

ISO="${1:-}"
[[ -n "$ISO" && -f "$ISO" ]] || { echo "uso: $0 <arquivo.iso>" >&2; exit 2; }
command -v qemu-system-x86_64 >/dev/null || { echo "✖ qemu-system-x86_64 ausente" >&2; exit 2; }
# Arch: pacote 7zip fornece 7zz; Ubuntu/CI: p7zip-full fornece 7z
SEVENZ="$(command -v 7z || command -v 7zz || true)"
[[ -n "$SEVENZ" ]] || { echo "✖ 7z ausente (Arch: 7zip · Debian: p7zip-full)" >&2; exit 2; }

WORK="$(mktemp -d /tmp/elite-boot.XXXXXX)"
SERIAL="$WORK/serial.log"
trap 'rm -rf "$WORK"' EXIT

# kernel BORE + initrd + entrada default do syslinux (a que o usuário boota)
"$SEVENZ" x -y -o"$WORK" "$ISO" \
  'arch/boot/x86_64/vmlinuz-linux-cachyos-bore' \
  'arch/boot/x86_64/initramfs-linux-cachyos-bore.img' \
  'boot/syslinux/archiso_sys-linux.cfg' >/dev/null \
  || { echo "✖ extração 7z falhou (ISO íntegra?)" >&2; exit 2; }

ENTRY="$WORK/boot/syslinux/archiso_sys-linux.cfg"
APPEND_ISO="$(grep -m1 '^APPEND ' "$ENTRY" | sed 's/^APPEND //')"
[[ -n "$APPEND_ISO" ]] || { echo "✖ APPEND ausente em $ENTRY" >&2; exit 2; }
echo "── cmdline REAL da ISO (default, BORE): $APPEND_ISO"

# mesmo ajuste do gate: só observabilidade (serial), nada funcional
APPEND_GATE="$(printf '%s' "$APPEND_ISO" \
  | sed -e 's/quiet splash //' -e 's/loglevel=[0-9]*/loglevel=7/')"
APPEND_GATE="$APPEND_GATE console=ttyS0,115200 systemd.log_target=console systemd.log_level=info systemd.show_status=yes"

ACCEL=(-cpu max)
if [[ -w /dev/kvm ]]; then
  ACCEL=(-enable-kvm -cpu host)
  echo "── KVM detectado — boot em ~1-2 min"
else
  echo "── KVM ausente — TCG (lento; no CI leva até ~55 min)"
fi

qemu-system-x86_64 \
  -machine q35 -smp 2 -m 7168 "${ACCEL[@]}" \
  -kernel "$WORK/arch/boot/x86_64/vmlinuz-linux-cachyos-bore" \
  -initrd "$WORK/arch/boot/x86_64/initramfs-linux-cachyos-bore.img" \
  -append "$APPEND_GATE" \
  -cdrom "$ISO" \
  -nographic -no-reboot -nic user \
  > "$SERIAL" 2>&1 &
Q=$!

# espera ativa: sai no 'Startup finished' OU no shell de emergência
VERDICT=TIMEOUT
for _ in $(seq 1 720); do          # até 60 min no pior caso TCG
  grep -q 'Startup finished' "$SERIAL" 2>/dev/null && { VERDICT=BOOT_COMPLETO; break; }
  grep -q 'rootfs ~]#' "$SERIAL" 2>/dev/null && { VERDICT=EMERGENCIA; break; }
  kill -0 "$Q" 2>/dev/null || break
  sleep 5
done
# v1.7.1 — PROBE DA SESSÃO GRÁFICA: o gate antigo parava no LOGIN e nunca
# viu a sessão (a classe "barras mortas" atravessou v1.6.2→v1.7.0 invisível).
# O elite-session-probe.service roda 60s pós-graphical.target e imprime o
# estado REAL da sessão no console (= serial aqui). Espera o bloco marcado.
if [ "$VERDICT" = "BOOT_COMPLETO" ]; then
  for _ in $(seq 1 48); do         # até +240s pela sessão (autologin→labwc→probe)
    grep -q 'ELITE_PROBE_END' "$SERIAL" 2>/dev/null && break
    kill -0 "$Q" 2>/dev/null || break
    sleep 5
  done
fi
# v2.10.6 — a JANELA de flush é a MESMA do gate do CI (sleep 15 — o 5
# local cortava o fim do bloco do probe em máquinas lentas e o veredito
# lia tokens pela metade; o CI sempre dormiu 15).
sleep 15                           # logs finais (flush do probe)
kill "$Q" 2>/dev/null; wait "$Q" 2>/dev/null

echo "════════ ÚLTIMAS 30 LINHAS DO SERIAL (cópia em $SERIAL — apaga com o EXIT trap) ════════"
tail -30 "$SERIAL" || true
cp "$SERIAL" /tmp/elite-serial.log 2>/dev/null || true

FAIL=0
chk() { # $1=condição(0=ok) $2=ok $3=falha
  if [ "$1" -eq 0 ]; then echo "✔ $2"; else echo "✖ $3"; FAIL=1; fi
}
grep -q 'Startup finished' "$SERIAL"
chk $? "boot COMPLETO (Startup finished)" "boot NÃO completou (ver /tmp/elite-serial.log)"
! grep -q 'rootfs ~]#' "$SERIAL"
chk $? "sem shell de emergência" "initramfs caiu em shell de emergência"
! grep -qE 'code=203/EXEC|Unable to locate executable' "$SERIAL"
chk $? "binários Elite executáveis (sem 203/EXEC)" "203/EXEC no live: binário 0644 no squashfs"
grep -q 'systemd.default_timeout_start_sec=90' "$ENTRY"
chk $? "cmdline real com timeout 90s ([6.2] presente)" "ISO SEM timeout 90s no cmdline — fix [6.2] regrediu"

# v1.7.1 — GATE DA SESSÃO: o que o dono vê NÃO é o login, é a sessão.
# 2.0 Fase 2 — A FAMÍLIA NATIVA: top bar craft-bar-rs (E140 aposentou o
# waybar) + dock craft-dock-rs + o elite-daemon (o cliente Wayland E o
# bus.sock da sessão — o C craft-toplevel morreu no E142c com o socket
# de era). O gate cobra TOPBAR/DOCK/DAEMON ≥1, o BUS respondendo e zero
# mortes (BARS_EXITS). Se o probe NÃO chegou (QEMU headless sem
# sessão), informativo — o gate não cobra o que não pode ver.
if grep -q 'ELITE_PROBE_END' "$SERIAL" 2>/dev/null; then
  echo "── bloco do probe da sessão:"
  sed -n '/ELITE_PROBE_BEGIN/,/ELITE_PROBE_END/p' "$SERIAL" | sed 's/^/   /'
  TB="$(sed 's/\x1b\[[0-9;]*m//g' "$SERIAL" | grep -oE 'TOPBAR_COUNT=[0-9]+' | head -1 | cut -d= -f2)"
  DK="$(sed 's/\x1b\[[0-9;]*m//g' "$SERIAL" | grep -oE 'DOCK_COUNT=[0-9]+' | head -1 | cut -d= -f2)"
  ED="$(sed 's/\x1b\[[0-9;]*m//g' "$SERIAL" | grep -oE 'ELITE_DAEMON_COUNT=[0-9]+' | head -1 | cut -d= -f2)"
  BS="$(sed 's/\x1b\[[0-9;]*m//g' "$SERIAL" | grep -oE 'BUS_SOCKET=[A-Z]+' | head -1 | cut -d= -f2)"
  BE="$(sed 's/\x1b\[[0-9;]*m//g' "$SERIAL" | grep -oE 'BARS_EXITS=[0-9]+' | head -1 | cut -d= -f2)"
  DB="$(sed 's/\x1b\[[0-9;]*m//g' "$SERIAL" | grep -oE 'DRAWER_BIN=(.+)$' | head -1 | cut -d= -f2)"
  PC="$(sed 's/\x1b\[[0-9;]*m//g' "$SERIAL" | grep -oE 'PORTAL_CHOOSER_BIN=(.+)$' | head -1 | cut -d= -f2)"
  PF="$(sed 's/\x1b\[[0-9;]*m//g' "$SERIAL" | grep -oE 'PORTAL_CHOOSER_CONF=[A-Za-z]+|PORTAL_CHOOSER_CONF=BAD\([^)]*\)' | head -1 | cut -d= -f2)"
  [ -n "$TB" ] && [ "$TB" -ge 1 ] 2>/dev/null
  chk $? "sessão gráfica VIVA: top bar nativa viva (probe: TOPBAR_COUNT=${TB:-0})" "PROBLEMA REAL DE SESSÃO: craft-bar-rs NÃO está vivo (${TB:-0}) — classe 'subiu só o wallpaper' (ver BARS| acima)"
  [ -n "$DK" ] && [ "$DK" -ge 1 ] 2>/dev/null
  chk $? "sessão gráfica VIVA: dock nativa viva (probe: DOCK_COUNT=${DK:-0})" "PROBLEMA REAL DE SESSÃO: dock craft-dock-rs NÃO está viva (${DK:-0}) — pin quebrado/crash (ver BARS| acima)"
  [ -n "$ED" ] && [ "$ED" -ge 1 ] 2>/dev/null
  chk $? "sessão gráfica VIVA: orquestrador elite-daemon vivo (probe: ELITE_DAEMON_COUNT=${ED:-0})" "PROBLEMA REAL DE SESSÃO: elite-daemon NÃO está vivo (${ED:-0}) — sem daemon não há sessão 2.0 (ver BARS| acima)"
  [ "$BS" = "OK" ] 2>/dev/null
  chk $? "o bus.sock da sessão FALANDO (probe: BUS_SOCKET=${BS:-AUSENTE})" "elite-daemon vivo mas o bus.sock SEM resposta ao Hello (${BS:-AUSENTE}) — a dock e a barra ficam sem o fio (ver BARS| acima)"
  [ -n "$BE" ] && [ "$BE" -eq 0 ] 2>/dev/null
  chk $? "barras sem NENHUMA morte na sessão (BARS_EXITS=${BE:-?})" "barra(s) morreram ${BE:-?}× na sessão — crash/race/pin quebrado (exit code no BARS| acima)"
  # F33 (1.0-153) — OS MENUS DA CASA são a GAVETA + O SELETOR DO PORTAL
  # (o fuzzel morreu com a frente 33 — o gate troca o binário de era
  # pela família VIVA: o nwg-drawer é a gaveta do W-f, o craft-portal-
  # chooser é o seletor nativo do portal de tela e a CONF do portal é o
  # contrato que aponta o chooser_cmd pro binário da casa — sem o PAR
  # completo o pedido de compartilhamento cai no seletor CRU de fábrica
  # e os menus morrem calados, a classe 'os menus morreram' de novo)
  [ -n "$DB" ] && [ "$DB" != "AUSENTE" ] 2>/dev/null
  chk $? "menus VIVOS: a gaveta nwg-drawer presente na sessão (probe: DRAWER_BIN=${DB:-AUSENTE})" "nwg-drawer ausente no live — a gaveta do W-f morreria na cara do dono (DRAWER_BIN=${DB:-AUSENTE})"
  [ -n "$PC" ] && [ "$PC" != "AUSENTE" ] 2>/dev/null
  chk $? "seletor do portal VIVO: craft-portal-chooser presente na sessão (probe: PORTAL_CHOOSER_BIN=${PC:-AUSENTE})" "craft-portal-chooser ausente no live — o pedido de tela cai no seletor CRU de fábrica (PORTAL_CHOOSER_BIN=${PC:-AUSENTE})"
  # vazio = probe não reportou (regressão do probe); BAD* = conf sem o
  # chooser_cmd; AUSENTE = sem conf no skel — os TRÊS falham o gate (a
  # conf é o CONTRATO da frente: sem ela o portal não conhece o seletor)
  if [ -z "$PF" ] || [ "${PF#BAD}" != "$PF" ] || [ "$PF" = "AUSENTE" ]; then PF_BAD=1; else PF_BAD=0; fi
  [ "$PF_BAD" -eq 0 ]
  chk $? "portal apontado pro seletor da casa (probe: PORTAL_CHOOSER_CONF=${PF:-?})" "conf do portal sem o chooser_cmd=craft-portal-chooser (PORTAL_CHOOSER_CONF=${PF:-?}) — o pedido de tela ignora o seletor nativo (classe 'seletor cru de fábrica')"
else
  echo "· informativo: probe da sessão NÃO chegou (QEMU sem sessão gráfica?) — gate não cobra o que não vê"
fi

echo "── veredito: $VERDICT (serial completo: /tmp/elite-serial.log)"
exit "$FAIL"
