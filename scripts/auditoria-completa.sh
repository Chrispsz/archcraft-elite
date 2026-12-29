#!/usr/bin/env bash
# ═══════════════════════════════════════════════════════════════════════════
# scripts/auditoria-completa.sh — A AUDITORIA-178 DE PONTA A PONTA
# ───────────────────────────────────────────────────────────────────────────
# PAPEL (a ordem do dono, 2026-12-27, rodada 1.0-178.0 pós-c4c5c82): UM
# arquivo de texto com TODA a prova técnica (identidade, diffs, otimizações,
# logs, inventário de atalhos/tooltips, testes vivos) + UM zip de PNGs sem
# perda com recortes em zoom. As saídas moram NO HOME do dono — nada de dump,
# print, .txt ou .zip entra no repositório.
#
# LEIS DESTA RODADA:
#   1. ZERO CHUTE: todo comando, flag e caminho aqui foi LIDO no código da
#      casa antes de escrito — rc.xml (W-a/A-F1 → craft-apps; A-Tab →
#      NextWindow + `elite-daemon overlays`), craft-apps (nwg-drawer
#      EXCLUSIVE), craft-bar-rs (swaync-client -D é o GET, -d é o TOGGLE,
#      -t -sw abre/fecha a central), elite-daemon (verbos `desk`, `overlays`
#      e `doctor` — a linha `mesa` dá a mesa CORRENTE e a presença ativa),
#      craft-audit (`hello`/`windows` no bus.sock — o MESMO juiz da CI),
#      elite-select (vol raise|lower|mute com wpctl + @DEFAULT_AUDIO_SINK@),
#      craft-display-switch (menu → o popover do craft-portal-chooser),
#      mestres em /usr/local/share/elite/ e os logs append-only em
#      ~/.cache/elite/{bar,dock,bars}.log.
#   2. ZERO HARDCODE DE HARDWARE: nenhum monitor, GPU, fone, teclado ou nome
#      pessoal — o sink é o @DEFAULT_AUDIO_SINK@ do wpctl, as mesas são lidas
#      pelo doctor do daemon vivo, os recortes nascem da GEOMETRIA do PNG.
#   3. SEGURO E REVERSÍVEL: o trap (INT/TERM/EXIT) restaura volume, mudo,
#      DND, mesa inicial e desce TODOS os overlays abertos pelo teste.
#      NENHUMA ação destrutiva: nada de suspender/reiniciar/desligar, o
#      hyprlock NUNCA roda (leitura estática só) e o craft-logout NUNCA é
#      chamado (ele ENCERRA a sessão de verdade — o menu de energia da barra
#      abre só por clique, guiado no modo --interativo, e fecha no Esc).
#   4. GRAMÁTICA SÃ: printf '%s\n' SEMPRE (a lição do printf "--" do
#      mega-diagnostico) e ZERO python embutido (a lei E35.1 do repo: todo
#      juiz que viveu em heredoc python é verbo NATIVO do craft-audit — aqui
#      o bus é perguntado pelo doctor/craft-audit e o awk veste o resto).
#   5. SANITIZAÇÃO: tokens, senhas, chaves, cookies, SSIDs, títulos de
#      janela e corpo de notificações NUNCA chegam ao texto — a máscara
#      veste tudo (a saída fica no HOME do dono, mas nasce limpa).
#
# USO:
#   scripts/auditoria-completa.sh                 # tudo (estático + vivo)
#   scripts/auditoria-completa.sh --sem-vivo      # só os blocos de leitura
#   scripts/auditoria-completa.sh --interativo    # vivo + capturas guiadas
#                                                 # (08/09/11/14 e o clique
#                                                 # da dock precisam de mãos)
#   ELITE_REPO=/caminho/do/repo scripts/auditoria-completa.sh
#                                                 # inventário de código lê o
#                                                 # repo (senão: o vizinho do
#                                                 # script decide; sem repo os
#                                                 # trechos de crate saem PULADO)
#
# DEPENDÊNCIAS (todas opcionais com degradação honesta): pacman, systemctl,
# journalctl, wpctl, grim, swaync-client, elite-daemon, craft-audit,
# craft-apps, elite-select, magick|convert (recortes em zoom — sem os dois o
# crop sai PULADO honesto: a lei do repo proíbe python embutido), zip.
# ═══════════════════════════════════════════════════════════════════════════
set -u
LC_ALL=C
export LC_ALL
TEMPO_INICIO="$(date '+%Y-%m-%d %H:%M:%S %z')"

# ── opções ──────────────────────────────────────────────────────────────────
VIVO=1
INTERATIVO=0
for _a in "$@"; do
  case "$_a" in
    --sem-vivo)    VIVO=0 ;;
    --interativo)  INTERATIVO=1 ;;
    -h|--help|uso) sed -n '2,52p' "$0"; exit 0 ;;
    *) printf '%s\n' "opcao desconhecida: $_a (use --sem-vivo | --interativo | --help)" >&2; exit 2 ;;
  esac
done

# ── guardas de fronteira ────────────────────────────────────────────────────
if [ "$(id -u)" -eq 0 ]; then
  printf '%s\n' 'recusa: rode como o USUARIO da sessao (nunca root — o bus e os logs sao do dono)' >&2
  exit 1
fi
if [ -z "${WAYLAND_DISPLAY:-}" ]; then
  printf '%s\n' 'aviso: sem WAYLAND_DISPLAY no ambiente — as capturas grim vao falhar (rode DENTRO da sessao labwc)' >&2
fi

# ── caminhos e estado ───────────────────────────────────────────────────────
tem() { command -v "$1" >/dev/null 2>&1; }
HOME_DONO="${HOME:?sem HOME}"
SAIDA_TXT="$HOME_DONO/auditoria-178-tudo.txt"
SAIDA_ZIP="$HOME_DONO/auditoria-178-imagens.zip"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/auditoria-178.XXXXXX")" || exit 1
CORPO="$TMP/corpo.txt"
INDICE="$TMP/indice.txt"
STATUS="$TMP/status.tsv"
ERROS="$TMP/erros.txt"
PRINTS="$TMP/prints"
CROPS="$TMP/crops"
: >"$CORPO"; : >"$INDICE"; : >"$STATUS"; : >"$ERROS"
mkdir -p "$PRINTS" "$CROPS"

RUNTIME="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
SOCK="$RUNTIME/elite/bus.sock"
CACHE_ELITE="${XDG_CACHE_HOME:-$HOME_DONO/.cache}/elite"
MESTRE="/usr/local/share/elite"
RC_HOME="$HOME_DONO/.config/labwc/rc.xml"

# o repo da casa: o vizinho mega-diagnostico.sh delata a pasta scripts/ do
# clone; ELITE_REPO sobrepõe; sem repo os trechos de crate saem PULADO
REPO=""
_mim="$(readlink -f "$0" 2>/dev/null || printf '%s' "$0")"
if [ -f "$(dirname "$_mim")/mega-diagnostico.sh" ] && [ -d "$(dirname "$_mim")/../crates" ]; then
  REPO="$(cd "$(dirname "$_mim")/.." && pwd)"
fi
if [ -z "$REPO" ] && [ -n "${ELITE_REPO:-}" ] && [ -d "${ELITE_REPO}/crates" ]; then
  REPO="$ELITE_REPO"
fi

# estado restaurável (o trap veste TUDO)
VOL_SALVO=""
MUTE_SALVO=0
DND_SALVO=""
WS_SALVO=""
PANEL_ABERTO=0
WD_PID=""
FOOT_PID=""
SC_CLOSEALL=""            # descoberto em runtime do --help do swaync-client
DND_SOAK="${DND_SOAK:-35}"

# ── sanitização (a máscara veste TUDO que chega ao texto) ──────────────────
san() {
  sed -E \
    -e 's/[A-Za-z0-9_]*(TOKEN|SECRET|PASSWD|PASSWORD|PASSPHRASE|APIKEY|API_KEY|KEY|PASS|AUTH|CREDENTIAL|COOKIE)[A-Za-z0-9_]*[[:space:]]*([:=])[[:space:]]*[^[:space:]",]+/\1\2MASCARADO/Ig' \
    -e 's/(Authorization|Proxy-Authorization)([:"[:space:]]+)[^"[:space:]]+/\1\2MASCARADO/Ig' \
    -e 's/(Bearer)[[:space:]][A-Za-z0-9._~+\/=-]+/\1 MASCARADO/Ig' \
    -e 's/(ghp|gho|ghu|ghs|github_pat)_[A-Za-z0-9_]+/\1_MASCARADO/g' \
    -e 's/eyJ[A-Za-z0-9._-]{16,}/JWT_MASCARADO/g' \
    -e 's/([Ss][Ss][Ii][Dd][[:space:]]*[:=][[:space:]]*)[^"'"'"' ]+/\1MASCARADO/g'
}

# ── registradores ───────────────────────────────────────────────────────────
sec() { # sec <NUMERO> <TITULO>
  printf 'SECAO %s: %s\n' "$1" "$2" >>"$INDICE"
  printf '\n\n=== SECAO %s: %s ===\n' "$1" "$2" >>"$CORPO"
}
reg() { # reg <OK|FALHA|PULADO|MANUAL_PENDENTE> <nome> [detalhe]
  printf '%s\t%s\t%s\n' "$1" "$2" "${3:-}" >>"$STATUS"
}
run() { # run <cmd...> — roda, anexa saída sanitizada + exit
  local _e _o
  printf '\n$ %s\n' "$*" >>"$CORPO"
  _o="$(mktemp "$TMP/run.XXXXXX")"
  if "$@" >"$_o" 2>&1; then _e=0; else _e=$?; fi
  san <"$_o" >>"$CORPO"
  rm -f "$_o"
  printf '[exit %s]\n' "$_e" >>"$CORPO"
}
runc() { # runc '<pipeline>' — igual ao run para tubos (bash -c)
  local _e _o
  printf '\n$ %s\n' "$1" >>"$CORPO"
  _o="$(mktemp "$TMP/run.XXXXXX")"
  if bash -c "$1" >"$_o" 2>&1; then _e=0; else _e=$?; fi
  san <"$_o" >>"$CORPO"
  rm -f "$_o"
  printf '[exit %s]\n' "$_e" >>"$CORPO"
}
txt() { printf '%s\n' "$*" >>"$CORPO"; }          # linha literal no corpo
guia() { # guia '<instrucao>' <segundos> — o aviso de 1 linha + timer
  printf '%s\n' "$1" >&2
  printf '%s\n' ">> voce tem ${2}s antes da captura..." >&2
  local _i="$2"
  while [ "$_i" -gt 0 ]; do
    printf '%s ' "$_i" >&2
    sleep 1
    _i=$((_i - 1))
  done
  printf '\n' >&2
}
foto() { # foto <nome.png> [assenta_segundos]
  local _n="$1" _s="${2:-0.6}"
  if [ "$VIVO" -ne 1 ]; then reg PULADO "$_n" 'bloco vivo desligado (--sem-vivo)'; return 0; fi
  if ! tem grim; then reg FALHA "$_n" 'grim ausente'; return 0; fi
  if [ -z "${WAYLAND_DISPLAY:-}" ]; then reg FALHA "$_n" 'sem WAYLAND_DISPLAY'; return 0; fi
  sleep "$_s"
  if grim "$PRINTS/$_n" 2>>"$ERROS"; then
    reg OK "$_n" "$(stat -c '%s bytes' "$PRINTS/$_n" 2>/dev/null || printf 'capturado')"
  else
    reg FALHA "$_n" 'grim falhou (ver erros no fim do texto)'
  fi
}
zoom() { # zoom <in.png> <out.png> <x1%> <y1px(ou negativo=do fundo)> <largura%> <altura_px> <fator>
  local _in="$1" _out="$2" _x1p="$3" _y1="$4" _wp="$5" _h="$6" _z="$7" _base
  _base="$(basename "$_out")"
  [ -f "$_in" ] || { reg PULADO "$_base" 'print de origem ausente'; return 0; }
  # a lei do repo: ZERO python embutido — o recorte é magick/convert (a
  # geometria nasce do PROPRIO png via identify; sem os dois: PULADO honesto)
  if tem magick || tem convert; then
    local _cmd _W _H _x _w _y
    _cmd="$(tem magick && printf 'magick' || printf 'convert')"
    _W="$("$_cmd" identify -format '%w' "$_in" 2>/dev/null)" || _W=""
    _H="$("$_cmd" identify -format '%h' "$_in" 2>/dev/null)" || _H=""
    if [ -n "$_W" ] && [ -n "$_H" ]; then
      _x=$((_W * _x1p / 100))
      _w=$((_W * _wp / 100))
      # o y negativo ancora no FUNDO da imagem (a dock) — vira absoluto
      if [ "$_y1" -lt 0 ]; then _y=$((_H + _y1)); else _y="$_y1"; fi
      [ "$_y" -lt 0 ] && _y=0
      if "$_cmd" "$_in" -crop "${_w}x${_h}+${_x}+${_y}" +repage -filter point -resize "${_z}00%" "$_out" 2>>"$ERROS"; then
        reg OK "$_base" "$(stat -c '%s bytes' "$_out" 2>/dev/null || printf 'recortado')"
      else
        reg FALHA "$_base" 'o recorte magick falhou'
      fi
    else
      reg FALHA "$_base" 'identify falhou (geometria desconhecida)'
    fi
  else
    reg PULADO "$_base" 'sem magick/convert (a lei do repo proibe python embutido — instale imagemagick para os recortes)'
  fi
}

# ── helpers de estado (os flags REAIS lidos no codigo da casa) ─────────────
dnd_ler() { swaync-client -D 2>/dev/null | tr -d '[:space:]'; }
dnd_set() { # $1=true|false — idempotente: o -d é TOGGLE (v178), o -D é o GET
  local _alvo="$1" _atual
  _atual="$(dnd_ler)"
  [ "$_atual" = "$_alvo" ] && return 0
  swaync-client -d >/dev/null 2>&1
  _atual="$(dnd_ler)"
  [ "$_atual" = "$_alvo" ]
}
vol_ler() { wpctl get-volume @DEFAULT_AUDIO_SINK@ 2>/dev/null; }

# ── as portas da casa para o bus (o juiz NATIVO, zero cliente caseiro) ─────
doctor_mesa() { # a linha da mesa do doctor (atual N/total + presenca ativa)
  timeout 25 elite-daemon doctor 2>/dev/null | grep -E '^.{0,4}(✓|✗)?[[:space:]]+mesa' | head -n1
}
ws_atual() { # a mesa CORRENTE pelo doctor (formato: 'atual N/M')
  doctor_mesa | grep -o 'atual [0-9]*/[0-9]*' | head -n1 | awk '{print $2}' | cut -d/ -f1
}
ws_total() { # o TOTAL de mesas
  doctor_mesa | grep -o 'atual [0-9]*/[0-9]*' | head -n1 | awk '{print $2}' | cut -d/ -f2
}
bus_janelas() { # a CONTAGEM de janelas pelo juiz da CI (craft-audit windows)
  timeout 25 craft-audit windows "$SOCK" 2>/dev/null
}
bus_vivo() { # o Hello pelo juiz (exit 0 = o daemon respondeu)
  timeout 25 craft-audit hello "$SOCK" >/dev/null 2>&1
}

# ── restaura: o trap veste TUDO (idempotente, INT/TERM/EXIT) ───────────────
_restaurou=0
restaura() {
  [ "$_restaurou" -eq 1 ] && return 0
  _restaurou=1
  printf '%s\n' '[restauracao] desce overlays e devolve o estado da sessao...' >&2
  tem elite-daemon && elite-daemon overlays >/dev/null 2>&1
  pgrep -x nwg-drawer >/dev/null 2>&1 && tem craft-apps && craft-apps >/dev/null 2>&1
  [ "$PANEL_ABERTO" -eq 1 ] && tem swaync-client && swaync-client -t -sw >/dev/null 2>&1
  if [ -n "$SC_CLOSEALL" ] && tem swaync-client; then
    swaync-client "$SC_CLOSEALL" >/dev/null 2>&1
  fi
  [ -n "$WD_PID" ] && kill "$WD_PID" >/dev/null 2>&1
  if [ -n "$FOOT_PID" ]; then
    kill "$FOOT_PID" >/dev/null 2>&1
    wait "$FOOT_PID" 2>/dev/null
  fi
  [ -n "$DND_SALVO" ] && tem swaync-client && dnd_set "$DND_SALVO" >/dev/null 2>&1
  if [ -n "$VOL_SALVO" ] && tem wpctl; then
    wpctl set-volume @DEFAULT_AUDIO_SINK@ "$VOL_SALVO" >/dev/null 2>&1
    wpctl set-mute @DEFAULT_AUDIO_SINK@ "$MUTE_SALVO" >/dev/null 2>&1
  fi
  [ -n "$WS_SALVO" ] && tem elite-daemon && elite-daemon desk "$WS_SALVO" >/dev/null 2>&1
  printf '%s\n' '[restauracao] feita (overlays, painel, notificacoes sinteticas, volume, mudo, DND, mesa inicial, janela de teste)' >&2
}
trap 'trap - INT TERM; restaura; exit 130' INT
trap 'trap - INT TERM; restaura; exit 143' TERM
trap 'restaura' EXIT

# ═══════════════════════════════════════════════════════════════════════════
# BLOCO 1 — IDENTIDADE, ATUALIZAÇÃO, DIFFS E HIGIENE
# ═══════════════════════════════════════════════════════════════════════════
sec 1 'IDENTIDADE E VERSAO'
txt "inicio: $(date '+%Y-%m-%d %H:%M:%S %z')"
if [ -n "$REPO" ]; then
  txt "repo da casa (leitura de codigo): $REPO"
  run git -C "$REPO" log --oneline -n 3
else
  txt 'repo da casa: NAO ENCONTRADO (trechos de crate sairao PULADO — passe ELITE_REPO=/caminho)'
fi
run uname -a
if tem pacman; then
  run pacman -Q elite-system
  run pacman -Q iwgtk connman-gtk
  run pacman -Qi elite-system
  run bash -c 'grep -B1 -A4 -i "elite-local" /etc/pacman.conf 2>/dev/null || printf "%s\n" "(sem secao elite-local no pacman.conf)"'
  if tem vercmp; then
    _inst="$(pacman -Q elite-system 2>/dev/null | awk '{print $2}')"
    _repo="$(pacman -Si elite-system 2>/dev/null | awk -F': ' '/^Version/{print $2}')"
    txt "vercmp: instalada='${_inst:-?}' candidata='${_repo:-?}'"
    if [ -n "${_inst:-}" ] && [ -n "${_repo:-}" ]; then
      run vercmp "$_inst" "$_repo"
    else
      txt '(pacman -Si sem resposta — o banco local pode estar sem -Sy; nada afirmado)'
    fi
  else
    txt '(vercmp ausente — comparacao manual: ver as duas linhas acima)'
  fi
else
  txt '(pacman ausente — nao estamos no rig?)'
fi

sec 2 'PACNEW E PACSAVE EM /etc'
runc 'find /etc -name "*.pacnew" -o -name "*.pacsave" 2>/dev/null | sort | head -n 50; true'
txt '(vazio = nenhum conflito de configuracao pendente)'

sec 3 'DIFFS HOME x MESTRE DO PACOTE'
# os mestres moram em /usr/local/share/elite/ (build.sh E103/E104/E130/E146/
# v153/E91 — o skel é veículo da ISO e NUNCA alcança rig vivo)
diff_par() { # diff_par <home> <mestre...>
  local _h="$1"; shift
  local _m=""
  for _cand in "$@"; do [ -f "$_cand" ] && { _m="$_cand"; break; }; done
  txt ""
  if [ ! -f "$_h" ] && [ -z "$_m" ]; then txt "## $REPO_NOME: ausente nos dois lados"; return 0; fi
  if [ -z "$_m" ]; then txt "## $REPO_NOME: so no HOME (nenhum mestre no chao)"; return 0; fi
  if [ ! -f "$_h" ]; then txt "## $REPO_NOME: so o mestre ($_m)"; return 0; fi
  txt "## $REPO_NOME — mestre: $_m"
  if diff -u "$_m" "$_h" >"$TMP/d.diff" 2>&1; then
    txt "(identico ao mestre — zero drift)"
  else
    sed -n '1,200p' "$TMP/d.diff" | san >>"$CORPO"
    printf '%s\n' "$(wc -l <"$TMP/d.diff") linhas de diff no total (teto de 200 exibidas)" >>"$CORPO"
  fi
}
REPO_NOME='labwc/rc.xml';                 diff_par "$HOME_DONO/.config/labwc/rc.xml" "$MESTRE/labwc/rc.xml" "/etc/skel/.config/labwc/rc.xml"
REPO_NOME='labwc/menu.xml';               diff_par "$HOME_DONO/.config/labwc/menu.xml" "$MESTRE/labwc/menu.xml" "/etc/skel/.config/labwc/menu.xml"
REPO_NOME='labwc/themerc-override';       diff_par "$HOME_DONO/.config/labwc/themerc-override" "$MESTRE/labwc/themerc-override" "/etc/skel/.config/labwc/themerc-override"
REPO_NOME='labwc/autostart';              diff_par "$HOME_DONO/.config/labwc/autostart" "$MESTRE/labwc/autostart" "/etc/skel/.config/labwc/autostart"
REPO_NOME='labwc/environment';            diff_par "$HOME_DONO/.config/labwc/environment" "$MESTRE/labwc/environment" "/etc/skel/.config/labwc/environment"
REPO_NOME='labwc/displays.conf';          diff_par "$HOME_DONO/.config/labwc/displays.conf" "$MESTRE/labwc/displays.conf" "/etc/skel/.config/labwc/displays.conf"
REPO_NOME='swaync/config.json';           diff_par "$HOME_DONO/.config/swaync/config.json" "$MESTRE/swaync/config.json" "/etc/skel/.config/swaync/config.json"
REPO_NOME='swaync/style.css';             diff_par "$HOME_DONO/.config/swaync/style.css" "$MESTRE/swaync/style.css" "/etc/skel/.config/swaync/style.css"
REPO_NOME='hypr/hyprlock.conf';           diff_par "$HOME_DONO/.config/hypr/hyprlock.conf" "$MESTRE/hyprlock/hyprlock.conf" "/etc/skel/.config/hypr/hyprlock.conf"
REPO_NOME='elite/idle.conf';              diff_par "$HOME_DONO/.config/elite/idle.conf" "$MESTRE/idle.conf" "/etc/skel/.config/elite/idle.conf"
REPO_NOME='elite/dock.css';               diff_par "$HOME_DONO/.config/elite/dock.css" "$MESTRE/dock.css" "/etc/skel/.config/elite/dock.css"
REPO_NOME='elite/bar.css';                diff_par "$HOME_DONO/.config/elite/bar.css" "$MESTRE/bar.css" "/etc/skel/.config/elite/bar.css"
REPO_NOME='elite/dock-pins';              diff_par "$HOME_DONO/.config/elite/dock-pins" "$MESTRE/dock-pins" "/etc/skel/.config/elite/dock-pins"

sec 4 'MEGA-DIAGNOSTICO (SINTESE SEM DUPLICATAS)'
if [ -f "$(dirname "$_mim")/mega-diagnostico.sh" ]; then
  txt 'rodando scripts/mega-diagnostico.sh (linhas duplicadas colapsadas — o que já está nas seções acima não se repete)'
  if timeout 300 bash "$(dirname "$_mim")/mega-diagnostico.sh" >"$TMP/mega.txt" 2>&1; then
    awk '!_[$0]++' "$TMP/mega.txt" | san | head -n 1500 >>"$CORPO"
    printf '%s\n' "$(wc -l <"$TMP/mega.txt") linhas brutas / $(awk '!_[$0]++' "$TMP/mega.txt" | wc -l) unicas (teto 1500 exibidas)" >>"$CORPO"
    reg OK 'mega-diagnostico' 'rodou inteiro'
  else
    txt 'o mega-diagnostico devolveu nao-zero — as ultimas linhas:'
    tail -n 30 "$TMP/mega.txt" | san >>"$CORPO"
    reg FALHA 'mega-diagnostico' 'exit diferente de zero (ver fim da secao 4)'
  fi
else
  txt 'mega-diagnostico.sh nao encontrado ao lado deste script — PULADO (copie o repo ou rode do clone)'
  reg PULADO 'mega-diagnostico' 'script nao encontrado ao lado'
fi

# ═══════════════════════════════════════════════════════════════════════════
# BLOCO 2 — CORE, OTIMIZAÇÕES E SEGUNDO PLANO (retrato ANTES dos testes vivos)
# ═══════════════════════════════════════════════════════════════════════════
sec 5 'SYSTEMD — SISTEMA'
if tem systemctl; then
  run systemctl --failed
  run systemctl list-timers --all --no-pager
  runc 'systemctl list-unit-files --state=enabled --no-pager | head -n 60'
  run systemd-analyze time
  runc 'systemd-analyze blame --no-pager | head -n 15'
else
  txt '(systemctl ausente)'
fi

sec 6 'SYSTEMD — USUARIO, ORFAS E DUPLICADOS'
if tem systemctl; then
  run systemctl --user --failed
  run systemctl --user list-timers --all --no-pager
  runc 'systemctl --user list-unit-files --state=enabled --no-pager | head -n 40'
  txt ''
  txt 'unidades em ~/.config/systemd/user e dono (orfa = sem pacote):'
  runc 'find "$HOME/.config/systemd/user" -type f 2>/dev/null | sort | while read -r f; do printf "%s\t" "$f"; pacman -Qo "$f" >/dev/null 2>&1 && printf "pacote\n" || printf "%s\n" "ORFA"; done'
  txt ''
  txt 'censo de processos da casca (duplicado = 2+ instancias do mesmo papel):'
  runc 'for p in elite-daemon craft-bar-rs craft-dock-rs craft-portal-chooser swaync swayosd-server lxqt-policykit-agent polkit-gnome-authentication-agent-1 xdg-desktop-portal xdg-desktop-portal-gtk xdg-desktop-portal-wlr xdg-desktop-portal-hyprland labwc swaybg foot; do n=$(pgrep -xc "$p" 2>/dev/null); n=${n:-0}; [ "$n" -gt 0 ] && printf "%s\t%s\n" "$n" "$p"; done'
else
  txt '(systemctl --user ausente)'
fi

sec 7 'KERNEL E OTIMIZACOES'
run cat /proc/cmdline
txt ''
txt 'sysctl.d da casa (conteudo):'
runc 'for f in /etc/sysctl.d/*.conf; do [ -f "$f" ] || continue; printf "\n## %s\n" "$f"; grep -v "^[[:space:]]*#" "$f" | grep -v "^[[:space:]]*$"; done'
txt ''
txt 'udev rules.d (lista + as da casa por inteiro):'
runc 'ls -1 /etc/udev/rules.d/ 2>/dev/null; for f in /etc/udev/rules.d/*elite* /etc/udev/rules.d/*ntsync*; do [ -f "$f" ] || continue; printf "\n## %s\n" "$f"; cat "$f"; done'
txt ''
txt 'limits.d:'
runc 'for f in /etc/security/limits.d/*.conf; do [ -f "$f" ] || continue; printf "\n## %s\n" "$f"; cat "$f"; done'
if [ -f /etc/gamemode.ini ]; then
  txt ''
  txt '## /etc/gamemode.ini'
  run cat /etc/gamemode.ini
fi
if tem zramctl; then run zramctl; fi
run swapon --show
txt ''
txt 'governor/EPP (vivo — uniformidade entre nucleos):'
runc 'for f in /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor; do cat "$f" 2>/dev/null; done | sort | uniq -c; for f in /sys/devices/system/cpu/cpu*/cpufreq/energy_performance_preference; do cat "$f" 2>/dev/null; done | sort | uniq -c'
txt ''
txt 'agendador scx / energia / OOM ativos:'
runc 'systemctl list-units "scx*" --no-pager 2>/dev/null; pgrep -a -f "scx_|earlyoom|nohang|oomd" 2>/dev/null; true'
txt ''
txt 'I/O schedulers:'
runc 'for b in /sys/block/*/queue/scheduler; do printf "%s\t%s\n" "$b" "$(cat "$b" 2>/dev/null)"; done'
if tem sensors; then
  txt ''
  txt 'sensors (resumo):'
  runc 'sensors 2>/dev/null | grep -E "^[A-Za-z0-9]|°C|RPM|V$" | head -n 40'
fi

sec 8 'RETRATO EM REPOUSO (ANTES DOS TESTES VIVOS)'
runc 'ps -eo pid,comm,rss,pmem,pcpu --sort=-rss | head -n 26'
runc 'ps -eo pid,comm,rss,pmem,pcpu --sort=-pcpu | head -n 26'
txt ''
txt 'familia da casa (pids + uptime do sistema):'
runc 'pgrep -a -x elite-daemon; pgrep -a -x craft-bar-rs; pgrep -a -x craft-dock-rs; pgrep -a -x swaync; pgrep -a -x swayosd-server; pgrep -a -x labwc; uptime'
txt ''
txt 'o doctor da casa (os invariantes vitais — a linha mesa da a mesa CORRENTE):'
if tem elite-daemon; then
  run elite-daemon doctor
fi
txt ''
txt 'estado salvo para restauracao (o trap veste):'
if tem wpctl; then
  VOL_SALVO="$(vol_ler | sed -E 's/^Volume:[[:space:]]+([0-9.]+).*/\1/')"
  if vol_ler | grep -q MUTED; then MUTE_SALVO=1; else MUTE_SALVO=0; fi
  txt "volume=${VOL_SALVO:-?} mudo=$MUTE_SALVO"
fi
if tem swaync-client; then
  DND_SALVO="$(dnd_ler)"
  txt "dnd=${DND_SALVO:-?}"
fi
if tem elite-daemon && tem craft-audit && [ -S "$SOCK" ]; then
  WS_SALVO="$(ws_atual)"
  txt "mesa inicial=${WS_SALVO:-? (doctor sem resposta)}"
fi
# descobre o flag de fechar notificações do swaync REAL (nada de chute)
if tem swaync-client; then
  if swaync-client --help 2>&1 | grep -q -- '--close-all'; then SC_CLOSEALL='-C'; fi
  txt "swaync-client close-all flag: ${SC_CLOSEALL:-NAO DISPONIVEL nesta versao}"
fi

# ═══════════════════════════════════════════════════════════════════════════
# BLOCO 3 — SESSÃO, VÍDEO, ÁUDIO E LOGS
# ═══════════════════════════════════════════════════════════════════════════
sec 9 'AMBIENTE, VIDEO E AUDIO'
if tem systemctl; then
  txt '## systemctl --user show-environment (mascarado):'
  runc 'systemctl --user show-environment'
fi
txt ''
txt 'portals.conf (sistema + usuario, os que existirem):'
runc 'for f in /usr/share/xdg-desktop-portal/portals.conf /etc/xdg/xdg-desktop-portal/portals.conf /etc/xdg-desktop-portal/portals.conf "$HOME/.config/xdg-desktop-portal/portals.conf"; do [ -f "$f" ] && { printf "\n## %s\n" "$f"; cat "$f"; }; done; true'
if tem wlr-randr; then
  txt ''
  txt '## wlr-randr (saida viva: modo, taxa, escala):'
  run wlr-randr
fi
if [ -f "$HOME_DONO/.config/labwc/displays.conf" ]; then
  txt ''
  txt '## displays.conf do home:'
  run cat "$HOME_DONO/.config/labwc/displays.conf"
fi
txt ''
txt 'driver grafico / mesa:'
runc 'lspci -k 2>/dev/null | grep -EA3 "^(00:.* )?(VGA|3D|Display)" || true'
runc 'pacman -Q 2>/dev/null | grep -E "^(mesa|libglvnd|vulkan-|linux-cachyos|linux-)" | head -n 20'
if tem wpctl; then
  txt ''
  txt '## wpctl status (sinks, sources, roteamento):'
  run wpctl status
fi

sec 10 'JOURNAL DO BOOT E COREDUMPS'
runc 'journalctl -b -p warning..alert --no-pager 2>/dev/null | tail -n 150'
txt ''
txt 'journal do usuario — os moradores da casa (ultimas 200):'
runc 'journalctl --user -b --no-pager 2>/dev/null | grep -Ei "elite|craft|swaync|labwc|portal|pipewire|wireplumber|gamemode|polkit|keyring|bluetooth|dbus" | tail -n 200'
txt ''
txt 'journal do sistema — a familia elite e o gamemode:'
runc 'journalctl -b --no-pager 2>/dev/null | grep -Ei "elite-|craft-|gamemode|gamemoded|cpugovctl|Not authorized" | tail -n 120'
if tem coredumpctl; then
  txt ''
  txt 'coredumps:'
  run coredumpctl list --no-pager
fi

sec 11 'LOGS NATIVOS DA CASA (~/.cache/elite)'
for _log in bar.log dock.log bars.log daemon.log; do
  if [ -f "$CACHE_ELITE/$_log" ]; then
    txt ""
    txt "## $_log ($(stat -c '%s bytes, modificado %y' "$CACHE_ELITE/$_log" 2>/dev/null | cut -d. -f1))"
    txt '— primeiras 5 linhas (arranque):'
    head -n 5 "$CACHE_ELITE/$_log" | san >>"$CORPO"
    txt '— ultimas 60 linhas:'
    tail -n 60 "$CACHE_ELITE/$_log" | san >>"$CORPO"
    txt '— erros/warnings no arquivo inteiro (contagem + ultimos 15):'
    runc "grep -ciE 'error|warn|panic|fail' '$CACHE_ELITE/$_log' 2>/dev/null; grep -iE 'error|warn|panic|fail' '$CACHE_ELITE/$_log' 2>/dev/null | tail -n 15; true"
  fi
done

sec 12 'SWAYNC — AUDITORIA ESTATICA DE NOTIFICACOES'
if tem swaync-client; then
  txt "DND agora (-D, o GET de verdade): $(dnd_ler)"
  txt ''
  txt 'amostra do subscribe (-s, 2s — so as chaves seguras count/dnd, grep puro):'
  runc 'timeout 2 swaync-client -s 2>/dev/null | head -n 3 | grep -oE "\"(count|dnd|ccOpened|visible)\"[: ]+[a-zA-Z0-9]+" | head -n 8; true'
else
  txt '(swaync-client ausente)'
fi

sec 13 'GAMEMODE SMOKE (gamemoderun /usr/bin/true)'
if tem gamemoderun; then
  run gamemoderun /usr/bin/true
  txt 'ultimas linhas do journal do gamemoded (o Not authorized de era teria saido aqui):'
  runc 'journalctl -b --no-pager 2>/dev/null | grep -Ei "gamemode|gamemoded|cpugovctl" | tail -n 15'
  runc 'journalctl --user -b --no-pager 2>/dev/null | grep -Ei "gamemode|gamemoded|cpugovctl|Not authorized" | tail -n 10'
else
  txt '(gamemoderun ausente)'
fi

sec 14 'HYPRLOCK E WAKE-GUARD (LEITURA ESTATICA — NADA EXECUTADO)'
if [ -f "$HOME_DONO/.config/hypr/hyprlock.conf" ]; then
  txt 'hyprlock.conf presente (o diff contra o mestre esta na secao 3); sha256:'
  runc 'sha256sum "$HOME/.config/hypr/hyprlock.conf"'
  txt 'resumo do corpo (linhas ativas, sem comentario):'
  runc 'grep -vE "^[[:space:]]*(#|$)" "$HOME/.config/hypr/hyprlock.conf" | head -n 40'
else
  txt '(sem hyprlock.conf no home)'
fi
txt ''
txt 'wake-guard (status da unit + ultimas linhas + o uso do script instalado):'
runc 'systemctl status elite-wake-guard.service --no-pager 2>/dev/null | head -n 12; journalctl -b -u elite-wake-guard.service --no-pager 2>/dev/null | tail -n 10; true'
if tem craft-wake-guard; then
  runc 'sed -n "1,25p" "$(command -v craft-wake-guard)"'
fi

# ═══════════════════════════════════════════════════════════════════════════
# BLOCO 4 — ATALHOS, DESCRIÇÕES E TOOLTIPS (leitura estática + inventário)
# ═══════════════════════════════════════════════════════════════════════════
sec 15 'ATALHOS DO rc.xml (O DUMP COMPLETO + A PERGUNTA DO SUPER SOLO)'
if [ -f "$RC_HOME" ]; then
  txt 'todos os <keybind> (tecla -> acoes/comandos):'
  awk '
    /<keybind key=/ {
      gsub(/.*key="|".*/, "", $0); k=$0; corpo=""
      while ((getline linha) > 0) {
        if (linha ~ /<action name="/) { gsub(/.*name="|".*/, "", linha); a=linha; corpo=corpo (corpo?" ; ":"") a }
        if (linha ~ /command="/) { gsub(/.*command="|".*/, "", linha); corpo=corpo " (" linha ")" }
        if (linha ~ /<\/keybind>/) break
      }
      printf "  %-18s %s\n", k, corpo
    }
  ' "$RC_HOME" | san >>"$CORPO"
  txt ''
  txt "binds solo de Super (Super_L/Super_R): $(grep -cE 'key="(Super_L|Super_R)"' "$RC_HOME") (0 = o Super solo NAO tem bind — ver o comentario F16.2 abaixo)"
  txt "binds de mesa W-1..W-9: $(grep -cE 'key="W-[1-9]"' "$RC_HOME")"
  txt ''
  txt 'o comentario F16.2 no rc.xml (a decisao documentada do W-a herdar o posto do Super_L de era):'
  runc 'grep -B2 -A6 "herda o posto" "$HOME/.config/labwc/rc.xml" | head -n 20'
  txt ''
  txt 'o comentario v174 do A-Tab (o NextWindow + o fecho universal juntos):'
  runc 'grep -B3 -A8 "ALT+TAB DESCE OS OVERLAYS" "$HOME/.config/labwc/rc.xml" | head -n 20'
  if tem craft-audit; then
    txt ''
    txt 'o juiz da casa no rc.xml e no menu.xml (xmllint nativo do craft-audit):'
    run craft-audit xml "$RC_HOME"
    run craft-audit menu "$HOME_DONO/.config/labwc/menu.xml"
  fi
else
  txt '(rc.xml ausente no home)'
fi
txt ''
txt 'o comentario do craft-apps instalado (o EXCLUSIVE hardcoded do nwg-drawer):'
if tem craft-apps; then
  runc 'sed -n "18,45p" "$(command -v craft-apps)"'
else
  txt '(craft-apps ausente)'
fi
txt ''
if [ -n "$REPO" ]; then
  txt 'a prova da dock NAO filtrar por mesa (v165/v173 — lida do fonte):'
  runc 'grep -n -B2 -A4 "NENHUM filtro de mesa" "$REPO/crates/craft-dock-rs/src/ui.rs" | head -n 30'
  txt ''
  txt 'a prova do clique cruzar mesas (v169 — o Activate fora da mesa):'
  runc 'grep -n -B6 -A2 "fora da mesa o clique é SEMPRE" "$REPO/crates/craft-dock-rs/src/ui.rs" | head -n 25'
  txt ''
  txt 'a lua do DND da barra (v177/v178 — o icone ao lado do relogio):'
  runc 'sed -n "765,790p" "$REPO/crates/craft-bar-rs/src/ui.rs"'
else
  txt '(sem repo — os trechos de crate ficaram PULADO; passe ELITE_REPO)'
  reg PULADO 'leituras-de-crates' 'sem repo no chao'
fi

sec 16 'INVENTARIO DE TOOLTIPS, ROTULOS E DESCRICOES (COM CONTAGEM)'
txt 'rotulos do menu.xml (desktop) com contagem de caracteres:'
if [ -f "$HOME_DONO/.config/labwc/menu.xml" ]; then
  if tem craft-audit; then
    run craft-audit menu-labels "$HOME_DONO/.config/labwc/menu.xml"
  fi
  runc 'grep -o "label=\"[^\"]*\"" "$HOME/.config/labwc/menu.xml" | sed "s/label=\"//;s/\"$//" | awk "{ printf \"  [%3d chars] %s\n\", length(\$0), \$0 }"'
fi
txt ''
txt 'tooltips da barra/dock/popovers (set_tooltip_text nos fontes — VERBOSO = 71+ chars; o awk junta os literais do call inteiro):'
if [ -n "$REPO" ]; then
  awk '
    /\.set_tooltip_text\(/ {
      arquivo=FILENAME; linha=NR
      buf=$0; passos=0
      while (buf !~ /\)\)[[:space:]]*;/ && passos < 12 && (getline nxt) > 0) {
        buf=buf " " nxt; passos++
      }
      texto=""; s=buf
      while (match(s, /"[^"]*"/)) {
        lit=substr(s, RSTART+1, RLENGTH-2)
        texto=texto lit
        s=substr(s, RSTART+RLENGTH)
      }
      if (texto != "") {
        marca=(length(texto)>70)?"VERBOSO":"ok"
        printf "  %s:%d\t[%3d chars\t%s]\t%s\n", arquivo, linha, length(texto), marca, texto
      }
    }
  ' "$REPO/crates/craft-bar-rs/src/ui.rs" "$REPO/crates/craft-dock-rs/src/ui.rs" "$REPO/crates/craft-portal-chooser/src/main.rs" 2>>"$ERROS" | san >>"$CORPO"
  printf '%s\n' 'tooltips dinamicos (montados do estado vivo: bateria/jogo/rede/brilho) nao tem texto fixo — ver as funcoes tooltip_bateria/tooltip_jogo/tooltip_rede_sinal no fonte' >>"$CORPO"
else
  txt '(sem repo — inventario de fonte PULADO)'
  reg PULADO 'inventario-tooltips-fonte' 'sem repo no chao'
fi
txt ''
txt '(o nwg-drawer e o swaync nao tem tooltips configuraveis — zero inventario deles)'

# ═══════════════════════════════════════════════════════════════════════════
# BLOCO 5 — TESTES FUNCIONAIS AO VIVO
# ═══════════════════════════════════════════════════════════════════════════
if [ "$VIVO" -ne 1 ]; then
  sec 17 'TESTES VIVOS — PULADOS (--sem-vivo)'
  txt 'a rodada pediu --sem-vivo: todos os testes vivos e capturas sairam PULADOS (a prova estatica das secoes 15/16 segue valendo)'
  for _n in 00-desktop-limpo-dnd-off.png 01-desktop-dnd-on.png 02-dock-ws1-janelas-abertas.png 03-dock-ws2-isolamento.png 04-agenda-calendario.png 05-swaync-aberto-notifs-sinteticas.png 06-swaync-aberto-dnd-on.png 07-gaveta-aplicativos-wina.png 08-alttab-segurado-sobre-overlay.png 09-pos-alttab-overlay-preso.png 10-menu-projecao.png 11-menu-energia-suspensao.png 12-osd-volume.png 13-wdisplays.png 14-tooltip-barra-hover.png crop-barra-centro-dnd-off.png crop-barra-centro-dnd-on.png crop-barra-direita.png crop-dock-ws1.png crop-dock-ws2.png crop-alttab-pos-soltar.png; do
    reg PULADO "$_n" '--sem-vivo'
  done
fi

if [ "$VIVO" -eq 1 ]; then
  # ── 5.1 DOCK x WORKSPACE ─────────────────────────────────────────────────
  sec 17 'TESTE VIVO: DOCK x WORKSPACE (O ISOLAMENTO E O CLIQUE QUE CRUZA)'
  if tem elite-daemon && tem craft-audit && [ -S "$SOCK" ] && bus_vivo; then
    txt 'o bus responde ao Hello pelo juiz da CI (craft-audit hello) — a prova continua'
    txt "mesa inicial registrada (doctor): ${WS_SALVO:-?}"
    txt ''
    _n0="$(bus_janelas)"
    txt "janelas no bus ANTES do teste: ${_n0:-?}"
    txt 'abre uma janela de teste leve (foot — a casa sempre o tem no W-Return; nada do dono é fechado):'
    if tem foot; then
      foot >/dev/null 2>&1 &
      FOOT_PID=$!
      sleep 1.5
      txt "foot pid=$FOOT_PID"
    else
      txt '(foot ausente — o teste segue com as janelas que ja existem)'
      reg FALHA 'dock-ws-foot' 'foot ausente'
    fi
    _n1="$(bus_janelas)"
    txt "janelas no bus DEPOIS do foot: ${_n1:-?} (era ${_n0:-?} — o teste enxerga a janela nova)"
    txt ''
    txt 'a linha da mesa na mesa original (doctor — a presenca ativa conta as janelas NA mesa corrente):'
    doctor_mesa | san >>"$CORPO"
    foto 02-dock-ws1-janelas-abertas.png
    txt ''
    _total="$(ws_total)"
    txt "total de mesas (doctor): ${_total:-?}"
    if [ "${_total:-0}" -ge 2 ] && [ -n "${WS_SALVO:-}" ]; then
      txt 'passa para a mesa vizinha (elite-daemon desk right — o passo relativo, zero hardcode de numero):'
      run elite-daemon desk right
      sleep 0.8
      _vizinha="$(ws_atual)"
      txt "mesa corrente depois do passo: ${_vizinha:-?} (a original era $WS_SALVO)"
      txt 'a linha da mesa na mesa VIZINHA (doctor):'
      doctor_mesa | san >>"$CORPO"
      _n2="$(bus_janelas)"
      txt "janelas no bus na mesa vizinha: ${_n2:-?} (igual a ${_n1:-?} = a dock lista TUDO, nenhum filtro de mesa — o desenho v165/v173)"
      txt 'ultimas linhas do dock.log aqui (o que a dock sentiu da troca):'
      runc "tail -n 8 '$CACHE_ELITE/dock.log' 2>/dev/null; true"
      foto 03-dock-ws2-isolamento.png
      txt ''
      if [ "$INTERATIVO" -eq 1 ]; then
        guia 'CLIQUE no icone de uma janela que ficou na MESA ANTERIOR (ex.: o foot/terminal) na dock' 4
        sleep 1
        _depois="$(ws_atual)"
        txt "mesa corrente DEPOIS do clique no app da outra mesa: ${_depois:-?} (a original era $WS_SALVO — se voltou, o clique LEVA ate a janela: o Activate do v169 cruza mesas por design)"
        if [ -n "${_depois:-}" ] && [ "$_depois" = "$WS_SALVO" ] && [ "$_vizinha" != "$WS_SALVO" ]; then
          reg FALHA 'dock-clique-cruza-mesa' "o clique voltou para a mesa da janela (${_vizinha:-?} -> ${_depois:-?}) — comportamento de design v169: a dock lista TUDO e o clique cruza (prova na secao 15)"
        elif [ -n "${_depois:-}" ] && [ "$_depois" = "${_vizinha:-}" ]; then
          reg OK 'dock-clique-cruza-mesa' 'a mesa NAO mudou com o clique (comportamento diferente do relatado — investigar)'
        else
          reg FALHA 'dock-clique-cruza-mesa' "mesa inesperada depois do clique: ${_depois:-?} (esperava $WS_SALVO ou ${_vizinha:-?})"
        fi
      else
        txt '(modo automatico: o clique real precisa de maos — fica MANUAL_PENDENTE; a prova estatica do Activate v169 esta na secao 15 e o print 03 mostra a dock listando tudo na outra mesa)'
        reg MANUAL_PENDENTE 'dock-clique-cruza-mesa' 'rodar com --interativo e clicar no app da mesa anterior'
      fi
      txt ''
      txt 'voltando para a mesa inicial (o trap tambem garante):'
      run elite-daemon desk "$WS_SALVO"
    else
      txt '(sessao com uma mesa so ou doctor sem resposta — o teste de troca sai PULADO)'
      reg PULADO 'dock-ws-troca' 'uma mesa so ou doctor sem resposta'
    fi
  else
    txt '(elite-daemon/craft-audit ausentes ou bus mudo — teste PULADO)'
    reg PULADO 'dock-ws' 'sem elite-daemon/craft-audit ou bus mudo'
  fi

  # ── 5.2 GAVETA x ALT+TAB ────────────────────────────────────────────────
  sec 18 'TESTE VIVO: GAVETA (W-a) x ALT+TAB SOBRE O OVERLAY'
  txt 'a gaveta da casa: craft-apps -> setsid nwg-drawer -ovl (top, keyboard-mode EXCLUSIVE hardcoded upstream — ver secao 15). O A-Tab do rc.xml faz NextWindow + elite-daemon overlays, MAS a tecla NUNCA chega ao labwc enquanto o drawer segura o teclado.'
  if tem craft-apps; then
    txt ''
    txt 'abrindo a gaveta por comando (o mesmo caminho do W-a):'
    run craft-apps
    sleep 1.0
    txt "nwg-drawer vivo depois do comando: $(pgrep -xc nwg-drawer 2>/dev/null) processo(s) (pid $(pgrep -x nwg-drawer 2>/dev/null | tr '\n' ' '))"
    foto 07-gaveta-aplicativos-wina.png
    if [ "$INTERATIVO" -eq 1 ]; then
      guia 'SEGURE Alt+Tab apontando para uma janela aberta (ex.: Discord) e NAO solte — a gaveta fica aberta' 4
      foto 08-alttab-segurado-sobre-overlay.png 0.4
      printf '%s\n' '>> SOLTE o Alt+Tab AGORA' >&2
      sleep 1.2
      foto 09-pos-alttab-overlay-preso.png 0.2
      _vivo="$(pgrep -xc nwg-drawer 2>/dev/null)"; _vivo=${_vivo:-0}
      txt "nwg-drawer vivo DEPOIS de soltar o Alt+Tab: $_vivo processo(s)"
      if [ "$_vivo" -gt 0 ]; then
        reg FALHA 'alttab-overlay-preso' "o overlay segue vivo depois de soltar (pid $(pgrep -x nwg-drawer | tr '\n' ' ')) — o EXCLUSIVE come o A-Tab antes do labwc (as portas honestas: Esc/app/mouse)"
      else
        reg OK 'alttab-overlay-preso' 'o overlay desceu sozinho ao soltar'
      fi
    else
      txt '(modo automatico: segurar Alt+Tab precisa de maos — 08/09 ficam MANUAL_PENDENTE; a prova estatica da secao 15 + o print 07 seguem valendo)'
      reg MANUAL_PENDENTE 08-alttab-segurado-sobre-overlay.png 'rodar com --interativo'
      reg MANUAL_PENDENTE 09-pos-alttab-overlay-preso.png 'rodar com --interativo'
    fi
    txt ''
    txt 'fechando a gaveta pelo fecho universal (elite-daemon overlays):'
    run elite-daemon overlays
    sleep 0.6
    txt "nwg-drawer depois do fecho: $(pgrep -xc nwg-drawer 2>/dev/null) processo(s) (0 = desceu limpo)"
    _resto="$(pgrep -xc nwg-drawer 2>/dev/null)"; _resto=${_resto:-0}
    if [ "$_resto" -eq 0 ]; then
      reg OK 'gaveta-fecho-universal' 'o elite-daemon overlays desceu o drawer'
    else
      reg FALHA 'gaveta-fecho-universal' 'o drawer sobreviveu ao fecho'
    fi
  else
    txt '(craft-apps ausente — teste PULADO)'
    reg PULADO 'gaveta' 'craft-apps ausente'
  fi

  # ── 5.3 SWAYNC / DND SOAK ───────────────────────────────────────────────
  sec 19 'TESTE VIVO: SWAYNC / DND SOAK E NOTIFICACOES SINTETICAS'
  if tem swaync-client; then
    txt "DND salvo no inicio: ${DND_SALVO:-?}"
    txt ''
    txt 'latencia do toggle (o -d TOGGLE + o -D GET confirmando — medido em ms):'
    _antes="$(dnd_ler)"
    _t0="$(date +%s%3N)"
    swaync-client -d >/dev/null 2>&1
    _espera=0
    while [ "$(dnd_ler)" = "$_antes" ] && [ "$_espera" -lt 40 ]; do
      sleep 0.05
      _espera=$((_espera + 1))
    done
    _t1="$(date +%s%3N)"
    txt "toggle refletiu no GET em $((_t1 - _t0)) ms (estado agora: $(dnd_ler))"
    swaync-client -d >/dev/null 2>&1  # volta ao estado salvo
    sleep 0.3
    txt ''
    txt "SOAK 1 — DND OFF por ${DND_SOAK}s (atravessa o ciclo de 30s da barra — se algo virar sozinho, aparece aqui):"
    dnd_set false
    foto 00-desktop-limpo-dnd-off.png
    _desvio=0; _i=0
    while [ "$_i" -lt "$DND_SOAK" ]; do
      _am="$(dnd_ler)"
      printf '  t+%02ds %s\n' "$_i" "${_am:-sem-resposta}" >>"$CORPO"
      [ "${_am:-}" != "false" ] && _desvio=$((_desvio + 1))
      sleep 5; _i=$((_i + 5))
    done
    if [ "$_desvio" -eq 0 ]; then reg OK 'dnd-soak-off' "estavel em ${DND_SOAK}s"; else reg FALHA 'dnd-soak-off' "$_desvio amostras fora do false (vira sozinho?)"; fi
    txt ''
    txt "SOAK 2 — DND ON por ${DND_SOAK}s:"
    dnd_set true
    foto 01-desktop-dnd-on.png
    _desvio=0; _i=0
    while [ "$_i" -lt "$DND_SOAK" ]; do
      _am="$(dnd_ler)"
      printf '  t+%02ds %s\n' "$_i" "${_am:-sem-resposta}" >>"$CORPO"
      [ "${_am:-}" != "true" ] && _desvio=$((_desvio + 1))
      sleep 5; _i=$((_i + 5))
    done
    if [ "$_desvio" -eq 0 ]; then reg OK 'dnd-soak-on' "estavel em ${DND_SOAK}s"; else reg FALHA 'dnd-soak-on' "$_desvio amostras fora do true (vira sozinho?)"; fi
    txt ''
    txt 'notificacoes sinteticas (low/normal/critical — texto generico da auditoria, app-name elite-audit):'
    dnd_set false
    ( sleep 3; notify-send -a elite-audit -u low      'Auditoria: prioridade baixa' 'sintetica 1/3' >/dev/null 2>&1
      sleep 1; notify-send -a elite-audit -u normal   'Auditoria: prioridade normal' 'sintetica 2/3' >/dev/null 2>&1
      sleep 1; notify-send -a elite-audit -u critical 'Auditoria: prioridade critica' 'sintetica 3/3' >/dev/null 2>&1 ) &
    _audit_pid=$!
    txt 'monitor dbus de 6s (SO app_name/urgency/member — corpo de notificacao real jamais entra):'
    runc "timeout 6 dbus-monitor --session \"interface='org.freedesktop.Notifications'\" 2>/dev/null | grep -E 'app_name|urgency|member=' | sort | uniq -c | head -n 20; true"
    wait "$_audit_pid" 2>/dev/null
    txt ''
    txt 'abrindo a central (swaync-client -t -sw — o mesmo gesto do clique direito do relogio):'
    swaync-client -t -sw >/dev/null 2>&1
    PANEL_ABERTO=1
    foto 05-swaync-aberto-notifs-sinteticas.png 0.9
    dnd_set true
    foto 06-swaync-aberto-dnd-on.png 0.5
    txt 'fechando a central e limpando as sinteticas:'
    swaync-client -t -sw >/dev/null 2>&1
    PANEL_ABERTO=0
    if [ -n "$SC_CLOSEALL" ]; then
      swaync-client "$SC_CLOSEALL" >/dev/null 2>&1
      reg OK 'notifs-sinteticas' '3 enviadas, central aberta/fechada, close-all executado'
    else
      reg OK 'notifs-sinteticas' '3 enviadas, central aberta/fechada (close-all indisponivel nesta versao do swaync-client)'
    fi
    txt 'ultimas linhas do bar.log (a lua do DND re-vestindo pelo subscribe):'
    runc "tail -n 12 '$CACHE_ELITE/bar.log' 2>/dev/null; true"
  else
    txt '(swaync-client ausente — teste PULADO)'
    reg PULADO 'swaync-dnd' 'swaync-client ausente'
  fi

  # ── 5.4 SIGUSR2 DA DOCK ─────────────────────────────────────────────────
  sec 20 'TESTE VIVO: SIGUSR2 DA DOCK (A RELEITURA DA PELE)'
  if pgrep -x craft-dock-rs >/dev/null 2>&1; then
    _marcador="$(wc -l <"$CACHE_ELITE/dock.log" 2>/dev/null || printf 0)"
    txt "linhas do dock.log antes do USR2: $_marcador"
    pkill -USR2 -x craft-dock-rs
    sleep 1.2
    txt 'linhas NOVAS do dock.log depois do USR2 (a releitura da pele — erros aqui seriam regressao):'
    runc "tail -n +$((_marcador + 1)) '$CACHE_ELITE/dock.log' 2>/dev/null | tail -n 20; true"
    if pgrep -x craft-dock-rs >/dev/null 2>&1; then
      reg OK 'dock-usr2' 'a dock sobreviveu ao USR2 (log acima)'
    else
      reg FALHA 'dock-usr2' 'a dock MORREU com o USR2 (regressao!)'
    fi
  else
    txt '(craft-dock-rs nao esta no ar — teste PULADO)'
    reg PULADO 'dock-usr2' 'dock fora do ar'
  fi

  # ── 5.5 OSD DE VOLUME ───────────────────────────────────────────────────
  sec 21 'TESTE VIVO: OSD DE VOLUME (elite-select vol — o gesto REAL)'
  if tem elite-select && tem wpctl; then
    txt "volume salvo: ${VOL_SALVO:-?} mudo: $MUTE_SALVO"
    _t0="$(date +%s%3N)"
    elite-select vol lower >/dev/null 2>&1
    _t1="$(date +%s%3N)"
    txt "elite-select vol lower executado em $((_t1 - _t0)) ms; estado do sink agora: $(vol_ler)"
    foto 12-osd-volume.png 0.35
    elite-select vol raise >/dev/null 2>&1
    txt "depois do raise: $(vol_ler)"
    elite-select vol mute >/dev/null 2>&1
    txt "depois do mute: $(vol_ler)"
    txt '(o trap devolve o volume e o mudo exatos do inicio)'
    reg OK 'osd-volume' 'gestos lower/raise/mute executados (sink vivo no wpctl status da secao 9)'
  else
    txt '(elite-select/wpctl ausentes — teste PULADO)'
    reg PULADO 'osd-volume' 'elite-select ou wpctl ausente'
  fi

  # ── 5.6 CICLO DE OVERLAYS/POPOVERS ──────────────────────────────────────
  sec 22 'TESTE VIVO: CICLO DE OVERLAYS/POPOVERS (ABRE -> PROVA -> FECHA)'
  _overlay_fecha() { # _overlay_fecha <rotulo> <pgrep-alvo>
    elite-daemon overlays >/dev/null 2>&1
    sleep 0.6
    _n="$(pgrep -xc "$2" 2>/dev/null)"; _n=${_n:-0}
    txt "-> depois do fecho universal: $1 processes=$(_n) pidfile=$( [ -f "$RUNTIME/elite/craft-popover.pid" ] && printf 'presente' || printf 'ausente' )"
    if [ "$_n" -eq 0 ]; then reg OK "overlay-$1" 'abriu e desceu limpo pelo fecho universal'
    else reg FALHA "overlay-$1" "sobreviveu ao fecho ($_n vivos)"; fi
  }
  txt 'A) menu de projecao (craft-display-switch menu — o W-p):'
  if tem craft-display-switch; then
    craft-display-switch menu >/dev/null 2>&1 &
    sleep 1.0
    txt "-> card vivo: $(pgrep -xc craft-portal-chooser 2>/dev/null); pidfile: $( [ -f "$RUNTIME/elite/craft-popover.pid" ] && cat "$RUNTIME/elite/craft-popover.pid" || printf ausente )"
    foto 10-menu-projecao.png
    _overlay_fecha projecao craft-portal-chooser
  else
    reg PULADO 'overlay-projecao' 'craft-display-switch ausente'
  fi
  txt ''
  txt 'B) wdisplays (janela comum — abre e fecha pelo pid NOSSO):'
  if tem wdisplays; then
    wdisplays >/dev/null 2>&1 &
    WD_PID=$!
    sleep 1.5
    txt "-> wdisplays pid=$WD_PID"
    foto 13-wdisplays.png
    kill "$WD_PID" >/dev/null 2>&1
    wait "$WD_PID" 2>/dev/null
    WD_PID=""
    reg OK 'overlay-wdisplays' 'abriu, capturou e fechou pelo pid proprio'
  else
    reg PULADO 'overlay-wdisplays' 'wdisplays ausente'
  fi
  txt ''
  txt 'C) agenda/calendario (so por clique no relogio da barra — sem comando na casa):'
  if [ "$INTERATIVO" -eq 1 ]; then
    guia 'CLIQUE com o botao ESQUERDO no RELOGIO da barra (a agenda abre em popover)' 4
    foto 04-agenda-calendario.png 0.5
    guia 'pressione ESC para fechar a agenda' 3
    elite-daemon overlays >/dev/null 2>&1
    reg OK 'overlay-agenda' 'capturada no modo interativo'
  else
    reg MANUAL_PENDENTE 04-agenda-calendario.png 'sem comando nativo — rodar com --interativo e clicar no relogio'
  fi
  txt ''
  txt 'D) menu de sessao/energia da barra (so por clique no botao de energia — o craft-logout NUNCA roda nesta auditoria):'
  if [ "$INTERATIVO" -eq 1 ]; then
    guia 'CLIQUE no botao de ENERGIA (o ultimo a direita) da barra — o menu Sessao e energia abre; NAO clique em nenhuma acao dele' 4
    foto 11-menu-energia-suspensao.png 0.5
    guia 'pressione ESC para fechar o menu de energia' 3
    elite-daemon overlays >/dev/null 2>&1
    reg OK 'overlay-energia' 'capturado no modo interativo (nenhuma acao executada)'
  else
    reg MANUAL_PENDENTE 11-menu-energia-suspensao.png 'sem comando nativo (craft-logout e DESTRUTIVO) — rodar com --interativo'
  fi
  txt ''
  txt 'E) tooltip da barra em hover:'
  if [ "$INTERATIVO" -eq 1 ]; then
    guia 'PASSE e MANTENHA o mouse sobre o botao de AUDIO (alto-falante) da barra' 5
    foto 14-tooltip-barra-hover.png 0.3
    reg OK 'tooltip-hover' 'capturado no modo interativo'
  else
    reg MANUAL_PENDENTE 14-tooltip-barra-hover.png 'hover precisa de maos — rodar com --interativo'
  fi

  # ── recortes em zoom (a geometria nasce do PROPRIO png — zero hardcode) ─
  sec 23 'RECORTES EM ZOOM (crops/)'
  zoom "$PRINTS/00-desktop-limpo-dnd-off.png" "$CROPS/crop-barra-centro-dnd-off.png" 30 0 40 72 3
  zoom "$PRINTS/01-desktop-dnd-on.png"        "$CROPS/crop-barra-centro-dnd-on.png"  30 0 40 72 3
  zoom "$PRINTS/00-desktop-limpo-dnd-off.png" "$CROPS/crop-barra-direita.png"        60 0 40 72 3
  zoom "$PRINTS/02-dock-ws1-janelas-abertas.png" "$CROPS/crop-dock-ws1.png" 0 -96 100 96 2
  zoom "$PRINTS/03-dock-ws2-isolamento.png"      "$CROPS/crop-dock-ws2.png" 0 -96 100 96 2
  if [ -f "$PRINTS/09-pos-alttab-overlay-preso.png" ]; then
    zoom "$PRINTS/09-pos-alttab-overlay-preso.png" "$CROPS/crop-alttab-pos-soltar.png" 25 15 50 140 2
  else
    reg PULADO crop-alttab-pos-soltar.png 'print 09 so existe no modo --interativo'
  fi
fi

# ═══════════════════════════════════════════════════════════════════════════
# ENCERRAMENTO — texto unificado, manifesto, zip, limpeza
# ═══════════════════════════════════════════════════════════════════════════
sec 24 'ERROS DE CAPTURA (grim/zoom — vazio = tudo limpo)'
san <"$ERROS" >>"$CORPO"
sec 25 'REGISTRO DE STATUS COMPLETO (o espelho do MANIFESTO)'
san <"$STATUS" >>"$CORPO"

_fim="$(date '+%Y-%m-%d %H:%M:%S %z')"
_versao="$(pacman -Q elite-system 2>/dev/null || printf 'elite-system: ?')"
_commit=""
if [ -n "$REPO" ] && tem git; then
  _commit="$(git -C "$REPO" rev-parse HEAD 2>/dev/null || printf '')"
fi
# o grep -c imprime 0 E sai 1 quando nada casa — o fallback duplicaria
# ("0\n0"): contagem pura, o vazio vira 0 na hora de vestir
_ok="$(grep -c '^OK' "$STATUS" 2>/dev/null)"; _ok=${_ok:-0}
_falha="$(grep -c '^FALHA' "$STATUS" 2>/dev/null)"; _falha=${_falha:-0}
_pulado="$(grep -c '^PULADO' "$STATUS" 2>/dev/null)"; _pulado=${_pulado:-0}
_manual="$(grep -c '^MANUAL_PENDENTE' "$STATUS" 2>/dev/null)"; _manual=${_manual:-0}
_modo='automatico (vivo)'
[ "$INTERATIVO" -eq 1 ] && _modo='INTERATIVO (vivo + capturas guiadas)'
[ "$VIVO" -ne 1 ] && _modo='--sem-vivo (somente leitura)'

{
  printf '%s\n' '════════════════════════════════════════════════════════════'
  printf '%s\n' 'AUDITORIA-178 COMPLETA — archcraft-elite'
  printf '%s\n' '════════════════════════════════════════════════════════════'
  printf '%s\n' "gerado: $_fim (inicio: $TEMPO_INICIO)"
  printf '%s\n' "versao instalada: $_versao"
  if [ -n "$_commit" ]; then printf '%s\n' "commit do repo lido: $_commit"; else printf '%s\n' 'commit do repo lido: (sem repo no chao)'; fi
  printf '%s\n' "kernel: $(uname -r)"
  printf '%s\n' "modo: $_modo"
  printf '%s\n' ''
  printf '%s\n' "RESUMO: OK=$_ok FALHA=$_falha PULADO=$_pulado MANUAL_PENDENTE=$_manual"
  printf '%s\n' ''
  printf '%s\n' 'INDICE:'
  cat "$INDICE"
  printf '%s\n' ''
  printf '%s\n' '(as secoes usam o delimitador === SECAO N: TITULO ===)'
} >"$TMP/cabecalho.txt"

cat "$TMP/cabecalho.txt" "$CORPO" >"$SAIDA_TXT"

# ── MANIFESTO do zip ────────────────────────────────────────────────────────
{
  printf '%s\n' 'MANIFESTO — auditoria-178-imagens'
  printf '%s\n' "gerado: $_fim"
  printf '%s\n' "versao: $_versao"
  if [ -n "$_commit" ]; then printf '%s\n' "commit: $_commit"; fi
  printf '%s\n' "kernel: $(uname -r)"
  printf '%s\n' "modo: $_modo"
  printf '%s\n' ''
  printf '%s\n' 'TABELA DE STATUS (OK / FALHA / PULADO / MANUAL_PENDENTE):'
  printf '%s\n' 'status item    detalhe'
  cat "$STATUS"
  printf '%s\n' ''
  printf '%s\n' "CONTAGEM: OK=$_ok FALHA=$_falha PULADO=$_pulado MANUAL_PENDENTE=$_manual"
  printf '%s\n' ''
  printf '%s\n' 'TAMANHOS:'
  ( cd "$TMP" && find prints crops -type f -printf '%s  %p\n' 2>/dev/null | sort -k2 ) | san
  printf '%s\n' ''
  printf '%s\n' 'SHA256:'
  ( cd "$TMP" && sha256sum prints/* crops/* 2>/dev/null ) | san
} >"$TMP/MANIFESTO.txt"

# ── zip (preferindo zip; fallback python3 -m zipfile como FERRAMENTA — ──────
#   zero codigo python embutido: e o modulo executado como programa)
_zip_ok=0
if tem zip; then
  ( cd "$TMP" && zip -r -q "$SAIDA_ZIP" MANIFESTO.txt prints crops ) && _zip_ok=1
elif tem python3; then
  ( cd "$TMP" && python3 -m zipfile -c "$SAIDA_ZIP" MANIFESTO.txt prints crops ) && _zip_ok=1
fi

printf '\n'
if [ "$_zip_ok" -eq 1 ]; then
  printf '%s\n' '════ AUDITORIA FEITA ════'
  printf '%s\n' "texto: $SAIDA_TXT ($(stat -c '%s bytes' "$SAIDA_TXT" 2>/dev/null))"
  printf '%s\n' "imagens: $SAIDA_ZIP ($(stat -c '%s bytes' "$SAIDA_ZIP" 2>/dev/null))"
  printf '%s\n' "status: OK=$_ok FALHA=$_falha PULADO=$_pulado MANUAL_PENDENTE=$_manual"
  rm -rf "$TMP"
else
  printf '%s\n' 'ERRO: o zip nao foi criado (sem zip e sem python3?) — os arquivos crus ficaram em:' >&2
  printf '%s\n' "$TMP" >&2
  printf '%s\n' "texto parcial: $SAIDA_TXT" >&2
fi
exit 0
