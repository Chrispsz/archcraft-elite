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

### v164 — as mesas reais na dock, o controle na porta e o boot sub-1.4s de verdade

**Commits:** `fcda05f` (tabela autoritativa + isolamento estrito + flock +
clipboard -auth) · `9e9b421` (uaccess + BlueZ + Agent1 + Flatpak) · `e1c4702`
(GRUB do cache + craft-update síncrono + tap bsdtar + rádio fora da fila +
aspas WirePlumber) · Commit 4 (esta fila) · Commit 5 (release bump 164).

**Juiz:** `dump-profundo-v164.txt` (o roteiro de sempre: mesas/dock,
clipboard, controles + udev ACL, GRUB, loja, xarchiver.tap, boot, journal).

| # | Entrega | Commit | Critério objetivo no dump |
|---|---------|--------|---------------------------|
| 1 | **A dock da mesa certa** (tabela autoritativa Toplevel→Mesa + isolamento estrito `win.desk == active_desk` + cinto `janela-desk`) | `fcda05f` | §3: Super+S move a janela e a TAG dela (a dock de outra mesa NÃO a acende); o clique no pin sem janela na mesa atual LANÇA nova instância (nunca o activate que puxa o viewport de volta); a janela MINIMIZADA na mesa corrente restaura pelo toggle; zero meia-luz `.outra-mesa` |
| 2 | **UMA pílula em qualquer reexec** (flock da própria dock em `dock-instance.lock`) | `fcda05f` | §3: durante o craft-update/reexec, `pgrep -x craft-dock-rs` conta **1** processo e UMA janela layer-shell na tela; o dock.log narra a irmã encerrada quando ela existir |
| 3 | **O controle Bluetooth na porta** (uaccess udev + UserspaceHID/ClassicBondedOnly + Agent1 NoInputNoOutput + Flatpak --device=all) | `9e9b421` | §6: `getfacl /dev/input/js0` com `user:<dono>:rw-`; os `/dev/hidraw*` do 8BitDo com ACL do dono; o controle CONECTA e o `/dev/input/js*` nasce na mesma sessão; ZERO `Rejected connection from !bonded device` e ZERO `Authentication attempt without agent` no journal |
| 4 | **O clipboard X11 sem hang** (`-auth` do cmdline do Xwayland + stdio nulo na escrita) | `fcda05f` | §4: Teste A (`wl-copy → xclip`) com esperado == obtido DENTRO da janela de 0.5s; o Teste B idem; zero FALHA_OU_TIMEOUT |
| 5 | **O tema GRUB ORIGINAL de volta** (bsdtar do cache + worker da fronteira) | `e1c4702` | §2: `/boot/grub/themes/archcraft/theme.txt` PRESENTE; `elite-grub-theme --check` com o original vivo; `GRUB_THEME` apontando o theme.txt do /boot |
| 6 | **O craft-update síncrono** (a fila pós-transação conclui ANTES do reboot) | `e1c4702` | §1/§7: `pacman -Q yay reflector rate-mirrors` → NADA; `pacman -Q cachyos-mirrorlist` PRESENTE (a fila vestiu antes do reboot — o contador da dose fecha sem mortos no meio) |
| 7 | **O xarchiver.tap dono das duas gramáticas pelo bsdtar** | `e1c4702` | §5: 2-args extrai NO diretório corrente com a cura (700/600 e o arquivo interno EXISTE); 3-args idem no destino declarado |
| 8 | **O boot sub-1.4s e o journal calado de vez** (iwd fora da fila + aspas SPA-JSON do WirePlumber 0.5) | `e1c4702` | §8: `systemd-analyze` com graphical.target **< 1.40s** e o `iwd.service` FORA do caminho crítico (o rádio é evento do udev); ZERO `Failed to get percentage from UPower` no journal do desktop |
| 9 | **A CI mensal dedicada** (iso-monthly.yml) | v163 Commit 4 | A run do dia 1 dispara sozinha com a porteira verde ANTES do build; a prerelease `iso-mensal-AAAA-MM` publica com o selo sha256 e retenção de 2 |

---

## COMPROVADO_BANCADA (1.0-163)

**O juiz:** `dump-profundo-v163.txt` — as cinco entregas cujo critério o dump
assinou NA BANCADA (as refutadas do mesmo dump voltam à fila acima, curadas
nos commits da v164):

| # | Entrega v163 | O que o dump provou |
|---|--------------|---------------------|
| 1a | **Os selos da sysinit fora do caminho crítico** (ldconfig/update-done no worker pós-db.lck) | §8: `graphical.target @1.520s` com a cadeia crítica passando por `boot-efi.mount → tmpfiles → update-utmp → dbus-broker → basic` — o `ldconfig.service` e o `systemd-update-done.service` FORA da cadeia (a parte que faltava, o iwd +88ms, é a cura v164 — item 8 acima) |
| 3 | **O sinal Wi-Fi pelo D-Bus do iwd** (zero WEXT) | §1/§8: nenhum `wireless extensions` no kernel log do rig 1.0-163 — o aviso de era sumiu do dmesg e o RSSI mora no D-Bus do iwd |
| 5a | **O lstopo oculto da gaveta** (a cerca hwloc) | §7: `/usr/local/share/applications/lstopo.desktop` e `lstopo-no-graphics.desktop` com `NoDisplay=true` — o 'Hardware Locality' fora do menu |
| 5b | **O resíduo do gearlever colhido** | §7: `it.mijorus.gearlever.desktop` AUSENTE dos três endereços (`~/.local/share/applications`, export `--user`, export `--system`) |
| 5c | **A Loja no caminho real do cachyos-pi.conf** (re-assinado na 1.0-163) | §7: `mode=dark`, `theme=catppuccin-mocha`, `[aur]/[flatpak]/[appimage] enabled=true` e `Aur_Tool_Name=paru` no `~/.config/CachyOS/cachyos-pi.conf` |

**As refutadas do mesmo dump (voltam à fila v164, com dono):** a dock que
voltava para a Mesa 1 (§3 — a tabela autoritativa de `fcda05f`), o Teste A do
clipboard morto (§4 — o `-auth` do cmdline), o tema GRUB ausente (§2 — o
bsdtar do cache), a fila de pacotes morta pelo reboot (§1/§7 — o
craft-update síncrono), o tap das duas gramáticas (§5 — o bsdtar primário),
o boot 1.520s com o iwd na fila (§8 — o rádio evento do udev) e o warning do
UPower no journal (§8 — as aspas SPA-JSON do WirePlumber 0.5).

---

## COMPROVADO_BANCADA (1.0-162)

**O juiz:** `dump-profundo-v162.txt` — as cinco entregas cujo critério o dump
assinou NA BANCADA (as outras sete foram REFUTADAS pelo mesmo dump e foram
curadas nos commits da v163):

| # | Entrega v162 | O que o dump provou |
|---|--------------|---------------------|
| 2 | **Super+P sempre responsivo** | §2/§7: o menu abre com a tela principal ativa, os quatro modos com o aviso de tela única — nenhuma queixa no dump |
| 3 | **A fila de pacotes que executa** | §1: `pacman -Q paru xclip octopi cachyos-rate-mirrors` PRESENTES; `yay`/`gearlever` AUSENTES dos rigs (o resíduo do lançador e o mirrorlist faltante são as curas v163 — itens 5 acima) |
| 4 | **A Loja no caminho real** | §6: o `~/.config/CachyOS/cachyos-pi.conf` vestiu `mode=dark`, `theme=catppuccin-mocha`, os três `[aur]/[flatpak]/[appimage] enabled=true`; o settings.conf de era AUSENTE |
| 10 | **O instalado nasce limpo** | Instalação nova sem calamares/liveuser/`/etc/calamares`/`/abif-master` — nenhuma queixa no dump |
| 12 | **A CI endurecida** | As runs do push da v162 verdes com `RUSTFLAGS=-D dead_code -D unused_imports` no papel do job |

---

## CURA_PENDENTE

(nada — as refutações do dump-profundo-v163 foram curadas nos commits
`fcda05f`/`9e9b421`/`e1c4702` da v164 e voltam à fila AGUARDANDO_BANCADA
acima com o critério novo; sintomas frescos da bancada entram aqui com o
commit da cura nomeado)

---

## A gramática da fila

- `AGUARDANDO_BANCADA` — aprovado pela porteira, esperando o rig.
- `COMPROVADO_BANCADA` — o dump mostrou o critério; a entrada vira história
  (com a dose que a assinou entre parênteses).
- `CURA_PENDENTE` — a bancada refutou; o sintoma é nomeado e a cura vira
  commit (a fila nunca apaga um sintoma sem cura).
