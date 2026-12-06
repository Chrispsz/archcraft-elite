#!/bin/sh
# tests/lib/sem_unwrap.sh — O JUIZ F28 (1.0-148): ZERO .unwrap() em runtime
# ─────────────────────────────────────────────────────────────────────────
# A REGRA ZERO da missão 1.0-148: caminhos falíveis de runtime NOS BINÁRIOS
# Rust (timers GLib, D-Bus, sockets IPC, I/O, parsing, MUTEXES) não podem
# vestir .unwrap()/.expect() — com panic="abort" (E151) o pânico em thread
# de produção é o SIGABRT do coredump de 20:15:33. A classe real da casa:
# .lock().unwrap() sobre mutex global (envenenamento = abort); os 58 réus
# de era viraram unwrap_or_else(|e| e.into_inner()) — o dado do mutex
# envenenado segue ÍNTEGRO (o pânico de UM fio não estraga o mapa dos
# clientes do bus).
#
# O JUÍZO é mecânico e honesto:
#   · o awk descasca o módulo #[cfg(test)] (o teste pode desmontar com
#     à vontade — assert! é a linguagem DELE);
#   · .unwrap() em código vivo = RÉU (nenhuma exceção);
#   · .expect( só veste com o CARIMBO "invariante de compilação" na
#     MESMA declaração (regex literal travado no fonte / invariante
#     julgada uma linha acima — a classe que não é caminho falível);
#     sem carimbo = réu.
# Saída: "UNWRAP=0 CLEAN" ou os réus nomeados; rc 1 trava a porteira.
# ─────────────────────────────────────────────────────────────────────────
[ -n "${ELITE_ROOT:-}" ] || ELITE_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
rc=0
reus=""
for f in "$ELITE_ROOT"/crates/*/src/*.rs "$ELITE_ROOT"/crates/*/src/bin/*.rs; do
    [ -f "$f" ] || continue
    # o corpo vivo: tudo antes do módulo de testes (arquivos sem testes
    # são julgados inteiros); o carimbo "invariante de compilação" vale
    # para o expect da MESMA linha OU das duas seguintes (a declaração
    # quebra em duas linhas: o .expect( mora sozinho na de baixo)
    achados="$(awk '
        /#\[cfg\(test\)\]/ { dentro=1 }
        dentro { next }
        /invariante de compilação/ { carimbo=2; next }
        { if (carimbo > 0) { carimbo--; protegida=1 } else { protegida=0 } }
        /\.unwrap\(\)/ { printf "%s:%d: .unwrap() em runtime\n", FILENAME, FNR }
        /\.expect\(/ && !protegida { printf "%s:%d: .expect() sem carimbo de invariante\n", FILENAME, FNR }
    ' "$f")"
    [ -n "$achados" ] && reus="$reus$achados${reus:+
}"
done
if [ -n "$reus" ]; then
    printf 'UNWRAP=RÉUS\n%s' "$reus"
    rc=1
else
    echo "UNWRAP=0 CLEAN (juiz F28: zero .unwrap() runtime · .expect() só com carimbo de invariante)"
fi
exit $rc
