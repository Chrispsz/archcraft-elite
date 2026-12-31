#!/usr/bin/env bash
# ═══════════════════════════════════════════════════════════════════════════
# scripts/ci-health-check.sh — O VIGIA DE CLI DA CI (E201 F2)
# ═══════════════════════════════════════════════════════════════════════════
# O retrato rápido da saúde do GitHub Actions da casa, direto no terminal
# da bancada: os últimos runs da Test Suite, do Canal testing e da suíte
# de release, com o veredito (conclusion) de cada um — sem abrir o
# navegador.
#
# A escada de credencial (a lei: NUNCA grava token em disco):
#   1. `gh` instalado E autenticado → gh run list / gh api (a via oficial);
#   2. sem gh, mas com $GH_TOKEN (ou GITHUB_TOKEN) no ambiente → API REST
#      via curl (o token vive SÓ em memória, no header do curl);
#   3. sem NENHUMA credencial → aviso informativo e exit 0 (o vigia de
#      CLI é informativo por natureza: a falta de credencial na bancada
#      NÃO é quebra — não há hard-fail).
#
# Uso: scripts/ci-health-check.sh [repo] [n-runs]
#      repo default = Chrispsz/archcraft-elite (ou $GITHUB_REPOSITORY)
set -uo pipefail

REPO_ARG="${1:-${GITHUB_REPOSITORY:-Chrispsz/archcraft-elite}}"
N_RUNS="${2:-5}"

# sem NENHUMA credencial: o aviso honesto e a saída limpa (exit 0 SEMPRE
# neste ramo — o vigia informativo nunca derruba a bancada)
sem_credencial() {
    printf '%s\n' \
        "ci-health-check: sem credencial para consultar o GitHub Actions." \
        "  A escada: instale e autentique o gh (gh auth login), OU exporte" \
        "  GH_TOKEN no ambiente (o token vive só em memória, nunca em disco)." \
        "  Sem credencial o vigia é silêncio honesto — exit 0, sem hard-fail." >&2
    exit 0
}

# M8 — FONTE ÚNICA dos workflows vivos: arquivo .yml ↔ nome do workflow.
# Os dois modos (gh e REST) leem ESTA lista; os mortos do PR #1
# (iso-monthly, maintenance*, publish-artifact) não entram.
WORKFLOWS=(
    "tests.yml|Test Suite"
    "publish-packages.yml|Canal testing [elite-local]"
    "promover-testing.yml|Promover testing → stable"
    "build.yml|Build Elite ISO"
    "verify-install.yml|Verify Install (QEMU)"
)

# ── a escada: gh autenticado primeiro, REST com token depois ────────────
if command -v gh >/dev/null 2>&1 && gh auth status >/dev/null 2>&1; then
    printf '── ci-health-check (gh): %s — últimos %s runs\n' "$REPO_ARG" "$N_RUNS"
    for item in "${WORKFLOWS[@]}"; do
        wf="${item#*|}"
        printf '\n── workflow: %s\n' "$wf"
        gh run list --repo "$REPO_ARG" --workflow "$wf" --limit "$N_RUNS" \
            --json displayTitle,status,conclusion,createdAt \
            --template '{{range .}}{{.createdAt}} · {{.status}} · {{.conclusion}} · {{.displayTitle}}
{{end}}' 2>/dev/null || printf '   (workflow ausente ou sem runs ainda)\n'
    done
    exit 0
fi

TOKEN="${GH_TOKEN:-${GITHUB_TOKEN:-}}"
if [ -n "$TOKEN" ]; then
    printf '── ci-health-check (REST): %s — últimos %s runs\n' "$REPO_ARG" "$N_RUNS"
    for item in "${WORKFLOWS[@]}"; do
        wf="${item%%|*}"
        printf '\n── workflow: %s\n' "$wf"
        curl -fsSL --max-time 30 \
            -H "Authorization: Bearer ${TOKEN}" \
            -H "Accept: application/vnd.github+json" \
            "https://api.github.com/repos/${REPO_ARG}/actions/workflows/${wf}/runs?per_page=${N_RUNS}" \
            2>/dev/null \
        | grep -E '"(status|conclusion|created_at)"' \
        | head -n $(( N_RUNS * 3 )) \
        || printf '   (workflow ausente, sem runs, ou a API recusou — ver o token)\n'
    done
    exit 0
fi

sem_credencial
