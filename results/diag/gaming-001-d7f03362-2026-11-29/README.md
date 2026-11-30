<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# gaming-001, three quiet `admin/bench-report` runs at steelhead99x/rind `d7f03362`, 2026-11-29

These are schema-1 host JSONs from `admin/bench-report run` on gaming-001 (AMD Ryzen 9 5900XT, 16 physical / 32 logical CPUs, Oracle Linux Server 10.3, Linux 6.12.0-208.112.5.4.el10uek.x86_64), pinned to physical core 15, `--jobs 16`, rustc 1.98.1. The rind commit is `d7f03362879a1d263a788dc061a7bc4f9e554e3b` (`main` as of this run, the libcrux Poly1305 work from steelhead99x/rind#367). Each run has status `ok`, 633 results, `load.noisy` false, and an empty `refused` map.

The host has no Nix. The run used `IN_RIND_DEV_SHELL=1` with the pinned rustc 1.98.1, and a prebuilt `swole` from kixel-ai/swole `8486c8e51ea20c81d76a6848fdb2d88d86783d99` (also rustc 1.98.1). Those host-only wiring notes were not committed to the rind tree.

`build_cost` is `failed` on all three runs: the post-run openssl-vendored configure step reported a perl failure (the host lacks Perl's FindBin). The timed benches themselves completed with status `ok`; no result number was edited.

`cargo xtask host-report` / `admin/bench-report render --from` was not run, and no `benchmarks/gaps.toml` decisions were invented. This host is unofficial for the weekly fleet.

## Runs

Times below are the host JSON `started`/`finished` values (UTC). `run-*.pc.txt` records the same window. The wrapper's elapsed times (1010 s, 1008 s, 1004 s) include the failed build-cost attempt after `finished`.

| Run | Started (UTC) | Finished (UTC) | `load.noisy` | other busy CPUs during run (limit 3.2) | results |
|---|---|---|---|---:|---:|
| run-1 | 2026-11-29 23:48:50 | 2026-11-30 00:01:14 | no | 1.27 | 633 |
| run-2 | 2026-11-30 00:05:45 | 2026-11-30 00:18:07 | no | 0.14 | 633 |
| run-3 | 2026-11-30 00:22:38 | 2026-11-30 00:35:02 | no | 0.28 | 633 |

The wrapper recorded `runs all ok` at 2026-11-29 16:39:22 -08:00 (2026-11-30 00:39:22 UTC), total 3037 s. Each idle gate passed on the first attempt.

Run 1's `other_busy_cpus_during_run` of 1.27 was still under the host limit of 3.2, and the harness left `noisy` false. Two short-lived `timeout 720s` llama-server processes that this bench did not start appeared mid-run 1 on other ports and exited on their own before run 2.

## Gaps

`gaps_of()` at SLOWER=1.1, every library except rind and rind variants as a rival (OpenSSL and verified-garbage count). Two operations are official gaps in every run:

| Operation | run-1 | run-2 | run-3 | vs |
|---|---:|---:|---:|---|
| mlkem768-keygen | 1.261117× | 1.256129× | 1.276848× | verified-garbage |
| sha1/64B | 1.278178× | 1.305842× | 1.280138× | rustcrypto |

Near, not official gaps (1.05× to 1.1× in at least one run, with no run over 1.1×):

| Operation | run-1 | run-2 | run-3 | vs |
|---|---:|---:|---:|---|
| p384-ecdsa-sign | 1.074564× | 1.075615× | 1.068521× | verified-garbage |
| oprf-ristretto255-blind | 1.075606× | 0.855465× | 1.074349× | rustcrypto |
| sha3-256/64B | 1.021730× | 1.060514× | 1.022649× | verified-garbage |

oprf-ristretto255-blind is not stable across the three runs (run 2 is faster than rustcrypto; runs 1 and 3 are near, not gaps).

## Files

- `run-1.json`, `run-2.json`, `run-3.json`: the schema-1 reports, unchanged.
- `run-1.pc.txt`, `run-2.pc.txt`, `run-3.pc.txt`: `pc_started` / `pc_finished` from those reports.
- `runs.log`: the three-run wrapper's gates, start, exit status, and elapsed times.
