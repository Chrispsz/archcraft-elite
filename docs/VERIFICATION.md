# VERIFICATION — o que cada gate PROVA (e o que não prova)

Princípio do projeto: **nenhum resultado é "verde" por cortesia**. Este
documento é o contrato de honestidade do pipeline — cada gate lista o que
prova, a evidência que deixa no log e os limites que NÃO cobre.

## lint (build.yml)

**Prova:** todos os scripts shell passam em `shellcheck -S warning`
(1.0-103 — sem pulo nenhum: a erradicação do Python acabou com a era dos
shebangs de fora da casa). A cobertura é INTEIRA e idêntica ao escopo da
fase 20: `scripts/*.sh`, `.ci/*.sh`, `elite/fragments/*.sh`, bins
`elite-*`/`craft-*`, `exo-open`, `calamares-elite-log`, hooks de
`system-sleep`, `autostart`, `profile.d`, `tests/*.sh`, `tests/phases/*.sh`,
`tests/hardware/run.sh`, `tests/session_smoke/run.sh`,
`tests/iso-qemu/run.sh`.

## Suíte de contratos (tests.yml)

**Prova:** 15 fases em cadeia (o placar exato de contratos é impresso a
CADA run — número fixo envelhece; cresce a cada versão — cada cura do dono
vira contrato que impede a regressão) — sintaxe, YAML dos workflows
validado por juiz não-Python (`craft-audit yaml`, com fallbacks `yq`/`ruby`
e falha determinística se nenhum juiz existir), units, overlay REAL contra
fixture hermética, ciclo split→hash→reassemble, determinismo bit-a-bit,
contratos de UI (a barra/dock configurada é a que o dono aprovou), matriz de
hardware em sandbox hermético e os rigs executivos de sessão/IPC/display.

**Não prova:** o boot real da ISO; hardware real (esses são os gates de
verify/verify-install e a bancada do dono).

## Os pilares executivos da porteira (fases 35/40/50/55/57/58/59/61/62/63)

**35-ajuda · Contrato do craft-help (o mapa é promessa):** extrai TODOS os
comandos/atalhos de `craft_tools::mapa_comandos` (a fonte única, sem lista
dupla) e cobra: (1) existência real no universo que a casa entrega (airootfs
∪ bins compilados do molde ∪ packages.add ∪ aliases de split package ∪
allowlist base); (2) modo 0755 no git index OU o enforcement `chmod 755` no
empacotamento do build.sh; (3) `sh -n`/`bash -n` pelo shebang; (4) verbo
seguro EXECUTIVO (`--help`/`-h`/`uso`/`status` sai 0 em HOME sandbox); os
atalhos são cobrados contra os keybinds VIVOS do rc.xml.

**40-compositor · Integridade do compositor:** XML estrito de menu.xml +
rc.xml (parser real), menu SEM texto órfão fora de tag (E146), nenhum item
com atributo de ícone e — o contrato executivo — TODO `<action
name="Execute" command="X">` resolve o binário principal no mesmo universo
da fase 35; fósseis de era (craft-drawer/craft-bars/craft-connect/
craft-menu…) BANIDOS de Execute.

**50-runtime-ipc · Saúde de runtime e IPC (estática):** sweep 0755 de 100%
dos bins/scripts da casa; sintaxe de 100% dos bins shell; EXATAMENTE UM
lançador `elite-daemon session` no autostart-template; bus.sock como fonte
única; instância única no fonte (flock + recusa com papel); ZERO glifo Nerd
`\u{f0xx}` em código vivo; ciclo de vida dos popovers fechado; craft-game/
craft-idle respondem `status`.

**45-rig-home · O rig da home:** exercita a migração pós-upgrade (`mig_ra`)
em HOME hermético, com PATH selado, `/etc` sintético e sem vazamento do
host.

**55-hardware · A matriz dos 6 perfis:** `tests/hardware/run.sh` simula a
matriz de hardware em sandbox de root falso (userns + bind mounts + stubs),
com `/etc` de fixture, `/boot` e `/usr/local/bin` do host isolados; sem
userns a fase pulo honesto nomeado.

**57-smoke-headless · O smoke dos binários:** compila o workspace em
release e prova os binários no labwc headless (pick/help/flag inválida,
daemon, CPU idle, menus, doctor, overlays). Falha real de build/exec/sessão
reprova a fase; o SKIP só cobre capacidade ambiental provadamente ausente
(cargo/gtk4/labwc).

**58-ipc-vivo · O IPC vivo:** player mock D-Bus, verbos do bus com Ack,
reexec do SIGUSR1 preservando o PID e a 2ª instância recusada. As mesmas
regras: build/sessão com falha real reprovam; SKIP só para toolchain ou
compositor ausente de forma comprovável.

**59-jogo-rig · O modo de jogo universal:** `elite-power` em três rigs de
mentira (AMD/Intel/NVIDIA), snapshot/idempotência e ausência de erro em nós
opcionais.

**61-caos · O meta-juiz:** recusa com voz, bordas do `elite-power`, rajada
do modo, eco do `veste_no` e caos do debloat worker.

**62-display-sim · O casamento de Hz:** simulação do `wlr-randr` com o mock
da lista do dump, casamento ±0.5 Hz, ordem `--on`→300 ms→`--mode` e
fallback blindado ao preferido.

**63-thunar-sim · A extração segura:** simulação do `.zip` hostil (destino
0600/arquivos 0000), wrapper de extração, `craft-compress` determinístico e
juiz do post-upgrade.

## ci-runtime-smoke — a sessão booted sobre o PACOTE (Canal)

**Prova:** o pilar executivo do pacote. `tests/ci-runtime-smoke.sh` roda NO
container do Canal, APÓS o makepkg e ANTES do repo-add/upload: seleciona o
`elite-system` por versão (`sort -V`), exige o selo
`sha256sums-pacotes.txt` e o hash correspondente (pacote sem selo ou
divergente = falha real), extrai o pacote recém-parido, sobe um **labwc
headless** (WLR_BACKENDS=headless, render pixman + GSK cairo — sem DRM/GPU)
e cobra: bus.sock VIVO; 2ª instância sai 0 COM papel (flock E30); barra +
dock de pé e continuando de pé; logs SEM `Gtk-WARNING`, SEM "still has
children", SEM `\uXXXX` mojibake; craft-game/craft-idle `status` sai 0;
`--help` dos bins compilados do pacote (lista derivada dos ELF staged, não
fixa); doctor com os 7 invariantes nomeados. Ausência de pacote, selo,
labwc ou socket é falha nomeada (§C4).

**Honestidade:** o smoke NÃO transforma falha de produto em SKIP. O SKIP
nomeado fica reservado às capacidades ambientais comprovadamente ausentes
nas fases 57/58 (toolchain/compositor), e o CI (`tests.yml`) instala o
toolchain para que o juízo não seja mudo. Contrato quebrado com pacote ou
sessão de pé = exit 1 = run vermelha = **nada sobe para o rig**.

**Não prova:** interação real de mouse; hardware do dono (o session_smoke no
rig cobre).

## build (build.yml + .ci/build.sh + log-forensics)

**Prova:** a ISO foi construída e o log foi varrido por padrões fatais
conhecidos (`log-forensics.sh` — erro silencioso = run vermelha). O
`sha256sums.txt` selado dentro do artifact é a identidade dos bits.

**Não prova:** que a ISO boota. (É o que os dois gates seguintes fazem.)

## verify — boot do LIVE (QEMU serial)

**Prova, com a cmdline REAL da entrada default da ISO** (lição #43: o gate
não inventa cmdline):

1. `Startup finished` — systemd completou o boot.
2. Sem shell de emergência do initramfs.
3. Sem `code=203/EXEC` — binários executáveis no squashfs.
4. A cmdline real tem `systemd.default_timeout_start_sec=90`.
5. **Zero unidades systemd em failed**.
6. **Sessão gráfica viva**: o `elite-session-probe.service` imprime no
   serial e o gate cobra TODOS os tokens: `WAYBAR_COUNT` (≥1) ·
   `DOCK_COUNT` (≥1) · `TOPLEVEL_COUNT` (≥1) · `TOPLEVEL_SOCKET=OK` ·
   `BARS_EXITS=0` · fuzzel binário + INI parseável. Com KVM disponível no
   runner, o probe é OBRIGATÓRIO.

**Não prova:** máquina física do usuário (GPU real, firmware, periféricos);
comportamento pós-kill do QEMU (janela de ~15 s pós-probe).

## verify-install — a instalação REAL (QEMU)

**Prova:** a cadeia Calamares é reproduzida de verdade contra um disco
(btrfs): unpackfs, hash do kernel copiado (comparação byte-a-byte),
mkinitcpio, grub-install — e **o disco instalado boota no QEMU** com
veredito de 5 classes. É o gate que caça o bug do rig B (`premature end of
file` no GRUB).

**v2.1:** a checagem `sha256sum -c` do artifact é GATE DURO (o `|| true`
antigo engolia ISO truncada — classe v1.8.0).

**Não prova:** todo modelo de GPU/disco; instalação em partição não-btrfs
(o default do instalador é btrfs).

## release — GATE 1 + GATE 2

**GATE 1 (pré-upload):** o artifact baixado do job build bate com o
`sha256sums.txt` selado dentro dele — corrupção de download = run vermelha
antes de publicar qualquer coisa.

**GATE 2 (pós-upload):** re-download dos assets JÁ PUBLICADOS e nova
conferência — o blob do GitHub é a única verdade. Divergiu = run vermelha
(e o release nasce verificado ou não nasce). O caminho de release é único:
`build.yml` valida e publica a ISO produzida por tag; o dispatch manual
constrói a ISO, sem criar uma release.

**Não prova:** o pendrive do usuário; mas dá a prova matemática de que o
que está publicado é exatamente o que o build produziu.

## Os dois canais — Teste/Beta vs. Estável/ISO

**Canal testing — `publish-packages.yml` (Canal diário [elite-local]):**
push no `main` (com conteúdo de casa, filtro `paths` espelhando TODO o
staging do `elite-system` + `crates/**` + guard/smoke/workflow) → guard
E41 (delta do `guard-pkgrel.sh` também cobre o staging real; sem tag ou
sem delta, passa) → **guarda do modo 0755** → makepkg `PACKAGES_ONLY=1` →
**smoke de runtime sobre o pacote** → repo-add contra o db da prerelease
`testing` → upload com `--clobber` → dieta por versão (`sort -V`) → prova
db↔assets (todo arquivo do db tem asset no ar). A release ESTÁVEL não é
tocada; só a `testing` recebe builds de validação.

**Promoção humana — `promover-testing.yml` (`testing → stable`):**
`workflow_dispatch`; baixa os obrigatórios da `testing` com falha dura,
exige `sha256sums-pacotes.txt` presente/não-vazio e confere o checksum,
recusa versão com `pkgrel` decimal (testing não promove), seleciona pacote
por `sort -V`, exige que `releases/latest` exista e seja uma release estável
(não prerelease), e então regrava o db/upload na release estável com a mesma
prova db↔assets. Nada é criado se a stable não existir.

**Canal Estável/Produção → ISO — `build.yml` (tag v\*):** a ISO é o retrato
promovido: `release` tem `needs: [build, verify, verify-install, suite]` — a
MESMA suíte de contratos é GATE da release, na MESMA commit da tag. O que o
dono queima é o código que passou por: suíte verde + forense do log + boot
do LIVE (QEMU) + instalação REAL (QEMU) + GATE 1/2 de sha256.

**Velocidade:** a suíte, o Canal e a ISO compartilham a chave de cache do
cargo (target + registry/git). Os `.db` do pacman continuam NUNCA cacheados
(mirror skew).

## Evidência pós-dose na bancada

`scripts/elite-mega-dump.sh` (Lote 4) gera um relatório único, read-only e
sem exigir sudo: identidade/delta de versões e pacman.log, saúde da sessão
e do boot, display/gráficos, logs/crashes separados do ruído Waydroid,
hardware/memória e checagens seguras pós-atualização em bloco separado.
Não instala, não muta serviços e não contém constantes do host.

## O que NINGUÉM deve fazer (contrato institucional)

- Não declarar correção "pronta" sem o gate correspondente fechado em verde.
- Não transformar checagem em informativo para ficar verde (a única exceção
  documentada é o probe sem KVM — e ela exige que o log declare a condição).
- Erro benigno é benigno **POR ESCRITO** (comentário no gate que o tolera),
  nunca por omissão.
- Changelog e CI verde não substituem o teste real: a ISO só "existe" quando
  verify + verify-install fecham verdes NA MESMA run que a produziu.
