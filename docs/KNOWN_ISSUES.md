# KNOWN ISSUES — registro vivo da auditoria

> Estado: **Lotes 1–4 commitados em `5590ab82` (v184) e P0 em
> `a98b1b5f` (v185); P1/P3 na árvore v186 (`pkgrel=186.0`)**.
> Auditoria read-only de 2026-12-30 (árvore v182); após aprovação do dono,
> o Lote 1 corrigiu C1, C2, C3, C12, M3, M4 e L3; o Lote 2 corrigiu C6,
> C7, C8, C9, C10, C11, C13, M5 e M10; o Lote 3 corrigiu C4, C5, C14, M1,
> M6, M7, M8, M9, L1, L2 e L4; o Lote 4 criou o relatório único
> `scripts/elite-mega-dump.sh`. Todos com contratos na fase 20 (e rig 45/
> hardware onde aplicável) e bump E41 para `pkgrel=184.0`. A dose v186
> fecha P1/P3 (ver seção própria abaixo) com `pkgrel=186.0`.
> Seguem **em aberto** (fora destes lotes): M2, M11–M16 e L5.
> Cada entrada cita arquivo:linha, o defeito, o impacto e o fix mínimo.
> Ao corrigir, virar contrato de teste e atualizar esta entrada.

Prioridade: **Crítico** (quebra função/lei/segurança) · **Médio** (corrompe
estado, esconde falha ou quebra fluxo condicional) · **Limpeza** (dívida sem
impacto imediato).

---

## Crítico

### C1 — `systemd-networkd-wait-online` morre com `203/EXEC`

- **Estado:** CORRIGIDO no Lote 1 (v183) — `ExecStart` absoluto em
  `/usr/lib/systemd/systemd-networkd-wait-online --any`; contrato
  atualizado em `tests/phases/20-estatica.sh`.
- **Arquivo:** `elite/airootfs/etc/systemd/system/systemd-networkd-wait-online.service.d/10-elite-any.conf:19-20`
- **Problema:** o drop-in grava `ExecStart=systemd-networkd-wait-online --any`
  sem caminho absoluto. O binário só existe em
  `/usr/lib/systemd/systemd-networkd-wait-online` (não está no `PATH`);
  `systemd-analyze verify` acusa `Command ... is not executable`.
- **Impacto:** a unit falha com `203/EXEC`; `network-online.target` e tudo que
  depende dele não sobe. O contrato atual **fixa a linha quebrada** em
  `tests/phases/20-estatica.sh:4570`.
- **Fix mínimo:** usar `/usr/lib/systemd/systemd-networkd-wait-online --any;`
  e atualizar o contrato em `tests/phases/20-estatica.sh:4570` no mesmo commit.

### C2 — `craft-display apply-boot` não cria o diretório do lock antes do `exec`

- **Estado:** CORRIGIDO no Lote 1 (v183) — `mkdir -p "$RUN_E"` antes do
  `exec 8>"$APPLY_LOCK"` em `apply_boot`; contrato de ordem na fase 20.
- **Arquivo:** `elite/airootfs/usr/local/bin/craft-display:400-403` (e
  `do_apply` em `:426-435` cria só `${STAMP%/*}`)
- **Problema:** `apply_boot` faz `exec 8>"$APPLY_LOCK" 2>/dev/null || true`
  sem `mkdir -p` do diretório. Quando `$XDG_RUNTIME_DIR/elite` ainda não
  existe (frame 0 do autostart), o redirecionamento falha. Sob `/bin/sh`
  (bash em modo POSIX) a falha de `exec` **encerra o shell** antes do
  `|| true`; o teste reproduziu `rc=1` sem alcançar a linha seguinte.
- **Impacto:** o `apply-boot` do frame 0 morre antes de aplicar `displays.conf`;
  a resolução/refresh do dono não nasce no boot e o mutex E126 não funciona.
- **Fix mínimo:** `mkdir -p "${APPLY_LOCK%/*}" "${STAMP%/*}" 2>/dev/null || true`
  antes da linha 401 (e antes do mesmo `exec` em `do_apply`, ou delegar a um
  único ponto).

### C3 — `elite-select` usa `python3 -c` em runtime (viola a lei zero-Python)

- **Estado:** CORRIGIDO no Lote 1 (v183) — `nome_curto()` parseia o texto
  nativo de `pactl list sinks` com `awk` (corte ` (`, `,`, ` —` e
  sufixo `Pro` preservados); detector da fase 20 varre `python3 -c`
  (exclui só os dois fallbacks opcionais gated F14/F22 do post-upgrade,
  nomeados para fila própria) e o rig 45 não tem mais gate de Python.
- **Arquivo:** `elite/airootfs/usr/local/bin/elite-select:63-80`
- **Problema:** `nome_curto()` chama `python3 -c` para parsear o JSON de
  `pactl -f json list sinks` e escolher a descrição do sink ativo.
- **Impacto:** a lei "Zero Python no repo" (AGENTS.md #7) é violada em
  produção; num rig sem `python3` o OSD de volume perde o nome da saída.
  A suíte também não pega: `tests/phases/20-estatica.sh:393` só procura
  `<<'PY`, e `tests/phases/45-rig-home.sh:740-860` **pula o rig inteiro**
  quando não há `python3` (o CI em `tests.yml:85-87` não instala Python).
- **Fix mínimo:** substituir o parser por `awk`/`sed` (ou ler via `wpctl`
  sem JSON) e trocar o detector da fase 20 para varrer `python3`/`python` em
  qualquer invocação; remover o gate de `python3` do rig e instalar fixture
  própria.

### C4 — Testes convertem falhas reais em SKIP/exit 0

- **Estado:** CORRIGIDO no Lote 3 (v184) — falhas de build/exec/daemon/compositor/pacote viram falha real nas fases 57/58 e no `ci-runtime-smoke.sh` (pacote/selo/hash/`--help` derivado de ELF/doctor com 7 invariantes); SKIP fica reservado a capacidade ambiental comprovadamente ausente; contratos na fase 20.
- **Arquivos:** `tests/phases/57-smoke-headless.sh:37-62,118-122,180-186`;
  `tests/phases/58-ipc-vivo.sh:217-224,350-360`;
  `tests/ci-runtime-smoke.sh:51-69,82-85,135-139`
- **Problema:** falhas de build, compositor, daemon e bus (inclusive pacote
  ausente ou `labwc` que não sobe) terminam em SKIP ou `exit 0` em vez de
  reprovar.
- **Impacto:** o portão do Canal (smoke antes do repo-add/upload) e a fase 57
  podem publicar pacote quebrado ou dar GO num runtime morto. A honestidade
  declarada em `docs/VERIFICATION.md` não corresponde ao código.
- **Fix mínimo:** só emitir SKIP quando a capacidade ambiental faltar de forma
  comprovável e nomeada; qualquer falha de build/exec/daemon/pacote deve
  retornar `rc != 0` (com o motivo no log). `tests/ci-runtime-smoke.sh:159`
  também deve tailar `$daemon_log`/`$daemon_err` coerente (hoje taila
  `$daemon_log`); `:250-252` tira o `|| true` do veredito do doctor; `:278`
  deriva a lista de bins do pacote em vez de lista fixa.

### C5 — Validação YAML dos workflows nunca roda no CI

- **Estado:** CORRIGIDO no Lote 3 (v184) — fase 20 valida YAML com juiz não-Python (`craft-audit yaml`, fallback `yq`/`ruby`, falha determinística sem juiz); `tests/run-tests.sh` pré-builda o `craft-audit` e exporta `ELITE_JUDGE`; contrato na fase 20.
- **Arquivos:** `tests/phases/20-estatica.sh:3050-3066`,
  `.github/workflows/tests.yml:85-87`
- **Problema:** a fase 20 só valida YAML se existir `python` **e** o módulo
  `yaml`; o CI não instala nenhum dos dois. O ramo `else` é SKIP por desenho.
- **Impacto:** YAML inválido em `.github/workflows/*.yml` passa verde na
  suíte; só o GitHub recusa a workflow no push. A correção também não pode
  reintroduzir Python no repo (lei 7).
- **Fix mínimo:** validar YAML com ferramenta não-Python disponível no
  container (ex.: `rust`/`yq`/`ruby -ryaml` ou lib Rust já no workspace),
  rodando um contrato que reprove de verdade; se a ferramenta faltar, falhar
  com instrução de instalação no CI (`tests.yml`).

### C6 — `elite-daemon` remove o lock de sessão com dono vivo

- **Estado:** CORRIGIDO no Lote 2 (v184) — `colhe_relogin` recusa com nome quando o lock segue ocupado após SIGTERM e nunca deslinka; `supervise.rs` não remove o lock na saída limpa; contrato na fase 20.
- **Arquivo:** `crates/elite-daemon/src/supervise.rs:985-996`
- **Problema:** quando um irmão órfão não solta o lock em 3s, o código faz
  `std::fs::remove_file(&lock)` e assume o lock **sem** esperar a morte do
  detentor antigo.
- **Impacto:** dois `elite-daemon session` podem coexistir (o antigo segura o
  inode removido; o novo cria outro lock no mesmo caminho), partindo o
  `bus.sock` e a posse da sessão.
- **Fix mínimo:** nunca `unlink` um arquivo de lock em uso; aguardar/encerrar
  o detentor e só então abrir/flockar, ou usar lock por inode + verificação de
  PID/identidade com recusa nomeada quando o detentor não descer.

### C7 — `ELITE_LOCK_FD` herdado é confiado sem validação

- **Estado:** CORRIGIDO no Lote 2 (v184) — `VereditoFlock` + `valida_fd_lock` (path/fstat/inode/owner/flock) + `restaura_cloexec`; o reexec usa `ELITE_LOCK_FD` + marcador `ELITE_LOCK_REEXEC`, consome o env e restaura CLOEXEC em falha de execv; contratos/testes na fase 20.
- **Arquivos:** `crates/elite-daemon/src/main.rs:163-175`,
  `crates/elite-daemon/src/supervise.rs:1478-1488,1625,1666-1671`
- **Problema:** qualquer processo que herde/defina `ELITE_LOCK_FD` faz
  `guarda_bus()` retornar `true` e pular o `flock`; o valor é aceito como fd
  aberto sem checar path/inode/posse. `reexec_in_place` também limpa
  `FD_CLOEXEC` do fd e o repassa adiante via ambiente. `from_raw_fd` assume
  qualquer fd. No `session`, `set_len(0)` + `writeln!` roda nesse fd.
- **Impacto:** bypass da instância única (`flock E30`), corrupção de fd
  alheio e vazamento de fd para filhos.
- **Fix mínimo:** só confiar no fd quando houver marcador de reexec e o fd for
  comprovadamente o lock da sessão (path/`fstat`/inode/owner); validar retorno
  de `flock` e erros; manter `CLOEXEC` nos demais fds e limpar
  `ELITE_LOCK_FD` dos processos filhos.

### C8 — PID file da dock sem truncamento e `SIGKILL` sem revalidação

- **Estado:** CORRIGIDO no Lote 2 (v184) — papel `pid\nstarttime\n` (PID legado aceito), `set_len(0)`+seek antes de gravar, identidade (comm/uid/starttime via `/proc`) revalidada antes de SIGTERM/SIGKILL; contrato/teste na fase 20.
- **Arquivo:** `crates/craft-dock-rs/src/main.rs:337-390`
- **Problema:** o lock é aberto com `.truncate(false)` e o PID novo é escrito
  com `writeln!(f, ...)` sem `set_len(0)`/seek, então o arquivo acumula linhas
  antigas e o próximo parser lê o primeiro PID velho. No laço de 7s o
  `SIGKILL` (linhas 384-389) usa `pid_lido` lido antes e **não revalida** o
  comm/identidade imediatamente antes de matar.
- **Impacto:** falso "instância única" (dock nova sai achando que há irmã),
  e possível `SIGKILL` em PID reciclado de outro processo.
- **Fix mínimo:** escrever o PID atomicamente sob o flock (truncate/seek ou
  `write_atomic`), revalidar `/proc/<pid>/comm` + inicio do processo antes de
  `SIGTERM`/`SIGKILL` e abortar o kill se a identidade mudou.

### C9 — Seletor de portal: identidade de PID e gravação com TOCTOU

- **Estado:** CORRIGIDO no Lote 2 (v184) — `COMM_GRAVADOR` + `identidade_gravador` (comm/uid/não-zumbi/starttime), pidfile `pid\nstarttime\npath\n`, `trava_gravacao` com flock `gsr.lock`, `desce_sigint` via kill(2) com erro real e colheita do pidfile só após veredito; contrato/teste na fase 20.
- **Arquivo:** `crates/craft-portal-chooser/src/main.rs:1058-1060,1231-1235,1258-1319`
- **Problema:** `pid_vivo()` só testa se `/proc/<pid>` existe (PID reciclado
  passa como vivo); `desce_sigint(pid)` mata sem checar comm/identidade;
  `para_gravacao_em` lê o pidfile, envia SIGINT e apaga o pidfile sem
  confirmar que o processo é o `gpu-screen-recorder` daquela gravação nem que
  o sinal teve efeito. `inicia_gravacao` faz check-then-spawn/write sem
  exclusão atômica contra dois cliques simultâneos.
- **Impacto:** parar a gravação pode sinalizar/errar outro processo, e duas
  gravações concorrentes podem sobrescrever pidfile/GPU.
- **Fix mínimo:** validar comm (`gpu-screen-recorder`), owner e starttime do
  PID antes de sinalizar; serializar `inicia_gravacao` com flock no pidfile
  (ou lock próprio) e só remover o pidfile após sinal/confirmação.

### C10 — `write_atomic` com corrida de supersessão e mapa sem poda

- **Estado:** CORRIGIDO no Lote 2 (v184) — mutex `ULTIMA` segurado até o rename concluir e poda do mapa no teto `ULTIMA_MAX=256`; contratos/testes na fase 20.
- **Arquivo:** `crates/elite-core/src/persist.rs:88-103` (mapa em `:53-65`)
- **Problema:** o teste de `superseded` lê `ULTIMA` sob mutex e solta o lock
  antes do `rename`; entre a checagem e o rename outra thread pode reservar
  sequência maior e gravar, e a escrita "antiga" ainda sobrescreve o caminho.
  O `HashMap<PathBuf,u64>` também cresce sem limite (paths temporários).
- **Impacto:** estado "última escrita vence" pode ser invertido (perda de
  escolha do dono, pins, estado de rede).
- **Fix mínimo:** manter o mutex (ou lock por path) até o `rename` concluir;
  podar entradas antigas ou trocar por contador monotônico por path com
  `rename` serializado.

### C11 — Leitura de quadro do bus pode bloquear a thread do cliente

- **Estado:** CORRIGIDO no Lote 2 (v184) — `LeitorQuadros` por estado completa quadros fatiados sem bloquear; servidor/cliente do bus usam poll + chunks com `FRAME_MAX`; contrato/teste na fase 20.
- **Arquivo:** `crates/elite-core/src/bus.rs:251-301`
- **Problema:** após `poll()` indicar `POLLIN`, `recv_frame(&mut conn)` é
  chamado com `set_read_timeout(None)`; se o cliente enviar um quadro parcial
  (ou travar no meio do comprimento), a thread fica bloqueada para sempre e
  não volta ao laço para checar `viva`/EOF.
- **Impacto:** cliente mal comportado ou conexão cortada no meio do frame
  prende a thread do servidor/cliente, impedindo fechamento e limpeza.
- **Fix mínimo:** leitura não-bloqueante com buffer por conexão (consumir o
  que o poll autorizou e completar o quadro em estados), ou deadline de
  leitura curto por quadro com fechamento nomeado no timeout.

### C12 — `gnome-keyring` é removido no customize e reinstalado/esperado no PAM

- **Estado:** CORRIGIDO no Lote 1 (v183) — removido o bloco `pacman -Rns`
  e o comentário E115 do customize; F16 (packages.add + PAM + autostart)
  é a dona única, com contrato de não-regressão na fase 20.
- **Arquivo:** `elite/fragments/elite-customize.sh:577-581` vs `:1114-1125`
  (e `elite/packages.add:157`, autostart F16 §7b)
- **Problema:** o customize remove `gnome-keyring` do live (`pacman -Rns`)
  além de cortar a linha do pacstrap; depois o mesmo script tenta vestir
  `pam_gnome_keyring.so` no `/etc/pam.d/sddm` condicionado a
  `gnome-keyring-daemon`. O autostart ainda espera o secret service.
- **Impacto:** instalação sem o cofre secret-service; Flatpaks/launchers
  (Steam/Heroic/Epic) não persistem tokens OAuth e o bloco PAM vira no-op.
- **Fix mínimo:** manter `gnome-keyring` (remover o `pacman -Rns` e a linha
  de veto) ou remover de forma coerente PAM + autostart + contrato F16;
  a decisão deve ser única e testada.

### C13 — Hook `networkd` do daemon aborta todos os links no primeiro erro

- **Estado:** CORRIGIDO no Lote 2 (v184) — erro de `DescribeLink` faz `continue` só naquele link e publica os que responderam; contrato na fase 20.
- **Arquivo:** `crates/elite-daemon/src/network.rs:386-408` (linha 399)
- **Problema:** `manager.call("DescribeLink", &(idx)).ok()?` transforma erro
  de um único link em `None` para a função inteira.
- **Impacto:** um link que falhe o DescribeLink (interface transitória, race
  de hotplug) apaga todos os demais links do estado publicado na barra.
- **Fix mínimo:** tratar o erro por link (pular/registrar o link falho e
  seguir o laço), publicando os links que responderam.

### C14 — Smoke/CI usam `ls | head -1` (ordem lexical) e checks condicionais

- **Estado:** CORRIGIDO no Lote 3 (v184) — seleção por `sort -V`, checksum obrigatório e falha dura, tratamento explícito de `releases/latest` (stable existente e não-prerelease), `pkgrel` lido do bloco do `elite-system` por awk (sem `grep -B2`); contratos na fase 20.
- **Arquivos:** `.github/workflows/publish-packages.yml:268,316`;
  `.github/workflows/promover-testing.yml:75-80,120,173,216,218`;
  `tests/ci-runtime-smoke.sh:51-52`
- **Problema:** seleção do artefato por `ls ... | head -1` escolhe
  lexicograficamente (ex.: `1.0.9` antes de `1.0.10`); o gate de checksum em
  `promover-testing.yml:75` só roda se o arquivo existir (ausência pula);
  `releases/latest` é assumido existir em `:120,:218`; o `pkgrel` é extraído
  com `grep -B2 pkgdesc=...` frágil; o filtro de `paths` do
  `publish-packages.yml` cobre só `usr/local/bin/**`, `vendor/**`,
  `crates/**`, tests e `.ci`.
- **Impacto:** canal/promoção podem manter o pacote errado, promover build sem
  checksum ou falhar de forma obscura; o resumo técnico mostra pkgrel errado.
- **Fix mínimo:** selecionar por versão real (`sort -V`/pacote do build ou
  saída do makepkg), exigir o arquivo de checksum (falhar se ausente), tratar
  release inexistente com verificação explícita, e ler o pkgrel do PKGBUILD
  gerado/`makepkg --printsrcinfo` em vez de `grep -B2`.

---

## Médio

### M1 — Cobertura do guard E41 e gatilhos do Canal não cobrem o pacote

- **Estado:** CORRIGIDO no Lote 3 (v184) — `guard-pkgrel.sh` usa `PKG_PATHS` espelhando o staging real do `build.sh` (com exclusões de target/cargo-home) e o filtro `paths` do `publish-packages.yml` cobre o mesmo staging; `elite/fragments` segue ISO-only via `apply-overlay.sh` e tag `v*`; contratos na fase 20.
- **Arquivos:** `.ci/guard-pkgrel.sh:77-81`;
  `.ci/build.sh:343-718` (staging do `elite-system`);
  `.github/workflows/publish-packages.yml:39-59`
- **Problema:** o guard só observa `elite/airootfs/usr/local/bin`,
  `etc/systemd/system/elite-*`, `vendor/` e `crates/**`. O build empacota
  também `etc/systemd/system/scx-lavd.service`, `system-sleep/elite-*`,
  `sudoers.d`, `skel/**`, `sddm`, `polkit-1`, `udev`, `systemd/network`,
  `share/glib-2.0`, `share/icons`, `pacman.d`, etc. O filtro `paths` do
  `publish-packages.yml` também não inclui esses caminhos. (`elite/fragments`
  é ISO-only via `scripts/apply-overlay.sh:588`, não entra no `elite-system`;
  não deve exigir pkgrel, mas os seus arquivos precisam de gate de ISO.)
- **Impacto:** mudança de conteúdo empacotado não dispara o Canal nem exige
  bump de `pkgrel`; o rig não recebe a correção pelo `pacman -Syu`.
- **Fix mínimo:** gerar a lista de caminhos do guard a partir do próprio
  staging do `build.sh` (fonte única) e alinhar `paths` do workflow; validar
  que `elite/fragments` está coberto pelos gatilhos de ISO/build.

### M2 — `craft-flatpak limpar` engole falha e anuncia sucesso

- **Arquivo:** `elite/airootfs/usr/local/bin/craft-flatpak:223-235`
- **Problema:** `flatpak uninstall --unused ... || true` descarta o rc; em
  seguida o script registra "runtimes/dados órfãos varridos" e retorna 0
  mesmo quando o uninstall falhou.
- **Impacto:** o dono vê aviso de limpeza quando nada saiu; diagnóstico perdido.
- **Fix mínimo:** capturar `rc=$?`; se `rc != 0` e a saída não for
  `nothing unused`, reportar falha nomeada e retornar não-zero.

### M3 — `craft-display save-event`: guarda de estado vazio é código morto

- **Estado:** CORRIGIDO no Lote 1 (v183) — guarda testa o estado cru
  (`_estado_agora="$(state_keys 2>/dev/null)"`) sem o `md5sum` eterno;
  contrato na fase 20.
- **Arquivo:** `elite/airootfs/usr/local/bin/craft-display:986-995`
- **Problema:** `_agora="$(state_keys | sort | md5sum | cut ...)"` sempre
  devolve um hash não vazio (inclusive o md5 da string vazia); o `if
  [ -z "$_agora" ]` nunca é verdadeiro.
- **Impacto:** o caminho de recusa na queda do compositor não roda; o save
  segue para os gates seguintes com hash de estado vazio (o `do_save` depois
  recusa, mas a guarda e o log prometidos não existem).
- **Fix mínimo:** capturar o estado bruto antes do hash e testar
  `[ -n "$_bruto" ]` (ou `[ -n "$(state_keys)" ]`) para retornar 1.

### M4 — Bloco GRUB duplicado no `elite-post-upgrade`

- **Estado:** CORRIGIDO no Lote 1 (v183) — removido o bloco 1.0-93
  duplicado; `mitigations=off`/`nowatchdog` e o rebuild ficam no bloco
  primário + F28-c (3 `grub-mkconfig` na 1ª dose, contrato na fase 20).
- **Arquivo:** `elite/airootfs/usr/local/bin/elite-post-upgrade:7232-7243`
  vs bloco primário em `:4807-4872` (e bloco F28 em `:7330`)
- **Problema:** o mesmo token/`grub-mkconfig` legado continua ativo; o teste
  observou `grub-mkconfig` 4× na primeira dose (esperado 3×).
- **Impacto:** regravação duplicada do GRUB a cada dose (lentidão e risco de
  conflito de ordem entre os blocos); contrato fica frouxo por observar só
  "≥ N".
- **Fix mínimo:** reduzir a um único bloco idempotente (marcar o legado como
  removido/no-op) e fixar o número exato de execuções no teste.

### M5 — `screensaver.rs`: erro de D-Bus vira morte de dono e `GetActiveTime` fixo

- **Estado:** CORRIGIDO no Lote 2 (v184) — só `NameHasNoOwner`/`ServiceUnknown` ceifam o cookie (erro transitório preserva); `GetActiveTime` nasce do hyprlock não-zumbi mais velho via `/proc`; `SetActive(false)` é no-op explícito com log; contrato/teste na fase 20.
- **Arquivo:** `crates/elite-daemon/src/screensaver.rs:95-102,195-220`
- **Problema:** `proxy.call("GetNameOwner").is_ok()` trata qualquer erro de
  bus como dono morto e ceifa o cookie; `GetActiveTime` retorna 0 mesmo com
  `hyprlock` vivo; `SetActive(false)` é no-op silencioso.
- **Impacto:** cookie válido pode ser removido em erro transitório; clientes
  que consultam `org.freedesktop.ScreenSaver` recebem tempo de atividade
  errado.
- **Fix mínimo:** distinguir erro de D-Bus (`NameHasNoOwner`/`ServiceUnknown`)
  de falha transitória antes de ceifar; implementar `GetActiveTime` a partir
  do nascimento do `hyprlock` (ou documentar/contrato se o valor 0 é intencional
  e não usado) e tratar desativação de forma explícita.

### M6 — Escopo do shellcheck local diverge do CI

- **Estado:** CORRIGIDO no Lote 3 (v184) — fase 20 espelha o escopo do `build.yml` (fragments, profile.d, testes, session_smoke, iso-qemu); contratos na fase 20.
- **Arquivo:** `tests/phases/20-estatica.sh:459-467` vs
  `.github/workflows/build.yml:73-82`
- **Problema:** a fase 20 diz ser espelho do gate, mas não inclui
  `elite/fragments/*.sh`, `etc/profile.d/*.sh`, `tests/*.sh`, `tests/phases/*.sh`,
  `tests/hardware/run.sh`, `tests/session_smoke/run.sh`, `tests/iso-qemu/run.sh`.
- **Impacto:** arquivo pode passar local e reprovar no CI (ou o contrário).
- **Fix mínimo:** extrair a lista de arquivos para um único script/lista usada
  pelos dois gates.

### M7 — `scripts/dev-sync.sh` quebra no alvo default e omite bins

- **Estado:** CORRIGIDO no Lote 3 (v184) — `CRATES_BUILD` inicializado e alvo default `gui` tratado; `all` cobre os 7 membros (inclui `craft-portal-chooser`); `craft-tools` realoca `craft-audit`/`craft-osd`; contratos na fase 20.
- **Arquivo:** `scripts/dev-sync.sh:42,75-79,87`
- **Problema:** `ALVO="gui"` não casa em nenhum ramo do `case` (só
  `bar|dock|all`), deixando `CRATES_BUILD` indefinido sob `set -u`;
  `BINS_DE` de `craft-tools` só lista `craft-update craft-clean craft-help`
  (omite `craft-audit` e `craft-osd`); `all` omite `craft-portal-chooser`.
- **Impacto:** `dev-sync.sh` sem argumento aborta por variável não definida;
  `--all` não valida portal-chooser e não realoca os binários novos.
- **Fix mínimo:** inicializar `CRATES_BUILD=(...)` antes do `case` (ou tratar
  `gui`), completar `BINS_DE` e `all` com os 7 membros/bins do workspace.

### M8 — `ci-health-check.sh` lista workflows inconsistentes

- **Estado:** CORRIGIDO no Lote 3 (v184) — lista única `WORKFLOWS` consumida pelos modos `gh` e REST, incluindo `promover-testing.yml` e `verify-install.yml`; contrato na fase 20.
- **Arquivo:** `scripts/ci-health-check.sh:42-48,57`
- **Problema:** o modo `gh` lista 3 workflows (sem `verify-install.yml`); o
  modo REST lista `tests.yml`, `publish-packages.yml`, `build.yml` (sem
  `promover-testing.yml` e sem `verify-install.yml`).
- **Impacto:** falha de gate de install/promoção fica invisível no vigia.
- **Fix mínimo:** fonte única da lista de workflows vivos (ou derivar de
  `.github/workflows`), usada nos dois modos.

### M9 — Testes dependem do host (PATH, `/etc`, `/bin/sh`) e do Python

- **Estado:** CORRIGIDO no Lote 3 (v184) — fase 45 usa PATH selado com `bin-vazio`/allowlist e `/bin/bash`; `tests/hardware/run.sh` usa `/etc` sintético, `/boot` e `/usr/local/bin` bind de vazios do sandbox e `sysbin` allowlist; matriz passa `SUMMARY 86 0`; contratos na fase 20.
- **Arquivos:** `tests/phases/45-rig-home.sh:740-860`,
  `tests/hardware/run.sh` (`seed_etc`, binds do sandbox)
- **Problema:** a fase 45 usa o `/usr/bin/pwvucontrol` do host via PATH
  (o gate de `python3` do seletor saiu no Lote 1; o vazamento de PATH
  segue); a fase 55 copia `/etc` do host e
  monta diretórios do host sem isolar `/usr/local/bin` e `/boot`. Na execução
  da auditoria, fase 45 falhou por vazamento de PATH e fase 55 falhou por
  vazamento de `/etc` do host (o `elite-post-upgrade` leu config do host).
- **Impacto:** a suíte não é hermética: resultado muda de máquina para máquina
  e pode esconder/gerar falhas que não existem no produto.
- **Fix mínimo:** fixar `PATH` do sandbox, substituir `/usr/bin` por stubs
  próprios, copiar apenas o mínimo necessário de `/etc` (ou gerar fixture
  hermética) e remover o gate de `python3` do rig.

### M10 — Deriva de versão entre Cargo, PKGBUILD e daemon

- **Estado:** CORRIGIDO no Lote 2 (v184) — `elite-daemon` usa `env!("CARGO_PKG_VERSION")`; `build.sh` em `pkgrel=184.0`; crates GUI `1.0.184` + `crates/Cargo.lock`; pinos atualizados nas fases 10/20; contrato na fase 20.
- **Arquivos:** `crates/craft-bar-rs/Cargo.toml:26`,
  `crates/craft-dock-rs/Cargo.toml:25`,
  `crates/craft-portal-chooser/Cargo.toml:35` (`1.0.170`);
  `.ci/build.sh:4945` (`pkgrel=183.0`);
  `crates/elite-daemon/src/main.rs:86` (`VERSION = "2.2.0"`, Cargo em `2.0.0`);
  contratos em `tests/phases/10-estrutura.sh:59`,
  `tests/phases/20-estatica.sh:4670-4671,4887`
- **Problema:** o carimbo da dose (`1.0.170`) e o `pkgrel` (`182.0`) não
  acompanham; o daemon ainda usa literal `2.2.0` em vez de
  `env!("CARGO_PKG_VERSION")`.
- **Impacto:** banners/logs mentem a versão; testes congelam número antigo e
  precisam ser editados à mão a cada dose.
- **Fix mínimo:** fonte única de versão (substituição no PKGBUILD a partir do
  `pkgrel` ou `env!("CARGO_PKG_VERSION")` em todos os bins), contratos
  derivando do mesmo valor.

### M11 — `craft-bar-rs`/dock saem 0 sem display sob `Restart=always`

- **Arquivo:** `crates/craft-bar-rs/src/main.rs:214-217` (e equivalente na
  dock), units `elite/airootfs/etc/systemd/system/craft-bar-rs.service` e
  `craft-dock-rs.service`
- **Problema:** sem `WAYLAND_DISPLAY` o binário sai com `exit(0)`; a unit tem
  `Restart=always` e `SuccessExitStatus=1`, então saída 0 ainda é reiniciada
  até o `StartLimitBurst`.
- **Impacto:** loop curto de reinícios e log ruidoso em arranque sem display.
- **Fix mínimo:** alinhar código e unit: sair com status de sucesso terminal
  reconhecido pelo systemd (p.ex. `exit 1` + `SuccessExitStatus=1` e
  `Restart=on-failure`, ou `RestartPreventExitStatus`), mantendo o log honesto.

### M12 — `elite-resume-display`/sleep hooks: logs e erros

- **Arquivo:** `elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-display:137-148,278-284`
  (e `elite-resume-usb`, `elite-sleep-report`)
- **Problema:** falhas de `setpriv`/`wlopm`/`recover` são registradas em
  `logger` mas o hook sempre sai 0; o waiter desapegado não tem supervisão
  e a falha final é só log (comportamento pode ser intencional para não
  bloquear o thaw). `audio_volta` engole o resultado do `systemctl --user
  restart` e retorna 0 sempre.
- **Impacto:** erro de áudio/rede não tem sinal de saída para quem chama;
  o diagnóstico depende só de `journalctl`, e o dono pode ficar sem som/vídeo
  sem um marcador consultável pelo dump.
- **Fix mínimo:** se o desenho exige não bloquear o systemd-sleep, manter
  exit 0 mas emitir marcador persistente (`/run/elite/resume-status`) lido
  pelo `craft-dump`; em `audio_volta`, registrar falha nomeada quando o
  último degrau também falhar.

### M13 — Cobertura de fallback gráfico concentrada só no `craft-display`

- **Arquivos:** `tests/phases/62-display-sim.sh`; ausência de simulação
  executável equivalente para bar/dock/daemon/dump
- **Problema:** só o `craft-display` tem simulação executável de fallback;
  barra/dock/daemon/dump têm contratos majoritariamente estáticos ou de
  caminho feliz, e os SKIPs de C4 escondem falhas.
- **Impacto:** regressões em fallback de runtime passam a porteira.
- **Fix mínimo:** portar os cenários de fallback de bar/dock/daemon/dump para
  rigs executáveis headless (com seams já existentes) ou declarar por escrito
  o que não é coberto e bloquear o fake-green.

### M14 — `craft-dump-rs`: erros de `chown`/`tar` e fallback de data

- **Arquivo:** `crates/craft-dump-rs/src/main.rs:1916-1933,1938-1945,2625-2641`
- **Problema:** `chown` do dump/tar tem retorno descartado (`let _ = colhe`);
  `stamp_agora` cai em `"sem-data"` se `date` faltar e dois dumps no mesmo
  segundo colidem; `tar` falho é só mensagem (ok), mas o `.txt` e `.tar.gz`
  usam `/tmp` previsível.
- **Impacto:** arquivo pode ficar com dono root (legível por 0644, mas não
  editável) ou colidir; evidência sem dono claro.
- **Fix mínimo:** conferir `colhe` do `chown` e reportar falha nomeada; usar
  `mktemp`/PID no carimbo; manter `tar` falho como aviso explícito.

### M15 — `elite-core` caminhos de ambiente vazios

- **Arquivo:** `crates/elite-core/src/lib.rs:45-52`; `persist.rs:20-28`
- **Problema:** `ELITE_BUS_DIR`/`XDG_RUNTIME_DIR`/`XDG_CONFIG_HOME`/`HOME`
  são aceitos sem filtro de string vazia (diferente de `xdg_dir` em
  `craft-bar-rs`); `ELITE_BUS_DIR=""` devolve caminho relativo
  (`.../elite`) e `bus_dir` não valida.
- **Impacto:** variáveis vazias (comum em scripts/ambientes) desviam socket e
  config para o diretório corrente.
- **Fix mínimo:** usar `.filter(|v| !v.is_empty())` em todos os helpers de
  ambiente e cair no default seguro.

### M16 — `craft-portal-chooser`/`craft-dock-rs`/bar: logs e fallbacks

- **Arquivos:** `crates/craft-bar-rs/src/main.rs:91-170`;
  `crates/craft-dock-rs/src/main.rs` (paths/log);
  `crates/craft-portal-chooser/src/main.rs:1050-1053`
- **Problema:** fallback de `XDG_RUNTIME_DIR` para `/tmp` no pidfile de
  gravação (diretório compartilhado, previsível); `current_uid()` cai em 0
  silenciosamente; `log_to` trunca o log para vazio em vez de manter a cauda.
- **Impacto:** pidfile em `/tmp` sujeito a colisão/symlink e permissões;
  diagnóstico perde histórico; uid 0 pode apontar para runtime errado.
- **Fix mínimo:** recusar sem `XDG_RUNTIME_DIR` (ou usar `/run/user/$UID` via
  `getuid`), logar erro se `/proc/self/status` falhar, e podar mantendo a
  cauda (como o autostart já faz com 128 KiB).

---

## Limpeza

### L1 — Saída fixa em `/tmp` nos testes

- **Estado:** CORRIGIDO no Lote 3 (v184) — `30-cargo.sh` usa `mktemp` + trap de limpeza; contrato na fase 20.
- **Arquivo:** `tests/phases/30-cargo.sh:20` (`/tmp/elite-sem-unwrap.out`)
- **Problema:** arquivo global fixo; runs paralelos ou resíduo antigo podem
  contaminar o resultado.
- **Fix mínimo:** `mktemp` + `trap` de limpeza.

### L2 — Asset `wlrctl` anunciado no release mas não construído

- **Estado:** CORRIGIDO no Lote 3 (v184) — menção órfã ao `wlrctl` removida do `build.yml`; contrato na fase 20.
- **Arquivos:** `.github/workflows/build.yml:382`;
  `.ci/build.sh:5322-5325` (`PKG_LIST=(qt5-virtualkeyboard iwgtk elite-system)`
  / `iwgtk elite-system`)
- **Problema:** o corpo da release cita `wlrctl` como asset do repo
  `[elite-local]`, mas ele não está no `PKG_LIST` nem no staging.
- **Fix mínimo:** remover a menção ou incluir `wlrctl` na fila de construção
  e publicação; alinhar contrato.

### L3 — `elite-select` mantém JSON de `pactl` só para nomear saída

- **Estado:** CORRIGIDO no Lote 1 (v183) — `sinks_lista()` lê o texto
  nativo de `pactl list sinks`; zero `-f json`/JSON no seletor.
- **Arquivo:** `elite/airootfs/usr/local/bin/elite-select:43-89`
- **Problema:** além do `python3` (C3), o parser atual usa `pactl -f json`
  inteiramente para extrair a descrição do sink; pode ser substituído por
  leitura direta de `wpctl status` já usada ao lado.
- **Fix mínimo:** eliminar a dependência de JSON e o parser Python; manter o
  recorte `Pro` no `sed`.

### L4 — `docs/` vivos com deriva confirmada

- **Estado:** CORRIGIDO no Lote 3 (v184) — `ESTRUTURA.md`, `BUILDING.md`, `VERIFICATION.md`, `SCRIPTS.md`, `SYSTEM-CONTRACTS.md` e `ARCHITECTURE.md` reconciliados com o código atual (15 fases, sem timers de cadência, staging real, canais testing/stable, relatório único).
- **Arquivos:** `docs/ESTRUTURA.md` (cita `vendor/`, units aposentadas);
  `docs/BUILDING.md` (5 fases antigas, Brave Origin, AUR, pywal);
  `docs/VERIFICATION.md:15,35` (duplicação de título, "6 fases" antigo);
  `docs/SCRIPTS.md` (nomes/descrições defasadas de craft-pick/waybar);
  `docs/SYSTEM-CONTRACTS.md:17` (`v*` "só audita" — `build.yml` constrói a
  release e `tests.yml` também roda em tag `v*`); `docs/ARCHITECTURE.md`
  (udiskie/cliphist/nmcli/swaync/craft-pick e 6 crates — atualizado nesta
  auditoria; ver novo conteúdo).
- **Problema:** documentação viva contradiz o código vivo (regra do
  AGENTS: em conflito, corrigir a doc no mesmo commit).
- **Fix mínimo:** reconciliar os documentos restantes com o código/contratos
  atuais; AGENTS.md já corrigido (comando YAML sem Python).

### L5 — `craft-dump-rs` e `elite-core` ignoram erros de escrita/leitura de log

- **Arquivos:** `crates/craft-bar-rs/src/main.rs:139-158`;
  `crates/craft-dump-rs/src/main.rs:1923-1925`
- **Problema:** falhas de `create_dir_all`/`writeln!`/`chown` são silenciosas;
  em disco cheio o diagnóstico desaparece sem aviso.
- **Fix mínimo:** manter o best-effort, mas emitir contador/aviso no stderr do
  primeiro erro (sem quebrar a UI).

---

## Fechados na v186 (P1/P3)

- **P1.1 — janela maximizada no fio:** `WindowInfo.maximized` (serde
  default false), `BusReq::Maximize { id, on }` e `BusReq::Fullscreen
  { id, on }`; o daemon lê o byte 0 do State do toplevel em
  `interpreta_estado` e chama `set_maximized`/`unset_maximized` e
  `set_fullscreen`/`unset_fullscreen`. Contratos e testes na fase 20
  (v186) e nos testes Rust do `elite-core`/daemon.
- **P1.2 — indicadores de quatro estados e menu de janela da dock:**
  `F_MAXIMIZED = 1` restaurado; `estados_indicador` (running/focused/
  minimized/outra-mesa) sobre `na_mesa_viva`; classes `.running`,
  `.focused`, `.minimized`, `.outra-mesa` em `theme.css`/`dock.css`; menu
  da dock com alvo explícito (`alvo_do_app`/`acao_janela`) para
  Maximizar/Restaurar, Minimizar, Tela cheia/Sair da tela cheia e Fechar.
  Contrato/teste na fase 20 e em `craft-dock-rs/src/sock.rs`.
- **P1.3/P1.4 — fecho universal único:** `BusReq::FechaOverlays { who,
  exceto_pid, cards, painel }` e `BusMsg::FechaOverlays { who, cards }`
  com defaults tolerantes a JSON de era; o daemon usa
  `sinal_para_comms_exceto` (preserva o card autor), `cards=false` no
  toggle do ⏻ e `painel=false` no clique direito do relógio; barra, dock
  e chooser pedem pelo verbo único (`pede_fecho_universal`,
  `fecha_overlays_cruzados`, `envia_req_avulso` com Ack de teto), sem
  `pkill` nem `publish` avulsos. Contratos na fase 20 e testes Rust de
  fio/JSON.
- **P1.5 — DND sem polling:** o `timeout_add_seconds_local(30)` do DND
  morreu; a lua refresca no arranque, no subscribe do swaync
  (`ouve_swaync_subscribe`), no gesto do relógio (400ms após `-t`), em
  `Msg::FechaOverlays` e em `Msg::DndCheca`. Contrato na seção v186 da
  fase 20.
- **P3 — posse de portais e cursor:** o pacote não possui mais
  `/usr/share/xdg-desktop-portal/labwc-portals.conf` nem
  `/usr/share/icons/default/index.theme`; os mestres ficam em
  `/usr/local/share/elite/` e `elite-post-upgrade` entrega
  `/etc/xdg-desktop-portal/labwc-portals.conf` (maior precedência em
  `portals.conf(5)`) e `/usr/share/icons/default/index.theme`
  (cmp-gated, backup `.bak-elite-v186`), preservando a posse de `labwc` e
  `default-cursors`; `elite-dose` não força mais o overwrite do cursor.
  Contratos na fase 20 e docs vivos reconciliados.

---

## Pendências da v182 (fora do escopo read-only; aguardam aprovação do dono)

Registradas no fechamento anterior e **não** executadas nesta auditoria:

- Comando/ajuste de DP-2 em 200 Hz.
- Teste do cgroup do Waydroid.
- Testes de RAM.
- Limpeza de coredumps.
- `/etc/sensors.d/elite-nct6798.conf`.

Nenhuma delas foi aplicada ou validada contra a árvore v182 nesta rodada.

---

## Achados do host vivo na 1.0-185.0 (2027-01-01) — consolidado para revisão na nuvem

Diagnóstico read-only da sessão real (`audit-v182/` local não é
versionado; o resumo fica em `docs/AUDIT_SUMMARY.md` §6).

### Crashes e ambiente observados

- **Waydroid `surfaceflinger`** — SIGSEGV em Mesa (`libgbm_mesa`/
  `libEGL_mesa`); no boot anterior `composer@2.1-se` SIGSEGV e
  `surfaceflinger` SIGABRT.
- **Firefox `Isolated Web Co`** — SIGSEGV em `libxul.so` (5 eventos);
  **Discord** — SIGTRAP; **`opencode`/`mocktail`** — SIGSEGV no boot
  anterior.
- **LXC do Waydroid:** `lxc.mount.auto = cgroup:ro sys:ro proc` com
  host só `cgroup2` rw → `createProcessGroup: Read-only file system`;
  loop de `vendor.drm-clearkey-service`.
- **Carga:** `com.tencent.hyrzol` (Waydroid) ~1,6–1,8 GB RSS e ~62% de
  um CPU explicam a degradação; não há OOM/vazamento no host.
- **Mesas:** `ext_workspace_manager_v1` v1 ativo, 4 mesas, `desk=1`; o
  Firefox mantém `desk=1, cur=0` (fora do viewport), comportamento
  registrado.

### A1 — Cliques do mouse param durante partidas longas no Waydroid

- **Estado:** ABERTO — requer root e validação no rig (fora do escopo
  de edição da árvore nesta rodada).
- **Sintoma:** durante partidas longas no jogo Android
  `com.tencent.hyrzol` (Waydroid `1.6.3-1`, MAINLINE), os cliques do
  mouse deixam de funcionar.
- **Causas possíveis já mapeadas:** (1) desalinhamento da superfície
  fixa em `982px` (fullscreen 1920x982 em `y=49` vs normal `y=30`);
  (2) restart/SIGSEGV de `surfaceflinger`/`composer@2.1-se`;
  (3) ausência de `FechaOverlays` no fecho de overlays da `1.0-185.0`;
  (4) necessidade de testar `persist.waydroid.fake_touch`.
- **Próximo passo (dono, com root/backup):** testar
  `persist.waydroid.fake_touch` e a matriz de
  `persist.waydroid.width/height` (ou `multi_windows`) no
  `/var/lib/waydroid/waydroid.cfg`, acompanhando `logcat` durante a
  partida; repetir na `1.0-186.0` com o `FechaOverlays` único.

### B1 — BTRFS: `incorrect extent count` no boot 0

- **Estado:** ABERTO — exige verificação fora da raiz montada; `btrfs
  check --repair` continua proibido nesta rodada.
- **Evidência:** no boot 0 de 2027-01-01 10:57:14, kernel
  `7.4.0-5-cachyos-eac`, dispositivo `nvme0n1p2`:
  `BTRFS error (device nvme0n1p2): incorrect extent count for 30408704;
  counted 8820, expected 8663`. Raiz BTRFS com `space_cache=v2`,
  `compress=zstd:1`, `ssd`, `discard=async`, subvol `@`. O boot anterior
  (`-1`) não apresentou o mesmo erro.
- **Impacto:** contabilidade de extent tree inconsistente; não houve
  panic/OOM/erro de I/O no mesmo boot, mas é um alerta real de
  integridade que invalida a afirmação antiga “sem erro de btrfs/disco”
  (corrigida em `docs/AUDIT_SUMMARY.md` §6).
- **Próximo passo (dono, com root/mídia de resgate):** rodar
  `btrfs check --readonly` na partição desmontada, guardar a saída e só
  decidir reparo depois; não usar `--repair` por conta própria.

### A2 — `/var/cache` ocupado no desligamento do boot `-1`

- **Estado:** ABERTO (sem prova post-mortem do PID exato) — requer
  instrumentação no próximo desligamento.
- **Evidência:** 2026-12-31 20:44:16:
  `umount: /var/cache: o alvo está ocupado` / `Failed unmounting
  /var/cache`; `/home`, `/boot/efi` e `/tmp` desmontaram. No mesmo
  instante: `craft-bar-rs.service: Unit process 1539 (swaync-client)
  remains running after unit stopped.`; `sddm-helper` recebeu SIGTERM e
  o SDDM registrou `Process crashed`/`exit code 1`;
  `xdg-desktop-portal-gtk` tentou subir sem display (`cannot open
  display`); ainda nasciam `craft-idle menu`/`craft-popover` às
  20:44:13–14.
- **Causa provável:** processo residual da sessão do usuário (provável
  `swaync-client` ou serviço de sessão relançado no teardown) segurando
  caminho/arquivo em `/var/cache`; o journal não identifica qual PID
  segurava o mount.
- **Próximo passo:** no próximo desligamento, capturar `fuser -vm
  /var/cache` e `lsof +D /var/cache` antes do `umount` (ou um hook de
  shutdown read-only que registre os detentores) para confirmar o
  processo.

### GPUReclaim/TTM: contabilidade do kernel, não vazamento de apps

- **Estado:** diagnóstico fechado; validação manual do shrinker TTM
  pendente.
- **Evidência:** às 3h30, Mem usada ~5,7 GiB/31 GiB, `AnonPages` ~2,98 GB,
  `Cached` ~10,0 GB, `Slab` ~335 MB; às 14h, Mem usada ~16 GiB,
  `MemAvailable` ~14 GiB, `AnonPages` ~4,14 GB, `Cached` ~10,2 GB,
  `Slab` ~606 MB, `GPUReclaim` 10.572.560 kB (~10,08 GiB), `GPUActive`
  324.768 kB; pós-jogo às 01:36, `GPUReclaim` 10.689.952 kB (~10,19 GiB),
  `GPUActive` 169.072 kB, `nr_gpu_reclaim` 2.672.488,
  `ttm/page_pool_size=0`, `dma32_pages_limit=524288`,
  `pages_limit=4092569`. O `GPUReclaim` é contabilidade TTM/DRM (patch
  CachyOS `drm/ttm: Skip GPU MM stats for DMA-allocated pool pages`,
  CachyOS #1236), não RSS de aplicativo.
- **Próximo passo:** hipótese de teste manual pós-reboot do shrinker TTM
  (ver lista abaixo).

### Prioridade invertida: `ananicy-cpp`, não `scx-lavd`

- **Estado:** diagnosticado; ajuste fora da 186 (proposta de PR separada).
- **Evidência:** `scx-lavd` ativo (`lavd_1.1.5_x86_64_unknown_linux_gnu`)
  e `ananicy-cpp.service` ativo. Regras padrão em
  `/etc/ananicy.d/00-default/Games/launchers.rules` e
  `/etc/ananicy.d/00-types.types`: `steam`/`steam.sh`/`Steam.exe` =
  `Launcher` (`nice: 16`, `ioclass: idle`), `steamwebhelper`/`firefox` =
  `Doc-View` (`nice: -4`), `Discord` = `Chat` (`nice: -3`), `Game` =
  `nice: -5`; processos vivos observados refletem a inversão.
- **Próximo passo:** testar `ananicy-cpp` parado após reboot e comparar
  prioridades/fluidez antes de qualquer mudança de regra.

### `A-Tab`: dupla origem (`rc.xml` + ouvinte de foco) e contrato atual

- **Estado:** diagnosticado; simplificação fica para PR separada.
- **Evidência:** `rc.xml` tem `NextWindow`/`PreviousWindow` +
  `Execute "elite-daemon overlays"` (v174); `wayland.rs` chama
  `fecha_overlays_da_casa(None, true, true)` a cada ativação de toplevel e
  publica `BusMsg::FechaOverlays`. A fase 20 exige
  `command="elite-daemon overlays"` em `rc.xml` (`:1927`),
  `v174_altab_overlays` em `elite-post-upgrade` (`:1928`) e o verbo único
  no daemon (`:5810`); por isso remover o `Execute` duplicado quebraria
  contrato atual e **não** entra na 186.

### Auditoria anti-cheat / LSM / kernel (somente leitura)

- **Kernel:** só `linux-cachyos-eac 7.4.0-5` instalado (repo
  `cachyos-v3`; EEVDF + LTO, “configured for Easy Anti-Cheat Linux v2
  kernel and modules”); sem `linux`/`linux-lts`. `ntsync` carregado,
  `/dev/ntsync` `0666`.
- **Cmdline:** `lsm=landlock,lockdown,yama,integrity,apparmor,bpf`,
  `mitigations=off`, `nowatchdog`, `amdgpu.ppfeaturemask=0xffffffff`,
  `zswap.enabled=0`, `transparent_hugepage=madvise`,
  `mem_sleep_default=deep`.
- **LSM:** `lockdown,capability,landlock,yama,apparmor,bpf`; lockdown em
  `[integrity]` (`CONFIG_LOCK_DOWN_KERNEL_FORCE_INTEGRITY=y`), Secure Boot
  desativado (`SecureBoot` efivar = `0`, `bootctl` sem Secure Boot/Setup
  Mode); AppArmor módulo `Y`, serviço `inactive`, sem perfis carregados
  (só perfis LXC em `/etc/apparmor.d`).
- **Config do kernel:** `MODULE_SIG_FORCE=y`, `MODULE_SIG_ALL=y`,
  `MODULE_SIG_HASH="sha512"`, `SECURITY_DMESG_RESTRICT=y`,
  `STRICT_DEVMEM=y`, `IO_STRICT_DEVMEM=y`, `PROC_KCORE=y`,
  `KALLSYMS_ALL=y`, `STATIC_USERMODEHELPER` não setado,
  `ACPI_TABLE_UPGRADE` não setado, `HIBERNATION` não setado,
  `PREEMPT=y`/`PREEMPT_DYNAMIC=y`, `HZ=1000`, `SCHED_CLASS_EXT=y`,
  `NTSYNC=m`, `ZSWAP=y` (desligado por cmdline), `ZRAM=m`.
- **Sysctl:** `yam.ptrace_scope=1`, `mmap_min_addr=65536`,
  `unprivileged_userns_clone=1`, `unprivileged_bpf_disabled=2`,
  `split_lock_mitigate=0` nesta leitura (contrato de modo jogo em
  `tests/phases/59-jogo-rig.sh:107`), `fs.suid_dumpable=2`,
  `protected_regular/symlinks/hardlinks=1`, `dmesg_restrict=1`,
  `kptr_restrict=2`.
- **Ambiente/limits:** `/etc/environment` só `QT_QPA_PLATFORMTHEME`,
  `EDITOR`, `BROWSER`, `TERMINAL`, `XKB_*`, `MOZ_ENABLE_WAYLAND=1`,
  `MOZ_GTK_TITLEBAR_DECORATION=system`, `MALLOC_ARENA_MAX=2`;
  `10-elite-defaults.sh` só variáveis XDG; sem
  `LD_PRELOAD`/`LD_LIBRARY_PATH`/`VK_*`/`MANGOHUD` global;
  `limits.d/10-gamemode.conf` `@gamemode nice -10` e `20-audio.conf`
  `@audio rtprio 99 / nice -11`; `10-elite-gaming.conf` só
  `WINEDEBUG=-all`; `labwc/environment` `PROTON_USE_NTSYNC=1`,
  `SDL_VIDEODRIVER=wayland,x11`, `PROTON_ENABLE_WAYLAND` só opt-in por
  jogo desde v170.1; `99-elite-gaming.conf` `max_map_count=1048576` e
  userns=1; `99-elite-performance.conf` swappiness 180/vfs 50/fq/bbr.
- **Conclusão:** nenhum parâmetro ativo encontrado bloqueia
  assinatura/mmap/ptrace de Electron/CEF/Firefox/Waydroid de forma
  direta; `SEGV_MAPERR` exige isolar `mitigations=off`, `scx-lavd`,
  `ananicy-cpp`, kernel 7.4, TTM e Waydroid.

### Fatos de hardware/pacotes e hipóteses manuais pós-reboot

- Placa-mãe `TUF GAMING A520M-PLUS II`, BIOS `3611` (2024-09-30); único
  kernel instalado `linux-cachyos-eac 7.4.0-5` (sem `linux`/`linux-lts`).
- `qt5-virtualkeyboard 5.15.19-1` é dependência de `archcraft-sddm-theme`
  (instalado como dependência de outro pacote); **não** remover.
- **Hipóteses para teste manual pós-reboot (fora da 186):** shrinker
  TTM/GPU após reboot limpo; `ananicy-cpp` parado; teste A/B com
  `linux-lts`; `btrfs check --readonly` fora da raiz (nunca `--repair`);
  perfil JEDEC/XMP na BIOS 3611 + estabilidade de RAM; Waydroid
  `persist.waydroid.fake_touch` com `logcat`.
- **Escopo da 186:** entram apenas P1/P3, docs e contratos da v186;
  `A-Tab`/`rc.xml`, regras de `ananicy-cpp`, sysctl, cmdline e qualquer
  ajuste anti-cheat experimental ficam fora do commit e são propostos em
  PR separada após validação no rig.

### Pendências de validação pós-build da `1.0-186.0`

- **Matriz de workspaces:** indicadores de quatro estados na dock e
  menu de janela (Maximizar/Restaurar, Minimizar, Tela cheia/Sair da
  tela cheia) ao vivo, incluindo `on_current_workspace` combinado com
  a tag `desk`.
- **`FechaOverlays`:** todos os gatilhos (barra, dock, chooser, ⏻,
  `elite-daemon overlays`) pelo verbo único, sem `pkill`/`publish`
  avulsos e sem card empilhado.
- **P3:** após atualizar para `1.0-186.0`, conferir
  `/etc/xdg-desktop-portal/labwc-portals.conf`, `index.theme`
  cmp-gated e `pacman -Dk` sem as duas duplicidades de posse atuais.
