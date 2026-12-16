# VERIFY-QUEUE — A fila de verificação na bancada do dono

**O que é isto:** a fila viva das entregas que a porteira (a suíte de contratos
do repo) já aprovou NA ÁRVORE mas que ainda precisam do veredito da BANCADA
REAL — o rig do dono, onde o hardware, o compositor e a rede respondem de
verdade. Cada entrada nomeia os arquivos tocados e os **critérios objetivos**
que o dump da bancada precisa mostrar. Quando o critério é cumprido, a entrada
muda para `VERIFICADO_BANCADA`; quando a bancada refuta, vira `CURA_PENDENTE`
com o sintoma nomeado.

**O juiz de cada entrada:** o `dump-profundo` da dose correspondente (o mesmo
roteiro da bancada: `elite-simula-e-dump` no repo é o gêmeo controlado; o dump
do rig é a verdade).

---

## AGUARDANDO_BANCADA

### v162 — a dose da mesa real, da loja no caminho verdadeiro e do instalado limpo

**Commits:** `38157e9` (daemon/dock/display/packages) · `187803a` (GRUB) ·
`1a72a0f` (boot) · `f9a3d6e` (notebook) · Commit 5 (cleanup/Calamares/CI) ·
Commit 6 (release bump 162).

**Juiz:** `dump-profundo-v162.txt` (o roteiro de sempre: workspaces, clipboard,
xarchiver.tap, loja, boot, notebook, inventário).

| # | Entrega | Arquivos tocados | Critério objetivo no dump |
|---|---|---|---|
| 1 | **A mesa real** (ext_workspace_manager_v1 com activate+commit) | `crates/elite-daemon/src/wayland.rs`, `workspace.rs`, `nucleo.rs` | §3: `desk atual: N` corresponde à mesa em uso; trocar mesa pela dock/OSD/menu troca o papel E a tela; a dock só acende janelas da mesa corrente |
| 2 | **Super+P sempre responsivo** (sem segunda tela) | `craft-display-switch`, `menu.xml` | §2/§7: o menu abre com a tela principal ativa no título, os quatro modos com o sufixo "sem segunda tela conectada", o aviso na cara de quem pede projeção |
| 3 | **A fila de pacotes que executa** (um-por-um + colheita yay/gearlever) | `elite-post-transaction`, `elite-post-upgrade` | §1: `pacman -Q paru xclip octopi cachyos-rate-mirrors` todos PRESENTES; `yay` e `gearlever` AUSENTES; `pacman -Qe` sem os dois de era |
| 4 | **A Loja no caminho real** (CachyOS/cachyos-pi.conf) | `etc/skel/.config/CachyOS/cachyos-pi.conf`, `elite-post-upgrade` (v162_loja_cachyos_pi) | §6: `~/.config/CachyOS/cachyos-pi.conf` com `mode=dark`, `theme=catppuccin-mocha`, `[aur]/[flatpak]/[appimage] enabled=true`; o settings.conf de era AUSENTE do chão |
| 5 | **O xarchiver.tap nas duas gramáticas** | `usr/local/lib/xfce4/thunar-archive-plugin/xarchiver.tap` | §5: extração do zip com pasta 0600/arquivo 0000 termina com permissões saneadas (755/644 ou melhor) NO destino |
| 6 | **O clipboard na mesma sessão** (ponte wl↔x11 + sonda 15s) | `crates/elite-daemon/src/clipboard.rs`, `main.rs` | §4: Testes A/B/C (`ELITE_WL_TO_X11_*`/`ELITE_X11_TO_WL_*`/`ELITE_PERSIST_*`) com o esperado == obtido SEM relogin |
| 7 | **O GRUB padrão limpo** (9-slice fora) | `elite-grub-theme`, build | §2: `elite-grub-theme --check` limpo; o tema archcraft-grub-theme original renderizando (zero 9-slice) |
| 8 | **O boot ~350ms mais leve** | units/systemd (ldconfig, plymouth-quit, rede paralela) | §9: `systemd-analyze` do rig com o caminho crítico menor que a foto v161; `systemctl --failed` vazio |
| 9 | **O notebook de verdade** (VRR opt-in, bateria %, brilho, touchpad, sinal) | `craft-bar-rs` (módulos), `elite-touchpad` | §9/§1: `wpctl status` + a barra com sinal Wi-Fi/BT real; bateria com percentual; o toggle VRR gravando em `displays.conf` |
| 10 | **O instalado nasce limpo** (limpeza no último passo do Calamares) | `elite-limpeza-live`, `elite-customize.sh` (E5g) | Instalação nova: `pacman -Q calamares` → não encontrado; `grep liveuser /etc/passwd` → vazio; `/etc/calamares` e `/abif-master` ausentes; sem `[Autologin] User=liveuser` no SDDM |
| 11 | **Zero órfãos na frente gráfica** | applications/ (gearlever.desktop, lwgtk.desktop, lstopo*), `craft-apps`, `build.sh` | §8: `pacman -Ql elite-system` SEM `it.mijorus.gearlever.desktop`, SEM `lwgtk.desktop`, SEM `lstopo*.desktop`; `flatpak list` sem `it.mijorus.gearlever` |
| 12 | **A CI endurecida** (código morto é erro de build) | `.github/workflows/tests.yml`, `build.yml` | As runs do push da v162 verdes com `RUSTFLAGS=-D dead_code -D unused_imports` no papel do job |

---

## VERIFICADO_BANCADA

(nada ainda — a v162 é a primeira dose da fila; as entradas sobem quando o
dump do rig assinar o critério)

---

## CURA_PENDENTE

(nada — a fila só nasce com a v162; sintomas da bancada entram aqui com o
commit da cura nomeado)

---

## A gramática da fila

- `AGUARDANDO_BANCADA` — aprovado pela porteira, esperando o rig.
- `VERIFICADO_BANCADA` — o dump mostrou o critério; a entrada vira história.
- `CURA_PENDENTE` — a bancada refutou; o sintoma é nomeado e a cura vira
  commit (a fila nunca apaga um sintoma sem cura).
