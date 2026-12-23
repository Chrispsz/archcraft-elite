#!/usr/bin/env bash
# tests/phases/59-jogo-rig.sh — FASE 5.9 · O MODO DE JOGO UNIVERSAL (F29)
# ══════════════════════════════════════════════════════════════════════════
# A diretriz da frente 29 em CARNE: o elite-power multi-hardware veste o
# jogo em TRÊS rigs de mentira (AMD CPU+GPU · Intel CPU+GPU · NVIDIA com
# nós opcionais ausentes) pelo seam ELITE_SYSROOT (o galpão desloca
# sys/proc/run/elite inteiros — zero toque no chão do runner), prova o
# SNAPSHOT EXATO (o estado de antes fotografado em game-state.json e
# devolvido byte a byte na saída), a IDEMPOTÊNCIA (o papel vivo não é
# re-fotografado) e a AUSÊNCIA DE ERRO quando o nó opcional não existe
# (o acpi-cpufreq sem EPP, a NVIDIA sem dpm). A dose F29 (juiz-f29-dose)
# veste o gamemode.ini/mimeapps/units/ceifa-do-gufw no rig do DONO
# (uid de verdade — só com raiz real: o juiz do userns pula honesto).
# ══════════════════════════════════════════════════════════════════════════
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 5.9 · O RIG DO JOGO — AMD · Intel · NVIDIA em carne ──"

POWER="elite/airootfs/usr/local/bin/elite-power"
POSUP="elite/airootfs/usr/local/bin/elite-post-upgrade"
[ -f "$POWER" ] || { t_skip "rig do jogo" "elite-power ausente na árvore"; printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase59.txt"; exit 0; }

# ── o SANDBOX: raiz de verdade OU a raiz falsa do userns ──────────────────
SANDBOX=""
if [ "$(id -u)" = 0 ]; then
    SANDBOX="root"
else
    if unshare -rm true 2>/dev/null; then
        SANDBOX="userns"
    else
        t_skip "rig do jogo (AMD/Intel/NVIDIA)" "sem raiz e sem userns — o sandbox é impossível aqui"
        printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase59.txt"
        exit 0
    fi
fi

RIGS="$WORK/jogo-rigs"
STUBS="$RIGS/stubs"
rm -rf "$RIGS"
mkdir -p "$STUBS"

# os stubs da NVIDIA (a placa que fala por utilitário, não por sysfs):
# o nvidia-smi LOGA as chamadas — a prova do pm 1/pm 0 e do PowerMizer
cat > "$STUBS/nvidia-smi" <<'EOF'
#!/bin/sh
echo "nvidia-smi $*" >> "$NVLOG"
[ "$1" = "-L" ] && echo "GPU 0: NVIDIA Fake (UUID 0)"
exit 0
EOF
cat > "$STUBS/nvidia-settings" <<'EOF'
#!/bin/sh
echo "nvidia-settings $*" >> "$NVLOG"
exit 0
EOF
chmod +x "$STUBS/nvidia-smi" "$STUBS/nvidia-settings"

# roda o elite-power no galpão ($1 = rig, resto = args)
run_power() {
    local rig="$1"; shift
    if [ "$SANDBOX" = "root" ]; then
        env -i PATH="$STUBS:/usr/bin:/bin" HOME=/root ELITE_SYSROOT="$rig" NVLOG="$NVLOG" \
            sh "$POWER" "$@"
    else
        unshare -rm --propagation private \
            env -i PATH="$STUBS:/usr/bin:/bin" HOME=/root ELITE_SYSROOT="$rig" NVLOG="$NVLOG" \
            sh "$POWER" "$@"
    fi
}

# confere o VALOR de um nó do rig (com voz do réu)
knob() { # knob <desc> <rig> <caminho-relativo> <esperado>
    local v
    v="$(cat "$2/$3" 2>/dev/null | tr -d '\n')"
    if [ "$v" = "$4" ]; then
        t_ok "$1"
    else
        t_fail "$1" "$3 = '${v:-AUSENTE}' (esperado '$4')"
    fi
}

# ═══ O RIG AMD (CPU amd-pstate-epp + GPU AMD) ═══
AMD="$RIGS/amd"
mkdir -p "$AMD/sys/devices/system/cpu/cpu0/cpufreq" "$AMD/sys/devices/system/cpu/cpu1/cpufreq" \
         "$AMD/sys/devices/system/cpu/cpufreq" \
         "$AMD/sys/class/drm/card0/device" "$AMD/proc/sys/kernel" "$AMD/run"
echo amd-pstate-epp       > "$AMD/sys/devices/system/cpu/cpu0/cpufreq/scaling_driver"
echo "performance powersave" > "$AMD/sys/devices/system/cpu/cpu0/cpufreq/scaling_available_governors"
echo "performance powersave" > "$AMD/sys/devices/system/cpu/cpu1/cpufreq/scaling_available_governors"
echo powersave            > "$AMD/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"
echo balance_performance  > "$AMD/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference"
echo powersave            > "$AMD/sys/devices/system/cpu/cpu1/cpufreq/scaling_governor"
echo balance_performance  > "$AMD/sys/devices/system/cpu/cpu1/cpufreq/energy_performance_preference"
echo 0                    > "$AMD/sys/devices/system/cpu/cpufreq/boost"
echo 0x1002               > "$AMD/sys/class/drm/card0/device/vendor"
echo auto                 > "$AMD/sys/class/drm/card0/device/power_dpm_force_performance_level"
printf '0 BOOTUP_DEFAULT*\n1 3D_FULL_SCREEN\n' > "$AMD/sys/class/drm/card0/device/pp_power_profile_mode"
echo 1                    > "$AMD/proc/sys/kernel/split_lock_mitigate"

NVLOG="$AMD/nv.log"; : > "$NVLOG"
run_power "$AMD" modo jogo >/dev/null 2>&1
knob "jogo AMD: o governador veste performance em TODA política"        "$AMD" "sys/devices/system/cpu/cpu0/cpufreq/scaling_governor" performance
knob "jogo AMD: o EPP veste performance"                                "$AMD" "sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference" performance
knob "jogo AMD: o boost GARANTIDO (cpufreq/boost=1)"                    "$AMD" "sys/devices/system/cpu/cpufreq/boost" 1
knob "jogo AMD: o DPM da GPU veste high"                                "$AMD" "sys/class/drm/card0/device/power_dpm_force_performance_level" high
knob "jogo AMD: o pp_power_profile_mode veste 3D_FULL_SCREEN"           "$AMD" "sys/class/drm/card0/device/pp_power_profile_mode" 1
knob "jogo AMD: o split_lock_mitigate cai a 0 (Wine/Proton sem engasgo)" "$AMD" "proc/sys/kernel/split_lock_mitigate" 0
file_exists "jogo AMD: o snapshot nasce em /run/elite/game-state.json" "$AMD/run/elite/game-state.json"
grep -q '"sys/devices/system/cpu/cpu0/cpufreq/scaling_governor": "powersave"' "$AMD/run/elite/game-state.json" 2>/dev/null \
    && t_ok "jogo AMD: o snapshot fotographou o chão ANTES (powersave no papel)" \
    || t_fail "jogo AMD: o snapshot fotographou o chão antes" "a chave do governador pré-jogo não está no papel"

# A IDEMPOTÊNCIA: o papel vivo JAMAIS é re-fotografado (os valores de
# agora são performance — um retrato novo APAGARIA a história)
cp -p "$AMD/run/elite/game-state.json" "$AMD/snapshot-antes.txt"
run_power "$AMD" modo jogo >/dev/null 2>&1
cmp -s "$AMD/snapshot-antes.txt" "$AMD/run/elite/game-state.json" \
    && t_ok "jogo AMD: o verbo repetido NÃO re-fotografa (o retrato é do primeiro chão)" \
    || t_fail "jogo AMD: a idempotência do snapshot" "o papel mudou na segunda passada"

# A SAÍDA: os valores EXATOS de antes voltam e o papel MORRE
run_power "$AMD" modo balanceado >/dev/null 2>&1
knob "saída AMD: o governador volta EXATO (powersave)"                   "$AMD" "sys/devices/system/cpu/cpu0/cpufreq/scaling_governor" powersave
knob "saída AMD: o EPP volta EXATO (balance_performance)"               "$AMD" "sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference" balance_performance
knob "saída AMD: o boost volta EXATO (0)"                                "$AMD" "sys/devices/system/cpu/cpufreq/boost" 0
knob "saída AMD: o DPM volta EXATO (auto)"                               "$AMD" "sys/class/drm/card0/device/power_dpm_force_performance_level" auto
knob "saída AMD: o pp volta EXATO (0 BOOTUP_DEFAULT)"                    "$AMD" "sys/class/drm/card0/device/pp_power_profile_mode" 0
knob "saída AMD: o split_lock volta EXATO (1)"                           "$AMD" "proc/sys/kernel/split_lock_mitigate" 1
file_absent "saída AMD: o papel do snapshot MORRE na saída"              "$AMD/run/elite/game-state.json"

# sem papel, o perfil veste o chão de sempre (a segunda saída é perfil)
run_power "$AMD" modo balanceado >/dev/null 2>&1
knob "perfil AMD: o balanceado veste powersave quando schedutil não existe" "$AMD" "sys/devices/system/cpu/cpu0/cpufreq/scaling_governor" powersave
knob "perfil AMD: o balanceado preserva EPP balance_performance"         "$AMD" "sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference" balance_performance

# v157 (E43) — O CABO NA BATERIA: o modo `bateria` (a porta do PerfilCabo do
# daemon) veste o EPP balance_power + o DPM low — o meio termo do
# amd-pstate-epp E do intel_pstate pelo MESMO nó energy_performance_preference,
# zero platform_profile; a crítica (< 25%) é o `economia` de sempre (power).
run_power "$AMD" modo bateria >/dev/null 2>&1
knob "cabo AMD: o modo bateria veste o EPP balance_power"                "$AMD" "sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference" balance_power
knob "cabo AMD: o modo bateria veste o DPM low"                          "$AMD" "sys/class/drm/card0/device/power_dpm_force_performance_level" low
run_power "$AMD" modo economia >/dev/null 2>&1
knob "cabo AMD: a crítica (< 25%) é o economia de sempre (EPP power)"    "$AMD" "sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference" power

# ═══ O RIG INTEL (CPU intel_pstate + GPU Intel gt_*) ═══
INTEL="$RIGS/intel"
mkdir -p "$INTEL/sys/devices/system/cpu/cpu0/cpufreq" "$INTEL/sys/devices/system/cpu/intel_pstate" \
         "$INTEL/sys/class/drm/card0/device" "$INTEL/proc/sys/kernel" "$INTEL/run"
echo intel_pstate         > "$INTEL/sys/devices/system/cpu/cpu0/cpufreq/scaling_driver"
echo powersave            > "$INTEL/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"
echo balance_performance  > "$INTEL/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference"
echo 1                    > "$INTEL/sys/devices/system/cpu/intel_pstate/no_turbo"
echo 0x8086               > "$INTEL/sys/class/drm/card0/device/vendor"
echo 400                  > "$INTEL/sys/class/drm/card0/gt_min_freq_mhz"
echo 1450                 > "$INTEL/sys/class/drm/card0/gt_boost_freq_mhz"
echo 1                    > "$INTEL/proc/sys/kernel/split_lock_mitigate"

NVLOG="$INTEL/nv.log"; : > "$NVLOG"
run_power "$INTEL" modo jogo >/dev/null 2>&1
knob "jogo Intel: o governador veste performance"                        "$INTEL" "sys/devices/system/cpu/cpu0/cpufreq/scaling_governor" performance
knob "jogo Intel: o EPP veste performance"                               "$INTEL" "sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference" performance
knob "jogo Intel: o turbo GARANTIDO (no_turbo=0)"                        "$INTEL" "sys/devices/system/cpu/intel_pstate/no_turbo" 0
knob "jogo Intel: o mínimo da GPU SOBE ao boost (400→1450)"              "$INTEL" "sys/class/drm/card0/gt_min_freq_mhz" 1450
knob "jogo Intel: o split_lock cai a 0"                                  "$INTEL" "proc/sys/kernel/split_lock_mitigate" 0
grep -q '"sys/class/drm/card0/gt_min_freq_mhz": "400"' "$INTEL/run/elite/game-state.json" 2>/dev/null \
    && t_ok "jogo Intel: o mínimo ORIGINAL (400) vive no snapshot" \
    || t_fail "jogo Intel: o mínimo original no snapshot" "a chave gt_min_freq_mhz=400 não está no papel"

run_power "$INTEL" modo economia >/dev/null 2>&1
knob "saída Intel: o governador volta EXATO (powersave)"                 "$INTEL" "sys/devices/system/cpu/cpu0/cpufreq/scaling_governor" powersave
knob "saída Intel: o mínimo da GPU volta EXATO (400)"                    "$INTEL" "sys/class/drm/card0/gt_min_freq_mhz" 400
knob "saída Intel: o no_turbo volta EXATO (1)"                           "$INTEL" "sys/devices/system/cpu/intel_pstate/no_turbo" 1
file_absent "saída Intel: o papel morre"                                  "$INTEL/run/elite/game-state.json"
# v157 (E43) — o cabo no Intel: sem papel vivo, o modo `bateria` veste o
# EPP balance_power pelo MESMO nó do intel_pstate (zero platform_profile)
run_power "$INTEL" modo bateria >/dev/null 2>&1
knob "cabo Intel: o modo bateria veste o EPP balance_power (intel_pstate)" "$INTEL" "sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference" balance_power

# ═══ O RIG NVIDIA (CPU acpi-cpufreq SEM EPP/boost + GPU de utilitário) ═══
# a AUSÊNCIA: o nó opcional que não existe NUNCA é erro — o acpi-cpufreq
# não tem EPP, a NVIDIA não tem dpm/pp/gt, o kernel pode nem falar
# split_lock: a dose segue com VOZ (rc 0, o plano veste no que existe)
NVIDIA="$RIGS/nvidia"
mkdir -p "$NVIDIA/sys/devices/system/cpu/cpu0/cpufreq" \
         "$NVIDIA/sys/class/drm/card0/device" "$NVIDIA/run"
echo acpi-cpufreq         > "$NVIDIA/sys/devices/system/cpu/cpu0/cpufreq/scaling_driver"
echo schedutil            > "$NVIDIA/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"
echo 0x10de               > "$NVIDIA/sys/class/drm/card0/device/vendor"

NVLOG="$NVIDIA/nv.log"; : > "$NVLOG"; chmod 666 "$NVLOG"
# o 666 é o juízo da prova: o PowerMizer corre COMO O DONO (runuser) —
# o log root-only de era calava o stub do dono (a CI nomeou o réu)

# A SESSÃO FALSA do dono (o PowerMizer corre COMO O DONO pelo runuser —
# a sessão Wayland/X11 reconstruída do chão): só com RAIZ DE VERDADE
# (o userns não deixa o runuser setuid); sem sessão o PowerMizer é
# best-effort calado — o rc NUNCA depende dele (a lei da casa)
POWERMIZER_OK=0
if [ "$SANDBOX" = "root" ]; then
    # o dono de verdade + o runtime com o socket wayland + o Xwayland
    useradd -M -u 1000 -d "$NVIDIA/home" dono 2>/dev/null || true
    mkdir -p /run/user/1000 /tmp/.X11-unix "$NVIDIA/home"
    # o SOCKET de mentira nasce de um ajudante C de 6 linhas (a lei da
    # casa: ZERO python no repo — nem heredoc; o cc do base-devel é o
    # mesmo compilador que veste os bins da casa no Canal)
    printf '%s\n' \
        '#include <sys/socket.h>' \
        '#include <sys/un.h>' \
        '#include <stdio.h>' \
        'int main(int c, char **v) {' \
        '  if (c != 2) return 2;' \
        '  int f = socket(AF_UNIX, SOCK_STREAM, 0);' \
        '  struct sockaddr_un a = {0};' \
        '  a.sun_family = AF_UNIX;' \
        '  snprintf(a.sun_path, sizeof a.sun_path, "%s", v[1]);' \
        '  return bind(f, (struct sockaddr *)&a, sizeof a) ? 1 : 0;' \
        '}' > "$RIGS/mksock.c"
    if cc -o "$RIGS/mksock" "$RIGS/mksock.c" 2>/dev/null; then
        "$RIGS/mksock" /run/user/1000/wayland-0 2>/dev/null || true
        "$RIGS/mksock" /tmp/.X11-unix/X0 2>/dev/null || true
    fi
    chown 1000 /run/user/1000 2>/dev/null || true
    # o run do jogo com o SUDO_USER da reconstrução de sessão
    env -i PATH="$STUBS:/usr/bin:/bin" HOME=/root ELITE_SYSROOT="$NVIDIA" NVLOG="$NVLOG" \
        SUDO_USER=dono SUDO_UID=1000 sh "$POWER" modo jogo >/dev/null 2>&1
    _rc=$?
    POWERMIZER_OK=1
else
    run_power "$NVIDIA" modo jogo >/dev/null 2>&1
    _rc=$?
fi
knob "jogo NVIDIA: o governador veste performance (sem EPP, sem choro)"  "$NVIDIA" "sys/devices/system/cpu/cpu0/cpufreq/scaling_governor" performance
[ "$_rc" = 0 ] \
    && t_ok "jogo NVIDIA: o rc 0 com os nós opcionais AUSENTES (a existência é o filtro)" \
    || t_fail "jogo NVIDIA: o rc com nós ausentes" "rc=$_rc (o plano veste no que existe, nunca grita)"
grep -q '\-pm 1' "$NVLOG" 2>/dev/null \
    && t_ok "jogo NVIDIA: o persistence mode vestiu pelo nvidia-smi (-pm 1 no utilitário)" \
    || t_fail "jogo NVIDIA: o pm 1" "o nvidia-smi não foi convocado"
if [ "$POWERMIZER_OK" = 1 ]; then
    grep -q 'GpuPowerMizerMode=1' "$NVLOG" 2>/dev/null \
        && t_ok "jogo NVIDIA: o PowerMizer máximo vestiu COMO O DONO (a sessão reconstruída fala)" \
        || t_fail "jogo NVIDIA: o PowerMizer" "o nvidia-settings não vestiu o GpuPowerMizerMode=1"
else
    t_skip "jogo NVIDIA: o PowerMizer na sessão viva" "sem raiz de verdade o runuser do dono não veste (best-effort calado no userns)"
fi

if [ "$POWERMIZER_OK" = 1 ]; then
    env -i PATH="$STUBS:/usr/bin:/bin" HOME=/root ELITE_SYSROOT="$NVIDIA" NVLOG="$NVLOG" \
        SUDO_USER=dono SUDO_UID=1000 sh "$POWER" modo balanceado >/dev/null 2>&1
else
    run_power "$NVIDIA" modo balanceado >/dev/null 2>&1
fi
knob "saída NVIDIA: o governador volta EXATO (schedutil)"                "$NVIDIA" "sys/devices/system/cpu/cpu0/cpufreq/scaling_governor" schedutil
grep -q '\-pm 0' "$NVLOG" 2>/dev/null \
    && t_ok "saída NVIDIA: o persistence mode SOLTO (pm 0 — o desktop de volta)" \
    || t_fail "saída NVIDIA: o pm 0" "o nvidia-smi não devolveu o modo"
if [ "$POWERMIZER_OK" = 1 ]; then
    grep -q 'GpuPowerMizerMode=0' "$NVLOG" 2>/dev/null \
        && t_ok "saída NVIDIA: o PowerMizer ADAPTATIVO volta (0 — como o dono)" \
        || t_fail "saída NVIDIA: o PowerMizer adaptativo" "o nvidia-settings não vestiu o 0"
else
    t_skip "saída NVIDIA: o PowerMizer adaptativo na sessão viva" "sem raiz de verdade o runuser do dono não veste"
fi
# a faxina da sessão falsa (o runner segue limpo)
[ "$POWERMIZER_OK" = 1 ] && {
    rm -f /run/user/1000/wayland-0 /tmp/.X11-unix/X0 2>/dev/null || true
    userdel dono 2>/dev/null || true
}

# ═══ A DOSE F29 NO RIG DO DONO (juiz-f29-dose — gamemode.ini, mimeapps,
#      units do tuner, ceifa do gufw): só com RAIZ DE VERDADE (os laços
#      de uid≥1000 não vestem no userns — o pulo é honesto) ═══
if [ "$SANDBOX" != "root" ] || [ ! -f "$POSUP" ]; then
    t_skip "a dose F29 no rig do dono (gamemode.ini/mimeapps/units/ceifa)" \
        "sem raiz de verdade o laço de uid≥1000 não veste (o userns mapeia o dono como 0)"
else
    DOSE="$RIGS/dose"
    mkdir -p "$DOSE/etc/skel" "$DOSE/usr/lib/systemd/user" "$DOSE/usr/local/bin" \
             "$DOSE/usr/local/share/applications" "$DOSE/home/dono/.config" \
             "$DOSE/run" "$DOSE/varlog"
    # o /etc FALSO: cópia do real (o awk precisa do /etc/alternatives!) +
    # o grupo gamemode e o dono do uid 1000
    cp -r /etc/. "$DOSE/etc/" 2>/dev/null || true
    printf 'gamemode:x:972:\n' >> "$DOSE/etc/group"
    if ! grep -q '^dono:' "$DOSE/etc/passwd" 2>/dev/null; then
        printf 'dono:x:1000:1000:Dono:/home/dono:/bin/sh\n' >> "$DOSE/etc/passwd"
    fi
    # os fósseis do gufw + o belt do nofile + as units do tuner na
    # /usr/lib (a casa do pacote — o padrão F22)
    echo fóssil > "$DOSE/usr/local/bin/elite-gufw"
    echo fóssil > "$DOSE/usr/local/share/applications/gufw.desktop"
    mkdir -p "$DOSE/usr/local/share/elite/limits"
    cp elite/airootfs/usr/local/share/elite/limits/50-elite-nofile.conf \
       "$DOSE/usr/local/share/elite/limits/" 2>/dev/null
    # v160 — O RIG DO RECONCILE: o system.conf.d nasce com o CARIMBO
    # VELHO da casa (o valor de era 65536:2097152 + o cabeçalho F29 — o
    # rig 1.0-149 de verdade) e o environment.d/sysctl/udev do gaming
    # AUSENTES: a dose SOBE o valor no primeiro, VESTE o segundo e o
    # cinto F29-b3 planta as camadas de config que faltam
    mkdir -p "$DOSE/etc/systemd/system.conf.d"
    sed -e 's/1048576:2097152/65536:2097152/' \
        elite/airootfs/etc/systemd/system.conf.d/50-elite-nofile.conf \
        > "$DOSE/etc/systemd/system.conf.d/50-elite-nofile.conf" 2>/dev/null || true
    rm -f "$DOSE/etc/environment.d/10-elite-gaming.conf" \
          "$DOSE/etc/sysctl.d/99-elite-gaming.conf" \
          "$DOSE/etc/udev/rules.d/60-ntsync.rules" \
          "$DOSE/etc/modules-load.d/elite-ntsync.conf" 2>/dev/null || true
    cp elite/airootfs/usr/lib/systemd/user/elite-flatpak-tuner.path \
       elite/airootfs/usr/lib/systemd/user/elite-flatpak-tuner.service \
       "$DOSE/usr/lib/systemd/user/" 2>/dev/null
    # o mimeapps do dono: um handler PRÓPRIO (respeitado) + um file-roller de era (re-vestido)
    printf '[Default Applications]\napplication/zip=org.custom.App.desktop\napplication/x-tar=org.gnome.FileRoller.desktop\n' \
        > "$DOSE/home/dono/.config/mimeapps.list"
    chown -R 1000:1000 "$DOSE/home/dono" 2>/dev/null || true

    # F29-R — O SEAM NO LUGAR DO UNSHARE (a lição da CI f4528ee: o
    # container do Canal recusa o mount --bind sem CAP_SYS_ADMIN — a
    # dose de era morria CALADA no rig e a suíte viajava o pulo; o
    # ELITE_SYSROOT do elite-power veste a dose também: o chão de
    # mentira é quem o seam fala, sem mount, sem raiz de mount)
    _dose() {
        env -i PATH="/usr/bin:/bin" HOME=/root ELITE_SYSROOT="$DOSE" \
            ELITE_JUIZ_LOG="$DOSE/varlog/posup.log" \
            bash "$POSUP" juiz-f29-dose >/dev/null 2>&1
    }
    _dose

    # (1) o gamemode.ini nasce com as três chaves da casa (v170.2: o
    # renice=0 é o MESTRE — o BORE/ananicy mandam no scheduling)
    if grep -q '^renice=0$' "$DOSE/etc/gamemode.ini" 2>/dev/null \
       && grep -q '^ioprio=0$' "$DOSE/etc/gamemode.ini" 2>/dev/null \
       && grep -q '^inhibit_screensaver=1$' "$DOSE/etc/gamemode.ini" 2>/dev/null; then
        t_ok "dose F29: o /etc/gamemode.ini provisionado (renice=0 · ioprio=0 · inhibit_screensaver=1)"
    else
        t_fail "dose F29: o gamemode.ini" "$(head -8 "$DOSE/etc/gamemode.ini" 2>/dev/null | tr '\n' ' ')"
    fi
    # (2) o dono entra no grupo gamemode
    grep -q '^gamemode:x:972:dono$' "$DOSE/etc/group" 2>/dev/null \
        && t_ok "dose F29: o dono entrou no grupo gamemode (o renice do gamemoded veste)" \
        || t_fail "dose F29: o grupo gamemode do dono" "$(grep gamemode "$DOSE/etc/group" 2>/dev/null)"
    # (3) o mimeapps: o x-tar re-veste xarchiver, o handler PRÓPRIO do dono fica
    grep -q '^application/x-tar=xarchiver.desktop$' "$DOSE/home/dono/.config/mimeapps.list" 2>/dev/null \
        && t_ok "dose F29: o mimeapps veste o xarchiver (o file-roller de era re-vestido)" \
        || t_fail "dose F29: o mimeapps do xarchiver" "$(cat "$DOSE/home/dono/.config/mimeapps.list" 2>/dev/null | tr '\n' ' ')"
    grep -q '^application/zip=org.custom.App.desktop$' "$DOSE/home/dono/.config/mimeapps.list" 2>/dev/null \
        && t_ok "dose F29: a escolha PRÓPRIA do dono é respeitada (zip segue no app dele)" \
        || t_fail "dose F29: a escolha do dono" "o handler próprio foi pisado"
    # (4) o teto de arquivos abertos (F29-b2: o belt absent-only no
    # gerenciador de USUÁRIO + v160: o RECONCILE DO VALOR — o carimbo
    # velho da casa no de SISTEMA sobe para a era EAC 1048576:2097152)
    grep -q "DefaultLimitNOFILE=1048576:2097152" "$DOSE/etc/systemd/system.conf.d/50-elite-nofile.conf" 2>/dev/null \
        && grep -q "DefaultLimitNOFILE=1048576:2097152" "$DOSE/etc/systemd/user.conf.d/50-elite-nofile.conf" 2>/dev/null \
        && t_ok "dose F29-b2 v160: o DefaultLimitNOFILE=1048576:2097152 vestiu no system (o carimbo VELHO subiu) E no user (absent-only — os segfaults de fd morrem no próximo login)" \
        || t_fail "dose F29-b2 v160: o nofile" "o drop-in não vestiu/subiu nos gerenciadores"
    # (4a) v160 — O CINTO F29-b3: as camadas de config do gaming plantam
    # quando faltam (environment.d + sysctl + udev do ntsync)
    grep -q '^WINEDEBUG=-all$' "$DOSE/etc/environment.d/10-elite-gaming.conf" 2>/dev/null \
        && t_ok "dose F29-b3 v160: o environment.d da sessão plantado (WINEDEBUG=-all — o spam do wine nativo calado)" \
        || t_fail "dose F29-b3 v160: o environment.d" "$(cat "$DOSE/etc/environment.d/10-elite-gaming.conf" 2>/dev/null | tr '\n' ' ')"
    grep -q '^vm.max_map_count = 1048576$' "$DOSE/etc/sysctl.d/99-elite-gaming.conf" 2>/dev/null \
        && grep -q '^kernel.unprivileged_userns_clone = 1$' "$DOSE/etc/sysctl.d/99-elite-gaming.conf" 2>/dev/null \
        && t_ok "dose F29-b3 v160: o cinto do sysctl com as DUAS chaves (max_map_count 1048576 + userns_clone 1)" \
        || t_fail "dose F29-b3 v160: o cinto do sysctl" "$(cat "$DOSE/etc/sysctl.d/99-elite-gaming.conf" 2>/dev/null | tr '\n' ' ')"
    grep -q 'MODE="0666"' "$DOSE/etc/udev/rules.d/60-ntsync.rules" 2>/dev/null \
        && [ -f "$DOSE/etc/modules-load.d/elite-ntsync.conf" ] \
        && t_ok "dose F29-b3 v160: o par do ntsync plantado (o módulo no boot + o device 0666)" \
        || t_fail "dose F29-b3 v160: o par do ntsync" "a regra udev ou o modules-load faltam"
    # (4b) as units do tuner MORAM na /usr/lib do pacote (o enable é
    # global — a casa F22; o skel de era não viajava aos rigs)
    [ -f "$DOSE/usr/lib/systemd/user/elite-flatpak-tuner.path" ] \
        && t_ok "rig F29-e: as units do afinador na /usr/lib do pacote (o enable global — todo userd sobe sozinho)" \
        || t_fail "rig F29-e: as units do afinador" "ausentes na /usr/lib"
    # (5) a ceifa do gufw
    [ ! -e "$DOSE/usr/local/bin/elite-gufw" ] && [ ! -e "$DOSE/usr/local/share/applications/gufw.desktop" ] \
        && t_ok "dose F29: a ceifa do gufw vestiu (os fósseis morreram no rig)" \
        || t_fail "dose F29: a ceifa do gufw" "um fóssil sobreviveu"
    # (6) A IDEMPOTÊNCIA: a segunda dose não muda NADA (sha antes/depois)
    _sha_antes="$(sha256sum "$DOSE/etc/gamemode.ini" "$DOSE/home/dono/.config/mimeapps.list" \
        "$DOSE/etc/systemd/system.conf.d/50-elite-nofile.conf" "$DOSE/etc/environment.d/10-elite-gaming.conf" 2>/dev/null | awk '{print $1}')"
    _dose
    _sha_depois="$(sha256sum "$DOSE/etc/gamemode.ini" "$DOSE/home/dono/.config/mimeapps.list" \
        "$DOSE/etc/systemd/system.conf.d/50-elite-nofile.conf" "$DOSE/etc/environment.d/10-elite-gaming.conf" 2>/dev/null | awk '{print $1}')"
    [ "$_sha_antes" = "$_sha_depois" ] \
        && t_ok "dose F29: a segunda passada é NO-OP (idempotente — o sha casa, inclusive o reconcile do nofile e o cinto do environment.d)" \
        || t_fail "dose F29: a idempotência" "os papeis mudaram na segunda dose"
    # (7) v160 — A MÃO DO DONO É TABU: um nofile PERSONALIZADO no
    # gerenciador de usuário (valor que a casa nunca escreveu) não é
    # tocado pela dose — o reconcile só veste o carimbo da casa
    printf '[Manager]\nDefaultLimitNOFILE=4096:8192\n' \
        > "$DOSE/etc/systemd/user.conf.d/50-elite-nofile.conf"
    _dose
    grep -q 'DefaultLimitNOFILE=4096:8192' "$DOSE/etc/systemd/user.conf.d/50-elite-nofile.conf" 2>/dev/null \
        && t_ok "dose F29-b2 v160: o nofile do dono divergente fica INTOCADO (o reconcile veste SÓ o carimbo da casa)" \
        || t_fail "dose F29-b2 v160: a mão do dono" "a dose pisou o arquivo personalizado"
fi

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase59.txt"
[ "$FAIL_COUNT" = 0 ]
