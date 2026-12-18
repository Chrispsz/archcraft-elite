# SCRIPTS — documentação por script

Formato: **o quê faz / como rodar / como reverter / dependências**.

## Índice completo (E36 — todo binário vivo tem linha aqui)

O detalhado mora nas seções abaixo; o índice cobre TODOS os vivos da **1.0-133**
(F14): os bins Rust da esteira (`elite-daemon`, `craft-bar-rs`, `craft-dock-rs`,
`craft-dump`, `craft-update`, `craft-clean`, `craft-help`, `craft-pick`,
`craft-audit`), os bins shell de `/usr/local/bin` e os scripts do repo. Os
aposentados (craft-bars, craft-connect, craft-audio, craft-menu, o player, o
power menu Python etc.) têm a seção "APOSENTADOS" no fim — história, não uso.

| Peça | Papel em uma linha |
|---|---|
| `elite-tune` | tuning completo (kernel CachyOS/BORE, GPU, zram, sysctl, daemons) — `--firstboot` / interativo / `--apps` / `--status` / `--secureboot` (F16: atalho do guiado); E36: gate ISA pré-v3 (não instala kernel v3 em CPU que não roda) |
| `elite-status` | alias de `elite-tune --status` (3 linhas — a lógica num lugar só) |
| `elite-chassi` | O JUIZ DO CHASSI (F35 — a base híbrida): imprime `notebook` (rc 0) ou `desktop` (rc 1) pelo HARDWARE — o tipo DMI 8/9/10/11/14/31/32 OU a bateria `BAT*` do `/sys`; `--tipo` imprime o DMI cru; quem decide o perfil de energia, o LACT e o sono é AQUI (zero hardcode de máquina) |
| `elite-perfil-energia` | o perfil de energia PELO CABO (F35): a udev `99-elite-power.rules` chama a cada mudança da tomada — `power-saver` na bateria, `balanced` na tomada pelo `powerprofilesctl`; sem bateria é no-op honesto; `--decide` só imprime a decisão |
| `elite-touchpad` | a tecla do touchpad (F35): `toggle`/`on`/`off`/`status` — o grab do evdev (`evtest --grab`) sobre o touchpad que o udev marca (`ID_INPUT_TOUCHPAD=1`; a ACL do `uaccess`); o estado é o `/proc` (o pidfile só nomeia quem segura); o rig sem touchpad sai 0 |
| `elite-eac` | F21 — O VESTIR AUTOMÁTICO DO EAC LINUX v2: `--ensure` idempotente (pacotes linux-cachyos-eac + systemd-boot-cachyos-signed + cachyos-eac-signing-key + `eac-setup` com stdin fechado e timeout) convocado pela DOSE (elite-post-upgrade) e pelo hook `elite-eac-launcher.hook` (steam/heroic/lutris na transação); `--status` read-only nomeia cada peça e a pendência de firmware; sem launcher o ensure CALA; a lei F16 intacta (nenhuma chave/NVRAM de Secure Boot — o `eac-setup boot` nunca corre sozinho) |
| `elite-secureboot` | F16 — O GUIADO DO SECURE BOOT do sistema instalado: preflight (UEFI/TPM/sbctl status) → `create-keys` → `enroll-keys -m` (a Microsoft preservada — dual-boot Windows e OptionROM de GPU vivos) → GRUB na receita tpm/no-shim-lock assinado → kernels na base do sbctl → `verify`; idempotente, `--status` read-only sem root, atalho `elite-tune --secureboot`; NUNCA roda sozinho (a lei da NVRAM da frente 16: o post-upgrade não toca chaves) |
| `elite-install-stage` | pós-pacstrap do Calamares (GPU profile, kernels, BORE initramfs, btrfs, GRUB); E36: gate órfãos exclui o bloco 30_os-prober |
| `elite-session-probe` | sonda da sessão gráfica (barras/dock/toplevel/socket) — o insumo do gate do CI e do `craft-dump` · v2.2 (E98): DRAWER_OPEN/FUZZEL_OPEN com pid+argv — a lente da gaveta presa (layer-shell não vira toplevel: sem ela, o menu travado não tinha réu) |
| `elite-sweep` | varredura one-shot dos atalhos órfãos do instalador (pré-login) |
| `elite-optimize` | matemática dinâmica de RAM (E74/Fase 5): lê MemTotal e aplica o perfil (≤4 GB: zram×2 + swappiness 150 · 8 GB: 60 · 16 GB+: 15) em `/etc/sysctl.d/99-elite-ram.conf` (vence por ordem lexical) + zram-generator.conf; `--status` público, prova no kernel no fim; o elite-tune [5] chama e o 2i pergunta o swappiness a ele |
| `elite-drivers` | perfis de hardware por lspci (E74/Fase 6): AMD (mesa/vulkan-radeon/lact) · Intel (vulkan-intel/intel-media-driver) · NVIDIA; `--apply` instala o que falta, `--purge` LISTA o vendor estranho e só remove com `--yes` (raiz) — nunca silencioso |
| `elite-ferramentas` | o MAPA da loja de fábrica (v2, E97): a loja agora NASCE no sistema (octopi repo+AUR · yay · flatpak/Flathub) — o menu abre o Octopi (`--loja`), chama o registrador de AppImage (`--appimage`) e o `--report` lista o que existe; a v1 instalava o que faltava (paru/octopi/appimagelauncher) — a era da loja de fábrica aposentou os instaladores |
| `elite-flathub` | o remote do Flathub, idempotente (E97): `flatpak remote-add --if-not-exists` com a fonte do PRÓPRIO pacote flatpak (offline-friendly na build) e a URL viva de fallback; convocado pelo hook libalpm `elite-flathub.hook` em TODO install/upgrade do flatpak — a ISO nasce com o remote e o rig o recebe no craft-update (dois mundos, um arquivo) |
| `elite-update` | a porta canônica da ATUALIZAÇÃO SOB DEMANDA (E128, constituição do dono AGENTS.md §5): `pkexec craft-update --sistema` — a dose completa com snapshot PRE/POST do snapper; usuário LOCAL ATIVO do grupo `wheel` sobe SEM senha (regra `49-elite.rules`, narrow — sem wildcard); como raiz, executa direto; sem pkexec, recusa com a porta honesta (sudo craft-update) |
| `elite-mangohud` | o toggle dos 3 perfis do MangoHud (E136 — a PARTE 2/2 do dono): `elite-mangohud` abre o menu (minimalista/balanceado/diagnostico — os mestres moram em `/usr/local/share/elite/mangohud/`), a troca é UM symlink para o mestre (zero editor de .conf na mão), `run <perfil> -- COMANDO` lança UMA partida com `MANGOHUD_CONFIGFILE` no mestre sem tocar no default do home; config PERSONALIZADA do dono recebe `.bak-<stamp>` antes da primeira troca (a gramática E91 — nunca destrói) |
| `elite-optiscaler` | o wrapper do OptiScaler (E136 — a PARTE 2/2 do dono): injeta/remover FSR 3.1/XeSS/FrameGen em prefixos Proton/Wine SEM sujar o sistema — `inject PREFIXO --fonte DIR` copia o `OptiScaler.dll` do release do dono como `dxgi.dll` no `system32`/`syswow64` do prefixo (o original guardado em `dxgi.dll.elite-bak`), `remove PREFIXO` restaura 1:1, `list`/`status` provam o estado, `run PREFIXO -- COMANDO` entrega o `WINEDLLOVERRIDES=dxgi=n,b`; o wrapper NÃO baixa nem carrega binário de terceiro (a fonte é o release que o dono baixa — honestidade E33) |
| `elite-gparted` | o GParted que VESTE a sessão (E95): `pkexec env` carrega WAYLAND_DISPLAY/XDG_RUNTIME_DIR no root — o gparted do .desktop abre com UMA senha em vez de morrer com a senha já aceita; chamado pelo override `gparted.desktop` (dock/gaveta/fuzzel), `--help` público, seams de prova `ELITE_PKEXEC_BIN`/`ELITE_GPARTED_BIN` |
| `calamares-elite-log` | wrapper do Calamares — log silencioso + cópia para /var/log |
| `craft-appimage` | o canto do AppImage (E97; CLI desde a E109 — o ITEM do botão direito saiu pela ordem do dono: 'menus de comando não são pacote realmente instalado'; os gerenciadores reais, Gear Lever no Flathub, ficam como candidato QUANDO o dono ratificar): REGISTRA o .AppImage baixado no menu da casa — extrai o .desktop e o ícone DE DENTRO do próprio arquivo (`--appimage-extract`), gera `~/.local/share/applications/appimage-<nome>.desktop` apontando para o ARQUIVO ORIGINAL e o fuzzel/dock/drawer passam a enxergá-lo; sem argumento abre o SELETOR (zenity), `menu` é a porta do item 'AppImages…' (registrar/remover/ver com desfecho na tela), `--list`/`--remove` gerenciam; sem daemon, sem AUR (a decisão contra o appimagelauncher: um verbo da casa para o que 30 linhas resolvem) |
| `craft-apps` | a gaveta de aplicativos COM MEMÓRIA (1.0-94 — o relato do dono da 1.0-93: só abria pelo menu/botão direito): um CLI de UM tiro (zero residente) que MATA a gaveta nwg-drawer viva do dono (comm no /proc + cerca de uid) ou ABRE uma nova com as flags da casa (setsid, stderr no /dev/null); W-a vira toggle (F16.2 — herda o posto do W-d/Super de era) — apertar de novo FECHA; o botão Aplicativos da barra alterna igual e o ESC segue valendo dentro da gaveta (três portas de fecho) |
| `craft-bat` | resumo de bateria via /sys (clique no módulo da barra) |
| `craft-clean` | manutenção: cache de pacman, órfãos, journal vacuum · E109: O PAPEL DA LIMPEZA (`~/.cache/elite/clean.log` família E36 — cada passo deixa o veredito nomeado; a denúncia 'limpeza do sistema também não funciona' morreu sem log para julgar) |
| `craft-dock` | toggle/reload da dock via SIGUSR (âncora — não mata editor alheio) |
| `elite-daemon` | O ORQUESTRADOR ÚNICO da sessão (2.0): `elite-daemon session &` é o único lançador do `autostart` — sobe o `bus.sock` ANTES das superfícies (`craft-bar-rs`, `craft-dock-rs`), o cliente Wayland nativo (janelas/mesas/vigília/trava), o MPRIS2, o áudio (roteamento de sinks por evento), a rede (iwd/networkd), o Bluetooth, o automount UDisks2, o logind (sono/unlock) e o wake-guard; também é o CLI do fio: `elite-daemon desk <n|left|right|…>` (os binds W-1..4, W-[ e W-]), `game status|on|off|toggle`, `mpris`, `supervise`; o `craft-doctor` é o argv0 dele (symlink) |
| `craft-bar-rs` | a top bar nativa em Rust (GTK4 + layer-shell): relógio, módulo de rede (esquerdo `elite-abre-rede`, direito liga/desliga o meio ativo, scroll troca `net-mode`), Bluetooth, mídia (a pílula MPRIS2 com LKG/destravamento), volume/mic em assentos próprios, o ⏻ (Sessão/Auto-suspensão/Sair) e a agenda; todo o estado vem PELO PUSH do `bus.sock` (zero pollers) |
| `craft-root-gui` | o LANÇADOR ÚNICO de GUIs root (E192): `craft-root-gui <cmd>` pede a senha UMA vez (pkexec) e veste o root com o display da sessão viva (Wayland + XWayland via `xhost +si:localuser:root` SOB DEMANDA); o `gparted.desktop` da casa e o item "Discos" do `menu.xml` chamam `craft-root-gui gparted`; o `elite-gparted`/`elite-root-gui` são as pontes finas de era para o mesmo mecanismo |
| `craft-suspend` | trava a tela e SÓ ENTÃO suspende (`systemctl suspend -i` — atravessa inibidor nenhum): espera o lock do `craft-lock` MAPEAR antes do freeze (o dono nunca acorda em tela preta); porta do menu Sessão, do "Suspender agora" do `craft-idle` e do `craft-logout` |
| `elite-abre-rede` | a PORTA ÚNICA da rede (E195 T2/E201): abre o gerenciador da casa — `iwgtk` (a GUI do iwd, pinada no [elite-local]); sem ele cai no `iwctl` num foot; W-n |
| `elite-heal-sessao` | o MÉDICO da sessão por uid: cura `autostart` (um único lançador `elite-daemon session`, sintaxe sã, zero spawn fóssil), `menu.xml` e `rc.xml` (parse, a decoração NEGOCIADA da F10 — `cura_decoracao_negociada` aposenta o SSD forçado de era), o polkit único, o daemon único (flock E30); chamado pelo `elite-post-upgrade` para cada home vivo; F15 (bounty BB-03/06): TODA escrita de raiz no $HOME passa pelo julgamento `caminho_livre` (nenhum symlink no trajeto — a cura nunca escreve através do link do dono) e os palcos/backups nascem de mktemp |
| `craft-pick` | o SELETOR DA CASA em ação (F35: wrapper fino sobre o `craft-portal-chooser --pauta` — a janela de seletor da casa é UMA; a gramática pauta dos chamadores 100% preservada: `craft-pick [-T TÍTULO \| -TTÍTULO \| --title TÍTULO \| --title=TÍTULO] [itens...]`, itens por argv OU stdin (1 linha = 1 item), Enter devolve o ESCOLHIDO + exit 0, Esc/perda de foco exit 1, flag inválida exit 2 ANTES de qualquer janela, lista vazia exit 0 silencioso; a instância única pelo pidfile `$XDG_RUNTIME_DIR/elite/craft-pick.pid` — MESMO título = toggle que sai limpo, OUTRO menu = substituição na hora): a janela do `craft-idle menu` (o card do sono), do `craft-game menu` e do `craft-rollback`; lista curta (≤ 12) veste a altura do conteúdo |
| `craft-doctor` | o DIAGNÓSTICO EM 1 COMANDO (1.0-107.2 — o elo symlink do `elite-daemon`: o argv0 decide a porta): confere a sessão viva (bus.sock, WAYLAND_DISPLAY no D-Bus, labwc, socket do compositor, supervisão, inibidores) e diz o que fazer em cada réu |
| `elite-dose` | a DOSE da casa (`craft-update --adotar` é a porta): adota as âncoras (firefox, yay, flatpak, lxqt-policykit…), as lojas (Bazaar + Gear Lever; o Warehouse é DESINSTALADO — F10), o Flathub e a higiene dos runtimes órfãos; best-effort, nunca bloqueia a transação; F15 (bounty BB-01): a quarantena de órfãos são DOIS `run_root` diretos QUOTADOS (a string de shell costurada de era era injeção como root via `ELITE_BACKUP_DIR`) |
| `elite-clean` | a LIMPEZA da casa (o motor do `craft-clean`): paccache, journal vacuum, links quebrados, caches dos navegadores vivos e a RAM (`drop_caches` + `compact_memory` — o ganho MiB no resumo, F8); `--auto-safe` é o modo sem prompts do `craft-clean`; F15 (bounty): o `--as-root USUÁRIO HOME` confere o HOME contra o campo 6 do passwd (caminho alheio recusado) e TODA poda nasce de mktemp (symlink plantável nunca mais — o papel podado herda o dono) |
| `elite-power` | o plano de energia por MODO multi-hardware (F9): `elite-power modo jogo|performance|balanceado|economia` veste AMD (DPPM/EPP), Intel (min→boost com save/restore) e NVIDIA (`-pm`) num gesto; o `craft-game`/o daemon chamam o verbo `modo` |
| `elite-acpi-wakeup` | a POLÍTICA DE QUEM ACORDA a máquina (1.0-108): todo o USB dorme; despertar só power/sleep/PS2K/LID — desarma os gatilhos espúrios (GPP0/GPP8/XHC…) no boot pela unit `elite-acpi-wakeup.service` |
| `elite-root-gui` | o braço raiz do `craft-root-gui` (o pkexec chama ESTE bin como root): veste o fio da sessão vinda do PAPEL 0600 do uid (`/run/user/$UID/elite/root-gui.env`, dono conferido pelo `PKEXEC_UID`) — F15/BB-02: cada linha do papel vira UM argumento posicional (`set --` quotado, sem word-splitting/glob: o valor com espaço NUNCA vira comando) e só as chaves da casa atravessam; o alvo é executado por caminho absoluto com `GDK_BACKEND=x11` |
| `craft-doctor` | 1.0-107.2 — O DIAGNÓSTICO EM 1 COMANDO (o elo symlink do `elite-daemon`: o argv0 decide a porta — mesmo binário, zero bloat) · F16: o BLOCO BOOT & GAMING informativo no fim (UEFI/TPM 2.0/Secure Boot lidos DIRETO das efivars, `vm.max_map_count`/`userns_clone` vivos, ICDs Vulkan de `/usr/share/vulkan/icd.d/` — zero fork, nunca muda o rc): julga os invariantes vitais da máquina real em <50ms — o ambiente Wayland no D-Bus (`WAYLAND_DISPLAY`/`XDG_CURRENT_DESKTOP` no systemd do usuário), o `bus.sock` (handshake com o teto da fundação), o agente Polkit ativo (leitura de `/proc` comm, zero fork), o dono único de `org.freedesktop.Notifications`, a tabela `/proc/acpi/wakeup` (família espúria dormindo, `PWRB`/`SLPB`/`PBTN`/`PS2K`/`LID` armados), o default do PipeWire (nunca `auto_null`) e o estado do gamemoded (informativo — sob demanda); o relatório nomeia O réu (`✓`/`✗` + nota honesta), exit 0 = saúde inteira, 1 = invariante quebrado; `elite-daemon doctor` é a mesma porta |
| `craft-dock-rs` | a dock NATIVA em Rust (E134 → F11): GTK4 + gtk4-layer-shell, pins `.desktop` (`~/.config/elite/dock-pins`), botões dinâmicos/raw do snapshot do `bus.sock`, indicador e clique por MESA ATIVA (a presença é a do protocolo `output_enter`/`output_leave` por toplevel_id — F11; app só em outra mesa = clique LANÇA nova janela, nunca `activate` cross-mesa), dedup canônica `app_id`↔desktop-id (F10), o meio encerra e o direito abre nova instância; o foco é o verbo `Activate` do `elite-daemon` pelo fio (nativo do protocolo wlr-foreign-toplevel) |
| `craft-display` | E89 — A TELA QUE LEMBRA: persistência de modo/Hz/posição/escala/adaptive-sync em `~/.config/elite/displays.conf`; `apply` (autostart — o arranjo salvo nasce aplicado, com espera pelos outputs), `watch` (a mudança estável do dono grava sozinha, feita por QUALQUER porta), `save` (fotografa o AGORA), `status` (salvo vs atual + o stamp da sessão) e o menu fuzzel com TODOS os modos do EDID (aplicado+salvo no mesmo clique; a porta avançada é o wdisplays, um item de distância) · v161: o `save` é a PERSISTÊNCIA do craft-display-switch (o arranjo de projeção escolhido no seletor volta nos próximos boots pelo MESMO conf — a fonte única) | · E105: o stamp não é fé — conf ≠ realidade estável (~30s) = REAPLICA o arranjo salvo (o mode1 reset do resume devolvia o rig a 60 Hz com o conf em 200 Hz e o watch calado) | · E107: a aplicadora é PURA e a máquina de estados mora SÓ no do_apply — o retry RETENTA de verdade (o contador anda até o teto de 6; a v2.11.4 anunciava 'RE-TENTANDO (1/6)' e recusava dentro, o eco duplo de 5s no papel e o rig a 60 Hz); o save RECUSA estado sem a marca de modo atual (nada de 'mode:-' no conf — o lixo que matava o 200 Hz salvo) e o watch SÓ grava com o apply da sessão assentado (o default do boot não é escolha)
| `craft-dump` | perícia completa em um arquivo (`--upload` = termbin PÚBLICO, avisado desde o E36) · v2.7 (E90, área 4): o randr INTEIRO (teto 140 — o teto 30 cortava o 200 Hz do papel), WOL/ethtool + PME na caça ao despertar, displays.conf + `craft-display status` na seção 7, os coredumps do toplevel na seção 6 (o réu dos delays da dock) e o relato do elite-resume-usb na seção 10 · v2.8 (E98, seção 12): A DOSE NO PAPEL — tail do elite-update.log + as linhas elite-system do pacman.log (o minuto da aterrissagem deixa de ser janela); o ps da seção 3 filtra nwg-drawer e lxqt-policykit · v2.9 (E100): A FOTO DA PELE — a seção 12 fotografa o conf do lock do home vs a mestre do pacote (sha256 + 1ª linha de cada + veredito da gramática: pele da casa em uso / fóssil aguardando / personalizado com a porta `--lock-adopt` no papel) | · v2.10 (E105): A FOTO DA MÍDIA E DO LOCK — o barramento MPRIS (players vivos + status + faixa; o playerctld proxy sai da foto) e o lock (nascimentos do lock.log + lock vivo + journal do lock/polkit): o fantasma da top bar e o duplo senha nascem COM o réu no papel | · v2.11 (E107): A FOTO DO MENU — o menu.xml do home no papel (parse de verdade com veredito, a pele vs a mestre do pacote com sha256, o ls com os .bak): o rig que cai no menu de fábrica de 3 itens se DENUNCIA no papel + o status do craft-display com o env do dono INJETADO certo (a injeção E106 escapava as variáveis — o filho expandia vazio e o status saía cego)
| `craft-extract` | "Extrair aqui" do Thunar — o verbo da casa (E46; o plugin thunar-archive saiu): palco temporário, colisão pergunta, notificação; motor 7z/7zz (o `7zip` do Arch entrega `7zz`) |
| `craft-fix-keys` | cura do keyring pacman (sessão no live; no instalado o trabalho é do timer root) |
| `craft-flatpak` | a gestão de Flatpaks pelo TERMINAL (E107; CLI desde a E109): `loja` abre o Bazaar, `atualizar`, `limpar`; a loja da casa é o Bazaar (o Warehouse saiu na F10) |
| `craft-hello` | a SAUDAÇÃO: o terminal abre com o retrato do sistema (E73 — o .zshrc chama a cada shell interativo; fastfetch com o logo Archcraft do config da casa em `/usr/local/share/elite/fastfetch/config.jsonc`, o `~/.config/fastfetch/config.jsonc` do usuário VENCE; fallback próprio sem fastfetch; `ELITE_NO_HELLO=1` desliga) · E90: o ONBOARDING — após o retrato, a versão do elite-system + a última dose do canal + o ponteiro `craft-help` (3 linhas, ~15ms) |
| `craft-help` | E90 — O MAPA DOS COMANDOS (a lacuna nº 1 do UX-ROADMAP: a cirurgia deixava de ser invisível) · E109: O MAPA EM DUAS VOZES ('Tem muito comando… nem sei se precisa de tanto' — as 13 PORTAS DO DONO em destaque e o resto rotulado 'O QUE RODA SOZINHO — nada para decorar'): os comandos da casa com 1 linha cada, os atalhos REAIS do rc.xml, o estado do canal (versão/dose) e o ponteiro para a doc completa; `craft-help <termo>` filtra (ex.: dock, idle, display); a doc viaja no pacote em `/usr/local/share/elite/docs/SCRIPTS.md` |
| `craft-idle` | o ESCRITOR do conf da trava automática (2.0: a vigília é o ext-idle-notify do elite-daemon, o swayidle morreu; este bin escreve `~/.config/elite/idle.conf` e o daemon relê a CADA armação — mudança na hora, sem restart) · `menu` (1.0-94): o painel nativo com os presets (5/10/15/30/Nunca, o estado atual no título — o item do menu do dono; sem craft-pick, cai no cycle de sempre); `N` grava o número direto, `cycle` percorre os presets, `status` lê o papel vivo |
| `craft-keyring-wait` | espera o pacman transacional (teto 420s) — ExecStartPre do pacman-init |
| `craft-lock` | trava a sessão (hyprlock com o wallpaper resolvido) · E100: cada lock NOVO renova a lock skin antes de nascer (`craft-rice --lock-quiet` — a dose da casa vale no próximo lock, não no próximo relogin; lock já vivo sai cedo antes, o `--if-needed` intacto) | · v2.6 (E105): a PORTEIRA flock única no nascimento (a corrida idle×sleep-hook não gera spawn paralelo; a porta fecha com o hyprlock vivo) + o lock.log (argv + ppid = a porta e quem chamou) + o sedito do wallpaper PRESO ao bloco background (o avatar E103 deixou de virar wallpaper — a fotinha cortada e o preview feio morreram)
| `craft-logout` | WRAPPER do craft-power — o menu Sessão é UM (W-Escape; F16.2: os aliases W-x/C-A-Delete de era saíram; ARQUITETURA nº 9: o teclado herda Suspender e Tempo de idle) |
| `craft-game` | modo de jogo da casa (E103): menu/status/on/off/watch/hook (`menu` é a porta do item do menu do dono — o painel craft-pick com o estado na cara; 1.0-94: o menu.xml voltou a chamá-lo) — o cérebro sobre o gamemode (governor+GPU via D-Bus, RAM zero no idle; watch registra o pid do jogo, holder para o manual; avisos -u low) · E109: o Status do menu ABRE O PAPEL INTEIRO no foot (o veredito completo + o resumo de como o gamemode funciona — 'clico em status, ele gera um log… não sei como funciona isso') |
| `craft-pin` | fixar/remover/listar pins da dock (`dock-pins` + .bak); E36: duplicata sai rc 1 |
| `craft-rollback` | snapshots snapper — criar/restaurar com polkit |
| `craft-rice` | o rice da casa viaja NO PACOTE (E54→E123): garante as SEIS peles da casa nos homes vivos — e as REGRAS DE JANELA moram NO rc.xml mestre (o ÚNICO arquivo de regras que o labwc lê: `serverDecoration="yes"` SEM identifier = toda janela + firefox/Code maximizados por AÇÃO `Maximize` no primeiro mapa; F14: os utilitários de uma vaga (pwvucontrol/blueman/GParted/polkit/craft-pick) nascem CENTRALIZADOS por identifier EXATO — zero regra genérica, apps CSD intocados; o casamento é glob(7) — labwc-config(5)); E123: os drop-ins `rc.xml.d` eram ficção (o labwc nunca leu o diretório — repo inteiro sem uma ocorrência; as regras regex nunca casariam nada) e saem dos rigs pela LEI DE REMOÇÃO com o marcador como senha (arquivo marcado em rc.xml.d = fóssil removido com voz; sem marcador = intocável); gramática E91: ausente, marcador ou fóssil renova com backup `.bak-<stamp>`, personalizado = intocável + papel honesto, `labwc-msg reconfigure` aplica na sessão viva; chamado pelo craft-bars no arranque da sessão · E91: A LOCK SKIN — o hyprlock.conf v3 alcança homes VIVOS (a pele-mestra viaja no pacote em `/usr/local/share/elite/hyprlock/`; conf da casa [marcador] ou FÓSSIL [hash de versão antiga] = renova; personalizado = intocável + papel honesto; `--lock-adopt` = a porta explícita com backup `.bak-<stamp>`) · E100: `--lock-quiet` = a MESMA gramática sem papel (o craft-lock chama antes de CADA lock); a rede de fósseis ganhou o sha da v4; F14: a rede do rc.xml ganha a 1.0-131/132 pré-F14 (as regras de centralização vestem quem segura qualquer velha); e a pele v5 do skel é a IRMÃ DO GREETER (Iosevka, a paleta do archcraft-sddm-theme, as pílulas 380×54, a data "A, %-d de B", o usuário na tela — e a LEI DO SINAL: o Y do hyprlock é pra cima, valign=top com y positivo = fora da tela, o réu que escondeu o relógio por três eras) |
| `craft-shot` | captura de tela (região/tela) — `Print` (região) e `S-Print` (tela inteira) de F16.2, com `W-S-p` (região) para o teclado 75% sem Print (E136; v161: o W-p de era virou o seletor de projeção — o combo de print desceu para o W-S-p) |
| `craft-display-switch` | v161 — O SELETOR RÁPIDO DE PROJEÇÃO: `W-p` abre os QUATRO modos canônicos (Estender/Duplicar/Somente segunda/Somente principal) no craft-pick — a memória muscular do Super+P; o `hotplug` é a porta do elite-daemon (o evento DRM com debounce de 1s: pergunta SÓ para a segunda tela recém-chegada desligada — o censo de nascida cala o boot configurado e o religar de quem já escolheu); o arranjo persiste PELO craft-display save no `~/.config/elite/displays.conf` (a fonte única — nunca gravado por conta própria) e a barra/dock seguem ancoradas na primária |
| `craft-update` | atualização do sistema — v5.7 (E128): sob demanda, NUNCA por timer (a cadência morreu inteira); `--check` (veredito READ-ONLY da base local), `--sistema` (a dose com snapshot PRE/POST — o alvo do `elite-update`), `--canal` (só os pacotes [elite-local]) e `--adotar`; o alvo do `-Syu` é o `elite-system` (pacote único, E50); o menu do desktop chama `craft-update` no item "Atualizar" (`foot -T 'Atualizar o sistema' -e craft-update`) e o `craft-update --check` é a verificação manual da certificação |
| `craft-vigil` | A VIGÍLIA do lock (E60): vigia armado pelo craft-lock a TODO lock novo — suspende o PC com `systemctl suspend -i` quando o hyprlock completa SUSPEND_MIN minutos vivo (o tempo TRAVADO decide, o relógio de idle deixou de ser o único juiz); destravou = desarma com linha no papel; graça de 15s pelo nascimento do lock; o braço swayidle fica como segunda rede (o primeiro a disparar vence); E61: a vigília ganhou OUVIDOS — CPU do próprio hyprlock (utime+stime, a única voz da mão em compositor que não conta input travado) + marca `idle-activity` renovada pelo resume do swayidle — dormir EXIGE ticks quietos (nunca suspende sob o dono digitando a senha); E90: SEM ARGUMENTOS — qualquer verbo é recusado com rc 2 (a 2ª vigília acidental nunca nasce; a lei E30 na entrada) |
| `craft-rescue-screen` | A ESCOTILHA DO MONITOR CEGO (E75): o ciclo off→1s→on (wlopm) nos sockets da sessão — a cura na mão do dono quando o monitor volta do suspend SEM SINAL (PC e periféricos vivos); uso a partir de um TTY (Ctrl+Alt+F3 → login → `craft-rescue-screen` → Ctrl+Alt+F1/F2 de volta — o lock do hyprlock sobrevive ao passeio); root varre TODAS as sessões gráficas vivas (a mesma varredura do elite-resume-display); rc no papel (idle.log/journal) |
| `craft-wake-guard` | status/off/on do wake-guard USB (suspende sem acordar sozinho) |
| `elite-post-upgrade` | A MIGRAÇÃO AUTÔNOMA (E129, AGENTS.md §4): o corpo do post_upgrade/post_install do elite-system — o dono NUNCA roda comando manual de pós-instalação: daemon-reload, a cadência E128 disable+mask no rig vivo, systemd-time-wait-sync MASCARADO (o -31s do boot), systemd-tmpfiles --create, sysctl --system, tokens de GRUB (zswap=0 + THP madvise com o fóssil always SAINDO; grub-mkconfig só se mudou), polkit helper 4755 + reset-failed, okular fora + --unused, qt6ct.conf da casa SE AUSENTE nos homes vivos (Papirus-Dark) + craft-rice + labwc --reconfigure na sessão viva; F14: os TIMERS ESSENCIAIS habilitados idempotente (paccache -k2/fstrim/timesyncd), a POLÍTICA XDG do Firefox por MERGE honesto (as políticas existentes do rig preservadas; sem python3, backup .bak-elite-f14 antes de qualquer substituição), o cursor default ~/.icons nasce ABSENT-ONLY por home e o RESUMO FINAL DA DOSE fecha o papel (GRUB/kernel/peles/timers/Firefox/sessão + o veredito: sessão pronta ou reinício recomendado); IDEMPOTENTE por desenho (rodar 2× = mesmo estado), flock de instância única (E30), papel em /var/log/elite-post-upgrade.log (teto E36); F15 (bounty BB-03/04/06): a poda de logs nasce de mktemp com HERANÇA do dono (nunca root:root no ~/.cache/elite) e TODA escrita de raiz no $HOME passa pelo julgamento `caminho_livre` (symlink no trajeto = recusa com voz); `--help` público |
| `elite-post-transaction` | o Exec do hook libalpm `elite-post-transaction.hook` (E75 — roda ao fim de TODA transação pacman): detecta troca do linux-cachyos-bore (carimbo `/var/lib/elite/kernel-seen`; 1ª execução é linha de base — aviso "REINICIE" UMA vez por kernel novo, na cara de quem rodou o pacman) e observa o wake-guard E24 no papel (`/var/log/elite-post-transaction.log`); zero rede, zero lock — inofensivo na transação do próprio craft-update |
| `exo-open` | ponte de compatibilidade Xfce→Elite (E40): o Thunar 4.20 chama exo-open POR DENTRO — mapeia `--launch` para foot/brave/thunar, operandos para `gio open`; MailReader = erro honesto |

**Scripts de repo:**

| Script | Papel em uma linha |
|---|---|
| `scripts/apply-overlay.sh` | monta o profile archiso com a árvore `elite/` (idempotente, seds com guard) |
| `scripts/log-forensics.sh` | forense determinística do log de build (padrões fatais que já passaram em silêncio) |
| `scripts/qemu-boot-test.sh` | boot-test da ISO no QEMU com a cmdline REAL (probe da sessão viva) |
| `scripts/dev-sync.sh` | O HOT-RELOAD da casa (Fase 2): compila só o que mudou (o cargo é o juiz), instala em `~/.local/bin` (o pacote continua dono de `/usr/local/bin`) e reinicia APENAS barra/dock na sessão viva — o daemon adota pela lei E138; `bar`/`dock`/`--all`/`--restart-only`/`--daemon`/`--smoke` |
| `tests/ci-runtime-smoke.sh` | o SMOKE DE RUNTIME do Canal (Fase 2): o pacote recém-parido sobe a sessão num labwc headless do CI (bus VIVO, 2ª instância sai 0 com papel, barra/dock SEM Gtk-WARNING/órfão/mojibake, painéis respondendo, `--help` dos compilados) — roda ANTES do repo-add/upload: pacote que não prova sessão não entra no db |
| `.ci/build.sh` | o build da ISO (preflight offline, pacotes da casa, mkarchiso) |
| `craft-audit` | O JUIZ DE CASA (1.0-103): `xml` · `menu` (gramática E146) · `ini [--estrito] [--secoes a,b,c]` · `yaml` · `calamares <raiz>` (o porte do validador antigo) · `hello <bus.sock>` · `brave-bg <Local State>` · `binds-osd <rc.xml>` · `exec-resolve <menu> <rc> <bindir> <packages.add> <build.sh>` — o núcleo std em `crates/craft-tools/src/audit.rs`, viaja NO pacote |

---

## elite-secureboot (F16 · 1.0-135) — `/usr/local/bin/elite-secureboot`

**O quê**: o utilitário guiado e idempotente que veste o Secure Boot do
sistema instalado com as chaves do dono **preservando os certificados
Microsoft** (dual-boot Windows + OptionROM de GPU). **Como rodar**:
`sudo elite-secureboot` (ou `elite-tune --secureboot`; `--status` é
read-only sem root; `--yes` para scripts). Passos: preflight UEFI/TPM/
`sbctl status` → `sbctl create-keys` → `sbctl enroll-keys -m` (a flag é
lei — sem ela o Windows ao lado e a vBIOS morrem no boot) → `grub-install
--modules=tpm --disable-shim-lock` + assinatura → `sbctl sign -s` de cada
`/boot/vmlinuz-*` → `sbctl verify`. **Reverter**: `sbctl remove-keys`
(apaga as chaves da NVRAM — o firmware volta ao Setup Mode) ou Delete keys
na BIOS. **Dependências**: `sbctl` (depends do elite-system, lei E75.1).
**Leis**: recusa no live (`/run/archiso`); NUNCA acionado por atualização
(o `elite-post-upgrade` não tem uma linha de enroll — a regra crítica da
frente 16); o hook do pacman do sbctl fica dormente sem chaves e reassina
sozinho quando existem. Doc: `/usr/local/share/elite/docs/SECUREBOOT-GAMING.md`.

## elite-tune (v4.6) — `/usr/local/bin/elite-tune`

**O quê:** detecção de hardware (ISA x86-64, GPU+geração, RAM/pentes/MHz, discos) e aplicação da camada Elite: repos CachyOS (chave F3B607488DB35A47 + keyring + mirrorlist via `pacman -U`, sem pacman fork), kernel BORE, daemons (ananicy-cpp, lactd, grub-btrfsd — SÓ raiz btrfs desde v2.10.5; scx-elite/dmemcg/fg-booster extintos v2.2), boot params GRUB (quote-safe), driver NVIDIA por geração (Turing+ → `nvidia-open-dkms`; Maxwell/Pascal → orientação AUR `nvidia-580xx-dkms`), zram/sysctl/udev idempotentes, shader cache NVIDIA. **v4.5 — firstboot anti-brick:** a troca de driver NVIDIA é `-S` → `-R` (instala o dkms ANTES de remover o pré-compilado); sem rede no 1º boot o driver do live fica **preservado**, o marker `firstboot-done` **não** é escrito e a unit re-tenta no boot seguinte — o wall avisa "pendente" em vez de "REINICIE". **v4.6 — ISO v1.1:** detecta o dkms NVIDIA **pré-compilado** da ISO (módulos em `/usr/lib/modules/<kver>/updates/dkms` + nvidia-utils) → primeiro boot do rig NVIDIA instala NADA (offline total, marker na primeira passada; online vira fallback p/ sistema não-ISO); `gpu_cleanup_foreign` varre também nvidia-open-dkms e os .ko pré-compilados em rigs AMD/Intel; **guard BBR** — kernel sem bbr remove as linhas do `99-elite-net.conf` em vez de deixar sysctl morto reclamando; interativo instala só headers do BORE (kernel único).

**Modos:**
```bash
sudo elite-tune                 # interativo (dossiê + confirmação)
sudo elite-tune --dry-run      # simula (nada é escrito; pacotes não executam)
sudo elite-tune --yes          # sem confirmações
sudo elite-tune --firstboot    # não-interativo (usado pela unit elite-firstboot)
sudo elite-tune --apps         # menu de apps: Steam / Lutris+Wine / OBS / criação / escritório
elite-tune --status            # certificação (sem root) — alias: elite-status
```

**Reverter:** todo arquivo editado ganha `.bak.<timestamp>` junto ao original. Repos: remova as seções `[cachyos*]` do `/etc/pacman.conf`. Kernel: `pacman -R linux-cachyos-bore` (o `linux` do Arch nunca sai).

**Depende de:** pacman, lspci (pciutils), dmidecode, curl, GRUB (grub-mkconfig).

---

## log-forensics.sh (v1.5.2) — `scripts/log-forensics.sh` (repo, gate do CI)

**O quê:** forense determinística do log de build — a metade "máquina" da diretriz do dono ("os logs devem ser analisados minuciosamente; erros não podem passar como normal"). Varre o log inteiro atrás de padrões FATAIS que já passaram em silêncio na história do projeto (cada um é bug real: `target not found`, `could not determine root mount point`, `not enough free disk space`, `is unknown trust`, `signature from … is invalid`, `No space left on device`…) e dá run VERMELHA. Benignos são benignos POR ESCRITO (grub-editenv em chroot, journal-nocow, downloader com recuperação de baseline libyuv…); condicionais têm fronteira (downloader SEM recuperação = fatal; `command failed` fora de contexto grub = fatal).

**Como rodar:** o CI roda em toda build (`build.yml`: `tee build-output.log` + step de forense). Manual: `bash scripts/log-forensics.sh <log>`.

**Validação de campo:** log real da v1.5 (run 39864937531) → exit 0; log real da v1.4 (run 39804335535, build verde e releaseada) → exit 1 com 5 classes fatais — o gate teria barrado a ISO sem keyring ANTES do burn test.

**Reverter:** remover o step do build.yml (a suíte reprova — contrato v1.5.2).

**Depende de:** bash, grep, sed (nada além do POSIX-ish do runner).

---

## fg-booster — EXTINTO (v2.2)

**Estado:** o script, a unit e o xdotool saíram da ISO na v2.2 (fusão dos boosters no elite-tune; o Wayland não tem xdotool/EWMH — o fg-boost por janela focada era herança X11). A extinção é CONTRATO (assert_nofile do binário + da unit no CI). O boost real de first-party vive no elite-tune (dmemcg/fg slices sem depender de janela focada). Seção mantida aqui só para contar a história — quem procurar o fg-booster no instalado encontra a verdade, não um fantasma.

---

## elite-status — `/usr/local/bin/elite-status`

**O quê:** alias de `elite-tune --status` (kernel, driver cpufreq, cmdline, zram, THP, repos, estado dos serviços Elite, GPU/BAR1).

**Como rodar:** `elite-status` (sem root).

---

## apply-overlay.sh — `scripts/apply-overlay.sh` (repo)

**O quê:** o "delta" inteiro. Clona o profile oficial do Archcraft, aplica o overlay `elite/airootfs`, mescla `packages.add`, comenta os de `packages.remove`, troca o firmware meta por subpacotes, insere os repos CachyOS (trio v3 + baseline) antes de `[core]`, reescreve o **menu de boot v1.1** (3 entradas: AMD default · NVIDIA dkms · nomodeset rescue — TODAS no BORE, copy-to-RAM no default e na NVIDIA; OpenSource e a antiga 05 Copy-to-RAM saem; guarda de sanidade contra referência a kernel stock), injeta `systemd.default_timeout_start_sec=90 systemd.default_timeout_stop_sec=90` no cmdline de TODAS as entradas dos 3 bootloaders ([6.2] — no live o PID-1 vindo do initramfs não reavalia drop-ins de `/etc` após o switch_root; o cmdline é a única precedência que sempre vence), remove wants de serviços debloatados, patcha o mkarchcraftiso p/ pacstrap não-interativo, anexa o fragmento E0–E12 ao customize_airootfs, expande grupos em pacotes explícitos (CI), cria o mirrorlist do archcraft p/ o ambiente de build (root/CI) e rebatiza a ISO p/ `archcraft-elite-<data>`.

**Como rodar:** `bash scripts/apply-overlay.sh` → saída em `elite-build/`.

**Reverter:** inexistente por design — cada execução começa de um clone fresco (`rm -rf elite-build` se quiser).

**Depende de:** git, rsync, curl.

---

## dev-sync.sh (Fase 2) — `scripts/dev-sync.sh` (repo, no rig)

**O quê:** o hot-reload da camada de UI. Compila apenas os binários Rust
alterados (o cargo decide pelo mtime — build incremental, sem lista dupla),
instala em `~/.local/bin` (NUNCA em `/usr/local/bin` — o pacote elite-system
continua dono do sistema e o `pacman -Syu` não apaga o experimento) e
reinicia APENAS a barra e a dock na sessão Wayland ativa. A troca é quieta:
SIGTERM no comm velho → spawn do bin novo pelo caminho explícito → o
elite-daemon ADOTA pela lei E138 (comm vivo + vaga com dono = Adotada;
zero respawn, zero duplicata). elite-core mudou? A gui inteira recompila
(todos bebem dele).

**Como rodar:** dentro da sessão labwc (o `WAYLAND_DISPLAY` é requisito):
`dev-sync` (barra+dock) · `dev-sync bar` / `dev-sync dock` · `dev-sync --all`
(+ tools/dump/daemon) · `--restart-only` (sem build) · `--daemon` (reinicia
também o `elite-daemon session` — os filhos vivos são adotados, nada de
relogin) · `--smoke` (roda o session_smoke no fim).

**Requisitos (uma vez):** rustup/cargo no PATH; os headers já estão na ISO
(gtk4, gtk-layer-shell). Zero root.

**Como reverter:** o binário do pacote continua intacto em `/usr/local/bin`;
`rm ~/.local/bin/craft-bar-rs ~/.local/bin/craft-dock-rs` + reiniciar a
sessão devolve o pacote.

---

## craft-pin (v2.7) — `/usr/local/bin/craft-pin`

**O quê:** fixa (pin) apps na DOCK nativa (craft-dock-rs — E134) — os launchers fixos de fábrica (Launchpad, terminal, arquivos, navegador, editor) nascem no `~/.config/elite/dock-pins` (um ID de .desktop por linha); os SEUS entram via este script. A dock lê o arquivo no boot e a cada reload (`craft-dock reload` = SIGUSR2 no binário — re-lê os pins e reconstrói a pílula, SEM re-parsear o CSS). O indicador de "aberto" (pílula `running`) acompanha: ZERO fork por tick — varredura direta de `/proc` (v2.10) com tick de segurança de 5s e push `EVT` do craft-toplevel a cada mudança de janelas (v2.10.26/E38 — a atualização é por EVENTO; antes foram 1 pgrep por pin, depois 1 pgrep por tick de 3s). **v2.7.0:** a linha do dock-pins pode levar uma 2ª coluna — o **hint de app_id** que a dock usa para FOCAR a janela (ex.: `thunar.desktop org.xfce.Thunar` — apps GTK se apresentam com o id da GApplication, que nem o StartupWMClass nem o binário adivinham). O add/rm viraram CONSCIENTES da coluna (dedup e remoção por `$1`, nunca pela linha inteira — o hint não quebra nada).

```bash
craft-pin list                    # apps fixados
craft-pin add steam               # fixa pelo ID desktop (resolve pelo nome)
craft-pin rm steam                # desfixa
craft-pin reload                  # re-lê os pins (SIGUSR2 na dock)
craft-pin restore                 # desfaz a última alteração
```

**Como rodar:** `craft-pin <comando>` (sem root — edita `~/.config/elite/dock-pins`).

**Reverter:** `craft-pin rm <nome>`, `craft-pin restore`, ou restaure o `.bak.last`.

**Depende de:** sh, craft-dock-rs (a dock Rust — NÃO o waybar; a era config.dock/style.dock.css morreu com a waybar-dock v1.x e é proibida por contrato).

---

## elite-customize.sh (fragmento E0–E12) — anexado ao customize_airootfs do upstream

**O quê:** roda DENTRO do airootfs no fim do build. E0: DNS do chroot. E1: chave CachyOS no keyring (vale p/ live e instalado — o gnupg é copiado pelo unpackfs). E2: keyring+mirrorlist v3 via `pacman -U` (fallback: mirrorlist escrito na mão). E3: pacman.conf do sistema reescrito limpo (archcraft → cachyos → core/extra/multilib). E4: `pacman -Sy` valida os 6 repos no chroot. E5: cirurgia no Calamares (unpackfs copia o vmlinuz BORE; instância `initcpio@elite`; packagechooser só labwc; btrfs default). E6/E6b: presets default/fallback do BORE **e** do kernel stock p/ o instalado. E7: tira cups/avahi da lista de serviços do post-install do Archcraft. E8: remove o repo de build `[elite-local]` da ISO. E9: limpa do skel configs de sessões extintas. **E10 (v1.0.4): recopia TODOS os vmlinuz-\*** do pendrive p/ `/boot` do alvo (o rsync→btrfs do unpackfs truncava arquivos grandes — causa-raiz do `premature end of file` no rig B) **e regenera o initramfs do BORE no alvo** com hooks de sistema.

**Como rodar:** automático (mkarchcraftiso chama o customize_airootfs.sh no build).

**Reverter:** n/a (build-time; o resultado vai pra ISO).

---

## elite-firstboot.service — unit (airootfs overlay)

**O quê:** no primeiro boot do sistema **instalado** (nunca no live: `ConditionPathExists=!/run/archiso`), roda `elite-tune --firstboot` (driver GPU + serviços + tokens GRUB), loga em `/var/log/elite-firstboot.log`, cria o marker `/var/lib/elite/firstboot-done`, se auto-desativa e avisa via `wall` p/ reiniciar.

**Como rodar:** automático. Manual: `sudo systemctl start elite-firstboot`.

**Reverter:** `sudo systemctl disable elite-firstboot` + remover o marker p/ reexecutar: `sudo rm /var/lib/elite/firstboot-done`.

---

## craft-power (v2.6.0 + nº 9/E65) — `/usr/local/bin/craft-power`

**O quê:** O menu de sessão da Elite (o ÚNICO desde o nº 9 — o teclado chega aqui pelo W-Escape e o wrapper craft-logout; F16.2: os aliases W-x/C-A-Delete de era saíram), do botão ⏻ da barra, MINIMALISTA como o dono pediu — entradas: Sair da sessão · Suspender · Reiniciar · Desligar · Tempo de idle…. **'Travar tela' saiu do menu** (o dono: "é necessária essa opção?" — não: o lock é PARTE do suspender e segue vivo no W-l). **'Rollback do sistema' saiu do menu na E46** (a porta dele é a entrada de snapshot no GRUB). **O SUSPENDER DE VERDADE** (o dono: "tenta mas rapidamente liga e fica como se eu só tivesse clicado em travar tela"): trava PRIMEIRO (craft-lock — acorda no wallpaper borrado) e suspende com `systemctl suspend -i` — inibidores de sono de apps (navegador/players) IGNORADOS, que era a morte calada do suspend antigo. Fallback labnag preservado (e o labnag aberto também vira toggle). O menu nasce SOB O BOTÃO (--at=power). Toda abertura e toda falha deixam linha no `menus.log` (incluída a recusa do Sair da sessão — cinta v2.9.0/E65).

**Como rodar:** clique ESQUERDO no botão ⏻ da barra (custom/power) — a lei dos dois botões v2.7.0: a barra é INTERFACE e clica com o ESQUERDO; o direito fica para o desktop (onde não há botão). O 2º clique no MESMO botão fecha (toggle por pid).

**Reverter:** n/a — o motor é o fuzzel do sistema; as entradas moram neste script.

**Depende de:** craft-menu (fuzzel), craft-lock, systemctl (ações via polkit — ver `49-elite-desktop.rules`).

---

## craft-menu (v4.2 — O MOTOR QUE ABRE, ANCORA E TOGGLA) — `/usr/local/bin/craft-menu`

**O quê:** o menu da distro — `craft-pick` (o seletor universal da casa sobre o `craft-portal-chooser --pauta`) (a era GTK nunca abriu no rig: duas reescritas, dois funerais — história na v3). As TRÊS CURAS v2.6.0 (prints do rig 26/out, o dono: "solucione tudo de uma vez por todas"):

1. **LISTA PURA** — `--hide-prompt` mata a linha de digitação inteira: sem o nome ('Sessão:', 'Encerrar:'), sem o "risco |" que ficava na frente ("tirar esse risco"). Digitar ainda filtra, às escondidas; `--minimal-lines` encolhe a janela para o tamanho da lista.
2. **ANCORA NO BOTÃO** — `--anchor top-right` + `--x-margin` calibrado POR SLOT (`--at=power|bgapps|network|drawer`): o menu nasce SOB O BOTÃO que o chamou ("não seria melhor ficar onde ela for aberta?"), não no centro da tela. A barra de 36px empurra a layer pelo exclusive zone; submenus herdam o slot do pai.
3. **LEI DETERMINÍSTICA** — o toggle e o cross-dismiss deixaram de depender da física do foco (que o rig DESMENTIU: "clico de novo e não fecha, um não anula o outro"): o pid do fuzzel vivo fica em `$XDG_RUNTIME_DIR/elite-menus.<uid>`; 2ª chamada do MESMO título mata e sai 2 (toggle); título diferente mata e abre o novo (cross-dismiss). Probe `fuzzel --help` degrada graciosamente em fuzzel velho. E `id -u`, NUNCA a variável UID do bash (dash não a tem — sob `set -u` era morte rc=2 silenciosa que o chamador lia como toggle benigno; flagrado no smoke test).
4. **O DISMISS É LEI DO COMPOSITOR (v4.2/v2.9.0 — a gaiola morreu)** — o clique fora do menu é entregue pelo labwc ao DESKTOP e o rc.xml executa `craft-menu-dismiss` nele: esquerdo FECHA e não abre nada (o "fechar clicando fora" do dono, sem vazar pro menu-raiz); direito FECHA e abre o menu-raiz NO LUGAR. Sem menu aberto, o dismiss é um no-op de ~1ms (o esquerdo do desktop segue MUDO na prática). ESTE SCRIPT não fala mais com a dock: sem pedido, sem ack, sem espera — o menu nasce no frame em que é chamado. E o `trap EXIT` limpa o state do toggle em TODO fechamento (sem pid zombie).

```bash
craft-menu --title='Sessão' --at=power 'Sair da sessão' 'Suspender'   # argv
printf '%s\n' 'brave (pid 123)' | craft-menu --title='Encerrar' --at=bgapps   # stdin
craft-menu --title='Senha Wi-Fi' --at=network --ask='Senha' </dev/null   # modo entrada
```

**Gramática de saída (contrato com os 6 chamadores — intocada):** escolha no stdout · exit 0 · fechado sem escolha (ESC / clique fora) = **exit 1** (fechar NUNCA é falha) · **exit 2** = TOGGLE real (a 2ª chamada do mesmo título fechou) · **143** = morto por SIGTERM (cross-dismiss) · outros = falha REAL (stderr vivo para o chamador logar + avisar e SOME).

**Como rodar:** pelos módulos que abrem menu — Sessão (craft-power), Encerrar (craft-bgapps), idle (craft-idle), rollback (craft-rollback), sair (craft-logout), rede (craft-connect). TODOS por clique ESQUERDO (a lei dos dois botões v2.7.0: a barra é interface; o direito é do desktop).

**Depende de:** fuzzel ≥ 1.10 (anchor/hide-prompt — a ISO carrega o corrente), sh. O rice do menu morto (menu.css) foi aposentado.

---


## craft-bgapps (v4.2 — SÓ PROGRAMA DO DONO) — `/usr/local/bin/craft-bgapps`

**O quê:** o botão de apps em 2º plano da menu bar (módulo `custom/bgapps`) — só ocupa a barra QUANDO há programa do usuário fora da casca da sessão (texto vazio = some). A LEI v2.3.10 (fica): o que é da SESSÃO nunca aparece, e TODO programa de verdade aparece — varredura do `/proc`/ps REAL do UID, casamento POR PREFIXO (o ps corta o comm em 15 caracteres). A LEI v2.4.0: **UM PROCESSO POR PROGRAMA** — o PRINCIPAL de cada árvore; renderers do Chromium são a sombra, NUNCA entrada; tooltip = DESCRIÇÃO curta. A LEI v2.6.0 (o dono, foto do rig: "continua pegando serviços do sistema que inclusive não encerram — (sd-pam), dconf-service, gvfs-udisks2-vo, gvfs-mtp-volume"):

- **comm NORMALIZADO** — o sd-pam se apresenta como `(sd-pam)` (com parênteses!) e escapava do padrão `sd-pam*`; os parênteses saem antes do casamento. A casca ganhou `dconf*`, `gvfs*` (cobre gvfsd E os monitores gvfs-*), `Xwayland*`, `hyprlock/hypridle/hyprpaper`, `labnag*`;
- **CANDIDATO SEM DISPLAY NUNCA É PROGRAMA** — `/proc/PID/environ` sem `WAYLAND_DISPLAY=`/`DISPLAY=` é assinatura de serviço de fundo (o Brave e o Files conversam com o compositor; sd-pam/dconf/gvfs, nunca);
- **O CRASHPAD SAI DA LISTA (06/nov — a spec do dono: "detecta apenas os subprocessos do Chrome Crashpad — ao fechar por ali o navegador continua aberto")** — o guard do render-pipeline cobrava ` --type=` da cmdline, mas o crashpad_handler é um binário PRÓPRIO do Chromium/Brave SEM a flag — e, órfão (main fechado), virava "programa" na lista cujo fecho não fecha navegador nenhum. A segunda chave é o NOME no cmdline (`crashpad` — o caminho do handler sempre o contém); o comentário antigo jurava crashpad excluído e o código não excluía (a lição E33 do craft-dump v2.6 mordida de novo — o ponheiro agora está no fonte);
- **ENCERRAR DE VERDADE** — SIGTERM, 2s de paciência, SIGKILL em quem aguentou (o dono clica UMA vez);
- **ÃNCORA** — o menu nasce sob o PRÓPRIO botão (--at=bgapps) e abre no clique ESQUERDO (v2.7.0 — a lei dos dois botões; o 2º clique fecha).
- **O NOME HONESTO DO INTERPRETADOR (v4.2/E48 — o dono: "tá pegando python 3, pactl e etc")** — script python invocado DIRETO tem comm = `python3` (o INTERPRETADOR — prova no sandbox e no rig: o craft-audio-route, shebang `env python3`, aparecia como "python 3" e o filho `pactl subscribe` como "pactl"; matar era matar o áudio, e o supervisor ressuscitava). O candidato-interpretador se apresenta pelo SCRIPT do cmdline (caminho que resolve no `/proc/pid/cwd`); sem script real (`-c`/`-m`) é encanamento. O encanamento de áudio/mídia entrou na casca: `pactl*`, `wpctl*`, `playerctl*`, `pulsemixer*`;
- **SOMBRA COM RÉU NOMEADO (v4.2/E48)** — quem é cortado como sombra deixa linha no `menus.log` nomeando QUEM sombreou (BGAPPS_TRACE nos verbos menu/list; o `status` de 30s NUNCA escreve — teto E36). "Não sei se detecta tudo" tem resposta no papel.

```bash
craft-bgapps status   # JSON do módulo waybar (vazio = botão some)
craft-bgapps menu     # clique ESQUERDO: craft-menu com "nome (pid N)"
craft-bgapps list     # a lista BRUTA no stdout (a forense do "não sei se detecta tudo")
```

**Como rodar:** automático (o waybar executa `status` a cada 30s; clique ESQUERDO abre o `menu`).

**Depende de:** sh, ps, /proc; craft-menu para o menu.

---

## elite-abre-rede — `/usr/local/bin/elite-abre-rede` (a pilha de rede nativa)

**O quê:** a PORTA ÚNICA da rede (E195 T2 → E201): o NetworkManager e o `nmcli` APOSENTARAM — a casa fala `systemd-networkd` + `iwd` + `systemd-resolved` (os masters em `/etc/systemd/network/*.network`, o `/etc/iwd/main.conf` da casa, a regra polkit `50-elite-network.rules` autoriza o wheel). O clique esquerdo no módulo de rede da `craft-bar-rs` e o `W-n` abrem o gerenciador da casa: o `iwgtk` (a GUI do iwd, pinada no [elite-local]); sem ele no disco, a queda honesta é o `iwctl` num foot. O clique DIREITO liga/desliga a interface ativa (`networkctl down`/`iwctl set-property Powered off` — sem senha pela regra polkit) e o scroll troca a preferência cabo/Wi-Fi (`~/.config/elite/net-mode`, com `\n` no fim — F12).

```bash
elite-abre-rede   # W-n · clique esquerdo no módulo de rede
```

**Depende de:** iwgtk (a GUI), iwd + systemd-networkd (a pilha), foot (a queda).

---

## craft-suspend — `/usr/local/bin/craft-suspend`

**O quê:** trava a tela e SÓ ENTÃO suspende (1.0-108): espera o lock do `craft-lock` MAPEAR (a superfície pintada) antes do `systemctl suspend -i` — o `-i` atravessa inibidor nenhum, então o sono pedido pelo dono tem a última palavra e ele nunca acorda em tela preta. É a porta do menu Sessão, do "Suspender agora" do `craft-idle` e do `craft-logout`; o daemon responde pelo `bus.sock` (`BusReq::Suspend`) e devolve o veredito REAL do mergulho.

```bash
craft-suspend
```

**Depende de:** craft-lock, hyprlock, systemctl (logind).

---

## craft-root-gui — `/usr/local/bin/craft-root-gui`

**O quê:** o LANÇADOR ÚNICO de GUIs root (E192 → F10): `craft-root-gui <cmd> [args]` pede a senha UMA vez (pkexec → `elite-root-gui` como root), descobre o display da sessão viva (`WAYLAND_DISPLAY`/`XDG_RUNTIME_DIR`; o root X11 é autorizado no XWayland SOB DEMANDA com `xhost +si:localuser:root` — nunca `+all`) e executa o alvo. O `gparted.desktop` da casa (`Exec=/usr/local/bin/craft-root-gui gparted %f`) e o item **Discos** do `menu.xml` (`craft-root-gui gparted`) passam por aqui; `btrfs-assistant` (Snapshots) idem. O `elite-gparted` e o `elite-root-gui` são as pontes finas de era para o MESMO mecanismo.

```bash
craft-root-gui gparted            # o GParted como root na sessão (Discos)
craft-root-gui btrfs-assistant    # os snapshots
```

**Depende de:** pkexec + o agente polkit da sessão (lxqt-policykit), xhost/xorg-xauth (só para alvos X11).

---

## elite-heal-sessao — `/usr/local/bin/elite-heal-sessao`

**O quê:** o MÉDICO da sessão por uid (`elite-heal-sessao <uid>`): cura o `autostart` (um só lançador `elite-daemon session`, sintaxe sã, zero spawn fóssil, o §10 do escuro no lugar), o `menu.xml` (gramática estrita) e o `rc.xml` (parse sã + a decoração NEGOCIADA — `cura_decoracao_negociada` aposenta o SSD forçado de era com backup e prova XML), o agente polkit ÚNICO e o daemon único (flock E30). O `elite-post-upgrade` o chama para cada home vivo a cada dose; o papel vai no journal.

```bash
sudo elite-heal-sessao 1000
```

**Depende de:** sh, xmllint (o juiz de XML quando existe), o flock do daemon.

---

## craft-pick — `/usr/local/bin/craft-pick`

**O quê:** o SELETOR NATIVO das camadas (1.0-98 → F10): lê as opções do stdin, mostra uma janela GTK4 de camada (`craft-pick -T "título"`) e imprime a escolhida (Esc/fora = vazio, exit 0). Lista curta (≤ 8 itens) nasce com altura NATURAL e largura do conteúdo — zero scrollbar (F10: `propagate_natural_height`); a longa tem busca e scroll. É a janela do `craft-idle menu` (as oito linhas do sono), do `craft-game menu`, do clipboard (`W-v`) e do `craft-flatpak`.

```bash
printf '%s\n' "um" "dois" | craft-pick -T "Escolha"
```

**Depende de:** GTK4 + gtk4-layer-shell (o binário compila no build do pacote).

---

## craft-dock-rs — `/usr/local/bin/craft-dock-rs`

**O quê:** a dock NATIVA em Rust (E134 → F11): GTK4 + gtk4-layer-shell, layer BOTTOM com zona exclusiva, pílula de ícones reais (Gio.DesktopAppInfo), pins do `~/.config/elite/dock-pins`, botões dinâmicos/raw nascidos do snapshot de janelas do `bus.sock` (o `elite-daemon` é o cliente `wlr-foreign-toplevel` — a dock NÃO fala protocolo de foco por fora nem varre `/proc`). O corpo PyGObject (`craft-dock-gui`) e o `craft-dock` Python APOSENTARAM; o `craft-dock` vivo é o toggle/reload por sinal.

- **ESQUERDO num pin** — a política da MESA ATIVA (F11): se o app tem janela na mesa corrente (a presença é a do PROTOCOLO por toplevel_id — `output_enter`/`output_leave`), foca/cicla entre as da mesa; se só tem janelas em OUTRAS mesas, LANÇA uma nova janela na mesa atual (nunca `activate` cross-mesa — o labwc trocaria o viewport); sem janela nenhuma, abre;
- **DIREITO num pin** — nova instância sempre;
- **MEIO** — encerra as janelas do app NA MESA ATUAL (WM_DELETE gracioso, estrito por `app_id`);
- **DEDUP CANÔNICA (F10)** — `firefox` / `firefox.desktop` / `org.mozilla.firefox` são O MESMO app: janelas em qualquer mesa vestem o MESMO botão (o indicador fala da mesa corrente);
- **Indicador** — a bolinha `running` só acende com ≥ 1 janela presente na mesa ativa;
- **`craft-dock toggle`** (W-S-d, SIGUSR1) e **`craft-dock reload`** (`craft-pin`, SIGUSR2).

**Depende de:** GTK4, gtk4-layer-shell, o `bus.sock` do `elite-daemon` (o foco é NATIVO do protocolo nele — sem daemon os verbos de foco degradam ao lançamento com voz no log).

---

## craft-shot — `/usr/local/bin/craft-shot`

**O quê:** capturas de tela (grim + slurp + wl-copy). `area` = região selecionada com o mouse → clipboard + arquivo; `full` = tela inteira → arquivo. O arquivo nasce em `~/Pictures/shot-YYYYMMDD-HHMMSS.jpg`.

```bash
craft-shot area   # região → clipboard + arquivo
craft-shot full   # tela inteira → arquivo
```

**Como rodar:** atalhos do `rc.xml`: `Print` (região) e `S-Print` (tela inteira) — as teclas NATIVAS de F16.2 — com `W-S-p` (região) para o teclado 75% sem Print (E136; v161: o W-p de era virou o seletor de projeção `craft-display-switch menu`). O botão de print da barra morreu ("melhor remover") — os verbos vivem no teclado.

**Depende de:** grim, slurp (área), wl-clipboard, notify-send (opcional).

---

## craft-bat — `/usr/local/bin/craft-bat`

**O quê:** relatório de bateria (nível + estado) em notificação — a CLI de bolso para o dono checar a bateria sem abrir nada. **v2.10.5:** leitura direta de /sys/class/power_supply (upower saiu da equação — não estava na ISO e o antigo `set -e` matava o script calado em máquina sem bateria); o clique no módulo de bateria da waybar chama este script.

```bash
craft-bat
```

**Depende de:** sh, /sys/class/power_supply.

---

## craft-audio / craft-audio-route — APOSENTADOS (2.0)

**Estado:** a central de áudio e o roteador Python APOSENTARAM na 2.0 — o áudio é do `elite-daemon` (roteamento de sinks por evento do PipeWire: o fone/rádio que chega vira default, o HDMI cede à analógica, o piso da voz E140 e o fallback zerado F12) e a voz é a pílula de volume/mic da `craft-bar-rs`; a GUI de mixagem é o `pwvucontrol` (atalho `C-A-m` — F16.2: herda o posto do W-a de era; o `pavucontrol` saiu na E138).

---

## craft-bars / craft-connect / craft-menu / craft-menu-dismiss / craft-bgapps / craft-pin-pick / craft-player / craft-power / craft-drawer — APOSENTADOS (2.0)

**Estado:** estes bins Python saíram da árvore. O supervisor da sessão é o `elite-daemon session`; a rede é `elite-abre-rede` + iwd/networkd; os menus de camada são o `craft-pick`; a fixação da dock é o `craft-pin` editando o `dock-pins`; o player é a pílula MPRIS2 da barra; o menu Sessão é o ⏻ da `craft-bar-rs` (com o `craft-logout`/`craft-suspend` como portas); a gaveta de apps é o `craft-apps` (W-a — F16.2: herda o posto do W-d/Super_L de era).
