# SKILL · Fechamento de Release (a dose e o canal)

> O rito de fechar uma dose `1.0-XXX`. Sem esse checklist a porta não
> abre; a CI (a bancada de sempre) cobra cada item.

## Checklist de fechamento

1. **Contratos da porteira primeiro**: toda mudança vira contrato novo
   em `tests/phases/` (a suíte é a prova de regressão da casa).
2. **Documentação da dose**: `docs/releases/1.0-XXX.md` (o registro
   vivo — só a corrente atual vive em `docs/releases/`; o histórico
   mora em `docs/archive/releases/`), `docs/CHANGES.md` (a visão por
   versão no topo) e `AGENTS.md` §8 (o registro vivo da era).
3. **Testes**:
   - `cargo test --workspace`
   - `cargo test --workspace --no-default-features`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
   - `shellcheck` em todos os scripts tocados + `bash -n` nos hooks/bins.
4. **Porteira inteira**: `bash tests/run-tests.sh` — o veredito é
   `GO N/N` (zero falhas). Contrato de caminho que aponte para release
   arquivado ajusta para `docs/archive/releases/`.
5. **pkgrel NO MESMO commit (lei E41)**: incrementar `pkgrel` em
   `.ci/build.sh` no commit ÚNICO de fechamento — a pacote `1.0-XXX`
   nasce do MESMO evento que o código.
6. **Commit puro**: título da casa (o registro do fechamento na
   mensagem); **ZERO `Co-Authored-By`**, **ZERO trailer de agente**.
7. **Push**: `git push origin main` — **SEM tag git** (a tag de trabalho
   é a L4; a versão vive no pkgrel e na release do canal).
8. **CI confirmada**: `success` em `Test Suite` e `Canal testing
   [elite-local]` (a release testing com o pacote `elite-system-1.0-XXX`
   no db). Run vermelha = o réu nomeado no log vira cura na raiz
   (commit de lição), nunca bypass.

## Leis de apoio

- **E41**: pkgrel e código no mesmo commit — nunca separados.
- **E107**: zero `--` dentro de comentário XML (`menu.xml`/`rc.xml`).
- **E75.1**: `depends=` conferido contra o ambiente de build — o cinto
  do preflight nos DOIS ramos.
- **E151**: ler as skills (`docs/skills/*.md` + `.claude/skills/`)
  antes de fechar — a fundação visual e as réguas modulares.
- Veredicto de run: cada CI vermelha é um ensinamento com nome — o
  commit de lição descreve o réu e a cura (a escola E198-b).

## Aviso de escopo

Fechamento de documentação pura (sem código/pacote) NÃO toca `pkgrel`:
a dose é publicação de canal; o papel anda no commit da casa.
