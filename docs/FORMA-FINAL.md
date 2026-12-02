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
| **Energia** | `logind` + `wake-guard` + `power-profiles-daemon` | extra / próprio | Suspend real + perfis. |
| **Firewall** | `ufw` + `gufw` | extra | **Reversão consciente de E14:** netfilter no kernel, `0 MB` RAM. |
| **Impressora / Scanner** | `cups` (`cups.socket`) + `cups-filters` + `system-config-printer` + `simple-scan` (`sane-airscan`) | extra | **Reversão consciente de debloat:** socket activation, `0 MB` em repouso. |

A matriz é **fechada**: pacote novo fora dela precisa provar por que
nenhum item da linha não serve. A casa não mantém fork próprio do que o
mundo já mantém bem.

## 3a · Política A ratificada — a fila `makepkg` do CI (E201)

**Um build externo único pinado** (`iwgtk`, por tag upstream +
`sha256sums` dos bytes exatos — `.ci/build.sh`), publicado **junto do
`elite-system`** no repositório local da casa (`[elite-local]`), além
dos **shims internos vendados estritamente necessários**. A fila REAL
do `makepkg` do CI é EXATAMENTE:

| Pacote | Natureza | Por que segue |
|---|---|---|
| `iwgtk` | **Build externo pinado (Política A)** | A GUI GTK4 do iwd é AUR-only nos mirrors; tag `v0.9` + sha256 pinados, guard alta mata a build em divergência, o canal publica com o elite-system e o `elite-post-transaction` veste no rig. |
| `qt5-virtualkeyboard` | Shim interno (stub vazio) | Dependente vivo: o `archcraft-sddm-theme` da greeter declara a dep Qt5 vestigial (o sddm-git é Qt6); o stub satisfaz o solver SEM runtime. |
| `wlrctl` | Shim interno (fonte vendada + sha256) | Dependente vivo: o `elite-daemon` o invoca no pulo de mesa `W-<n>` (`workspace.rs` — `wlrctl keyboard type`); fora dos repos oficiais, a fonte vive em `vendor/`. |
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

A forma final **reverte remoções anteriores** que o uso real condenou:
`ufw`, `gufw`, `cups` e `cups-filters` saem do bloco de debloat de era
(**E14** em `elite/packages.remove:50-55,87` e a varredura
`customize:497-508` do `elite/fragments/elite-customize.sh`) e voltam
como cidadãos de `packages.add` — **a dose de aplicação deve editar
`packages.add`, `packages.remove` e `customize` JUNTOS**: remover as
quatro entradas de `packages.remove`, adicioná-las em `packages.add`
(com `system-config-printer`, `simple-scan` e `sane-airscan`), e
habilitar `ufw.service` + `cups.socket` no bloco `customize`. Editar um
lado sem o outro é a esquizofrenia add∩remove que a porteira já caçou.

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
  - **Decoração global SSD**: `<decoration>server</decoration>` no core
    + `<windowRule serverDecoration="yes" />` antes das regras
    específicas — a moldura é do SISTEMA em TODO programa (inclusive
    GTK4/libadwaita como `pwvucontrol`); migração idempotente no
    `craft-rice`/`elite-heal-sessao`/`elite-post-upgrade`.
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

---

*Vigente a partir do fechamento da 1.0-116; consolidado nas Frentes 1 a 4
(1.0-119 → 1.0-123). O registro de cada dose vive em `docs/releases/`;
o histórico integral (1.0-001 a 1.0-114) mora em `docs/archive/releases/`
— quarentena de contexto, não esquecimento.*
