# kixel-ai/rind#1432 load-aware benchmarking sweep, alienware-001, 2026-12-11

- Host: alienware-001, Intel Core Ultra 9 275HX (24 cores, 1 thread per core), pinned to CPU 5, governor powersave / EPP balance_performance. See env.txt.
- Measured: kixel-ai/rind#1432 head `cb019f4a88f435a685a8ec7a98f79936ca279ef5` (branch quest/m2/bench/load-aware-benchmarking). This is a PR head, not an upstream main commit.
- Runner: run-1432-when-quiet.sh waited for 2 quiet load checks in a row, then ran `nix develop --command quest gate benchmarks/load/collect {sweep,quiet,shared} --cpu 5 --rounds 5` and `benchmarks/load/summarize sweep quiet --shared shared --first-look 5`.
- Timeline (PST): runner started 19:18; host went quiet at 20:16:15; sweep 20:16 to 20:27:52, quiet rerun to 20:30:05, shared to 20:31:21; summarize rc=0. Each phase took 1 attempt.
- Files: raw/{sweep,quiet-rerun,shared}.json and their attempt logs, ratios.csv (28 rows), run.log, STATE.

## Findings (median_ratio is rind/lib; control spread is median_control_spread)
- sha256/16KB: steady at 0.97-0.99 from 0% to 75% sibling load. At 100% load it moves to 1.041 (shift +0.059, CI width 0.088, control spread 1.128). That is the only row that crosses 1.0.
- aes128-gcm/16KB: 0.527-0.551 at every load level. CI width grows to about 0.10 at 25% and 75% load, and control spread reaches 1.06-1.11 once load is on (5/5 rounds have control > 1.02).
- argon2id-16MiB: 0.634-0.657. Shift stays at or under 0.022 even at 75-100% load.
- ed25519-verify: 0.634-0.667. The largest shift is +0.027 at 75% load.
- Quiet rerun compared with the sweep at 0%: every row agrees within 0.009, and shared agrees within 0.009 of quiet.
- In short, load shifts the ratios by about 0.03 or less until the sibling load reaches 100%, where SHA-256 16 KB is the one row that flips to rind being slower.
