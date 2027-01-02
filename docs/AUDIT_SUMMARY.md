# AUDIT SUMMARY — revisão read-only da árvore v182 (2026-12-30)

> **Escopo original:** auditoria completa e somente leitura de código,
> scripts, configurações e `airootfs`, com registro dos achados em
> `docs/KNOWN_ISSUES.md` e atualização da documentação viva. **Nenhum código
> de produção foi editado naquela rodada e nenhum commit foi criado.**
>
> **Atualização 2026-12-30 (pós-aprovação, Lotes 1–4):** os quatro lotes
> foram aplicados e commitados em `5590ab82`, com `pkgrel=184.0` no mesmo
> changeset (E41) e contratos na fase 20 (mais rig 45 e matriz de hardware
> onde aplicável). Os ajustes P0 e de CI desta frente entraram em
> `pkgrel=185.0` no commit `a98b1b5f`.
>
> **Atualização 2027-01-01 (v186):** a árvore de trabalho sobe para
> `pkgrel=186.0` (E41) com a dose P1/P3 — janela maximizada no fio
> (`WindowInfo.maximized`, `BusReq::Maximize`/`Fullscreen`), indicadores de
> quatro estados e menu de janela da dock, fecho universal único de
> overlays (`BusReq::FechaOverlays` com `exceto_pid`/`cards`/`painel` e
> `envia_req_avulso`, sem `pkill`/`publish` avulsos nos clientes), DND sem
> polling de 30s (P1.5) e entrega de portais/cursor por `elite-post-upgrade`
> sem disputa de posse com `labwc`/`default-cursors` (P3). Contratos novos
> na seção v186 da fase 20 e contratos F20/F31/v178 ajustados ao verbo
> único.
>
> - **Lote 1** — C1, C2, C3, C12, M3, M4 e L3 (rede/boot, display, zero
>   Python no `elite-select`, `gnome-keyring`, GRUB duplicado).
> - **Lote 2** — C6, C7, C8, C9, C10, C11, C13, M5 e M10 (posse/locks,
>   reexec do lock, PID/identidade da dock e do seletor, `write_atomic`,
>   leitura de quadro do bus, hook de rede por link, `screensaver`, versão
>   única Cargo/PKGBUILD/daemon).
> - **Lote 3** — C4, C5, C14, M1, M6, M7, M8, M9, L1, L2 e L4 (portões
>   honestos, juiz YAML não-Python, seleção por `sort -V`/checksum/stable
>   nos workflows, guard E41 espelhando o staging real, shellcheck alinhado
>   ao CI, hermetização das fases 45/55, `dev-sync`, `ci-health-check`,
>   `mktemp`, `wlrctl`, docs vivos).
> - **Lote 4** — `scripts/elite-mega-dump.sh` (relatório único pós-dose,
>   read-only, zero Python, sem sudo, sem constantes do host, seções
>   identidade/delta, saúde da sessão/boot, display/gráficos, logs/crashes
>   com contador separado do ruído Waydroid, hardware/memória e checagens
>   seguras pós-atualização).

## 1. Resultado em uma leitura

- **14 achados Críticos**, 16 Médios e 5 de Limpeza registrados com
  `arquivo:linha`, defeito, impacto e fix mínimo em `docs/KNOWN_ISSUES.md`.
- **Fechados nos Lotes 1–4:** os **14 Críticos** (C1–C14), **9 Médios**
  (M1, M3, M4, M5, M6, M7, M8, M9, M10) e **4 de Limpeza** (L1–L4).
- **Seguem abertos (fora destes lotes):** M2 (`craft-flatpak limpar`),
  M11–M16 (saídas/logs/fallbacks de barra, dock, hooks de sono, dump,
  `elite-core` e seletor/portal) e L5 (erros de escrita/leitura de log em
  `craft-dump-rs`/`elite-core`).
- O achado mais grave de runtime de então — o drop-in
  `10-elite-any.conf:19-20` quebrando `systemd-networkd-wait-online` com
  `203/EXEC` — foi corrigido no Lote 1 com `ExecStart` absoluto e contrato
  atualizado.
- O achado mais grave de build/instalação — `craft-display apply-boot`
  morrendo no `exec 8>` antes de criar o diretório do lock, somado ao
  `gnome-keyring` removido pelo customize enquanto PAM/autostart o esperam
  — foi corrigido no Lote 1.
- A lei zero-Python em produção (`elite-select` usando `python3 -c`) foi
  corrigida no Lote 1; a validação YAML dos workflows passou a usar juiz
  não-Python (`craft-audit yaml`, fallback `yq`/`ruby`, falha determinística)
  no Lote 3.
- Os falsos verdes estruturais (fases 57/58 e `ci-runtime-smoke.sh`
  convertendo falha real em SKIP/`exit 0`; YAML nunca validado; guard E41
  parcial) foram corrigidos no Lote 3.
- Os riscos de posse/lock em Rust (unlink do lock com dono vivo,
  `ELITE_LOCK_FD` sem validação, PID files sem truncar/revalidar, sinal por
  PID reciclável, corrida de supersessão, leitura bloqueante do bus, erro
  de um link abortando os demais, classificação de erro D-Bus no
  `screensaver`) foram corrigidos no Lote 2.

## 2. Como a auditoria foi feita e o que ela NÃO prova

### Ferramentas disponíveis neste host

- **Ausentes:** `shellcheck`, `cargo`, `rustc`, `yq`, `ruby`. Não foi
  possível rodar lint shell, compilar/testar o workspace Rust localmente
  nem executar o juiz YAML externo neste host.
- **Presentes:** `bash`, `sh` (`/bin/sh -> bash`), `python3` (usado apenas
  como ferramenta de inspeção fora do repo — proibido em script do repo),
  `unshare`, `bwrap`, `systemd-analyze` parcial, `git`, ferramentas Unix.
- A auditoria original foi executada em modo somente leitura; nenhum arquivo
  de produção, `/etc` do host ou mtime de configuração do host foi alterado.

### Execução da suíte completa (rodada read-only v182)

- Log capturado em `/tmp/opencode/run-tests-v182-audit.log`, **rc=1**.
- As fases 57+ (smoke headless, IPC vivo e seguintes) ficaram **bloqueadas**
  após a fase 55 falhar; portanto a suíte completa **não foi até o veredito**.
- **Fase 45 (rig do home):** falhou por vazamento do host —
  `/usr/bin/pwvucontrol` entrou pelo `PATH` e o bloco do seletor era gated
  em `python3`. Não era regressão de produto; era falta de hermeticidade
  (M9).
- **Fase 55 (hardware):** falhou por vazamento do sandbox — copiava `/etc`
  do host e montava diretórios do host sem isolar `/usr/local/bin` nem
  `/boot`. Limite do harness (M9).
- **Bloco GRUB duplicado:** confirmado na primeira dose (`grub-mkconfig`
  4× contra 3× esperadas); corrigido no Lote 1 e a expectativa do rig
  ajustada para 2×.

### Validação executada após os Lotes 1–4

- **Estática:** `bash -n` nos scripts shell editados/criados, `git diff
  --check` limpo, revisão estática dos contratos adicionados à fase 20
  (Rust/shell/YAML/workflows).
- **Executiva local:** `tests/hardware/run.sh` com sandbox hermético passou
  `SUMMARY 86 0`; `scripts/elite-mega-dump.sh --help` e execução completa
  com `timeout 20` retornaram `rc=0`, com as 6 seções presentes e saída em
  `/tmp/opencode/mega-dump.out` (stderr em `/tmp/opencode/mega-dump.err`).
- **Não executado neste host (limite declarado):** `cargo test`, compilação
  release, `shellcheck`, validação YAML pelo `craft-audit` (depende de
  toolchain) e a suíte completa em CI. A validação desses gates depende do
  `tests.yml`/`tests/run-tests.sh` com toolchain — nada foi declarado verde
  sem essa execução.

### O que a auditoria NÃO prova

- Compilação Rust, clippy, testes unitários e lint shell (toolchain ausente
  neste host).
- Boot real da ISO, hardware real, suspend/resume real, Wayland real.
- Que a lista de achados esgota todos os defeitos: ela cobre o que foi lido e
  reproduzido; o restante precisa de execução no rig/CI.

## 3. Ordem mínima sugerida de correção — situação

Cada dose de conteúdo do `elite-system` sobe `pkgrel` no mesmo commit (lei
E41), com `shellcheck -S warning` limpo e `tests/run-tests.sh` verde.

1. **Rede/boot — APLICADO (Lote 1, v183→184).**
2. **Instalação/sessão — APLICADO (Lote 1).**
3. **Portões honestos — APLICADO (Lote 3).**
4. **Posse e locks Rust — APLICADO (Lote 2).**
5. **Guard/contratos — APLICADO (Lotes 1 e 3); M2 segue aberto.**
6. **Limpeza e docs — APLICADO (Lotes 2/3/4); L5 segue aberto.**

## 4. Documentos vivos desta rodada

- **Criado:** `docs/KNOWN_ISSUES.md` — registro priorizado e acionável, com
  estado por achado (fechados nos Lotes 1–4 × abertos M2/M11–M16/L5).
- **Criado:** `docs/AUDIT_SUMMARY.md` — este resumo, método e limites.
- **Atualizado:** `AGENTS.md` — removido o comando `python3 -c` da
  validação de workflows e adicionada referência ao registro de achados.
- **Reconciliados com o código atual:** `docs/ESTRUTURA.md`,
  `docs/BUILDING.md`, `docs/VERIFICATION.md`, `docs/SCRIPTS.md`,
  `docs/SYSTEM-CONTRACTS.md` e `docs/ARCHITECTURE.md` (15 fases, 7 crates,
  sem timers de cadência, staging real do `elite-system`, canais
  `testing`/`stable`, portões honestos, relatório único).

### Pendências da v182 (fora destes lotes)

Continuam aguardando decisão explícita do dono, sem alteração nesta rodada:
comando/ajuste de DP-2 em 200 Hz, teste do cgroup do Waydroid, testes de RAM,
limpeza de coredumps e `/etc/sensors.d/elite-nct6798.conf`.

## 5. Próximo passo

Lotes 1–4 commitados em `5590ab82` (`pkgrel=184.0`, E41); o bloco P0 e a
deduplicação do GitHub Actions foram commitados em `a98b1b5f`
(`pkgrel=185.0`). A dose v186 (`pkgrel=186.0`) está na árvore com P1/P3 e
os contratos da fase 20 alinhados; falta a validação com toolchain
(`shellcheck`, `cargo`, `tests/run-tests.sh` no CI) antes da publicação da
`v186.0`. Neste host sem toolchain, a fase 20 fecha sem falhas lógicas e
mantém apenas a falha ambiental do juiz YAML (`ci E201 F2`) por ausência
de `yq`/`ruby`/`craft-audit`.

## 6. Achados do host vivo (2027-01-01, sessão em `1.0-185.0`) — consolidado para revisão na nuvem

Coletas read-only na sessão real em dois momentos do boot 0 (iniciado
2027-01-01 10:57 -03; Ryzen 5 5600, RX 7600, placa
`TUF GAMING A520M-PLUS II` BIOS `3611` de 2024-09-30, kernel
`7.4.0-5-cachyos-eac`, Waydroid 1.6.3-1 MAINLINE, Firefox 162.0.2,
Mesa/Vulkan 26.3.3): uptime ~3h30 e uptime ~14h (2027-01-02 01:13),
mais uma leitura pós-jogo às 01:36 (uptime 14h39). O relatório local
`audit-v182/diag-14h-2027-01-02.md` não é versionado; o essencial fica
registrado aqui e em `KNOWN_ISSUES.md`.

### Trava de segurança: leitura/auditoria liberada; BTRFS com erro real

A trava operacional foi liberada pelo dono **apenas** para leitura e
auditoria local, edição de docs e commit/push seguro da `1.0-186.0`;
`btrfs check --repair` continua proibido. Não há evidência de corrupção
de RAM, MCE/EDAC, WHEA, Bad page, OOM kill, superaquecimento,
reset/erro de `amdgpu`, soft lockup, unidade em falha ou zumbis
(RAM ~5,7 GiB usados de 31 GiB às 3h30; PSI de memória ~0; GPU 56–62 °C,
12% busy, VRAM ~1,78 GiB/8 GiB, GTT ~136 MiB/16 GiB, PPT ~22–23 W;
`nct6798 in1–in4 ALARM` são pinos não ligados, min/max 0).

**Porém NÃO vale mais a afirmação “sem erro de btrfs/disco”:** o boot 0
registrou no kernel, às 10:57:14:
`BTRFS error (device nvme0n1p2): incorrect extent count for 30408704;
counted 8820, expected 8663`. É um alerta de contabilidade de extent
tree no BTRFS da raiz (`nvme0n1p2`, `space_cache=v2`, `compress=zstd:1`,
`discard=async`); o boot anterior não tinha o mesmo erro. A verificação
sadia é `btrfs check --readonly` fora da raiz montada (pendência do
dono; nunca `--repair`).

### `/var/cache` ocupado no desligamento do boot `-1`

O desligamento anterior começou em 2026-12-31 20:44:14 e falhou ao
desmontar `/var/cache` às 20:44:16:
`umount: /var/cache: o alvo está ocupado` / `Failed unmounting
/var/cache`; `/home`, `/boot/efi` e `/tmp` desmontaram normalmente.
No mesmo instante o journal mostra teardown de sessão incompleto:
`craft-bar-rs.service: Unit process 1539 (swaync-client) remains
running after unit stopped.`, `sddm-helper` terminando por SIGTERM com
`Process crashed`/`exit code 1`, `xdg-desktop-portal-gtk` tentando
subir sem display (`cannot open display`) e ainda nascendo
`craft-idle menu`/`craft-popover` às 20:44:13–14. Causa provável:
processo residual da sessão do usuário (provável `swaync-client` ou
serviço de sessão relançado no teardown) segurando caminho/arquivo em
`/var/cache`; o journal vivo não prova qual PID segurava o mount. No
próximo desligamento, capturar `fuser -vm /var/cache` / `lsof +D
/var/cache` antes do `umount` para confirmar.

### Crashes confirmados no boot 0

- **Waydroid `surfaceflinger`** — SIGSEGV em Mesa (`libgbm_mesa`/
  `libEGL_mesa`), 13:10:26. No boot anterior, `composer@2.1-se` SIGSEGV
  e `surfaceflinger` SIGABRT (14:56:29 / 18:04:47).
- **Firefox `Isolated Web Co`** — SIGSEGV em `libxul.so` (13:10:57,
  13:42:59/43:00, 14:23:22/23). Perfil/crash dirs em
  `~/.config/mozilla/firefox/`.
- **Discord** — SIGTRAP (11:54:46).
- **`opencode`/`mocktail`** — SIGSEGV (boot anterior).
- Coredumps em `Storage=external`, `ProcessSizeMax=256M`,
  `ExternalSizeMax=512M`, `MaxUse=512M`.

### Desempenho e Waydroid

- A degradação das ~3h30 de uptime vem do jogo Android
  `com.tencent.hyrzol` dentro do Waydroid (PID ~90106, ~1,64–1,78 GB
  RSS, ~62% de um CPU, load ~1,9), não de vazamento/OOM do host;
  `system_server` ~408 MB e `waydroid-helper` ~161 MB.
- `/var/lib/waydroid/lxc/waydroid/config:10` tem
  `lxc.mount.auto = cgroup:ro sys:ro proc`; o host só tem `cgroup2` rw
  e o Android falha `createProcessGroup(...): Read-only file system`
  (`/dev/cpuset` e `/dev/stune` ausentes).
- Loop de `vendor.drm-clearkey-service` no log do Android; `lactd`
  inactive; `swaync-client -D` = `false`.
- Config do Waydroid sem `persist.waydroid.width/height/multi_windows`.

### Sintoma novo: cliques do mouse param em partidas longas

Durante partidas longas no `com.tencent.hyrzol`, os cliques do mouse
deixam de responder. Causas possíveis já mapeadas: desalinhamento da
superfície fixa em `982px` (jogo fullscreen 1920x982 em `y=49`),
restart/SIGSEGV de `surfaceflinger`/`composer@2.1-se`, ausência de
`FechaOverlays` no fecho de overlays da `1.0-185.0` e a necessidade de
testar `persist.waydroid.fake_touch`. Registrado como aberto em
`KNOWN_ISSUES.md`; investigação/ajuste do `/var/lib/waydroid` exige
root e fica para o dono.

### Estado real das áreas de trabalho virtuais

O daemon anuncia `ext_workspace_manager_v1` v1 e mantém 4 mesas
(1/2/3/4) com presença F11 `4/4 janela(s)`; `cat
/run/user/1000/elite/desk` = `1`. O Firefox permanece com a tag
`desk=1` e presença `cur=0` (fora do viewport) — comportamento
registrado, não é falha do protocolo.

### Memória e `GPUReclaim`/TTM (não é vazamento de apps)

As leituras comparativas mostram: às 3h30, Mem usada ~5,7 GiB/31 GiB,
`AnonPages` ~2,98 GB, `Cached` ~10,0 GB, `Slab` ~335 MB; às 14h, Mem
usada ~16 GiB, `MemAvailable` ~14 GiB, `AnonPages` ~4,14 GB, `Cached`
~10,2 GB, `Slab` ~606 MB, `GPUReclaim` 10.572.560 kB (~10,08 GiB),
`GPUActive` 324.768 kB (~317 MiB); pós-jogo às 01:36, Mem usada ~16 GiB,
`AnonPages` ~2,60 GB, `Cached` ~11,1 GB, `GPUReclaim` 10.689.952 kB
(~10,19 GiB), `GPUActive` 169.072 kB (~165 MiB), `nr_gpu_reclaim`
2.672.488, `ttm` `page_pool_size=0`, `dma32_pages_limit=524288`,
`pages_limit=4092569`. O `GPUReclaim` é contabilidade TTM/DRM do kernel
(patch CachyOS `drm/ttm: Skip GPU MM stats for DMA-allocated pool pages`,
CachyOS #1236), não RSS de aplicativo; o pico de memória aparente não
vem de vazamento de apps. Ainda assim o shrinker TTM deve ser validado
manualmente após reboot (ver hipóteses abaixo).

### Prioridades: `ananicy-cpp` × `scx-lavd`

O `scx-lavd` está ativo (`lavd_1.1.5_x86_64_unknown_linux_gnu`) e não é
a origem da inversão de prioridades. Ela vem das regras padrão do
`ananicy-cpp` (`/etc/ananicy.d/00-default/Games/launchers.rules`,
`/etc/ananicy.d/00-types.types`): `steam`/`steam.sh`/`Steam.exe` são
`Launcher` (`nice: 16`, `ioclass: idle`), `steamwebhelper` e `firefox`
são `Doc-View` (`nice: -4`), `Discord` é `Chat` (`nice: -3`) e `Game`
é `nice: -5`. Assim o cliente/launcher fica em prioridade baixa e o
`steamwebhelper`/`firefox` sobe a `-4`; processos vivos observados
mostraram `steam`/`steamwebhelper`/`firefox` nessa inversão. O
`ananicy-cpp` é serviço ativo (`aninacy-cpp.service`), com 136.735
processos processados no boot `-1`. Hipótese a testar manualmente:
desligar `ananicy-cpp` após reboot e comparar prioridades e fluidez sem
alterar regras da casa na `1.0-186.0`.

### `A-Tab`: dupla origem e contrato atual

O `A-Tab`/`A-S-Tab` tem **duas** origens: `rc.xml` (`NextWindow`/
`PreviousWindow` + `Execute "elite-daemon overlays"`, v174) e o ouvinte
de foco do daemon em `wayland.rs`, que a cada ativação de toplevel chama
`fecha_overlays_da_casa(None, true, true)` e publica
`BusMsg::FechaOverlays`. As duas são idempotentes, mas a segunda sozinha
não cobre o caso em que o toplevel já chega `activated` (por isso o
`Execute` do `rc.xml` existe). A fase 20 fixa hoje
`command="elite-daemon overlays"` em `rc.xml`
(`tests/phases/20-estatica.sh:1927`), `v174_altab_overlays` em
`elite-post-upgrade` (`:1928`) e o verbo único no daemon (`:5810`);
portanto remover o `Execute` duplicado quebraria contrato atual e fica
como **proposta para PR separada**, não na 186.

### Auditoria anti-cheat / LSM / kernel (somente leitura)

- **Kernel instalado:** só existe `linux-cachyos-eac 7.4.0-5` (repo
  `cachyos-v3`, “The Linux EEVDF + LTO Cachy Sauce Kernel by CachyOS
  configured for Easy Anti-Cheat Linux v2 kernel and modules”); não há
  `linux` nem `linux-lts` instalados (`pacman -Q` e `pacman -Si linux-lts`
  sem resultado). `ntsync` está carregado e `/dev/ntsync` é `0666`.
- **Cmdline ativa:** `lsm=landlock,lockdown,yama,integrity,apparmor,bpf`,
  `mitigations=off`, `nowatchdog`, `amdgpu.ppfeaturemask=0xffffffff`,
  `zswap.enabled=0`, `transparent_hugepage=madvise`,
  `mem_sleep_default=deep`.
- **LSM ativos:** `lockdown,capability,landlock,yama,apparmor,bpf`;
  lockdown em `[integrity]` (`CONFIG_LOCK_DOWN_KERNEL_FORCE_INTEGRITY=y`),
  mas Secure Boot está desativado (`SecureBoot` efivar = `0`, `bootctl`
  sem Secure Boot/Setup Mode). AppArmor tem módulo `Y` mas serviço
  `inactive` e nenhum perfil carregado (só perfis LXC em
  `/etc/apparmor.d`).
- **Config do kernel (`/proc/config.gz`):** `CONFIG_MODULE_SIG_FORCE=y`,
  `MODULE_SIG_ALL=y`, `MODULE_SIG_HASH="sha512"`,
  `SECURITY_DMESG_RESTRICT=y`, `STRICT_DEVMEM=y`, `IO_STRICT_DEVMEM=y`,
  `PROC_KCORE=y`, `KALLSYMS_ALL=y`,
  `STATIC_USERMODEHELPER` não setado, `ACPI_TABLE_UPGRADE` não setado,
  `HIBERNATION` não setado, `PREEMPT=y`/`PREEMPT_DYNAMIC=y`, `HZ=1000`,
  `SCHED_CLASS_EXT=y`, `NTSYNC=m`, `ZSWAP=y` (default-on, desligado por
  cmdline), `ZRAM=m`.
- **Sysctl vivo:** `kernel.yama.ptrace_scope=1`,
  `vm.mmap_min_addr=65536`, `kernel.unprivileged_userns_clone=1`,
  `kernel.unprivileged_bpf_disabled=2`, `kernel.split_lock_mitigate=0`
  nesta leitura (o `elite-power` zera no modo jogo; contrato em
  `tests/phases/59-jogo-rig.sh:107`), `fs.suid_dumpable=2`,
  `protected_regular/symlinks/hardlinks=1`,
  `kernel.dmesg_restrict=1`, `kernel.kptr_restrict=2`.
- **Ambiente/limits:** `/etc/environment` só `QT_QPA_PLATFORMTHEME=qt6ct`,
  `EDITOR`, `BROWSER`, `TERMINAL`, `XKB_*`, `MOZ_ENABLE_WAYLAND=1`,
  `MOZ_GTK_TITLEBAR_DECORATION=system`, `MALLOC_ARENA_MAX=2`;
  `/etc/profile.d/10-elite-defaults.sh` só variáveis XDG; nenhum
  `LD_PRELOAD`/`LD_LIBRARY_PATH`/`VK_*`/`MANGOHUD` global;
  `limits.d/10-gamemode.conf` `@gamemode nice -10`,
  `20-audio.conf` `@audio rtprio 99 / nice -11`, `limits.conf` vazio.
- **Configs da casa:** `10-elite-gaming.conf` só `WINEDEBUG=-all`;
  `labwc/environment` tem `PROTON_USE_NTSYNC=1`, `SDL_VIDEODRIVER=wayland,x11`
  e backends Wayland, com `PROTON_ENABLE_WAYLAND` removido do global
  desde v170.1 (prendia mouse/teclado no `Alt+Tab`); `99-elite-gaming.conf`
  fixa `vm.max_map_count=1048576` e `kernel.unprivileged_userns_clone=1`;
  `99-elite-performance.conf` usa swappiness 180, vfs 50,
  page_lock_unfairness 1, sched_autogroup 1, page-cluster 0, watermark/
  dirty/compaction, `-net.core.default_qdisc = fq` e bbr;
  `/usr/lib/sysctl.d/70-cachyos-settings.conf` traz `kptr_restrict=2`,
  `sysrq=176`, userns=1, swappiness 100 etc.
- **Conclusão:** nenhum parâmetro ativo encontrado bloqueia
  assinatura/mmap/ptrace de Electron/CEF/Firefox/Waydroid de forma
  direta. AppArmor inativo/sem perfis, userns habilitado,
  `mmap_min_addr=65536` e `ptrace_scope=1` são padrões; lockdown
  `integrity` endurece módulos/assinatura mas não explica os
  `SEGV_MAPERR`. Permanecem como hipóteses a isolar no rig: `mitigations=off`,
  `scx-lavd`, `ananicy-cpp`, kernel 7.4, TTM e Waydroid.

### Fatos de hardware/pacotes para o Copilot da nuvem

- Placa-mãe `TUF GAMING A520M-PLUS II`, BIOS `3611` (2024-09-30).
- Único kernel instalado: `linux-cachyos-eac 7.4.0-5`; sem `linux`/`linux-lts`.
- `qt5-virtualkeyboard 5.15.19-1` é dependência de
  `archcraft-sddm-theme` (motivo de instalação: dependência de outro
  pacote); **não** é candidato a remoção.
- `eac-setup` presente, TPM 2.0 presente (`/dev/tpm0`, `/dev/tpmrm0`),
  Secure Boot desativado; `elite-eac --status` ainda mostra “entrada EAC
  ainda não materializada”.

### Hipóteses que exigem teste manual pós-reboot (não entram na 186)

- **Shrinker TTM/GPU:** validar memória/`GPUReclaim` após reboot limpo,
  sem Waydroid/Steam, e comparar com uma sessão de jogo; checar se o
  shrinker TTM devolve páginas de pool.
- **`ananicy-cpp` parado:** comparar prioridades de `steam`,
  `steamwebhelper`, `firefox` e `Discord` com o serviço ativo × parado.
- **`linux-lts`:** teste A/B de kernel estável como controle dos
  `SEGV_MAPERR`/`SIGTRAP`/crash de `surfaceflinger` (instalação exige
  decisão/root do dono; nada foi instalado).
- **BTRFS:** `btrfs check --readonly` fora da raiz montada; nunca
  `--repair` nesta rodada.
- **JEDEC/XMP:** conferir perfil de memória na BIOS 3611 e validar
  estabilidade (memtest) sem mexer em tensões/timings automaticamente.
- **Waydroid `fake_touch`:** testar `persist.waydroid.fake_touch` (e a
  matriz `persist.waydroid.width/height`/`multi_windows`) com `logcat`
  durante a partida.

### Validação pós-build da `1.0-186.0` (pendente de CI/rig)

- **Matriz de workspaces:** validar presença/indicadores das quatro
  classes (`.running`/`.focused`/`.minimized`/`.outra-mesa`) e o menu
  de janela da dock (Maximizar/Restaurar, Minimizar, Tela cheia/Sair
  da tela cheia) ao vivo, incluindo a combinação `on_current_workspace`
  + tag `desk`.
- **`FechaOverlays`:** validar o verbo único em cada gatilho — barra
  (abrir exclusivo, direito do relógio com `painel=false`), dock
  (menu de contexto), chooser (`exceto_pid`, `cards`), ⏻
  (`cards=false`) e `elite-daemon overlays` — sem `pkill`/`publish`
  avulsos e sem card empilhado.
- **P3:** após `elite-post-upgrade`/`pacman -Syu`, confirmar
  `/etc/xdg-desktop-portal/labwc-portals.conf` entregue, `index.theme`
  cmp-gated e `pacman -Dk` sem as duas duplicidades atuais
  (`usr/share/icons/default/index.theme` e
  `usr/share/xdg-desktop-portal/labwc-portals.conf`, ainda presentes no
  pacote instalado 1.0-185.0).

### Resultado real da suíte neste host (sem toolchain)

- `bash tests/run-tests.sh` completo no estado atual da árvore:
  **4441 contratos OK, 1 falha ambiental, 29 pulos**; a única falha é
  `ci E201 F2: os YAMLs dos workflows nascem válidos` por ausência de
  `yq`/`ruby`/`craft-audit` (sem `cargo` no host).
- Fases isoladas 10, 30, 35, 40, 45, 50, 55, 57, 58, 59, 61, 62, 63:
  **715 OK, 0 falhas, 23 pulos** (pulos ambientais de toolchain/root).
- `pacman -Dk`: exatamente as duas duplicidades de posse citadas acima;
  `pacman -Qkk labwc` acusa `labwc-portals.conf` e `default-cursors`
  acusa `index.theme` como backup alterado — alvo do P3.
