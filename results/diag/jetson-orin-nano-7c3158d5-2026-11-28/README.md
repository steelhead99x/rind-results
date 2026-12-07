<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Jetson Orin Nano, three `admin/bench-report` runs at steelhead99x/rind `7c3158d5`, 2026-11-28

These are schema-1 host JSONs from `admin/bench-report run` on a Jetson Orin Nano (host `jetson-orin-nano`, Cortex-A78AE, 6 logical CPUs, Ubuntu 24.04.5 LTS, Linux 6.8.12-1021-tegra), pinned to CPU 4. The rind commit is `7c3158d5adb6604e3288e140ba09166f5c44a686`, the merge of steelhead99x/rind#287 (`bench/two-pass-pinned-cpus`) into `main` on 2026-11-22. That commit is an ancestor of current `main`. rustc 1.98.1. Each run has status `ok`, 570 results, and an empty `refused` map. Build-cost collection was skipped (`HOSTRUN_SKIP_BUILD_COST`).

This is not the same set as the published [`../../jetson-orin-nano/`](../../jetson-orin-nano/RESULTS.md) tree, which is at rind `98568332` and was left unchanged.

## Runs

Times below are the host JSON `started`/`finished` values (UTC). `run-*.pc.txt` records the same window from the controlling machine.

| Run | Started (UTC) | Finished (UTC) | `load.noisy` | other busy CPUs during run (limit 1.0) | results |
|---|---|---|---|---:|---:|
| run-1 | 2026-11-28 19:55:49 | 2026-11-28 20:48:27 | no | 0.02 | 570 |
| run-2 | 2026-11-28 20:48:38 | 2026-11-28 21:41:13 | no | 0.02 | 570 |
| run-3 | 2026-11-28 21:41:23 | 2026-11-28 22:34:09 | **yes** | 1.15 | 570 |

Runs 1 and 2 were quiet. Run 3 completed with status `ok` but the harness set `noisy: true` because other busy CPUs during the run exceeded the limit. All three raw JSONs are kept; a gap should be read from the quiet pair, or with the noisy flag in view.

`cargo xtask host-report` was not run, and this tree is not a replacement for `results/jetson-orin-nano/`. That command requires a `gaps.toml` entry for every gap over 1.1×, and none were invented.

## Gaps

`gaps_of()` at SLOWER=1.1, every library except rind and `rind-*` as a rival (OpenSSL and verified-garbage count). On the median of all three runs, and also on the quiet pair alone, there are two gaps. Ratios below are the median of all three runs (the quiet-only ratios are in parentheses):

| Ratio | Operation | vs |
|---:|---|---|
| 1.347057× (quiet 1.346859×) | p384-ecdsa-sign | verified-garbage |
| 1.102210× (quiet 1.101876×) | chacha20poly1305/16KB | verified-garbage |

The published `98568332` jetson tree recorded no gaps over 1.1× on its smaller catalog.

## Files

- `run-1.json`, `run-2.json`, `run-3.json`: the schema-1 reports, unchanged.
- `run-1.pc.txt`, `run-2.pc.txt`, `run-3.pc.txt`: `pc_started` / `pc_finished`.
- `runs.log`: the three-run wrapper's start, exit status, and pinned core.
