# FORMA FINAL — a régua permanente do archcraft-elite

> **Este documento é o gabarito de veto de TUDO que entra na casa.** Toda
> sessão, todo commit e toda dose futura se medem aqui antes de nascer.
> Conflito percebido entre este papel e qualquer outro: `AGENTS.md` decide
> (a constituição); a FORMA FINAL explica O PORQUÊ da forma e a guarda.
> Divergir exige justificativa escrita com prova — nunca silêncio.

## 1 · Essência e minimalismo

- **Orquestração cirúrgica e identidade visual em Rust** (`elite-system`,
  o pacote único da casa) sobre uma **base Arch/CachyOS enxuta**. A casa
  escreve o mínimo; o máximo vem de pacote maduro da comunidade.
- **Zero polling**: `0,0%` de CPU em repouso é lei medida. Tudo é
  orientado a eventos — `epoll`/`inotify`, `procfs`/`sysfs` por mudança,
  D-Bus via `zbus` (NameOwnerChanged, PropertiesChanged), Wayland nativo
  (`foreign-toplevel`, `layer-shell`, `ext-idle-notify`). Nenhum loop que
  pergunta "mudou?" — só quem escucha quando o kernel fala.
- **Zero Python residente** na sessão: nenhum interpretador vivo dormindo
  na RAM; Python de ferramenta roda e morre. **Pós-congelamento**, a
  manutenção se restringe a **chaves PGP e ISOs periódicas** — nenhuma
  feature nova, nenhum refactor cosmético.

## 2 · Arquitetura e isolamento de GTK4 no núcleo

- **`elite-daemon` (supervisor único via `bus.sock`) — 100% livre de
  GTK4/GDK.** O daemon é o motor de estado da sessão (MPRIS, rede,
  modos, vigília, mesas) e não carrega toolkit nenhum: alvo de memória
  fixa **< 10 MB RSS** (ideal 4–7 MB) e estabilidade de rocha. O
  **Modo de Jogo** é estado puro no daemon + toast `swaync` —
  **zero janela, zero binário** dedicado.
- **`craft-bar-rs` e `craft-dock-rs`** são as **superfícies layer-shell
  GTK4 finas** orientadas a push (o daemon manda, a superfície veste):
  **< 25 MB PSS cada** (descontando mapeamentos compartilhados
  Mesa/Vulkan medidos por `/proc/<pid>/smaps_rollup`). Gramática única
  de **3 gestos** (clique esquerdo/direito + scroll) em cada assento.
- **`craft-idle` e `craft-lock`** são **UI efêmera sob demanda**:
  nascem só ao acionar e morrem ao fechar — **`0 MB` em repouso**.

## 3 · Matriz fechada por domínio (ferramentas maduras da comunidade)

| Domínio | Ferramenta | Repo | Justificativa |
|---|---|---|---|
| **Núcleo** | `elite-system` (Rust) | [elite-local] | Orquestração e superfícies da casa. |
| **Kernel** | `linux-cachyos-bore` + `scx_lavd` (inativo) | CachyOS | E201: o BORE é o escalonador NATIVO no kernel (custo zero em userspace); o `scx-lavd` segue instalado mas INATIVO via `Condition` (o path `/sys/kernel/sched_ext`) — o boot nunca grita erro, o dono liga se quiser. |
| **Rede** | `iwd` + `systemd-networkd` + `systemd-resolved` + `iwgtk` (PINADO — Política A) | extra (base) + [elite-local] | E201: pilha 100% userspace do systemd, zero daemon de terceiro; o iwgtk é o ÚNICO build externo pinado da casa (tag + sha256 no CI, junto do elite-system) — a porta GUI é da casa, não promessa de repo de terceiro. |
| **Áudio / BT** | PipeWire + `pwvucontrol` · BlueZ + `blueman` | CachyOS / extra | Stacks padrão + GUIs sob demanda. |
| **Display / OSD / Notif** | `wdisplays` · `swayosd` · `swaync` | extra | Padrão wlroots/Wayland. |
| **Snapshots** | `snapper` + `btrfs-assistant` + `snap-pac` + `grub-btrfs` | extra | Substitui `timeshift` sem reescrever lógica Btrfs. |
| **Launcher / Terminal** | `nwg-drawer` + `fuzzel` · `foot` | extra | Wayland-nativos, zero-polling. |
| **Apps Base** | `papers` · `gnome-text-editor` · `mpv` · `imv` | extra | Leves e Wayland-nativos. |
| **Hardware / Jogos** | `coolercontrol` · `lact` · `gamemode` + `mangohud` + `gamescope` + `goverlay` | extra | Controle completo + stack de jogos. |
| **Navegador** | `firefox` | extra | **Decisão fechada:** aposenta build/CI externo de Brave. |
| **Pacotes / Partições** | `octopi` + `yay` · `gparted` | CachyOS / extra | GUI + AUR + particionamento via `craft-root-gui`. |
| **Polkit / Chaveiro** | `lxqt-policykit` · `craft-fix-keys` | extra / próprio | Qt6 leve + cura idempotente do keyring. |
| **Energia** | `logind` + `wake-guard` + `elite-power` (sysfs) | próprio | F5: perfis de energia e modo de jogo aplicados DIRETO no sysfs pelo daemon (zero `power-profiles-daemon`), inibidor logind por fd. |
| **Firewall** | `ufw` + `gufw` | extra | **Reversão consciente de E14:** netfilter no kernel, `0 MB` RAM. |
| **Impressora / Scanner** | — (sob demanda) | — | **F5: a linha saiu da dose** (o rig sem impressora carregava ~400 MB + socket acordando a cada transação). Instalação consciente: `sudo pacman -S cups cups-filters system-config-printer simple-scan sane-airscan sane`. |

A matriz é **fechada**: pacote novo fora dela precisa provar por que
nenhum item da linha não serve. A casa não mantém fork próprio do que o
mundo já mantém bem.

## 3a · Política A ratificada — a fila `makepkg` do CI (E201)

**Um build externo único pinado** (`iwgtk`, por tag upstream +
`sha256sums` dos bytes exatos — `.ci/build.sh`), publicado **junto do
`elite-system`** no repositório local da casa (`[elite-local]`), além
dos **shims internos vendados estritamente necessários** (v160: o
binário de teclado sintético de era saiu inteiro — fonte vendada,
pacote e guard; o pulo de mesa morreu com ele porque o daemon
só REGISTRA a troca que o bind do rc.xml já fez). A fila REAL
do `makepkg` do CI é EXATAMENTE:

| Pacote | Natureza | Por que segue |
|---|---|---|
| `iwgtk` | **Build externo pinado (Política A)** | A GUI GTK4 do iwd é AUR-only nos mirrors; tag `v0.9` + sha256 pinados, guard alta mata a build em divergência, o canal publica com o elite-system e o `elite-post-transaction` veste no rig. |
| `qt5-virtualkeyboard` | Shim interno (stub vazio) | Dependente vivo: o `archcraft-sddm-theme` da greeter declara a dep Qt5 vestigial (o sddm-git é Qt6); o stub satisfaz o solver SEM runtime. |
| `elite-system` | O pacote único da casa | Todo o código da casa — o número que o dono olha. |

Fora desta fila, **ZERO build PKGBUILD externo no CI** (a lei do
fechamento): o `python-pywal` saiu como **órfão** na auditoria E201
(os dependentes archcraft-openbox/bspwm deixaram a ISO no debloat) —
esta tabela é o contrato que a porteira audita: a fila do
`.ci/build.sh` bate byte a byte com este papel.

## 3b · Kernel BORE (E201 — o registro explícito)

O `linux-cachyos-bore` usa o **escalonador BORE nativo no kernel** (a
otimização vive DENTRO do scheduler — custo zero em userspace, o
princípio de sempre: o scheduling é do KERNEL). O par `scx-scheds`/
`scx-tools` segue instalado para quem quer o experimento, com o
`scx_lavd` **inativo por desenho**: a drop-in da casa condiciona a
unit ao `/sys/kernel/sched_ext` (`ConditionPathExists=`) — sem o
sched_ext do kernel o serviço NÃO sobe e NEM ERRA (o boot cala limpo;
o dono liga o lavd na mão quando o quiser).

## 4 · Reconciliação obrigatória de ISO

A forma final **reverte remoções anteriores** que o uso real condenou
(`ufw`/`gufw`, desde E200 F3) e **ratifica as que o uso real condenou de
volta** (F5 · 1.0-124): a linha de impressão/scanner saiu da dose — o rig
sem impressora carregava ~400 MB de pacotes + o `cups.socket` reerguido a
cada transação (dump-123 fotografou os dois). **A dose de aplicação deve
editar `packages.add`, `packages.remove`, o debloat do
`elite-post-transaction` e o menu JUNTOS** — quem imprime instala sob
demanda (seção 3). Editar um lado sem o outro é a esquizofrenia add∩remove
que a porteira já caçou.

## 5 · Metas medidas e leis permanentes

| Lei | Meta |
|---|---|
| **L-FINAL-1** | CPU idle **`0,0%`** (zero polling; evento ou nada). |
| **L-FINAL-2** | Latência de resposta da UI **< 16 ms** (um frame). |
| **L-FINAL-3** | `elite-daemon` **< 10 MB RSS** — **sem GTK4/GDK** no processo. |
| **L-FINAL-4** | `craft-bar-rs` / `craft-dock-rs` **< 25 MB PSS** cada (smaps_rollup). |
| **L-FINAL-5** | Boot até sessão **< 3 s** (no hardware de bancada). |
| **L-FINAL-6** | Chaveiro julgado por **tamanho** (`>= 1024 B` em `pubring.gpg` OU `pubring.kbx`) + `chmod 0755 /etc/pacman.d/gnupg` e `0644` nos anéis. |
| **L-FINAL-7** | Superfície de UI só existe enquanto o usuário olha (efêmera); estado no daemon, render no GTK4 fino. |
| **L-FINAL-8** | Pacote novo = matriz da seção 3 ou prova escrita de por que não. |

Medição é parte da lei: meta sem número é promessa, não contrato.

## 6 · F4 (1.0-123) — o fechamento UX/UI & hardening consolidado

As decisões fechadas nas **Frentes 1 a 4** (1.0-119 → 1.0-123) viram
régua aqui — nada delas se reverte sem justificativa escrita com prova:

- **F1 — o hook e a transação**: o `elite-post-transaction` **filtra sem
  lock** e despacha o *worker* oneshot desacoplado (`systemd-run`), o
  `db.lck` é esperado com teto honesto, a whitelist de debloat é
  **explícita** e os adotados da `packages.add` (cups, scanner, discos)
  **jamais** são alvo (trava L-1). O `/etc/environment` veste
  `BROWSER=firefox` na nascença e nos rigs vivos.
- **F2 — a rede nativa**: os mestres `.network` da casa moram no prefixo
  **`10-*`** (precedência lexical da fusão sobre os `20-*` do
  cachyos-settings, eternamente), `RequiredForOnline=no` no fio (a cura
  do `partial`), `RouteMetric` 100/600, e os drop-ins neutralizadores no
  `/etc` de admin; o terminal é pele `craft-rice` (marcador/fóssil).
- **F3 — o scriptlet explícito e a auditoria no binário**: o
  `elite-system.install` no startdir (o pacman GRAVA o scriptlet no
  `/var/lib/pacman/local` — a prova da próxima dose), a cura de sessão
  viva desce o quarteto §10 no dconf quando o bus do dono está vivo, o
  áudio negocia a janela de 8s, e o `craft-dump` carrega a auditoria
  profunda (networkd/escuro/fio×pipewire/polkit/residuais) em Rust puro.
- **F4 — a barra fala, o boot é AMOLED, o menu enxuto, o SSD global, o
  polkit único**:
  - **Modo de Jogo**: o estado é o fio do `bus.sock` — o daemon
    **re-publica o GameMode após o verbo** e o assento da barra veste a
    classe CSS `on` (mauve `#cba6f7` em fundo/borda + ícone aceso) com
    tooltip do núcleo puro (`tooltip_jogo`: "Modo de jogo: ATIVO" ×
    "inativo"). O flip otimista segue VEDADO.
  - **Rede na barra**: o clique **direito** alterna a **interface
    ATIVA** (juízo puro `alvo_do_direito`: conectado pelo cabo derruba o
    LINK, conectado pelo rádio desliga o RÁDIO, sem rede liga o meio
    `net-mode`); o **scroll** troca a preferência cabo/Wi-Fi persistida;
    o gesto pede o **snapshot** ao daemon — o ícone veste na hora,
    nunca mudo.
  - **GRUB AMOLED puro**: o tema do boot **não carrega wallpaper da área
    de trabalho** — `desktop-color: #000000` + tipografia Catppuccin
    Mocha (`#cdd6f4`/`#cba6f7`) + barra `#a855f7`; `GRUB_BACKGROUND` é
    limpo com backup e o `wallpaper.png` fóssil sai dos dois endereços
    (post-transaction ceifa, post-upgrade entrega o mestre novo,
    install-stage nunca planta).
  - **menu.xml enxuto**: "Monitor de Recursos" (o rótulo de 19 chars —
    o **teto E136 sobe para 20 caracteres**, contado pelo juiz
    `craft-audit menu-labels`), **zero** "Firewall"/"Impressoras" no
    cardápio rápido (os pacotes seguem no sistema).
  - **Decoração global SSD** → **aposentada na F10 (1.0-129)**: o par de
    era (a chave `decoration` do core valendo `server` + a windowRule
    universal `serverDecoration=yes`) forçava a moldura do sistema em
    TODO programa; a frente 10 devolve a **negociação padrão
    xdg-decoration** (sem SSD forçado nos apps CSD) e o
    `elite-heal-sessao` aposenta o par nos rigs vivos — ver o §12.
  - **autostart fóssil**: arquivo da casa **sem marcadores BEGIN/END é
    fóssil pré-E146** — o heal reconstrói do mestre com backup único (o
    §10 do quarteto gsettings roda em todo boot); personalizado segue
    intocável (o `elite-tune 8c` apõe o bloco na ausência).
  - **Polkit único**: o comm real do agente é **truncado pelo kernel**
    (`lxqt-policykit-`) — `pgrep -x lxqt-policykit-agent` é **VEDADO**
    (contrato da porteira); o daemon **ceifa órfãos** (sessão encerrada
    ou runtime morto) e garante **um** agente vivo na sessão; o
    `craft-root-gui` repassa `DBUS_SESSION_BUS_ADDRESS` com socket vivo,
    xhost com retry da credencial e alvo absoluto — o `rc=127` do
    dump-122 (agente inalcançável) morre pela causa-raiz.

## 7 · F5 (1.0-124) — o modo de jogo no núcleo & o fechamento UX

- **Modo de jogo é estado do daemon**: `elite-daemon/src/game.rs` —
  AtomicBool + perfil de energia (`PowerProfile` no fio do bus: scroll
  do botão pede `BusReq::Profile`), sysfs pelo ajudante raiz
  `elite-power` (pkexec da regra 49-elite, caminho exato), **inibidor
  logind `idle:sleep` por fd** (o kernel colhe no crash — zero holder
  de bash). O `craft-game` é CLIENTE do verbo (`elite-daemon game …`);
  o `game-notify` de era morreu com os 12 processos do dump-123.
- **Mídia persistente**: o Previous na primeira faixa é COMIDO no
  daemon (`CanGoPrevious`/`Position` no `MediaState`), a trava de
  faixa é **500 ms** (um giro = uma faixa), a pílula só desce quando o
  dono D-Bus fecha.
- **Dock**: arraste por **prensão longa (~1,6 s)** — classe
  `.arrastando` + pulso `.pulso` da pílula, troca de slot AO VIVO
  (reorder, nunca recriação), a ordem nova salva no `dock-pins`.
- **Sessão ancorada**: o popover ⏻ veste a ordem Bloquear · Encerrar ·
  Suspender | separador | Reiniciar · Desligar; o menu da
  Auto-suspensão é lista vertical (o scroll horizontal do craft-pick
  morre pela política `Never`).
- **Polkit de cara limpa**: o diálogo veste o QSS Catppuccin Mocha da
  casa (`/usr/local/share/elite/polkit/elite-mocha.qss` no `-style` do
  agente) e o `craft-root-gui` sobe o ALVO sozinho (o env da sessão
  viaja no papel 0600 do uid — o braço raiz `elite-root-gui` lê com
  juízo: só as chaves da casa atravessam, nada é sourced).
- **Impressão/scanner fora da dose** (instalação sob demanda, seção 3);
  **GRUB da casa** (o tema de era ceifado pela F5; a F7 veste o
  `themes/elite` — seção 9);
  **keyring só cura quando a trustdb está vazia** (F7: o fast-path
  `[ -s trustdb.gpg ]` antecede o `pacman-key`).

## 8 · F6 (1.0-125) — a régua única dos menus de camada & a top bar fixa

- **Respiro único**: `RESPIRO_MENU = 3` px em `craft-tools` — a MESMA
  régua entre botão-âncora e `#menuwin` na dock e na barra (o vão
  flutuante alto de era — 6 px na dock × 4 px na barra — morre).
- **Seta do menu da dock**: o triângulo Cairo é a CONTINUAÇÃO do card —
  preenchimento na base real `@elite-base` (#11111b) e aresta mauve
  0.28 (o MESMO tom da borda do `#menuwin`), encostada na borda
  externa apontando direto para o ícone clicado.
- **Card `#menuwin` compacto**: base sólida `@elite-base`, borda FORTE
  `@elite-border-strong` (rgba(203,166,247,0.28)), raio 11 px, itens
  `padding: 5px 14px` + `min-height: 26px`; o cabeçalho "Sessão"
  integra o card (padding 4px 12px 2px — a régua redundante abaixo do
  título morre; o único separador é o lógico sessão × energia).
- **Pick na MESMA identidade**: `#pickwin` veste a base sólida, a
  borda forte e o raio 11 px; margens internas 8/10 px e espaçamento
  vertical 6 px, com a rolagem horizontal proibida (`Policy::Never`)
  de sempre.
- **Top bar FIXA no Modo de Jogo**: a base `#barbox button` veste
  `border: 1px solid transparent` — o `.on` troca cor/fundo, nunca
  geometria (a raiz do crescimento vertical do dump-124); a faixa
  presa no piso `min-height: 26px` e o interruptor `#gamebtn` no piso
  18 px — a trava real é a GEOMETRIA CONSTANTE do border: o teto de
  altura NÃO é propriedade que o parser do GTK4 conheça (hotfix CI da
  1.0-125: a gramática da folha tem PISO, e a porteira veda a irmã
  maior na árvore antes do push).
- **foot 105x30**: `initial-window-size-chars = 105x30` (fôlego no
  1080p da bancada); a 88x28 de era entra na rede de fósseis do
  `craft-rice` (7ª entrada) — o rig vivo renova sozinho no próximo
  boot.

## 9 · F7 (1.0-126) — o polimento cirúrgico: menus, agenda, fastfetch,
suspensão real, update interativo & GRUB

- **A janela é o palco, o card é a pele**: `#menuwin` veste
  `transparent / border none / box-shadow none` e o container interno
  `#menu-card` veste a pele da frente 6 (base `@elite-base`, borda
  FORTE, raio 11 px); a seta Cairo da dock mora FORA do card, na base
  da janela, encostada na borda inferior — sem aresta horizontal no
  topo (a borda do card fecha o triângulo): card e seta lêem-se UM
  objeto nascendo do ícone. A âncora vertical da dock é a PÍLULA
  VISÍVEL (o ancestral `#dockbox` — o padding do ícone deixa de contar
  como vão), com o respiro de 3 px até a PONTA da seta.
- **Sessão e Agenda compactas**: o label "Sessão" MORRE (o ⏻ já
  identifica o cardápio; os itens nascem a 3 px da barra); o calendário
  veste o MESMO `#menu-card` (margens de 8 px de era mortas) com
  células e cabeçalho mês/ano em `padding: 2px 4px` + régua mínima
  24 px.
- **fastfetch inteiro**: o logo builtin passa a `arch_small` (7 linhas
  — o emblema cabe INTEIRO ao lado do card de módulos; o corte ao meio
  do shot 124208 morre) sem `padding.top`; novo módulo `Elite`
  (`pacman -Q elite-system`) abaixo de OS/Kernel; migração no
  `elite-post-upgrade` (ausente planta, fóssil renova com backup,
  personalizado intocável — o mestre viaja no belt).
- **Update interativo**: o `craft-update` consulta `checkupdates`
  (db temporário de usuário — sem root, sem db.lck; queda honesta no
  `pacman -Qu`), exibe `Sistema atualizado · elite-system X.Y-Z` sem
  pendências, lista cada pacote (atual → nova), pergunta
  `Aplicar estas atualizações agora? [S/n]` (só em terminal) e, ao
  concluir com `elite-system`/kernel na lista, pergunta
  `Reiniciar agora para aplicar todas as mudanças?` (S/Enter reboot,
  `n` mantém a sessão).
- **Sessão viva no upgrade (§12)**: a espera ATIVA (teto 5 s) pelo
  daemon velho substitui o `sleep 1` de palpite; o renascimento é
  `setsid` (o supervisor não morre com o pacman), o handshake é
  PROVADO no `bus.sock` (verbo `craft-game status`) e o
  `notify-send` conta ao dono — a dose veste sem relogin.
- **Suspensão real com jogo ativo**: `game::solta_temporario()` derruba
  a inibição (mantendo `ATIVO`) entre o lock mapeado e o mergulho — o
  `Suspend` do login1 não é mais RECUSADO pelo inibidor block;
  `game::rearma_se_ativo()` no `PrepareForSleep(false)` devolve a
  vigília; `idle::suspende()` devolve `bool` e o `Ack` do
  `BusReq::Suspend` carrega o RESULTADO REAL; as quedas vestem
  `systemctl suspend -i`.
- **GRUB da casa (1920×1080)**: `themes/elite/theme.txt` no pacote —
  `desktop-color #11111b`, texto `#cdd6f4`, seleção mauve `#cba6f7`,
  SEM `desktop-image`; `GRUB_THEME` + `GRUB_GFXMODE=1920x1080x32,auto` +
  `GRUB_GFXPAYLOAD_LINUX=keep` cravados no post-upgrade (rigs vivos) e
  no install-stage (instalação nova).
- **Firefox SSD + debloat**: `MOZ_GTK_TITLEBAR_DECORATION=system` nos
  três portões do `/etc/environment` (a titlebar é a decoração do
  labwc, não a CSD do MOZ); `btop` sai da dose — o W-s e o menu vestem
  o `resources` (GTK4/libadwaita), o rig de era despeja o btop pela
  whitelist do post-transaction e o rc.xml/menu.xml renovam pela rede
  de fósseis do craft-rice.
- **Menu em blocos lógicos**: o `menu.xml` lê-se em SEIS blocos com
  régua própria (acesso · sistema · hardware · vigília · sessão ·
  energia), rótulos ≤ 20 caracteres, texto puro, sem ícones.
- **Keyring fast-path**: `[ -s trustdb.gpg ]` antecede o
  `pacman-key --list-keys` — os 15,582 s pós-boot e a cascata duplicada
  do post-transaction morrem (o juiz lento só acorda sem a prova).

---



## 10 · F8 (1.0-127) — o GRUB na raiz Btrfs, a dock rente, a RAM
## inteligente & o player MPRIS2 completo

A perícia da **1.0-126** (`dump-126-completo.txt` + shot-133513) fecha
quatro vereditos que viram código em UM commit, sem refactor de
`MenuCamada`/`janela_camada`/`bus.sock` (a regra de estabilidade segue).

- **O GRUB na raiz Btrfs (a causa-raiz dupla)**: o `/etc/default/grub`
  da bancada seguiu com o `GRUB_THEME` **comentado** e o
  `/boot/grub/themes` só com o starfield — dois réus: o tema morava no
  `/usr/share/grub/themes/elite` (endereço que o GRUB do menu de boot
  não lê de forma confiável na raiz Btrfs) e o fóssil F5 do
  `elite-post-transaction` **comentava** o `GRUB_THEME` vivo em TODA
  transação. A cura: o **castelo inteiro** é copiado para
  `/boot/grub/themes/elite` (`theme.txt` com **só nomes de fonte
  válidos** — `Unknown Regular 16`, o nome interno do `unicode.pf2`, o
  único que o parser do GRUB garante no anel — + o `unicode.pf2` e todo
  `.pf2` do diretório, que o `00_header` do `grub-mkconfig` carrega), o
  `GRUB_THEME` crava no **caminho de boot**
  (`GRUB_THEME="/boot/grub/themes/elite/theme.txt"`, qualquer linha
  comentada ou viva sai antes), o fóssil do post-transaction morre e o
  install-stage planta o castelo no `/boot` do alvo (o expurgo de era
  só caça pele alheia — o tema da casa é intocável).
- **A dock rente com a seta mauve**: o balão abria ~80 px acima da
  dock porque a margem de era **somava** a altura da dockwin
  (`raiz.height() - ancora_y`) por cima de um chão que o layer-shell
  **já assenta acima da zona exclusiva da dock** (a pílula + o vão
  transparente contam na geometria do compositor). A régua F8:
  `RESPIRO_DOCK = 4` — o `Edge::Bottom` do `#menuwin` nasce a 4 px do
  topo visível da pílula, qualquer padding/altura transparente da
  janela da dock fica **fora** da margem; e o triângulo Cairo veste o
  **mauve vibrante** `rgba(203, 166, 247, 0.92)` — o farol que aponta
  o ícone clicado (o triângulo escuro que quase desaparecia morre).
- **O fastfetch do dono**: o config personalizado que ainda não tem o
  módulo `Elite` ganha **apenas** `{"type":"command","key":"Elite",
  "shell":"pacman -Q elite-system …"}` injetado **abaixo do kernel**
  (com backup; o logo e o card do dono seguem intocados).
- **O corte de RAM/Xwayland**: o `qt6-wayland` entra na dose e na
  ADOCAÇÃO (a sessão manda `QT_QPA_PLATFORM=wayland` e TODO Qt6 sem o
  plugin é o cliente X11 que acorda a ponte no arranque — o Xorg de
  90 MiB do boot ocioso morre; 0 MiB de Xwayland até um app X11 de
  verdade); `MALLOC_ARENA_MAX=2` nos três portões do
  `/etc/environment` (as arenas de 8 MiB por thread das barras GTK
  95/93 MiB param de vagar retidas); o `playerctld.service` é
  **mascarado** globalmente (o player fantasma do MPRIS2 nem nasce); o
  segundo fast-path do `craft-fix-keys` colado no reinstall (o
  timer das 13:36:34 que reinstalava keyrings com o anel saudável
  morre — re-medido na hora, o `-Sy` de rotina é do `-Syu` do dono); a
  aquisição do `INIBIDOR` fica **idempotente e sem bloqueio** (o D-Bus
  corre fora do lock — o `solta_temporario` do sono nunca espera) e o
  **Ack do `BusReq::Suspend` nasce prontamente** (o veredito real vira
  voz no bars.log; o craft-suspend nunca mais cai na queda local
  duplicada do "elite-daemon suspend indisponível").
- **O `elite-clean` recupera RAM** (sem fechar app, sem perguntar, nos
  dois modos): mede `MemAvailable`, `sync` + `vm.drop_caches=1` (só
  pagecache limpo) + `vm.compact_memory`, encerra o `blueman-applet`
  ocioso (sem `blueman-manager` aberto — o Bluetooth é da barra) e
  exibe o ganho exato no resumo e na notificação
  (`RAM disponível: X → Y · +Z MiB`) — moeda própria, nunca somada ao
  total de disco.
- **O player MPRIS2 completo**: o filtro de privacidade em **duas
  camadas** no `estado_de_props` (o MESMO juízo do sinal, do censo e do
  cache) — camada 1: navegador (`firefox`/`brave`/`chromium`/
  `google-chrome`/`zen`) com `whatsapp`/`telegram`/`discord`/
  `messenger`/`signal`/`meet.google`/`microsoft teams`/`blob:`/`data:`
  no título/álbum/url é **rejeitado e oculto imediatamente** (o caso
  real do "(11) WhatsApp" herdando artista e duração do cache do
  YouTube Music morre); camada 2: `mpris:length == 0` (stream ao vivo)
  ou `≥ 45s` **E** origem de plataforma de mídia na url **OU** artista
  vivo com título distinto do nome do navegador. Nativos dedicados
  (`spotify`/`mpv`/`vlc`/`amberol`/`elisa`/`rhythmbox`/`gapless`)
  passam **incondicional com prioridade** na eleição; o
  `org.mpris.MediaPlayer2.playerctld` é ignorado; os verbos
  `PlayPause`/`Next`/`Previous` seguem exclusivamente ao `bus_name`
  concreto. O **clique direito** no widget: tenta
  `org.mpris.MediaPlayer2.Raise`, resolve o **PID do bus_name** pelo
  `org.freedesktop.DBus.GetConnectionUnixProcessID`, lê o
  `DesktopEntry` e o `comm` do `/proc` — o foco veste pela ficha mais
  rica (`foca_player_multi`).

---

## 11 · F9 (1.0-128) — o GRUB limpo do parser, o player MPRIS2 completo,
## o fastfetch "text", a supervisão 500ms, o zero Xwayland no boot e o
## multi-hardware AMD/Intel/NVIDIA

A perícia da **1.0-127** (`dump-127-mpris.txt` + `dump-127-completo.txt`)
fecha cinco vereditos que viram código em UM commit, sem refactor de
`MenuCamada`/`bus.sock` (a regra de estabilidade segue).

- **O theme.txt do GRUB só com chaves do parser**: a bancada provou
  `gfxmenu/theme_loader.c:theme_set_string:293: unknown property
  'terminal-color'` na linha 25:25 — o GRUB abria o castelo em
  `/boot/grub/themes/elite/theme.txt` e morria na primeira chave
  inválida. A auditoria F9 contra o vocabulário do `gfxmenu` do GRUB 2
  derruba o trio de era (`terminal-color`, `message-color`,
  `message-bg-color`): as chaves globais são SÓ as do parser
  (`title-text` · `title-font` · `title-color` · `desktop-image` ·
  `desktop-color` · `terminal-font` · `terminal-box` · `terminal-left` ·
  `terminal-top` · `terminal-width` · `terminal-height` ·
  `terminal-border`), e os componentes (`+ boot_menu`, `+ label`) seguem
  auditados; o post-upgrade e o install-stage sincronizam o castelo
  corrigido por `cmp` antes do `cp` e o `grub-mkconfig` só roda quando
  mudou de verdade.
- **O player MPRIS2 completo** (a evidência `bus: mídia — SEM ESTADO no
  fio` com "Hotel California" Playing no barramento):
  - **Delta merge**: o Firefox emite `PropertiesChanged` SÓ com
    `PlaybackStatus` no Play/Pause — o bus_name SEM cache fundia o delta
    com o NADA e escondia a pílula; o daemon agora HIDRATA pelo `GetAll`
    quando o bus_name não tem cache e julga as regras de mídia sobre o
    estado mesclado COMPLETO.
  - **Congelamento LKG (mensageiros)**: o Firefox usa UM objeto MPRIS2
    para todas as abas — o ping de mensageiro (título delatado, mídia
    `< 45s` ou URL `blob:`/`data:`) sobre uma mídia válida viva NÃO
    derruba a pílula e NUNCA exibe o título do mensageiro: o card
    anterior congela em `"Paused"` preservando título, artista,
    duração, posição acumulada e o `bus_name` (retomada com 1 clique
    quando o áudio termina; o congelamento morre com um estado válido
    novo, o bus vazio ou o dono D-Bus fechando).
  - **Relógio híbrido**: a posição avança LOCALMENTE 1s/s em `Playing`
    (preso no fim da faixa; o Get de era a cada segundo era polling — a
    lei §5), o sinal `Seeked(pos_us)` e a propriedade `Position`
    (`> 0` — o `65000000` µs do dump) são as réguas, a TROCA de faixa
    zera o contador e a pausa acumula o tempo decorrido.
  - **Carência de 4s**: o `Stopped` transitório do Firefox nas
    transições `Next`/`Previous` é ignorado dentro da janela (o fim
    continua sendo o `NameOwnerChanged`).
  - **Trailing debounce de 180ms** no scroll da pílula (barra): a
    rajada vira UM comando limpo pela direção líquida — o Firefox não
    descarta mais o retrocesso; o freio de 500ms do daemon segue como o
    juiz de sempre.
  - **playerctld no escopo `--user`**: o `(activatable)` do dump morre
    no symlink literal `/etc/systemd/user/playerctld.service → /dev/null`
    (mask global + symlink, a gramática do gnome-keyring E134) no
    post-upgrade e no install-stage.
- **O fastfetch com a chave `"text"`**: o módulo command do fastfetch lê
  `text`, nunca `shell` — a injeção F8 calava o módulo Elite no card do
  dono; os DOIS mestres (skel + belt), a injeção e a MIGRAÇÃO do rig
  vivo (`shell` → `text` por linha, com backup) vestem a chave certa.
- **Supervisão viva + zero Xorg no boot**: `craft-bar-rs`/`craft-dock-rs`
  já eram vagas do supervisor — o CHÃO do backoff deles desce para
  **500ms** (a dose que troca o binário devolve a superfície no meio
  segundo; o crash-loop segue exponencial até o teto de 60s); o
  `bus.sock` nasce ANTES da barra e da dock (o handshake do §12 prova o
  par). E o `xhost +si:localuser:root` ANTECIPADO do daemon morre (a
  prova do dump: `localuser:root being added` + `elite-daemon xwayland:
  root autorizado no :1` acordando o Xorg de 89 MiB no boot) — a
  autorização é SOB DEMANDA no `craft-root-gui`, no clique do app root:
  o boot sobe **100% Wayland puro (0 MiB de Xwayland)**.
- **Multi-hardware ao máximo (AMD · Intel · NVIDIA)**: o `elite-power`
  veste o verbo `modo jogo|performance|balanceado|economia` — CPU
  (`scaling_governor` + `energy_performance_preference` sempre que o nó
  existir, driver nomeado no papel), **AMD**
  (`power_dpm_force_performance_level` de sempre +
  `amdgpu.ppfeaturemask=0xffffffff`), **Intel** (o `gt_min_freq_mhz`/
  `rps_min_freq_mhz` sobe ao `gt_boost_freq_mhz`/`gt_max_freq_mhz` no
  jogo, o mínimo padrão SALVO em `/var/lib/elite/power` e RESTAURADO ao
  sair) e **NVIDIA** (`nvidia-smi -pm 1` best-effort no jogo, `-pm 0` ao
  sair); o `labwc/autostart` exporta `GBM_BACKEND=nvidia-drm`,
  `__GLX_VENDOR_LIBRARY_NAME=nvidia` e `WLR_NO_HARDWARE_CURSORS=1`
  **apenas** com `/sys/module/nvidia_drm` no chão (AMD e Intel 100%
  puros); o `elite-install-stage` detecta o vendor PCI
  (`0x1002`/`0x8086`/`0x10de`) e veste OS parâmetros e o stack
  Vulkan/VA-API do hardware presente (`amdgpu.ppfeaturemask` +
  `vulkan-radeon`/`libva-mesa-driver` · `i915.enable_fbc=1` +
  `vulkan-intel`/`intel-media-driver` · `nvidia-drm.modeset=1
  nvidia-drm.fbdev=1` + `nvidia-open-dkms`/`nvidia-utils`/
  `lib32-nvidia-utils`).

## 12 · F10 (1.0-129) — o chaveiro persistente em disco, a sessão viva
## do upgrade, o SDDM Wayland puro, a dock sem duplicata, o MPRIS2
## sincronizado e o menu do sono sem scroll

A auditoria profunda do **`dump-128-completo.txt`** cruza cada evidência
com o código-fonte e vira correção em UM commit (a regra de estabilidade
segue: nenhum refactor do `MenuCamada`/`bus.sock`). O `pkgrel` **128 →
129 NO MESMO commit** (lei E41).

- **O chaveiro `pacman` persistente em disco + a validação real de
  chaves**: o `findmnt` fotografou `tmpfs` sobre `/etc/pacman.d/gnupg` —
  a unit `etc-pacman.d-gnupg.mount` do archiso (o tmpfs do live, onde o
  squashfs é só-leitura) vem ao alvo pelo unpackfs do Calamares e
  remonta o tmpfs a CADA boot do rig instalado: o `trustdb.gpg` de
  1200 B nasce vazio, as chaves morrem no reboot e o `craft-fix-keys`
  de era (limiar cego de `≥ 1024 bytes`) pulava o `pacman-key
  --populate`. A cura: (a) o `elite-post-upgrade` (só no rig instalado)
  copia o conteúdo vivo do tmpfs para um temp privado, **desmonta** o
  tmpfs, devolve o conteúdo ao diretório REAL do disco, **mascara** a
  unit (`/dev/null` no caminho canônico) e comenta a linha equivalente
  do `/etc/fstab` com backup; o `elite-install-stage` mascara a unit e
  o `pacman-init.service` NO ALVO; (b) o `craft-fix-keys` julga pela
  **contagem real de chaves** (`gpg --homedir … --list-keys
  --with-colons | grep -c '^pub:'` **≥ 5** + a chave CachyOS
  `882DCFE48E2051D48E2562ABF3B607488DB35A47` no anel) e roda
  `pacman-key --init && pacman-key --populate` sempre que falta chave —
  o selo só nasce com o anel REAL contado depois da cura.
- **A sessão viva durante o `pacman -Syu` (§12)**: o log do dump provou
  `elite-daemon session lançado SEM handshake no bus.sock` — o root da
  transação não carrega o ambiente da sessão e o daemon velho, colhendo
  os filhos pelo `wait()` sem teto, podia seguir vivo depois da espera
  de 5s de era: o daemon novo batia no `guarda_bus`, julgava "dono vivo
  da MESMA sessão" e saía 0 calado (barra e dock só voltavam no
  relogin). A cura: a identidade da sessão (`XDG_SESSION_ID`,
  `XDG_CURRENT_DESKTOP`, `XDG_SESSION_TYPE`, `DISPLAY`) é colhida do
  `/proc/<pid>/environ` do daemon VIVO antes do SIGTERM e viaja com o
  `setsid` ao lado de `XDG_RUNTIME_DIR`/`WAYLAND_DISPLAY`/
  `DBUS_SESSION_BUS_ADDRESS`; a espera ativa pelo velho sobe para
  **15s** e o teimoso recebe **SIGKILL** (o flock morre com o processo;
  o lock do chão fica com a trava livre para o `colhe_relogin` do
  novo); o `WAYLAND_DISPLAY` é **provado no `/proc/<pid>/environ` do
  daemon novo** (a voz no papel) e o handshake espera 15s (cobre os
  10s do `espera_wayland` do daemon).
- **Zero `Xorg` no boot via SDDM Wayland**: o pid 967
  (`/usr/lib/Xorg … -auth /run/sddm/xauth_…`, 90.8 MiB) provou que o
  greeter subia em X11 mesmo com o drop-in de era no disco — dois
  arquivos podiam falar da MESMA chave `DisplayServer`. O mestre da casa
  passa a ser **`/etc/sddm.conf.d/10-elite-wayland.conf`**
  (`DisplayServer=wayland` + `CompositorCommand=labwc`, entregue por
  `cmp` SÓ com o labwc em disco — a rede anti-tela-preta E151); o legado
  `elite_wayland.conf` SAI do chão e todo `DisplayServer=` de outro
  drop-in (ou do `/etc/sddm.conf`) é **expurgado com backup** — UM dono
  por chave. O `elite-install-stage` entrega o mesmo no alvo.
- **A dock sem ícones duplicados na troca de mesa**: o `raw entrou:
  firefox` ao lado do `firefox.desktop` fixado tinha causa no passo (3)
  do `sync_dynamic`: a cobertura dos pins era filtrada pela mesa
  CORRENTE e a janela do firefox em OUTRA mesa não contava como
  coberta. A cobertura agora é de **todas as mesas** (o botão do pin
  fica montado — E194 T3 — e a bolinha segue falando da mesa corrente) e
  o cinto canônico `raw_duplica_pin` (`sock.rs`) impede o raw de
  qualquer `app_id` que case o desktop-id de um pin (`firefox` /
  `firefox.desktop` / `org.mozilla.firefox` são O MESMO app pela norma
  da casa, o stem composto e a fronteira do `near_match`). O indicador
  de múltiplas janelas e o ciclo por clique seguem no botão do pin.
- **O MPRIS2 sincronizado**:
  - **O `playerctld` ignorado por NOME em toda porta** (`eh_fantasma`):
    `PropertiesChanged`, `Seeked`, censo e verbos — mais a **ativação
    D-Bus neutralizada**: o `.service` do playerctl em
    `/usr/share/dbus-1/services` perde o `Exec` real (`/usr/bin/false`,
    backup único) no `elite-post-upgrade` e no `elite-install-stage`, e
    o override da casa em `/usr/local/share/dbus-1/services` (o
    PRIMEIRO diretório do dbus-daemon) viaja no pacote.
  - **O destravamento automático pós-mensageiro**: a vigia do LKG
    revisa a cada **1.5s apenas enquanto o congelamento vive** o
    `PlaybackStatus` e a `Position` REAIS do player congelado
    (`Properties.Get`); a mídia válida voltando a `Playing` — OU a
    `Position` avançando ≥ 0.5s entre revisões (o Firefox atrasa o
    status de volta à aba que toca) — **destrava** o card em `Playing`
    com a `Position` real do D-Bus. Depois de 20 revisões sem destravar
    o ritmo cai para 5s (mídia pausada de verdade não custa um Get e
    meio por segundo para sempre).
  - **A carência de 5s e o Previous na faixa 1**: a janela de transição
    sobe de 4s para **5s** e o `preserva_na_transicao` segura o card
    válido quando o Firefox reinicia a própria faixa com um dict SEM
    ficha por instantes (`Position = 0` + `PlaybackStatus` transitório);
    o `Seeked(0)` segue sendo a régua do reinício e o `Position = 0`
    lido nunca veste como posição.
- **O menu do sono sem rolagem + a higiene**: o `craft-idle menu` lista
  **todas** as opções do sono visíveis — `15 min · 20 min · 30 min ·
  45 min · 1 hora · Nunca` — mais "Bloquear tela agora" e "Suspender
  agora" (8 linhas = o teto da lista curta do `craft-pick`, que agora
  **propaga a altura natural** — zero scrollbar); o bloqueio de tela é
  **fixo em 5 min na regra histórica E43** (`LOCK_MIN=5`; substituída
  pela superfície configurável de Sessão + Energia na seção 18) e
  `craft-idle N` crava o sono em N minutos. No `rc.xml` o par de era
  que forçava SSD em todo app (a chave `decoration` do core valendo
  `server` + a windowRule universal `serverDecoration=yes`) é
  **aposentado**: vale a negociação padrão `xdg-decoration` (quem pede
  SSD recebe, quem desenha CSD é respeitado; os clientes X11/Proton
  seguem com a regra explícita dele), o `elite-heal-sessao` migra os
  rigs vivos (`cura_decoracao_negociada`) e o fóssil 1.0-128 entra na
  rede do `craft-rice`.
- **O enxugamento de pacotes (a escolha do dono)**: o **GParted** é o
  ÚNICO gestor de discos gráfico (o "Discos" do cardápio abre
  `craft-root-gui gparted`; o `gnome-disk-utility` sai da
  `packages.add`, do `depends` da dose e é despejado dos rigs pela
  whitelist do `elite-post-transaction`); o **Bazaar** é a loja Flatpak
  padrão (o `warehouse` sai do ecossistema de fábrica e é desinstalado
  dos rigs pelo `elite-dose`; o `octopi-cachecleaner` entra na
  whitelist idem — o `craft-clean` cobre o cache). A auditoria dos
  pacotes explícitos da ISO (`packages.add`, 104 linhas) está
  registrada em `docs/releases/1.0-129.md`.

## 13 · F11 (1.0-130) — a dock estável por mesa, a auditoria profunda
## de pacotes, a higiene do lançador e o craft-dump de texto puro

A **estabilização** antes da reestruturação do repositório: a regressão
da 1.0-129 na dock é corrigida pela verdade do protocolo, a auditoria
cruzada de pacotes fecha o `pacman -Qdtq` vazio, o lançador perde as
portas duplicadas e o `craft-dump` nunca mais despeja binário. O
`pkgrel` **129 → 130 NO MESMO commit** (lei E41).

- **A presença na mesa ativa é do PROTOCOLO, por `toplevel_id`**: o
  `zwlr_foreign_toplevel_handle_v1` não fala número de mesa — fala
  `output_enter`/`output_leave` **por janela** quando ela entra ou sai do
  viewport. A regressão da F10 ("cobertura de TODAS as mesas + o cinto
  canônico do app_id") deixava o estado de visibilidade contaminatedo
  entre janelas do mesmo `app_id`: ícones "teletransportando" entre as
  mesas e o clique esquerdo **puxando o dono de volta** (o
  `zwlr_foreign_toplevel_handle_v1.activate` numa janela de outra mesa
  troca o viewport do labwc). A cura: `WindowInfo.on_current_workspace`
  (`Some(true)` = entrada em algum output, `Some(false)` = o compositor
  já falou dela e está fora do viewport, `None` = o `done` inicial ainda
  não chegou — cai na heurística `desk` de sempre), alimentado
  **exclusivamente** pelos dois eventos daquele id (`workspace::entra`/
  `sai`, com o `done` da janela como marco de fala). Desde a v179 a troca
  de mesa (`define`) varre a presença das janelas cuja tag conhecida está
  fora da mesa nova (`presenca_apos_troca_de` → `Some(false)`), porque o
  labwc 0.20.3 não emite `output_leave` em toda troca. A régua comum da
  dock é `na_mesa_viva`: presença `Some(true)` vence; minimizada usa a
  tag; `Some(false)` é fora do viewport; `None` cai na tag (None =
  presumida viva). Na v186 o indicador do app ganhou os quatro estados
  (`running`, `focused`, `minimized`, `outra-mesa`) sobre essa mesma
  régua; e o clique esquerdo segue determinístico: há janela na mesa
  atual → foco/ciclo entre elas; só em outras mesas → **lança nova janela
  na mesa atual** (nunca `activate` cross-mesa — o papel nomeia a
  escolha).
- **A auditoria cruzada de pacotes** (`pacman -Qqe` + `-Qdtq` da bancada
  1.0-129 contra cada `craft-*`/`elite-*`, unit, hook e config do
  labwc): a **trava L-1** do debloat perde o `gnome-disk-utility` (a F10
  o pôs na whitelist sem tirá-lo dos "adotados" — o `-Qdtq` do rig ainda
  o listava órfão); a whitelist ganha `xorg-server`,
  `xf86-input-libinput` (o greeter é Wayland puro desde a F10 — ZERO
  Xorg provado), `downgrade` (o `craft-rollback` é o da casa),
  `xcur2png`, `jasper`, `pv`, `tcpdump`, `inotify-tools`, `mesa-utils` e
  `vulkan-tools` (sem chamador em nenhum script/atalho); o worker do
  debloat ganha a **varredura de órfãos** (`pacman -Qdtq` → `-Rns`, com
  voz) e o portão o acorda também quando há órfãos; o `elite-install-
  stage` varre os órfãos **do alvo** antes do boot final. Mantidos por
  referência real: `xorg-xhost` (`craft-root-gui`), `qt6-webengine`
  (CoolerControl), `qt-sudo` (octopi), `plymouth` (initramfs), `jq`
  (hooks upstream), `xorg-xwayland` (apps X11) e a lista oficial de
  ferramentas (gparted, octopi, btrfs-assistant, lact, coolercontrol,
  pwvucontrol, iwgtk, blueman, ventoy-bin, qalculate-gtk, papers,
  gnome-text-editor, thunar, mpv, foot). A tabela completa vive em
  `docs/releases/1.0-130.md`.
- **A higiene do lançador**: os overrides `NoDisplay=true` de
  `octopi-cachecleaner.desktop` (o Octopi principal já limpa o cache e o
  `craft-clean` cobre o sistema), `org.gnome.FileRoller.desktop` (o
  "Gestor de Ficheiros" duplicava o "Gestor de Arquivos" do Thunar; a
  compactação segue pelo `thunar-archive-plugin`) e
  `blueman-adapters.desktop` (o `blueman-manager` centraliza adaptadores e
  dispositivos) viajam no `elite-system` em
  `/usr/local/share/applications/` e o `elite-post-transaction` os
  re-veste nos rigs que perderam o arquivo; o `gparted.desktop` da casa
  (wrapper do `elite-gparted` pelo `craft-root-gui`) segue visível.
- **O `craft-dump` de texto puro**: o bloqueio estrito (`*.png/jpg/jpeg/
  webp/ico/bin/lock`, `avatar.png`, `wall-blur.png`, `*.bak*`), a
  validação de texto antes de despejar (NUL, magic de imagem, chuva de
  bytes de controle), a **janela recente de 120 linhas** por `.log`
  (`ultimas_linhas`) e o **inventário leve** (`pacman -Qqe`,
  `pacman -Qdtq`, `flatpak list --app`) nos dois modos do dump — o
  `dump-129-profundo.txt` (26.584 linhas com `IHDR`/`IDAT` e 1.697
  linhas do `bars.log`) é o último do tipo.

## 14 · F12 (1.0-131) — a consolidação e a limpeza: status sem fósseis,
## o fallback do áudio, o ícone do Qt6, os fósseis do Brave e o dump
## que nunca corta

A rodada de consolidação depois do dump-130: cada achado do papel vira
correção cirúrgica em UM commit. O `pkgrel` **130 → 131 NO MESMO
commit** (lei E41).

- **`elite-tune --status` sem fósseis**: as "Verificações manuais" nomeiam
  o `resources` (o `btop` saiu na F7); cada serviço imprime UMA linha (a
  saída do `systemctl is-active` é capturada — o `|| echo inactive` de era
  ecoava um segundo `inactive`); a "última dose" sai inteira (o
  `cut -c1-70` morreu).
- **`net-mode` com `\n` no fim**: o `~/.config/elite/net-mode` da casa
  nascia `ethernet` sem quebra (o `cat` colava o prompt; o parse já
  tolerava).
- **O fallback do áudio (a prova do dump-130)**: o `Default Configured
  Devices` do WirePlumber nomeava o rádio Bluetooth desconectado
  (`bluez_output.ED_25…` — a escolha persistida DELE, correta: o rádio que
  volta reentra sozinho) e o PipeWire derrubou o trono para a analógica
  SEM passar pelo `Trocar` da casa — o piso da voz E140 só vestia em
  TROCA, e a analógica ficou `[vol: 0.00]`. Nenhum arquivo-mestre da casa
  carrega ID de dispositivo (auditado: `bluez_output.*` só aparece como
  PADRÃO de classe). A cura `julga_piso_fallback`: quando o default TROCA
  de dono (o rádio saiu; o boot nasceu sem ele) e quem herdou o trono é a
  analógica/fone no zero OU muda, a casa veste 40% + sem mudo — só na
  troca de dono (a mão do dono no zero é a lei).
- **O `playerctld` (decisão F10 mantida)**: o nome continua listado como
  `(activatable)` porque o `.service` é do pacote `playerctl` (a lista
  vem dos arquivos, não dos processos); com `Exec=/usr/bin/false` a
  ativação falha rápido, sem processo e sem unidade — o daemon nunca o
  chama (ignorado por nome). O ruído só existe para quem chama o nome à
  mão (`busctl call`), e é a prova de que a porta está fechada.
- **O ícone do Qt6 alinhado ao GTK**: `qt6ct.conf` com
  `icon_theme=Adwaita` (o `gtk-icon-theme-name` dos `settings.ini`); o
  fóssil `Papirus-Dark` dos homes renova com backup só quando o arquivo
  só difere do mestre por essa linha.
- **A limpeza de fósseis**: o comentário órfão do swaync sai do
  `autostart` dos rigs (o spawn vive no `elite-daemon session`); o
  `rc.xml` fica fiel às tags ativas (os comentários de era sobre a chave
  `decoration` e a regra universal saem — fóssil 1.0-130 na rede do
  `craft-rice`); o cabeçalho do `theme.conf` do SDDM fala o greeter
  Wayland/labwc; o bloco `[Autologin] User=liveuser` SAI do
  `kde_settings.conf` dos rigs (o mestre da ISO o mantém — o live
  precisa dele); o `brave-flags.conf` sai da árvore, do PKGBUILD e dos
  rigs (o Brave aposentou na E199).
- **O `craft-dump --full` nunca corta**: a seção **8b. GRUB, BOOT E
  KERNEL** (a lacuna que o dump ad-hoc do dono deixou — o `head
  /boot/grub/grub.cfg` sem root) entra no consolidado: cmdline,
  `/etc/default/grub`, o castelo do tema, o `modules-load`, o sysctl e o
  `mkinitcpio`; o `grub.cfg` root-only é NOMEADO (com a dica do
  `pkexec`), nunca um erro calado.
- **O `SCRIPTS.md` fiel à 1.0-131**: os bins ativos ausentes
  (`elite-daemon`, `craft-root-gui`, `craft-suspend`, `elite-abre-rede`,
  `elite-heal-sessao`, `craft-pick`, `craft-bar-rs`, `elite-dose`,
  `elite-clean`, `elite-power`, `elite-acpi-wakeup`, `elite-root-gui`)
  entram no índice e nas seções; os aposentados (craft-bars,
  craft-connect, craft-audio, craft-menu, o player, o power menu, a
  gaveta de era) ganham a seção "APOSENTADOS"; os atalhos do
  `craft-shot` são `W-p`/`W-S-p`.

## 15 · F13 (1.0-132) — a coesão visual total (`Papirus-Dark`), a
## limpeza profunda e a higiene do repositório

A rodada de coesão e higiene (rig indisponível — tudo garantido pelos
gates e pela dose). O `pkgrel` **131 → 132 NO MESMO commit** (lei E41).

- **`Papirus-Dark` em toda a pilha**: os mestres `gtk-3.0/settings.ini`,
  `gtk-4.0/settings.ini` e `qt6ct/qt6ct.conf` voltam ao `Papirus-Dark`
  (a ida ao Adwaita da F12 reverte), coerentes com o §10 do `autostart`
  (a libadwaita já vestia Papirus-Dark pelo gsettings); o
  **`papirus-icon-theme` entra no `depends` do PKGBUILD** (e segue na
  `packages.add` da ISO) — o tema nunca falta em NENHUM rig, a lição do
  dump 1.0-108 (`Fallback Icon Theme (Oxygen) not found`) veste pela
  garantia do pacote; o **greeter veste o Bibata do desktop**
  (`99-elite.conf` CursorTheme=Bibata — zero cursor divergente do login
  ao desktop). A migração nos rigs: o `elite-post-upgrade` renova os
  fósseis de ícone dos homes (qt6ct + gtk-3.0/gtk-4.0) **só quando o
  arquivo só difere do mestre pela linha do ícone** (backup
  `.bak-elite-f13` — a personalização do dono é intocável) e o
  `craft-rice` ganha os fósseis F12/GTK3/GTK4 na rede (o mestre novo
  veste quem segura qualquer velha).
- **A auditoria de coerência**: `gtk-theme-name` Catppuccin Mocha Mauve
  nos dois INIs, `gtk-cursor-theme-name=Bibata`, o escuro
  (`gtk-application-prefer-dark-theme=true`) e o layout À DIREITA (E151)
  confirmados; `themerc-override` (mauve), swaync/swayosd/nwg-drawer e o
  THEME_CSS do elite-core são CSS da casa (sem família de ícones); o
  `QT_QPA_PLATFORMTHEME=qt6ct` segue no environment.
- **A limpeza profunda**: a varredura de funções mortas nos bins shell
  (`declaração × referência` sobre toda a casa) devolveu ZERO réus; os
  `#[allow(dead_code)]` do Rust são o par gui/no-gui legítimo (o núcleo
  std-only); as dependências dos `Cargo.toml` estão todas em uso; o
  fóssil `BraveSoftware/Brave-Browser/Local State` do skel sai (o Brave
  aposentou na E199; o patch do `elite-tune` segue para perfis velhos);
  `[profile.release]` já calibrado (lto=fat, codegen-units=1,
  strip=symbols, panic=abort — a calibragem E151 segue de pé).
- **Otimização**: o §10 do `autostart` grava SÓ quando diverge (o `get`
  barato evita o write de dconf a cada login — quatro sets por sessão
  morrem); a "última dose" do `elite-status` com UM awk (o
  `grep|tail|sed` encadeado morre); o `autostart` continua sem `sleep`
  cego nenhum.
- **Higiene**: `.gitignore` cobre os artefatos de ambiente e o token;
  zero `.bak` versionado; a Test Suite roda a porteira inteira (todos os
  bins e contratos) + os gates cargo; o Canal compila o PKGBUILD
  (integridade). O `SCRIPTS.md` segue fiel (a pele GTK do craft-rice).

---

## 16 · F14 (1.0-133) — a integração desktop (portais XDG, cursor único,
## Firefox nativo), a ergonomia no labwc e a manutenção silenciosa

A rodada de integração determinística (rig indisponível — tudo
auditado contra a árvore e garantido aos rigs via `elite-post-upgrade`/
`.install` e pelos gates). O `pkgrel` **132 → 133 NO MESMO commit**
(lei E41).

- **Portais XDG roteados**: `/etc/xdg-desktop-portal/labwc-portals.conf`
  da casa (`default=gtk;wlr`, `ScreenCast=wlr`, `Screenshot=wlr`) — o
  seletor de arquivos de Flatpaks (Bazaar, Gear Lever) e do navegador
  para de viver o timeout de D-Bus e o Settings chega aos Flatpaks com
  o ESCURO + o Papirus-Dark da casa. Desde a v186 (P3) o mestre viaja em
  `/usr/local/share/elite/xdg-desktop-portal/labwc-portals.conf` e o
  `elite-post-upgrade` o entrega no `/etc` (maior precedência em
  `portals.conf(5)`), sem disputar posse com o `labwc` upstream; o
  `index.theme` do cursor segue a mesma regra (mestre no pacote, entrega
  no pós-upgrade, `default-cursors` segue dono do `/usr/share`).
- **O cursor ÚNICO — XWayland, Flatpaks e o greeter NO VALOR REAL**: a
  perícia da F14 descobriu que a F13 mudou SÓ o comentário do
  `99-elite.conf` — a chave no chão ficou `CursorTheme=Adwaita` e a
  porteira de era casou no texto do cabeçalho. O valor real agora veste
  o Bibata e o contrato é `file_line_exact` no VALOR (com
  `file_hasnt` para Adwaita residual — o tropeço não se repete). O
  `/usr/share/icons/default/index.theme` + o `skel/.icons/default/`
  herdam o MESMO Bibata (o piso do Xcursor para XWayland sem env
  herdado, Flatpaks dentro do sandbox e clientes X11 de queda); o
  post-upgrade entrega o `~/.icons/default/index.theme` ABSENT-ONLY
  por home (a escada do fastfetch E201) e o mestre por usuário viaja no
  pacote.
- **Firefox nativo (o navegador desde a E199 F1)**:
  `MOZ_ENABLE_WAYLAND=1` já era do Bloco 3 do `environment`; a política
  `widget.use-xdg-desktop-portal.file-picker = 1` nasce em
  `/etc/firefox/policies/policies.json` (ISO) e no mestre do pacote —
  o rig recebe por MERGE honesto no `elite-post-upgrade` (python3
  preserva as políticas que já existem; sem python3, backup
  `.bak-elite-f14` antes de qualquer substituição; o JSON alheio nunca
  é destruído). O `/etc/firefox/policies` NUNCA viaja direto no pacman
  (políticas alheias no rig seriam conflito de arquivo e abortariam a
  dose inteira).
- **Ergonomia no `rc.xml` (v1.4)**: as windowRules de CENTRALIZAÇÃO
  (`Center`) para os utilitários de uma vaga — `com.saivert.pwvucontrol`,
  `blueman-manager`/`Blueman-manager`, `Gparted`/`gparted`,
  `lxqt-policykit-agent`/`polkit-gnome-authentication-agent-1` e
  `elite.craft.Pick` — cada identifier é um app NOMEADO (zero regra
  genérica; janelas normais e apps CSD intocados). O
  `XF86AudioMicMute` já vivia no corpo (`swayosd-client --input-volume
  mute-toggle || pactl set-source-mute @DEFAULT_SOURCE@ toggle`) —
  agora contratado e nomeado no papel. A rede de fósseis do rc.xml
  ganha a 1.0-131/132 (o mestre novo veste quem segura a velha).
- **Manutenção silenciosa (lei E75.1)**: `paccache.timer` (o
  **`pacman-contrib` entra no `depends` do PKGBUILD, nos DOIS ramos do
  `pacman -Syu` do CI e na `packages.add`** — o timer pertence AO
  PACOTE), `fstrim.timer` e `systemd-timesyncd.service` habilitados de
  fábrica na ISO (o bloco E25 do customize, ln direto — a escola do
  E17) e de forma idempotente pelo `elite-post-upgrade`; o drop-in
  `paccache.timer.d/override.conf` da casa mantém as ÚLTIMAS 2 versões
  do cache. O `systemd-time-wait-sync` segue MASCARADO (a ESPERA de
  boot é outra coisa — sincronizar não espera ninguém no arranque).
- **A perícia do pacote íntegro**: o audit MOLDE×template descobriu
  que `foot_install`/`foot_rm` (e `grub_rm`/`net_rm`) estavam DEFINIDOS
  mas SEM marcador no template do PKGBUILD — o `foot.ini` da pele do
  terminal nunca chegou aos rigs pela via do pacote. Os quatro
  marcadores vestem o template e a porteira ganha o contrato
  `MOLDE F14` (o audit rodando na suíte — o mesmo tropeço não se
  repete).
- **A experiência de dose**: o `elite-post-upgrade` fecha com o
  **RESUMO FINAL** curto e legível (GRUB/kernel, peles, timers,
  Firefox/portais, sessão) com o veredito honesto — reconfigura o labwc
  vivo NA HORA (a lei E194-b de sempre) e só RECOMENDA reinício quando
  kernel/GRUB mudaram de verdade (kernel mtime > boot corrente).

## 17 · PR 3 (1.0-173.0) — a dock isolada por mesa e o foco sem overlays

Esta regra substitui as políticas históricas de janela cross-mesa descritas
nas Frentes 10–13:

- **Janelas da mesa ativa**: `na_mesa_viva` é a régua comum para indicadores,
  botões dinâmicos/RAW e ações de foco/fecho. Pins permanecem como
  lançadores em todas as mesas; uma janela aberta apenas em outra mesa não
  acende indicador nem é ativada pelo clique — sem janela local, o pin lança
  uma instância na mesa corrente.
- **Mesa ativa visível**: a dock mostra `Mesa n/total`; o scroll no fundo da
  pílula continua usando `DeskStep` e o estado `Workspace` atualiza o marcador
  e a vista.
- **Prioridade global de foco**: todo evento `activated` fecha a gaveta e
  pede o fecho universal (`BusReq::FechaOverlays` → daemon transmite
  `BusMsg::FechaOverlays { who, cards }`), mesmo quando o compositor repete a
  ativação sem transição. A aprendizagem da mesa continua restrita à
  transição real de foco. Cliques que focam, alternam, fecham ou lançam pela
  dock também fecham overlays cruzados antes da ação.
- Os binds `NextWindow`/`PreviousWindow` do labwc não mudam.

## 18 · PR 4 (1.0-174.0) — Sessão + Energia em uma superfície

O cartão do botão ⏻ é a porta única da sessão e da energia. Ele mantém
cinco ações imediatas (Bloquear, Encerrar sessão, Suspender, Reiniciar e
Desligar), dois tempos configuráveis (Bloqueio e Suspender) e Manter
acordado. O timer Tela/DPMS foi removido: `OFF_MIN` legado é ignorado pelo
daemon e sai do arquivo quando `craft-idle` o regrava. A tela permanece
acesa até a suspensão real do logind; não há corte DPMS independente.

O menu do desktop tem uma única entrada para Projeção e uma única entrada
para Sessão. Áudio, Rede e Bluetooth continuam delegados a `pwvucontrol`,
`iwgtk` e `blueman-manager`. A limpeza segura remove apenas caches
regeneráveis de navegadores fechados: `cache2` do Firefox e `Cache`, `Code
Cache` e `GPUCache` do Brave, Chromium e Chrome. Perfis, histórico, senhas
e extensões permanecem intactos.

## 19 · v186 (1.0-186.0) — P1 (janela, indicadores, fecho único, DND sem
## poll) e P3 (posse de portais e cursor)

O `pkgrel` **185 → 186 no mesmo commit** (lei E41).

- **P1.1 — janela maximizada no protocolo**: `WindowInfo.maximized` (serde
  default false), `BusReq::Maximize { id, on }` e `BusReq::Fullscreen
  { id, on }`; o daemon lê o byte 0 do State do toplevel
  (`interpreta_estado`) e chama `set_maximized`/`unset_maximized` e
  `set_fullscreen`/`unset_fullscreen` no handle.
- **P1.2 — indicadores de quatro estados e menu da dock**: `F_MAXIMIZED = 1`
  restaurado; `estados_indicador` veste `.running`, `.focused`,
  `.minimized` e `.outra-mesa`; o menu da dock opera um alvo explícito
  (`alvo_do_app`/`acao_janela`) com Maximizar/Restaurar, Minimizar, Tela
  cheia/Sair da tela cheia e Fechar janela(s).
- **P1.3/P1.4 — fecho universal único**: `BusReq::FechaOverlays { who,
  exceto_pid, cards, painel }` (campos novos aditivos; `cards`/`painel`
  default true) e `BusMsg::FechaOverlays { who, cards }`. O daemon remove o
  `pkill` avulso dos clientes (`sinal_para_comms_exceto`), preserva o card
  autor (`exceto_pid`), pula o `-cp` quando `painel=false` (clique direito
  do relógio é dono do toggle) e preserva o card do chooser quando
  `cards=false` (⏻). Barra, dock e chooser usam a mesma porta
  (`pede_fecho_universal`, `fecha_overlays_cruzados`,
  `envia_req_avulso` com Ack de teto).
- **P1.5 — DND sem polling**: o `timeout_add_seconds_local(30)` morre; a
  lua do DND refresca por evento (`ouve_swaync_subscribe`), pelo gesto do
  relógio (400ms após o `-t`) e pelo fecho cruzado da barra.
- **P3 — posse de portais e cursor**: o pacote não possui mais
  `/usr/share/xdg-desktop-portal/labwc-portals.conf` nem
  `/usr/share/icons/default/index.theme`; masters ficam em
  `/usr/local/share/elite/` e `elite-post-upgrade` entrega
  `/etc/xdg-desktop-portal/labwc-portals.conf` (maior precedência em
  `portals.conf(5)`) e `/usr/share/icons/default/index.theme` (cmp-gated,
  backup `.bak-elite-v186`), preservando a posse de `labwc` e
  `default-cursors`.

---

*Vigente a partir do fechamento da 1.0-116; consolidado nas Frentes 1 a 17
(1.0-119 → 1.0-173.0) e nas doses v186. O registro de cada dose vive em
`docs/releases/`; o histórico integral (1.0-001 a 1.0-114) mora em
`docs/archive/releases/` — quarentena de contexto, não esquecimento.*
