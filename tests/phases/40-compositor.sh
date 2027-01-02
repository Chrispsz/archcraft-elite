#!/usr/bin/env bash
# tests/phases/40-compositor.sh — FASE 4 · INTEGRIDADE DO COMPOSITOR (Fase 2)
# ══════════════════════════════════════════════════════════════════════════
# O labwc REJEITA o menu.xml inteiro quando ele quebra (a era do menu de
# 3 itens: texto órfão fora de tag atravessou 4 eras porque o juízo era
# só "bem-formado") e o rc.xml com bind fantasma é tecla morta na cara do
# dono. Esta fase é o juízo ESTRITO que a casa prometeu no cabeçalho do
# menu.xml (regra 1 do contrato v1.6.3, agora executiva):
#
#   1. XML ESTRITO — menu.xml + rc.xml parseiam (parser real, não olho);
#      menu SEM texto órfão fora de tag (a gramática E146);
#   2. EXECUTE REAL — TODO <action name="Execute" command="X"> resolve o
#      binário principal em packages.add ∪ /usr/local/bin ∪ compilados do
#      molde (∪ aliases de split package ∪ allowlist base) — o debloat
#      nunca mais quebra item em silêncio (o réu craft-drawer da era não
#      volta);
#   3. ÍCONE PROIBIDO — nenhum <item> carrega atributo de ícone (regra 2
#      v2.2 do dono: o menu é TEXTO PURO);
#   4. FÓSSIL BANIDO — nenhum Execute aponta para a era aposentada
#      (craft-drawer/craft-bars/craft-connect/craft-menu/waybar…).
# ══════════════════════════════════════════════════════════════════════════
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 4 · COMPOSITOR — o labwc nunca herda arquivo quebrado ──"

SKEL="elite/airootfs/etc/skel/.config/labwc"
MENU="$SKEL/menu.xml"
RC="$SKEL/rc.xml"
BIN="elite/airootfs/usr/local/bin"
PKGS="elite/packages.add"
BS=".ci/build.sh"

# ── o juízo estrito (o parser é o juiz — E146/E107) ──────────────────────
xml_ok "menu.xml parseia (parser real)" "$MENU"
xml_ok "rc.xml parseia (parser real)" "$RC"
menu_ok "menu.xml SEM texto órfão fora de tag (E146)" "$MENU"

# ── regra 2 v2.2: o menu é TEXTO PURO ────────────────────────────────────
if grep -qE '<item[^>]*icon[^=]*=' "$MENU"; then
    t_fail "menu: nenhum item carrega atributo de ícone (v2.2)" "$(grep -nE '<item[^>]*icon' "$MENU" | head -2)"
else
    t_ok "menu: nenhum item carrega atributo de ícone (v2.2 — texto puro)"
fi

# ── a resolução executiva de TODO Execute (1.0-103 — o heredoc python
#    morre; o JUIZ DE CASA veste a gramática inteira: sh -c, for b in,
#    foot -e, pipes — os wrappers não enganam o juízo) ────────────────
if [ -n "${ELITE_JUDGE:-}" ]; then
    RESOLUCAO="$("$ELITE_JUDGE" exec-resolve "$MENU" "$RC" "$BIN" "$PKGS" "$BS" 2>/dev/null)"
    if grep -q '^EXECUTED=' <<< "$(printf '%s' "$RESOLUCAO" | head -1)"; then
        total="$(printf '%s\n' "$RESOLUCAO" | head -1 | cut -d= -f2)"
        if grep -q '^CLEAN$' <<< "$(printf '%s\n' "$RESOLUCAO" | tail -n +2 | head -1)"; then
            t_ok "integridade de Execute: $total comandos, TODOS resolvem binário real (menu ∪ rc)"
        else
            reus="$(printf '%s\n' "$RESOLUCAO" | tail -n +2 | head -6 | tr '\n' ' · ')"
            # 1.0-104 — o nome ASCII (a lente 0.11 lê "réus" como ${r}éus:
            # SC2154 + o réu cortado no meio da expansão — o nome da casa
            # veste ASCII no código, o sotaque fica na prosa)
            t_fail "integridade de Execute: $total comandos apontam para binário real" "$reus"
        fi
    else
        t_fail "integridade de Execute (o juiz de casa correu)" "falha no resolvedor: $(printf '%s' "$RESOLUCAO" | head -2)"
    fi
else
    t_skip "integridade de Execute (o juiz de casa)" "craft-audit ausente no ambiente (cargo fora — juízo do CI)"
fi

# ── F26 · O CRUZAMENTO ShowMenu × menu-id (a tecla morta do dump-forense:
#    o W-Escape apontava para um elite-sessao que a reescrita F7 nunca
#    definiu — o 'VÁLIDO' de sintaxe nunca viu; o juiz cruzado olha os
#    DOIS arquivos JUNTOS, como o labwc) ──────────────────────────────
if [ -n "${ELITE_JUDGE:-}" ]; then
    CRUZ="$("$ELITE_JUDGE" menu-xcheck "$MENU" "$RC" 2>/dev/null)"
    if grep -q '^SHOWMENUS=' <<< "$(printf '%s' "$CRUZ" | head -1)"; then
        n_show="$(printf '%s\n' "$CRUZ" | head -1 | cut -d= -f2)"
        if grep -q '^CLEAN$' <<< "$(printf '%s\n' "$CRUZ" | tail -n +2 | head -1)"; then
            t_ok "cruzamento ShowMenu × menu-id: $n_show refs, TODAS com <menu id> definido (menu ∪ rc — a tecla morta do F26 nunca nasce)"
        else
            reus_c="$(printf '%s\n' "$CRUZ" | tail -n +2 | head -6 | tr '\n' ' · ')"
            t_fail "cruzamento ShowMenu × menu-id: $n_show refs" "$reus_c"
        fi
    else
        t_fail "cruzamento ShowMenu × menu-id (o juiz de casa correu)" "falha no juiz: $(printf '%s' "$CRUZ" | head -2)"
    fi
else
    t_skip "cruzamento ShowMenu × menu-id (o juiz de casa)" "craft-audit ausente no ambiente (cargo fora — juízo do CI)"
fi

# ── F28 (1.0-148) · O JUÍZO SEMÂNTICO das <action> contra o léxico do
#    labwc 0.20.3 (a prova do journal da 1.0-147: 'Invalid action:
#    MoveToCenter' ×8 — a F27 trocou um fóssil por outro; o juiz novo
#    certifica o MESTRE antes do build: nem Center nem MoveToCenter,
#    centralizar é MoveTo x="center" y="center") ───────────────────
if [ -n "${ELITE_JUDGE:-}" ]; then
    ACOES="$("$ELITE_JUDGE" labwc-actions "$RC" 2>/dev/null)"
    if grep -q '^ACTIONS=' <<< "$(printf '%s' "$ACOES" | head -1)"; then
        if grep -q '^CLEAN$' <<< "$(printf '%s\n' "$ACOES" | tail -n +2 | head -1)"; then
            t_ok "juiz labwc-actions: TODO <action name> veste o léxico do labwc (Center/MoveToCenter banidos — a regra 8× da 1.0-147 nunca regride)"
        else
            reus_a="$(printf '%s\n' "$ACOES" | tail -n +2 | head -6 | tr '\n' ' · ')"
            t_fail "juiz labwc-actions: o rc.xml veste só ações do labwc" "$reus_a"
        fi
    else
        t_fail "juiz labwc-actions (o juiz de casa correu)" "falha no juiz: $(printf '%s' "$ACOES" | head -2)"
    fi
else
    t_skip "juiz labwc-actions (o juiz de casa)" "craft-audit ausente no ambiente (cargo fora — juízo do CI)"
fi
# o cinto de papel (mesmo sem juiz): os fósseis NUNCA voltam ao mestre
file_hasnt "rc.xml F28: MoveToCenter BANIDO (o fóssil da F27 — 'Invalid action' ×8 no journal)" "$RC" '<action name="MoveToCenter"'
file_hasnt "rc.xml F28: Center BANIDO (o fóssil de era — 8 regras inertes desde a F14)" "$RC" '<action name="Center"'
file_has "rc.xml F31: a placement center do COMPOSITOR veste TODO toplevel (o MoveTo de acentos morreu com a F29 — o pwvucontrol do dump-150 nunca mais cola no 0,0)" "$RC" '<policy>center</policy>'

# ── v156 (1.0-156) · A EXECUÇÃO DIRETA É A LEI DO MENU (a forense do
#    dump-v155: os 13 itens vestidos com o wrapper sh -c 'elite-daemon
#    overlays >/dev/null 2>&1; exec …' FALHAVAM em silêncio — só os
#    DIRETOS (craft-apps, craft-shot) funcionavam). O Execute do labwc
#    veste MELHOR o argv PURO (spawn_async_no_shell →
#    g_shell_parse_argv + execvp): cada item é UM comando com os SEUS
#    argumentos, as entidades XML (&quot; nos títulos) viajam no atributo e
#    NENHUM item carrega shell intermediário. O fecho universal da
#    F31/F33 aposentou junto (a gaveta desce SOZINHA no primeiro foco
#    de janela nova — o ouvidor do elite-daemon de sempre, E150).
_menu_execs="$(grep -oE 'command="[^"]*"' "$MENU" | sed 's/^command="//; s/"$//' || true)"
_com_shell=0
while IFS= read -r _cmd; do
    [ -n "$_cmd" ] || continue
    case "$_cmd" in
        "sh -c"*|*' ; '*) _com_shell=$((_com_shell + 1)); echo "  COM SHELL INTERMEDIÁRIO: $_cmd" >&2 ;;
    esac
done <<EOF2
$_menu_execs
EOF2
if [ "$_com_shell" -eq 0 ]; then
    t_ok "menu.xml v156: TODO Execute é DIRETO (UM comando + SEUS argumentos — zero sh -c, zero ponto-e-vírgula; o parser do labwc recebe o argv puro)"
else
    t_fail "menu.xml v156: a execução direta nos Executes" "$_com_shell comando(s) com shell intermediário (a forense do dump-v155 matou o wrapper)"
fi
unset _menu_execs _com_shell _cmd

# ── F31 → v153/F33 — O TIL LITERAL MORRE NO environment(5) (a regra
#    invulnerável: variáveis lidas diretamente pelo labwc recebem
#    caminhos ABSOLUTOS já expandidos — a F31 apostou no buf_expand_tilde
#    do parser; a v153 NÃO DEPENDE de parser nenhum: o skel nasce com a
#    linha BASE absoluta e o LOGIN materializa o caminho de usuário)
file_has "environment v153: a linha BASE absoluta no skel (galpões de sistema — ZERO til literal)" "elite/airootfs/etc/skel/.config/labwc/environment" 'XDG_DATA_DIRS=/usr/local/share:/usr/share:/var/lib/flatpak/exports/share'
file_hasnt "environment v153: o til literal NÃO mora no skel (a regra invulnerável da v153)" "elite/airootfs/etc/skel/.config/labwc/environment" 'XDG_DATA_DIRS=~'
file_has "autostart F31→v153: o cinto da export de usuário propaga no BUS da sessão (dbus-update-activation-environment)" "elite/airootfs/etc/skel/.config/labwc/autostart" 'dbus-update-activation-environment --systemd XDG_DATA_DIRS'

# o contrato da sessão F26: o menu elite-sessao EXISTE no menu.xml (o
# W-Escape tem alvo — a regressão F7 morta para sempre) e o rc aponta
file_has "menu F26: o elite-sessao DEFINIDO (as ações de sessão: Ajuda/Bloquear/Suspender/Encerrar)" "$MENU" 'menu id="elite-sessao"'
file_has "rc F26: W-Escape → ShowMenu elite-sessao (a tecla da sessão com alvo vivo)" "$RC" 'menu="elite-sessao"'
file_has "craft-dock F26: o wrapper casa o COMM (pkill -x — a âncora de path de era nunca casava o spawn pelo nome)" "$BIN/craft-dock" 'pkill -USR1 -x craft-dock-rs'

# ── o fantasma clássico NUNCA volta (a mordaça explícita do réu histórico)
if grep -q 'craft-drawer' "$MENU" "$RC" 2>/dev/null; then
    t_fail "comandos fantasmas: craft-drawer banido do menu/rc" "$(grep -n 'craft-drawer' "$MENU" "$RC" | head -2)"
else
    t_ok "comandos fantasmas: craft-drawer banido do menu/rc (o réu da era)"
fi

# ── o rc.xml fala os verbos da casa (amostra do contrato da interface) ───
for par in 'craft-apps|a gaveta com toggle' 'pwvucontrol|o mixer' \
           'elite-abre-rede|a porta única da rede (E195 T2)' 'blueman-manager|o bluetooth' \
           'craft-lock|o lock' 'craft-shot|a captura' \
           'elite-select|o seletor universal em ação (power · vol · audio-out — v156)'; do
    bin="${par%%|*}"; papel="${par##*|}"
    if grep -q "$bin" "$RC"; then
        t_ok "rc.xml: $papel ($bin) é verbo de primeira classe"
    else
        t_fail "rc.xml: $papel ($bin)" "o bind morreu — tecla fantasma"
    fi
done

# ── F34 → v156 (1.0-156) · O SELETOR UNIVERSAL NA TECLA DE ENERGIA (a
#    execução DIRETA é a lei: a forense do dump-v155 matou o wrapper
#    sh -c 'elite-daemon overlays …' INTEIRO — os 13 itens do menu que o
#    carregavam FALHAVAM em silêncio e a tecla de energia herdava o
#    mesmo defeito; o parser do labwc veste o argv PURO e a gaveta desce
#    sozinha no primeiro foco — o ouvidor E150 do elite-daemon de
#    sempre). v156: O W-v MORREU COM O CLIPHIST (a tecla volta livre)
_linha_pow="$(grep -A1 '<keybind key="XF86PowerOff">' "$RC" | grep 'action name="Execute"' | head -1)"
case "$_linha_pow" in
    *'<action name="Execute" command="elite-select power" />'*)
        t_ok "rc.xml F34→v156: a energia dos notebooks (XF86PowerOff) veste o elite-select power DIRETO (UM argv — zero wrapper, zero shell intermediário)"
        ;;
    *) t_fail "rc.xml F34→v156: a energia dos notebooks (XF86PowerOff)" "a linha veste: $_linha_pow" ;;
esac
unset _linha_pow
# ── v156 (1.0-156) · AS TECLAS Fn DO NOTEBOOK NASCEM DIRETAS (a MESMA
#    forense do dump-v155: o wrapper sh -c da F35 abria NADA em
#    silêncio — o touchpad e o rádio chamam os verbos PUROS da casa)
for _fn in 'XF86TouchpadToggle|elite-touchpad toggle' 'XF86WLAN|elite-daemon radio'; do
    _fn_tecla="${_fn%%|*}"; _fn_verbo="${_fn##*|}"
    _linha_fn="$(grep -A1 "<keybind key=\"$_fn_tecla\">" "$RC" | grep 'action name="Execute"' | head -1)"
    case "$_linha_fn" in
        *"<action name=\"Execute\" command=\"$_fn_verbo\" />"*)
            t_ok "rc.xml F35→v156: a tecla $_fn_tecla veste o '$_fn_verbo' DIRETO (UM argv — zero wrapper)"
            ;;
        *) t_fail "rc.xml F35→v156: a tecla $_fn_tecla" "a linha veste: $_linha_fn" ;;
    esac
done
unset _fn _fn_tecla _fn_verbo _linha_fn
# o wrapper morto NÃO volta a NENHUM Execute do skel (a lei v156 no
# papel do mestre — o alvo é o ATRIBUTO command=, nunca o comentário
# de história que narra a morte; só as cadeias de || legítimas sobrevivem)
_needle_wrap='command="sh -c '"'"'elite-daemon overlays'
if grep -qF "$_needle_wrap" "$RC" 2>/dev/null \
   || grep -qF 'command="sh -c ' "$MENU" 2>/dev/null; then
    t_fail "rc/menu v156: o wrapper elite-daemon overlays MORREU dos Execute do mestre (a forense do dump-v155)" "$(grep -nF "$_needle_wrap" "$RC" "$MENU" | head -3)"
else
    t_ok "menu/rc v156: o wrapper sh -c elite-daemon overlays MORREU dos Execute do mestre inteiro (as cadeias legítimas seguem; o comentário de história narra a morte)"
fi
unset _needle_wrap
if grep -q 'key="W-v"' "$RC"; then
    t_fail "rc.xml v156: o keybind W-v MORREU com o cliphist (a tecla volta livre)" "$(grep -n 'W-v' -A1 "$RC" | head -2)"
else
    t_ok "rc.xml v156: o keybind W-v MORREU com o cliphist (a tecla volta livre — rc.xml, autostart, skel e verbo no mesmo fôlego)"
fi
# o atalho de era (o pipe do cliphist por outro seletor) NÃO volta
file_hasnt "rc.xml F34: o pipe de era do clipboard MORREU no skel (o elite-select é a porta única do W-v)" "$RC" 'cliphist decode'
# e o Super/Alt+F1 seguem na gaveta nativa (a regra #3: o núcleo GTK4 é o essencial)
file_has "rc.xml F34: a tecla W-a segue na gaveta nativa de apps (nada mudou no Super)" "$RC" 'command="craft-apps"'
file_has "rc.xml F34: o Alt+F1 é a segunda tecla da gaveta nativa (a convenção freedesktop do atalho de apps)" "$RC" '<keybind key="A-F1">'

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase40.txt"
exit 0
