#!/usr/bin/env bash
# tests/phases/45-rig-home.sh — FASE 4.5 · O JUIZ DE RECONCILIAÇÃO DA HOME (F28-J → F29-J → F30)
# ══════════════════════════════════════════════════════════════════════════
# A REGRA ZERO da missão: a migração dos rigs vivos tem de ser provada
# ANTES do build — idempotência, backup datado, escrita atômica (nenhum
# tmp órfão no chão) e a GRAMÁTICA de verdade no papel final.
#
# F28 (1.0-148): Center E MoveToCenter → MoveTo x="center" y="center".
# F29 (1.0-149): o MoveTo x="center" da F28 era o FÓSSIL SILENCIOSO (o
#   labwc ACEITA e o atoi vira 0,0) — a windowRule centralizadora
#   inteira ARRANCA (o <placement><policy>center</policy> da casa veste
#   TODO toplevel); o MoveTo de PIXELS do dono NUNCA é tocado.
# F30 (1.0-150) — O JUIZ NO PATH DO RIG (a lição do no-op de produção):
#   o craft-audit VIAJA NO PACOTE — todo rig de verdade o tem no PATH —
#   mas o juiz de era NUNCA esteve no PATH do teste, e a migração F28-a
#   rolava de volta NA CARA do juiz semântico (o intermediário MoveTo
#   x=center é o fóssil da F29-a POR DESENHO): a migração inteira era
#   NO-OP em produção desde a 1.0-148. A fase agora veste o juiz de casa
#   NO PATH do rig de mentira — os fósseis morrem COM o juiz olhando.
#
# O mecanismo: a suíte planta um RIG DE MENTIRA (home falso com o rc.xml
# fossilizado das TRÊS gerações + a regra pessoal de pixels) e convoca o
# MODO `juiz-f29` do elite-post-upgrade — a MESMA função `f28_migra_rc`
# da dose de produção (F28-a + F29-a), com o portão de uid aberto e o
# papel/trava sobre $WORK. O SANDBOX é raiz de verdade OU a raiz falsa do
# userns (o posup é o binário do pacote: exige raiz na linha 54 — o
# unshare -rm veste o juízo em qualquer ambiente). Depois, perícia
# forense do papel: o fóssil morreu? o backup datado existe? a segunda
# passada é no-op? sobrou tmp? o papel final casa no parser DE VERDADE?
# ══════════════════════════════════════════════════════════════════════════
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 4.5 · RIG DE MENTIRA — as migrações F28+F29 provadas em carne ──"

POSUP="$REPO/elite/airootfs/usr/local/bin/elite-post-upgrade"

# o sandbox: raiz de verdade OU o userns (o posup exige raiz — o
# unshare -rm veste a raiz falsa; sem nenhum dos dois o pulo é honesto)
SANDBOX=""
if [ "$(id -u)" = 0 ]; then
    SANDBOX="root"
else
    if unshare -rm true 2>/dev/null; then
        SANDBOX="userns"
    else
        t_skip "rig F29: a migração do rc.xml em carne" "sem raiz e sem userns no ambiente — o container da CI veste o juízo"
        printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase45.txt"
        exit 0
    fi
fi
[ -f "$POSUP" ] || { t_skip "rig F29" "elite-post-upgrade ausente"; printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase45.txt"; exit 0; }

# F30 — O JUIZ NO PATH: o pacote entrega o craft-audit a TODO rig — o
# teste de era rodava a migração SEM juiz nenhum no PATH e o no-op de
# produção era invisível. O juiz de casa (pre-buildado pela porteira)
# veste o PATH do rig de mentira; sem juiz a fase roda do mesmo jeito
# (a gramática do xmllint/craft-audit do posup veste o que existe) — mas
# o CONTRATO do papel final pelo parser de verdade pula honesto.
JUIZDIR="$WORK/juiz-bin"
rm -rf "$JUIZDIR"; mkdir -p "$JUIZDIR"
if [ -n "${ELITE_JUDGE:-}" ] && [ -x "$ELITE_JUDGE" ]; then
    cp "$ELITE_JUDGE" "$JUIZDIR/craft-audit" 2>/dev/null || true
fi
tem_juiz=0
[ -x "$JUIZDIR/craft-audit" ] && tem_juiz=1

RIG="$WORK/rig-f29"
rm -rf "$RIG"; mkdir -p "$RIG/home/dono/.config/labwc"

# a corrida da migração no rig (raiz OU userns — o MESMO binário, o
# MESMO papel; o juiz no PATH como no rig de verdade)
migra() { # migra <home-do-rig>
    local mhome="$1"
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" \
            ELITE_JUIZ_HOME="$mhome" \
            ELITE_JUIZ_LOCK="$RIG/posup.lock" \
            ELITE_JUIZ_LOG="$RIG/posup.log" \
            bash "$POSUP" juiz-f29 >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" \
            ELITE_JUIZ_HOME="$mhome" \
            ELITE_JUIZ_LOCK="$RIG/posup.lock" \
            ELITE_JUIZ_LOG="$RIG/posup.log" \
            bash "$POSUP" juiz-f29 >/dev/null 2>&1
    fi
}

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

migra "$RIG/home"

RC_RIG="$RIG/home/dono/.config/labwc/rc.xml"

# (0) F30 — O JUIZ ESTAVA OLHANDO: os fósseis morrem COM o craft-audit
#     no PATH (a regressão capital: a migração de era era NO-OP em
#     produção porque o juiz semântico rejeitava o intermediário da
#     F28-a — o próprio juiz da casa no PATH do rig)
if [ "$tem_juiz" = 1 ]; then
    t_ok "rig F30: o juiz de casa vestiu no PATH do rig (o pacman entrega o craft-audit a TODO rig — o teste de era corria cego)"
else
    t_skip "rig F30: o juiz de casa no PATH do rig" "ELITE_JUDGE ausente (sem cargo no ambiente) — a migração segue julgada pelo papel"
fi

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

# (1b) F30 — O PAPEL FINAL CASA NO PARSER DE VERDADE: toda mutação de
#      XML da casa é provada contra um parser REAL após a escrita (o
#      grep de era jurava o papel sem lê-lo como XML)
xml_ok "rig F30: o papel migrado casa no parser de verdade (bem-formado DE VERDADE)" "$RC_RIG"
if [ "$tem_juiz" = 1 ]; then
    if "$JUIZDIR/craft-audit" labwc-actions "$RC_RIG" >/dev/null 2>&1; then
        t_ok "rig F30: o papel migrado casa no juiz SEMÂNTICO (labwc-actions CLEAN — nenhum 'Invalid action' de produção)"
    else
        t_fail "rig F30: o papel final casa no juiz semântico" "$("$JUIZDIR/craft-audit" labwc-actions "$RC_RIG" 2>&1 | head -3 | tr '\n' ' ')"
    fi
else
    t_skip "rig F30: o juiz semântico do papel final" "ELITE_JUDGE ausente no ambiente"
fi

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
migra "$RIG/home"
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

# ═══ F30 — O RIG CORROMPIDO: o rc.xml TRUNCADO (o editor que morreu no
#      meio do arquivo) com o fóssil DENTRO — o mecanismo de
#      backup/rollback devolve o papel ÍNTEGRO byte a byte (a migração
#      NUNCA é desculpa para perder o arquivo do dono: os juízes da casa
#      recusam o papel quebrado e o backup fala). SEM juiz nenhum no
#      ambiente (nem craft-audit nem xmllint) o posup não tem como
#      recusar o papel — o pulo é honesto, nunca o veredito falso ═══
if [ "$tem_juiz" != 1 ] && ! command -v xmllint >/dev/null 2>&1; then
    t_skip "rig F30: o rc.xml corrompido pelo rollback" "sem juiz no ambiente (nem craft-audit nem xmllint) a recusa não é provável aqui"
else
    RIGC="$WORK/rig-f29-corrompido"
    rm -rf "$RIGC"; mkdir -p "$RIGC/home/dono/.config/labwc"
    printf '%s\n' \
        '<?xml version="1.0" encoding="UTF-8"?>' \
        '<labwc_config>' \
        '  <windowRules>' \
        '    <windowRule identifier="foot"><action name="MoveTo" x="center" y="center" /></windowRule>' \
        '    <windowRule identifier="dono-pixels"><action name="Maximize" /></windowRule>' \
        >"$RIGC/home/dono/.config/labwc/rc.xml" # truncado DE PROPÓSITO: sem </windowRules></labwc_config>
    cp -p "$RIGC/home/dono/.config/labwc/rc.xml" "$RIGC/rc-corrompido-original.txt"
    migra "$RIGC/home"
    RCC="$RIGC/home/dono/.config/labwc/rc.xml"
    if cmp -s "$RCC" "$RIGC/rc-corrompido-original.txt"; then
        t_ok "rig F30: o rc.xml CORROMPIDO volta ÍNTEGRO byte a byte (o juiz recusa o papel quebrado e o backup restaura — zero perda do dono)"
    else
        t_fail "rig F30: o rc.xml corrompido preservado íntegro" \
            "o papel mudou num arquivo que os juízes devolvem: $(diff "$RIGC/rc-corrompido-original.txt" "$RCC" 2>/dev/null | head -3 | tr '\n' ' ')"
    fi
    _orfaos_c="$(find "$RIGC/home/dono/.config/labwc" -maxdepth 1 -name '.elite-f2*.XXXXXX*' 2>/dev/null | head -2 || true)"
    if [ -z "$_orfaos_c" ]; then
        t_ok "rig F30: o caso corrompido não deixa tmp órfão no chão"
    else
        t_fail "rig F30: tmp órfão no caso corrompido" "$_orfaos_c"
    fi
    unset _orfaos_c
fi

# ═════════════════════════════════════════════════════════════════════
# F31 — OS RIGS DA FRENTE 31 (o dump-elite-150 em carne de mentira)
# ═════════════════════════════════════════════════════════════════════

# (F31-a) A PORTA ALARGADA: o rig com os fósseis PARCIAIS (o x="center"
#         SOZINHO e o y="center" com pixels no x — a porta de era exigia
#         o par x E y e o parcial seguia vivo pelo resto dos dias)
RIGP="$WORK/rig-f31-parcial"
rm -rf "$RIGP"; mkdir -p "$RIGP/home/dono/.config/labwc"
cat >"$RIGP/home/dono/.config/labwc/rc.xml" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <windowRules>
    <windowRule identifier="so-x"><action name="MoveTo" x="center" /></windowRule>
    <windowRule identifier="so-y"><action name="MoveTo" y="center" /></windowRule>
    <windowRule identifier="trocado"><action name="MoveTo" y="center" x="120" /></windowRule>
    <windowRule identifier="dono-pixels"><action name="MoveTo" x="520" y="320" /></windowRule>
  </windowRules>
</labwc_config>
EOF
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" \
        ELITE_JUIZ_HOME="$RIGP/home" \
        ELITE_JUIZ_LOCK="$RIG/posup.lock" \
        ELITE_JUIZ_LOG="$RIG/posup.log" \
        bash "$POSUP" juiz-f29 >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" \
        ELITE_JUIZ_HOME="$RIGP/home" \
        ELITE_JUIZ_LOCK="$RIG/posup.lock" \
        ELITE_JUIZ_LOG="$RIG/posup.log" \
        bash "$POSUP" juiz-f29 >/dev/null 2>&1
fi
RCP="$RIGP/home/dono/.config/labwc/rc.xml"
if grep -q '[xy]="center"' "$RCP" 2>/dev/null; then
    t_fail "rig F31: o acento em QUALQUER eixo morre (a porta alargada — x sozinho, y sozinho, ordem trocada)" \
        "$(grep -n '[xy]="center"' "$RCP" | head -2)"
else
    t_ok "rig F31: os fósseis PARCIAIS morreram (x-only · y-only · ordem trocada — a porta alargada da F31)"
fi
grep -q '<action name="MoveTo" x="520" y="320" />' "$RCP" 2>/dev/null \
    && t_ok "rig F31: o MoveTo de PIXELS do dono sobrevive à porta alargada (o acento é a assinatura, não o gesto)" \
    || t_fail "rig F31: o MoveTo de pixels sobrevive à alargada" "a porta mordeu a regra do dono"
xml_ok "rig F31: o papel da porta alargada casa no parser" "$RCP"
unset RIGP RCP

# (F31-b → v153/F33) O ENVIRONMENT VESTE O CAMINHO ABSOLUTO DO USUÁRIO
#         (o juiz-f31: a linha LITERAL de era vira o $HOME DELE
#         expandido — a regra da v153: NENHUM environment(5) carrega
#         til; o arquivo do dono sem o marcador da casa segue INTOCÍVEL)
RIGE="$WORK/rig-f31-env"
rm -rf "$RIGE"; mkdir -p "$RIGE/home/dono/.config/labwc" "$RIGE/home/outro/.config/labwc"
printf '%s\n' \
    '# Archcraft ELITE · ambiente da sessão labwc (v2.5.0)' \
    'XDG_DATA_DIRS=/usr/local/share:/usr/share:/var/lib/flatpak/exports/share' \
    'GDK_BACKEND=wayland' \
    >"$RIGE/home/dono/.config/labwc/environment"
cp -p "$RIGE/home/dono/.config/labwc/environment" "$RIGE/env-original.txt"
# o environment do OUTRO home: PERSONALIZADO (sem o marcador da casa)
printf '%s\n' \
    '# o meu ambiente' \
    'XDG_DATA_DIRS=/eu/decido' \
    >"$RIGE/home/outro/.config/labwc/environment"
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" \
        ELITE_JUIZ_HOME="$RIGE/home" \
        ELITE_JUIZ_LOCK="$RIG/posup.lock" \
        ELITE_JUIZ_LOG="$RIG/posup.log" \
        bash "$POSUP" juiz-f31 >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" \
        ELITE_JUIZ_HOME="$RIGE/home" \
        ELITE_JUIZ_LOCK="$RIG/posup.lock" \
        ELITE_JUIZ_LOG="$RIG/posup.log" \
        bash "$POSUP" juiz-f31 >/dev/null 2>&1
fi
ENVD="$RIGE/home/dono/.config/labwc/environment"
if grep -q "^XDG_DATA_DIRS=$RIGE/home/dono/.local/share/flatpak/exports/share:" "$ENVD" 2>/dev/null; then
    t_ok "rig v153: o CAMINHO ABSOLUTO de flatpak --user vestiu a linha XDG_DATA_DIRS (zero til — o labwc lê o caminho já expandido, TODO app GTK vê os ícones)"
else
    t_fail "rig v153: o environment veste o caminho absoluto do flatpak --user" "$(grep 'XDG_DATA_DIRS' "$ENVD" 2>/dev/null | head -1)"
fi
grep -q '^XDG_DATA_DIRS=~' "$ENVD" 2>/dev/null \
    && t_fail "rig v153: o til literal NÃO mora no environment migrado (a regra invulnerável)" "$(grep -n 'XDG_DATA_DIRS=~' "$ENVD")" \
    || t_ok "rig v153: zero til literal no papel migrado (a regra invulnerável da v153)"
# o resto do arquivo do dono sobrevive (GDK_BACKEND intacto)
grep -q '^GDK_BACKEND=wayland$' "$ENVD" 2>/dev/null \
    && t_ok "rig F31: o resto do environment do dono segue intocado (a migração é UMA linha)" \
    || t_fail "rig F31: o resto do environment" "a migração tocou o que não era dela"
# o backup datado nasce ao lado
[ -n "$(ls "$RIGE/home/dono/.config/labwc"/environment.bak-elite-f33-* 2>/dev/null | head -1)" ] \
    && t_ok "rig v153: o backup datado do environment nasceu ao lado (a gramática de sempre — o carimbo da frente 33)" \
    || t_fail "rig v153: o backup do environment" "nenhum .bak-elite-f33-* no chão"
# o PERSONALIZADO é intocável (sem marcador da casa = mão do dono)
if grep -q '^XDG_DATA_DIRS=/eu/decido$' "$RIGE/home/outro/.config/labwc/environment" 2>/dev/null; then
    t_ok "rig F31: o environment PERSONALIZADO segue intocável (o marcador é a senha — a lei do domínio)"
else
    t_fail "rig F31: o environment personalizado intocado" "a migração vestiu o papel do dono sem a senha"
fi
# a segunda passada é NO-OP (idempotente: nenhum backup novo)
_bak_n="$(ls "$RIGE/home/dono/.config/labwc"/environment.bak-elite-f33-* 2>/dev/null | wc -l)"
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" \
        ELITE_JUIZ_HOME="$RIGE/home" \
        ELITE_JUIZ_LOCK="$RIG/posup.lock" \
        ELITE_JUIZ_LOG="$RIG/posup.log" \
        bash "$POSUP" juiz-f31 >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" \
        ELITE_JUIZ_HOME="$RIGE/home" \
        ELITE_JUIZ_LOCK="$RIG/posup.lock" \
        ELITE_JUIZ_LOG="$RIG/posup.log" \
        bash "$POSUP" juiz-f31 >/dev/null 2>&1
fi
_bak_n2="$(ls "$RIGE/home/dono/.config/labwc"/environment.bak-elite-f33-* 2>/dev/null | wc -l)"
if [ "$_bak_n" = "$_bak_n2" ]; then
    t_ok "rig F31: a segunda passada do environment é NO-OP (zero backup novo — idempotência de lei)"
else
    t_fail "rig F31: a segunda passada é no-op" "nasceu backup novo na re-migração ($_bak_n → $_bak_n2)"
fi
unset RIGE ENVD _bak_n _bak_n2

# ═══ F34 → v156 (1.0-156) · O RIG DO SELETOR UNIVERSAL (o juiz-f34: o
#         W-v DE CASA morre com o cliphist, a tecla XF86PowerOff nasce
#         com o elite-select power DENTRO do sh -c do fecho universal;
#         o W-v REBATIZADO pelo dono sobrevive, o rc.xml sem nenhum dos
#         dois é INTOCÁVEL, o papel que não parseia no juiz NÃO veste,
#         e o cinto do logind veste o HandlePowerKey=ignore absent-only
#         no galpão de mentira) ═══════════════════════════════════
RIGF="$WORK/rig-f34"
rm -rf "$RIGF"
mkdir -p "$RIGF/home/dono/.config/labwc" "$RIGF/home/outro/.config/labwc" \
         "$RIGF/home/quebrado/.config/labwc" "$RIGF/home/rebatizado/.config/labwc" \
         "$RIGF/sys/usr/local/share/elite/logind" "$RIGF/sys/etc/systemd/logind.conf.d"
# o rc.xml de era: o pipe do clipboard no W-v e NENHUMA tecla de energia
printf '%s\n' \
    '<?xml version="1.0" encoding="UTF-8"?>' \
    '<labwc_config>' \
    '  <keyboard>' \
    '    <keybind key="W-l">' \
    '      <action name="Execute" command="craft-lock" />' \
    '    </keybind>' \
    '    <!-- ===== Clipboard (F34): o historiador de era ===== -->' \
    '    <keybind key="W-v">' \
    "      <action name=\"Execute\" command=\"sh -c 'cliphist list | craft-pick -T Clipboard | cliphist decode | wl-copy'\" />" \
    '    </keybind>' \
    '    <keybind key="W-a">' \
    '      <action name="Execute" command="craft-apps" />' \
    '    </keybind>' \
    '  </keyboard>' \
    '</labwc_config>' \
    >"$RIGF/home/dono/.config/labwc/rc.xml"
cp -p "$RIGF/home/dono/.config/labwc/rc.xml" "$RIGF/rc-de-era.txt"
# o rc.xml que já fala a tecla de energia e NÃO carrega W-v: CONVERGIDO,
# domínio do dono, INTOCÁVEL
printf '%s\n' \
    '<?xml version="1.0" encoding="UTF-8"?>' \
    '<labwc_config><keyboard>' \
    "    <keybind key=\"XF86PowerOff\"><action name=\"Execute\" command=\"exec elite-select power\" /></keybind>" \
    '  </keyboard></labwc_config>' \
    >"$RIGF/home/outro/.config/labwc/rc.xml"
cp -p "$RIGF/home/outro/.config/labwc/rc.xml" "$RIGF/rc-outro.txt"
# o rc.xml QUEBRADO de era (o editor que morreu): o juiz NÃO pode vestir
printf '%s\n' \
    '<?xml version="1.0" encoding="UTF-8"?>' \
    '<labwc_config><keyboard>' \
    "    <keybind key=\"W-v\"><action name=\"Execute\" command=\"sh -c 'cliphist list | craft-pick -T Clipboard'\" />" \
    '  </keyboard>' \
    >"$RIGF/home/quebrado/.config/labwc/rc.xml"
cp -p "$RIGF/home/quebrado/.config/labwc/rc.xml" "$RIGF/rc-quebrado.txt"
# o rc.xml com o W-v REBATIZADO pelo dono (a tecla virou OUTRO comando —
# sem nenhum verbo de clipboard da casa): o bloco é DELE e FICA
printf '%s\n' \
    '<?xml version="1.0" encoding="UTF-8"?>' \
    '<labwc_config><keyboard>' \
    '    <keybind key="W-l">' \
    '      <action name="Execute" command="craft-lock" />' \
    '    </keybind>' \
    '    <keybind key="W-v">' \
    '      <action name="Execute" command="foot -e htop" />' \
    '    </keybind>' \
    '  </keyboard></labwc_config>' \
    >"$RIGF/home/rebatizado/.config/labwc/rc.xml"
cp -p "$RIGF/home/rebatizado/.config/labwc/rc.xml" "$RIGF/rc-rebatizado.txt"
# o rc.xml da ERA F34 (o rig que JÁ vestiu a dose de era): o W-v da casa
# E o XF86PowerOff com o WRAPPER sh -c que a forense do dump-v155 MATOU —
# a tecla renova para o command DIRETO no mesmo gesto que ceifa o W-v
mkdir -p "$RIGF/home/wrapper/.config/labwc"
printf '%s\n' \
    '<?xml version="1.0" encoding="UTF-8"?>' \
    '<labwc_config>' \
    '  <keyboard>' \
    '    <keybind key="W-l">' \
    '      <action name="Execute" command="craft-lock" />' \
    '    </keybind>' \
    '    <!-- ===== Clipboard (F34): o historiador de era ===== -->' \
    '    <keybind key="W-v">' \
    "      <action name=\"Execute\" command=\"sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec elite-select clipboard'\" />" \
    '    </keybind>' \
    '    <keybind key="XF86PowerOff">' \
    "      <action name=\"Execute\" command=\"sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec elite-select power'\" />" \
    '    </keybind>' \
    '  </keyboard>' \
    '</labwc_config>' \
    >"$RIGF/home/wrapper/.config/labwc/rc.xml"
cp -p "$RIGF/home/wrapper/.config/labwc/rc.xml" "$RIGF/rc-wrapper-de-era.txt"
# o mestre do cinto do logind no galpão + o drop-in que o dono já veste
cp -p "$REPO/elite/airootfs/usr/local/share/elite/logind/99-elite-power-key.conf" \
    "$RIGF/sys/usr/local/share/elite/logind/99-elite-power-key.conf"
printf '%s\n' '[Login]' 'HandlePowerKey=ignore' 'LidSwitchIgnoreMask=1' \
    >"$RIGF/sys/etc/systemd/logind.conf.d/99-elite-power-key.conf"
cp -p "$RIGF/sys/etc/systemd/logind.conf.d/99-elite-power-key.conf" "$RIGF/logind-dono.txt"

f34_migra() { # a corrida do juiz-f34 (raiz OU userns — o MESMO binário)
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" \
            ELITE_JUIZ_HOME="$RIGF/home" \
            ELITE_JUIZ_LOCK="$RIG/posup.lock" \
            ELITE_JUIZ_LOG="$RIG/posup.log" \
            ELITE_SYSROOT="$RIGF/sys" \
            bash "$POSUP" juiz-f34 >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" \
            ELITE_JUIZ_HOME="$RIGF/home" \
            ELITE_JUIZ_LOCK="$RIG/posup.lock" \
            ELITE_JUIZ_LOG="$RIG/posup.log" \
            ELITE_SYSROOT="$RIGF/sys" \
            bash "$POSUP" juiz-f34 >/dev/null 2>&1
    fi
}
f34_migra
RCF="$RIGF/home/dono/.config/labwc/rc.xml"

# (1) o W-v DE CASA morre inteiro (o historiador de clipboard aposentou)
if grep -q 'key="W-v"' "$RCF" 2>/dev/null; then
    t_fail "rig v156: o keybind W-v MORREU no rc.xml migrado (o cliphist aposentou com o fechamento)" "$(grep -n 'W-v' -A1 "$RCF" | head -3)"
else
    t_ok "rig v156: o keybind W-v MORREU no rc.xml migrado (a tecla volta livre — o pipe de era, o craft-pick e o elite-select clipboard são TODOS da casa)"
fi
grep -q -- 'craft-pick -T Clipboard' "$RCF" 2>/dev/null \
    && t_fail "rig v156: o pipe de era do clipboard MORREU no rc.xml migrado" "$(grep -n 'craft-pick' "$RCF")" \
    || t_ok "rig v156: o pipe de era do clipboard MORREU no rc.xml migrado"
grep -q '=====+ Clipboard' "$RCF" 2>/dev/null \
    && t_fail "rig v156: o comentário de cabeçalho do W-v desceu junto (o comentário de um bloco morto mente ao leitor)" "$(grep -n 'Clipboard' "$RCF" | head -2)" \
    || t_ok "rig v156: o comentário de cabeçalho do W-v desceu junto (a lápide F12 de sempre)"
# (2) a tecla de energia nasce DEPOIS do fecho do W-l (dentro de <keyboard>)
_nk_antes="$(grep -c '<keybind ' "$RIGF/rc-de-era.txt")"
_nk_depois="$(grep -c '<keybind ' "$RCF")"
_nf_depois="$(grep -c '</keybind>' "$RCF")"
_linha_wl="$(grep -n 'command="craft-lock"' "$RCF" | cut -d: -f1)"
_linha_pow="$(grep -n 'key="XF86PowerOff"' "$RCF" | cut -d: -f1)"
_linha_fecho="$(sed -n "$((_linha_wl + 1))p" "$RCF")"
if [ "$_nk_depois" = "$_nk_antes" ] && [ "$_nf_depois" = "$_nk_depois" ] \
   && [ -n "$_linha_pow" ] && [ "$_linha_pow" -gt "$_linha_wl" ] \
   && [ "$(printf '%s' "$_linha_fecho" | tr -d ' \t')" = "</keybind>" ] \
   && grep -qF '<action name="Execute" command="elite-select power" />' "$RCF"; then
    t_ok "rig v156: a tecla XF86PowerOff NASCE com o elite-select power DIRETO (v156 — a execução direta é a lei: o parser do labwc recebe o argv puro; o W-v morreu, fechado DEPOIS do </keybind> do W-l)"
else
    t_fail "rig v156: a tecla de energia no rc.xml migrado" "keybinds $_nk_antes→$_nk_depois · fechos $_nf_depois · W-l:$_linha_wl power:$_linha_pow"
fi
unset _nk_antes _nk_depois _nf_depois _linha_wl _linha_pow _linha_fecho
# (2b) v156 — O RENOVO DA TECLA DE ERA: o rig da F34 (W-v + power COM
#      wrapper) ceifa o W-v E renova a action para o command DIRETO —
#      o wrapper sh -c que a forense do dump-v155 matou não sobrevive
RCW="$RIGF/home/wrapper/.config/labwc/rc.xml"
if ! grep -q 'key="W-v"' "$RCW" 2>/dev/null \
   && grep -qF '<action name="Execute" command="elite-select power" />' "$RCW" 2>/dev/null \
   && ! grep -q 'elite-daemon overlays' "$RCW" 2>/dev/null \
   && grep -q 'key="XF86PowerOff"' "$RCW" 2>/dev/null; then
    t_ok "rig v156: a tecla XF86PowerOff DE ERA RENOVA para o elite-select power DIRETO (o wrapper sh -c morre com o W-v no mesmo gesto — a forense do dump-v155)"
else
    t_fail "rig v156: o renovo da tecla de energia de era" "$(grep -n 'XF86PowerOff\|W-v\|overlays' "$RCW" | head -4)"
fi
xml_ok "rig v156: o papel renovado do rig de era casa no parser" "$RCW"
# o comentário de UMA linha do W-v desceu inteiro e o papel NÃO foi
# decapitado (a era do engolidor: o --> na MESMA linha travava o
# consumidor e o resto do rc.xml do dono morria junto)
if ! grep -q '===== Clipboard' "$RCW" 2>/dev/null \
   && grep -q '</labwc_config>' "$RCW" 2>/dev/null \
   && grep -q '</keyboard>' "$RCW" 2>/dev/null \
   && grep -q 'command="craft-lock"' "$RCW" 2>/dev/null; then
    t_ok "rig v156: o comentário de UMA linha do W-v desceu E o papel segue ÍNTEGRO até o </labwc_config> (o engoidor de era decapitava o arquivo)"
else
    t_fail "rig v156: a integridade do papel após a ceifa do comentário" "$(tail -3 "$RCW")"
fi
[ -f "$RIGF/home/wrapper/.config/labwc/rc.xml.bak-elite-f34" ] \
    && cmp -s "$RIGF/home/wrapper/.config/labwc/rc.xml.bak-elite-f34" "$RIGF/rc-wrapper-de-era.txt" \
    && t_ok "rig v156: o backup do renovo nasce ao lado com o papel de era" \
    || t_fail "rig v156: o backup do renovo" "rc.xml.bak-elite-f34 ausente ou diferente"
unset RCW
# (3) o resto do dono sobrevive e o papel parseia no juiz
grep -q 'command="craft-apps"' "$RCF" 2>/dev/null \
    && t_ok "rig v156: o resto do rc.xml do dono segue intocado (o W-a do gaveta)" \
    || t_fail "rig v156: o resto do rc.xml" "a migração tocou o que não era dela"
xml_ok "rig v156: o papel migrado casa no parser" "$RCF"
# (4) o backup ao lado e nenhum tmp órfão
[ -f "$RIGF/home/dono/.config/labwc/rc.xml.bak-elite-f34" ] \
    && cmp -s "$RIGF/home/dono/.config/labwc/rc.xml.bak-elite-f34" "$RIGF/rc-de-era.txt" \
    && t_ok "rig v156: o backup .bak-elite-f34 nasceu ao lado com o papel de era (a gramática de sempre)" \
    || t_fail "rig v156: o backup do rc.xml" "rc.xml.bak-elite-f34 ausente ou diferente do original"
[ -z "$(ls -a "$RIGF/home/dono/.config/labwc"/.elite-f34.* 2>/dev/null | head -1)" ] \
    && t_ok "rig v156: nenhum tmp .elite-f34.* órfão no chão (escrita atômica)" \
    || t_fail "rig v156: tmp órfão" "$(ls -a "$RIGF/home/dono/.config/labwc"/.elite-f34.* 2>/dev/null)"
# (5) o rc.xml CONVERGIDO (tecla presente, W-v ausente) é INTOCÁVEL (sem backup)
cmp -s "$RIGF/home/outro/.config/labwc/rc.xml" "$RIGF/rc-outro.txt" \
    && [ ! -e "$RIGF/home/outro/.config/labwc/rc.xml.bak-elite-f34" ] \
    && t_ok "rig v156: o rc.xml CONVERGIDO (XF86PowerOff sem W-v) é INTOCÁVEL (o grep-gate — sem backup novo)" \
    || t_fail "rig v156: o rc.xml convergido intocado" "a migração vestiu o papel do dono sem precisar"
# (5b) o W-v REBATIZADO pelo dono (outro comando) SOBREVIVE — e a tecla
#     de energia que falta nasce do mesmo gesto (o poder da casa veste,
#     a tecla pessoal fica)
if grep -qF '<action name="Execute" command="foot -e htop" />' "$RIGF/home/rebatizado/.config/labwc/rc.xml" 2>/dev/null \
   && grep -q 'key="W-v"' "$RIGF/home/rebatizado/.config/labwc/rc.xml" \
   && grep -q 'key="XF86PowerOff"' "$RIGF/home/rebatizado/.config/labwc/rc.xml"; then
    t_ok "rig v156: o W-v REBATIZADO pelo dono sobrevive (o miolo sem verbo de clipboard é DELE — a régua grep de sempre) E o XF86PowerOff ausente nasce no mesmo gesto"
else
    t_fail "rig v156: o W-v do dono intocado" "a migração ceifou a tecla que o dono vestiu com OUTRO comando (ou não vestiu a energia que faltava)"
fi
# (6) o papel QUEBRADO não veste (o juiz do XML antes do papel — sem
#     juiz nenhum no chão o contrato pula honesto)
if command -v xmllint >/dev/null 2>&1 || [ "$tem_juiz" = 1 ]; then
    cmp -s "$RIGF/home/quebrado/.config/labwc/rc.xml" "$RIGF/rc-quebrado.txt" \
        && t_ok "rig v156: o rc.xml que NÃO parseia segue de pé (o juiz recusa — nada veste por cima)" \
        || t_fail "rig v156: o papel quebrado intocado" "o juiz deixou o papel ruim vestir"
else
    t_skip "rig v156: o rc.xml quebrado intocado" "sem xmllint e sem craft-audit no ambiente — o juiz do papel não existe aqui"
fi
# (7) a segunda passada é NO-OP (idempotência: byte a byte)
cp -p "$RCF" "$RIGF/rc-migrado.txt"
f34_migra
cmp -s "$RCF" "$RIGF/rc-migrado.txt" \
    && t_ok "rig v156: a segunda passada é NO-OP (byte a byte — idempotência de lei)" \
    || t_fail "rig v156: a segunda passada é no-op" "o rc.xml mudou na re-migração"
# (8) o cinto do logind: o drop-in nasce do MESTRE absent-only
if [ -f "$RIGF/sys/etc/systemd/logind.conf.d/99-elite-power-key.conf" ] \
   && cmp -s "$RIGF/sys/etc/systemd/logind.conf.d/99-elite-power-key.conf" "$RIGF/logind-dono.txt"; then
    t_ok "rig F34: o drop-in do logind que o dono já veste é INTOCÁVEL (absent-only — a mão dele vence)"
else
    t_fail "rig F34: o drop-in do logind do dono intocado" "o cinto sobrescreveu o drop-in presente"
fi
# um home SEM o cinto: o galpão de mentira veste o HandlePowerKey=ignore
mkdir -p "$RIGF/sys2/usr/local/share/elite/logind"
cp -p "$REPO/elite/airootfs/usr/local/share/elite/logind/99-elite-power-key.conf" \
    "$RIGF/sys2/usr/local/share/elite/logind/"
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIGF/sys2/none" \
        ELITE_JUIZ_LOG="$RIG/posup.log" ELITE_JUIZ_LOCK="$RIG/posup.lock" ELITE_SYSROOT="$RIGF/sys2" \
        bash "$POSUP" juiz-f34 >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIGF/sys2/none" \
        ELITE_JUIZ_LOG="$RIG/posup.log" ELITE_JUIZ_LOCK="$RIG/posup.lock" ELITE_SYSROOT="$RIGF/sys2" \
        bash "$POSUP" juiz-f34 >/dev/null 2>&1
fi
if [ -f "$RIGF/sys2/etc/systemd/logind.conf.d/99-elite-power-key.conf" ] \
   && grep -q '^HandlePowerKey=ignore$' "$RIGF/sys2/etc/systemd/logind.conf.d/99-elite-power-key.conf" \
   && [ "$(stat -c %a "$RIGF/sys2/etc/systemd/logind.conf.d/99-elite-power-key.conf")" = 644 ]; then
    t_ok "rig F34: o drop-in HandlePowerKey=ignore NASCE do mestre no rig sem ele (modo 644 — a tecla de energia volta ao compositor)"
else
    t_fail "rig F34: o cinto do logind veste o rig sem o drop-in" "$RIGF/sys2/etc/systemd/logind.conf.d"
fi
# o tlog da migração tem VOZ
grep -q 'v156: rc.xml do uid juiz MIGRADO' "$RIG/posup.log" 2>/dev/null \
    && t_ok "rig v156: a migração do rc.xml tem voz no papel do post-upgrade" \
    || t_fail "rig v156: a voz da migração" "nenhum 'v156: rc.xml ... MIGRADO' no log"
unset RIGF RCF

# ═══ v156 (1.0-156) · O RIG DO VOL (o juiz-v156vol: as teclas de volume
#         de ERA — o sh -c do swayosd-client com a queda honesta wpctl, a
#         assinatura da casa da F35 — renovam para o elite-select vol
#         DIRETO; o CONVERGIDO é intocado, o papel QUEBRADO não veste,
#         o backup nasce ao lado e a segunda passada é NO-OP) ═════════
RIGV="$WORK/rig-v156vol"
rm -rf "$RIGV"
mkdir -p "$RIGV/home/dono/.config/labwc" "$RIGV/home/convergido/.config/labwc" \
         "$RIGV/home/quebrado/.config/labwc"
# o rc.xml de era: as SEIS teclas de volume com o wrapper swayosd-client
printf '%s\n' \
    '<?xml version="1.0" encoding="UTF-8"?>' \
    '<labwc_config><keyboard>' \
    '    <keybind key="C-A-Up">' \
    "      <action name=\"Execute\" command=\"sh -c 'swayosd-client --output-volume raise || wpctl set-volume -l 1.5 @DEFAULT_AUDIO_SINK@ 5%+'\" />" \
    '    </keybind>' \
    '    <keybind key="C-A-Down">' \
    "      <action name=\"Execute\" command=\"sh -c 'swayosd-client --output-volume lower || wpctl set-volume -l 1.5 @DEFAULT_AUDIO_SINK@ 5%-'\" />" \
    '    </keybind>' \
    '    <keybind key="W-S-m">' \
    "      <action name=\"Execute\" command=\"sh -c 'swayosd-client --output-volume mute-toggle || wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle'\" />" \
    '    </keybind>' \
    '    <keybind key="XF86AudioRaiseVolume">' \
    "      <action name=\"Execute\" command=\"sh -c 'swayosd-client --output-volume raise || wpctl set-volume -l 1.5 @DEFAULT_AUDIO_SINK@ 5%+'\" />" \
    '    </keybind>' \
    '    <keybind key="XF86AudioLowerVolume">' \
    "      <action name=\"Execute\" command=\"sh -c 'swayosd-client --output-volume lower || wpctl set-volume -l 1.5 @DEFAULT_AUDIO_SINK@ 5%-'\" />" \
    '    </keybind>' \
    '    <keybind key="XF86AudioMute">' \
    "      <action name=\"Execute\" command=\"sh -c 'swayosd-client --output-volume mute-toggle || wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle'\" />" \
    '    </keybind>' \
    '  </keyboard></labwc_config>' \
    >"$RIGV/home/dono/.config/labwc/rc.xml"
cp -p "$RIGV/home/dono/.config/labwc/rc.xml" "$RIGV/rc-de-era.txt"
# o CONVERGIDO (já veste elite-select vol): INTOCÁVEL
printf '%s\n' \
    '<?xml version="1.0" encoding="UTF-8"?>' \
    '<labwc_config><keyboard>' \
    '    <keybind key="XF86AudioRaiseVolume">' \
    '      <action name="Execute" command="elite-select vol raise" />' \
    '    </keybind>' \
    '  </keyboard></labwc_config>' \
    >"$RIGV/home/convergido/.config/labwc/rc.xml"
cp -p "$RIGV/home/convergido/.config/labwc/rc.xml" "$RIGV/rc-convergido.txt"
# o QUEBRADO (o juiz recusa)
printf '%s\n' \
    '<?xml version="1.0" encoding="UTF-8"?>' \
    '<labwc_config><keyboard>' \
    "    <keybind key=\"XF86AudioRaiseVolume\"><action name=\"Execute\" command=\"sh -c 'swayosd-client --output-volume raise || wpctl set-volume -l 1.5 @DEFAULT_AUDIO_SINK@ 5%+'\" />" \
    '  </keyboard>' \
    >"$RIGV/home/quebrado/.config/labwc/rc.xml"
cp -p "$RIGV/home/quebrado/.config/labwc/rc.xml" "$RIGV/rc-quebrado.txt"

v156vol_migra() { # a corrida do juiz-v156vol (raiz OU userns — o MESMO binário)
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" \
            ELITE_JUIZ_HOME="$RIGV/home" \
            ELITE_JUIZ_LOCK="$RIG/posup.lock" \
            ELITE_JUIZ_LOG="$RIG/posup.log" \
            bash "$POSUP" juiz-v156vol >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" \
            ELITE_JUIZ_HOME="$RIGV/home" \
            ELITE_JUIZ_LOCK="$RIG/posup.lock" \
            ELITE_JUIZ_LOG="$RIG/posup.log" \
            bash "$POSUP" juiz-v156vol >/dev/null 2>&1
    fi
}
v156vol_migra
RCVO="$RIGV/home/dono/.config/labwc/rc.xml"
if ! grep -q 'swayosd-client --output-volume' "$RCVO" 2>/dev/null \
   && grep -qF '<action name="Execute" command="elite-select vol raise" />' "$RCVO" \
   && grep -qF '<action name="Execute" command="elite-select vol lower" />' "$RCVO" \
   && grep -qF '<action name="Execute" command="elite-select vol mute" />' "$RCVO"; then
    t_ok "rig v156vol: as SEIS teclas de volume renovam para o elite-select vol DIRETO (o wpctl mora DENTRO do verbo e o craft-osd narra o nome da saída — a tecla do dono com OUTRO comando segue)"
else
    t_fail "rig v156vol: o renovo das teclas de volume" "$(grep -n 'output-volume\|elite-select vol' "$RCVO" | head -4)"
fi
xml_ok "rig v156vol: o papel renovado casa no parser" "$RCVO"
cmp -s "$RIGV/home/convergido/.config/labwc/rc.xml" "$RIGV/rc-convergido.txt" \
    && [ ! -e "$RIGV/home/convergido/.config/labwc/rc.xml.bak-elite-v156vol" ] \
    && t_ok "rig v156vol: o rc.xml CONVERGIDO é INTOCÁVEL (o grep-gate — sem backup novo)" \
    || t_fail "rig v156vol: o convergido intocado" "a migração vestiu sem precisar"
if command -v xmllint >/dev/null 2>&1 || [ "${tem_juiz:-0}" = 1 ]; then
    cmp -s "$RIGV/home/quebrado/.config/labwc/rc.xml" "$RIGV/rc-quebrado.txt" \
        && t_ok "rig v156vol: o papel QUEBRADO segue de pé (o juiz recusa — nada veste por cima)" \
        || t_fail "rig v156vol: o papel quebrado intocado" "o juiz deixou vestir"
else
    t_skip "rig v156vol: o papel quebrado intocado" "sem juiz de XML no ambiente"
fi
[ -f "$RIGV/home/dono/.config/labwc/rc.xml.bak-elite-v156vol" ] \
    && cmp -s "$RIGV/home/dono/.config/labwc/rc.xml.bak-elite-v156vol" "$RIGV/rc-de-era.txt" \
    && t_ok "rig v156vol: o backup .bak-elite-v156vol nasce ao lado com o papel de era" \
    || t_fail "rig v156vol: o backup" "ausente ou diferente do original"
cp -p "$RCVO" "$RIGV/rc-migrado.txt"
v156vol_migra
cmp -s "$RCVO" "$RIGV/rc-migrado.txt" \
    && t_ok "rig v156vol: a segunda passada é NO-OP (byte a byte — idempotência de lei)" \
    || t_fail "rig v156vol: a segunda passada é no-op" "o rc.xml mudou na re-migração"
unset RIGV RCVO

# ═══ v174 (1.0-174 · PR #17) · O RIG DE PAPEL DO SELETOR (o audio-out
#         DELEGA ao mixer nativo pwvucontrol — pavucontrol de queda — e
#         o vol segue wpctl+OSD; os bins de mentira no PATH; a porteira
#         cobra a delegação em carne) ═════════════════════════════════
if command -v python3 >/dev/null 2>&1; then
    RIGP="$WORK/rig-select"
    rm -rf "$RIGP"
    mkdir -p "$RIGP/bin" "$RIGP/bin-vazio"
    SELBIN="$REPO/elite/airootfs/usr/local/bin/elite-select"
    # o pwvucontrol de mentira: LOGA a abertura (a prova da delegação)
    cat >"$RIGP/bin/pwvucontrol" <<'EOF'
#!/bin/sh
printf 'pwvucontrol aberto\n' >>"$(dirname "$0")/../mixer.log"
exit 0
EOF
    # o pavucontrol de mentira: a QUEDA honesta quando o principal falta
    cat >"$RIGP/bin/pavucontrol" <<'EOF'
#!/bin/sh
printf 'pavucontrol aberto\n' >>"$(dirname "$0")/../mixer.log"
exit 0
EOF
    # o pactl de mentira: o CONTADOR prova ZERO leituras de lista no
    # audio-out (o seletor de sinks de era morreu com a delegação)
    cat >"$RIGP/bin/pactl" <<'EOF'
#!/bin/sh
case "$*" in
    "-f json list sinks")
        CNT="$(dirname "$0")/../conta"
        n=0; [ -f "$CNT" ] && n=$(cat "$CNT" 2>/dev/null)
        n=$((n + 1)); printf '%s' "$n" >"$CNT"
        printf '[{"index":0,"name":"alsa_output.PCH.analog","description":"Starship/Matisse HD Audio Controller"},{"index":1,"name":"bluez_output.HB200.5C","description":"HB200"}]'
        ;;
    "get-default-sink") printf 'alsa_output.PCH.analog\n' ;;
    *) : ;;
esac
exit 0
EOF
    # o wpctl de mentira: a verdade do volume (0.45; [MUTED] sob a flag)
    cat >"$RIGP/bin/wpctl" <<'EOF'
#!/bin/sh
case "$*" in
    "get-volume @DEFAULT_AUDIO_SINK@")
        if [ -f "$(dirname "$0")/../mudo" ]; then
            printf 'Volume: 0.45 [MUTED]\n'
        else
            printf 'Volume: 0.45\n'
        fi
        ;;
    "set-volume"*|"set-mute"*) printf 'wpctl %s\n' "$*" >>"$(dirname "$0")/../wpctl.log" ;;
    *) : ;;
esac
exit 0
EOF
    # o craft-osd de mentira: LOGA o texto (a prova do narrado)
    cat >"$RIGP/bin/craft-osd" <<'EOF'
#!/bin/sh
printf 'osd %s\n' "$*" >>"$(dirname "$0")/../osd.log"
exit 0
EOF
    chmod 755 "$RIGP"/bin/pwvucontrol "$RIGP"/bin/pavucontrol \
        "$RIGP"/bin/pactl "$RIGP"/bin/wpctl "$RIGP"/bin/craft-osd

    # (1) a DELEGAÇÃO: audio-out abre o mixer nativo pwvucontrol
    rm -f "$RIGP/mixer.log" "$RIGP/conta"
    PATH="$RIGP/bin:$PATH" PACTL="$RIGP/bin/pactl" WPCTL="$RIGP/bin/wpctl" \
        CRAFTOSD="$RIGP/bin/craft-osd" bash "$SELBIN" audio-out >/dev/null 2>&1
    if grep -q 'pwvucontrol aberto' "$RIGP/mixer.log" 2>/dev/null; then
        t_ok "rig papel v174: audio-out abre o MIXER NATIVO pwvucontrol (a delegação do PR #17 em carne)"
    else
        t_fail "rig papel: a delegação do audio-out" "$(cat "$RIGP/mixer.log" 2>/dev/null)"
    fi
    # (2) ZERO leituras de sinks (o seletor próprio morreu — sem lista,
    #     sem polling de A2DP: o mixer é o dono da escolha agora)
    if [ ! -f "$RIGP/conta" ]; then
        t_ok "rig papel v174: audio-out NÃO lê a lista de sinks (zero polling de A2DP — o pwvucontrol é o dono da escolha)"
    else
        t_fail "rig papel: o no-BT sem polling" "leituras: $(cat "$RIGP/conta" 2>/dev/null)"
    fi
    # (3) a QUEDA honesta: sem pwvucontrol, o pavucontrol veste
    rm -f "$RIGP/mixer.log" "$RIGP/conta"
    mkdir -p "$RIGP/bin-so-pavu"
    cp "$RIGP/bin/pavucontrol" "$RIGP/bin-so-pavu/pavucontrol"
    PATH="$RIGP/bin-so-pavu:$PATH" bash "$SELBIN" audio-out >/dev/null 2>&1
    if grep -q 'pavucontrol aberto' "$RIGP/mixer.log" 2>/dev/null; then
        t_ok "rig papel v174: sem pwvucontrol a QUEDA é o pavucontrol (o mixer segue abrindo)"
    else
        t_fail "rig papel: a queda do audio-out" "$(cat "$RIGP/mixer.log" 2>/dev/null)"
    fi
    # (4) a RECUSA honesta: nenhum mixer no chão é rc=1 COM VOZ (o bash
    #     ABSOLUTO veste a carcaça — o PATH vazio é só do command -v)
    _rc_sel=0
    _voz_sel="$(PATH="$RIGP/bin-vazio" /bin/bash "$SELBIN" audio-out 2>&1 >/dev/null)" || _rc_sel=$?
    if [ "$_rc_sel" = 1 ] && printf '%s' "$_voz_sel" | grep -q 'pwvucontrol e pavucontrol não estão instalados'; then
        t_ok "rig papel v174: sem mixer nenhum a recusa é honesta (rc=1 com a voz no stderr — nada abre em silêncio)"
    else
        t_fail "rig papel: a recusa do audio-out" "rc=$_rc_sel · voz: $_voz_sel"
    fi
    unset _rc_sel _voz_sel
    # (5) o vol raise: o wpctl veste E o OSD narra o nome junto ao percentual
    #     (o volume SEGUE do seletor — só a escolha de saída delegou)
    rm -f "$RIGP/wpctl.log" "$RIGP/osd.log" "$RIGP/conta" "$RIGP/mudo" "$RIGP/mixer.log"
    WPCTL="$RIGP/bin/wpctl" PACTL="$RIGP/bin/pactl" CRAFTOSD="$RIGP/bin/craft-osd" \
        bash "$SELBIN" vol raise >/dev/null 2>&1
    if grep -q 'wpctl set-volume -l 1.5 @DEFAULT_AUDIO_SINK@ 5%+' "$RIGP/wpctl.log" 2>/dev/null \
       && grep -q 'Starship/Matisse HD Audio Controller · 45%' "$RIGP/osd.log" 2>/dev/null; then
        t_ok "rig papel: o vol raise veste o wpctl E o craft-osd narra o nome curto junto ao percentual (o volume tem nome)"
    else
        t_fail "rig papel: o OSD do vol" "wpctl: $(cat "$RIGP/wpctl.log" 2>/dev/null) · osd: $(cat "$RIGP/osd.log" 2>/dev/null)"
    fi
    # (6) o vol mute: o OSD narra o mudo com o ícone calado
    rm -f "$RIGP/wpctl.log" "$RIGP/osd.log"
    : >"$RIGP/mudo"
    WPCTL="$RIGP/bin/wpctl" PACTL="$RIGP/bin/pactl" CRAFTOSD="$RIGP/bin/craft-osd" \
        bash "$SELBIN" vol mute >/dev/null 2>&1
    if grep -q 'wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle' "$RIGP/wpctl.log" 2>/dev/null \
       && grep -q '· mudo' "$RIGP/osd.log" 2>/dev/null \
       && grep -q 'audio-volume-muted-symbolic' "$RIGP/osd.log" 2>/dev/null; then
        t_ok "rig papel: o vol mute veste o toggle E o OSD narra o mudo com o ícone calado"
    else
        t_fail "rig papel: o OSD do mudo" "wpctl: $(cat "$RIGP/wpctl.log" 2>/dev/null) · osd: $(cat "$RIGP/osd.log" 2>/dev/null)"
    fi
    unset RIGP SELBIN
else
    t_skip "rig papel: o seletor no rig de mentira" "sem python3 no ambiente — o parse da casa não corre aqui"
fi

# ══════════════════════════════════════════════════════════════════════════
# F35 (1.0-155) → v156 — A BASE HÍBRIDA NO rc.xml VIVO: o papel de ERA (as
# DUAS windowRules dos jogos com serverDecoration, o brilho a 10%, o pactl
# nas teclas, o touchpad sem regra, sem as teclas Fn) migra pela porta
# `juiz-f35` da dose de produção; o dono (o W-a, o XF86PowerOff e uma
# windowRule pessoal) sobrevive; o papel final parseia; o backup
# .bak-elite-f35 nasce ao lado; a segunda passada é no-op BYTE a BYTE.
# v156: as teclas Fn NASCEM DIRETAS (zero wrapper sh -c — a forense do
# dump-v155 matou o intermediário inteiro) E o rig da F35 VESTIDA renova
# as teclas de era no mesmo gesto.
# ══════════════════════════════════════════════════════════════════════════
RIG35="$WORK/rig-f35"
rm -rf "$RIG35"; mkdir -p "$RIG35/home/dono/.config/labwc"
cat >"$RIG35/home/dono/.config/labwc/rc.xml" <<'RC35ERA'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <libinput>
    <device category="default">
      <tap>yes</tap>
    </device>
  </libinput>
  <keyboard>
    <keybind key="W-a">
      <action name="Execute" command="craft-apps" />
    </keybind>
    <keybind key="XF86PowerOff">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec elite-select power'" />
    </keybind>
    <keybind key="XF86AudioRaiseVolume">
      <action name="Execute" command="sh -c 'swayosd-client --output-volume raise || pactl set-sink-volume @DEFAULT_SINK@ +5%'" />
    </keybind>
    <keybind key="XF86MonBrightnessUp">
      <action name="Execute" command="sh -c 'swayosd-client --brightness +10% || brightnessctl set +10%'" />
    </keybind>
    <keybind key="XF86MonBrightnessDown">
      <action name="Execute" command="sh -c 'swayosd-client --brightness -10% || brightnessctl set 10%-'" />
    </keybind>
  </keyboard>
  <windowRules>
    <windowRule identifier="dono-pessoal"><action name="Maximize" /></windowRule>
    <windowRule identifier="steam_app_*" serverDecoration="yes" ignoreConfigureRequest="yes" />
    <windowRule identifier="*.exe" serverDecoration="yes" ignoreConfigureRequest="yes" />
    <windowRule identifier="imv*" serverDecoration="yes" />
  </windowRules>
</labwc_config>
RC35ERA
cp -p "$RIG35/home/dono/.config/labwc/rc.xml" "$RIG35/rc-de-era.txt"
RC35="$RIG35/home/dono/.config/labwc/rc.xml"
# o rc.xml da ERA F35 VESTIDA (o rig que JÁ recebeu a dose de era): as
# teclas Fn nascem COM O WRAPPER sh -c que a forense do dump-v155 MATOU
# — o renovo v156 veste o command DIRETO sem tocar o resto do dono
mkdir -p "$RIG35/home/fn-era/.config/labwc"
cat >"$RIG35/home/fn-era/.config/labwc/rc.xml" <<'RC35FN'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <keyboard>
    <keybind key="XF86MonBrightnessDown">
      <action name="Execute" command="sh -c 'swayosd-client --brightness -5% || brightnessctl set 5%-'" />
    </keybind>
    <keybind key="XF86TouchpadToggle">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec elite-touchpad toggle'" />
    </keybind>
    <keybind key="XF86WLAN">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec elite-daemon radio'" />
    </keybind>
    <keybind key="W-d">
      <action name="Execute" command="craft-apps" />
    </keybind>
  </keyboard>
</labwc_config>
RC35FN
cp -p "$RIG35/home/fn-era/.config/labwc/rc.xml" "$RIG35/rc-fn-de-era.txt"
f35_migra() { # f35_migra <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG35/home" \
            ELITE_JUIZ_LOCK="$RIG/posup35.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-f35 >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG35/home" \
            ELITE_JUIZ_LOCK="$RIG/posup35.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-f35 >/dev/null 2>&1
    fi
}
f35_migra "$RIG/posup35.log"
# (1) as regras dos jogos: sem a moldura, com o ToggleFullscreen
if ! grep -q 'serverDecoration="yes" ignoreConfigureRequest' "$RC35" 2>/dev/null \
   && grep -qF '<windowRule identifier="steam_app_*" ignoreConfigureRequest="yes"><action name="ToggleFullscreen" /></windowRule>' "$RC35" \
   && grep -qF '<windowRule identifier="*.exe" ignoreConfigureRequest="yes"><action name="ToggleFullscreen" /></windowRule>' "$RC35"; then
    t_ok "rig F35: as windowRules dos jogos perdem o serverDecoration e ganham o ToggleFullscreen (o jogo nasce em tela cheia)"
else
    t_fail "rig F35: as windowRules dos jogos no rc.xml migrado" "$(grep -n 'steam_app\|\*\.exe' "$RC35" | head -3)"
fi
# a moldura do imv é da casa e segue (a regra dos VISUALIZADORES não é dos jogos)
grep -qF '<windowRule identifier="imv*" serverDecoration="yes" />' "$RC35" 2>/dev/null \
    && t_ok "rig F35: a moldura do imv segue de pé (só as regras dos JOGOS mudam)" \
    || t_fail "rig F35: a regra do imv" "a migração tocou a moldura dos visualizadores"
# (2) as teclas: o wpctl, o brilho 5% e as duas teclas Fn novas
if grep -qF 'wpctl set-volume -l 1.5 @DEFAULT_AUDIO_SINK@ 5%+' "$RC35" 2>/dev/null \
   && ! grep -q 'pactl set-' "$RC35" 2>/dev/null; then
    t_ok "rig F35: o pactl de era cede ao wpctl na tecla do volume"
else
    t_fail "rig F35: o wpctl na tecla do volume" "$(grep -n 'XF86AudioRaiseVolume' -A1 "$RC35" | tail -1)"
fi
if grep -qF 'brightnessctl set +5%' "$RC35" && grep -qF 'brightnessctl set 5%-' "$RC35" \
   && grep -q '<keybind key="XF86TouchpadToggle">' "$RC35" \
   && grep -qF '<action name="Execute" command="elite-touchpad toggle" />' "$RC35" \
   && grep -q '<keybind key="XF86WLAN">' "$RC35" \
   && grep -qF '<action name="Execute" command="elite-daemon radio" />' "$RC35"; then
    t_ok "rig F35→v156: o brilho 5% e as teclas XF86TouchpadToggle/XF86WLAN nascem DIRETAS no rc.xml do rig (a execução direta é a lei — zero wrapper)"
else
    t_fail "rig F35→v156: as teclas Fn do notebook" "$(grep -n 'XF86MonBrightness\|XF86Touchpad\|XF86WLAN' "$RC35" | head -4)"
fi
# (2b) v156 — O RENOVO DAS TECLAS Fn DE ERA: o rig da F35 vestida troca
#      o wrapper sh -c pelo command DIRETO (a tecla do dono com OUTRO
#      comando é dele e segue — o renovo só casa o wrapper DA CASA)
RC35F="$RIG35/home/fn-era/.config/labwc/rc.xml"
if grep -qF '<action name="Execute" command="elite-touchpad toggle" />' "$RC35F" \
   && grep -qF '<action name="Execute" command="elite-daemon radio" />' "$RC35F" \
   && ! grep -q 'elite-daemon overlays' "$RC35F" \
   && grep -qF 'command="craft-apps"' "$RC35F" \
   && grep -qF 'swayosd-client --brightness -5%' "$RC35F" \
   && [ "$(grep -c '<keybind ' "$RC35F")" = 4 ]; then
    t_ok "rig F35→v156: as teclas Fn DE ERA RENOVAM para o command DIRETO (o wrapper morre, o W-d e o brilho do dono seguem, NENHUMA tecla duplicada)"
else
    t_fail "rig F35→v156: o renovo das teclas Fn de era" "$(grep -n 'Execute\|keybind' "$RC35F" | head -8)"
fi
xml_ok "rig F35→v156: o papel renovado das teclas Fn casa no parser" "$RC35F"
if [ -f "$RIG35/home/fn-era/.config/labwc/rc.xml.bak-elite-f35" ] \
   && cmp -s "$RIG35/home/fn-era/.config/labwc/rc.xml.bak-elite-f35" "$RIG35/rc-fn-de-era.txt"; then
    t_ok "rig F35→v156: o backup do renovo das teclas Fn nasce ao lado com o papel de era"
else
    t_fail "rig F35→v156: o backup do renovo das teclas Fn" "rc.xml.bak-elite-f35 ausente ou diferente"
fi
unset RC35F
# as teclas nascem DEPOIS do fecho do brilho desce (dentro do <keyboard>)
_nk="$(grep -c '</keybind>' "$RC35")"; _nkab="$(grep -c '<keybind ' "$RC35")"
_lbd="$(grep -n 'key="XF86MonBrightnessDown"' "$RC35" | cut -d: -f1)"
_ltp="$(grep -n 'key="XF86TouchpadToggle"' "$RC35" | cut -d: -f1)"
_lkb="$(grep -n '</keyboard>' "$RC35" | cut -d: -f1)"
if [ "$_nk" = "$_nkab" ] && [ "$_nk" = 7 ] && [ -n "$_ltp" ] && [ "$_ltp" -gt "${_lbd:-0}" ] && [ "$_ltp" -lt "${_lkb:-0}" ]; then
    t_ok "rig F35: as teclas novas fecham DENTRO do <keyboard> (7 keybinds, 7 fechos)"
else
    t_fail "rig F35: o lugar das teclas novas" "keybinds $_nkab/fechos $_nk · brilho:$_lbd touchpad:$_ltp keyboard:$_lkb"
fi
# (3) o touchpad ganha a regra própria; o ponteiro default do dono segue
if grep -qF '<device category="touchpad">' "$RC35" && grep -qF '<naturalScroll>yes</naturalScroll>' "$RC35" \
   && grep -qF '<device category="default">' "$RC35" && grep -qF '<tap>yes</tap>' "$RC35" \
   && [ "$(grep -c '<device category="touchpad">' "$RC35")" = 1 ]; then
    t_ok "rig F35: o touchpad veste a categoria própria (UMA vez) e o ponteiro default do dono segue"
else
    t_fail "rig F35: o libinput migrado" "$(grep -n 'device category' "$RC35")"
fi
# (4) o resto do dono sobrevive e o papel parseia
if grep -qF 'command="craft-apps"' "$RC35" \
   && grep -qF '<windowRule identifier="dono-pessoal"><action name="Maximize" /></windowRule>' "$RC35" \
   && grep -qF 'exec elite-select power' "$RC35"; then
    t_ok "rig F35: o resto do rc.xml do dono segue intocado (o W-a, a regra pessoal e o XF86PowerOff)"
else
    t_fail "rig F35: o resto do rc.xml" "a migração tocou o que não era dela"
fi
xml_ok "rig F35: o papel migrado casa no parser" "$RC35"
# (5) o backup, nenhum tmp órfão, a segunda passada NO-OP e a voz
if [ -f "$RIG35/home/dono/.config/labwc/rc.xml.bak-elite-f35" ] \
   && cmp -s "$RIG35/home/dono/.config/labwc/rc.xml.bak-elite-f35" "$RIG35/rc-de-era.txt"; then
    t_ok "rig F35: o backup .bak-elite-f35 nasceu ao lado com o papel de era"
else
    t_fail "rig F35: o backup do rc.xml" "rc.xml.bak-elite-f35 ausente ou diferente do original"
fi
if [ -z "$(ls -a "$RIG35/home/dono/.config/labwc"/.elite-f35.* 2>/dev/null | head -1)" ]; then
    t_ok "rig F35: nenhum tmp .elite-f35.* órfão no chão (escrita atômica)"
else
    t_fail "rig F35: tmp órfão" "$(ls -a "$RIG35/home/dono/.config/labwc"/.elite-f35.* 2>/dev/null)"
fi
cp -p "$RC35" "$RIG35/rc-migrado.txt"
f35_migra "$RIG/posup35b.log"
if cmp -s "$RC35" "$RIG35/rc-migrado.txt"; then
    t_ok "rig F35: a segunda passada é NO-OP (byte a byte — idempotência de lei)"
else
    t_fail "rig F35: a segunda passada é no-op" "o rc.xml mudou na re-migração"
fi
if grep -q 'F35: rc.xml do uid juiz MIGRADO' "$RIG/posup35.log" 2>/dev/null; then
    t_ok "rig F35: a migração tem voz no papel do post-upgrade"
else
    t_fail "rig F35: a voz da migração" "nenhum 'F35: rc.xml ... MIGRADO' no log"
fi
if grep -q 'juiz-f35: concluído' "$RIG/posup35b.log" 2>/dev/null \
   && ! grep -q 'F35: rc.xml do uid juiz MIGRADO' "$RIG/posup35b.log" 2>/dev/null; then
    t_ok "rig F35: a porta juiz-f35 existe na dose de produção e o já migrado é INTOCÁVEL (sem voz de migração)"
else
    t_fail "rig F35: a porta juiz-f35" "o modo não concluiu ou vestiu de novo no log da segunda passada"
fi
unset RIG35 RC35 _nk _nkab _lbd _ltp _lkb

# ══════════════════════════════════════════════════════════════════════════
# v156 (1.0-156) — A CEIFA DO CLIPHIST NO RIG VIVO: o home de ERA (o
# watcher `wl-paste --watch cliphist store` no autostart, a poda do DB e
# o trio cliphist-prune do user manager com o symlink do
# timers.target.wants) migra pela porta `juiz-v156` da dose de produção;
# o resto do autostart do dono sobrevive; o papel final parseia no
# sh -n; o backup .bak-elite-v156 nasce ao lado; a segunda passada é
# no-op BYTE a BYTE; e o home LIMPO é intocado.
# ══════════════════════════════════════════════════════════════════════════
RIGV="$WORK/rig-v156"
rm -rf "$RIGV"; mkdir -p "$RIGV/home/dono/.config/labwc" \
    "$RIGV/home/dono/.config/systemd/user/timers.target.wants" \
    "$RIGV/home/limpo/.config/labwc"
cat >"$RIGV/home/dono/.config/labwc/autostart" <<'ASV156'
#!/bin/sh
# o arranque de era (v1.6.2): o historiador de clipboard no frame 0
if command -v wl-paste >/dev/null 2>&1 && command -v cliphist >/dev/null 2>&1; then
    cliphist wipe -older-than 720h 2>/dev/null
    wl-paste --watch cliphist store &
fi
# o alicerce de sempre do dono (a migração não toca)
if command -v swaybg >/dev/null 2>&1; then
    swaybg -m fill -c '#000000' >/dev/null 2>&1 &
fi
# ── 9. O TRIO DA SESSÃO NASCE DO USERD (F22) ──────────────────────────────
if [ -x /usr/local/bin/elite-session ]; then
    systemd-run --user --unit=elite-trio /usr/local/bin/elite-session >/dev/null 2>&1 &
fi
ASV156
cp -p "$RIGV/home/dono/.config/labwc/autostart" "$RIGV/as-de-era.txt"
printf '%s\n' \
    '[Unit]' \
    'Description=cliphist: expira histórico do clipboard com mais de 30 dias' \
    '[Service]' \
    'Type=oneshot' \
    'ExecStart=/usr/bin/cliphist wipe -older-than 720h' \
    >"$RIGV/home/dono/.config/systemd/user/cliphist-prune.service"
printf '%s\n' \
    '[Unit]' \
    'Description=cliphist: poda diária' \
    '[Timer]' \
    'OnCalendar=daily' \
    'Persistent=true' \
    >"$RIGV/home/dono/.config/systemd/user/cliphist-prune.timer"
ln -s ../cliphist-prune.timer \
    "$RIGV/home/dono/.config/systemd/user/timers.target.wants/cliphist-prune.timer"
# o home LIMPO (nenhum cliphist em linha ativa): INTOCÁVEL
cat >"$RIGV/home/limpo/.config/labwc/autostart" <<'ASL156'
#!/bin/sh
# o comentário que MENCIONA o cliphist é do dono e fica (linha inativa)
# v156 — o cliphist morreu com o W-v (história da casa)
if command -v swaybg >/dev/null 2>&1; then
    swaybg -m fill -c '#000000' >/dev/null 2>&1 &
fi
ASL156
cp -p "$RIGV/home/limpo/.config/labwc/autostart" "$RIGV/as-limpo.txt"

v156_ceifa() { # v156_ceifa <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIGV/home" \
            ELITE_JUIZ_LOCK="$RIG/posupv156.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v156 >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIGV/home" \
            ELITE_JUIZ_LOCK="$RIG/posupv156.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v156 >/dev/null 2>&1
    fi
}
v156_ceifa "$RIG/posupv156.log"
ASV="$RIGV/home/dono/.config/labwc/autostart"

# (1) o watcher do cliphist saiu INTEIRO (o if, a poda, o wl-paste e o fi)
if grep -vE '^[[:space:]]*(#|$)' "$ASV" 2>/dev/null | grep -q 'cliphist'; then
    t_fail "rig v156: o watcher do cliphist MORREU do autostart vivo (o bloco if→fi inteiro)" "$(grep -n 'cliphist' "$ASV" | head -3)"
else
    t_ok "rig v156: o watcher do cliphist MORREU do autostart vivo (o bloco if→fi inteiro — nenhum fi órfão, o sh -n é o juiz)"
fi
# (2) o resto do dono sobrevive e o papel parseia
if grep -q 'swaybg -m fill' "$ASV" && grep -q 'elite-session' "$ASV" \
   && sh -n "$ASV" 2>/dev/null; then
    t_ok "rig v156: o resto do autostart do dono segue intocado E parseia no sh -n (swaybg + o trio do userd)"
else
    t_fail "rig v156: o resto do autostart" "a ceifa decapitou o que não era dela ou o papel quebrou"
fi
# (3) os fósseis do user manager morreram (service, timer E o symlink)
if [ ! -e "$RIGV/home/dono/.config/systemd/user/cliphist-prune.service" ] \
   && [ ! -e "$RIGV/home/dono/.config/systemd/user/cliphist-prune.timer" ] \
   && [ ! -e "$RIGV/home/dono/.config/systemd/user/timers.target.wants/cliphist-prune.timer" ]; then
    t_ok "rig v156: os fósseis cliphist-prune do user manager morreram (service, timer E o symlink do timers.target.wants)"
else
    t_fail "rig v156: os fósseis do user manager" "sobra cliphist-prune no chão do rig"
fi
# (4) o backup ao lado e nenhum tmp órfão
if [ -f "$ASV.bak-elite-v156" ] && cmp -s "$ASV.bak-elite-v156" "$RIGV/as-de-era.txt"; then
    t_ok "rig v156: o backup .bak-elite-v156 nasceu ao lado com o papel de era"
else
    t_fail "rig v156: o backup do autostart" ".bak-elite-v156 ausente ou diferente do original"
fi
if [ -z "$(ls -a "$RIGV/home/dono/.config/labwc"/.elite-v156.* 2>/dev/null | head -1)" ]; then
    t_ok "rig v156: nenhum tmp .elite-v156.* órfão no chão (escrita atômica)"
else
    t_fail "rig v156: tmp órfão" "$(ls -a "$RIGV/home/dono/.config/labwc"/.elite-v156.* 2>/dev/null)"
fi
# (5) o home LIMPO é INTOCÁVEL (o comentário do dono nunca é cirurgia)
if cmp -s "$RIGV/home/limpo/.config/labwc/autostart" "$RIGV/as-limpo.txt" \
   && [ ! -e "$RIGV/home/limpo/.config/labwc/autostart.bak-elite-v156" ]; then
    t_ok "rig v156: o home LIMPO é INTOCÁVEL (o grep-gate das linhas ATIVAS — o comentário do dono fica)"
else
    t_fail "rig v156: o home limpo intocado" "a ceifa vestiu o autostart que não falava cliphist ativo"
fi
# (6) a segunda passada é NO-OP (idempotência: byte a byte) e a voz existe
cp -p "$ASV" "$RIGV/as-migrado.txt"
v156_ceifa "$RIG/posupv156b.log"
if cmp -s "$ASV" "$RIGV/as-migrado.txt"; then
    t_ok "rig v156: a segunda passada é NO-OP (byte a byte — idempotência de lei)"
else
    t_fail "rig v156: a segunda passada é no-op" "o autostart mudou na re-ceifa"
fi
if grep -q 'v156: autostart do uid juiz CEIFADO' "$RIG/posupv156.log" 2>/dev/null; then
    t_ok "rig v156: a ceifa do autostart tem voz no papel do post-upgrade"
else
    t_fail "rig v156: a voz da ceifa" "nenhum 'v156: autostart ... CEIFADO' no log"
fi
if grep -q 'juiz-v156: concluído' "$RIG/posupv156b.log" 2>/dev/null \
   && ! grep -q 'v156: autostart do uid juiz CEIFADO' "$RIG/posupv156b.log" 2>/dev/null; then
    t_ok "rig v156: a porta juiz-v156 existe na dose de produção e o já ceifado é INTOCÁVEL (sem voz nova)"
else
    t_fail "rig v156: a porta juiz-v156" "o modo não concluiu ou ceifou de novo no log da segunda passada"
fi
unset RIGV ASV

# ══════════════════════════════════════════════════════════════════════════
# v156 (1.0-156) — A EXECUÇÃO DIRETA VESTE O menu.xml VIVO: as DUAS formas
# de era migram pela porta `juiz-v156` da dose de produção — o wrapper
# sh -c 'elite-daemon overlays >/dev/null 2>&1; exec …' da F33 (a forma
# REAL do dump-v155 forense, os 13 itens que abriam NADA em silêncio) E o
# ponto-e-vírgola CRU da F31 (o argv 'overlays;' colado no verbo). O papel
# final: TODO Execute DIRETO (UM comando + SEUS argumentos), o
# ${TERMINAL:-foot} de era vira o foot da casa, os títulos de aspas
# simples da F31 viram &quot;, o menu LIMPO é intocado, o papel que não
# parseia no juiz NÃO veste e a CONVERGÊNCIA com o skel é o juiz final
# (os command= do rig migrado == os command= do mestre, diff exit 0).
# ══════════════════════════════════════════════════════════════════════════
RIGM="$WORK/rig-menu-v156"
rm -rf "$RIGM"; mkdir -p "$RIGM/home/f33era/.config/labwc" \
    "$RIGM/home/f31era/.config/labwc" "$RIGM/home/limpo/.config/labwc" \
    "$RIGM/home/quebrado/.config/labwc"
# o papel da F33 (o retrato do dump-v155: o menu VIVO do rig do dono com
# os 13 itens de wrapper — só craft-apps/craft-shot eram diretos)
cat >"$RIGM/home/f33era/.config/labwc/menu.xml" <<'M33'
<?xml version="1.0" encoding="UTF-8"?>
<openbox_menu>
  <menu id="elite-sessao" label="Sessão">
    <item label="Ajuda">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec foot -W 115x28 -T &quot;Ajuda — comandos da Elite&quot; -e craft-help'" />
    </item>
    <item label="Bloquear tela">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec craft-lock'" />
    </item>
    <item label="Suspender">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec craft-suspend'" />
    </item>
    <item label="Encerrar sessão">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec craft-logout'" />
    </item>
  </menu>
  <menu id="root-menu">
    <item label="Terminal">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec &quot;${TERMINAL:-foot}&quot;'" />
    </item>
    <item label="Aplicativos">
      <action name="Execute" command="craft-apps" />
    </item>
    <separator />
    <menu id="captura-menu" label="Captura de tela">
      <item label="Arrastar região">
        <action name="Execute" command="craft-shot" />
      </item>
      <item label="Tela inteira">
        <action name="Execute" command="craft-shot full" />
      </item>
    </menu>
    <item label="Atualizar">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec foot -T &quot;Atualizar o sistema&quot; -e craft-update'" />
    </item>
    <item label="Limpeza">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec foot -T &quot;Limpar o sistema&quot; -e craft-clean'" />
    </item>
    <item label="Snapshots">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec craft-root-gui btrfs-assistant'" />
    </item>
    <separator />
    <item label="Telas">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec wdisplays'" />
    </item>
    <item label="Monitor de Recursos">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec resources'" />
    </item>
    <item label="Discos">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec craft-root-gui gparted'" />
    </item>
    <separator />
    <item label="Auto-suspensão">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec craft-idle menu'" />
    </item>
    <separator />
    <menu id="elite-sessao" />
    <separator />
    <item label="Reiniciar">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec systemctl reboot'" />
    </item>
    <item label="Desligar">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec systemctl poweroff'" />
    </item>
  </menu>
</openbox_menu>
M33
cp -p "$RIGM/home/f33era/.config/labwc/menu.xml" "$RIGM/menu-f33-de-era.txt"
# o papel da F31 (o ponto-e-vírgola CRU: o ';' COLADO no verbo — argv
# ['elite-daemon', 'overlays;', …] morria rc=2; os títulos de era em
# aspas simples e o ${TERMINAL:-foot} com as entidades &quot;)
cat >"$RIGM/home/f31era/.config/labwc/menu.xml" <<'M31'
<?xml version="1.0" encoding="UTF-8"?>
<openbox_menu>
  <menu id="root-menu">
    <item label="Terminal">
      <action name="Execute" command="elite-daemon overlays; exec &quot;${TERMINAL:-foot}&quot;" />
    </item>
    <item label="Aplicativos">
      <action name="Execute" command="craft-apps" />
    </item>
    <item label="Ajuda">
      <action name="Execute" command="elite-daemon overlays; foot -W 115x28 -T 'Ajuda — comandos da Elite' -e craft-help" />
    </item>
    <item label="Snapshots">
      <action name="Execute" command="elite-daemon overlays; craft-root-gui btrfs-assistant" />
    </item>
    <item label="Desligar">
      <action name="Execute" command="elite-daemon overlays; systemctl poweroff" />
    </item>
  </menu>
</openbox_menu>
M31
cp -p "$RIGM/home/f31era/.config/labwc/menu.xml" "$RIGM/menu-f31-de-era.txt"
# o menu LIMPO (zero formas de era): INTOCÁVEL (grep-gate de sempre)
cat >"$RIGM/home/limpo/.config/labwc/menu.xml" <<'MLI'
<?xml version="1.0" encoding="UTF-8"?>
<openbox_menu>
  <menu id="root-menu">
    <item label="Terminal">
      <action name="Execute" command="foot" />
    </item>
    <item label="Aplicativos">
      <action name="Execute" command="craft-apps" />
    </item>
  </menu>
</openbox_menu>
MLI
cp -p "$RIGM/home/limpo/.config/labwc/menu.xml" "$RIGM/menu-limpo.txt"
# o papel QUEBRADO de era (o editor que morreu no meio do wrapper): o
# juiz NÃO deixa vestir — o backup restaura e o original segue de pé
cat >"$RIGM/home/quebrado/.config/labwc/menu.xml" <<'MQR'
<?xml version="1.0" encoding="UTF-8"?>
<openbox_menu>
  <menu id="root-menu">
    <item label="Terminal">
      <action name="Execute" command="sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec foot" />
MQR
cp -p "$RIGM/home/quebrado/.config/labwc/menu.xml" "$RIGM/menu-quebrado.txt"

v156_menu_migra() { # v156_menu_migra <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIGM/home"             ELITE_JUIZ_LOCK="$RIG/posupmenu.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v156 >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIGM/home" \
            ELITE_JUIZ_LOCK="$RIG/posupmenu.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v156 >/dev/null 2>&1
    fi
}
v156_menu_migra "$RIG/posupmenu.log"
M33F="$RIGM/home/f33era/.config/labwc/menu.xml"
M31F="$RIGM/home/f31era/.config/labwc/menu.xml"

# (1) o papel da F33: TODO Execute é DIRETO (zero wrapper, zero
#     ponto-e-vírgola, zero ${TERMINAL:-foot} — o argv puro)
if ! grep -q "sh -c 'elite-daemon overlays" "$M33F" 2>/dev/null \
   && ! grep -q 'command="elite-daemon overlays; ' "$M33F" 2>/dev/null \
   && ! grep -q 'TERMINAL:-foot' "$M33F" 2>/dev/null \
   && grep -qF '<action name="Execute" command="foot" />' "$M33F" \
   && grep -qF 'command="foot -W 115x28 -T &quot;Ajuda — comandos da Elite&quot; -e craft-help"' "$M33F" \
   && grep -qF 'command="craft-root-gui btrfs-assistant"' "$M33F" \
   && grep -qF 'command="systemctl poweroff"' "$M33F"; then
    t_ok "rig v156-menu: TODO Execute do menu da F33 vira DIRETO (o wrapper sh -c morre, o \${TERMINAL:-foot} vira o foot da casa, os títulos seguem em &quot;)"
else
    t_fail "rig v156-menu: a execução direta no menu da F33" "$(grep -n 'overlays\|TERMINAL' "$M33F" | head -4)"
fi
# (2) a CONVERGÊNCIA COM O SKEL (v174 · PR #17): todo command= do mestre
#     da casa está no papel migrado (comm -23 vazio — a migração cobre o
#     cardápio novo POR INTEIRO); os itens de era que o skel APOSENTOU
#     (Telas/wdisplays · Auto-suspensão) seguem no papel do dono — a
#     migração veste formas de era, nunca apaga item alheio
if [ -z "$(comm -23 <(grep -oE 'command="[^"]*"' "$REPO/elite/airootfs/etc/skel/.config/labwc/menu.xml" | sort -u) \
        <(grep -oE 'command="[^"]*"' "$M33F" | sort -u))" ]; then
    t_ok "rig v156-menu: o menu migrado COBRE o cardápio do skel (todo command= do mestre está no migrado — os itens de era que o skel aposentou no #17 seguem no papel do dono)"
else
    t_fail "rig v156-menu: a convergência com o skel" "$(comm -23 <(grep -oE 'command="[^"]*"' "$REPO/elite/airootfs/etc/skel/.config/labwc/menu.xml" | sort -u) <(grep -oE 'command="[^"]*"' "$M33F" | sort -u) | head -4)"
fi
# (3) o papel da F31: o ';' CRU morre E os títulos de aspas simples
#     viram &quot; (a aspa simples era o delimitador do sh -c de era)
if ! grep -q 'command="elite-daemon overlays; ' "$M31F" 2>/dev/null \
   && grep -qF '<action name="Execute" command="foot" />' "$M31F" \
   && grep -qF 'command="foot -W 115x28 -T &quot;Ajuda — comandos da Elite&quot; -e craft-help"' "$M31F" \
   && grep -qF 'command="craft-root-gui btrfs-assistant"' "$M31F"; then
    t_ok "rig v156-menu: o ponto-e-vírgola CRU da F31 morre (os títulos de aspas simples viram &quot; — o argv puro não carrega shell nenhum)"
else
    t_fail "rig v156-menu: a forma crua da F31" "$(grep -n 'overlays\|Ajuda' "$M31F" | head -4)"
fi
# (4) os papéis finais parseiam no juiz de verdade
xml_ok "rig v156-menu: o papel da F33 migrado casa no parser" "$M33F"
xml_ok "rig v156-menu: o papel da F31 migrado casa no parser" "$M31F"
# (5) o menu LIMPO é INTOCÁVEL (sem backup novo — o grep-gate)
if cmp -s "$RIGM/home/limpo/.config/labwc/menu.xml" "$RIGM/menu-limpo.txt" \
   && [ ! -e "$RIGM/home/limpo/.config/labwc/menu.xml.bak-elite-menu-20261213" ] \
   && [ -z "$(ls -a "$RIGM/home/limpo/.config/labwc"/menu.xml.bak-elite-menu-* 2>/dev/null | head -1)" ]; then
    t_ok "rig v156-menu: o menu LIMPO (sem formas de era) é INTOCÁVEL (o grep-gate — o menu novo da casa NASCE na forma certa)"
else
    t_fail "rig v156-menu: o menu limpo intocado" "a migração vestiu o menu que não falava as formas de era"
fi
# (6) o papel QUEBRADO não veste (o juiz do XML antes do papel — o
#     backup restaura; sem juiz nenhum no chão o contrato pula honesto)
if command -v xmllint >/dev/null 2>&1 || [ "$tem_juiz" = 1 ]; then
    if cmp -s "$RIGM/home/quebrado/.config/labwc/menu.xml" "$RIGM/menu-quebrado.txt" \
       && grep -q "sh -c 'elite-daemon overlays" "$RIGM/home/quebrado/.config/labwc/menu.xml" 2>/dev/null; then
        t_ok "rig v156-menu: o papel QUEBRADO de era segue de pé (o juiz recusa o papel que não parseia — a migração nunca é desculpa para perder o arquivo do dono)"
    else
        t_fail "rig v156-menu: o papel quebrado intocado" "o juiz deixou o papel ruim vestir"
    fi
else
    t_skip "rig v156-menu: o papel quebrado intocado" "sem xmllint e sem craft-audit no ambiente — o juiz do papel não existe aqui"
fi
# (7) o backup ao lado com o papel de era E nenhum tmp órfão
if [ -n "$(ls "$RIGM/home/f33era/.config/labwc"/menu.xml.bak-elite-menu-* 2>/dev/null | head -1)" ] \
   && cmp -s "$(ls "$RIGM/home/f33era/.config/labwc"/menu.xml.bak-elite-menu-* 2>/dev/null | head -1)" "$RIGM/menu-f33-de-era.txt" \
   && [ -n "$(ls "$RIGM/home/f31era/.config/labwc"/menu.xml.bak-elite-menu-* 2>/dev/null | head -1)" ]; then
    t_ok "rig v156-menu: o backup .bak-elite-menu-* nasce ao lado com o papel de era (a gramática de sempre)"
else
    t_fail "rig v156-menu: o backup do menu" "bak-elite-menu ausente ou diferente do original"
fi
if [ -z "$(ls -a "$RIGM/home/f33era/.config/labwc"/.elite-v156menu.* 2>/dev/null | head -1)" ] \
   && [ -z "$(ls -a "$RIGM/home/f31era/.config/labwc"/.elite-v156menu.* 2>/dev/null | head -1)" ]; then
    t_ok "rig v156-menu: nenhum tmp .elite-v156menu.* órfão no chão (escrita atômica)"
else
    t_fail "rig v156-menu: tmp órfão" "$(ls -a "$RIGM/home/f33era/.config/labwc"/.elite-v156menu.* "$RIGM/home/f31era/.config/labwc"/.elite-v156menu.* 2>/dev/null)"
fi
# (8) a segunda passada é NO-OP (idempotência: byte a byte) e a voz existe
cp -p "$M33F" "$RIGM/menu-migrado.txt"
cp -p "$M31F" "$RIGM/menu31-migrado.txt"
v156_menu_migra "$RIG/posupmenub.log"
if cmp -s "$M33F" "$RIGM/menu-migrado.txt" && cmp -s "$M31F" "$RIGM/menu31-migrado.txt"; then
    t_ok "rig v156-menu: a segunda passada é NO-OP (byte a byte — idempotência de lei)"
else
    t_fail "rig v156-menu: a segunda passada é no-op" "o menu mudou na re-migração"
fi
if grep -q 'v156: menu.xml do uid juiz MIGRADO' "$RIG/posupmenu.log" 2>/dev/null; then
    t_ok "rig v156-menu: a migração do menu tem voz no papel do post-upgrade"
else
    t_fail "rig v156-menu: a voz da migração" "nenhum 'v156: menu.xml ... MIGRADO' no log"
fi
if grep -q 'juiz-v156: concluído' "$RIG/posupmenub.log" 2>/dev/null; then
    t_ok "rig v156-menu: a porta juiz-v156 concluiu a segunda passada sem voz nova de migração"
else
    t_fail "rig v156-menu: a porta juiz-v156 na segunda passada" "o modo não concluiu"
fi
unset RIGM M33F M31F

# ══════════════════════════════════════════════════════════════════════════
# v157 (E43) — O RENOVO DO rc.xml DO NOTEBOOK EM CARNE: o rc.xml da era
# (o brilho no wrapper sh -c da F35, o touchpad sem clickMethod, o WLAN
# sem os irmãos RFKill/Display) migra pela porta `juiz-v157`; o dono (o
# W-a e o XF86PowerOff) sobrevive; o papel final parseia; o backup
# .bak-elite-v157 nasce; a segunda passada é no-op BYTE a BYTE.
# ══════════════════════════════════════════════════════════════════════════
RIG157="$WORK/rig-v157"
rm -rf "$RIG157"; mkdir -p "$RIG157/home/dono/.config/labwc"
cat >"$RIG157/home/dono/.config/labwc/rc.xml" <<'RC157ERA'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <libinput>
    <device category="touchpad">
      <tap>yes</tap>
      <naturalScroll>yes</naturalScroll>
      <disableWhileTyping>yes</disableWhileTyping>
      <middleEmulation>yes</middleEmulation>
    </device>
  </libinput>
  <keyboard>
    <keybind key="W-a">
      <action name="Execute" command="craft-apps" />
    </keybind>
    <keybind key="XF86PowerOff">
      <action name="Execute" command="elite-select power" />
    </keybind>
    <keybind key="XF86MonBrightnessUp">
      <action name="Execute" command="sh -c 'swayosd-client --brightness +5% || brightnessctl set +5%'" />
    </keybind>
    <keybind key="XF86MonBrightnessDown">
      <action name="Execute" command="sh -c 'swayosd-client --brightness -5% || brightnessctl set 5%-'" />
    </keybind>
    <keybind key="XF86WLAN">
      <action name="Execute" command="elite-daemon radio" />
    </keybind>
  </keyboard>
</labwc_config>
RC157ERA
RC157="$RIG157/home/dono/.config/labwc/rc.xml"
v157_migra_rig() { # v157_migra_rig <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG157/home" \
            ELITE_JUIZ_LOCK="$RIG/posup157.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v157 >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG157/home" \
            ELITE_JUIZ_LOCK="$RIG/posup157.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v157 >/dev/null 2>&1
    fi
}
v157_migra_rig "$RIG/posup157.log"
if grep -qF '<action name="Execute" command="elite-brightness up" />' "$RC157" 2>/dev/null \
   && grep -qF '<action name="Execute" command="elite-brightness down" />' "$RC157" \
   && ! grep -q -- '--brightness' "$RC157" 2>/dev/null; then
    t_ok "rig v157: o brilho sai do wrapper sh -c de era e veste a porta DIRETA elite-brightness (o backlight vivo + o piso de 1% + o OSD)"
else
    t_fail "rig v157: a porta elite-brightness no rc.xml" "$(grep -n 'XF86MonBrightness' -A1 "$RC157" | head -4)"
fi
if grep -qF '<clickMethod>clickfinger</clickMethod>' "$RC157" 2>/dev/null \
   && grep -qF '<device category="touchpad">' "$RC157" \
   && [ "$(grep -c '<clickMethod>' "$RC157")" = 1 ]; then
    t_ok "rig v157: o touchpad ganha o clickMethod clickfinger (o clickpad PROP=5 sem botões físicos) — UM só"
else
    t_fail "rig v157: o clickfinger do touchpad" "$(grep -n 'clickMethod\|touchpad' "$RC157" | head -4)"
fi
if grep -q '<keybind key="XF86RFKill">' "$RC157" 2>/dev/null \
   && grep -qF 'command="elite-daemon radio"' "$RC157" \
   && grep -q '<keybind key="XF86Display">' "$RC157" 2>/dev/null \
   && grep -qF 'command="wdisplays"' "$RC157" \
   && [ "$(grep -c '<keybind ' "$RC157")" = 7 ]; then
    t_ok "rig v157: as teclas XF86RFKill e XF86Display nascem depois do WLAN (o dono W-a/XF86PowerOff intacto — 7 keybinds)"
else
    t_fail "rig v157: as teclas Fn novas" "$(grep -c '<keybind ' "$RC157"; grep -n 'XF86RFKill\|XF86Display' "$RC157")"
fi
file_exists "rig v157: o backup .bak-elite-v157 nasce ao lado do rc.xml" "$RC157.bak-elite-v157"
if [ "$tem_juiz" = 1 ] && "$JUIZDIR/craft-audit" xml "$RC157" >/dev/null 2>&1; then
    t_ok "rig v157: o rc.xml migrado parseia pelo juiz de casa"
elif [ "$tem_juiz" = 1 ]; then
    t_fail "rig v157: o rc.xml migrado NÃO parseia" "$("$JUIZDIR/craft-audit" xml "$RC157" 2>&1 | head -3)"
else
    t_skip "rig v157: o parser de verdade no rc.xml migrado" "craft-audit ausente (cargo fora — juízo do CI)"
fi
cp -p "$RC157" "$RIG157/rc-antes.txt"
v157_migra_rig "$RIG/posup157b.log"
cmp -s "$RIG157/rc-antes.txt" "$RC157" \
    && t_ok "rig v157: a segunda passada é NO-OP byte a byte (idempotente)" \
    || t_fail "rig v157: a idempotência da migração" "o rc.xml mudou na segunda passada"
# o NUNCA: nenhum NumLock é forçado pelo renovo
! grep -qi 'numlock' "$RC157" 2>/dev/null \
    && t_ok "rig v157: NENHUM NumLock é forçado no rc.xml (o estado da tecla é do hardware/dono)" \
    || t_fail "rig v157: o NumLock proibido" "$(grep -ni numlock "$RC157" | head -2)"
unset RIG157 RC157

# ══════════════════════════════════════════════════════════════════════════
# v158 (E44) — A DEDUPLICAÇÃO DO TOUCHPAD EM CARNE (a porta `juiz-v158`):
# um rc.xml com DOIS blocos <device category="touchpad"> (o da v157 com
# clickfinger + o legado da F35 sem clickMethod, com o comentário de era
# colado acima) perde o legado — UM único device com clickfinger fica;
# o backup .bak-elite-v158 nasce; o papel final parseia; a segunda
# passada é no-op BYTE a BYTE.
# ══════════════════════════════════════════════════════════════════════════
RIG158="$WORK/rig-v158"
rm -rf "$RIG158"; mkdir -p "$RIG158/home/dono/.config/labwc"
cat >"$RIG158/home/dono/.config/labwc/rc.xml" <<'RC158DUP'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <libinput>
    <device category="touchpad">
      <tap>yes</tap>
      <naturalScroll>yes</naturalScroll>
      <clickMethod>clickfinger</clickMethod>
      <disableWhileTyping>yes</disableWhileTyping>
    </device>
    <!-- F35 de era — o touchpad do rig antigo -->
    <device category="touchpad">
      <tap>yes</tap>
      <naturalScroll>yes</naturalScroll>
      <disableWhileTyping>yes</disableWhileTyping>
    </device>
    <device category="mouse">
      <naturalScroll>no</naturalScroll>
    </device>
  </libinput>
  <keyboard>
    <keybind key="W-a">
      <action name="Execute" command="craft-apps" />
    </keybind>
  </keyboard>
</labwc_config>
RC158DUP
RC158="$RIG158/home/dono/.config/labwc/rc.xml"
v158_dedup_rig() { # v158_dedup_rig <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG158/home"             ELITE_JUIZ_LOCK="$RIG/posup158.lock" ELITE_JUIZ_LOG="$1"             bash "$POSUP" juiz-v158 >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG158/home" \
            ELITE_JUIZ_LOCK="$RIG/posup158.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v158 >/dev/null 2>&1
    fi
}
v158_dedup_rig "$RIG/posup158.log"
if [ "$(grep -c '<device category="touchpad">' "$RC158" 2>/dev/null)" = 1 ] \
   && grep -qF '<clickMethod>clickfinger</clickMethod>' "$RC158" 2>/dev/null \
   && grep -qF '<device category="mouse">' "$RC158" 2>/dev/null; then
    t_ok "rig v158: o bloco touchpad LEGADO sai e o do clickfinger fica — UM só, e o mouse do dono intocado"
else
    t_fail "rig v158: a deduplicação do touchpad" "$(grep -n 'device category' "$RC158")"
fi
if ! grep -q 'F35 de era' "$RC158" 2>/dev/null; then
    t_ok "rig v158: o comentário de era colado ao bloco legado morre junto (zero ruído de papel)"
else
    t_fail "rig v158: o comentário do bloco legado" "$(grep -n 'F35 de era' "$RC158")"
fi
file_exists "rig v158: o backup .bak-elite-v158 nasce ao lado do rc.xml" "$RC158.bak-elite-v158"
if [ "$tem_juiz" = 1 ] && "$JUIZDIR/craft-audit" xml "$RC158" >/dev/null 2>&1; then
    t_ok "rig v158: o rc.xml deduplicado parseia pelo juiz de casa"
elif [ "$tem_juiz" = 1 ]; then
    t_fail "rig v158: o rc.xml deduplicado NÃO parseia" "$("$JUIZDIR/craft-audit" xml "$RC158" 2>&1 | head -3)"
else
    t_skip "rig v158: o parser de verdade no rc.xml deduplicado" "craft-audit ausente (cargo fora — juízo do CI)"
fi
cp -p "$RC158" "$RIG158/rc-antes.txt"
v158_dedup_rig "$RIG/posup158b.log"
cmp -s "$RIG158/rc-antes.txt" "$RC158" \
    && t_ok "rig v158: a segunda passada é NO-OP byte a byte (um bloco = nada a fazer)" \
    || t_fail "rig v158: a idempotência da dedup" "o rc.xml mudou na segunda passada"
# o NUNCA: um rc.xml de UM bloco só (o caso comum) nunca é tocado
RIG158U="$WORK/rig-v158-unico"
rm -rf "$RIG158U"; mkdir -p "$RIG158U/home/dono/.config/labwc"
printf '%s\n' '<?xml version="1.0" encoding="UTF-8"?>' '<labwc_config>' '  <libinput>' '    <device category="touchpad">' '      <clickMethod>clickfinger</clickMethod>' '    </device>' '  </libinput>' '</labwc_config>' >"$RIG158U/home/dono/.config/labwc/rc.xml"
RC158U="$RIG158U/home/dono/.config/labwc/rc.xml"
cp -p "$RC158U" "$RIG158U/rc-antes.txt"
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG158U/home" \
        ELITE_JUIZ_LOCK="$RIG/posup158u.lock" ELITE_JUIZ_LOG="$RIG/posup158u.log" \
        bash "$POSUP" juiz-v158 >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG158U/home" \
        ELITE_JUIZ_LOCK="$RIG/posup158u.lock" ELITE_JUIZ_LOG="$RIG/posup158u.log" \
        bash "$POSUP" juiz-v158 >/dev/null 2>&1
fi
cmp -s "$RIG158U/rc-antes.txt" "$RC158U" \
    && t_ok "rig v158: um rc.xml de UM bloco touchpad é intocado (a guarda grep-gated de verdade)" \
    || t_fail "rig v158: o rc.xml de um bloco foi tocado" "a dedup mexeu onde não devia"
unset RIG158 RC158 RIG158U RC158U

# ══════════════════════════════════════════════════════════════════════════
# v161 — O DESTRAVAMENTO .exe/XWAYLAND EM CARNE (a porta `juiz-v161exe`):
# um rc.xml de era com o raiseOnFocus no, a regra *.exe em ToggleFullscreen
# e NENHUM cerco de TTY (mas um bind PRÓPRIO no C-A-F5 — o domínio do
# dono) veste: o foco sobe junto, o *.exe ganha a moldura, F3..F12 morrem
# MENOS a tecla do dono, o C-A-F2 segue livre; o backup .bak-elite-v161
# nasce; o papel final parseia E passa no juiz semântico; a segunda
# passada é no-op byte a byte.
# ══════════════════════════════════════════════════════════════════════════
RIG161="$WORK/rig-v161"
rm -rf "$RIG161"; mkdir -p "$RIG161/home/dono/.config/labwc"
cat >"$RIG161/home/dono/.config/labwc/rc.xml" <<'RC161ERA'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <focus>
    <followMouse>no</followMouse>
    <raiseOnFocus>no</raiseOnFocus>
  </focus>
  <keyboard>
    <keybind key="W-a">
      <action name="Execute" command="craft-apps" />
    </keybind>
    <keybind key="C-A-F5">
      <action name="Execute" command="foot -e htop" />
    </keybind>
  </keyboard>
  <windowRules>
    <windowRule identifier="steam_app_*" ignoreConfigureRequest="yes"><action name="ToggleFullscreen" /></windowRule>
    <windowRule identifier="*.exe" ignoreConfigureRequest="yes"><action name="ToggleFullscreen" /></windowRule>
  </windowRules>
</labwc_config>
RC161ERA
RC161="$RIG161/home/dono/.config/labwc/rc.xml"
v161_rig() { # v161_rig <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG161/home" \
            ELITE_JUIZ_LOCK="$RIG/posup161.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v161exe >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG161/home" \
            ELITE_JUIZ_LOCK="$RIG/posup161.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v161exe >/dev/null 2>&1
    fi
}
v161_rig "$RIG/posup161.log"
if grep -qF '<raiseOnFocus>yes</raiseOnFocus>' "$RC161" 2>/dev/null \
   && grep -qF '<windowRule identifier="*.exe" serverDecoration="yes" />' "$RC161" 2>/dev/null \
   && ! grep -q 'identifier="*.exe" ignoreConfigureRequest' "$RC161" 2>/dev/null \
   && grep -qF '<windowRule identifier="steam_app_*" ignoreConfigureRequest="yes"><action name="ToggleFullscreen" /></windowRule>' "$RC161" 2>/dev/null; then
    t_ok "rig v161: o *.exe perde a tela cheia e ganha a moldura, o foco sobe junto, o steam_app_* fica"
else
    t_fail "rig v161: o destravamento .exe/foco" "$(grep -n 'raiseOnFocus\|\.exe' "$RC161" | head -4)"
fi
if grep -qF '<keybind key="C-A-F3"><action name="None" /></keybind>' "$RC161" 2>/dev/null \
   && grep -qF '<keybind key="C-A-F12"><action name="None" /></keybind>' "$RC161" 2>/dev/null \
   && ! grep -qF '<keybind key="C-A-F2">' "$RC161" 2>/dev/null \
   && [ "$(grep -c '<keybind key="C-A-F[0-9]*"><action name="None" /></keybind>' "$RC161" 2>/dev/null)" = 9 ]; then
    t_ok "rig v161: o cerco veste as NOVE teclas sem dono (F5 do dono intocado, C-A-F2 livre)"
else
    t_fail "rig v161: o cerco do TTY" "$(grep -n 'C-A-F' "$RC161" | head -12)"
fi
if grep -qF '<keybind key="C-A-F5">' "$RC161" 2>/dev/null \
   && grep -qF 'command="foot -e htop"' "$RC161" 2>/dev/null \
   && ! grep -q 'key="C-A-F5".*None' "$RC161" 2>/dev/null; then
    t_ok "rig v161: o bind PRÓPRIO do dono no C-A-F5 segue vivo (o cerco veste só a tecla SEM dono)"
else
    t_fail "rig v161: o domínio do dono no C-A-F5" "$(grep -n 'C-A-F5' "$RC161")"
fi
file_exists "rig v161: o backup .bak-elite-v161 nasce ao lado do rc.xml" "$RC161.bak-elite-v161"
if [ "$tem_juiz" = 1 ] && "$JUIZDIR/craft-audit" xml "$RC161" >/dev/null 2>&1 \
   && "$JUIZDIR/craft-audit" labwc-actions "$RC161" >/dev/null 2>&1; then
    t_ok "rig v161: o rc.xml destravado parseia E passa no juiz semântico (o None é a gramática do labwc-config(5))"
elif [ "$tem_juiz" = 1 ]; then
    t_fail "rig v161: o rc.xml destravado no juiz" "$("$JUIZDIR/craft-audit" labwc-actions "$RC161" 2>&1 | head -3)"
else
    t_skip "rig v161: o parser de verdade no rc.xml destravado" "craft-audit ausente (cargo fora — juízo do CI)"
fi
cp -p "$RC161" "$RIG161/rc-antes.txt"
v161_rig "$RIG/posup161b.log"
cmp -s "$RIG161/rc-antes.txt" "$RC161" \
    && t_ok "rig v161: a segunda passada é NO-OP byte a byte (todas as peças vestidas = nada a fazer)" \
    || t_fail "rig v161: a idempotência do destravamento" "o rc.xml mudou na segunda passada"
# o NUNCA: um rc.xml já são e sem cerco faltante nunca é tocado (o caso do
# rig pós-dose — a guarda grep-gated de verdade)
RIG161S="$WORK/rig-v161-sao"
rm -rf "$RIG161S"; mkdir -p "$RIG161S/home/dono/.config/labwc"
printf '%s\n' '<?xml version="1.0" encoding="UTF-8"?>' '<labwc_config>' '  <focus>' '    <followMouse>no</followMouse>' '    <raiseOnFocus>yes</raiseOnFocus>' '  </focus>' '  <keyboard>' '    <keybind key="W-a"><action name="Execute" command="craft-apps" /></keybind>' '    <keybind key="C-A-F3"><action name="None" /></keybind>' '    <keybind key="C-A-F4"><action name="None" /></keybind>' '    <keybind key="C-A-F5"><action name="None" /></keybind>' '    <keybind key="C-A-F6"><action name="None" /></keybind>' '    <keybind key="C-A-F7"><action name="None" /></keybind>' '    <keybind key="C-A-F8"><action name="None" /></keybind>' '    <keybind key="C-A-F9"><action name="None" /></keybind>' '    <keybind key="C-A-F10"><action name="None" /></keybind>' '    <keybind key="C-A-F11"><action name="None" /></keybind>' '    <keybind key="C-A-F12"><action name="None" /></keybind>' '  </keyboard>' '  <windowRules>' '    <windowRule identifier="*.exe" serverDecoration="yes" />' '  </windowRules>' '</labwc_config>' >"$RIG161S/home/dono/.config/labwc/rc.xml"
RC161S="$RIG161S/home/dono/.config/labwc/rc.xml"
cp -p "$RC161S" "$RIG161S/rc-antes.txt"
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG161S/home" \
        ELITE_JUIZ_LOCK="$RIG/posup161s.lock" ELITE_JUIZ_LOG="$RIG/posup161s.log" \
        bash "$POSUP" juiz-v161exe >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG161S/home" \
        ELITE_JUIZ_LOCK="$RIG/posup161s.lock" ELITE_JUIZ_LOG="$RIG/posup161s.log" \
        bash "$POSUP" juiz-v161exe >/dev/null 2>&1
fi
cmp -s "$RIG161S/rc-antes.txt" "$RC161S" \
    && t_ok "rig v161: o rc.xml são e cercado é intocado (a guarda grep-gated de verdade)" \
    || t_fail "rig v161: o rc.xml são foi tocado" "a dose mexeu onde não devia"
unset RIG161 RC161 RIG161S RC161S

# ══════════════════════════════════════════════════════════════════════════
# v162 — A LOJA NO CAMINHO REAL EM CARNE (a porta `juiz-v162loja`): o home
# de mentira SEM config ganha o CachyOS/cachyos-pi.conf (dark/mocha,
# AUR/Flatpak/AppImage abertos) e o octopi.conf com a CHAVE REAL
# (Aur_Tool_Name=paru); o home com o conf de FÁBRICA do app
# (mode=system/theme=classic — a prova da bancada v161) veste a cara da
# casa e o octopi com o yay MIGRA para o paru; o ARQUIVO MORTO
# ~/.config/cachyos-packageinstaller sai do chão; o dono que escolheu
# (mode=light) é RESPEITADO; a segunda passada é no-op.
# ══════════════════════════════════════════════════════════════════════════
RIG162L="$WORK/rig-v162-loja"
rm -rf "$RIG162L"
mkdir -p "$RIG162L/home/dono/.config" \
         "$RIG162L/home/amigo/.config/CachyOS" \
         "$RIG162L/home/amigo/.config/octopi" \
         "$RIG162L/home/amigo/.config/cachyos-packageinstaller" \
         "$RIG162L/home/terceiro/.config/CachyOS"
# o amigo é a BANCADA v161: o conf de FÁBRICA do app + o octopi com o yay
# na chave REAL + o ARQUIVO MORTO da v161 plantado ao lado
printf '%s\n' '[appearance]' 'mode=system' 'theme=classic' '' '[appimage]' 'enabled=true' '' '[aur]' 'enabled=true' '' '[flatpak]' 'enabled=true' \
    >"$RIG162L/home/amigo/.config/CachyOS/cachyos-pi.conf"
printf '%s\n' '[General]' 'Aur_Tool_Name=yay' 'Instant_Search=true' >"$RIG162L/home/amigo/.config/octopi/octopi.conf"
printf '%s\n' '[aur]' 'enabled = true' >"$RIG162L/home/amigo/.config/cachyos-packageinstaller/settings.conf"
# o terceiro ESCOLHEU a própria cara (mode=light — a escolha EXPRESSA é a lei dele)
printf '%s\n' '[appearance]' 'mode=light' 'theme=classic' '' '[aur]' 'enabled=true' \
    >"$RIG162L/home/terceiro/.config/CachyOS/cachyos-pi.conf"
v162_loja_rig() { # v162_loja_rig <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG162L/home" \
            ELITE_JUIZ_LOCK="$RIG/posup162l.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v162loja >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG162L/home" \
            ELITE_JUIZ_LOCK="$RIG/posup162l.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v162loja >/dev/null 2>&1
    fi
}
v162_loja_rig "$RIG/posup162l.log"
PI162="$RIG162L/home/dono/.config/CachyOS/cachyos-pi.conf"
OCT162="$RIG162L/home/dono/.config/octopi/octopi.conf"
if [ -s "$PI162" ] \
   && grep -qF 'mode=dark' "$PI162" 2>/dev/null \
   && grep -qF 'theme=catppuccin-mocha' "$PI162" 2>/dev/null \
   && [ "$(grep -cF 'enabled=true' "$PI162" 2>/dev/null)" = 3 ]; then
    t_ok "rig v162 loja: o cachyos-pi.conf NASCE no caminho REAL (dark/mocha, AUR+Flatpak+AppImage abertos)"
else
    t_fail "rig v162 loja: o pre-seed da Loja no caminho REAL" "$(head -5 "$PI162" 2>/dev/null)"
fi
if [ -s "$OCT162" ] && grep -qF 'Aur_Tool_Name=paru' "$OCT162" 2>/dev/null; then
    t_ok "rig v162 loja: o octopi.conf nasce com a CHAVE REAL do polvo (Aur_Tool_Name=paru)"
else
    t_fail "rig v162 loja: o pre-seed do octopi na chave REAL" "$(cat "$OCT162" 2>/dev/null)"
fi
# a cara de FÁBRICA do app vira a da casa; a escolha de app (Instant_Search) segue
PIA162="$RIG162L/home/amigo/.config/CachyOS/cachyos-pi.conf"
if grep -qF 'mode=dark' "$PIA162" 2>/dev/null \
   && grep -qF 'theme=catppuccin-mocha' "$PIA162" 2>/dev/null; then
    t_ok "rig v162 loja: o conf de FÁBRICA do app vestiu a cara da casa (mode=system→dark, theme=classic→catppuccin-mocha)"
else
    t_fail "rig v162 loja: a reconciliação do conf de fábrica" "$(grep -E '^(mode|theme)=' "$PIA162" 2>/dev/null | tr '\n' ' ')"
fi
if grep -qF 'Aur_Tool_Name=paru' "$RIG162L/home/amigo/.config/octopi/octopi.conf" 2>/dev/null \
   && grep -qF 'Instant_Search=true' "$RIG162L/home/amigo/.config/octopi/octopi.conf" 2>/dev/null; then
    t_ok "rig v162 loja: o octopi do dono MIGROU yay→paru na chave REAL (a escolha de app do polvo segue viva)"
else
    t_fail "rig v162 loja: a migração do octopi" "$(cat "$RIG162L/home/amigo/.config/octopi/octopi.conf" 2>/dev/null)"
fi
if [ ! -e "$RIG162L/home/amigo/.config/cachyos-packageinstaller/settings.conf" ]; then
    t_ok "rig v162 loja: o ARQUIVO MORTO ~/.config/cachyos-packageinstaller saiu do chão (o app lê o CachyOS/cachyos-pi.conf)"
else
    t_fail "rig v162 loja: a ceifa do arquivo morto" "o settings.conf de era segue no chão"
fi
if grep -qF 'mode=light' "$RIG162L/home/terceiro/.config/CachyOS/cachyos-pi.conf" 2>/dev/null \
   && ! grep -qF 'mode=dark' "$RIG162L/home/terceiro/.config/CachyOS/cachyos-pi.conf" 2>/dev/null; then
    t_ok "rig v162 loja: a escolha EXPRESSA do dono é a lei (mode=light intocado — só a fábrica vira a da casa)"
else
    t_fail "rig v162 loja: o domínio do dono" "$(grep -E '^mode=' "$RIG162L/home/terceiro/.config/CachyOS/cachyos-pi.conf" 2>/dev/null)"
fi
cp -p "$PI162" "$RIG162L/pi-antes.txt"; cp -p "$OCT162" "$RIG162L/oct-antes.txt"
cp -p "$PIA162" "$RIG162L/pia-antes.txt"
v162_loja_rig "$RIG/posup162lb.log"
cmp -s "$RIG162L/pi-antes.txt" "$PI162" && cmp -s "$RIG162L/oct-antes.txt" "$OCT162" \
    && cmp -s "$RIG162L/pia-antes.txt" "$PIA162" \
    && t_ok "rig v162 loja: a segunda passada é NO-OP byte a byte (idempotente — a reconciliação não mexe no que já veste)" \
    || t_fail "rig v162 loja: a idempotência da reconciliação" "a segunda passada mexeu no que já vestia"
unset RIG162L PI162 OCT162 PIA162

# ══════════════════════════════════════════════════════════════════════════
# v161 — A PROJEÇÃO NO W-p + O W-DOWN UNIVERSAL EM CARNE (a porta
# `juiz-v161ux`): um rc.xml de era (W-p no print de região, W-S-p na tela
# inteira, W-Down no ToggleSnapToEdge down) veste o seletor de projeção com
# o print descido para o W-S-p e o restaurar/minimizar no W-Down; o W-p
# CUSTOMIZADO do dono é intocado; o papel parseia E passa no juiz
# semântico; a segunda passada é no-op byte a byte.
# ══════════════════════════════════════════════════════════════════════════
RIG161X="$WORK/rig-v161ux"
rm -rf "$RIG161X"
mkdir -p "$RIG161X/home/dono/.config/labwc" "$RIG161X/home/amigo/.config/labwc"
cat >"$RIG161X/home/dono/.config/labwc/rc.xml" <<'RC161UX'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <keyboard>
    <keybind key="Print">
      <action name="Execute" command="craft-shot area" />
    </keybind>
    <keybind key="W-p">
      <action name="Execute" command="craft-shot area" />
    </keybind>
    <keybind key="W-S-p">
      <action name="Execute" command="craft-shot full" />
    </keybind>
    <keybind key="W-Down">
      <action name="ToggleSnapToEdge" direction="down" />
    </keybind>
  </keyboard>
</labwc_config>
RC161UX
cat >"$RIG161X/home/amigo/.config/labwc/rc.xml" <<'RC161AM'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <keyboard>
    <keybind key="W-p">
      <action name="Execute" command="foot -e btop" />
    </keybind>
  </keyboard>
</labwc_config>
RC161AM
RC161X="$RIG161X/home/dono/.config/labwc/rc.xml"
RC161A="$RIG161X/home/amigo/.config/labwc/rc.xml"
v161ux_rig() { # v161ux_rig <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG161X/home" \
            ELITE_JUIZ_LOCK="$RIG/posup161x.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v161ux >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG161X/home" \
            ELITE_JUIZ_LOCK="$RIG/posup161x.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v161ux >/dev/null 2>&1
    fi
}
v161ux_rig "$RIG/posup161x.log"
if awk '/key="W-p"/{p=1} p&&/command=/{print; exit}' "$RC161X" 2>/dev/null | grep -q 'craft-display-switch' \
   && awk '/key="W-S-p"/{p=1} p&&/command=/{print; exit}' "$RC161X" 2>/dev/null | grep -q 'craft-shot area' \
   && ! grep -q 'ToggleSnapToEdge" direction="down' "$RC161X" 2>/dev/null \
   && grep -qF '<maximized>yes</maximized>' "$RC161X" 2>/dev/null \
   && grep -qF '<action name="Unmaximize" />' "$RC161X" 2>/dev/null \
   && grep -qF '<action name="Iconify" />' "$RC161X" 2>/dev/null; then
    t_ok "rig v161ux: o W-p vira a projeção, o print desce para o W-S-p e o W-Down veste o restaurar/minimizar"
else
    t_fail "rig v161ux: a migração da projeção/tiling" "$(grep -n 'W-p\|W-Down\|W-S-p\|maximized' "$RC161X" | head -6)"
fi
if grep -qF 'command="foot -e btop"' "$RC161A" 2>/dev/null \
   && ! grep -q 'craft-display-switch' "$RC161A" 2>/dev/null; then
    t_ok "rig v161ux: o W-p CUSTOMIZADO do dono é intocado (a migração só veste o par de ERA exato)"
else
    t_fail "rig v161ux: o domínio do dono no W-p" "$(cat "$RC161A" 2>/dev/null)"
fi
file_exists "rig v161ux: o backup .bak-elite-v161ux nasce ao lado do rc.xml" "$RC161X.bak-elite-v161ux"
if [ "$tem_juiz" = 1 ] && "$JUIZDIR/craft-audit" xml "$RC161X" >/dev/null 2>&1 \
   && "$JUIZDIR/craft-audit" labwc-actions "$RC161X" >/dev/null 2>&1; then
    t_ok "rig v161ux: o rc.xml migrado parseia E passa no juiz semântico (o If/maximized é a gramática do labwc-config(5))"
elif [ "$tem_juiz" = 1 ]; then
    t_fail "rig v161ux: o rc.xml migrado no juiz" "$("$JUIZDIR/craft-audit" labwc-actions "$RC161X" 2>&1 | head -3)"
else
    t_skip "rig v161ux: o parser de verdade no rc.xml migrado" "craft-audit ausente (cargo fora — juízo do CI)"
fi
cp -p "$RC161X" "$RIG161X/rc-antes.txt"
v161ux_rig "$RIG/posup161xb.log"
cmp -s "$RIG161X/rc-antes.txt" "$RC161X" \
    && t_ok "rig v161ux: a segunda passada é NO-OP byte a byte (as peças de era vestiram — nada a fazer)" \
    || t_fail "rig v161ux: a idempotência da projeção/tiling" "o rc.xml mudou na segunda passada"
unset RIG161X RC161X RC161A

# ══════════════════════════════════════════════════════════════════════════
# v157 (E43) — O CINTO DO NOTEBOOK EM CARNE (a porta `juiz-v157l` com o
# ELITE_SYSROOT de papel): no chassi portátil (DMI 10) os mestres da
# tampa S3 (logind) e da bateria crítica (UPower) vestem o /etc; no
# desktop (DMI 3) NADA veste e o de era SAI; a segunda passada é no-op.
# ══════════════════════════════════════════════════════════════════════════
RIGL="$WORK/rig-v157l"
rm -rf "$RIGL"
for _v157l_c in 10 3; do
    mkdir -p "$RIGL/$_v157l_c/sys/class/dmi/id" "$RIGL/$_v157l_c/usr/local/share/elite/laptop" "$RIGL/$_v157l_c/etc"
    printf '%s\n' "$_v157l_c" > "$RIGL/$_v157l_c/sys/class/dmi/id/chassis_type"
    cp -p "$REPO/elite/airootfs/usr/local/share/elite/laptop/50-elite-laptop.logind.conf" "$RIGL/$_v157l_c/usr/local/share/elite/laptop/"
    cp -p "$REPO/elite/airootfs/usr/local/share/elite/laptop/50-elite-laptop.upower.conf" "$RIGL/$_v157l_c/usr/local/share/elite/laptop/"
done
mkdir -p "$RIGL/3/etc/systemd/logind.conf.d"
printf '%s\n' '[Login]' 'HandleLidSwitch=suspend' > "$RIGL/3/etc/systemd/logind.conf.d/50-elite-laptop.conf"
v157_laptop_rig() { # v157_laptop_rig <chassi> <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:$REPO/elite/airootfs/usr/local/bin:/usr/bin:/bin" ELITE_SYSROOT="$RIGL/$1" \
            ELITE_JUIZ_LOCK="$RIG/posup157l.lock" ELITE_JUIZ_LOG="$2" \
            bash "$POSUP" juiz-v157l >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:$REPO/elite/airootfs/usr/local/bin:/usr/bin:/bin" ELITE_SYSROOT="$RIGL/$1" \
            ELITE_JUIZ_LOCK="$RIG/posup157l.lock" ELITE_JUIZ_LOG="$2" \
            bash "$POSUP" juiz-v157l >/dev/null 2>&1
    fi
}
v157_laptop_rig 10 "$RIG/posup157l.log"
if [ -f "$RIGL/10/etc/systemd/logind.conf.d/50-elite-laptop.conf" ] \
   && cmp -s "$RIGL/10/usr/local/share/elite/laptop/50-elite-laptop.logind.conf" "$RIGL/10/etc/systemd/logind.conf.d/50-elite-laptop.conf" \
   && cmp -s "$RIGL/10/usr/local/share/elite/laptop/50-elite-laptop.upower.conf" "$RIGL/10/etc/UPower/UPower.conf.d/50-elite-laptop.conf"; then
    t_ok "rig v157l: no chassi portátil (DMI 10) a tampa S3 (logind) e a bateria crítica (UPower) vestem o /etc byte a byte"
else
    t_fail "rig v157l: o cinto do notebook" "$(find "$RIGL/10/etc" -type f 2>/dev/null | head -4)"
fi
v157_laptop_rig 3 "$RIG/posup157l3.log"
if [ ! -e "$RIGL/3/etc/systemd/logind.conf.d/50-elite-laptop.conf" ] && [ ! -e "$RIGL/3/etc/UPower/UPower.conf.d/50-elite-laptop.conf" ]; then
    t_ok "rig v157l: no desktop (DMI 3) NADA veste e o cinto de era SAI do /etc (zero ruído no desktop)"
else
    t_fail "rig v157l: o desktop sem o cinto" "$(find "$RIGL/3/etc" -type f 2>/dev/null | head -4)"
fi
# a idempotência no notebook: a segunda passada não re-veste nem muda
cp -p "$RIGL/10/etc/systemd/logind.conf.d/50-elite-laptop.conf" "$RIGL/antes.txt"
v157_laptop_rig 10 "$RIG/posup157lb.log"
cmp -s "$RIGL/antes.txt" "$RIGL/10/etc/systemd/logind.conf.d/50-elite-laptop.conf" \
    && t_ok "rig v157l: a segunda passada no notebook é no-op (absent-only — o arquivo do dono é dele)" \
    || t_fail "rig v157l: a idempotência do cinto" "o drop-in mudou na segunda passada"
unset RIGL _v157l_c

# ══════════════════════════════════════════════════════════════════════════
# v163 — A MESA REAL EM CARNE (a porta `juiz-v163mesa`): um rc.xml de era
# com o W-1/W-2 carregando SÓ o Execute `elite-daemon desk N` (o réu da
# bancada 1.0-162: o foco voltava para a mesa 1 porque o gesto NATIVO do
# compositor não existia no bind), o W-S-2 com o SendToDesktop follow
# (o gesto dele — NUNCA tocado) e o W-3 já são (GoToDesktop + Execute)
# veste: o GoToDesktop to="1"/to="2" nasce ANTES do Execute de cada
# bind W-<n> carente, o W-S-2 segue com o SendToDesktop DELE, o W-3 é
# intocado; o backup .bak-elite-v163mesa nasce; o papel final parseia
# E passa no juiz semântico (F28: nenhum Center/MoveToCenter nasce);
# a segunda passada é no-op byte a byte; o rc.xml são nunca é tocado.
# ══════════════════════════════════════════════════════════════════════════
RIG163="$WORK/rig-v163"
rm -rf "$RIG163"; mkdir -p "$RIG163/home/dono/.config/labwc"
cat >"$RIG163/home/dono/.config/labwc/rc.xml" <<'RC163ERA'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <desktops>
    <names><name>1</name><name>2</name><name>3</name><name>4</name></names>
  </desktops>
  <keyboard>
    <keybind key="W-1">
      <action name="Execute" command="elite-daemon desk 1" />
    </keybind>
    <keybind key="W-2">
      <action name="Execute" command="elite-daemon desk 2" />
    </keybind>
    <keybind key="W-S-2">
      <action name="SendToDesktop" to="2" follow="yes" />
      <action name="Execute" command="elite-daemon desk 2" />
    </keybind>
    <keybind key="W-3">
      <action name="GoToDesktop" to="3" />
      <action name="Execute" command="elite-daemon desk 3" />
    </keybind>
  </keyboard>
</labwc_config>
RC163ERA
RC163="$RIG163/home/dono/.config/labwc/rc.xml"
v163_rig() { # v163_rig <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG163/home" \
            ELITE_JUIZ_LOCK="$RIG/posup163.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v163mesa >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG163/home" \
            ELITE_JUIZ_LOCK="$RIG/posup163.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v163mesa >/dev/null 2>&1
    fi
}
v163_rig "$RIG/posup163.log"
# (1) o GoToDesktop NATIVO nasce antes do Execute nos binds carentes
# (a adjacência GoToDesktop→Execute no arquivo é a prova da ORDEM)
if [ "$(grep -cF '<action name="GoToDesktop" to="1" />' "$RC163" 2>/dev/null)" = 1 ] \
   && [ "$(grep -cF '<action name="GoToDesktop" to="2" />' "$RC163" 2>/dev/null)" = 1 ] \
   && awk '/GoToDesktop" to="2"/{g=NR} /elite-daemon desk 2/{if (g && NR-g==1) adj=1} END{exit !adj}' "$RC163" 2>/dev/null; then
    t_ok "rig v163: o GoToDesktop NATIVO nasce nos binds W-1/W-2 de era (o compositor troca a mesa DE VERDADE)"
else
    t_fail "rig v163: o GoToDesktop nativo nos binds carentes" "$(grep -n 'W-[123]\|GoToDesktop\|desk [12]' "$RC163" | head -8)"
fi
# (2) a ORDEM: o GoToDesktop vem ANTES do Execute (o gesto do compositor
# primeiro — o Execute é o cinto que registra a troca já feita)
if awk '/<keybind key="W-2">/{k=1} k && /GoToDesktop" to="2"/{g=1} k && /elite-daemon desk 2/{if (g) {ok=1}; k=0} END{exit !ok}' "$RC163" 2>/dev/null; then
    t_ok "rig v163: a ordem casa o skel (GoToDesktop primeiro, Execute cinto depois)"
else
    t_fail "rig v163: a ordem do bind migrado" "$(sed -n "/W-2/,/keybind/p" "$RC163" | head -4)"
fi
# (3) o W-S-2 segue com o SendToDesktop DELE (o gesto da janela não é
# trocado pelo gesto do viewport) e o W-3 são é intocado
if grep -qF '<action name="SendToDesktop" to="2" follow="yes" />' "$RC163" 2>/dev/null \
   && ! grep -q 'key="W-S-2".*GoToDesktop' "$RC163" 2>/dev/null \
   && [ "$(grep -cF '<action name="GoToDesktop" to="3" />' "$RC163" 2>/dev/null)" = 1 ]; then
    t_ok "rig v163: o W-S-2 do dono segue SendToDesktop e o W-3 são é intocado (a migração veste SÓ o carente)"
else
    t_fail "rig v163: o domínio do W-S-2/W-3" "$(grep -n 'W-S-2\|to="3"' "$RC163" | head -4)"
fi
# (4) F28: nenhum Center/MoveToCenter nasce (o GoToDesktop é o gesto puro)
if ! grep -qE 'Center|MoveToCenter' "$RC163" 2>/dev/null; then
    t_ok "rig v163: F28 íntegra — nenhum Center/MoveToCenter no papel final"
else
    t_fail "rig v163: a lei F28 no papel migrado" "$(grep -n 'Center' "$RC163" | head -3)"
fi
file_exists "rig v163: o backup .bak-elite-v163mesa nasce ao lado do rc.xml" "$RC163.bak-elite-v163mesa"
if [ "$tem_juiz" = 1 ] && "$JUIZDIR/craft-audit" xml "$RC163" >/dev/null 2>&1 \
   && "$JUIZDIR/craft-audit" labwc-actions "$RC163" >/dev/null 2>&1; then
    t_ok "rig v163: o rc.xml migrado parseia E passa no juiz semântico"
elif [ "$tem_juiz" = 1 ]; then
    t_fail "rig v163: o rc.xml migrado no juiz" "$("$JUIZDIR/craft-audit" labwc-actions "$RC163" 2>&1 | head -3)"
else
    t_skip "rig v163: o parser de verdade no rc.xml migrado" "craft-audit ausente (cargo fora — juízo do CI)"
fi
# (5) a segunda passada é no-op byte a byte
cp -p "$RC163" "$RIG163/rc-antes.txt"
v163_rig "$RIG/posup163b.log"
cmp -s "$RIG163/rc-antes.txt" "$RC163" \
    && t_ok "rig v163: a segunda passada é NO-OP byte a byte (as mesas vestidas = nada a fazer)" \
    || t_fail "rig v163: a idempotência da mesa real" "o rc.xml mudou na segunda passada"
# (6) o NUNCA: um rc.xml já são (todos os binds com o par completo) e um
# rc.xml sem os binds de mesa NUNCA são tocados
RIG163S="$WORK/rig-v163-sao"
rm -rf "$RIG163S"; mkdir -p "$RIG163S/home/dono/.config/labwc" "$RIG163S/home/novo/.config/labwc"
printf '%s\n' '<?xml version="1.0" encoding="UTF-8"?>' '<labwc_config>' '  <desktops>' '    <names><name>1</name><name>2</name><name>3</name><name>4</name></names>' '  </desktops>' '  <keyboard>' '    <keybind key="W-1"><action name="GoToDesktop" to="1" /><action name="Execute" command="elite-daemon desk 1" /></keybind>' '    <keybind key="W-2"><action name="GoToDesktop" to="2" /><action name="Execute" command="elite-daemon desk 2" /></keybind>' '  </keyboard>' '</labwc_config>' >"$RIG163S/home/dono/.config/labwc/rc.xml"
printf '%s\n' '<?xml version="1.0" encoding="UTF-8"?>' '<labwc_config>' '  <keyboard>' '    <keybind key="W-a"><action name="Execute" command="craft-apps" /></keybind>' '  </keyboard>' '</labwc_config>' >"$RIG163S/home/novo/.config/labwc/rc.xml"
cp -p "$RIG163S/home/dono/.config/labwc/rc.xml" "$RIG163S/dono-antes.txt"
cp -p "$RIG163S/home/novo/.config/labwc/rc.xml" "$RIG163S/novo-antes.txt"
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG163S/home" \
        ELITE_JUIZ_LOCK="$RIG/posup163s.lock" ELITE_JUIZ_LOG="$RIG/posup163s.log" \
        bash "$POSUP" juiz-v163mesa >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG163S/home" \
            ELITE_JUIZ_LOCK="$RIG/posup163s.lock" ELITE_JUIZ_LOG="$RIG/posup163s.log" \
            bash "$POSUP" juiz-v163mesa >/dev/null 2>&1
fi
cmp -s "$RIG163S/dono-antes.txt" "$RIG163S/home/dono/.config/labwc/rc.xml" \
    && t_ok "rig v163: o rc.xml são é intocado (todos os pares completos = guarda grep-gated de verdade)" \
    || t_fail "rig v163: o rc.xml são foi tocado" "a dose mexeu onde não devia"
cmp -s "$RIG163S/novo-antes.txt" "$RIG163S/home/novo/.config/labwc/rc.xml" \
    && t_ok "rig v163: o rc.xml sem binds de mesa é intocado (nada a vestir — o teclado é domínio do dono)" \
    || t_fail "rig v163: o rc.xml sem binds foi tocado" "a dose mexeu onde não devia"
unset RIG163 RC163 RIG163S

# ══════════════════════════════════════════════════════════════════════════
# v164 — O CINTO DO SendToDesktop EM CARNE (a porta `juiz-v164mesa`): um
# rc.xml de era com o W-S-1/W-S-Left carregando o Execute `elite-daemon
# desk` de era ao lado do SendToDesktop follow (o réu da bancada v163:
# o gesto mandava a janela para outra mesa e a TAG DELA seguia na mesa
# de era — a dock via a janela "na mesa de era" e o activate puxava o
# compositor DE VOLTA), o W-1 do GoToDesktop com o par COMPLETO de
# sempre e o W-S-2 JÁ são (o cinto novo veste). A migração veste o
# janela-desk nos binds W-S-* carentes, o W-1 segue com o desk de
# sempre; o backup .bak-elite-v164mesa nasce; o papel final parseia E
# passa no juiz semântico (F28); a segunda passada é no-op byte a byte;
# o rc.xml sem binds W-S-* NUNCA é tocado.
# ══════════════════════════════════════════════════════════════════════════
RIG164="$WORK/rig-v164"
rm -rf "$RIG164"; mkdir -p "$RIG164/home/dono/.config/labwc"
cat >"$RIG164/home/dono/.config/labwc/rc.xml" <<'RC164ERA'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <desktops>
    <names><name>1</name><name>2</name><name>3</name><name>4</name></names>
  </desktops>
  <keyboard>
    <keybind key="W-1">
      <action name="GoToDesktop" to="1" />
      <action name="Execute" command="elite-daemon desk 1" />
    </keybind>
    <keybind key="W-S-1">
      <action name="SendToDesktop" to="1" follow="yes" />
      <action name="Execute" command="elite-daemon desk 1" />
    </keybind>
    <keybind key="W-S-Left">
      <action name="SendToDesktop" to="left" wrap="yes" follow="yes" />
      <action name="Execute" command="elite-daemon desk left" />
    </keybind>
    <keybind key="W-S-2">
      <action name="SendToDesktop" to="2" follow="yes" />
      <action name="Execute" command="elite-daemon janela-desk 2" />
    </keybind>
  </keyboard>
</labwc_config>
RC164ERA
RC164="$RIG164/home/dono/.config/labwc/rc.xml"
v164_rig() { # v164_rig <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG164/home" \
            ELITE_JUIZ_LOCK="$RIG/posup164.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v164mesa >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG164/home" \
                ELITE_JUIZ_LOCK="$RIG/posup164.lock" ELITE_JUIZ_LOG="$1" \
                bash "$POSUP" juiz-v164mesa >/dev/null 2>&1
    fi
}
v164_rig "$RIG/posup164.log"
# (1) o cinto janela-desk veste nos binds W-S-* carentes (o SendToDesktop
# de cada bind segue INTACTO — o gesto do compositor é dele)
if [ "$(grep -cF 'command="elite-daemon janela-desk 1"' "$RC164" 2>/dev/null)" -ge 1 ] \
   && [ "$(grep -cF 'command="elite-daemon janela-desk left"' "$RC164" 2>/dev/null)" = 1 ] \
   && grep -qF '<action name="SendToDesktop" to="left" wrap="yes" follow="yes" />' "$RC164" 2>/dev/null \
   && grep -qF '<action name="SendToDesktop" to="1" follow="yes" />' "$RC164" 2>/dev/null; then
    t_ok "rig v164: o cinto janela-desk veste nos W-S-1/W-S-Left de era (o SendToDesktop do dono segue intacto)"
else
    t_fail "rig v164: o cinto nos binds W-S-* carentes" "$(grep -n 'W-S-\|SendToDesktop\|janela-desk\|desk' "$RC164" | head -10)"
fi
# (2) o W-1 do GoToDesktop segue com o desk DE SEMPRE (o gesto do
# viewport puro NUNCA é tocado — o cinto é só do gesto da JANELA)
if [ "$(awk '/<keybind key="W-1">/{k=1} k && /elite-daemon desk 1/{d=1} k && /janela-desk/{j=1} /<\/keybind>/{k=0} END{print d+0, j+0}' "$RC164" 2>/dev/null)" = "1 0" ]; then
    t_ok "rig v164: o W-1 do GoToDesktop segue com o desk de sempre (o cinto é só do gesto da janela)"
else
    t_fail "rig v164: o domínio do W-1" "$(sed -n '/W-1>/,/keybind/p' "$RC164" | head -4)"
fi
# (3) F28: nenhum Center/MoveToCenter nasce (o cinto é o Execute puro)
if ! grep -qE 'Center|MoveToCenter' "$RC164" 2>/dev/null; then
    t_ok "rig v164: F28 íntegra — nenhum Center/MoveToCenter no papel final"
else
    t_fail "rig v164: a lei F28 no papel migrado" "$(grep -n 'Center' "$RC164" | head -3)"
fi
file_exists "rig v164: o backup .bak-elite-v164mesa nasce ao lado do rc.xml" "$RC164.bak-elite-v164mesa"
if [ "$tem_juiz" = 1 ] && "$JUIZDIR/craft-audit" xml "$RC164" >/dev/null 2>&1 \
   && "$JUIZDIR/craft-audit" labwc-actions "$RC164" >/dev/null 2>&1; then
    t_ok "rig v164: o rc.xml migrado parseia E passa no juiz semântico"
elif [ "$tem_juiz" = 1 ]; then
    t_fail "rig v164: o rc.xml migrado no juiz" "$("$JUIZDIR/craft-audit" labwc-actions "$RC164" 2>&1 | head -3)"
else
    t_skip "rig v164: o parser de verdade no rc.xml migrado" "craft-audit ausente (cargo fora — juízo do CI)"
fi
# (4) a segunda passada é no-op byte a byte (o bind já são não é tocado)
cp -p "$RC164" "$RIG164/rc-antes.txt"
v164_rig "$RIG/posup164b.log"
cmp -s "$RIG164/rc-antes.txt" "$RC164" \
    && t_ok "rig v164: a segunda passada é NO-OP byte a byte (os binds vestidos = nada a fazer)" \
    || t_fail "rig v164: a idempotência do cinto" "o rc.xml mudou na segunda passada"
# (5) o NUNCA: um rc.xml sem binds W-S-* de mesa NUNCA é tocado
RIG164S="$WORK/rig-v164-sao"
rm -rf "$RIG164S"; mkdir -p "$RIG164S/home/novo/.config/labwc"
printf '%s\n' '<?xml version="1.0" encoding="UTF-8"?>' '<labwc_config>' '  <keyboard>' '    <keybind key="W-a"><action name="Execute" command="craft-apps" /></keybind>' '    <keybind key="W-2"><action name="GoToDesktop" to="2" /><action name="Execute" command="elite-daemon desk 2" /></keybind>' '  </keyboard>' '</labwc_config>' >"$RIG164S/home/novo/.config/labwc/rc.xml"
cp -p "$RIG164S/home/novo/.config/labwc/rc.xml" "$RIG164S/novo-antes.txt"
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG164S/home" \
        ELITE_JUIZ_LOCK="$RIG/posup164s.lock" ELITE_JUIZ_LOG="$RIG/posup164s.log" \
        bash "$POSUP" juiz-v164mesa >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG164S/home" \
            ELITE_JUIZ_LOCK="$RIG/posup164s.lock" ELITE_JUIZ_LOG="$RIG/posup164s.log" \
            bash "$POSUP" juiz-v164mesa >/dev/null 2>&1
fi
cmp -s "$RIG164S/novo-antes.txt" "$RIG164S/home/novo/.config/labwc/rc.xml" \
    && t_ok "rig v164: o rc.xml sem binds W-S-* é intocado (o W-2 do GoToDesktop segue — nada a vestir)" \
    || t_fail "rig v164: o rc.xml sem binds foi tocado" "a dose mexeu onde não devia"
unset RIG164 RC164 RIG164S

# ══════════════════════════════════════════════════════════════════════════
# v165 — O FIM DA CORRIDA DUPLA EM CARNE (a porta `juiz-v165mesa`): um
# rc.xml de era com o Execute `elite-daemon desk` nos binds de TROCA
# (W-1, W-2, W-bracketleft e o scroll do Root — o réu do
# dump-unificado-v164 §2: 57 clientes elite-daemon-desk no bars.log,
# cada gesto do teclado vestia activate+commit EM CIMA do GoToDesktop
# NATIVO) e o cinto janela-desk VIVO nos W-S-* (a tabela autoritativa
# precisa da voz do gesto — o v165 NUNCA o toca). A migração ARRANCA o
# Execute desk dos binds de troca, o GoToDesktop segue SOZINHO, o
# SendToDesktop + janela-desk segue INTACTO; o backup
# .bak-elite-v165mesa nasce; o papel final parseia E passa no juiz
# semântico (F28); a segunda passada é no-op byte a byte; o rc.xml sem
# Execute desk NUNCA é tocado.
# ══════════════════════════════════════════════════════════════════════════
RIG165="$WORK/rig-v165"
rm -rf "$RIG165"; mkdir -p "$RIG165/home/dono/.config/labwc"
cat >"$RIG165/home/dono/.config/labwc/rc.xml" <<'RC165ERA'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <desktops>
    <names><name>1</name><name>2</name><name>3</name><name>4</name></names>
  </desktops>
  <keyboard>
    <keybind key="W-1">
      <action name="GoToDesktop" to="1" />
      <action name="Execute" command="elite-daemon desk 1" />
    </keybind>
    <keybind key="W-2">
      <action name="GoToDesktop" to="2" />
      <action name="Execute" command="elite-daemon desk 2" />
    </keybind>
    <keybind key="W-bracketleft">
      <action name="GoToDesktop" to="left" wrap="yes" />
      <action name="Execute" command="elite-daemon desk left" />
    </keybind>
    <keybind key="W-S-1">
      <action name="SendToDesktop" to="1" follow="yes" />
      <action name="Execute" command="elite-daemon janela-desk 1" />
    </keybind>
    <keybind key="W-S-Left">
      <action name="SendToDesktop" to="left" wrap="yes" follow="yes" />
      <action name="Execute" command="elite-daemon janela-desk left" />
    </keybind>
  </keyboard>
  <mouse>
    <context name="Root">
      <mousebind direction="Up" action="Scroll">
        <action name="GoToDesktop" to="left" wrap="yes" />
        <action name="Execute" command="elite-daemon desk left" />
      </mousebind>
    </context>
  </mouse>
</labwc_config>
RC165ERA
RC165="$RIG165/home/dono/.config/labwc/rc.xml"
v165_rig() { # v165_rig <log>
    if [ "$SANDBOX" = "root" ]; then
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG165/home" \
            ELITE_JUIZ_LOCK="$RIG/posup165.lock" ELITE_JUIZ_LOG="$1" \
            bash "$POSUP" juiz-v165mesa >/dev/null 2>&1
    else
        unshare -rm --propagation private \
            env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG165/home" \
                ELITE_JUIZ_LOCK="$RIG/posup165.lock" ELITE_JUIZ_LOG="$1" \
                bash "$POSUP" juiz-v165mesa >/dev/null 2>&1
    fi
}
v165_rig "$RIG/posup165.log"
# (1) o Execute desk SAIU de TODOS os binds de troca (W-1, W-2,
# W-bracket e o scroll do Root — o GoToDesktop fica SOZINHO)
if ! grep -qF 'command="elite-daemon desk' "$RC165" 2>/dev/null \
   && grep -qF '<action name="GoToDesktop" to="1" />' "$RC165" 2>/dev/null \
   && grep -qF '<action name="GoToDesktop" to="left" wrap="yes" />' "$RC165" 2>/dev/null; then
    t_ok "rig v165: o Execute desk SAIU dos binds de troca (o GoToDesktop NATIVO fica sozinho — o fim da corrida dupla)"
else
    t_fail "rig v165: a arrancada do Execute desk" "$(grep -n 'elite-daemon desk\|GoToDesktop' "$RC165" | head -8)"
fi
# (2) o cinto janela-desk dos W-S-* segue VIVO (a tabela autoritativa
# precisa da voz do gesto SendToDesktop — o v165 nunca o toca)
if [ "$(grep -cF 'command="elite-daemon janela-desk 1"' "$RC165" 2>/dev/null)" -ge 1 ] \
   && [ "$(grep -cF 'command="elite-daemon janela-desk left"' "$RC165" 2>/dev/null)" = 1 ] \
   && grep -qF '<action name="SendToDesktop" to="1" follow="yes" />' "$RC165" 2>/dev/null; then
    t_ok "rig v165: o cinto janela-desk dos W-S-* segue vivo (o SendToDesktop do dono intacto)"
else
    t_fail "rig v165: o cinto W-S-* vivo" "$(grep -n 'W-S-\|SendToDesktop\|janela-desk' "$RC165" | head -8)"
fi
# (3) F28: nenhum Center/MoveToCenter nasce
if ! grep -qE 'Center|MoveToCenter' "$RC165" 2>/dev/null; then
    t_ok "rig v165: F28 íntegra — nenhum Center/MoveToCenter no papel final"
else
    t_fail "rig v165: a lei F28 no papel migrado" "$(grep -n 'Center' "$RC165" | head -3)"
fi
file_exists "rig v165: o backup .bak-elite-v165mesa nasce ao lado do rc.xml" "$RC165.bak-elite-v165mesa"
if [ "$tem_juiz" = 1 ] && "$JUIZDIR/craft-audit" xml "$RC165" >/dev/null 2>&1 \
   && "$JUIZDIR/craft-audit" labwc-actions "$RC165" >/dev/null 2>&1; then
    t_ok "rig v165: o rc.xml migrado parseia E passa no juiz semântico"
elif [ "$tem_juiz" = 1 ]; then
    t_fail "rig v165: o rc.xml migrado no juiz" "$("$JUIZDIR/craft-audit" labwc-actions "$RC165" 2>&1 | head -3)"
else
    t_skip "rig v165: o parser de verdade no rc.xml migrado" "craft-audit ausente (cargo fora — juízo do CI)"
fi
# (4) a segunda passada é no-op byte a byte
cp -p "$RC165" "$RIG165/rc-antes.txt"
v165_rig "$RIG/posup165b.log"
cmp -s "$RIG165/rc-antes.txt" "$RC165" \
    && t_ok "rig v165: a segunda passada é NO-OP byte a byte (os binds puros = nada a fazer)" \
    || t_fail "rig v165: a idempotência da arrancada" "o rc.xml mudou na segunda passada"
# (5) o NUNCA: um rc.xml SEM Execute desk NUNCA é tocado
RIG165S="$WORK/rig-v165-sao"
rm -rf "$RIG165S"; mkdir -p "$RIG165S/home/novo/.config/labwc"
printf '%s\n' '<?xml version="1.0" encoding="UTF-8"?>' '<labwc_config>' '  <keyboard>' '    <keybind key="W-1"><action name="GoToDesktop" to="1" /></keybind>' '    <keybind key="W-a"><action name="Execute" command="craft-apps" /></keybind>' '  </keyboard>' '</labwc_config>' >"$RIG165S/home/novo/.config/labwc/rc.xml"
cp -p "$RIG165S/home/novo/.config/labwc/rc.xml" "$RIG165S/novo-antes.txt"
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG165S/home" \
        ELITE_JUIZ_LOCK="$RIG/posup165s.lock" ELITE_JUIZ_LOG="$RIG/posup165s.log" \
        bash "$POSUP" juiz-v165mesa >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG165S/home" \
            ELITE_JUIZ_LOCK="$RIG/posup165s.lock" ELITE_JUIZ_LOG="$RIG/posup165s.log" \
            bash "$POSUP" juiz-v165mesa >/dev/null 2>&1
fi
cmp -s "$RIG165S/novo-antes.txt" "$RIG165S/home/novo/.config/labwc/rc.xml" \
    && t_ok "rig v165: o rc.xml sem Execute desk é intocado (o GoToDesktop puro segue — nada a arrancar)" \
    || t_fail "rig v165: o rc.xml são foi tocado" "a dose mexeu onde não devia"
unset RIG165 RC165 RIG165S

# ══ v178 (1.0-178.0) · O DRIFT DA AUDITORIA-178 EM CARNE (o juiz-v178: o
#         home de v176 com o W-S-n da v177 plantado, o themerc no 8, o
#         menu capitalizado, o dock-pins com o fóssil brave-origin, o
#         guard do keyring de v168 e o swaync de era — a migração
#         veste TUDO, o XML/JSON parseia, a segunda passada é no-op e
#         o backup único nasce ao lado) ══
RIG178="$WORK/rig-v178"
rm -rf "$RIG178"
mkdir -p "$RIG178/home/dono/.config/labwc" "$RIG178/home/dono/.config/elite" "$RIG178/home/dono/.config/swaync"
# (a) o rc.xml de v176: o W-S-p da casa SEM o W-A-p, o W-S-n da v177
#     plantado com o comentário de era e os comentários antigos
cat >"$RIG178/home/dono/.config/labwc/rc.xml" <<'R178RC'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <keyboard>
    <keybind key="W-S-p">
      <action name="Execute" command="craft-shot area" />
    </keybind>
    <!-- v177 — A CENTRAL DE NOTIFICAÇÕES NO W-S-n (a integração do swaync:
         o clique direito do relógio abre a central — o atalho é a porta
         do teclado; o W-n segue a REDE de sempre (E195 T2), o S soma a
         notificação: 'Shift+n' = a central fala). -->
    <keybind key="W-S-n">
      <action name="Execute" command="swaync-client -t -sw" />
    </keybind>
  </keyboard>
  <!-- W-l lock, Print/S-Print captura (W-p/W-S-p seguem p/ o 75% sem
       Print de E136); a rede de fósseis do craft-rice ganha o pré-F16.2
       e quem segura a velha renova
  Em minúsculas, W-p = região, W-S-p = tela inteira, SEM ambiguidade. -->
</labwc_config>
R178RC
cp -p "$RIG178/home/dono/.config/labwc/rc.xml" "$RIG178/rc-antes.txt"
# (b) o themerc no 8 de era + (c) o menu capitalizado + (d) o dock-pins
#     com o fóssil brave-origin
printf '%s\n' '# themerc da casa' 'menu.items.padding.x: 8' 'menu.items.padding.y: 4' >"$RIG178/home/dono/.config/labwc/themerc-override"
printf '%s\n' '<?xml version="1.0" encoding="UTF-8"?>' '<openbox_menu><menu id="root-menu">' '<item label="Monitor de Recursos"><action name="Execute" command="resources" /></item>' '</menu></openbox_menu>' >"$RIG178/home/dono/.config/labwc/menu.xml"
printf '%s\n' '# pins da dock — 1 ID de .desktop por linha (craft-pin add/rm gere)' '# v2.1.1 (run #93): o brave-origin instala '"'"'firefox.desktop'"'"' (contrato' '# do build.sh) — pin com ID que não resolve NUNCA mais vai a file: o' '# DesktopAppInfo.new devolve NULL e o PyGObject lança TypeError.' 'foot.desktop' >"$RIG178/home/dono/.config/elite/dock-pins"
# (e) o guard do keyring de v168 + (f) o swaync de era
printf '%s\n' '# autostart da casa' 'if command -v gnome-keyring-daemon >/dev/null 2>&1 \' '   && ! pgrep -u "$(id -u)" -x gnome-keyring-d >/dev/null 2>&1; then' '    eval "$(gnome-keyring-daemon --start --components=secrets 2>/dev/null)" || true' 'fi' >"$RIG178/home/dono/.config/labwc/autostart"
printf '%s\n' '{' '  "notification-grouping": true,' '  "relative-timestamps": true,' '  "timeout": 8' '}' >"$RIG178/home/dono/.config/swaync/config.json"
printf '%s\n' '/* Archcraft ELITE · SwayNC CSS — paleta oficial */' '.notification-row { outline: none; }' >"$RIG178/home/dono/.config/swaync/style.css"
# a migração em carne (o juiz-v178 do posup — o mesmo corpo da dose)
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG178/home" \
        ELITE_JUIZ_LOCK="$RIG/posup178.lock" ELITE_JUIZ_LOG="$RIG/posup178.log" \
        bash "$POSUP" juiz-v178 >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG178/home" \
            ELITE_JUIZ_LOCK="$RIG/posup178.lock" ELITE_JUIZ_LOG="$RIG/posup178.log" \
            bash "$POSUP" juiz-v178 >/dev/null 2>&1
fi
RC178="$RIG178/home/dono/.config/labwc/rc.xml"
# (1) o W-S-n MORREU (o bind E o comentário)
if grep -q 'key="W-S-n"\|swaync-client -t -sw' "$RC178" 2>/dev/null; then
    t_fail "rig v178: o W-S-n da v177 morre no rc.xml do rig" "$(grep -n 'W-S-n' "$RC178" | head -2)"
else
    t_ok "rig v178: o W-S-n MORREU no rc.xml (sem atalho de teclado para a central — o clique direito do relógio é a porta única)"
fi
# (2) o W-A-p NASCEU ao lado do W-S-p
if grep -q 'key="W-A-p"' "$RC178" 2>/dev/null && grep -q 'command="craft-shot full"' "$RC178" 2>/dev/null; then
    t_ok "rig v178: o W-A-p NASCEU com o craft-shot full (a tela inteira do teclado 75%)"
else
    t_fail "rig v178: o W-A-p nasce no rig" "o bind não vestiu"
fi
# (3) o comentário fala a língua nova
if grep -q 'Em minúsculas, W-S-p = região, W-A-p = tela' "$RC178" 2>/dev/null; then
    t_ok "rig v178: o comentário dos screenshots fala a língua nova (W-S-p região · W-A-p tela)"
else
    t_fail "rig v178: o comentário atualizado" "a linha de era segue no papel"
fi
# (4) o papel final é XML são (o parser de verdade da casa)
xml_ok "rig v178: o rc.xml migrado casa no parser" "$RC178"
# (5) o themerc no 12, o menu na grafia da casa, o fóssil do dock-pins colhido
grep -q '^menu\.items\.padding\.x: 12$' "$RIG178/home/dono/.config/labwc/themerc-override" 2>/dev/null \
    && t_ok "rig v178: o themerc-override veste o respiro 12 (a peça da v177 que nunca chegou)" \
    || t_fail "rig v178: o respiro 12 do themerc" "$(grep 'padding.x' "$RIG178/home/dono/.config/labwc/themerc-override" 2>/dev/null | head -1)"
grep -q 'label="Monitor de recursos"' "$RIG178/home/dono/.config/labwc/menu.xml" 2>/dev/null \
    && t_ok "rig v178: o menu.xml veste a grafia da casa (Monitor de recursos)" \
    || t_fail "rig v178: a grafia do menu.xml" "o rótulo capitalizado segue"
if grep -q 'brave-origin\|PyGObject' "$RIG178/home/dono/.config/elite/dock-pins" 2>/dev/null; then
    t_fail "rig v178: o fóssil brave-origin sai do dock-pins" "o comentário de v2.1.1 segue no papel"
else
    t_ok "rig v178: o fóssil brave-origin/PyGObject SAIU do dock-pins (os pins seguem byte a byte)"
fi
grep -q '^foot\.desktop$' "$RIG178/home/dono/.config/elite/dock-pins" 2>/dev/null \
    && t_ok "rig v178: os PINS do dono sobrevivem à colheita do fóssil" \
    || t_fail "rig v178: os pins sobrevivem" "a migração tocou nos pins"
# (6) o guard do keyring ENDURECEU (espera o PAM)
grep -q 'v178 — O GUARD ESPERA O PAM' "$RIG178/home/dono/.config/labwc/autostart" 2>/dev/null \
    && t_ok "rig v178: o guard do keyring espera o PAM (pgrep OU socket — a corrida do nascimento fecha)" \
    || t_fail "rig v178: o guard endurecido" "o guard de v168 segue no papel"
sh -n "$RIG178/home/dono/.config/labwc/autostart" 2>/dev/null \
    && t_ok "rig v178: o autostart migrado é sh são" \
    || t_fail "rig v178: o autostart migrado parseia" "$(sh -n "$RIG178/home/dono/.config/labwc/autostart" 2>&1 | head -1)"
# (7) o swaync: os DOIS knots + a banda de foco
grep -q '"relative-timestamps": false' "$RIG178/home/dono/.config/swaync/config.json" 2>/dev/null \
    && t_ok "rig v178: o swaync do rig veste o horário absoluto (o 'Now'/'mins ago' inglês morre)" \
    || t_fail "rig v178: o horário absoluto do swaync" "o true de era segue"
grep -q '"notification-grouping": false' "$RIG178/home/dono/.config/swaync/config.json" 2>/dev/null \
    && t_ok "rig v178: o swaync do rig veste a lista plana" \
    || t_fail "rig v178: a lista plana do swaync" "o grouping true segue"
grep -q 'notification-row:focus' "$RIG178/home/dono/.config/swaync/style.css" 2>/dev/null \
    && t_ok "rig v178: a banda de foco do primeiro card morre no CSS do rig" \
    || t_fail "rig v178: a banda de foco morre" "a regra não vestiu"
# (8) os backups únicos nasceram ao lado
_bak178="$(find "$RIG178/home/dono" -name '*.bak-elite-v178' 2>/dev/null | wc -l)"
[ "$_bak178" -ge 5 ] \
    && t_ok "rig v178: os backups únicos .bak-elite-v178 nasceram ao lado (um por peça tocada)" \
    || t_fail "rig v178: os backups da migração" "só $_bak178 backup(s) no chão (esperava ≥5)"
# (9) a segunda passada é NO-OP (nenhum backup novo; o papel estável)
cp -p "$RC178" "$RIG178/rc-passada1.txt"
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG178/home" \
        ELITE_JUIZ_LOCK="$RIG/posup178.lock" ELITE_JUIZ_LOG="$RIG/posup178.log" \
        bash "$POSUP" juiz-v178 >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG178/home" \
            ELITE_JUIZ_LOCK="$RIG/posup178.lock" ELITE_JUIZ_LOG="$RIG/posup178.log" \
            bash "$POSUP" juiz-v178 >/dev/null 2>&1
fi
_bak178b="$(find "$RIG178/home/dono" -name '*.bak-elite-v178' 2>/dev/null | wc -l)"
if [ "$_bak178" = "$_bak178b" ] && cmp -s "$RIG178/rc-passada1.txt" "$RC178"; then
    t_ok "rig v178: a segunda passada é NO-OP (zero backup novo — idempotência de lei)"
else
    t_fail "rig v178: a idempotência da migração" "backups $_bak178→$_bak178b ou o papel mudou"
fi
# (10) nenhum tmp órfão no chão
[ -z "$(find "$RIG178/home/dono" -name '.elite-v178*' 2>/dev/null | head -1)" ] \
    && t_ok "rig v178: nenhum tmp órfão no chão (a escrita atômica limpou a casa)" \
    || t_fail "rig v178: o tmp órfão" "$(find "$RIG178/home/dono" -name '.elite-v178*' 2>/dev/null | head -2)"
unset RIG178 RC178 _bak178 _bak178b

# ══ v178 (fechamento da auditoria-agente) · O JUIZ DE XML NO PORTÃO — o
#         papel DOENTE NUNCA veste: o rc.xml mal-formado segue byte a
#         byte (o parecer de era era pós-escrita e só logava; o portão
#         recusa ANTES de gravar — a simetria com o juiz de JSON) ══
RIG178X="$WORK/rig-v178x"
rm -rf "$RIG178X"
mkdir -p "$RIG178X/home/dono/.config/labwc"
# o rc.xml DOENTE: o W-S-n da v177 presente e o root NUNCA fecha (o
# parser recusa) — a peça (a2) do W-A-p tentaria nascer no MESMO papel
cat >"$RIG178X/home/dono/.config/labwc/rc.xml" <<'R178XRC'
<?xml version="1.0" encoding="UTF-8"?>
<labwc_config>
  <keyboard>
    <keybind key="W-S-n">
      <action name="Execute" command="swaync-client -t -sw" />
    </keybind>
  </keyboard>
R178XRC
cp -p "$RIG178X/home/dono/.config/labwc/rc.xml" "$RIG178X/rc-doente-antes.txt"
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG178X/home" \
        ELITE_JUIZ_LOCK="$RIG/posup178x.lock" ELITE_JUIZ_LOG="$RIG/posup178x.log" \
        bash "$POSUP" juiz-v178 >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG178X/home" \
            ELITE_JUIZ_LOCK="$RIG/posup178x.lock" ELITE_JUIZ_LOG="$RIG/posup178x.log" \
            bash "$POSUP" juiz-v178 >/dev/null 2>&1
fi
RC178X="$RIG178X/home/dono/.config/labwc/rc.xml"
if [ "$tem_juiz" = "1" ]; then
    if cmp -s "$RIG178X/rc-doente-antes.txt" "$RC178X" \
        && grep -q 'key="W-S-n"' "$RC178X" 2>/dev/null; then
        t_ok "rig v178x: o papel DOENTE segue byte a byte (o juiz no PORTÃO recusou — nada veste num XML que não parseia)"
    else
        t_fail "rig v178x: o juiz no portão" "o rc.xml doente mudou (o portão gravou ou vestiu)"
    fi
    if grep -q 'key="W-A-p"' "$RC178X" 2>/dev/null; then
        t_fail "rig v178x: o W-A-p NÃO nasce em papel doente" "o bind nasceu num XML que não parseia"
    else
        t_ok "rig v178x: o W-A-p NÃO nasceu (o portão recusa a peça (a2) no mesmo papel doente)"
    fi
else
    t_skip "rig v178x: o juiz no portão" "juiz XML ausente (sem cargo e sem xmllint no ambiente)"
fi
unset RIG178X RC178X

# ══ v179 (1.0-179.0) · A HIGIENE DO CICLO EM CARNE (o juiz-v179: o home
#         com CINCO backups .bak-elite-* do mesmo alvo com mtimes
#         desencontrados, um backup de TERCEIRO sem a assinatura da casa
#         e um log ~/.cache/elite/bar.log de 1.2MB — o teto guarda os 3
#         mais recentes, o fóssil de terceiro segue intocado, o log cai
#         para a cauda de 256KB e a segunda passada é no-op) ══
RIG179="$WORK/rig-v179"
rm -rf "$RIG179"
mkdir -p "$RIG179/home/dono/.config/labwc" "$RIG179/home/dono/.cache/elite"
printf '%s\n' '<labwc_config />' >"$RIG179/home/dono/.config/labwc/rc.xml"
_i=0
while [ "$_i" -lt 5 ]; do
    _tag="$((171 + _i))"
    printf 'bak v%s\n' "$_tag" >"$RIG179/home/dono/.config/labwc/rc.xml.bak-elite-v${_tag}"
    touch -d "2026-12-0$((_i + 1)) 10:00" "$RIG179/home/dono/.config/labwc/rc.xml.bak-elite-v${_tag}"
    _i=$((_i + 1))
done
printf '%s\n' 'backup pessoal do dono' >"$RIG179/home/dono/.config/labwc/rc.xml.bak-pessoal"
touch -d "2026-11-01 10:00" "$RIG179/home/dono/.config/labwc/rc.xml.bak-pessoal"
while [ "$_i" -lt 40000 ]; do
    printf 'linha %06d do log da casa\n' "$_i"
    _i=$((_i + 1))
done >"$RIG179/home/dono/.cache/elite/bar.log"
# a higiene em carne (o juiz-v179 do posup — o mesmo corpo da dose)
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG179/home" \
        ELITE_JUIZ_LOCK="$RIG/posup179.lock" ELITE_JUIZ_LOG="$RIG/posup179.log" \
        bash "$POSUP" juiz-v179 >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG179/home" \
            ELITE_JUIZ_LOCK="$RIG/posup179.lock" ELITE_JUIZ_LOG="$RIG/posup179.log" \
            bash "$POSUP" juiz-v179 >/dev/null 2>&1
fi
# (1) o TETO: os 3 backups MAIS RECENTES ficam, os 2 fósseis da casa saem
_qtd="$(find "$RIG179/home/dono/.config/labwc" -name 'rc.xml.bak-elite-*' | wc -l)"
if [ "$_qtd" = "3" ] \
   && [ -f "$RIG179/home/dono/.config/labwc/rc.xml.bak-elite-v173" ] \
   && [ -f "$RIG179/home/dono/.config/labwc/rc.xml.bak-elite-v175" ] \
   && [ ! -e "$RIG179/home/dono/.config/labwc/rc.xml.bak-elite-v171" ] \
   && [ ! -e "$RIG179/home/dono/.config/labwc/rc.xml.bak-elite-v172" ]; then
    t_ok "rig v179: o TETO guarda os 3 backups mais recentes (v173/v174/v175) e colhe os 2 fósseis da casa"
else
    t_fail "rig v179: o teto de backups" "sobraram $_qtd backup(s) da casa (esperados: exatamente 3, os mais novos)"
fi
# (2) a CERCA: o backup de TERCEIRO segue intocado (sem a assinatura)
if [ -f "$RIG179/home/dono/.config/labwc/rc.xml.bak-pessoal" ] \
   && [ "$(cat "$RIG179/home/dono/.config/labwc/rc.xml.bak-pessoal" 2>/dev/null)" = "backup pessoal do dono" ]; then
    t_ok "rig v179: o backup de TERCEIRO intocado (o padrão .bak-elite- é a assinatura da casa — nada mais é visto)"
else
    t_fail "rig v179: a cerca do domínio" "o backup pessoal do dono sumiu ou mudou"
fi
# (3) a ROTAÇÃO: o log cai para a cauda de 256KB com a última linha viva
_sz="$(stat -c %s "$RIG179/home/dono/.cache/elite/bar.log" 2>/dev/null || echo 0)"
if [ "$_sz" = "262144" ] \
   && [ "$(tail -n 1 "$RIG179/home/dono/.cache/elite/bar.log" 2>/dev/null)" = "linha 039999 do log da casa" ]; then
    t_ok "rig v179: o log da casa caiu para a cauda de 256KB com a última linha viva (a rotação sem python — a lei E35.1)"
else
    t_fail "rig v179: a rotação dos logs" "tamanho $_sz (esperado 262144) ou a cauda não é a última linha"
fi
# (4) a IDEMPOTÊNCIA: a segunda passada é no-op (nada mais a colher)
if [ "$SANDBOX" = "root" ]; then
    env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG179/home" \
        ELITE_JUIZ_LOCK="$RIG/posup179.lock" ELITE_JUIZ_LOG="$RIG/posup179.log" \
        bash "$POSUP" juiz-v179 >/dev/null 2>&1
else
    unshare -rm --propagation private \
        env PATH="$JUIZDIR:/usr/bin:/bin" ELITE_JUIZ_HOME="$RIG179/home" \
            ELITE_JUIZ_LOCK="$RIG/posup179.lock" ELITE_JUIZ_LOG="$RIG/posup179.log" \
            bash "$POSUP" juiz-v179 >/dev/null 2>&1
fi
_qtd2="$(find "$RIG179/home/dono/.config/labwc" -name 'rc.xml.bak-elite-*' | wc -l)"
_sz2="$(stat -c %s "$RIG179/home/dono/.cache/elite/bar.log" 2>/dev/null || echo 0)"
if [ "$_qtd2" = "3" ] && [ "$_sz2" = "262144" ] \
   && [ -f "$RIG179/home/dono/.config/labwc/rc.xml.bak-pessoal" ]; then
    t_ok "rig v179: a segunda passada é no-op (3 backups, 256KB, o terceiro de pé — nada mais a colher)"
else
    t_fail "rig v179: a idempotência da higiene" "a 2ª passada mudou o papel (backups: $_qtd2, log: $_sz2)"
fi
unset RIG179 _i _tag _qtd _qtd2 _sz _sz2

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase45.txt"
exit 0
