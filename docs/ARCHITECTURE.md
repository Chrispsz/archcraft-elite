# ARQUITETURA — mapa canônico da casa ( estado da árvore v184 )

> Este é o mapa vivo da arquitetura do Archcraft ELITE. Em conflito, valem o
> código e a suíte de contratos (`AGENTS.md` é a constituição); defeitos
> confirmados e pendências ficam em `docs/KNOWN_ISSUES.md` e o método/limites
> da última auditoria em `docs/AUDIT_SUMMARY.md`. Os diários históricos
> (`docs/releases/`, `docs/gestao/`, `docs/CHANGES.md`) não são normas.

## 1. Camadas do repositório

- **`elite/airootfs/`** — camada instalada/ISO: `/usr/local/bin` (bins de
  casa shell e wrappers), `etc/` (systemd, udev, polkit, sddm, network,
  iwd, skel), `usr/lib/systemd/system-sleep/` (hooks `elite-*`), temas e
  assets em `usr/share`/`usr/local/share`.
- **`elite/fragments/elite-customize.sh`** — personalização da ISO (Calamares,
  pacman, units do live/instalado). É consumido pelo build da ISO via
  `scripts/apply-overlay.sh:588`; não entra no pacote `elite-system`.
- **`crates/`** — workspace Rust com **7 membros** (`crates/Cargo.toml`):
  `elite-core`, `elite-daemon`, `craft-dock-rs`, `craft-bar-rs`,
  `craft-dump-rs`, `craft-tools`, `craft-portal-chooser`.
- **`elite/packages.add` / `elite/packages.remove`** — manifesto de pacotes
  da ISO e vetos.
- **`.ci/build.sh`** — fonte única dos PKGBUILDs e do staging do
  `elite-system`; `.ci/guard-pkgrel.sh` cobra o bump de `pkgrel` (E41).
- **`tests/`** — porteira de contratos (`tests/run-tests.sh`, fases em
  `tests/phases/`), simulador de hardware (`tests/hardware/`), smoke do Canal
  (`tests/ci-runtime-smoke.sh`) e rigs de sessão/ISO.
- **`scripts/`** — utilitários de manutenção/desenvolvimento
  (`apply-overlay.sh`, `dev-sync.sh`, `ci-health-check.sh`, etc.).

## 2. Workspace Rust

| Crate | Papel |
|---|---|
| **`elite-core`** | fundação: protocolo do `bus.sock` (`BusMsg`), paths do runtime (`bus_dir`, lock da sessão), persistência atômica (`write_atomic`) e Design System embutido (`assets/theme.css`). |
| **`elite-daemon`** | orquestrador único (`elite-daemon session`): supervisiona superfícies, escuta Wayland/D-Bus/netlink, publica estado no bus e atende pedidos. Também concentra rede, áudio, MPRIS, workspace, idle/gamemode e screensaver. |
| **`craft-bar-rs`** | top bar GTK4 + layer-shell (`gui` feature): pílulas, mídia/MPRIS, relógio/calendário, áudio, rede, bluetooth, sessão e modo de jogo. Binário sem `gui` sai 1 com mensagem honesta. |
| **`craft-dock-rs`** | dock GTK4 + layer-shell: pins, janelas, ícones, popovers/menus em camada. |
| **`craft-tools`** | binários nativos `craft-update`, `craft-clean`, `craft-help`, `craft-audit`, `craft-osd`, além do módulo comum de auditoria (`audit.rs`) e `MenuCamada`. |
| **`craft-dump-rs`** | telemetria (`craft-dump`): coleta de `/proc`, sessão, journal, bus, hardware, XML/semântica labwc; modos `--full` e `--forense`. |
| **`craft-portal-chooser`** | seletor/portal de casa (inclui gravação e `--pauta`); o binário `craft-pick` em `/usr/local/bin` é o wrapper de casa sobre ele. |

## 3. Protocolo do bus e posse

- **Socket:** `${XDG_RUNTIME_DIR}/elite/bus.sock` (default
  `/run/user/$UID/elite`; `ELITE_BUS_DIR` sobrepõe em testes). Ver
  `crates/elite-core/src/lib.rs:45-56`.
- **Mensagens:** um enum `BusMsg` no fio, com publicação de estado
  (áudio, mídia, rede, bluetooth, gamemode, janelas, workspace, hello) e
  pares `Req`/`Ack` para ações; cliente que conecta recebe snapshot inicial.
- **Instância única:** `flock` no lock da sessão (`session.lock`) e nos
  locks das superfícies; a segunda instância sai 0 com papel no log. O
  `elite-daemon` faz reexec in-place preservando o fd do lock
  (`ELITE_LOCK_FD` + marcador `ELITE_LOCK_REEXEC`, fd validado por
  path/fstat/inode/owner e CLOEXEC restaurado) e reconectando os clientes.
- **Escritas e IPC:** `write_atomic` serializa julgamento e rename sob o
  mesmo mutex e poda o mapa de reservas; o bus usa leitura por estado
  (`LeitorQuadros`) para completar quadros fatiados sem bloquear a thread.
- **Posse das superfícies:** dock e portal-chooser revalidam identidade
  (`comm`/dono/starttime via `/proc`) antes de sinalizar e serializam o
  pidfile/lock (`set_len(0)` + `seek`, `gsr.lock` flock).

## 4. Fluxo de boot da sessão

1. **SDDM** (`/etc/sddm.conf.d/elite.conf` → tema `/usr/share/sddm/themes/elite`,
   QML puro; `99-elite.conf` com o chão técnico). Autologin da ISO conforme
   `elite/fragments/elite-customize.sh`.
2. **labwc** lê `~/.config/labwc/{rc.xml,menu.xml,environment}` e executa
   `~/.config/labwc/autostart`.
3. **`autostart` (frame 0):**
   - limpa fósseis em `${XDG_RUNTIME_DIR}/elite/` e poda logs em
     `~/.cache/elite/*.log`;
   - exporta o par NVIDIA quando `/sys/module/nvidia_drm` existe;
   - aplica o arranjo salvo do monitor com `craft-display apply-boot`;
   - sobe `swaybg` (wallpaper do skel ou preto);
   - garante `lxqt-policykit-agent` (comm truncado `lxqt-policykit-`) com QSS
     da casa quando disponível;
   - roda `craft-fix-keys`;
   - garante `gnome-keyring-daemon --start --components=secrets` como
     fallback do PAM (espera até 2s por `gnome-keyring-d`/socket de controle);
   - com `WAYLAND_DISPLAY`: inicia as units `--user` `craft-bar-rs.service` e
     `craft-dock-rs.service` e depois `elite-daemon.service`; sem userd vivo,
     cai em `elite-daemon session &`;
   - aplica tema escuro via `gsettings` e `plugin-list` do blueman
     (`!GameControllerWakelock`);
   - materializa o `XDG_DATA_DIRS` do Flatpak `--user` no `environment` e no
     bus da sessão;
   - **não** sobe mais `udiskie`, `cliphist`, `waybar` nem `swayidle`: o
     automount é do `elite-daemon` (UDisks2) e a vigília é nativa
     (`ext-idle-notify`).
4. **Units `--user` / sistema:** `elite/airootfs/etc/systemd/system/` traz as
   units de sistema (`elite-acpi-wakeup`, `elite-wake-guard`,
   `elite-firstboot`, `elite-keyring-fix`, `elite-session-probe`,
   `elite-sweep`, `scx-lavd` e drop-ins de rede/SDDM/plymouth/etc.).
   `system-sleep/elite-*` orquestra retomada de display, USB e política de
   wake sources.

## 5. Rede, áudio e display

- **Rede:** `systemd-networkd` + `systemd-resolved` + `iwd` (sem
  NetworkManager/ConnMan/wpa_supplicant). Masters em
  `/etc/systemd/network/{10-wired,10-wireless}.network` e drop-ins
  `20-*.network.d/90-elite-f2.conf` com `RequiredForOnline=routable`. O
  feixe visual/CLI é `iwgtk` (pin do repo `[elite-local]`) e
  `elite-abre-rede`; a barra fala pelo bus/polkit. O drop-in
  `systemd-networkd-wait-online.service.d/10-elite-any.conf` usa `--any`
  (corrigir o caminho absoluto: C1).
- **Áudio:** PipeWire + WirePlumber; `wpctl` é a fonte de volume padrão, o
  OSD é `craft-osd`, e a barra/dock leem estado pelo bus. O resume de áudio
  mora no hook `elite-resume-display`.
- **Display:** escolha do dono persiste em `~/.config/elite/displays.conf`
  via `craft-display`; o daemon escuta `wl_output` por evento e chama
  `craft-display save-event`; o wake/recover usa `wlopm` + `craft-display
  recover` com o modo do dono. O hook `elite-resume-display` roda sem PAM
  (`setpriv` + `timeout`).
- **Ferramentas nativas:** `craft-update`/`craft-clean`/`craft-help`/
  `craft-audit`/`craft-osd` vêm do `craft-tools`; `craft-dump` do
  `craft-dump-rs`. Scripts shell de casa continuam em
  `elite/airootfs/usr/local/bin/craft-*` e `elite-*`.

## 6. Empacotamento e canais

- **Pacote único:** `elite-system` concentra os bins de casa, os bins Rust
  compilados no `makepkg`, units, hooks de system-sleep, skel, polkit,
  udev, sddm, temas e schemas (ver o staging em `.ci/build.sh`). O pin
  `iwgtk` acompanha o `[elite-local]`.
- **Canais:** `publish-packages.yml` publica o build de validação na
  prerelease `testing` (com `ci-runtime-smoke.sh` como portão);
  `promover-testing.yml` promove manualmente para a release estável; `build.yml`
  (tag `v*`) constrói ISO + smoke + verificação e publica a release; `tests.yml`
  roda a suíte em todo push (inclusive `docs/**`) e em tags `v*`;
  `verify-install.yml` é o gate de instalação real.
- **E41:** mudança de conteúdo do `elite-system` exige bump de `pkgrel` no
  mesmo commit. O guard atual ainda não cobre todos os caminhos empacotados
  (M1 em `docs/KNOWN_ISSUES.md`).

## 7. Portas de qualidade

- **Porteira:** `bash tests/run-tests.sh` (fases de estrutura, estática,
  cargo, ajuda, compositor, runtime/IPC, display sim, hardware, smoke
  headless, IPC vivo, veredito). GO = 0 falhas.
- **CI:** `tests.yml` (shellcheck, suíte, shfmt informativo) com container
  Arch privilegiado; `build.yml` (shellcheck + suíte + ISO/verify) em tag;
  `publish-packages.yml` (guard E41 + makepkg + smoke + repo-add) no main.
- **Limites atuais:** fases 57/58 e `ci-runtime-smoke.sh` têm SKIPs que
  mascaram falha real (C4); YAML de workflow não é validado no CI (C5);
  shellcheck local e CI divergem (M6); fases 45/55 dependem do host (M9).
  Detalhes e fixes mínimos em `docs/KNOWN_ISSUES.md`.
