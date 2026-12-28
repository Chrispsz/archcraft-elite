# Archcraft Elite

Distribuição live/installer baseada no [Archcraft](https://github.com/archcraft-os/archcraft)
com a camada de otimização do [CachyOS](https://cachyos.org) aplicada de
fábrica: kernel `linux-cachyos-bore` (x86-64-v3), Vulkan de série,
filesystem btrfs com rollback e sessão única labwc (Wayland).

É um *overlay delta*: cada build clona o profile oficial do Archcraft e aplica
a camada `elite/` por cima — sem fork, sempre sincronizada com o upstream.

![Build](https://github.com/Chrispsz/archcraft-elite/actions/workflows/build.yml/badge.svg)
[![Release](https://img.shields.io/github/v/release/Chrispsz/archcraft-elite?label=Release)](../../releases)

## Requisitos

| Requisito | Mínimo |
|---|---|
| CPU | x86-64-v3 (verificação: `/lib64/ld-linux-x86-64.so.2 --help \| grep supported`) |
| RAM | 4 GB (8 GB recomendado; o live pode rodar com *copy to RAM*) |
| Armazenamento | 20 GB para instalação |
| Firmware | Boot UEFI ou BIOS legado |

Alvos de referência testados: **Elite A** (Ryzen 7 5700X + RTX 5060) e
**Elite B** (Ryzen 5 5600 + RX 7600). Qualquer máquina x86-64-v3 é suportada.

## Download e verificação de integridade

Baixe em [Releases](../../releases): `archcraft-elite-<data>-x86_64.iso`
(+ `sha256sums.txt`). Se a ISO vier dividida em partes (limite de 2 GiB por
arquivo do GitHub), as instruções de reconstrução acompanham o release
(`JUNTAR-ISO.md`).

```bash
sha256sum -c sha256sums.txt
```

A integridade não é só recomendação: o CI **re-baixa os assets publicados e
confere os hashes antes de dar a run por encerrada** (GATE 2). Release
truncada não publica.

## Instalação

1. Grave a ISO em pendrive (Ventoy, Rufus, `dd`).
2. Boot pela entrada desejada (abaixo).
3. Abra o **Archcraft Installer** (Calamares) na sessão live — btrfs é o
   filesystem default.
4. Ao terminar, remova a mídia e reinicie. O primeiro boot executa a
   configuração automática por hardware (`elite-firstboot.service`) e pede
   um reboot.
5. Certificação do sistema: `elite-status`.

### Menu de boot

| Entrada | Uso |
|---|---|
| **Archcraft Elite (AMD · Copy to RAM)** | Default; `amdgpu.ppfeaturemask=0xffffffff` (destrava undervolt/OC no LACT; inerte em NVIDIA) |
| **Archcraft Elite (NVIDIA · Copy to RAM)** | Driver `nvidia-open` **pré-compilado contra o kernel BORE no build** — early-KMS desde o live, sem rede |
| **Archcraft Elite (Nomodeset · rescue)** | Sem copy-to-RAM, para máquina com pouca memória |

No rig AMD, a instalação remove o stack NVIDIA inteiro — cada disco nasce com
o driver do próprio hardware.

## O que a ISO contém

| Camada | Componente |
|---|---|
| Kernel | `linux-cachyos-bore` x86-64-v3 (único; rollback via snapshot btrfs no GRUB) |
| Sessão | labwc (Wayland, única) + **craft-bar-rs** (top bar nativa) + **craft-dock-rs** (dock nativa) + swaync + **craft-pick** (o seletor universal) + foot + nwg-drawer |
| Dock | `craft-dock-rs` — GTK4 + layer-shell em Rust (E134 — a era PyGObject acabou), ícones reais do tema, SEMPRE visível (zona exclusiva — maximizadas respeitam a faixa); esconder em qualquer momento é **W-S-d**, inclusive em tela cheia |
| Top bar | `craft-bar-rs` (GTK4 + layer-shell, Rust): relógio pt_BR + calendário no clique, player MPRIS pelo fio (Play/Pause no clique · scroll com debounce de 300ms para a faixa · direito foca o player), áudio/mic com mute e scroll instantâneos (mixer `pwvucontrol` no esquerdo, mic com passo de 5%), **rede inteligente na pilha nativa** (E200 F2: o ouvidor D-Bus do daemon lê o iwd + o systemd-networkd por evento — o ícone veste o MEIO selecionado persistido em `net-mode` — esquerdo abre a porta única `elite-abre-rede` (o iwgtk PINADO da Política A E201 — porta padrão; o iwctl no foot é o fallback), direito alterna o meio (rádio por `iwctl` · link por `networkctl`, a regra polkit veste o wheel), scroll TROCA Cabo ↔ Wi-Fi com toast único), Bluetooth (esquerdo `blueman` · direito power · scroll conecta o último pareado), modo de jogo de 1 clique (scroll alterna o perfil de energia), bateria e sessão — tudo nativo, zero waybar, zero Python |
| Diagnóstico | `craft-dump` — o "btop completão" v2.0: abre com o veredito da sessão (probe + units falhados) e traz a tabela REAL de janelas do toplevel, pins, driver da GPU em uso, monitores (wlr-randr), rede, áudio, temperaturas, boots, rollback, pacotes e logs num arquivo (com `--upload` p/ URL curta) |
| Scheduler | `ananicy-cpp` com regras CachyOS — o scheduler é o BORE do kernel (scx userspace saiu na v2.2) |
| Tuning | `cachyos-settings`, zram zstd, sysctl/udev próprios, BBR + fq |
| Gaming | gamemode, gamescope, mangohud, Vulkan loaders 64/32-bit + ICDs RADV/Intel de fábrica, `vm.max_map_count=1048576` + userns ilimitado (`99-elite-gaming.conf` — o runtime UE5/Proton/EAC v2 de série), Secret Service (`gnome-keyring` — tokens OAuth de launchers/Flatpaks sem prompt), LACT, resources (monitor de sistema) |
| Secure Boot & Dual-boot | ISO Live com cadeia assinada (shim Microsoft → GRUB → kernel; **uma confirmação MOK** no 1º boot), `os-prober` + `GRUB_DISABLE_OS_PROBER=false` (Windows no menu do GRUB), `elite-secureboot` guiado no instalado (`sbctl enroll-keys -m` — Microsoft preservadas; v181/P1: sonda as DUAS casas de chaves do sbctl, **nunca assina o kernel EAC** — em rig com traje EAC o guiado aponta `sudo eac-setup` e não toca em nada) — guia: `docs/SECUREBOOT-GAMING.md` |
| GPU | NVIDIA open pré-compilado no build (rig A) / RADV (rig B) |
| Arquivos | Thunar + tumbler (GUI), **iwd + systemd-networkd + systemd-resolved + `iwgtk`** para rede (a pilha 100% userspace do systemd; E201 — Política A: o iwgtk é o ÚNICO build externo PINADO da casa, tag + sha256 no CI, publicado junto do elite-system no `[elite-local]`; a queda é o `iwctl` oficial no foot quando o binário ausenta) e blueman para bluetooth, craft-extract para extrair (verbo da casa — o thunar-archive-plugin saiu na E46; o Comprimir saiu na E72 por ordem do dono; file-roller de [extra] fica para abrir/gerenciar (E200 F3 — o xarchiver de era aposentou)) |
| Navegador | Firefox (repo oficial [extra] — E199 F1: a build externa do Brave aposentou; zero código da casa na ponta) |
| Rollback | btrfs + **Btrfs Assistant** no Snapshots (E198 T1 — o par do snapper: criar/agendar/restaurar subvolumes e snapshots pelo gerenciador Qt completo de [extra], ZERO código próprio na ponta, nascido na MESMA dose pelo depends=) + snapper + grub-btrfs (snapshot no menu do GRUB — a porta do rollback de sempre) |

Debloat do upstream no teto do que não quebra o sistema (impressão e
scanner — instaláveis sob demanda, ver abaixo —, cloud-init, sessões
Openbox/BSPWM/X11, terminais extras, fontes CJK…, e o teto extra da
v2.3.0: temas de ícones/GTK/cursors, wallpapers, xorg, GStreamer, DDX).

### Impressão e scanner sob demanda (F5)

A dose não carrega mais a linha de impressão: o rig sem impressora
poupa ~400 MB e o `cups.socket` deixa de acordar a cada atualização.
Quando uma impressora (ou scanner) entra na mesa, NUM comando:

```sh
sudo pacman -S cups cups-filters system-config-printer simple-scan sane-airscan sane
```

A linha volta inteira com socket activation (`cups.socket` — 0 MB em
repouso), a GUI de configuração e o simples-scan do menu de aplicativos. Lista completa, pacote a
pacote, com justificativa e comando de restauração: [docs/CHANGES.md](docs/CHANGES.md).

## Teclas principais

| Combinação | Ação |
|---|---|
| `Super` | Launchpad (grade de aplicativos) |
| `W-Enter` | Terminal (foot) |
| `W-f` / `Alt-Enter` / `A-F11` | Tela cheia (ToggleFullscreen do compositor — os jogos Proton/XWayland incluídos) |
| `C-A-f` | Gerenciador de arquivos (Thunar) |
| `W-n` | Editor de conexões de rede (edição avançada) |
| `W-Shift-b` | Bluetooth (blueman-manager) |
| `W-a` | Mixer de áudio |
| `W-p` / `W-Shift-p` | Screenshot (região / tela inteira) |
| `W-l` | Tela de bloqueio (hyprlock) |
| `W-Shift-d` | Dock: mostrar/esconder (a dock é SEMPRE visível — esconder é escolha do usuário, v2.3.4) |
| `Alt-Tab` | Alternar janelas |

Top bar: botão de Aplicativos à esquerda (abre/fecha a gaveta), relógio no
centro exato (clique: painel do swaync · direito: Não Perturbe com o sino
acendendo · hover: calendário), game/player/áudio/mic/rede/bluetooth/bateria/
sessão à direita — clique esquerdo abre a ferramenta, direito é a ação rápida.

## Gerenciamento e rollback

- `elite-status` — certificação do sistema (drivers, serviços, tuning).
- `elite-tune` — tuning interativo; `--dry-run` simula sem escrever; `--apps`
  instala aplicativos opcionais (Steam, Lutris, OBS, escritório).
- Toda alteração de arquivo gera backup `.bak.<timestamp>` junto ao original.
- Rollback do sistema: snapshots **snapper** — criar/restaurar pelo `craft-rollback`
  (menu Sessão) e boot de snapshot no GRUB (grub-btrfs).
- Rollback dos repositórios: remover as seções `[cachyos*]` do
  `/etc/pacman.conf` e `sudo pacman -Qqn | pacman -S -`.
- Chave GPG CachyOS importada; o pacman original do Arch é preservado
  (o fork do CachyOS não é instalado).

## Atualizações

A distro se mantém viva — cada peça no ritmo do risco que ela carrega:

| Cadência | O quê | Como |
|---|---|---|
| **Sob demanda** (você no comando) | O sistema inteiro + o código da casa | `craft-update` (menu "Atualizar sistema") ou `elite-update` — `-Syu` com snapshot **PRE/POST do snapper** (quebrou? o GRUB liga o snapshot e o rollback é um reboot), aviso de reboot quando o kernel muda, `ParallelDownloads = 5` |
| **Canal testing** (todo push) | O pacote `elite-system` de validação | `publish-packages.yml` publica na prerelease `testing`; a promoção à estável é gatilho humano (`promover-testing.yml`) |
| **ISO de fábrica** (evento de release) | A ISO completa | tag `v*` (ou *Run workflow*) → build com os gates de release |

E128 (2026-11-20): NENHUM timer roda update no boot ou em background —
a casa aposentou a cadência ao ligar
(`elite-bootupdate`) e a semanal (`elite-sysupdate`): boot instantâneo, sem
gargalo de I/O no arranque, sem briga de lock, sem partial upgrade escondido.
A atualização é 100% sob demanda e o usuário de `wheel` sobe a dose sem
senha (regra `49-elite.rules` — polkit narrow, sem wildcard).

O fim do "erros persistem após atualizar" continua sendo o canal: a cura no
repositório chega à sua máquina no próximo `craft-update`, sem formatar, sem
reinstalar — e as configurações de usuário nunca são tocadas.

## Build

### CI (GitHub Actions)

O pipeline completo roda em **tag `v*`** (ou *Run workflow*):

```
lint → build → verify → verify-install → release (GATE 1 + GATE 2)
```

- **lint** — shellcheck bloqueante em todos os scripts shell.
- **build** — container Arch privilegiado; o log é varrido pela forense
  (`scripts/log-forensics.sh`) e erro silencioso derruba a run.
- **verify** — boota a ISO no QEMU com a cmdline REAL da entrada default e
  exige: boot completo, zero shell de emergência, zero binário não-executável,
  **zero unidade systemd em failed** e **sessão gráfica viva com a barra e a dock**
  (probe obrigatório quando o runner tem KVM).
- **verify-install** — reproduz a cadeia Calamares inteira (unpackfs → btrfs,
  hash do vmlinuz, mkinitcpio, GRUB) e boota o disco instalado no QEMU.
- **release** — GATE 1: o artifact bate com o `sha256sums.txt` selado dentro
  dele; GATE 2: re-download dos assets publicados e nova conferência.

Push de branch **não** constrói ISO — roda a suíte de contratos
(`tests.yml`, ~8 min, fases 1→6.3). Isso é intencional: build de ISO é evento
de release, não de commit.

O cache de pacotes (`.ci-cache`) persiste entre runs — a lista de pacotes em
`elite/packages.*` é a chave; os índices de repositório (`.db`) nunca são
cacheados (lição de mirror skew dos runs #17-#19).

### Local (Arch Linux, requer archiso e privilégios)

```bash
bash scripts/apply-overlay.sh
cd elite-build/profile && sudo ./mkarchcraftiso -v -w /tmp/iso-work -o out .
```

## Estrutura do repositório

```
.github/workflows/build.yml           CI de release: lint → build → verify → verify-install → release (tag v* ou dispatch)
.github/workflows/tests.yml           Suíte de contratos (todo push que toca código — e a suíte é GATE do release via build.yml)
.github/workflows/publish-packages.yml Canal testing: publica o elite-system na prerelease a cada push de conteúdo
.github/workflows/promover-testing.yml  Promoção testing → stable (gatilho humano, workflow_dispatch)
.github/workflows/verify-install.yml   Gate de instalação (QEMU, workflow_call)
.ci/build.sh                         Lógica de build dentro do container Arch
scripts/apply-overlay.sh             O delta: clona o upstream e aplica a camada Elite
scripts/log-forensics.sh             Varredura fatal do log de build
elite/                               A camada Elite (packages, airootfs, fragments)
tests/                               As fases de contratos (estáticas → release)
docs/                                Documentação técnica (ver abaixo)
```

## Documentação

| Documento | Conteúdo |
|---|---|
| [docs/CHANGES.md](docs/CHANGES.md) | Delta completo vs. upstream, versão a versão, com justificativas |
| [docs/SCRIPTS.md](docs/SCRIPTS.md) | Uso, dependências e reversão de cada script |
| [docs/BUILDING.md](docs/BUILDING.md) | Pipeline de build em detalhe: estágios, cache, tempos, diagnóstico |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | O que cada gate PROVA — e o que não prova (contrato de honestidade) |

## Créditos e licença

- [Archcraft](https://github.com/archcraft-os/archcraft) — Aditya Shakya
  (adi1090x): profile, rice e `mkarchcraftiso`. Este projeto é um overlay; o
  sistema base é dele.
- [CachyOS](https://cachyos.org) — kernel BORE, repositórios v3, settings e
  boosters.
- Arch Linux, Valve (gamemode/gamescope/Proton).

MIT para os arquivos deste repositório ([LICENSE](LICENSE)). O profile do
Archcraft clonado em tempo de build e os pacotes instalados mantêm as licenças
dos projetos de origem.
