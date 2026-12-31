# BUILDING — o pipeline de build em detalhe

Este documento explica como a ISO é construída, onde o tempo vai e como
diagnosticar uma run que quebrou. É o mapa operacional dos workflows
(`.github/workflows/build.yml`, `publish-packages.yml`) + `.ci/build.sh`.

## Topologia

| Evento | O que roda | Escopo |
|---|---|---|
| Push em branch / PR que toque `elite/`, `crates/`, `scripts/`, `.ci/`, `tests/`, `docs/` ou workflows | `tests.yml` — suíte de contratos (15 fases em cadeia) | auditoria da árvore; sem ISO |
| Push de tag `v*` | `build.yml` completo — lint → suite → build → verify (boot do LIVE) → verify-install (disco instalado) → release; `tests.yml` também roda na tag | ISO + pacotes da tag; release só nasce depois de lint/suite/build/verify/verify-install verdes e dos GATE 1/2 de sha256 |
| `workflow_dispatch` no `build.yml` | Mesmo pipeline (lint, suite, build, verify, verify-install); o job `release` só roda se a ref for tag | build de diagnóstico sem publicar release |
| Push no `main` tocando conteúdo do pacote/canal | `publish-packages.yml` — guard E41 → guarda 0755 → build `PACKAGES_ONLY=1` → smoke de runtime → repo-add/upload na prerelease `testing` | canal diário `[elite-local]`; a stable NÃO é tocada |
| `workflow_dispatch` em `promover-testing.yml` | Coleta da prerelease `testing`, gate de checksum e versão, repo-add/upload/clobber na release estável `releases/latest` | promoção humana `testing → stable` |
| `workflow_dispatch` em `verify-install.yml` | Instalação real no QEMU a partir de uma ISO publicada | diagnóstico do gate de instalação |

Regra: **ISO é evento de release**. Push de commit roda a suíte; o canal
diário publica pacotes; a ISO nasce de tag ou dispatch manual.

Jobs do `build.yml`:

1. **lint** — `shellcheck -S warning` na lista completa de scripts/bins/hooks
   (mesmo escopo da fase 20) + `shfmt -d` informativo.
2. **suite** — a mesma cadeia de `tests/run-tests.sh` (15 fases), gate de
   release e `needs` do `build`.
3. **build** — `needs: [lint, suite]`; roda `.ci/build.sh` dentro de um
   container Arch privilegiado via `docker run --privileged` (o pacstrap
   monta `/proc` no chroot); publica `archcraft-elite-iso` e
   `elite-local-pkgs` + `sha256sums-pacotes.txt`.
4. **verify** — boot serial da ISO recém-construída no QEMU (KVM quando
   disponível), com a cmdline real e o probe de sessão.
5. **verify-install** — chama `verify-install.yml` (`workflow_call`) contra o
   artifact desta run: Calamares fiel (unpackfs→btrfs, E5a, E10, initcpio,
   GRUB) e boot do disco instalado.
6. **release** — só em tag; `needs: [build, verify, verify-install, suite]`;
   GATE 1 (artifact vs. `sha256sums.txt`), upload com split >2 GiB, GATE 2
   (re-download do que o GitHub guardou), Lei da Release Única Viva (apaga
   releases antigas, preserva tags; `testing` é exceção) e resumo técnico.
7. **notify-failure** — em tag, abre issue nomeando os jobs que falharam.

## Estágios do `.ci/build.sh`

Executado dentro do container Arch Linux **privilegiado** (ou apenas o
suficiente para `makepkg` quando `PACKAGES_ONLY=1`):

| # | Estágio | O que faz |
|---|---|---|
| 1 | Preparo | `pacman -Syu` do container, repo `[archcraft]`, deps de archiso/mkarchcraftiso (ou só toolchain de makepkg no modo pacotes) |
| 2 | Chave CachyOS | keyserver → fallback `curl \| pacman-key --add` (âncora de confiança) |
| 3 | `[elite-local]` | monta o repo local: shim vendado `qt5-virtualkeyboard` + **iwgtk pinado** (tag upstream imutável + sha256; guarda alta mata a build se divergir — Política A E201) |
| 4 | `elite-system` | gera o PKGBUILD pelo molde sh puro (`molde_pkbuild`) e empacota TODO o código de casa + workspace Rust compilado no `makepkg` via `makedepends` (zero toolchain Rust na ISO/pacote final) |
| 5 | CachyOS keyring/mirrorlist | baixa via `[elite-local]` offline-first (fallback manual de mirrorlist) |
| 6 | Selos do db | selo 1: o db referencia o `elite-system` de hoje; selo 2: o resolve lacrado entrega essa versão |
| 7 | Overlay | `scripts/apply-overlay.sh` sobre clone fresco do upstream (aplica `airootfs`, `packages.add/remove`, boot menu, fragmento `elite/fragments`, repo `[archcraft]` e `[elite-local]`) |
| 8 | Preflight v3 | `pacman -Syw` da closure com `--dbpath` vazio (visão do chroot), 3 rounds; URLs quebradas → sonda HEAD nos dois mirrors; 404 nos dois → injeta baseline Arch no `[elite-local]` com **ELITE-BUMP** (pkgrel +0.1) e refaz; sem fechar o cache, aborta |
| 9 | Seal | aponta todos os `Server`/`Include` https para `file:///tmp/pf-db/sync` (os dbs que o preflight verificou) com `SigLevel=Never`; pacstrap offline, zero curl |
| 10 | mkarchcraftiso | constrói squashfs/xorriso + hook de Secure Boot da ISO (F16) + retentativa única em falha |
| 11 | Checksums | `sha256sums.txt` selado + relatório de tamanho; `out/` entregue ao uid do runner |

No `PACKAGES_ONLY=1` (Canal), os estágios de archiso/pacstrap/ISO não
rodam: o script constrói `[elite-local]` e o `elite-system` e para no
pacote.

## Cache

`actions/cache` persiste:

- `.ci-cache/pacman` → montado em `/var/cache/pacman/pkg` — ~2 GB de
  tarballs reusados enquanto a lista de pacotes não muda.
- `.ci-cache/elite-local` → montado em `/var/cache/elite-local` — pacotes
  construídos no build (shim + iwgtk), skip-if-present.
- `crates/target` + registry/git do cargo (chave unificada por
  `Cargo.lock`; no container o `CARGO_HOME` vai para
  `/work/crates/.cargo-home`).
- Chave de pacotes: `elite-pkgs-v1-<hash de packages.add/remove/pacman-repos.build.add>`
  com `restore-keys`.
- **Os `.db` NUNCA são cacheados** (db velho = mirror skew); o preflight
  re-sincroniza a cada run e o db do `[elite-local]` nasce de novo todo
  build (db é derivado dos arquivos).

## Diagnóstico de run quebrada

1. **lint** — shellcheck aponta arquivo e código `SC####`; a lista é a
   mesma da fase 20 (`scripts/*.sh`, `.ci/*.sh`, `elite/fragments/*.sh`,
   bins `elite-*`/`craft-*`, `exo-open`, `calamares-elite-log`, hooks de
   sleep, autostart, `profile.d`, `tests/*.sh`, `tests/phases/*.sh`,
   `tests/hardware`, `session_smoke`, `iso-qemu`).
2. **suite** — o bloco *Causa raiz* no `GITHUB_STEP_SUMMARY` traz a fase
   quebrada e as últimas linhas do `porteira.log`.
3. **build** — o passo *Forense do log* (`scripts/log-forensics.sh`) imprime
   a classe fatal (keyring ausente, mirror skew, `contains the '$arch'
   variable`…). O `build-output.log` completo está no log do job.
4. **verify / verify-install** — o veredito imprime cada checagem com
   `✔/✖`; o serial completo vira artifact (`verify-boot-serial`,
   `verify-install-logs`).
5. **release** — GATE 1 (artifact vs. sha256sums) e GATE 2 (re-download dos
   assets) falham VERMELHO se qualquer byte divergir. Sem asset quebrado no
   ar.

## Suíte de contratos (`tests.yml` / `tests/run-tests.sh`)

15 fases em cadeia (fase que quebra bloqueia as seguintes; `60-veredito` é
o fechamento):

1. **10-estrutura** — workspace 2.0, crates/bins, molde do pacote, E41.
2. **20-estatica** — contratos sobre arquivos: tuning (sysctl/udev/grub/
   modprobe), configs (menu/rc/autostart), pacotes, legado ausente, YAML
   (juiz não-Python), shellcheck no escopo do CI, contratos de versão.
3. **30-cargo** — núcleo Rust (`cargo test --workspace`, clippy/sem unwrap
   quando há toolchain); sem toolchain, SKIP honesto.
4. **35-ajuda** — contrato do `craft-help` (comandos/atalhos existem).
5. **40-compositor** — XML estrito de `menu.xml`/`rc.xml`, Execute resolve
   binários reais, fósseis banidos.
6. **45-rig-home** — rig da home (`mig_ra`/post-upgrade) em ambiente
   hermético.
7. **50-runtime-ipc** — 0755, sintaxe, lançador único do daemon, bus,
   popovers, `status`.
8. **55-hardware** — matriz de 6 perfis em sandbox hermético
   (`tests/hardware/run.sh`).
9. **57-smoke-headless** — binários release no labwc headless.
10. **58-ipc-vivo** — IPC vivo (player mock D-Bus, verbos, reexec SIGUSR1).
11. **59-jogo-rig** — modo de jogo multi-hardware (AMD/Intel/NVIDIA).
12. **61-caos** — caos e borda (recusa, energia, rajadas, debloat).
13. **62-display-sim** — casamento de Hz e recover do display em simulação.
14. **63-thunar-sim** — extração segura/compressão/Thunar em simulação.
15. **60-veredito** — soma o placar e imprime `GO`/`NO-GO`.

O placar exato de contratos é impresso a cada run. Custo no CI: alguns
minutos (não é o gargalo — o gargalo seria construir ISO em todo push).
