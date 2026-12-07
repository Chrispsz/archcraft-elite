#!/usr/bin/env bash
# tests/phases/61-caos.sh — FASE 6.1 · O CAOS E A BORDA (F30 · 1.0-150)
# ══════════════════════════════════════════════════════════════════════════
# A rodada de elevação de qualidade (a diretriz do dono: sair do grep
# estático para CONTRATOS COMPORTAMENTAIS de verdade): cada bloco desta
# fase é capaz de FALHAR — o juiz provado que não recusa papel lixo é
# juiz morto (o meta-contrato), o modo que grita na máquina sem hardware
# é modo que acorda o dono à toa, a rajada que duplica comando de banco é
# a lição do dump de 3h50 provada em CARNE.
#
#   A · O META-JUIZ — o craft-audit REJEITA o que é lixo (bem-formado
#       passa · corrompido morre · verbo desconhecido rc 2 · mão nua é
#       pedido de ajuda rc 0): um juiz que não sabe recusar certifica
#       qualquer coisa — os contratos das outras fases dependem disso;
#   B · AS BORDAS DO elite-power — modo inválido rc 2 · máquina SEM
#       cpufreq/GPU (a VM de mentira): a VOZ nomeada rc 3 (nunca
#       silêncio, nunca crash) · restore rc 0 no chão vazio;
#   C · A RAJADA DO MODO (a lição das 20:27 do dossiê, 4× pkexec em
#       2s): QUATRO modos jogo no MESMO instante — um vence, o chão
#       veste UMA vez e o snapshot nasce ÍNTEGRO;
#   D · O ECO DO veste_no (a lição do SMU do dump de 3h50): a segunda
#       aplicação do MESMO perfil NÃO escreve NADA no sysfs (o mtime de
#       cada knob segue PARADO — a rajada high↔auto que acordava o
#       firmware da RDNA3 morre aqui);
#   E · O CAOS DO DEBLOAT WORKER (a lição das 12:02:36/58 do dump de
#       3h50: SEIS pacman -Rns duplicados de dois workers de transações
#       coladas): o worker DE VERDADE (os bytes do heredoc do hook)
#       corre num rig de mentira com pacman de mentira — a rajada de
#       QUATRO workers paralelos vira UMA invocação de remoção no banco
#       (flock + re-checagem de alvos provados no osso), a segunda
#       passada é no-op de banco e o par firefox+iwgtk veste com voz.
# ══════════════════════════════════════════════════════════════════════════
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 6.1 · O CAOS E A BORDA — juiz, voz, rajada e eco em carne ──"

POWER="elite/airootfs/usr/local/bin/elite-power"
POSTRANS="elite/airootfs/usr/local/bin/elite-post-transaction"

# ── A · O META-JUIZ (o juiz que não recusa é juiz morto) ───────────────────
JUDGE_BIN="${ELITE_JUDGE:-}"
if [ -n "$JUDGE_BIN" ] && [ -x "$JUDGE_BIN" ]; then
    CAOS="$WORK/caos"
    rm -rf "$CAOS"; mkdir -p "$CAOS"
    printf '<labwc_config><windowRules></windowRules></labwc_config>\n' >"$CAOS/bom.xml"
    printf '<labwc_config><windowRules>\n' >"$CAOS/lixo.xml" # truncado de propósito

    "$JUDGE_BIN" xml "$CAOS/bom.xml" >/dev/null 2>&1 \
        && t_ok "meta-juiz: o papel BEM-FORMADO passa no craft-audit xml (rc 0)" \
        || t_fail "meta-juiz: o papel bem-formado passa" "o juiz recusou XML válido — os contratos de xml_ok das outras fases são VACUOS"
    "$JUDGE_BIN" xml "$CAOS/lixo.xml" >/dev/null 2>&1 \
        && t_fail "meta-juiz: o papel CORROMPIDO morre no craft-audit xml" "o juiz aceitou XML truncado — todo o juízo de XML da casa é VACUO" \
        || t_ok "meta-juiz: o papel CORROMPIDO morre no craft-audit xml (rc 1 — o juiz sabe recusar)"
    "$JUDGE_BIN" menu "$CAOS/bom.xml" >/dev/null 2>&1 \
        && t_ok "meta-juiz: a gramática do menu aceita papel sem órfão" \
        || t_fail "meta-juiz: a gramática do menu" "recusou papel sem texto órfão"
    "$JUDGE_BIN" verbo-que-nao-existe "$CAOS/bom.xml" >/dev/null 2>&1
    [ "$?" = "2" ] \
        && t_ok "meta-juiz: o verbo DESCONHECIDO é rc 2 nomeado (a voz de uso, nunca o crash)" \
        || t_fail "meta-juiz: o verbo desconhecido" "rc=$? (o contrato do CLI é rc 2)"
    "$JUDGE_BIN" >/dev/null 2>&1
    [ "$?" = "0" ] \
        && t_ok "meta-juiz: a mão nua é PEDIDO DE AJUDA rc 0 (a lição do colecionador do dump de 3h50)" \
        || t_fail "meta-juiz: a mão nua" "a chamada sem verbo tem de responder o mapa com rc 0"
    printf '[Default Applications]\napplication/zip=xarchiver.desktop\n' >"$CAOS/mime.list"
    printf 'chave=valor-sem-secao\n' >"$CAOS/sem-secao.ini"
    "$JUDGE_BIN" ini "$CAOS/mime.list" >/dev/null 2>&1 \
        && t_ok "meta-juiz: o INI com seção passa" \
        || t_fail "meta-juiz: o INI com seção" "recusou INI de verdade"
    "$JUDGE_BIN" ini "$CAOS/sem-secao.ini" >/dev/null 2>&1 \
        && t_fail "meta-juiz: o INI SEM seção morre (a lição E137)" "aceitou INI sem seção nenhuma" \
        || t_ok "meta-juiz: o INI SEM seção morre no juiz (rc 1)"
else
    t_skip "meta-juiz: o craft-audit sabe recusar" "ELITE_JUDGE ausente (sem cargo no ambiente)"
fi

# ── o SANDBOX de raiz falsa (unshare -rm — o padrão das fases 5.5/5.9) ─────
SANDBOX=""
if [ "$(id -u)" = 0 ]; then
    SANDBOX="root"
else
    unshare -rm true 2>/dev/null && SANDBOX="userns"
fi
if [ -z "$SANDBOX" ]; then
    t_skip "caos power: as bordas e a rajada do elite-power" "sem raiz e sem userns no ambiente — o container da CI veste o juízo"
    t_skip "caos debloat: a rajada de workers" "sem raiz e sem userns no ambiente — o container da CI veste o juízo"
fi

# ═══ B+C+D · O elite-power NAS BORDAS E NA RAJADA ═══
if [ -n "$SANDBOX" ] && [ -f "$POWER" ]; then
    RIGS="$WORK/caos-power"
    rm -rf "$RIGS"; mkdir -p "$RIGS"
    run_power() { # run_power <rig> <args...> — o userns SEMPRE (raiz de
        # verdade OU raiz falsa: o galpão ELITE_SYSROOT é o MESMO juízo;
        # a mão nua também é contrato — o $1 ausente não é erro aqui)
        local rig="${1:-/nonexistent-rig}"
        [ "$#" -gt 0 ] && shift
        unshare -rm --propagation private \
            env -i PATH="/usr/bin:/bin" HOME=/root ELITE_SYSROOT="$rig" sh "$POWER" "$@"
    }

    # ── B · AS BORDAS DO CLI E DO CHÃO VAZIO ───────────────────────────────
    # a máquina SEM cpufreq E SEM GPU (a VM de mentira) serve às bordas do
    # CLI e à degradação: a VOZ nomeada rc 3 — nunca crash, nunca silêncio;
    # o restore no chão vazio é rc 0 best-effort de sempre
    VAZIO="$RIGS/vazio"
    mkdir -p "$VAZIO/sys/devices/system/cpu" "$VAZIO/run"
    run_power "$VAZIO" modo esquisito >/dev/null 2>&1
    [ "$?" = "2" ] \
        && t_ok "caos power: o modo INVÁLIDO é rc 2 com voz (nunca silêncio, nunca vestir o chão)" \
        || t_fail "caos power: o modo inválido" "rc=$? (o contrato do uso é rc 2)"
    run_power "$VAZIO" >/dev/null 2>&1
    [ "$?" = "2" ] \
        && t_ok "caos power: a mão nua é rc 2 (o uso nomeado no stderr)" \
        || t_fail "caos power: a mão nua" "rc=$? (a chamada sem verbo tem de recusar)"
    run_power "$VAZIO" set performance >/dev/null 2>&1
    [ "$?" = "2" ] \
        && t_ok "caos power: o set de aridade errada é rc 2 (o legado F5 julgado na porta)" \
        || t_fail "caos power: o set de aridade errada" "rc=$? (o contrato é rc 2)"
    _out="$(run_power "$VAZIO" modo jogo 2>&1)"; _rc=$?
    [ "$_rc" = "3" ] && printf '%s' "$_out" | grep -q 'NADA para vestir' \
        && t_ok "caos power: a máquina SEM hardware veste a VOZ rc 3 (o rc é o que o daemon loga — nunca crash)" \
        || t_fail "caos power: a máquina sem hardware" "rc=$_rc · voz: $(printf '%s' "$_out" | tail -1)"
    _out="$(run_power "$VAZIO" restore 2>&1)"; _rc=$?
    [ "$_rc" = "0" ] \
        && t_ok "caos power: o restore no chão VAZIO é rc 0 (a saída manual degrada com educação)" \
        || t_fail "caos power: o restore no chão vazio" "rc=$_rc · $(printf '%s' "$_out" | tail -1)"
    unset _out _rc

    # ── C · A RAJADA DO MODO (a lição das 20:27 do dossiê) ────────────────
    AMD="$RIGS/amd"
    mkdir -p "$AMD/sys/devices/system/cpu/cpu0/cpufreq" "$AMD/sys/devices/system/cpu/cpufreq" \
             "$AMD/sys/class/drm/card0/device" "$AMD/proc/sys/kernel" "$AMD/run"
    echo amd-pstate-epp      > "$AMD/sys/devices/system/cpu/cpu0/cpufreq/scaling_driver"
    echo schedutil           > "$AMD/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"
    echo balance_performance > "$AMD/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference"
    echo 0                   > "$AMD/sys/devices/system/cpu/cpufreq/boost"
    echo 0x1002              > "$AMD/sys/class/drm/card0/device/vendor"
    echo auto                > "$AMD/sys/class/drm/card0/device/power_dpm_force_performance_level"
    printf '0 BOOTUP_DEFAULT*\n1 3D_FULL_SCREEN\n' > "$AMD/sys/class/drm/card0/device/pp_power_profile_mode"
    echo 1                   > "$AMD/proc/sys/kernel/split_lock_mitigate"

    run_power "$AMD" modo jogo >/dev/null 2>&1
    cp -p "$AMD/run/elite/game-state.json" "$AMD/snapshot-solo.txt" 2>/dev/null || : >"$AMD/snapshot-solo.txt"
    # QUATRO no MESMO instante (a rajada de pkexec do dossiê, agora no osso)
    for _ in 1 2 3 4; do
        unshare -rm --propagation private \
            env -i PATH="/usr/bin:/bin" HOME=/root ELITE_SYSROOT="$AMD" sh "$POWER" modo jogo >/dev/null 2>&1 &
    done
    wait
    _gov="$(cat "$AMD/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor" 2>/dev/null | tr -d '\n')"
    _epp="$(cat "$AMD/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference" 2>/dev/null | tr -d '\n')"
    [ "$_gov" = "performance" ] && [ "$_epp" = "performance" ] \
        && t_ok "caos power: a RAJADA de 4 modos jogo veste UMA vez (o flock da F28 provado em carne)" \
        || t_fail "caos power: a rajada veste" "gov=$_gov epp=$_epp (a corrida pisou no chão)"
    cmp -s "$AMD/snapshot-solo.txt" "$AMD/run/elite/game-state.json" 2>/dev/null \
        && t_ok "caos power: o snapshot nasce ÍNTEGRO na rajada (um escritor só — o papel do primeiro chão)" \
        || t_fail "caos power: o snapshot na rajada" "o papel mudou no meio da corrida"
    unset _gov _epp

    # ── D · O ECO DO veste_no (a lição do SMU do dump de 3h50) ─────────────
    run_power "$AMD" modo balanceado >/dev/null 2>&1
    _mt1="$(stat -c %Y "$AMD/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor" 2>/dev/null)"
    _dpm1="$(stat -c %Y "$AMD/sys/class/drm/card0/device/power_dpm_force_performance_level" 2>/dev/null)"
    sleep 1.1 # o mtime é de SEGUNDO inteiro: o respiro separa as passadas
    run_power "$AMD" modo balanceado >/dev/null 2>&1
    _mt2="$(stat -c %Y "$AMD/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor" 2>/dev/null)"
    _dpm2="$(stat -c %Y "$AMD/sys/class/drm/card0/device/power_dpm_force_performance_level" 2>/dev/null)"
    if [ -n "$_mt1" ] && [ "$_mt1" = "$_mt2" ] && [ -n "$_dpm1" ] && [ "$_dpm1" = "$_dpm2" ]; then
        t_ok "caos power: o ECO do veste_no — a segunda passada NÃO escreve no sysfs (o mtime dos knobs PARADO: a rajada high↔auto do dump nunca acorda o firmware à toa)"
    else
        t_fail "caos power: o eco do veste_no" "governador mtime ${_mt1:-?}→${_mt2:-?} · dpm mtime ${_dpm1:-?}→${_dpm2:-?} (a escrita redundante voltou)"
    fi
    unset _mt1 _mt2 _dpm1 _dpm2
fi

# ═══ E · O CAOS DO DEBLOAT WORKER (a lição das 12:02:36/58 do dump) ═══
# o worker DE VERDADE: os bytes do heredoc do hook (extraídos do fonte —
# a suíte testa o que o pacman despacha, nunca uma cópia editada)
if [ -f "$POSTRANS" ] && [ -n "$SANDBOX" ]; then
    WCAOS="$WORK/caos-debloat"
    rm -rf "$WCAOS"; mkdir -p "$WCAOS"
    # a extração do heredoc: as linhas ENTRE o cat e o EODEB são o worker
    sed -n '/cat >\/run\/elite-debloat-worker\.sh 2>\/dev\/null <<.EODEB.; then/,/^EODEB$/p' \
        "$POSTRANS" | sed '1d;$d' >"$WCAOS/worker.sh"
    chmod +x "$WCAOS/worker.sh"
    if [ -s "$WCAOS/worker.sh" ] && head -1 "$WCAOS/worker.sh" | grep -q '^#!/bin/sh'; then
        t_ok "caos debloat: o worker DE VERDADE extraído do hook (os bytes que o pacman despacha)"
    else
        t_fail "caos debloat: a extração do worker" "o heredoc do hook não foi achado no fonte (o contrato de extração expirou?)"
    fi

    # o pacman DE MENTIRA com banco de estado (o -Qq julga pelo db; o -Rns
    # remove de verdade e LOGA cada invocação — a prova da rajada)
    STUBS="$WCAOS/stubs"
    mkdir -p "$STUBS"
    cat >"$STUBS/pacman" <<'PSTUB'
#!/bin/sh
DB="$PACMAN_DB"
LOG="$PACMAN_LOG"
case "$1" in
    -Qq)
        [ "$#" -ge 2 ] || exit 1
        grep -qxF "$2" "$DB" 2>/dev/null && exit 0
        exit 1
        ;;
    -Qdtq)
        # o chão de mentira nunca tem órfãos (a prova é da RAJADA, não do censo)
        exit 1
        ;;
    -Rns)
        printf '[%s] RNS %s\n' "$(date '+%T')" "$*" >>"$LOG"
        shift 2 # -Rns --noconfirm fora da frente
        for p in "$@"; do grep -vxF "$p" "$DB" >"$DB.new" 2>/dev/null && mv -f "$DB.new" "$DB"; done
        exit 0
        ;;
    -S)
        printf '[%s] S %s\n' "$(date '+%T')" "$*" >>"$LOG"
        shift 3 # -S --needed --noconfirm fora da frente
        for p in "$@"; do grep -qxF "$p" "$DB" 2>/dev/null || echo "$p" >>"$DB"; done
        exit 0
        ;;
    -Qi)
        echo "Name            : $2"
        echo "Required By     : nenhum"
        exit 0
        ;;
esac
exit 1
PSTUB
    chmod +x "$STUBS/pacman"

    monta_rig() { # monta_rig <rig-dir> — o chão de estado do pacman de mentira
        local rig="$1"
        mkdir -p "$rig/run" "$rig/varpacman" "$rig/varlog"
        printf 'gufw\nufw\nbase\n' >"$rig/varpacman/db.lst" # firefox/iwgtk FALTAM de propósito: o worker veste o par E199/E201
        : >"$rig/varpacman/pacman.log"
    }

    # O SCRIPT INTERNO do sandbox (arquivo de verdade — zero quoting
    # frágil): veste os bind mounts de /run, /var/lib/pacman e /var/log
    # (o padrão da fase de hardware — ZERO toque no chão do runner) e
    # corre os N workers do arguments (a rajada divide o MESMO sandbox:
    # o lock é o MESMO arquivo, como no rig de verdade)
    cat >"$WCAOS/inner.sh" <<'INNER'
#!/bin/bash
# $1 = nº de workers · resto = alvos — ELITE_RIG/ELITE_STUBS/ELITE_WORKER no env
set -u
mkdir -p /var/log 2>/dev/null || true
# o /var/lib/pacman do runner pode EXISTIR (container Arch da CI — o bind
# vaza o galpão de mentira) OU NÃO (sandbox enxuto — o -e do db.lck já é
# falso de graça): os dois chões servem, o worker só LÊ a existência
if [ -d /var/lib/pacman ]; then
    mount --bind "$ELITE_RIG/varpacman" /var/lib/pacman || exit 9
    _montou_pacman=1
fi
mount --bind "$ELITE_RIG/varlog" /var/log || exit 9
mount --bind "$ELITE_RIG/run" /run || exit 9
_n="$1"; shift
for _ in $(seq 1 "$_n"); do
    env -i PATH="$ELITE_STUBS:/usr/bin:/bin" \
        PACMAN_DB="$ELITE_RIG/varpacman/db.lst" \
        PACMAN_LOG="$ELITE_RIG/varpacman/pacman.log" \
        sh "$ELITE_WORKER" "$@" >/dev/null 2>&1 &
done
wait
umount /run 2>/dev/null || true
umount /var/log 2>/dev/null || true
[ "${_montou_pacman:-0}" = 1 ] && umount /var/lib/pacman 2>/dev/null || true
exit 0
INNER
    chmod +x "$WCAOS/inner.sh"

    corre_rig() { # corre_rig <rig> <n-workers> <alvos...>
        local rig="$1" n="$2"; shift 2
        ELITE_RIG="$rig" ELITE_STUBS="$STUBS" ELITE_WORKER="$WCAOS/worker.sh" \
            unshare -rm --propagation private bash "$WCAOS/inner.sh" "$n" "$@"
    }

    # (E1) o worker ÚNICO: uma invocação de remoção, alvos fora do db
    R1="$WCAOS/rig1"; monta_rig "$R1"
    corre_rig "$R1" 1 gufw ufw >/dev/null 2>&1
    _n_rns="$(grep -c ' RNS ' "$R1/varpacman/pacman.log" 2>/dev/null || true)"; _n_rns="${_n_rns:-0}"
    _resto="$(tr '\n' ' ' <"$R1/varpacman/db.lst" 2>/dev/null)"
    if [ "$_n_rns" = "1" ] && ! printf '%s' "$_resto" | grep -q 'gufw' \
       && ! printf '%s' "$_resto" | grep -q 'ufw'; then
        t_ok "caos debloat: o worker ÚNICO remove UMA vez (a invocação atômica de sempre — gufw e ufw fora do db)"
    else
        t_fail "caos debloat: o worker único" "RNS=$_n_rns · db final: $_resto"
    fi
    # o par E199/E201 veste com voz (o firefox+iwgtk de volta ao chão)
    if grep -qxF firefox "$R1/varpacman/db.lst" 2>/dev/null \
       && grep -qxF iwgtk "$R1/varpacman/db.lst" 2>/dev/null; then
        t_ok "caos debloat: o par firefox+iwgtk veste no worker (o navegador da casa nunca falta no rig)"
    else
        t_fail "caos debloat: o par firefox+iwgtk" "$(cat "$R1/varpacman/pacman.log" 2>/dev/null | tr '\n' ' ')"
    fi
    # (E2) a IDEMPOTÊNCIA do worker: a segunda passada não remove NADA
    corre_rig "$R1" 1 gufw ufw >/dev/null 2>&1
    _n_rns2="$(grep -c ' RNS ' "$R1/varpacman/pacman.log" 2>/dev/null || true)"; _n_rns2="${_n_rns2:-0}"
    if [ "$_n_rns2" = "1" ]; then
        t_ok "caos debloat: a segunda passada do worker é NO-OP de banco (a re-checagem F29: alvo morto é alvo morto)"
    else
        t_fail "caos debloat: a idempotência do worker" "RNS total=$_n_rns2 (a segunda passada re-removou)"
    fi
    unset _n_rns _n_rns2 _resto

    # (E3) A RAJADA (a prova capital das 12:02:36/58): QUATRO workers no
    # MESMO instante — o flock serializa, a re-checagem deduplica: UMA
    # invocação de remoção no banco (a era eram SEIS -Rns)
    R2="$WCAOS/rig2"; monta_rig "$R2"
    corre_rig "$R2" 4 gufw ufw >/dev/null 2>&1
    _n_raj="$(grep -c ' RNS ' "$R2/varpacman/pacman.log" 2>/dev/null || true)"; _n_raj="${_n_raj:-0}"
    _n_ff="$(grep ' S ' "$R2/varpacman/pacman.log" 2>/dev/null | grep -c firefox || true)"; _n_ff="${_n_ff:-0}"
    _n_iw="$(grep ' S ' "$R2/varpacman/pacman.log" 2>/dev/null | grep -c iwgtk || true)"; _n_iw="${_n_iw:-0}"
    _db_raj="$(tr '\n' ' ' <"$R2/varpacman/db.lst" 2>/dev/null)"
    if [ "$_n_raj" = "1" ] && [ "$_n_ff" = "1" ] && [ "$_n_iw" = "1" ] \
       && ! printf '%s' "$_db_raj" | grep -q 'gufw' \
       && ! printf '%s' "$_db_raj" | grep -q 'ufw'; then
        t_ok "caos debloat: a RAJADA de 4 workers vira UMA remoção e UM install de cada (o flock + a re-checagem da F29 provados no osso — a era eram SEIS -Rns)"
    else
        t_fail "caos debloat: a rajada de workers" "RNS=$_n_raj · Sfirefox=$_n_ff · Siwgtk=$_n_iw · db final: $_db_raj (a corrida voltou)"
    fi
    # o papel do worker fala (o tlog é a voz da fronteira)
    if [ -s "$R2/varlog/elite-post-transaction.log" ]; then
        t_ok "caos debloat: o worker deixa VOZ no papel (o tlog da fronteira — nada morre calado)"
    else
        t_fail "caos debloat: a voz do worker" "o log do worker não nasceu no rig"
    fi
    unset _n_raj _n_ff _n_iw _db_raj
fi

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase61-caos.txt"
[ "$FAIL_COUNT" = 0 ]
