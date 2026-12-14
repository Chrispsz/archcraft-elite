# CONSTITUIÇÃO OPERACIONAL PERMANENTE — archcraft-elite

> **ESTE ARQUIVO É A LEI SUPREMA DO PROJETO.** Toda sessão futura — mesmo
> após reset de sandbox, clone novo ou máquina nova — DEVE ler este arquivo
> ANTES de qualquer operação e cumpri-lo automaticamente. Nenhum documento
> da casa (incluindo `docs/gestao/PROTOCOL.md`) revoga, rebaixa ou dispensa
> estas leis; em conflito percebido, **este arquivo prevalece** e a
> divergência deve ser registrada e harmonizada no mesmo commit.
>
> **§0 · A LEITURA OBRIGATÓRIA DAS SKILLS (E151):** antes de editar
> QUALQUER código, skin, menu ou pacote deste repo, ler TODOS os arquivos
> `docs/skills/*.md` (a fundação visual e as skills permanentes —
> hierarquia, paleta, CSS GTK4, janelas Wayland, filosofia extrema,
> UI/UX GTK4+Wayland) e aplicar as regras inegociáveis que eles fixam:
> zero `--` dentro de comentário XML em `menu.xml`/`rc.xml`; itens do
> `menu.xml` em texto puro SEM atributo de ícone; botões de janela
> SEMPRE à direita (rc.xml + `gtk-decoration-layout`); zero
> `Co-Authored-By` em commit; zero tag de trabalho (L4). Em conflito
> entre guia e código, a folha mestra viva
> (`crates/elite-core/assets/theme.css`) é a fonte de verdade da pele;
> em conflito entre guia e constituição, a constituição vence.
>
> **§0.1 · A FORMA FINAL (lei de veto):** antes de editar código ou pacote,
> leia `docs/FORMA-FINAL.md`. Qualquer código novo no núcleo precisa justificar
> por que não é pacote maduro; qualquer pacote novo precisa obedecer à matriz
> de domínios. Divergir exige justificativa com prova.
>
> **Regra de segredos (válida para todas as seções abaixo):** NUNCA escrever
> o valor bruto de nenhum token/credencial dentro deste arquivo ou de
> QUALQUER arquivo rastreado pelo Git — o GitHub Secret Scanning revoga
> tokens expostos em commits e quebra a automação da casa. Os tokens vivem
> SOMENTE nos caminhos persistidos fora do Git, documentados aqui por
> caminho (§1).

---

## §1 · Bootstrap Limpo & Autenticação Persistente

### 1.1 Escada de token sem pedir ao usuário

Sempre buscar a credencial do GitHub nesta ordem ANTES de qualquer
operação remota (fetch, push, API, clone):

1. `/home/z/my-project/.elite-gh-token` — A FONTE PERSISTENTE (1ª via,
   ordem do dono 2026-11-21): o sandbox recicla `/home/z/` mas
   `/home/z/my-project/` sobrevive — este arquivo é a cópia que
   renasce. Se `~/.elite-gh-token` ou `~/.git-credentials` estiverem
   AUSENTES (reciclo detectado), o agente os (re)cria AQUI
   automaticamente antes de qualquer operação: `cp` para
   `~/.elite-gh-token` (`chmod 600`) e grava
   `https://USUARIO:TOKEN@github.com` em `~/.git-credentials`
   (`chmod 600`, com `git config --global credential.helper store`),
   sem nunca imprimir o valor;
2. `~/.elite-gh-token` (arquivo com `chmod 600` — cópia sobrevivente fora
   do repo);
3. `~/.git-credentials` (formato `https://USUARIO:TOKEN@github.com`,
   `chmod 600`, alimentado por `git config --global credential.helper
   store`);
4. Variáveis de ambiente (`GH_TOKEN` / `GITHUB_TOKEN`) ou `gh auth token`.

Se NENHUMA via funcionar: relatório honesto de bloqueio ao dono — nunca
inventar resultado, nunca pedir credencial em texto exposto (L6/L3 da casa
continuam valendo: toda chamada de API autenticada, honestidade absoluta).

### 1.2 Repositório íntegro

- **Corrupção de `.git`** (fetch morrendo em `Failed to checksum
  …/tmp_pack_*`, index-pack abortado) ou **`mv` cross-filesystem
  interrompido** (árvore parcial + `index.lock` órfão): remover o
  diretório quebrado e executar `git clone` LIMPO **diretamente no destino
  final** usando o token persistido — nunca `mv` de repo git entre
  filesystems em tarefa cron (lição provada em 2026-11-20: a árvore parcial
  diverge 138 arquivos do índice e o `reset --hard` cego a agrava).
- **Nunca rodar `git reset --hard` cego:** inspecionar `git status` e
  `git diff` ANTES. Herdeiro encontrado na árvore é julgado, provado e
  commitado (ou descartado com voz) — nunca apagado sem perícia
  (jurisprudência da auditoria 2026-11-20).
- Remote do repo permanece limpo (`https://github.com/Chrispsz/archcraft-elite.git`,
  sem token embutido na URL) — a credencial vem da escada 1.1.

---

## §2 · Execução Incremental Anti-Timeout (Zero Perda de Progresso)

- **Proibido acumular trabalho grande sem push:** o ambiente de execução
  tem limite de tempo e pode resetar em raciocínio silencioso longo ou com
  muitos arquivos acumulados. Trabalho sem push é trabalho que pode
  desaparecer.
- **Ciclo atômico obrigatório:** qualquer demanda com mais de 2
  blocos/arquivos é dividida em etapas pequenas e independentes. Ao
  concluir **cada etapa**:
  1. validação rápida da etapa (`bash -n` / `shellcheck` / `py_compile` /
     teste unitário da peça);
  2. `git add` → `git commit` → `git push origin main` imediatamente (a
     regra do dono 2026-11-21: commit + push ao final de CADA etapa —
     sempre com a suíte porteira GO quando a lei L2 da casa
     exigir);
  3. só então avançar para a etapa seguinte.
- **Validação prática em vez de especulação:** não gastar minutos em
  raciocínio abstrato tentando prever erros de sintaxe ou regex — escrever
  o código, executar os testes no terminal e corrigir pelo output REAL.
  Adivinhação não é prova; terminal é prova.

---

## §3 · Regra de Ouro de Entrega: Nenhuma Tarefa Termina Localmente

- **Commit local ≠ Entrega:** uma tarefa ou correção NUNCA é considerada
  concluída enquanto estiver apenas no workspace local. O produto da casa
  é o que o rig do dono recebe pelo canal.
- **Pipeline obrigatório de release** — sempre que houver alteração de
  código/configuração que afete o sistema instalado:
  1. incrementar o `pkgrel` do `elite-system` (lei E41: bump no MESMO
     commit do conteúdo, âncora viva refrescada);
  2. rodar o portão completo de qualidade: `shellcheck 0.11.0` com **0
     avisos** nos scripts da casa + validação de sintaxe (`bash -n`,
     parser do XML quando houver) + suíte completa de testes com **0
     falhas** (veredicto GO);
  3. `git push` para `main` (nunca tag — L4: tag é exclusiva do ciclo
     mensal);
  4. consultar a API do GitHub Actions ATÉ confirmar que os workflows de
     build/publicação concluíram com **`success`** (verdes) e que o novo
     `.pkg.tar.zst` está publicado no índice do canal `elite-local`
     pronto para a entrega. 1.0-107.1 — os canais são DOIS: o push
     publica a build de VALIDAÇÃO na prerelease `testing`
     (`publish-packages.yml`); o rig recebe pela PROMOÇÃO explícita
     (`promover-testing.yml`, gatilho humano) DEPOIS da prova no
     hardware real — a promoção é parte da entrega quando a dose exige
     o rig. CI vermelha = entrega inacabada: a cura é imediata (ou
     nomeada com run id para a irmã das 16:00 assumir — réu escondido é
     proibido).
- Mudança de papel/documentação (diários, constituições, comentários) não
  bumpa `pkgrel` — jurisprudência E114/E41: bump só com conteúdo de
  sistema mudando.

---

## §4 · Zero Comandos Manuais & Migração Autônoma (`post_upgrade`)

- **O usuário final nunca roda comandos manuais de pós-instalação:** toda
  correção em `/etc`, regras Polkit, systemd units (enable/start/wants),
  parâmetros de kernel/sysctl, remoção/adoção de Flatpaks ou sincronização
  de dotfiles (`~/.config` via `craft-rice` + `labwc --reconfigure`) DEVE
  ser executada automaticamente durante o `pacman -Syu`, através do
  `post_upgrade()` no `elite-system.install` / hooks de pós-transação —
  sem depender do `firstboot-done` (que só roda na instalação inicial). O
  rig já instalado tem de RECEBER a cura pela atualização, não consultá-la
  num manual.
- **Idempotência obrigatória:** toda rotina do `post_upgrade()` deve poder
  rodar MÚLTIPLAS vezes com segurança — sem duplicar linhas, sem quebrar
  configuração do usuário, sem reboot forçado desnecessário (avisar com
  voz clara APENAS quando kernel/drivers mudarem e o boot novo for
  preciso).
- A suíte contrata isso: peça nova de migração entra com teste de
  idempotência (rodar 2× = mesmo estado final).

---

## §5 · Princípios de Arquitetura do `archcraft-elite`

- **Boot instantâneo e zero auto-update no boot:** NUNCA habilitar
  `pacman -Sy`/`-Syu` automático no boot ou silencioso em background
  (gargalo de I/O, `db.lck` travado, partial upgrades, dessincronização de
  módulos do kernel). Atualização é 100% sob demanda via `elite-update` /
  `craft-update`, com o dono no comando.
- **Zero polling desnecessário:** preferir eventos, sockets, sinais
  (`SIGRTMIN+N`), `flock` de instância única e built-ins do shell em vez
  de loops com `pgrep`/`ps` a cada segundo; leitura direta de `/proc` e
  `/sys` quando o dado já mora lá. Idle CPU da sessão é dívida moral.
- **Higiene visual e de sistema:** ícones Papirus consistentes em GTK e Qt
  (`qt6ct`), menus sem nomes crus de interface de hardware (`enp7s0`/
  `wlan0` — rótulos humanos), ausência de apps redundantes e autorização
  Polkit limpa para o grupo `wheel` (pt-br em toda a face do produto, L10
  da casa).

---

## §6 · Formato do Relatório Final

Ao encerrar QUALQUER entrega, apresentar objetivamente:

1. **Hashes dos commits** enviados ao GitHub (`origin/main`);
2. **Versão/release publicada** (`pkgrel` — ou a justificativa E41 de não
   bump);
3. **Status confirmado dos workflows** do GitHub Actions (run id +
   conclusão);
4. **Checklist curto de validação prática** para o usuário confirmar após
   `sudo pacman -Syu` (o que ele deve VER/FAZER no rig — nunca passo
   manual de pós-instalação; o checklist confirma, não conserta).

### §6.1 · A LEI DO COMMIT PURO (1.0-93 — proibição absoluta)

**NENHUM commit do repo carrega linha `Co-Authored-By:`** — o autor do
commit é o mantenedor da casa, ponto final: trailer de co-autoria
enterrado em mensagem de commit é ruído de ferramenta que NÃO faz parte
da autoria real e polui o `git log` que a auditoria E33 lê (a
comparação mensagem×diff fica mais difícil com metadados de agente no
meio). A suíte porteira CONTRATA esta lei (`tests/phases/20-estatica.sh`:
o grep nos N commits recentes; commit com o trailer = porteira VERMELHA
antes do push). A cura de um commit contaminado: `git commit --amend`
retirando a linha (antes do push; depois disso, o commit fica — nunca
force push, a lei L4).

**O molde da mensagem viaja no repo (F16.2):** o `.gitmessage` da raiz é
o modelo de sempre — ative com `git config commit.template .gitmessage`
e TODO `git commit` nasce com a estrutura da casa (a lei §6.1 na cara de
quem escreve, os trailers proibidos nomeados no próprio molde; o
`--amend` continua sendo a cura de um commit que atravessar a porteira
com metadado de agente).

---

---

## §7 · Filosofia 2.0 — A Reconstrução Nativa (diretriz do dono)

A fase 2.0 do projeto é uma RECONSTRUÇÃO, não uma tradução. As leis
desta seção operam dentro de §1–§6; em conflito, a harmonização é
registrada no mesmo commit.

- **Reprojetar, nunca clonar o legado:** o código antigo é estudado para
  compreender o domínio (kernel, sysctl, udev, GPU sysfs, wake-guard) e
  NUNCA portado linha a linha. A camada de interface, IPC e orquestração
  é reescrita do zero em Rust.
- **Sem fallback para o passado:** `waybar`, scripts Python de UI
  (`craft-audio`, `craft-bars`), wrappers de `fuzzel` fingindo ser painel
  de controle e `pkill` de sincronização morrem da árvore, do `PKGBUILD`
  e da suíte quando os módulos nativos assumem. O enterro tem SUBSTITUTO
  vivo antes da pá — nada é apagado sem destino (a faxina é segura ou
  não sai).
- **100% Rust na camada própria:** os binários da casa compilam com
  `LTO=fat + strip + opt-level=3`, orientados a eventos reais (epoll,
  procfs, sysfs, D-Bus `zbus`, protocolos Wayland nativos) — zero polling
  pesado, zero colcha de retalhos.
- **Workspace unificado (`crates/`):** `elite-core` é a fundação — os
  contratos tipados do estado, o protocolo do bus.sock
  (`/run/user/$UID/elite/bus.sock`) e a persistência atômica
  (`~/.config/elite/`); `elite-daemon` é o orquestrador único da sessão;
  `craft-bar-rs` e `craft-dock-rs` são as superfícies GTK4+
  layer-shell; `craft-dump-rs` é a telemetria v2.
- **Design System ELITE:** UMA folha mestra (`crates/elite-core/assets/
  theme.css`) define a identidade (paleta, raios, estados, tipografia) e
  viaja EMBUTIDA nos binários; `swaync` e `nwg-drawer` recebem a mesma
  paleta pelos skins do pacote. Nenhum componente pode parecer um bloco
  desconexo.
- **Não reinventar o que o mundo já fez bem:** Rede = `iwgtk` +
  `nm-connection-editor`; Bluetooth = `blueman`; Áudio (mixer) =
  `pwvucontrol`; Notificações = `swaync`; Loja de pacotes (repo + AUR +
  Flatpak + AppImage) = `cachyos-packageinstaller` (a unificação da v156
  aposentou o `octopi`, o `Bazaar` e o `Gear Lever`); Ventoinhas =
  `coolercontrol`. Nossa UI dá o
  estado em tempo real, a ação de 1 clique e a porta para a tela certa.
- **Enraizamento no compositor e no kernel:** `wlr-layer-shell`,
  `zwlr-foreign-toplevel-management-v1`, D-Bus (`logind`, NetworkManager,
  BlueZ, PipeWire, MPRIS) e `sysfs`/`procfs` — sem intermediários frágeis.
- **Tuning de baixo nível é SAGRADO e PRESERVADO:** `/etc/default/grub`,
  `sysctl.d`, `modprobe.d`, `udev/rules.d` e GPU `sysfs` da casa não são
  substituídos por templates genéricos — só se SOMA (`mitigations=off`,
  `nowatchdog`) quando a diretriz pede, sempre idempotente e com voz no
  papel.
- **Suíte real em 3 níveis:** (1) `cargo test --workspace` — os contratos
  reais do núcleo (IPC, persistência, parsers); (2) `tests/session_smoke`
  — a sessão viva (zero legado, família nativa conectada, serviços
  críticos, sink analógico, boot params); (3) `iso/test-iso-qemu` — a ISO
  bootada no QEMU com extração do dump. A suíte antiga de mocks morre
  quando os níveis reais cobrem os contratos essenciais — o gate (L2)
  NUNCA fica sem porteira.

---

## §8 · F26 — a auditoria forense do dump-145: o fechamento arquitetural (1.0-146)

> **F26 (1.0-146 · O DUMP-145 PERICIADO DE PONTA A PONTA — a regra de
> ouro: NENHUM "VÁLIDO" de sintaxe mente sozinho; o juízo é CRUZADO)**.
> As leis que esta frente deixa para a casa:
>
> 1. **ShowMenu × menu-id**: TODO `<action name="ShowMenu" menu="X">`
>    (do rc.xml OU do menu.xml) exige `<menu id="X">` DEFINIDO no
>    menu.xml — e a definição mora ANTES da referência (o parser do
>    labwc resolve `<menu id/>` na ordem do documento). O juiz é o
>    `craft-audit menu-xcheck` (`menus_cruzam` no núcleo): a porteira
>    contrata na fase 4 e o craft-dump fala no veredito de XML.
> 2. **O sinal casa o COMM**: wrappers mandam `pkill -x` (o nome do
>    executável no /proc) — âncora de path NUNCA (o supervisor spawna
>    pelo nome; o argv[0] não é contrato — a lição do W-S-d morto).
> 3. **A fronteira do pacman-mãe**: os hooks pós-transação vivem DENTRO
>    do processo pacman (o lock pisca livre ANTES do último hook); o
>    worker de debloat espera o `db.lck` E o pacman-mãe MORRER — o PID
>    nomeado pelo hook (caminhada de ancestrais pelo /proc), o comm
>    conferido (o PID reciclado não engana).
> 4. **O dconf espelha o ini**: TODO escritor de `gtk-theme` fala
>    `Adwaita-dark` (tune 8c/8d, heal, post-upgrade §F3, autostart
>    §10) — um tema só em TODAS as camadas (a libadwaita lê o dconf,
>    o GTK3 lê o ini, o portal lê os dois). Arquivo que lança BINÁRIO
>    da casa é entrega da casa (o predicado `_ca_casa` do heal — o
>    fóssil v2 sem cabeçalho ganha juízo e reconstrução).
> 5. **O online segue o link VIVO**: `RequiredForOnline=routable` nos
>    DOIS mestres + `systemd-networkd-wait-online --any` (o drop-in
>    `10-elite-any.conf`) — o network-online dispara com QUALQUER link
>    roteável; o modo wifi/cabo nunca mais decide sozinho se o sistema
>    "está online".
> 6. **O papel forense é da casa**: `craft-dump --forense` (v3) — repo
>    detectado em três camadas (`ELITE_REPO`, `git rev-parse` do cwd,
>    caminhos padrão), arquivo INTEIRO (zero truncamento; binário
>    nomeado e pulado) e a seção de Filesystem & Snapshots. A limpeza
>    de sistema é de ARQUIVOS e caches; a higiene de PACOTES mora SÓ no
>    `elite-dose` (higiene_e132 + ADOCAO).
>
> 7. **O juiz de CASA sobe de verdade**: o prebuild da porteira veste
>    `--manifest-path crates/Cargo.toml` (o build de era corria cargo da
>    raiz, sem manifest, e morria calado — a CI pulava os contratos de
>    juiz há eras); mordaça de fóssil só nomeia MORTOS (o craft-logout é
>    o encerrar ordeiro vivo — o fóssil era o menu craft-power).
>
> A dose fecha com pkgrel 145→146 NO MESMO commit (lei E41) e o gate de
> CI veste as provas COM o juiz ressuscitado (puzzle + pacotes).

## §8 · F27 — o dossiê v2: os gestos completos e o escuro universal (1.0-147)

> **F27 (1.0-147 · O DOSSIÊ V2 — a regra de ouro: um SIGABRT sem
> backtrace não fecha sem DESARMAMENTO ESTRUTURAL da classe de pânico;
> e o escuro é do TOOLKIT NATIVO, nunca de CSS custom)**. As leis que
> esta frente deixa para a casa:
>
> 1. **O arraste é IDENTIDADE, nunca índice**: TODO estado de gesto na
>    GTK carrega o WIDGET (identidade) — endereço de coleção é DERIVADO
>    por `position()` no instante do juízo (o índice guardado é volátil
>    por definição: remontagem/SIGUSR2/vigia trocam a Vec sob a mão; o
>    `Vec::remove` fora dos limites com `panic="abort"` veste o
>    SIGABRT do core). E o pânico de produção DEIXA EVIDÊNCIA:
>    `std::panic::set_hook` escreve a localização no log da casa ANTES
>    do abort — o core nunca mais morre calado (o hook não impede o
>    abort: o documenta).
> 2. **A gramática do ponteiro é COMPLETA e ENSINADA**: meio = nova
>    janela (o verbo do menu sem abrir o menu), scroll = alternar as
>    janelas do app (o anel do clique ao contrário, silêncio com <2),
>    direito = menu; e TODO botão da casa carrega tooltip que descreve
>    TODOS os gestos — nenhuma ação de ponteiro é surpresa (a lição do
>    Wi-Fi que desligava sem aviso).
> 3. **O foco do player é ESCADA DE DUAS PASSADAS**: o título da faixa
>    (`xesam:title`) casa a janela ISOLADA PRIMEIRO (o toplevel do
>    YouTube Music carrega a faixa no título); a identidade genérica do
>    app (DesktopEntry/base/comm) só decide se NENHUMA janela vestiu o
>    título — o MRU entrega a janela errada quando o critério é só o
>    nome do app. Título curto demais (≤3) não prova nada.
> 4. **O overlay desce com o EVENTO, não com a transição**: a gaveta
>    fecha em TODO `activated` de toplevel (a bandeira pode persistir
>    no protocolo enquanto o layer-shell segura o teclado — julgar só a
>    transição `focou` deixa o Alt+Tab com o overlay na frente).
> 5. **A ação é a GRAMÁTICA DOCUMENTADA**: `<action name="X">` do labwc
>    veste só nomes do labwc-config(5)/labwc-actions(5) — centralizar é
>    `<action name="MoveTo" x="center" y="center" />` (nem "Center" nem
>    "MoveToCenter" — o journal da 1.0-147 provou o segundo fóssil com
>    'Invalid action' ×8; o juiz `craft-audit labwc-actions` certifica o
>    léxico na CI e no posup); migração atômica (temp + fsync + rename)
>    com backup datado renova até o rc.xml PERSONALIZADO (o marcador do
>    rice cobre o fóssil; a migração cobre o resto).
> 6. **O escuro é NATIVO e de ponta a ponta**: Adwaita-dark +
>    prefer-dark é o par de TODAS as camadas (dconf, settings.ini
>    usuário E ROOT, flatpak override, portal) — SEM forçar tema CSS
>    custom (a geometria do toolkit segue intacta); o root ganha os
>    confs da casa com marcador e gramáttica de renew (o gparted GTK3
>    lê o ini na ponte X11; o btrfs-assistant Qt6 lê o qt6ct pela
>    `QT_QPA_PLATFORMTHEME` veste de LEI no braço root); TODO escritor
>    de gtk-theme fala o MESMO tema (a divergência F3 × F22-c morre);
>    bloco de login entra APPEND-ONLY (heredoc QUOTED — aspas GVariant
>    viajam literais, nunca expandidas pelo shell).
>
> A dose fecha com pkgrel 146→147 NO MESMO commit (lei E41) e a bancada
> prova a idempotência de TODAS as migrações (a segunda rodada é
> silêncio; o personalizado intocado).

## §8 · F25 — o player MPRIS reescrito do zero: a mesa dos players, o estado canônico e a arbitragem determinística (1.0-145)

> **F25 (1.0-145 · A REESCRITA INTEGRAL DO PLAYER — a bancada real após a
> 1.0-143 e a 1.0-144 refutou o "já foi reescrito" da F24)**: o player
> MPRIS continuou falhando no rig — metadados CONGELADOS ao fechar abas
> de navegador, perda de informação ao pausar ou trocar de faixa,
> dessincronização entre múltiplos players e estados fantasmas na top
> bar. O `crates/elite-daemon/src/mpris.rs` de era (3.222 linhas:
> `PropsRaw`, `funde_track`, o cache fundido por campo, a carência de
> 5s, a "graça" de 900ms, o card congelado do mensageiro, o Stopped
> transitório e o ticker de posição) foi APAGADO e reescrito do zero
> cruzando os dumps forenses da sessão (o `player.log` do brave com
> títulos de emoji, o 'sem mídia' do bus nos forensic-total-143) com a
> especificação `org.mpris.MediaPlayer2` e a crate `zbus` 4 em uso.
> **O MOTOR D-BUS REATIVO LIMPO**: `ListNames` + `GetNameOwner` +
> `Properties.GetAll` no descobrimento (PlaybackStatus, Metadata,
> CanGoNext, CanGoPrevious, CanPlay, CanPause); `NameOwnerChanged`
> registra o player que nasce e APAGA da memória o que morreu (zero
> referência morta); `PropertiesChanged` PARCIAL veste SÓ o que veio (o
> PlaybackStatus sozinho NUNCA apaga o Metadata — Spotify e navegador
> pausam sem reenviar a ficha); a chave Metadata PRESENTE substitui a
> ficha INTEIRA (o vídeo sem `xesam:artist` não herda o artista da
> música anterior); Metadata vazio ou sem `xesam:title` não vazio ZERA
> a ficha na hora (a aba fechada do Firefox/Brave nunca mais congela o
> título na barra). **A ARBITRAGEM DETERMINÍSTICA** (pura e testada na
> `Mesa`): (1) o player TOCANDO com título válido que anunciou a
> reprodução mais recentemente, (2) senão o PAUSADO com título válido
> mais recentemente atualizado, (3) senão o quadro inativo; o Parado
> nunca veste. **OS VERBOS ASSÍNCRONOS**: PlayPause/Next/Previous saem
> por thread própria direto ao bus_name do player ELEITO (o despacho do
> bus.sock nunca espera o player; o erro do player que fechou é
> silêncio honesto), com o refresco coalescido GetAll pós-comando (o
> Brave que não avisa o ▶/⏸). **O CONTRATO IPC**: `MediaState` carrega
> SÓ o que a pílula consome (`active`, `player_name`, `status` estrito
> `MediaStatus`, `title`/`artist` como strings normalizadas,
> `can_next`/`can_previous`/`can_play_pause`) — `position_us`/
> `length_us` e o ticker morreram; o snapshot de boas-vindas do
> `nucleo.rs` manda SEMPRE o quadro (ativo ou vazio) — a barra que
> reconecta hidrata a pílula na hora. **A PÍLULA DA TOP BAR**: desce
> limpa (o contêiner inteiro — nenhum espaçamento) quando inativa, sem
> título ou Stopped; "Título — Artista" ou só "Título"; o rótulo é
> MARKUP ESCAPADO (`glib::markup_escape_text` — o `&`/`<`/`>` nunca
> derruba o Pango) e truncado em CARACTERES (`chars().take` — emoji e
> acento nunca partem); o pausado veste o ▶ e a meia-luz `.pausado`;
> esquerdo = Play/Pause, scroll = Next/Previous, direito = o foco.
> **O QUE SOBREVIVE de era**: o fantasma do `playerctld` nunca é player
> (por nome), a camada 1 da privacidade (navegador + mensageiro nunca
> veste a pílula) e a escada de foco do clique direito (Raise + PID +
> comm do /proc). **OS CONTRATOS DA PORTEIRA**: os 55 contratos de era
> sobre o mpris antigo viraram lápide no `20-estatica.sh` e o bloco F25
> (≈75 contratos vivos) contrata o motor novo; o teste
> `vivo_o_player_mock_do_bus` (dois players D-Bus de verdade num
> `dbus-daemon` de prova) cobre censo, pausa parcial ≤300ms, troca sem
> artista, aba fechada <200ms, a arbitragem entre dois vivos, a morte
> do dono e o verbo ao eleito; a série `SERIE` isola a mesa global dos
> testes. **A PROVA**: `cargo test --workspace --no-default-features`
> 0 falhas/0 avisos · porteira GO · pkgrel 144→145 (lei E41).

## §8 · F24 — a estabilização arquitetural: o dump-143 de ponta a ponta, o cinto armado, o rádio de verdade e a casca separada (1.0-144)

> **F24 (1.0-144 · A MISSÃO DO DONO — dump-143 forense de ponta a
> ponta)**: a FASE 0 periciou os QUATRO dumps da 1.0-143 (pos-update,
> full-boot e os dois forensic-total, 34.548 linhas) e auditou a árvore
> por código morto — a dose veste as oito frentes da missão em UM commit
> de escopo. **F0 O DEAD CODE SAI**: `MediaState.volume`/`art_url` (a
> F23 half-shipped: nenhum consumidor na árvore — só fixtures), o
> `GameModeState.game` (o último fóssil do detector automático morto na
> 1.0-107) e o `gpu_performance` (cópia de `active`) saem do contrato
> (serde tolerante nas duas direções — o papel de era segue cruzando o
> fio); `PropsRaw::do_json` já era `#[cfg(test)]`; o
> `alterna_rede`/`iface_de_sys`/`pede_snapshot`/`alvo_do_direito` da
> barra morrem com o gesto de era que os vestia. **F1 O MPRIS DO F23
> É A REESCRITA PEDIDA** (a perícia provou: 1.0-143 já vestiu o
> NameOwnerChanged + PropertiesChanged por zbus, zero playerctl, zero
> polling — a F24 remove os campos mortos e re-prova a LEI do parser:
> sinal parcial funde com o cache, campo não pedido é silêncio no `_`,
> streams/mpv/Spotify/navegador vivos). **F2/F3 A DOCK OUVE A MISSÃO**:
> o clique em app aberto SÓ em outra mesa agora **ATIVA a janela e o
> labwc troca o viewport** (a política F11 de 'nunca activate
> cross-mesa' reverte pela diretriz literal) e a **bolinha meia-luz**
> (`.outra-mesa`, mauve a 45% na folha mestra) acende para o app vivo
> em outra mesa; a **varredura dupla** dos pins (re-escaneio integral
> XDG na MESMA montagem) mata o fantasma eterno do dump-143 (5 ids no
> papel, 4 remontados — a contagem de faltas de E139 renascia com o
> processo). **F4 O RÁDIO DE VERDADE**: `NetworkState.wifi` (a FOTO do
> rádio: `net.connman.iwd.Device.Powered` + Station + SSID) viaja NO
> QUADRO INTEIRO mesmo com o cabo vencendo — o ícone do MEIO
> SELECIONADO lê da foto (a cura do 'Wi-Fi desligado' mentiroso do
> dump-143 com wlan0 CONECTADO em paralelo ao cabo); o novo verbo
> **`BusReq::WifiRadio`** veste `Powered` no D-Bus do iwd pelo
> `network::set_radio` (o LED apaga de verdade — rfkill interno, o
> censo publica a foto nova no mesmo gesto) e o DIREITO da barra pede
> por ele (`alvo_radio`: o Powered REAL decide — o fork iwctl de era
> morre; o SCROLL continua EXIBIÇÃO pura). **F5 A CASCA SEPARADA DOS
> APPS NATIVOS**: as injeções globais saem dos `gtk.css` (`.titlebutton`
> e o trio GTK4 `windowcontrols` — os apps de terceiro vestem o escuro
> DELES via `Adwaita-dark`/`prefer-dark`; o véu de seleção F18 fica),
> o `themerc-override` veste titlebar AMOLED `#0a0a0f` com botões
> neutros mínimos (hover mauve), o `drawer.css` suaviza os squircles
> (placa `rgba(255,255,255,0.04)` + borda 0.06, mauve só no
> hover/seleção, padding para o ícone a ~60%). **F6 O JOGO É
> INTERRUPTOR MANUAL** (a F23 já vestiu: pp 1/VRR/renice EXCLUSIVOS do
> modo, o Off restaura o perfil base — a F24 remove os campos mortos
> do contrato e re-prova). **F7 O GEARLEVER FLATPAK**: o crash
> persistia porque o export user-level do Flatpak GANHA a corrida do
> desktop-id E o `GSK_RENDERER` do host NÃO cruza o sandbox — a cura
> veste `flatpak override --user --env=GSK_RENDERER=gl` (post-upgrade
> §7b + elite-dose, idempotente; o .desktop override segue para o
> binário de repo). **F8 O CINTO E O EMPACOTAMENTO**:
> `StartLimitIntervalSec/Burst` mudam para a `[Unit]` nas três units
> (o belt do crash-loop estava DESARMADO — 'Unknown key' ×3 por
> daemon-reload no dump; `systemd-analyze verify` agora calado), o
> **dock.css ganha BELT master no pacote** (a entrega absent-only do
> `sync_skel` — o 'CSS ausente' de 34 arranques morre), o debloat
> worker ganha **voz + retry no lock** (rc + stderr no
> `/var/log/elite-post-transaction.log`, 5 tentativas contra o
> db.lck, `reset-failed` da unit colidente) e o rtkit ganha o
> try-restart de reconciliação no scriptlet. **A PORTEIRA VESTIU**: GO
> 2265/0/16 (os contratos de era migrados para a dose nova — a lei que
> evoluiu de sempre); `cargo test` puro 28+145+26+59+41 ✓ (a GUI segue
> vestindo pelo Canal — o sandbox sem GTK é a lei do degrau). O pkgrel
> 143→144 NO MESMO COMMIT (lei E41).

---

## §8 · E201 — a Política A ratificada, o CI otimizado e os débitos do rig (1.0-119)

> **E201 (1.0-119 · O GATE PRÉ-ISO — o commit ÚNICO)**: a dose que fecha
> a pendência de publicação e veste a automação. **F0** a higiene de
> histórico local (o scaffold do sandbox colhido antes de qualquer
> edição; o push final com credencial SÓ EM MEMÓRIA, jamais no
> `.git/config`). **F1 A POLÍTICA A RATIFICADA**: o `iwgtk` é o **ÚNICO
> build externo pinado** da casa — tag upstream `v0.9` + `sha256sums`
> dos bytes exatos no `.ci/build.sh` (guarda alta: tarball divergente
> MATA a build com o réu nomeado), publicado **JUNTO do `elite-system`**
> no `[elite-local]` (o canal soma os dois assets; o
> `elite-post-transaction` o veste no rig com `--needed` idempotente);
> o `elite-abre-rede` abre o iwgtk como **PORTA PADRÃO** (o `iwctl` no
> `foot` só é o fallback quando o binário ausenta); o FORMA-FINAL é
> emendado NO MESMO commit. **F1b A AUDITORIA REAL DA FILA makepkg**: o
> `python-pywal` é **ÓRFÃO** (seus dependentes, archcraft-openbox/bspwm,
> saíram da ISO) e **SAIU** da fila; o `qt5-virtualkeyboard` (stub)
> **SEGUE** como shim vendado estritamente necessário — dependente vivo: o
> sddm-theme (Qt5 vestigial; o binário de teclado sintético de era saiu
> inteiro na v160 — o daemon só registra a troca que o bind do rc.xml já
> fez). **F2 O CI OTIMIZADO**: os
> logs em `::group::`/`::endgroup::`, o resumo no `$GITHUB_STEP_SUMMARY`
> com **causa-raiz nas falhas** (os últimos gritos dos logs), o cache de
> Cargo persistente (target + registry/git) e o `maintenance-cron.yml`
> **de 3 em 3 dias às 03:00 UTC** (+`workflow_dispatch`): vigia o pin do
> iwgtk contra o upstream, os mirrors Arch/CachyOS, a porteira e o build
> dos pacotes — **vermelho só em quebra real**; o
> `scripts/ci-health-check.sh` é o vigia de CLI (gh → REST com
> `$GH_TOKEN` → aviso e exit 0 sem credencial). **F3 A FAXINA DE
> FÓSSEIS**: os resíduos ativos e os comentários históricos de
> brave-origin/connman/connman-gtk/cmst/NetworkManager/waybar/xarchiver
> saem da árvore viva; README/FORMA-FINAL/CHANGES/release/AGENTS §8
> falam a arquitetura definitiva. **F4 OS DÉBITOS DE ESTABILIDADE DO
> RIG (1.0-116)**: o **SIGTERM periódico do swaync (~129s)** morre de
> vez — a ceifa do daemon cala INTEIRA quando o lock da vaga tem dono
> vivo (guard de posse `lock_da_vaga_preso` + o julgamento puro
> `julga_ceifa`, o teste determinístico prova ZERO disparos em
> MÚLTIPLOS ciclos na carne; o craft-dump registra o censo de 0
> reinícios por SIGTERM); os tokens `mitigations=off` + `nowatchdog`
> vestem idempotentes no `elite-install-stage` (todos os ramos de GPU) E
> no `elite-post-upgrade` (o `grub-mkconfig` só roda na mudança real);
> o debloat residual completo (os 12 do dump-116) na casa de sempre (o
> `elite-post-transaction` com o db.lck LIVRE, a lei 1.0-110 T6).
> **Complemento**: o fastfetch no lar canônico (`~/.config/fastfetch/
> config.jsonc` absent-only + a linha canônica do `.zshrc` — o binário
> DIRETO, o TMUX nunca dobra o card); o polkit alinhado root:polkitd
> 0750 nos DOIS endereços (customize + dose, o `pacman -Qkk polkit`
> cala); o BORE documentado (o `linux-cachyos-bore` usa o escalonador
> BORE NATIVO no kernel — o `scx-lavd` segue inativo via `Condition`
> sem erro). **E201-b — a cura do canal**: a run 299 morreu no belt (a
> prova da lição E75.1: o `yay` é AUR/[cachyos]-only — fora dos DOIS
> belts e do `depends=` do pacote único, bug latente da E200 cujo
> commit nunca rodou o Canal; a lib do QR no [extra] de hoje chama
> **`qrencode`**, o pacote que fornece o `libqrencode.pc` do meson do
> iwgtk — belt e depends vestem o nome de verdade; o pkgrel segue 119:
> a dose nunca publicou, a build morreu antes do upload). **E201-c — a
> estabilidade do teste na CI**: o guard de posse veste o `sonda_flock`
> EINTR-provado (a lição 46010509590 — o sino transitório do runner
> carregado era lido como lock ocupado, a ceifa calava por um nada), o
> contrato YAML pula honesto sem o módulo python-yaml e o órfão vivo é
> julgado com o PPid lido do chão (o contrato do filho — zero SIGTERM —
> segue incondicional). O Canal 300 é VERDE (a Política A inteira:
> pin → makepkg → smoke → publicação).
> **Provas**: porteira GO (contratos E201 novos: pin da
> Política A, fila makepkg = FORMA-FINAL, zero interseção add/remove,
> workflows + cron + shellcheck, tokens do kernel, debloat, fastfetch,
> polkit) · cargo test `--workspace` e `--no-default-features` ·
> clippy `-D warnings` · rustdoc `-D warnings` · shellcheck ZERO.

## §8 · E200 — o fechamento da suíte oficial e a rede iwd (1.0-117/1.0-118)

> **E200 (1.0-118 · O FECHAMENTO — o commit ÚNICO de fechamento)**: a
> dose absorve a E199 (que nunca publicou: o commit `2e18e53` aplicou
> o pkgrel 117, o firefox de [extra], o debloat residual e o
> polimento de bancada — mas a sessão caiu antes da porteira e a
> aposta `cmst` de repo nunca existiu). A E200 decide **por PROVA**:
> **F0 A AUDITORIA DOS MIRRORS** (a API JSON do archlinux.org + os
> DBs zst dos repos CachyOS descomprimidos e varridos: 12 pacotes em
> [extra], o `yay` 13.1.0 em [cachyos] — e o `cmst`/`iwgtk`
> **AUR-ONLY**; a cura da aposta: o `elite-abre-rede` abre o iwgtk
> QUANDO PRESENTE (porta opcional pelo yay) e cai no iwctl OFICIAL no
> foot — a fala do bin nunca promete repo que não existe);
> **F1 O CANAL É O PACOTE ÚNICO** (os blocos brave-origin/connman-gtk
> do publish-packages.yml morrem inteiros, o repo-add adversa
> EXATAMENTE o elite-system, a fila do makepkg fica SÓ no código de
> casa — `pacman -Qm` vazio na instalação limpa, a lei do
> fechamento); **F2 A REDE NATIVA** (a pilha 100% userspace do
> systemd: o `iwd` rádio (main.conf com o DHCP desligado — um dono
> por papel), o networkd + resolved vestem link/DNS (o par .network
> dos DOIS meios + o stub no resolv.conf), a regra polkit
> 50-elite-network.rules do networkctl sem senha no wheel, o ouvidor
> D-Bus do daemon lendo iwd E networkd POR EVENTO (julga_links/foto_
> wifi_iwd — o bug zvariant do WIP colhido, o rótulo vazio honesto),
> o direito da barra alternando o rádio por `iwctl set-property` e o
> link por `networkctl up/down`, o HANDOVER SEM QUEDA nos DOIS hooks
> idempotentes, o craft-dump e os serviços críticos na língua nova);
> **F3 A FORMA FINAL FECHA** (a reversão E14: ufw/gufw com
> deny-incoming/allow-outgoing; a impressão por cups.socket NUNCA
> cups.service + system-config-printer/simple-scan/sane-airscan; o
> file-roller no lugar do xarchiver; o menu com
> Monitor/Discos/Firewall/Impressoras/Scanner ≤ 16; o cinto E75.1 com
> a suíte nos DOIS ramos); **F4** a pendência E199 do ZENITY no
> craft-extract (opcional — a extração nunca mais morre por diálogo).
> **Provas**: porteira **GO 1370/0/13** (33 contratos novos + as eras
> E195/E196/E197/E198 HARMONIZADAS à pilha nova — 50 contratos
> vencidos renovados, zero silêncio) · cargo test
> --no-default-features **253/0** · clippy ZERO · rustdoc ZERO ·
> shellcheck ZERO · XML/menu E107 ZERO. O juízo gui (gtk4) é do Canal
> (L6); o runtime é da bancada Arch — estático/unitário na suíte,
> runtime no rig, a separação da tarefa.

## §8 · E198-b — as lições da CI da 1.0-116 (o registro vivo do fechamento)

> **E198-b (o fechamento em 5 lições de run — a CI ensinou como a
> bancada ensina)**: **T0** o STUB DO CONFIGURATOR VESTE O HEADER (a
> run 46353490078: o GCC moderno MATA o conflito de tipos que o de
> 2020 engolia — o `#else` do configurator.c do jgke/connman-gtk
> declara `config_window_open(gpointer*, …)` contra o header
> `(GtkApplication*, …)`; a cura é o `prepare()` com sed + GUARDA
> ALTA: o grep que não acha o patch vestido MATA a build com o réu
> nomeado); **T1** O PACOTE ÚNICO NO ENDEREÇO CERTO E O ERRO ALTO (a
> run 46354012090: o makepkg do container paria o gêmeo `-debug` de
> fábrica — `options=(!debug)` veste, a lei E103; o prefix default do
> meson é `/usr/local` e o bin de comunidade mora em `/usr`
> (`--prefix=/usr`); e o `pacman -U` do cinto fala a CARA — o
> `2>&1` de era escondia o réu e o makepkg do elite-system morria
> três passos depois com `Missing dependencies` sem voz); **T2** O
> RÉU GANHA NOME (as runs 46353490061/46354012161 mediram 87-88% de
> CPU em idle SEM apontar o fio — a sonda do smoke agora viaja com o
> RETRATO POR THREAD: `ps -L` ordenado por CPU + o stderr do daemon;
> o próximo spin se nomeia sozinho); **T3** o probe descartável de
> caça COLHIDO (entrou num commit por engano e poderia envenenar o
> env dos irmãos de série — a lição E193); **T4** O LOOP PERFEITO
> MORTO (a run 8cf3bb1 nomeou a tempestade no retrato:
> elite-nucleo 26,5% · zbus 11,9% · async-io 8,7% · mpris-own 4,2% —
> o RESSYNC da E198 T5 pedia o quadro `Snapshot` em TODA publicação
> de Workspace e o `boas_vindas` RESPONDE com Workspace de novo:
> Snapshot → boas_vindas → Workspace → Snapshot…, cada volta abrindo
> UMA conexão de sessão nova e acordando TODOS os fios; O GUARD DA
> MUDANÇA REAL corta o ciclo — o resync veste só na volta 2/3/4 → 1,
> o eco de sempre é silêncio, e a CPU volta aos 0,3% da lei). A
> sonda de CPU armada ficou (a arma da caça é permanente). **Provas
> finais (e547472)**: Test Suite **success** (CPU 0,3% · 1386 ✔ · 0
> ✘) · Canal testing **success** (a release testing carrega
> `elite-system-1.0-116` + `connman-gtk-1.1.1-1` + o db que os
> adversa + o selo).

## §8 · Dose 1.0-115 → 1.0-116 — o registro vivo (o hotfix de bancada)

> **1.0-116 · A DOSE DO HOTFIX E198 (as SEIS curas do dump real da
> bancada 1.0-115: Btrfs Assistant, ConnMan-GTK, Modo de
> Jogo/Calendário, MPRIS, Dock/brave-origin e a higiene da top bar +
> o chaveiro `.gpg`; o `pkgrel` 115→116 NO MESMO commit do
> fechamento, lei E41)** — o registro vivo: `docs/releases/1.0-116.md`.
>
> **T1 — O SNAPSHOTS VIRA BTRFS-ASSISTANT**: `timeshift` sai, o par do
> `snapper` de [extra] entra (`depends=` + cinto do preflight nos DOIS
> ramos, a lição E75.1 de sempre); o menu.xml do skel executa
> `craft-root-gui btrfs-assistant` e o menu.xml VIVO dos rigs MIGRA
> nas duas portas com backup `.bak-elite-ba` (grep-gated — o skel é
> absent-only e NUNCA alcançou os rigs: o furo que a bancada
> fotografou); o `craft-root-gui` ganha o FILO DE WAYLAND pro Qt (o
> `WAYLAND_DISPLAY` só viaja com o SOCKET VIVO do dono, a mesma régua
> do `DISPLAY` — o PyQt abre nativo ou na ponte XWayland, nunca
> silencioso; a GDK segue vestida no `x11` de sempre). **T2 — O
> CONNMAN-GTK DE FONTE PINADA**: o pacote é AUR-ONLY e o build o PARIU
> (`jgke/connman-gtk @ b72c6ab…` — o padrão de fonte pinada de sempre; meson+GTK3,
> `use_status_icon=false`); entra na FILA do makepkg ANTES do
> elite-system e o `pacman -U` o veste NO CONTAINER (a lei E75.1
> satisfeita à mão: o `depends=` fala dele e o ambiente JÁ O TEM),
> viaja no `[elite-local]` como ASSET do canal (o padrão brave, com
> a dieta da loja) — o rig recebe a GUI na MESMA dose: o clique
> esquerdo da top bar abre a JANELA, nunca mais o terminal
> `connmanctl>`; o direito (toggle da tecnologia) e o scroll (troca
> de meio + toast + persistência) seguem a gramática E195-b intacta.
> **T3 — O MODO DE JOGO E O CALENDÁRIO HONESTOS**: o glifo duplo
> morre (o badge quadrado `#gamebtn.on` lia-se como DOIS glifos — um
> ícone limpo com o ACENTO no próprio glifo pela regra genérica
> `button.on image`); o FÓSSIL do pill waybar (`SIGRTMIN+8` →
> `craft-game pill` → `json_text` → glifo Nerd sem fonte) é sepultado
> COM VOZ junto com o teste dele; o clique pede PELO BUS
> (`BusReq::Game`) — o assento só acende com a verdade do fio
> GameMode (o flip otimista de era mentia quando o gamemoded
> recusava), o DIREITO desliga na hora (promessa de era sem
> handler); o calendário veste SÓ o botão do MEIO no gesture (o
> capture de era engolia o botão 1 e o MESMO clique alternava o card
> DUAS vezes — pisca, morre, nada abre). **T4 — O MPRIS QUE NÃO SOME
> NA PAUSA**: dois réus no daemon — (a) o `xesam:title: ""` de
> transição vencia o cache no `.or()` e o juízo `None` destruía o
> cache EM CASCATA (hoje campo vazio é INFORMAÇÃO AUSENTE e a ficha
> só morre com o DONO D-Bus); (b) o `varre_players` publicava `None`
> quando a LEITURA falhava às cegas (player VIVO, estado opaco — a
> pausa não emite evento para re-vestir; hoje a leitura distingue
> OPACO (conserva o estado de sempre, com o réu no papel) de SEM
> MÍDIA (o vazio honesto)): só o NameOwnerChanged sem dono ou o
> Stopped SEM mídia escondem a pílula — pausa veste ▶/⏸, Previous
> ignorado é silêncio. **T5 — A DOCK COLADA E O BRAVE-ORIGIN
> MAPEADO**: o menu de contexto posiciona UMA vez ANTES do map (o
> duplo posicionamento pós-show piscava no lugar errado) e sem
> geometria o COLCHÃO ancora na BASE (nunca o centro da tela, com o
> réu no papel); o CANÔNICO `sock::canon` casa o app_id
> `brave-origin` no pin `brave-browser.desktop` de sempre em TODAS as
> gramáticas (exato/stem/near/key_mapped/índice — o ícone não fica
> órfão ao voltar das mesas 2/3/4, o guard vê o mapeamento e o clique
> foca a janela EXISTENTE); o `Msg::Mesa` re-pede o quadro fresco ao
> daemon (`BusReq::Snapshot`, idempotente pelo diff-guard); o pick da
> Auto-suspensão nasce da LARGURA MEDIDA (os botões montam antes do
> `present()` e o GTK mede a árvore com o CSS vivo — rótulos
> INTEIROS, sem scrollbar horizontal estreita); os tooltips de
> áudio/mic vestem o NOME do dispositivo; o PONTO AZUL residual entre
> Bluetooth e Energia morre (o divisor de sessão desce sem contador
> via `set_visible(false)` e ganha CORPO de 12px); o chaveiro veste o
> `pubring.gpg` pela MESMA RÉGUA de 1024 bytes (na dose E no fix, o
> selo nasce com QUALQUER anel gordo) + `chmod 0755` do gnupg + `0644`
> nos TRÊS anéis (a leitura sem sudo volta). **Provas**: porteira GO
> 1337/0 (36 contratos novos E198, 12 da lei que evoluiu) · cargo
> test 252/0 (núcleo puro) · clippy ZERO · rustdoc -D warnings ZERO ·
> shellcheck ZERO.

## §8 · Dose 1.0-114 → 1.0-115 — o registro vivo (o hotfix pós-bancada)

> **1.0-115 · A DOSE DO HOTFIX E197 (a cura dos SEIS achados reais do
> `dump-114-completo` NA RAIZ — a bancada recebeu o 1.0-114 e o dump
> nomeou cada promessa que o papel fez e o chão não cumpriu; o
> `pkgrel` 114→115 NO MESMO commit do fechamento, lei E41)** — o
> registro vivo: `docs/releases/1.0-115.md`.
>
> **T1 — O TIMESHIFT É PACOTE DO RIG**: `timeshift` em `depends=` do
> elite-system (a evidência: `erro: o pacote "timeshift" não foi
> encontrado` — o menu Snapshots apontava pro binário de um pacote que
> SÓ a ISO tinha; a via canônica do fastfetch: a dependência entrega na
> MESMA transação da dose, zero comando manual). **T2 — O CHAVEIRO
> JULGADO PELA SAÚDE, NÃO PELO SELO**: o `pubring.kbx` de 32 bytes
> `0600` sobrevivia ao `elite-keyring-fix.service` porque o stamp de 24h
> era consultado ANTES de olhar o anel (um `-Sy` verde provava a REDE,
> nunca o ANEL); o limiar agora é **1024 bytes** (nunca confiar apenas
> em `[ -f ]`), doente/ausente a cura corre NA HORA (init + populate +
> a chave CachyOS `882DCFE…8DB35A47` sem o pacote + `0644` no anel
> público) e o selo SÓ NASCE com o anel RE-MEDIDO gordo (sem rede, sem
> selo — o timer re-tenta); o `garante_keyring` do elite-dose veste a
> mesma régua. **T3 — O SWAYNC NO CHÃO**: o par
> `/etc/xdg/swaync/{config.json,style.css}` AUSENTE nasce do BELT nas
> duas portas (o 0.12.6 exigia a dupla default NO CHÃO mesmo com
> `--config/--style` no `$HOME` — o crash-loop `COULD NOT FIND CSS
> FILE!` do dump; gramática E150: domínio do pacote swaync) + o par do
> `$HOME` de cada dono na transação + o DIAGNÓSTICO honesto no
> `supervise.rs` (o papel nomeia — a cura é dos hooks, o pulso segue
> com backoff). **T4 — A AUTO-CURA SINTÁTICA DO AUTOSTART**: fi/elif/
> else ÓRFÃOS de um sed de era matavam a sessão no login — `sh -n` é o
> juiz nos DOIS hooks, a LINHA nomeada pelo parser sai se for bloco
> órfão (os dois formatos de erro, bash e dash), insalvable o FALLBACK
> veste com `.bak`; o `/etc/xdg/labwc/autostart` nasce do belt E146
> quando ausente (sem file-conflict com o vendor labwc — a gramática
> E150, o belt é o caminho). **T5 — O ONLINE CHECK DE UM FÔLEGO**: o
> `OnlineCheckMode = one-shot` no main.conf (o spam do `ipv6.connman.net`
> a cada 4 min morre) + o belt entregue na PRÓPRIA transação quando o
> `/etc` está sem o cabeçalho da casa (com `try-restart` no serviço
> vivo — a dose sem reboot). **T6 — OS METADADOS E OS BANNERS**: o GID
> `polkitd` no `/etc/polkit-1/rules.d` via scriptlet/hooks (dynamic-
> user: o GID se resolve no chão de cada rig — o `pacman -Qkk` cala) +
> o xhost que NUNCA mais acorda para o display do greeter (o fstat do
> DONO é a régua na passada E no evento — o `:0` do SDDM não é da
> sessão; o código de era não fazia o fstat que a doc prometia desde o
> E194) + os banners honestos (daemon: "rede ConnMan por evento"; barra:
> `1.0-115`). **Provas**: porteira GO 1299/0 (27 contratos novos) ·
> cargo test 249/0 · clippy ZERO · rustdoc -D warnings ZERO ·
> shellcheck ZERO.

## §8 · Dose 1.0-113 → 1.0-114 — o registro vivo (a auditoria pré-ISO)

> **1.0-114 · A DOSE DA AUDITORIA E196 (a blindagem de ponta a ponta —
> 6 sub-auditorias forenses A1–A6 sobre TODO o repositório, Rust/Shell/
> XML/CSS/Polkit/hooks/perfil de ISO, ANTES do teste de bancada e da
> geração da ISO; o `pkgrel` 113→114 NO MESMO commit do fechamento,
> lei E41)** — o registro vivo: `docs/archive/releases/1.0-114.md`. O dono não
> pôde testar na bancada: cada falha silenciosa caçada aqui é uma falha
> que o rig NUNCA verá. A metodologia: 4 agentes exploradores read-only
> devolvem o mapa forense (arquivo:linha + veredito
> ÍNTEGRO/BUG/RISCO/FÓSSIL) e a correção veste DEPOIS, à mão.
>
> **A1 — A REDE FECHA O CICLO**: o `main.conf` do ConnMan curado NO
> CINTO E150 (`/usr/local/share/elite/connman/main.conf` — o `/etc` é
> dono do PACOTE connman; a entrega é AUSENTE nasce/DIVERGENTE `.bak`,
> idempotente): ethernet vence a preferência, os DOIS meios vivem, o
> hostname é do dono e a `NetworkInterfaceBlacklist` tira docker/veth/
> virbr/vmnet do DHCP da casa; o HANDOVER SEM REBOOT (connman sobe
> primeiro — NM vivo desce DEPOIS na mesma dose, um dono de dhcp só);
> o wpa_supplicant NUNCA mascarado (mask de era matava o rádio no
> silêncio); o alias D-Bus de era do NM sai do `/etc/systemd/system`;
> o LIMIAR `dy_de_gesto` (dy.abs() >= 0.5) vestido nos 4 scrolls de
> troca (o eco fracionário do trackpad não desconecta NADA — a função
> nasceu ÓRFÃ no auto-commit perdido, a mesma família do
> `launching_falou`); o teto de 10s do `um_longo`; o toast honesto do
> ConnMan morto; o alias `rede=elite-abre-rede` do verbos-2.
> **A2** — o timeshift-launcher roteado pelo craft-root-gui nas duas
> portas (timeshift-gtk DIRETO, o pkexec nu da gaveta morre) + o fóssil
> craft-snap.desktop colhido. **A3** — yad/calamares nas duas denylists
> da dock + o expect do display GDK virou degradação honesta. **A5** —
> a regra polkit do NM enterrada, o rustdoc verde (argv[0] em spans) e
> os fósseis de papel (W-n do pick, rustdoc nmcli, censo connman, o
> papel do wpa). **ÍNTEGRO confirmado** (não mexido): plug de cabo →
> net-mode, craft-root-gui, 50-elite-power, suspend lock-antes-freeze,
> resume display integral, swaync único, udiskie morto, keyring 5
> camadas, ISO espelhada, MPRIS event-driven, idle 0.0%. **Provas**:
> porteira GO 1272/0 (33 contratos novos) · cargo test 248/0 · clippy
> ZERO · rustdoc -D warnings ZERO · shellcheck ZERO.

## §8 · Dose 1.0-112 → 1.0-113 — o registro vivo (zero loop e pacotes reais da comunidade)

> **1.0-113 · A DOSE DOS PRINCÍPIOS (E195, 7 etapas + E195-b, 5 complementos
> no MESMO número — o `pkgrel` 112→113 NO MESMO commit do fechamento T7,
> lei E41; o E195-b segue no 113 pelo precedente E193-b/E194-b do upload
> `--clobber` na prerelease testing)** — o registro vivo:
> `docs/archive/releases/1.0-113.md`. Os princípios que reinam: **ESTABILIDADE,
> ZERO LOOP E ZERO GAMBIARRA** (todo respawn em loop, todo processo Python
> residual e toda reentrância de evento morrem na evidência do dump
> `bancada-112-final`) + **PACOTES REAIS DA COMUNIDADE** (os wrappers
> próprios saem e as ferramentas completas vestem as portas — o código
> Rust da casa fica SÓ no core) + **DESENHO UNIVERSAL** de sempre.
>
> **E195 (T1–T7)**: a HIGIENE CRÍTICA (o swaync em instância ÚNICA com
> flags longas `--config/--style` + a expurga da rede larga no autostart
> dos DOIS ganchos + o udiskie residual ceifado + o chaveiro 644); o
> **CONNMAN SUBSTITUI O NETWORKMANAGER INTEIRO** (o ouvidor
> `net.connman` por evento no fio do daemon, a porta única
> `elite-abre-rede` com connman-gtk/connmanctl, o `craft-net`/`nmcli`/
> `elite-core::rede` enterrados com trava); o **TIMESHIFT OFICIAL**
> veste o Snapshots (o `craft-snap` caseiro morre com o binário); a
> CURA DA DOCK (o guard de 1 voz por voo + o debounce do gesto + o
> matching estrito de fronteira + os dinâmicos pela LISTA REAL de
> toplevels); a CURA DA TOP BAR (o 255 morto pela gramática única do
> parse + a pílula MPRIS que só desce com o dono D-Bus fechando); o
> **SUSPEND REAL** (a `50-elite-power.rules` do wheel sem senha — o
> `Suspend(false)` nativo); o fechamento com bump 112→113.
>
> **E195-b (T0–T4)**: **T0 A CURA DO CANAL VERMELHO** (a build GUI que a
> Test Suite sem GTK não via: o cast do graphene no `posiciona_menu`, o
> import morto do `parse_wifi_radio`, o campo `launching_falou` ausente
> na struct da dock — o Canal volta a compilar e o 1.0-113 publica);
> **T1 A REDE INTELIGENTE** (o MEIO SELECIONADO persistido em
> `~/.config/elite/net-mode`, o ícone do meio escolhido aceso/opaco, o
> CABO vence na CHEGADA por transição, o direito do meio, o SCROLL de
> 350ms TROCA Cabo ↔ Wi-Fi com reconexão às redes salvas + toast `-r
> 9102`); **T2 A SIMETRIA DE 3 GESTOS** (BT: scroll conecta o último
> pareado `-r 9104` · Jogo: scroll alterna performance/balanced `-r
> 9105` · Relógio: direito copia no `wl-copy` · Mídia: 300ms · Mic: 5%);
> **T3 A AUDITORIA** (o `norm` de um fôlego, o título lazy, o órfão
> sepultado, shellcheck ZERO); **T4 O RUSTDOC** (`RUSTDOCFLAGS=-D
> warnings cargo doc` VERDE com `//!` nos 30 módulos + o papel refletindo
> a arquitetura final). Provas: porteira GO 1234 · cargo test
> --workspace --no-default-features 122/0 · clippy -D warnings ZERO ·
> shellcheck ZERO · rustdoc -D warnings ZERO.

---

## §8 · Dose 1.0-111 → 1.0-112 — o registro vivo (a cura integral pós-bancada 1.0-111)

> **1.0-112 · A CURA INTEGRAL EM DOSE ÚNICA (E194, 9 etapas no mesmo
> número — o `pkgrel` 111→112 NO MESMO commit da dose completa, lei
> E41)** — o registro vivo: `docs/archive/releases/1.0-112.md`. O princípio que
> reina: **DESENHO UNIVERSAL** (sockets XWayland `:0/:1/…`,
> interfaces de rede, monitores/Hz/VRR e bootloader detectados
> DINAMICAMENTE — nenhuma spec de máquina fixa).
>
> **T1 O ROOT NO DISPLAY DO DONO + O CHAVEIRO CACHYOS SEM PACOTE**: o
> craft-root-gui escolhe o socket XWayland DONO DO USUÁRIO (fstat — o
> `:1` do labwc vs o `:0` do SDDM de nunca mais vestir a ponte errada)
> com o xhost NO CONTEXTO DO DONO antes do pkexec; os .desktop
> administrativos roteados pelo lançador único nos hooks; o chaveiro
> NUNCA apaga gnupg válido, um ausente nasce (init+populate) e a seção
> `[cachyos*]` sem o pacote de keyring recebe a CHAVE MESTRA importada
> e assinada localmente (`882DCFE…8DB35A47` — o populate de era morria
> INTEIRO). **T2 OS Hz/VRR QUE VOLTAM NO WAKE + O 1º CLIQUE VIVO**: o
> displays.conf grava o modo COMPLETO `WxH@TAXA` (o modo sem taxa é
> VENENO recusado; o parser casa o token único da família nova do
> wlr-randr); o unlock (craft-lock) e o wake (PrepareForSleep false) e
> o Resumed do OFF_MIN vestem recover+APPLY (o arranjo INTEIRO volta);
> o falso "tela ausente" do craft-dump morto (a gramática REAL
> `WxH px, RATE Hz (current)` casa); o GestureClick dos botões em
> CAPTURA + focus_on_click(false) (o clique pós-wake é verbo, nunca
> ativação). **T3 A DOCK DA MESA DE VERDADE**: a tag da mesa NASCE com
> a janela (workspace::nasce) e TODO foco aprende (workspace::aprende —
> o buraco de era: o aprendizado só corria atrás do PULO sintetizado
> da barra e TODO app vivia desk=None "presumido na corrente");
> isolamento ESTRITO (sem janela na mesa = sem bolinha, o clique lança
> nova instância NA mesa atual; janelas da mesa ciclam entre si);
> menu compacto com a SETA cairo apontando o ícone (mesma geometria do
> posicionamento — o divisor grosso morre); a dieta de RSS (zero
> remonte por troca de mesa — o botão fica montado, só a bolinha muda).
> **T4 A REDE NATIVA**: o ícone lê a conexão ativa (cabo iluminado,
> tooltip iface+rede+IP pelo censo do daemon) e o popover craft-net
> SOB DEMANDA (Cabo · switch do rádio · redes com sinal/cadeado ✓ ·
> senha INLINE na própria linha · rodapé discreto) ancorado 4px abaixo
> do ícone — a gaveta Redes abre a MESMA interface (0 MiB residente
> fechado). **T5 O MPRIS FIXO + O CONTADOR**: a pausa NÃO limpa a faixa
> (o dict de pausa com Metadata vazio é mudança de estado, o Stopped
> com ficha vazia é o fim de sempre); o ticker de Position a cada 1s
> APENAS enquanto Playing; `mm:ss / mm:ss` (1s..24h) · `AO VIVO` na
> live · restante no tooltip; colapso TOTAL sem mídia. **T6 O JOGO DE
> 1 CLIQUE**: gamepad applications-games (branco OFF · roxo ON no
> assento) + toast com ID fixo `-r` (sem spam em cliques repetidos).
> **T7 O SWAYNC DA CASA + OS MENUS COLADOS**: o mestre do swaync lido
> do PACOTE (`/usr/local/share/elite/swaync/` primeiro — o
> `COULD NOT FIND CSS FILE!` do rig instalado morre); o hover ÚNICO do
> #pickwin (o botão dentro do row nunca pinta — as duas cores
> empilhadas morrem); Sessão/Calendário/Rede 4px abaixo da barra com o
> cabeçalho da Sessão centralizado em destaque e o disparador ACESO
> enquanto o cardápio vive; menu.xml reorganizado (Snapshots de 9 sem
> falha silenciosa). **T8 O PREFS FORA + O VRR AUTOMÁTICO**: o
> craft-prefs ENTERRADO inteiro (crate/bin/.desktop/item/fóssil dos
> `$HOME` — a janela duplicada morre, 6 membros no workspace); o VRR
> AUTOMÁTICO por padrão (a linha sem campo adaptive liga o compatível —
> erro `adaptive` derruba o flag e re-roda, o modo/link nunca fica
> preso); o fastfetch migrando ao `~/.zshrc` VIVO (grep-gated); o
> tumbler `#` (o `; ═══` veste `# ===`); o boot ~2,3s reafirmado
> (coolercontrold desacoplado + GRUB_TIMEOUT=2 + nowatchdog +
> grub-mkconfig automático). Provas: porteira GO 1163+ · cargo test
> --workspace 239/0 · clippy -D warnings ZERO · shellcheck ZERO.
> **E194-b — O COMPLEMENTO CIRÚRGICO no MESMO 1.0-112 (o pkgrel segue
> no 112, o precedente E193-b do upload --clobber na prerelease
> testing): E1 o udiskie Python de 58,6 MiB MORTO NA PORTA XDG (a
> máscara do skel amordaça o autostart XDG do pacote na gramática
> mesmo-basename+Hidden=true; o cinto DUPLO dos hooks —
> elite-post-transaction seção 18 e elite-post-upgrade — neutraliza o
> /etc/xdg/autostart/udiskie*.desktop NA CARA com grep-gate e o fóssil
> do $HOME vira a máscara; a CEIFA por uid colhe a instância viva — o
> automount 100% nativo no ouvidor UDisks2, 7,3 MiB); E2 a LIMPEZA
> AUTOMÁTICA SEGURA pós-atualização (elite-clean --post-update
> despachada em nohup pelo hook: espera o db.lck soltar — polling
> 0,5s/teto 15s, NUNCA colide com pacman/Octopi; varre SÓ lixo de
> sistema com o navegador e os dados pessoais INTOCÁVEIS:
> paccache -rk1/-ruk0, os tarballs /tmp/elite-system-*.pkg.tar.zst, os
> fósseis do craft-prefs, links quebrados SÓ em território de sistema,
> coredumps >7d, journal vacuum 7d/100M; UMA notificação discreta por
> sessão viva com o total liberado); E3 o RECONFIGURE IMEDIATO no fim
> da dose (o WAYLAND_DISPLAY do environ do PRÓPRIO labwc + labwc
> --reconfigure NO CONTEXTO DO DONO + SIGUSR2 na craft-bar-rs —
> rc.xml/menu.xml entram em vigor NA HORA, sem segundo reboot); E4 o
> SNAPSHOTS FUNCIONAL (craft-snap — o item de era chamava o
> btrfs-assistant AUR ausente e falhava SILENCIOSAMENTE: o assistente
> instalado abre DIRETO pelo craft-root-gui, o padrão lista o snapper
> REAL (parse UNIVERSAL pelos índices do HEADER — a coluna Used varia
> por família) com criar agora INLINE + restaurar COM CONFIRMAÇÃO e
> notificação no swaync, a raiz não-Btrfs ganha AVISO CLARO); E5 o
> craft-idle e os seletores FECHANDO AO CLICAR FORA (janela_camada veste
> OnDemand — a guarda is-active dos menus ancorados: o papel de parede
> pelo Unfocus conta como clique; o Exclusive de era prendia o palco
> para sempre) + o hover de COR ÚNICA no #pickwin (grafite
> @elite-surface + texto CLARO @elite-text-bright — 10.26:1 AAA, R3);
> E6 o BLOQUEIO VISÍVEL SEM CORTE DPMS (LOCK_MIN aciona APENAS o
> craft-lock visível — NUNCA wlopm --off: mexer o mouse/teclar acorda a
> tela de desbloqueio NA HORA sem perda de sinal; a cadeia do apagar
> MORRE com a causa — apaga/trava_e_apaga/religa_telas/tela_apagada e
> a arma do OFF_MIN saem no mesmo gesto, o campo segue LIDO e ignorado
> por compat; o SUSPEND_MIN mantém o Suspend REAL + recover no
> despertar do main.rs) + o toggle do 2º direito da dock (o carimbo do
> fechou_em vira consulta PÚBLICA na MenuCamada — acabou_de_fechar).
> Provas: porteira GO 1194 · cargo test --workspace 242/0 · clippy -D
> warnings ZERO · shellcheck ZERO.

## §8 · Dose 1.0-110 → 1.0-111 — o registro vivo (o boot extremo, a sessão viva, o root vestido e os orçamentos travados)

> **1.0-111 · O CICLO COMPLETO EM 4 COMMITS (E190–E193)** — o `pkgrel` fica
> no **110** nos Commits 1/4..3/4 (a lei E41 do ciclo: o canal testing
> NUNCA publica pacote pela metade) e o **Commit 4/4 (E193)** sobe o
> **110→111 NO MESMO commit** — a dose COMPLETA E190+E191+E192+E193 num
> número só. O registro vivo: `docs/archive/releases/1.0-111.md` · os orçamentos
> medidos com trava: `docs/gestao/EFICIENCIA.md`. O PRINCÍPIO que reina no
> ciclo: **NUNCA fixar spec de máquina** — nenhum Hz em rótulo, nenhuma
> saída/monitor/so-AMD hardcoded; detecção dinâmica com fallback seguro.
>
> **E190 (1/4) O BOOT EXTREMO + A COLISÃO CURADA + A SUSPENSÃO REAL +
> ZERO RESIDENTES**: o `graphical.target` cai de 1min 23s para **~2,3s**
> (o probe é DA LIVE `ConditionPathExists=/run/archiso`; coolercontrold
> desacoplado `After=graphical.target`; choose-mirror/NM-wait-online
> MASCARADOS; wpa_supplicant DISABLE (o NM ativa por demanda);
> lvm2-monitor sem volume; `GRUB_TIMEOUT=2` com dedup do splash (lei
> E130); `noatime` em TODO btrfs do fstab com `.bak`+`findmnt --verify`;
> sensores por VENDOR AMD→k10temp/Intel→coretemp). O SWAYNC SEM SIGABRT
> (ceifa do órfão + `entrega_conf_swaync` atômica + `G_DEBUG` raspado +
> migração do autostart VIVO com backup — a cura é o DONO ÚNICO). A
> SUSPENSÃO REAL (`idle::plano_de_sono`: foto pré-sono + marca pós-sono
> tmpfs + trava desacoplada + `login1.Manager.Suspend(false)` zbus system
> compartilhada). ZERO residentes legados (udiskie ~58 MiB APOSENTOU — o
> ouvidor UDisks2 do daemon monta POR EVENTO pela via D-Bus; blueman-applet
> sombra XDG). A PERSISTÊNCIA POR EVENTO do `wl_output` (watch-save de 4s
> MORREU — debounce trailing 400ms; estado vazio no fecho = recusa).
> Áudio ignora o sink falso da Fifine AM8; craft-dump prova ntsync por
> `/sys/module` OU `/dev/ntsync`.
>
> **E191 (2/4) A SESSÃO VIVA**: o VÍDEO NO RELUME (bandeira `tela_apagada`
> + `religa_telas`: `wlopm --on *` + 800ms do link + recover/apply por
> saída) e o `SUSPEND_MIN` no caminho ÚNICO do `BusReq::Suspend` (proibido
> caminho que só bloqueia sem suspender); o TOGGLE de jogo SEMPRE na barra;
> os menus ancorados (`can-focus=false` · disparador `.on` · `Unfocus` no
> papel); as FERRAMENTAS DEDICADAS (nm-connection-editor SOB DEMANDA — o
> network-manager-applet é depends FORNECEDOR do editor, o applet residente
> NUNCA nasce; Telas → wdisplays SEM Hz no rótulo); o card do foot com o
> logo Arch; a série do cache e o PID DO CORPO nos testes vivos.
>
> **E192 (3/4) O ROOT, O CHAVEIRO, A CALIBRAÇÃO E O PREFS**: o ouvidor
> `xwayland.rs` veste `xhost +si:localuser:root` POR EVENTO (inotify
> IN_CREATE no X11-unix — NUNCA `+all`) e o lançador único `craft-root-gui`
> (GDK_BACKEND=x11 · WAYLAND_DISPLAY removido · alvo BINÁRIO REAL com
> guard de loop — o remendo por app morre); o gate `garante_keyring` povoa
> o chaveiro ANTES de QUALQUER pacman -U/-S (idempotente, sem rede) +
> `LocalFileSigLevel=Optional` para o canal testing (validado pelo
> pacman-conf com backup); o PONTEIRO LINEAR universal (`accelProfile flat`
> + migração grep-gated) e o VRR dinâmico (o adaptive do displays.conf
> veste no recover; o save grava o estado VIVO); o CRAFT-PREFS (crate
> std-only com juiz XML da casa e janela Overlay OnDemand — mouse · VRR
> por monitor · atalhos); a CAÇA AO FANTASMA da 3ª carne (o guarda CRIA o
> chão do lock privado — guarda e trono travam O MESMO arquivo; 6/6
> corridas limpas).
>
> **E193 (4/4) OS ORÇAMENTOS E AS TRAVAS**: os contratos medidos da
> 1.0-111 no `docs/gestao/EFICIENCIA.md` (residentes Rust puros ~6/83/82
> MiB · ZERO Python/bandeja residente · boot ~2,3s agnóstico · zram zstd
> swappiness=180 · BBR+fq · noatime · swaync único · vídeo no resumed ·
> caminho único de suspensão · ponteiro flat · VRR configurável ·
> persistência imediata · GUI root por padrão · keyring que nunca quebra
> update) e a blindagem COMPLETA na porteira — as 9 promessas com âncora
> viva nas fases 10–58: suspend/SUSPEND_MIN no plano de sono · guarda do
> displays.conf com VRR preservado · autostart SEM swaync/udiskie/
> blueman-applet/nm-applet · swaync dono único (E192 T5) · MPRIS owner
> DRENADO (<200ms/≤300ms/cache no Paused) · juiz XML + flat + Unfocus +
> rótulos SEM Hz fixo · craft-prefs empacotado + fastfetch depends com o
> exec na saudação + nm-connection-editor disponível · GUI root + keyring
> na porta da transação · dock por mesa com portal ignorado.

## §8 · Dose 1.0-109 → 1.0-110 — o registro vivo (o motor em tempo real, a suspensão de verdade e o boot −4,35s)

> **1.0-110 · Commit 1/2 (a diretriz do dono: o MOTOR — nenhum pixel muda,
> o pkgrel 109→110 no MESMO commit do conteúdo, lei E41)** — o registro
> vivo: a dose inteira vive em `docs/archive/releases/1.0-110.md`. **T1 O MPRIS
> EM TEMPO REAL** (a perícia do rig: os TRÊS bugs provados — o duplex de
> era era UM laço só e o `for owner_iter` era INALCANÇÁVEL, a pílula
> FANTASMA ao fechar o navegador; fechar SÓ a aba do YouTube Music não
> emite NameOwnerChanged — o player vira Stopped E LIMPA o Metadata, e o
> juízo de era casava o título do CACHE congelando o pill na primeira
> música; e o pill que não vestia ▶/⏸ nem o título na pausa): DUAS
> THREADS independentes (props/owner) comunicando por CANAL (nenhuma
> bloqueia a outra), o FIM É FIM (`PlaybackStatus == "Stopped"` OU
> faixa sem título fora do Playing = mídia ENCERRADA, o juízo em
> `estado_de_props` veste o sinal E o censo) e o REFRESCO COALESCIDO
> ~180ms após cada COMANDO (o drain-to-last no canal + a releitura
> GetAll: pausa ≤300ms, faixa ≤1s) — e o PAUSAR acorda a vigília
> (`reseta_idle` na publica: a mídia tocando segura o idle, pausada o
> contador renasce). **T2 O ESTADO ÚNICO DE JANELAS** (os DOIS Mutex de
> era — windows E mru — fundidos num `Mutex<Janelas>`: a corrida
> lista×MRU morre, o snapshot do bus é UMA foto atômica). **T3 A
> SUSPENSÃO REAL** (a evidência: "Suspender" no ⏻ disparava SÓ o hyprlock
> e o journalctl -b -u systemd-logind registrava ZERO chamadas — a nova
> `idle::suspende`: hyprlock DESACOPLADO + `lock_mapeado` (teto 3s +
> assento 400ms) + `org.freedesktop.login1.Manager.Suspend(true)` pela
> conexão zbus system COMPARTILHADA com fallback systemctl; o verbo
> `BusReq::Suspend` no bus + a porta curta `elite-daemon suspend` + o
> craft-suspend vestindo o caminho nativo com a queda local de cinto; o
> IDLE INIBIDO rearma o retry de 30s — tipo-0 `arma_idle_ms(30_000, 0)`
> e tipo-2 `arma_idle_ms(30_000, 2)` MANTENDO trava_armada, a cadeia
> nunca mais morre no inibidor; e a `conn_system()` compartilhada —
> proibido abrir conexão por chamada). **T4 O SWAYNC À PROVA DE CSS** (o
> bars.log da 1.0-109: `COULD NOT FIND CSS FILE!` + coredump main.vala:60
> com respawn de 2s fixo — o mestre nasce ATOMICAMENTE (write_atomic) no
> $HOME ANTES da vaga, do skel com o FALLBACK EMBUTIDO da casa; a vaga
> NUNCA sobe o binário NU; o respawn RE-CHECA nome_tem_dono e ADOTA
> outro dono vivo) + O BACKOFF EXPONENCIAL COM TETO (`proximo_backoff`:
> 2s→4s→8s→16s→32s→60s — a vida estável ≥30s renasce o chão; o
> teto_respawn espera a espera DA VAGA). **T5 A ROBUSTEZ DE MOTOR** (o
> VOLUME COALESCIDO no scroll da barra — `acumula_volume`: a rajada vira
> UM wpctl com o total; a GUARDA DE SEQUÊNCIA do `write_atomic` — a
> reserva crescente + o sufixo único + a atrasada DESCARTADA na cara do
> rename (usada em last-net.state e pins); o ENOBUFS do netlink que
> RESSINCRONIZA o estado (audio::rodada + craft-display apply com o
> guard de 800ms); e o DESPERTAR SEQUENCIAL DEDUPLICADO — Unlock +
> PrepareForSleep(false) são O MESMO acordar (janela de 3s) e o recover
> BLOQUEANTE corre ANTES do apply: a corrida de modo morre). **T6 O
> UPGRADE, O REEXEC E O BOOT** (o REEXEC IN-PLACE no SIGUSR1 —
> `reexec_in_place` com o CLOEXEC do fd da trava LIMPO antes do exec e o
> `ELITE_LOCK_FD` herdado/adotado em supervisa: MESMO PID, MESMO flock,
> os filhos vivos ADOTADOS pelos gates e os mortos colhidos pelo dreno;
> o DEBLOAT pacman -Rns MUDOU do scriptlet post_upgrade (corrida de
> pacman DENTRO do pacman, db.lck segurado) para o
> elite-post-transaction (hook PostTransaction, db.lck solto); o
> PACMAN-INIT mascarado no sistema INSTALADO (4,358s dos 6,060s do
> graphical.target — detecção /run/archiso, a Live preservada); e o
> CRAFT-DUMP honesto sob pt_BR — `LC_ALL=C` na colheita (o free imprime
> `Mem:`), a CABEÇA DE OUTPUT reconhecida MESMO INDENTADA
> (`e_cabeca_output`: DP-1/HDMI-A-1/eDP-1 — o falso-positivo "DP-1:
> tela ausente" morre) e o aviso do portal Inhibit como benigno
> conhecido). Provas: porteira GO com as âncoras novas do motor ·
> `cargo test --workspace` verde com a gui viva · clippy `-D warnings`
> ZERO · shellcheck ZERO · sem deps novas, sem polling novo.
>
> **1.0-110 · Commit 2/2 (E189 — a diretriz do dono: a INTERFACE
> EVENT-DRIVEN, a rede sensível ao contexto, o craft-pick de primeira,
> a dock por mesa e a suíte executiva; o pkgrel fica NO 110 — os dois
> commits vestem o MESMO release porque a publicação do canal testing
> é UMA, lei E41)** — o registro vivo: a dose vive em
> `docs/archive/releases/1.0-110.md`. **T1 O BARRAMENTO VIVO SEM POLLING**: o
> daemon publica `BusMsg::Network` POR EVENTO (o módulo `network.rs`:
> censo NM no arranque + cada sinal do NetworkManager no system bus
> vale um censo novo — o julgamento puro `julga_dispositivos`:
> ethernet ativa vence, o offline é tipado); o POLLER da barra morreu
> INTEIRO (áudio/rede/bluetooth/jogo vêm EXCLUSIVAMENTE por push do
> bus — o boas-vindas carrega Audio+Network); a entrega é UM idle por
> quadro (a "ponte" da casa: provado NO COMPILADOR que a glib 0.22
> NÃO tem mais `MainContext::channel` nem `unix_signal_add` — o
> `glib::idle_add` + a thread-local do estado entregam o MESMO
> efeito: zero dreno periódico, zero wakeup em idle); os sinais pelo
> CANO (self-pipe com leitora dedicada — o handler cru escreve 1
> byte); o relógio agenda a VIRADA do minuto; o volume scroll
> TRAILING de 70ms; e a dock ganha o VIGIA inotify do dock-pins (o
> tick de 5s fica só ceifa/guard). **T2 O MENUCAMADA EDUCADO**:
> `KeyboardMode::OnDemand` (comprovado NA FONTE do labwc — o Overlay
> sob demanda recebe o teclado no map E o primeiro clique fora
> devolve: o Exclusive de era prendia Backspace/Ctrl+V na sessão
> inteira); o clique no papel de parede veste a ação NATIVA `Unfocus`
> do rc.xml (o swaybg é layer NONE — sem ele o clique era invisível
> para a guarda); e o carimbo `fechou_em` mata a corrida
> foco-sai-fecha → clique-reabre (o 2º clique no relógio/⏻ fecha
> LIMPO, sem piscar). **T3 O MENU ⏻ ENXUTO**: EXATAMENTE as 5 ações
> de sessão (Bloquear · Suspender pelo VERBO NATIVO `BusReq::Suspend`
> do E188 · Reiniciar · Desligar · Encerrar) — o bloco de atalhos de
> 1.0-108 e o separador órfão morrem (os verbos seguem nos seus
> lugares próprios). **T4 A REDE SENSÍVEL AO CONTEXTO**: o direito
> alterna SÓ o que está ativo (cabo → `nmcli device
> disconnect/connect` com o rádio Wi-Fi INTOCADO; sem fio → `nmcli
> radio wifi off/on` apagando a placa E o LED) com notificação no
> swaync por gesto; o esquerdo/meio abrem o "Redes" flutuante (foot
> `craft-net-tui` centrado pela windowRule, `-w 60%x60%` do próprio
> foot); e a gaveta exibe UMA entrada de rede (o nm-connection-editor
> vira sombra NoDisplay; o craft-net.desktop aponta o nmtui).
> **T5 A PARIDADE VISUAL DO CRAFT-PICK + O FEEDBACK DE ESTADO**: a
> borda lilás 14px unificada com o #menuwin; o "botão dentro de
> botão" morre (o ROW é o único que pinta) e o texto ESCURO em todo
> estado destacado; a busca some SEM reservar espaço com ≤8 opções
> (Enter escolhe, as setas andam a seleção); o ✓ CARIMBA a opção
> salva na Auto-suspensão e no Modo de jogo (com notificação ao
> alterar); o badge roxo `.on` no #gamebtn; e a pílula de mídia PULSA
> 140ms SÓ em opacity na troca de faixa. **T6 A DOCK DA MESA
> CORRENTE** (o espelho do Alt+Tab: `janela_da_mesa` filtra
> on_left/windows_of_state/update_indicators/sync_dynamic — 0 janelas
> na mesa atual = SEM bolinha e o clique LANÇA nova instância na mesa
> atual; o prefixo `xdg-desktop-portal` nunca pisca ícone) e o
> MIGRADOR do rc.xml vivo no elite-post-upgrade (com backup — o
> Execute do scroll de mesa que o sync absent-only nunca entregou aos
> rigs de antes da 1.0-100). **T7 A SUÍTE EXECUTIVA 58-ipc-vivo.sh**:
> o player mock D-Bus DE VERDADE (interface servida num dbus-daemon
> de prova — `vivo_o_player_mock_do_bus`: o motor inteiro em carne
> com os prazos NO RELÓGIO — pausa ≤300ms · FIM É FIM <200ms · morte
> do dono), os verbos do bus com eco Ack, os contratos do reexec e a
> sessão viva sob o labwc headless (reexec preservando o PID · 2ª
> instância recusada — o Canal/rig paga o ambiente com o pulo
> nomeado). Provas: porteira **GO 998 · 0 · 11** (fases 10–58) ·
> `cargo test --workspace` **220/0** · clippy `-D warnings` ZERO ·
> shellcheck ZERO · sem deps novas, sem polling novo (o poller
> morreu — a barra e a dock dormem até o fio falar).

## §8 · Dose 1.0-108 → 1.0-109 — o registro vivo (a interface que o labwc não matava, o seletor de rede de 1 clique, o lock que mapeia e o bus que não multiplica)

> **1.0-109 · Etapa 2 (a diretriz do dono inteira — E181..E187) — o
> registro vivo:** a dose fecha com o pkgrel **109** no MESMO commit da
> última peça de conteúdo (lei E41). **§2.4 O TERMINAL INTELIGENTE
> (E181)**: o fastfetch é DEPENDÊNCIA DURA do elite-system (a instalação
> da dose é a transação do pacman — rodar pacman DENTRO do hook seria
> deadlock no db.lck; a run 46097816510 provou a lição E75.1 de novo: o
> cinto do container do canal veste o pacote), o card nasce MINIMALISTA
> (logo Arch em paleta obsidiana/ciano/roxo, SÓ os módulos que o dono
> lê — o card de 17 módulos de era morre), o guarda triplo cala o card
> em script/pipe/subshell (`[[ $- == *i* ]] && [ -t 1 ]` +
> `ELITE_NO_FETCH`) e os VERBOS em português (`ajuda`/`saude`/
> `atualizar`/`limpar`/`rede`/`jogo`/`monitores`) viajam ao skel e às
> homes vivas pela seção [10] do elite-tune, com a linha única
> "Comandos rápidos" abaixo do retrato. **§2.3 O RÓTULO E OS GRUPOS
> (E182)**: "Trava automática" (16, truncava em "...") vira
> "Auto-suspensão" (14) nas TRÊS faces (menu.xml · menu da barra ·
> craft-idle inteiro), a direita da barra lê-se em BLOCOS (Mídia ·
> Hardware · Sessão pelo divisor sutil de 1px) e o atualizador veste o
> texto HONESTO ("sincronizando repositórios e verificando pacotes") +
> o RESUMO REAL do `pacman -Qu` antes de aplicar. **§2.2 O PLAYER
> REATIVO (E183)**: o pill único `[Ícone Estado] Título — Artista` (o
> botão avulso ⏭ morre), o sinal PARCIAL do PropertiesChanged funde com
> o CACHE da faixa por jogador (`funde_track` — a cura do ícone
> travado em ⏸), o NameOwnerChanged limpa o cache NO INSTANTE e o censo
> oculta o pill NO MESMO evento (< 200ms — a evidência: o pill preso na
> barra com o player fechado), o ícone veste a AÇÃO (▶ pausado · ⏸
> tocando), o scroll troca de faixa com DEBOUNCE de 250ms, o direito
> foca a janela do player, o tooltip em 3 linhas NUNCA fala
> `org.mpris...` (o `nome_amigavel` veste "Brave · Pausado") e o FILTRO
> anti-ruído mata o ping das redes (título genérico WhatsApp/Audio/
> Voice message e faixa curta < 60s com ficha vazia; a preferência é do
> TOCANDO). **§2.1 A ESCADA DE CAMADAS (E184..E186)**: o `MenuCamada`
> novo na fundação `craft-tools` — a janela do menu é UMA superfície
> **Overlay** própria (Layer::Overlay · teclado exclusivo · Esc
> imediato; a guarda do palco `is-active` desce o menu quando outra
> janela toma o teclado; o posicionamento pelas ÂNCORAS + margens no
> MONITOR, centrado no botão que chamou). O MENU DO DIREITO DA DOCK
> (E185): o PopoverMenu de era era FILHO da superfície top — a gaveta
> do craft-apps (a MESMA camada top) cobria o menu inteiro e o grab
> engolia o 1º clique do ícone (as DUAS evidências do dump 1.0-108);
> agora o gesto de CAPTURA na janela da dock fecha o menu SEM reclamar
> a sequência (o ícone recebe o MESMO clique), "Nova janela"/"Fechar"
> descem a gaveta JUNTO (`dismiss_overlays`) e o enterro do popover
> pendurado morre com ele (o botão morto sai SECO — nenhum "still has
> children left"). O CARD DO CALENDÁRIO e o CARDÁPIO DA SESSÃO da
> barra (E186): os MESMOS verbos de sempre na janela Overlay (o ⏻ é
> BOTÃO PURO — o ToggleButton do MenuButton era o réu do quadrado
> branco), os seletores `popover > contents` da folha mestra morrem
> SEPULTADOS e o calendário migra as regras ÍNTEGRO para o
> `#menuwin calendar`; a gaveta do craft-apps é o degrau TOP por
> desenho (a flag `-ovl` do nwg-drawer NUNCA é passada — documentada e
> ancorada; a escada fica: gaveta top · menus Overlay).

> **1.0-109 · Etapa 1 (correções críticas de funcionamento) — o
> registro vivo:** a evidência real do dump 1.0-108 dirigiu a dose
> inteira. **O PICK VESTE A CAMADA**: 24 processos craft-pick presos em
> background (~24 MB cada) e NENHUM menu na tela — o
> GtkApplicationWindow comum não recebe sobreposição nem foco no labwc;
> o pick veste o gtk4-layer-shell (Layer::Overlay ·
> KeyboardMode::Exclusive · centralizado como o calendário da top bar),
> a instância única mora no `elite/craft-pick.pid` (MESMO título =
> toggle que sai limpo com exit 0; OUTRO menu = substituição na hora;
> o comm do /proc decide quem vive — decide_instancia é contrato PURO),
> o ESC sai LIMPO e os CHAMADORES julgam pelo CONTEÚDO (a escolha
> vazia é o cancelamento benigno), e o argv NUNCA mais vai ao parser
> do GLIB (`run_with_args(&[])` — o "Unknown option -T" matava o menu
> na porta do GTK). **O SELETOR DE REDE DE 1 CLIQUE (craft-net)**: o
> esquerdo do ícone de Rede não executava ação nenhuma e o
> nm-connection-editor exige criar perfis — a LEI DA CONEXÃO PRINCIPAL
> desceu para a FUNDAÇÃO (elite-core::rede: a ethernet vence · o par
> (DEVICE, CONNECTION) no last-net.state · a queda é `nmcli device
> disconnect`, NUNCA `ip link set down`) e o craft-net lista as redes
> Wi-Fi próximas com sinal/cadeado/marca ✓, conecta com 1 clique e pede
> a senha em diálogo LIMPO apenas para a protegida sem perfil salvo
> (a entrada "Gerenciador de Rede" mora na grade do craft-apps — a
> paridade com o Bluetooth). **O HYPRLOCK QUE MAPA**: o idle.log do
> dump registrou "lock não nasceu em 15s" porque a flag/chave de
> 1.0-108 era inválida para a versão instalada (o `--immediate` virou
> INTEIRO deprecated no 0.9.7 — sem valor o parser morre; o
> `general:no_fade_in` saiu das chaves válidas no 0.8+) — o juiz agora
> é o `--help` do PRÓPRIO binário instalado (hyprlock_flags audita em
> cada nascimento: --no-fade-in · --immediate-render · --grace 0 com a
> queda honesta para o --immediate bool de 0.6-0.8) e o conf veste SÓ
> chaves válidas em toda a família. **O CHÃO GARANTIDO**: a regra
> polkit 49-elite.rules viaja TAMBÉM como mestre no pacote
> (/usr/local/share/elite/polkit/) com o cinto do elite-post-upgrade
> (ausente nasce com 0644 · divergente renova · igual é no-op — o rig
> do dump seguia sem ela), e o tema de ícones GTK é o que a MÁQUINA
> garante (Adwaita no skel GTK3/GTK4 + a cura_gtk do heal veste a
> AUSÊNCIA no home — o "Fallback Icon Theme (Oxygen)" do journal morre).
> **O BUS QUE NÃO MULTIPLICA**: o bus.cliente 3..7 do dump era um
> ToplevelClient NOVO por clique (round-trip de até 1s na main thread
> do GTK) — a dock conecta o BusClient da fundação UMA vez (a thread
> de fundo entrega o Arc à UI; os verbos viajam send_req
> fire-and-forget com o eco Ack pelo MESMO fio; o snapshot do clique é
> o PUSH do daemon). **O DOCTOR HONESTO PARA O AM4**: o botão físico
> de ligar é ACPI Fixed Hardware (o /proc/acpi/wakeup fica sem
> *enabled com os espúrios desligados — a mesa sã nascia réu) — a
> saúde aceita a mão armada NA TABELA ou o driver do botão NO KERNEL
> (/sys/bus/acpi/drivers/button · /proc/acpi/button/power); o ambiente
> lê o `systemctl --user show-environment` PRIMEIRO (a canônica da
> diretriz) com a propriedade D-Bus de queda. **A FASE 57** veste o
> juízo executivo: a sessão nasce no dbus-run-session com os mestres
> do skel no \$HOME (o swaync dono de org.freedesktop.Notifications
> sem exit status 1, o swayosd com a pele SEM o lamento do CSS), o
> toggle/substituição do pick, o hyprlock VIVO no ext-session-lock-v1
> e o ✓ ambiente/✓ notify contratados onde o juiz existe (o container
> sem systemd de usuário pula HONESTO — o rig real veste).

## §8 · Dose 1.0-107 → 1.0-108 — o registro vivo (o motor, o zero-touch, o polkit e o hardware)

> **1.0-108 · Etapa 1 (motor/infra) — o registro vive no ciclo:** a cura
> do **spin de 95,6% de CPU em idle** (a vaga morta-ADOTADA vivia em
> LIMBO — nasceu, sem filho, backoff vencido — e o `teto_respawn`
> devolvia 0 PARA SEMPRE: `espera_evento(0)` é `poll(2)` com timeout
> ZERO, retorno imediato em laço; o estado `adotada` agora é DECLARADO
> e invisível ao teto — o keepalive de 15s re-acorda o julgamento) e a
> **reconexão da dock** (`bus.cliente 3..24`: o atendente do bus lia
> com `set_read_timeout(500ms)` — o `read_exact` do CORPO mapeia
> timeout para `Truncated` e FATIAVA o quadro sob starvation (o lixo
> de alinhamento seguinte fechava o fio; agora a leitura é `poll(2)`,
> o quadro só é lido com bytes COMPLETOS à espera; a escrita da ficha
> veste teto de 500ms — cliente surdo não congela o lock do bus — e o
> `send_req`/`publish` que morre no meio ENVENENA o fio com shutdown:
> o leitor renasce LIMPO); o **fd morto sai do poll e do chão**
> (POLLERR/POLLHUP/POLLNVAL — poll em fd quebrado é spin por desenho).
> O **ARRANQUE LIMPO** (a diretriz do dono: o berço do frame 0 —
> `dbus-update-activation-environment` com `labwc:wlroots`, swaybg,
> agente polkit com guard `pgrep`, `udiskie --automount --notify
> --no-tray`, craft-fix-keys, cliphist e o orquestrador único; o
> daemon doente de 1.0-107.3 levava o berço junto — NUNCA MAIS; o
> PROIBIDO segue o swaync: o supervisor é o ÚNICO dono da central) —
> a E151 do udiskie FOI REVERTIDA (o par udev oneshot de era
> aposentou com voz na dose). O **ZERO-TOUCH**: o elite-heal-sessao
> nunca mais aborta sob `set -u` (`_sb_vistas` nasce vazio; o
> `_sh/_suid` do post-upgrade nascem na PORTA do loop), a dose
> devolve `~/.cache/elite`, `~/.config/{labwc,swaync,elite}` ao DONO
> (`chown -R uid:gid`), o elite-clean preserva o dono em toda poda
> (`chown --reference`), o swayosd veste `--style` do `$HOME` e o Qt6
> veste o escuro de verdade (`QT_QPA_PLATFORMTHEME=qt6ct` + o esquema
> `elite-dark.conf` Catppuccin-Mocha + Papirus-Dark — o
> "Fallback Icon Theme (Oxygen)" do journal morre). O **POLKIT**:
> `49-elite.rules` (os CINCO motores — elite-dose/elite-update/
> elite-clean/elite-acpi-wakeup/craft-rollback — sem senha para o
> wheel ATIVO, caminho EXATO) e a GUARDA do pkexec órfão no
> craft-update/craft-clean (HUP/INT/TERM mata o filho — o diálogo
> branco não fica mais travado). O **HARDWARE**: a LEI PURA do
> `/proc/acpi/wakeup` (TODO `*enabled` fora da allowlist universal
> `PWRB/SLPB/PBTN/PS2K/LID` dorme — GP12/GP13/SWUS/SWDS/XHC*/PTXH e
> QUALQUER nome novo; o PS2K ausente do hardware é pulo, nunca erro;
> uma lei só: elite-acpi-wakeup + craft-wake-guard + craft-doctor), o
> doctor lê a PROPRIEDADE `Environment` (com `systemctl --user
> show-environment` de queda) e a saúde do despertar exige PELO MENOS
> UMA fonte do dono armada (o desktop USB-only sem PS2K/LID não é
> réu). O pkgrel 108 veste a DOSE COMPLETA (Etapa 2 — a camada visual:
> lei E41, conteúdo e número no MESMO commit).
>
> **1.0-108 · Etapa 2 (camada visual) — o registro vive no ciclo:** a
> cura da perícia do rig na INTERFACE: o **SELETOR QUE O LABWC NÃO
> MATA** (as QUATRO formas do `-T`/`--title` no parser — a flag
> inválida é ERRO NOMEADO + `exit 2` ANTES de qualquer GTK: zero nos
> 22 processos presos de ~530 MB — e a GUARDA DE FOCO: o
> `notify::is-active = false` do PRIMEIRO FRAME do GTK4 é CORTESIA — a
> janela só cai com foco REAL (`ja_teve_foco`) + carência de 300ms;
> o ESC segue imediato), a **GAVETA ÚNICA** (o botão Aplicativos abre
> o `craft-apps` — a MESMA porta da tecla Windows — e o calendário
> abre EXCLUSIVAMENTE no clique: o `EventControllerMotion` de era morre
> inteiro), os **ATALHOS RÁPIDOS no menu da barra** (Modo de jogo ·
> Trava automática · Monitores/120 Hz · Atualizar · Limpar ·
> Snapshots/Rollback + Bloquear/Suspender/Reiniciar/Desligar/
> Encerrar), a **LEI DA CONEXÃO PRINCIPAL** (o direito da rede: a
> ethernet VENCE, o par `(DEVICE, CONNECTION)` vive no
> `${XDG_RUNTIME_DIR}/elite/last-net.state`, a queda é `nmcli device
> disconnect` — NUNCA `ip link set down` — e a volta é `ip link up` +
> `managed yes` + `connection up`/`device connect`; o `nmcli
> networking` de era NÃO EXISTE mais na casa), a **PARIDADE COM O
> BLUETOOTH** (o override do `nm-connection-editor` VISÍVEL na grade do
> craft-apps — o .desktop upstream nasce escondido), o **LOCK
> INSTANTÂNEO** (`hyprlock --immediate` + `no_fade_in` + o wallpaper
> ESTÁTICO SEM passada lenta antes do map — o blur cache veste SÓ
> fresco, o ffmpeg renasce DESAPEGADO em setsid), o **CRAFT-SUSPEND**
> (o lock MAPEADO antes do `systemctl suspend` — hyprlock vivo +
> assento de 400ms, teto 3s) e o **CRAFT-LOGOUT** (o encerrar
> ORDEIRO: daemon → superfícies → agentes, cada um com o PRÓPRIO
> SIGTERM, o fóssil do /run varrido ANTES do `labwc --exit`). A fase
> **57** da porteira veste o SMOKE REAL dos binários COMPILADOS
> (`target/release/`: o `--help` exit 0 instantâneo, a flag inválida
> exit 2 em <1s SEM processo vivo, o `elite-daemon session` com CPU
> <5% medida no `/proc` após 3s de idle, os menus abrindo/fechando no
> `WLR_BACKENDS=headless` e o `craft-doctor`; o `tests.yml` veste o
> toolchain do juízo — gtk4+layer-shell+labwc).

## §8 · Dose 1.0-106 → 1.0-107 — o registro vivo (a matriz, o sono e a consolidação)

> **1.0-107.3 — o registro do ciclo da auditoria total** vive em
> `docs/archive/releases/1.0-107.3.md`: a perícia do conjunto FINAL de pacotes da
> ISO (234 simulados byte a byte: 4 redundâncias colhidas — o pavucontrol
> duplicando o pwvucontrol, o pulsemixer TUI sem chamador, o
> network-manager-applet que a higiene tirava dos rigs enquanto a ISO
> nascia com ele, o xf86-input-libinput órfão da E151 — e 1 lacuna: o
> xdg-desktop-portal-gtk, o backend FileChooser dos apps Flatpak), as
> lógicas de borda endurecidas (o MUDO REAL do AudioState — o `mute` do
> pactl; o RECENSO da reconexão BT pós-resume — `vale_recenso`), o
> CEMITÉRIO DE CSS (12 regras fantasmas da E147/E149 + a grade morta do
> swaync) e o GATE DE SHELLCHECK vestindo a casa inteira (a família
> elite-* e os hooks de system-sleep entram no juiz — a mesma lei do
> gate que não via o que julgava).

> **1.0-107.2 — o registro do ciclo da filosofia ao extremo** vive em
> `docs/archive/releases/1.0-107.2.md`: o supervisor EVENTO puro (self-pipe
> SIGCHLD + vigia inotify), o teto do `bars.log` (256 KiB), o allowlist
> ACPI UNIVERSAL (`PWRB`/`SLPB`/`PBTN`/`PS2K`/`LID` armados no boot), o
> **craft-doctor** (o diagnóstico em 1 comando, <50ms — o elo é symlink
> do `elite-daemon`, o argv0 decide a porta; a caça dele nomeou e curou O
> GUARDA DO BUS: o `liga_bus` de era corria ANTES do flock da sessão e a
> 2ª instância matava o socket do dono PELO PATH — agora o `guarda_bus`
> julga o lock antes do bind, autoridade no flock do `supervisa`) e o
> cache máximo do Cargo
> na esteira (registry/git junto do target, `CARGO_HOME` do container
> no repo montado; a promessa E103.1 do gatilho `branches: [main]`
> vestida de verdade).

- **A matriz de hardware é contrato vivo:** `tests/hardware/run.sh` +
  a fase 55 da porteira (`tests/phases/55-hardware.sh`) simulam os 6
  perfis reais (2 de entrada, 2 intermediários, 2 high-end — um deles é
  o rig do dono) num sandbox de root falso (`unshare -rm` + bind mounts
  + stubs no PATH; seams da casa `ELITE_ACPI_WAKEUP`/`ELITE_RANDR`) e
  validam BYTE A BYTE, dose 2× idempotente, o que cada hardware recebe:
  `mem_sleep_default=deep` só quando o `/sys/power/mem_sleep` lista,
  snapper/grub-btrfsd só no btrfs (ext4 colhe), `elite-sensors.conf`
  só com o chip que PROVOU hwmon, `coolercontrol` com
  `liquidctl_integration = false` sem o pacote, e o recover de displays
  por saída com o modo persistido. O mapa canônico:
  `docs/ARCHITECTURE.md`.
- **O sono S3:** `mem_sleep_default=deep` (hardware-aware, 1×) +
  `elite-acpi-wakeup` (1.0-107: desarma a FAMÍLIA INTEIRA por padrão —
  `XHC*`/`PTXH`/`GPP*`/`GP[0-9]*`/`X1*`; o allowlist da mão do dono é
  `PWRB`/`SLPB`/`PBTN`/`PS2K`/`LID` — **1.0-107.2: o UNIVERSAL** de
  desktop E notebook em qualquer placa AMD/Intel, ARMADO no boot pelo
  cinto: o firmware que entrega o botão dormindo de fábrica não rouba
  o despertar do dono; idempotente) + `craft-wake-guard` veste a MESMA
  lei (TODO o USB dorme — a exceção de teclado de era morreu com o
  dongle 2.4G fingidor) + `craft-display recover` em 4 gatilhos (daemon,
  `craft-lock`, hook de sistema, `craft-vigil`) com guard de 10s = um
  dono por veredito. 1.0-107: a sequência do sono é LEI (hyprlock
  MAPEADO antes do `wlopm --off`; o retorno com backoff de 800ms do
  link antes do recover).
- **A espera é EVENTO puro do kernel (1.0-107.2):** o supervisor de era
  acordava 1×/s para adivinhar — o loop agora dorme em `poll(2)` com o
  **self-pipe do SIGCHLD** (um filho que morre toca a campainha no
  instante) + a **vigia inotify** do socket do compositor + o teto do
  respawn (o backoff restante da vaga morta) e o keepalive HONESTO de
  15s da adoção (nomeado no KEEPALIVE_MS) — zero tick, custo −93%.
- **O modo de jogo é MANUAL (1.0-107):** o watcher de `/proc` morreu
  INTEIRO (no craft-game E no elite-daemon — o daemon é LIVRE de
  varredura de processos); o manual prende `systemd-inhibit
  --what=idle:sleep` no grupo do holder e o pill acende pelo
  `bus.sock` no mesmo clique. A vigília honra `idle`/`sleep` block do
  logind (a diretriz 1.0-107 §7).
- **O `swaync` MORREU na 1.0-106 e VOLTOU CURADO na 1.0-107** (a ordem
  nova do dono: a central volta SEM o crash-loop da era): o unit do
  systemd --user é MASCARADO globalmente (`/etc/systemd/user/swaync.service`
  → `/dev/null` — o `start-limit-hit` morre sem gatilho), o SUPERVISOR da
  sessão é o dono ÚNICO do processo (vaga supervisionada, gate pelo nome
  `org.freedesktop.Notifications`, lançamento EXPLÍCITO `-c`/`-s` nos
  arquivos do `$HOME` — o `style.css` EXISTE, o `COULD NOT FIND CSS
  FILE!` não renasce) e os mestres viajam no pacote (`craft-rice` entrega
  na ausência, `sync_skel` cobre o rig vivo). O relógio segue
  hora/calendário (ZERO D-Bus de notificações no clique).
- **O seletor de rede e o `craft-pick`:** o esquerdo do módulo de rede
  abre o seletor nativo GTK4 (toggles Wi-Fi/Ethernet + redes ao alcance
  + conexão em 1 clique pelo `nmcli`), o meio abre o
  `nm-connection-editor`, o direito liga/desliga a conexão ativa; menus
  de escolha da casa são `craft-pick` (a gramática dmenu em GTK4 na
  folha mestra).
- **O tema SDDM `elite` é 100% pt_BR** (`/usr/share/sddm/themes/elite`,
  QML puro, zero binário no repo), fixado por
  `/etc/sddm.conf.d/elite.conf` (`Current=elite` +
  `CursorTheme=Bibata`).

*Casa archcraft-elite · Constituição ratificada pelo dono em 2026-11-20 ·
Fonte da verdade dos dados: `docs/gestao/PROTOCOL.md` (protocolo das 4
tarefas) · Memória que sobrevive ao reset: os diários de `docs/gestao/` ·
Supremacia: este arquivo.*
