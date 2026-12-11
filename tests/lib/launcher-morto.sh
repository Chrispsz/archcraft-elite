#!/usr/bin/env bash
# ═══════════════════════════════════════════════════════════════════════════
# Archcraft ELITE · tests/lib/launcher-morto.sh — O JUIZ DA REGRA #2 (F34)
# ═══════════════════════════════════════════════════════════════════════════
# A REGRA INVULNERÁVEL #2 da F34 (1.0-154): NENHUMA linha de CÓDIGO de
# pacote (packages.add), script (elite/, scripts/, .ci/), keybind, arquivo
# do /etc/skel, migração ou teste referencia o launcher aposentado. O que
# a regra PERMITE — e só isso:
#   · o COMENTÁRIO (a linha que começa em # · // · * · /*): a história é
#     narrada, nunca apagada (docs/ é história por inteiro e fica fora);
#   · o CAMINHO DE FAXINA `.config/fuzzel`: a dose LIMPA a pasta de era do
#     $HOME do dono — a faxina é a única menção viva e é de limpeza.
# O JUÍZ é este arquivo — o único lugar do sistema que nomeia o morto para
# cobrar a ausência (ninguém mais precisa da palavra para prová-la).
#
# uso: bash tests/lib/launcher-morto.sh [repo]   rc 0 = limpo · rc 1 = réu
# ═══════════════════════════════════════════════════════════════════════════
set -uo pipefail

REPO="${1:-.}"
MORTO='fuzzel'   # o juiz é o único lugar que nomeia o morto para cobrar a ausência (auto-excluído do lote abaixo)
FAXINA='\.config/'"$MORTO"
reu=""

# a lista de arquivos do sistema (o escopo da regra — docs/ e os galpões
# de evidência ficam fora: a narrativa histórica é permitida lá)
mapfile -t ARQVOS < <(rg -l -i "$MORTO" \
    -g '!docs/**' -g '!upload/**' -g '!download/**' -g '!skills/**' \
    -g '!*.md' -g '!tests/lib/launcher-morto.sh' \
    "$REPO/elite" "$REPO/scripts" "$REPO/tests" "$REPO/.ci" \
    "$REPO/crates" "$REPO/grub-theme" 2>/dev/null || true)

for arq in "${ARQVOS[@]}"; do
    # o RUST: a parte ANTES do // de cada linha é o código
    if [[ "$arq" == *.rs ]]; then
        out="$(awk -v F="${arq#"$REPO"/}" -v m="$MORTO" '
            {
                i = index($0, "//")
                p = (i ? substr($0, 1, i - 1) : $0)
                if (tolower(p) ~ m) print F ":" NR ": " $0
            }' "$arq")"
    # o RESTO (shell, configs, XML, TOML, CSS, desktop, os testes): a linha
    # cujo início NÃO é comentatório — e a faxina da dose é a limpeza viva
    else
        out="$(awk -v F="${arq#"$REPO"/}" -v m="$MORTO" -v f="$FAXINA" '
            {
                l = $0
                sub(/^[ \t]+/, "", l)
                if (l ~ /^#/ || l ~ /^\/\// || l ~ /^[*]/ || l ~ /^\/\*/) next
                if (tolower($0) ~ f) next
                if (tolower($0) ~ m) print F ":" NR ": " $0
            }' "$arq")"
    fi
    [ -z "$out" ] || reu="$reu$out"$'\n'
done

if [ -n "$reu" ]; then
    printf 'o launcher aposentado mora em linha de CÓDIGO (a regra #2 da F34 — comentário é história, código é réu):\n%s' "$reu"
    exit 1
fi
exit 0
