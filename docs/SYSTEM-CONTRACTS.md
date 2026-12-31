# SYSTEM-CONTRACTS — os contratos invariantes da distro

**O que é isto:** a consolidação dos contratos que a casa **sempre** cobra —
as leis que atravessam versões e que a porteira (`tests/run-tests.sh`) veta
por building. Cada contrato nomeia a lei de origem (a letra E/F/L do AGENTS.md)
e o juiz que a cobra na suíte. Este papel é o MAPA para o agente de qualquer
era: o que nunca pode quebrar, em uma leitura.

---

## 1. As três regras do release

| Lei | Contrato | Juiz na porteira |
|---|---|---|
| **L2** | Commit com a suíte verde — a porteira roda ANTES do selo (`cargo test --workspace`, `clippy -D warnings`, porteira 0 falhas) | O hábito do agente; o trailer do commit narra as provas |
| **E41** | O `pkgrel` do `elite-system` sobe **NO MESMO commit** da dose (o guard do build cobra; os crates acompanham o carimbo `1.0.<pkgrel>` no mesmo fôlego) | `.ci/guard-pkgrel.sh` + fase 10/20 (âncoras de versão) |
| **L4** | O canal diário publica na prerelease `testing` (push `main`); a tag `v*` constrói a ISO e a release estável pelo `build.yml` (a suíte roda na tag via `tests.yml` e é `needs` do release); a promoção `testing → stable` é dispatch humano (`promover-testing.yml`) e exige checksum e stable existente | Fase 20 (contratos do canal) + workflows |

## 2. A erradicação do python

- **Zero arquivos `.py` no repositório.** O juiz de XML/INI/YAML/Execute da
  suíte é o `craft-audit` (núcleo std do `craft-tools`), pré-buildado no
  arranque da porteira e exportado como `ELITE_JUDGE`; a validação YAML dos
  workflows usa `craft-audit yaml`, com fallback `yq`/`ruby` e falha
  determinística se nenhum juiz existir. Nenhum gate, hook ou script volta
  ao Python.
- Juiz: fase 20 (`repo: ZERO arquivo .py no index` + validação YAML).

## 3. A frente gráfica (F28 e vizinhas)

- **F28 — o snap é a lei:** NUNCA `Center` nem `MoveToCenter` no `rc.xml`
  (janela sem dimensão é o crash do compositor). O posicionamento é
  sempre por `<position>` com `x`/`y` explícitos ou snap de borda.
- **L6 — a gui é julgada pelo Canal:** o `pkg-config gtk4` não existe no
  sandbox; o juízo de compilação da camada gráfica é o CI (`Canal testing`).
  O núcleo std-only roda em qualquer lugar (`--no-default-features`).
- **Zero `.unwrap()/.expect()` em runtime** (timers, D-Bus, IPC, I/O,
  mutexes): o SIGABRT de sessão não tem onde nascer. Juiz:
  `tests/lib/sem_unwrap.sh` (fase 30).
- **Zero avisos no build:** `cargo test` sem `warning:`; a CI compila com
  `RUSTFLAGS="-D dead_code -D unused_imports"` (v162) — código morto é erro
  de build; o `allow` **explícito** do fonte (cfg_attr de feature) segue
  legal — só o morto sem voz morre.

## 4. A casa e o chão dos rigs

- **Pacote único:** todo o código de casa viaja no `elite-system` (E50) —
  um número para olhar; hooks libalpm convocam os bins nos eventos.
- **Um dono por caminho:** o pacote nunca sobrescreve arquivo do dono
  (absent-only nas entregas ao home; `--overwrite` é vedado).
- **A ceifa é a lei dos aposentados:** a lista de ceifa do
  `elite-post-upgrade` (`_v161p_ceifa`) é a fonte da verdade — o app que
  entra nela morre com lançador, provisionamento e molde **no mesmo commit**
  (juiz de órfãos, regra 1, fase 10).
- **Zero órfãos na frente gráfica:** todo `.desktop` NoDisplay sombreia um
  app que a distro entrega (packages.add) ou que as cercas guardam
  (`_ofan`, lista das SETE da v160); todo lançador tem chamador no corpus
  (juiz de órfãos, regras 2 e 3, fase 10). Bins idem (juiz v159).
- **O instalado nasce limpo:** a etapa FINAL do Calamares remove pacotes,
  usuário e arquivos exclusivos do Live CD (`elite-limpeza-live`); o
  firstboot é a 2ª camada, nunca a única.

## 5. A bancada é a verdade final

- A porteira aprova a **árvore**; o **rig** valida a entrega. A fila
  `docs/VERIFY-QUEUE.md` registra o que aguarda dump da bancada com
  critério objetivo — nenhum release se considera fechado com a fila
  pendente sem veredito.
- O dump da dose (`dump-profundo-v<N>.txt`) é a evidência canônica: cada
  sintoma nomeado vira cura com commit; cada cura vira contrato na suíte.
- O relatório único pós-atualização é o `scripts/elite-mega-dump.sh`:
  read-only, zero Python, sem exigir sudo, sem constantes do host, com
  contador separado do ruído Waydroid e bloco de checagens seguras separado
  (prova estática: fase 20). O `elite-simula-e-dump` é o gêmeo controlado
  do dump no rig.

## 6. A segurança da casa

- **O token do GitHub vive FORA do git** (`.elite-gh-token`, ignorado para
  sempre — a escada §1.1): nunca rastreado, nunca impresso.
- **Menor privilégio na CI:** `permissions: contents: read` na suíte;
  `persist-credentials: false` em todo checkout.
- **O sudoers da casa é limpo** (`!insults`, dono pacman, `visudo -c` na
  dose); o wheel ativo suspende sem prompt (polkit E195) — narrow, sem
  wildcard.

## 7. A identidade do Canal

- `Test Suite` (`tests.yml`) — contratos em toda branch/PR e em tag `v*`.
- `Canal testing [elite-local]` (`publish-packages.yml`) — o canal diário
  no push do `main`: guard E41 → 0755 → makepkg → smoke real no labwc
  headless → prerelease `testing`. A release estável não é tocada.
- `Promover testing → stable` (`promover-testing.yml`) — dispatch humano:
  coleta a `testing`, exige checksum e versão inteira, e regrava a release
  estável existente (`releases/latest`) com prova db↔assets.
- `Build Elite ISO` (`build.yml`, tag `v*`) — ISO + pacotes; lint, suíte,
  build, verify e verify-install são gates do release (`needs`).
- A publicação é o espelho da árvore: uma versão só no ar de cada pacote
  da casa (`elite-system`, `iwgtk`).
