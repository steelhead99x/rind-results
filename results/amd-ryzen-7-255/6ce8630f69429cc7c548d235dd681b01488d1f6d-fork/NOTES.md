<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# amd-ryzen-7-255: how this set was measured

The machine is a mini PC with an AMD Ryzen 7 255 (Zen 4, x86_64, 8 physical / 16 logical CPUs), running Oracle Linux Server 10.1 (Linux 6.12.0-202.76.4.2.el10uek.x86_64). See [facts.txt](facts.txt) for the toolchain and the load.

Three runs of rind's `admin/bench-report run --host amd-ryzen-7-255` at `6ce8630f69429cc7c548d235dd681b01488d1f6d`, steelhead99x/rind main (a fork commit, not an upstream kixel-ai/rind one, so `upstream_commit` is null and the directory carries the `-fork` label), unpatched, with `RIND_PINNED_CPUS=12-15`, on 2026-12-06 (18:44:16Z to 19:57:25Z). Each run started only once the 1-minute load average was under 1.5. The bench-report noisy flag is false on every run, and `build_cost` finished `ok` on each.

The host runs a video stream and its relay services all the time; bench-report measured the other busy CPUs during each run at 0.49 to 0.51, under its 1.6 limit.

## Edits to the raw files

`machine` and `build_cost.host.hostname` read `redacted`. No time was edited.

## What this set is for

This refresh is rind pull request steelhead99x/rind#456: it replaces the host's `benchmarks/data/amd-ryzen-7-255.json` (from `5fb3bdc9`, results/amd-ryzen-7-255/5fb3bdc96bea7d17770d0079ea921aefedd637d6-fork) with the median of these runs (777 rows), after steelhead99x/rind#448's SHA-1 fix.

| row | rind | rival | ratio (was, at 5fb3bdc9) |
|---|---:|---:|---:|
| `sha1/64B` | 41.3 ns | RustCrypto 51.4 ns | 0.80× (1.29×) |
| `p384-ecdsa-sign` | 24.06 µs | verified-garbage 22.10 µs | 1.089× (1.104×) |
| `oprf-ristretto255-blind` | 37.10 µs | RustCrypto 32.68 µs | 1.135× (1.15×) |

`sha1/64B` and `p384-ecdsa-sign` fall under 1.1×, so [gaps.toml](gaps.toml) keeps only the OPRF blind entry.
