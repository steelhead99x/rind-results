<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# RindBench All v14.2 (rind-devbench): Galaxy A16, one Full run, 2026-11-22

This is the Android companion to the iPad Full runs in [devbench-v14.1-ipad-full-2026-11-22](../devbench-v14.1-ipad-full-2026-11-22/README.md). The app is the all-library device app, `rind-devbench`. Its report is a bench-report host result (schema 1) with `device`, `timing` and `toolchain` blocks added.

The phone has **one Full run**: 3 rounds of 10 samples of 100 ms each, with a 300 ms warm-up per row. In the report, `ns` is the median of the per-round medians, and `ns_low` / `ns_high` are the min and max per-round median. Thermal state was not recorded, and Android does not let the app pin a core. It is one run on one phone, not the three host runs that a `results/<host>/<sha>/` publish needs, so it sits under `diag/`.

The default report operations and the extra "More:" groups were all on. That is 1,850 rows, against 570 in the Quick set from [devbench-v14.1-ipad-android-2026-11-20](../devbench-v14.1-ipad-android-2026-11-20/README.md), which left the extra groups off. Every one of those 570 row IDs is also in this run.

## What was measured

| | Galaxy A16 |
|---|---|
| Device | Samsung SM-A166U1, Exynos s5e8535 (6 × Cortex-A55 at 2.0 GHz, 2 × Cortex-A78 at 2.4 GHz) |
| OS | Android 16 (SDK 36) |
| App | RindBench All 14.2 |
| rind commit | `7c3158d5` |
| Started (UTC) | 2026-11-22 21:28:19 |
| Finished (UTC) | 2026-11-22 23:47:19 |
| Rows | 1,850, 0 errors; each round has the same 1,850 row IDs |
| Libraries | rind, aws-lc-rs, ring, RustCrypto, graviola, libcrux, OpenSSL (vendored), verified-garbage, fips205. No rind (DIT held): that column is built only for Apple targets. |
| Toolchain | rustc 1.98.1, `aarch64-linux-android` |

## Files

- `a16/`: the run, as the app sent it. `<run_id>.json` is the bench-report document. `<run_id>.jsonl` is the full run log: a `start` line with config, crate versions and device, then every `row` with its ten samples, then `round`, `done` and the same `report`. No number was edited.
- `tools/headline.py`: the same script as the iPad Full set. It prints rind and the other libraries for the headline operations, straight from the `.json`.
- `headline.txt`: its output for this run. Read the numbers there; this README does not copy them.

`verified-garbage` and `rind-dit-held` are never counted as "fastest" in quest tables.

(Written by Grok Bot)
