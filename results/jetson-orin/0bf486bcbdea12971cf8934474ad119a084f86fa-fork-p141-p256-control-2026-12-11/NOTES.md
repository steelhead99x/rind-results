<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Jetson Orin Nano (Cortex-A78AE) P-256 control for fork #141, 2026-12-11

A control for [steelhead99x/rind#141](https://github.com/steelhead99x/rind/pull/141) on a core it does not select. #141 picks rind's own P-256 routines only on Cortex-A72 and Cortex-A76; the Jetson's Cortex-A78AE keeps verified-garbage's, so `head` should time as `main` does. #141 merged as `6ec8ab4ee`. This is a new A/B directory; no published tree or number is touched. It is not the older [`results/jetson-orin-nano/`](../../jetson-orin-nano/RESULTS.md) set.

- `commit` is fork main `0bf486bcbdea12971cf8934474ad119a084f86fa` (steelhead99x/rind), the control build `main`; the label says `fork`.
- `head` is #141 head 102e8f75d merged with fork main e95c4e6e6 (4a0ae8515).
- Board: NVIDIA Jetson Orin Nano Engineering Reference Developer Kit Super (6x Cortex-A78AE, MIDR 0x410fd421), schedutil governor, clock not held (no root on this board). Ubuntu 24.04.5 LTS, L4T R39.2.1, Linux 6.8.12-1021-tegra. rustc 1.98.1 (48a229cea 2026-09-01), aarch64-unknown-linux-gnu, release, lto thin, codegen-units 1, crates vendored offline. The board has no network of its own and its clock read 1970, so the toolchain came from Rust's standalone installer (checksum verified on the controlling PC) and the crates were vendored there; the run date is the controlling PC's.

## Method

- Both builds were built natively on the board with the same toolchain, from `git archive`s of the two commits, with the harness in [tools/p256-pi-ab](tools/p256-pi-ab) (its `RIND_PATH` pointed at each archive). The harness depends on rind's public API and aws-lc-rs 1.19, so each run has its own aws-lc-rs control in the same process.
- Each operation alternates batches of rind and aws-lc-rs: 31 batches of 500 calls (125 for ECDH and verify). A run's value is the median batch time per call. `p256-keygen` is key generation plus public-key encoding, `p256-ecdh` key generation plus agreement with a fixed peer, `p256-ecdsa-keygen` ECDSA key generation; sign and verify use a fixed key and message.
- Taskset -c 3, after a 10 s busy-loop warm-up on that core; scaling_cur_freq read before and after each run (no throttle reading on this board). 9 rounds; in each, `main` and `head` run once, in an order rotated each round. [raw/rounds.jsonl](raw/rounds.jsonl) is every run as the round script wrote it (tools/run-jet.sh), with the clock before and after each run.
- [tools/p141_import.py](tools/p141_import.py) turns `raw/rounds.jsonl` into `raw/run-*.json` (the `main` rounds), `jetson-orin.json`, RESULTS.md, RUNS.md, `ab.json` and `ab.md`, without filtering. [tools/p256-pi-summary.py](tools/p256-pi-summary.py) applies the rule #141's quest set: the median of the per-round values, a round dropped when its aws-lc-rs control moved more than 2% between the two builds or the clock changed during a run; keygen, ECDH and sign each at least 5% faster and verify at most 2% slower.

## Result

The board's `schedutil` governor could not be held without root, and `scaling_cur_freq` read 729.6 MHz to 1.728 GHz around the runs, so the quest's clock rule keeps only one round. The runs themselves are steady (spreads at most 0.54%, [ab.md](ab.md)), and each run carries its own aws-lc-rs control, so the comparison below divides each round's rind time by that run's aws-lc-rs time before taking `head` over `main`:

| Op | head/main, normalized by the aws-lc-rs control (median of 9 rounds) | Range |
|---|---:|---:|
| p256-keygen | 1.003 | 0.999–1.006 |
| p256-ecdsa-keygen | 1.002 | 0.997–1.004 |
| p256-ecdh | 1.002 | 1.000–1.003 |
| p256-ecdsa-sign | 1.001 | 0.992–1.003 |
| p256-ecdsa-verify | 0.997 | 0.996–0.997 |

Every operation is within 0.3% of `main`: #141 leaves the Cortex-A78AE where it was. This is a control, not a speed claim, so the quest's speed rule does not apply here (its summary reports FAIL only because nothing got faster).

## Run count

9 rounds of each build, above the three-run rule. `jetson-orin.json`, RESULTS.md and RUNS.md are the 9 `main` rounds; `ab.json` and `ab.md` hold both builds.
