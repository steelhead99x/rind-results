<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Quiet 3-round host bench of rind `81531498` on Ryzen 7 255, 2026-11-29

These are the 29 November 2026 quiet pinned 3-round host runs of the full `admin/bench-report` suite at rind [`81531498de4af87a269e0adab370c5e3ad78df20`](https://github.com/steelhead99x/rind/commit/81531498de4af87a269e0adab370c5e3ad78df20) (RindBench 15.0, steelhead99x/rind pull request 371). The same board's 22 November 2026 quiet run of this suite, at rind [`7c3158d5adb6604e3288e140ba09166f5c44a686`](https://github.com/steelhead99x/rind/commit/7c3158d5adb6604e3288e140ba09166f5c44a686), is compared below. Both report steps stopped at the 10% gap gate, so there is no published `<host>.json` and the files sit under `diag/` rather than `results/<host>/<sha>/`.

Times below are Pacific Time (America/Los_Angeles, PST, UTC-8).

## What was measured

| | Ryzen 7 255, 29 November 2026 |
|---|---|
| Board id | `amd-ryzen-7-255` |
| CPU | AMD Ryzen 7 255 w/ Radeon 780M Graphics, 16 logical / 8 physical (2 threads per core), x86_64 |
| OS | Oracle Linux Server 10.1 (Linux 6.12.0-202.76.4.2.el10uek.x86_64) |
| rind | `81531498de4af87a269e0adab370c5e3ad78df20` |
| Toolchain | rustc 1.98.1 (48a229cea 2026-09-01), cargo 1.98.1 (797e8a9bc 2026-08-05) |
| Runs | 3, all `status: ok`, 633 results |
| Intended pin | `RIND_PINNED_CPUS=3,11` (one physical core, both SMT threads). `run.log` records `cpus=none` (no process affinity). |
| Window (PT) | driver 4:41:55 PM – 5:46:05 PM; timed runs 4:42:52–4:57:11 PM, 5:05:28–5:17:26 PM, and 5:25:45–5:37:43 PM |
| `bench-rc` / `verify-rc` | 1 / 1 |
| Busy | no `--record-busy`. Each run's `load.noisy` is `false`. |
| Build cost | included (no `--skip-build-cost`) |

Criterion args, from `meta.json`: `--noplot --warm-up-time 1 --measurement-time 3`. Relaxations, from `relaxations.json`: none. `meta.relaxed` is `false`. `spread_is` is `runs`. `metric_units` is `ns`.

The timed rounds finished successfully. `bench-rc=1` is from the report gap gate, not from a failed timing run. `cargo xtask report --rind <rind> --dir <run-dir>` was re-run on a copy of the three existing `raw/run-*.json` files and did not write a schema-1 `<host>.json`. Its gap line matched the original bench log:

```
gaps over 10% without a decision: aes128-gcm/{lib}/1350B (1.14x verified-garbage), aes256-gcm-open/{lib}/32B (1.16x verified-garbage), rsa2048-pkcs1-sha256-verify/{lib} (1.12x verified-garbage), sha1/{lib}/64B (1.29x rustcrypto)
```

`cargo verify --dir <run-dir>` then reported the expected mismatches for a tree with `raw/run-*.json` and no schema-1 `<host>.json`. The three raw rounds were not retimed.

A median aggregate of those raw rounds (the same median-of-run-estimates rule as `cargo xtask host-report`) was then passed to rind's `admin/bench-report summary` and `gaps_of()` with `SLOWER=1.1`. `gaps_of()` listed the same four operations and the same ratios as the report step above. No entries were added to `gaps.toml`.

## Gaps versus the 22 November 2026 quiet run on this board

The 22 November quiet run used the same pin, criterion args, and flags (no `--cpus`, no `--record-busy`, no `--skip-build-cost`), rustc 1.98.1, and three `status: ok` rounds. Its official report line, confirmed by `gaps_of()` with `SLOWER=1.1` on a median aggregate of its existing raw rounds (570 results; rind `7c3158d5`), was:

```
gaps over 10% without a decision: aes128-gcm/{lib}/1350B (1.16x verified-garbage), chacha20poly1305/{lib}/1350B (1.10x verified-garbage), oprf-ristretto255-blind/{lib} (1.25x rustcrypto), oprf-ristretto255-evaluate/{lib} (1.34x rustcrypto), p384-ecdsa-sign/{lib} (1.42x verified-garbage), p384-ecdsa-verify/{lib} (1.12x verified-garbage), rsa2048-pkcs1-sha256-verify/{lib} (1.24x verified-garbage), rsa2048-pss-sha256-verify/{lib} (1.20x verified-garbage)
```

Ratios in the table below are from `admin/bench-report summary` (rind's time, then that over the fastest other library). A row is marked as a gap only when `gaps_of()` with `SLOWER=1.1` listed it. The comparison is strictly greater than 1.1, so a summary cell printed as 1.10× may or may not be a gap.

| operation | 22 November 2026 (`7c3158d5`) | 29 November 2026 (`81531498`) |
|---|---|---|
| aes128-gcm/1350B | 1.16× verified-garbage (156 ns), gap | 1.14× verified-garbage (159 ns), gap |
| chacha20poly1305/1350B | 1.10× verified-garbage (537 ns), gap | 1.07× verified-garbage (518 ns) |
| oprf-ristretto255-blind | 1.25× rustcrypto (37.55 µs), gap | 1.04× rustcrypto (37.24 µs) |
| oprf-ristretto255-evaluate | 1.34× rustcrypto (27.78 µs), gap | 1.02× rustcrypto (27.59 µs) |
| p384-ecdsa-sign | 1.42× verified-garbage (31.63 µs), gap | 1.08× verified-garbage (24.12 µs) |
| p384-ecdsa-verify | 1.12× verified-garbage (120.69 µs), gap | 1.00× verified-garbage (107.60 µs) |
| rsa2048-pkcs1-sha256-verify | 1.24× verified-garbage (7.52 µs), gap | 1.12× verified-garbage (6.87 µs), gap |
| rsa2048-pss-sha256-verify | 1.20× verified-garbage (7.97 µs), gap | 1.10× verified-garbage (7.26 µs) |
| aes256-gcm-open/32B | 0.88× verified-garbage (38 ns) | 1.16× verified-garbage (51 ns), gap |
| sha1/64B | 0.97× rustcrypto (61 ns) | 1.29× rustcrypto (66 ns), gap |

Of the eight 22 November gaps, six are no longer gaps on this 29 November run (`chacha20poly1305/1350B`, both OPRF rows, both P-384 ECDSA rows, and `rsa2048-pss-sha256-verify`). Two remain (`aes128-gcm/1350B` and `rsa2048-pkcs1-sha256-verify`), and two new gaps appear (`aes256-gcm-open/32B` and `sha1/64B`). The full `summary` table is in `amd-ryzen-7-255/summary.txt`. These figures are not a decision on any gap.

## Files

- `amd-ryzen-7-255/run-1.json`, `run-2.json`, `run-3.json`: the three raw host rounds (`status: ok`)
- `amd-ryzen-7-255/meta.json`, `relaxations.json`, `run.log`
- `amd-ryzen-7-255/report-excerpt.txt`: the report and verify exit lines
- `amd-ryzen-7-255/summary.txt`: `admin/bench-report summary` of the median aggregate
- `amd-ryzen-7-255/gaps.txt`: `gaps_of()` with `SLOWER=1.1` of that aggregate
