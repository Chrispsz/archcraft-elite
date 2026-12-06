#!/usr/bin/env bash
# tests/phases/45-rig-home.sh — FASE 4.5 · O JUIZ DE RECONCILIAÇÃO DA HOME (F28-J)
# ══════════════════════════════════════════════════════════════════════════
# A REGRA ZERO da missão 1.0-148: a migração dos rigs vivos tem de ser
# provada ANTES do build — idempotência, backup datado, escrita atômica
# (nenhum tmp órfão no chão) e a GRAMÁTICA de verdade no papel final
# (Center E MoveToCenter → MoveTo x="center" y="center").
#
# O mecanismo: a suíte planta um RIG DE MENTIRA (home falso com o rc.xml
# fossilizado das DUAS lendas) e convoca o MODO `juiz-f28` do
# elite-post-upgrade — a MESMA função `f28_migra_rc` da dose de
# produção, com o portão de uid aberto e o papel/trava sobre $WORK
# (nenhum /var/log do runner é tocado). Depois, perícia forense do
# papel: o sed vestiu? o backup datado existe? a segunda passada é
# no-op? sobrou tmp? o dono do arquivo preservou?
# ══════════════════════════════════════════════════════════════════════════
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 4.5 · RIG DE MENTIRA — a migração F28 provada em carne ──"

POSUP="$REPO/elite/airootfs/usr/local/bin/elite-post-upgrade"

# o juiz precisa de raiz (o posup é o binário do pacote — corre como
# raiz na dose de verdade; sem raiz o ambiente de prova é HONESTO em
# pular, nunca em fingir)
if [ "$(id -u)" != 0 ]; then
    t_skip "rig F28: a migração do rc.xml em carne" "sem raiz no ambiente — o container da CI veste o juízo"
    printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase45.txt"
    exit 0
fi
[ -f "$POSUP" ] || { t_skip "rig F28" "elite-post-upgrade ausente"; printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase45.txt"; exit 0; }

RIG="$WORK/rig-f28"
mkdir -p "$RIG/home/dono/.config/labwc"

# o papel fossilizado: as DUAS lendas (Center de era + MoveToCenter da
# F27) + a gramática canônica + regra pessoal (intocável)
cat >"$RIG/home/dono/.config/labwc/rc.xml" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <windowRules>
    <windowRule identifier="gparted"><action name="Center" /></windowRule>
    <windowRule identifier="pwvucontrol"><action name="MoveToCenter" /></windowRule>
    <windowRule identifier="foot"><action name="MoveTo" x="center" y="center" /></windowRule>
    <windowRule identifier="dono-pessoal"><action name="Maximize" /></windowRule>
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
    bash "$POSUP" juiz-f28 >/dev/null 2>&1

RC_RIG="$RIG/home/dono/.config/labwc/rc.xml"

# (1) a GRAMÁTICA vestiu: nenhum fóssil, o canônico presente, o resto
#     intocado (a regra pessoal e o MoveTo de sempre sobrevivem)
if grep -qE '<action name="(Center|MoveToCenter)"' "$RC_RIG" 2>/dev/null; then
    t_fail "rig F28: os fósseis Center/MoveToCenter migram para MoveTo x=center" \
        "$(grep -nE '<action name="(Center|MoveToCenter)"' "$RC_RIG" | head -2)"
else
    t_ok "rig F28: os fósseis Center/MoveToCenter morreram no papel migrado"
fi
n_canonico="$(grep -c '<action name="MoveTo" x="center" y="center" />' "$RC_RIG" 2>/dev/null)"
n_canonico="${n_canonico:-0}"
if [ "$n_canonico" = "3" ]; then
    t_ok "rig F28: a gramática canônica veste as 3 regras (2 migradas + 1 de sempre)"
else
    t_fail "rig F28: a gramática canônica veste as 3 regras" "achou $n_canonico (esperado 3)"
fi
grep -q '<action name="Maximize" />' "$RC_RIG" 2>/dev/null \
    && t_ok "rig F28: a regra PESSOAL do dono segue intocada (a migração é cirúrgica)" \
    || t_fail "rig F28: a regra pessoal do dono" "a migração tocou o que não era dela"

# (2) o BACKUP DATADO nasceu ao lado
bak="$(ls "$RIG/home/dono/.config/labwc"/rc.xml.bak-elite-f28-* 2>/dev/null | head -1)"
if [ -n "$bak" ] && cmp -s "$bak" "$RIG/rc-original.txt"; then
    t_ok "rig F28: o backup datado nasceu com o papel ORIGINAL de antes"
else
    t_fail "rig F28: o backup datado nasceu com o original" "bak=${bak:-AUSENTE}"
fi

# (3) ESCRITA ATÔMICA: nenhum tmp órfão no chão do rig
_orfaos="$(find "$RIG/home/dono/.config/labwc" -maxdepth 1 -name '.elite-f28.*' 2>/dev/null | head -2 || true)"
if [ -z "$_orfaos" ]; then
    t_ok "rig F28: escrita atômica — nenhum tmp órfão no chão (temp+fsync+rename de verdade)"
else
    t_fail "rig F28: escrita atômica sem tmp órfão" "$_orfaos"
fi
unset _orfaos

# (4) IDEMPOTÊNCIA: a segunda passada é NO-OP (mesma carne, mesmo
#     backup único — nada novo nasce)
cp -p "$RC_RIG" "$RIG/rc-pos-migracao.txt"
env ELITE_JUIZ_HOME="$RIG/home" \
    ELITE_JUIZ_LOCK="$RIG/posup.lock" \
    ELITE_JUIZ_LOG="$RIG/posup.log" \
    bash "$POSUP" juiz-f28 >/dev/null 2>&1
if cmp -s "$RIG/rc-pos-migracao.txt" "$RC_RIG"; then
    t_ok "rig F28: idempotência — a segunda passada é no-op de papel"
else
    t_fail "rig F28: idempotência da segunda passada" "o papel mudou sem ter o que mudar"
fi
n_baks="$(ls "$RIG/home/dono/.config/labwc"/rc.xml.bak-elite-f28-* 2>/dev/null | wc -l)"
if [ "$n_baks" = "1" ]; then
    t_ok "rig F28: o backup é ÚNICO por carimbo (a segunda passada não multiplica fósseis)"
else
    t_fail "rig F28: backup único por carimbo" "achou $n_baks backup(s)"
fi

# (5) a SANITIZAÇÃO dos dock-pins é contrato do NÚCLEO (read_pins pula o
#     launcher-helper — o teste unitário da fase 30 veste a lógica); aqui
#     o contrato de INTEGRIDADE: a migração de rc.xml NÃO toca os pins do
#     dono (a dock continua dona do papel dela)
_pins_intactos="$(grep -c 'hydra_plus' "$RIG/home/dono/.config/elite/dock-pins" 2>/dev/null)"
_pins_intactos="${_pins_intactos:-0}"
if [ "$_pins_intactos" = "1" ]; then
    t_ok "rig F28: os dock-pins do dono seguem intocados pela migração (a sanitização 5→4 é do núcleo da dock — fase 30)"
else
    t_fail "rig F28: dock-pins intocados pela migração de rc.xml" "o papel dos pins mudou de dono"
fi
unset _pins_intactos

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase45.txt"
exit 0
