# Secure Boot & Gaming — o guia direto da casa (F16)

> **Versão**: 1.0-141 (Frente 16 + F21) → v160 · **Doc**: `/usr/local/share/elite/docs/SECUREBOOT-GAMING.md`
> **Fonte**: wiki CachyOS (Secure Boot Setup + Easy Anti-Cheat Linux v2), Bazzite,
> Fedora/Ubuntu (shim-signed), Arch Wiki (sbctl/gnome-keyring) — sintetizadas
> para a experiência mais direta possível, **sem pacote, atalho ou regra
> específicos de nenhum jogo**.

---

## 1. O que JÁ VEM PRONTO de fábrica

| Peça | Estado | Onde |
|---|---|---|
| **ISO Live dá boot com Secure Boot ATIVO** | cadeia `shim` (assinado pela Microsoft) → GRUB assinado → kernel assinado; exige **uma única confirmação do MokManager** no primeiro boot | pendrive/ISO |
| **Dual-boot com Windows** | `os-prober` na ISO + `GRUB_DISABLE_OS_PROBER=false` cravado no `/etc/default/grub` (instalação e dose) | GRUB |
| **Runtime de jogo (sysctl)** | `vm.max_map_count = 1048576` + `kernel.unprivileged_userns_clone = 1` | `/etc/sysctl.d/99-elite-gaming.conf` |
| **Secret Service** (tokens OAuth de Steam/Heroic/Epic, nativos e Flatpaks) | `gnome-keyring` na ISO/depends + daemon no frame 0 (sem prompt) + `pam_gnome_keyring` no login do SDDM | autostart + PAM |
| **Vulkan 64/32-bit** | `vulkan-icd-loader` + `lib32-vulkan-icd-loader` + ICDs do seu vendor em 64 **e** 32 bits (Radeon/Intel — v160: o stack lib32 do gaming embarca na ISO) + `gamescope` + `gamemode` | packages.add |
| **Diagnóstico** | `craft-doctor` e `elite-tune --status` mostram UEFI/TPM/Secure Boot/sysctl/ICDs (bloco informativo) | qualquer terminal |
| **Motor do Secure Boot no instalado** | `sbctl` (depends do elite-system; hook do pacman **dormente** sem chaves — reassina sozinho quando elas existem) | `elite-secureboot` |

**O que NÃO acontece sozinho (por lei)**: nenhuma atualização de pacote cria,
matricula ou altera chaves de Secure Boot/NVRAM. O `elite-post-upgrade`
**nunca** toca em chaves — Secure Boot no sistema instalado é gesto explícito
seu, via `elite-secureboot`.

## 2. O único ajuste na BIOS (uma vez)

1. **Boot UEFI** (não Legacy/CSM) — o Secure Boot só existe no mundo UEFI.
2. **TPM 2.0 ligado** — AMD **fTPM** ou Intel **PTT** (menu Security/Advanced
   → TPM/Security Device). É o *measured boot* que o EAC Linux v2 exige.

Confira sem reiniciar: `elite-tune --status` → bloco `boot & gaming`
(`UEFI` + `TPM 2.0 presente`).

## 3. A ISO Live com Secure Boot ligado (o pendrive)

A ISO já nasce com a cadeia assinada. Em placa com Secure Boot **de fábrica**:

1. Dê boot pelo pendrive/ISO — o `shim` carrega e falha ao verificar o GRUB
   (a chave da ISO ainda não é conhecida). **O MokManager abre sozinho**.
2. No MokManager: **Enroll key from disk** → navegue até
   `\EFI\BOOT\elite.cer` → **Enroll key** → confirme → **Reboot**.
3. Boot pelo pendrive de novo — pronto: GRUB e kernel verificam, o menu da
   casa aparece. **Uma única confirmação por mídia** (cada ISO traz chave
   nova — sem chave privada em repo público, por lei).

> Nota NVIDIA no live: com Secure Boot ativo o módulo dkms do driver não
> carrega no live (não é assinado pela chave da mídia) — use a entrada
> **AMD/default** para o pendrive; no sistema instalado veja o §6.

## 4. O sistema instalado: `elite-secureboot` (o guiado)

```sh
sudo elite-secureboot            # guiado completo (ou: elite-tune --secureboot)
elite-secureboot --status        # o retrato read-only, sem root
```

O guiado é **idempotente** (rodar de novo só verifica) e faz, na ordem:

1. **Preflight** — UEFI, TPM 2.0, estado atual (`sbctl status`);
2. **Chaves suas** — `sbctl create-keys` (pula se existirem);
3. **Matrícula com a Microsoft preservada** — `sbctl enroll-keys -m`
   (a flag `-m` é lei da casa: sem ela o firmware recusaria o **Windows ao
   lado** e o OptionROM da GPU no próximo boot);
4. **GRUB na receita CachyOS** — `grub-install` com módulo `tpm` e sem shim
   lock, assinado com sua chave;
5. **Kernels assinados** — todos os `/boot/vmlinuz-*` entram na base do
   sbctl (o hook do pacman reassina sozinho nas próximas atualizações);
6. **Prova final** — `sbctl verify` lista cada peça assinada.

Se o firmware não estiver em **Setup Mode**, o guiado para com a instrução
exata (BIOS → Secure Boot → *Delete/Reset keys*; atalho:
`systemctl reboot --firmware-setup`) — nada é alterado sem sua confirmação.

**Dual-boot Windows**: as chaves Microsoft ficam na NVRAM (`Vendor Keys:
microsoft`) e o `os-prober` coloca o Windows no menu do GRUB automaticamente.
Se o Windows usa **BitLocker**, tenha a chave de recuperação à mão antes de
matricular (a troca de chaves muda o que o TPM mede e o Windows pode pedir a
chave uma vez).

## 5. O runtime de jogo (já vestido, nada a fazer)

- **`vm.max_map_count = 1048576`** — UE5/Proton sem ENOMEM no meio da
  partida (o valor padrão das referências CachyOS/Fedora/Ubuntu);
- **`kernel.unprivileged_userns_clone = 1`** — sandboxes do usuário:
  pressure-vessel (Steam), bwrap (Flatpak), browsers;
- **Secret Service** — `org.freedesktop.secrets` no ar desde o frame 0; os
  launchers guardam tokens OAuth sem prompt (o keyring de login destrava com
  a senha do login via PAM);
- **Vulkan** — loaders 64/32-bit + ICDs do vendor em 64 **e** 32 bits (v160:
  `lib32-mesa` + ICDs i686 embarcam — Proton 32-bit/BattlEye/EAC v2
  out-of-the-box); confira: `ls /usr/share/vulkan/icd.d/` (ou o bloco do
  `craft-doctor`);
- **Sessão** — `WINEDEBUG=-all` no `/etc/environment.d/10-elite-gaming.conf`
  (o spam de debug do wine calado para os launchers nativos — v160).

### Secure Boot × Kernel Lockdown — dois bichos diferentes (v160)

O **Secure Boot** é do **firmware**: a cadeia UEFI verifica cada peça do
boot (a efivar `SecureBoot-*` diz `1`/`0`). O **Kernel Lockdown** é um
**LSM do kernel**: quando ativo (`[integrity]` ou `[confidentiality]` em
`/sys/kernel/security/lockdown`), ele veda `kmem`/`/dev/mem` do root e
**módulos de kernel não assinados** *mesmo depois* de um boot sem Secure
Boot. Um pode existir sem o outro — são camadas independentes.

**O caso que ensina** (o rig dump da casa): o `coolercontrold` reportava
"bloqueado por SecureBoot" — mentira dupla. A sonda Super-I/O dele é
bloqueada pelo LSM `[integrity]` (leitura crua de hardware é exatamente o
que o lockdown veda), e o Secure Boot daquela máquina nem estava na
jogada. Quem lê "SecureBoot" no papel de um daemon de hardware deve
checar **os dois** fatos, cada um na sua casa:

```sh
cat /sys/kernel/security/lockdown          # o LSM do kernel: [integrity] = lockdown ativo
od -An -tu1 -j4 -N1 /sys/firmware/efi/efivars/SecureBoot-*   # o firmware: 1 = ligado
```

O juiz da casa lê os DOIS como campos **separados**:
`craft-audit gaming-eac /` (o retrato da era EAC — kernel, `/dev/ntsync`
0666, `max_map_count`, `ulimit -n`, scx-lavd, runtimes 32/64 e os dois
bichos destas linhas). Sem efivarfs (legacy BIOS) o Secure Boot é
**desconhecido** — nunca reportado como "desligado".

Com lockdown em `[integrity]`, módulo de terceiro (o driver NVIDIA dkms)
precisa de assinatura própria — o fluxo MOK do §7. Com Secure Boot
desligado e sem lockdown, nada disso é exigido. **Não é doença** nenhum
dos dois estados — são escolhas com consequências nomeadas.

### gamescope no labwc (a moldura de jogo)

```sh
# uma partida com filtro + HDR-ready + VRR-friendly:
gamescope -W 2560 -H 1440 -r 144 -f -- %COMMAND%        # ou o binário do jogo
# gamemode junto (o boost sob demanda da casa):
gamemoderun gamescope -f -- steam
```

O `gamescope` é uma nested compositor session — janela no labwc com o jogo
dentro (scaling/sharpness/limite de FPS). O `gamemode` já está integrado ao
`craft-game` da casa (o toggle do menu liga/desliga o modo jogo).

## 6. EAC Linux v2 — o traje que veste sozinho (F21 · 1.0-141)

A base F16 entrega **tudo que é plataforma**: Secure Boot com chaves suas +
Microsoft, TPM 2.0 (measured boot), lockdown de integridade, módulos com
assinatura exigida, `max_map_count`/userns, Vulkan, Secret Service.

O **EAC Linux v2** (a geração nova do Easy Anti-Cheat) é mais estrito: exige
**kernel assinado por chave que a Epic confia** (Microsoft/fedora/CachyOS-EAC
— chave própria de `sbctl` não entra na lista dele). **Este traje agora veste
sozinho** (F21 — o manual de quatro comandos de era morreu):

| Gatilho | O que acontece | Quando |
|---|---|---|
| **A dose** (`elite-post-upgrade`) | `elite-eac --ensure`: instala `linux-cachyos-eac` + `systemd-boot-cachyos-signed` + `cachyos-eac-signing-key` (se faltarem) e roda o `eac-setup` oficial | todo `pacman -Syu` |
| **O launcher entra** (`elite-eac-launcher.hook`) | o mesmo `--ensure` dispara na MESMA transação que instala Steam/Heroic/Lutris | `pacman -S steam` |
| **Sem launcher** | o ensure **cala** (nada de kernel dedicado em máquina sem jogo) | sempre |

O desenho respeita a **lei da frente 16**: nenhum material criptográfico do
firmware é criado ou alterado (as chaves suas seguem no gesto explícito do
`elite-secureboot`) — o traje EAC é **pacote + entrada de boot própria**
(systemd-boot assinado pela CachyOS-EAC, coexistindo com o GRUB da casa no
menu do firmware). O `eac-setup boot` (o reboot **para** a entrada EAC)
**nunca corre sozinho**: bootar pelo kernel EAC é a escolha do momento de
jogar, não da dose.

**O que ainda é seu (e só seu):**
1. **BIOS**: TPM 2.0 (fTPM/PTT) + IOMMU ligados — confira sem reiniciar:
   `elite-eac --status` (o retrato read-only com cada peça e a pendência
   nomeada; `elite-tune --status` mostra a linha `traje EAC v2` no bloco
   boot & gaming);
2. **Bootar pela entrada EAC** quando for jogar o título protegido (o menu
   do firmware ou o próprio `sudo eac-setup boot`, se preferir o atalho) —
   o boot normal da casa não muda em nada.

Fluxo completo do jogador de Fortnite: instala o Steam (ou Heroic) → o hook
veste o traje na mesma transação → liga TPM/IOMMU na BIOS uma vez → no dia
do jogo, boot pela entrada EAC → Proton + EAC runtime Linux. **Zero comando
manual de configuração.**

## 7. NVIDIA + Secure Boot no instalado (a nota honesta)

Kernel e GRUB assinados funcionam em qualquer GPU. O **módulo** do driver
NVIDIA (dkms) precisa de assinatura própria quando o lockdown está ativo —
o fluxo canônico é o par MOK/dkms:

```sh
sudo dkms mokgenkey        # gera o par de módulos
sudo mokutil --import /var/lib/dkms/mok/MOK.der   # matricula no próximo boot
```

Rigs AMD não têm esta pendência (o driver é in-tree). Se não quiser
assinar módulos, o sistema segue 100% funcional com Secure Boot **ligado**
— apenas o driver NVIDIA exige o passo acima depois de `elite-secureboot`.

---

*Indexado em `SCRIPTS.md` e `README.md` · frente 16 · `docs/releases/1.0-135.md`*
