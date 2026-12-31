# AGENTS.md — archcraft-elite

Regras mínimas para qualquer modelo/agente trabalhar neste repo sem regredir a casa.

## As leis

1. **Causa raiz, nunca workaround empilhado.** Antes de editar, confirme a causa
   no código E no arquivo instalado real. Workaround sobre workaround é rejeitado
   no review. Se a causa não é provável no repo (hardware/ambiente), registre e
   instrumente o `craft-dump` — não invente fix.
2. **Zero texto morto/debug na UI.** Nada de labels de diagnóstico, placeholders
   ou frases de era em menus, popovers, OSD e notificações. O dono vê só produto.
3. **Popover/menu = toggle real.** Toda superfície transitória: abre E fecha pelo
   MESMO gatilho, fecha por clique fora e `Alt+Tab`, devolve o foco à última
   janela ativa. Item de estado (aplica e segue aberto) ≠ ação terminal (fecha).
4. **Commits sem trailer `Co-authored-by:`** e sem UUID no assunto. Uma dose de
   conteúdo = um bump de `pkgrel` NO MESMO commit (lei E41).
5. **PR só de CI/testes/docs/organização NÃO sobe `pkgrel`** — o pacote não mudou.
6. **Não deletar contratos ativos por idade.** Contrato que ficou obsoleto por
   mudança de comportamento é REESCRITO na mesma dose que muda o comportamento.
7. **Zero Python no repo** (a erradicação é lei); scripts novos nascem shellcheck
   `-S warning` limpos.

## Antes de commitar

```bash
bash tests/run-tests.sh                       # porteira: GO com 0 falhas
shellcheck -S warning -x <scripts editados>   # o mesmo gate do job lint
bash -n <scripts editados> ; git diff --check
# se tocou workflows: valide o YAML com parser não-Python (yaml/yq/ruby ou
# o gate da suíte) — python3 é proibido no repo (lei 7)
```

## Onde mora o quê

- `elite/airootfs/` — a camada instalada (bins, skel, systemd, udev, polkit); `crates/` — Rust
- `.ci/build.sh` — build da ISO/pacote; `tests/phases/` — contratos; `docs/skills/` — fundação visual
- Workflows vivos: `build.yml` (tag `v*`), `tests.yml` (todo push), `publish-packages.yml`
  (Canal testing), `promover-testing.yml` (dispatch), `verify-install.yml` (gate). Os do
  PR #1 (`iso-monthly`, `maintenance*`, `publish-artifact`) estão mortos — não referencie.
- `docs/releases/` e `docs/gestao/` são diários históricos (append-only).
- `docs/KNOWN_ISSUES.md` — registro vivo de defeitos confirmados (aberto até
  correção + contrato); `docs/AUDIT_SUMMARY.md` — última auditoria e limites.

Em conflito entre doc e código: o código vivo e a suíte de contratos são a verdade;
corrija a doc no mesmo commit.
