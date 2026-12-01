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

---

*Vigente a partir do fechamento da 1.0-116. O registro de cada dose vive
em `docs/releases/`; o histórico integral (1.0-001 a 1.0-114) mora em
`docs/archive/releases/` — quarentena de contexto, não esquecimento.*
