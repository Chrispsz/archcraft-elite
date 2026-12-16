# VERIFY-QUEUE — A fila de verificação na bancada do dono

**O que é isto:** a fila viva das entregas que a porteira (a suíte de contratos
do repo) já aprovou NA ÁRVORE mas que ainda precisam do veredito da BANCADA
REAL — o rig do dono, onde o hardware, o compositor e a rede respondem de
verdade. Cada entrada nomeia os arquivos tocados e os **critérios objetivos**
que o dump da bancada precisa mostrar. Quando o critério é cumprido, a entrada
muda para `COMPROVADO_BANCADA`; quando a bancada refuta, vira `CURA_PENDENTE`
com o sintoma nomeado.

**O juiz de cada entrada:** o `dump-profundo` da dose correspondente (o mesmo
roteiro da bancada: `elite-simula-e-dump` no repo é o gêmeo controlado; o dump
do rig é a verdade).

---

## AGUARDANDO_BANCADA

### v163 — o fechamento geral pós-dump v162 (as sete evidências, cada cura com dono)

**Commits:** `6aefdad` (mesas/ponte/sinal) · `398c222` (GRUB/gaveta/pacotes/tap) ·
`4acae0f` (boot/WirePlumber) · Commit 4 (iso-monthly/VERIFY-QUEUE) · Commit 5
(release bump 163).

**Juiz:** `dump-profundo-v163.txt` (o roteiro de sempre: workspaces, clipboard,
sinal, GRUB, gaveta/loja, xarchiver.tap, boot, journal).

| # | Entrega | Commit | Critério objetivo no dump |
|---|---------|--------|---------------------------|
| 1 | **A mesa com o gesto NATIVO** (GoToDesktop no rc.xml + dock isolada por mesa) | `6aefdad` | §1: Super+2/3/4 move a TELA e o papel `desk` juntos; W-S-<n> move a janela SEM mover o viewport; o clique no pin lança na mesa corrente; a dock só acende janelas da mesa ativa |
| 2 | **A ponte de clipboard viva na janela de 0.5s** (DISPLAY/XAUTHORITY dinâmicos + sonda 200ms) | `6aefdad` | §2: Testes A/B (`ELITE_WL_TO_X11_*`/`ELITE_X11_TO_WL_*`) com esperado == obtido SEM relogin; o Ctrl+C no navegador vira Ctrl+V no app Xwayland no prazo |
| 3 | **O sinal Wi-Fi real pelo D-Bus do iwd** (zero WEXT, cache morto no evento) | `6aefdad` | §3: nenhum `wireless extensions` no dmesg; trocar para rede fraca muda o ícone NO evento; os degraus dBm casam a régua do iwgtk |
| 4 | **O tema GRUB ORIGINAL do Archcraft** (reinstalação garantida + sync /boot) | `398c222` | §4: `elite-grub-theme --check` com o original vivo; `/boot/grub/themes/archcraft/theme.txt` presente; `GRUB_THEME` apontando ele |
| 5 | **A gaveta e a Loja limpas** (lstopo oculto, resíduo gearlever colhido, erro 255 morto, trio redundante fora) | `398c222` | §5: `Hardware Locality` AUSENTE do menu; `it.mijorus.gearlever.desktop` ausente dos três endereços; a triagem de espelhos da Loja conclui sem erro 255; `pacman -Q yay reflector rate-mirrors` → nada |
| 6 | **O xarchiver.tap dono das duas gramáticas** | `398c222` | §6: `extract-here <arquivo>` extrai NO diretório corrente com a cura (700/600); o 3-args é SÍNCRONO (o arquivo interno existe no primeiro stat) |
| 7 | **O boot sub-1.4s e o journal calado** (selos no worker pós-db.lck, iwd/regdomain fora da fila, UPower calado no WirePlumber) | `4acae0f` | §7: `systemd-analyze` < 1.4s; ldconfig.service/update-done/iwd FORA do caminho crítico; zero `Failed to get percentage from UPower` no journal do desktop |
| 8 | **A CI mensal dedicada** (iso-monthly.yml) | Commit 4 | A run do dia 1 dispara sozinha com a porteira verde ANTES do build; a prerelease `iso-mensal-AAAA-MM` publica com o selo sha256 e retenção de 2 |

---

## COMPROVADO_BANCADA (1.0-162)

**O juiz:** `dump-profundo-v162.txt` — as cinco entregas cujo critério o dump
assinou NA BANCADA (as outras sete foram REFUTADAS pelo mesmo dump e voltam
à fila acima, curadas nos commits da v163):

| # | Entrega v162 | O que o dump provou |
|---|--------------|---------------------|
| 2 | **Super+P sempre responsivo** | §2/§7: o menu abre com a tela principal ativa, os quatro modos com o aviso de tela única — nenhuma queixa no dump |
| 3 | **A fila de pacotes que executa** | §1: `pacman -Q paru xclip octopi cachyos-rate-mirrors` PRESENTES; `yay`/`gearlever` AUSENTES dos rigs (o resíduo do lançador e o mirrorlist faltante são as curas v163 — itens 5 acima) |
| 4 | **A Loja no caminho real** | §6: o `~/.config/CachyOS/cachyos-pi.conf` vestiu `mode=dark`, `theme=catppuccin-mocha`, os três `[aur]/[flatpak]/[appimage] enabled=true`; o settings.conf de era AUSENTE |
| 10 | **O instalado nasce limpo** | Instalação nova sem calamares/liveuser/`/etc/calamares`/`/abif-master` — nenhuma queixa no dump |
| 12 | **A CI endurecida** | As runs do push da v162 verdes com `RUSTFLAGS=-D dead_code -D unused_imports` no papel do job |

---

## CURA_PENDENTE

(nada — as SETE refutações do dump-profundo-v162 foram curadas nos commits
`6aefdad`/`398c222`/`4acae0f` da v163 e voltam à fila AGUARDANDO_BANCADA
acima com o critério novo; sintomas frescos da bancada entram aqui com o
commit da cura nomeado)

---

## A gramática da fila

- `AGUARDANDO_BANCADA` — aprovado pela porteira, esperando o rig.
- `COMPROVADO_BANCADA` — o dump mostrou o critério; a entrada vira história
  (com a dose que a assinou entre parênteses).
- `CURA_PENDENTE` — a bancada refutou; o sintoma é nomeado e a cura vira
  commit (a fila nunca apaga um sintoma sem cura).
