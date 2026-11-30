<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Jetson Orin Nano, three `admin/bench-report` runs at steelhead99x/rind `d7f03362`, 2026-11-29

These are schema-1 host JSONs from `admin/bench-report run` on a Jetson Orin Nano (host `jetson-orin-nano`, Cortex-A78AE, 6 logical CPUs, Ubuntu 24.04.5 LTS, Linux 6.8.12-1021-tegra), pinned to CPU 4. The rind commit is `d7f03362879a1d263a788dc061a7bc4f9e554e3b` (`main` as of this run, the libcrux Poly1305 work from steelhead99x/rind#367). rustc 1.98.1. Each run has status `ok`, 665 results, `load.noisy` false, and an empty `refused` map. Build-cost collection was skipped (`HOSTRUN_SKIP_BUILD_COST`).

This is not a replacement for the published [`../../jetson-orin-nano/`](../../jetson-orin-nano/RESULTS.md) tree at rind `98568332`, or for the diagnostic set at [`../jetson-orin-nano-7c3158d5-2026-11-28/`](../jetson-orin-nano-7c3158d5-2026-11-28/README.md). Those were left unchanged.

`cargo xtask host-report` / `admin/bench-report render --from` was not run, and no `benchmarks/gaps.toml` decisions were invented. This host is unofficial for the weekly fleet.

## Runs

Times below are the host JSON `started`/`finished` values (UTC). `run-*.pc.txt` records the same window.

| Run | Started (UTC) | Finished (UTC) | `load.noisy` | other busy CPUs during run (limit 1.0) | results |
|---|---|---|---|---:|---:|
| run-1 | 2026-11-29 22:24:21 | 2026-11-29 22:56:31 | no | 0.02 | 665 |
| run-2 | 2026-11-29 22:56:42 | 2026-11-29 23:10:38 | no | 0.02 | 665 |
| run-3 | 2026-11-29 23:10:48 | 2026-11-29 23:24:50 | no | 0.02 | 665 |

The wrapper recorded `runs-done` at 2026-11-29 23:24:50 UTC and `rind-tests-after rc=0` at 2026-11-29 23:32:24 UTC.

## Gaps

`gaps_of()` at SLOWER=1.1, every library except rind and rind variants as a rival (OpenSSL and verified-garbage count). There is one official gap, and only in run-2:

| Run | Ratio | Operation | vs |
|---|---:|---|---|
| run-1 | 1.004976× (not a gap) | rustls-resumed-handshake-threads/x25519 | graviola |
| run-2 | 1.302021× | rustls-resumed-handshake-threads/x25519 | graviola |
| run-3 | 0.994881× (not a gap) | rustls-resumed-handshake-threads/x25519 | graviola |

That run-2 cell is a single-run outlier (`load.noisy` is false; `other_busy_cpus_during_run` is 0.02). `benchmarks/gaps.toml` has no entry for this unofficial host.

Near, not official gaps (1.05× to 1.1× in at least one run):

| Operation | run-1 | run-2 | run-3 | vs |
|---|---:|---:|---:|---|
| argon2id-64MiB-t3-p4 | 1.099577× | 1.087980× | 1.080834× | rustcrypto |
| p384-ecdsa-sign | 1.051136× | 1.057060× | 1.058011× | verified-garbage |
| sha256/64B | 1.054100× | 1.052484× | 1.044899× | graviola |
| quic-header-protection/aes256 | 1.008166× | 1.047099× | 1.053425× | aws-lc-rs |

Compared with the `7c3158d5` diagnostic set, p384-ecdsa-sign is no longer a gap (it was 1.346660× / 1.347057× / 1.342817× vs verified-garbage), and chacha20poly1305/16KB is no longer a gap (it was just over 1.1× vs verified-garbage).

## Files

- `run-1.json`, `run-2.json`, `run-3.json`: the schema-1 reports, unchanged.
- `run-1.pc.txt`, `run-2.pc.txt`, `run-3.pc.txt`: `pc_started` / `pc_finished`.
- `runs.log`: the three-run wrapper's start, exit status, and pinned core.
