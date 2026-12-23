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

### v170.6 — A DOSE DA PILHA DO DONO (o roteiro único pós-upgrade: 6 testes)

**Commit:** a dose única da v170.6 (o modo estado dos popovers com o
`--aplica`/`--rele`/`--termina` + os verbos do molde no CLI (`manter on|off`,
`suspender N`, `estado`, `aplica-sink`, `modo`) + a pilha de overlays no FIO +
o botão de Projeção da barra com visibilidade dinâmica pelo `BusMsg::Outputs`
+ a cerca polkit do gamemode com o NO explícito (cpu/procsys REAIS — a 170.5
deixou o cpu-helper vivo) + o retaggeio do gesto nativo no `aprende` + a
reconciliação do `desk=None` + o backoff do resume + o retry do SEGUIDOR F35
+ a impressão do chão do recover (o duplo DP-2 do pós-unlock morre) + o
craft-dump com a perícia do SIGSEGV e a telemetria do BT + o carimbo
170.5→170.6).

**Juiz:** as mãos do dono no rig + o `craft-dump` NOVO da dose (as seções de
crashes e de BT falam na bancada) + `busctl` para os nomes do fio. O roteiro
abaixo é ÚNICO e cobre TUDO que mudou (a 170.5 segue na fila dela, abaixo).

| # | Teste único | O que o rig precisa mostrar (critério objetivo) |
|---|-------------|--------------------------------------------------|
| 1 | **O cartão de energia não fecha no estado** | abrir o cartão (W-p do cardápio/XF86PowerOff → o cardápio; ou `craft-idle menu`): clicar `Bloqueio 15` → `grep LOCK_MIN ~/.config/elite/idle.conf` veste 15 NA HORA, a **marca ativa anda para o 15 DENTRO do cartão** e **a folha PERMANECE de pé**; clicar `Manter acordado` → `idle.conf` veste `MANTER=1` + `PREV_*` + degraus 0/0/0 e o interruptor re-renderiza; clicar `Bloquear` → a folha FECHA e o foco volta à janela de antes (nunca à barra); `Esc` fecha limpo sem alterar nada |
| 2 | **A troca de sink não fecha + a cerceta anda** | folha do áudio (botão da barra/esquerdo ou `elite-select audio-out`): clicar no sink não-padrão → `pactl get-default-sink` veste o NOVO, os streams migram (`pactl list sink-inputs`) e a **folha continua de pé com a cerceta no sink CONFIRMADO**; matar o fone no meio e clicar nele → a cerceta VOLTA ao padrão real (a mentira nunca veste); Alt+Tab com a folha aberta → a folha desce e o teclado cai na janela alvo |
| 3 | **O botão de Projeção veste a visibilidade dinâmica** | desktop com SÓ o DP-2: o botão NÃO está na barra (`W-p` e o menu.xml seguem abrindo a folha); conectar/ligar a segunda tela → o botão **APARECE sozinho** (zero polling: o quadro `Outputs` do fio veste); clicar nele → a folha abre; `Estender telas` aplica, a cerceta veste `estender` e a folha continua; `Configurar Telas (wdisplays)` FECHA e abre o app |
| 4 | **A cerca do gamemode sem senha e sem briga** | `gamemoderun /bin/true` (ou abrir um jogo): NENHUMA janela de senha do polkit; `journalctl -b | grep pkexec` NÃO mostra `Executing command ... /usr/lib/gamemode/cpugovctl` nem `procsysctl` após a dose; `cat /sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference` segue no par do elite-power (zero EPP preso em performance); a bancada fecha o byte-exato da `.policy`: `pacman -Qo /usr/share/polkit-1/actions/ | grep -i gamemode` + ler os `action id` dela (o NO pelos quatro nomes cobre o que existir) |
| 5 | **A dock mapeia o gesto nativo e o arranque** | mover uma janela por A-Space → menu da janela → "Send to desktop" (o gesto FORA do cinto) → trocar para essa mesa e focar: a bolinha da dock NÃO mente (o retaggeio do `aprende` veste); reiniciar o daemon no boot com janelas já abertas na mesa corrente: TODAS nascem com mesa certa (a reconciliação do primeiro done); clique numa janela de outra mesa na dock: troca para a mesa dela e foca sem duplicar |
| 6 | **O wake limpo e o papel da dose** | dormir/despertar (ou destravar o hyprlock ~2min depois do wake): `tail ~/.cache/elite/display.log` mostra **UM ciclo recover** do wake e NO pós-unlock OU `o ciclo correu há Ns e o chão é o MESMO` (o dedupe) OU um ciclo só com chão mudado — **zero duplo off→on idêntico**; `tail ~/.cache/elite/audio.log` mostra a linha de resume NOMEADA (default intacto / TROCA / zero-sinks após 6s); rodar o `craft-dump` novo: a seção de crashes lista `coredumpctl --since` + o `info` curto (Signal/Executable/3 frames) dos últimos SE houver, e a seção de BT lista os pareados + o journal do bluetoothd (a desconexão do Pro Controller fala aqui — o próximo dump fecha o réu) |

**Nota honesta da bancada (as duas portas que o sandbox não pode julgar):**
(a) a `.policy` real do gamemode 1.8.2 — o teste 4 fecha o byte-exato;
(b) `udevadm test $(udevadm info -q path -n /dev/input/js0)` re-prova o RUN
do uaccess com o `$$` da 170.5 (a forma está de pé por gramática — o journal
do erro 170.4 provou o parser estrito; o `craft-dump` imprime a seção
`RUN DOLAR` limpa).

### v170.5 — a estabilização do dump pós-170.4 (os 5 P0 do dump + os 3 de uso real + os drifts)

**Commit:** a dose única da v170.5 (UnInhibit da spec + $$h no RUN do
uaccess + dmenu do portal + a cerca do gamemode/gamepad + o censo com
recuo tolerado + o anel das janelas enumeradas + o protocolo minúsculo
do cartão + as saídas nomeadas do resume + o gparted fora do APPS_DENY +
o skel do lock pelo mestre + o pacote root:polkitd + o sensors.conf fora
do rastreamento + o craft-dump com as caudas/cgls/juízo do $ + o
carimbo 170.4→170.5).

**Juiz:** as mãos do dono no rig (os popovers são GTK4 + layer-shell) +
`udevadm verify`/`udevadm test` nas regras + o `craft-dump` NOVO (com o
juízo `=== RUN DOLAR ===` e as caudas display/audio/idle/lock) quando a
bancada pedir + `busctl --user introspect org.freedesktop.ScreenSaver
/org/freedesktop/ScreenSaver` (a prova do nome da spec).

| # | Entrega | Critério objetivo no rig |
|---|---------|--------------------------|
| 1 | **UnInhibit da spec** | `busctl --user introspect org.freedesktop.ScreenSaver /org/freedesktop/ScreenSaver` (e `/ScreenSaver`) mostra `.UnInhibit` com o I MAIÚSCULO; uma sessão de vídeo no Firefox + `gamemoded -t`: o journal NÃO repete `Unknown method 'UnInhibit'` e o cookie de teste desce |
| 2 | **A regra uaccess inteira de pé** | `udevadm test $(udevadm info -q path -n /dev/input/js0) 2>&1` NÃO mostra `invalid substitution type`; plugada de joystick sem irmão hidraw: zero erro do RUN; o `craft-dump` imprime `=== RUN DOLAR: nenhuma regra com $ cru no valor ===` |
| 3 | **O portal veste dmenu** | pedido de compartilhamento (OBS/navegador): abre o craft-portal-chooser da casa (zero `wofi: comando não encontrado` no journal); `cat ~/.config/xdg-desktop-portal-wlr/config` veste `chooser_type=dmenu` (a migração v1705 com o backup `.bak-elite-v1705`) |
| 4 | **A cerca do gamemode** | abrir o foot (o cliente do GameMode): o journal NÃO repete `cpugovctl set performance` via pkexec; `pacman -Qkk elite-system` sem o `GID incorreto` do polkit; `disable_splitlock=1` no /etc/gamemode.ini |
| 5 | **A cerca do gamepad** | conectar o Pro Controller no BT: o journal do daemon NÃO narra "o perfil veste Economy/bateria"; `cat /sys/class/power_supply/*/scope` do controle = `Device` e o sysfs da CPU segue no par do perfil vigente |
| 6 | **EPP coerente pós-jogo** | jogar/`gamemoded -t` e sair: `cat /sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference` volta ao par do perfil (balance_performance no balanceado) — nunca `performance` preso com governor powersave |
| 7 | **O menu de projeção abre** | W-p com o DP-2 aceso: o seletor de projeção ABRE (zero "nenhuma tela ligada"); `tail ~/.cache/elite/display.log` mostra a abertura e a linha honesta do censo quando a tela não fala |
| 8 | **O protocolo minúsculo do cartão** | clicar `Bloqueio 15` no cartão de energia: `grep LOCK_MIN ~/.config/elite/idle.conf` veste 15 NA HORA; reabrir o cartão: a marca ativa anda para o 15; `bash -x craft-idle menu` NÃO cai no `*)` |
| 9 | **Teclado da folha + clique-fora** | abrir o cartão POR ATALHO e usar setas/Enter SEM clicar antes (o Exclusive veste); clicar na barra com a folha aberta: a folha desce (o is-active apanha) |
| 10 | **A dock mapeia as abertas** | abrir foobar2000 (Wine) + um app em outra mesa + restart da dock/bar: TODOS aparecem na pílula (fixados com bolinha, não-fixados com botão); o clique foca sem duplicar |
| 11 | **Workspaces na dock** | mover janela por `elite-daemon janela-desk N` e pelo gesto nativo: o indicador segue o protocolo enquanto visível; minimizada de outra mesa = meia-luz pela tag (as lacunas de tag de arranque ficam nomeadas — o critério é o comportamento descrito no release §P1.7) |
| 12 | **O resume nomeado** | dormir/despertar: `tail ~/.cache/elite/audio.log` mostra a linha de resume (default intacto, TROCA, OU a linha nova "o pactl não respondeu em 60s"/"zero sinks" — zero silêncio); o display.log mostra UM recover por S3 (o duplo com janela vencida segue monitorado) |
| 13 | **GParted visível na gaveta** | abrir a gaveta (W-f): o GParted LISTA; lançar da gaveta abre pela rota craft-root-gui (a senha do polkit, a janela vestida); o craft-apps NÃO re-escreve NoDisplay (o skel e o override da casa são a fonte) |
| 14 | **O skel do lock alinhado** | `cmp /etc/skel/.config/hypr/hyprlock.conf /usr/local/share/elite/hyprlock/hyprlock.conf` → idênticos (a migração v1705_skel_lock com o backup `.bak-elite-v1705`); usuário novo nasce na pele v8 |
| 15 | **O craft-dump da dose** | rodar o craft-dump novo: as caudas display/audio/idle/lock presentes, a seção `RUN DOLAR` limpa, o `systemd-cgls --user-unit=elite-daemon.service` listando os fios reais (a perícia do TasksCurrent=72 fecha) |

### v170.4 — os popovers nativos dos 4 menus rápidos, os dois arremates e o teclado que solta o palco — os popovers nativos dos 4 menus rápidos, os dois arremates e o teclado que solta o palco

**Commit:** a dose única da v170.4 (o modo `--popover lista|energia` no
craft-portal-chooser + os 4 menus rápidos vestindo a folha + o Manter
acordado com memória no papel + a barra sem teclado quando ociosa + o
guard `if-fi` no RUN do uaccess + a colheita do logout no UID da sessão +
o tutorial morto dos buscadores + o carimbo 170.3→170.4).

**Juiz:** as mãos do dono no rig (a folha é GTK4 + layer-shell — o
sandbox não a desenha) + `udevadm verify` nas regras (a validação
equivalente foi o parser de aspas/escape) + o `dump-*` quando a bancada
pedir.

| # | Entrega | Critério objetivo no rig |
|---|---------|--------------------------|
| 1 | **A folha ancorada à top bar** | W-p / XF86PowerOff / craft-idle menu / elite-select audio-out: o card nasce rente ABAIXO da barra, CENTRADO no eixo horizontal, sem cobrir a faixa; em nenhum cenário o card nasce no centro da tela |
| 2 | **Zero busca/contador/tutorial** | os 4 menus: NENHUM campo de filtro, NENHUM contador `0/N`, NENHUM texto de tutorial, NENHUM scroll — TODAS as opções fixas visíveis de uma vez |
| 3 | **Clique fora fecha no instante** | folha aberta + clique em qualquer janela/papel de parede: a folha desce NO MESMO instante (o pano da camada Top apanha) e o clique NÃO abre janela alheia por cima |
| 4 | **O toggle do mesmo gesto** | o mesmo atalho acionado com a folha aberta FECHA (exit 0 sem nova janela — o pidfile `craft-popover.pid`); atalho DIFERENTE substitui na hora |
| 5 | **Esc não altera nada** | cartão de energia aberto: `Esc` fecha e o `idle.conf` fica byte-a-byte igual; clique fora idem |
| 6 | **Foco no ativo + keynav da lei** | audio-out: o foco inicial veste a linha do sink padrão (acento); cartão de energia: `↑/↓/Tab` troca linha, `←/→` muda valor, Enter escolhe o focado, e o foco inicial cai no valor ativo da Tela |
| 7 | **Manter acordado com memória** | degraus 10/5/30 → ligar o manter: `idle.conf` veste `MANTER=1` + `PREV_*=10/5/30` + degraus `0/0/0`; desligar: os três voltam EXATAMENTE; `craft-idle status` narra com a cerceta `✓` |
| 8 | **Um gesto = uma mudança na hora** | cada clique no cartão grava o degrau e o `elite-daemon idle` reseta os timers NO MESMO instante (sem relogin, sem esperar ciclo) |
| 9 | **O teclado solta o palco** | folha aberta → clicar numa janela de fundo: o teclado dela FUNCIONA no primeiro instante; a barra clicada nunca rouba o Backspace (faixa ociosa = `KeyboardMode::None` — conferir no `WAYLAND_DEBUG`/comportamento) |
| 10 | **O guard if-fi do uaccess** | plugadas repetidas de joystick SEM irmão hidraw: o journal do udevd NÃO registra falha do `RUN{program}` (nenhum exit 1 espúrio do `/bin/sh -c`) |
| 11 | **A colheita do logout no UID** | rig multiusuário (o vizinho com firefox vivo): o Encerrar Sessão da casa NÃO espera os 4s de teto pelo processo alheio e NÃO o mata — a colheita é só do UID da sessão |
| 12 | **A pele da diretriz** | a folha veste #181825 translúcido, borda #262637 1px, raio 20px, acento #a855f7 no ativo, perigo #f38ba8 no Desligar/Reiniciar, fonte Iosevka e ícones SOMENTE `-symbolic` monocromáticos (zero emoji colorido) |
| 13 | **Os buscadores sem tutorial** | craft-apps/rollback/loja: o campo de filtro NÃO ensina "Enter escolhe, Esc cancela" — a dica é só "Digite para filtrar" |

### v170.3 — o BT/uaccess sem glob morto, o destino vivo do áudio, o skel sem lixo e o teto do coredump

**Commit:** a dose única da v170.3 (a cerca `0005:057e/2dc8` espelhada +
o loop POSIX no `RUN{program}` + a auditoria BT sem martelo + o
`destino_vivo`/`sink_vivo` do áudio + o `ignore_empty_input` do
hyprlock + a colheita dos `.bak-elite-v153-*` do skel + o drop-in do
coredump no pacote + o portal na vassoura do logout + o carimbo
170.2→170.3).

**Juiz:** as mãos do dono + `udevadm verify` nas regras (o sandbox não
o tem — a validação equivalente foi o parser de aspas/escape byte a
byte) + o journal da dose (as linhas `v170.3 skel:`) + o
`scripts/dump-*` quando a bancada pedir.

| # | Entrega | Critério objetivo no rig |
|---|---------|--------------------------|
| 1 | **A cerca 0005 espelhada** | `udevadm verify /etc/udev/rules.d/60-elite-hardware-uaccess.rules` SEM erro; controle Nintendo/8BitDo em modo wireless: `getfacl /dev/hidraw*` do controle veste o `user:rw-` do dono do seat |
| 2 | **O loop POSIX do RUN** | um clone USB de joystick de vendor exótico: `udevadm test-builtin uaccess` corre nos hidraw IRMÃOS reais (o journal do udev mostra o builtin por caminho — nunca um pathname `hidraw*` literal) |
| 3 | **Nenhum uaccess indevido** | teclado/mouse/microfone comuns: `getfacl` dos hidraw deles SEM ACL do usuário (só `root:input`) — a cerca é vendor/cerca-0005/joystick |
| 4 | **Sem loop de reset BT** | 30 min com device não-pareado visível (`Bonded: no`): ZERO ciclo `disconnect→connect` no journal; o ruído `GattProfile1.Release` segue documentado como upstream (sem policy da casa aberta) |
| 5 | **O destino vivo do áudio** | tocar vídeo → tirar o fone BT e escolher OUTRA saída no elite-select no MESMO segundo: a recusa é voz honesta ("já não está viva") ou o move com o destino re-provado — nunca o default casado no fantasma nem crash |
| 6 | **O hyprlock calado** | lock → Enter com o campo VAZIO: nenhuma tentativa de PAM, nenhuma linha no journal do pam, nenhum fail_text desenhado |
| 7 | **O skel sem lixo** | `ls /etc/skel/.config/labwc/*.bak-elite-*` → NADA (os 14 colhidos na dose); a 2ª dose em sequência: zero linha `v170.3 skel:` nova no log (idempotente) e nenhum backup datado re-nascendo |
| 8 | **O teto do coredump** | `systemd-analyze cat-config systemd/coredump.conf` mostra os 3 knobs da casa; `/var/lib/systemd/coredump` `du -sh` ≤ 512M após provocar cores |
| 9 | **O logout leva o portal** | Encerrar sessão: após o login seguinte, `pgrep -a xdg-desktop-por` mostra o portal DO login novo (nada órfão da sessão anterior); nenhum `zombie` de portal no `ps` |

### v170.2 — a energia sob o dono único, o par coerente, o resume sem dupla off→on e o resume-usb sem martelo

**Commit:** a dose única da v170.2 (o gamemode.ini ASCII mínimo + o
dono único do sysfs documentado + o elite-power com alvos do chão e
par coerente + o flock com prazo + o resume-display com a escada do
áudio e o ciclo único + o resume-usb sem martelo global + o
display-switch desacoplado + o carimbo 170.1→170.2).

**Juiz:** as mãos do dono + o journal do wake (`elite-resume-*` no
journalctl -b) + `gamemoded -t` sem `error on line 1`.

| # | Entrega | Critério objetivo no rig |
|---|---------|--------------------------|
| 1 | **O gamemoded lê a config** | `gamemoded -t` SEM `error on line 1` (o teste interno do daemon passa); `grep -cE '^(desiredgov\|softrealtime\|apply_gpu_optimisations\|amd_performance_level\|gpu_device)=' /etc/gamemode.ini` = 0 |
| 2 | **O dono único no chão** | jogo ativo: `cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor` veste o alvo da LISTA (no amd-pstate-epp: powersave com EPP — NUNCA schedutil escrito na cara); `journalctl --user \| grep elite-power` nomeia o governor REAL; saída do jogo: o snapshot devolve os valores EXATOS (incl. o pp_power_profile_mode ativo de antes) |
| 3 | **O par coerente** | nenhum momento com CPU performance + GPU low: o log do elite-power sempre mostra o par da escada (performance/high, schedutil ou powersave/auto, powersave/low) |
| 4 | **O flock com prazo** | dois `elite-power modo` quase simultâneos: o segundo ESPERA e veste (ou fala o estouro com rc 1) — nunca rc 0 silencioso com o estado antigo |
| 5 | **O resume-display sadio** | wake escuro: UMA troca off→on no journal (o recover do craft-display — sem o pre-ciclo do wlopm); wake aceso: zero blink (--on direto); áudio: o log de transição SÓ quando o sink morreu (o sadio é silêncio; o sink BT volta SOZINHO após a graça) |
| 6 | **O resume-usb cirúrgico** | wake com tudo vivo: `USB intacto — zero rebind`; um morto: SÓ o controlador hospedeiro pagou (o log nomeia `rebind alvejado OK: <pci>`); NENHUM `martelo completo`/`reserva` no journal |
| 7 | **O btusb idempotente** | hci vivo no wake: `zero toque no btusb` no journal; hci morto: o re-assentamento cura e nomeia (ou o réu fica para o dump) |
| 8 | **O display-switch desacoplado** | W-p → Configurar Telas: o wdisplays abre num scope próprio (`systemd-cgls /user.slice` mostra `run-r…scope`); o seletor fecha e o wdisplays sobrevive |
| 9 | **O censo único** | `grep censo ~/.cache/elite/display.log` — cada gesto/hotplug registra UMA leitura do compositor (as 4-6 chamadas de era morrem) |

### v170.1 — o Proton opt-in, o veto morto, o portal dono e absoluto, o MangoHud discreto, o OptiScaler e o prazo do silêncio

**Commit:** a dose única da v170.1 (o `PROTON_ENABLE_WAYLAND` global sai
do environment do skel + a regra `steam_app_*` perde o veto de geometria
+ o GParted veste a gaveta + o portal tem dono e `chooser_cmd` absoluto
+ o mestre MangoHud discreto no skel + o CLI `elite-optiscaler` + o
prazo do silêncio do gamemoded no daemon + o carimbo 170→170.1).

**Juiz:** as mãos do dono + o journal da dose (as linhas `v170.1:`) +
`scripts/dump-v170.1.sh` quando a bancada pedir.

| # | Entrega | Critério objetivo no rig |
|---|---------|--------------------------|
| 1 | **O Proton opt-in por jogo** | `grep PROTON_ENABLE_WAYLAND ~/.config/labwc/environment` → VAZIO (backup `.bak-elite-v1701` ao lado); `PROTON_USE_NTSYNC=1` e `SDL_VIDEODRIVER` intactos; jogo Proton lançado SEM a var → mouse/teclado LIBRES no Alt+Tab e F11 sai da tela cheia; o MESMO jogo com `PROTON_ENABLE_WAYLAND=1 %command%` → o comportamento wayland dele segue disponível |
| 2 | **O nascimento em tela cheia segue** | o jogo Steam nasce fullscreen como sempre (a windowRule sem veto); depois de Alt+Tab: resolução in-game muda, sair da tela cheia pelo menu do próprio jogo FUNCIONA, W-f/F11 alternam |
| 3 | **O prazo do silêncio** | `systemctl --user stop gamemoded` com um jogo ativo (modo automático): em ≤30s o journal do daemon narra "o gamemoded não responde" e o modo devolve o chão (o ícone da barra apaga, o inibidor solta — `systemd-inhibit --list` sem o bloco do jogo); com a trava manual ON o modo NÃO cai |
| 4 | **O GParted na gaveta** | `grep NoDisplay ~/.local/share/applications/gparted.desktop` → VAZIO; o item GParted aparece na busca/gaveta e abre com o root vestido (craft-root-gui); o menu "Discos" segue igual |
| 5 | **O portal com dono e caminho exato** | `stat -c '%U:%a' ~/.config/xdg-desktop-portal-wlr/ ~/.config/xdg-desktop-portal-wlr/config` → dono real + `755`/`644`; `grep chooser_cmd ~/.config/xdg-desktop-portal-wlr/config` → `/usr/local/bin/craft-portal-chooser`; o pedido de tela (Google Meet/navegador) abre o seletor da CASA (nunca o "Select a source to share:" cru) e Esc/clique-fora fecha SEM teclado preso |
| 6 | **O MangoHud discreto** | `pacman -Q mangohud lib32-mangohud` → instalados; `~/.config/MangoHud/MangoHud.conf` com `no_display`; jogo SEM `MANGOHUD=1` → nada acende; com `MANGOHUD=1 %command%` → HUD OCULTO e Shift_R+F12 alterna o fps+frametime |
| 7 | **O OptiScaler opt-in (E136 auditado)** | `elite-optiscaler list` → os prefixos achados; `inject <prefixo> --fonte <release-extraída>` → o `dxgi.dll` no system32 do prefixo com o original em `dxgi.dll.elite-bak`; o jogo com `run PREFIXO --` veste o mod (o override é SÓ da partida); `remove` restaura o .dll original 1:1; NENHUM `WINEDLLOVERRIDES` no environment da sessão; NENHUM binário de terceiro no pacote (`pacman -Ql elite-system \| grep -i optiscaler` → só o wrapper) |
| 8 | **fuzzel/rofi/bemenu/mew** | `command -v fuzzel rofi bemenu mew` → NADA (pacotes ausentes); nenhuma config de launcher de era no $HOME |
| 9 | **libdisplay-info.so.3** | o relatório da perícia nomeado no journal da bancada (`grep -rl libdisplay-info.so.3 /usr/lib32/` + `pacman -Qo` do arquivo) — SEM symlink falso; após `pacman -Syu` o pedido de .so.3 some |

### v169 — a estabilização (o Modo Console sai, a dock sara, o menu renasce, o ScreenSaver tem dono)

**Commits:** o commit único da dose (a remoção do Modo Console + a dock ×
mesas pela régua da mesa viva + o menu da energia refeito + o screensaver +
o motor de sono único + o journal persistente + o drift do skel + o lib32 +
o BT + o dump v169 + o carimbo 169).

**Juiz:** `scripts/dump-v169-completo.sh` no rig + o journal do boot novo +
as mãos do dono (dock, menu, vídeo no navegador, controle).

| # | Entrega | Critério objetivo no rig |
|---|---------|--------------------------|
| 1 | **O Modo Console morto** | `pacman -Q elite-system` = 1.0-169; `ls /usr/local/bin/elite-bigpicture /usr/local/bin/elite-gamepad-trigger` → NENHUM; `grep -c bigpicture ~/.config/labwc/rc.xml ~/.config/labwc/menu.xml` = 0; o W-g está LIVRE (nada abre); o backup `.bak-elite-v169` ao lado |
| 2 | **A dock × as mesas** | app aberto em OUTRA mesa: meia-luz no indicador; clique nele → TROCA para a mesa da janela E foca; app minimizado na mesa corrente: bolinha CHEIA (não meia-luz); clique no app focado de outra mesa: LEVA (nunca minimiza); scroll no fundo da pílula troca a mesa; W-1..4 nativo |
| 3 | **O menu da energia** | `craft-idle menu`: o card com Tela/Bloqueio/Suspensão/Desativar (estado no rótulo, ícone próprio por linha); a segunda passada com ✓ no ativo; ESC fecha; **clique fora fecha na hora**; setas/Enter funcionam DEPOIS de clicar numa linha; a escolha vale SEM relogin (`craft-idle status` narra) |
| 4 | **O ScreenSaver com dono** | `gdbus call ... GetNameOwner org.freedesktop.ScreenSaver` → `:1.x` (o elite-daemon); vídeo no navegador em fullscreen → o lock NÃO cai; fechar a aba → a vigília volta a contar |
| 5 | **O motor de sono único** | `~/.cache/elite/idle.log`: as linhas `MOTOR:` nomeando os sonos do daemon; NENHUMA segunda suspensão na cara do lock; o contador da vigília pode congelar no 21/22 ticks MAS a linha MOTOR: explica (o freeze do S3) |
| 6 | **O journal persistente** | `ls /etc/systemd/journald.conf.d/` sem o volatile-storage.conf; `journalctl -b -1 -n 5` COM conteúdo; `journalctl --user -b -n 5` COM conteúdo |
| 7 | **O drift do skel sarado** | `diff /etc/skel/.config/labwc/environment ~/.config/labwc/environment` → só o XDG materializado; o autostart com o guard do chaveiro e o `!GameControllerWakelock`; `gsettings get org.blueman.general plugin-list` contém `'!GameControllerWakelock'` SEM relogin |
| 8 | **O craft-game status** | UMA linha `perfil de energia balanced` (a linha solta morreu) |
| 9 | **O par 32-bit** | com Steam (flatpak ou pacote) + multilib: `pacman -Q lib32-gamemode lib32-mangohud` → instalados pela dose |
| 10 | **O BT sem discoverable eterno** | `bluetoothctl show` → DiscoverableTimeout: 0x000000b4 (180s); o Pro Controller reconecta pós-reboot/suspensão como sempre |
| 11 | **O reconfigure confirmado** | `/var/log/elite-post-upgrade.log`: a primeira linha nomeia o elite-system 1.0-169 INSTALADO; a linha `reconfigure CONFIRMADO` (ou o honesto nomeado); o aviso `craft-rice correu ... sem reconfigure confirmado` NÃO volta |

### v168 — os itens que SOBREVIVERAM à morte do Modo Console (o resto da dose seguiu de pé)

**Juiz:** o mesmo dump-v169 (as seções 10 do script cobrem todos).

| # | Entrega | Critério objetivo no rig |
|---|---------|--------------------------|
| 1 | **O rádio sem grito no boot** | `journalctl -b -g 'Invalid key|Could not chase'` → ZERO das regras elite |
| 2 | **O BT sem ciclo e sem applet** | ZERO `USB disconnect` fora do resume; `systemctl --user is-enabled blueman-applet.service` = masked; o blueman-manager (W-S-b) abre |
| 3 | **O chaveiro único** | `journalctl -b | grep -c 'already initialized'` = 0 |
| 4 | **O fuzzel colhido** | `pacman -Q fuzzel` → não instalado; `~/.cache/elite/fuzzel-flags` ausente |
| 5 | **O drift do XAUTHORITY** | `grep XAUTHORITY ~/.config/labwc/autostart` presente |
| 6 | **O hidraw endurecido** | ACL do controle viva; dongles de teclado/mouse/mic SEM user ACL |

| # | Entrega | Critério objetivo no rig |
|---|---------|--------------------------|
| 1 | **O rádio sem grito no boot** | `journalctl -b -p err..warning | grep -E "Invalid key|Could not chase"` → ZERO linhas das regras elite; `udevadm test $(udevadm info -q path /sys/class/net/wlan0) 2>&1 | grep SYSTEMD_WANTS` mostra o iwd puxado |
| 2 | **O BT sem ciclo e sem applet** | `journalctl -b | grep -c 'usb 1-5: USB disconnect'` = 0 fora do resume/toggle; `gsettings get org.blueman.general plugin-list` contém `'!GameControllerWakelock'`; `systemctl --user is-enabled blueman-applet.service` = masked; abrir o blueman-manager (W-S-b) segue funcionando |
| 3 | **O chaveiro único** | `journalctl -b \| grep -c 'already initialized'` = 0 |
| 4 | **O fuzzel colhido e o 32-bit** | após a dose + craft-update: `pacman -Q fuzzel` → não instalado; `~/.cache/elite/fuzzel-flags` ausente; `pacman -Q lib32-gamemode lib32-mangohud` → instalados (com Steam + multilib) |
| 5 | **O drift do autostart** | `grep XAUTHORITY ~/.config/labwc/autostart` → presente (com o backup `.bak-elite-v168` ao lado); um cliente X11 por unit --user abre sem `Authorization required` |
| 6 | **O Modo Console (auto)** | menu/W-g/.desktop: o gamescope abre FULLSCREEN na resolução corrente; `cat ~/.local/state/elite/bigpicture.log` narra monitor+W/H/Hz+VRR; sair do BP devolve a sessão e o perfil (`elite-power restore` no log) |
| 7 | **O fallback forçado** | `BACKEND=gamescope` com `gamescope` renomeado/quebrado → o aviso `notify-send` + o gamepadui nativo abre no MESMO gesto (o log nomeia a queda) |
| 8 | **O CLOSE_STEAM_ON_EXIT** | com a Steam JÁ aberta: sair do modo NÃO desce a Steam (o download segue); com ela fechada: desce limpa |
| 9 | **O inibidor de idle** | com o Modo Console aberto: `systemd-inhibit --list` mostra `Elite · Modo Console` (idle:lock); o lockscreen não veste no meio da sessão |
| 10 | **O gatilho do controle** | com o elite-daemon vivo: `journalctl --user -f` + segurar o Home 2s → o Modo Console sobe; soltar antes de 2s → nada; com `wineserver`/jogo vivo → o log nomeia a cerca; com o Modo já de pé → o log nomeia o lockfile; hotplug: conectar o controle DEPOIS do login e repetir |
| 11 | **O gatilho desligável** | `GAMEPAD_TRIGGER="0"` no `~/.config/elite/bigpicture.conf` + relogin → `journalctl --user | grep estacionado` |
| 12 | **O hidraw endurecido** | `getfacl /dev/input/event<N>` (controle) → `user:<dono>:rw`; `getfacl /dev/hidraw<N>` do teclado/mouse/mic → SEM user ACL; o do controle (USB e BT) → COM ACL |
| 13 | **A dock × as mesas** | scroll no FUNDO da dock (entre os ícones) troca a mesa (o dock.log narra o DeskStep); scroll NO ícone alterna as janelas do app; app com janela em outra mesa: meia-luz no indicador; clique nele: troca PARA a mesa da janela e foca; W-1..4 segue nativo |
| 14 | **O W-g e a windowRule** | W-g abre o Modo Console; a janela do gamescope nasce fullscreen sem taskbar |

### v167 — a dose do dump complementar (o rádio, o VRR, a trava e a pauta)

**Commits:** o commit único da dose (o modprobe do btusb + a regra das
interfaces + a negação do blueman + a restituição do tumbler + a colheita do
launcher de era + o VRR do dono + a trava da dose + a pauta + o XAUTHORITY +
o hotplug + a simetria do GRUB + carimbo 167).

**Juiz:** `dump-complementar-v166.txt` + o journal do boot novo (o roteiro
de sempre: rádio, blueman, VRR, dose, seletor).

| # | Entrega | Critério objetivo no rig |
|---|---------|--------------------------|
| 1 | **O rádio Bluetooth para de cair** | após o reboot da dose: ZERO `usb 1-5: USB disconnect` no `journalctl -b` (o ciclo de 6-23s do dump); `cat /sys/module/btusb/parameters/enable_autosuspend` → `N`; `bluetoothctl info ED:25:F0:0E:B7:A4` segue `Connected: yes` |
| 2 | **O blueman sem o plugin X11** | ZERO `Failed to start plugin GameControllerWakelock` no journal da sessão; `gsettings get org.blueman.general plugin-list` contém `'!GameControllerWakelock'` |
| 3 | **O tumbler restituído** | com o tumbler instalado: `/etc/xdg/tumbler/tumbler.rc` PRESENTE e idêntico ao mestre (`cmp` com `/usr/local/share/elite/tumbler/tumbler.rc`) e ZERO `tumbler: ... (No such file or directory)` no `pacman -Qkk tumbler` |
| 4 | **O launcher de era colhido** | `pacman -Q fuzzel` → "error: package 'fuzzel' was not found"; `~/.cache/elite/fuzzel-flags` AUSENTE após o `craft-clean` |
| 5 | **O VRR do dono sobrevive** | com `adaptive:enabled` no `~/.config/elite/displays.conf`: após relogin, `wlr-randr` mostra `Adaptive Sync: enabled` na saída marcada; após sair do modo de jogo, o VRR segue ligado |
| 6 | **A trava da dose** | duas doses simultâneas (o botão da barra + o `elite-update` do terminal): a segunda NOMEIA a dose em curso (ou adia em silêncio na porta automática) e NENHUM `failed to get lock` do pacman aparece no `/var/log/elite-update.log` |
| 7 | **A pauta (o seletor de lista)** | `craft-portal-chooser --help` nomeia `--pauta`; `craft-portal-chooser --dmenu` → `argumento desconhecido` (exit 2); W-p/elite-select abrem a janela e o segundo acionamento FECHA a viva (toggle) |
| 8 | **O X11 pelo XAUTHORITY** | um cliente X11 via unit --user/D-Bus abre sem `Authorization required`; `systemctl --user show-environment` lista `XAUTHORITY` quando o compositor o veste |
| 9 | **O hotplug pergunta** | plugar uma segunda tela DESLIGADA: o seletor de projeção aparece com o título `Projeção — <saída> chegou` |
| 10 | **O GRUB simétrico** | no tema de emergência: `grep -E 'top|height' /usr/local/share/elite/grub-fallback/theme.txt` → `top = 30%` + `height = 40%` |

### v166 — o hotfix do conflito de ficheiros (o bluez é o dono do /etc/bluetooth)

**Commits:** o commit único do hotfix (o pacote sai do `/etc` de terceiros +
os mestres + o applier nos dois workers + E57 na ISO + carimbo 166).

**Juiz:** o `sudo pacman -Syu` do rig (a bancada é a testemunha — a
transação INTEIRA que a 1.0-165 abortou fecha na 1.0-166).

| # | Entrega | Critério objetivo no rig |
|---|---------|--------------------------|
| 1 | **O -Syu fecha INTEIRO** (o conflito de propriedade morre) | `sudo pacman -Syu` conclui SEM `error: failed to commit transaction (conflicting files)` — o `elite-system: /etc/bluetooth/{input,main}.conf existe no sistema de arquivos (pertence a bluez)` não volta |
| 2 | **A propriedade é do bluez** (o banco do pacman com UM dono por caminho) | `pacman -Qo /etc/bluetooth/input.conf /etc/bluetooth/main.conf` → owned by **bluez** (nunca elite-system); `pacman -Ql elite-system \| grep bluetooth` lista SÓ mestres em `/usr/local/share/elite/bluetooth/` |
| 3 | **As chaves vestem sobre o arquivo vivo** (a cura vale no rig) | `grep -E '^(UserspaceHID\|ClassicBondedOnly\|IdleTimeout)' /etc/bluetooth/input.conf` com as três chaves da casa; `grep -E '^(FastConnectable\|AutoEnable\|ReconnectAttempts\|ReconnectIntervals)' /etc/bluetooth/main.conf` com as quatro (FastConnectable sob `[General]`, as outras sob `[Policy]`); o journal da dose carrega `v166: as chaves ... RE-VESTIRAM sobre o arquivo vivo do bluez` |
| 4 | **O tumbler.rc veste sobre o vivo** (sem ficheiro sem dono) | com o tumbler instalado: `diff /usr/local/share/elite/tumbler/tumbler.rc /etc/xdg/tumbler/tumbler.rc` → idênticos + o `.bak-elite` ao lado; sem o tumbler: `/etc/xdg/tumbler/tumbler.rc` AUSENTE (nunca nascido sem dono) |
| 5 | **O update do bluez re-veste** (o re-gatilho natural) | após um `-Syu` que renove o bluez: as chaves da casa seguem no `/etc/bluetooth/*` (o hook da transação re-vestiu) e as `.pacnew` do bluez ficam ao lado do conteúdo preservado |
| 6 | **O bluetooth segue funcional** (o hotfix não quebra a cura v164/v165) | o HB200/8BitDo pareados reconectam SEM nova autorização (`Trusted: yes`); zero `Failed to suspend device, error -110` no journal |

### v165 — o clique que focaliza, o clipboard por evento, o bluetooth empacotado e o GRUB que nunca fica sem tema

**Commits:** `c9699a3` (dock/mesas/daemon + autostart-mestre empacotado) ·
`501a7c6` (clipboard Wayland orientado a evento) · `970c1ee` (bluetooth/udev
empacotado + Trusted + blueman de uma voz) · `3bd075c` (iwd sem contradição +
worker stderr real + debloat LC_ALL=C + vkcube + GRUB auto-curativo) ·
`86df9ab` (UPower pela porta do D-Bus + wireplumber do dono + cinto GDK na
dock + carimbo 165).

**Juiz:** `dump-unificado-v164.txt` (o roteiro de sempre: mesas/dock,
clipboard, controles + udev ACL, GRUB, boot, journal).

| # | Entrega | Commit | Critério objetivo no dump |
|---|---------|--------|---------------------------|
| 1 | **O clique esquerdo focaliza/alterna** (todas as janelas abertas do app; nova instância só por meio/Shift+clique/menu) | `c9699a3` | §2: com janela viva do app em QUALQUER mesa, o clique esquerdo FOCALIZA/restaura (nunca abre a 2ª instância); a janela minimizada restaura pelo toggle; zero item "Focar janela em outra mesa" |
| 2 | **A mesa sem corrida dupla** (o `Execute elite-daemon desk` fora dos binds de troca) | `c9699a3` | §1: ZERO clientes novos `elite-daemon-desk` no bars.log durante W-1..4/brackets/scroll; o `grep 'elite-daemon desk' ~/.config/labwc/rc.xml` do rig vivo vem VAZIO (a migração `v165_mesa_protocolo` vestiu) |
| 3 | **O clipboard por evento** (a sonda xclip morta inteira) | `501a7c6` | §5: ZERO linhas de sonda xclip (200ms/1s) no bars.log e no journal; `wl-copy` seguido de `wl-paste` devolve o texto; o journal NÃO carrega `Error: target TARGETS not available`; `pgrep -f 'wl-paste.*--watch'` conta 1 no login e 0 após o logout |
| 4 | **O Bluetooth na porta de verdade** (uaccess/vendor + IdleTimeout=0 + Trusted + autosuspend morto) | `970c1ee` | §6: o HB200 e o 8BitDo reconectam SEM nova autorização (`Trusted: yes` no `bluetoothctl info`); ZERO `Rejected connection from !bonded`; o journal NÃO carrega `Failed to suspend device, error -110` nem `command 0x0405 tx timeout`; uma única instância do blueman-tray (zero crash-loop) e zero `Only X11 platform is supported` |
| 5 | **O iwd sem contradição** (fora do enable incondicional do E200) | `3bd075c` | §4: após a dose completa, `/etc/systemd/system/multi-user.target.wants/iwd.service` NÃO existe; `systemd-analyze` mantém graphical.target < 1.40s; o Wi-Fi religa no boot pelo puxão do udev (regra 61-elite-radio) |
| 6 | **O worker honesto** (stderr real do pacman + fila sem o pacote inexistente) | `3bd075c` | §3: a dose NÃO tenta `game-devices-udev`; o `cachyos-mirrorlist 27-1` instala (ou o papel nomeia o stderr REAL da recusa); o debloat não reclama de `qt5-virtualkeyboard`/`rate-mirrors` (Required By lido em LC_ALL=C); `pacman -Q vkcube` — N/A (o bin segue no vulkan-tools) e os lançadores `vkcube*.desktop` ficam fora do menu |
| 7 | **O GRUB que nunca fica sem tema** (auto-reinstalação + fallback embutido) | `3bd075c` | §2: `/boot/grub/themes/archcraft/theme.txt` PRESENTE após a dose (o worker `elite-grub-restaura` reinstalou FORA do db.lck); sem cache/rede, o fallback `grub-fallback/theme.txt` veste (fundo sólido, `.pf2` 24/32) — o boot JAMAIS fica sem tema |
| 8 | **O UPower sem aviso** (ativação D-Bus no ExecStartPre) | `86df9ab` | §7: ZERO `Failed to get percentage from UPower` no journal da sessão; `systemctl status upower.service` segue WITHOUT a fila do boot (a ativação é sob demanda na porta da sessão); o drop-in `/etc/systemd/user/wireplumber.service.d/51-elite-upower.conf` presente e o fantasma `51-elite-desktop.conf` AUSENTE |
| 9 | **O wireplumber do dono** (propriedade do `~/.config/wireplumber`) | `86df9ab` | §7: `stat -c '%u:%g' ~/.config/wireplumber` devolve o uid:gid do usuário (nunca `0:0`); o heal de sessão loga `wireplumber: ... devolvido ao dono` quando corrige |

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
