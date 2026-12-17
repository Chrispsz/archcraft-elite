#!/usr/bin/env bash
# tests/phases/63-thunar-sim.sh — FASE 6.3 · A EXTRAÇÃO SEGURA (v160 → v163)
# ══════════════════════════════════════════════════════════════════════════
# A SIMULAÇÃO DO .ZIP HOSTIL (a evidência do rig: o archive criado FORA
# da casa carrega os bits DE QUEM empacotou — o xarchiver preserva os
# bits ao extrair e o Thunar desenha o ícone X vermelho no diretório
# 0600 com arquivos 0000 dentro; o dono acha que veio corrompido, era
# permissão). O tap REAL de mentira (o mesmo SEAM do ELITE_SYSROOT do
# posup — o wrapper da casa desloca o chão do /usr/lib) reproduz o
# cenário hostil BYTE A BYTE e o WRAPPER DE VERDADE corre por cima:
#
#   A · A CURA — o destino 0600 com arquivos 0000 dentro sai da
#       chamada LEGÍVEL (u+rwX no diretório → travessia, u+rw nos
#       arquivos → leitura e escrita; SÓ soma — group/other intactos);
#   B · O RC É DO TAP — o fake devolve 7 e o wrapper devolve 7 (a
#       normalização nunca inventa veredito);
#   C · A PORTA HONESTA — o tap real AUSENTE é rc=1 com a voz no
#       stderr (nunca a extração fantasma);
#   D · O SILÊNCIO DO SÃO — destino já legível não gera linha de cura
#       no papel (o log nomeia o HOSTIL, não a rotina);
#   E · O COMPRIMIR DETERMINÍSTICO — o craft-compress novo com o
#       xarchiver de mentira: o nome nasce da primeira seleção
#       (.pdf vira .zip), a colisão veste o sufixo -2 e o motor
#       recebe --add com a seleção INTEIRA (zero zenity — a lei E72);
#   F · O JUIZ-v160 — o reconcile dos QUATRO verbos no uca.xml vivo +
#       a ceifa das sombras .desktop de era, pela porta juiz-v160 do
#       posup no rig de mentira (backup único, idempotência na 2ª
#       passada, a ação do DONO intocada);
#   G · v163 — O 2-ARGS DIRETO NO $PWD (a mão da bancada: o motor
#       direto que RECUSA veste a QUEDA da gramática do Thunar com o
#       destino = o DIRETÓRIO CORRENTE — o no-op mentiroso de era
#       morre provado; a cura alcança SÓ o que a extração NASCEU);
#   G2 · v163 — O 3-ARGS DO MOTOR DIRETO (o xarchiver SÍNCRONO veste
#       de primeira no destino declarado — o background (&) do tap
#       REAL de era morre provado; o papel fica calado na via direta).
# ══════════════════════════════════════════════════════════════════════════
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 6.3 · A EXTRAÇÃO SEGURA — o .zip hostil em simulacros ──"

TAP="elite/airootfs/usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap"
CC="elite/airootfs/usr/local/bin/craft-compress"
POSUP="$REPO/elite/airootfs/usr/local/bin/elite-post-upgrade"

[ -f "$TAP" ] || { t_fail "tap v160: o wrapper existe na árvore" "ausente: $TAP"; printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase63-thunar.txt"; exit 0; }
[ -f "$CC" ]  || { t_fail "compress v160: o bin existe na árvore" "ausente: $CC"; printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase63-thunar.txt"; exit 0; }

SIM="$WORK/thunar-sim"
rm -rf "$SIM"; mkdir -p "$SIM"

# ── o tap REAL de mentira: extrai o cenário do rig ──────────────────────
# (o thunar-archive-plugin chama o tap com o comando + o destino + o
# archive — o wrapper é agnóstico: normaliza TODO argumento que é
# diretório/arquivo DEPOIS da chamada; sao=0 planta o .zip HOSTIL do
# rig dump — o destino nasce 0600 e os arquivos de dentro 0000 — e
# sao=1 extrai SÃO: 755/644, o cotidiano do dono)
build_tap_rig() { # build_tap_rig <dir> <rc-do-fake> [sao=0]
    local d="$1" rc="$2" sao="${3:-0}"
    mkdir -p "$d/usr/lib/xfce4/thunar-archive-plugin" "$d/home"
    if [ "$sao" = 1 ]; then
        cat >"$d/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap" <<MSTUB
#!/bin/sh
# o tap REAL de mentira — a extração SÃ do dia a dia (755/644)
_dest="\$2"
[ -n "\$_dest" ] || _dest="\$1"
mkdir -p "\$_dest/foto-2024" 2>/dev/null || true
printf 'conteudo do zip de casa\n' >"\$_dest/LEIA-ME.txt"
printf 'os negativos da viagem\n' >"\$_dest/foto-2024/img-001.raw"
chmod 755 "\$_dest" "\$_dest/foto-2024"
chmod 644 "\$_dest/LEIA-ME.txt" "\$_dest/foto-2024/img-001.raw"
exit $rc
MSTUB
    else
        cat >"$d/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap" <<MSTUB
#!/bin/sh
# o tap REAL de mentira — a extração HOSTIL do .zip de fora (rig dump):
# os filhos primeiro, o cadeado no pai POR ÚLTIMO (o xarchiver real
# fecha a árvore de baixo pra cima — o cenário do ícone X)
_dest="\$2"
[ -n "\$_dest" ] || _dest="\$1"
mkdir -p "\$_dest/foto-2024" 2>/dev/null || true
printf 'conteudo do zip de fora\n' >"\$_dest/LEIA-ME.txt"
printf 'os negativos da viagem\n' >"\$_dest/foto-2024/img-001.raw"
chmod 0000 "\$_dest/LEIA-ME.txt" "\$_dest/foto-2024/img-001.raw"
chmod 0000 "\$_dest/foto-2024"
chmod 0600 "\$_dest"
exit $rc
MSTUB
    fi
    chmod 755 "$d/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap"
    # o archive da seleção (um arquivo são do dono — 644 rw)
    printf 'PK-fake\n' >"$d/pacote-do-fora.zip"
    chmod 644 "$d/pacote-do-fora.zip"
}

# a corrida do WRAPPER DE VERDADE (o seam desloca o tap real; o HOME
# falso guarda o papel da família sem sujar o do runner)
run_tap() { # run_tap <dir>
    local d="$1"
    ELITE_SYSROOT="$d" HOME="$d/home" \
        sh "$REPO/$TAP" -x "$d/destino" "$d/pacote-do-fora.zip"
}

# ═══ A · A CURA DO ÍCONE X (o 0600/0000 de fora morre na porta) ═══
A="$SIM/a-cura"; build_tap_rig "$A" 0
run_tap "$A"
rc=$?
if [ "$rc" = 0 ]; then
    t_ok "tap A: o wrapper devolveu rc=0 (o rc do tap REAL — a extração deu boa)"
else
    t_fail "tap A: o rc do wrapper" "esperado 0, veio $rc"
fi
_mode_dest="$(stat -c %a "$A/destino" 2>/dev/null || echo '?')"
_mode_leia="$(stat -c %a "$A/destino/LEIA-ME.txt" 2>/dev/null || echo '?')"
_mode_dir="$(stat -c %a "$A/destino/foto-2024" 2>/dev/null || echo '?')"
_mode_raw="$(stat -c %a "$A/destino/foto-2024/img-001.raw" 2>/dev/null || echo '?')"
if [ "$_mode_dest" = 700 ] || [ "$_mode_dest" = 600 ]; then
    t_ok "tap A: o destino 0600 virou u+rwX ($_mode_dest — o dono LÊ e ATRAVESSA o que ele mesmo extraiu)"
else
    t_fail "tap A: o destino legível" "modo esperado 700 (0600+u+rwX), veio $_mode_dest"
fi
if [ "$_mode_leia" = 600 ] && [ "$_mode_raw" = 600 ]; then
    t_ok "tap A: os arquivos 0000 de dentro viraram u+rw ($_mode_leia — o X vermelho do Thunar morre: é leitura, não conteúdo)"
else
    t_fail "tap A: os arquivos de dentro legíveis" "LEIA-ME=$_mode_leia raw=$_mode_raw (esperado 600)"
fi
if [ "$_mode_dir" = 700 ]; then
    t_ok "tap A: o diretório INTERNO da extração também acordou ($_mode_dir — o find destrava cada pasta ANTES de descer nela)"
else
    t_fail "tap A: o diretório interno" "esperado 700, veio $_mode_dir"
fi
_mode_zip="$(stat -c %a "$A/pacote-do-fora.zip" 2>/dev/null || echo '?')"
if [ "$_mode_zip" = 644 ]; then
    t_ok "tap A: o archive da seleção intocado ($_mode_zip — o wrapper só SOMA nos destinos, nunca reescreve o que já está são)"
else
    t_fail "tap A: o archive são" "esperado 644, veio $_mode_zip"
fi
grep -q 'CEGA normalizada' "$A/home/.cache/elite/compress.log" 2>/dev/null \
    && t_ok "tap A: o papel da família nomeia a cura (compress.log — o mesmo papel do craft-extract/craft-compress)" \
    || t_fail "tap A: o papel da cura" "sem a linha 'CEGA normalizada' em $(readlink -f "$A/home/.cache/elite/compress.log" 2>/dev/null || echo '?')"

# ═══ B · O RC É DO TAP (a normalização nunca inventa veredito) ═══
B="$SIM/b-rc"; build_tap_rig "$B" 7
run_tap "$B"
rc=$?
if [ "$rc" = 7 ]; then
    t_ok "tap B: o rc do tap REAL passa INTEIRO pelo wrapper (fake devolveu 7, wrapper devolveu 7 — a cura não maquia o veredito)"
else
    t_fail "tap B: o rc preservado" "esperado 7, veio $rc"
fi
_mode_leia="$(stat -c %a "$B/destino/LEIA-ME.txt" 2>/dev/null || echo '?')"
[ "$_mode_leia" = 600 ] \
    && t_ok "tap B: a normalização veste MESMO com o tap falhando (o dono não herda o 0000 de um archive quebrado)" \
    || t_fail "tap B: a cura na falha" "LEIA-ME=$_mode_leia (esperado 600)"

# ═══ C · A PORTA HONESTA (o tap real ausente) ═══
C="$SIM/c-porta"; mkdir -p "$C/usr/lib/xfce4/thunar-archive-plugin" "$C/home"
_err="$(ELITE_SYSROOT="$C" HOME="$C/home" sh "$REPO/$TAP" -x "$C/destino" "$C/x.zip" 2>&1)"
rc=$?
if [ "$rc" = 1 ] && printf '%s' "$_err" | grep -q 'não existe'; then
    t_ok "tap C: o tap REAL ausente é rc=1 COM voz no stderr (nada de extração fantasma em silêncio)"
else
    t_fail "tap C: a porta honesta" "rc=$rc stderr='$_err'"
fi

# ═══ D · O SILÊNCIO DO SÃO (a extração sã não grita cura) ═══
D="$SIM/d-sao"; build_tap_rig "$D" 0 1
run_tap "$D"
rc=$?
grep -q 'CEGA normalizada' "$D/home/.cache/elite/compress.log" 2>/dev/null \
    && t_fail "tap D: o silêncio do são" "a extração sã gerou linha de cura no papel (o log nomeia o HOSTIL, não a rotina)" \
    || t_ok "tap D: destino já legível = papel calado (a linha de cura é para o hostil; o 2º extract sãos é silêncio)"
[ "$rc" = 0 ] \
    && t_ok "tap D: o rc segue o do tap (0 — a soma u+rwX no são é no-op barato e idempotente)" \
    || t_fail "tap D: o rc do são" "esperado 0, veio $rc"
# e o segundo passe no MESMO destino hostil curado: silêncio + idempotência
run_tap "$A"
rc=$?
[ "$rc" = 0 ] && [ "$(stat -c %a "$A/destino/LEIA-ME.txt" 2>/dev/null)" = 600 ] \
    && t_ok "tap D: a 2ª extração no mesmo alvo é idempotente (600 segue 600 — a soma não tira bit nenhum)" \
    || t_fail "tap D: a idempotência" "rc=$rc modo=$(stat -c %a "$A/destino/LEIA-ME.txt" 2>/dev/null)"

# ═══ G · v163 — O 2-ARGS DIRETO NO $PWD (a mão da bancada: `extract-here <arquivo>`) ═══
# o dump-profundo-v162 §6 provou o réu: o tap REAL de 2 args é um
# NO-OP silencioso com rc=0 (a gramática dele é <destino> <arquivo> —
# com o arquivo sozinho NADA nascia no chão da bancada) e o rc 0
# calado GAVA a queda de sempre. HOJE o wrapper é o DONO da forma
# curta: o xarchiver DIRETO e SÍNCRONO no $PWD primeiro (o "aqui" é o
# DIRETÓRIO CORRENTE — o cd da bancada vem antes) e, quando o motor
# não veste, a GRAMÁTICA DO THUNAR no tap REAL veste de queda com o
# destino = o $PWD; a cura alcança SÓ as entradas NOVAS (a foto do
# antes é a régua — o chão do dono NUNCA é varrido por inteiro).
# v164-b — OS MOTORES DE MENTIRA QUE RECUSAM LIMPOS (a lição do Canal
# testing a03cf44: o bsdtar REAL do container de CI "extrai" o
# pseudo-archive de texto do palco pelo leitor mtree do libarchive —
# nasce LIXO no destino, a foto do antes vê o lixo e a QUEDA do TAP
# REAL morria PULADA com o rc=5 do motor de era; o palco planta os
# TRÊS motores recusando LIMPOS para a cadeia ser DETERMINÍSTICA em
# qualquer chão — o contrato do G é o CAMINHO da queda, não o
# comportamento do libarchive com texto)
plantar_motores_refusando() { # plantar_motores_refusando <dir-bin>
    mkdir -p "$1"
    for _pmr_motor in bsdtar 7z unzip; do
        cat >"$1/$_pmr_motor" <<PMRSTUB
#!/bin/sh
# o $_pmr_motor de mentira — RECUSA limpo (zero lixo no destino)
exit 1
PMRSTUB
        chmod 755 "$1/$_pmr_motor"
    done
    unset _pmr_motor
}

G="$SIM/g-here-2args"
mkdir -p "$G/usr/lib/xfce4/thunar-archive-plugin" "$G/home" "$G/bin" "$G/chao-da-bancada"
# os TRÊS motores da casa recusam LIMPOS (o palco determinístico — a
# queda do G é o CAMINHO até o tap REAL, não o libarchive com texto)
plantar_motores_refusando "$G/bin"
# o motor de mentira que RECUSA (rc=5): o xarchiver direto não veste e
# a queda da gramática do Thunar salva a extração — o no-op mentiroso
# de era (rc=0 calado com o chão limpo) morre provado NESTE palco
cat >"$G/bin/xarchiver" <<'XG'
#!/bin/sh
# o xarchiver de mentira — recusa de bancada (o motor direto não veste)
exit 5
XG
chmod 755 "$G/bin/xarchiver"
cat >"$G/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap" <<'GSTUB'
#!/bin/sh
# o tap REAL de mentira — SÓ a gramática do Thunar (3 args): o 2-args
# de era recusava com rc=9 (a prova da bancada v161)
if [ "$#" -eq 3 ] && [ "$1" = extract-here ] && [ -d "$2" ]; then
    mkdir -p "$2/pasta_travada" 2>/dev/null || true
    printf 'teste\n' >"$2/pasta_travada/arquivo.txt"
    chmod 000 "$2/pasta_travada/arquivo.txt"
    chmod 600 "$2/pasta_travada"
    exit 0
fi
echo "tap real: forma curta recusada" >&2
exit 9
GSTUB
chmod 755 "$G/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap"
printf 'PK-fake\n' >"$G/chao-da-bancada/teste0600.zip"
chmod 644 "$G/chao-da-bancada/teste0600.zip"
# o vizinho HOSTIL de era no MESMO chão (a régua da foto: a cura
# alcança SÓ o que a extração NASCEU — o 000 de era segue 000)
printf 'vizinho hostil de era\n' >"$G/chao-da-bancada/vizinho-hostil.txt"
chmod 000 "$G/chao-da-bancada/vizinho-hostil.txt"
# a mão da bancada: o cd vem ANTES (o "aqui" da forma curta é o
# DIRETÓRIO CORRENTE — a régua v163)
( cd "$G/chao-da-bancada" \
    && env PATH="$G/bin:$PATH" ELITE_SYSROOT="$G" HOME="$G/home" \
        sh "$REPO/$TAP" extract-here "teste0600.zip" )
rc=$?
if [ "$rc" = 0 ]; then
    t_ok "tap G: o 2-args direto EXTRAIU de verdade (o motor recusou e a queda da gramática do Thunar vestiu no $PWD — o no-op mentiroso de era virou extração)"
else
    t_fail "tap G: o 2-args direto" "esperado 0 (a queda veste), veio $rc"
fi
_mode_pasta="$(stat -c %a "$G/chao-da-bancada/pasta_travada" 2>/dev/null || echo '?')"
_mode_arq="$(stat -c %a "$G/chao-da-bancada/pasta_travada/arquivo.txt" 2>/dev/null || echo '?')"
if [ "$_mode_pasta" = 700 ] && [ "$_mode_arq" = 600 ]; then
    t_ok "tap G: o NASCIDO no DIRETÓRIO CORRENTE foi curado (600/000 → 700/600 — a régua da foto alcança SÓ o que a extração vestiu)"
else
    t_fail "tap G: a cura do que nasceu no \$PWD" "pasta=$_mode_pasta arquivo=$_mode_arq (esperado 700/600)"
fi
if grep -q 'GRAMÁTICA DO THUNAR' "$G/home/.cache/elite/compress.log" 2>/dev/null; then
    t_ok "tap G: o papel narra a queda da forma curta (o motor direto não vestiu — a gramática de 3 args extraiu de verdade)"
else
    t_fail "tap G: o papel da queda" "sem a linha 'GRAMÁTICA DO THUNAR' no compress.log"
fi
_mode_zip="$(stat -c %a "$G/chao-da-bancada/teste0600.zip" 2>/dev/null || echo '?')"
_mode_viz="$(stat -c %a "$G/chao-da-bancada/vizinho-hostil.txt" 2>/dev/null || echo '?')"
# o stat -c %a do 000 é "0" (sem o padding de era) — as DUAS caras casam
_mode_viz_ok=0
case "$_mode_viz" in 0|000) _mode_viz_ok=1 ;; esac
if [ "$_mode_zip" = 644 ] && [ "$_mode_viz_ok" = 1 ]; then
    t_ok "tap G: o archive são e o VIZINHO hostil de era INTOCADOS (644/000 — a cura soma SÓ no que nasceu, nunca varre o chão do dono)"
else
    t_fail "tap G: o chão do dono" "zip=$_mode_zip vizinho=$_mode_viz (esperado 644/000)"
fi
unset G _mode_pasta _mode_arq _mode_zip _mode_viz _mode_viz_ok

# ═══ G2 · v163 — O 3-ARGS DO MOTOR DIRETO (`extract-here <destino> <arquivo>`) ═══
# o outro réu do dump-profundo-v162 §6: o tap REAL de 3 args lança o
# xarchiver em BACKGROUND (&) — o stat da bancada corria ANTES da
# extração terminar e o arquivo interno "não existia" (a corrida
# colhia a árvore pela metade). HOJE o wrapper é o DONO da forma do
# plugin: o xarchiver DIRETO e SÍNCRONO no destino declarado (subshell
# cd'ado — ZERO background, zero corrida) e o tap REAL veste SÓ de
# queda; o destino declarado segue a régua de argumento de sempre (a
# árvore inteira dele).
G2="$SIM/g2-here-3args"
mkdir -p "$G2/usr/lib/xfce4/thunar-archive-plugin" "$G2/home" "$G2/bin" "$G2/destino-thunar"
# os TRÊS motores recusam LIMPOS (o xarchiver de era veste DEPOIS deles
# — o palco determinístico de qualquer chão)
plantar_motores_refusando "$G2/bin"
# o motor de mentira que VESTE de primeira: SÍNCRONO no cwd (o tap
# veste o subshell cd'ado no destino declarado — o background de era
# morre provado pelo chão completo no primeiro stat)
cat >"$G2/bin/xarchiver" <<'XG2'
#!/bin/sh
# o xarchiver de mentira — o motor direto e SÍNCRONO da casa (extrai
# no cwd na hora: o arquivo de DENTRO existe no primeiro stat)
if [ "$1" = "--extract-here" ] && [ -f "$2" ]; then
    mkdir -p pasta_travada 2>/dev/null || true
    printf 'teste\n' >pasta_travada/arquivo.txt
    chmod 000 pasta_travada/arquivo.txt
    chmod 600 pasta_travada
    exit 0
fi
exit 9
XG2
chmod 755 "$G2/bin/xarchiver"
# o tap REAL de mentira que NUNCA pode rodar (a gramática nativa é a
# QUEDA — se ela vestisse com o motor vivo, o grito nomeia o réu)
cat >"$G2/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap" <<'G2STUB'
#!/bin/sh
echo "tap real: NÃO ERA PRA MIM (o motor direto veste primeiro)" >&2
exit 9
G2STUB
chmod 755 "$G2/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap"
printf 'PK-fake\n' >"$G2/pacote.zip"
chmod 644 "$G2/pacote.zip"
env PATH="$G2/bin:$PATH" ELITE_SYSROOT="$G2" HOME="$G2/home" \
    sh "$REPO/$TAP" extract-here "$G2/destino-thunar" "$G2/pacote.zip"
rc=$?
[ "$rc" = 0 ] \
    && t_ok "tap G2: o 3-args veste pelo MOTOR DIRETO e SÍNCRONO (o background (&) do tap REAL de era morre — o chão existe no primeiro stat)" \
    || t_fail "tap G2: o 3-args do motor direto" "esperado 0, veio $rc"
_mode_pasta="$(stat -c %a "$G2/destino-thunar/pasta_travada" 2>/dev/null || echo '?')"
_mode_arq="$(stat -c %a "$G2/destino-thunar/pasta_travada/arquivo.txt" 2>/dev/null || echo '?')"
if [ "$_mode_pasta" = 700 ] && [ "$_mode_arq" = 600 ]; then
    t_ok "tap G2: o destino declarado curado pela régua de argumento (600/000 → 700/600 — o ícone X morre na porta)"
else
    t_fail "tap G2: a cura do destino declarado" "pasta=$_mode_pasta arquivo=$_mode_arq (esperado 700/600)"
fi
if grep -q 'TAP REAL' "$G2/home/.cache/elite/compress.log" 2>/dev/null; then
    t_fail "tap G2: o papel calado na via direta (a queda só narra quando VESTE — o motor direto é silêncio)" "achada a linha do TAP REAL no compress.log"
else
    t_ok "tap G2: a via direta é silêncio no papel (o motor vestiu de primeira — a linha da queda é só de quem precisou dela)"
fi
_mode_zip="$(stat -c %a "$G2/pacote.zip" 2>/dev/null || echo '?')"
[ "$_mode_zip" = 644 ] \
    && t_ok "tap G2: o archive da seleção intocado (644 — a cura soma nos destinos, nunca no que está são)" \
    || t_fail "tap G2: o archive são" "esperado 644, veio $_mode_zip"
# a SEGUNDA CARA do G2 — A QUEDA da forma do plugin: o motor RECUSA
# (rc=5) e a gramática NATIVA do tap REAL veste de queda — o rc do
# CAMINHO QUE VESTIU é 0 (o rc morto do motor NUNCA herda a vitória
# alheia — a lição do `|| _rc=$?` de era que devolvia 127 com o chão
# cheio)
G2B="$SIM/g2b-here-3args-queda"
mkdir -p "$G2B/usr/lib/xfce4/thunar-archive-plugin" "$G2B/home" "$G2B/bin" "$G2B/destino-thunar"
# os TRÊS motores recusam LIMPOS idem (a queda da gramática NATIVA é o
# contrato — o lixo do leitor mtree do libarchive não pode pular ela)
plantar_motores_refusando "$G2B/bin"
cat >"$G2B/bin/xarchiver" <<'XG2B'
#!/bin/sh
# o xarchiver de mentira — recusa de bancada (o motor direto não veste)
exit 5
XG2B
chmod 755 "$G2B/bin/xarchiver"
cat >"$G2B/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap" <<'G2BSTUB'
#!/bin/sh
# o tap REAL de mentira — a gramática NATIVA do plugin (3 args) que
# veste a queda com o destino declarado
if [ "$#" -eq 3 ] && [ "$1" = extract-here ] && [ -d "$2" ]; then
    mkdir -p "$2/pasta_travada" 2>/dev/null || true
    printf 'teste\n' >"$2/pasta_travada/arquivo.txt"
    chmod 000 "$2/pasta_travada/arquivo.txt"
    chmod 600 "$2/pasta_travada"
    exit 0
fi
exit 9
G2BSTUB
chmod 755 "$G2B/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap"
printf 'PK-fake\n' >"$G2B/pacote.zip"
chmod 644 "$G2B/pacote.zip"
env PATH="$G2B/bin:$PATH" ELITE_SYSROOT="$G2B" HOME="$G2B/home" \
    sh "$REPO/$TAP" extract-here "$G2B/destino-thunar" "$G2B/pacote.zip"
rc=$?
[ "$rc" = 0 ] \
    && t_ok "tap G2: a queda da gramática NATIVA veste quando o motor recusa (o rc do caminho que VESTIU é 0 — o 5 do motor não herda a vitória alheia)" \
    || t_fail "tap G2: a queda do 3-args" "esperado 0, veio $rc"
_mode_pasta2="$(stat -c %a "$G2B/destino-thunar/pasta_travada" 2>/dev/null || echo '?')"
_mode_arq2="$(stat -c %a "$G2B/destino-thunar/pasta_travada/arquivo.txt" 2>/dev/null || echo '?')"
if [ "$_mode_pasta2" = 700 ] && [ "$_mode_arq2" = 600 ]; then
    t_ok "tap G2: o destino da queda curado idem (600/000 → 700/600 — a régua de argumento não conhece a via que vestiu)"
else
    t_fail "tap G2: a cura do destino da queda" "pasta=$_mode_pasta2 arquivo=$_mode_arq2 (esperado 700/600)"
fi
if grep -q 'vestiu pelo TAP REAL' "$G2B/home/.cache/elite/compress.log" 2>/dev/null; then
    t_ok "tap G2: o papel narra a queda da forma do plugin (a gramática nativa extraiu de verdade)"
else
    t_fail "tap G2: o papel da queda nativa" "sem a linha 'vestiu pelo TAP REAL' no compress.log"
fi
unset G2 G2B _mode_pasta _mode_arq _mode_zip _mode_pasta2 _mode_arq2

# ═══ G3 · v164 — O 2-ARGS PELO BSDTAR PRIMÁRIO (a evidência do §5 do dump-v163:
# o teste da bancada seguiu com o diretório 700 e o arquivo de DENTRO
# INEXISTENTE — o xarchiver de motor de era não vestia no rig e as
# quedas de v163 dependiam dele; o bsdtar --no-same-permissions -xf é
# o primário AGORA: o modo hostil de quem empacotou NÃO VIAJA e o
# chão nasce pelos olhos do umask, com a cura u+rwX de cinto) ═══
G3="$SIM/g3-bsdtar-2args"
mkdir -p "$G3/usr/lib/xfce4/thunar-archive-plugin" "$G3/home" "$G3/bin" "$G3/chao-da-bancada"
# o bsdtar de mentira que GRAVA o argv (a prova da gramática
# --no-same-permissions + -xf + -C) e extrai a árvore HOSTIL (o
# motor de verdade nasce pelos olhos do umask — o de mentira planta o
# hostil para provar que a CURA veste por CIMA, o cinto de sempre)
cat >"$G3/bin/bsdtar" <<'XG3'
#!/bin/sh
printf '%s\n' "$0 $*" >>"$(dirname "$0")/../bsdtar.log"
# extrai no destino declarado pelo -C (a gramática da casa)
_D="."
while [ "$#" -gt 0 ]; do
    if [ "$1" = "-C" ]; then shift; _D="$1"; fi
    shift
done
mkdir -p "$_D/pasta_travada" 2>/dev/null || true
printf 'teste\n' >"$_D/pasta_travada/arquivo.txt"
chmod 000 "$_D/pasta_travada/arquivo.txt"
chmod 600 "$_D/pasta_travada"
exit 0
XG3
chmod 755 "$G3/bin/bsdtar"
# o xarchiver de mentira que RECUSA e GRAVA (a prova de que o motor de
# era NEM ACORDA: o bsdtar primário veste primeiro)
cat >"$G3/bin/xarchiver" <<'XG3X'
#!/bin/sh
printf '%s\n' "$0 $*" >>"$(dirname "$0")/../xarchiver.log"
exit 5
XG3X
chmod 755 "$G3/bin/xarchiver"
cat >"$G3/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap" <<'G3STUB'
#!/bin/sh
echo "tap real: NAO ERA PRA MIM (o bsdtar primario veste primeiro)" >&2
exit 9
G3STUB
chmod 755 "$G3/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap"
printf 'PK-fake\n' >"$G3/chao-da-bancada/teste0600.zip"
chmod 644 "$G3/chao-da-bancada/teste0600.zip"
( cd "$G3/chao-da-bancada" \
    && env PATH="$G3/bin:$PATH" ELITE_SYSROOT="$G3" HOME="$G3/home" \
        sh "$REPO/$TAP" extract-here "teste0600.zip" )
rc=$?
[ "$rc" = 0 ] \
    && t_ok "tap G3: o 2-args veste pelo BSDTAR PRIMÁRIO (o xarchiver de era nem acorda — o motor do pacman extrai sem GUI nenhuma)" \
    || t_fail "tap G3: o 2-args pelo bsdtar" "esperado 0, veio $rc"
# a GRAMÁTICA do primário: --no-same-permissions + -xf + -C $PWD (a
# forma curta veste o destino DIRETÓRIO CORRENTE)
if grep -q -- '--no-same-permissions' "$G3/bsdtar.log" 2>/dev/null \
   && grep -q -- ' -xf ' "$G3/bsdtar.log" 2>/dev/null \
   && grep -qF -- "-C $G3/chao-da-bancada" "$G3/bsdtar.log" 2>/dev/null; then
    t_ok "tap G3: a gramática do bsdtar primário casa (--no-same-permissions -xf -C <diretório corrente> — o modo hostil NÃO viaja)"
else
    t_fail "tap G3: a gramática do primário" "$(head -2 "$G3/bsdtar.log" 2>/dev/null)"
fi
# o MOTOR DE ERA nem acordou (o log do xarchiver fica VAZIO — primário de verdade)
[ ! -s "$G3/xarchiver.log" ] \
    && t_ok "tap G3: o xarchiver de era NEM ACORDOU (o log dele fica vazio — o bsdtar é o primário de verdade)" \
    || t_fail "tap G3: o motor de era acordou" "$(head -2 "$G3/xarchiver.log" 2>/dev/null)"
# o NASCIDO foi curado (o motor de mentira planta o hostil 600/000 e a
# cura u+rwX do wrapper veste por CIMA — o cinto de sempre)
_mode_pasta="$(stat -c %a "$G3/chao-da-bancada/pasta_travada" 2>/dev/null || echo '?')"
_mode_arq="$(stat -c %a "$G3/chao-da-bancada/pasta_travada/arquivo.txt" 2>/dev/null || echo '?')"
if [ "$_mode_pasta" = 700 ] && [ "$_mode_arq" = 600 ]; then
    t_ok "tap G3: o que nasceu é LEGÍVEL (600/000 → 700/600 — a cura u+rwX é o cinto por cima do motor)"
else
    t_fail "tap G3: a cura do que nasceu" "pasta=$_mode_pasta arquivo=$_mode_arq (esperado 700/600)"
fi
unset G3 _mode_pasta _mode_arq rc

# ═══ G4 · v164 — O 3-ARGS PELO BSDTAR PRIMÁRIO NO DESTINO DECLARADO ═══
G4="$SIM/g4-bsdtar-3args"
mkdir -p "$G4/usr/lib/xfce4/thunar-archive-plugin" "$G4/home" "$G4/bin" "$G4/destino-thunar"
cat >"$G4/bin/bsdtar" <<'XG4'
#!/bin/sh
printf '%s\n' "$0 $*" >>"$(dirname "$0")/../bsdtar.log"
_D="."
while [ "$#" -gt 0 ]; do
    if [ "$1" = "-C" ]; then shift; _D="$1"; fi
    shift
done
mkdir -p "$_D/pasta_travada" 2>/dev/null || true
printf 'teste\n' >"$_D/pasta_travada/arquivo.txt"
chmod 000 "$_D/pasta_travada/arquivo.txt"
chmod 600 "$_D/pasta_travada"
exit 0
XG4
chmod 755 "$G4/bin/bsdtar"
cat >"$G4/bin/xarchiver" <<'XG4X'
#!/bin/sh
printf '%s\n' "$0 $*" >>"$(dirname "$0")/../xarchiver.log"
exit 5
XG4X
chmod 755 "$G4/bin/xarchiver"
cat >"$G4/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap" <<'G4STUB'
#!/bin/sh
echo "tap real: NAO ERA PRA MIM (o bsdtar primario veste primeiro)" >&2
exit 9
G4STUB
chmod 755 "$G4/usr/lib/xfce4/thunar-archive-plugin/xarchiver.tap"
printf 'PK-fake\n' >"$G4/pacote.zip"
chmod 644 "$G4/pacote.zip"
env PATH="$G4/bin:$PATH" ELITE_SYSROOT="$G4" HOME="$G4/home" \
    sh "$REPO/$TAP" extract-here "$G4/destino-thunar" "$G4/pacote.zip"
rc=$?
[ "$rc" = 0 ] \
    && t_ok "tap G4: o 3-args veste pelo BSDTAR PRIMÁRIO no destino declarado (zero subshell, zero GUI)" \
    || t_fail "tap G4: o 3-args pelo bsdtar" "esperado 0, veio $rc"
if grep -qF -- "-C $G4/destino-thunar" "$G4/bsdtar.log" 2>/dev/null \
   && grep -q -- '--no-same-permissions' "$G4/bsdtar.log" 2>/dev/null; then
    t_ok "tap G4: o -C casa o DESTINO DECLARADO (a gramática do plugin vira a do bsdtar)"
else
    t_fail "tap G4: a gramática do destino" "$(head -2 "$G4/bsdtar.log" 2>/dev/null)"
fi
[ ! -s "$G4/xarchiver.log" ] \
    && t_ok "tap G4: o motor de era NEM ACORDOU idem (o log vazio é a prova da ordem)" \
    || t_fail "tap G4: o motor de era acordou" "$(head -2 "$G4/xarchiver.log" 2>/dev/null)"
_mode_pasta="$(stat -c %a "$G4/destino-thunar/pasta_travada" 2>/dev/null || echo '?')"
_mode_arq="$(stat -c %a "$G4/destino-thunar/pasta_travada/arquivo.txt" 2>/dev/null || echo '?')"
if [ "$_mode_pasta" = 700 ] && [ "$_mode_arq" = 600 ]; then
    t_ok "tap G4: o destino declarado curado (600/000 → 700/600 — o ícone X morre na porta do bsdtar)"
else
    t_fail "tap G4: a cura do destino" "pasta=$_mode_pasta arquivo=$_mode_arq (esperado 700/600)"
fi
unset G4 _mode_pasta _mode_arq rc

# ═══ E · O COMPRIMIR DETERMINÍSTICO (a ressurreição sem zenity) ═══
E="$SIM/e-compress"; mkdir -p "$E/bin" "$E/home" "$E/pasta"
for _xe in xarchiver notify-send; do
    cat >"$E/bin/$_xe" <<'XSTUB'
#!/bin/sh
printf '%s\n' "$0 $*" >>"$(dirname "$0")/../xarchiver.log"
exit 0
XSTUB
    chmod 755 "$E/bin/$_xe"
done
unset _xe
printf 'o relatorio do projeto\n' >"$E/pasta/relatorio.pdf"
mkdir -p "$E/pasta/Fotos 2024"
printf 'uma foto\n' >"$E/pasta/Fotos 2024/img-001.png"
# a corrida: seleção de UM arquivo (o nome nasce dele)
env PATH="$E/bin:/usr/bin:/bin" HOME="$E/home" \
    bash "$REPO/$CC" "$E/pasta/relatorio.pdf"
if grep -q -- '--add .*relatorio\.zip' "$E/xarchiver.log" 2>/dev/null; then
    t_ok "compress E: o nome nasce da seleção (relatorio.pdf → relatorio.zip — a ÚLTIMA extensão cede, sem diálogo nenhum)"
else
    t_fail "compress E: o nome determinístico" "log: $(tr '\n' '|' < "$E/xarchiver.log" 2>/dev/null)"
fi
if grep -q -- '--add .*relatorio\.zip .*relatorio\.pdf' "$E/xarchiver.log" 2>/dev/null; then
    t_ok "compress E: o motor recebe --add com o archive E a seleção inteira (a janela de progresso é do xarchiver)"
else
    t_fail "compress E: a linha do motor" "log: $(tr '\n' '|' < "$E/xarchiver.log" 2>/dev/null)"
fi
grep -q 'OK: compressão concluída' "$E/home/.cache/elite/compress.log" 2>/dev/null \
    && t_ok "compress E: o papel da família (compress.log — o mesmo nome da era E35)" \
    || t_fail "compress E: o papel" "sem o OK no compress.log"
# a colisão: o alvo já existe → o sufixo -2 veste (nunca sobrescreve)
printf 'zip de era\n' >"$E/pasta/relatorio.zip"
env PATH="$E/bin:/usr/bin:/bin" HOME="$E/home" \
    bash "$REPO/$CC" "$E/pasta/relatorio.pdf"
if grep -q -- '--add .*relatorio-2\.zip' "$E/xarchiver.log" 2>/dev/null; then
    t_ok "compress E: a colisão veste o sufixo -2 (o relatorio.zip de era segue INTACTO — a cabeça baixa do craft-extract)"
else
    t_fail "compress E: o sufixo da colisão" "log: $(tr '\n' '|' < "$E/xarchiver.log" 2>/dev/null)"
fi
# a pasta: nome INTEIRO + espaço na seleção
env PATH="$E/bin:/usr/bin:/bin" HOME="$E/home" \
    bash "$REPO/$CC" "$E/pasta/Fotos 2024" "$E/pasta/relatorio.pdf"
if grep -q -- '--add .*Fotos 2024\.zip' "$E/xarchiver.log" 2>/dev/null; then
    t_ok "compress E: a pasta veste o nome INTEIRO (\"Fotos 2024.zip\" — o espaço não assusta o shell do bin)"
else
    t_fail "compress E: o nome da pasta" "log: $(tr '\n' '|' < "$E/xarchiver.log" 2>/dev/null)"
fi

# ═══ F · O JUIZ-v160 (o reconcile do uca.xml + a ceifa das sombras) ═══
F="$SIM/f-juiz"
RIGF="$F/rig"
rm -rf "$RIGF"; mkdir -p "$RIGF/home/dono/.config/Thunar" \
    "$RIGF/home/dono/.local/share/applications" \
    "$RIGF/sysroot/usr/local/share/applications"
SANDBOX=""
if [ "$(id -u)" = 0 ]; then
    SANDBOX="root"
elif unshare -rm true 2>/dev/null; then
    SANDBOX="userns"
fi
# o papel de ERA do dono: os dois verbos de sempre + UMA ação pessoal
# (o reconcilador tem de somar os DOIS novos sem tocar em NADA disso)
cat >"$RIGF/home/dono/.config/Thunar/uca.xml" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<actions>
  <action>
    <icon>utilities-terminal</icon>
    <name>Abrir terminal aqui</name>
    <submenu></submenu>
    <unique-id>elite-open-terminal-1</unique-id>
    <command>foot --working-directory %f</command>
    <description>Abre o terminal (foot) na pasta atual ou na pasta clicada</description>
    <patterns>*</patterns>
    <directories/>
  </action>
  <action>
    <icon>package-x-generic</icon>
    <name>Extrair aqui</name>
    <submenu></submenu>
    <unique-id>elite-craft-extract-1</unique-id>
    <command>/usr/local/bin/craft-extract %F</command>
    <description>Extrair o arquivo compactado nesta pasta</description>
    <patterns>*.zip;*.7z</patterns>
    <audio-files/>
    <image-files/>
    <other-files/>
    <text-files/>
    <video-files/>
  </action>
  <action>
    <icon>folder</icon>
    <name>Abrir no meu editor</name>
    <submenu></submenu>
    <unique-id>dono-acao-pessoal-9</unique-id>
    <command>gnome-text-editor %f</command>
    <description>A ação PESSOAL do dono — intocável por construção</description>
    <patterns>*</patterns>
    <directories/>
  </action>
</actions>
EOF
# as sombras de era + os atalhos pessoais (os INTOCÁVEIS da perícia)
printf '[Desktop Entry]\nType=Application\nName=GParted de era\n' >"$RIGF/home/dono/.local/share/applications/gparted.desktop"
printf '[Desktop Entry]\nType=Application\nName=qV4L2 SEM override na casa\n' >"$RIGF/home/dono/.local/share/applications/qvidcap.desktop"
printf '[Desktop Entry]\nType=Application\nName=VSCodium do dono\n' >"$RIGF/home/dono/.local/share/applications/vscodium.desktop"
# o override VIVO da casa no /usr/local de mentira (o seam do posup)
printf '[Desktop Entry]\nType=Application\nName=GParted\n' >"$RIGF/sysroot/usr/local/share/applications/gparted.desktop"

if [ -n "$SANDBOX" ] && [ -f "$POSUP" ]; then
    # o juiz de casa no PATH do rig (o mesmo degrau da fase 45: sem juiz
    # a migração corre do mesmo jeito — a gramática do xmllint/craft-audit
    # do posup veste o que existe)
    JUIZF="$F/juiz-bin"
    mkdir -p "$JUIZF"
    [ -n "${ELITE_JUDGE:-}" ] && [ -x "$ELITE_JUDGE" ] && cp "$ELITE_JUDGE" "$JUIZF/craft-audit" 2>/dev/null || true
    _corre() { # a corrida do juiz-v160 no rig de mentira
        if [ "$SANDBOX" = "root" ]; then
            env PATH="$JUIZF:/usr/bin:/bin" \
                ELITE_JUIZ_HOME="$RIGF/home" \
                ELITE_JUIZ_LOCK="$F/posup.lock" \
                ELITE_JUIZ_LOG="$F/posup.log" \
                ELITE_SYSROOT="$RIGF/sysroot" \
                bash "$POSUP" juiz-v160 >/dev/null 2>&1
        else
            unshare -rm --propagation private \
                env PATH="$JUIZF:/usr/bin:/bin" \
                    ELITE_JUIZ_HOME="$RIGF/home" \
                    ELITE_JUIZ_LOCK="$F/posup.lock" \
                    ELITE_JUIZ_LOG="$F/posup.log" \
                    ELITE_SYSROOT="$RIGF/sysroot" \
                    bash "$POSUP" juiz-v160 >/dev/null 2>&1
        fi
    }
    _corre
    _ucaf="$RIGF/home/dono/.config/Thunar/uca.xml"
    _falta=""
    for _id in elite-open-terminal-1 elite-craft-extract-1 elite-craft-compress-2 elite-corrigir-permissoes-1; do
        grep -q "$_id" "$_ucaf" 2>/dev/null || _falta="$_falta $_id"
    done
    if [ -z "$_falta" ]; then
        t_ok "juiz F: o uca.xml de ERA ganhou os QUATRO verbos da casa (os dois novos nasceram ANTES do </actions>)"
    else
        t_fail "juiz F: o reconcile dos quatro verbos" "faltam:$_falta"
    fi
    grep -q 'dono-acao-pessoal-9' "$_ucaf" 2>/dev/null \
        && grep -q 'A ação PESSOAL do dono' "$_ucaf" 2>/dev/null \
        && t_ok "juiz F: a ação PESSOAL do dono INTACTA (o reconciliador soma pelo unique-id, nunca reescreve o papel alheio)" \
        || t_fail "juiz F: a ação do dono" "o bloco pessoal sumiu ou mudou"
    grep -q 'craft-compress %F' "$_ucaf" 2>/dev/null \
        && grep -q 'chmod -R u+rwX %F' "$_ucaf" 2>/dev/null \
        && t_ok "juiz F: os COMANDOS dos verbos novos vestem (craft-compress %F · chmod -R u+rwX %F)" \
        || t_fail "juiz F: os comandos dos verbos" "comando ausente no papel reconciliado"
    [ -f "$RIGF/home/dono/.config/Thunar/uca.xml.bak-elite-v160" ] \
        && t_ok "juiz F: o backup único ao lado (uca.xml.bak-elite-v160 — a escola 2g de sempre)" \
        || t_fail "juiz F: o backup" "bak-elite-v160 ausente"
    [ ! -e "$RIGF/home/dono/.local/share/applications/gparted.desktop" ] \
        && t_ok "juiz F: a SOMBRA gparted.desktop ceifada (o override vivo do /usr/local vence a precedência XDG)" \
        || t_fail "juiz F: a sombra gparted" "a cópia de era segue no ~/.local"
    [ -e "$RIGF/home/dono/.local/share/applications/qvidcap.desktop" ] \
        && t_ok "juiz F: o qvidcap SEM override na casa fica (a lista das SETE é o guarda — sem o par no /usr/local, nada cai)" \
        || t_fail "juiz F: o qvidcap sem par" "ceifou o que não devia"
    [ -e "$RIGF/home/dono/.local/share/applications/vscodium.desktop" ] \
        && t_ok "juiz F: o atalho PESSOAL vscodium intocado (fora da lista = intocável por construção)" \
        || t_fail "juiz F: o atalho pessoal" "o vscodium do dono sumiu"
    # a idempotência: a 2ª passada é byte-idêntica + zero tmp órfão
    _sha1="$(sha256sum "$_ucaf" 2>/dev/null | awk '{print $1}')"
    _corre
    _sha2="$(sha256sum "$_ucaf" 2>/dev/null | awk '{print $1}')"
    if [ "$_sha1" = "$_sha2" ]; then
        t_ok "juiz F: a 2ª passada é byte-idêntica (idempotente pelo unique-id — o que já veste não é tocado)"
    else
        t_fail "juiz F: a idempotência" "sha mudou entre as passadas"
    fi
    _tmps="$(find "$RIGF/home/dono/.config/Thunar" -name '.elite-v160.*' 2>/dev/null | head -1)"
    [ -z "$_tmps" ] \
        && t_ok "juiz F: nenhum tmp órfão no chão (a escrita atômica limpou a casa)" \
        || t_fail "juiz F: o tmp órfão" "achado: $_tmps"
    unset _ucaf _falta _id _sha1 _sha2 _tmps
else
    t_skip "juiz F: o reconcile do uca.xml + a ceifa das sombras em carne" "sem raiz e sem userns no ambiente — o container da CI veste o juízo"
fi

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase63-thunar.txt"
[ "$FAIL_COUNT" = 0 ]
