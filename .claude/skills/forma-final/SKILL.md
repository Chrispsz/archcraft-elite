# SKILL · Forma Final (veto arquitetural)

> Guardião da régua permanente: `docs/FORMA-FINAL.md` é o gabarito.
> Antes de QUALQUER código ou pacote novo, passe por este checklist.

## Checklist de veto (ordem obrigatória)

1. **É orquestração ou identidade da casa?** Se não for bar/dock/daemon/
   lock/idle/craft-* da casa, **não escreva código** — procure o pacote.
2. **O pacote candidato está na matriz de domínios?** (FORMA-FINAL §3).
   Estar fora exige justificativa ESCRITA no commit com prova de que
   nenhum item da linha serve.
3. **O código novo é zero-polling?** Nenhum loop periódico: `epoll`/
   `inotify`, `procfs`/`sysfs` por mudança, D-Bus `zbus` por sinal,
   protocolo Wayland nativo. Pergunta "mudou?" = veto.
4. **É Python residente?** Veto. Interpretador de ferramenta roda e morre.
5. **Adiciona GTK4/GDK ao `elite-daemon`?** VETO ABSOLUTO — o daemon é
   100% livre de toolkit (L-FINAL-3). Janela é superfície finca
   (`craft-bar-rs`/`craft-dock-rs`) ou efêmera (`craft-lock`/`craft-idle`).

## Limites medidos (leis L-FINAL-1..8)

| Alvo | Teto |
|---|---|
| CPU em repouso | `0,0%` (L-FINAL-1) |
| Latência de UI | `< 16 ms` (L-FINAL-2) |
| `elite-daemon` RSS | `< 10 MB`, sem GTK4 (L-FINAL-3) |
| `craft-bar-rs` / `craft-dock-rs` PSS | `< 25 MB` cada, via `/proc/<pid>/smaps_rollup` (L-FINAL-4) |
| Boot até sessão | `< 3 s` (L-FINAL-5) |
| Chaveiro | `>= 1024 B` em `pubring.gpg`/`pubring.kbx` + `chmod 0755 /etc/pacman.d/gnupg` (L-FINAL-6) |

Pós-congelamento: só chaves PGP e ISOs periódicas (§1 da FORMA FINAL).

## Matriz de domínios (resumo de mão)

Núcleo=elite-system · Kernel=cachyos-bore+scx_lavd · Rede=connman+connman-gtk ·
Áudio/BT=pipewire+pwvucontrol/bluez+blueman · OSD/Notif=swayosd/swaync ·
Snapshots=snapper+btrfs-assistant+snap-pac+grub-btrfs · Launcher/Term=nwg-drawer+fuzzel/foot ·
Apps=papers/gnome-text-editor/mpv/imv · Hardware/Jogos=coolercontrol/lact/gamemode+mangohud+gamescope+goverlay ·
Navegador=firefox (Brave aposentado) · Pacotes/Partições=octopi+yay/gparted ·
Polkit/Chaveiro=lxqt-policykit/craft-fix-keys · Energia=logind+wake-guard+power-profiles-daemon ·
Firewall=ufw+gufw (reversão E14) · Impressão=cups+cups-filters+system-config-printer+simple-scan+sane-airscan (socket activation).

## Regras de ouro

- Conflito FORMA-FINAL × AGENTS.md: a constituição decide; divergência
  registrada e harmonizada no MESMO commit.
- Meta sem número não é contrato — toda promessa vira medição.
