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

# ═══ F34 (1.0-154) · O RIG DO SELETOR UNIVERSAL (o juiz-f34: o W-v de era
#         vira o elite-select clipboard, a tecla XF86PowerOff nasce com o
#         elite-select power — ambas DENTRO do sh -c do fecho universal;
#         o rc.xml do dono SEM os marcadores de era é INTOCÁVEL, o papel
#         que não parseia no juiz NÃO veste, e o cinto do logind veste o
#         HandlePowerKey=ignore absent-only no galpão de mentira) ══════
RIGF="$WORK/rig-f34"
rm -rf "$RIGF"
mkdir -p "$RIGF/home/dono/.config/labwc" "$RIGF/home/outro/.config/labwc" \
         "$RIGF/home/quebrado/.config/labwc" \
         "$RIGF/sys/usr/local/share/elite/logind" "$RIGF/sys/etc/systemd/logind.conf.d"
# o rc.xml de era: o pipe do clipboard no W-v e NENHUMA tecla de energia
printf '%s\n' \
    '<?xml version="1.0" encoding="UTF-8"?>' \
    '<labwc_config>' \
    '  <keyboard>' \
    '    <keybind key="W-l">' \
    '      <action name="Execute" command="craft-lock" />' \
    '    </keybind>' \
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
# o rc.xml que já fala as DUAS portas: domínio do dono, INTOCÁVEL
printf '%s\n' \
    '<?xml version="1.0" encoding="UTF-8"?>' \
    '<labwc_config><keyboard>' \
    "    <keybind key=\"W-v\"><action name=\"Execute\" command=\"exec elite-select clipboard\" /></keybind>" \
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

# (1) o W-v veste o elite-select clipboard DENTRO do sh -c do fecho
if grep -qF "command=\"sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec elite-select clipboard'\"" "$RCF" 2>/dev/null; then
    t_ok "rig F34: o W-v migrou para o elite-select clipboard com o fecho universal no sh -c (as ENTIDADES do XML vestidas — o &1 cru do shell nunca entra no atributo)"
else
    t_fail "rig F34: o W-v veste o elite-select clipboard" "$(grep -n 'W-v' -A1 "$RCF" | head -3)"
fi
grep -q -- 'craft-pick -T Clipboard' "$RCF" 2>/dev/null \
    && t_fail "rig F34: o pipe de era do clipboard MORREU no rc.xml migrado" "$(grep -n 'craft-pick' "$RCF")" \
    || t_ok "rig F34: o pipe de era do clipboard MORREU no rc.xml migrado"
# (2) a tecla de energia nasce DEPOIS do fecho do W-l (dentro de <keyboard>)
_nk_antes="$(grep -c '<keybind ' "$RIGF/rc-de-era.txt")"
_nk_depois="$(grep -c '<keybind ' "$RCF")"
_nf_depois="$(grep -c '</keybind>' "$RCF")"
_linha_wl="$(grep -n 'command="craft-lock"' "$RCF" | cut -d: -f1)"
_linha_pow="$(grep -n 'key="XF86PowerOff"' "$RCF" | cut -d: -f1)"
_linha_fecho="$(sed -n "$((_linha_wl + 1))p" "$RCF")"
if [ "$_nk_depois" = "$((_nk_antes + 1))" ] && [ "$_nf_depois" = "$_nk_depois" ] \
   && [ -n "$_linha_pow" ] && [ "$_linha_pow" -gt "$_linha_wl" ] \
   && [ "$(printf '%s' "$_linha_fecho" | tr -d ' \t')" = "</keybind>" ] \
   && grep -qF "command=\"sh -c 'elite-daemon overlays &gt;/dev/null 2&gt;&amp;1; exec elite-select power'\"" "$RCF"; then
    t_ok "rig F34: a tecla XF86PowerOff NASCE com o elite-select power (um keybind a mais, fechado, DEPOIS do </keybind> do W-l — dentro do <keyboard>)"
else
    t_fail "rig F34: a tecla de energia no rc.xml migrado" "keybinds $_nk_antes→$_nk_depois · fechos $_nf_depois · W-l:$_linha_wl power:$_linha_pow"
fi
unset _nk_antes _nk_depois _nf_depois _linha_wl _linha_pow _linha_fecho
# (3) o resto do dono sobrevive e o papel parseia no juiz
grep -q 'command="craft-apps"' "$RCF" 2>/dev/null \
    && t_ok "rig F34: o resto do rc.xml do dono segue intocado (o W-a do gaveta)" \
    || t_fail "rig F34: o resto do rc.xml" "a migração tocou o que não era dela"
xml_ok "rig F34: o papel migrado casa no parser" "$RCF"
# (4) o backup ao lado e nenhum tmp órfão
[ -f "$RIGF/home/dono/.config/labwc/rc.xml.bak-elite-f34" ] \
    && cmp -s "$RIGF/home/dono/.config/labwc/rc.xml.bak-elite-f34" "$RIGF/rc-de-era.txt" \
    && t_ok "rig F34: o backup .bak-elite-f34 nasceu ao lado com o papel de era (a gramática de sempre)" \
    || t_fail "rig F34: o backup do rc.xml" "rc.xml.bak-elite-f34 ausente ou diferente do original"
[ -z "$(ls -a "$RIGF/home/dono/.config/labwc"/.elite-f34.* 2>/dev/null | head -1)" ] \
    && t_ok "rig F34: nenhum tmp .elite-f34.* órfão no chão (escrita atômica)" \
    || t_fail "rig F34: tmp órfão" "$(ls -a "$RIGF/home/dono/.config/labwc"/.elite-f34.* 2>/dev/null)"
# (5) o rc.xml do dono que JÁ fala as duas portas é INTOCÁVEL (sem backup)
cmp -s "$RIGF/home/outro/.config/labwc/rc.xml" "$RIGF/rc-outro.txt" \
    && [ ! -e "$RIGF/home/outro/.config/labwc/rc.xml.bak-elite-f34" ] \
    && t_ok "rig F34: o rc.xml que já veste o W-v e o XF86PowerOff é INTOCÁVEL (o grep-gate — sem backup novo)" \
    || t_fail "rig F34: o rc.xml já migrado intocado" "a migração vestiu o papel do dono sem precisa"
# (6) o papel QUEBRADO não veste (o juiz do XML antes do papel — sem
#     juiz nenhum no chão o contrato pula honesto)
if command -v xmllint >/dev/null 2>&1 || [ "$tem_juiz" = 1 ]; then
    cmp -s "$RIGF/home/quebrado/.config/labwc/rc.xml" "$RIGF/rc-quebrado.txt" \
        && t_ok "rig F34: o rc.xml que NÃO parseia segue de pé (o juiz recusa — nada veste por cima)" \
        || t_fail "rig F34: o papel quebrado intocado" "o juiz deixou o papel ruim vestir"
else
    t_skip "rig F34: o rc.xml quebrado intocado" "sem xmllint e sem craft-audit no ambiente — o juiz do papel não existe aqui"
fi
# (7) a segunda passada é NO-OP (idempotência: byte a byte)
cp -p "$RCF" "$RIGF/rc-migrado.txt"
f34_migra
cmp -s "$RCF" "$RIGF/rc-migrado.txt" \
    && t_ok "rig F34: a segunda passada é NO-OP (byte a byte — idempotência de lei)" \
    || t_fail "rig F34: a segunda passada é no-op" "o rc.xml mudou na re-migração"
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
grep -q 'F34: rc.xml do uid juiz MIGRADO' "$RIG/posup.log" 2>/dev/null \
    && t_ok "rig F34: a migração do rc.xml tem voz no papel do post-upgrade" \
    || t_fail "rig F34: a voz da migração" "nenhum 'F34: rc.xml ... MIGRADO' no log"
unset RIGF RCF

# ══════════════════════════════════════════════════════════════════════════
# F35 (1.0-155) — A BASE HÍBRIDA NO rc.xml VIVO: o papel de ERA (as DUAS
# windowRules dos jogos com serverDecoration, o brilho a 10%, o pactl nas
# teclas, o touchpad sem regra, sem as teclas Fn) migra pela porta
# `juiz-f35` da dose de produção; o dono (o W-a, o XF86PowerOff e uma
# windowRule pessoal) sobrevive; o papel final parseia; o backup
# .bak-elite-f35 nasce ao lado; a segunda passada é no-op BYTE a BYTE.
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
   && grep -qF "exec elite-touchpad toggle" "$RC35" \
   && grep -q '<keybind key="XF86WLAN">' "$RC35" \
   && grep -qF "exec elite-daemon radio" "$RC35"; then
    t_ok "rig F35: o brilho 5% e as teclas XF86TouchpadToggle/XF86WLAN nascem no rc.xml do rig"
else
    t_fail "rig F35: as teclas Fn do notebook" "$(grep -n 'XF86MonBrightness\|XF86Touchpad\|XF86WLAN' "$RC35" | head -4)"
fi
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

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase45.txt"
exit 0
