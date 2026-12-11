<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Pi 5 (Cortex-A76) P-256 A/B for fork #141, 2026-12-09

The data behind [steelhead99x/rind#141](https://github.com/steelhead99x/rind/pull/141), which makes rind run its own P-256 key generation, ECDH and signing on Cortex-A72 and Cortex-A76 instead of verified-garbage's. #141 merged as `6ec8ab4ee`. This is a new A/B directory; no published tree or number is touched.

- `commit` is fork main `0bf486bcbdea12971cf8934474ad119a084f86fa` (steelhead99x/rind), not an upstream kixel-ai/rind commit; the label says `fork`. It is the control build, `main`.
- `head` is #141 head 27929c3be merged with fork main 0bf486bcb (01ad3956f), the head the board checks on #141 ran against.
- Board: Raspberry Pi 5 Model B Rev 1.1 (BCM2712, 4x Cortex-A76, MIDR part 0xd0b), performance governor at 2.4 GHz. Debian GNU/Linux 13 (trixie), Linux 6.18.65+rpt-rpi-v8 (kernel8, 4 KiB pages). rustc 1.98.1 (48a229cea 2026-09-01), aarch64-unknown-linux-gnu, release, lto thin, codegen-units 1.
- Recorded 2026-12-09T17:01:37Z to 2026-12-09T17:06:14Z (the round script's start and the file's last write).

## Method

- Both builds were built natively on the board with the same toolchain, from `git archive`s of the two commits, with the harness in [tools/p256-pi-ab](tools/p256-pi-ab) (its `RIND_PATH` pointed at each archive). The harness depends on rind's public API and aws-lc-rs 1.19, so each run has its own aws-lc-rs control in the same process.
- Each operation alternates batches of rind and aws-lc-rs: 31 batches of 500 calls (125 for ECDH and verify). A run's value is the median batch time per call. `p256-keygen` is key generation plus public-key encoding, `p256-ecdh` key generation plus agreement with a fixed peer, `p256-ecdsa-keygen` ECDSA key generation; sign and verify use a fixed key and message.
- Taskset -c 2, after a 10 s busy-loop warm-up on that core; scaling_cur_freq and vcgencmd get_throttled read before and after each run. 9 rounds; in each, `main` and `head` run once, in an order rotated each round. [raw/rounds.jsonl](raw/rounds.jsonl) is every run as the round script wrote it (tools/p256-pi-rounds.sh), with the clock before and after each run.
- [tools/p141_import.py](tools/p141_import.py) turns `raw/rounds.jsonl` into `raw/run-*.json` (the `main` rounds), `pi5-bench.json`, RESULTS.md, RUNS.md, `ab.json` and `ab.md`, without filtering. [tools/p256-pi-summary.py](tools/p256-pi-summary.py) applies the rule #141's quest set: the median of the per-round values, a round dropped when its aws-lc-rs control moved more than 2% between the two builds or the clock changed during a run; keygen, ECDH and sign each at least 5% faster and verify at most 2% slower.

## Result

Every round counted: the clock held, `vcgencmd get_throttled` read `0x0` before and after every run, and no round's control moved more than 2%.

| Op | main µs | head µs | head/main | aws-lc-rs µs | main/aws | head/aws | clean rounds |
|---|---:|---:|---:|---:|---:|---:|---:|
| p256-keygen | 28.11 | 22.80 | 0.811 | 26.93 | 1.044 | 0.847 | 9 (dropped none) |
| p256-ecdsa-keygen | 28.88 | 23.58 | 0.817 | 26.98 | 1.071 | 0.874 | 9 (dropped none) |
| p256-ecdh | 176.33 | 125.07 | 0.709 | 133.37 | 1.322 | 0.938 | 9 (dropped none) |
| p256-ecdsa-sign | 33.38 | 28.09 | 0.841 | 47.29 | 0.706 | 0.594 | 9 (dropped none) |
| p256-ecdsa-verify | 155.05 | 155.18 | 1.001 | 160.40 | 0.967 | 0.967 | 9 (dropped none) |

Rule (keygen, ECDH, sign each ≥5% faster; verify ≤2% slower): PASS

On this Cortex-A76, #141 passes its quest's rule. The same board also ran `admin/ctgrind`'s two passes under valgrind on #141 (0 errors) and #141's tests natively; those are on the PR, not here.

## Run count

9 rounds of each build, above the three-run rule. `pi5-bench.json`, RESULTS.md and RUNS.md are the 9 `main` rounds; `ab.json` and `ab.md` hold both builds.
