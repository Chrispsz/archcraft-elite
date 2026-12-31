# ESTRUTURA — o mapa do repositório (E52)

> O dono: "um repositório refeito pois esse tá muito bagunçado". O repo não
> estava bagunçado por falta de organização — estava bagunçado por FALTA DE
> MAPA. Este arquivo é o mapa. Nada aqui é decoração: cada diretório tem um
> dono, um papel e uma lei.

## A regra de ouro

**`elite/` é o sistema. Todo o resto existe para servir `elite/`.**

## O mapa

```
archcraft-elite/
├── elite/                      ← O SISTEMA (a única fonte da verdade)
│   ├── airootfs/                   o corpo: tudo que a ISO entrega e o
│   │   ├── usr/local/bin/            elite-system empacota (craft-*, elite-*)
│   │   ├── etc/systemd/system/       units da casa (sessão, hooks; timer
│   │   │                             vivo: elite-keyring-fix.timer)
│   │   ├── usr/lib/systemd/          system-sleep/elite-* e units --user
│   │   ├── usr/share/                temas, glib schemas, ícones, portal
│   │   └── etc/skel/                 o rice nasce aqui (configs de usuário)
│   ├── fragments/                  ISO-only: customization (Calamares, boot,
│   │                               pacman) composta por apply-overlay.sh;
│   │                               NÃO entra no pacote elite-system
│   ├── packages.add                o MANIFESTO da ISO (o que nasce instalado)
│   ├── packages.remove             o VETO (o que nunca mais volta)
│   └── pacman-repos.build.add      os repos do build
├── crates/                     ← O WORKSPACE RUST (7 membros)
│   └── elite-core · elite-daemon · craft-bar-rs · craft-dock-rs ·
│       craft-dump-rs · craft-tools · craft-portal-chooser
├── .ci/                        ← A ESTEIRA
│   ├── build.sh                    FONTE ÚNICA dos PKGBUILDs (elite-system
│   │                               nasce aqui; nada de template solto)
│   └── guard-pkgrel.sh             a lei E41 executável (o delta cobre o
│                                   staging real do build.sh; conteúdo mudou
│                                   ⇒ pkgrel subiu, ou o push é vermelho)
├── .github/workflows/          ← OS PORTÕES
│   ├── tests.yml                   a suíte (todo branch/PR/tag v*)
│   ├── build.yml                   ISO por tag v* ou dispatch manual; o
│   │                               release exige lint+suite+build+verify+
│   │                               verify-install verdes
│   ├── publish-packages.yml        o CANAL DIÁRIO (push main → prerelease
│   │                               testing [elite-local])
│   ├── promover-testing.yml        promove testing → stable (dispatch humano)
│   └── verify-install.yml          a instalação provada (QEMU; dispatch ou
│                                   workflow_call do build)
├── tests/                      ← A SUÍTE (15 fases em cadeia)
│   ├── lib/                        o ambiente (mocks, extract.sh, core)
│   ├── phases/10…63                estrutura → estática → unidade → rigs
│   │                               executivos → veredito (60 por último)
│   ├── hardware/run.sh             matriz de 6 perfis em sandbox hermético
│   ├── ci-runtime-smoke.sh         smoke do pacote no labwc headless
│   ├── session_smoke/run.sh        smoke da sessão no rig
│   └── iso-qemu/run.sh             boot da ISO no QEMU
├── scripts/                    ← FERRAMENTAS DO MANTENEDOR
│   ├── apply-overlay.sh            a ponte repo → airootfs/ISO
│   ├── log-forensics.sh            forense determinística do log de build
│   ├── qemu-boot-test.sh           boot-test da ISO no QEMU
│   ├── dev-sync.sh                 hot-reload da UI/serviços no rig
│   ├── ci-health-check.sh          vigia da CI (gh ou REST)
│   ├── elite-mega-dump.sh          relatório único pós-dose (read-only,
│   │                               zero Python, sem sudo)
│   └── …                           auditorias, dumps e histórico operacional
├── docs/                       ← O PAPEL
│   ├── ESTRUTURA.md                este mapa
│   ├── ARCHITECTURE.md             mapa canônico da arquitetura
│   ├── BUILDING.md                 pipeline de build em detalhe
│   ├── VERIFICATION.md             o que cada gate prova (e o que não)
│   ├── SCRIPTS.md                  o índice dos bins e scripts
│   ├── SYSTEM-CONTRACTS.md         as leis invariantes da casa
│   ├── KNOWN_ISSUES.md             registro vivo da auditoria
│   ├── AUDIT_SUMMARY.md            última auditoria e seus limites
│   ├── SECUREBOOT-GAMING.md        Secure Boot + EAC no rig
│   ├── VERIFY-QUEUE.md             fila de verificação na bancada
│   ├── FUTURO.md / FORMA-FINAL.md  desenho e evolução
│   ├── gestao/ · releases/ · archive/ · arquitetura/ · skills/
│   │                               diários e registros históricos
│   └── CHANGES.md                  delta histórico vs. upstream
└── README.md                   ← a porta de entrada (porteira E45/D1:
                                   todo craft-*/elite-* citado existe)
```

## As leis que mantêm o mapa limpo

1. **Fonte única**: um script de casa vive em `elite/airootfs/usr/local/bin/`
   e em lugar NENHUM mais. O PKGBUILD do `elite-system` nasce do
   `.ci/build.sh` (gerado) — não existe cópia para desincronizar.
2. **O pacote único (E50)**: TODO o código de casa viaja em UM pacote
   (`elite-system`) com UM número. Quem quiser saber "qual é a versão do
   sistema da Elite?" olha UM número: `pacman -Q elite-system`.
3. **Lei E41**: conteúdo de casa mudou ⇒ pkgrel sobe NO MESMO commit (o
   guard cobra; sem isso o `-Syu` pula a cura em silêncio).
4. **Dois canais, uma stable**: o canal diário (`publish-packages.yml`)
   publica builds de validação APENAS na prerelease `testing`; a release
   estável (`releases/latest`) nasce de tag `v*` no `build.yml` e só recebe
   a promoção humana explícita `testing → stable` (`promover-testing.yml`).
5. **A suíte é a porteira**: 15 fases em cadeia; fase morta = NO-GO; o CI
   nunca é o primeiro a ver uma classe de defeito (a lição E49.1).

## Como navegar (as perguntas mais comuns)

| Pergunta | Resposta |
|---|---|
| "Onde mexo num script de casa?" | `elite/airootfs/usr/local/bin/<script>` |
| "Onde está o PKGBUILD do elite-system?" | Dentro do `.ci/build.sh` (o molde `molde_pkbuild` — sh puro com `@marcas@`, o heredoc Python morreu; fonte única) |
| "Onde vive o juiz de XML/INI/YAML da casa?" | `crates/craft-tools/src/audit.rs` + o bin `craft-audit` (viaja no pacote — o rig nunca fica sem juiz) |
| "Onde habilito/desabilito algo da ISO?" | `elite/packages.add` / `elite/packages.remove` |
| "Cadê o timer de atualização?" | Não existe: a cadência morreu; `craft-update` roda sob demanda (`--check`, `--sistema`, `--canal`, `--adotar`). O único timer vivo é o `elite-keyring-fix.timer` |
| "Por que meu push ficou vermelho?" | A suíte ou o guard E41 — a mensagem do assert nomeia o réu |
| "Qual a versão do sistema?" | `pacman -Q elite-system` (UM número para olhar) |
| "Onde coleto o relatório pós-atualização?" | `scripts/elite-mega-dump.sh` (read-only, zero Python, sem sudo) |
