#!/usr/bin/env bash
# Five interleaved rounds: each round flashes both images once (one run per
# flash, via rind-results' `cargo xtask run-all --runs 1`, flash at 80 MHz),
# base first in odd rounds and pr first in even rounds.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
# XTASK: rind-results' tools/xtask binary (`cargo build --release -p xtask`).
xtask=${XTASK:?set XTASK}
export ESPFLASH=${ESPFLASH:-espflash}
port=${PORT:-/dev/ttyACM0}
for r in 1 2 3 4 5; do
    if (( r % 2 )); then order="base pr"; else order="pr base"; fi
    for side in $order; do
        echo "== round $r $side $(date -u +%FT%TZ)"
        "$xtask" run-all "$here/img-$side" --port "$port" --runs 1 --out "$here/raw/round-$r"
    done
done
echo "== done $(date -u +%FT%TZ)"
