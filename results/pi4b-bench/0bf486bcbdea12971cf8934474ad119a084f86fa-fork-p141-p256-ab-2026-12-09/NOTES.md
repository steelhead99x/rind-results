<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Pi 4 (Cortex-A72) P-256 A/B for fork #141, 2026-12-09

The data behind [steelhead99x/rind#141](https://github.com/steelhead99x/rind/pull/141), which makes rind run its own P-256 key generation, ECDH and signing on Cortex-A72 and Cortex-A76 instead of verified-garbage's. #141 merged as `6ec8ab4ee`. This is a new A/B directory; no published tree or number is touched.

- `commit` is fork main `0bf486bcbdea12971cf8934474ad119a084f86fa` (steelhead99x/rind), not an upstream kixel-ai/rind commit; the label says `fork`. It is the control build, `main`.
- `head` is #141 head 27929c3be merged with fork main 0bf486bcb (01ad3956f), the head the board checks on #141 ran against.
- Board: Raspberry Pi 4 Model B Rev 1.5 (BCM2711, 4x Cortex-A72, MIDR part 0xd08), ondemand governor at 1.8 GHz in every run. Debian GNU/Linux 13 (trixie), Linux 6.18.50+rpt-rpi-v8. rustc 1.100.0 (0ef1bc386 2026-11-09), aarch64-unknown-linux-gnu, release, lto thin, codegen-units 1.
- Recorded 2026-12-09T17:02:59Z to 2026-12-09T17:08:47Z (the round script's start and the file's last write).

## Method

- Both builds were built natively on the board with the same toolchain, from `git archive`s of the two commits, with the harness in [tools/p256-pi-ab](tools/p256-pi-ab) (its `RIND_PATH` pointed at each archive). The harness depends on rind's public API and aws-lc-rs 1.19, so each run has its own aws-lc-rs control in the same process.
- Each operation alternates batches of rind and aws-lc-rs: 31 batches of 500 calls (125 for ECDH and verify). A run's value is the median batch time per call. `p256-keygen` is key generation plus public-key encoding, `p256-ecdh` key generation plus agreement with a fixed peer, `p256-ecdsa-keygen` ECDSA key generation; sign and verify use a fixed key and message.
- Taskset -c 3, after a 10 s busy-loop warm-up on that core; scaling_cur_freq and vcgencmd get_throttled read before and after each run. 9 rounds; in each, `main` and `head` run once, in an order rotated each round. [raw/rounds.jsonl](raw/rounds.jsonl) is every run as the round script wrote it (tools/p256-pi-rounds.sh), with the clock before and after each run.
- [tools/p141_import.py](tools/p141_import.py) turns `raw/rounds.jsonl` into `raw/run-*.json` (the `main` rounds), `pi4b-bench.json`, RESULTS.md, RUNS.md, `ab.json` and `ab.md`, without filtering. [tools/p256-pi-summary.py](tools/p256-pi-summary.py) applies the rule #141's quest set: the median of the per-round values, a round dropped when its aws-lc-rs control moved more than 2% between the two builds or the clock changed during a run; keygen, ECDH and sign each at least 5% faster and verify at most 2% slower.

## Result

Every round counted: the clock held, `vcgencmd get_throttled` read `0x0` before and after every run, and no round's control moved more than 2%.

| Op | main µs | head µs | head/main | aws-lc-rs µs | main/aws | head/aws | clean rounds |
|---|---:|---:|---:|---:|---:|---:|---:|
| p256-keygen | 44.32 | 41.60 | 0.939 | 52.22 | 0.849 | 0.797 | 9 (dropped none) |
| p256-ecdsa-keygen | 46.22 | 43.68 | 0.945 | 52.32 | 0.883 | 0.835 | 9 (dropped none) |
| p256-ecdh | 258.83 | 228.65 | 0.883 | 248.97 | 1.040 | 0.918 | 9 (dropped none) |
| p256-ecdsa-sign | 65.87 | 62.17 | 0.944 | 84.51 | 0.779 | 0.736 | 9 (dropped none) |
| p256-ecdsa-verify | 220.71 | 220.56 | 0.999 | 247.60 | 0.891 | 0.891 | 9 (dropped none) |

Rule (keygen, ECDH, sign each ≥5% faster; verify ≤2% slower): PASS

On this Cortex-A72, #141 passes its quest's rule. The same board also ran `admin/ctgrind`'s two passes under valgrind on #141 (0 errors) and #141's tests natively; those are on the PR, not here.

## Run count

9 rounds of each build, above the three-run rule. `pi4b-bench.json`, RESULTS.md and RUNS.md are the 9 `main` rounds; `ab.json` and `ab.md` hold both builds.
