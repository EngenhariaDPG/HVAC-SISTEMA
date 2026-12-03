#!/usr/bin/env bash
# Confere o Eng HVAC inteiro antes de um commit: formatação, clippy, testes de todos os crates,
# a janela no alvo Windows, as telas e os limites de tamanho do código.
# Uso (na raiz): bash hvac/ferramentas/conferir.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
# todos os crates menos a janela (que só compila para Windows; conferida abaixo com o alvo certo)
CRATES=$(cargo metadata --no-deps --format-version 1 | python3 -c "import json,sys; print(' '.join('-p '+p['name'] for p in json.load(sys.stdin)['packages'] if p['name']!='hvac-desktop'))")
cargo fmt --all -- --check
cargo clippy $CRATES --all-targets -- -D warnings
cargo test $CRATES
(cd app && pnpm check && pnpm test && pnpm build:hvac)
cargo clippy --target x86_64-pc-windows-gnu -p hvac-desktop -- -D warnings
python3 hvac/ferramentas/metricas.py --conferir
echo "Eng HVAC conferido."
