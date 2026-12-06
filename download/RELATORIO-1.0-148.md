# RELATÓRIO — elite-system 1.0-148 (F28 · Consolidação do Dossiê Unificado)

**Commit:** `9631fe0` (base: `2d0e56a` = `origin/main`, fast-forward limpo)
**Porteira local (fases executáveis no sandbox):** 2209 contratos · 0 falhas · 15 pulos honestos
(cargo/labwc/root ausentes no sandbox — o container da CI veste esses juízes)

## Estado do push

O sandbox desta sessão foi reciclado e **perdeu a credencial de push** que a sessão
anterior usava (`git push` autenticado; o MCP GitHub disponível não transporta
arquivos grandes). O commit está íntegro no repo local e pronto para subir com
UM comando, a partir de qualquer máquina com credencial:

```sh
# via bundle (contém o commit 9631fe0 exato, com autoria e mensagem):
git fetch elite-system-1.0-148.bundle main
git push origin FETCH_HEAD:main

# ou via patch (recria o commit):
git am elite-system-1.0-148.patch && git push origin main
```

Após o push: o job `puzzle` (tests.yml) roda a suíte completa no container
Arch (cargo + labwc + gtk4 + shellcheck) — os juízes novos (fase 45,
`labwc-actions`, `Invalid action` executivo, clippy, zeros-`.unwrap()`) vestem lá.

## O que a 1.0-148 entrega (8 frentes + CI)

| # | Frente | Cura |
|---|---|---|
| 1 | **rc.xml — a ação de centralização** | `MoveToCenter` da F27 era OUTRO fóssil (journal: `Invalid action: MoveToCenter` ×8). As 8 windowRules vestem `<action name="MoveTo" x="center" y="center" />`; migração F28-a cobre **Center E MoveToCenter** nos rigs, **atômica** (mktemp no mesmo dir + `sync -f` + rename), **backup datado**, validação por **dois juízes** e `labwc --reconfigure` na sessão viva |
| 2 | **Transição atômica de upgrade** | O trio (barra/dock/daemon) não renasce mais DENTRO da transação: a dose julga a fronteira do `db.lck` por `flock`; o hook PostTransaction spawna o worker `elite-sessao-recomeco` que espera a fronteira e veste com os bytes comprometidos |
| 3 | **Dock consciente de workspace** | App aberto só em outra mesa → clique esquerdo **lança nova instância na mesa atual** (fim do sequestro de foco); foco em outra mesa é gesto **explícito** no item novo "Focar janela em outra mesa" do menu do direito |
| 4 | **Dock — SIGABRT/arraste** | `connect_leave` na pílula veste o fim que o release perdido nunca entregou (fim do pulso eterno + ordem salva); pins unificados no `write_atomic` (fsync); versão do log nasce do `CARGO_PKG_VERSION` (1.0.148) |
| 5 | **Modo jogo estritamente manual** | `define()` idempotente (verbo repetido = eco, zero pkexec — mata a rajada 4× de 20:27), `flock` de execução em voo no `elite-power modo`, log de fusão com número REAL, clique direito da barra com debounce de 300ms |
| 6 | **MPRIS — zero fantasmas** | Recenso periódico (5s) ceifa da mesa quem não mora mais no barramento — o player travado "Tocando" para sempre morre |
| 7 | **GRUB — tema padrão Archcraft** | theme.txt da Elite sai do pacote/repo; castelos de era ceifados; `GRUB_THEME` restaurado para `archcraft/theme.txt` quando presente, senão comentado limpo; mkconfig só quando muda |
| 8 | **Secundárias** | Vigília do lock: segunda janela pós-congelamento (parede ≫ monotônico); craft-dump: temas GRUB listados + pacman.log 80 linhas + semântica ampliada; `--entry-text` fora de `--entry` vedado |

## Juízes novos na CI

- **Fase 45 (rig de mentira da home):** migração F28 provada em carne — gramática vestida, backup único, segunda passada no-op, zero tmp órfão (porta `juiz-f28` do posup);
- **`craft-audit labwc-actions`** (verbo novo): fase 40 valida o mestre; o posup valida o papel renovado; o smoke 57 sobe o labwc headless **com o rc.xml da casa** e o `Invalid action` do arranque é réu executivo;
- **Juiz de zeros `.unwrap()`:** 58 `.lock().unwrap()` runtime → `unwrap_or_else(|e| e.into_inner())`; juiz awk (`tests/lib/sem_unwrap.sh`) trava regressão;
- **`cargo clippy --workspace -- -D warnings`** como gate na fase 30;
- **shellcheck** segue cobrindo os scripts novos (padrões da casa).

## Validação local executada

- `bash -n` em todos os scripts alterados — limpo;
- XML (rc.xml/menu.xml) parseia (ElementTree);
- Fases 10/20/30/35/40/45/50/60 da porteira — 0 falhas;
- Migração `juiz-f28` exercitada em rig de mentira: fósseis convertidos, backup datado, idempotência confirmada (byte-idêntica), nenhum tmp órfão;
- Juiz `sem_unwrap.sh` — `UNWRAP=0 CLEAN`.

## Limitações honestas

- **CI (jobs puzzle/pacotes) não pôde rodar:** exige push (sem credencial neste sandbox) — os juízes de compilação (cargo test/clippy/build com gui) vestem no container da CI após o push;
- A camada GUI (dock/bar `ui.rs`) foi revisada linha a linha mas só compila no Canal (pkg-config gtk4) — o mesmo degrau de sempre (lei L6).
