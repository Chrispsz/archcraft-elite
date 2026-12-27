# CHANGES — Elite Edition vs. Archcraft upstream

Todo delta é aplicado pelo `scripts/apply-overlay.sh` em cima do clone fresco
do profile oficial. Nada é deletado do upstream — pacotes removidos são
**comentados** no `packages.x86_64`; arquivos Elite são sobrepostos.

## 🗺️ Visão por versão

- **1.0-180.0 (v180.0)**: O FECHAMENTO DA VERSÃO — o **`elite-mega-audit.sh` v180-mega-1.2 NASCE NO REPO** (`scripts/`) com as **CINCO CURAS** provadas pelas rodadas 205754/210017: **(1) a ceifa do stale** — o `pos` limpa `testes-ao-vivo/` inteiro (gaveta/mesa/tooltip/crops/results.tsv) ANTES de coletar, a rodada nova nasce limpa (em 210017 o `gaveta-metricas.txt` carregava a 205754); **(2) o gate do processo** — toda foto da gaveta espera o `pgrep -x nwg-drawer` (até 10s), a gaveta que não nasce vira FALHA honesta e nunca mais um OK cego fotografando o terminal `foot` (`gaveta-02-proc.txt` vazio + diff 4.06%); **(3) a janela-sonda do isolamento** — o T5 planta um `foot -T elite-sonda-mesa` na mesa 1, exige presença ≥ 1 (doctor), SHA distinto entre `mesa-1.png`/`mesa-2.png` e doctor diferente, com PULADO honesto quando as duas mesas estão vazias ou os hashes empatam com tela coberta (o `dock_diff=0.00%` do vazio nunca mais prova isolamento); **(4) o `keyring-fix-gate` julgado pelo `systemctl cat`** — o `systemctl show -p ConditionPathExists --value` retorna VAZIO com múltiplas diretivas Condition (a FALHA falsa da 210017 com o gate ARMADO: selo em pé + `ConditionResult=no`); **(5) o Secret Service diferenciado** — dono REAL (PID no busctl) ≠ `(activatable)`, com o probe `org.freedesktop.DBus.Peer.Ping` no `--assistido` provando a ativação sob demanda (o journal mostra `systemd --user: Listening on GNOME Keyring daemon` — o daemon é socket-activated por desenho; o base64 fallback do safeStorage do Hydra é o cofre de login TRANCADO sob autologin, decisão do dono, não bug do OS). **Auditoria das evidências com veredito "nada a mudar"**: o isolamento de mesa v179 CONFIRMADO no código (`presenca_apos_troca_de` com a TAG por autoridade + `na_mesa_viva` da dock: protocolo > minimizada-tag > tag — a prova era metodológica, não do código); o `nwg-drawer -k` (motor 205754: abriu, recebeu "term", encerrou no A-Tab) PRESERVADO; os tooltips 210017 (rede/gamemode/sessão, fill 0.98) PRESERVADOS; os warnings `dbus-broker-launch` (swaync/Thunar/Tumbler com .service de nome divergente) e o `lxqt-policykit-agent` RegisterAppID são quirks upstream inofensivas — o polkit segue no ar pelo doctor; o CI `52019936109` (E0308 `workspace.rs:523`) e o `51990690687` (E0599 `ui.rs:2270`) mortos no `2059db1` (runs verdes 52020406742/77); a nota de ambiente `hydra-plus.desktop` apontando 4.15.1 com AppImage 4.15.2 é drift do HOME do dono (fora do OS). **Checklist pós-reboot + MANIFESTO + SHA256SUMS + tar.gz nativos do script** (o pacote da auditoria nasce com a prova criptográfica da rodada). ZERO hardcode de hardware (a lei segue: universal, AMD/NVIDIA/Intel, notebook e desktop). Ver `docs/releases/1.0-180.0.md`.
- **1.0-179.0 (v179.0)**: O FECHAMENTO DA AUDITORIA-178 + A HIGIENE DO CICLO — **A ÚNICA FALHA DO MANIFESTO MORRE** (o `alttab-overlay-preso`: a crença de v178 de que o keyboard EXCLUSIVE do nwg-drawer era hardcoded estava ERRADA — o upstream tem a flag `-k` (keyboard on-demand) desde antes da v0.5.0 e o Arch entrega o 0.7.6-2; o labwc 0.20.3 honra on-demand processando os binds do compositor ANTES de entregar a tecla ao cliente focado: o `craft-apps` veste o `-k` e o Alt+Tab CHEGA ao labwc com a gaveta aberta — o NextWindow veste e o `elite-daemon overlays` acorda o `fecha_overlays_da_casa`; ESC e busca digitando seguem vivos — on-demand na camada top ganha foco no map); **O ISOLAMENTO POR MESA VOLTA A SER VERDADE** (a prova da SECAO 17: "6 na presença ativa" na mesa 1 E na mesa 2 — o labwc 0.20.3 NÃO emite o `output_leave` das janelas da mesa antiga na troca de viewport e a presença F11 ficava `Some(true)` para janela de outra mesa para sempre; a varredura v179 no `define()` — TODO caminho que muda a corrente passa por ele: a TAG é a autoridade na troca, janela taggeada fora da mesa nova perde as entradas e publica `Some(false)`; doctor/dock/pílula voltam a contar a verdade e o guard do toggle da dock (v169) volta a viajar para a janela em vez de minimizar); **OS TOOLTIPS ENXUTOS** (o bbox do tooltip da sessão media 880px de largura — linha única de 80 chars; o mapa da rede tinha 88: sessão/rede/gamemode vestem duas linhas curtas, título na cara); **A HIGIENE DO CICLO** (o `elite-sweep` colhe `.pacsave`/`.pacnew` órfãos de pacotes removidos — dono-ciente pelo `pacman -Qo` do caminho-base, o drift de pacote vivo é do dono — e o staging velho do `[elite-local]` por `vercmp`, só o elite-system mais VELHO que o instalado sai, o db do file:// fica íntegro; o `elite-post-upgrade` veste a `v179_higiene_ciclo`: teto de 3 backups `.bak-elite-*` mais recentes por alvo — a assinatura da casa, backup de terceiro intocado — e rotação dos logs `~/.cache/elite/*.log` na cauda de 256KB in-place, sem python pela lei E35.1; o `elite-keyring-fix` ganha o GATE DE APOSENTADORIA: o selo `/var/lib/elite/keyring-saudavel` nasce do `craft-fix-keys` na prova de saúde e o serviço NEM NASCE com ele em pé, a re-armação é da transação — o `elite-post-transaction` derruba o selo quando o gnupg fica mais novo). **Kernel panic do rig (RIP `0xffffffebad2fc520` em `rcu_core`/pressure-vessel/lavd)**: a dose NÃO trava por hipótese não confirmada de hardware — o `scx-lavd` segue opt-in pelo menu do `elite-tune` (1.0-93, `ConditionPathExists=/sys/kernel/sched_ext`), o gamemode segue na postura honesta v178 (`desiredgov=powersave` na fonte, polkit de cinto) e ZERO hardcode de hardware entra na fábrica: nada de PBO, offset de tensão ou quirk de Ryzen 5 5600/RX 7600/A520M — tudo universal (AMD, NVIDIA, Intel, notebook e desktop). Ver `docs/releases/1.0-179.0.md`.
- **1.0-178.0 (v178.0)**: a rodada da AUDITORIA-178 — **A PONTE VIVA DA DOCK** (o `registra_estado` que NUNCA foi chamado: TODO quadro do bus caía no `ESTADO_UI` None — pins sem pontinho, zero separador, zero app aberto com o daemon reportando as janelas ao lado; um registro e o fio inteiro volta a vestir, com o contrato da bancada no fio — firefox + 2× foot sem `StartupWMClass` + o wdisplays não-fixado); **O FECHO UNIVERSAL DOS OVERLAYS** completa a lista (`fecha_overlays_da_casa`: a gaveta E os cards do `craft-portal-chooser` E o painel do swaync descem na ativação de toplevel e no verbo `elite-daemon overlays`; a limitação honesta do teclado EXCLUSIVE do nwg-drawer documentada no craft-apps — o A-Tab não chega ao labwc com a gaveta aberta); **A LUA DO DND para de virar o estado** (o `-d` de v177 era o `--toggle-dnd` do swaync 0.12.7: a barra alternava o Não Perturbe sozinha a cada 30s — o `-D` é o GET, a assinatura `-s` de add/close acorda a lua por evento e o belt cobre o toggle do painel); o painel do swaync veste o horário absoluto (o `Now`/`mins ago` é inglês hardcoded), a lista plana, a banda de foco do primeiro card morta e o Limpar/switch acabados; **o W-S-n sai do rc.xml** (sem atalho de teclado para a central — o clique direito do relógio é a porta única) e a **migração `v178_migra_drift`** veste nos rigs o que a v177 mudou nos mestres sem migração (W-A-p · padding 12 · menu.xml · fóssil brave-origin do dock-pins · guard do keyring esperando o PAM · knots do swaync); o `desiredgov=powersave` cala o cpugovctl do gamemoded NA FONTE (o 'Not authorized' do journal morre; o polkit segue de cinto); o coredump 34381 do craft-dump é o SIGPIPE de era já curado na v175. Ver `docs/releases/1.0-178.0.md`.
- **1.0-175.0 (v175.0)**: a faxina forense do DUMP-COMPLETO-174 — o `goverlay` sai da fábrica (ISO-only, nunca chegou aos rigs; a GUI da casa é o `elite-mangohud`); o provisionador do gamemode.ini veste `renice=0` (o mestre de sempre — a voz e o cinto de chaves alinhados); o craft-dump morre pelo SIGPIPE do Unix em vez do SIGABRT do pânico de stdout; o ouvidor `pactl subscribe` desce com a sessão (o left-over do cgroup morre — `KillMode=process` intacto); e a migração `v175_portal_sem_gsr` colhe o comentário morto do gravador do config vivo do portal (o cabeçalho veste o mestre, as chaves do dono seguem byte a byte). Ver `docs/releases/1.0-175.0.md`.
- **1.0-174.0 (v174.0)**: Sessão e Energia passam a compartilhar o cartão do botão ⏻, com cinco ações imediatas e somente os tempos de Bloqueio e Suspender; o timer DPMS/Tela foi removido e configurações antigas `OFF_MIN` são ignoradas. O menu do desktop não duplica Projeção nem Sessão, áudio abre o `pwvucontrol`, e a limpeza segura cobre também caches temporários do Chromium/Chrome sem tocar nos perfis.
- **1.0-173.0 (v173.0)**: dock isolada pela mesa ativa, com indicador visível `Mesa n/total`, pins globais e ciclo/indicadores limitados às janelas da mesa corrente; scroll continua trocando mesa pelo `DeskStep`; clique/lançamento na dock e todo evento `activated` fecham overlays cruzados. A aprendizagem da mesa continua somente na transição real de foco; binds `NextWindow`/`PreviousWindow` intactos. Ver `docs/releases/1.0-173.0.md`.
- **1.0-170.5 (v170.5)**: A ESTABILIZAÇÃO DO DUMP PÓS-170.4 — as causas raiz confirmadas no código ANTES de cada cura (a regra de ouro do dono: nada de flag/chave chutada onde o man e o /usr/share/gamemode não existem localmente); **P0.1 O UNINHIBIT VESTE O NOME DA SPEC** (o introspect do dump fotografou `.Uninhibit` com o i minúsculo — o zbus deriva o nome D-Bus do fn Rust e TODO chamador da spec fala UnInhibit com o I MAIÚSCULO: o gamemoded (8 ciclos 18:58:00-05) e o xdg-desktop-portal-gtk (19:32→21:27 CONTÍNUO) levavam UnknownMethod e o cookie NUNCA descia — a vigília respeitava um lock que não existia mais; `#[zbus(name = "UnInhibit")]` no método + `/ScreenSaver` servido ao lado do `/org/freedesktop/ScreenSaver`); **P0.2 O $$h ESCAPADO NO RUN DO UACCESS** (o systemd-udevd 262 RECUSOU a regra INTEIRA — `char 63: invalid substitution type` — o $h do loop sh vivia cru no valor do RUN e o udev só fala substituições conhecidas: ZERO uaccess nos joysticks; a cura veste `do if [ -e "$$h" ]; then udevadm test-builtin uaccess "$$h"; fi; done` e a porteira ganha o SCANNER do $ cru nas 8 regras da casa — o craft-dump-rs ganha `run_dolar_suspeito` com a coluna 1-based que o journal fala); **P0.3 O PORTAL VESTE DMENU** (o journal fotografia o `default` correndo a corrente queimada wofi→rofi→mew via /bin/sh 19:02:07/19:02:17 — o chooser_cmd NUNCA é lido no default; o dmenu é quem alimenta a stdin e lê a stdout: skel + nascimento F33 + migração `v1705_portal_dmenu /home` grep-gated com backup único + o probe exigindo o PAR dmenu+cmd); **P0.4 A CERCA DO GAMEMODE E DO GAMEPAD** (com desiredgov AUSENTE o default de fábrica performance ficou vivo: 8 ciclos de cpugovctl em 5s brigando com o elite-power e o EPP PRESO em performance — o amd-pstate-epp veste o EPP junto do governor a cada troca; cura em duas vozes: `disable_splitlock=1` no mestre + governor-helper/procsys-helper FORA do polkit — sem a liberação o pkexec recusa e o sysfs fica de UM dono só; e a CERCA DO GAMEPAD no le_cabo: o Pro Controller nasce nó Battery scope Device no power_supply e a regra udev chamava `elite-daemon cabo` NELE — o desktop sem Mains vestia economia/bateria INDEVIDO; só scope System ou BAT* decide o chassi e a bateria carregando/cheia é tomada; o modo bateria do elite-power confirmado INTACTO no case do set legado e o uso ganha o bateria); **P0.5 O CENSO DO SWITCH TOLERA O RECUO** (a âncora `^Enabled:` nunca casava o `  Enabled: yes` com DOIS espaços que o wlr-randr de hoje emite — o CENSO nascia vazio e o menu de projeção gritava "nenhuma tela ligada" com o DP-2 aceso a 144Hz 13× no dia 21 e 3× no dia 22; o craft-display de sempre usa /Enabled:/ SEM âncora e os caminhos apply/recover FUNCIONAVAM — a mesma tolerância veste; a fase 62 extrai a função DO SCRIPT DE PRODUÇÃO e prova com a saída REAL do dump DP-2+HDMI-A-1); **P1.6 A JANELA ENUMERADA ENTRA NO ANEL MRU** (o windows_mru iterava SÓ o anel e o anel só recebia quem FOCA — janela nunca focada (arranque, outra mesa, XWayland, o foobar do Wine) morava na HashMap mas NUNCA saía no bus: pin sem bolinha, dinâmico ausente, restart da dock esvaziava a pílula; a cura veste a cauda no E::Toplevel com dedup e o foco segue no topo; o pin Wine veste o .exe do Exec em vez do lançador genérico que casaria qualquer janela Wine); **P1.8 O PROTOCOLO DO CARTÃO VESTE A CAIXA DA SHELL** (a perícia do TRACE: o card imprimia "Bloqueio 1" e o case do craft-idle só casa minúsculos — o *) silencioso descartava a escolha, o conf nunca mudava e a marca ativa nunca andava; a POSIÇÃO da keynav nasce onde o ATIVO mora, o teclado veste Exclusive na folha viva (o responde veste None ANTES do close — o alerta do 1/5 intacto) e o CINTO DO IS-ACTIVE fecha o clique-fora por cima do pano; a "barra de pesquisa" relatada NÃO existe no cartão — nota honesta no release); **P1 A COLETA NOMEADA E OS DRIFTS** (o resume() do áudio nomeia as DUAS saídas silenciosas de era — o sleep-save sem resume do dump ganha veredito no papel; o GPARTED SAI do APPS_DENY — o ciclo sombra-remove→re-esconde escondia o app a cada abertura da gaveta e a migração v170.1 aceita QUALQUER fonte; o skel do lock veste o MESTRE por `v1705_skel_lock` — o fóssil v1.7 da ISO morre sem pacman tocar /etc/skel; o pacote veste root:polkitd nas regras e o elite-sensors.conf SAI do rastreamento estático (o arquivo é GERADO pela sonda); o craft-dump ganha as caudas display/audio/idle/lock + o cgls do daemon + o juízo do $ cru; o comentário do sleep-report fala a lei INTEIRA com a isenção kbd_pci); **P1 SEM MUDANÇA COM PERÍCIA FECHADA** (o GattProfile1.Release negado é interação bluez×dbus-broker de terceiros — ZERO policy da casa toca MIDI; o SwayOSD LibInput waiting é ruído benigno de arranque; o pós-upgrade já é idempotente por construção — pacman -Qq guard no -S e no -Rns + a fronteira do db.lck; o scx.pacnew/pacsave e o sysctl são report-only; o SIGSEGV Firefox/Hydra fica sem workaround com protocolo de memória na bancada); **o carimbo 170.4→170.5** (lei E41 — a DECIMAL do testing; crates 1.0.170 mantidas), porteira GO 4022 · 0 falhas · 3 pulos (o GO local 3957 · 46 pulos era o mesmo veredito sem a fundação compilada — a Suíte executou o clippy --workspace -D warnings limpo e o cargo test --workspace com 407 contratos reais 0 falhas; o Canal construiu o elite-system 1.0-170.5, o smoke de runtime fechou 20 ok · 0 falhas e a dose pousou na prerelease testing — o caminho até o verde nomeou DOIS réus pelo log da própria run: o E0507 do move out do índice no teste do run_dolar_suspeito e o assert da linha do fixture — o gate do aviso de build agora NOMEIA o texto das linhas warning)
- **1.0-170.4 (v170.4)**: A DOSE DOS POPOVERS NATIVOS, DOS DOIS ARREMATES E DO TECLADO QUE SOLTA O PALCO — **OS QUATRO MENUS RÁPIDOS VESTEM A FOLHA NATIVA** (Energia/Suspensão do craft-idle, Sessão/Power do elite-select power, Projeção do craft-display-switch e Saída de Áudio do elite-select audio-out deixam o buscador de era — o craft-pick/--pauta com barra de busca, contador 0/N, texto tutorial e o scroll que escondia opções fixas — e vestem o novo `craft-portal-chooser --popover lista|energia`: card Overlay ANCORADO à top bar pela âncora única no Edge::Top (o layer-shell centra no eixo livre e o exclusive-zone default 0 posiciona relativo às zonas — a barra de 28px empurra o card para baixo, rente à barra com o respiro de 3px), o pano da camada Top apanhando o clique-fora no instante (a escola v169), instância única pelo pidfile `elite/craft-popover.pid` (mesmo título vivo = toggle que sai 0 sem janela), Esc fecha sem alterar nada (exit 1 de contrato), o foco inicial cai no item ATIVO e o teclado SOLTA o palco no fecho (KeyboardMode::None ANTES do close — o alerta do Prompt 1/5 curado na fonte)); **O CARTÃO DE ENERGIA É O CARTÃO ÚNICO DA DIRETRIZ** (Tela [1m 5m 10m 15m 30m ∞] · Bloqueio [1m 5m 10m 15m 30m ∞] · Suspender [10m 20m 30m 60m ∞] + o interruptor Manter acordado + o rodapé Bloquear·Suspender·Sessão; CADA gesto responde UMA linha de protocolo (`tela 10` · `bloqueio 0` · `suspender 30` · `manter on|off` · `acao bloquear|suspender|sessao`) e o processo MORRE nele — um gesto = uma mudança gravada NA HORA pelo craft-idle (elite-daemon idle no mesmo instante); a keynav é LEI explícita: ↑/↓/Tab troca linha, ←/→ muda valor, a grade de foco é código; o MANTER mora no papel: ligar SALVA os degraus da vez em PREV_OFF_MIN/PREV_LOCK_MIN/PREV_SUSPEND_MIN e veste 0/0/0 + MANTER=1, desligar RESTAURA (a fábrica 5/5/20 cobre papel ausente; o status narra com a cerceta ✓; o CLI de sempre INTACTO — a porta direta de UM degrau veste MANTER=0 e o papel fica VERDADE; sem seletor no chão o menu veste o cycle de sempre)); **A PALETA DA DIRETRIZ POR @define-color** (superfície #181825 translúcida + borda #262637 vestem os tokens novos elite-popover-surface/elite-popover-border, raio 20px, acento #a855f7, texto #f8fafc/#cdd6f4/#a9a3c2, perigo #f38ba8 nas escolhas destrutivas da folha — o Desligar/Reiniciar lê-se vermelho antes do clique, fonte Iosevka Nerd Font com o fallback da casa e EXCLUSIVAMENTE ícones -symbolic monocromáticos; a R1 segue viva: só @define-color define, só @elite-* consome); **OS BUSCADORES FICAM SÓ NO TRABALHO DE FILTRAR** (craft-pick/--pauta vivos nos buscadores de verdade, SEM o texto tutorial: o placeholder "Digite para filtrar — Enter escolhe, Esc cancela"/"...compartilha..." morre e veste "Digite para filtrar" — os contratos dos gestos são da casa, não se ensinam no campo); **A BARRA NUNCA QUER O TECLADO** (o OnDemand ETERNO da craft-bar-rs era o OnDemand PRESO fora de menu aberto — um clique na faixa tomava o palco e o Backspace morria nas janelas de fundo; os cardápios são superfícies PRÓPRIAS com o OnDemand delas, a faixa ociosa veste None ETERNO — a barra é ponteiro puro); **ARREMATE A — O GUARD IF-FI NO RUN DO UACCESS** (o `[ -e "$h" ] && udevadm ...` do loop v170.3 devolvia exit 1 espúrio do /bin/sh quando o glob não casa irmão hidraw nenhum — o sh termina com o status do comando NÃO executado e o udevd registra o RUN como falho em TODO joystick sem irmão; o guard `do if [ -e "$h" ]; then udevadm test-builtin uaccess "$h"; fi; done` executa ZERO comandos e termina 0 — o journal do udevd fica limpo); **ARREMATE B — A COLHEITA DO LOGOUT É DO UID DA SESSÃO** (o pgrep/pkill CRU enxergava o /proc INTEIRO — o firefox/root da tty vizinha fazia o laço esperar os 4s de teto por um processo que a mão do dono nunca podia matar (EPERM calado no TERM e no KILL); a cerca `-u "$_uid"` veste os DOIS lados do encerra() — quem não é do UID não é visto nem sinalado); **A PERÍCIA DO CICLO FECHOU TRÊS RUÍDOS UNIVERSAIS** (o elite-select da v170.3 embarcou TRÊS cópias coladas da função sink_vivo — em shell a ÚLTIMA definida vence, o comportamento nunca mentiu, o papel carregava o ruído: a cura veste UMA definição; o texto de ajuda do craft-display-switch recuperou o `[m` perdido de dose anterior; o mapa do craft-help deixou de mentir sobre o craft-idle de era e sobre o W-p; os fixtures de teste trocaram o usuário de exemplo por nome neutro — zero /home/chris no tree); **o carimbo 170.3→170.4** (lei E41 — a DECIMAL do testing; crates 1.0.170 mantidas), porteira GO 3996 · 0 falhas · 3 pulos (o GO local 3931 · 46 pulos era o mesmo veredito sem a fundação compilada — a Suíte executou o clippy --workspace -D warnings limpo e o cargo test --workspace com 401 contratos reais 0 falhas; o Canal construiu o elite-system 1.0-170.4, o smoke de runtime fechou 20 ok · 0 falhas e a dose pousou na prerelease testing)
- **1.0-170.3 (v170.3)**: A DOSE DO BT/UDEV, DO DESTINO VIVO DO ÁUDIO, DO HYPRLOCK VIVO, DO SKEL SEM LIXO E DO TETO DO COREDUMP — **O UACCESS ESPALHA A CERCA 0005 E MATA O GLOB CRU DO RUN** (os gamepads Nintendo `KERNELS=="0005:057e:*"` e 8BitDo `KERNELS=="0005:2dc8:*"` calçam a MESMA cerca 0005:VID:PID dos Sony/MS de v168 — teclado/mouse/microfone seguem SEM uaccess: a cerca é do namespace HID BLUETOOTH dos vendors SÓ DE CONTROLE; o `RUN{program}` de era passava `/sys/%p/../../hidraw/hidraw*` LITERAL ao udevadm — o udev NÃO expande glob fora da shell, a perseguição genérica era CONDIÇÃO MORTA desde a v168: o loop POSIX novo `for h in /sys%p/../../hidraw/hidraw*; do [ -e "$h" ] && udevadm test-builtin uaccess "$h"; done` testa cada irmão hidraw REAL com o `\"` escapado que o parser udev exige); **O BTUSB SEM MARTELO NENHUM** (`options btusb reset=0` global é PROIBIDO e a porteira cobra — o único knob do módulo segue o `enable_autosuspend=0` da raiz v167; a auditoria do daemon/hook fechou ZERO polling e ZERO comando D-Bus de cura ao não-pareado: o BT da casa é D-Bus NATIVO por evento (`bluetooth.rs` sem fork de bluetoothctl) e o `Trusted=yes` só veste no pareamento legítimo — o `Bonded: no`/`Trusted: no` não gera loop nenhum; o ruído `dbus-broker: A security policy denied ... /midi/profile:org.bluez.GattProfile1.Release` é padrão do upstream BlueZ/PipeWire MIDI (o bluetoothd registra o perfil GATT MIDI e o broker nega o Release do chamador sem policy) — ZERO config/policy da casa toca MIDI (perícia rg no repo inteiro) e nenhuma policy ampla foi aberta); **O ÁUDIO PROTEGE O MOVE-SINK-INPUT DO RACE** (o destino do seguidor F35 é re-consultado NA HORA do gesto — `destino_vivo()` pura e testada no audio.rs: o fone que morre entre a foto da rodada e o move encerra o gesto com VOZ no audio.log, a stream segue no trono velho vivo; a stream que FECHA entre a listagem e o move é recusa do pactl tolerada com elegância; o elite-select ganha a cerca `sink_vivo` — a lista do menu envelheceu entre abrir e escolher: o sink morto não veste e o `set-default-sink` de era não casa o default no fantasma; o `51-elite-audio-routing.conf` segue INTOCÁVEL); **O HYPRLOCK NÃO QUEIMA PAM** (`ignore_empty_input = true` no general — chave viva da família 0.6-0.9 auditada no 1.0-109: o Enter no campo vazio de era tentava a PAM com senha nula e desenhava o fail_text de mentira; as demais chaves re-auditadas — todas vivas); **O SKEL DEIXA DE SER LIXEIRA** (as 14 cópias datadas `.bak-elite-v153-*` do relato: a renovação v153 criava UM backup por dose DENTRO do `/etc/skel` e nunca colhia o antigo — a matriz dos usuários novos virava lixeira e todo usuário novo nascia com a herança morta; a cura em DUAS mãos: a renovação v153 PARA de criar backup no skel (o mestre do pacote é a fonte de verdade da paridade) e a migração `v1703_skel_sem_lixo` COLHE todo `.bak-elite-*` do skel dos rigs vivos — idempotente 2× provado em rig sintético; NENHUM `$HOME` é tocado — os backups dos homes vivos são do craft-rice/E146 com rotação própria); **btop residual: ZERO** (o pacote saiu na F7 e a casa não carrega config/migração órfã — a referência viva do post-transaction é a REMOÇÃO legada); **O COREDUMP GANHA TETO** (`/etc/systemd/coredump.conf.d/00-elite-coredump.conf`: `ProcessSizeMax=256M` + `ExternalSizeMax=512M` + `MaxUse=512M` — o default do systemd processava core de 1G e guardava SEM teto de disco; o drop-in embarca NO PACOTE via `cdump_install`/`cdump_rm` com o `pacman -Qo` de sempre — a lição E126: nada vive só na ISO); **O LOGOUT LEVA O PORTAL** (as units upstream do portal vestem `PartOf=graphical-session.target` e caem com o stop do target — o portal ativado FORA do userd desce pela vassoura do craft-logout: o comm truncado `xdg-desktop-por` casa os DOIS processos; o portal nunca mais sobrevive ao logout); **o carimbo 170.2→170.3** (lei E41 — a DECIMAL do testing; crates 1.0.170 mantidas), porteira GO 3981 · 0 falhas · 3 pulos (o GO local 3916 · 46 pulos era o mesmo veredito sem a fundação compilada)
- **1.0-170.2 (v170.2)**: A DOSE DA ENERGIA — O GAMEMODE MÍNIMO SOB O DONO ÚNICO, O PAR COERENTE, OS ALVOS DO CHÃO, O RESUME SEM DUPLA OFF→ON, O RESUME-USB SEM MARTELO GLOBAL E O DISPLAY-SWITCH DESACOPLADO — **O GAMEMODE.INI VESTE ASCII E MÍNIMO** (o cabeçalho UTF-8 de era dava `error on line 1` no parser inih do `gamemoded -t` e a config INTEIRA caia no default de fábrica: tudo em ASCII com `;`; as chaves de CPU/GPU de era — `desiredgov`/`softrealtime`/`apply_gpu_optimisations`/`amd_performance_level`/`gpu_device` — MORREM do mestre e dos rigs vivos: o **DONO ÚNICO do sysfs é o elite-power** — o escritor com snapshot EXATO em /run/elite/game-state.json; dois donos no mesmo knob = o estado misto e a restauração impossível; o gamemoded fica no que é DELE: reaper/renice 0/ioprio/screensaver; a F21 morre com a missão vencida — a limpeza `ensure_gpu_device_dynamic` (tune) e o bloco 11 do post-transaction colhem as linhas de era dos rigs); **O ELITE-POWER VESTE O CHÃO** (o governor/EPP pedido só veste se a LISTA do driver o tem — `gov_da_lista`/`epp_da_lista` leem `scaling_available_governors`/`energy_performance_available_preferences`: o **schedutil NUNCA é escrito no amd-pstate-epp/intel_pstate** — a lista deles não o fala e o powersave com o EPP é o par honesto; o log do fim nomeia o governor REAL vestido); **O PAR COERENTE É A LEI** (o estado misto CPU performance + GPU low morre: o `set` legado deriva o DPM do governor e RECUSA o par misto com voz; o `par_coerente()` puro no game.rs com teste — performance↔high, schedutil↔auto, powersave↔low); **A FOTO DO PP É O VALOR ATIVO** (a linha com o `*` do mapa do SMU — o `0` fixo de era restaurava o default mesmo quando o chão vestia outro perfil); **O FLOCK VESTE PRAZO** (`-w 5`: a transição concorrente nunca mais é engolida rc 0 — o estouro é voz + rc 1); **O RESUME-DISPLAY SARA** (a precedência shell do áudio de era `A || restart && logger` era `(A||B)&&C` — o log falava "áudio restaurado" com o wpctl RESPONDENDO: a escada nova pergunta → graça 2s do BT (a renegociação A2DP não é mais cortada) → pergunta de novo → wireplumber SOZINHO → só no fim o pipewire; o **ciclo de tela é ÚNICO** — no wake escuro com craft-display o recover É a única troca off→on (o pre-ciclo do wlopm de era re-treinava o link DUAS vezes); sem craft-display o ciclo E75 é fallback; no dark=0 o --on direto sem recover — zero blink); **O RESUME-USB PERDE O MARTELO GLOBAL** (o unbind/bind de TODOS os xhci/ehci/ohci de era derrubava TODO o barramento para curar UM periférico — teclado/receptor sãos pagavam a cura alheia: a cura é o rebind ALVEJADO (que agora nomeia o que pagou) + o lembrete ao seat; o que não voltar fica nomeado no journal — o diagnóstico honesto vence o martelo cego; o bloco btusb veste logs por etapa e idempotência — o hci PRESENTE é silêncio); **O DISPLAY-SWITCH DESACOPLA E PARA DE GOULGAR O COMPOSITOR** (o wdisplays vive no SEU `systemd-run --user --scope` — a escola v170 da família, setsid de queda — com timeout; o censo do wlr-randr é capturado UMA vez por gesto — as 4-6 chamadas IPC de era morrem); **otimização universal**: timeout 5 nas chamadas externas do elite-power (nvidia-smi/nvidia-settings/wlr-randr — o wake burro não trava o modo) — **o carimbo 170.1→170.2** (lei E41 — a DECIMAL do testing; crates 1.0.170 mantidas), porteira GO 3953 · 0 falhas · 3 pulos
- **1.0-170.1 (v170.1)**: A DOSE DO PROTON OPT-IN, DO VETO MORTO, DO GPARTED VISÍVEL, DO PORTAL DONO E ABSOLUTO, DO MANGOHUD DISCRETO, DO OPTISCALER E DO PRAZO DO SILÊNCIO — **O PROTON_ENABLE_WAYLAND GLOBAL SAI DA SESSÃO** (a evidência do dono: mouse/teclado presos no Alt+Tab e o F11 travado — o `PROTON_ENABLE_WAYLAND=1` cravado no environment vestia o driver wayland do Wine para TODO jogo; a var é **opt-in por jogo** agora: `PROTON_ENABLE_WAYLAND=1 %command%` no launch do Steam; o `PROTON_USE_NTSYNC=1` e o `SDL_VIDEODRIVER` de sempre seguem; o skel, o environment.d, o 8f do elite-tune e os rigs vivos `v1701_proton_wayland_optin` falam a mesma lei); **A REGRA DOS JOGOS PERDE O ignoreConfigureRequest** (o veto era PERMANENTE — não só no nascimento — e prendia resolução in-game, saída de tela cheia pelo próprio menu e re-foco após cada Alt+Tab; o **nascimento em tela cheia SEGUE** pelo ToggleFullscreen do compositor no primeiro mapa e W-f/F11 continuam as duas portas; o veto de era era o antídoto do loop de piscada da MAXIMIZAÇÃO do cliente — caminho que a casa não usa; os rigs vivos vestem `v1701_jogos_sem_veto`); **A AUDITORIA DO GAMEMODED fecha o veredito** (o jogo que fecha na marra é crash-safe pelo upstream — a conexão UNIX morre e o `ClientCount` cai com PropertiesChanged; a ÚNICA ferida era o gamemoded que MORRE junto: a leitura `None` era silêncio para sempre — v170.1 veste o **prazo do silêncio**: 15 falhas × 2s = 30s e `julga_silencio()` devolve o chão pelo engate automático; a TRAVA MANUAL do dono nunca é desvestida por silêncio de serviço); **O GPARTED VOLTA A SER LANÇÁVEL** (o `NoDisplay=true` do override `~/.local/share/applications/gparted.desktop` saiu do skel e dos rigs vivos `v1701_gparted_visivel` — o GParted é conjunto padrão: o item veste a gaveta E o menu "Discos"; a rota craft-root-gui intacta); **O PORTAL TEM DONO E CAMINHO EXATO** (a evidência do dono: o `~/.config/xdg-desktop-portal-wlr/` nascia `root:root` — o mkdir da dose de raiz sem chown do PAI, o mesmo defeito da v165 no wireplumber; a lista zero-touch cresce para portal+MangoHud, a cura dedicada devolve o dono com modo 0755/0644, o mkdir do sync_skel e da F33 veste o dono NA HORA; o `chooser_type=default` CONFIRMADO pelo man xdg-desktop-portal-wlr(5) — a stdin é o contrato do craft-portal-chooser, o 'dmenu' de era NÃO é o nosso — e o `chooser_cmd` veste ABSOLUTO `/usr/local/bin/craft-portal-chooser` (o userd de PATH enxuto não resolve o nome nu; `v1701_portal_cmd_absoluto` veste os rigs); a auditoria do chooser fechou o teclado: a porta única de resposta fecha as duas janelas em TODO caminho — Esc, clique-fora, seleção, fecho e erro — e o `std::process::exit` incondicional solta o KeyboardMode::Exclusive pela morte da superfície); **O MANGOHUD VESTE O PADRÃO COM HONRA** (mangohud+lib32-mangohud já viajavam na dose v168 e o goverlay no packages.add — o mestre DISCRETO nasce no skel `~/.config/MangoHud/MangoHud.conf`: `no_display` + fps/frame_timing + toggle Shift_R+F12 — NADA acende fora de jogo e dentro dele o HUD nasce OCULTO; o env MANGOHUD=1 é opt-in por jogo, nunca global); **O OPTISCALER É A RECEITA, NÃO O BINÁRIO (a auditoria v170.1 fecha o item)** (o `elite-optiscaler` E136 já veste a integração limpa opt-in: `inject PREFIXO --fonte DIR` copia o `OptiScaler.dll` do release que o DONO baixou como `dxgi.dll` no system32/syswow64 DO PREFIXO (o original sagrado em `dxgi.dll.elite-bak`), `remove` restaura 1:1, `list`/`status` provam, `run PREFIXO -- COMANDO` entrega o `WINEDLLOVERRIDES=dxgi=n,b` SÓ à partida — ZERO DLL embutida no pacote, ZERO override global de sessão; a auditoria v170.1 carimba a lei com contratos novos — nada a mudar no bin); **btop**: o pacote saiu na F7 e a casa não carrega config órfã NENHUMA (a referência viva do post-transaction é a REMOÇÃO legada; o resto é história nos comentários); **libdisplay-info.so.3**: ZERO referência no repo — a origem é binário 32-bit fora do sync do repo (o único 32-bit gamer da casa que liga libdisplay-info é o lib32-mangohud do repo multilib, que atualiza junto no `pacman -Syu`); **PROIBIDO** symlink falso — a cura é a dose; **o carimbo 170→170.1** (lei E41 — a DECIMAL do testing, o gate da promoção aceita; crates 1.0.170 mantidas), porteira GO 3922 · 0 falhas · 3 pulos
- **1.0-170 (v170)**: A DOSE DO LOGOUT ORDEIRO E DA VIGÍLIA NOMEADA — a evidência do dono ("Encerrar Sessão → tela cinza" e o daemon repetindo a cada 30s que "inibidores seguram" com o `systemd-inhibit --list` VAZIO) lida de ponta a ponta: **A CAUSA-RAIZ DA TELA CINZA** era o `Restart=always` das units --user colidindo com o SIGTERM do craft-logout — o systemd RENASCIA cada morador no meio do logout (o daemon voltava, adotava/recriava bar+dock, que voltavam…), o teto de 4s expirava com a família em purgatório e o `labwc --exit` fechava a porta COM CLIENTES layer-shell VIVOS segurando o assento; a cura em três camadas: o **stop EXPLÍCITO das units antes de qualquer colheita** (`systemctl --user stop` daemon/bar/dock + `graphical-session.target` + `reset-failed` — o stop é a lei que o Restart=always obedece), o **KillMode=process nas três units** (o stop/restart mata SÓ o ExecStart — o app que a dock lançou e o residente adotado sobrevivem ao cgroup) e o **lançamento destacado** (`systemd-run --user --scope` no `launch_cmd` da dock e no `solta` da barra — o filho nunca mora no cgroup da superfície; a queda honesta sem systemd-run é o spawn direto de sempre); **A VIGÍLIA GANHA NOME E TRANSIÇÃO** (`inibidor_segurando()` devolve o holder NOMEADO — ScreenSaver cookie(s) do app X / mídia MPRIS tocando / logind who-what-mode — o holder anônimo de era era o réu da espera eterna, e os cookies do ScreenSaver são INVISÍVEIS no `systemd-inhibit --list`: a evidência do dono mora exatamente aqui; `julga_e_loga()` narra SÓ a transição — a linha anônima repetida a cada 30s morre); **O SWEEP DO SCREENSAVER** (o ceifador de donos mortos consulta o `GetNameOwner` a cada 60s — só com cookie vivo — e mata o inibidor órfão mesmo quando o `NameOwnerChanged` se perde no churn do bus) — o carimbo 169.5→170 (lei E41 — a versão INTEIRA da estável, o gate da promoção aceita), porteira GO 3815

- **1.0-169.5 (v169.5)**: A DOSE DA OTIMIZAÇÃO E DOS CANAIS — a primeira versão DECIMAL do canal testing (`1.0-169 < 1.0-169.5 < 1.0-170` no `vercmp`; o gate novo em `promover-testing.yml` RECUSA pkgrel decimal na promoção à estável — nenhum usuário estável recebe pacote de testes por acidente): **O TICK DO GAMEMODED MORRE** (a sonda periódica de 2s — ~1.800 wakeups/hora em idle absoluto — vira o ouvido POR EVENTO no `PropertiesChanged` do `com.feralinteractive.GameMode`: o `MessageIterator` dorme no `read(2)` do socket; o fallback de 2s fica CERCADO ao jogo ativo — nunca um `while true; sleep` no idle; o reconciliador do inibidor órfão corre em cada evento); **A VIGÍLIA NÃO FICA RESIDENTE** (com o `elite-daemon` vivo o `craft-vigil` SAI na hora — o dono do sono é UM; o braço do fallback só nasce com o daemon morto; ~120 wakeups/hora por lock aberto deixam de existir); **O DEFAULT DO BLUEMAN VESTE NO SCHEMA** (`zz-elite-blueman.gschema.override` em `/usr/share/glib-2.0/schemas/` + `glib-compile-schemas` no post-upgrade: o `plugin-list` já nasce com a negação oficial do GameControllerWakelock — zero `gsettings` no login do rig novo; o autostart segue como a rede que sara os dconf de era); **A MEDIÇÃO REAL DE IDLE** (`scripts/dump-v169.5-completo.sh`: 30s parado com delta de `voluntary/nonvoluntary_ctxt_switches` por processo da casa, %CPU, RSS e linhas/min do journal — a prova objetiva dos ticks mortos); a AUDITORIA de hardware confirma a matriz cirúrgica já viva (detecção por PCI ID, NVIDIA dkms por geração, lib32 on-demand, zram zstd + swappiness 180 por evento udev, fstrim por ROTA, scheduler por classe de disco, ntsync condicionado ao módulo, ZERO xf86-video legado) e o relatório dos workflows (ISO mensal ativa por cron porém sem runs registrados; o build v1.0.0 de 20/10 é pré-história da casa atual com logs expirados) — o carimbo 169→169.5 (lei E41 — o guard compara com sort -V), porteira GO

- **1.0-169 (v169)**: A DOSE DA ESTABILIZAÇÃO — o `dump_consolidado_elite_system_1_0_168.txt` lido de ponta a ponta antes de qualquer linha, e o veredito do dono: **O MODO CONSOLE MORRE INTEIRO** (a decisão fechada — o `systemd-inhibit --what=idle:lock` é recusado pelo logind moderno e o elite-bigpicture caía em <1s nas 5 tentativas DERRUBANDO a Steam incondicional; o gamescope isolado subia mas o 'Switch to Desktop' travava no labwc — quem quiser o Big Picture usa o da própria Steam): a crate `elite-gamepad-trigger` sai da família, o script, o .desktop, o mestre da conf, o W-g, a windowRule do gamescope e o item do cardápio saem do skel; a migração `v169_console_sai` colhe tudo dos rigs vivos (grep-gated, backup único, juiz de XML) e o residente de era é colhido no sistema — as regras udev/uaccess do controle e o fix do autosuspend do Bluetooth seguem INTACTOS; **A DOCK × AS MESAS SARA** (a régua nova `na_mesa_viva`: presença do protocolo + TAG da minimizada + o presumido v165 — o indicador de era meia-luzava a janela minimizada da PRÓPRIA mesa e TODO desconhecido; o `ativa_mesa` cruza pela verdade inteira — o clique em app de outra mesa LEVA à janela, o toggle E89 é só da mesa corrente; a presença REPUBLICA no enter/leave; o DeskSet/DeskStep sem protocolo é recusa honesta — a mesa fantasma morre); **O MENU DA ENERGIA REFEITO** (tempos INDEPENDENTES para tela/bloqueio/suspensão no `craft-idle` de duas passadas com TSV e ícone próprio por linha; o degrau da TELA volta pelo protocolo `wlr-output-power-management` — apaga no OFF_MIN, religa no primeiro input; a aplicação é NA HORA pelo verbo novo `elite-daemon idle`/`BusReq::IdleReset`; o `craft-portal-chooser` ganha o teclado na JANELA INTEIRA e o CAÇA-CLIQUE da camada Top — o painel fecha ao clicar fora, a navegação nunca trava); **O IDLE/LOCK DA CASA SARA** (o daemon AGORA é dono do `org.freedesktop.ScreenSaver` no bus da sessão — Inhibit/UnInhibit com cookie e a ceifa do dono morto pelo NameOwnerChanged: o vídeo do navegador e o fullscreen da Steam nunca mais deixam o lock cair na cara do dono; a VIGÍLIA vira observadora com o motor de sono ÚNICO do daemon — o mistério dos 21/22 ticks era o freeze do S3 no CLOCK_MONOTONIC da vigília enquanto o tipo-2 do daemon dormia a máquina; a linha MOTOR: no idle.log nomeia cada sono; o E122 ganha o veredito pelo VAZIO DE PAREDE — o freeze é a prova; o inibidor 'Modo de jogo ativo' ganha a reconferência pós-aquisição + o reconciliador de 2s — o fd órfão de estado não sobrevive dois ciclos; o `craft-game status` imprime o perfil UMA vez); **O JOURNAL VOLTA PERSISTENTE** (o fóssil `volatile-storage.conf` de instalador de era — sem dono de pacote, vencia o 99-elite-cap em ordem alfabética e deixava `journalctl -b -1` e `--user` vazios — é colhido e o journald renasce); **O DRIFT DO SKEL SARA** (`v169_environment_dez` renova o fóssil v2.3.5 com as 10 variáveis Wayland/Qt6/Proton/SDL + o XDG materializado absoluto; `v169_autostart_tres` entrega os 3 blocos — comentário v167 do XAUTHORITY, guard do chaveiro, '!GameControllerWakelock' — e o gsettings veste NA SESSÃO VIVA; o carimbo de contexto da dose prova o E111 e o belt do labwc-msg CONFIRMA o reconfigure); **LIB32 + BLUETOOTH** (o gate do par 32-bit reconhece Steam em QUALQUER morada — pacote, flatpak, casa ~/.steam ou processo vivo; a tampa do DiscoverableTimeout 0→180s mata o discoverable eterno do adaptador); o script de perícia `scripts/dump-v169-completo.sh` nasce versionado no repo (uname -n, printf disciplinado, idle.log/lock.log completos, diffs sem cortes) — o carimbo 168→169 (lei E41), porteira GO 3794, zero .py no repo

- **1.0-168 (v168)**: O MODO CONSOLE UNIVERSAL + A DOCK QUE TROCA DE MESA + O JUÍZO DO UDEV — o `dump-v167-completo_2.txt` lido de ponta a ponta antes de qualquer linha: o `Invalid key 'DEVTYPE'` do 61-elite-radio (a regra INTEIRA era ignorada — o puxão do iwd nunca vestia) vira `ENV{DEVTYPE}`; o `Could not chase sysfs attribute` das linhas de usb_interface do 99-elite-power (em todo boot) morre com a proteção real (o pai usb_device + o `options btusb enable_autosuspend=0`); o typo do parêntese no sed do blueman de v167 (que fazia o `_bl_limpo` nascer vazio → GVariant inválido recusado calado — o rig seguia com `@as []` e o plugin X11 carregando) morre com a voz do erro no gsettings set + o strip do `@as ` no skel e na dose + o MASK da unit user do blueman-applet (o bluetooth.target do usuário o puxava a cada rádio acordando: 136,9 MB de pico e o blueman-tray em spam — o manager segue sob demanda); o chaveiro ganha o guard do pgrep (o PAM é o dono — o 'already initialized' ×2 de todo boot morre); o fuzzel-flags sai do cache pela mão do pós-transação (a nota E111) e o par lib32-gamemode/lib32-mangohud entra em lote cercado (multilib + Steam presentes — nunca na ADOCAO); a migração v168_migra_frame0 leva o XAUTHORITY ao §0 dos rigs vivos (o drift que o heal por assinatura escondia); o MODO CONSOLE: `elite-bigpicture` (flock, wlr-randr parse, gamescope aninhado `-W -H -w -h -r -e` com VRR/mangoapp sob conf, juízo conservador NVIDIA-modeset, health-check de 5s com fallback `steam -gamepadui` nativo COM voz, systemd-inhibit idle:lock, elite-power modo jogo/restore no trap, CLOSE_STEAM_ON_EXIT auto/always/never, `--source` para launchers externos, .desktop + menu + W-g), `~/.config/elite/bigpicture.conf` sobre o mestre documentado; o GATILHO: a crate `elite-gamepad-trigger` (Rust std+libc — a decisão C/Python/Rust da Fase 1; O_RDONLY|O_NONBLOCK SEM EVIOCGRAB, EVIOCGBIT BTN_GAMEPAD + BTN_MODE ou SELECT+START, hotplug por inotify, gesto de 2s com cancelamento, cercas do lockfile + wineserver/gamescope + refrigério 15s, UM epoll com timerfd — zero busy-loop, GAMEPAD_TRIGGER=0 estaciona) como residente do supervisor do daemon; o HIDRAW ENDURECIDO (o genérico morre; vendors de controle + 0005:054c/045e BT + a perseguição do joystick aos hidraw irmãos na gramática do 60-steam-input — dongles de teclado/mouse/mic sem uaccess); a DOCK × AS MESAS: o scroll do fundo da pílula pede o DeskStep (o verbo que só vivia no CLI), o Activate do daemon cruza a mesa pela presença do protocolo + a tag autoritativa, e a meia-luz .outra-mesa volta pela VERDADE do wlr-foreign-toplevel (a tag desk que mentia na v164 NÃO volta) — o indicador isola a vista, o clique nunca filtra — o carimbo 167→168 (lei E41), porteira GO 3787, zero .py no repo

- **1.0-167 (v167)**: A DOSE DO DUMP COMPLEMENTAR — o `dump-complementar-v166.txt` lido evidência por evidência antes de qualquer linha: o rádio Bluetooth USB (8087:07dc) vivia o ciclo 'USB disconnect' a cada 6-23s com o `enable_autosuspend=Y` do módulo (o btusb habilita o autosuspend NO PROBE e a regra udev de v165 vestia só o nó do dispositivo, depois do add) — o novo `/etc/modprobe.d/00-elite-btusb.conf` (`options btusb enable_autosuspend=0`, empacotado no `MOLDE[kmod_install]`) mata a raiz e a `99-elite-power.rules` veste `control=on` também nas INTERFACES do rádio e cobre `add|change`; o blueman carregava o plugin X11-only `GameControllerWakelock` com o nome já fora da lista (o `PersistentPluginManager` carrega todo plugin NÃO negado — o sed de era não desarmava nada): o autostart e o `elite-post-upgrade` vestem a negação OFICIAL `'!GameControllerWakelock'`; o `tumbler.rc` do dono ficou AUSENTE após o upgrade 165→166 (o pacman removeu o arquivo da versão velha): o `elite-post-transaction` restitui o mestre da casa quando o tumbler está instalado e o arquivo falta; o `fuzzel` de era seguia instalado no rig (a F33 tirou da ISO, o rig nunca colheu) e o `fuzzel-flags` morava no cache: o pacote entra na higiene da dose e na lista de remoção da ISO, o `elite-clean` colhe o fóssil; o `elite-power` desligava o VRR incondicionalmente em todo arranque/saída de jogo e a persistência do `craft-display` morria a cada login: o `desliga_vrr` agora lê o `displays.conf` do dono e religa o adaptive-sync nas saídas marcadas `enabled`; o `elite-dose` ganha a trava REAL (`flock` em `/run/lock/elite-dose.lock` antes da sentinela, nas três portas — a segunda dose espera o teto e adia honesta); o modo `--dmenu` do `craft-portal-chooser` vira `--pauta` (a mesma janela GTK4 + layer-shell; `ItemPauta`/`OptsPauta`/`parse_pauta`/`escolha_pauta`/`altura_pauta`/`Modo::Pauta`) e o `elite-select` entra pelo `craft-pick` (a instância única da casa); o `XAUTHORITY` entra no `dbus-update-activation-environment` do frame 0; o hotplug do `craft-display-switch` chamava `menu_pick` sem argumentos (a pergunta nunca aparecia) e o tema de emergência do GRUB ganha a simetria vertical (30/40/30) — o carimbo 166→167 (lei E41), porteira GO 3700·0·46, zero .py

- **1.0-166 (v166)**: O HOTFIX DO CONFLITO DE FICHEIROS — o pacman -Syu da bancada abortou a dose INTEIRA ("elite-system: /etc/bluetooth/input.conf existe no sistema de arquivos (pertence a bluez)" + o main.conf idem): a auditoria da API de ficheiros do Arch confirmou o bluez como dono dos DOIS caminhos e achou o irmão latente /etc/xdg/tumbler/tumbler.rc (dono: tumbler; gamemode NÃO é dono do gamemode.ini — auditado e seguro; cachyos-settings ∩ elite = VAZIA; scx-scheds só é dono de /etc/default/scx). O elite-system sai do negócio de /etc de terceiros: os três confs SAEM do package(), viajam SÓ como MESTRES (/usr/local/share/elite/bluetooth/ + o novo /usr/local/share/elite/tumbler/), o worker da dose aplica as chaves SOBRE os arquivos vivos do dono (por chave no input.conf, por seção no main.conf, .bak-elite único no tumbler.rc; arquivo AUSENTE = dono AUSENTE = sem gesto — o ficheiro sem dono nunca nasce na frente do pacote oficial) e o elite-post-transaction (o hook que corre após TODO pacman) RE-VESTI as chaves no update do bluez/tumbler — o re-gatilho natural; o MOLDE[bluetooth_rm] perde as entradas /etc (remover ficheiro de dono alheio suja o banco) e a ISO obedece a mesma lei (o /etc/bluetooth entra na E57: o overlay cala, o bluez do pacstrap entrega) — o carimbo 165→166 (lei E41), porteira GO 3699·0, zero .py
- **1.0-165 (v165)**: O CLIQUE QUE FOCALIZA, O CLIPBOARD POR EVENTO, O BLUETOOTH EMPACOTADO, O iwd SEM CONTRADIÇÃO E O GRUB QUE NUNCA FICA SEM TEMA — o dump-unificado-v164 lido evidência por evidência antes de qualquer linha (cinco commits, um carimbo): o clique esquerdo da dock focaliza/RESTAURA entre TODAS as janelas abertas do app (o filtro por mesa morreu — o wlr-foreign-toplevel não carrega metadado de mesa; a nova instância é gesto explícito: meio/Shift+clique/menu) e a varredura `sara_mesa` morre junto, o `Execute elite-daemon desk` SAI de todos os binds de troca (o GoToDesktop nativo é a escrita única — os 57 clientes do bars.log morrem na raiz; migração `v165_mesa_protocolo` nos rigs vivos), a queda do fio do bus vira ESTADO (`BusClient::vivo()` — a dock zera o snapshot congelado e a barra desce a pílula até o daemon voltar), o autostart-mestre vira ARQUIVO DO PACOTE (o heal reconstrói a gramática v5 com `systemctl --user start elite-daemon.service`), o clipboard Wayland orientado a EVENTO (a sonda xclip de 200ms/1s morre inteira, a retenção por posse morre, o ouvidor `wl-paste --watch` bloqueia no read e o filho encerra com a sessão pelo comm do /proc), o Bluetooth/udev EMPACOTADO de fato (o install que faltava: `input.conf` com `IdleTimeout=0`, o `main.conf` do BlueZ 5.88 com chaves validadas, a cerca uaccess com os controles pelo vendor — Nintendo 057e/8BitDo 2dc8/Valve 28de —, o autosuspend do `8087:07dc` e da classe `e0:01:01` MORTO no `99-elite-power.rules`, o agente vestindo `Trusted: yes` no mesmo gesto, o blueman de uma voz só), a contradição do iwd morre (o enable incondicional do E200 recriava o wants 4s depois da ceifa — o rádio é evento do udev, no post-transaction E no post-upgrade), o worker da fronteira com o stderr REAL (o db.lck no chão já é fronteira; a recusa captura rc+stderr no mktemp), o debloat honesto em `LC_ALL=C`, `qt5-virtualkeyboard` e `rate-mirrors` protegidos, o Vulkan Cube sombreado (`NoDisplay=true` sem tocar no vulkan-tools do lact), o GRUB auto-curativo (o worker `elite-grub-restaura` reinstala o archcraft-grub-theme FORA do db.lck) com o TEMA DE EMERGÊNCIA embutido (fundo sólido #11111b, zero imagem, .pf2 24/32 no pacote), o UPower acordando pela porta do D-Bus (a chave `bluez5.enable-upower` NÃO EXISTE no WirePlumber 0.5.21 — o drop-in do `wireplumber.service` ativa o upowerd no `ExecStartPre` SEM voltar à fila do boot; o conf fantasma morre, o `~/.config/wireplumber` devolve ao dono no zero-touch/heal) e o cinto do GDK na dock (a 1ª voz vive, as repetições calam) — o carimbo 164→165 (lei E41), porteira GO 3687·0, zero .py
- **1.0-164 (v164)**: AS MESAS REAIS NA DOCK + O CONTROLE NA PORTA E O BOOT SUB-1.4s DE VERDADE — o dump-profundo-v163 lido evidência por evidência antes de qualquer linha (cinco commits, um carimbo): a tabela autoritativa Toplevel→Mesa no daemon (toda janela nasce na mesa corrente, o cinto novo `elite-daemon janela-desk` registra o gesto SendToDesktop da janela focada nos binds W-S-* com migração grep-gated nos rigs de era, e a varredura em repouso sara as visíveis a todo quadro do bus — o guarda do sync fresco cala a troca no ar), o isolamento estrito na dock (`win.desk == active_desk`, zero presunção para o desconhecido, a minimizada restaura pelo toggle, zero meia-luz `.outra-mesa` — a bolinha cheia é a única e o clique no pin lança nova instância na mesa atual) e a trava flock da instância única (`dock-instance.lock` antes de qualquer GTK — uma pílula em qualquer reexec, o juízo que nunca encerra PID inocente), o clipboard X11 sem hang (o XAUTHORITY pelo `-auth` do cmdline do Xwayland vivo do uid com as duas gramáticas do Xorg e o stdio nulo na escrita do xclip — o daemonize de era não segura o fio), a blindagem do controle Bluetooth (a regra udev uaccess nativa para gamepads/js/event·uinput/uhid·todos os hidraw·Android USB, o input.conf com UserspaceHID=true + ClassicBondedOnly=false, o agente org.bluez.Agent1 NoInputNoOutput no próprio daemon registrado no AgentManager1 e o flatpak --system --device=all — o 8BitDo conecta na porta com a ACL do dono do seat, zero 'Rejected connection from !bonded' e zero 'Authentication attempt without agent'), o GRUB do cache (o bsdtar extrai o archcraft-grub-theme do /var/cache sem rede e sem db.lck — o pacman de v163 corria DENTRO do hook com o lock seguro e morria calado em toda dose; o worker da fronteira re-executa o restaurador pós-lock), o craft-update síncrono (a contagem do reboot espera o db.lck e os workers da fronteira quietos por 2s — a fila pós-transação conclui antes do reboot: o yay/reflector/rate-mirrors sai e o cachyos-mirrorlist/game-devices-udev entra), o xarchiver.tap com o bsdtar --no-same-permissions primário (o modo hostil não viaja; 7z/unzip de queda e a cura u+rwX de cinto) e o boot sub-1.4s de verdade (o iwd fora do multi-user.target como puxão do dispositivo pela regra 61-elite-radio — a rede é evento, E132 — e as aspas SPA-JSON do WirePlumber 0.5 que o conf inteiro descartava no parse) + o VERIFY-QUEUE assinando as cinco COMPROVADO_BANCADA da 1.0-163 (os selos da sysinit fora da cadeia, o sinal sem WEXT, o lstopo oculto, o gearlever colhido e o cachyos-pi.conf da Loja) — o carimbo 163→164 (lei E41), porteira GO 3677·0, cargo test 396·0, clippy limpo, zero .py
- **1.0-163 (v163)**: O FECHAMENTO GERAL PÓS-DUMP v162 — as sete evidências lidas antes de qualquer linha (cinco commits, um carimbo): a mesa com o gesto NATIVO (GoToDesktop do labwc nos binds W-<n> ao lado do Execute idempotente — o rig de era com a mesa morta cura; a dock isola por mesa), a ponte de clipboard com DISPLAY/XAUTHORITY dinâmicos e sonda de 200ms (a janela de 0.5s da bancada veste), o sinal Wi-Fi pelo D-Bus do iwd (zero WEXT — o aviso do kernel morre e o ícone troca no evento), o tema GRUB ORIGINAL do Archcraft com reinstalação garantida, a gaveta limpa (lstopo oculto pela cerca hwloc, resíduo gearlever colhido nos três endereços) e a Loja sem o erro 255 (cachyos-mirrorlist na fila; yay/reflector/rate-mirrors fora), o xarchiver.tap dono das duas gramáticas (2-args no diretório corrente com cura só do que nasceu; 3-args síncrono), o boot sub-1.4s (selos no worker pós-db.lck — o guard morto de v162; iwd/regdomain fora da fila; o UPower calado no WirePlumber do desktop) e a CI mensal dedicada (iso-monthly.yml com a porteira de porta) + o VERIFY-QUEUE assinando as cinco COMPROVADO_BANCADA da 1.0-162 — o carimbo 162→163 (lei E41), porteira GO, cargo test 389·0, clippy limpo, zero .py
- **1.0-162 (v162)**: A DOSE DA MESA REAL — o dump-profundo-v161 lido sintoma a sintoma antes de qualquer linha (seis commits, um carimbo): o caminho DUPLO do ext_workspace_manager_v1 (o define registra/persiste/publica E o pede_mesa veste activate+commit no manager — o lote atômico do protocolo, o eco engolido pelo protocolo_ativa idempotente, o arranque gravando o papel da mesa no nascimento e o protocolo vivo calando o arrasto do aprendizado de era) e a dock isola com o estado verdadeiro; o Super+P sempre responsivo (o menu abre SEMPRE — os quatro modos com o sufixo "sem segunda tela conectada", o aviso na cara de quem pede projeção no monitor único e o item Projeção no menu da mesa com migração grep-gated); a fila de pacotes que EXECUTA (o typo ELITE_DEBLOAD_CHILD morre, o reset-failed ANTES do systemd-run, a instalação UM-POR-UM com veredito nomeado e a colheita do yay E do gearlever — o paru é o único ajudante) e a ponte de clipboard NA MESMA SESSÃO (a sonda de 15s re-confere o par wl-clipboard/xclip e sobe a ponte no instante da dose — sem relogin); a Loja no caminho REAL (~/.config/CachyOS/cachyos-pi.conf — o settings.conf de era era arquivo morto; o pre-seed + a reconciliação v162_loja com mode=dark/theme=catppuccin-mocha/[aur]/[flatpak]/[appimage] enabled, o octopi falando pela chave REAL Aur_Tool_Name=paru); o xarchiver.tap nas DUAS gramáticas (2 args da mão direta com a queda para a de 3, e o destino nascido curado); o GRUB padrão limpo (o tema 9-slice archcraft-elite sai do repo inteiro — o tema original archcraft-grub-theme volta a vestir) e o boot ~350ms mais leve (ldconfig fora do caminho crítico, plymouth-quit sem espera, rede em paralelo, UPower desktop-only); o notebook inteiro (VRR opt-in com toggle no displays.conf, bateria com % real, brilho, touchpad e sinal real Wi-Fi/BT); o código morto é ERRO DE BUILD (RUSTFLAGS -D dead_code -D unused_imports em toda a CI), o JUIZ DE ÓRFÃOS da fase 10 em três regras (a ceifa é a lei · o sombreador sombreia algo real · o lançador tem chamador) e os quatro órfãos do inventário morrem (gearlever.desktop/lwgtk.desktop/lstopo×2 — a dose e o posup colhem o flatpak de era nos dois escopos); o INSTALADO NASCE LIMPO (a etapa final do Calamares: shellprocess_limpeza antes do umount chamando o elite-limpeza-live ${ROOT} — pacote calamares, usuário liveuser, arquivos do Live e [Autologin] só-do-liveuser fora do alvo; best-effort, o firstboot é a 2ª camada); a DOCUMENTAÇÃO VIVA (docs/VERIFY-QUEUE.md com as doze entregas AGUARDANDO_BANCADA e critério objetivo no dump-profundo-v162 + docs/SYSTEM-CONTRACTS.md com os invariantes consolidados) — o carimbo 161→162 (lei E41), porteira GO 3550·0, cargo test 236·0, clippy limpo sob RUSTFLAGS endurecido, zero .py

- **1.0-161 (v161)**: A PROMESSA DA SONDA CUMPRIDA — o dump-profundo-v160 lido sintoma a sintoma antes de qualquer linha: o bind REAL do ext_workspace_manager_v1 (a sonda passiva morre — o manager, o grupo e os handles por Dispatch próprio, o state.active de cada troca vestindo a máquina de sempre: papel $XDG_RUNTIME_DIR/elite/desk + SYNC_EM + publicação Workspace no bus NO MESMO evento; o index pelo nome do rc.xml com teto da faixa; o zext de queda pelo wayland-scanner, nunca os dois) e a dock prova a mesa vazia (nem bolinha, nem botão, nem foco — o clique no pin lança na mesa atual, a paridade com o Alt+Tab); o *.exe é janela de verdade (a splash 400x150 do RobloxStudioBeta.exe despresonificada: ToggleFullscreen só no steam_app_*, serverDecoration="yes" para o *.exe, o raiseOnFocus="yes" do par foco/stacking unificado e o cerco do TTY C-A-F3..F12 com action None — o C-A-F2 livre e o bind do dono intocável); a ponte universal de clipboard em RAM (o xclip de volta ao chão; o ouvidor Wayland no evento do wl-paste --watch com registro 0x1E, a sonda X de 1s, a guarda anti-loop por hash FNV em RAM, a retenção por posse dos filhos residentes, zero disco e a lei F9 — todo caminho X espera o socket; o XDG_SESSION_TYPE=wayland antes dos portais); a Loja fecha a pilha (paru o ÚNICO ajudante AUR — o yay sai; cachyos-rate-mirrors, xclip e o octopi ENXUTO de volta com os módulos de era aposentados; a trava L-1 com os cidadãos novos; os pre-seeds absent-only com AUR/Flatpak/AppImage enabled, helper paru, flathub e tema catppuccin-mocha + o octopi AURTool=paru; o modo pacotes do posup no worker da fronteira db.lck) e o Super+P projeta (o craft-display-switch com os QUATRO modos canônicos, a persistência pelo craft-display save — o displays.conf fonte única, o hotplug honesto com debounce de 1s e o censo de nascida, o W-Down no gesto Windows — maximizada? restaura; comum? minimiza — e o combo de print do 75% no W-S-p) — o carimbo 160→161 (lei E41)
- **1.0-160 (v160)**: O DUMP VIRA CURA — a Fase 0 técnica (as três auditorias: o dump do rig v159 lido sintoma a sintoma — o @144.000000 morto contra o 144.003006 do EDID, o recover que voidava o --on, a borrada dos 9-slices, o coolercontrold dono de 61% do userspace e o conflation SecureBoot×Lockdown, com o dump do lock-wake anotado como AUSENTE; a regressão v158→v159 provando as áreas-alvo limpas; a auditoria de código desk×dock), a dock é da mesa (a régua única janela_da_mesa nos três berços do botão vivo — paridade com o Alt+Tab do labwc, diff-guard como dieta, pins lançadores em toda mesa; o enterro do wlrctl — workspace::pula, BusReq::Workspace e o BusMsg::Window saem com a fonte vendada; a sonda zext_workspace_manager_v1 e o domínio mesa no doctor), o Hz que casa (a janela ±0.5 na lista viva com o preferido logado — nunca o chute do mais próximo; o casar_save com a string EXATA; o parse vendo a marca current pela palavra; o recover blindado — o --on sozinho na linha, os 300ms do link DP e a queda para o preferido com o papel falando), a era EAC v2 out-of-the-box (o environment.d da sessão com WINEDEBUG=-all e o mapa de camadas, o flip lib32 da ISO, o teto DefaultLimitNOFILE 1048576:2097152 nas três cópias com o reconcile do posup e o craft-audit gaming-eac periciando kernel/ntsync/max_map_count/nofile/scx-lavd/loaders — SecureBoot e Kernel Lockdown campos SEPARADOS, a classe de falso positivo do dump morre), o GRUB simétrico (a lei da geometria borda==canto==raio+1 com o anel de 1 px — a borrada era GEOMETRIA; o menu_box na receita, a pilha 3+2+3 da barra de 8 px, as 36 fatias regeneradas determinísticas em bash+gawk, a entrega limpa nas três portas, os verbos --list/--set/--check e a porta morta da fase 20 acordando com a aritmética do IHDR) e o boot é do dono (o coolercontrold default-off pela lei do marcador em TODOS os sítios — E202/15b/E138/F35 com a cura dos rigs v159-e-older e o coolercontrold fora da família crítica do dump; a extração segura do xarchiver.tap — diretórios u+rwx primeiro, arquivos u+rw depois, o ícone X morre na porta; o craft-compress sem diálogo, o uca.xml com quatro ações, o /etc/issue limpo, os sete .desktop sombra ceifados e o tumbler.rc com a chave que existe) — o carimbo 159→160 (lei E41)
- **1.0-159 (v159)**: O FECHAMENTO DEFINITIVO — a Fase 0 (a varredura estática completa: 58 bins/49 funções/45 PNGs/crates — ZERO mortos; o achado vira o juiz de órfãos da fase 10), o debloat da fábrica (murrine e os codecs libdv/libmpeg2/schroedinger/xvidcore fora, as treze libs puras VEDADAS de virar explícitas, o qt5-virtualkeyboard REAL/qogirr banidos no worker da fronteira db.lck E no PACOTES_BANIDOS do craft-audit), o instalador interativo (locale pt_BR como SUGESTÃO editável, internet informativa, btrfs+ext4 com userSwapChoice none, o LIVE limpo de timers de disco), o hardware universal de armazenamento (60-elite-iosched.rules com BFQ no HD mecânico, fstab por ROTA×FSTYPE com zstd:3+autodefrag no girante e zstd:1+discard=async no flash, fstrim e snapper pelo disco da raiz, os .psk do iwd migram, as units de LiveCD saem do alvo, o lactd/coolercontrold nascem desligados — o dono acorda com um gesto), o GRUB auto-adaptável (GFXMODE auto do GOP, o theme.txt redesenhado com o escolhido em BRANCO e a barra de 8 px, a receita generate-assets.sh em bash+gawk determinística — a promessa versionada da F33 cumprida NA LINGUAGEM DA CASA), a Loja de Aplicativos vira cachyos-pi.desktop (o binário upstream de verdade) com o Gear Lever reconciliado e o touchpad único do skel por juiz awk, e o MENSAL DA ISO (cron 0 4 1 * *, prerelease iso-mensal-AAAA-MM com retenção de 2, os gates de sempre) — o carimbo 158→159 (lei E41)
- **1.0-158 (v158)**: A BANCADA REAL FALA — os dois ajustes de aplicativos/ISO e os quatro pontos de hardening antes da ISO final do VAIO FE16: o Gear Lever restaura na ISO (o E23 pré-instala, a dose mantém idempotente, o override com as curas F22/F29 de era renasce e o app NUNCA mais entra em lista de remoção — a Loja cobre os repos, não a integração de AppImage), a Loja de Aplicativos ganha o ícone de verdade (Icon=system-software-install do Papirus — o pacote upstream não entrega ícone com o próprio nome; o fantasma em branco da gaveta morre), o rádio casa pelo Type=wlan no 10-wireless.network (o aviso 'potentially unpredictable interface name' do networkd morre — wlo1 e wlan0, o mesmo lease), a deduplicação do touchpad no rc.xml vivo (dois blocos <device category="touchpad"> viram UM com clickfinger — a porta juiz-v158 e o rig de papel provam), o skel menu.xml v3 do craft-rice contratado (zero referências v1.7 — as contas novas do Calamares herdam o v3 de fábrica), o cerco do cliphist fecha no chão (packages.remove + whitelist _deb_legado), o xorg-xwininfo reconcilia pela ADOCAO e o /etc/bluetooth veste 0755 (tmpfiles z + chmod na dose — o aviso ConfigurationDirectoryMode do systemd morre) e o carimbo 157→158 (lei E41)
- **1.0-157 (v157)**: A ISO UNIVERSAL E O NOTEBOOK DE PRIMEIRA CLASSE — o Calamares inteligente (layout btrfs @/@home/@log/@pkg/@snapshots com ext4 limpo, ABNT2 de fábrica, chassi-gated e o ASPM do rtw89 só onde o hardware existe), o perfil universal de energia pelo cabo (o verbo PerfilCabo no bus: EPP balance_power/power/balance_performance para amd-pstate-epp E intel_pstate, zero platform_profile; a tampa S3 e a bateria crítica 20/5/2→PowerOff em drop-ins só no chassi portátil), o touchpad clickfinger + o NumLock livre + as teclas Fn pelo elite-brightness (o backlight VIVO com piso de 1% e o OSD "Brilho · N%"), os pills vivos da barra (bateria com Watts e etiqueta EPP, brilho com scroll/click — desktop: zero ruído), o dump com a seção Notebook condicional e os snapshots lei do btrfs, A CURA DA CI (TextureDownloader v4_10, o un-premultiply do optics, o juiz descapado e o checked_div — a régua do espelho Python antes de Rust) e o carimbo 156→157 (lei E41)
- **1.0-156 (v156)**: O FECHAMENTO DA v156 — a unificação da loja (cachyos-packageinstaller oficial; octopi/Bazaar/Gear Lever aposentados), a curadoria da gaveta, a execução direta no labwc com Polkit na sessão Wayland e o cliphist aposentado inteiro, a normalização óptica da dock (alpha-trim + squircle adaptativo), o áudio JSON com polling A2DP e o nome da saída no OSD, o debloat sem falsos residuais (xcur2png/vulkan-tools saem das três listas) e o carimbo 155→156 (lei E41)
- **1.0-155 (F35 · A BASE HÍBRIDA DESKTOP + NOTEBOOK E A CURA DO CANAL)**:
  o commit dedicado que a 1.0-154 prometeu — o **VAIO FE16 (Ryzen 3
  7330U)** do laboratório e o desktop de jogo da casa vestem a MESMA
  dose, e a decisão é do **hardware, nunca de uma lista de máquina**:
  o **`elite-chassi`** (a função ÚNICA do juízo: DMI `8/9/10/11/14/31/32`
  OU a bateria `BAT*` do `/sys`) decide o perfil de energia (o
  **`power-profiles-daemon`** alterna `power-saver` na bateria e
  `balanced` na tomada pela **udev `99-elite-power.rules` + o
  `elite-perfil-energia`** — zero polling), o **LACT não acorda no
  notebook com iGPU e sem dGPU** (a energia é do `amd_pstate` EPP), o
  **deep do sono só onde é nativo** (o modo ENTRE colchetes do
  `/sys/power/mem_sleep`; o `deep` migado de outro rig numa máquina
  `[s2idle]` SAI com voz — no instalador, no tune e na dose), o zram
  segue `zstd` em `min(ram, 8192) MiB` com `vm.swappiness = 180` e
  `vm.page-cluster = 0` no único dono (`99-elite-performance.conf`) e o
  **`GRUB_GFXMODE` ganha o 1920x1200x32 na frente desde a instalação**.
  O **`rc.xml` v2.1** veste o notebook: o **touchpad** com a categoria
  própria do libinput (`tap`, `naturalScroll`, `disableWhileTyping`,
  `middleEmulation`) e a **tecla `XF86TouchpadToggle`** (o
  **`elite-touchpad`** segura o grab do evdev — `evtest --grab`, a ACL
  do `uaccess` na **udev `99-elite-touchpad.rules`**; o labwc 0.20 não
  oferece o toggle nativo), o **`XF86WLAN`** (o **`elite-daemon radio`**
  — o MESMO `Powered` do iwd do direito do botão de rede da barra), o
  **brilho a passos de 5%** e o **`wpctl` como queda honesta do volume**
  (a MESMA fonte do daemon e da barra; o `pactl` sai do teclado). Os
  **jogos XWayland/Proton perdem o `serverDecoration="yes"`** das duas
  windowRules (a moldura deslocava a janela 1920x1080 ancorada em
  (0,0)) e **nascem em tela cheia pelo `ToggleFullscreen` do compositor
  no primeiro mapa**; o **`xorg-xwininfo`** viaja na dose e o
  `craft-dump` ganha a **seção das janelas X11** (a geometria REAL e a
  âncora absoluta — o parser std-only é testado). A forense de 1h30 do
  áudio: o **`51-elite-audio-routing.conf` do WirePlumber** (o fone A2DP
  **não cai ao HFP** na chamada — `bluetooth.autoswitch-to-headset-profile
  = false`; o `restore-target` calado; o **microfone USB dedicado no
  trono da captação** a 3000; o loopback de monitoramento e o HDMI/DP a
  500) viaja no pacote e chega aos homes absent-only, e o
  **`elite-daemon` ganha o SEGUIDOR DE STREAMS** (quando o
  `@DEFAULT_SINK@` troca de dono — fone Bluetooth, USB, cabo P2 — todos
  os sink-inputs ativos migram para o novo trono: a ligação em andamento
  nunca fica presa na caixinha; o `@DEFAULT_SOURCE@` NUNCA é tocado); o
  **`elite-tune` veste o `Auto-Mute Mode` da ALSA** (o fone P2 corta a
  saída traseira; o `alsactl store` persiste e a certificação mostra o
  estado por placa). A **cura do Canal**: a run #361 do
  `publish-packages.yml` morreu em 1m31s — o F34 vestiu `cliphist` e
  `wl-clipboard` no `depends=` e o **belt de F33 nunca os viu** (a lei
  E75.1 tem DOIS lados: o depends pede, o belt veste o ambiente de
  build); o belt fecha o par (+ o `power-profiles-daemon`) nos dois
  ramos e a suíte crava o contrato. O **`gpu-screen-recorder` vira
  `optdepends`** (ele é CLI-only, sem `.desktop`: quem não grava não
  carrega o motor pela dose) e o **`craft-portal-chooser` só veste os
  botões Gravar quando o binário está no PATH** (a sonda pura; uma
  gravação em curso segue com o Parar). O **`craft-pick` vira wrapper
  fino sobre o `--dmenu`** (o bin GTK4 de era sai do toolchain — o
  minimalismo Rust/GTK4; a interface CLI, o pidfile/toggle e os exit
  codes 0/1/2 100% preservados para os chamadores). A **higiene da
  sessão**: o `lxqt.conf` PRESENTE sem `icon_theme` ganha o
  `Papirus-Dark` com backup (o Oxygen do `lxqt-policykit-agent` morre
  também no arquivo que o liblxqt escreveu vazio) e a **disputa
  `coolercontrold` × LACT** pela mesma ventoinha é NOMEADA (a mão do
  dono em nenhum dos dois é pisada). O `pkgrel` **154 → 155 NO MESMO
  commit** (lei E41).
- **1.0-154 (F34 · O SELETOR UNIVERSAL)**: o `craft-portal-chooser`
  deixa de ser só o seletor do portal de tela e vira o **seletor
  universal da casa** no modo `--dmenu` — a MESMA janela `#portalwin`
  (Rust + GTK4 + layer-shell, pele Obsidiana): a stdin é a lista (linha
  simples ou TSV `rótulo<TAB>valor<TAB>ícone<TAB>subtítulo`), o filtro é
  **fuzzy sem acento/caixa** por rótulo, valor e subtítulo, o teclado
  anda por `Up/Down/PageUp/PageDown/Tab`, o mouse seleciona no hover e
  confirma no clique (rolagem suave), com as flags `--prompt`,
  `--placeholder`, `--lines`, `--width` e `--index`; Enter imprime o
  VALOR (ou o rótulo) com exit 0, Esc/perda de foco é o exit 1 limpo;
  o protocolo do portal (`chooser_type=default`) e os botões de
  gravação (`gpu-screen-recorder`) seguem intactos. O wrapper fino
  **`elite-select`** veste três portas: `power` (Bloquear · Suspender ·
  Reiniciar · Desligar · Encerrar Sessão — a tecla `XF86PowerOff`),
  `clipboard` (`cliphist list` → seletor → `cliphist decode` →
  `wl-copy` — o `W-v`) e `audio-out` (os sinks do `wpctl status` viram
  a lista e o escolhido vira o padrão pelo `wpctl set-default`). O
  `rc.xml` v2.0 troca o `W-v` pelo `elite-select clipboard` e veste o
  `XF86PowerOff` (o `W-a`/`Alt+F1` segue na gaveta nativa de apps); o
  **logind devolve a tecla de energia ao compositor** (drop-in
  `99-elite-power-key.conf` com `HandlePowerKey=ignore` no belt do
  pacote, instalado nos rigs absent-only com `SIGHUP` no logind); os
  **gerenciadores completos ficam nos pacotes oficiais** (`pwvucontrol`,
  `wireplumber`, `blueman`, `iwgtk` + `iwd`, `cliphist`, `wl-clipboard`,
  `gpu-screen-recorder` — o `cliphist` e o `wl-clipboard` entram no
  `depends=` da dose, o `wireplumber` veste o `packages.add` explícito);
  a **faxina** remove a referência de CÓDIGO ao launcher aposentado
  (só o caminho de limpeza `~/.config/fuzzel` fica — a pasta e o
  backup de era viram pó), o `--help` da barra perde a promessa morta
  do botão de apps e as 7 crates seguem sem código morto (clippy
  `-D warnings`). O `pkgrel` **153 → 154 NO MESMO commit** (lei E41).
  A adaptação de hardware portátil/notebook fica para o commit
  dedicado seguinte.
- **1.0-153 (F33 · A FORENSE DO PRE-v153 EM SEIS CURAS)**: o diagnóstico
  da auditoria final entra no código com as seis falhas REAIS comprovadas
  — **(1) O MENU QUE ABRE JANELAS**: a forense do print do dono provou
  que o `Execute` do labwc NÃO corre por shell (`spawn_async_no_shell` →
  `g_shell_parse_argv` + `execvp`): o `;` da F31 chegava COLADO no verbo
  (`argv ['elite-daemon','overlays;','foot',…]`), o daemon recusava a
  porta desconhecida e Atualizar/Limpeza/Snapshots/Telas/Monitor/Discos/
  Auto-suspensão fechavam a gaveta sem abrir NADA — TODO `command` do
  `menu.xml` veste o `sh -c 'fecho; exec utilitário'` provado do W-w (o
  parser GLib entrega a string inteira como UM argv), a dose migra os
  menus de era com backup + juiz xmllint + rollback e `reconfigure` na
  sessão viva; **(2) O ARRASTE DA DOCK IN-PROCESS**: o `wl_data_device.
  start_drag` do DragSource era DESCARTADO pelo labwc (Layer::Top sem
  foco de seat, KeyboardMode::None, conflito com o GtkButton) — o gesto
  vira `gtk4::GestureDrag` com LIMIAR DE 8px (o clique curto segue
  clique, o direito segue menu), o alvo é julgado pela geometria PURA
  (`alvo_do_arraste`), o feedback `.dragging`/`.drop-before`/
  `.drop-after` veste na hora e o `drag_end` reordena por IDENTIDADE
  com a persistência atômica de sempre (comentários + hint preservados);
  **(3) O ÍCONE DA REDE + O PÓS-SONO**: o □ morre pela CANÔNICA — o
  offline veste `network-offline-symbolic` na FRENTE em qualquer meio, o
  render confia na CADEIA DE QUEDA do GTK (`use_fallback`: tema →
  hicolor → Adwaita — o `has_icon` de era mentia sobre o render) e o
  daemon RE-SONDA a rede no retorno da suspensão; na v172 a barra deixa
  de pedir um censo paralelo e o daemon repete uma vez após 3s somente
  se o primeiro resultado continuar offline — o ícone cinza de sempre
  morre; **(4) A MOLDURA DO imv**: o visualizador
  padrão nascia NULO (sem titlebar/borda/botões — o cliente Wayland que
  não negocia xdg-decoration fica NU) — `serverDecoration="yes"` para
  `imv*`/`swayimg*` no rc.xml + o config escuro da casa (`#11111b` e a
  barra de status na fonte da casa); **(5) O ENTERRO DO FUZZEL + O
  SELETOR NATIVO**: o launcher de digitação sai inteiro (packages.add,
  skel, atalho `C-A-space`, CI, dump) e nasce o `craft-portal-chooser`
  Rust+GTK4 — a pele Elite com filtro instantâneo, setas/Enter/Esc,
  ícones reais e o botão de GRAVAR TELA/JANELA (`gpu-screen-recorder`
  entra no depends) na mesma janela do `chooser_type=default` do
  portal; **(6) O TEMA GRUB PRÓPRIO**: a saga termina com a paleta
  Obsidiana EMBARCADA no pacote (`grub-theme/archcraft-elite` →
  `/usr/share/grub/themes/`): caixa de menu centralizada com destaque
  roxo `#a855f7`/`#1e1e2e`, ícones de sistema, barra de contagem
  regressiva e a FONTE `.pf2` LEGÍVEL gerada via `grub-mkfont` no chão
  de cada máquina (o nome real da família lido da seção NAME do pf2
  veste o theme.txt) — o hook da transação, a dose e o stage do
  instalador copiam pro `/boot`, vestem `GRUB_THEME` + `GRUB_GFXMODE=
  1920x1080x32,auto` e o `grub-mkconfig` SÓ quando mudou (a lei E130).
  **Os ajustes finais da auditoria v153**: UM DONO POR CHAVE sysctl
  (a dedup da dose + a vigia entre os DOIS confes — o
  `vm.max_map_count`/`unprivileged_userns_clone` moram SÓ no gaming da
  F16), o TIL LITERAL morre nos `environment(5)` (o skel nasce com a
  linha BASE absoluta e o LOGIN materializa o caminho de usuário; a
  migração escreve o `$HOME` de cada usuário), a PARIDADE `/etc/skel`
  (o skel de era cede o lugar aos mestres do pacote — marcador-gated,
  com juiz e backup), o `GameControllerWakelock` X11 do blueman é
  desarmado no boot Wayland (bloco 10b + dose), o typo `BATEMEM` morre
  no `elite-resume-usb` e os `.bak-elite-*` residuais viram PÓ quando o
  principal está íntegro no juiz. A suíte: contratos da frente 33 nas
  duas porteiras + `cargo test`/`clippy -D warnings` limpos.
- **1.0-152 (F32 · O DRAG-AND-DROP NATIVO DA DOCK)**: a reordenação dos
  pins fixados vira o DnD do TOOLKIT — `gtk4::DragSource` no pin de
  origem carregando o `did` no `ContentProvider` (a IDENTIDADE viaja
  pelo gesto — o endereço volátil de era nunca mais) e `gtk4::DropTarget`
  em cada pin julgando ANTES/DEPOIS pela metade do ponteiro no alvo
  (`drop_antes`: a fronteira exata veste ANTES — zero jitter de 1px na
  divisa). O FEEDBACK de inserção é a barra mauve na costura do alvo
  (`.drop-before`/`.drop-after` — box-shadow INSET na folha mestra, sem
  reflow da pílula enquanto o dono escolhe o lugar), o pin puxado veste
  a borda mauve de sempre (`.dragging`) e o PREVIEW é o snapshot do
  próprio botão (o default do DragSource). O CLIQUE NUNCA VIRA ARRASTE:
  o threshold é o do GTK4 (o drag nasce só do botão esquerdo, o direito
  segue o menu de camada e o meio a nova janela — o release que o grab
  do drag engole chega CANCELADO, e o guard do released veste a defesa
  em profundidade); o fim do gesto é SEMPRE entregue (drag-end/
  drag-cancel — o leave fantasma de pulso eterno que a F28 remendava não
  tem onde nascer: o toolkit é dono do grab de ponta a ponta). O DROP
  VESTE A CASA na mesma respiração: a Vec em memória reordena POR
  IDENTIDADE pura (`reordena_por_drop` — a origem sai da fila e entra na
  costura do alvo; `None` honesto quando a pílula remontou sob a mão ou
  a ordem já veste — zero escrita idempotente), os widgets REORDENADOS
  ao vivo (reorder_child_after não unparenta — o ícone não pisca) e o
  papel persiste ATÔMICO (tmp+fsync+rename da fundação) com a linha
  INTEIRA de cada pin viajando — o comentário de cabeçalho do dono e o
  hint da 2ª coluna (`app_id`) sobrevivem à mudança de posição (6
  contratos unitários: antes/depois, o próprio lugar, o fora-da-pílula,
  o juízo do ponteiro e a persistência completa em carne). O JUÍZO DE
  SLOT DE ERA (F17: arraste_valido/slot_mais_proximo — o motion caseiro
  de 6px/250ms que os alimentava) morre COM o mecanismo: a LEI F17
  segue viva (o gesto nunca sobrevive aos widgets que a remontagem
  trocou — o cancela_arraste varre a casa inteira e desarma limpo; o
  SIGABRT de 20:05:42 não tem réu de novo) e o F27 fica completo —
  O ÍNDICE DE ÉRA MORRE DE VEZ também no caminho do gesto. A folha
  mestra perde as classes mortas de era (`.arrastando`/`.pulso` — a lei
  do CSS morto) e ganha as duas classes de inserção. O carimbo da dose
  nasce do Cargo (1.0-152 no Cargo.toml da dock junto do pkgrel 152 —
  lei E41 no MESMO commit). A porteira: 2568 contratos · 0 falhas · 5
  pulos honestos (2 × labwc do Canal + 3 × raiz/NVIDIA do userns) · GO
  — cargo test 319/0 (6 novos F32 − 2 F17 mortos) · clippy
  --all-targets -D warnings LIMPO na toolchain 1.100.0 (o núcleo E a
  GUI — um sysroot local de GTK 4.18 + layer-shell 1.0.4 vestiu no
  sandbox o juiz que era só do Canal) · shellcheck -S warning -x ZERO
  avisos na casa inteira.
- **1.0-151 (F31 · A RODADA DO DUMP-150 — as 7 frentes em ponta a ponta)**:
  a dose colhe o dump de sessão do rig 1.0-150 (RX 7600 + Ryzen 5 5600)
  e cura TODAS as falhas reais com prova no papel. **(1) rc.xml:** a
  migração F29-a alarga a porta — o fóssil `MoveTo` com acento
  (`"center"`) morre em QUALQUER eixo/ordem de atributo (o x-only e o
  y-only de rig seguiam vivos; a placement `center` veste todo
  toplevel) e o juiz do craft-dump passa a ler só as TAGS (o cabeçalho
  v1.9 que DOCUMENTA o fóssil morto em comentário não é réu — o papel
  limpo enfim sai VÁLIDO). **(2) craft-osd:** o SIGABRT duplo
  (17:05:07/17:06:12 — TODO print da sessão nascia morto) era o
  `is_supported()` correndo em `main` ANTES do `gtk_init` do
  Application — o macro assert do gtk4-layer-shell vira pânico, o
  `panic="abort"` vira signal 6; o juízo muda para DENTRO do activate
  (a ordem da barra/dock), a região de entrada vazia veste no
  `realize` de verdade (o realize manual era no-op sem superfície), a
  SONDA DO SOQUETE em main devolve a queda honesta ao display QUEBRADO
  (o GTK termina o programa no `gtk_init` falho sem volta ao Rust — um
  `UnixStream::connect` SEM GTK nenhum julga o `WAYLAND_DISPLAY` morto
  ANTES do Application nascer) e o pânico deixa EVIDÊNCIA no
  `~/.cache/elite/osd.log`. **(3) dock:** o
  arraste por ponteiro com salvamento atômico segue a lei de sempre
  (F5/F17/F20), a AUTOLIMPEZA nasce — `poda_fosseis_pins` ceifa o
  launcher-helper (`hydra_plus`) e a duplicata do PAPEL em toda
  remontagem (a leitura pulava e a linha atravessava TODOS os boots) —
  e a MESA CORRENTE sobrevive ao próprio daemon: `$XDG_RUNTIME_DIR/
  elite/desk` persiste em todo define/pulo/aprendizado e o nascimento
  RESTAURA (o trio que renascia no meio da sessão voltava amnésico à
  mesa 1 — a dock inteira mentia). **(4) overlays:** o FECHO UNIVERSAL
  nasce — `BusReq::FechaOverlays{who}` no bus (o daemon desce a
  gaveta `nwg-drawer` — que não é cliente do bus — E o broadcast desce
  os menus de camada de barra/dock), a porta CLI `elite-daemon
  overlays` e TODO item do menu.xml que abre janela veste a porta
  ANTES (a gaveta travada sobre a janela nova morre); a guarda de foco
  das overlays fica CARÊNCIA PURA (o FALSE pós-300ms colhe mesmo sem o
  TRUE primeiro — o menu que nascia sem palco ficava aberto até o
  Esc). **(5) ícones flatpak --user:** a LENDA da não-expansão morre
  com prova — o parser do labwc EXPANDE `~` e `$VAR` no
  environment(5) (`buf_expand_tilde` do session.c); a linha
  `XDG_DATA_DIRS` veste o `~/.local/share/flatpak/exports/share` na
  frente (TODO app GTK da sessão vê os galpões — a export do autostart
  NÃO vaza aos filhos do labwc), o cinto propaga no bus da sessão, a
  migração F31 veste os rigs vivos (backup datado, idempotente, o
  personalizado intocado) e a dock ganha o cinto do
  `IconTheme::add_search_path` (a cura do HytaleLauncher quebrado). **(6)
  Alt+Tab fullscreen:** a classe é bug de labwc curado upstream (#3344
  — a corrida do `xwayland_view_set_activated`, fechado com
  `xwayland_flush`); a casa veste o contrato de que nenhum cliente
  layer-shell seu segura `KeyboardMode::Exclusive` (o input volta 100%
  ao jogo) e o OSD deixa de engolir cliques (região de entrada vazia
  aplicada de verdade). **(7) rede + GRUB:** o direito do botão vira
  ISOLAMENTO ESTRITO (o `net_mode` decide o alvo: cabo → `networkctl`
  só, Wi-Fi → `iwd` só — o outro meio JAMAIS é tocado; a era alternava
  o meio ATIVO e a rota morria com o Wi-Fi dormindo), a escada de
  ícone da rede mata o □ quebrado (o primeiro nome que o tema VIVO tem
  veste — o último degrau existe em qualquer chão), o tema GRUB do
  CRIADOR volta (`archcraft-grub-theme` no depends= — os rigs recebem
  na MESMA transação; a linha `GRUB_THEME` NASCE quando o tema existe
  no disco, o scriptlet do tema só substitui linha existente) e o tema
  GTK4 vira o REAL (`Adwaita` + `prefer-dark` — o sufixo `-dark` é
  GTK3-ism sem tema no disco que pintava a mistura escura-sobre-escura
  do pwvucontrol) com a guarda de legibilidade das abas
  (`@window_fg_color`). O VERSION da barra nasce do CARGO (`env!` — o
  literal `1.0.147` jurava a frente errada no dump) e o pkgrel veste
  150→151 NO MESMO COMMIT (lei E41).

- **1.0-150 (F30 · A RODADA DE ELEVAÇÃO DE QUALIDADE — contratos
  comportamentais)**: a dose executa a rodada dedicada do dono (sair do
  grep estático para **contratos comportamentais reais, borda e
  concorrência**, com a regra anti-testes-vazios: todo contrato novo é
  capaz de falhar, nenhum existente foi enfraquecido). O ACHADO
  CAPITAL: **a migração F28-a do elite-post-upgrade era um NO-OP em
  produção desde a 1.0-148** — o intermediário `MoveTo x="center"` que
  ela veste é o fóssil silencioso da F29-a POR DESENHO, e o juiz
  semântico `labwc-actions` (que viaja NO PACOTE — todo rig o tem no
  PATH) rejeitava o papel renovado e o backup restaurava os fósseis
  originais; o teste de era nunca pôs o juiz no PATH e a no-op era
  invisível. A cura: o juízo SEMÂNTICO veste o papel FINAL da F29-a (o
  intermediário julga só o bem-formado) e a fase 45 veste o juiz no
  PATH do rig de mentira + o rc.xml migrado casa no parser DE VERDADE
  (`xml_ok` + `labwc-actions`) + o caso do rc.xml CORROMPIDO prova o
  rollback byte a byte (zero perda do dono). A **FASE 6.1 nasce**
  (tests/phases/61-caos.sh, 21 contratos comportamentais): o
  META-JUIZ (o craft-audit rejeita papel lixo — um juiz que não sabe
  recusar certifica qualquer coisa), as BORDAS do elite-power (modo
  inválido rc 2 · máquina SEM hardware → voz rc 3 · restore rc 0), a
  RAJADA do modo (4× `modo jogo` no mesmo instante — o flock da F28
  provado em carne: um veste, o snapshot íntegro), o ECO do veste_no
  (a segunda passada NÃO escreve no sysfs — o mtime dos knobs parado,
  a lição do SMU do dump de 3h50 provada comportamentalmente) e o CAOS
  do debloat worker (os bytes do heredoc do hook num rig de mentira
  com pacman de estado: a rajada de 4 workers vira UMA remoção e UM
  install de cada no banco — a era do dump eram SEIS `-Rns` — e a
  segunda passada é no-op). As bordas do IPC do núcleo ganham 2
  contratos unitários (quadro len=0 → `Truncated`; payload lixo →
  `Json` — nunca pânico no leitor) e a fase 1 ganha o contrato dos
  BITS do git index (units/drop-ins/configs do skel `100644` · bins
  `100755` — o systemd-analyze cala e o pacote entrega o modo nativo).
- **1.0-149 (F29 · O MODO DE JOGO UNIVERSAL — o snapshot exato, o
  gamemoded ouvido, o afinador de Flatpaks e a curadoria de pacotes)**:
  a frente 29 refaz o Modo de Jogo para **qualquer hardware** (AMD,
  Intel, NVIDIA, híbridos) com **snapshot e restauração exata** em
  `/run/elite/game-state.json` — o estado REAL de cada knob modificado
  (governor, EPP, boost/no_turbo, DPM/pp da AMD, mínimos da Intel,
  `split_lock_mitigate`) é fotografado ANTES da primeira escrita e
  devolvido **byte a byte** na saída (ou no arranque do daemon após um
  crash — `/run` é tmpfs: o reboot nunca herda fantasma). A descoberta
  da frente: **o F23 de 1.0-148 nascia MORTO** — dash/bash executam
  comando a comando e as funções `liga_vrr`/`veste_nice_jogos`/
  `pp_mode` definidas no rodapé **não existiam** quando o corpo as
  chamava (o VRR/renice/pp nunca vestiu de verdade), e o
  `exec 9>lock 2>/dev/null` de era **persistia o 2>/dev/null no shell**
  engolindo TODO o stderr do elite-power desde a F28 — as funções agora
  moram ANTES do corpo e o `command exec` abre o fd sem a mordaça (a
  lei da casa: nada morre calado). O **gamemoded ganha o ouvidor**: o
  `ClientCount` do `com.feralinteractive.GameMode` no D-Bus de sessão
  veste/devolve a pilha COMPLETA (governor+EPP+boost+GPU+split_lock+VRR+
  renice) sem rajada de pkexec — o jogo que linka a libgamemode pede
  sozinho, a **trava manual do dono vence** o último cliente e o
  `/etc/gamemode.ini` (renice=10 · ioprio=0 · inhibit_screensaver=1)
  nasce preservando customização. O **elite-flatpak-tuner** nasce com
  units `--user` `.path`/`.service` nos DOIS galpões de exportação: a
  base global `MESA_SHADER_CACHE_MAX_SIZE=12G`, o perfil gaming
  (`--talk-name` do GameMode + `--device=input` + `AMD_VULKAN_ICD=RADV`
  na AMD + Wayland puro no Sober) — idempotente pelo `--show`. A
  **curadoria de pacotes**: o par **ufw/gufw sai da dose** (sob demanda
  como a impressão — a limpeza F29 ceifa os fósseis e o debloat veda a
  volta), o **extrator padrão completo** volta (xarchiver +
  thunar-archive-plugin + unzip/unrar/tar/xz/zstd/gzip/bzip2 — o
  file-roller sai, zero redundância) e o mimeapps casa TODO formato
  (.zip/.7z/.rar/.tar/.gz/.bz2/.xz/.zst) respeitando a escolha do dono.
  O **craft-audit ganha o juiz `desktop-resolve`** (TODO lançador
  VISÍVEL com Exec/TryExec bin real e Icon resolvendo — a lição do
  gearlever vira gate bloqueante) e o **craft-dump pericia o jogo sem
  contradição** (fio × snapshot, gamemoded + ClientCount, vendors
  CPU/GPU por id PCI, overrides do tuner). A CI ganha a **fase 5.9**:
  os rigs AMD/Intel/NVIDIA de mentira vestem o jogo pelo seam
  `ELITE_SYSROOT` e provam ativação, restauração exata, idempotência e
  a ausência de erro com nós opcionais ausentes. **A rodada do dump de
  3h50** (a sessão real RX 7600 + Ryzen 5 5600): o botão de rede ganha
  o **CABO de verdade** (o direito alterna o MEIO ATIVO — o verbo
  `Ethernet{on}` novo no fio veste `networkctl down/up` pela regra
  polkit manage-links de era que JÁ esperava por ele; o dump provou o
  dono preso no cabo morto segurando a rota padrão), o
  **DefaultLimitNOFILE=65536:2097152** veste nos gerenciadores de
  sistema E de usuário (belt + migração — os segfaults de fd do
  Discord 3×/steamwebhelper/Firefox do `ulimit -Sn=2048` morrem no
  próximo login), o **SMU da RDNA3 ganha o juízo de eco** (o MODE1 do
  dump às 10:45:25 é o reset de SUSPEND — 'OOM killer disabled' na
  entrada do sono; a mitigação é o `veste_no`: o sysfs só ouve quando
  o valor DIFERE, a rajada high↔auto para de acordar o firmware), o
  **debloat ganha flock + re-checagem** (os 6 `pacman -Rns`
  duplicados das 12:02:36/58 — dois workers de transações coladas; o
  inotify-tools sai dos fósseis do dump: é depends= desde a F16.2, a
  lista casa com o worker), o **guard da dock lê o exit status** (o
  single-instance que sai 0 limpo aposenta em silêncio — o falso
  'firefox.desktop morreu sem mapear' com o firefox focado), o
  **items-changed da barra ganha coalescedor** (a rajada de 4–6
  re-afirmações vira UM gesto) e a **higiene do juiz**: o craft-audit
  sem verbo é pedido de ajuda (rc 0 — o 'indisponível' do
  colecionador era o contrato torto) e o craft-dump prova o ulimit
  vivo + o censo de coredumps — 148→149 NO MESMO COMMIT (lei E41).

- **1.0-148 (F28 · A CONSOLIDAÇÃO do dossiê-unificado — a gramática de
  centralização de verdade, o juiz `labwc-actions`, a fronteira da
  transação, a dock consciente de mesa, o modo jogo estritamente manual,
  o MPRIS anti-zumbi e o GRUB de volta ao tema padrão do Archcraft)**:
  o journal da 1.0-147 registrou `Invalid action: MoveToCenter` ×8 — a
  F27 trocou o fóssil `Center` de era por OUTRO fóssil; a gramática
  canônica do labwc-config(5) veste de vez: `<action name="MoveTo"
  x="center" y="center" />` no mestre (v1.8) e a **migração F28**
  cobre as DUAS lendas nos rigs vivos com **escrita atômica**
  (mktemp no mesmo dir + `sync -f` + `mv -f` rename), **backup
  datado** por carimbo (idempotência de papel), **validação de dois
  juízes** (bem-formado + o novo `craft-audit labwc-actions`) e
  reconfigure na sessão viva — a porta `juiz-f28` da CI pericia o rig
  de mentira na fase 45 (gramática vestida, backup único, segunda
  passada no-op, nenhum tmp órfão). O **juiz `labwc-actions`** nasce
  no craft-audit (a blacklist certificada `ACOES_INVALIDAS_LABWC`
  gêmea da do craft-dump) e a fase 40 o aponta ao mestre; o smoke 57
  sobe o labwc headless COM o rc.xml da casa no $HOME e o
  `Invalid action` do arranque é réu executivo. A **transição de
  upgrade vira atômica de verdade**: o recomeço do trio (barra/dock/
  daemon) não morre mais DENTRO da transação do pacman — a dose
  respeita a fronteira do `db.lck` (scriptlet = o hook
  PostTransaction é o dono; o hook spawna o worker
  `elite-sessao-recomeco` desacoplado que espera a fronteira e veste
  com os bytes comprometidos; a dose manual recomeça na hora). A
  **dock veste o contexto de mesa**: app aberto SÓ em outra mesa — o
  clique esquerdo LANÇA nova instância na mesa atual (fim do
  sequestro de foco que puxava o dono de volta para a mesa 1; a
  meia-luz `.outra-mesa` segue marcando quem mora longe) e o foco em
  outra mesa é gesto EXPLÍCITO do item novo "Focar janela em outra
  mesa" do menu do direito. O **arraste da dock sobrevive ao ponteiro
  que sai da superfície**: o `connect_leave` da pílula veste o fim
  que o release perdido nunca entregou (a ordem salva na hora, o
  pulso de 300ms deixa de piscar eterno), as escritas de pins unificam
  no `write_atomic` (fsync + guarda de sequência) e o carimbo de
  versão nasce do `CARGO_PKG_VERSION` (o log não jura mais "0.1.0").
  O **modo jogo vira estritamente manual e idempotente**: o verbo
  repetido é eco sem spawn (a rajada de 4× `pkexec elite-power modo
  jogo` às 20:27 morre no juízo puro), o `elite-power` veste flock de
  execução em voo no verbo `modo`, o log de fusão conta QUANTOS
  pedidos fundiu de verdade (a frase de era narrava fusão pós-spawn
  sem fundir nada) e o clique direito do assento da barra herda o
  debounce de 300ms do esquerdo. O **MPRIS mata os zumbis**: o
  recenso periódico (5s) lista os nomes vivos do barramento e ceifa
  da mesa quem não mora mais lá (o player travado que ficava
  "Tocando" para sempre e o fantasma da queda do bus morrem com voz
  no log). O **GRUB volta ao tema padrão do Archcraft**: o theme.txt
  customizado da Elite sai do pacote/repositório, os castelos de era
  (`/boot` e `/usr/share`) são ceifados, o `GRUB_THEME` é RESTAURADO
  para `archcraft/theme.txt` quando presente no disco (senão comentado
  limpo — a linha viva morta nunca existe) e o `grub-mkconfig` segue
  a lei E130 (só quando mudou); a ceifa do tema archcraft do
  post-transaction morre. A **vigília do lock sobrevive ao
  congelamento**: a espera do parto do hyprlock que atravessa um
  suspend (parede ≫ 15s monotônicos) ganha segunda janela pós-resume
  — o braço só desarma quando o lock não mapeou com o mundo girando.
  O **craft-dump amplia o papel**: castelos de temas GRUB listados,
  80 linhas do pacman.log (a dose legível pós-reboot) e a semântica
  labwc ampliada com os dois fósseis. A **CI vira juiz de regressão**:
  fase 45 (rig de mentira da home), `labwc-actions` na 40, o
  `Invalid action` executivo na 57, o **juiz de zeros `.unwrap()`**
  (58 locks envenenáveis viraram `unwrap_or_else(|e| e.into_inner())` —
  o SIGABRT de mutex não tem onde nascer) e o `cargo clippy -D
  warnings` como gate na fase 30.
- **1.0-147 (F27 · O DOSSIÊ V2 vira a dose dos gestos e do escuro
  universal — o crash da dock, a janela isolada do player, a gaveta do
  Alt+Tab, o verbo de centralização QUE NUNCA FOI AÇÃO e o escuro
  nativo do root)**: o `coredumpctl` do dossiê registrou `SIGABRT` no
  `craft-dock-rs` (PID 1113, 20:15:33, logo após reordenar ícones por
  arraste). Sem backtrace disponível, a classe de pânico morre por
  DESARMAMENTO ESTRUTURAL: o estado do arraste carrega SÓ o botão
  (identidade) — TODO endereço da `Vec` nasce derivado por
  `position()` no instante do gesto (o índice volátil de era — o réu
  da classe `Vec::remove` fora dos limites — sai do estado de vez) e o
  `set_hook` forense escreve a localização do pânico no `dock.log`
  ANTES do abort (o `panic="abort"` de E151 segue; o core nunca mais
  morre calado). Os gestos da dock ficam COMPLETOS: **clique do meio
  abre nova janela** do app (o mesmo verbo do item do menu, sem abrir
  o menu — o "meio que encerra" de E151 morre documentado), **scroll
  cima/baixo alterna o foco entre as janelas** do app com 2+ instâncias
  (o anel do clique ao contrário — `cycle_prev` puro na casa dos
  testes) e o menu do direito ganha o plural honesto
  ("Fechar janela(s)"). O **foco do player** vira escada de duas
  passadas: a primeira casa a janela PELO TÍTULO DA FAIXA (o trace do
  dossiê fotografou o clique só disparando `Raise` no
  `firefox.instance_1_35` — a mídia em janela isolada nunca recebia
  foco; o toplevel do YouTube Music carrega "Hotel California" no
  título) e só então a identidade genérica do app decide. A **gaveta
  de aplicativos desce em TODA ativação** de toplevel (o E150 de era
  só via a TRANSIÇÃO de foco — o Alt+Tab com o `nwg-drawer` vivo
  deixava a janela ativada no fundo e o overlay na frente). O **rc.xml
  troca o `Center` QUE NUNCA FOI AÇÃO do labwc pelo `MoveToCenter` de
  verdade** (labwc-actions(5) — as 8 windowRules de utilitários
  seguiam INERTES desde a F14; o auditor da casa já nomeava o réu) com
  migração cirúrgica idempotente nos rigs vivos (backup
  `.bak-elite-f27`, sed só na ação, o personalizado intacto). O
  **escuro NATIVO veste de ponta a ponta**: o `/root/.config` ganha os
  confs da casa (gtk-3.0/gtk-4.0 `Adwaita-dark` + `prefer-dark` — o
  GParted GTK3 abre escuro na ponte X11; o qt6ct com a paleta
  elite-dark — o btrfs-assistant Qt6 idem, via
  `QT_QPA_PLATFORMTHEME=qt6ct` veste de LEI no braço root), o F22-c
  alinha o `Adwaita-dark` (o Catppuccin divergia do settings.ini), o
  §10 do escuro entra APPEND-ONLY no autostart fóssil (o grep na
  porta, backup único) e o flatpak veste
  `GTK_THEME=Adwaita-dark` (override `--user` idempotente — o tema
  NATIVO do toolkit, nunca CSS custom; a geometria segue intacta). Os
  **tooltips contam todos os gestos do ponteiro**: a bateria ganha
  estado vivo (percentual + carregando na rodada do belt), o bluetooth
  dinâmico herda a dica de scroll, o player promete o foco da janela e
  os ícones da dock ensinam os quatro gestos. Provas: porteira GO
  2345/0/18; python ET parse de rc.xml/menu.xml; a bancada da dose
  (primeira rodada veste, segunda é silêncio — idempotência, o
  personalizado intocado, o qt6ct renovado com backup); pkgrel
  146→147 NO MESMO commit (lei E41).

- **1.0-146 (F26 · A AUDITORIA FORENSE DO DUMP-145 vira o fechamento
  arquitetural — a tecla morta, o sinal perdido, a fronteira do lock, o
  dconf divergente, o online mentiroso e o papel que não viaja)**: o
  `W-Escape` apontava para um `elite-sessao` que a reescrita F7 NUNCA
  definiu — o menu.xml ganha o `<menu id="elite-sessao">` com as quatro
  ações de sessão (Ajuda/Bloquear tela/Suspender/Encerrar sessão) e o
  root-menu o REFERENCIA por `<menu id/>` (zero duplicação: uma ação,
  um lugar; a definição mora ANTES do root — o parser do labwc resolve
  a referência na ordem do documento). O **JUIZ CRUZADO ShowMenu ×
  menu-id** nasce em três casas (`craft-audit menu-xcheck`, a fase 4 da
  porteira e o veredito de XML do craft-dump) — a tecla morta que
  nenhum "VÁLIDO" de sintaxe via nunca mais nasce. O `craft-dock
  toggle` vestia a âncora `^/usr/local/bin/craft-dock-rs$` que NUNCA
  casava o cmdline real (o elite-daemon spawna pelo nome — o dump
  fotografou `cmdline: craft-dock-rs`): o wrapper veste `pkill -x`
  (COMM exato, imune ao argv[0] e ao editor com o fonte aberto) — o
  W-S-d volta a viver. **A FRONTEIRA DO WORKER DE DEBLOAT**: os hooks
  pós-transação correm DENTRO do pacman-mãe (a janela do dump: hooks às
  12:04:23-27, `-Rns` às 12:04:28 com o lock piscando livre um instante
  ANTES do último hook terminar) — o hook NOMEIA o pacman-mãe
  (caminhada de ancestrais pelo /proc) e o worker espera o PROCESSO
  morrer além do `db.lck` (comm conferido: o PID reciclado não engana).
  O `elite-post-upgrade` veste o override **`--system`** do gearlever
  antes da porta `--user` e o quarteto gsettings por chave INDEPENDENTE;
  o `elite-tune` 8c/8d e o heal alinham o dconf ao **Adwaita-dark** da
  F24 (o fóssil v2 de autostart SEM cabeçalho — quem lança binário da
  casa é entrega da casa — ganha juízo: a divergência `dconf ×
  settings.ini` morre). O `elite-clean` veste as guardas `|| true` nas
  srun sem guarda (o `set -euo pipefail` nunca mais mata o motor), o
  `paccache -rk1` ÚNICO (a mesma régua do `--post-update` e da dose), a
  varredura `.bak` do gtk-3.0/gtk-4.0 (o resíduo F24) e PERDE a
  instalação/remoção de pacotes (a higiene mora SÓ no `elite-dose`
  higiene_e132/ADOCAO). **A REDE**: o par `RequiredForOnline=routable`
  nos DOIS mestres + o drop-in `systemd-networkd-wait-online.service.d/
  10-elite-any.conf` com `--any` — o network-online dispara com
  QUALQUER link roteável (o rig wifi-off/cabo-vivo do dump nunca mais
  "offline" com a rede no ar); a SATA veste o `ENV{DEVTYPE}=="disk"`
  da regra NVMe. **O CRAFT-DUMP v3** ganha o modo `--forense` (as
  seções [1]-[9] da perícia ad-hoc passam a ser da casa): repo
  detectado em TRÊS camadas (`ELITE_REPO`, `git rev-parse` do cwd,
  caminhos padrão — a seção da árvore nunca mais sai vazia), arquivo
  INTEIRO (zero truncamento — binário é nomeado e pulado) e a seção
  NOVA de **Filesystem & Snapshots** (findmnt, subvolumes btrfs,
  snapper, hooks snap-pac, os últimos snapshots com a descrição).
  **A CAUSA RAIZ DA CI VERDE-COM-BURACO**: o prebuild do juiz
  (`craft-audit`) corria cargo da raiz do repo — sem manifest — e morria
  calado; o juiz nunca subiu na CI (a run 610 @ 1.0-145 nomeia os
  pulos): o `--manifest-path crates/Cargo.toml` o ressuscita (a porteira
  local: 2324 contratos · 0 falhas · 5 pulos — dez contratos de juiz
  voltaram a julgar) e o **fóssil falso** do `craft-logout` morre da
  mordaça (ele é o encerrar ordeiro vivo; o fóssil de E143 era o menu
  fuzzel `craft-power`). pkgrel 145→146 (lei E41, NO MESMO commit).
- **1.0-145 (F25 · O PLAYER MPRIS REESCRITO DO ZERO — a bancada real
  após a 1.0-143/1.0-144 refutou o "já reescrito": metadados congelados
  ao fechar abas de navegador, perda de informação ao pausar/trocar de
  faixa, dessincronização entre players e estados fantasmas na top
  bar)**: o `mpris.rs` de era (PropsRaw, funde_track, LKG, carência,
  graça, ticker de posição) é APAGADO e renasce como o motor D-Bus
  reativo limpo — `ListNames` + `GetNameOwner` + `Properties.GetAll`
  no descobrimento; `NameOwnerChanged` registra quem nasce e apaga da
  memória quem morreu; `PropertiesChanged` PARCIAL veste só o que veio
  (o PlaybackStatus sozinho nunca apaga a ficha), Metadata PRESENTE
  substitui a ficha inteira (o vídeo sem `xesam:artist` não herda o
  artista anterior) e Metadata vazio/sem título ZERA a aba fechada na
  hora. **A ARBITRAGEM DETERMINÍSTICA**: tocando com título (o
  anúncio de reprodução mais recente) → pausado com título (o mais
  recente) → quadro inativo; o Parado nunca veste. **OS VERBOS
  ASSÍNCRONOS** por thread própria ao bus_name do player eleito (o
  bus.sock nunca espera; o player que fechou é silêncio honesto) com
  refresco coalescido GetAll pós-comando. **O CONTRATO**:
  `MediaState` só com o que a pílula consome (`active`, `player_name`,
  `status` estrito `MediaStatus`, `title`/`artist` strings,
  `can_next`/`can_previous`/`can_play_pause`) — `position_us`/
  `length_us` e o ticker morrem; o snapshot de boas-vindas manda
  SEMPRE o quadro (a barra que reconecta hidrata na hora). **A PÍLULA
  DA TOP BAR**: desce limpa (o contêiner inteiro) quando inativa, sem
  título ou Stopped; "Título — Artista" ou só "Título"; rótulo MARKUP
  ESCAPADO (`glib::markup_escape_text`) e truncado em CARACTERES
  (emoji/acento nunca partem); o pausado veste o ▶ e a meia-luz
  `.pausado`. Sobrevivem: o `playerctld` nunca é player, a privacidade
  do mensageiro no navegador e a escada de foco do clique direito. Os
  55 contratos de era sobre o mpris antigo viram lápide e o bloco F25
  contrata o motor novo; `vivo_o_player_mock_do_bus` cobre dois players
  D-Bus de verdade (censo, pausa parcial, troca sem artista, aba
  fechada, arbitragem, morte do dono, verbo ao eleito). Porteira GO.

- **1.0-144 (F24 · A ESTABILIZAÇÃO ARQUITETURAL — a missão do dono com
  o dump-143 periciado de ponta a ponta)**: um commit de escopo, o
  pkgrel 143→144 na lei E41. **O CINTO ARMADO** — o
  `StartLimitIntervalSec/Burst` das três units `--user` muda para a
  seção `[Unit]` (o belt do crash-loop estava DESARMADO: 'Unknown key
  in [Service], ignoring' ×3 por daemon-reload, 5 subidas/10s nunca
  contaram). **O RÁDIO DE VERDADE** — `NetworkState.wifi` (a foto do
  `net.connman.iwd.Device.Powered` + Station + SSID) viaja no quadro
  INTEIRO mesmo com o cabo vencendo o juízo (a cura do ícone 'Wi-Fi
  desligado' mentiroso com wlan0 conectado) e o novo verbo
  `BusReq::WifiRadio` veste o Powered no D-Bus pelo daemon — o
  DIREITO da barra desliga o LED da placa de verdade, o SCROLL segue
  exibição pura. **A DOCK CRUZA A MESA** — o clique em app aberto só
  em outra mesa ATIVA a janela (o labwc troca o viewport) e a bolinha
  meia-luz `.outra-mesa` (mauve a 45%) acende no lugar do vazio; a
  varredura dupla dos pins mata o fantasma que atravessava os boots.
  **A CASCA SEPARADA DOS APPS NATIVOS** — as injeções globais saem dos
  `gtk.css` 3/4 (titlebutton/windowcontrols/switch/button/list; o véu
  de seleção F18 fica), `Adwaita-dark` no GTK3 + `prefer-dark`, o
  `themerc-override` veste titlebar AMOLED `#0a0a0f` com botões
  neutros mínimos e a gaveta suaviza os squircles (placa quase
  invisível, mauve só no hover). **O DEAD CODE FORA** — os campos
  mortos da F23 (`MediaState.volume/art_url`, `GameModeState.game`,
  `gpu_performance`) e a árvore de era do direito da rede saem do
  contrato e da barra. **O GEARLEVER FLATPAK VESTE O GSK_RENDERER
  DENTRO DO SANDBOX** (`flatpak override --user --env=` idempotente —
  a corrida do desktop-id e a fronteira do env nomeadas). **O
  EMPACOTAMENTO** — o belt master do `dock.css` chega ao lar
  (entrega absent-only do `sync_skel`), o debloat ganha voz (rc+stderr
  no log) e retry contra o `db.lck`, o rtkit ganha o try-restart do
  scriptlet. Porteira GO 2265/0.

- **1.0-120 (FRETE 1 DA AUDITORIA DO DUMP-119 — O DEBLOAT DESACOPLADO
  DO db.lck, O FIREFOX NO ENVIRONMENT, O GRUB NORMALIZADO A-4 E O
  SCX-LAVD COM FALLBACK)**: a perícia do dump vira código em UM
  commit. **C-1/L-2** o `elite-post-transaction` para de mentir — o
  hook libalpm corre DENTRO do pacman com o db.lck PRESO (a prova: as
  8 remoções de `-Rns` mortas no mesmo segundo 18:10:11 do jornal); a
  remoção veste o **WORKER oneshot desacoplado** (`systemd-run
  --unit=elite-debloat --collect`: espera o lock sumir com teto
  honesto de 120s e executa **UMA invocação atômica** `pacman -Rns
  --noconfirm <alvos>`; o colar `ELITE_DEBLOAT_CHILD` mata a recursão
  na porta; os blocos irmãos firefox/iwgtk saem do lock junto); a
  whitelist fica **EXPLÍCITA** (waybar, udiskie, networkmanager,
  networkmanager-openvpn, nm-connection-editor, brave-origin, connman,
  connman-gtk, xarchiver, wpa_supplicant e o **python-pywal órfão da
  E201** — um pacote SÓ sai se está NA LISTA) com a **trava L-1** em
  carne (os adotados da `packages.add` E200 F3 — cups,
  system-config-printer, simple-scan, sane-airscan,
  gnome-disk-utility — JAMAIS são alvo, nem por edição descuidada).
  **L-9** o `/etc/environment` veste `BROWSER=firefox` +
  `MOZ_ENABLE_WAYLAND=1` na nascença (E12 do customize) e nos rigs
  vivos (migração idempotente no post-upgrade e no tune — os pins da
  dock e o mimeapps.list já migravam no bloco E199 F1). **A-4** o
  cmdline do GRUB é **NORMALIZADO para aspas duplas** nos DOIS portões
  (o upstream archcraft entrega aspas SIMPLES e TODO sed da casa casava
  NADA — o splash duplicado e o fóssil de ~05/nov sobreviviam a cada
  dose; o `_ensure_token`/`ensure_cmdline_token` agora **PROVA** com o
  grep depois do sed: sem prova, sem voz) e o **scx-lavd é habilitado
  sem depender do kernel vivo** (a `ConditionPathExists=/sys/kernel/
  sched_ext` da própria unit é o fallback: kernel sem sched_ext PULA
  no boot e nunca FAILS — o próximo kernel com sched_ext veste o lavd
  sozinho). O `pkgrel` **119 → 120 NO MESMO commit** (lei E41).

- **1.0-121 (FRETE 2 DA AUDITORIA DO DUMP-119 — A REDE
  DETERMINÍSTICA A-1, O FOOT DECAPITADO C-2/L-4, O ESCURO GARANTIDO
  C-3 E O FANTASMA DO RC.XML L-5)**: a segunda frente da perícia em
  UM commit. **A-1** o `systemd-networkd` FUNDE todos os `.network`
  que casam e quem vem primeiro no nome manda nos valores únicos — os
  `20-*.network` do `cachyos-settings` vinham na frente dos mestres
  de era e o `enp7s0` desconectado herdava o
  `RequiredForOnline=routable` deles (networkctl preso em
  `Online state: partial`, a prova do dump-119); a cura em camadas:
  os mestres sobem para o **prefixo `10-*`** (a precedência lexical
  da fusão é da casa para sempre) com `Type=ether/wlan`,
  **`RouteMetric` 100/600** e **`RequiredForOnline=no/routable`**
  explícitos + **drop-ins neutralizadores** plantados no `/etc` de
  ADMIN (o rm dos `20-*` seria revertido a cada `-Syu`; o `.d/` é
  persistente) + a migração nos DOIS portões (transação e dose:
  `10-*` vestem, os nomes velhos **aposentam** com `.bak`, e o
  **`networkctl reload`** veste a fusão NA HORA — sem queda, sem
  reboot). **C-2/L-4** o `foot.ini` dos rigs vivia DECAPITADO (as
  seções `[main]`/`[mouse]` amputadas em `ain]`/`ouse]` — o
  corruptor mecânico de era come o `[m`) e o fóssil v1.5 do AMOLED
  sem marcador: o terminal vira **SKIN de verdade** (marcador/fóssil
  renova com backup, personalizado intocável; a digital
  `ain]`/`ouse]` é **prova de corrupção** e cura COM backup; o mestre
  viaja no belt `/usr/local/share/elite/foot/` — sempre corrente, o
  skel do rig é da época da instalação; o post-upgrade cura a
  decapitação NA DOSE). **C-3** o §10 do autostart fica
  **COMPLETO** (`color-scheme 'prefer-dark'` + `gtk-theme` +
  **`icon-theme 'Papirus-Dark'`** + **`cursor-theme 'Bibata'`**), o
  `elite-heal-sessao` ganha o juízo do **fóssil PRÉ-§10** (autostart
  da casa sem o bloco do escuro = RECONSTRUÇÃO do mestre com backup
  — o libadwaita claro do dump morre), o gate do tune 8c vira o
  **marcador semântico** `color-scheme 'prefer-dark'` (o
  comentário de era não casava o mestre e apendava bloco
  duplicado) e o 8d **DESCOBRE o bus** do usuário logado
  (`[[ -S /run/user/$uid/bus ]]` — sem sessão viva o papel nomeia,
  não grita). **L-5** TODAS as menções ao `connman-gtk` saem do
  `rc.xml` (a porta de rede é o `elite-abre-rede` de sempre) e o
  hash 1.0-120 entra na rede de fósseis (quem segura o comentário
  com o fantasma renova). PROTEÇÃO honrada: o `swaync` do dump já
  estava curado no boot corrente — **zero linhas** em `supervise.rs`
  ou no CSS da central. Porteira **GO 1478/0/15** (contratos F2:
  os `10-*`, os drop-ins, a aposentadoria, o reload, o foot com
  `[main]`/`[mouse]` + marcador + pele + belt, o §10 completo, o
  juízo PRÉ-§10, o 8c semântico, o bus do 8d, o rc.xml sem
  fantasma) · cargo 255/0 · clippy ZERO · rustdoc ZERO · shellcheck
  ZERO · e a CARNE: o fóssil do foot RENOVOU, o decapitado CUROU,
  o personalizado seguiu intocado, o autostart fóssil RECONSTRUIU
  com §10 e a 2ª corrida disse EM ORDEM. O `pkgrel` **120 → 121 NO
  MESMO commit** (lei E41).

- **1.0-119 (E201, A POLÍTICA A RATIFICADA + O CI AUTOMATIZADO — o gate
  pré-ISO: o iwgtk é o ÚNICO build externo pinado (tag v0.9 + sha256 no
  CI junto do elite-system no [elite-local]), o canal e a suíte vestem
  grupos de log com causa-raiz no resumo, o maintenance-cron vigia
  pin/mirrors/porteira/build de 3 em 3 dias, os débitos de estabilidade
  do rig da 1.0-116 morrem (o SIGTERM periódico do swaync ~129s, os
  tokens mitigations=off/nowatchdog na dose, o debloat residual
  completo) e a faxina de fósseis alinha o papel à arquitetura
  definitiva)**: **F1** A POLÍTICA A (o iwgtk pinado por tag + sha256
  com guarda alta — divergiu o tarball, a build MORRE com o réu
  nomeado; publicado JUNTO do elite-system: o repo-add soma os DOIS, a
  dieta da loja cobre os dois, o elite-post-transaction veste no rig
  com --needed idempotente; o elite-abre-rede ganha a PORTA PADRÃO —
  o iwctl no foot é o fallback; o FORMA-FINAL §3a emendado NO MESMO
  commit com a fila makepkg auditada: pywal ÓRFÃO SAIU, qt5vk (stub,
  sddm-theme) e wlrctl (fonte vendada, o pulo W-<n> do daemon) SEGUEM);
  **F2** O CI (grupos `::group::`, resumo com durações/versão/assets e
  a CAUSA-RAIZ nas falhas; o maintenance-cron.yml de 3 em 3 dias às
  03:00 UTC + workflow_dispatch — pin do iwgtk contra o upstream
  (relatório; tag sumida = quebra), mirrors Arch/CachyOS, porteira no
  container e build PACKAGES_ONLY, vermelho SÓ em quebra real; o
  scripts/ci-health-check.sh é o vigia de CLI: gh autenticado → REST
  com $GH_TOKEN → aviso honesto e exit 0); **F3** A FAXINA (os
  comentários residuais de brave/connman/connman-gtk/cmst/NM/waybar/
  xarchiver saem da árvore viva; README/FORMA-FINAL/CHANGES/release/
  AGENTS §8 na arquitetura definitiva); **F4** OS DÉBITOS DO RIG (a
  ceifa do swaync cala INTEIRA com o lock da vaga PRESO por supervisor
  vivo — julga_ceifa + lock_da_vaga_preso, o teste determinístico
  prova ZERO SIGTERM em múltiplos ciclos NA CARNE e o craft-dump
  registra o censo de 0 reinícios por SIGTERM; mitigations=off +
  nowatchdog idempotentes no elite-install-stage TODOS os ramos e no
  elite-post-upgrade com grub-mkconfig só na mudança; o debloat dos 12
  residuais na casa de sempre — post-transaction com db.lck LIVRE);
  **Complemento** (o fastfetch no lar canônico: config.jsonc absent-only
  + a linha canônica do .zshrc chamando o binário DIRETO, o TMUX nunca
  dobra o card; o polkit root:polkitd 0750 nos DOIS endereços no
  customize e na dose; o BORE documentado no FORMA-FINAL §3b —
  escalonador nativo no kernel, scx-lavd inativo via Condition sem
  erro). Porteira GO · cargo test · clippy ZERO · rustdoc ZERO ·
  shellcheck ZERO.
- **1.0-118 (E200, O FECHAMENTO DA SUÍTE OFICIAL — a auditoria real
  dos mirrors decide: a rede migra para a pilha 100% userspace do
  systemd (iwd + systemd-networkd + systemd-resolved), os builds
  PKGBUILD externos morrem no CI de vez (o canal vira o pacote único,
  pacman -Qm vazio na instalação limpa), a impressão e o firewall
  voltam como cidadãos da forma final (cups por SOCKET, NUNCA
  cups.service; ufw com deny incoming/allow outgoing) e as ferramentas
  dedicadas ganham o menu)**: **F0** A AUDITORIA DOS MIRRORS POR PROVA
  (a API do archlinux.org + os DBs do CachyOS descomprimidos: 12
  pacotes em [extra], o `yay` em [cachyos] — e o `cmst`/`iwgtk`
  AUR-ONLY, a aposta E199 corrigida com o `elite-abre-rede` honesto:
  iwgtk quando presente via yay, iwctl oficial no foot na queda);
  **F1** O CANAL É O PACOTE ÚNICO (os blocos brave/connman-gtk do
  `publish-packages.yml` morrem, o repo-add adversa EXATAMENTE o
  elite-system, a fila do makepkg fica SÓ no código de casa vendado);
  **F2** A REDE NATIVA (o `iwd` de [extra] no depends=, o main.conf
  com o DHCP desligado, o par .network dos DOIS meios, a regra polkit
  do networkctl sem senha no wheel, o ouvidor D-Bus do daemon lendo
  iwd E networkd por evento, o direito da barra alternando rádio por
  iwctl e link por networkctl, o handover sem queda nos DOIS hooks,
  o craft-dump na língua nova); **F3** A FORMA FINAL FECHA (ufw/gufw
  com a política da casa, cups+cups-filters+system-config-printer+
  simple-scan+sane-airscan por socket, file-roller no lugar do
  xarchiver, o menu com Monitor/Discos/Firewall/Impressoras/Scanner,
  o cinto do preflight com a suíte inteira nos DOIS ramos);
  **F4** O ZENITY OPCIONAL NO CRAFT-EXTRACT (a pendência E199: a
  extração nunca mais morre por causa do diálogo). Porteira GO
  1370/0 (33 contratos novos + as eras E195–E198 harmonizadas) ·
  cargo 253/0 · clippy ZERO · rustdoc ZERO · shellcheck ZERO.
- **1.0-117 (E199, A ESTABILIZAÇÃO — absorvida pela 1.0-118, NUNCA
  publicou sozinha: o firefox de [extra] aposenta o brave-origin, o
  debloat residual fecha a stack NM, o polimento de bancada veste o
  MPRIS da época das publicações, o debounce do clique, o tooltip de
  uma linha, o tom uniforme dos assentos e o tuning
  mitigations=off/nowatchdog)**: registro vivo em
  `docs/releases/1.0-117.md`.
- **1.0-116 (E198, O HOTFIX DE BANCADA — as seis curas do dump da
  1.0-115: Btrfs Assistant, ConnMan-GTK, Modo de Jogo/Calendário, MPRIS,
  Dock/brave-origin e a higiene da top bar + o chaveiro .gpg)**: **T1** o
  SNAPSHOTS VIRA BTRFS-ASSISTANT (o `timeshift` de era sai do `depends=` e
  do cinto; o par do snapper de [extra] entra: a GUI Qt completa gerencia
  subvolumes/snapshots SEM código próprio — a lógica do snapper fica
  intocada, um rei só no motor; o menu.xml do skel e o menu.xml VIVO dos
  rigs migram nas duas portas com backup `.bak-elite-ba` — o skel é
  absent-only e NUNCA alcançou os rigs, o furo que a bancada fotografou;
  o `craft-root-gui` ganha o FILO DE WAYLAND pro Qt: o `WAYLAND_DISPLAY`
  só viaja com o socket VIVO do dono — o PyQt abre nativo ou na ponte,
  nunca silencioso); **T2** o CONNMAN-GTK NASCE NO RIG (AUR-ONLY: o build
  o PARIU de fonte pinada `jgke/connman-gtk @ b72c6ab…` — o padrão
  pywal/wlrctl; entra na fila do makepkg ANTES do elite-system e o
  `pacman -U` o veste no container (a lei E75.1 à mão), viaja no
  `[elite-local]` como ASSET do canal (o padrão brave, com dieta) e o rig
  recebe a GUI na MESMA dose — o clique esquerdo abre a janela, NUNCA MAIS
  o terminal `connmanctl>` de queda; o direito liga/desliga a tecnologia
  ativa e o scroll troca o meio com toast/persistência — a gramática
  E195-b intacta); **T3** o MODO DE JOGO E O CALENDÁRIO HONESTOS (o glifo
  duplo morre: o badge quadrado `#gamebtn.on` de era lia-se como DOIS
  glifos — agora UM ícone limpo com o acento no próprio glifo; o fóssil do
  pill waybar `SIGRTMIN+8 → craft-game pill → json_text` é sepultado com
  voz — nada mandava o sinal, o parser vestia glifo Nerd sem fonte; o
  clique pede PELO BUS (`BusReq::Game`) e o assento só acende com a
  verdade do fio GameMode — o flip otimista de era mentia quando o
  gamemoded recusava; o direito desliga NA HORA (promessa de era sem
  handler); o calendário abre/fecha de primeira: o gesture do relógio
  veste SÓ o botão do MEIO — o capture de era engolia o botão 1 e o MESMO
  clique alternava o card DUAS vezes); **T4** o MPRIS QUE NÃO SOME NA
  PAUSA (dois réus: o `xesam:title: ""` de transição vencia o cache no
  `.or()` e o juízo `None` destruía o cache EM CASCATA — hoje campo vazio
  é informação ausente e a ficha só morre com o dono D-Bus; e o
  `varre_players` publicava `None` quando a LEITURA falhava às cegas —
  player VIVO, estado opaco, pausa não emite evento para re-vestir; hoje
  a leitura distingue OPACO (conserva) de SEM MÍDIA (o vazio honesto):
  só o NameOwnerChanged sem dono ou o Stopped SEM mídia escondem a
  pílula); **T5** a DOCK COLADA E O BRAVE-ORIGIN MAPEADO (o menu de
  contexto posiciona UMA vez, ANTES do map — o duplo posicionamento
  pós-show piscava; sem geometria o COLCHÃO ancora na base, NUNCA no
  centro da tela; o CANÔNICO `sock::canon` casa o app_id `brave-origin`
  no pin `brave-browser.desktop` de sempre em TODAS as gramáticas — o
  ícone não fica órfão ao voltar das mesas 2/3/4 e o guard vê o
  mapeamento; o `Msg::Mesa` re-pede o quadro fresco ao daemon; o pick da
  Auto-suspensão nasce da LARGURA MEDIDA (os botões montam antes do
  present e o GTK mede a árvore com CSS — rótulos inteiros, sem scrollbar
  horizontal estreita); os tooltips de áudio/mic vestem o nome do
  dispositivo no gesto também; o PONTO AZUL residual entre Bluetooth e
  Energia morre — o divisor de sessão desce sem contador e ganha corpo de
  12px; o chaveiro veste o `pubring.gpg` pela MESMA régua de 1024 bytes +
  o `chmod 0755` do gnupg + o `0644` nos TRÊS anéis — a leitura sem sudo
  volta). **Provas**: porteira GO **1337/0** (36 contratos novos E198) ·
  cargo test 252/0 (núcleo) · clippy ZERO · rustdoc `-D warnings` ZERO ·
  shellcheck ZERO. O `pkgrel 115→116` NO MESMO commit (lei E41).
- **1.0-115 (E197, O HOTFIX PÓS-BANCADA — a cura dos seis achados do
  `dump-114-completo` na raiz) — O TIMESHIFT DO RIG, O CHAVEIRO SEM SELO
  MENTIROSO, O SWAYNC NO CHÃO, O AUTOSTART CURADO, O ONE-SHOT E OS
  METADADOS**: **T1** o `timeshift` em `depends=` do elite-system (o menu
  Snapshots apontava pro binário de um pacote que SÓ a ISO tinha — o
  `-Syu` do rig dizia `pacote "timeshift" não encontrado`; a via canônica
  do fastfetch: a dependência entrega na MESMA transação, zero manual);
  **T2** o chaveiro julgado pela SAÚDE ANTES do selo de 24h (o stub de
  `pubring.kbx` de 32 bytes `0600` sobrevivia ao `elite-keyring-fix` porque
  o stamp era consultado ANTES de olhar o anel — um `-Sy` verde de um dia
  com rede prendia a cura PARA SEMPRE; o limiar agora é **1024 bytes**
  (nunca confiar apenas em `[ -f ]`), doente/ausente a cura corre NA HORA
  (init + populate archlinux + a chave CachyOS `882DCFE…8DB35A47`
  importada/assinada sem o pacote de keyring + `chmod 0644` no anel
  público) e o SELO SÓ NASCE com o anel RE-MEDIDO gordo — sem rede, sem
  selo, o timer re-tenta; o `garante_keyring` do elite-dose veste a mesma
  régua); **T3** o par `/etc/xdg/swaync/{config.json,style.css}` AUSENTE
  nasce do BELT nas duas portas (o swaync 0.12.6 exigia a dupla default no
  chão MESMO com `--config/--style` apontando no `$HOME` — o crash-loop
  `COULD NOT FIND CSS FILE!` do dump; gramática E150: domínio do pacote
  swaync) + o par do `$HOME` de cada dono vivo na transação + o
  DIAGNÓSTICO honesto no `supervise.rs` (o papel nomeia o
  `/etc/xdg/swaync` incompleto — a cura é dos hooks, o pulso segue com
  backoff); **T4** a AUTO-CURA SINTÁTICA do `~/.config/labwc/autostart`
  nos dois hooks (fi/elif/else órfãos de um sed de era matavam a sessão
  no login: `sh -n` juiz, a linha nomeada pelo parser sai se for bloco
  órfão, insalvable o fallback veste com `.bak`) + o
  `/etc/xdg/labwc/autostart` nascido do belt E146 quando ausente (sem
  file-conflict com o vendor labwc); **T5** o `OnlineCheckMode =
  one-shot` no main.conf (o journal spamava a falha do `ipv6.connman.net`
  a cada 4 min — o one-shot pergunta UMA vez) + o belt entregue na
  PRÓPRIA transação quando o `/etc` está sem o cabeçalho da casa (com
  `try-restart` no serviço vivo — a dose sem reboot); **T6** o GID
  `polkitd` no `/etc/polkit-1/rules.d` via scriptlet/hooks (dynamic-user:
  o GID se resolve no chão de cada rig — o `pacman -Qkk` cala) + o xhost
  que NUNCA mais acorda para o display do greeter (o fstat do DONO é a
  régua na passada inicial E no evento do inotify — o `:0` do SDDM não é
  da sessão) + os banners honestos (daemon: "rede ConnMan por evento";
  barra: `1.0-115`). Porteira GO 1299/0 (27 contratos novos) · cargo
  test 249/0 · clippy ZERO · rustdoc -D warnings ZERO · shellcheck ZERO.
  O `pkgrel` 114→115 NO MESMO commit (lei E41). Registro vivo:
  `docs/releases/1.0-115.md`.
- **1.0-114 (E196, a AUDITORIA PRÉ-ISO — a blindagem de ponta a ponta em
  6 sub-auditorias forenses) — A TRANSIÇÃO FECHADA, A GAVETA ROTEADA, O
  YAD NEGADO E O PAPEL HONESTO**: **A1** a transição NM→ConnMan fecha o
  ciclo (o `main.conf` curado NO CINTO E150 — `PreferredTechnologies =
  ethernet,wifi`, `SingleConnectedTechnology = false`,
  `AllowHostnameUpdates = false`, `NetworkInterfaceBlacklist` de VM: o
  DHCP da casa NUNCA toca docker/veth/virbr; o HANDOVER SEM REBOOT: o
  connman sobe PRIMEIRO, o NM vivo desce na MESMA dose — cinto: se o
  connman recusar, NADA cai; o wpa_supplicant NUNCA mascarado — a D-Bus
  activation do Wi-Fi nunca morre calada; o alias D-Bus de era do NM sai
  do `/etc/systemd/system`; o LIMIAR `dy.abs() >= 0.5` vestido nos 4
  botões de troca — o eco fracionário do trackpad NÃO desconecta NADA; o
  teto de 10s do `um_longo` — aliado engasgado nunca pendura a worker; o
  toast HONESTO do ConnMan morto; o alias `rede=elite-abre-rede` no
  verbos-2 do tune — o craft-net morto não volta); **A2** o
  `timeshift-launcher.desktop` da gaveta roteado pelo craft-root-gui nas
  DUAS portas (o `timeshift-gtk` DIRETO — o wrapper pkexec nu de classe
  E192 T1 morre) + o fóssil `craft-snap.desktop` colhido dos `$HOME` +
  o papel da udev wake-guard veste a lei viva 1.0-107; **A3** o
  `yad`/`calamares` nas DUAS denylists da dock (o ícone fantasma da
  mesma classe do portal E195 T4) + o prefixo `elite.` com ponto fechado
  + o `expect("sem display GDK")` do make_raw_button MORREU (degradação
  honesta — a única linha de pânico produtivo das UIs); **A4** o chaveiro
  confirmado são em 5 camadas (íntegro, ficou); **A5** a regra polkit do
  NM enterrada com voz + o rustdoc VERDE com os `argv[0]`/`[MUTED]` em
  code spans + os fósseis de papel (craft-pick W-n, rustdoc nmcli, censo
  networkmanager→connman, o papel do wpa nomeando o NM morto); **A6** os
  portões: porteira GO 1272/0 · cargo test 248/0 · clippy ZERO ·
  rustdoc -D warnings ZERO · shellcheck ZERO. O `pkgrel` 113→114 NO
  MESMO commit (lei E41). Registro vivo: `docs/archive/releases/1.0-114.md`.
- **1.0-113 (E195, zero processos em loop e pacotes reais da comunidade
  em 7 etapas) — A HIGIENE CRÍTICA, O CONNMAN, O TIMESHIFT, A DOCK CURADA,
  A TOP BAR CURADA, O SUSPEND REAL E O FECHAMENTO 113**: **T1** a higiene
  (o swaync em instância ÚNICA: a expurga da rede LARGA no
  `~/.config/labwc/autostart` E no `/etc/xdg/labwc/autostart` com juízo
  `sh -n` + a ceifa do swaync de fora da vaga + as flags longas
  `--config/--style` na vaga do supervisor — o loop de relançamento de 4s
  morre; o udiskie de 59,6 MiB ceifado na linha residual; o
  `pubring.kbx` <64 bytes julgado AUSENTE + o MODO 644 no anel público —
  o `pacman -Si` sem sudo lê sem aviso); **T2** O CONNMAN SUBSTITUI O
  NETWORKMANAGER INTEIRO (connman de [extra] no depends= +
  packages.remove da stack NM + o service-switch nos dois ganchos —
  transição de UM reboot sem um segundo de rede a menos; o `network.rs`
  falando `net.connman` no fio (GetServices em ordem de prioridade,
  online/ready vivos, a foto iface+IP por evento); a porta única
  `elite-abre-rede` (connman-gtk de AUR direto, o connmanctl oficial no
  foot de queda); o `craft-net`/`nmcli`/`elite-core::rede` enterrados com
  trava anti-regressão); **T3** o Snapshots é o TIMESHIFT oficial de
  [extra] (`craft-root-gui timeshift-gtk` — criar/agendar/restaurar Btrfs
  sem código próprio; o `craft-snap` caseiro morre com o binário); **T4**
  a CURA DA DOCK (o guard fala UMA VEZ por voo + o debounce de 150ms do
  gesto + o matching de título com FRONTEIRA de palavra — o fantasma do
  Warehouse morre + os dinâmicos pela LISTA REAL DE TOPLEVELS (o botão
  morre com a última janela no mesmo frame) + a denylist
  `craft-`/`elite-`/portal + o menu 6px acima do ÍCONE com seta NÍTIDA
  grafite); **T5** a CURA DA TOP BAR (o 255 morto pela GRAMÁTICA ÚNICA do
  parse + o wpctl como fonte + `source_volume` no contrato + os tooltips
  `<Saída> · <XX>%`/`<Microfone> · <XX>%` + a pílula MPRIS que SÓ desce
  com o dono D-Bus fechando (o Stopped de transição veste o ⏸ do cache) +
  o jogo acendendo NO MESMO clique + o gamepad no grupo do sistema com a
  pílula imediatamente à esquerda); **T6** o SUSPEND REAL (a
  `50-elite-power.rules` do wheel sem senha — o `Suspend(false)` nativo
  desce pelo caminho com o craft-lock no retorno e os 200Hz+VRR
  preservados + a janela Auto-suspensão COMPACTA + o toast do print com
  `-r` + o fastfetch garantido nos `~/.zshrc` vivos); **T7** o bump
  112→113 NO MESMO commit do fechamento (lei E41). Provas: porteira GO
  1219+ · cargo test --workspace --no-default-features 239/0 · clippy -D
  warnings ZERO.
- **1.0-113 (E195-b, o complemento + auditoria total no MESMO número — o
  pkgrel segue no 113, o precedente E193-b/E194-b do upload --clobber na
  prerelease testing) — A REDE INTELIGENTE, A SIMETRIA DOS 3 GESTOS, A
  AUDITORIA E O RUSTDOC**: **T0** A CURA DO CANAL VERMELHO (o cast do
  graphene no `posiciona_menu` + o import morto do `parse_wifi_radio` +
  o campo `launching_falou` que faltava na struct da dock — a build GUI
  que a Test Suite sem GTK não via compilou de novo e o 1.0-113 voltou
  ao caminho de publicação); **T1** A REDE INTELIGENTE no `#netbtn` (o
  MEIO SELECIONADO persistido em `~/.config/elite/net-mode` com escrita
  atômica — o ícone veste o meio escolhido, aceso no vivo e opaco no
  resto; o CABO vence na CHEGADA do fio por transição — no boot e no
  plug, sem roubar a escolha explícita; o DIREITO alterna SÓ o meio
  selecionado (wifi: rádio · ethernet: connect/disconnect do SERVIÇO);
  o SCROLL com debounce de 350ms TROCA Cabo ↔ Wi-Fi desconectando o
  atual, habilitando o outro com reconexão automática às redes salvas,
  net-mode e ícone NA HORA via Msg::NetModo, toast único `-r 9102`,
  rig de uma tecnologia avisa sem quebrar; o ESQUERDO veste a PORTA
  ÚNICA `elite-abre-rede`); **T2** A SIMETRIA DE 3 GESTOS na top bar
  (Bluetooth: scroll de 400ms conecta/desconecta o ÚLTIMO PAREADO com
  toast `-r 9104` e o parser puro `primeiro_device` · Jogo: scroll de
  350ms alterna performance ↔ balanced pelo `powerprofilesctl` com
  toast `-r 9105` e o juízo `perfil_oposto` · Relógio: o DIREITO copia
  data/hora no `wl-copy` com toast discreto · Mídia: debounce 300ms ·
  Mic: passo de 5%); **T3** A AUDITORIA (o `norm` de UM fôlego — a era
  alocava DUAS strings por janela por evento; o título LAZY no
  casamento; o órfão `icone_rede` sepultado; shellcheck 0.10.0 ZERO
  avisos); **T4** O RUSTDOC COMPLETO (`RUSTDOCFLAGS=-D warnings cargo
  doc` VERDE com os 30 módulos vestidos de `//!` e os pseudo-HTML de
  doc-comment curados) + README/EFICIENCIA/release doc refletindo a
  arquitetura final (ConnMan + connman-gtk, Timeshift, gramática de 3
  gestos, zero Python residente). Provas: porteira GO 1234 · cargo test
  --workspace --no-default-features 122/0 · clippy -D warnings ZERO ·
  shellcheck ZERO · rustdoc -D warnings ZERO.
- **1.0-112 (E194, a cura integral pós-bancada 1.0-111 em dose única de 9
  etapas) — O ROOT NO DISPLAY DO DONO, OS Hz/VRR QUE VOLTAM NO WAKE, A
  DOCK DA MESA DE VERDADE, A REDE NATIVA, O MPRIS COM CONTADOR, O JOGO
  DE 1 CLIQUE, O SWAYNC DA CASA, O PREFS FORA E O VRR AUTOMÁTICO**:
  **T1** o craft-root-gui escolhe o socket XWayland DONO DO USUÁRIO
  (fstat — o `:0` do SDDM nunca veste a ponte do dono) + o xhost no
  contexto do dono antes do pkexec + os .desktop administrativos
  roteados pelo lançador único nos hooks + o chaveiro CachyOS SEM
  pacote (a chave mestra `882DCFE…8DB35A47` importada e assinada
  localmente — o `-Syu`/`-U` nunca mais morre em `unknown trust`;
  gnupg válido NUNCA apagado, ausente nasce `init+populate archlinux`);
  **T2** o displays.conf grava o modo COMPLETO `WxH@TAXA` (o modo sem
  taxa é VENENO recusado — o parser casa o token único da família nova)
  + o unlock/wake/OFF_MIN vestem recover+APPLY (o arranjo INTEIRO com
  taxa E VRR volta) + o falso "tela ausente" do craft-dump morto (a
  gramática REAL `WxH px, RATE Hz (current)` casa) + a cura do 1º
  clique morto (GestureClick em CAPTURA + focus_on_click(false) — o
  clique pós-wake é verbo, nunca ativação); **T3** a dock isola POR
  MESA de verdade (a janela NOVA nasce taggeada na mesa corrente, TODO
  foco aprende — o buraco de era: o aprendizado só corria atrás do pulo
  sintetizado da barra; sem janela na mesa = SEM bolinha e o clique
  lança nova instância NA mesa atual) + o menu compacto com a SETA
  cairo apontando o ícone pela MESMA geometria do posicionamento (o
  divisor grosso morre) + a dieta de RSS (o filtro de mesa no remonte
  morre — o botão fica montado, só a bolinha muda; ~85–100 MiB);
  **T4** o ícone de rede LÊ a conexão ativa (cabo iluminado · tooltip
  interface+rede+IP pelo censo do daemon) + o popover craft-net SOB
  DEMANDA (0 MiB residente: Cabo com Conectar/Desconectar · switch
  Ativo/Inativo do rádio · redes com sinal/cadeado ✓ · senha INLINE na
  própria linha · rodapé discreto das configurações avançadas) ancorado
  4px abaixo do ícone (a gaveta Redes abre a MESMA interface) + o
  disparador `.on` enquanto o seletor vive; **T5** a pílula de mídia
  FIXA no clique (a pausa NÃO limpa a faixa do cache — só o dono D-Bus
  fechando a aba oculta) + o contador `mm:ss / mm:ss` com o ticker de
  Position a cada 1s APENAS enquanto Playing + `AO VIVO` na live (sem
  números quebrados) + o restante no tooltip + o colapso total sem
  mídia; **T6** o gamepad `applications-games` nítido (branco OFF ·
  roxo `@elite-accent` ON) + o toast com ID fixo `-r 4711` (sem spam);
  **T7** o mestre do swaync lido do PACOTE
  (`/usr/local/share/elite/swaync/` — o `COULD NOT FIND CSS FILE!` do
  rig instalado morre) + o hover ÚNICO do `#pickwin` (o botão dentro do
  row nunca pinta — as duas cores empilhadas morrem) + o cabeçalho da
  Sessão centralizado em destaque + o disparador do relógio acende com
  o calendário + o menu.xml reorganizado (Snapshots de 9 sem falha
  silenciosa); **T8** o craft-prefs ENTERRADO (crate/bin/.desktop/item
  da gaveta/fóssil dos `$HOME` — a janela duplicada morre) + o VRR
  AUTOMÁTICO por padrão (a linha sem campo adaptive liga o compatível;
  erro `adaptive` derruba o flag e re-roda) + o fastfetch migrando ao
  `~/.zshrc` VIVO (grep-gated) + o tumbler `#` (o `; ═══` veste
  `# ===`) + o boot ~2,3s reafirmado em âncora. **E194-b** (o complemento
  cirúrgico do MESMO 1.0-112, o pkgrel segue no 112 — o precedente
  E193-b do `--clobber` na prerelease testing): o udiskie Python de
  58,6 MiB morto NA PORTA XDG (a máscara do skel + o cinto duplo dos
  hooks neutralizando o `/etc/xdg/autostart/udiskie*.desktop` e o
  fóssil do `$HOME` + a ceifa por uid — o automount 100% nativo no
  ouvidor UDisks2 do daemon); a LIMPEZA AUTOMÁTICA SEGURA
  pós-atualização (`elite-clean --post-update` despachado em segundo
  plano pelo hook: espera o db.lck soltar com teto de 15s, varre SÓ
  lixo de sistema com o navegador e os dados pessoais INTOCÁVEIS, e
  notifica o total liberado no swaync); o RECONFIGURE IMEDIATO no fim
  da dose (o labwc vivo relê rc.xml/menu.xml NA HORA + SIGUSR2 na
  craft-bar-rs — sem segundo reboot); o SNAPSHOTS FUNCIONAL
  (`craft-snap`: o btrfs-assistant instalado abre pelo craft-root-gui,
  o padrão lista o snapper REAL com criar/restaurar confirmado e
  notificado, a raiz não-Btrfs ganha aviso claro); o `craft-idle` (e os
  seletores) FECHANDO AO CLICAR FORA (OnDemand — a guarda is-active dos
  menus ancorados) + o hover de COR ÚNICA com texto claro; o BLOQUEIO
  VISÍVEL SEM CORTE DPMS (LOCK_MIN aciona APENAS o craft-lock — NUNCA
  wlopm --off; a tela só apaga no sono real do logind) + o toggle do
  2º direito no mesmo ícone da dock (o carimbo do fechou_em público).
  Provas: porteira GO 1194 · cargo test --workspace 242/0 · clippy -D
  warnings ZERO · shellcheck ZERO.
- **1.0-111 (E190–E193, o ciclo completo em 4 commits) — BOOT EXTREMO,
  SESSÃO VIVA, ROOT VESTIDO E ORÇAMENTOS TRAVADOS**: **E190 (Commit 1/4)**
  o boot extremo (probe da Live com `ConditionPathExists=/run/archiso` —
  o rig não paga o oneshot de 60s · coolercontrold desacoplado por drop-in
  `After=graphical.target` + mudança de vaga na transação · choose-mirror
  e NM-wait-online MASCARADOS no instalado · wpa_supplicant DISABLE (o NM
  ativa por demanda) · lvm2-monitor sem volume (o `vgs` decide) ·
  `GRUB_TIMEOUT=2` com dedup do splash duplicado e grub-mkconfig SÓ em
  mudança real (lei E130) · `noatime` em TODAS as montagens btrfs do fstab
  com `.bak` + `findmnt --verify` · sensores por VENDOR da CPU
  (AMD→k10temp · Intel→coretemp, autoload do udev) — `graphical.target`
  de 1min 23s para **~2,3s** de userspace) + a COLISÃO D-Bus do swaync
  CURADA (ceifa do órfão + `entrega_conf_swaync` atômica/parseada +
  `G_DEBUG` raspado + migração do autostart VIVO com backup — zero
  SIGABRT de nascimento duplo) + a SUSPENSÃO REAL (`idle::plano_de_sono`:
  foto pré-sono + marca de pós-sono no tmpfs + trava desacoplada + espera
  da superfície do lock teto 3s/assento 400ms + `login1.Manager.Suspend
  (false)` pela zbus system compartilhada com queda honesta no systemctl)
  + ZERO residentes legados (udiskie Python ~58 MiB APOSENTOU — o ouvidor
  `discos.rs` escuta o ObjectManager do `org.freedesktop.UDisks2` e monta
  POR EVENTO pela via D-Bus `Filesystem.Mount` com notificação; o
  blueman-applet vira sombra XDG; o nm-applet nunca nasce) + a PERSISTÊNCIA
  POR EVENTO do `wl_output` (o laço de 4s do watch-save MORREU — debounce
  trailing 400ms; estado vazio no fecho de sessão = recusa honesta) · o
  áudio ignora o sink falso da Fifine AM8 · o craft-dump prova ntsync por
  `/sys/module` OU `/dev/ntsync` e lê a cabeça indentada do wlr-randr.
  **E191 (Commit 2/4)** a sessão viva: o VÍDEO NO RELUME (a bandeira
  `tela_apagada` cobre o OFF_MIN que o sinal não viu — `religa_telas`:
  `wlopm --on *` universal + 800ms do link + recover/apply por saída) +
  o `SUSPEND_MIN` no caminho ÚNICO do `BusReq::Suspend` + o TOGGLE de
  1 clique do modo de jogo SEMPRE na barra + os menus ancorados
  (`can-focus=false`, cabeçalho de origem, disparador `.on`, Unfocus no
  papel de parede, rótulos que explicam) + as ferramentas dedicadas
  (nm-connection-editor SOB DEMANDA com o network-manager-applet como
  depends FORNECEDOR · Snapshots pela ferramenta btrfs-assistant SE
  presente · Telas → wdisplays SEM Hz no rótulo) + o card do foot com o
  logo Arch + a série do cache e o PID DO CORPO nos testes vivos.
  **E192 (Commit 3/4)** o root vestido na sessão INTEIRA (o ouvidor
  `xwayland.rs` veste `xhost +si:localuser:root` por evento IN_CREATE —
  NUNCA `+all`; o lançador único `craft-root-gui` com GDK_BACKEND=x11 e o
  alvo BINÁRIO REAL gpartedbin; o elite-gparted vira ponte fina) + o
  CHAVEIRO à prova de falha (gate `garante_keyring` povoa ANTES de
  QUALQUER pacman -U/-S + `LocalFileSigLevel=Optional` para o canal
  testing com validação pacman-conf) + o PONTEIRO LINEAR universal
  (`accelProfile flat` + migração grep-gated com backup) + o VRR
  dinâmico de verdade (o campo adaptive do displays.conf veste no
  recover E o save grava o estado vivo) + o CRAFT-PREFS (a crate std-only
  com juiz XML da casa, janela Overlay OnDemand e os 3 ajustes: mouse ·
  VRR por monitor · atalhos) + a caça ao fantasma da 3ª carne (o guarda
  CRIA o chão do lock privado — guarda e trono travam O MESMO arquivo
  desde o primeiro suspiro; 6/6 corridas limpas). **E193 (Commit 4/4)** os
  ORÇAMENTOS medidos no `docs/gestao/EFICIENCIA.md` (residentes Rust
  puros · boot agnóstico · sessão/vídeo/latência) + as TRAVAS
  ANTI-REGRESSÃO COMPLETAS na porteira (as 9 promessas com âncora: nm-applet
  na lista dos proibidos · rótulos SEM Hz fixo no menu/rc · o card do foot
  na saudação · o save preserva o VRR vivo) + o `pkgrel 110→111` NO MESMO
  commit (lei E41 — a dose COMPLETA E190+E191+E192+E193 num número só).
  Provas do ciclo: porteira GO com as âncoras E190/E191/E192/E193 nas
  fases 10–58 · cargo test --workspace verde nas duas vestes · clippy
  `-D warnings` ZERO · shellcheck ZERO.
- **1.0-110 · Commit 2/2 (E189) — UI/UX EVENT-DRIVEN, REDE, CRAFT-PICK,
  DOCK POR MESA E CONTRATOS VIVOS**: **T1 o barramento vivo sem polling**
  (o daemon publica `BusMsg::Network` POR EVENTO — módulo network.rs com
  o censo NM no arranque e cada sinal do NetworkManager valendo um censo
  novo; o POLLER da barra morreu inteiro — áudio/rede/bluetooth/jogo vêm
  EXCLUSIVAMENTE por push do bus e o snapshot de boas-vindas carrega
  Audio+Network; a entrega é UM idle por quadro na "ponte" da casa —
  provado NO COMPILADOR que a glib 0.22 não tem mais
  `MainContext::channel`/`unix_signal_add`, o EFEITO é o mesmo com
  `glib::idle_add` + thread-local: zero dreno periódico, zero wakeup em
  idle; os sinais pelo CANO self-pipe com leitora dedicada; o relógio
  agenda a VIRADA do minuto; o volume scroll TRAILING de 70ms; a dock
  ganha o VIGIA inotify do dock-pins — o tick de 5s fica só
  ceifa/guard), **T2 o MenuCamada educado** (`KeyboardMode::OnDemand` —
  comprovado na FONTE do labwc: o Overlay sob demanda recebe o teclado
  no map E o primeiro clique fora devolve — o Exclusive de era bloqueava
  Backspace/Ctrl+V na sessão inteira e o clique fora nunca fechava; o
  clique no papel de parede veste a ação NATIVA `Unfocus` do rc.xml; o
  carimbo `fechou_em` mata a corrida foco-sai-fecha → clique-reabre — o
  2º clique fecha LIMPO sem piscar), **T3 o menu ⏻ enxuto** (EXATAMENTE
  as 5 ações de sessão — o bloco de atalhos de 1.0-108 e o separador
  órfão morrem; o Suspender dispara o verbo nativo `BusReq::Suspend` do
  E188 pelo bus), **T4 a rede sensível ao contexto** (o direito alterna
  SÓ o que está ativo: cabo → `nmcli device disconnect/connect` com o
  ícone de Ethernet e o rádio Wi-Fi INTOCADOS; sem fio → `nmcli radio
  wifi off/on` apagando a placa E o LED; notificação no swaync por
  gesto; o esquerdo/meio abrem o "Redes" flutuante — `foot
  --app-id=craft-net-tui -w 60%x60% nmtui` centrado pela windowRule;
  a gaveta exibe UMA entrada de rede — o nm-connection-editor vira
  sombra NoDisplay), **T5 a paridade visual do craft-pick** (a borda
  lilás de 14px unificada com o #menuwin; o "botão dentro de botão"
  morre — o row é o único que pinta; o texto ESCURO em todo estado
  destacado; a busca some sem reservar espaço com ≤8 opções — Enter
  escolhe e as setas andam a seleção; o ✓ CARIMBA a opção salva na
  Auto-suspensão e no Modo de jogo com notificação ao alterar; o badge
  roxo `.on` no #gamebtn; a pílula de mídia PULSA 140ms SÓ em opacity
  na troca de faixa) e **T6 a dock da mesa corrente** (o espelho do
  Alt+Tab: `janela_da_mesa` filtra on_left/windows_of_state/
  update_indicators/sync_dynamic — 0 janelas na mesa atual = sem
  bolinha e o clique LANÇA nova instância na mesa atual; o prefixo
  `xdg-desktop-portal` nunca pisca ícone; o elite-post-upgrade MIGRA o
  rc.xml vivo com backup — o Execute do scroll de mesa que o sync
  absent-only nunca entregou) + **T7 a suíte executiva
  58-ipc-vivo.sh** (o player mock D-Bus DE VERDADE sob um dbus-daemon
  de prova com os prazos NO RELÓGIO — pausa ≤300ms · fim <200ms ·
  morte do dono; os verbos do bus com eco Ack; a sessão viva sob o
  labwc headless — reexec preservando o PID, 2ª instância recusada;
  porteira GO 998 · 0 · 11). O pkgrel fica em **110** (lei E41: os dois
  commits vestem o MESMO release — a publicação do canal testing é UMA).
- **1.0-110 · Commit 1/2 — O MOTOR EM TEMPO REAL (a perícia da 1.0-109
  virou contrato)**: **T1 o MPRIS vivo** (DUAS threads independentes
  props/owner por CANAL — o `for props_iter` bloqueante de era engolia o
  `NameOwnerChanged` e a pílula FANTASMA ficava presa; o "FIM É FIM":
  fechar só a aba do YouTube Music não emite NameOwnerChanged — o player
  vira `Stopped` E limpa o Metadata, o juízo novo encerra a mídia e o
  pill desce < 200 ms; o refresco GetAll COALESCIDO ~180 ms após cada
  comando — pausa ▶/⏸ ≤ 300 ms, troca de faixa ≤ 1s; e o PAUSAR acorda
  a vigília com `reseta_idle`), **T2 o estado ÚNICO de janelas** (UM
  `Mutex<Janelas>` — a corrida lista×MRU morre), **T3 a suspensão
  REAL** (`idle::suspende`: hyprlock desacoplado + superfície mapeada +
  `login1.Manager.Suspend(true)` pela conexão zbus system COMPARTILHADA,
  com o verbo `BusReq::Suspend` no bus, a porta curta `elite-daemon
  suspend` e o craft-suspend vestindo o caminho nativo; o retry de 30 s
  do idle inibido que NUNCA mais deixa a cadeia morrer), **T4 o swaync à
  prova de CSS** (o style.css nasce ATOMICAMENTE no $HOME antes da vaga
  — do skel com o fallback embutido; o backoff EXPONENCIAL com teto
  2s→60s mata o crash-loop de 30 respawn/minuto), **T5 a robustez**
  (volume COALESCIDO no scroll da barra — rajada vira UM wpctl; a
  GUARDA DE SEQUÊNCIA do write_atomic — a atrasada nunca enterra a
  nova; o ENOBUFS do netlink que RESSINCRONIZA o estado; o despertar
  SEQUENCIAL deduplicado com recover bloqueante antes do apply) e **T6
  o upgrade e o boot** (o reexec IN-PLACE no SIGUSR1 com o flock
  herdado por `ELITE_LOCK_FD` — mesmo PID, sem 2ª instância; o debloat
  `pacman -Rns` FORA do scriptlet para o hook PostTransaction — sem
  corrida de pacman dentro do pacman; o `pacman-init.service`
  desabilitado + mascarado no sistema INSTALADO — boot **−4,35 s**, a
  Live preservada; o craft-dump com `LC_ALL=C`, a cabeça de output do
  wlr-randr RECONHECIDA indentada e o aviso do portal Inhibit como
  benigno conhecido). O pkgrel **110** no MESMO commit do conteúdo
  (lei E41).
- **1.0-109 · Etapa 2 — A DIRETRIZ DO DONO INTEIRA (a escada de camadas, o
  player reativo, o rótulo curto e o terminal inteligente)**: **§2.1 a
  escada de camadas** (os menus da casa vestem a janela **Overlay** do
  `MenuCamada` novo na fundação `craft-tools` — SEMPRE acima da gaveta
  top do `craft-apps`; o popover de era era FILHO da superfície top e a
  gaveta que nascia depois o cobria inteiro, com o grab engolindo o 1º
  clique do ícone: o menu do clique direito da dock, o card do calendário
  e o cardápio da sessão do ⏻ migram para a camada com o Esc no teclado
  exclusivo, o clique fora SEM engolir o clique do ícone — o gesto de
  captura na mãe fecha o menu e o botão recebe o MESMO evento — e a
  gaveta desce JUNTO de Nova janela/Fechar; o ⏻ vira botão PURO e os
  seletores `popover > contents` da folha mestra morrem sepultados), **§2.2
  o player de mídia reativo** (o pill único `[Ícone] Título — Artista`; o
  ciclo de vida pelo `NameOwnerChanged` com o cache limpo no instante — o
  pill some < 200ms do player fechado; o ícone veste a AÇÃO; o scroll
  troca de faixa com debounce de 250ms; o tooltip limpo com nome amigável
  e o filtro anti-ruído — WhatsApp/mensagem de voz/áudio curto não são
  faixa), **§2.3 o rótulo e os grupos** ("Auto-suspensão" de 14
  caracteres nas três faces; a direita em BLOCOS Mídia · Hardware ·
  Sessão; o atualizador com o resumo REAL `pacman -Qu` antes de aplicar) e
  **§2.4 o terminal inteligente** (o fastfetch dependência dura do
  pacote; o card minimalista com o guarda triplo para scripts/pipes; os
  verbos `ajuda`/`saude`/`atualizar`/`limpar`/`rede`/`jogo`/`monitores`;
  a linha única dos comandos rápidos). O pkgrel **109** veste a dose
  COMPLETA no MESMO commit da última peça de conteúdo (lei E41).
- **1.0-109 · Etapa 1 — CORREÇÕES CRÍTICAS DE FUNCIONAMENTO (a perícia do
  dump 1.0-108)**: **o pick veste a camada** (24 processos presos em
  background e NENHUM menu na tela: gtk4-layer-shell Overlay +
  teclado exclusivo + centralizado; instância única com toggle no
  `craft-pick.pid`; o ESC sai limpo e os chamadores julgam pelo
  conteúdo; o argv nunca mais vai ao parser do GLib — o "Unknown
  option -T" matava o menu na porta), **o craft-net** (o seletor de
  rede de 1 clique: Ethernet com o botão da Lei da Conexão Principal
  — que desceu para `elite-core::rede` —, redes Wi-Fi próximas com
  sinal/cadeado/✓, conexão com 1 clique e a senha em diálogo limpo
  apenas para a protegida sem perfil; a entrada "Gerenciador de Rede"
  na grade), **o hyprlock que mapa** (a auditoria das flags reais pelo
  `--help` do próprio binário — o `--immediate` de era é inteiro
  deprecated e o `no_fade_in` de conf saiu das chaves válidas; só
  chaves válidas em toda a família 0.6→0.9), **o chão garantido** (a
  regra polkit viaja como mestre com o cinto do post-upgrade; o tema
  de ícones GTK é o Adwaita que a máquina garante), **o bus que não
  multiplica** (um BusClient persistente único na dock — zero
  ToplevelClient por clique, zero IPC bloqueante na main thread), **o
  doctor honesto para o AM4** (o botão físico é ACPI Fixed Hardware:
  a saúde aceita a mão armada na tabela OU o driver do botão no
  kernel; o ambiente lê o systemctl primeiro) e **a fase 57 do juízo
  executivo** (a sessão no dbus-run-session com os mestres do skel na
  mesa: swaync dono das notificações, swayosd com a pele, o toggle do
  pick e o hyprlock vivo no labwc headless).
- **1.0-108 — O MOTOR, O ZERO-TOUCH, O POLKIT, O HARDWARE E A CAMADA
  VISUAL (a dose completa em duas etapas sobre a perícia do rig
  1.0-107.3)**: a Etapa 1 curou o MOTOR (o daemon em SPIN de 95,6% de CPU
  em idle — a vaga morta-ADOTADA vivia em limbo com `poll(2)` timeout
  ZERO; a dock reconectando dezenas de vezes — o `read_timeout` FATIAVA
  o quadro do bus), o ZERO-TOUCH (o heal abortando sob `set -u`, os
  logs root:root, o swayosd sem CSS, o Qt6 claro), o POLKIT (a
  `49-elite.rules` dos CINCO motores sem senha + a guarda do pkexec
  órfão) e o HARDWARE (a LEI PURA do `/proc/acpi/wakeup`, o doctor pela
  propriedade `Environment`, o chão técnico do SDDM). A Etapa 2 veste a
  camada visual: **o seletor que o labwc não mata** (as QUATRO formas do
  `-T`/`--title`, a flag inválida é exit 2 ANTES do GTK — zero nos 22
  processos presos de ~530 MB — e a guarda de foco: o FALSE do primeiro
  frame do GTK4 é cortesia, a janela só cai com foco real + carência de
  300ms), **a gaveta única** (o botão Aplicativos abre o `craft-apps` —
  a MESMA porta da tecla Windows — e o calendário abre EXCLUSIVAMENTE
  no clique, o hover morre), **os atalhos rápidos no menu da barra**
  (Modo de jogo · Trava automática · Monitores/120 Hz · Atualizar ·
  Limpar · Snapshots/Rollback), **a Lei da Conexão Principal** (o
  direito da rede guarda `(DEVICE, CONNECTION)` no `last-net.state` e
  desconecta SÓ a principal pelo `nmcli device disconnect` — o cabo
  "não disponível" sem volta de era morre; a ethernet vence, a volta é
  `ip link up` + `managed yes` + `connection up`), **a paridade com o
  Bluetooth** (o override do `nm-connection-editor` VISÍVEL na grade do
  craft-apps), **o lock instantâneo** (`--immediate` + `no_fade_in` + o
  wallpaper estático SEM passada lenta antes do map), **o
  `craft-suspend`** (o lock MAPEADO antes do freeze) e **o
  `craft-logout`** (a família cai em ORDEM antes do `labwc --exit` —
  daemon, superfícies, agentes, o fóssil do /run varrido). A fase 57 da
  porteira veste o SMOKE REAL dos binários compilados (o exit 2 em <1s
  sem zumbi, a CPU <5% medida no /proc, os menus abrindo/fechando no
  labwc headless). Detalhe:
  `docs/archive/releases/1.0-108.md`.

- **1.0-107.3 — A AUDITORIA TOTAL (pacotes do sistema, lógicas de borda,
  zero dead code e arquitetura impecável)**: a perícia do **conjunto
  final da ISO** (234 pacotes simulados byte a byte contra o
  `packages.x86_64` REAL do upstream) colhe **4 redundâncias** que a
  debloat de eras não via (o `pavucontrol` duplicando o `pwvucontrol`,
  o `pulsemixer` TUI sem chamador na casa zero-TUI, o
  `network-manager-applet` que a higiene TIRA dos rigs enquanto a ISO
  NASCIA com ele, o `xf86-input-libinput` — DDX de um xorg-server que a
  E151 aposentou) e **1 lacuna** (o `xdg-desktop-portal-gtk` — o backend
  FileChooser que todo app Flatpak pede). As lógicas de borda:
  **o mudo cravado** (o `AudioState` jurava "nunca mudo" na telemetria —
  o `mute` real do pactl passa a vestir o estado), **o recenso cego à
  reconexão BT** (o fone que reconecta após resume não atualizava o
  estado — a regra pura `vale_recenso`), **o cemitério de CSS** (12
  regras fantasma da E147 vestindo popovers que a E149 enterrou —
  scales/switches/rótulos/headerbar/destrutivo + a grade de botões do
  swaync), **o gate de shellcheck cego a 20 arquivos** (a família
  `elite-*` + hooks de system-sleep + exo-open entram no juiz — a casa
  já era limpa, o gate só passa a ver), **a porta `--skin-adopt`
  7-de-8** (a swaync_skin faltava da festa que dizia "TODAS"), o fork
  morto do laço do `/proc` do craft-apps (read builtin, zero fork) e o
  teto do idle.log no resgate. Detalhe:
  `docs/archive/releases/1.0-107.3.md`.

- **1.0-107.2 — A FILOSOFIA AO EXTREMO (auditoria integral, hardware
  moderno, inovação zero-bloat e otimização máxima)**: o supervisor
  vira **EVENTO puro do kernel** (SIGCHLD via self-pipe + vigia inotify
  do socket do compositor — o tick de 1s morre, custo −93% syscalls/dia,
  os filhos e o STOP no zero), o `bars.log` ganha teto (256 KiB),
  o **allowlist ACPI universal** arma desktop E notebook em qualquer
  placa AMD/Intel (`PWRB`/`SLPB`/`PBTN`/`PS2K`/`LID` — o cinto veste o
  botão que o firmware entrega dormindo de fábrica; a família espúria
  segue dormindo), nasce o **`craft-doctor`** (o diagnóstico em 1
  comando, <50ms, symlink do elite-daemon — os 7 invariantes vitais
  com o réu nomeado no relatório) e a esteira veste o **cache máximo
  do Cargo** (registry/git junto do target na mesma chave; `CARGO_HOME`
  do container no repo montado) e a **promessa E103.1 vestida** (o
  typo `branches: ain]` da E43 no gatilho do Canal nunca casava nada —
  agora `branches: [main]` de verdade). Detalhe:
  `docs/archive/releases/1.0-107.2.md`.

- **1.0-107.1 — O CICLO INTERMEDIÁRIO (auditoria, build & organização)**:
  a forense byte a byte da base (zero fósseis: o zumbi `cond/peek_lock`
  do supervise, o watch legado do craft-display, os tokens de era do
  probe, o `--yes` morto do elite-clean, o bug REAL do
  `elite-mangohud run` que comia o perfil no shift), o saneamento da
  suíte (~25 contratos artificiais saem: o `file_hasnt` vacuo com
  âncora regex nunca casava no `grep -qF`; pins de comentário/log/prosa
  de documento morrem; a porteira fica em 652 contratos REAIS), a
  compressão da ISO calibrada (`zstd -15 -T0 -b 512K`), o cache Cargo
  unificado (mensal + juiz do verify-install), o build fail-fast
  (`needs: [lint, suite]`) e a separação **testing × stable**: o canal
  publica builds de validação na prerelease `testing` e o rig só
  recebe pela promoção explícita (`promover-testing.yml`) depois da
  validação no hardware real — com resumo técnico no
  `$GITHUB_STEP_SUMMARY` de cada workflow. Detalhe:
  `docs/archive/releases/1.0-107.1.md`.

- **E105 — O QUE O DUMP 195332 NOMEOU** (o dono: "ela voltou duas vezes
  para a tela de bloqueio, pediu a senha de novo"; "o íconezinho de
  perfil fica cortado pela metade"; "mostra um preview feio do papel de
  parede entre o relógio e as credenciais"; "o player de música não saiu
  da top bar depois que fechei a aba"). A perícia no papel nomeou QUATRO
  réus e as curas:
  1. **O POLKIT QUE MORRIA EM LOOP** — o `elite-polkit-listener` saía
     `exit=1` a cada 5s desde o arranque (`polkit_agent_listener_register_
     with_options: assertion 'POLKIT_IS_SUBJECT (subject)' failed` no
     bars.log; BARS_EXITS=1145): o polkit do rolling passou a COBRAR o
     subject explícito e a forma simples registrava com subject NULO —
     com o lxqt já aposentado pela E101, a sessão ficava SEM agente
     (nenhum diálogo de senha jamais abriria). CURA: o listener cria o
     subject EXPLÍCITO (`/proc/self/sessionid` → `XDG_SESSION_ID`), sem
     subject honesto ele sai 1 com a mensagem clara; e o craft-bars
     ganha a DEMOÇÃO — 3 arranques mortos (≤5s) seguidos = o fallback da
     fila assume o trono (o loop cego virou rede de verdade).
  2. **O AVATAR QUE ERA O WALLPAPER** — o sedito do craft-lock trocava
     TODA linha `path =` do conf efêmero: o bloco avatar da E103 virava
     o PAPEL DE PARDE no lock ("preview feio entre o relógio e as
     credenciais", a "fotinha cortada"). CURA: o sed fica PRESO ao bloco
     `background` (escopo `/^background {/,/^}/`) — a foto real do dono
     volta ao círculo 1:1.
  3. **O 60 Hz QUE O STAMP ESCONDIA** — o rig passou a sessão inteira em
     60 Hz com o conf salvo em 200 Hz (`apply: já aplicado nesta sessão
     (stamp) — nada a fazer` a cada 5s no display.log): o mode1 reset do
     amdgpu no resume reverte o modo e o stamp E96 mandava calar. CURA: o
     apply RECONCILIA — conf ≠ realidade, estável por ~30s (a escolha do
     dono em curso termina dentro: o watch grava em ~8s) = REAPLICA o
     arranjo salvo; o stamp `fail` (apply abortado) não re-tenta.
  4. **O FANTASMA DA TOP BAR** — o `format-stopped` desenhava o ícone
     ■ para player PARADO (a aba fechada, o widget ficava). CURA:
     `format-stopped: ""` — vazio = some (a promessa do comentário do
     módulo vira fato); e o craft-dump v2.10 FOTOGRAFA o barramento
     MPRIS (players vivos + status + faixa) — o próximo fantasma nasce
     com nome no papel.
  5. **A FOTO DO DUPLO LOCK** — o 'pediu a senha duas vezes' não tinha
     papel (nenhum log de nascimento): o craft-lock v2.6 ganha a
     PORTEIRA (flock único — a corrida idle 120s × sleep-hook não gera
     spawn paralelo; a porta fecha enquanto o hyprlock vive) e o
     lock.log (argv + ppid = a porta e QUEM chamou); o craft-dump
     fotografa nascimentos + lock vivo + journal.
  6. **pkgrel 47→48 NO MESMO COMMIT** (lei E41).
- **E104 — A PELE DO MENU + A PORTA DO DESAFIXAR** (a denúncia do dono,
  12/nov: "cliquei com o botão direito… ele não mudou nada, não foi
  atualizado"; "fica aparecendo os nomes dos pacotes"; "eu consigo fixar,
  mas eu não consigo tirar um aplicativo da dock. Como é que eu faço?").
  A PERÍCIA (o papel antes do dedo) nomeou o réu ESTRUTURAL: o menu.xml
  morava SÓ no skel — veículo da ISO — e o menu do rig vivo ficava
  CONGELADO na era da ISO que o instalou (o menu do rig v2.10.28 não
  tinha nem o Displays… da E89, nem o Modo de jogo da E103, nem o
  Desafixar). As curas:
  1. **A PELE DO MENU (a gramática E91 na 3ª pele)** — o menu.xml v2
     viaja NO PACOTE (`/usr/local/share/elite/labwc/menu.xml`, build.sh)
     e alcança homes VIVOS via craft-rice: fóssil (as 4 versões
     históricas do git, incluindo a ISO v2.10.28 do rig do dono —
     `MENU_FOSSILS`) = renova COM BACKUP; marcador (a v2 carrega
     "entregue por craft-rice") = renova; personalizado = intocável +
     `craft-rice --menu-adopt`. A renovação dispara `labwc-msg
     reconfigure` — o menu novo aparece na SESSÃO VIVA (sem relogin).
  2. **O RÓTULO NUNCA NOMEIA O PACOTE** — "Leitor de PDF (papers)",
     "Calculadora (qalculate)", "Lock (W-l)" e "Captura de tela (região)"
     viram rótulos limpos; o EXEC resolve pela varredura (a escola do
     Navegador generalizada: papers→evince→zathura→okular;
     qalculate→gnome-calculator) — "de acordo com o que existe no
     sistema" (dono).
  3. **A PORTA DO DESAFIXAR** — o `craft-pin rm` existia desde a v2.0
     como CLI INVISÍVEL (e o menu da dock saiu na v2.10.8 por ordem do
     dono, fechando a 2ª porta): o craft-pin-pick v3.0 ganha `--rm` —
     a lista dos FIXADOS com o nome real (Name[pt_BR]; .desktop
     desinstalado segue removível pelo ID cru — o órfão que o dono quer
     ver fora) → craft-pin rm (backup .bak.last + SIGUSR2 na dock).
  4. **pkgrel 45→46 NO MESMO COMMIT** (lei E41). Contratos E104 na fase
     4 (a âncora E103 refrescada + 9 assertivas novas). Suíte GO 5961
     peças · 0 falhas. Chegada ao rig: `sudo craft-update` → o craft-rice
     renova o menu no próximo arranque OU no próximo lock (E100) —
     sessão viva via reconfigure.

- **E103 — A REUNIÃO DOS TRONCOS + A ABSTRAÇÃO: O POLIMENTO SÊNIOR** (a missão do dono: "lapidar,
  otimizar e refatorar… abstração, estados de fazer e desfazer, uso por
  diversos usuários… nada de remendo que funciona em partes"). O trabalho
  nasceu como E101 na linha divergida do repositório (067cb96 — a dose
  v6, o polkit sob demanda, o OSD e o modo de jogo ficaram PRESOS fora do
  tronco enquanto o canal da linha velha pagava a run #66 vermelha) e
  chega ao tronco limpo unificado como E103 — o trunk volta a ser UM
  (a v2.11.3 é a origem; o main volta a apontar para ela com o trabalho
  em cima). Nove frentes:
  - **A DOSE COM AUTO-CURA** (craft-update v6) — a prova do papel 10/nov
    (dose ao ligar RECUSADA por 'elite-sleep-report existe no sistema de
    arquivos' + comandos manuais no papel — a lei do dono: atualização que
    chega INSTALA): `cura_orfao` (quarantena bak- do sem-dono com a prova
    do `pacman -Qo` ANTES da mão + retry narrado nas três portas; subclasse
    COM dono segue ensinando — mover seria roubo) + `lista_404` (as peças
    que o db ADVERTISE sem arquivo saem da dose e ela refaz — o
    `brave-origin` de mentira da cena; o nome COM traço via rsplit guloso) +
    o `-debug` FORA da dose (artefato de desenvolvimento — a primeira
    camada; o canal é a segunda).
  - **O CANAL SE PROVA** (publish-packages.yml) — `repo-add` recebe
    EXATAMENTE o conjunto que embarca (a era dos pwvucontrol-debug/wlrctl-
    debug no db sem upload morre — a recusa 404 do rig de 10/nov) + os
    órfãos -debug PRUNADOS do db-base ANTES do repo-add + verificação
    db↔assets no fim da run (cada entrada do db precisa de asset na
    release — a classe 404 impossível ANTES de o rig pagar). A cura da
    divergência: a 1ª verificação reconstruia nome-versão-arch e mentia
    para as peças -any (a run #66 reprovou 4 assets SADIOS por hardcode
    -x86_64) — o %FILENAME% do db é a fonte da verdade.
  - **O POLKIT SOB DEMANDA** (a diretriz: "prompt APENAS quando uma
    aplicação solicitar… RAM nula em idle") — a perícia no fonte do polkit
    provou: o polkitd NUNCA D-Bus ativa agentes (o agente se REGISTRA) e
    REJEITA um segundo por sessão — o corpo certo é DOIS: `vendor/elite-
    polkit-listener.c` (C vendado, sha pinado, compilado no pacote único —
    GDBus puro, idle ~1–2 MB, o diálogo zenity só DURANTE o desafio,
    até 3 tentativas, senha zerada da RAM) eleito pelo craft-bars na fila
    nova (listener → lxqt → hyprpolkitagent → polkit-gnome), o spawn
    residente do autostart morto e o residente perdedor aposentado.
  - **O OSD COMPLETO** — swayosd na ADOÇÃO (o rig do dono nasceu antes da
    E74 — a barra nunca existiu lá), binds com a gramática ATUAL
    (`--output-volume raise/lower/mute-toggle` + `--input-volume
    mute-toggle` no MIC — o estado do mute é feedback), config da casa
    (top_margin 0.86 = LOGO ACIMA da dock, show_percentage, duration 900
    = menos de 1 segundo) viajando NO PACOTE e alcançando homes vivos
    pela gramática do rice, daemon na supervisão (morre → volta em ≤5s).
  - **A GRAMÁTICA DAS SKINS GENERALIZADA** (craft-rice) — a lei E91 da
    lock skin vira `skin_ensure` ÚNICO para TRÊS peles: lock + **rc.xml**
    (rede de fósseis com os shas históricos do git — o rig recebe os binds
    E103 SEM --rc-adopt) + **swayosd/config.toml**; portas --lock-adopt /
    --rc-adopt / --skin-adopt com backup .bak-; o rc.xml do skel ganha o
    marcador e o menu.xml nasce XML VÁLIDO (o `--check` em comentário era
    XML doente há eras — labwc tolerava).
  - **A PELE v6 DO LOCK** (a missão: avatar 1:1 rigoroso, hierarquia
    vertical, rodapé 0.6) — AVATAR em círculo PERFEITO (o craft-lock
    recorta a fonte com ffmpeg crop min(iw,ih)+scale 256 para o cache
    com mtime — retangular viraria elipse: o corte assimétrico morre;
    fontes ~/.config/elite/avatar.png → ~/.face), relógio 100px no terço
    superior, pílulas com GAP DE 24PX (78px centro-a-centro − 54), rodapé
    'sessão bloqueada' a rgba(171,178,191,0.6); a v5 entra na rede de
    fósseis (quem adotou renova PELO FÓSSIL, sem porta manual).
  - **OS APPS PADRÃO COMO VARIÁVEIS** (a abstração FreeDesktop) —
    /etc/profile.d/10-elite-defaults.sh (TERMINAL/FILEMANAGER/EDITOR/
    VISUAL/BROWSER com os defaults da casa — a variável PRESENTE do
    usuário nunca é tocada), exo-open lendo ${TERMINAL:-foot}/
    ${FILEMANAGER:-thunar}/${BROWSER:-brave}, o menu raiz sem binário cru
    (o labwc roda o Execute via sh — a variável vale), as labels sem nome
    de app redundante.
  - **O MODO DE JOGO DE FÁBRICA** (a diretriz: "o modo de jogo do CachyOS
    ou do feral, o que for melhor… performance no CPU quando entrar no
    jogo… ou um botão no sistema") — OS DOIS: o músculo é o gamemode do
    Feral (JÁ na ISO; sob D-Bus activation = RAM zero no idle; governor
    performance + amd_performance_level high + rollback automático pelo
    /etc/gamemode.ini da casa, dono único do pacote) e o cérebro é o
    `craft-game` NOVO (menu/status/on/off/watch/hook: o watch detecta a
    família de jogos e REGISTRA O PID DO JOGO — o reaper de lá sabe da
    morte, a casa não conta nada duas vezes; o manual usa holder próprio;
    avisos -u low; AUTO=1 em ~/.config/elite/game.conf é o contrato, o
    watch na supervisão do craft-bars, a porta no menu raiz).
  - **A VIGÍLIA DO SYSCTL** (elite-post-transaction) — o papel 10/nov
    provou o drift (kernel em vm.swappiness=150 com o conf da casa pedindo
    180 — o cachyos-settings reescreveu depois do firstboot e o
    systemd-sysctl só roda no boot): o hook compara CADA chave do
    99-elite.conf com o kernel vivo e re-aplica na hora, com a prova no
    papel.
  - **A DOCK SEM DUPING** (craft-dock-gui) — a classe DAEMONIZADA não
    mente com a morte do lançador (o papel 10/nov: 'thunar.desktop morreu
    sem mapear (rc=0)' em LOOPS — o release instantâneo deixava o vão
    aberto e o clique seguinte lançava OUTRA): a LIST fresca na morte
    aposenta o guard como VENCEDOR e a graça curta de 3s cobre o vão do
    Thunar (o crash real espera 3s, o duping espera 0s); fixar/desfixar
    seguem os DOIS sentidos pela porta própria (craft-pin rc 1 na
    duplicata — tentativa repetida nunca vira loop de notificação).
  - **A CENTRAL MANDA NO POP-UP** (swaync) — `notification-visibility`
    low→muted: urgência baixa NUNCA sobe pop-up, vai direto para a
    central/histórico; pop-up flutuante é lugar de normal/critical; o
    'já estava fixado' desce para -u low (estado não é evento).
  - **O MUNDO DE PROVA** — a suíte ganha a cena da cura nas DUAS classes
    (sem dono: quarantena+retry rc 0; com dono: recusa honesta rc 1,
    nada movido) + a cena 404 (peça fantasma sai e a dose refaz) + o
    mock sudo no mundo E46 (o sandbox NÃO-root tem o mesmo poder do root
    do CI — a lição bimodal E64) + os contratos estáticos de TODAS as
    frentes acima. GO 3087 peças · 0 falhas · 1 pulo (a fase de release
    sem rede no sandbox — bimodal por desenho).
  - **pkgrel elite-system 44→45 NO MESMO COMMIT (lei E41)** — bins novo
    (craft-game), C novo (elite-polkit-listener.c), 9 bins de conteúdo
    mudado, skel novo (swayosd/config.toml, gamemode.ini, profile.d) e os
    XMLs da pele E103. Chegada ao rig: `sudo craft-update`.

- **v2.10.19 — E31: O PT-BR COMPLETO E O SUSPEND DESTRAVADO** (o dono:
  "mistura de inglês com ptbr… como a data e o open terminal here" +
  "ele vai pra tela de bloqueio e fica todo tempo ligado nela… nunca entra
  em idle como o modo suspender faz e já funciona"; e a diretriz: "o código
  todo deve ser analisado de caractere a caractere"):
  - **LOCALE DE FÁBRICA** — a ISO não tinha `/etc/locale.conf`: a sessão
    LIVE nascia em locale C ("Mon 31 Oct" no relógio do waybar, "Open
    Terminal Here" no Thunar). O pt_BR.UTF-8 JÁ era gerado de fábrica
    (E15) — faltava a sessão USAR: `locale.conf` novo (LANG=pt_BR.UTF-8)
    + locale EXPLÍCITO no módulo clock do waybar (o strftime é do
    PROCESSO, não herda a sessão — "seg 31 out" em toda superfície). No
    disco instalado o calamares segue dono do arquivo (idioma escolhido).
  - **O SUSPEND-VIA-IDLE DESTRAVADO NO RIG** — o "lock eterno" tinha causa
    provada: o conf do rig carregava `SUSPEND_MIN=0` SELO do menu antigo
    (o printf do pré-v2.10.12 gravava `${SUSPEND_MIN:-0}` — escolha que
    nunca foi do dono), somado aos dois swayidle do dump p6aw. Cura de
    campo `scripts/live/cura-e31.sh` (escola cura-viva): conf normalizado
    (0/ausente → 20, .bak + sha256), OFF_MIN ≥ LOCK_MIN garantido,
    binários vigentes reinstalados, sessão reciclada — lock 10min → tela
    apaga 15min → suspend 20min.
  - **BELL MUDO DE VEZ** — foot `[bell]` urgent/notify → no: morto o wall
    (E30), o que sobraria é BEL de programa/zsh virando toast. Terminal
    não é fonte de avisos (doutrina "só o essencial").
  - **A REVISÃO CARACTERE A CARACTERE PEGOU UMA MINA** — a cura-e30 da
    v2.10.18 rodava `bash -n` em config.top (JSONC) e menu.xml (XML): o
    '(' do comentário derruba o parser e a cura ABORTAVA na mão do dono
    no passo 2/5 (depois dos binários, antes dos configs). Prova feita
    aqui: ambos os arquivos falham o bash -n. Cura: `prove_data()` —
    marcador + não-vazio para dados; bash -n é só para shell.
  - **CI COM DENTES** — a Lei da Release Única Viva virou STEP do job
    release (publicou a nova → apaga as outras; tag nunca —
    `--cleanup-tag=false`); falha de tag abre ISSUE de diagnóstico
    (`notify-failure`) — a build mensal automática tem sinal durável.
- **v2.10.8 — A DESPEDIDA DO VERBO (ordem do dono no 1º dia da 10.7)**: no
  primeiro dia da 10.7 instalada, o dono sentenciou: **"o botão de janelas
  abertas eu quero remover"**. A cadeia inteira do comutador/menu sai do
  `craft-dock-gui` com cirurgia e contrato:
  - **REMOVIDO**: o comutador clicável (v2.10.1), o MENU das janelas
    (v2.10.3), as leis de clique-fora/graça do ✕ (v2.10.4), o estado, o
    menubox da árvore GTK, o tick, o toggle e o CSS (`#dockmenu`/
    `#menurow`/`#rowclose` do fallback embutido E do `dock.css` do dono —
    que agora termina no fio dos dinâmicos). 239 linhas de código a menos
    no arquivo (1265 → 1026).
  - **FICA TUDO O QUE FUNCIONA**: pins · dinâmicos (a dock auto-adaptável)
    · indicador de janela real (daemon LIST) · verbos da pílula (esquerdo
    foca/cicla entre as janelas do app · meio encerra o programa · direito
    pin/instância) · fallback wlrctl · ceifa de zumbis.
  - **O ciclo de janelas é do TECLADO**: A-Tab/A-S-Tab do compositor (com
    OSD) — cada um no que é melhor; a dock nunca fica pior por causa da
    cura (a lei do fallback intacta).
  - O daemon `craft-toplevel` continua (os indicadores e os verbos vivem
    dele) — inclusive o recibo de foco da v2.10.7.
  - Suíte: 7 leis novas da extinção (nogrep/grep honestos) — **1803 peças
    · 0 falhas · GO**.
- **v2.10.7 — O 1º RIG-INSTALL FALOU (dump 0qmq) — as curas de campo**: a
  10.6 foi instalada no rig do dono e o craft-dump v2.0 voltou falando
  (o método v2.0.6 funcionou). Os achados com prova no papel e as curas:
  - **O BOOT DE 30 MINUTOS (o achado pesado)**: o `elite-firstboot` rodava
    `WantedBy=multi-user.target` e segurou o `graphical.target` por
    **30min 9s** — pacman da stack lib32 lento (mirror cdn77 com 404 +
    wifi Intel 7260 empane no meio) até o `TimeoutStartSec=1800` matar o
    serviço. Agora o firstboot corre `After=WantedBy=graphical.target` —
    o desktop sobe primeiro, o tuning termina em background (o mesmo
    trabalho, sem refém).
  - **O GUARD DO SNAPPER MENTIA**: `snapper --no-dbus list-configs` sem
    nenhuma config sai **0 e silencioso** — o `|| create-config` nunca
    armava (rig: snapper 0.13.2 instalado, ZERO configs, `/.snapshots`
    nunca nasceu, `grub-btrfsd` FAILED — o rollback D1 ainda morto por
    lógica, não por gate). A verdade é a SAÍDA: `list-configs | grep -qw
    root` decide.
  - **O Z2 PULAVA O US-INTERNACIONAL**: o guard `KBL != "us"` tratava
    layout `us` como "default, nada a fazer" — mas a VARIANTE `intl` É o
    que precisa viajar (dead keys). Rig: localectl `us + intl` e
    `/etc/environment` SEM XKB — a sessão nasceu us() seca. Escreve se o
    layout ≠ us **OU** a variante existe.
  - **O ACK HONESTO DO DAEMON (craft-toplevel 1.0-2)**: o rig clicou o
    comutador 13× ("menu das janelas aberto"), mandou foco 3× ("foco por
    id"), recebeu ACK de tudo — e NADA na tela. O `OK` do daemon só prova
    que o request saiu (opcodes ✓ contra o XML oficial do wlroots, marshal
    ✓, flush ✓ no loop, labwc ✓ `desktop_focus_view(raise=true)` — o elo
    sem prova é a obediência do compositor). O daemon agora COBRA recibo:
    o `state(activated)` do alvo confirma; state de outra janela ou
    timeout de 2s denuncia — veredito em `toplevel.log` (viaja no dump).
  - **O DUMP v2.0.1 GANHOU AS PROVAS QUE FALTARAM**: `/sys/power/state` +
    `mem_sleep` + `loginctl can-suspend` (o veredito do suspend com prova
    do kernel — o menu disse "não" e o papel não tinha o que julgar),
    journal das units Elite falhadas (`-u elite-firstboot -u grub-btrfsd`
    — o `-p err` afogou o erro do grub-btrfsd), `bluetoothctl show` +
    `lsusb` (lista vazia de BT precisa de réu), fuzzel.ini no papel (a
    linha :35 `ain].exit-on-focus-loss` gritou em TODO menu), toplevel.log
    e host via `uname -n` (o `hostname` não existe em toda ISO — o rig
    estampou "host: ?"). O NUL do termbin morreu no capture (`tr -d
    '\0\n'` — a linha 292 do rig gritou de novo).
  - **O EPÍLOGO É LEI**: `ExecStopPost` na unit registra o
    `SERVICE_RESULT` em sucesso, falha OU timeout-kill (no rig o serviço
    morreu aos 1800s e o log terminou no meio do systemctl, sem história).
    O marker v4.5 (retry por rede/driver) fica de pé.
  - Suíte: 12 contratos novos na fase 4 provando cada cura.

- **v2.10.6 — A RODADA 2: O DONO PEDIU "COM TODO O NOSSO CÓDIGO"** (a
  validação por simulação que nasceu na v2.10.5 virou MÉTODO: 4 domínios
  percorreram os ~12.700 linhas — sessão/dock, energia/manutenção,
  instalação, CI/forense/suíte — 80 cenários, prova file:line para cada
  veredito; as curas que sobreviveram à perícia):
  - **O ANTI-TAMPER QUE REPROVAVA REPO SÃO (o bug funcional provado)**:
    o tamper da cadeia B escrevia 'X' fixo sobre 1 byte aleatório — se o
    byte JÁ fosse 'X' (0x58, ~1/256; flagrado 3/512 na própria auditoria),
    o sha256 passava, a peça falhava e a suíte INTEIRA ia NO-GO. Agora o
    tamper escreve o COMPLEMENTO do byte lido (mudança matemática
    garantida).
  - **O GATE DO BTRFS QUE NUNCA RODAVA**: 'mount | grep -q " on / btrfs"'
    NUNCA casava (o util-linux imprime 'on / type btrfs') — snapper,
    /.snapshots e grub-btrfsd não nasciam em NENHUMA instalação, btrfs
    inclusive: o rollback morria em silêncio. findmnt decide (o mesmo
    idioma do install-stage), nos DOIS caminhos (firstboot E interativo).
  - **O OS-PROBER QUE NINGUÉM LIGAVA**: o GRUB 2.12+ desliga por default
    ('#GRUB_DISABLE_OS_PROBER=false' comentado) e nada descomentava — o
    Windows/2º SO nunca entrava no menu do disco instalado. O stage M1.1
    liga o knob (valor persiste no alvo).
  - **O HÍBRIDO QUE PERDIA A dGPU**: iGPU intel desenhava e o
    gpu_cleanup_foreign REMOVIA o driver nvidia inteiro — a RTX/GTX do
    Optimus ficava inútil. HYBRID=1 preserva o stack (offload/PRIME) e
    reconcilia só o que é estranho de verdade; nvidia-utils garantido.
  - **A MORTE NO MEIO DO CLIQUE**: ACT falhou + conexão morta = o clique
    na janela VIVA lançava DUPLICADO (snapshot velho). Degrada ao fallback
    (wlrctl tenta focar; só abre se TODAS as formas falharem) —
    _fallback_focus é o lugar único da lei v2.10.
  - **A FRONTEIRA DA CONTENÇÃO**: 'foot' ⊂ 'footclient' casava e o MEIO
    no pin do foot encerrava janelas do footclient (o fallback wlrctl,
    exato, mudava de mão e abria outro). _near_match: fronteira = o char
    colado não é letra/número — brave⊂brave-browser segue, footclient
    segue foot. A MESMA lei chega ao índice de .desktops: o botão dinâmico
    do Brave (comm 'brave' ≠ chave 'brave-browser') nasce.
  - **AS ÂNCORAS DA SUPERVISÃO**: 'pgrep -f craft-toplevel' somava o
    EDITOR com o fonte aberto — supervisão cega e USR1 de toggle no vim.
    toplevel/swayidle por comm (-x), dock por cmdline ANCORADA (bars,
    probe e craft-dock).
  - **O IDLE ENTRA NA SUPERVISÃO**: swayidle lançado UMA vez no autostart
    morria calado e lock/DPMS/suspend ficavam fora para sempre. craft-bars
    vigia (≤5s, ausência intencional silenciosa quando "Nunca"); o spawn
    do autostart saiu (um só lançador — a corrida fork/exec que se
    pkillava deixaria 'SAIU exit=143' no gate).
  - **AUTORIZAÇÃO ≠ SENHA ERRADA**: 'Not authorized to control networking'
    (polkit) casava '*auth*' e o perfil BOM era apagado. Ramo próprio SEM
    delete + aviso honesto.
  - **O 2 DO MENU É TOGGLE**: o rollback era o último irmão que tratava
    ec=2 como falha (toast falso). E o craft-clean morria calado com EOF
    no prompt (read || ans='').
  - **O AUTOLOGIN DO LIVE NÃO ENTRA NO INSTALADO**: o drop-in com
    User=liveuser sobrevivia ao unpackfs — o firstboot remove o bloco
    [Autologin]. E o TECLADO DO CALAMARES chega à sessão: XKB_DEFAULT_
    LAYOUT no /etc/environment (ABNT2 no desktop inteiro, não só no
    greeter).
  - **O POLKIT COMPLETO**: a variante suspend-multiple-sessions faltava
    (as demais tinham) — suspend com 2ª sessão pedia senha.
  - **O ALVO REAL DO LOG DO CALAMARES**: o mountPoint é um mkdtemp
    'calamares-root-*' — /mnt era código morto; o glob entra e o doc diz
    por que a promessa v2.0 se cumpre (preservefiles upstream).
  - **W-Tab EXPLÍCITO**: o <default/> do labwc podia trazer de volta a
    lista de janelas aposentada pela porta dos fundos — bind declarado
    (None) e a lista mora só na dock.
  - **O RUÍDO DO AUR**: o tail da tentativa 1 falhada não mancha mais o
    log que a tentativa 2 cura (só a falha FINAL imprime).
  - **A FORENSE COM CIÊNCIA COMPLETA**: 4 regras FATAIS incondicionais
    ('is marginally trusted', 'conflicting dependencies', 'failed to
    install packages', 'No space left on device') ganharam fixture —
    até a Rodada 2 eram cegas nos dois sentidos — e o ramo downloader/
    'cache completo' (SEM baseline) foi exercitado pela 1ª vez. qemu-boot-
    test alinha o gate local ao CI (sleep 15 + FUZZEL_BIN/INI).
  - **O TOKEN QUE DORMIA NO CONTAINER**: checkout com
    persist-credentials: false (o .git entrava num container
    --privileged) e tests.yml com permissions: contents: read.
  - Suíte: contratos das curas + fixtures novas (o placar exato na run).
  - **O DUMP v2.0 — O RIG FALA COMPLETO**: o craft-dump ("btop completão")
    ABRE com o VEREDITO RÁPIDO (probe da sessão + units falhados + disco
    raiz) e ganhou a tabela REAL de janelas do daemon toplevel (o socket
    que a dock fala: app_id/flags/rank MRU/título — o teste do btop chega
    com prova), pins vs dinâmicos, driver EM USO da GPU (lspci -k — a cura
    D5 com evidência), findmnt / (lição D1), história de boots,
    temperaturas sem lm_sensors, layout real de monitores (wlr-randr entra
    na ISO), rede (nmcli — a cura B2 com evidência), áudio (wpctl),
    idle.conf (a escolha do dono viaja) e XKB (o ABNT2 com prova). O
    --upload ganhou timeout (rede morta devolve o terminal em 15s) e a
    contagem da dock no dump usa a âncora da Rodada 2 (o comm é python3).
- **v2.10.5 — A AUDITORIA QUE CRUZOU A ILHA** (o dono pediu: "faz várias
  simulações de uso e olha como o código reage — quero validação real que
  a distro é bem pensada e estável, tudo da melhor forma"). 5 personas
  percorreram os ~7.000 linhas de código (sessão, teclado, energia,
  manutenção, instalação, CI); 40+ achados períciados um a um; as curas
  que sobreviveram à prova:
  - **O TERMINAL FALAVA OUTRA LÍNGUA**: foot.ini `shell = /bin/sh -l`
    abria bash-POSIX SEM o .zshrc — starship, autosuggestion, aliases:
    tudo morto, silenciosamente, no terminal principal da distro. O
    shell é o zsh (`/usr/bin/zsh -l`).
  - **A CONTRADIÇÃO OPTIMUS**: install-stage decide GPU por
    /sys/class/drm (vê o dGPU → MODULES=(nvidia …)) e o tune decide pela
    1ª linha lspci (híbrido → intel → REMOVE o nvidia) — o MODULES
    órfão matava o PRÓXIMO `mkinitcpio -P` ("module not found") e o
    boot ia pro emergency shell. gpu_cleanup_foreign agora RECONCILIA
    o initramfs + apaga modprobe.d/00-elite-nvidia.conf órfão.
  - **A BATERIA QUE RESPONDE**: craft-bat morria CALADO em máquina sem
    bateria (set -e + grep rc=1 — a mensagem amigável era código morto,
    provado em sandbox); upower nem estava na ISO. Reescrito em
    /sys/class/power_supply puro + módulo battery na waybar (clique =
    resumo) — o notebook entrou na interface.
  - **A SUÍTE NUNCA VIA UMA TAG**: push de v* não disparava a suíte e o
    publish-artifact publicava a ISO de QUALQUER run (verify vermelho?
    tanto faz). Agora: job `suite` é GATE `needs` do release, tests.yml
    ouve tags, e o publish GATEia a conclusão do run de origem.
  - **O FORENSE APRENDEU A CURA DO #116 INTEIRA**: "failed to
    synchronize" de round transiente (que o preflight cura com
    "cache completo") era FATAL incondicional — falso positivo da
    mesma janela do #116. Condicional com a mesma prova do downloader;
    sem cura segue FATAL. E o makepkg do AUR não mais mancha o log com
    o ruído da tentativa 1 ("target not found" curado na 2).
  - **O MENU QUE PRECISA DE SENHA**: rede salva com senha trocada
    mascarava "rede fora de alcance" e a senha NUNCA era pedida de
    novo — o stderr do nmcli agora é diagnóstico: credencial recusada
    apaga o perfil e PERGUNTA (léxico EN+pt).
  - **O SUSPEND OPT-IN QUE MORRIA NO MENU**: trocar o tempo de lock
    pelo menu regravava idle.conf SEM SUSPEND_MIN — suspendia nunca
    mais, silenciosamente. Viaja no reescrito (2 caminhos) + valores
    lixo no conf não matam o daemon + falha de menu ganha notify.
  - **O SUPERVISOR SEM IDENTIDADE**: craft-bars sem flock = 2
    supervisores após relogin apertado (barra duplicada); a corrida
    fork/exec do toplevel logava "SAIU exit=0" e o BARS_EXITS derrubava
    o gate do QEMU numa sessão SAUDÁVEL. flock + veredito por prova.
  - **AS VERDADES PEQUENAS**: veredito sem as 5 fases na mesa = NO-GO
    (fase morta não deixa linha); swaync com guarda (o aviso universal
    era o único daemon sem supervisionar/protect); udev nvme parava de
    escovar partições (TEST!=partition); Keysym do screenshot em
    minúscula (W-p/W-S-p, fim da ambiguidade região×tela do keysym 'P');
    fonte dos títulos é a REAL (JetBrainsMono NF — "JetBrains Mono"
    com espaço caía no fallback); foot/waybar/rc.xml falam a mesma
    família; --anchor probado no pin-pick/rollback (a lei "flag nova
    que mata"); Hidden e Name[pt_BR] entram no picker; can-suspend
    ANTES do lock (toast que ninguém via); selo do fix-keys só com
    cura feita; raiz ext4 não mais nasce com grub-btrfsd FAILED;
    libpulse explícito; image-visibility com valor de enum; nome do
    pacote sstp correto; zshconfig aponta pro editor que existe;
    KVM real no verify; journald/README/VERIFICATION/BUILDING/
    SCRIPTS concordam com o código.
- **v2.10.3 — O MENU DAS JANELAS** (o veredito do dono sobre a comutadora
  da v2.10.1/2, ponto a ponto):
  - **"eu esperava algo como o menu do alt+tab… não consigo escolher para
    qual programa quero voltar ou encerrar"** — o ciclo cego morreu: o
    comutador agora ABRE O MENU das janelas. Cada janela é uma linha
    (ícone do app + título, na ordem MRU do daemon — a semântica do
    alt-tab), o clique na linha foca/restaura a ESCOLHIDA e o ✕ da linha
    encerra AQUELA janela. Escolher é sair do menu. SEM preview, SEM
    miniatura — a linha é o OSD do alt-tab, agora clicável. O menu mora
    NA MESMA superfície da pílula (zero superfície nova, zero input
    fantasma), nasce invisível, cresce para cima e some na escolha.
  - **"o ícone fica mudando para o ícone dos programas, achei isso muito
    ruim"** — o botão não é mais ninguém: ícone FIXO
    (`preferences-system-windows`); quem carrega ícone de app é a LINHA,
    dentro do menu.
  - **"fecho um programa da dock e aquele marcador de aberto está
    continuando"** — a doença real: todo app lançado pela dock é filho
    DELA; saído sem colheita virava ZUMBI com `/proc/<pid>/comm` vivo e
    o scan lia o morto. Cura dupla: ceifa por `waitpid` não-bloqueante a
    cada tick (`_reap_children`) + o critério do "aberto" virou a
    JANELA REAL do daemon (processo em 2º plano sem janela não acende
    indicador, não segura botão dinâmico e não vira "focar" — é abrir).
  - **"a parte de programas em segundo plano não funciona, clico na
    tarefa e ela não encerra"** — craft-bgapps v4.1: a escolha era
    `Nome (pid N)` e o corte `${choice##*pid }` deixava o `)` no fim — o
    guard `*[!0-9]*` rejeitava TODA escolha ("escolha sem pid válido" no
    menus.log) e o kill NUNCA partia. O pid agora é só dígito
    (`tr -cd '0-9'`), com prova funcional na suíte. E a dock empatou o
    verbo: o MEIO no botão do app ENCERRA O PROGRAMA (todas as janelas
    recebem o WM_DELETE gracioso).
  - **MATCHING que faltava** — app_id composto casa por STEM
    (`org.xfce.Thunar` → `thunar`) e por contenção (≥4 chars, dois
    sentidos): janelas que o casamento antigo não via deixavam o fecho e
    o intercâmbio cegos.
  - **Leis intactas**: fallback v2.10 (daemon morto = /proc + wlrctl),
    A-Tab/A-S-Tab do compositor, a escada de raio 20–12px da lei v2.3.9,
    `font-size` banido do dock.css. O daemon `craft-toplevel` NÃO mudou
    (sha256 do PKGBUILD intacto — o CYCLE segue na API do socket; a dock
    é que não o usa mais: escolher venceu adivinhar).
  - Suíte: **1690 peças · 0 falhas · GO** (baseline 1673 — +17 líquidos:
    o contrato do CYCLE reescrito, 16 novos)

- **v2.10.2 — A CURA DA #117** (a v2.10.1 NUNCA publicou: o gate do verify
  pegou o daemon morrendo em loop no live e travou o release — o sistema
  funcionando como projetado):
  - **O QUE O GATE VIU**: TOPLEVEL_COUNT=0 · TOPLEVEL_SOCKET=DEAD ·
    BARS_EXITS=25 — o craft-toplevel nascia e morria a cada ciclo do
    supervisor (5s), com o stderr honesto no bars.log:
    `message too short, object (2), message global(usu)`.
  - **CAUSA-RAIZ**: o marshal MANUAL do `get_registry` usava o opcode 0 do
    wl_display — que é o **SYNC** (get_registry é o 1). O compositor criou
    um callback no id 2; meu cliente o tratava como registry; o
    `done(serial)` de 4 bytes chegava "too short" para o `global(usu)`.
    Nenhum global foi anunciado → sem manager → saída honesta exit 1.
  - **CURA**: `wl_display_get_registry()` da PRÓPRIA biblioteca (a função
    real existe desde sempre) + 2 contratos que proíbem marshal manual de
    request no display. O stderr honesto + supervisor + gate fizeram o
    trabalho de perícia sem uma linha extra de código de depuração.
  - Suíte: **1673 peças · 0 falhas · GO** (+2 contratos da lição)

- **v2.10.1 — A DOCK COMUTADORA** (o dono, ao pedir a v2.10 com navegação
  entre janelas: "a dock tendo meio que essa funcionalidade de alt tab
  perfeitamente pra navegar entre os programas abertos e etc ou até mesmo
  um atalho pra isso clicável na dock, pensa na melhor forma de fazer isso
  para que o dock não precise de preview dos aplicativos… o nosso é mais
  minimalista, produtivo, e com ui/UX extremamente bem pensada"):
  - **O PROTOCOLO DIRETO** — a limitação honesta da v2.10.0 ("por janela
    exige falar o protocolo direto") MORREU: o **craft-toplevel**, pacote
    novo compilado da fonte vendada do próprio repo (`vendor/craft-
    toplevel.c`, ~700 linhas de C, sha256 pinado, revisão independente
    3-a com 1 CRÍTICO corrigido — a compactação de janelas mortas movia
    structs apontadas pelo dispatcher; agora vive no heap, ponteiro
    estável), fala `zwlr_foreign_toplevel_management_v1` DIRETO com o
    labwc e serve a sessão num socket UNIX (`XDG_RUNTIME_DIR/elite/
    toplevel.sock`): LIST (janelas com flags, rank MRU, app_id, título),
    ACT (unset_minimized + activate **por id** — a restauração de
    minimizada é COMANDO DO PROTOCOLO, a "hipótese forte" da v2.10 virou
    lei), CLOSE e CYCLE (a próxima do **anel MRU** — o alt-tab de
    verdade). Dependência ÚNICA: libwayland-client (já ia na ISO).
  - **CLIQUE ESQUERDO = JANELA EXATA** — 1 janela: foca/restaura; N
    janelas: cicla ENTRE ELAS (a memória é de quem clicou); 0: abre.
    Fim da adivinhação de capitalização: o app_id do snapshot casa os
    candidatos case-insensitive (e o título como último recurso).
  - **O COMUTADOR CLICÁVEL (o atalho pedido)** — botão no FIM da pílula,
    existe SÓ com ≥2 janelas, **SEM preview e SEM miniatura** (minimalista
    como o dono manda): o ícone dele é o ÍCONE DO APP de destino — o
    clique anuncia onde vai cair — e o verbo é CYCLE; cliques seguidos
    caminham pelo anel inteiro. Some sozinho quando resta 1 janela.
  - **MEIO fecha por ID** (a janela focada do app; wlrctl no fallback).
  - **A LEI DO FALLBACK** — daemon ausente/morto = snapshot vazio e TODO
    verbo cai no caminho v2.10 (wlrtl case-variants / launch): a dock
    NUNCA fica pior por causa da cura. Conexão PERSISTENTE (zero fork por
    tick — o /proc scan dos indicadores segue à parte). O daemon é
    SUPERVISIONADO pelo craft-bars (restart ≤5s + stderr no bars.log;
    2ª instância é no-op: probe de socket vivo + flock de arranque) e
    nasce no autostart antes do supervisor.
  - **TECLADO × MOUSE, cada um no que é melhor** (a resposta à pergunta):
    A-Tab/A-S-Tab do compositor CONTINUAM (ciclo com OSD); a dock comuta
    por clique com o destino ANUNCIADO pelo ícone. Sem preview não é
    limitação — é o design (o preview está onde o mouse já está: no
    ícone do app).
  - **PROVA NO LIVE (gates novos)** — o probe da sessão agora reporta
    TOPLEVEL_COUNT e TOPLEVEL_SOCKET (PING real no socket), e o gate do
    verify cobra: daemon ≥1 E socket falando (processo sozinho não
    basta). 31 contratos novos trancam o protocolo (opcodes do XML
    oficial, dispatcher_data, new_id via .o, flock, heap), a esteira
    (PKGBUILD + sha256 pinado + packages.add), a dock (fallback lei,
    comutador, ciclo) e a sessão.
  - **O FORENSE APRENDEU O 2º CAMINHO DE CURA** (run #116: janela de 404
    transitória do mirror; o preflight re-sincronizou e fechou o cache, o
    forense não reconhecia a cura e matou uma ISO boa): "downloader
    falhou E o preflight fechou o cache depois" = benigno. O gate continua
    FATAL para downloader sem cura nenhuma (a lição v1.4 de pé).
  - Suíte: **1671 peças · 0 falhas · GO** (baseline 1640 — +31 líquidos)

- **v2.10.0 — A DOCK AUTO-ADAPTÁVEL** (rig do dono: "quando clico com o
  botão esquerdo no Brave ele abre como se fosse uma nova sessão… se eu
  minimizo programas não consigo voltar onde estava… quando abro um programa
  que não está fixado ele não vai pra dock… a dock deve ser auto adaptável e
  funcionar como funciona uma dock em qualquer sistema"):
  - **O FOCO QUE VIRAVA "NOVA SESSÃO" MORRE** — perícia: o matching do
    wlrctl é EXATO e case-sensitive; o bridge X11 do wlroots expõe a
    WM_CLASS com a capitalização do app ("Brave-browser") e os candidatos
    nasciam minúsculos → NENHUM casava → o fallback abria outra instância
    (o foot funcionava por ser minúsculo idêntico ao binário — o dono:
    "o foot funciona mas não é consistente"). CURA: TODO candidato
    (hint → StartupWMClass → binário → stem) vai em 3 formas canônicas
    (original/minúscula/Título) e o último recurso é por TÍTULO com o nome
    do app — para TODOS os apps. O "está rodando?" do clique também virou
    case-insensitive (o comm do /proc pode ter capitalização própria).
  - **APPS ABERTOS SEM PIN ENTRAM NA DOCK** (a parte que faltava para ser
    uma dock de verdade): app rodando sem pin e COM .desktop ganha botão
    dinâmico (ícone/nome resolvidos pelo sistema) após um FIO vertical;
    ao fechar, os dinâmicos somem sozinhos até restar só o fixado. NADA se
    fixa sozinho; o DIREITO num dinâmico FIXA (craft-pin add — .bak e
    reload SIGUSR2 de sempre). NoDisplay/Hidden NUNCA viram botão (a lei
    E21 da gaveta vale na dock). Dedup por desktop-id: fixado nunca
    duplica. Diff a cada tick: nada toca no GTK se nada mudou (zero
    flicker).
  - **O MEIO FECHA** (convencional das docks): wlrctl window close —
    WM_DELETE gracioso, o app confirma se tiver o que salvar.
  - **O POLL SIMPLIFICOU E CRESCOU**: a varredura direta de /proc (uid do
    usuário + comm) substitui o fork do pgrep a cada tick — N leituras sem
    NENHUM fork, sem ERE para escapar (a classe do audit 24-b é impossível
    por construção) e o MESMO scan alimenta pins e dinâmicos.
  - **Limitação HONESTA**: o matching é POR APP (comm/.desktop), não por
    janela — o wlr-foreign-toplevel não tem listagem via CLI (o wlrctl só
    casar). Duas janelas do mesmo app = um botão; se o rig reportar a
    necessidade de ciclo por janela, a v2.11 fala o protocolo direto.
    E a restauração de MINIMIZADA pelo activate é hipótese forte (a spec
    recomenda; o labwc decide) — validar no rig.
  - Página local do projeto APOSENTADA a pedido do dono ("pode apagar nossa
    página local aqui para não tomar tempo editando") — a prova real mora
    no CI e nos releases; o tempo vai para a distro, não para o espelho.
  - Suíte: **1640 peças · 0 falhas · GO** (baseline v2.9.2: 1627 — +13
    líquidos: 11 contratos da dock auto-adaptável + realinhamento do
    pgrep→/proc [o v2.5.0 vira proibição] + o scan por uid).

- **v2.9.2 — A LEI DO LOG SILENCIOSO (e a auditoria da sujeira inteira)**
  (dono: "Log calamaris não precisa mais abrir um terminal só pra aparecer
  logs… o que mais de sujo como isso ficou no sistema?"):
  - **O TERMINAL DE LOG DO CALAMARES MORREU** — a v1.9 cumpria o spec M1.2
    original abrindo um foot anexado (`tail -F`) ao session.log ANTES do
    instalador subir; um terminal que se abre SOZINHO é sujeira visual da
    mesma família do debloat: nada aparece sem pedido. O `calamares-elite-log`
    v2.0 mantém as duas frentes que valiam: o log completo persiste em
    **/var/log/calamares.log** do instalador E é copiado para o **/var/log do
    sistema instalado** (auditoria pós-boot) — log é ARQUIVO para auditoria,
    não janela para interromper. O launch.sh upstream segue intocado (E5a2).
  - **AUDITORIA DA SUJEIRA (a resposta ao "o que mais?")** — varredura de
    TODA a ISO atrás da mesma família (janela/terminal/processo visível que
    o sistema inicia sem pedido): (1) spawns de terminal — o do Calamares
    era o ÚNICO iniciado pelo sistema; todos os outros (W-Return/C-A-t foot,
    btop, pulsemixer, nano, TUIs de fallback do craft-connect) são resposta
    a pedido do usuário; (2) autostart do skel — só daemons headless
    (swaybg, craft-bars, swaync, polkit-gnome, udiskie --no-tray, craft-idle,
    craft-fix-keys, gnome-keyring, cliphist) — nada abre janela; (3) units
    de boot — elite-firstboot e elite-session-probe escrevem em
    /var/log e journal, zero aparição; (4) /etc/xdg/autostart — o upstream
    não entrega nada e nenhum pacote do rice spawna janela no boot;
    (5) Calamares NÃO auto-abre no live (o dono chama quando quer);
    (6) notificações existentes são FEEDBACK de ação (lei v2.3.10 "avisa e
    some") — nenhuma é iniciativa espontânea sem valor. Contratos novos
    provam a AUSÊNCIA (nogrep de foot/tail no wrapper) e a permanência da
    persistência.
  - Suíte: **1627 peças · 0 falhas · GO** (baseline v2.9.1: 1626 — +1
    líquido: o contrato que MANDAVA o terminal virou 2 proibições — foot e
    tail — na conta do bloco M1.2).

- **v2.9.0 — A GAIOLA MORREU (com prova), O ENCERRAR ENCERRA, A GAVETA FICA
  LIMPA** (rig v2.8.0, o dono: "matou o uso do mouse no sistema… eu não tô
  conseguindo sequer instalar o sistema pois o click do mouse não está
  funcionando direito, tá basicamente funcionando só na topbar e dock fora
  isso nada funciona click" · "a dock continua com o problema que falei de
  fazer tipo um refrash quando mexo nos menus" · "porque o meu click no menu
  de encerrar não está encerrando as tarefas?" · "oculta esses programas
  como xarchiver, gtk settings e etc que não precisa ficar na gaveta de
  aplicativos… ou são extensões, tipo o programa de documentos abrir pelo
  explorador de arquivos"):
  - **A GAIOLA MORREU — E A CLASSE DE BUG DELA É IMPOSSÍVEL POR CONSTRUÇÃO**
    — a perícia do código provou o crime: o campo da gaiola era setado
    DEPOIS da chamada que aplicava a região de entrada (a chamada lia o
    campo ainda vazio e RETORNAVA sem aplicar nada) → a gaiola nascia com
    a região de entrada DEFAULT (TODA a superfície) e o desarmar
    re-aplicava por UNIÃO (a rede só crescia) → UMA superfície invisível
    full-screen no layer TOP engolindo o clique de TODA janela — Calamares
    incluso (por isso nem instalar dava). CURA ESTRUTURAL: a dock volta a
    ser SÓ a pílula dela (layer BOTTOM) — zero superfícies auxiliares,
    zero regiões de entrada, zero telefone de menus. O clique fora de menu
    virou LEI DO COMPOSITOR: o rc.xml §Root executa `craft-menu-dismiss`
    (novo, ~40 linhas) no esquerdo (FECHA e não abre nada — sem menu é
    no-op de ~1ms: o esquerdo segue MUDO na prática) e no direito (FECHA e
    abre o menu-raiz NO LUGAR — nunca dois menus empilhados). O craft-menu
    perdeu o handshake (SIGRTMIN/ack/espera de 300ms): o menu nasce no
    frame em que é chamado. O "refresh" da dock ao abrir menu era a mesma
    família (superfície extra + troca de região + reinício do supervisor) —
    também morre aqui. Contratos de AUSÊNCIA provam: nenhum método, nenhum
    constante, nenhum layer TOP na dock.
  - **O ENCERRAR ENCERRA (e se o sistema recusar, o erro NUNCA é silêncio)**
    — o silêncio da v2.8 era a gaiola engolindo o clique (até o diálogo do
    polkit ficava intocável). Com o clique curado, a cinta que fica: se o
    `systemctl reboot`/`poweroff` RECUSAR por qualquer motivo (polkit,
    inibidor, logind), o craft-power loga e levanta toast normal na tela
    com o porquê (lei v2.3.10 mantida: toast que AVISA e SOME — nada de
    critical eterno). As regras polkit locais (`49-elite-desktop.rules`)
    já autorizavam power-off/reboot/suspend para o usuário local ativo.
  - **A GAVETA FICA LIMPA (E21)** — helpers/extensões/demos saem da grade
    de aplicativos SEM morrer: `NoDisplay=true` inserido pelo build (o
    customize do chroot) DENTRO do grupo `[Desktop Entry]` (appending cego
    no fim cairia num grupo de action e seria ignorado) — Exec/Icon/
    MimeType intactos. Fora da gaveta: **xarchiver** (o 7zip vive nos
    verbos do Thunar — "Criar pacote…"/"Extrair aqui"), **thunar-bulk-
    rename** (F2 do Thunar), **papers** (documentos abrem pelo explorador
    de arquivos), **nm-connection-editor** (o W-n e o menu Rede são a
    porta), **gtk3-demo / gtk3-widget-factory / gtk3-icon-browser** (demos
    de desenvolvedor do GTK). Idempotente por contrato.
  - Suíte: **1601 peças · 0 falhas · GO** (baseline v2.8: 1588 — +13
    líquidos: parse do Root prova o VERBO de cada botão, ausências da
    gaiola, o dismiss, o E21 e os caminhos de falha do sessão).
- **v2.9.1 — O CI DESMENTIU A SUÍTE LOCAL (e a suíte aprendeu a não
  mentir mais)** (Test Suite do main @ 4bddb1b: NO-GO — "peça defeituosa:
  exec: elite/airootfs/usr/local/bin/craft-menu-dismiss"):
  - **O CRIME**: o `craft-menu-dismiss` nasceu **100644 no INDEX do git**.
    O disco deste sandbox entrega `rwxrwxrwx` para todo arquivo — a peça
    `exec:` olhava o FILESYSTEM (`[[ -x ]]`) e era **viciada aqui**: passava
    local e reprovava no CI. O que o checkout do CI e o squashfs da ISO
    herdam é o MODO DO INDEX = 0644 → no live o script do dismiss nasceria
    não-executável (**203/EXEC** — a classe já provada com o elite-tune no
    diag-boot2) e a lei do compositor do rc.xml chamaria um binário morto.
    A cadeia da suíte parou na 1ª falha — a auditoria completa do index
    provou que era o ÚNICO binário quebrado (o mesmo buraco do craft-idle
    na v1.6.2, repetido).
  - **A CURA EM TRÊS CAMADAS**: (1) `git update-index --chmod=+x` — o modo
    real; (2) `craft-menu-dismiss` registrado no **file_permissions** do
    apply-overlay (a cinta antifalha projetada contra 203/EXEC — o diff
    bin×lista tinha exatamente 1 buraco, agora zero); (3) os DOIS gates
    viram à prova de lista manual: a peça `exec:` audita o **MODO DO
    INDEX** (o que CI e ISO veem de verdade; filesystem vira reserva só
    para caminho não-rastreado) e o loop do file_permissions virou
    **GLOB-DRIVEN** sobre `airootfs/usr/local/bin/*` — binário novo sem
    entrada reprova na suíte, não na mão do dono.
  - Suíte: **1623 peças · 0 falhas · GO** (baseline v2.9: 1601 — +22
    líquidos: o glob do file_permissions audita os 27 binários, não 5).
- **v2.8.0 — A FOTO DO DONO FEZ LEI** (fotos do rig 27/out + diretrizes:
  "com o click esquerdo do mouse esse menu está abrindo" · "esse menu de
  senha está meio ruim, muito longo pra colocar a senha dava pra ser bem
  menor" · "o sistema e explorador de arquivos tem 7zip implementado pra
  conseguir descompactar e compactar tudo" · "esse wallpaper dá pra arrumar
  melhor na internet… mais vivo em IPS, minimalista, sem destrair ou
  machucar a visão" · "quando abro o menu da topbar a dock meio que some e
  aparece como se estivesse atualizado"):
  - **O ESQUERDO DO DESKTOP É MUDO DE VERDADE** — o default do labwc
    (docs/rc.xml.all §Root) traz Left E Middle → ShowMenu root-menu e o
    `<default/>` importa tudo; definir só o Right NÃO remove o herdado
    (o labwc soma binds e substitui apenas o MESMO par button+event).
    A cura é a documentada em labwc-actions(5): `<action name="None" />`
    como única ação de um bind limpa o bind anterior. Agora o rc.xml
    declara os TRÊS botões do Root: esquerdo e médio = None, direito =
    menu-raiz. Contrato COMPORTAMENTAL novo: a suíte PARSEIA o XML e
    prova o verbo de cada botão.
  - **A JANELA DE SENHA ENCOLHEU** — o modo `--ask` do craft-menu herda o
    `lines=10` do launcher (a foto: caixa alta com 90% de espaço morto)
    e recebia UMA LINHA VAZIA como entrada (o `printf '%s\n' ""` imprime
    uma linha — a entrada fantasma selecionada da foto). Cura: `--minimal-lines
    --lines 1` no modo ask (com probe de suporte e degradação graciosa) e
    stdin VAZIO de verdade (`</dev/null`) quando a lista é vazia.
  - **A GAIOLA FICOU PERSISTENTE — o pisca-pisca da dock morreu** — a
    v2.7 mapeava e desmapeava uma superfície full-screen (layer TOP) a
    CADA menu: cada map/unmap re-arranja as layers no compositor e a dock
    (BOTTOM) levava configure/redesenho no caminho. A v2.8 ergue a gaiola
    UMA vez no boot (transparente e inerte — input region VAZIA, o clique
    atravessa) e armar/desarmar troca APENAS a input region (um commit de
    wl_surface — zero geometria de layer muda, a dock não é tocada).
    Contrato: NENHUM `cage.hide()` no código.
  - **7ZIP CHEGOU AO EXPLORADOR** — o CLI já estava na ISO; a mão no
    Thunar entra agora: `thunar-archive-plugin` (verbos "Criar
    pacote…"/"Extrair aqui" no menu de contexto) + `xarchiver` (a GUI
    GTK3 mais leve da categoria, 1,9 MB — o file-roller da purga v1.1
    não volta). Integração provada na API do Arch (xarchiver.tap +
    thunarx-3/*.so). `packages.remove` e os contratos v1.1/v1.2 que
    proibiam o par foram realinhados (eram artefatos da era pré-v1.5,
    quando nem o Thunar existia na ISO). mimeapps.list: 7z/zip/tar/gz/
    xz/zst/bz2/rar abrem no xarchiver.
  - **WALLPAPER NOVO, CURADO NA INTERNET** — ondas de seda roxo/violeta
    da Unsplash (licença livre; a MESMA fonte/estética da v1.7.1 que o
    dono escolheu), triada por VLM entre 3 candidatas (suavidade 10/10,
    topo uniformemente escuro p/ barra branca, harmonia Catppuccin
    Mocha). PNG lossless 2812×1582 (16:9 nativo, sem upscale), blur 0.4px
    no fonte mata o ringing do JPEG — a poeira da era v1.7.1 não volta.
    Medido: luma 30.1, 0.00% preto puro (não esmaga o IPS), delta mediano
    de gradiente 0.70 (contratos novos: suavidade mediana ≤4, pior patch
    ≤12, sha256 anti-tamper atualizado).
- **v2.7.0 — A LEI DOS DOIS BOTÕES: esquerdo na barra, direito no desktop,
  clique fora que só fecha, dock que foca em vez de duplicar — e a rede
  instantânea que se edita no próprio lugar** (o dono, rig: "o menu de
  redes não ficou tão responsivo e rápido apesar de finalmente funcionar…
  é melhor realmente deixar a parte de editor para editar as redes invés
  de criar um menu só pra isso, mas no mínimo seria interessante conseguir
  excluir rede diretamente da tela de conexões salvas ou até mesmo editar
  a senha… quando Clico com o botão direito ou esquerdo na tela abre o
  menu da distro ok, mas isso só deveria acontecer ao clicar com o botão
  direito, e o que você fez foi isso mesmo só que na topbar as a topbar
  era pra funcionar com click esquerdo e não direito e na home ao
  contrário… quando eu quiser fechar um menu clicando fora não vai abrir
  o menu da home sabe… já aproveita para trabalhar na eficiência máxima
  de todos esses botões menus para responderem instantâneos pois e de
  buscar redes por exemplo demora um pouco… já na dock quando Clico em um
  programa já aberto ele deve ir para a tarefa aberta invés de abrir outra
  pois vi que isso acontece com alguns programas, se o usuário quiser
  abrir outra rapidamente ele pode fazer clicando no ícone com o botão
  direito"):
  - **A LEI DOS DOIS BOTÕES** — a divisão é geográfica: TOPBAR (interface)
    clica com o ESQUERDO — Rede, Encerrar e Sessão abrem no clique
    esquerdo, o 2º clique no MESMO botão fecha (toggle por pid) e o
    direito é mudo; DESKTOP clica com o DIREITO — o menu-raiz é do clique
    direito e o esquerdo é MUDO por lei (rc.xml). Tooltips ensinam o novo
    verbo ("— clique: …").
  - **A GAIOLA (craft-dock-gui v2.7 + craft-menu v4.1)** — "fechar um menu
    clicando fora" nunca mais abre o menu da home: o craft-menu pede a
    gaiola à DOCK por SIGRTMIN (pid em `elite-dock.<uid>`; ack em ≤300ms)
    e a dock mapeia uma superfície INVISÍVEL (layer TOP, teclado NONE,
    transparente) cuja região de entrada é a tela MENOS a faixa da barra —
    todo clique fora do menu mata o fuzzel pelo pid do state e o desktop
    NEM VÊ o clique. Sem dock/sem ack: menu abre igual (degradação
    graciosa). `trap EXIT` limpa state + ack em TODO fechamento.
  - **A DOCK COM DOIS VERBOS** — ESQUERDO num pin: programa rodando →
    FOCAR a janela (`wlrctl window focus app_id:…` — wlr-foreign-toplevel);
    não rodando → abrir DIRETO (zero subprocesso no caminho comum). DIREITO:
    abrir OUTRA instância, sempre. A adivinhação do app_id: hint explícito
    (2ª coluna do dock-pins) → StartupWMClass → binário → stem; o pin de
    fábrica do Thunar nasce com o hint `org.xfce.Thunar` (app_id de app GTK
    não se adivinha do binário); o craft-pin add/rm viraram conscientes da
    coluna. **O WLRCTL é FONTE VENDADA**: a build #110 morreu com 'target
    not found: wlrctl' — o pacote NUNCA esteve em repo oficial nenhum (a
    suposição errada foi pega pelo gate, como manda a casa) e o upstream
    (sourcehut) estava em 502 no dia da cura — a fonte inteira vive agora
    em `vendor/wlrctl-0.2.2.tar.gz` (snapshot do mirror público @ 5872fa6a,
    código revisado: foco = alias de activate, app_id EXATO por strcmp,
    exit 1 sem match) com sha256 pinado no PKGBUILD do build — zero rede,
    zero fé, o gate do verify-install cobra o pacote.
  - **CRAFT-CONNECT v6 — INSTANTÂNEA E QUE SE EDITA**: a lista de redes
    abre do CACHE do NM (`--rescan no` — a varredura bloqueante da era v5
    travava 2–8s; era a lentidão flagrada); varredura nova roda EM FUNDO
    (fogo-e-esquece) e o "Atualizar…" explícito espera a PROVA da varredura
    nova pelo relógio do dispositivo (`LAST_SCAN` — comparar listas falha
    quando o fundo já varreu); status e rádio consultados em PARALELO.
    CONEXÕES SALVAS se gerem no próprio lugar, SEM menu separado de
    gestão: o pick abre os verbos da conexão — Conectar/Desconectar ·
    **Alterar senha…** (`nmcli connection modify … psk` + up para provar
    a senha nova AGORA) · **Esquecer…** (delete COM confirmação). O editor
    gráfico fica para a CRIAÇÃO manual (definição do próprio dono).
  - Suíte: contratos v2.6 quebrados atualizados + ~35 contratos NOVOS
    v2.7.0 (lei dos dois botões, gaiola, dois verbos da dock, hint de
    app_id, cache/paralelo/LAST_SCAN, verbos de senha/esquecer, fonte
    vendada do wlrctl com sha pinado) — 1.586 peças · 0 falhas · GO.
    Smoke funcional ponta-a-ponta com nmcli/craft- menu stubs: 16 ok ·
    0 falhas (cache, senha, esquecer+confirmação, espera pelo relógio,
    handshake sem dock, trap do state). E a cicatriz honesta: a build
    #110 FALHOU no gate ('target not found: wlrctl') e a cura foi a
    fonte vendada — o gate fazendo o trabalho dele.

- **v2.6.0 — A LEI DOS MENUS DA BARRA: clique direito, menu sob o botão,
  lista pura, toggle de verdade — e a rede que CONECTA** (o dono, prints
  do rig 26/out: "no menu de rede eu não consigo desligar/ligar minhas
  conexões seja cabo, wi-fi e etc nem me conectar a redes… esses menus
  centralizados não seria melhor ficar onde ela for aberta? tirar esse
  risco | que fica na frente… com o botão esquerdo do mouse remove o menu
  que aparece com o click e deixa só no click direito mesmo… clico nos
  botões da topbar novamente eles não fecham ou um não anula o outro…
  o encerrar continua pegando serviços do sistema que inclusive não
  encerram… no suspender meu pc até tenta mas rapidamente liga e fica
  como se eu só tivesse clicado em travar tela… solucione tudo de uma
  vez por todas"):
  - **CRAFT-MENU v4 — O MOTOR ANCORA E TOGGLA**: `--hide-prompt` mata a
    linha de digitação inteira (sem 'Sessão:', 'Encerrar:', sem o "|") e
    `--minimal-lines` encolhe a janela ao tamanho da lista — menu = LISTA
    PURA; `--anchor top-right` + `--x-margin` POR SLOT (`--at=power/
    bgapps/network/drawer`) faz o menu nascer SOB O BOTÃO (a barra de
    36px empurra pelo exclusive zone; submenus herdam o lugar do pai); e
    o toggle/cross-dismiss virou DETERMINISMO — pid do fuzzel gravado em
    `$XDG_RUNTIME_DIR/elite-menus.<uid>`: 2ª chamada do MESMO título
    fecha (exit 2), título diferente anula e abre (143) — a física de
    foco que o rig DESMENTIU saiu do caminho. Degradão gracioso via
    probe `fuzzel --help`; e `id -u` no lugar de `$UID` (dash não tem
    UID — morria rc=2 que o chamador lia como "toggle benigno": menu que
    nunca abre e morre sorrateiro; flagrado no smoke test).
  - **SÓ CLIQUE DIREITO** — network, custom/bgapps e custom/power ficam
    MUDOS no clique esquerdo ("remove o menu que aparece com o click e
    deixa só no click direito mesmo"); o ARCH do lançador segue no
    esquerdo (modelo macOS); tooltips ensinam o direito.
  - **CRAFT-CONNECT v5 — O MENU QUE CONTROLA A REDE**: ligar/desligar
    CABO por dispositivo, ligar/desligar WI-FI, CONECTAR em redes (lista
    ao vivo com sinal e 🔒; salva sobe pelo nome com a senha do cofre do
    NM; aberta conecta direta; nova protegida pede a senha no menu),
    reconectar/desligar CONEXÕES SALVAS, o Bluetooth que o dono aprovou
    e o editor para a criação manual — tudo `nmcli`, o cli do próprio
    NetworkManager (o bug do picker v3 morreu de vez: linha→SSID via
    MAPA escrito pelo mesmo awk que desenha a lista). Cada ação reabre o
    menu com o estado novo.
  - **CRAFT-BGAPPS v4 — SÓ PROGRAMA DO DONO**: o comm é normalizado
    antes da casca (o sd-pam se apresenta como "(sd-pam)" — com
    parênteses — e o padrão `sd-pam*` deixava o serviço vazar; foto do
    rig), a casca ganhou `dconf*`/`gvfs*`/`Xwayland*`, e CANDIDATO SEM
    DISPLAY NUNCA É PROGRAMA (assinatura de serviço no
    `/proc/PID/environ`). Encerrar DE VERDADE: SIGTERM, 2s, SIGKILL em
    quem aguentou.
  - **SESSÃO MINIMALISTA + SUSPENDER DE VERDADE**: 'Travar tela' saiu do
    menu (o dono: "é necessária essa opção?" — o lock é PARTE do
    suspender e segue no W-l); o Suspender trava PRIMEIRO (acorda no
    wallpaper borrado) e suspende com `systemctl suspend -i` — os
    inibidores de sono de apps (navegador/players) eram a morte calada
    do "tenta e volta".
- **v2.5.0 — A AUDITORIA TRIPLA: lock só com wallpaper + o fim da dock
  surda** (o dono: "só o wallpaper com Blur e não mostrar as janelas… faz
  3 auditorias e onde ficar confuso refaz… até ter certeza que está
  limpo, otimizado, eficiente e principalmente funcional e sem leak"):
  - **O LOCK NÃO REVELA MAIS O QUE ESTAVA ABERTO** — o fundo do hyprlock
    era `path = screenshot` (foto da TELA, janelas incluídas, borrada).
    Agora: O WALLPAPER do desktop com blur (png→jpg, a MESMA cadeia do
    swaybg; sem nenhum: preto AMOLED) — o craft-lock resolve o arquivo
    num conf efêmero de nome fixo (zero acumulação), e o idle/logout
    passam a travar POR ELE (o hyprlock direto ignorava a cadeia). Dim
    recalibrado 0.35→0.70 (o wallpaper dark premium em .35 era sopa
    preta). 3 cenários provados em teste + HOME hostil (com `&|`) provado.
  - **O ACHADO ALTO: A DOCK FICAVA SURDA** — os handlers SIGUSR1/SIGUSR2
    do craft-dock-gui retornavam `False` = G_SOURCE_REMOVE: a source do
    sinal morria na 1ª dispatch e `craft-pin add/rm` (reload) + o W-S-d
    ficavam MORTOS pelo resto da sessão — silencioso, porque a dock
    seguia viva e o supervisor nunca reiniciava. Cura: `SOURCE_CONTINUE`.
    `read_pins` também só capturava FileNotFoundError (mesma morte via
    caminho de erro) — agora `OSError, UnicodeDecodeError`.
  - **LEAKS/RECURSOS curados** (3 agentes forenses varreram o repo
    inteiro; 12 achados + 4 resíduos da re-auditoria, todos curados):
    bars.log sem teto DURANTE o loop (crash-loop ≈1,7MB/h — cap agora por
    ciclo); 1 pgrep POR PIN a cada 3s na dock (N→1 com alternância +
    re.escape); `pacman -Sy` completo a TODO login no craft-fix-keys
    (guard 24h com stamp clampado contra RTC morto); errf órfão nos exec
    do craft-logout (o trap EXIT não roda através de exec); sed do lock
    à prova de HOME com `&|`; marca "← atual" do idle que NUNCA casava
    (código morto desde sempre); mv condicional do craft-pin que pulava
    a remoção do último pin.
  - **SUJEIRA curada** — SCRIPTS.md ensinava o craft-pin da era morta
    (config.dock/modules-left) e documentava o fg-booster EXTINTO como
    instalado (agora: história documentada, não fantasma); craft-bat
    ganhou seção (era invisível); o symlink firstboot.wants agora é
    relativo (dangling no repo); comentário do build.sh sobre o profile
    do Brave corrigido; **craft-rollback ganhou porta de entrada** (menu
    completo de snapshots sem NENHUM chamador — órfão de UX: entrou no
    menu Sessão).
  - **O RITUAL PROVOU 2 VEZES**: o teste dos 3 cenários do lock flagrou o
    sed `^path` cego à indentação (no-op silencioso) ANTES do commit; a
    re-auditoria (rodada 3) confirmou as 10 correções e achou 4 resíduos
    (todos curados na hora). Suíte: 1492·0·GO.

- **v2.4.0 — O MOTOR QUE JÁ ABRIA + UM PROCESSO POR PROGRAMA** (o rig
  falou de novo: "quando clico nos botões nem abre menu nenhum… aquele
  de segundo plano abre um preview e não o menu… abri o Brave e abriu 11
  serviços… as vezes some também… se não conseguir compactar, pode
  remover o menu… estuda as extensões do gnome"):
  - **A HONESTIDADE QUE FALTAVA: o motor GTK do menu NUNCA abriu no rig**
    — a nativa (v2.3.8) e a gaiola (v2.3.11) morreram da mesma classe de
    falha na MÁQUINA REAL: duas reescritas, dois funerais. A v3 troca o
    MOTOR pelo único com prova de vida no rig: o FUZZEL — o launcher e o
    menu de Sessão sempre abriram, filtraram e fecharam nele (a cura
    v2.3.6 do clique-fora foi provada NA MÁQUINA do dono). craft-menu v3
    = POSIX sh puro, zero GTK, zero layer-shell, zero corrida de foco:
    a classe "morre antes do 1º frame" está EXTINTA por construção — não
    existe mais toolkit para falhar.
  - **A LEI DOS MENUS VIROU FÍSICA** — só existe um teclado: abrir outro
    menu rouba o foco e o anterior FECHA SOZINHO (exit-on-focus-loss=yes,
    agora CONTRATO escrito no fuzzel.ini); o 2º clique no botão fecha —
    o que o burn test v1.4 do Sessão já tinha provado. Gramática de
    saída 0/1/143 intocada: os 7 chamadores não mudaram uma linha. O
    título vive no prompt (contexto + filtro por digitação).
  - **BGAPPS v3: UM PROCESSO POR PROGRAMA** — "abri o Brave e abriu 11
    serviços" morre: entra no menu o PRINCIPAL de cada árvore (o
    candidato cujo PAI não é outro candidato) — renderers/gpu/utility do
    Chromium e derivados, zygotes, crashpad e o app dentro do sandbox do
    flatpak são a sombra do programa, NUNCA entrada. Cintura de
    segurança: cmdline com " --type=" nunca é principal — nem órfã
    adotada pelo init. Prova local: 5 processos numa árvore fake
    (app + 2 renderers + 1 filho limpo + 1 órfão) → 1 entrada.
  - **O PREVIEW MORREU** — o tooltip vira DESCRIÇÃO curta, a gramática
    dos outros módulos ("não precisa de preview apenas uma descrição
    assim como outro e ao clicar que abre o menu"): "N programa(s) em 2º
    plano — clique: escolher o que encerrar".
  - **O BOTÃO QUE SOME À TOA** — status à prova de bala: QUALQUER falha
    interna ainda emite JSON válido (o módulo só some quando NÃO há
    programa de verdade — que é a regra, não o bug).
  - menu.css aposentado junto (o rice do menu que nunca abriu).

- **v2.3.12 — a auditoria de garantia: o manual conta a história inteira e
  o mpris deixa de fingir** (auditoria topbar + manual + UI/UX, out/2026):
  - **O MANUAL ESTAVA 5 VERSÕES ATRASADO** — este CHANGES parava na
    v2.3.6: a v2.3.7 (os 6 crimes do live), a v2.3.8 (a era do menu
    nativo), a v2.3.9 (a Lei da Pílula), a v2.3.10 (notificações +
    bgapps + print fora + power mauve) e a v2.3.11 (a Gaiola) não
    existiam para quem lê os docs — as 5 entradas abaixo entraram agora,
    escritas dos commits. O VERIFICATION citava ~1.235 asserções (a
    suíte real passou de 1.477) e o SCRIPTS não documentava craft-menu,
    craft-bgapps nem craft-shot — exatamente os 3 scripts que mais
    mudaram nas últimas 3 versões.
  - **O MPRIS FINGIA** — o comentário do config prometia "Clique: esq =
    play/pause, meio = próxima, dir = anterior" e NENHUM on-click
    existia: clicar na música não fazia NADA (a v2.3.9 até excluiu o
    módulo do hover por ele não ser clicável — a pílula era honesta, o
    comentário não). Agora os cliques são reais (playerctl — já era dep
    dos keybinds de mídia do rc.xml) e o hover voltou por merecimento: a
    lei pinta quem de fato clica.
  - **BRANCO, como o dono pediu** — "o resto pode ser branco mesmo": o
    mpris era MAUVE no lado direito; a assinatura roxa fica com o ARCH
    (esquerda) e o power (direita) — o resto é texto.

- **v2.3.11 — craft-menu v2.0 A GAIOLA — o menu modal à prova de foco**
  (o rig: "os menus sequer abriam — reescreve do zero de forma
  completamente mais inteligente"):
  - ADMISSÃO: a v1 morria ANTES do 1º frame na máquina real — janela
    solta + teclado ON_DEMAND + focus-out→quit = corrida de foco no
    mapa (o labwc entrega e revoga o foco na mesma carrada) — o dono
    clicava e nada aparecia (as fotos da v2.3.10 eram o TOOLTIP, não o
    menu aberto).
  - REESCRITA DO ZERO com a fórmula dos overlays que funcionam em
    produção (wlogout, gtklock, o próprio fuzzel): a GAIOLA — a
    superfície é a TELA INTEIRA (4 âncoras, layer OVERLAY, véu 35%), a
    pílula do menu morta no centro dos 2 eixos, teclado EXCLUSIVE
    (ESC/↑/↓/Enter garantidos) e 5 caminhos de fechamento SEM depender
    de foco: clique fora por GEOMETRIA (alocação da pílula), ESC,
    escolha, toggle (2ª chamada do mesmo título) e cross-dismiss (abrir
    outro menu). ZERO focus-out-event: a classe do "menu que morre ao
    mapear" está extinta POR CONSTRUÇÃO — não existe código para
    falhar.
  - Interface argv/stdin intocada (a era dmenu continua); +7 contratos.
    A tag v2.3.10 foi movida para este commit e a build re-disparada
    (a ISO que nascia carregava o menu quebrado — cancelada antes de
    publicar).

- **v2.3.10 — fim das notificações eternas + bgapps só com PROGRAMA**
  (2 fotos do live 25/10: "essas notificações não somem… essa função dos
  processos é ruim… não gostei do botão de print melhor remover… o botão
  de desligar deixar roxo como o ícone do arch… o resto pode ser branco
  mesmo"):
  - **NOTIFICAÇÕES QUE NUNCA SUMIAM** — exit 1 COM stderr virava
    "FALHOU" nos 7 chamadores de menu; o GTK cospe Gtk-CRITICAL benigno
    no destroy (main_quit duplo: ESC → focus-out → 2º quit) e o toast
    nascia CRÍTICO — e o timeout-critical do swaync era 0 = ETERNO.
    Cura tripla: craft-menu com guard quit_once (stderr nasce limpo);
    os 7 chamadores tratam exit 1 SEM stderr como fechado pelo usuário
    (benigno SEMPRE — fechar NUNCA é falha; crash real com stderr
    continua gritando); swaync com timeouts 8/4/12s (nada é eterno).
  - **PROCESSOS SÓ DE VERDADE** — a lista exata da casca deixava vazar
    os comm truncados a 15 chars (at-spi2-registr, xdg-document-po,
    gvfsd-metadata) e o próprio craft-bgapps (7× na foto do dono).
    Cura: casca POR PREFIXO (at-spi*, xdg-*, gvfsd*, bwrap*, swaync/
    swayidle/udiskie/cliphist/wl-*, craft-*/elite-*, shells) + varredura
    do /proc REAL do UID: TODO programa de verdade aparece — nativo,
    flatpak, AppImage, interpretado — e o encanamento da sessão nunca.
  - **PRINT FORA DA BARRA** (3ª e definitiva) — o craft-shot segue vivo
    nos atalhos W-P (região) e W-S-P (tela inteira), que cobrem os dois
    verbos sem assento fixo na barra.
  - **POWER MAUVE, DIREITA BRANCA** — o ARCH à esquerda e o power à
    direita fecham a barra com a MESMA assinatura roxa; o pêssego do
    bgapps morreu (grito decorativo — a presença do botão já é o
    sinal) e o resto do lado direito é texto.

- **v2.3.9 — A LEI DA PÍLULA — hover centralizado e padronizado na
  distro inteira** (o dono: "quando coloca sobre alguns ícones… não
  parecem bem centralizados naquele contraste que o mouse cria… fique
  atento aos espaços, desenhos, tamanho e à consistência visual como um
  todo pra ficar tudo padronizado, bem desenhado e alinhado"):
  - A LEI: o hover é a MESMA pílula em toda a distro — o mesmo respiro
    nos 4 lados do alvo; alvo 44px = raio 12px (dock e menus GTK);
    hover SÓ onde clica (affordance honesta); transition na regra BASE
    (ida E volta animam); hover = surface0, pressed = surface2 (os
    degraus certos da escada Mocha).
  - 6 defeitos curados com evidência: dock 52×44 (o glifo nascia fora
    do centro da própria pílula), drawer assimétrico (0 12px 0 14px),
    shot sem regra base, 3 paddings misturados na barra (10/12/14),
    hover em módulo que não clica, título do craft-menu colado à
    esquerda (justify não centra linha única — halign CENTER sim), e o
    hover do menu labwc no degrau errado + swaync com raio 10px órfão.

- **v2.3.8 — A ERA DO MENU NATIVO — nasce o craft-menu** (o dono
  corrigiu a leitura: "o que eu queria centralizar é o nome do menu e
  remover a barra que fica, tipo Rede |"):
  - O menu deixa de ser texto no fuzzel e vira janela GTK própria:
    título centrado, itens com pílula, e é NELE que passa a morar a LEI
    do toggle (2ª chamada fecha) e do cross-dismiss (abrir outro fecha
    o primeiro).
  - Interface dmenu POR STDIN: listas DINÂMICAS passam por pipe
    (processos vivos, snapshots) — sem eval, sem word-splitting, à
    prova de injeção: linha = um item. Chamadores migrados: bgapps,
    idle, rollback-Restaurar.
  - Bit de execução gravado no índice git (o CI flagrou: o filesystem
    local mascara 777) e CPOW órfão removido da suíte (o gate cobre os
    próprios tests).

- **v2.3.7 — o live do dono falou em 3 áudios, 3 logs e 4 fotos — e o
  princípio é UM: "é tudo o que o usuário não espera"**:
  - OS 6 CRIMES curados: falso alarme crítico no ESC (fuzzel.ini com
    comentários ';' — o parser só honra '#'); botão de 2º plano morto
    em silêncio (newline cru no JSON do tooltip — o waybar recusava o
    módulo inteiro); alvos de morte que não são apps (at-spi/bwrap na
    lista de SIGTERM); picker de Wi-Fi morto (o verbo agora abre o
    gerenciador do SISTEMA — nm-connection-editor/nmtui; picker,
    prompt e parse próprios extintos); mutar o som mutava o mic junto
    (:not(.mic) isola o grito); WiFi/BT/power escondidos num
    buttons-grid dentro do painel de notificações (painel =
    notificações; rede no módulo de rede, energia no Sessão).
  - MEMÓRIA PARA O DUMP ("craft-dump --upload quero puxar só com esse"):
    journal PERSISTENTE (Storage=persistent — a história sobrevive ao
    reboot) e o dump varre TODOS os boots (o "acordou sozinho" de dias
    atrás agora aparece).
  - O botão de print VOLTOU à barra a pedido do dono (depois sai de vez
    na v2.3.10 — a história é essa).

- **v2.3.6 — o rig falou de novo: o conector é TEXTO, os menus não mentem
  mais (nem no ESC), e o roxo saiu da dock** (prints/relatos instalando a
  v2.3.5, out/2026):
  - **FIM DO FALSO "ERRO 1" NOS MENUS** — ESC no fuzzel devolve exit 1 com
    stderr vazio e o script gritava "Menu falhou" crítico em fechamento
    NORMAL (relato do dono no menu de Rede). Os 6 menus tratam
    1-sem-stderr como fechado pelo usuário (benigno, log sem alarme);
    crash real (stderr com texto) segue gritando. Bônus: o `rm -f` do
    tmpfile nos caminhos benignos do pin-pick/logout.
  - **O CONECTOR WI-FI É TEXTO — FIM DO "ÍCONE FEIO DE PC"** — nm-applet e
    tray morreram: o ícone SNI de ethernet é bitmap de tema de ícones,
    fora da família Nerd Font da barra ("ícones inconsistentes e
    espaçados"). 'Wi-Fi: conectar à rede…' no craft-connect lista as redes
    do entorno (nmcli, mais forte primeiro), pede senha em campo oculto
    (`fuzzel --password`) e conecta — o fluxo do applet, sem applet, zero
    pacote novo. O EDITOR saiu do menu (edição avançada segue no W-n); o
    prompt 'Senha' entrou na lei do cross-dismiss.
  - **INDICADOR DA DOCK NEUTRO** — o underline lavanda do Mocha leu como
    "efeito roxo estranho" no rig: destaque por luz (o text da barra), não
    por cor (dock.css + fallback embutido do craft-dock-gui).
  - **Comentário do rc.xml honestificado** — ainda descrevia o
    hotspot/tira de 4px mortos na v2.3.4; agora documenta o W-S-d que
    funciona até em tela cheia.
  - **O DUMP DO RIG (740 linhas) flagrou 4 bugs reais de release — curados:**
    - **FIRSTBOOT NUNCA COMPLETAVA** — `sudo: a password is required` para
      `pacman-key` no INSTALADO (design herdado do live, onde sudo é
      NOPASSWD) + `-Sy` ANTES das chaves (db assinado por chave
      desconhecida falha inteiro) + `--recv-keys` sem timeout (unit
      'activating' por 17min). Agora: `pacman-key --init/populate` → chave
      CachyOS (recv com timeout 90) → `-Sy` → `ensure_cachyos` (keyring
      FRESCO direto do mirror — o pacote datado 2024 morre).
    - **ROLLBACK QUEBRADO** — `grub-btrfsd: failed`, "No directory found
      at /.snapshots": o timeshift JAMAIS foi configurado (sem config, sem
      snapshot — a promessa era pela metade) e ninguém criava o subvolume
      que a unidade vigia. Um rei só: **timeshift sai**, `snapper` entra
      (o par canônico do grub-btrfs) — o firstboot cria config+subvolume
      e o **craft-rollback v2** agora CRIA e RESTAURA snapshots de
      verdade (menu fuzzel, `snapper rollback`, pkexec por ação, reboot
      finaliza).
    - **RUÍDO DO UDEV** — a regra NVMe casava PARTIÇÃO (`nvme0n1p1` sem
      queue/scheduler): 'Could not chase sysfs attribute' ×4 a cada boot.
      O `n` obrigatório (nvme[0-9]n[0-9]*) casa só o dispositivo de bloco.
    - **NUL NO UPLOAD DO DUMP** — "byte nulo ignorado" na linha 144
      (journal cospem NUL): `tr -d '\0'` na fonte — o dump nasce limpo.
  - **MENUS FECHAM AO CLICAR FORA** — fuzzel `keyboard-focus=on-demand`: o
    grab exclusive engolia o clique fora e o menu ficava preso; agora o
    clique fora devolve o foco e o menu fecha (exit-on-focus-loss, default
    do próprio fuzzel). Vale para TODOS os 6 menus + o picker.
  - **MIC COM ASSENTO NA BARRA** — paridade pedida ("o de Mic é tão
    importante quanto o de áudio"): `pulseaudio#mic` nativo do waybar —
    clique muta o microfone (`pactl set-source-mute`), direito abre o
    pwvucontrol igual ao do som, muto = vermelho. Tooltip do som agora
    ENSINA o clique-direito (gerenciar era descoberta escondida).
  - **IDLE NO MENU SESSÃO** — "tem como controlar o tempo de idle
    facilmente?": o craft-idle JÁ fazia, mas morava só no menu do desktop;
    'Tempo de idle…' agora carrega no Sessão (energia + idle na mesma
    porta).

- **v2.3.5 — o rig falou: curas cirúrgicas dos usos básicos + o dump do
  dono** (prints/relatos instalando a v2.3.2, out/2026):
  - **FALSA FALHA DOS MENUS MORRE** — o cross-dismiss/toggle mata o fuzzel
    com SIGTERM (exit 143) e o script original gritava "Menu de Sessão
    falhou" em notificação crítica EM TODO fechamento por fora (o print do
    dono: "fuzzel exit=143"). Os 6 menus agora tratam 143 como fechamento
    benigno (log sem alarme) — crash real segue gritando com stderr+log.
  - **FIM DA PALESTRA DO SUDO (E20)** — "Presumimos que você recebeu as
    instruções de sempre…" saiu da sessão (`Defaults !lecture` no
    sudoers.d, validado com `visudo -cf` — sudoers ruim nunca entra).
  - **lstopo/"Hardware locality" FORA do Launchpad** — é a GUI do hwloc
    (dependência de terceiros), não app do dono: override NoDisplay,
    o padrão xgps.
  - **FLATPAK COM ÍCONE** — o XDG_DATA_DIRS da sessão (labwc environment,
    valor literal sem expansão) ganha as exportações de flatpak de sistema
    — o Sober sem ícone era isso. Vale no próximo login.
  - **O CONECTOR WI-FI DE VOLTA** — nm-applet no autostart: função vence
    estética (o nm-connection-editor EDITA, não CONECTA — "como conector
    numa rede wi-fi assim?"). craft-connect com rótulo honesto ("editar
    conexões"); os toggles WiFi/BT do painel de notificações já eram reais
    (nmcli/bluetoothctl) — agora contratados.
  - **AUTO-SUSPEND OPT-IN** — SUSPEND_MIN no idle.conf (0 = off de
    fábrica: a ISO não muda comportamento às escondidas); o craft-idle
    suspende de verdade quando ligado, com lock ANTES de dormir. O
    despertar imediato do rig é caçado pelo craft-dump (journal do
    suspend + /proc/acpi/wakeup — dispositivo vs BIOS).
  - **CRAFT-DUMP (o "btop completão")** — hardware, kernel/tuning,
    serviços Elite, caça ao despertar, journal de erros do boot, sessão
    (processos/barras/dock), os 3 logs da Elite + firstboot + Calamares,
    pacotes (explícitos/órfãos/foreign/flatpak/repos) e caches — num
    único arquivo, com `--upload` que devolve URL curta (termbin via
    /dev/tcp do bash, sem nc).

- **v2.3.4 — a dock que não some + o fim do instalador no instalado + o
  botão dos 2º planos** (relato do dono instalando a v2.3.3, out/2026):
  - **DOCK SEMPRE VISÍVEL** — o autohide por hotspot morreu NA PRÁTICA:
    "a dock ficou bem legal, mas ela sumiu e não apareceu mais". A cura é
    a semântica do protocolo, sem polling nem heurística: layer BOTTOM
    (tela cheia e a gaveta cobrem a dock sozinhas — e ela volta quando
    acabam) + zona exclusiva automática (maximizadas/tileadas respeitam a
    faixa — o comportamento dash-to-dock/plank/painel do KDE). Hotspot,
    teaser de 4s e hide-on-leave EXTINTOS do GUI e do CSS; a superfície
    agora TEM o tamanho da pílula (ancorada só na base — nada de faixa
    full-width comendo clique) e o float de 6px mora dentro dela (a zona
    exclusiva cobre o conjunto). W-S-d continua: esconder é ESCOLHA do
    usuário, nunca decisão automática.
  - **INSTALADOR SAI DO SISTEMA INSTALADO** — o unpackfs copia o root do
    live inteiro: o Calamares, o atalho "Instalar o Archcraft" do
    Launchpad e os scripts de instalação chegavam ao disco e ficavam para
    sempre ("O sistema instalou mas ficou o botão instalar archcraft
    ainda no menu de aplicativos, remova completamente"). Passo 2d do
    elite-firstboot (exclusivo do INSTALADO — ConditionPathExists
    !/run/archiso, o live não é tocado): `pacman -Rns calamares` (guard
    -Qq, best-effort) + remoção do calamares.desktop, calamares-elite-log,
    elite-install-stage e /etc/calamares. Idempotente e seco no --dry-run.
  - **CRAFT-BGAPPS (o botão dos 2º planos)** — "um botão tray na topbar
    para encerrar programas que estão executando em segundo plano e seja
    do usuário caso queira, tipo para interromper o easyeffects, algum
    launcher ou algo assim": módulo `custom/bgapps` na waybar que SÓ
    aparece quando há processo do usuário fora da casca da sessão; clique
    abre fuzzel dmenu com "nome (pid)"; escolha = SIGTERM + notificação.
    Varredura /proc real do UID (ps -u) — sem lista inventada de apps; a
    casca (compositor, barras, dock, wallpaper, áudio, dbus, systemd,
    portals, polkit, keyring, foot-server) é protegida de listagem/morte.
    Toggle na 2ª chamada, cross-dismiss com Sessão/Rede (mesma lei v1.4/
    v1.8.2 dos menus), stderr capturado + menus.log + notify (lei v2.3.1).

- **v2.0 — "a dock de verdade + a barra na convenção dos rices"**
  (áudios do dono, out/2026 — fim das gambiarras, com evidência):
  - **(A) DOCK NATIVA (craft-dock-gui)** — a era waybar-dock acabou com
    EVIDÊNCIA: waybar 0.15 crasha com 3+ módulos image (Waybar#5051 —
    pins de ícone real impossíveis), os glifos Nerd Font entregaram
    "botões mal recortados… nada é o ícone real", e o nwg-dock morre no
    labwc (log.Fatal sem sway IPC — lido no fonte). A dock agora é um
    programa GTK3 PRÓPRIO no protocolo wlr-layer-shell (o mesmo
    mecanismo do nwg-dock, SEM a dependência do sway IPC):
    **ícones REAIS do tema** via Gio.DesktopAppInfo (Papirus-Dark),
    **autohide POR HOTSPOT** nativo (tira de 4px que revela ao passar o
    mouse — a cura definitiva do "auto-ocultar"), pílula CENTRADA que
    abraça o conteúdo (o "horizontalmente menor" do áudio — não a altura),
    indicador de aberto in-process (pgrep por binário, 3s), SIGUSR1
    toggle (W-S-d) e SIGUSR2 reload. Runtime: python + python-gobject +
    gtk-layer-shell. Supervisão craft-bars ≤5s mantida.
  - **(B) PINS = .desktop REAL** — dock-pins (1 ID por linha;
    fábrica: foot/thunar/brave). craft-pin v2: resolve fuzzy por
    nome/id/exec (precedência XDG), .bak.last de um nível com restore
    que consome, reload por sinal. **craft-pin-status EXTINTO** (nada
    executa JSON por pin — a classe narrow v1.8 virou arquitetura).
  - **(C) BARRA SUPERIOR NA CONVENÇÃO DOS RICES** (áudio: "repara como
    que são feitos os rices"): ESQUERDA = ARCH (lançador) + app focado;
    CENTRO = relógio; DIREITA = shot, volume, rede, tray, sessão — o
    cluster esquerdo que misturava status com lançador está desfeito;
    o café (idle_inhibitor) saiu ("botão estranho"); nm-applet/
    blueman-applet saíram do autostart (ícones SNI antigos/quebrados —
    um ponto só de conectividade: craft-connect/W-n/W-S-b).
  - **(D) ÍCONES: SISTEMA NATURAL** — os overrides Icon= custom e os
    PNGs desenhados à mão saíram ("deixe o ícone ser tratado como o
    sistema já é"); Papirus-Dark permanece como tema (completo/moderno).
  - **(E) WALLPAPER = ARTE OFICIAL DA FAMÍLIA** — o minimal-27.png do
    pacote archcraft-backgrounds-minimal 1.0-6 (GPL3): PNG lossless
    4053×2280, fundo flat escuro (zero poeira por construção), violeta
    casando com o Mauve. Nada de IA, nada desenhado — "trazer de outras
    distros/temas", na letra.
  - **(F) CALAMARES LOGS EM TEMPO REAL NA CI** — o verify-install
    transmite os logs do processo de instalação ao vivo (a meta-instrução
    do áudio: "pra VOCÊ pegar nos testes logs do Calamares em tempo
    real"); o M1.2 (v1.9) cobre o rig do dono (tail -F ao vivo +
    /var/log/calamares.log no instalador e no alvo).

- **v1.9 — "a spec estrutural: boot selado por hash + geometria da UI +
  autohide de fábrica + Super + wallpaper sem poeira"** (spec v1.9 do
  dono, 5 módulos obrigatórios, out/2026):
  - **(M1.1) BOOT SELADO — o "premature end of file /@/boot/vmlinuz-linux"
    morre por CASTELO**: além da recópia byte-a-byte v1.8.2, a fase final
    do `elite-install-stage` agora faz (a) **flush total** (`sync` +
    `sync -f /boot`) antes e depois de tudo; (b) **verificação por
    sha256 fonte==alvo** de CADA vmlinuz no chroot final (re-checagem
    tardia — pega corrupção que só aparece depois da cópia; hash
    registrado no log como trilha de auditoria); (c) **mkinitcpio -P**
    (TODOS os presets, não só o bore) com GATE DURO — saída ≠0 ou
    initramfs <1 MiB reprova a instalação (o `|| true` que engolia
    initramfs quebrado está morto); (d) **grub-mkconfig re-gerado no
    próprio stage** e validado (menuentry + vmlinuz presentes).
  - **(M1.2) CALAMARES TRANSPARENTE**: o `.desktop` da Elite lança o
    `calamares-elite-log` — um **foot com `tail -F` do session.log abre
    ANTES do instalador** (log ao vivo, fim do botão de debug escondido)
    e no fim o log completo vai para **/var/log/calamares.log** do
    instalador E é copiado para o **/var/log do sistema instalado**
    (auditoria pós-boot). O launch.sh upstream segue intocado.
  - **(M2) TOP BAR**: **linha fantasma morta** — a "linha horizontal solta"
    sob a barra ERA o `border-bottom: 1px` (removido); **padding vertical
    simétrico** (2px/2px + altura 34→36) centraliza os ícones no eixo Y
    (nada esmagado contra o teto); **tray com 14px de respiro** à direita
    (estava colado na borda); **ARCH permanece lançador EXCLUSIVO** do
    canto superior esquerdo.
  - **(M3) DOCK**: **(3.1) hover CENTRALIZADO** — o desalinho tinha 2
    causas, ambas mortas: o zoom por `font-size` (mudava a caixa no hover)
    e o `border-bottom: 3px` do indicador `.active` (empurrava o ícone p/
    cima). Agora: bounding box único (`min-height/min-width 48px`),
    padding simétrico, `box-shadow inset` no indicador (zero shift);
    **(3.2) escala FIXA 36px** (taskbar) e glifos 30px fixos, sem estado
    de zoom; **(3.3) ícones reais** p/ Instalador/LACT/btop/mpv: PNGs flat
    em `/usr/share/pixmaps/elite/` + overrides `.desktop` com `Icon=`
    ABSOLUTO (resolução à prova de tema incompleto) + `StartupWMClass`
    (btop ganhou `--app-id=btop` p/ casar no taskbar); **(3.4) Launchpad
    saiu da dock** — botão Arch EXCLUSIVO da barra superior; **(3.5)
    AUTOHIDE PADRÃO de fábrica**: modo *peek* com tira de 6px na base
    (config gerado em tmpfs a partir do config ATUAL do usuário — pins do
    craft-pin inclusive — com TODOS os on-click virando "show": clique na
    tira revela, sem abrir app por engano), **W-S-d alterna**, craft-bars
    religa no modo vigente em ≤5s, notify-send confirma o estado.
  - **(M4) TECLA SUPER**: Super sozinha abre o Launchpad (o mesmo menu de
    apps do botão Arch — convenção GNOME/Windows).
  - **(M5) WALLPAPER SEM POEIRA**: o JPEG da v1.7.1 tinha ruído/granulação
    de compressão ("impressão de poeira"). Novo padrão: arte **vetorial
    flat** (fundo preto AMOLED, cristas low-poly na escada de superfícies
    do rice, lua com aro mauve) em **PNG lossless 4K** — zero artefato de
    compressão POSSÍVEL. Contratos novos: **paleta ≤16 cores** (a métrica
    anti-poeira — foto/compressão tem milhares), **céu 100% flat** (1 cor
    por patch amostrado), preto ≥40%, sha256 anti-tamper.

- **v1.8.2 — "o install que não morre no copytoram + os flagrantes do
  áudio/fotos do dono"** (burn test v1.8.1: 2 tentativas de instalação
  mortas no job 36 — termbin `iy38` — e 6 áudios + 12 fotos registrando
  o uso real):
  - **(A) INSTALL QUE MORRIA COM copytoram=y (o padrão da ISO)** — o
    `elite-install-stage` da v1.8 mantinha a fonte do kernel presa ao
    `/run/archiso/bootmnt`, mas com copytoram o archiso **desmonta o
    bootmnt** depois de copiar o conteúdo para a RAM: TODA instalação
    real (Ventoy ou USB normal) caía no `exit 1` "nenhum vmlinuz em
    /run/archiso/bootmnt (copytoram?)" — exatamente o "Installation
    Failed / External command finished with errors" sem explicação que o
    dono fotografou. **CURA — fonte em CASCATA**: (A) bootmnt (boot
    copytoram=n/rescue) → (B) `/boot` do PRÓPRIO live (o squashfs
    airootfs carrega `/boot/vmlinuz-*` e é o root em uso — sobrevive ao
    copytoram por definição) → (C) backing do loop do airootfs via
    `losetup -o BACK-FILE` + `mount -o loop,ro` (cobre ISO inteira e sfs
    solto). A PROVA byte-a-byte da v1.8 fica intacta; a falha alta agora
    é só quando é REAL (sem fonte E sem kernel são no `/boot` do alvo —
    e o log diz o motivo). Alvo com kernel são do unpackfs segue com
    aviso em vez de morrer.
  - **(B) BOTÃO GIGANTE GTK4 (LACT/Papers/pwvucontrol com um círculo
    vermelho enorme)** — fonte primária libadwaita: o círculo é o
    `> image` DENTRO do button; o css da v1.6.1 pintava o button e
    perdia na especificidade do tamanho. CURA: neutraliza o `> image`
    (bg/padding/glyph em todos os estados) e pinta o trio no
    `windowcontrols > button.*` com especificidade igual à do tema
    (user css carrega depois — empate é do usuário).
  - **(C) DOCK COM OS 3 PINS INVISÍVEIS** — `craft-pin-status` não estava
    na lista `file_permissions` do apply-overlay: subia 0644, o exec do
    waybar morria em Permission denied e a dock nascia com só 2 ícones
    (flagrante IMG_20261024_114720). Entrou na lista (0755). E o reload
    do `craft-pin` trocou SIGUSR2 (que no waybar 0.15 recarrega SÓ o
    CSS — "fixou, mas a dock não atualizou") pelo reinício real do
    waybar: o craft-bars devolve as duas barras em ≤5s já lendo o config
    novo. Dock menor (62→54px, glifos 30→27, zoom 36→32, ícones do
    taskbar 40→34) — o "menor e mais perto do meio" do áudio.
  - **(D) CONECTIVIDADE GUI (áudio: "impala e bluetui… eu não sei
    utilizar esses programas que são terminal… quero mais bonito e mais
    fácil")** — `nm-applet` + `blueman` voltam (tray + GUIs completas);
    `craft-connect` abre `nm-connection-editor`/`blueman-manager` (os
    TUIs Rust ficam como fallback power-user); W-n/W-S-b apontam para as
    GUIs. **Menus cross-dismiss**: abrir Sessão fecha Rede e vice-versa
    (nunca dois dropdowns empilhados — áudio 21 e 24/out).
  - **(E) LACT com daemon de fábrica (E17)** — "Service Status: inactive"
    virou história: `systemctl enable lactd.service` no build nasce no
    /etc do airootfs e LIVE + INSTALADO herdam; gate duro se o unit
    sumir. **BRAVE com titlebar GTK**: `Local State` preseedado
    (`custom_chrome_frame: false`) — os botões mac do rice aplicam ao
    Chromium também.

- **v1.8.1 — "a ISO que o Ventoy aceita + o terminal que abre + o debloat
  sistêmico"** (burn test v1.8.0 do dono: Ventoy recusou a ISO — foto
  IMG_20261023_234603 — e o "Abrir terminal aqui" do Thunar morreu):
  - **(A) A v1.8.0 ERA TRUNCADA — a "compressão zstd nova" era um buraco**:
    matemática sobre a foto do dono (2 números = PVD × asset): o PVD
    interno da ISO declarava **2.969.681.920 B (2,77 GiB)** e o asset
    publicado tinha **1.669.742.510 B (56,2%)**. O release job da #82
    baixou o artifact truncado (a MESMA run cujo verify flagrou blob
    flaky), fez upload sem verificar, e o split <2 GiB celebrou o
    truncamento como leveza. O Ventoy recusou na hora — corretamente.
    **CURA EM 3 CAMADAS**: GATE 1 pré-upload (`sha256sum -c` do artifact
    vs o sha256sums.txt que o build.sh sela DENTRO dele); GATE 2
    pós-upload (re-download do asset publicado + `sha256sum -c
    --ignore-missing` — o blob do GitHub tem de ser a ISO selada);
    **contrato PVD na suíte** (range-request de 33 KiB → parse do
    descriptor ISO9660 → tamanho declarado == bytes publicados — matemática,
    não confiança; pega até truncamento que passe nos hashes). O corpo da
    release agora traz a tabela de integridade.
  - **(B) TERMINAL DO THUNAR — a cura no elo certo**: a mensagem do dono é
    o string do fonte (`exo-execute.c`: "Could not find fallback
    TerminalEmulator application"). Fonte primária exo 4.20 lida: a cadeia
    é (1) `xfce4-mime-helper` (não existe na ISO), (2)
    **`~/.config/xfce4/helpers.rc`** → `g_find_program_in_path(valor)`,
    (3) `xfce4-terminal.desktop` — **deletado pelo debloat** → erro. CURA:
    `elite/airootfs/etc/skel/.config/xfce4/helpers.rc` com
    `TerminalEmulator=foot` — arquivo FLAT (o exo PREPENSA o cabeçalho
    `[Default]` antes de parsear — duplicado quebraria) e valor = NOME DE
    BINÁRIO. `g_spawn_async(working_directory)` → o foot abre NA PASTA.
  - **(C) DEBLOAT SISTÊMICO (pedido: "pra ir além, não só em pacotes")** —
    só o provadamente inerte, com gate duro (falha no build, nunca no
    boot): **E15** pod `/usr/share/locale` fora de pt*/en* (locale.alias e
    l10n/ ficam), `locale.gen` → exatamente `en_US.UTF-8` + `pt_BR.UTF-8`
    com re-gen do archive (dono pt-BR ganha a locale de fábrica; LANG não
    muda — rice intacto; auto-cura se locale-gen falhar), e
    man/info/doc/gtk-doc fora (**licenças ficam** — compliance; páginas
    voltam reinstalando o pacote). **E16**: papirus-icon-theme embarca 6
    variantes (~100-160 MB cada); o rice usa **Papirus** (menu labwc) e
    **Papirus-Dark** (GTK/fuzzel) — as outras 4 (Papirus-Light, ePapirus×3)
    saem, com gate duro das 2 vivas. **journald com teto** (drop-in:
    SystemMaxUse=100M / RuntimeMaxUse=64M — disco do instalado e RAM do
    live protegidos, rotação só). O que NÃO foi tocado de propósito:
    kernel/firmware (hardware), toolchain+headers (dkms do NVIDIA no
    update do kernel), hicolor (fallback de ícones), toolchain de build.
  - **(D) SWEEP anti-debloat**: grep de todos os binários removidos no
    skel + usr/local/bin — a ferida do terminal era a ÚNICA viva (só um
    comentário histórico no rc.xml:14). +25 contratos novos na suíte.
- **v1.8 (branch v2 — "refaz o quebrado, mantém o que funciona"): o BOOT
  com PROVA + o desktop da SPEC do dono** (burn test v1.7.0, fotos
  23/out — GRUB "premature end of file" no sistema instalado):
  - **(A) A RECORRÊNCIA DO BOOT, CAUSA-RAIZ REAL**: o elite-install-stage
    recopiava os kernels com `cp -f … &&` — **exit code ignorado**. Qualquer
    falha de cópia no rig (disco cheio, OOM killer durante o install, erro
    btrfs) deixava o **kernel truncado do rsync no lugar**, a instalação
    "terminava feliz" e o GRUB morria — exatamente a foto
    IMG_20261023_180301. E o gate do CI nunca viu porque **rodava cp
    PRÓPRIO** no passo [6/8] em vez do script real — divergência gate⇄rig
    (gate verde ⇄ rig morto). **CURA 1**: o stage agora é AUTO-VERIFICANTE —
    cópia em arquivo temporário → conferência de tamanho → `cmp`
    byte-a-byte → promoção atômica (mv) → sync → **re-`cmp` no arquivo
    promovido** → marcador; QUALQUER desvio = `exit 1` = o Calamares mostra
    "Installation Failed" COM o motivo (df no log). **CURA 2**: o gate [6/8]
    EXECUTA o `elite-install-stage` REAL do rootfs da ISO contra o alvo
    btrfs, com o "pendrive" bind-montado no caminho exato do live
    (`/run/archiso/bootmnt`), rc checado via PIPESTATUS + prova
    independente de integridade (BORE truncado = CI vermelho).
  - **(B) DESKTOP v3 — a SPEC DO DONO, letra por letra**: canto superior
    esquerdo = **ARCH → menu de aplicativos** (como o Archcraft tem) +
    **botões úteis na sequência**: print (craft-shot região), **wi-fi/
    redes/conectividade num geral** (cabo+Wi-Fi+Bluetooth → craft-connect)
    e **liga/desliga/reset** (craft-power); **relógio no CENTRO EXATO**;
    direita só o status que sobra (música quando tocando, café invisível
    desligado, volume, tray). O que já funcionava NÃO foi mexido: glifos
    JSON-escape (v1.1), um-só-ícone-de-rede (v1.4), mpris auto-hide (v1.0.3),
    tray íntegro (v1.6), clock craft→swaync (v1.0.4).
  - **(C) DOCK v3 — macOS/COSMIC de verdade**: pins de fábrica (Launchpad,
    Terminal, Arquivos, Navegador, Screenshot) agora têm **INDICADOR DE
    PROGRAMA ABERTO** — o "pontinho" do macOS: cada pin é módulo custom
    `return-type: json` alimentado pelo **craft-pin-status** (1 `pgrep -x`
    por pin a cada 3s — SEM rede/jq; o contrato anti-exec da v1.6.2 virou
    NARROW: único exec permitido na dock = craft-pin-status, qualquer outro
    = CI vermelho). `class="running"` acende a barra 3px na base do ícone
    (CSS inset shadow — zero shift de layout); `craft-pin add/rm` gera pins
    com indicador automaticamente (e valida apóstrofo no tooltip). Janelas
    abertas (fixadas ou não) seguem no taskbar à direita do separador —
    clique foca, meio fecha, dir minimiza. Limite honesto documentado: o
    waybar 0.15 não expõe ativação externa de toplevel (e não há wlrctl no
    Arch), então o clique no pin abre nova instância — o FOCO das janelas
    é pelo taskbar. Zoom de hover macOS mantido (30→36px, .18s bezier).
  - **(D) WALLPAPER**: mantido o da curadoria internet da v1.7.1 (Unsplash,
    ondas de seda roxo/preto, 4K JPEG 0,43 MB — IPS-friendly, sha256
    contratado). O dono rejeitou gerados por IA — política permanente agora.
  - **(E) Branch e limpeza**: branch **v2** criada a partir do main
    (levando TUDO que funciona: instalador v1.7, lock v1.7, menu v1.7,
    probe v1.7.1, wallpaper internet). Limpeza de artifacts/releases
    ANTIGOS no GitHub exige PAT (reenviar) — comandos prontos no relatório;
    nada do que funciona é apagado até a v2 passar no burn test.
  - **(F) Suíte**: contratos novos para o cluster esquerdo, pins-json,
    craft-pin-status, CSS .running, PINLINE do craft-pin, verificação do
    kernel no stage (cmp/re-cmp/tmp + nogrep do cp cego) e gate executando
    o script real. Executada localmente: GO.
  - **(G) A CLASSE "SUBIU SÓ O WALLPAPER" NOMEADA E MORTA (runs #79 e #80
    do CI, flagrante pelo probe da v1.7.1)**: o waybar 0.15 trata
    propriedade CSS inválida como **FATAL** (exit 1 no parse) e o rice
    carregava TRÊS propriedades GTK4-only: `icon-size` (style.top.css
    §tray, v1.6), `max-width` (style.dock.css §separador, dock v3) e
    `width` (mesma regra, linha seguinte). As 2 barras morriam em LOOP
    ETERNO no boot — EXATAMENTE o que o dono via no rig desde a v1.6.x.
    A "intermitência" era o repo rolling: builds de dias diferentes
    puxaram waybar 0.14 (erro = warning ignorável) vs 0.15 (fatal).
    **A CAÇADA EM 2 BOOTS**: o parser do GTK aborta no PRIMEIRO erro de
    cada arquivo — a run #79 (BARS_EXITS=32) revelou os 2 primeiros;
    curados, a #80 (BARS_EXITS=18) revelou o `width` — e PROVOU a cura
    do topo: a barra superior inteira passou o boot com ZERO mortes
    (`-gtk-icon-transform: scale(0.75)` é válido, intenção da v1.6
    mantida; `min-width` parseou limpo antes do erro da linha seguinte).
    **CURA DEFINITIVA**: `font-size: 1px` + `min-width: 1px` no
    separador (o módulo é um espaço " " — glifo encolhido + piso = 1px
    exato). **CONTRATOS (9)**: os 2 CSS não podem ter NENHUMA
    propriedade GTK4-only (`icon-size`, `max-width`, `max-height`,
    `width`, `height` crus) — a suíte caça a classe, não os nomes — +
    os equivalentes válidos contratados com a prova de cada um. A main
    caiu com a MESMA assinatura dupla (#78, BARS_EXITS=53) — a v1.7.2
    leva os mesmos 9 contratos (1138→1141 peças · GO).

- **v1.7.1 (local, ainda sem release) — "a sessão que o CI nunca viu" +
  wallpaper da internet (burn test da v1.7.0, fotos do dono 23/out)**:
  o dono bootou a v1.7.0 e o desktop subiu DE NOVO só com o wallpaper
  (sem menu bar, sem dock) — a MESMA classe da v1.6.2. As 5 fotos de
  hoje provaram o resto: o instalador da v1.7 FUNCIONA (8%, "Filling
  up filesystems" — a classe do `${kv}` morreu de verdade) e o lock
  está são; o que morre é a SESSÃO. Curas, com contrato:
  - **(A) O GATE DO CI ENTRA NA SESSÃO GRÁFICA**: o verify boota a ISO
    e parava no LOGIN — a classe "barras mortas" era invisível por
    construção. Agora o **`elite-session-probe.service`** (system,
    WantedBy=graphical.target, ExecStartPre sleep 60) roda
    **`elite-session-probe`** 60s após o target: colhe
    WAYBAR_COUNT/SWAYNC_COUNT/BARS_EXITS/BARS_RESTARTS, os processos
    waybar vivos, o tail do bars.log de todos os usuários, memória e
    versões — e imprime um bloco MARCADO (ELITE_PROBE_BEGIN/END) no
    console (= serial no QEMU) e no journal. O **build.yml (verify)**
    e o **qemu-boot-test.sh** esperam o bloco e COBRAM:
    `WAYBAR_COUNT ≥ 2` e `BARS_EXITS = 0` — sessão de pé sem as duas
    barras = CI VERMELHO ANTES da ISO. Probe ausente (QEMU headless
    sem sessão) = informativo honesto, sem falso vermelho. Inofensivo
    no rig real: one-shot, sem escrita, exit 0 sempre (nunca vira
    unidade failed — o gate "nenhuma unidade em failed" não mente).
  - **(B) FIM DO SILÊNCIO DO GUARD**: o guard do autostart
    (`command -v waybar && [ -x craft-bars ]`) falhava SEM NENHUM
    rastro — waybar ausente no squashfs ou craft-bars 0644 = zero
    barras e zero evidência. Agora cada ramo do guard escreve no
    MESMO `~/.cache/elite/bars.log` do supervisor (com hora), e o
    **craft-bars registra o EXIT CODE de cada morte** (`waybar %s
    SAIU exit=%d` — 0 = morte limpa, ≠0 = crash, 137 = OOM killer):
    a "morte calada" deixou de existir como categoria.
  - **(C) WALLPAPER: volta a curadoria da INTERNET** (dono: "eu queria
    um wallpaper da internet mesmo, esses gerados são muito ruim"). O
    fractal IA da v1.7 saiu; entra abstrato 3D REAL da internet
    (Unsplash, licença de uso livre): ondas de seda roxo/preto,
    3000×1688 nativo → 3840×2160 (Lanczos + UnsharpMask), **JPEG q93 =
    0.43 MB** (o PNG 10.7 MB custava +19 MB de ISO — higiene volta com
    contrato de teto 2 MiB). Métricas medidas: 0.24% de (0,0,0) (o
    cuidado IPS da v1.7 sobrevive), luma média 32.6, topo luma 5.7 <<
    média (menu bar assenta em zona escura). Contratos: sha256
    anti-tamper do arquivo + mime real + largura 4K + faixas de luma.
    Fallback em cadeia: wallpaper.jpg → wallpaper.png (custom do
    usuário) → preto. Curadoria alternativa (3 candidatos avaliados e
    rejeitados/backup) guardada fora da ISO.
  - **(D) Suíte**: contratos novos para TODAS as camadas acima (probe
    + service + symlink do wants + guard logging + exit code +
    apply-overlay 0755 + gates greppando o bloco) e wallpaper
    re-ancorado. Executada localmente: GO.

- **v1.7 (main) — "não aceito nada além da perfeição": o pacote completo
  do burn test da v1.6.2 + os pedidos de UX do dono** (fotos e relato,
  out/2026). v1.6.3 nunca foi releaseada — todo o seu conteúdo entra
  aqui, junto com as curas novas:
  - **(A) O INSTALADOR (a cura mais importante — "o instalador está
    quebrado")**: a máquina real falhava com **"Could not run command.
    The commands use variables that are not defined. Missing variables
    are: kv,kbase,kv,kbase,v,v."** — CAUSA-RAIZ PROVADA com o doc do
    PRÓPRIO Calamares (header do shellprocess_kms.conf, embarcado):
    *"It is not possible to get an un-escaped $ in the shell command
    (either the command will fail because of undefined variables…)"* —
    o Calamares expande TODO `$var`/`${var}` de um `command:` inline
    contra ROOT/USER/LANG + global storage ANTES de rodar o shell. O
    `shellprocess_btrfs.conf` da Elite (v1.1) usava variáveis DE SHELL
    (`${kv}`, `${kbase}`, `$v`, `$ELITE_GPU`) dentro do YAML → morte na
    primeira instalação real. O bug dormiu 6 versões: o v1.5 morria
    antes (unpackfs) e o gate do CI **reproduz a cadeia FORA do
    Calamares** (define as variáveis à mão) — às cegas para a classe.
    **CURA**: a lógica inteira (recópia btrfs dos vmlinuz +
    especialização por GPU AMD/NVIDIA + initramfs do BORE + keyring do
    alvo) agora vive no **`elite-install-stage`** — um script real
    (semântica de shell de verdade, shellcheck+bash -n na suíte) que o
    Calamares chama com `/usr/local/bin/elite-install-stage ${ROOT}`.
    **CONTRATO NOVO**: scanner varre os heredocs de .conf do Calamares
    e só aceita a allowlist do Calamares (ROOT/USER/LANG = shellprocess;
    LOCALE = packages; SERIAL/RANDOM/PHRASE = bootloader) — qualquer `$`
    de shell no YAML = CI vermelho. A classe está extinta.
  - **(B) Barras SUPERVISIONADAS — craft-bars (novo)**: a sessão subiu só
    com wallpaper — as duas instâncias do waybar morreram caladas SEM
    deixar stderr (o labwc não redireciona o autostart) e o gate de boot
    do CI é serial e para no LOGIN — nunca vê a sessão gráfica (por isso
    passou verde). Cura em 2 frentes: (1) **supervisão** — o craft-bars
    vigia as duas barras por pgrep e reinicia em ≤5s (loop com sleep,
    ~0% CPU, ~1 MB: barra que morrer VOLTA — a classe "boot mudo" está
    morta por construção); (2) **forense** — o stderr do waybar agora vai
    para `~/.cache/elite/bars.log` com teto de 1 MiB (diretriz v1.6.2:
    nada cresce sem limite) — se voltar a acontecer, o log traz a
    mensagem EXATA (`cat ~/.cache/elite/bars.log`). O autostart não sobe
    waybar direto (contrato: delega ao craft-bars).
  - **(C) Menu raiz curado — "deixa só os importantes", "sem muita
    complexidade"**: 15 itens, todos com ícone provado. **Saíram** (por
    decisão do dono): as ferramentas do antigo submenu Cockpit (todas
    CONTINUAM instaladas — vivem no Launchpad, que busca e categoriza:
    a resposta honesta para "pastas de programas"), a lista de janelas
    que o botão direito abria, o item de reconfiguração do compositor
    (ferramenta de dev) e o de encerrar a sessão do compositor (mis-click
    perigoso). **Ficaram**: apps do dia-1 (Navegador, Arquivos, Terminal,
    Editor, PDF, Calculadora — todos PROVADOS no rootfs embarcado:
    nano vem do base linha 76; brave-origin, papers, qalculate, thunar
    instalados) + Atualizar/Limpeza (os eleitos) + Launchpad/Fixar +
    Lock/Tempo/Sessão + Reboot/Desligar. **Contratos**: todo Execute =
    binário real na ISO; fixture bidirecional de ícones; zero item sem
    icon=.
  - **(D) Ícones VISÍVEIS ("coloca ícone nas coisas e principalmente
    visíveis")**: no labwc o tamanho do ícone de menu É a altura da fonte
    do item — fonte do MenuItem era 10 (ícones ~14px, a foto do dono);
    agora **12** (itens ~27px, ícones ~17px) + padding.x 8. Fonte
    primária: src/menu/menu.c `ICON_SIZE = menu_item_height -
    2*padding_y` e src/theme.c `menu_item_height = font_height +
    2*padding_y` — o padding cancela; a fonte manda.
  - **(E) Botão direito decidido ("decide pra mim")**: **direita = menu
    raiz curado** (padrão universal); a lista de janelas do botão
    direito EXTINTA (o dock é o comutador de janelas); clique esquerdo
    no desktop ficou limpo (zero menu acidental); **scroll segue
    trocando de workspace** (o gesto que o dono prefere). Contratos nos
    4 comportamentos.
  - **(F) Tela de lock (as 3 fotos do burn test)**: (1) a marcação Pango
    aparecia LITERAL no placeholder — o hyprlock NÃO parseia markup no
    placeholder (o example.conf oficial usa texto plano) →
    placeholder/fail/check agora em TEXTO PLANO (as cores já são
    propriedade própria: check_color/fail_color/font_color); (2) o
    avatar "A" (logo do Archcraft) saiu — lock minimalista: fundo
    desfocado + relógio + data + usuário + campo; (3) relógio saiu da
    borda (colidia com a light bar do monitor) → 300px do topo, data a
    440 — terço superior com respiro em qualquer resolução.
  - **(G) Wallpaper novo — "qualidade máxima e melhor em monitores IPS"**:
    conceito trocado. O v1.3 era AMOLED (62% de preto puro — no IPS preto
    puro vira cinza morto). O novo é **fractal luminoso GERADO por IA
    para o projeto** (zero licença de terceiros): flor de fractal em
    fitas violeta/mauve sobre plum profundo, 3840×2160 (upscale Lanczos
    de 2048×1152 nativo) + UnsharpMask leve + grão fino determinístico
    (±2 níveis) contra banding. **Métricas com contrato**: 0.00% de
    pixels (0,0,0) (≤5%), luma média 36.7 (15-60 — dark premium), floor
    p1=13 (≥8 — sem crush), strip do topo 22.5 ≤ média (a menu bar
    assenta).
  - **(H) Correção honesta de registro (v1.6.2)**: o relatório anterior
    citava o EasyEffects como maior consumidor de RAM em standby —
    **ele NÃO está na ISO** (prova: pacman db do rootfs embarcado; saíra
    na curadoria; o bloco do autostart é guardado por `command -v` e
    nunca executa — zero RAM, vivo se o usuário instalar:
    `pacman -S easyeffects` e o autostart sobe o serviço sozinho). O
    campeão de standby residente é o trio waybar×2 + swaync (~60-90 MB
    somados) — todos com por quê.

- **v1.6.2 — A AUDITORIA DE "PERFEITO, OTIMIZADO, LIMPO E SEM
  MEMORY LEAK?"** (questionamento do dono antes da build final): auditoria
  item a item em código + fonte primária; **um buraco real encontrado e
  curado com a receita do próprio upstream**:
  - **(A) O ÚNICO crescimento sem limite do sistema: o histórico do
    clipboard**. O `craft-shot area` faz `wl-copy` do PNG → o watcher
    `wl-paste --watch cliphist store` grava o screenshot INTEIRO em
    base64 no DB (`~/.cache/cliphist/history`) — sem poda, meses de uso
    = dezenas de MB e o menu W-v arrastando. **Cura = a receita LITERAL
    do README do cliphist** (sentriz/cliphist, verificado no clone da
    fonte 0.7.0): "Run this from a timer to delete entries older than
    30 days: cliphist wipe -older-than 720h" — e o `wipe` já COMPACTA o
    DB (changelog 0.7.0: "compact db after wiping"). Duas camadas (o
    padrão das 4 camadas do keyring): camada 1 — poda síncrona no login
    (autostart, antes do watcher, cobre live/sessão sem user manager);
    camada 2 — `cliphist-prune.timer` do user manager (diário,
    `Persistent=true`, habilitado no skel via `timers.target.wants` —
    cobre uptimes de semanas sem relogin).
  - **(B) MEMÓRIA/ESTABILIDADE — o que a auditoria PROVOU que já estava
    são**: waybar com **zero módulos `exec`** (as duas barras são 100%
    módulos nativos; apenas 2 intervals: mpris 10s, clock 60s — a classe
    clássica de leak/CPU-burn do waybar é script polling, que aqui não
    existe; agora é contrato de não-regressão); o crash da dock
    (waybar#5051, módulos `image`) extinto desde v1.6 por construção
    (glyphs); **nenhum processo residente criado pelos botões** — o
    modelo toggle da família craft-* (power/connect/drawer/idle) é
    sempre one-shot ou kill-before-start: `craft-idle start` faz
    `pkill -x swayidle` ANTES do `exec` (daemon único, sem empilhar);
    nwg-drawer/fuzzel/impala/bluetui morrem no fechar; hyprlock só
    existe durante o lock; swayidle ~2MB; o cardápio de daemons
    permanentes da sessão é enxuto e cada um tem por quê (NM, wpa_supp,
    bluez, swaync, udiskie, swaybg, 2×waybar, swayidle, cliphist watcher,
    polkit, keyring).
  - **(C) REDE — a prova anti-travamento**: applets GTK (nm-applet/
    blueman) fora desde v1.1 (zero daemon GTK de graça); **ModemManager
    REMOVIDO da ISO** (pacote + wants — o daemon de polling serial que
    faz CPU-twitch); VPN plugins fora; cloud-init/vbox/vmware/hyperv/
    cups/pcscd/ufw: wants removidos no build ([7] do apply-overlay) —
    10+ serviços que nada fazem num PC físico não sobem; `iwd`/
    `dhcpcd` instalam da base mas **ficam inertes** (serviços não
    habilitados — zero RAM, o NM+wpa_supplicant é o stack ativo);
    BBR+fq ativo com auto-cura (firstboot confirma e degrada para cubic
    se o kernel não oferecer); toggle na central de rede contratado
    (2ª chamada fecha — menu nunca empilha). Bônus achado na auditoria:
    o SwayNC (clique no relógio) já tem **toggle de rádio Wi-Fi/BT**
    (`nmcli radio` / `bluetoothctl power`) — o "liga/desliga" existe
    fora do impala também.
  - Suíte: 1035 → **1044 contratos** · 0 falhas · GO.

- **v1.6.1 (main) — AS 3 FRENTES DO QUESTIONAMENTO DO DONO** ("o botão
  do arch abre e fecha a gaveta? os botões mac valem para TODOS os
  programas, inclusive os que eu instalar? consigo controlar o tempo
  de idle?") — tudo verificado em código + pesquisa de fonte primária,
  e os 3 buracos fechados com contrato:
  - **(A) GAVETA COM TOGGLE**: o ARCH no canto esquerdo ABRIA o
    Launchpad, mas o 2º clique não FECHAVA (craft-drawer sem toggle —
    o modelo craft-power/craft-connect não tinha chegado nele). Cura:
    `pgrep/pkill -x nwg-drawer` — 2ª chamada fecha. Contratado.
  - **(B) BOTÕES mac EM TODO O SISTEMA — a cobertura provada por
    fonte primária**: labwc-config(5) oficial (fetch do master):
    `<decoration>server` (já setado no rc.xml) vale para janelas
    xdg-shell; Chromium/Brave IMPLEMENTA xdg-decoration
    (`ui/ozone/…/xdg_toplevel.cc`: `zxdg_decoration_manager_v1` +
    `MODE_SERVER_SIDE` — o Brave recebe a titlebar SSD do labwc);
    GTK3 pede modo SERVER para janelas normais (gdkwindow-wayland.c,
    protocolo kwin server-decoration que o wlroots atende); XWayland
    é decorado pelo WM. **O buraco restante**: apps CSD — GTK3 com
    headerbar pede CLIENT, e o GTK4 NÃO implementa protocolo de
    decoração NENHUM (gdksurface-wayland.c: zero binds — CSD sempre;
    o próprio labwc-config(5) avisa: "not always possible to turn off
    client side decorations"). É exatamente onde nascia o "todo o
    sistema tinha botões menos X". **Cura**: `gtk.css` do usuário
    (GTK3 `.titlebutton` + GTK4 `windowcontrols`) pinta o MESMO trio
    traffic-light dos PNGs do labwc (círculo colorido sempre visível,
    glifo escuro no hover, cinza `#5b5b60` no backdrop) — vale para
    QUALQUER app GTK que o usuário instalar depois. Limite honesto
    documentado: app que desenha botões fora do toolkit GTK (não-GTK,
    CSD caseiro) está fora do alcance de qualquer compositor.
  - **(C) IDLE AJUSTÁVEL — "em quanto tempo o Pc entra em idle?"**:
    tempos saem do hardcode (600/900s) e vão para
    `~/.config/elite/idle.conf`; novo `craft-idle` (menu de presets no
    fuzzel — 2/5/10/15/30/60min ou "Nunca"; mostra o valor atual no
    prompt; fallback de terminal sem fuzzel) escreve o conf e
    REINICIA o daemon NA HORA (sem relogin); item "Tempo para travar
    a tela…" no menu raiz (mouse-first). A receita swayidle INTEIRA
    (lock + DPMS wlopm + resume + before-sleep) vive num lugar só
    (craft-idle start — o autostart só delega). Fluxo preservado e
    explicado no conf: X min → hyprlock; X+5 → tela APAGA (DPMS
    real); input → acorda JÁ no lock; suspend → lock antes.
  - Suíte: 1010 → 1035 contratos · 0 falhas · GO.

- **v1.6 (main) — A ISO INSTALÁVEL: o burn test v1.5 virado do avesso**
  (forense com fonte primária: log Calamares do dono via termbin [9z69],
  foto do rig analisada por VLM em 3 níveis de zoom, ISO v1.5 baixada do
  release [sha256 conferido — a ISO estava ÍNTEGRA], squashfs extraído e
  inspecionado, código-fonte do Archcraft upstream e do Calamares 3.4.2).
  - **(A) INSTALADOR — CAUSA-RAIZ PROVADA E CURADA (o bug que impedia a
    instalação no rig do dono)**: com Copy to RAM (default da Elite em
    TODAS as entradas de boot), o `launch.sh` do Archcraft REESCREVE o
    `unpackfs.conf` com `sed "s|…/x86_64/vmlinuz-linux|/usr/lib/modules/
    $KERNEL/vmlinuz|g"`. O padrão `vmlinuz-linux` casa como PREFIXO do
    nosso kernel renomeado (`vmlinuz-linux-cachyos-bore`) e deixa o
    sufixo órfão → source `/usr/lib/modules/7.3.0-2-cachyos-bore/
    vmlinuz-cachyos-bore` — arquivo INEXISTENTE (o real é `vmlinuz`,
    sem sufixo — verificado no squashfs) → Calamares aborta em
    "Configuração incorreta do unpackfs". O conf dentro da ISO estava
    CORRETO; o gate `verify-install` nunca pegou porque reproduz o
    Calamares manualmente — não roda o `launch.sh`. **Cura [E5a2]**:
    o customize alinha o padrão do sed do launch.sh ao kernel BORE
    (`boot/x86_64/vmlinuz-linux-cachyos-bore`); **Gate novo [1c/8]** no
    verify-install: extrai o bloco copytoram do launch.sh REAL da ISO,
    roda com `uname` FALSO (kver da ISO), e valida TODOS os sources do
    conf reescrito — a regressão v1.5 está morta por contrato.
  - **(B) DOCK — o bug upstream do waybar #5051, provado por eliminação**:
    a dock v1.5 usava 3 módulos `image#` (ícones PNG) como pins; o waybar
    0.15.0 crasha EM SILÊNCIO no startup com 3+ instâncias do módulo
    image (race: update antes da realization do widget → pixbuf com
    janela nula → abort; fix existe SÓ no master — issue
    Alexays/Waybar#5051, commit 0729823). A barra superior (sem image)
    subia; a dock NUNCA subiu no rig — e os pins do craft-pin "sumiam"
    (iam pra uma dock morta; o dono só via os apps na grade do
    Launchpad). **Cura**: pins voltam a módulos `custom/` com glifo Nerd
    Font (o modelo v1.4, que o dono viu funcionar AO VIVO) — zero
    pixbuf, zero race; zoom 30→36px + pílula no hover; Brave central em
    peach. PNGs órfãos de pixmaps removidos (avatar fica — hyprlock).
  - **(C) ARCH de volta ao canto esquerdo** (burn test: o dono reportou
    "o ícone do Arch no canto superior esquerdo não foi carregado" —
    ausência vista como FALTA; a spec v1.5 que o removeu é revertida
    pela evidência). `custom/drawer` + `wlr/window` no modules-left — o
    modelo menu-bar macOS: marca à esquerda abre o Launchpad.
  - **(D) BOTÕES DE JANELA macOS TRAFFIC-LIGHT à direita** ("estilo
    macos, posicionamento windows padrão" — o pedido do dono): tema
    `Archcraft-Elite` com 14 PNGs gerados por supersampling (círculos
    12px em célula 24px): close `#ff5f57`, iconify `#febc2e`, max
    `#28c840` — cores REAIS do macOS (o mapeamento anterior tinha
    iconify=verde/max=amarelo, invertido vs macOS); hover com glifo
    (×/−/⤢) no próprio PNG; inativo cinza `#5b5b60`; `max_toggled` com
    símbolo de restaurar. Layout `icon:iconify,max,close` = ícone à
    esquerda + botões à DIREITA em ordem Windows. Overlay de hover do
    labwc desligado (alpha 00) — o glifo mora no PNG.
  - **(E) KEYRING/POLKIT — a pergunta do dono respondida com código**:
    "o que é isso de keyring que alguns programas pedem a senha?" —
    duas metades: (1) **polkit** (ações de sistema): rule nova
    `49-elite-desktop.rules` no padrão Ubuntu/Fedora — power/reboot/
    suspend (incl. multiple-sessions), timedated e NetworkManager sem
    senha para o usuário local ATIVO, com exceção explícita para
    `modify.global-system` (nada de wildcard — as rules upstream de
    udisks/NM continuam valendo); (2) **gnome-keyring** (o "chaveiro"):
    no login com senha o PAM do sddm já desbloqueia (upstream); no
    live/autologin, bootstrap no autostart cria o chaveiro com senha
    VAZIA (`gnome-keyring-daemon --unlock` lê do stdin; sem chaveiro,
    CRIA) — Brave/Wi-Fi param de pedir "desbloquear chaveiro".
  - **(F) RICE "outro nível" (o "tá muito seco")**: menu raiz com
    ÍCONES (`<showIcons>` + 15 itens com paths absolutos Papirus —
    verificados no squashfs da v1.5); menu de sessão do craft-power com
    ícones (protocolo dmenu NUL+icon+US, printf direto no pipe —
    variável shell descarta bytes NUL); tray da menu bar endurecida
    (itens SNI com cor/tamanho explícitos — o bloco cinza do burn
    test). Sombras 60/40, cornerRadius 12, Alt-Tab com miniaturas e
    snapping overlay mauve já estavam (v1.0.4) — agora com botões mac.
  - **Fixes de hygiene**: `actions/checkout@v5` no verify-install (o
    rename da v1.5.2 carregou um v4 — achado na auditoria da run #63);
    a build de validação da v1.5.2 passou pela revisão completa (2
    relatórios).
  - **Suíte**: 1010 peças, 0 falhas (+29 contratos v1.6: E5a2, gate
    copytoram com uname falso, tema com 9+ assets, layout de botões,
    showIcons, ícones do menu/craft-power, rule polkit, bootstrap do
    chaveiro, glifos da dock, ARCH de volta, PNGs removidos).

- **v1.5.2 (main, pós-v1.5) — LIMPEZA PROFUNDA + OS TRÊS BURACOS SISTÊMICOS
  FECHADOS** (diretriz do dono: "os agentes do repositório devem analisar
  justamente os logs minuciosamente; esses erros não podem passar ou ser
  tratados como algo normal"). Forense feita com FONTES PRIMÁRIAS: logs
  completos (zip de jobs + artifacts de serial) das runs v1.5
  (39864937531) e v1.4 (39804335535), API do GitHub e arqueologia git.
  - **(a) Build verde com erro silencioso — GATE DE FORENSE DE LOG**
    (`scripts/log-forensics.sh`, novo): o log da v1.4 (VERDE, releaseada)
    contém **5 classes fatais literais** — `target not found:
    cachyos-keyring` ×2, `could not determine root mount point /`,
    `not enough free disk space` ×2, `signature from "CachyOS" is
    invalid` ×2, `failed to synchronize all databases` — e a ISO saiu sem
    o keyring (causa-raiz do burn test). O gate roda em TODA build
    (`build.yml`: `tee build-output.log` + step de forense) e transforma
    padrão fatal em run vermelha ANTES do release. Validado contra a
    história real: log v1.5 → exit 0 (12 benignos auditados); log v1.4 →
    exit 1 (5 fatais). Whitelist de benignos DOCUMENTADA (grub-editenv em
    chroot, mtab journal-nocow, downloader com recuperação de baseline
    libyuv/ELITE-BUMP…), condicionais com fronteira (downloader sem
    recuperação = fatal; `command failed` fora de contexto grub = fatal).
  - **(b) Job de relay morto desde a v1.1 — CAUSA-RAIZ ACHADA NO
    LOG**: o `gh workflow run` sem `--repo` num job SEM checkout caía
    em `fatal: not a git repository` e o `if/else` abafava ("não derruba
    a build"). Cura: `--repo "$GITHUB_REPOSITORY"` explícito; dispatch
    falhou = job VERMELHO (`set -euo pipefail`); `needs: [build, verify,
    verify-install]` + `if: always()`. O TASK ganhou o item "varra
    'Failed with result' e 'restart counter'". (O mecanismo de relay foi
    depois aposentado por completo — na v2.11.3 nenhuma auditoria externa
    mora no repositório.)
  - **(c) fg-booster crash-loopando em TODA boot v1.0→v1.5** (17
    `Failed with result` no serial COMPLETO do gate verify da v1.5 —
    invisível porque o gate só olhava `Startup finished`): arqueologia
    git: v4.1 (69dfda1) criou o booster com `xdotool` no packages.add;
    o debloat da v4.2 (9410a32) VARREU o xdotool; o guard `command -v
    xdotool || exit 1` + `Restart=on-failure` + `RestartSec=5`
    (espaçamento que NUNCA atinge o start-limit default de 5-em-10s) =
    loop infinito silencioso no live E no instalado. Cura em 3 camadas:
    (1) **xdotool VOLTA ao packages.add** (presença = contrato de BUILD
    no CI); (2) guards de runtime saem **0** — no-op limpo (ambiente ≠
    defeito); (3) unit ganha `StartLimitIntervalSec=120` +
    `StartLimitBurst=3` (exit≠0 nunca mais vira loop infinito).
  - **Gates de boot endurecidos (live E instalado)**: `Failed with
    result` no serial = gate VERMELHO. Exceção benigna só POR ESCRITO
    com prova — a mesma regra da forense de log (benigno é benigno
    documentado, nunca silêncio).
  - **Limpeza do GitHub (ordem do dono: "as builds anteriores não
    importam pois não funcionam bem")**: releases v1.0.4/v1.1/v1.2/v1.3/
    v1.4 DELETADAS (≈15 GB de assets quebrados — a v1.4 sem keyring à
    venda como "estável"), tags v1.0.4–v1.4 deletadas (remoto e local),
    branches `feat/v1.5-iso-spec`/`feat/v1.5-spec-fixes` (merged/stale)
    deletadas. Fica: release **v1.5** (a boa) + tag v1.5.
  - **Limpeza estrutural**: workflows de debug mortos `diag-boot.yml`/
    `diag-boot2.yml`/`diag-boot3.yml` REMOVIDOS (evidência histórica
    preservada aqui e no git log); `diag-install.yml` renomeado p/
    **`verify-install.yml`** (nomenclatura de debug não vive em pipeline
    de produção — mesmo conteúdo, novo nome, artifact renomeado idem);
    `publish-artifact.yml` entrou no contrato de YAML-válido (era o 5º
    workflow sem contrato); `build-output.log` no .gitignore. (A branch
    `agent-reports`, citada na limpeza original, foi depois removida
    junto com o harness de agentes — v2.11.3.)
  - **Contratos novos na suíte** (~35 peças): forense estática (padrões
    fatais + whitelist documentada) e FUNCIONAL (5 fixtures: benigno
    v1.5-real → 0; fatais v1.4-real → 1; downloader sem cura → 1; hook
    fora de grub → 1; unknown trust → 1); relay (--repo, always,
    set -euo, abafador extinto); gates de units; fg-booster 3 camadas;
    xdotool (packages.add + propagação na cadeia); workflows mortos
    ausentes; 5 YAMLs válidos.

- **v1.5 (branch feat/v1.5-spec-fixes)** — **A ESPECIFICAÇÃO TÉCNICA DO
  DONO, ITEM A ITEM** (spec v1.5: 9 frentes de falhas reportadas no burn
  test da v1.4 — keyring CachyOS, foot.ini inválido, yazi quebrado,
  Calamares, bloatware, top bar, dock com pins, tela de lock, tom
  amarelado). Pesquisa de fontes primárias antes de cada decisão (diretriz
  permanente do dono: "evitar erros interpretativos, trabalhar com
  pesquisas e dados").
  - **Keyrings CachyOS ("signature unknown trust") — CAUSA-RAIZ ACHADA**:
    o live se auto-cura (o `pacman-init.service` do archiso/archcraft roda
    `pacman-key --populate` SEM argumentos sobre tmpfs — popula TODOS os
    keyrings instalados; o E2 instala o `cachyos-keyring`), mas o SISTEMA
    INSTALADO copia via unpackfs o gnupg DO SQUASHFS — que só tinha a
    chave MESTRA lsign'da pelo E1, não os PACKAGER keys. Cura: **[E2b]**
    `pacman-key --populate archlinux cachyos` no chroot do build (vai pro
    squashfs → vai pro disco) + GATE DURO (cachyos.gpg ausente = fail no
    build, nunca no boot) + belt-and-suspenders no **[E10]** (populate no
    arch-chroot do alvo na instalação) + **camada 4**: 
    no autostart (comandos LITERAIS da spec, idempotentes, sudo -n,
    background — self-healing de sessão p/ skew futuro).
  - **foot.ini — O TERMINAL PERDIA O RICE INTEIRO**: as seções
    `[shell]/[font]/[colors]/[dim]/[bright-bold]` NÃO EXISTEM no foot — o
    terminal logava "invalid section" e IGNORAVA tudo dentro: a fonte
    Nerd, o shell de login e as 16 cores Catppuccin **nunca valeram**.
    Pior: o bloco bare `0=..15=` sobrescrevia a paleta com valores de
    OUTRA tabela (0=f5e0dc: o "preto" renderizava rosado!). Reescrito no
    schema REAL do foot 1.28 (codeberg.org/dnkl/foot · doc/foot.ini.5.scd):
    `shell=`/`font=` em `[main]` (formato fontconfig), cores em
    `[colors-dark]` (a `[colors]` foi REMOVIDA no foot 1.28), `dim0-7`
    dentro da colors, `cursor =` na seção de cores (1.26 removeu
    `cursor.color`), atalhos duplicados dos defaults removidos. Parse
    validado por configparser no CI.
  - **yazi.toml quebrado → yazi REMOVIDO** (spec item bloatware): o parse
    error reportado deixa de existir junto com o pacote e o config.
  - **Calamares**: `shellprocess@btrfs` MANTIDO — a spec manda remover "SE
    não houver .conf em modules"; o `.conf` EXISTE ([E10] o reescreve com
    o fix de boot btrfs v1.0.4 + GPU profile — é o cure do GRUB truncado).
    `Icon=system-software-install` já era o nosso override
    (`/usr/local/share/applications/calamares.desktop`, precedência XDG) —
    contrado congelado.
  - **Bloatware FORA**: `helix` (editor → nano: upstream base, W-e, EDITOR),
    `yazi`, `nvtop` (btop cobre), `gufw`+`ufw` (pesquisa: o upstream
    archcraft lista ambos E habilita `ufw.service` no boot — apply-overlay
    [7] derruba o symlink do wants + E14 remove no chroot). **Thunar é O
    FM padrão** (spec): volta do purge v1.1 + `tumbler` (thumbnails);
    `inode/directory=thunar.desktop` no mimeapps, W-f, dock e craft-drawer
    apontam pra ele. **gpsd/xgps/xgpsspeed: IMPOSSÍVEL remover** — o waybar
    0.15.0-3 do [extra] tem dependência DURA de gpsd (archlinux.org/packages/
    extra/x86_64/waybar: módulo GPS compilado desde 0.13.0, meson 'gps'
    auto). Remover = dock/menu bar mortas. Continua oculto (NoDisplay) com
    auto-remove futuro (E13). Documentado com fonte — decisão de dados,
    não de gosto.
  - **Top bar (spec)**: lançador ARCH do canto esquerdo REMOVIDO (ordem
    direta da spec v1.5; o Launchpad segue na dock, 1º botão do grupo
    central — o ARCH U+F303 vive lá). Esquerda = só o nome do app focado;
    clock no centro exato (`fixed-center`); áudio/rede só ícone (sem %,
    já era contrato v2.1 — agora congelado).
  - **Dock com PINS de ÍCONE REAL (spec: "ícones visíveis no centro mesmo
    com app fechado; Brave fixado no centro")**: os launchers term/files/web
    viraram módulos `image` do waybar 0.15 (pesquisa: o custom module só
    ganha `image-path`/`image-name` no master pós-0.15 — PR #5069). PNGs
    96px do overlay em `/usr/share/pixmaps/elite/`: Papirus rasterizado
    (terminal/files) + **logo OFICIAL do Brave Origin** (product_logo do
    zip). Tooltip = 2ª linha do exec (man waybar-image). Hover = pílula
    surface0 (pixbuf não escala por CSS — documentado). Botão editor saiu
    junto com o helix.
  - **Lock screen — A ESTRELA DA v1.5**: swaylock (tela BRANCA estática)
    → **hyprlock** (pesquisa: roda no labwc via ext-session-lock-v1 —
    labwc.github.io/integration + hyprlock #607/#211 + labwc #3672; cobre
    11/11 itens da spec nativamente vs ~5/11 do swaylock-effects mortie,
    abandonado desde 2023). `~/.config/hypr/hyprlock.conf`: fundo =
    SCREENSHOT + blur 3 passes + dim (brightness .35) + noise; relógio 96pt
    topo-centro + data; **avatar circular com borda mauve** (PNG próprio em
    pixmaps/elite/ + `~/.face.icon` p/ login managers) + nome do usuário;
    campo de senha SEMPRE visível com borda mauve, placeholder "Digite a
    senha para desbloquear" em itálico mauve, **asteriscos** ao digitar,
    "Validando…" âmbar (check), "Senha Incorreta" vermelho (fail). Idle:
    swayidle 10min → hyprlock · 15min → **DPMS wlopm** (receita canônica da
    wiki labwc; wlr-randr --off re-arranja views) · before-sleep → lock.
    craft-lock/craft-logout roteiam pro hyprlock.
  - **Tom amarelado — CAUSA-RAIZ CONFIRMADA EM CÓDIGO**: `wlsunset -t 4000
    -T 6500` no autostart (filtro noturno SEM coordenadas → horário fixo
    default → 4000K forte). wlsunset REMOVIDO do autostart E do packages
    (a paleta Mocha já é fria/neutra; night light = escolha pós-install).
  - Suíte: 863 → **927 peças GO** (64 contratos v1.5: hyprlock item a
    item, foot.ini schema, pins image, Thunar FM, gufw/ufw fora, keyring
    E2b, ARCH extinto da menu bar, wlsunset extinto).

- **v1.4 (branch feat/v1.4-origin-polish)** — **BRAVE ORIGIN + ORGANIZAÇÃO
  DO RICE** (burn test da v1.3 AO VIVO no rig do dono — 3 fotos + mensagem
  de voz, 2026-10-22: *"invés do Brave ser o Brave Origin"*, *"a dock
  sumiu"*, *"ícones sobrepostos, ui/UX não responsiva"*, *"remover as
  categorias e os botões debaixo"*, *"um só ícone de conectividade"*,
  *"esse tipo de erro não pode existir"*). Cada item abaixo responde a uma
  diretrize literal do dono.
  - **Navegador = BRAVE ORIGIN (pacote, não tema)**: o produto oficial
    `brave-origin-*.zip` das releases da Brave (1ª classe: linux amd64/
    arm64 + darwin; profile próprio `BraveSoftware/Brave-Origin`) substitui
    o `brave-bin` do AUR. Empacotado no build com versão **PINADA 1.98.60**
    + sha256 verificado (determinismo — o AUR nem é mais consultado p/
    navegador). **Zero regressão**: launcher `/usr/bin/brave` lendo
    `brave-flags.conf` (padrão chromium-flags), desktop
    `brave-browser.desktop` (contrato do mimeapps.list do skel e do app_id
    do taskbar — `StartupWMClass=brave-browser` confirmado NO BINÁRIO),
    sandbox suid, ícones hicolor do `product_logo`. `Name=Brave Origin`.
  - **Dock SEMPRE VISÍVEL** (a "dock sumiu" do burn test): o auto-hide
    v1.1 (`margin-bottom: -52px` — sobrava um talho de 10px com metade dos
    ícones CORTADOS na base: os "ícones sobrepostos") é EXTINTO. A pílula
    flutua 8px acima da base, sempre (iOS/macOS); zoom hover 30→36px
    (magnificação perceptível — "estilo iOS, aumentam quando passa").
  - **Drawer LIMPO**: `-nocats` (flag oficial do upstream — a barra de
    categorias nem nasce; "deixa o usuário criar o próprio sistema") e
    flags `-pb*` extintas (a barra de sessão da base — travar/desligar/
    reiniciar — não existe mais: sessão mora SÓ na menu bar).
  - **ARCH no canto esquerdo da menu bar** (`custom/menu`, U+F303 em
    MAUVE, clique = Launchpad): a instrução que os resets de sandbox tinham
    apagado — a "maçã" do macOS da Elite.
  - **Conectividade = UM ícone**: o módulo network abre o **craft-connect**
    (novo): dropdown Redes→impala · Bluetooth→bluetui — cabo, Wi-Fi e
    Bluetooth num só lugar. O café (idle inhibitor) fica INVISÍVEL quando
    desativado (CSS v1.4) — fim dos "dois ícones de rede" do burn test.
  - **Sessão com TOGGLE** (o bug do burn test: apertar ⏻ de novo empilhava
    outro fuzzel na frente do desktop e nada fechava): `craft-power`
    detecta o menu aberto (`--prompt=Sessão`) e a 2ª pressão FECHA.
    Fallback labnag idem.
  - **Fixar apps na dock, mouse-first** ("tentei fixar e não consigo"):
    novo **craft-pin-pick** — clique-direito no desktop → "Fixar app na
    dock…" → lista os .desktop instalados → pinta o botão no DNA visual da
    dock (glyph+cor mapeados por app, `printf '\uXXXX'` à prova de
    corrupção). O clique-direito do drawer segue pinando no PRÓPRIO drawer
    (comportamento upstream), agora sem ambiguidade.
  - **Suíte**: 857 peças GO (19 novos contratos v1.4; contratos v1.1/v2.1
    superseded reescritos — auto-hide, power bar, impala-direto, logo
    esquerdo — com a razão da troca documentada em cada).

- **v1.3 (branch feat/v1.3-amoled-rice)** — **AMOLED RICE: preto REAL em
  toda superfície + rodapé do Launchpad extinto + logo do Arch na dock**
  (2ª rodada de diretrizes do dono: "rodapé do launcher", "preto puro
  AMOLED", "logo do Arch no drawer"). O conceito: *"Mocha com o backlight
  desligado"* — a escada de superfícies desce ao preto REAL `#000000`
  (pixels desligados no painel OLED), acentos e textos Catppuccin intactos:
  só o CHROME escurece, o colorido continua doce. GTK apps permanecem
  Catppuccin Mocha por trás do chrome preto — *"macOS style"*: a janela
  entrega a cor, o desktop entrega o preto.
  - **Escada AMOLED** (nos 4 CSS + themerc + fuzzel + foot): `base`
    `#000000` · `crust #050508` · `mantle #0a0a12` · `surface0 #16161f` ·
    `surface1 #22222e` · `surface2 #2e2e3d` — anti-regressão por contrato
    (qualquer `1e1e2e`/`11111b` de volta = falha).
  - **Rodapé do nwg-drawer MORTO**: o upstream gera o "N entries (+M
    hidden)" na base (`#status-label`/`#status-line-wrapper` — confirmado
    no binário 0.7.5 do [extra]). Sem fork: o par é morto por CSS
    (`opacity: 0` + `font-size: 1px` + colapso de margens) — reversível.
  - **Logo do ARCH no drawer da dock**: glifo U+F303
    (`nf-linux-archlinux`, presente no cmap do JetBrainsMono NF do
    archcraft-fonts 2.0) em **MAUVE** — a identidade do rice. Brave segue
    com o escudo U+F132 em **PEACH** — cor de marca. Cores SEMÂNTICAS por
    contrato, não acidente.
  - **Terminal riceado (NOVO `foot.ini`)**: o foot nunca teve config na ISO
    (defaults embutidos) — agora é superfície do rice: bg `#000000`, 16
    tons Mocha, cursor e seleção MAUVE, `pad 10x10`, JBM NF 10.5.
  - **Wallpaper AMOLED de verdade (4K, PNG lossless)**: wallpaper REAL da
    internet (fractal de luz mauve/rosa — 3840×2160) pós-processado para
    o conceito: black-point por luminância com ombro (K=10/S=64, croma
    preservado — o glow L≥64 fica byte-idêntico) e **PNG lossless**, pois
    JPEG re-quantiza cada bloco 8×8 e não entrega preto exato (0 px em
    8,3M no arquivo original). Resultado: **62% dos pixels são `(0,0,0)`
    EXATOS** — fisicamente desligados no painel (conferido por 2 métodos
    independentes: numpy e contagem PIL, 62.22% ambos) — e a dock flutua
    sobre preto de verdade. Contratos medem os BYTES: largura 3840,
    **≥40% de preto PURO contado pixel a pixel** (histogram por canal
    superestima — 33,1% de G==0 sem um único preto no arquivo original),
    luma média ≤30. Fallback do swaybg desce a `#000000`.
  - **Contrato de INI válido no fuzzel**: o arquivo é PARSEADO de
    verdade (configparser, seções `main`+`colors`) e o cabeçalho de
    seção nunca pode regredir — um fuzzel que não parseia cai no visual
    default e o rice morre no launcher.
  - **+64 contratos** na suíte (774 → **838 peças**, GO local com fase 5
    completa): escada idêntica
    nos 4 CSS, acentos intactos, cores semânticas de marca, glifo Arch,
    rodapé morto, foot.ini, wallpaper medido em BYTES (resolução, % preto
    puro, luma), INI do fuzzel parseado, anti-regressões em toda linha.

- **v1.2 (branch feat/desktop-v2.1)** — **BURN TEST DO DONO (rig B):
  forense completa da ISO v1.1 e a cura caso a caso**. O dono bootou a
  v1.1 no Elite B (5600+RX 7600) e reportou 4 screenshots + áudio. Cada
  sintoma virou causa-raiz, fix e contrato:
  - **Calamares TRAVOU no rig** ("The following modules could not be
    loaded: shellprocess@btrfs"): o heredoc EOSB do elite-customize
    reescreve o `shellprocess_btrfs.conf` — e 4 `printf` tinham o `\n`
    partido em quebra de linha REAL (a continuação caía na **coluna 0**,
    terminando o block scalar `>` do YAML no meio do comando → parse
    error → módulo recusado). O CI nunca viu: o gate verify-install
    **simula** os passos do Calamares com rsync/cp/mkinitcpio e só
    **grepa** padrões no .conf — nunca o parseia. Fix: printfs em linha
    única com `\n` literal (heredoc citado preserva o backslash). Gates
    novos: suíte extrai o heredoc EXATO e o parseia com PyYAML (+sh -n em
    cada command); o verify-install ganhou a etapa [1b/8] que parseia
    TODOS os /etc/calamares/*.conf como YAML e resolve instâncias da
    sequência. Bug introduzido no commit do MEGA PROMPT (v1.0.4 limpa).
  - **Dock INVISÍVEL**: 7 de 8 botões com `"format": ""` VAZIO (glifos
    perdidos na escrita dos configs) — o dono viu "uma pílula com um
    ícone só". E esse ícone era o **glifo do FIREFOX (U+F0239) no botão
    do BRAVE** ("achei ruim, o ícone do Firefox sendo que o navegador é
    Brave"). Fix radical: TODOS os glifos como **escapes JSON `\uXXXX`**
    (ASCII puro, à prova de corrupção de encoding) — todos verificados no
    cmap do Symbols Nerd Font / JetBrainsMono NF (archcraft-fonts 2.0).
    Brave agora com o **escudo U+F132** (a marca do Brave). Sem escapes
    de 5+ hex (SMP trap: `\uf0200` parseia como U+F020+dígito).
  - **CSS pedindo família inexistente**: "JetBrainsMono Nerd Font" não
    existe no archcraft-fonts 2.0 (a real: **"JetBrainsMono NF"**) —
    glifos só renderizavam por fallback do fontconfig. Corrigido nos 2
    CSS do waybar + fuzzel.ini (que também pedia weight=medium — só há
    Regular/Bold/Italic).
  - **Desktop v2.1 (as diretrizes do dono, uma a uma)**: relógio no
    CENTRO; logo do canto esquerdo REMOVIDO (launcher = botão grade da
    dock); áudio SÓ ÍCONE (o "40%" ia embora — mudo fica vermelho via
    CSS .muted); **lock/power saem da dock** → botão ⏻ no canto direito
    da barra abre o **craft-power v2: dropdown fuzzel --dmenu ancorado
    top-right** (Travar/Sair/Suspender/Reiniciar/Desligar; fallback
    labnag preservado); dock = **um grupo central único** (Launchpad +
    fixados + separador 1px + janelas abertas — modelo macOS), sem nada
    nas laterais; craft-pin insere os pins do usuário **antes do
    separador** (junto aos fixos).
  - **Menu de apps limpo**: overrides .desktop em
    `/usr/local/share/applications` (precedência XDG, sobrevive a
    updates): `foot-client`/`foot-server` NoDisplay (fim da triplicação
    Foot), `foot` com Icon=utilities-terminal (fim do placeholder roxo
    na taskbar — Papirus pode não ter foot.svg), `xgps`/`xgpsspeed`
    NoDisplay (GPS num desktop gaming?), `abif` (instalador CLI)
    NoDisplay, e **`calamares` com Icon=system-software-install** — o
    "Install Archcraft" tinha Icon=archcraft-green (quebrado → o
    placeholder que o dono viu na dock).
  - **gpsd/xgps/xgpsspeed**: evidência do pacman db da ISO v1.1 (squashfs
    extraído e conferido, hash bit-a-bit): **gpsd é dependência DURA do
    waybar 0.15** (módulo gps compilado — remover à força mataria a libgps
    e a barra não abriria). Cura: overrides NoDisplay de xgps/xgpsspeed
    (o pacote fica p/ satisfazer o waybar, as entradas somem do menu);
    E13 tenta `pacman -Rns` em build — falha segura hoje, cobre o dia em
    que o waybar largar a dep; packages.remove lista gpsd (defensivo).
  - **Thunar TINHA voltado**: o thunar-archive-plugin ficou ATIVO na
    lista upstream e RESSUSCITOU o thunar como dependência (o dono viu
    "Thunar File Manager" no menu — junto vieram libxfce4ui e
    xfce4-about "About Xfce"!). Fix: thunar-archive-plugin entra no
    packages.remove — thunar, libxfce4ui e xfce4-about saem inteiros.
  - **footclient.desktop**: o arquivo real chama `footclient` (sem
    hífen) — override renomeado (o dobro do menu: Foot/Foot Client/
    Foot Server viram UM).
  - **Fonte da forense**: a própria ISO v1.1 do release (2.9GB baixada,
    sha256 confere: f6c8aba9…) — airootfs.sfs extraído com pycdlib +
    unsquashfs 4.6.1 (deb extraído sem root); pacman db lido
    (1091 pacotes, reverse-deps cruzados); pacotes do repo Archcraft
    abertos (archcraft-fonts 2.0 — cmaps inspecionados com fontTools;
    calamares 3.4.2 — sem schema p/ shellprocess, o parse YAML é o
    gate; calamares-config 5.0 — settings.conf/instances íntegros: o
    bug era NOSSO heredoc); + screenshots do dono analisados por VLM e
    mockup HTML 1:1 (fontes reais, paleta exata, wallpaper da ISO)
    iterado até aprovação visual. O YAML quebrado foi confirmado
    VERBATIM no shellprocess_btrfs.conf da ISO real.

- **v1.1 (branch feat/v1.1-modern-stack)** — **MEGA PROMPT: modernização,
  purificação e dual-rig de verdade**:
  - **App-stack 100% moderna e Wayland-native** (diretriz do dono):
    firefox→`brave-bin` (flags Wayland/Vulkan/zero-copy no skel
    `.config/brave-flags.conf`), thunar+file-roller→`yazi`+`7zip`,
    mousepad+vim→`helix` (`catppuccin_mocha`), zathura→`papers`,
    pavucontrol→`pwvucontrol`, blueman→`bluetui` (novo bind W-S-b),
    nm-applet→`impala` (W-n). `brave-bin`/`pwvucontrol` via **estágio AUR
    do build** (aur_build → [elite-local], 2 tentativas, fail-loud).
    xgps/xgpsspeed registrados no remove (contrato; não existiam).
  - **KERNEL ÚNICO**: `linux`/`linux-headers` saem da ISO. A entrada
    NVIDIA do live usava o kernel stock (nvidia-open pré-compilado só
    existia p/ ele) — substituída pelo **nvidia-open-dkms PRÉ-COMPILADO
    contra o BORE**: o pacstrap instala, o hook do dkms compila, o **E11**
    regenera o initramfs do live com hook kms (o hook 90-mkinitcpio-install
    roda ANTES do hook dkms — ordem alfabética — a 1ª geração sairia sem
    nvidia). Resultado: UMA initramfs dá early-KMS nos DOIS rigs (o módulo
    do vendor ausente apenas não binda). O unpackfs leva módulo+fonte+
    toolchain p/ o alvo: **kernel update no sistema instalado reconstrói
    o driver sozinho, offline**. E5b remove o módulo initcpio stock da
    sequência (kernel ausente = abort de instalação); E5a substitui a
    entrada vmlinuz-linux do unpackfs pela do BORE; E6b aposentado.
  - **Menu de boot limpo**: 3 entradas (AMD default · NVIDIA · nomodeset
    rescue), TODAS no BORE, **copy-to-RAM no default e na NVIDIA** (o live
    inteiro na RAM — leitura sequencial, USB lento voa; exige ≥8GB, rescue
    fica copytoram=n p/ máquina pequena). Saem: OpenSource (02), a 05 Copy
    to RAM (default agora É), e qualquer referência ao kernel stock
    (guarda de sanidade no apply-overlay). QEMU dos gates: -m 7168.
  - **Especialização por GPU NA INSTALAÇÃO** (E10 v1.1): detector de
    vendor via /sys/class/drm (0x10de/0x1002) no shellprocess_btrfs —
    AMD: remove nvidia-open-dkms+nvidia-utils+ módulos do ALVO +
    MODULES=(amdgpu) + ppfeaturemask no GRUB; NVIDIA: MODULES=(nvidia*)
    + modeset/fbdev no GRUB + modprobe.d. Cada rig nasce com o driver do
    SEU hardware — zero contaminação cruzada.
  - **elite-tune v4.6**: firstboot detecta o dkms pré-compilado
    (NV_PREBUILT) → rig NVIDIA da ISO instala NADA no 1º boot (offline
    total, marker de primeira passada); online vira fallback p/ sistema
    não-ISO. gpu_cleanup_foreign varre também nvidia-open-dkms + .ko.
    **BBR+fq** ("internet rápida"): sysctl.d 99-elite-net +
    modules-load tcp_bbr, com guard no firstboot (kernel sem bbr →
    remove as linhas em vez de reclamar no boot p/ sempre).
  - **E12**: /etc/environment EDITOR=helix BROWSER=brave TERMINAL=foot
    (o TERMINAL=alacritty era stale desde a v1.0.3).
  - **diag-install (gate de install) v1.1**: pré-flight exige os .ko do
    dkms (E11) e o preset stock AUSENTE; [6b/8] roda o detector de vendor
    (QEMU: unknown = não-op seguro) + 4 contratos do per-rig; [7/8] só o
    initcpio do BORE; artifact gpu-detect.txt.
  - **FIX build #48 — presets órfãos do kernel stock** (forense: a ISO
    construiu, bootou no QEMU live, mas o gate `verify-install` derrubou
    a release no pré-flight com `✖ preset stock PRESENTE`): o upstream
    entrega `/etc/mkinitcpio.d/{linux,linux-nvidia}.preset` como
    **arquivos estáticos do profile** (não vêm de pacote — o
    mkarchcraftiso copia o airootfs ANTES do pacstrap e o hook
    90-mkinitcpio-install itera TODOS os presets no fim da transação).
    Com o kernel stock comentado, os arquivos viraram órfãos com efeito
    duplo: no build o hook morre em `Invalid option -k -- '/boot/
    vmlinuz-linux' must be readable` (erro tolerado — ruído no log) e o
    órfão segue pro squashfs → unpackfs → **sistema instalado**. Novo
    **[6.3] do apply-overlay** deleta `linux.preset`, `linux-nvidia
    .preset` e `archiso-nvidia.conf` (perdeu o único consumidor) do
    profile; `archiso.conf` fica (1ª geração do initramfs live do BORE;
    o E11 o recria e apaga o conf.d inteiro no final). Gate ganhou os
    contratos espelhados: nvidia-preset ausente + conf.d sem drops do
    live (o drop-in archiso venceria o ALL_config do initcpio@elite no
    alvo). Fixture do upstream sintético agora reproduz os 4 arquivos
    VERBATIM — a suíte rodaria verde sem ver o bug (o fixture antigo não
    os tinha).
  - **FIX build #49 — ELITE-BUMP gerava pkgrel inválido** (forense: a ISO
    nem chegou a ser construída; preflight abortou por design após 6
    rounds com `libyuv`/`vid.stab` 404 nos 2 mirrors CachyOS — skew
    ROTACIONA, não é o mesmo pacote da #47): o repack da baseline fazia
    `newrel="${rel_quebrada}.1"` → pkgrel `1.1.1`/`3.1.1` com 3
    componentes — **makepkg rejeita** (`pkgrel must be of the form
    'integer[.integer]', not 1.1.1`, visto no log da #49) → caía no cp
    clássico de baseline MAIS VELHA, que não satisfaz o resolve (pacman
    prefere a versão quebrada anunciada) → rounds eternos → abort. O
    ELITE-BUMP nunca tinha rodado de verdade (na #48 o mirror já estava
    sadio — o caminho nem executou). Fix: `newrel = major da quebrada + 1`
    (`1.1`→`2`, `3.1`→`4` — `vercmp('2','1.1')>0`, formato sempre
    válido); guard p/ rel exótica (cp clássico honesto, sem aritmética
    cega); log do gêmeo não mente mais o mirror ("us" fixo → host real).
    Suíte: seção 3.L — a função REAL extraída por profundidade de chaves
    (awk; o sed `^}$` cortava no `}` do package() do heredoc), roda em
    `unshare -rm` + tmpfs em /var com mocks de vercmp/bsdtar/runuser e
    um makepkg-mock que valida pkgrel com a MESMA regra do real — 14
    peças cobrindo #47, #49, caminho clássico e rel exótica.
  - **FIX build #50 — a "baseline" era o pacote errado** (forense: o
    ELITE-BUMP rodou de verdade pela 1ª vez e expôs 2 bugs latentes do
    preflight): ① `pacman -Sp | head -1` pegava a URL da PRIMEIRA
    DEPENDÊNCIA da transação (o local db vazio resolve tudo: tzdata,
    glibc…) — a "baseline" de libyuv baixada era o pacote **tzdata
    inteiro**; ② o download ia p/ `/tmp/elite-baseline.pkg.tar.zst`
    (nome genérico) — o parse de versão da função lê `${basepkg##*/}`,
    então o repack nascia `libyuv-elite-2` com **payload de tzdata** →
    preflight "fechava" resolvendo p/ o elite-local furado → pacstrap
    offline instalava → `exists in both 'tzdata' and 'libyuv'` →
    abort nas 2 tentativas. Fixes: fu filtrado por PREFIXO do nome do
    alvo (`awk -F/ index($NF, "<base>-")==1` — string fixa, nomes com
    ponto/plus como vid.stab); download p/
    `/tmp/elite-baseline/<nome-real>.pkg.tar.zst` (versão preservada
    pro parse); `options=(!debug)` no PKGBUILD do repack (o makepkg do
    container gerava um `-debug` espúrio no elite-local). +3 contratos
    estáticos na suíte.
  - **FIX build #51 — o preset órfão RESSUCITA no build** (forense: a ISO
    construiu E o boot live passou no QEMU, mas o verify-install viu o
    `linux.preset` de novo no squashfs): o `customize_airootfs.sh`
    upstream tem um bloco "Fix Initrd Generation in Installed System"
    que faz `cat > /etc/mkinitcpio.d/linux.preset`
    **incondicionalmente dentro do chroot** — o [6.3] do overlay apaga
    o arquivo ESTÁTICO do profile, mas este `cat` o recria na hora do
    build (no upstream faz sentido: lá o kernel stock existe; aqui é
    órfão). Como o fragmento Elite é ANEXADO ao final do customize, o
    **E6 agora o remove de novo** (`rm -f /etc/mkinitcpio.d/linux
    .preset`) — kernel único de verdade, nas DUAS camadas. Fixture
    reproduz o bloco de regeneração VERBATIM + contratos de presença e
    ORDEM (rm depois do cat). Suíte: 705 peças, 0 falhas, GO.
  - **FIX build #52 — o GATE testava a ISO ERRADA (v1.0.4)** (forense
    completa; a ISO v1.1 construiu, bootou no QEMU live [verify ✓] e o
    E6 matou o preset — mas o verify-install reprovou DE NOVO): o log do
    gate entregou a linha fatal — `→ run_id não informado; usando a mais
    recente bem-sucedida: 39612464434` = **Build #45, a ISO v1.0.4**
    (branch v1.0.4, sha 870eff0). O passo de download do diag-install
    confiava em `GITHUB_EVENT_NAME == workflow_call`, que **nunca era
    verdade**: a variável de ambiente padrão reflete o evento da RUN
    (push/dispatch/tag), não o tipo de chamada do workflow —
    `workflow_call` seta o CONTEXTO `github.event_name`, não o env. Com
    o branch morto e o `workflow_call:` sem inputs declarados, o gate
    caía no fallback "última bem-sucedida" desde a #48 — **5 builds
    reprovadas por um gate que nunca viu a ISO v1.1**: o `linux.preset`
    da v1.0.4 é legítimo (kernel duplo daquela era), então o contrato
    kernel-único falhava eternamente num produto são. As forenses #48
    ([6.3] presets estáticos) e #51 (E6 rm do ressuscitado) eram higiene
    REAL do kernel-único — necessárias, mas o bloqueio era o gate cego.
    Fix: `build.yml` passa `run_id: ${{ github.run_id }}` ao
    `verify-install`; `workflow_call:` declara os inputs; o download vira
    **tag > run_id > fallback consciente** (input explícito = fonte da
    verdade, zero dependência de env de evento). +5 contratos na suíte
    (run corrente passada, download pelo input, env de evento ausente do
    diag-install, precedência tag>run_id, inputs declarados).
  - **Rice: dock AUTO-OCULTANTE + craft-pin (fixar apps)**: a dock pílula
    agora estilo COSMIC — `exclusive: false` (janelas usam a base da tela)
    + CSS `margin-bottom: -52px` com reveal no hover (cubic-bezier 0.38s,
    zoom de glyphs). **`craft-pin`**: fixar apps do usuário na dock sem
    editar JSON à mão — `craft-pin add steam '' Steam steam green` insere
    1 linha JSONC na seção `PINS` do config.dock + entrada no
    `modules-left` + bloco CSS autocontido (mesmo DNA visual dos fixos);
    vírgulas sempre corretas (parse JSON como juiz), backup `.bak.<ts>` +
    `restore`, reload via SIGUSR2 (man 5 waybar), auto-cura de skel antigo
    sem a seção. Skel sai de fábrica com ZERO pins (launchers fixos do
    skel continuam nascendo na ISO). Limite documentado: wlr/taskbar não
    une pin+running (app fixado rodando = ícone extra no centro).
  - **Suíte**: 460 → **705 peças, 0 falhas, GO** (contratos v1.1: pacotes,
    menu de boot, E5a/E5b/E10/E11/E12, firstboot NV_PREBUILT/BBR on/off,
    brave-flags, mimeapps, yazi/helix, autostart sem applets GTK3,
    craft-pin, presets órfãos do kernel stock — fixture upstream agora
    reproduz os arquivos estáticos do mkinitcpio.d/conf.d VERBATIM — e
    ELITE-BUMP funcional com makepkg-mock validando pkgrel).

- **v1.0.5 (branch fix/estabilidade-gates)** — **GATES DE VERDADE + FIRSTBOOT
  ANTI-BRICK** (auditoria completa das runs de Actions + logs de falha):
  - **`diag-install` virou gate obrigatório de release** (`workflow_call` —
    job `verify-install` no build.yml; release agora exige `needs:
    [build, verify, verify-install]`). O teste de instalação existia mas era
    manual: o bug do rig B teria sido pego ANTES da v1.0.x sair se já
    estivesse na cadeia.
  - **fix do falso negativo do gate de install**: o grep das entradas do
    grub.cfg usava espaço literal (`'(linux|initrd) '`) — grub.cfg usa TAB;
    devolvia vazio e a run morria com o passo verde de verdade (prova:
    artifacts da run #2 da branch diag-install — `grub-mkconfig.log` com
    "Found linux image", `grub-entries.txt` vazio). Agora `[[:space:]]`.
  - **fix do gate de verify calado**: `set -e` + grep solto abortava o
    script ANTES do `chk` imprimir o diagnóstico — as builds #42/#43
    falharam sem uma linha de explicação. Agora `set +e` + `exit $FAIL`.
  - **fix unsquashfs sem sudo** (merge da branch diag-install — xattrs
    `security.capability` exigem root, exit 2 na run #1).
  - **elite-tune v4.5 — firstboot NVIDIA anti-brick**: a ordem antiga era
    `-R nvidia-open` → `-S nvidia-open-dkms`; sem rede no 1º boot o rig
    ficava **sem driver NENHUM** e o marker `firstboot-done` (escrito
    incondicionalmente) sepultava o retry. Agora: `-S` primeiro (`pacman_s`,
    dry-aware), `-R` só após sucesso; sem rede → driver preservado, marker
    não escrito, unit re-tenta no próximo boot, wall honesto ("pendente").
    Novo cenário na suíte: Blackwell + pacman recusando tudo.
  - **docs sincronizadas**: README (zram = min(RAM, 8GB), E0–E10, cadeia de
    gates), SCRIPTS.md (v4.5, E8–E10), craft-bat (bind fantasma W-S-b).
  - **scripts/qemu-boot-test.sh**: loop local rápido — boota a ISO com a
    cmdline REAL extraída dela (KVM se disponível; ~1 min vs ~55 min de
    TCG no CI) p/ iterar sem esperar runner.

- **v1.0.4 (main)** — **FIX DO BOOT DO SISTEMA INSTALADO** (bug real do
  rig B: GRUB `premature end of file /boot/vmlinuz-linux-cachyos-bore` →
  `you need to load the kernel first`): o install do Archcraft é
  **unpackfs** (cópia do live pro alvo) e em btrfs arquivos grandes chegam
  truncados — o upstream já tem workaround (`shellprocess@btrfs`) que
  **recopia só o vmlinuz-linux STOCK**; como a Elite boota o BORE por
  default, o kernel do BORE ficava truncado. Pior: o initramfs do BORE
  copiado era o do LIVE (hooks archiso). **[E10]** estende o workaround
  para **TODOS os vmlinuz-\*** do pendrive + **regenera o initramfs do
  BORE no alvo** (`arch-chroot mkinitcpio -p linux-cachyos-bore`, hooks
  de sistema). **DESKTOP v2 · macOS-style, mouse-first** (diretriz do
  dono pós-teste no hardware: "labwc tá muito ruim/seco, quero interface
  com barra tipo macOS e mais utilizável — não sou muito de atalho").
  **RICE PRÓPRIO** (fim do visual "cru": o `OB-Catppuccin-Mocha` citado
  desde o cockpit **NUNCA EXISTIU** — tema fantasma; labwc caía no tema
  default cinza): **themerc-override** próprio (labwc-theme(5)) com
  traffic-lights Mocha, **borda de janela ativa mauve**, titlebar
  centralizada, **sombras grandes 60/40** (receita hakuspace), menu/OSD
  coerentes — receita sintetizada dos melhores rices labwc públicos
  (hakuspace 272★, Speyll, modern-labwc 143★, dux-shell 8.4k★, themercs
  Catppuccin reais); **tema GTK Catppuccin Mocha OFICIAL**
  (`catppuccin-gtk-theme-mocha`, repo [archcraft], variante
  Standard-**Mauve**-Dark = acento do rice) + **cursor Bibata**
  (`archcraft-cursor-bibata`) + JetBrainsMono Nerd Font (já vinha do
  archcraft-fonts); **wallpaper REAL da internet** (dark-waves, coleção
  walls-catppuccin-mocha 2.9k★ — dominante #1d1f2d ≈ base Mocha; o
  AI-generated foi DESCARTADO a pedido do dono):
  **menu bar** no topo (waybar `config.top`: logo→Launchpad, nome da janela
  focada, música/MPRIS, rede→`nm-connection-editor`, volume→`pavucontrol`,
  tray, relógio→SwayNC, power) + **DOCK** flutuante na base (waybar
  `config.dock`: Launchpad, launchers fixos — terminal/arquivos/navegador/
  editor/screenshot — e **janelas abertas com ícones reais** via
  `wlr/taskbar`/foreign-toplevel, lock e power); **Launchpad** =
  `nwg-drawer` (`craft-drawer`: grade full-screen com busca, categorias e
  barra de sessão); **power mouse-first** = `craft-power` (labnag, o nag
  bar nativo do labwc — zero dependências novas); **ícones Papirus-Dark**
  no GTK3/4 (dock/Launchpad/apps); menu raiz ganha Aplicativos/Reboot/
  Desligar. Polish ui-ux-pro-max: matriz de estados completa (hover+
  `:active`+transition em tudo), alpha do dock 0.85 (contraste composto
  sobre wallpaper), drawer.css com tokens `@define-color`, categoria
  ativa com fundo (estado ≠ só cor). A rota wlogout foi descartada (**saiu
  dos repos oficiais**); nwg-dock também (task buttons exigem IPC do sway
  — inexistente no labwc; o waybar-dock cobre via protocolo). Coerência de
  snapshots: `btrfs-assistant` (stock) sai — é GUI do **snapper**, que não
  vem na ISO (meia-ferramenta) e duplicaria a estratégia do **Timeshift**
  (`craft-rollback` + `grub-btrfs`). Rota snapper = opcional, documentada
  no cockpit dia-1. Acompanha o **cockpit v1.4.0**: dia-1 alinhado à ISO
  (só o stack especializado — launchers, produção de conteúdo, dev,
  ventoinha, Android; mangohud/gamemode/gamescope/pavucontrol/
  polkit-gnome/file-roller/gparted/gcc já vêm de fábrica).
  **Entrada de boot "Copy to RAM"** nos 3 bootloaders (sdboot/syslinux/grub
  + loopback do Ventoy): `copytoram=y` — em pendrive lento (USB 2.0/Ventoy)
  o live padrão lê tudo do USB e serviços Type=notify escalam os timeouts;
  com a entrada RAM o airootfs é copiado no início (leitura sequencial,
  rápida) e o live voa. Requer ~8GB de RAM.
  **FIX DEFINITIVO DO FREEZE DO LIVE [6.2]**: `systemd.default_timeout_
  start_sec=90 systemd.default_timeout_stop_sec=90` no cmdline de **TODAS**
  as entradas dos 3 bootloaders. Fechamento do ciclo diag-boot3: o drop-in
  `/etc/systemd/system.conf.d/00-elite-timeout.conf` (90s, v1.0.3) cobre o
  sistema **instalado**, mas no **live** o PID-1 nasce no initramfs e, após
  o `switch_root`, **não reavalia drop-ins de `/etc`** — os jobs seguem com
  o `DefaultTimeoutStartSec=15s` que o `cachyos-settings` põe em
  `/usr/lib/systemd/system.conf.d/00-timeout.conf` (comprovado no serial:
  `Resource Manager (4s / 15s)` nas builds v1.0.3 **e** v1.0.4). Prova A/B
  local (QEMU TCG idêntico ao gate, ISO da run #42): SEM o param =
  `systemd-nsresourced` em restart-loop eterno (169 falhas/55min, 19s CPU
  por tentativa) + `systemd-tmpfiles-setup` travado 28min + boot nunca
  completa → gate #42 vermelho; COM o param = **0** falhas de nsresourced,
  tmpfiles completa, boot chega à fase final (~5min) → gate verde. A linha
  de comando do kernel é a única precedência que o PID-1 do live respeita
  sempre. Kernel-agnóstico (vale p/ BORE, stock e nvidia).
  **FIX DO GATE `verify` (build #43 vermelha)**: o gate boota com
  `-kernel/-append` direto e o `-append` era **hardcoded, sem o fix [6.2]**
  — a #43 testou uma cmdline que nenhum usuário boota (timeouts 15s de
  volta → nsresourced em loop, 153 falhas, SDDM só aos 56min, gate morto).
  O gate agora extrai o cmdline **REAL** da entrada default do syslinux da
  própria ISO (só observabilidade muda: sem quiet/splash, loglevel=7,
  console=ttyS0) e ganhou **check de regressão**: entrada sem
  `systemd.default_timeout_start_sec=90` = gate vermelho na hora.
- **v1.0.3** — sessão **ÚNICA labwc (Wayland)** com o rice Catppuccin Mocha
  (Waybar/SwayNC/Fuzzel/foot + helpers `craft-*` + fastfetch);
  **Openbox/BSPWM + satélites X11 removidos** (zero duplicação: um WM, um
  terminal, uma barra, um launcher — música de exemplo fora, a barra toca a
  SUA música via MPRIS); fix 203/EXEC dos binários no live (0755 no
  `file_permissions`); `Slice=` no fg-booster; Calamares apontado p/ labwc;
  documentado o requisito **x86-64-v3** (ISO inteira, não só o kernel);
  **curadoria "brabos 2026"**: ~30 best-in-class de uso geral entram
  (zathura/qalculate/file-roller/mousepad/nwg-look/yazi + CLI rust +
  satélites labwc: swayidle/udiskie/wlsunset/cliphist), ~60 saem
  (email-like/gravador/geany/ranger/oh-my-zsh/legado) — skel `.zshrc`
  próprio (plugins standalone + starship).
- **v1.0.2** — primeira pública (kernel BORE v3 + engine CachyOS + Vulkan + debloat).

## ➕ Adicionados (`elite/packages.add`)

| Pacote | Por quê |
|---|---|
| `linux-cachyos-bore` + `-headers` | Kernel BORE build x86-64-v3 (patchset CachyOS: latência + throughput). `linux`/`linux-headers` do Arch ficam como fallback e alvo do dkms |
| `cachyos-settings` | sysctl/udev/modprobe/limits de fábrica (70-cachyos-settings.conf; sem pacman fork, sem zram — o nosso `/etc` vence) |
| `cachyos-ananicy-rules` + `ananicy-cpp` | Regras de prioridade dinâmica para jogos/DE |
| `scx-scheds` | **Os binários** sched-ext (`scx_bpfland`, `scx_lavd`, …) — pacote do Arch `extra`; o CachyOS não empacota mais os schedulers |
| `scx-tools` | `scxctl`/`scxtui`/`scx_loader` (troca de scheduler em runtime) |
| `dmemcg-booster` | Tetos de VRAM p/ apps em background (unit `dmemcg-booster-system.service`) |
| `gamemode` + `lib32-gamemode` | Governor/prioridade ao rodar jogos |
| `gamescope` | Compositor micro do Valve (subnativo NIS/FSR p/ VRAM apertada) |
| `mangohud` + `lib32-mangohud` | Overlay de fps/frametime/VRAM (config no skel com VRAM à mostra) |
| `vulkan-radeon` / `vulkan-intel` (+ lib32) | **Vulkan de série** — o upstream só traz mesa; sem isto RADV/ANV não existem |
| `lib32-mesa` | 32-bit GL p/ jogos Proton antigos |
| `nvtop`, `btop` | Monitor de GPU / TUI de sistema |
| `lact` | Controle de GPU (undervolt/OC; ppfeaturemask já desbloqueado no tune AMD) |
| `grub-btrfs`, `timeshift` | Rollback real (btrfs default no installer + grub-btrfsd) |
| `pciutils` | `lspci` para a detecção de hardware do `elite-tune` |
| **v1.0.3** `labwc` | **A sessão default** (Wayland, clone do Openbox em gramática `rc.xml`) — o live autologa e o sistema instalado inicia nela |
| **v1.0.3** `waybar` `swaync` `fuzzel` `foot` | Barra floating pill + central de notificações + launcher + terminal (rice Catppuccin Mocha no skel) |
| **v1.0.3** `swaybg` `swaylock` `wl-clipboard` `grim` `slurp` | Wallpaper (cor sólida Base), bloqueio de tela (W-l/`craft-lock`), clipboard Wayland e screenshots (W-P/`craft-shot`) |
| **v1.0.3** `playerctl` `brightnessctl` `pulsemixer` | Teclas de mídia/brilho e o mixer W-a do `rc.xml` |
| **v1.0.3** `polkit-gnome` | Agente de senha da sessão labwc (o do Archcraft só sobe no Openbox) |
| **v1.0.3** `mpv` `imv` `fastfetch` | Vídeo/imagem minimalistas Wayland + system info (o `craft-hello` usa) |
| **v1.0.4** `nwg-drawer` | O **Launchpad**: grade de apps full-screen com busca, categorias, pin e barra de sessão (`craft-drawer`) — mouse-first (diretriz do dono) |
| **v1.0.4** `papirus-icon-theme` | Ícones de apps em toda parte: dock (waybar `wlr/taskbar`), Launchpad e GTK (skel aponta `Papirus-Dark`) |
| **v1.0.4** `catppuccin-gtk-theme-mocha` | Tema GTK **oficial Catppuccin** (repo [archcraft], 42 variantes) — o skel usa `Catppuccin-Mocha-Standard-Mauve-Dark` (= o acento do rice). Apps GTK nascem Mocha, não Adwaita |
| **v1.0.4** `gtk-engine-murrine` | Engine exigida pelo tema GTK Catppuccin |
| **v1.0.4** `archcraft-cursor-bibata` | Cursor **Bibata** — o cursor dos melhores rices labwc (hakuspace/modern-labwc) |
| **v1.0.3** `mousepad` `zathura`+`-pdf-poppler` `qalculate-gtk` `file-roller` `nwg-look` | **Curadoria brabos 2026** (uso geral de fábrica, GTK3 temável): editor de texto simples (geany→IDE-lite saiu), PDF keyboard-driven (atril saiu), a calculadora "de outro nível" 5.13 (galculator saiu), archives GUI integrado ao Thunar (xarchiver→bug DnD Wayland saiu), aparência GTK no labwc (xfce4-settings saiu) |
| **v1.0.3** `yazi` | FM TUI em rust com previews nativos — substitui ranger+ueberzug+highlight+mc |
| **v1.0.3** `ripgrep` `fd` `fzf` `eza` `bat` `zoxide` `dust` `procs` `sd` `starship` `tealdeer` | CLI modernos (rust) — os "essenciais" do cockpit agora nascem na ISO; o W-f do `rc.xml` já usava eza |
| **v1.0.3** `swayidle` `udiskie` `wlsunset` `cliphist` `libnotify` | Satélites oficiais do labwc: idle→lock automático (10 min), automount USB com notificação, night light e histórico de clipboard (W-v no fuzzel — receita oficial labwc) |
| **v1.0.3** `zsh-autosuggestions` `zsh-syntax-highlighting` | Plugins standalone que substituem o oh-my-zsh inteiro (skel `.zshrc` próprio + starship) |
| **v1.0.3** `xdg-desktop-portal-wlr` | Screenshare/gravação no Wayland (sem isto OBS vê tela preta no labwc) |

## ➖ Removidos (`elite/packages.remove`) — restore: `sudo pacman -S <pkg>`

| Grupo | Pacotes | Por quê sai | Risco |
|---|---|---|---|
| WM Wayland | `archcraft-sway-free` | A edição Sway do Archcraft é OUTRA stack (sway+wlroots próprios); a sessão Wayland da Elite é o **labwc** com configs próprias | quem quiser Sway: `pacman -S archcraft-sway-free` |
| **v1.0.3** Sessões X11 | `archcraft-openbox` `archcraft-bspwm` | **Diretriz do dono: labwc é A sessão** (Wayland, leve, moderna). Temas OB ficam (`archcraft-openbox-themes`) — o labwc lê os mesmos temas | `pacman -S archcraft-openbox` (ou `archcraft-bspwm`) |
| **v1.0.3** Instalador TUI | `archcraft-installer` | Calamares é o instalador da Elite; o TUI tem dep dura de `alacritty` (removido) | `pacman -S archcraft-installer` |
| **v1.0.3** Satélites X11 | `polybar` `tint2` `rofi` `picom` `obmenu-generator` `lead-git` `skippy-xd-git` `plank` `ksuperkey` `wmname` `wmctrl` `nitrogen` `hsetroot` `maim` `slop` `xclip` `betterlockscreen` `i3lock-color` `dunst` `obconf-qt` `light` `archcraft-arandr` `archcraft-randr` `archcraft-dunst-icons` `networkmanager-dmenu-git` | Cada um tem par Wayland na sessão labwc: waybar (barra), fuzzel (launcher), swaybg (wallpaper), grim/slurp (screenshots), wl-clipboard, swaylock, swaync (notificações), brightnessctl (brilho), wdisplays (monitores), blueman/nm-applet (trays) | `pacman -S <pkg>` — o X11 continua utilizável via XWayland |
| **v1.0.3** Terminais | `alacritty` `kitty` `kitty-terminfo` `xfce4-terminal` | **Dedupe de duplicação** (diretriz do áudio): 4 terminais viram 1 — o `foot` dos keybinds do `rc.xml` | `pacman -S alacritty` (ou kitty/xfce4-terminal) |
| **v1.0.3** Música exemplo/console | `archcraft-music` `archcraft-config-music` `mpd` `ncmpcpp` `mpc` `mplayer` | **Diretriz do áudio**: nada de sample music no sistema; a barra/notificações tocam a SUA música (playerctl/MPRIS — YouTube/Spotify/mpv). `mpv` fica p/ arquivos locais | `pacman -S mpd ncmpcpp` (stack console) |
| **v1.0.3** X11 dev/test | `xorg-server-devel` `-src` `-xephyr` `-xnest` `-xvfb` `xorg-docs` `xorg-util-macros` `xorg-bdftopcf` `xorg-fonts-100dpi` `xorg-fonts-75dpi` `xorg-fonts-alias` `xorg-x11perf` | Vieram da expansão do grupo `xorg` no pacstrap CI; dev/test/bitmap-fonts não pertencem a um live de desktop. O `xorg-server` FICA (greeter SDDM x11 + fallback nomodeset) + `xorg-xwayland` | `pacman -S <pkg>` |
| Impressão | `cups` `cups-pdf` `cups-filters` `ghostscript` `gsfonts` `foomatic-db-engine` `foomatic-db` `gutenprint` | ~400 MB instalados com deps | impressora: `pacman -S cups cups-filters gutenprint foomatic-db` + `systemctl enable --now cups` |
| Cloud/VM | `cloud-init` `hyperv` `open-vm-tools` `virtualbox-guest-utils` `qemu-guest-agent` `xf86-input-vmmouse` | daemons de graça em bare-metal; cloud-init ainda atrasava o boot | VM: `pacman -S <guest-tools-do-hypervisor>` |
| Modem/VPN legacy | `modemmanager` `ppp` `pptpclient` `xl2tpd` `wvdial` `linux-atm` `open-iscsi` `openconnect` `vpnc` `networkmanager-{openconnect,pptp,vpnc,sstp,strongswan}` `b43-fwcutter` `broadcom-wl` | PPPoE/dial-up/iSCSI/VPN enterprise; **openvpn fica** | VPN corporativa: `pacman -S networkmanager-<flavor>`; Broadcom WiFi antigo: `pacman -S broadcom-wl` |
| Resgate pesado | `clonezilla` `partclone` `partimage` `fsarchiver` `gpart` `ddrescue` | ~150 MB; testdisk/photorec e gparted ficam | pendrive de resgate dedicado |
| Rede/servidor | `bind` `dnsmasq` `nbd` `nfs-utils` `mkinitcpio-nfs-utils` `darkhttpd` `lftp` `lynx` `irssi` `nmap` `ldns` `sequoia-sq` `openpgp-card-tools` `pcsclite` | servidor DNS/DHCP/PXE/IRC/smartcard num desktop gamer | `pacman -S <pkg>` |
| FS exóticos | `bcachefs-tools` `jfsutils` `nilfs-utils` `udftools` `refind` | JFS/NilFS/UDF/CoW experimental/second bootloader | `pacman -S <pkg>` |
| Fontes | `noto-fonts-cjk` | ~90 MB de CJK | leitura/jogos CJK: `pacman -S noto-fonts-cjk` |
| Initramfs | `mkinitcpio-firmware` | duplicava firmware dentro de cada initramfs (×2 kernels no ISO) | nenhum — hook `kms` já embute o necessário |
| Console/access. | `brltty` `gpm` | braille/mouse de console | `pacman -S <pkg>` |
| Instalador TUI | `archinstall` | redundante com Calamares + ABIF | `pacman -S archinstall` |
| Pywal | `python-pywal` | **saiu dos repos oficiais** (quebrava o resolve do pacstrap); só as cores dinâmicas do rice perdem o helper | `yay -S python-pywal` |
| p7zip | `p7zip` → `7zip` | `p7zip` virou pacote **virtual** de `7zip` (2 providers em repos distintos = prompt interativo no build) | já substituído |
| **v1.0.3** Apps "simples demais" | `simplescreenrecorder` `geany` `geany-plugins` `meld` `catfish` `viewnior` `atril` `galculator` `xarchiver` `yad` `pastel` `xcolor` `xmlstarlet` `trash-cli` | **Diretriz do dono**: email, gravador de tela e afins = específico → cockpit pós-install. Cada um tem substituto brabo entrando: mousepad, zathura, qalculate-gtk, file-roller; viewnior duplicava o `imv` (Wayland-nativo); catfish perde p/ fd/fzf/yazi; trash-cli p/ `gio trash` | `pacman -S <pkg>` |
| **v1.0.3** CLI duplicados/legados | `htop` `nethogs` `ncdu` `powertop` `screen` `unarchiver` `lrzip` `lzop` `mc` `ranger` `ueberzug` `highlight` `archcraft-ranger` `archcraft-vim` | Dedupe com os brabos: `btop` fica, `dust` entra (ncdu sai), `tmux` fica, `yazi` (rust) substitui ranger+ueberzug+highlight+mc, unrar/zip/unzip ficam | `pacman -S <pkg>` |
| **v1.0.3** Shell | `archcraft-omz` | oh-my-zsh = 7.3 MB de framework carregado a cada prompt; substituído por zsh puro + `zsh-autosuggestions` + `zsh-syntax-highlighting` + `starship` (skel `.zshrc` próprio da Elite, técnica de rehash on-demand do criador preservada) | `pacman -S archcraft-omz` |
| **v1.0.3** Skel órfão | `archcraft-skeleton` | 6.4 MB de configs de sessões extintas (openbox/polybar/rofi) no `$HOME` de todo usuário novo — "sistema limpo desse lixo" (diretriz do dono). O skel Elite (labwc/waybar/swaync/fuzzel/`.zshrc`/`.hushlogin`) é o único dono do `/etc/skel` | `pacman -S archcraft-skeleton` |
| **v1.0.3** Fluff do stock | `archcraft-welcome` `archcraft-about` `archcraft-artworks` `archcraft-funscripts` `archcraft-help` `archcraft-neofetch` `archcraft-scripts` | Welcome/about/artworks/funscripts/help = fluff de desktop; neofetch descontinuado (fastfetch já na ISO); "arcs" do criador cobertos pelos `craft-*` da Elite | `pacman -S <pkg>` |
| **v1.0.3** Sessão Xfce/X11 | `xfce4-settings` `xsettingsd` `xfce4-power-manager` `xfce-polkit` `gtk-nocsd-git` `perl-linux-desktopfiles` `thunar-shares-plugin` `thunar-media-tags-plugin` | Theming X11 → `nwg-look`; power manager inútil em desktop sem bateria → `swayidle`; polkit duplicado do `polkit-gnome`; deps órfãs de ferramentas já removidas; plugins Thunar de nicho (samba/ID3) | `pacman -S <pkg>` |
| **v1.0.3** Sistema legado/nicho | `bolt` `dmraid` `mmc-utils` `ndisc6` `usb_modeswitch` `usbmuxd` `gvfs-afc` `gvfs-gphoto2` `sdparm` `sg3_utils` `lsscsi` `inetutils` `wireless_tools` `libusb-compat` `qt5ct` `kvantum` `kvantum-qt5` `archcraft-config-qt` | Thunderbolt/RAID legado/eMMC/modem 3G/daemon iPhone/SCSI admin/telnet-ftp/tools WiFi legados — nada disso existe no desktop alvo (Ryzen+RX 7600). `gvfs`+`gvfs-mtp`+`gvfs-smb` FICAM; `qt6ct` fica p/ apps Qt futuros; zero apps Qt5 restantes | `pacman -S <pkg>` |

## 🧩 Firmware cirúrgico (apply-overlay)

O meta `linux-firmware` é trocado pelos subpacotes que cobrem **hardware
consumidor**: `amd amdgpu atheros broadcom cirrus intel mediatek radeon
realtek ti whence` (+ `linux-firmware-marvell` que já vinha no upstream).

Saem (~700 MB–1 GB brutos):

| Subpacote | Conteúdo | Por quê sai |
|---|---|---|
| `linux-firmware-nvidia` | GSP/nouveau p/ NVIDIA | só serve ao **nouveau**; o driver proprietário (nvidia-open) embute o firmware dele |
| `linux-firmware-other` | SoCs ARM, NICs antigas, DSPs… | desktop x86 não usa |
| `linux-firmware-mellanox` / `-nfp` / `-qlogic` / `-liquidio` / `-qcom` | NICs enterprise / smartNIC / ARM | fora do alvo |

Restore total: `sudo pacman -S linux-firmware`.

## ⚙️ Modificações de comportamento

| O quê | Antes (upstream) | Depois (Elite) |
|---|---|---|
| Entradas de boot default/opensource/nomodeset | kernel `linux` | kernel `linux-cachyos-bore` (a entrada **Nvidia** fica no kernel stock — módulo pré-compilado) |
| Filesystem default do Calamares | ext4 | **btrfs** (rollback: timeshift + grub-btrfsd) |
| unpackfs do Calamares | copia só `vmlinuz-linux` p/ o alvo | copia também `vmlinuz-linux-cachyos-bore` |
| initcpio do Calamares | gera initramfs só do `linux` | instância extra `initcpio@elite` gera também do BORE |
| packagechooser | Openbox/Bspwm/Sway/Everything | Openbox/Bspwm/Everything (Sway fora da ISO) |
| Serviços no post-install | `cups`/`avahi-daemon` na lista | removidos da lista (pacotes fora) |
| pacman.conf do sistema | [archcraft]+[core]+[extra] duplicados no fim | reescrito limpo: archcraft → cachyos(v2+v3 trio) → core/extra/multilib |
| mkinitcpio preset BORE | — | nasce archiso (live) e vira default/fallback no instalado (mesmo padrão do upstream p/ o linux.preset) |
| systemd wants | cloud-init/vbox/vmware/hv/ModemManager/cups/pcscd | symlinks removidos |
| **v1.0.3** Sessão do live (autologin SDDM) | `openbox` | **`labwc`** (Wayland, única sessão) — `state.conf` pré-seleciona labwc no greeter do instalado também |
| **v1.0.3** packagechooser do Calamares | openbox/bspwm/sway/everything | **item único `labwc`** (página Desktop apenas confirma) + `chrooted_autologin.sh --labwc` |
| ISO | `archcraft-<data>-x86_64.iso` | `archcraft-elite-<data>-x86_64.iso` |
| Unit scx | — | `scx-elite.service` (bpfland; `systemctl edit` troca o scheduler) |
| Unit dmemcg | — | `dmemcg-booster-system.service` habilitada via wants |
| **v1.0.3** fg-booster.service | — | `Slice=fg-boost.slice` (realiza o slice; sem isto o script saía na guarda e reiniciava em loop) |

## 🆕 Arquivos novos no airootfs

- `/etc/sysctl.d/99-elite.conf` — swappiness 180, vfs_cache_pressure 50, max_map_count Steam, page_lock_unfairness
- `/etc/systemd/zram-generator.conf` — zram0 zstd, ½ RAM (teto 8 GB)
- `/etc/udev/rules.d/60-io-elite.rules` — NVMe/SSD `none`, HDD `bfq`
- `/etc/systemd/system/{elite-firstboot,fg-booster,scx-elite}.service`, `fg-boost.slice` (+ wants)
- `/etc/mkinitcpio.d/linux-cachyos-bore.preset` — preset archiso p/ o live
- `/etc/skel/.config/MangoHud/MangoHud.conf` — overlay com VRAM
- `/usr/local/bin/{elite-tune,elite-status,fg-booster}`
- **v1.0.3** `/etc/skel/.config/labwc/{rc.xml,menu.xml,autostart}` — a sessão inteira no skel (o mkarchcraftiso copia o skel p/ o home do liveuser preservando modos; novos usuários do instalado herdam pelo `useradd -m`)
- **v1.0.3** `/etc/skel/.config/{waybar,swaync,fuzzel}/` — rice Catppuccin Mocha da barra/notificações/launcher
- **v1.0.3** `/usr/local/bin/craft-{hello,update,clean,rollback,lock,logout,shot,bat}` — helpers dos keybinds do `rc.xml` (mesmos comandos do zip Cockpit; `craft-rollback` aponta p/ Timeshift na ISO)
- **v1.0.3** `/etc/sddm.conf.d/kde_settings.conf` (overlay) — autologin `Session=labwc`
- **v1.0.3** `/var/lib/sddm/state.conf` — greeter do sistema instalado pré-seleciona labwc

## 🐛 Causa raiz do freeze em hardware real (diag-boot3 — fix v1.0.3)

O sintoma do rig B ("a splash/progresso finaliza e congela", **ambas** as entradas
de boot, via Ventoy) foi **reproduzido e explicado** no QEMU round 3 (teste E =
caminho real do systemd-boot, `archisosearchuuid`):

- O `cachyos-settings` instala `/usr/lib/systemd/system.conf.d/00-timeout.conf`
  com **`DefaultTimeoutStartSec=15s`** (valor agressivo, pensado p/ sistema
  instalado em SSD quente);
- Em boot a frio via USB/Ventoy (IO lento), serviços **Type=notify** com
  `Restart=` (ex.: `systemd-resolved`, `systemd-oomd`) não ficam prontos em
  15s → `start operation timed out` → restart → timeout → **restart-loop
  eterno** (contador 75+ no serial) → `multi-user`/`graphical` nunca
  completam → `plymouth-quit` nunca roda → **splash congelada para sempre**;
- Evidência A/B: com o mesmo airootfs, o round 2 (dispositivo direto, timing
  mais folgado) mostrou `Started Network Name Resolution` e boot completo em
  3min54s; o round 3 (caminho real, timing apertado) mostrou o resolved cair
  no timeout-loop e o boot nunca terminar — a diferença entre "boota" e
  "congela" é uma corrida de milissegundos contra o timeout de 15s.

**Fix**: `elite/airootfs/etc/systemd/system.conf.d/00-elite-timeout.conf`
(start/stop = **90s**, padrão vanilla do systemd). Drop-ins em `/etc` têm
precedência sobre `/usr/lib` — o 15s do CachyOS fica neutralizado no
**sistema instalado** (no live o drop-in nunca valeu — ver [6.2] acima,
foi exatamente o que a #42/#43 expôs). Quem quiser o 15s de volta:
`sudo rm` o arquivo. (Correção histórica: quando isto foi escrito, o gate
`verify` do CI boota com `-append` próprio hardcoded — ele NÃO validava o
caminho real; a partir da v1.0.4 o gate extrai o cmdline da entrada default
da ISO e caça regressão do [6.2] em toda build.)

## ⚠️ Requisito de CPU (v1.0.3 — documentado)

**A ISO inteira exige x86-64-v3 (AVX2/FMA/BMI2)** — não é só o kernel BORE:
792 dos 1203 pacotes da v1.0.2 são rebuilds v3 do CachyOS (glibc, sddm,
xorg-server, qt6, mesa…). Zen 3 (Ryzen 5000) e superior rodam com folga.
Verificação em qualquer máquina:

```bash
/lib64/ld-linux-x86-64.so.2 --help | grep supported
# x86_64 (baseline), x86-64-v2, x86-64-v3  ← precisa listar o v3
```

CPU sem AVX2 (ex.: Celeron Gemini Lake) → usar o zip irmão
`archcraft-labwc-lite` (repos oficiais da distro, zero CachyOS).

## v4.4 — zero-curl ×2 + preflight execv-safe (runs #14/#15)

- **Causa raiz dos runs #14–#15 (prova binária)**: `libalpm.so` importa
  `execv`+`fork`, não `system()` — o pacman executa o XferCommand via
  fork/execv, SEM shell. O `|| echo "ELITE-FAIL %u" >> …` do preflight
  virava argumento literal do curl → "failed to synchronize all
  databases" em TODA transferência → 4-5 rounds inúteis.
- **Preflight v3**: XferCommand plano (flags apenas); mapeamento de
  falhas por SONDA pós-round (`pacman -Sp --print-uris` → HEAD paralelo
  16× via xargs -n1); 3 rounds (não 5); ABORTA com diagnóstico em vez
  de "seguir mesmo assim"; mkarchcraftiso 2 tentativas sem sleeps de
  90s; -Syw SEM --needed (cache = transação inteira do chroot).
- **E6b**: linux.preset reescrito para default/fallback no customize —
  no alvo, o chrooted_post_install_nvidia.sh do Archcraft DELETA
  /etc/mkinitcpio.conf.d/ antes do initcpio do Calamares; o preset
  'archiso' apontava para o conf deletado → `mkinitcpio -p linux`
  morreria em "must be readable" (check_path r, fonte 42.2) e o kernel
  stock (entrada NVIDIA: nvidia-open pré-compilado) ficaria sem
  initramfs no sistema instalado.
- **BORE não shipa preset** (MTREE verificado: 0 arquivos etc/) — sem
  conflito com o overlay; o hook 90-mkinitcpio-install gera os 3
  initramfs do live num `mkinitcpio -P` único. O `linux` do Arch idem
  (7752 arquivos, 0 mkinitcpio).
- ParallelDownloads 10 no conf de build; -n1 no xargs (sem ele, só a
  1ª URL era sondada); Never nos repos unsigned (archcraft/elite-local).

## v4.5 — triagem do feedback externo (só o real) + E2 offline-first

Triagem de uma análise externa do repo — 3 alegações, 2 procedentes
(1 parcialmente), 1 falsa/perigosa:

- **REAL — checkout@v4 em Node 20**: warning de deprecação confirmado
  nos logs de TODO run (`##[warning]Node.js 20 is deprecated … forced to
  run on Node.js 24: actions/checkout@v4`). Bump para `actions/checkout@v5`
  (Node 24 nativo) nos 2 jobs. `upload-artifact@v4` não gera warning
  (4.x atual já é Node 24).
- **PARCIAL — XferCommand com mais retries**: o conf de build sobe para
  `--retry 5 --retry-delay 5 --retry-connrefused --retry-all-errors
  --retry-max-time 120 --speed-time 60 --speed-limit 1024`.
  O que foi REJEITADO da sugestão (10×10s/300s): janelas reais de skew
  duram MINUTOS (run #13: 216×404) — esperar 300s às cegas não cura nada,
  só queima tempo; e no preflight a espera cegaria a sonda HEAD que
  injeta o baseline Arch em segundos (determinístico). Preflight continua
  fail-fast 3×3 (saída já vai p/ /tmp/elite-pf.log, console limpo).
  Acréscimos próprios: `--retry-connrefused` (edge CDN recusando é
  retriable) e `--speed-time/-limit` (transferência PARADA vira erro
  retriable — sem isso o curl não tem timeout e travaria até o limite
  do job).
- **FALSA — .sig dummy no [elite-local]**: o curl (37) do `elite-local.db.sig`
  era real no run #13 (12×), mas já foi eliminado NA RAIZ pelo
  `SigLevel = Never` (v4.4, runs #14/#15 com 0 curl errors na fase que
  rodou): Never = pacman não sonda .sig NENHUM. O fix sugerido seria
  nocivo: `.sig` presente + `Optional` = assinatura inválida = erro FATAL
  do pacman ("invalid or corrupted database"); sob Never o arquivo nem
  é lido. Nada aplicado — problema não existe mais.
- **E2 offline-first (além do feedback, mata a última rede do customize)**:
  `.ci/build.sh` baixa `cachyos-keyring` + `cachyos-v3-mirrorlist`
  (listing do us → pin; download cdn77 → us → pin) p/ o `[elite-local]`
  ANTES do repo-add; o E2 vira `pacman -S` file:// (primeiro repo do
  conf de build) — o chroot não toca a rede no customize. Escada de
  fallback: `[elite-local]` → `pacman -U` mirror → mirrorlist manual
  (chave via E1 keyserver). Validado ao vivo: escada executada de
  verdade (cdn77 primeiro, 200/200), pacotes abertos e conferidos
  (`usr/share/pacman/keyrings/cachyos.gpg`; `etc/pacman.d/cachyos-v3-mirrorlist`).

## v4.6 — run #16: causa raiz do preflight surdo (prova binária)

- **Run #16**: execv-safe funcionou (dbs sincronizaram; round 1 baixou
  440 pacotes em 239s), mas **2 pacotes 404aram em TODOS os 6 rounds**
  e o preflight nunca injetou baseline: `pacman -Sp --print-uris`
  morreu em TUDO com saída vazia ("db sync quebrado?" — diagnóstico
  errado).
- **Prova binária**: `--print-uris` foi REMOVIDO no pacman 6.0 (2021) —
  `strings` no binário real do core (pacman 7.1.0): 0 ocorrências de
  `print-uris`, `--print-format <string>` presente. getopt mata o
  comando com "unrecognized option" (stderr silenciado pelo 2>/dev/null)
  → zero URLs → sonda cega → injeção nunca dispara → abort.
- **Fix (2 call sites)**: `-Sp --print-uris` → `-Sp --print-format '%l'`.
  Semântica do substituto (lida no fonte 6.0.2, `pkg_get_location`):
  URL p/ pacote fora do cache, `file://<caminho>` p/ cacheado — o grep
  `^https?` filtra os locais e a sonda recebe EXATAMENTE o conjunto
  não-cacheado (o que interessa). Fonte: sync.c + util.c do pacman.
- **Diagnóstico honesto**: stderr do -Sp agora vai p/ arquivo e, se a
  lista vier vazia, o ERRO REAL do -Sp aparece no console (antes só o
  tail do -Syw — que apontava p/ lugar errado).
- **Sweep dos repos (agora)**: CachyOS 4 dbs × listing do us = 0 faltando;
  archcraft 190/190 HEADs = 200. Os 2× 404 do #16 eram janela transitória
  de propagação (02:19–02:28 UTC), já curada — a sonda+baseline é o
  remédio permanente p/ quando a janela reabrir.

## 🔬 Anomalia aberta (v1.5.2): o trigger `on.push` nunca disparou

Investigação empírica durante a validação da v1.5.2: **zero runs de evento
`push` em toda a história do repositório** (20 runs = 4 `pull_request` + 16
`workflow_dispatch`) — nem as 3 merges anteriores (que usavam `[skip ci]`,
o que criaria runs "skipped" visíveis), nem pushes diretos. Teste empírico
real (commit f7f8331, push direto em main, arquivo NÃO-ignorado
`scripts/log-forensics.sh`, sem `[skip ci]`): **nenhuma run criada**, zero
check-runs no commit, após 2+ minutos. Verificado: bloco `on:` byte-a-byte
válido (`od -c`), workflows `active` na API, Actions `enabled` com
`allowed_actions: all`, repo público (minutos infinitos), não-fork, branch
`main` sem proteção. O evento `pull_request` funciona normalmente (é ele
que roda a suíte nos PRs) e `workflow_dispatch` idem.

**Impacto operacional: nenhum** — o fluxo do projeto sempre foi dispatch
consciente pós-merge (as 16 builds da história), e permanece assim.
**Pendência:** testar trigger com outro ator/token, ou um workflow canário
minimal, se a automação de push passar a valer a pena. Nada de silêncio:
documentado aqui com o teste que o comprova.

**E53.1 (04/nov) — O TRIGGER ESTÁ VIVO:** o push do `4bbb635` (E53, a dock
v2.10.9) criou a run #15 SOZINHO (event `push`, conclusion `success`, minutos
após o push — verificado pela API). A conclusão de cima vale para a era em que
foi testada; hoje a automação de push FUNCIONA para este ator/token, e o canal
diário não depende mais de dispatch consciente (ele segue disponível como
contingência). Perícia do porquê: nada no workflow mudou — o gatilho era
correto (`branches: [main]` provado em hex); o que mudou foi o lado do GitHub.
Lição: conclusão 'não dispara' tem data de validade — reprovar antes de
confiar nela.
