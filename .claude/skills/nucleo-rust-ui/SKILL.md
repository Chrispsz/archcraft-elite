# SKILL · Núcleo Rust UI (bus.sock, MPRIS, Wayland, zero-polling)

> Regras do motor Rust da casa: `elite-daemon`, `craft-bar-rs`,
> `craft-dock-rs`. A UI veste o que o daemon publica — nunca o contrário.

## O barramento (`bus.sock`)

- Caminho único: `/run/user/$UID/elite/bus.sock` (o contrato do
  `elite-core`); quadros com teto `FRAME_MAX`; protocolo de linhas.
- **Estado mora no daemon**; superfícies GTK4 são finas, orientadas a
  push: quem manda é `BusMsg`/`BusReq`, quem veste é a barra/dock.
- Toda publicação é por EVENTO (sinal D-Bus, protocolo Wayland, mudança
  real de valor) — eco do mesmo valor é silêncio (a lição do "loop
  perfeito": Snapshot → boas_vindas → Workspace → Snapshot = tempestade
  de CPU; o RESSYNC só veste na MUDANÇA REAL da mesa).

## MPRIS (lei da pílula)

- **NUNCA ocultar o player ao pausar/despausar**: alterna só o botão
  Play/Pause (`Playing` ↔ `Paused`), a pílula fica.
- **NUNCA ocultar ao clicar Previous na 1ª faixa** (player ignora o
  comando, sem mudança de metadados = silêncio).
- Só oculta quando o serviço `org.mpris.MediaPlayer2.*` **encerra**
  (`NameOwnerChanged` sem dono) ou entra em `Stopped` **sem mídia
  carregada** (sem ficha — nem no cache).
- Campo vazio do D-Bus (`xesam:title: ""` de transição) é informação
  AUSENTE: o cache fala, o `mapa` não mata a ficha. Leitura que falha
  (proxy/GetAll) = estado **Opaco** — conserva o de sempre, nomeia o
  réu no papel.

## Wayland

- `foreign-toplevel` para o censo de janelas; o canônico da dock
  (`sock::canon`) casa `app_id` vivo ↔ `.desktop` (exato/stem/near/
  `key_mapped`/índice) — o par `brave-origin` ↔ `brave-browser.desktop`
  precisa casar nas DUAS direções, inclusive ao voltar das mesas 2/3/4→1.
- Clique em ícone da dock com janela viva = **focar a existente**
  (nunca nova instância).
- Ancoragem de popovers GTK4 layer-shell: **uma posição só, ANTES do
  map** (posicionar após `show()` re-configura a vivo e pisa); sem
  geometria → colchão na BASE perto da janela mãe — **nunca o centro**.

## Gramática de 3 gestos (única na casa)

Clique esquerdo (ação primária/GUI) · clique direito (toggle/segunda
porta) · scroll (alternância de estado/valor). Nenhum assento inventa
gesto novo — a consistência é o design.

## Zero-polling (regra de ferro)

Nada de timers periódicos: `epoll`, `inotify` (procfs/sysfs), sinais
`zbus`, eventos do compositor. Se precisar de um "refresh", o evento
chega — não se pergunta. Idle medido: `0,0%` CPU.

## Modo de Jogo

Estado puro no daemon + toast `swaync` (zero janela/binário); o assento
na barra acende **só com a verdade do motor** (nada de flip otimista);
um único glifo (sem badge quadrado sobreposto).
