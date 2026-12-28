# MODO MANUTENÇÃO — o contrato da era pós-1.0-181.0

A decisão do dono no fechamento da 181: o projeto entra em **manutenção**.
Este documento é a régua do que segue vivo, do que não acontece mais e da
fila nomeada que resta — nada escondido, tudo com o porquê.

## O que SEGUE vivo (a guarda)

- O diário docs-only da guarda (E-auditoria/E-atualização — a cadência
  das 02:00/18:30): contratos E33 dos diffs, a lei das tags/releases
  (L4/L5), os modos 0755, a porteira do commit puro.
- O CI: as 4 suítes (lint → build → verify → verify-install) em todo
  push; o release gated com o re-hash dos assets (GATE 2).
- A suíte de contratos (`tests/phases/*`): a porta que impede o
  regresso — todo bug provado ganha contrato antes da cura. **A fase 20
  roda LOCAL contra a árvore do ref antes de todo selo** (a lição da
  181: foi ela que flagrou o flip do swaync contra a lei v178).
- As leis de sempre: E41 (pkgrel SÓ no commit de fechamento), E101
  (config do dono intocável), E128 (zero auto-update), zero daemon novo,
  root-GUI só pelo craft-root-gui.

## O que NÃO acontece mais

Feature nova, bin novo, daemon novo, refactor especulativo. A lição da
180.0 é a régua: "corrigir somente o que estava provado — zero refactor
especulativo".

## A fila nomeada (cada item com o porquê)

| Item | O porquê | O gatilho |
|---|---|---|
| KPKG eac | o rastreio de versão da dose/post-transaction aponta `linux-cachyos-bore`; no rig eac o aviso "REINICIE" fica cego para o kernel que joga | fase própria (probe do kernel instalado: bore OU eac) |
| swaync time-format | o formato absoluto %H:%M não existe no swaync (esquema strict; feature request #760 aberta upstream); o relativo é inglês hardcoded (lei v178) — a casa fica no absoluto neutro | upstream #760 entregar formato configurável |
| P6 cosméticos | systemd-homed (mascarar), pino bluez do easyeffects (config do dono), filtro wireplumber Intel 7260, `set-local-rtc 0` (SÓ sem dual-boot), snapper 53×50 (só monitorar) | decisão/gesto do dono |
| Fósseis de home | `hydra-plus.desktop.bak`, `~/.config/hydra-plus.bak-*` — E101, a casa não toca | limpeza manual do dono |
| Flip ISO bore→eac | NÃO se justifica: o kernel EAC não mora no repo cachyos-v3 da ISO e a maquinária (preset/install-stage/dose/hook) é toda âncora bore; o desenho F21 é on-demand | só se o desenho mudar |

## O aceite de manutenção (a régua de todo futuro PR)

CI 4 suítes verdes em checkout limpo · craft-doctor limpo · logout sem
failed · sbctl verify/entrada EAC vivos · 0 órfãos · add∩remove=∅ ·
nenhum chamador vivo quebrado · contratos da suíte zero delta.
