#!/usr/bin/env bash
# tests/phases/45-rig-home.sh — FASE 4.5 · O JUIZ DE RECONCILIAÇÃO DA HOME (F28-J → F29-J)
# ══════════════════════════════════════════════════════════════════════════
# A REGRA ZERO da missão 1.0-149: a migração dos rigs vivos tem de ser
# provada ANTES do build — idempotência, backup datado, escrita atômica
# (nenhum tmp órfão no chão) e a GRAMÁTICA de verdade no papel final.
#
# F28 (1.0-148): Center E MoveToCenter → MoveTo x="center" y="center".
# F29 (1.0-149): o MoveTo x="center" da F28 era o FÓSSIL SILENCIOSO (o
#   labwc ACEITA e o atoi vira 0,0) — a windowRule centralizadora
#   inteira ARRANCA (o <placement><policy>center</policy> da casa veste
#   TODO toplevel); o MoveTo de PIXELS do dono NUNCA é tocado.
#
# O mecanismo: a suíte planta um RIG DE MENTIRA (home falso com o rc.xml
# fossilizado das TRÊS gerações + a regra pessoal de pixels) e convoca o
# MODO `juiz-f29` do elite-post-upgrade — a MESMA função `f28_migra_rc`
# da dose de produção (F28-a + F29-a), com o portão de uid aberto e o
# papel/trava sobre $WORK. Depois, perícia forense do papel: o fóssil
# morreu? o backup datado existe? a segunda passada é no-op? sobrou tmp?
# o dono do arquivo preservou?
# ══════════════════════════════════════════════════════════════════════════
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 4.5 · RIG DE MENTIRA — as migrações F28+F29 provadas em carne ──"

POSUP="$REPO/elite/airootfs/usr/local/bin/elite-post-upgrade"

# o juiz precisa de raiz (o posup é o binário do pacote — corre como
# raiz na dose de verdade; sem raiz o ambiente de prova é HONESTO em
# pular, nunca em fingir)
if [ "$(id -u)" != 0 ]; then
    t_skip "rig F29: a migração do rc.xml em carne" "sem raiz no ambiente — o container da CI veste o juízo"
    printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase45.txt"
    exit 0
fi
[ -f "$POSUP" ] || { t_skip "rig F29" "elite-post-upgrade ausente"; printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase45.txt"; exit 0; }

RIG="$WORK/rig-f29"
mkdir -p "$RIG/home/dono/.config/labwc"

# o papel fossilizado: as TRÊS gerações (Center de era + MoveToCenter
# da F27 + o MoveTo x=center da F28) + as regras do DONO (a pessoal e
# o MoveTo de PIXELS — intocáveis) + a placement center da casa
cat >"$RIG/home/dono/.config/labwc/rc.xml" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <placement>
    <policy>center</policy>
  </placement>
  <windowRules>
    <windowRule identifier="gparted"><action name="Center" /></windowRule>
    <windowRule identifier="pwvucontrol"><action name="MoveToCenter" /></windowRule>
    <windowRule identifier="foot"><action name="MoveTo" x="center" y="center" /></windowRule>
    <windowRule identifier="elite-daemon-janela"><action name="MoveTo" x="center" y="center" /></windowRule>
    <windowRule identifier="dono-pessoal"><action name="Maximize" /></windowRule>
    <windowRule identifier="dono-pixels"><action name="MoveTo" x="520" y="320" /></windowRule>
  </windowRules>
</labwc_config>
EOF
cp -p "$RIG/home/dono/.config/labwc/rc.xml" "$RIG/rc-original.txt"

# o pins fossilizado do dossiê (a dessincronização 5→4: o helper não é app)
mkdir -p "$RIG/home/dono/.config/elite"
printf '%s\n' '# pins' 'hydra_plus.desktop' 'foot.desktop' 'firefox.desktop' >"$RIG/home/dono/.config/elite/dock-pins"

env ELITE_JUIZ_HOME="$RIG/home" \
    ELITE_JUIZ_LOCK="$RIG/posup.lock" \
    ELITE_JUIZ_LOG="$RIG/posup.log" \
    bash "$POSUP" juiz-f29 >/dev/null 2>&1

RC_RIG="$RIG/home/dono/.config/labwc/rc.xml"

# (1) A GRAMÁTICA DE VERDADE (F29): os fósseis das TRÊS gerações morrem
#     (a F28-a migrou Center/MoveToCenter → MoveTo x=center; a F29-a
#     ARRANCOU a windowRule centralizadora inteira — a placement center
#     da casa veste todo toplevel); a regra pessoal E o MoveTo de
#     PIXELS do dono sobrevivem intocados
if grep -qE '<action name="(Center|MoveToCenter)"' "$RC_RIG" 2>/dev/null; then
    t_fail "rig F29: os fósseis Center/MoveToCenter morrem na migração" \
        "$(grep -nE '<action name="(Center|MoveToCenter)"' "$RC_RIG" | head -2)"
else
    t_ok "rig F29: os fósseis Center/MoveToCenter morreram no papel migrado"
fi
if grep -q 'MoveTo" x="center"' "$RC_RIG" 2>/dev/null; then
    t_fail "rig F29: o MoveTo x=center da F28 (o fóssil silencioso do 0,0) é ARRANCADO" \
        "$(grep -n 'x="center"' "$RC_RIG" | head -2)"
else
    t_ok "rig F29: o fóssil silencioso MoveTo x=center foi arrancado (a windowRule inteira saiu)"
fi
# a placement center da casa segue dona da centralização
grep -q '<policy>center</policy>' "$RC_RIG" 2>/dev/null \
    && t_ok "rig F29: a placement center da casa segue dona da centralização" \
    || t_fail "rig F29: a placement center" "o bloco da casa sumiu"
grep -q '<action name="Maximize" />' "$RC_RIG" 2>/dev/null \
    && t_ok "rig F29: a regra PESSOAL do dono segue intocada (a migração é cirúrgica)" \
    || t_fail "rig F29: a regra pessoal do dono" "a migração tocou o que não era dela"
grep -q '<action name="MoveTo" x="520" y="320" />' "$RC_RIG" 2>/dev/null \
    && t_ok "rig F29: o MoveTo de PIXELS do dono segue intocado (só o acento não-inteiro é fóssil)" \
    || t_fail "rig F29: o MoveTo de pixels do dono" "a arrancada mordeu a regra certa"

# (2) o BACKUP DATADO nasceu ao lado (o da F28-a preserva o ANTES da
#     primeira migração; o da F29-a preserva o ANTES da arrancada)
bak_f28="$(ls "$RIG/home/dono/.config/labwc"/rc.xml.bak-elite-f28-* 2>/dev/null | head -1)"
if [ -n "$bak_f28" ] && cmp -s "$bak_f28" "$RIG/rc-original.txt"; then
    t_ok "rig F29: o backup F28 datado nasceu com o papel ORIGINAL de antes"
else
    t_fail "rig F29: o backup F28 datado nasceu com o original" "bak=${bak_f28:-AUSENTE}"
fi
bak_f29="$(ls "$RIG/home/dono/.config/labwc"/rc.xml.bak-elite-f29-* 2>/dev/null | head -1)"
if [ -n "$bak_f29" ] && grep -q 'x="center"' "$bak_f29" 2>/dev/null; then
    t_ok "rig F29: o backup F29 datado nasceu com o fóssil silencioso AINDA no papel"
else
    t_fail "rig F29: o backup F29 datado" "bak=${bak_f29:-AUSENTE}"
fi

# (3) ESCRITA ATÔMICA: nenhum tmp órfão no chão do rig (nem o da
#     F28-a nem o da F29-a)
_orfaos="$(find "$RIG/home/dono/.config/labwc" -maxdepth 1 -name '.elite-f2*.XXXXXX*' 2>/dev/null | head -2 || true)"
if [ -z "$_orfaos" ]; then
    t_ok "rig F29: escrita atômica — nenhum tmp órfão no chão (temp+fsync+rename de verdade nas DUAS passadas)"
else
    t_fail "rig F29: escrita atômica sem tmp órfão" "$_orfaos"
fi
unset _orfaos

# (4) IDEMPOTÊNCIA: a segunda passada é NO-OP (mesma carne, os
#     backups únicos — nada novo nasce)
cp -p "$RC_RIG" "$RIG/rc-pos-migracao.txt"
env ELITE_JUIZ_HOME="$RIG/home" \
    ELITE_JUIZ_LOCK="$RIG/posup.lock" \
    ELITE_JUIZ_LOG="$RIG/posup.log" \
    bash "$POSUP" juiz-f29 >/dev/null 2>&1
if cmp -s "$RIG/rc-pos-migracao.txt" "$RC_RIG"; then
    t_ok "rig F29: idempotência — a segunda passada é no-op de papel"
else
    t_fail "rig F29: idempotência da segunda passada" "o papel mudou sem ter o que mudar"
fi
n_baks="$(ls "$RIG/home/dono/.config/labwc"/rc.xml.bak-elite-f2*-* 2>/dev/null | wc -l)"
if [ "$n_baks" = "2" ]; then
    t_ok "rig F29: os backups são ÚNICOS por carimbo (a segunda passada não multiplica fósseis)"
else
    t_fail "rig F29: backups únicos por carimbo" "achou $n_baks backup(s) (esperado 2: F28 + F29)"
fi

# (5) a SANITIZAÇÃO dos dock-pins é contrato do NÚCLEO (read_pins pula o
#     launcher-helper — o teste unitário da fase 30 veste a lógica); aqui
#     o contrato de INTEGRIDADE: a migração de rc.xml NÃO toca os pins do
#     dono (a dock continua dona do papel dela)
_pins_intactos="$(grep -c 'hydra_plus' "$RIG/home/dono/.config/elite/dock-pins" 2>/dev/null)"
_pins_intactos="${_pins_intactos:-0}"
if [ "$_pins_intactos" = "1" ]; then
    t_ok "rig F29: os dock-pins do dono seguem intocados pela migração (a sanitização 5→4 é do núcleo da dock — fase 30)"
else
    t_fail "rig F29: dock-pins intocados pela migração de rc.xml" "o papel dos pins mudou de dono"
fi
unset _pins_intactos

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase45.txt"
exit 0
