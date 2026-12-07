<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Snapdragon 8cx Gen 3 (WSL2), one `admin/bench-report` run at steelhead99x/rind `5b18f323`, 2026-12-01

One schema-1 host JSON from `admin/bench-report run` inside WSL2 on a Lenovo ThinkPad (21BYS03Y00) with a Snapdragon 8cx Gen 3 (Cortex-A78C, 8 logical / 7 physical CPUs as WSL2 reports them, 15.4 GB RAM). OS: Ubuntu 26.04.1 LTS, Linux 6.18.58.1-microsoft-standard-WSL2 (aarch64), under Windows 11 Pro 26100 ARM64. rustc 1.98.1.

The rind commit is `5b18f32383d155d858b39d5fbd2282efa29c3866`, the head of the fork branch `merge-upstream-main-7210` ([steelhead99x/rind#379](https://github.com/steelhead99x/rind/pull/379)). It is a merge of fork main `d7f03362` with upstream kixel-ai/rind main `75df10c4`. It is not the comparable-set pin (`d6ca9a75`), so do not mix these numbers into that table.

**This is one round, not three.** The run has status `ok`, 753 results, `load.noisy` false (`other_busy_cpus_during_run` 0.0, limit 1.0), an empty `refused` map and `build_cost` status `ok`. The `pinned_cpus` field is absent and the run was not pinned to a core. A single run cannot show run-to-run spread, so read the ratios below as one sample. This does not meet the three-run rule for a published `results/<host>/<sha>/` tree, which is why it is under `diag/` and there is no `<host>.json`, `RUNS.md` or `RESULTS.md`.

`cargo xtask host-report` / `admin/bench-report render --from` was not run, and no `benchmarks/gaps.toml` decisions were added. Hostname and machine id are scrubbed from the JSON (`machine` and `build_cost.host.hostname` read `redacted`); no result number was edited.

## Run

| Run | Started (UTC) | Finished (UTC) | `load.noisy` | other busy CPUs during run (limit 1.0) | results |
|---|---|---|---|---:|---:|
| run-1 | 2026-12-02 04:22:41 | 2026-12-02 04:47:46 | no | 0.00 | 753 |

(2026-12-01 20:22 to 20:47 -08:00.)

## Gaps

Ratio of rind's time to the fastest other library's, every library except rind and rind variants counted as a rival (OpenSSL and verified-garbage included), computed from `run-1.json`. 136 operations have both. rind is the fastest or tied in 106. Over 1.1x:

| Operation | rind / fastest rival | vs |
|---|---:|---|
| aes128-gcm/16KB | 1.185x | graviola |
| chacha20poly1305/1350B | 1.125x | ring |
| xchacha20poly1305/1350B | 1.122x | aws-lc-rs |
| p256-ecdsa-sign | 1.109x | verified-garbage |
| sha256/64B | 1.100x | graviola |

These are single-run observations, not confirmed gaps.

## Files

- `run-1.json`: the schema-1 report, scrubbed as above.

## Not included

The run's `rounds-head.log` (the first 30,000 bytes of the wrapper's console log, 171 of 753 swole progress lines) is left out. It was cut off mid-line and every letter `r` in it was lost (`ound 1 stat`, `ind-bench`), so it is not a usable record. The run's `bench-report.benchmarks` (the 753 benchmark names) and `bench-report.times0.json` (the raw per-benchmark times, one sample set, 753 metrics) are intermediate files that `run-1.json` already covers, so they are not copied.
