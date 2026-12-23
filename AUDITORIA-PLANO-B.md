# Auditoria técnica — Plano B (archcraft-elite 1.0-171.0)

## Base e critérios

Leitura da árvore em `4dff73429f605982276bb4b020abd1003101c0c1`, com `pkgrel=171.0`. A bancada descrita usa `elite-system 1.0-170.6`; portanto, os comportamentos que entraram em 1.0-171.0 precisam ser separados dos defeitos ainda reproduzíveis no rig. O plano corrige causas comprovadas no código e não transforma evidência de runtime sem símbolo em diagnóstico inventado.

## PR 1 — Repositório, Actions, releases e contratos

| Arquivo:linha | Causa/estado encontrado | Diff mínimo |
|---|---|---|
| `.github/workflows/tests.yml:1–30` | É a suíte de pull requests e branches; deve permanecer. | Manter como `Test Suite`. |
| `.github/workflows/publish-packages.yml:28–60`; `.github/workflows/promover-testing.yml:12–15` | São os caminhos atuais do canal `testing` e da promoção explícita; devem permanecer. | Manter sem alterar gatilhos de publicação. |
| `.github/workflows/build.yml:1–20, 270–275` | Já constrói sob demanda e por tag `v*`; chama `verify-install.yml`, portanto esse workflow reutilizável também é necessário. | Manter `build.yml` e `verify-install.yml`; remover apenas o comentário que aponta a cadência mensal para o workflow removido. |
| `.github/workflows/iso-monthly.yml:1–15` | Mantém um segundo caminho agendado de build/publicação de ISO, fora do modelo solicitado de dispatch/tag. | Remover o workflow mensal. |
| `.github/workflows/maintenance.yml:1–34`; `.github/workflows/maintenance-cron.yml:1–27` | São execuções agendadas paralelas de suíte/build e vigilância; não são os quatro fluxos de entrega solicitados. | Remover os dois workflows agendados; preservar suas verificações nos gates de PR/build existentes quando já cobertas. |
| `.github/workflows/publish-artifact.yml:1–30` | Cria tag/release a partir de um artefato de outro run, uma segunda porta de publicação de ISO. | Remover; a ISO estável fica no caminho `build.yml` por tag. |
| `elite/packages.add:622–636`; `.ci/build.sh:255–267`; `tests/run-tests.sh:1–105` | O pacote próprio é consolidado em `elite-system`; as fases listadas pela suíte ainda são executadas. Não há evidência suficiente para apagar fases ou scripts apenas por idade. | Fazer limpeza por referências e conteúdo, removendo somente órfãos provados; não apagar contratos ativos. |
| `elite/airootfs/etc/skel/.config/elite/dock-pins:1–11` | A nota ativa já explica corretamente `firefox.desktop`; a frase antiga sobre `brave-origin` aparece no dump histórico `upload/dump-pos-boot-v159.txt:248`, não no pin ativo. | Preservar o dump histórico; não tratá-lo como contrato executável. |

**Versões:** a API de Releases mostra somente a stable `v2.11.3` e a prerelease corrente `testing`; não há prereleases antigas/travadas para arquivar. Preservar `testing` até a promoção explícita. Proposta para a próxima stable que contenha o lote: `v2.12.0`; manter a numeração do pacote independente (`1.0-171.0` agora, bump de `pkgrel` por PR que altere o sistema).

## PR 2 — Correções críticas de runtime

| Arquivo:linha | Causa/estado encontrado | Diff mínimo |
|---|---|---|
| `crates/craft-portal-chooser/src/main.rs:153–195, 227–230` | A linha escolhida vira título literal, mas `id_janela_portal` compara igualdade exata com o título do snapshot. O sufixo ` (<32 hex>)` do portal impede o match. | Remover somente o sufixo validado do rótulo para o match; manter a linha original enviada ao portal. Testar Hydra, Meet, foot, Qalculate! e hash inválido. |
| `crates/elite-daemon/src/audio.rs:1318–1360` | Após 15 s sem sinks, `resume()` publica estado vazio e delega a recuperação ao próximo evento; `thread_subscribe()` só faz censo quando lê evento, sem censo inicial após criar/recriar o listener. Há uma janela em que sinks já existentes podem não ser republicados. | Fazer uma rodada/censo único ao iniciar cada listener e depois do backoff de resume, preservando o modelo por eventos e evitando polling. Adicionar cobertura para default stale e sinks que aparecem após resume. |
| `crates/elite-daemon/src/audio.rs:184–220, 300–340, 1623–1673`; `elite/airootfs/etc/skel/.config/wireplumber/wireplumber.conf.d/51-elite-audio-routing.conf:1–70` | Já existe classificação de HDMI e fallback para saída analógica quando HDMI está sem som; o caso `iec958-stereo`/Card 55 `pro-audio` depende das propriedades reais do PipeWire/WirePlumber, não demonstradas por estes contratos. | Não adicionar exceções por número de card. Primeiro capturar os campos reais de `pactl -f json list cards/sinks`; ajustar a regra genérica apenas se a classificação contradisser esses dados. |
| `crates/craft-dump-rs/src/main.rs:205–260` | O código coleta `coredumpctl info`, mas a evidência do SIGABRT não fornece símbolos/frames que apontem para uma linha-fonte. A causa não está confirmada. | Não alterar o coletor por conjectura; obter core, binário e símbolos correspondentes, simbolizar e então abrir correção mínima em separado se houver defeito próprio. |
| `elite/airootfs/usr/lib/systemd/system-sleep/elite-resume-usb:231–274` | O único caminho local de rebind BT espera HCI ausente por 2 s e então faz unbind/bind de `btusb`; ele pode reiniciar o rádio, mas a origem da ausência de HCI/queda de endpoints no kernel não está provada pelo código. | Preservar o guard de HCI presente; correlacionar log do hook, kernel, BlueZ e firmware no rig antes de alterar rebind/restart. Não forçar restart do Bluetooth. |
| `crates/elite-daemon/src/main.rs:1534–1566`; `crates/elite-daemon/src/nucleo.rs:249–255`; `crates/craft-bar-rs/src/ui.rs:2389–2440`; `crates/elite-daemon/src/network.rs:356–370` | O worker dispara quatro censos em `0/1/3/6 s` e a barra pode pedir mais um `CensoRede`; cada chamada registra `rede revalidada pós-sono`. | Coalescer pedidos da mesma retomada e evitar censo/publicação repetidos; manter uma revalidação final caso o link ainda esteja negociando. |
| `crates/elite-daemon/src/game.rs:337–395, 617–658` | `ClientCount=0` não solta o inibidor quando o modo foi ligado manualmente (`MANUAL=true`); o estado manual e o estado dirigido pelo GameMode são intencionalmente distintos. | Não mudar a regra sem prova de estado incorreto no bus; testar as duas sequências (manual e automática) e confirmar no rig o fd/inibidor após jogo sair. |
| `elite/airootfs/etc/skel/.config/labwc/autostart:137–161`; `elite/packages.add:347–356` | O projeto inicia o `lxqt-policykit-agent` do pacote, mas não contém a implementação do agente nem do host portal. O aviso de registro e os SIGABRTs não têm causa local confirmada. | Manter o agente atual; recolher coredump/símbolos e testar autorização gráfica no rig antes de qualquer mudança. A troca por agente GTK está fora deste lote. |

## PR 3 — Dock, workspaces e prioridade de foco

| Arquivo:linha | Causa/estado encontrado | Diff mínimo |
|---|---|---|
| `crates/craft-dock-rs/src/ui.rs:987, 1034, 1187, 1548, 3467–3535`; `crates/elite-core/assets/theme.css:311–335` | Há atualização de indicadores em snapshots/workspace e as classes `.running`/`.outra-mesa` já têm estilo; a imagem de Firefox sem marcador não é explicada apenas pela ausência de CSS. | Contratar o match do Firefox no snapshot vivo e o estado da classe; corrigir apenas o elo que falhar, mantendo o indicador atual mais legível se o teste visual confirmar contraste insuficiente. |
| `crates/craft-dock-rs/src/ui.rs:710–739, 845–865, 1563–1595, 3207–3300`; `crates/craft-dock-rs/src/sock.rs:99–110`; `tests/phases/58-ipc-vivo.sh:95–109` | Scroll de mesa e estado real já existem, mas pins/ações consideram janelas de todas as mesas. Há também contratos que exigem deliberadamente esse comportamento. | Mostrar a mesa ativa de forma explícita e limitar janelas/indicadores dinâmicos à mesa atual; preservar pins como lançadores. Atualizar os contratos que hoje exigem cross-mesa. |
| `crates/elite-daemon/src/wayland.rs:1370–1402`; `crates/elite-daemon/src/nucleo.rs:264–273`; `elite/airootfs/etc/skel/.config/labwc/rc.xml:582–585` | O daemon derruba a gaveta em toda ativação, mas publica `FechaOverlays` somente quando detecta transição de foco (`focou`); uma ativação repetida sem transição deixa popovers vivos. | Publicar o fechamento em todo evento `activated`, mantendo o aprendizado de workspace condicionado à transição. Não alterar `NextWindow`/`PreviousWindow`. |

**Divergência de comportamento:** `docs/FORMA-FINAL.md:530–546` e os contratos da fase 58 determinam que pins e janelas abertas sejam tratados entre mesas e permitem ativar a janela de outra mesa. O pedido atual muda essa regra para isolamento na mesa ativa; o PR deve atualizar a documentação/contratos junto com o comportamento.

## PR 4 — Popovers, menus e textos

| Arquivo:linha | Causa/estado encontrado | Diff mínimo |
|---|---|---|
| `crates/craft-portal-chooser/src/ui.rs:1004–1025, 1515–1635`; `crates/craft-portal-chooser/src/main.rs:785–818` | O card Energia tem três timers (`Tela`, `Bloqueio`, `Suspender`), `Manter acordado` e rodapé com somente parte das ações. | Usar o card existente como a superfície única Sessão + Energia; remover o timer `Tela`, manter somente Bloqueio/Suspender e acrescentar as cinco ações imediatas solicitadas. |
| `crates/craft-bar-rs/src/ui.rs:1662–1675, 2218–2295` | O botão ⏻ ainda abre um menu de sessão separado das opções de energia. | Fazer o botão ⏻ abrir a superfície unificada; eliminar o menu duplicado sem alterar os verbos existentes. |
| `elite/airootfs/etc/skel/.config/labwc/menu.xml:153–183` | O menu de desktop expõe `Telas` junto de `Projeção` e `Auto-suspensão` junto de `Sessão`. | Remover as entradas redundantes; manter Projeção e Sessão como portas únicas. |
| `crates/craft-bar-rs/src/ui.rs:1400–1460`; `elite/airootfs/etc/skel/.config/labwc/rc.xml:461–464` | Áudio, Rede e Bluetooth já são delegados às ferramentas maduras. | Preservar `pwvucontrol`, `iwgtk` e `blueman-manager`; não criar overlay de áudio. |
| `elite/airootfs/usr/local/bin/elite-clean:402–468, 485–570, 728–759` | A limpeza cobre cache do pacman, Octopi/Yay, Firefox/Brave, miniaturas e shaders, mas a interface ainda usa termos internos e há duas seções de cache para navegadores. | Simplificar textos e consolidar a apresentação sem ampliar remoção de dados pessoais; adicionar somente caches regeneráveis comprovados, mantendo perfis intactos. |

## PR 5 — Navegador, jogos e RAM

| Arquivo:linha | Causa/estado encontrado | Diff mínimo |
|---|---|---|
| `elite/packages.add:66, 79, 533`; `.ci/build.sh:952–959`; `elite/airootfs/usr/local/bin/elite-mangohud:1–20`; `elite/airootfs/usr/local/bin/elite-optiscaler:5–24` | MangoHud e GOverlay já entram como pacotes; há três presets próprios fora dos arquivos de pacote e um wrapper OptiScaler opcional que não baixa binário de terceiro. | Não duplicar pacotes nem sobrescrever configurações do dono; manter OptiScaler opcional e validar o pacote/preset existente. |
| `docs/FORMA-FINAL.md:52–53, 796–803`; `elite/packages.add:527–533`; `elite/airootfs/etc/skel/.config/elite/dock-pins:6–11`; `elite/airootfs/etc/skel/.config/mimeapps.list:2–11` | A decisão vigente é Firefox de repositório oficial, com pin e MIME defaults coerentes. Os quatro SIGSEGV são evidência para investigar, mas não provam que Brave seja mais estável. | Não trocar navegador sem frames/símbolos e reprodução; manter defaults enquanto a perícia não invalidar a decisão vigente. |
| `docs/FORMA-FINAL.md:24–35, 116–120` | A arquitetura fixa bar e dock como superfícies separadas, com meta `<25 MB PSS` por processo. A medição informada (~100 MiB) excede a meta, mas falta aferição comparável e perfil de mapas compartilhados. | Não unificar processos nesta rodada. Medir PSS por `smaps_rollup`, CPU idle, startup e custo de overlays no rig; otimizar primeiro duplicação comprovada de recursos. |

## Ordem e validação

1. PR 1 (base `main`) remove workflows duplicados, mantém `tests.yml`, `publish-packages.yml`, `promover-testing.yml`, `build.yml` e o reusable `verify-install.yml`, e inclui este plano.
2. PR 2 depende do PR 1; corrige match ScreenCast, republicação/recenso de áudio e coalescência de rede; incrementa `pkgrel` para `172.0`.
3. PR 3 depende do PR 2; isola dock por mesa e corrige cross-dismiss; atualiza contratos e incrementa `pkgrel` para `173.0`.
4. PR 4 depende do PR 3; unifica Energia/Sessão e simplifica menu/limpeza; incrementa `pkgrel` para `174.0`.
5. PR 5 registra as decisões verificadas do navegador/jogos/memória; sem mudança de pacote ou `pkgrel` se a avaliação não encontrar defeito adicional.

**Nuvem:** suíte `tests/run-tests.sh`, `cargo test --workspace --no-default-features`, checagem GUI/build em Arch CI, `bash -n`/ShellCheck, validação XML e dos contratos de menu/workspace, e verificação de workflows. **Bancada obrigatória:** Meet/ScreenCast real sem Alt+Tab manual; retomadas S3 com Fifine/HDMI/BT e perfil Card 55; logs/coredump do craft-dump e PolicyKit; troca de workspaces/Alt+Tab e foco da dock; DP-2 a 144 Hz, sinal após OFF_MIN, teste de ISO/instalação real e medidas PSS/CPU. Nenhuma validação em nuvem substitui essas provas de hardware.
