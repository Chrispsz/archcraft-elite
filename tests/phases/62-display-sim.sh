#!/usr/bin/env bash
# tests/phases/62-display-sim.sh — FASE 6.2 · A TELA QUE CASA (v160)
# ══════════════════════════════════════════════════════════════════════════
# A SIMULAÇÃO DO DUMP pós-boot v159 (seção 4 — AOC 24G42HE no DP-1): a
# lista viva do wlr-randr entrega 144.003006 (as 6 casas do float do
# EDID) e o conf do dono salvou '@144.000000' — a string MORTA que fazia
# o --mode exato recusar em TODO boot (a tela nascia no preferido de
# 60 Hz) e, pior, no recover a chamada ATÔMICA de '--on' COM '--mode'
# na MESMA linha levava o recuso do modo junto: o output acordava
# DPMS-ligado SEM SINAL depois do unlock/wake. O wlr-randr DE MENTIRA
# reproduz a lista do dump BYTE A BYTE e LOGA cada invocação com
# carimbo de tempo — as TRÊS LEIS da v160 provadas em carne:
#
#   A · O CASAMENTO — o conf '@144.000000' aplicado pelo craft-display
#       veste o primo VIVO '144.003006' (Δ=0.003006 ≤ 0.5); e o
#       NEGATIVO: '@130.000000' (sem primo em ±0.5 — os vizinhos reais
#       120.002998/144.003006 estão a >9 Hz) CAI PARA O PREFERIDO,
#       nunca para o 'mais próximo' por chute;
#   B · A ORDEM — no recover, o '--on' veste ANTES de qualquer
#       '--mode' do output, com o ASSENTO de 300ms do link DP entre
#       eles (provado pelo CARIMBO DE TEMPO do mock: Δ(on→mode) ≥
#       0.25s; e a constante E75 Δ(off→on) ≥ 0.9s);
#   C · O FALLBACK BLINDADO — o mock RECUSA o '--mode' depois de um
#       '--on' bem-sucedido: o código veste o PREFERIDO na sequência, o
#       output TERMINA LIGADO (nunca um '--off' final sem o '--on'
#       atrás) e o papel fala;
#   D · O SAVE EXATO — o Hz que entra no displays.conf é a string
#       EXATA da lista viva (a marca '(preferred, current)' do boot —
#       que o parse de era não via — agora vira conf legítimo).
#
# Os contratos ESTÁTICOS da lei moram aqui junto (a âncora do grep em
# cima do que a simulação executa): a janela ±0.5, o --on antes do
# modo, os 300ms, o save casado e o VEDAMENTO da chamada atômica de era.
# ══════════════════════════════════════════════════════════════════════════
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 6.2 · A TELA QUE CASA — o dump v159 em simulacros ──"

DISP="elite/airootfs/usr/local/bin/craft-display"

# ── os contratos ESTÁTICOS da lei v160 (a âncora do grep) ──────────────────
file_has "display v160: o casador de Hz mora no script (apply E recover vestem o MESMO juiz)" "$DISP" 'casar_modo()'
file_has "display v160: a janela de ±0.5 Hz do casamento (144.003006 casa com o 144.000000 salvo; 130 NÃO vira 120 por chute)" "$DISP" 'if (melhor != "" && dm <= 0.5)'
file_has "display v160: o save casa o Hz com a lista viva (a string EXATA do modo atual — o arredondado/digitado morre antes do disco)" "$DISP" 'casar_save()'
file_has "display v160: a marca current PELA PALAVRA no parse (o '(preferred, current)' do dump deixa de cegar o estado)" "$DISP" 'index($0, "current") > 0'
file_has "display v160: o ASSENTO de 300ms do link DP entre o --on e o --mode no recover" "$DISP" 'sleep 0.3'
file_has "display v160: o ON explícito ANTES do modo (a tela nunca acorda sem sinal)" "$DISP" 'O ON EXPLÍCITO, SOZINHO NA LINHA'
file_has "display v160: o fallback blindado do recover (o preferido veste quando o modo falta/falha)" "$DISP" 'veste_preferido()'
file_has "display v160: a queda nomeada para o preferido no apply (logada — nunca o modo morto em silêncio)" "$DISP" 'NÃO tem primo vivo em ±0.5 Hz'
file_hasnt "display v160: a chamada ATÔMICA de --on com --mode NUNCA VOLTA (o modo recusado não pode mais voidar o --on do wake)" "$DISP" '--on --mode'

# ── o wlr-randr DE MENTIRA: a lista do dump v159 seção 4, BYTE A BYTE ─────
# (o conjunto 1920x1080 é o EXATO do rig — 60 preferido+atual, 200,
# 144.003006, 120, 119.879997, 120.002998, o segundo 60, 59.939999, 50;
# as resoluções menores entraram DE RECORTE, três suficientes para provar
# que o casador respeita a WxH). Cada invocação LOGADA com carimbo de
# tempo — a prova da ORDEM e dos assentos.
build_rig() { # build_rig <dir> <modo-atual> — o rig do dono (AOC no DP-1)
    local d="$1" atual="$2"
    mkdir -p "$d/home/.config/elite" "$d/home/.cache" "$d/run" "$d/stubs"
    printf '%s\n' "$atual" > "$d/current"
    : > "$d/log"
    cat > "$d/stubs/wlr-randr" <<'MSTUB'
#!/bin/sh
# o wlr-randr DE MENTIRA — a lista do dump v159 seção 4 (AOC 24G42HE)
LOG="$ELITE_MOCK_LOG"
ST="$ELITE_MOCK_DIR"
[ -n "${LOG:-}" ] && printf '%s %s\n' "$(date +%s.%N)" "$*" >>"$LOG" 2>/dev/null || true
case "${1:-}" in
    --help)
        printf '%s\n' "usage: wlr-randr [--output X --mode WxH@R --pos X,Y --scale-exact S --on --off --preferred --adaptive-sync on|off]"
        exit 0 ;;
esac
if [ -z "$*" ]; then
    cur="$(cat "$ST/current" 2>/dev/null || echo 1920x1080@60.000000)"
    printf '%s\n' "$cur" | awk '
        BEGIN {
            n = 0
            m[n++] = "1920x1080 60.000000 1"
            m[n++] = "1920x1080 200.000000 0"
            m[n++] = "1920x1080 144.003006 0"
            m[n++] = "1920x1080 120.000000 0"
            m[n++] = "1920x1080 119.879997 0"
            m[n++] = "1920x1080 120.002998 0"
            m[n++] = "1920x1080 60.000000 0"
            m[n++] = "1920x1080 59.939999 0"
            m[n++] = "1920x1080 50.000000 0"
            m[n++] = "1280x1024 75.025002 0"
            m[n++] = "1280x720 60.000000 0"
            m[n++] = "1024x768 60.004002 0"
        }
        {
            cur = $1; visto = 0
            print "DP-1 \"AOC 24G42HE 204Q3XA005892 (DP-1)\""
            print "  Make: AOC"
            print "  Model: 24G42HE"
            print "  Serial: 204Q3XA005892"
            print "  Physical size: 530x300 mm"
            print "  Enabled: yes"
            print "  Modes:"
            for (i = 0; i < n; i++) {
                split(m[i], f, " ")
                s = f[1] "@" f[2]
                ecur = (s == cur && visto == 0); if (ecur) visto = 1
                epref = (f[3] == 1)
                mark = ""
                if (epref && ecur) mark = " (preferred, current)"
                else if (ecur) mark = " (current)"
                else if (epref) mark = " (preferred)"
                printf "    %s px, %s Hz%s\n", f[1], f[2], mark
            }
            print "  Position: 0,0"
            print "  Transform: normal"
            print "  Scale: 1.000000"
            print "  Adaptive Sync: disabled"
        }
    '
    exit 0
fi
out=""; modo=""; prev=""
for a in "$@"; do
    case "$prev" in
        --output) out="$a" ;;
        --mode)   modo="$a" ;;
    esac
    prev="$a"
done
if [ -n "$modo" ]; then
    [ "${ELITE_MOCK_FAIL_MODE:-0}" = 1 ] && { echo "wlr-randr: mode refused" >&2; exit 1; }
    case "$modo" in
        1920x1080@60.000000|1920x1080@200.000000|1920x1080@144.003006|1920x1080@120.000000|1920x1080@119.879997|1920x1080@120.002998|1920x1080@59.939999|1920x1080@50.000000|1280x1024@75.025002|1280x720@60.000000|1024x768@60.004002)
            printf '%s\n' "$modo" > "$ST/current"; exit 0 ;;
        *) echo "wlr-randr: unknown mode $modo" >&2; exit 1 ;;
    esac
fi
case "$*" in
    *--preferred*) printf '1920x1080@60.000000\n' > "$ST/current"; exit 0 ;;
esac
exit 0
MSTUB
    chmod 755 "$d/stubs/wlr-randr"
}

# a corrida: o craft-display de verdade contra o rig de mentira (a seam
# ELITE_RANDR da casa — nenhum caminho de produção muda de mão). O
# FAIL_MODE do chamador (Teste C) atravessa o env -i para o mock
run_disp() { # run_disp <rig> <verbo craft-display>
    local rig="$1"; shift
    env -i PATH="$rig/stubs:/usr/bin:/bin" HOME="$rig/home" \
        XDG_CONFIG_HOME="$rig/home/.config" XDG_CACHE_HOME="$rig/home/.cache" \
        XDG_RUNTIME_DIR="$rig/run" ELITE_RANDR="$rig/stubs/wlr-randr" \
        ELITE_MOCK_LOG="$rig/log" ELITE_MOCK_DIR="$rig" \
        ELITE_MOCK_FAIL_MODE="${ELITE_MOCK_FAIL_MODE:-}" \
        sh "$DISP" "$@" >"$rig/out" 2>&1
}

SIM="$WORK/display-sim"
rm -rf "$SIM"; mkdir -p "$SIM"

_conf_144() { # o conf DO DUMP (a string morta '@144.000000' literal)
    printf 'DP-1|mode:1920x1080@144.000000|pos:0,0|scale:1.000000|transform:normal|adaptive:disabled\n'
}

# ═══ A · O CASAMENTO (o primo vivo veste; o morto nunca chega ao randr) ═══
A1="$SIM/a1-casamento"; build_rig "$A1" '1920x1080@60.000000'
_conf_144 > "$A1/home/.config/elite/displays.conf"
run_disp "$A1" apply
if grep -q -- '--mode 1920x1080@144.003006' "$A1/log"; then
    t_ok "casamento A: o conf '@144.000000' (morto na lista) veste o primo VIVO '144.003006' (Δ=0.003006 ≤ 0.5 — o apply de todo boot nasce certo)"
else
    t_fail "casamento A: o primo vivo 144.003006 veste o apply" "log: $(tr '\n' '|' < "$A1/log")"
fi
if ! grep -q -- '--mode 1920x1080@144.000000' "$A1/log"; then
    t_ok "casamento A: a string MORTA '@144.000000' NUNCA chega ao wlr-randr (o recuso de era morreu)"
else
    t_fail "casamento A: a string morta no wlr-randr" "log: $(tr '\n' '|' < "$A1/log")"
fi
grep -q 'casa com o vivo' "$A1/home/.cache/elite/display.log" 2>/dev/null \
    && t_ok "casamento A: o papel FALA o casamento (o display.log nomeia o vivo vestido)" \
    || t_fail "casamento A: o papel do casamento" "display.log sem a linha do casamento"

# o NEGATIVO: 130.000000 não tem primo em ±0.5 (vizinhos reais a >9 Hz)
A2="$SIM/a2-negativo"; build_rig "$A2" '1920x1080@60.000000'
printf 'DP-1|mode:1920x1080@130.000000|pos:0,0|scale:1.000000|transform:normal|adaptive:disabled\n' \
    > "$A2/home/.config/elite/displays.conf"
run_disp "$A2" apply
if grep -q -- '--preferred' "$A2/log"; then
    t_ok "casamento A-: o '@130.000000' SEM primo em ±0.5 Hz CAI PARA O PREFERIDO do EDID (logado — a tela nunca fica num modo morto)"
else
    t_fail "casamento A-: o fallback para o preferido" "log: $(tr '\n' '|' < "$A2/log")"
fi
if ! grep -q -- '--mode 1920x1080@120.002998' "$A2/log" \
   && ! grep -q -- '--mode 1920x1080@130.000000' "$A2/log"; then
    t_ok "casamento A-: NUNCA o chute do 'mais próximo' (o 120.002998 vizinho NÃO veste por proximidade fora da janela)"
else
    t_fail "casamento A-: o chute do mais próximo" "log: $(tr '\n' '|' < "$A2/log")"
fi
grep -q 'NÃO tem primo vivo em ±0.5 Hz' "$A2/home/.cache/elite/display.log" 2>/dev/null \
    && t_ok "casamento A-: a queda para o preferido é NOMEADA no papel (nunca silenciosa)" \
    || t_fail "casamento A-: o papel da queda" "display.log sem a linha nomeada"

# ═══ B · A ORDEM (o --on antes do --mode, com o assento de 300ms) ═══
B="$SIM/b-ordem"; build_rig "$B" '1920x1080@60.000000'
_conf_144 > "$B/home/.config/elite/displays.conf"
run_disp "$B" recover
_b_on="$(grep -n -- '--output DP-1 --on' "$B/log" | head -1 | cut -d: -f1)"
_b_mode="$(grep -n -- '--output DP-1 --mode' "$B/log" | head -1 | cut -d: -f1)"
_b_off="$(grep -n -- '--output DP-1 --off' "$B/log" | head -1 | cut -d: -f1)"
if [ -n "$_b_on" ] && [ -n "$_b_mode" ] && [ "$_b_on" -lt "$_b_mode" ]; then
    t_ok "ordem B: o --on veste ANTES de qualquer --mode do output (a chamada atômica de era não existe mais no papel do mock)"
else
    t_fail "ordem B: o --on antes do --mode" "on=$_b_on mode=$_b_mode · log: $(tr '\n' '|' < "$B/log")"
fi
if [ -n "$_b_off" ] && [ -n "$_b_on" ] && [ "$_b_off" -lt "$_b_on" ]; then
    t_ok "ordem B: o ciclo começa no --off (a constante E75 do link: off → pausa → on)"
else
    t_fail "ordem B: o --off antes do --on" "off=$_b_off on=$_b_on · log: $(tr '\n' '|' < "$B/log")"
fi
# o CARIMBO DE TEMPO do mock prova os assentos (não só a ordem):
# Δ(on→mode) ≥ 0.25s (o assento de 300ms do link DP) e Δ(off→on) ≥ 0.9s
# (a pausa de 1s da casa) — os limites abaixo da realidade, para o
# runner lento nunca mentir veredito (o delta nasce DENTRO do awk, com
# o carimbo completo do papel: zero viagem de formato no meio)
_b_deltas="$(awk '
    /--output DP-1 --off/  { if (toff  == 0) toff  = $1 }
    /--output DP-1 --on/   { if (ton   == 0) ton   = $1 }
    /--output DP-1 --mode/ { if (tmode == 0) tmode = $1 }
    END { printf "%.3f %.3f", tmode - ton, ton - toff }
' "$B/log")"
_b_assento="$(printf '%s' "$_b_deltas" | awk '{print $1}')"
_b_pausa="$(printf '%s' "$_b_deltas" | awk '{print $2}')"
awk -v d="$_b_assento" 'BEGIN { exit (d >= 0.25) ? 0 : 1 }' \
    && t_ok "ordem B: o ASSENTO de 300ms entre o --on e o --mode provado no CARIMBO (Δ=$_b_assento s ≥ 0.25s — o link DP respira)" \
    || t_fail "ordem B: o assento de 300ms" "Δ(on→mode)=${_b_assento}s < 0.25s"
awk -v d="$_b_pausa" 'BEGIN { exit (d >= 0.9) ? 0 : 1 }' \
    && t_ok "ordem B: a pausa E75 de 1s entre o --off e o --on no carimbo (Δ=$_b_pausa s ≥ 0.9s)" \
    || t_fail "ordem B: a pausa E75 de 1s" "Δ(off→on)=${_b_pausa}s < 0.9s"
grep -q -- '--mode 1920x1080@144.003006' "$B/log" \
    && t_ok "ordem B: o recover veste o MODO CASADO (o 144.003006 vivo — não a string morta do conf)" \
    || t_fail "ordem B: o modo casado no recover" "log: $(tr '\n' '|' < "$B/log")"

# ═══ C · O FALLBACK BLINDADO (o modo que falha NUNCA derruba a tela) ═══
C="$SIM/c-fallback"; build_rig "$C" '1920x1080@60.000000'
_conf_144 > "$C/home/.config/elite/displays.conf"
ELITE_MOCK_FAIL_MODE=1 run_disp "$C" recover; unset ELITE_MOCK_FAIL_MODE
_c_mode="$(grep -n -- '--output DP-1 --mode' "$C/log" | head -1 | cut -d: -f1)"
_c_pref="$(grep -n -- '--output DP-1 --preferred' "$C/log" | head -1 | cut -d: -f1)"
if [ -n "$_c_mode" ] && [ -n "$_c_pref" ] && [ "$_c_pref" -gt "$_c_mode" ]; then
    t_ok "fallback C: o --mode RECUSADO (rc≠0 depois do --on de pé) CAI PARA O PREFERIDO na sequência — a tela não fica no limbo"
else
    t_fail "fallback C: a queda para o preferido depois do modo morto" "mode=$_c_mode pref=$_c_pref · log: $(tr '\n' '|' < "$C/log")"
fi
_c_ultimo_off="$(grep -n -- '--output DP-1 --off' "$C/log" | tail -1 | cut -d: -f1)"
_c_ultimo_on="$(grep -n -- '--output DP-1 --on' "$C/log" | tail -1 | cut -d: -f1)"
if [ -n "$_c_ultimo_off" ] && [ -n "$_c_ultimo_on" ] && [ "$_c_ultimo_off" -lt "$_c_ultimo_on" ]; then
    t_ok "fallback C: o mock NUNCA recebe um --off final sem o --on atrás (a lei: a tela NUNCA acorda sem sinal)"
else
    t_fail "fallback C: o --off órfão" "último off=$_c_ultimo_off último on=$_c_ultimo_on · log: $(tr '\n' '|' < "$C/log")"
fi
[ "$(cat "$C/current" 2>/dev/null)" = "1920x1080@60.000000" ] \
    && t_ok "fallback C: o output TERMINA LIGADO no preferido do EDID (o estado final do mock é tela DE PÉ)" \
    || t_fail "fallback C: o estado final da tela" "current=$(cat "$C/current" 2>/dev/null)"
grep -q 'CAINDO PARA O PREFERIDO' "$C/home/.cache/elite/display.log" 2>/dev/null \
    && t_ok "fallback C: a queda é NOMEADA no papel (o display.log conta o modo recusado E o preferido vestido)" \
    || t_fail "fallback C: o papel da queda" "display.log sem a linha do fallback"

# ═══ D · O SAVE EXATO (o Hz do conf é a string EXATA da lista viva) ═══
D1="$SIM/d1-save"; build_rig "$D1" '1920x1080@144.003006'
run_disp "$D1" save
grep -q 'mode:1920x1080@144.003006' "$D1/home/.config/elite/displays.conf" 2>/dev/null \
    && t_ok "save D: o conf grava a string EXATA da lista viva ('144.003006' — as 6 casas do EDID, nunca o arredondado '144.000000' de era)" \
    || t_fail "save D: o Hz exato no conf" "conf: $(tr '\n' '|' < "$D1/home/.config/elite/displays.conf" 2>/dev/null)"
D2="$SIM/d2-save-boot"; build_rig "$D2" '1920x1080@60.000000'
run_disp "$D2" save
grep -q 'mode:1920x1080@60.000000' "$D2/home/.config/elite/displays.conf" 2>/dev/null \
    && t_ok "save D: a marca '(preferred, current)' do boot é VISTA pelo parse (o conf nasce em vez da recusa cega de era)" \
    || t_fail "save D: o modo preferido+atual no conf" "conf: $(tr '\n' '|' < "$D2/home/.config/elite/displays.conf" 2>/dev/null)"

# ═══ E · O CENSO DO MENU DE PROJEÇÃO (v170.5 — o Enabled sangra da borda) ═══
# A perícia do dump 1.0-170.4 (TRACE do bash -x + cat -A do wlr-randr):
# o `  Enabled: yes` vem com DOIS espaços de recuo e a âncora `^Enabled:`
# do censo do craft-display-switch nunca casava — o CENSO nascia VAZIO e
# o menu gritava "nenhuma tela ligada" com o DP-2 aceso a 144 Hz (13× no
# dia 21, 3× no dia 22). O rig aqui reproduz a saída REAL do dump
# BYTE A BYTE (DP-2 ligado + HDMI-A-1 desligado) e extrai a função censo
# do script de produção — a prova é do código que vai pro pacote.
SWITCH="elite/airootfs/usr/local/bin/craft-display-switch"
E="$SIM/e-censo"; mkdir -p "$E/stubs" "$E/out"
cat > "$E/stubs/wlr-randr" <<'MSTUB'
#!/bin/sh
# a saída REAL do dump (SECAO 06, cat -A): o recuo de DOIS espaços é o
# réu — o DP-2 de pé a 144.003006 e o HDMI-A-1 desligado de vez
cat <<'EOF2'
DP-2 "AOC 24G42HE 204Q3XA005892 (DP-2)"
  Make: AOC
  Model: 24G42HE
  Serial: 204Q3XA005892
  Physical size: 530x300 mm
  Enabled: yes
  Modes:
    1920x1080 px, 60.000000 Hz (preferred)
    1920x1080 px, 200.000000 Hz
    1920x1080 px, 144.003006 Hz (current)
    1920x1080 px, 120.000000 Hz
    1280x1024 px, 75.025002 Hz
    640x480 px, 60.000000 Hz
  Position: 0,0
  Transform: normal
  Scale: 1.000000
  Adaptive Sync: disabled
HDMI-A-1 "AOC 24G42HE 204Q3XA005893 (HDMI-A-1)"
  Make: AOC
  Model: 24G42HE
  Enabled: no
  Modes:
    1920x1080 px, 60.000000 Hz (preferred)
  Position: 0,0
  Transform: normal
  Scale: 1.000000
  Adaptive Sync: disabled
EOF2
exit 0
MSTUB
chmod +x "$E/stubs/wlr-randr"
# a extração da função censo (a MESMA gramática do awk de extração da
# porteira) — o teste roda o código de produção, nunca uma cópia
awk '/^censo\(\) \{/{f=1} f{print} f&&/^\}/{f=0}' "$SWITCH" > "$E/censo.fn"
if [ ! -s "$E/censo.fn" ]; then
    t_fail "censo v170.5: a extração da função censo do craft-display-switch" "awk não recolheu a função"
else
    PATH="$E/stubs:$PATH" bash -c '
        set -u
        RANDR_T=6
        RANDR=wlr-randr
        source /dev/stdin <<< "$(cat '"$E/censo.fn"')"
        censo
    ' > "$E/out/censo.txt" 2>"$E/out/censo.err"
    if grep -q '^DP-2|yes|1920x1080@60.000000|1920x1080@144.003006|0,0|off$' "$E/out/censo.txt"; then
        t_ok "censo v170.5: o DP-2 LIGADO entra no censo (o recuo de DOIS espaços do Enabled: yes é visto — o menu de projeção abre com a tela acesa)"
    else
        t_fail "censo v170.5: o DP-2 aceso não sai do censo" "saída: $(tr '\n' '|' < "$E/out/censo.txt") · err: $(tr '\n' '|' < "$E/out/censo.err")"
    fi
    if grep -q 'HDMI-A-1' "$E/out/censo.txt"; then
        t_fail "censo v170.5: o HDMI-A-1 desligado (Enabled: no) NÃO entra no censo" "a saída morta vazou: $(tr '\n' '|' < "$E/out/censo.txt")"
    else
        t_ok "censo v170.5: o HDMI-A-1 Enabled: no fica FORA (o filtro do de pé segue honesto)"
    fi
    if grep -q '144.003006' "$E/out/censo.txt" && grep -q '60.000000' "$E/out/censo.txt"; then
        t_ok "censo v170.5: preferido e atual do EDID no censo (a linha NOME|ligada|preferido|atual completa)"
    else
        t_fail "censo v170.5: preferido/atual incompletos" "saída: $(tr '\n' '|' < "$E/out/censo.txt")"
    fi
    # v174 — O VRR NO CENSO (a 6ª casa: o toggle único da folha de
    # projeção lê o estado na MESMA leitura do gesto — a UMA leitura
    # v170.2 é a lei)
    if grep -q '^DP-2|[^|]*|[^|]*|[^|]*|[^|]*|off$' "$E/out/censo.txt"; then
        t_ok "censo v174: o Adaptive Sync entra como 6ª casa (off do dump real — o toggle único da folha lê o estado sem segunda leitura)"
    else
        t_fail "censo v174: a 6ª casa do VRR ausente" "saída: $(tr '\n' '|' < "$E/out/censo.txt")"
    fi
fi
file_has "switch v170.5: o Enabled tolera o recuo (a âncora de era morta não volta)" "$SWITCH" '/^[ \t]*Enabled:/'
file_hasnt "switch v170.5: a âncora cega '/^Enabled:/' morreu (o censo de era não volta)" "$SWITCH" '/^Enabled:/'
file_has "switch v170.5: o log honesto do censo vazio (o compositor só é réu com o parser são)" "$SWITCH" 'o censo do wlr-randr não falou saída Enabled: yes'

# ══════════════════════════════════════════════════════════════════════════
# v170.6 — A IMPRESSÃO DO CHÃO DO RECOVER (a evidência do dump
# 1.0-170.4: o DUPLO "recover: DP-2" — 19:29:37 o ciclo do wake ESCURO
# cura o link e 19:31:25 o pós-unlock do craft-lock repete o MESMO
# off→on com o chão IGUAL, 108s depois, sem segundo S3 — o guard de 10s
# era janela de TEMPO, não juízo de ESTADO). A rede nova é a MEMÓRIA:
# o ciclo que correu deixa a IMPRESSÃO do chão (impressao_do_chao
# extraída DO SCRIPT DE PRODUÇÃO) e o gatilho seguinte compara — igual
# dentro da janela = o off→on não repete; diferente = o ciclo cura. O
# juízo de saúde PURA é PROIBIDO no recover (o estado do compositor
# não prova o link físico — a lição do dump v159: o output
# "DPMS-ligado SEM SINAL" — o ciclo do wake NUNCA é pulado).
# ══════════════════════════════════════════════════════════════════════════
awk '/^impressao_do_chao\(\) \{/{f=1} f{print} f&&/^\}/{f=0}' "$DISP" > "$E/impressao.fn"
if [ -s "$E/impressao.fn" ]; then
    # o wlr-randr REAL do dump (as duas saídas, Enabled com recuo, o
    # current marcado — o MESMO papel da fase do censo v170.5)
    cat > "$E/bruto-real.txt" <<'EOF2'
DP-2 "AOC 24G2" (connected)
  Enabled: yes
    1920x1080 px, 144.003006 Hz (current)  preferred
    1920x1080 px, 60.000000 Hz
HDMI-A-1 "TV da sala" (connected)
  Enabled: no
    1920x1080 px, 60.000000 Hz  preferred
EOF2
    bash -c '
        set -u
        source '"$E"'/impressao.fn
        BRUTO="$(cat '"$E"'/bruto-real.txt)"
        IMPRESSAO="$(impressao_do_chao "$BRUTO")"
        printf "%s\n" "$IMPRESSAO"
        # a SEGUNDA leitura do MESMO chão: a impressão bate BYTE A BYTE
        # (o dedupe pula o off→on repetido — o blink do pós-unlock morre)
        printf "bate=%s\n" "$([ "$IMPRESSAO" = "$(impressao_do_chao "$BRUTO")" ] && printf sim || printf nao)"
        # o chão MUDOU (a TV plugou): a impressão DIVERGE — o ciclo cura
        # (aspas duplas dentro do bloco citado — a simples de dentro
        # terminaria a string do bash -c e a linha morria muda)
        MUDOU_BRUTO="$(printf "%s\n" "$BRUTO" | sed "s/Enabled: no/Enabled: yes/")"
        printf "mudou=%s\n" "$([ "$IMPRESSAO" = "$(impressao_do_chao "$MUDOU_BRUTO")" ] && printf igual || printf diverge)"
    ' > "$E/out/impressao.txt" 2>"$E/out/impressao.err"
    if grep -q '^DP-2@yes@1920x1080@144.003006$' "$E/out/impressao.txt" && grep -q '^HDMI-A-1@no@$' "$E/out/impressao.txt"; then
        t_ok "impressão v170.6: o chão real do dump assina nomes@enabled@modo ordenados (DP-2@yes@144.003006 + HDMI-A-1@no@ — a TV desligada entra na assinatura)"
    else
        t_fail "impressão v170.6: a assinatura do chão" "$(tr '\n' '|' < "$E/out/impressao.txt") · err: $(tr '\n' '|' < "$E/out/impressao.err")"
    fi
    if grep -q '^bate=sim$' "$E/out/impressao.txt"; then
        t_ok "impressão v170.6: o MESMO chão assina IGUAL byte a byte (o gatilho seguinte compara e NÃO repete o off→on — o duplo recover DP-2 morre)"
    else
        t_fail "impressão v170.6: a segunda leitura" "$(tr '\n' '|' < "$E/out/impressao.txt")"
    fi
    if grep -q '^mudou=diverge$' "$E/out/impressao.txt"; then
        t_ok "impressão v170.6: o chão que MUDOU (a TV ligada) DIVERGE da assinatura — o ciclo de sempre cura (a rede não vira cega)"
    else
        t_fail "impressão v170.6: a divergência do chão novo" "$(tr '\n' '|' < "$E/out/impressao.txt")"
    fi
    file_has "recover v170.6: o dedupe POR ESTADO com memória (a janela de tempo de era não volta)" "$DISP" 'o chão é o MESMO (a impressão bate — o off→on não repete'
    file_has "recover v170.6: o papel da impressão veste o ciclo (o gatilho seguinte compara)" "$DISP" 'A IMPRESSÃO VESTE O PAPEL'
    file_hasnt "recover v170.6: o juízo de saúde PURA é PROIBIDO (o estado do compositor não prova o link físico — o wake NUNCA é pulado)" "$DISP" 'nada a curar'
else
    t_fail "impressão v170.6: a extração da função do craft-display" "awk não recolheu impressao_do_chao"
fi

# v170.6 — O ESTADO CANÔNICO DA FOLHA (modo_do_censo extraído DO
# craft-display-switch): 1 ligada na primeira linha = pri; a outra ligada
# só = sec; 2 ligadas com posições iguais = espelhar, diferentes = estender
awk '/^modo_do_censo\(\) \{/{f=1} f{print} f&&/^\}/{f=0}' "$SWITCH" > "$E/estadomodo.fn"
if [ -s "$E/estadomodo.fn" ]; then
    bash -c '
        set -u
        source '"$E"'/estadomodo.fn
        printf "%s\n" "$(modo_do_censo "DP-2|yes|1920x1080@144.003006|1920x1080@144.003006|0,0
HDMI-A-1|no|1920x1080@60|1920x1080@60|-")"
        printf "%s\n" "$(modo_do_censo "DP-2|no|1920x1080@144|1920x1080@144|-
HDMI-A-1|yes|1920x1080@60|1920x1080@60|0,0")"
        printf "%s\n" "$(modo_do_censo "DP-2|yes|1920x1080@144|1920x1080@144|0,0
HDMI-A-1|yes|1920x1080@60|1920x1080@60|1920,0")"
        printf "%s\n" "$(modo_do_censo "DP-2|yes|1920x1080@144|1920x1080@144|0,0
HDMI-A-1|yes|1920x1080@60|1920x1080@60|0,0")"
        printf "%s\n" "$(modo_do_censo "DP-2|no|1920x1080@144|1920x1080@144|-")"
    ' > "$E/out/modo.txt" 2>"$E/out/modo.err"
    if [ "$(sed -n '1p' "$E/out/modo.txt")" = "pri" ] && [ "$(sed -n '2p' "$E/out/modo.txt")" = "sec" ]; then
        t_ok "estado canônico v170.6: 1 ligada — a primeira linha do censo é pri, a outra é sec (a ordem do compositor não muda com a troca)"
    else
        t_fail "estado canônico v170.6: o caso de 1 ligada" "$(tr '\n' '|' < "$E/out/modo.txt") · err: $(tr '\n' '|' < "$E/out/modo.err")"
    fi
    if [ "$(sed -n '3p' "$E/out/modo.txt")" = "estender" ] && [ "$(sed -n '4p' "$E/out/modo.txt")" = "espelhar" ] && [ -z "$(sed -n '5p' "$E/out/modo.txt")" ]; then
        t_ok "estado canônico v170.6: 2 ligadas (posições diferentes = estender, iguais = espelhar) e 0 ligadas = vazio honesto"
    else
        t_fail "estado canônico v170.6: os casos de 2/0 ligadas" "$(tr '\n' '|' < "$E/out/modo.txt")"
    fi
    file_has "switch v170.6: o verbo modo no CLI (a releitura e a aplicação da folha em modo estado)" "$SWITCH" 'modo)    shift; do_modo'
    file_has "switch v170.6: a folha veste --aplica/--rele/--termina (o clique de estado aplica e NÃO fecha)" "$SWITCH" '--aplica "$0 modo {valor}" --rele "$0 modo"'
    file_has "switch v170.6: o wdisplays é TERMINAL na folha (abrir app pela lista fecha e entrega o foco)" "$SWITCH" '--termina wdisplays'
else
    t_fail "estado canônico v170.6: a extração do modo_do_censo" "awk não recolheu a função"
fi

# v170.6 — O MODO ESTADO NOS CHAMADORES (as costuras da folha no CLI):
file_has "idle v170.6: o menu veste o molde do modo estado (o degrau aplica por craft-idle e a releitura é o estado)" "elite/airootfs/usr/local/bin/craft-idle" '--aplica "$0 {valor}" --rele "$0 estado"'
file_has "idle v170.6: os verbos do molde no CLI (manter on|off e o alias suspender N — a folha fala a linha do protocolo)" "elite/airootfs/usr/local/bin/craft-idle" 'on|1|sim)      veste_manter 1 ;;'
file_has "select v174: audio-out abre o mixer nativo" "elite/airootfs/usr/local/bin/elite-select" 'exec pwvucontrol'
file_hasnt "select v174: audio-out não implementa popover nem troca de sink própria" "elite/airootfs/usr/local/bin/elite-select" 'aplica-sink'

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase62-display.txt"
[ "$FAIL_COUNT" = 0 ]
