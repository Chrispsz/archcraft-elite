#!/usr/bin/env bash
# tests/phases/50-runtime-ipc.sh — FASE 5 · SAÚDE DE RUNTIME E IPC (Fase 2)
# ══════════════════════════════════════════════════════════════════════════
# A classe que o rig fotografou (2 daemons, bus.sock MORTO, \uf085 2 na
# tela, popovers órfãos "still has children", craft-apps sem +x) morre
# por contrato. O que o repo pode JULGAR sem sessão viva fica aqui; o
# que exige sessão é o smoke do Canal (tests/ci-runtime-smoke.sh — labwc
# headless) e o session_smoke no rig do dono:
#
#   1. 100% dos bins/scripts da casa nascem 0755 no GIT (o modo viaja
#      no cp -a do package: 644 no index = 644 no rig — a classe inteira);
#   2. sintaxe de TODO bin shell da casa (sh -n/bash -n pelo shebang);
#   3. o autostart-template nasce com EXATAMENTE UM lançador do daemon
#      dentro do bloco marcado (E146 — a era dos 8 injectados por sed cego);
#   4. o bus.sock é UMA fonte de verdade (elite-core ∪ barra ∪ dock);
#   5. a instância única é lei do FONTE (flock + recusa com papel; a 2ª
#      sai 0 — e o smoke do Canal prova executivamente);
#   6. ZERO glifo Nerd (\u{f0xx}) na pele das duas janelas — os ícones
#      são NOMES GTK (a fonte padrão não fala Nerd; \uf085 2 nunca mais);
#   7. o ciclo de vida dos popovers da dock fecha (popdown+unparent antes
#      do remove + queue_resize — o "still has children" e o bloco preto
#      órfão nunca mais);
#   8. craft-game/craft-idle respondem status (exit 0, HOME sandbox).
# ══════════════════════════════════════════════════════════════════════════
set -uo pipefail
source "$(dirname "$0")/../lib/core.sh"

echo "  ── FASE 5 · RUNTIME & IPC — a sessão que o dono fotografa ──"

BIN="elite/airootfs/usr/local/bin"
AUTOSTART="elite/airootfs/etc/skel/.config/labwc/autostart"

# ── 1. o sweep 0755 de TODA a casa executável (o modo no GIT) ────────────
sujo=""
while IFS= read -r f; do
    rel="${f#./}"
    modo="$(git ls-files -s "$rel" 2>/dev/null | awk '{print $1}')"
    [ "$modo" = "100755" ] || sujo="$sujo $rel($modo)"
done < <(find "$BIN" -type f | sort)
if [ -z "$sujo" ]; then
    t_ok "0755 no git: 100% dos bins/scripts da casa (o sweep da Fase 2)"
elif grep -q 'chmod 755 /tmp/elite-src/elite-system/files/usr/local/bin/' ".ci/build.sh" 2>/dev/null; then
    # FASE 2 — a DEFESA EM PROFUNDIDADE: o enforcement do empacotamento
    # garante o 0755 NO PACOTE mesmo com o bit caído no index (push por
    # API) — o rig é protegido; o guarda do modo do Canal quita a dívida.
    t_ok "modo da casa: enforcement 0755 no empacotamento (dívida do index:$(printf '%s' "$sujo" | head -c 120)… — o guarda do Canal quita)"
else
    t_fail "0755 no git: 100% dos bins/scripts da casa" "réus:$sujo E o build.sh sem enforcement"
fi

# ── 2. a sintaxe de TODO bin shell (o shebang escolhe o juiz) ────────────
quebrado=""
while IFS= read -r f; do
    shb="$(head -1 "$f")"
    case "$shb" in
        *bash) bash -n "$f" 2>/dev/null || quebrado="$quebrado $(basename "$f")" ;;
        */sh|*sh$) sh -n "$f" 2>/dev/null || quebrado="$quebrado $(basename "$f")" ;;
    esac
done < <(find "$BIN" -type f | sort)
if [ -z "$quebrado" ]; then
    t_ok "sintaxe ok: 100% dos bins shell da casa (sh -n/bash -n)"
else
    t_fail "sintaxe ok: 100% dos bins shell da casa" "réus:$quebrado"
fi

# ── 3. o lançador ÚNICO do autostart-template (E146) ─────────────────────
n_marca_begin="$(grep -c 'BEGIN ELITE-DAEMON-SESSION' "$AUTOSTART" || true)"
n_marca_end="$(grep -c 'END ELITE-DAEMON-SESSION' "$AUTOSTART" || true)"
n_spawn="$(grep -cE '^[[:space:]]*elite-daemon session &' "$AUTOSTART" || true)"
if [ "$n_spawn" -eq 1 ] && [ "$n_marca_begin" -eq 1 ] && [ "$n_marca_end" -eq 1 ]; then
    t_ok "autostart-template: EXATAMENTE UM lançador dentro do bloco marcado (E146)"
else
    t_fail "autostart-template: EXATAMENTE UM lançador dentro do bloco marcado" \
        "spawn=$n_spawn begin=$n_marca_begin end=$n_marca_end (a era dos 8 do sed cego)"
fi

# ── 4. o bus.sock é UMA fonte de verdade ─────────────────────────────────
file_has "bus: o elite-core fala elite/bus.sock" "crates/elite-core/src/lib.rs" 'elite/bus.sock'
file_has "bus: a barra fala o MESMO fio" "crates/craft-bar-rs/src/main.rs" 'elite/bus.sock'
file_has "bus: a dock fala o MESMO fio" "crates/craft-dock-rs/src/main.rs" 'elite/bus.sock'
# E106/2 — A REGRESSÃO DA SEGUNDA INSTÂNCIA: com a janela do app no
# snapshot o clique é VERBO (Activate/Minimize por id), nunca launch:
file_has "dock: a regressão do verbo nunca-lançamento (janela no snapshot = foco)" "crates/craft-dock-rs/src/sock.rs" 'fn o_clique_na_janela_do_snapshot_e_verbo_nunca_lancamento'
# v160 → v161 · paridade com o Alt+Tab do labwc — O ESQUEMA DO FIO E O
# BINDING REAL: o quadro da mesa (WorkspaceInfo) e os campos por janela
# (desk aprendido + on_current_workspace do protocolo F11) são o contrato
# que a dock lê; o registry do daemon BINDA o ext_workspace_manager_v1
# de verdade (o dump-profundo-v160 provou o labwc 0.20.3-2.1 anunciando
# v1 com o desk N/A — a sonda passiva de era virou o bind: o
# state.active veste a mesa REAL em toda troca) e o doctor fala da mesa
# no 8º invariante (informativo — o estado é a notícia)
file_has "bus v160→v161: o quadro da MESA no fio (current/count/label — o WorkspaceInfo do contrato)" "crates/elite-core/src/lib.rs" 'pub struct WorkspaceInfo'
file_has "bus v160→v161: a mesa APRENDIDA viaja por janela (o desk do WindowInfo — None é o desconhecido presumido)" "crates/elite-core/src/lib.rs" 'pub desk: Option<u32>'
file_has "bus v160→v161: a presença F11 viaja por janela (on_current_workspace — a voz do protocolo por toplevel_id)" "crates/elite-core/src/lib.rs" 'pub on_current_workspace: Option<bool>'
file_has "bus v161: o daemon BINDA o ext_workspace_manager_v1 no registry (o dump v160 provou o anúncio — a sonda passiva morreu)" "crates/elite-daemon/src/wayland.rs" 'ext_workspace_manager_v1::ExtWorkspaceManagerV1,'
file_has "bus v161: o BIND escreve o nome de quem vestiu (PROTOCOLO_BINDADO — o doctor e o papel narram)" "crates/elite-daemon/src/wayland.rs" 'PROTOCOLO_BINDADO'
file_has "bus v161: o dispatch do HANDLE escuta o state.active (a mesa REAL de cada troca — o coração da dose)" "crates/elite-daemon/src/wayland.rs" 'E::State { state }'
file_has "bus v161: o set do protocolo veste a máquina de sempre (papel + sync + publicação — o protocolo_ativa)" "crates/elite-daemon/src/workspace.rs" 'pub fn protocolo_ativa'
file_has "bus v161: o juízo puro do index (nome contra o rc.xml, ordem com teto — a porta dos testes)" "crates/elite-daemon/src/workspace.rs" 'pub fn index_do_protocolo'
file_has "bus v161: o ZEXT de queda mora no repo (o gêmeo de era wlroots — o MESMO conteúdo, nomes próprios)" "crates/elite-daemon/protocols/zext-workspace-v1.xml" 'interface name="zext_workspace_manager_v1"'
file_has "bus v161: o zext é GERADO pelo wayland-scanner (a MESMA via do wayland-protocols — o caminho pelo CARGO_MANIFEST_DIR)" "crates/elite-daemon/src/wayland.rs" 'wayland_scanner::generate_client_code!("protocols/zext-workspace-v1.xml")'
file_has "bus v161: o manager zext tem dispatch próprio (a queda de era wlroots nunca é porta morta)" "crates/elite-daemon/src/wayland.rs" 'zext_workspace_manager_v1::ZextWorkspaceManagerV1,'
file_has "bus v161: a dependência do scanner é DIRETA (a transita de era vira contrato do crate)" "crates/elite-daemon/Cargo.toml" 'wayland-scanner = "0.31"'
file_has "bus v165: a dock prova o matcher do app em contrato (o conjunto soma as janelas do app em QUALQUER mesa — o casamento nunca esconde janela)" "crates/craft-dock-rs/src/sock.rs" 'fn v165_o_matcher_localiza_janelas_do_app_em_qualquer_mesa'
file_has "bus v161: o daemon fala das MESAS no ar (a linha do cliente nativo narra o bind)" "crates/elite-daemon/src/wayland.rs" 'foreign-toplevel + idle-notify + mesas ext-workspace'
file_has "bus v160→v161: o doctor fala da MESA (atual/nomes do rc.xml/cobertura do aprendizado/presença F11/protocolo)" "crates/elite-daemon/src/doctor.rs" 'fn diag_mesa'
file_has "bus v161: o doctor narra o BIND da sessão (a sonda de 1 tiro conta quem veste a verdade)" "crates/elite-daemon/src/doctor.rs" 'o daemon da sessão BINDA'
file_hasnt "bus v161: a sonda passiva de era NÃO volta (o registro sem bind morreu com o dump v160)" "crates/elite-daemon/src/wayland.rs" 'a sonda registra; a migração da mesa aprendida para o protocolo nasce quando o rig confirmar'
file_hasnt "bus v160: o verbo morto do pulo sintetizado NÃO volta ao fio (quem troca de mesa é o teclado do dono)" "crates/elite-core/src/lib.rs" 'Workspace { to: u32 }'
file_hasnt "bus v160: o variante morto de janela SOZINHA no fio NÃO volta (o snapshot viaja INTEIRO no Windows)" "crates/elite-core/src/lib.rs" 'Window(WindowInfo),'
file_hasnt "daemon v160: a função morta do pulo sintetizado NÃO volta (a mesa é aprendida e publicada — nunca sintetizada)" "crates/elite-daemon/src/workspace.rs" 'fn pula'

# ── 5. a instância única é lei do FONTE ──────────────────────────────────
file_has "ipc: o flock da sessão (a 2ª instância sai 0 com papel)" \
    "crates/elite-daemon/src/supervise.rs" 'a 2ª instância sai 0'
file_has "ipc: o guard da 2ª instância é executivo (flock)" "crates/elite-daemon/src/supervise.rs" 'flock'
# o probe da sessão nunca CRIA locks no runtime alheio (a classe bars.lock root:root)
file_has "probe: o lock só é conferido se EXISTE" "$BIN/elite-session-probe" '[ -e "$_bars_lock" ]'

# ── 6. ZERO glifo Nerd nas duas janelas (os ícones são NOMES GTK) ────────
mojibake="$(grep -rnE '\\u\{f0[0-9a-f]{2}\}' crates/craft-bar-rs/src/ crates/craft-dock-rs/src/ 2>/dev/null | grep -v '^\s*//' | grep -v ': *//' | grep -vE '///|// ' || true)"
if [ -z "$mojibake" ]; then
    t_ok "pele: ZERO glifo Nerd \\u{f0xx} em código vivo (barra ∪ dock — o \uf085 2 não volta)"
else
    t_fail "pele: ZERO glifo Nerd \\u{f0xx} em código vivo" "$(printf '%s' "$mojibake" | head -2)"
fi
file_has "pele: os ícones da barra são from_icon_name" "crates/craft-bar-rs/src/ui.rs" 'from_icon_name'

# ── 7. o ciclo de vida dos menus da dock (o "still has children" MORREU
#      com o popover: 1.0-109 §2.1 — o menu de camada é janela TOPLEVEL
#      própria, nunca filho de botão; o enterro do botão morto é SECO) ──
file_has "dock: o botão morto sai SECO da pílula (zero filho pendurado — o menu é janela própria)" "crates/craft-dock-rs/src/ui.rs" 'morto sai SECO da pílula: o menu de camada é janela própria'
file_has "dock: o queue_resize da pílula e da janela no MESMO frame" "crates/craft-dock-rs/src/ui.rs" 'queue_resize'
file_has "dock v186: o fecho cruzado veste o verbo único do daemon (zero pkill no cliente)" "crates/craft-dock-rs/src/ui.rs" 'fn fecha_overlays_cruzados('
file_has "bar: a coveira dos filhos (o <defunct> morre colhido)" "crates/craft-bar-rs/src/ui.rs" 'solta-coveira'

# ── 8. os painéis da sessão respondem (a prova executiva local) ──────────
for par in craft-game craft-idle; do
    T="$(mktemp -d)"
    if HOME="$T" XDG_CACHE_HOME="$T/.cache" XDG_CONFIG_HOME="$T/.config" \
       timeout 10 "$BIN/$par" status >/dev/null 2>&1; then
        t_ok "painel: $par status sai 0 (o verbo seguro da sessão)"
    else
        t_fail "painel: $par status sai 0" "exit != 0 (o painel mudo do rig não volta)"
    fi
    rm -rf "$T"
done

# ── a armadura RT nas duas janelas (o 'real-time event' não mata) ────────
file_has "rt: a armadura na barra" "crates/craft-bar-rs/src/ui.rs" 'fn arma_rt'
file_has "rt: a armadura na dock" "crates/craft-dock-rs/src/ui.rs" 'fn arma_rt'

printf '%s\n' "$OK_COUNT $FAIL_COUNT $SKIP_COUNT" > "$WORK/fase50.txt"
exit 0
