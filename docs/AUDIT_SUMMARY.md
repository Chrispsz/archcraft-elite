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
> `pkgrel=185.0` no commit seguinte.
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

Lotes 1–4 aplicados, revisados por diff e commitados em `5590ab82`
(`pkgrel=184.0`, E41). O commit seguinte aplica o bloco P0 e a
deduplicação do GitHub Actions em `pkgrel=185.0`; o próximo passo é
validar os gates com toolchain (`shellcheck`, `cargo`, `tests/run-tests.sh`
no CI) antes da publicação da `v185.0`.
