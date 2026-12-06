# RELATÓRIO — elite-system 1.0-149 (F29 · Modo de Jogo Universal + A Rodada do Dump de 3h50)

**Commit:** `cbc6e9e` (base: `af37c68` = `origin/main`, fast-forward limpo — commit ÚNICO, lei E41)
**Porteira local:** 2485 contratos · 0 falhas · 6 pulos honestos
**Cargo:** test 305/0 · clippy `--workspace --all-targets -D warnings` limpo — e a camada GUI (bar/dock/osd) **compilou NO SANDBOX** pela primeira vez (a toolchain rustup 1.100 + o prefixo gtk4 0.11.5 do lab vestem o pkg-config — a cura real na árvore, não a promessa)

## Estado do push

A credencial do dono chegou à sessão: o push sai pelo git direto sobre HTTPS —
fast-forward limpo de `af37c68`, os DOIS commits da casa sobem (a dose `cbc6e9e`
e este relatório). O bundle (`elite-system-1.0-149.bundle`, cabeça `refs/heads/main`
= `cbc6e9e`, pré-requisito `af37c68`) e o patch (`git format-patch af37c68..cbc6e9e`)
seguem no `download/` como veículo de réplica:

```sh
# via bundle (contém o commit da dose EXATO, com autoria,
# mensagem e bytes — o sha na main fica idêntico ao do sandbox):
git fetch elite-system-1.0-149.bundle main
git push origin FETCH_HEAD:main

# ou via patch (recria o commit da dose — o committer veste quem aplica):
git am elite-system-1.0-149.patch && git push origin main
```

Após o push: o job `puzzle` (tests.yml) roda a suíte completa no container Arch
(cargo + labwc + gtk4 + shellcheck) — a fase 5.9 nova (rigs AMD/Intel/NVIDIA) e o
gate `desktop-resolve` bloqueante vestem lá.

## O que a 1.0-149 entrega

### A frente F29 (o Modo de Jogo universal)

| # | Frente | Cura |
|---|---|---|
| 1 | **elite-power renasce** | A descoberta capital: o F23 inteiro nascia MORTO — dash/bash executam comando a comando e as funções do rodapé (`liga_vrr`/`veste_nice_jogos`/`pp_mode`) NUNCA existiam quando o corpo as chamava; o `exec 9>lock 2>/dev/null` da F28 PERSISTIA o stderr morto. Funções ANTES do corpo, `command exec` sem mordaça |
| 2 | **Snapshot exato** | `/run/elite/game-state.json`: cada knob modificado fotografado ANTES da primeira escrita, devolvido BYTE A BYTE na saída, no restore manual ou pós-crash (`/run` é tmpfs — reboot nunca herda fantasma) |
| 3 | **Multi-hardware sem hardcode** | CPU em toda política `cpu*/cpufreq` + turbo pelo nó que o driver falar; GPU por vendor PCI em todo `card*/device` — AMD 0x1002 (dpm high + pp 3D), Intel 0x8086 (min→boost), NVIDIA 0x10de (pm + PowerMizer, best-effort) |
| 4 | **O ouvidor do gamemoded** | O daemon sonda ClientCount de 2s no D-Bus de sessão — veste/devolve a pilha COMPLETA sem rajada de pkexec; a TRAVA MANUAL do dono vence o último cliente |
| 5 | **elite-flatpak-tuner** | Base global `MESA_SHADER_CACHE_MAX_SIZE=12G` + perfil gaming idempotente pelo `--show`; units `--user` na `/usr/lib/systemd/user` + wants do default.target (enable GLOBAL — o padrão F22; o skel de era NÃO viajava aos rigs, lição E70.1) |
| 6 | **Curadoria de pacotes** | ufw/gufw aposentados (ceifa + vedação); extrator padrão COMPLETO de volta (xarchiver + thunar-archive-plugin + unzip/unrar/tar/xz/zstd/gzip/bzip2 + ffmpegthumbnailer); mimeapps casa TODO formato respeitando o dono |
| 7 | **craft-audit desktop-resolve** | TODO lançador VISÍVEL com Exec/TryExec bin real e Icon resolvendo — gate BLOQUEANTE na fase 2 (a lião do gearlever) |
| 8 | **Fase 5.9 (rigs de mentira)** | AMD/Intel/NVIDIA vestem o jogo pelo seam `ELITE_SYSROOT`: ativação por knob, restauração EXATA, idempotência, pm/PowerMizer com sessão reconstruída, rc 0 com nós ausentes |

### A rodada do dump de 3h50 (as seis curas da sessão real RX 7600 + Ryzen 5 5600)

| # | Evidência no dump | Cura |
|---|---|---|
| 1 | **O dono preso no cabo** — internet caída no fio, interface segurando a rota padrão | O botão de rede ganha **o CABO de verdade**: verbo `Ethernet{on}` novo no fio veste `networkctl down/up` (a regra polkit `manage-links` JÁ esperava por ele); o direito alterna o **meio ativo** (juízo puro `alvo_meio`: cabo vivo solta o link — o Wi-Fi assume; offline religa o preferido do net-mode) |
| 2 | **`ulimit -Sn=2048`** — segfaults Discord 3×, steamwebhelper 1×, Firefox Isolated 1× | `DefaultLimitNOFILE=65536:2097152` nos gerenciadores de sistema E usuário (airootfs + belt + migração F29-b2 absent-only); o craft-dump PROVA o limite vivo + censo de coredumps |
| 3 | **MODE1 reset 10:45:25** (RX 7600) | A perícia: `OOM killer disabled` na mesma marca = kernel na ENTRADA DO SUSPEND (reset normal de resume); a mitigação é o **juízo de eco do SMU** — `veste_no`: TODO write sysfs só fala quando o valor DIFERE (a rajada high↔auto de era acordava o firmware à toa) |
| 4 | **6× `pacman -Rns` duplicados** (12:02:36/58 — dois workers de transações coladas) | O debloat veste **flock de worker** (irmãos se serializam, teto 90s) + **re-checagem de alvos** (só viaja o que AINDA vive); o inotify-tools SAI dos fósseis do craft-dump (é depends= desde a F16.2 — a lista casa com o worker) |
| 5 | **"guard liberado: firefox.desktop morreu sem mapear"** com o firefox vivo e focado | O guard da dock lê o **exit status**: o single-instance que sai 0 limpo aposenta em SILÊNCIO; rc≠0 segue com o log honesto |
| 6 | **items-changed ×6 coladas** no bar.log + o craft-audit "indisponível" | O coalescedor de 250ms (a rajada vira UM gesto); o craft-audit sem verbo é **pedido de ajuda** (rc 0 — o colecionador de era julgava o juiz morto) |

## Validação local executada

- Porteira completa: `bash tests/run-tests.sh` — **2485 contratos · 0 falhas · GO**;
- `cargo test --workspace` — 305/0;
- `cargo clippy --workspace --all-targets -- -D warnings` — 0 avisos;
- `shellcheck -S warning` na casa inteira — 0 avisos (o TURBO morto do elite-power saiu da árvore);
- `bash -n` em todos os scripts alterados — limpo;
- **A camada GUI compilou no sandbox de verdade** (a estreia): o pkg-config do prefixo gtk4 0.11.5 vestiu e os réus nomearam-se na cara — o `realize()` do craft-osd ambíguo Native×Widget veste o nome qualificado, o `set_input_region` do gdk 0.11.5 quer o `Some(&Region)`, a rajada do F29 T6 na barra vestia o clone no gesto do MEIO e o `l` de era no items-changed (todos curados NO commit da dose);
- A fase 5.9 exerce o juízo do F29 em três rigs de mentira (ELITE_SYSROOT) — inclusive a idempotência do eco do SMU (segunda passada sem falhas, valores estáveis);
- O eco do `veste_no` provado em bancada: 1ª passada escreve, 2ª passada é silêncio total.

## A RODADA DA CI (o Canal nomeou três réus que o sandbox de pulos honestos não via)

A primeira subida (`ba1ba3b`) levou o job `puzzle` ao NO-GO — os contratos que no
sandbox pulam sem raiz vestiram no container Arch e três fósseis apareceram; todos
curados NO MESMO commit (a lei E41):

1. **A arrancada do rc.xml morria no juiz** — o awk de era casa `/<windowRule/` e o
   `<windowRules>` PLURAL prefixa o singular: a abertura do bloco acumulava com a
   primeira regra fóssil e moria junto (papel XML quebrado → juiz rejeitava → o
   backup do fóssil voltava). O `[ >]` é o juízo novo: o coletivo nunca mais morre
   com o singular (`papel arrancado → craft-audit xml rc 0 → fóssil morto`);
2. **A dose F29 morria CALADA no rig** — o `unshare -m` pede CAP_SYS_ADMIN que o
   container do Canal não veste: o mount --bind do rig de mentira nunca subia e os
   seis contratos da dose viajavam o réu vazio. O seam `ELITE_SYSROOT` do
   elite-power veste a dose também (produção segue nos caminhos de sempre — o R
   vazio é o /); o rig da CI prova o gamemode.ini, o grupo no PAPEL do galpão, o
   mimeapps, o nofile e a ceifa SEM mount, e a idempotência sha-casa;
3. **O PowerMizer calava** — o pam_env do runuser resetava o PATH (o utilitário
   do dono não era achado) e o NVLOG root-only recusava a mão do dono: o PATH
   viaja EXPLÍCITO no env do filho e o log veste 666 na prova;
4. **O GUARDA DO MODO** — o commit `a9f3c9a` (o guarda do Canal sobre a primeira
   subida) nomeou o `push via API` de era derrubando o bit 0755 do
   `elite-flatpak-tuner` e do `elite-simula-e-dump`: o bit agora viaja NO commit
   da dose (a lei do build.sh veste a árvore inteira — `update-index --chmod=+x`,
   pois o sandbox nem fala filemode);
- Porteira pós-cura: **2485 contratos · 0 falhas · GO** (a ceifa gufw veste o
  contrato novo do seam);

## Limitações honestas

- A CI (jobs puzzle/pacotes) roda APÓS o push — os juízes do container Arch (cargo/build com gui da ISO) vestem lá; o acompanhamento segue neste relatório;
- A pergunta da checklist sobre o symlink do skel: **resolvida por mudança de casa** — as units do tuner moram na `/usr/lib/systemd/user` (entregues pelo PACOTE a todos os rigs, enable global via wants; o build.sh copia `*.service` + `*.path` + o conteúdo de `default.target.wants` com `cp -a` preservando o symlink — provado nesta sessão), não mais no skel (que não viaja); o timer cliphist-prune do skel segue onde estava.
