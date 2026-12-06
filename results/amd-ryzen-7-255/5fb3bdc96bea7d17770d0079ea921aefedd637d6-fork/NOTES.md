<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# amd-ryzen-7-255: how this set was measured

The machine is a mini PC with an AMD Ryzen 7 255 (Zen 4, x86_64, 8 physical / 16 logical CPUs), running Oracle Linux Server 10.1 (Linux 6.12.0-202.76.4.2.el10uek.x86_64). See [facts.txt](facts.txt) for the toolchain and the load.

Three runs of rind's `admin/bench-report run --host amd-ryzen-7-255` at `5fb3bdc96bea7d17770d0079ea921aefedd637d6`, steelhead99x/rind main (a fork commit, not an upstream kixel-ai/rind one, so `upstream_commit` is null and the directory carries the `-fork` label), unpatched, with `RIND_PINNED_CPUS=12-15`, on 2026-12-06 (07:51:10Z to 09:04:20Z). Each run started only once the 1-minute load average was under 1.5. The bench-report noisy flag is false on every run, and `build_cost` finished `ok` on each.

The host runs a video stream and its relay services all the time; bench-report measured the other busy CPUs during each run at 0.53 to 0.57, under its 1.6 limit.

## Edits to the raw files

The runs were started with `--commit HEAD`, which bench-report records literally, so each raw file's `commit` was set to the full sha above. `machine` and `build_cost.host.hostname` read `redacted`. No time was edited.

## What this set is for

This refresh is rind pull request steelhead99x/rind#440: it replaces the host's `benchmarks/data/amd-ryzen-7-255.json` (upstream `958b6dd9`, 615 rows) with the median of these runs (777 rows), and closes the RSA-2048 verify gap there.

## The old-against-new A/B (`ab-958b6dd9/`)

The refresh opened two gaps just over the line, `oprf-ristretto255-blind` and `p384-ecdsa-sign`, that the host's previous official data at upstream `958b6dd9` had just under it. To tell a regression from spread, `swole bench -- -p rind-bench --bench oprf --bench p384` ran on the same host, pinned with `taskset -c 14`, alternating a `958b6dd9` checkout (`old<n>.json`) with `5fb3bdc9` (`new<n>.json`), three rounds each, each round started once the 1-minute load average was under 1.5 ([run.log](ab-958b6dd9/run.log)).

| | rind oprf blind | RustCrypto | ratio | rind P-384 sign | verified-garbage | ratio |
|---|---:|---:|---:|---:|---:|---:|
| old 1 | 37502 ns | 33142 ns | 1.132× | 23975 ns | 22109 ns | 1.084× |
| new 1 | 37069 ns | 32712 ns | 1.133× | 24242 ns | 22380 ns | 1.083× |
| old 2 | 37178 ns | 33111 ns | 1.123× | 24326 ns | 22160 ns | 1.098× |
| new 2 | 37154 ns | 32693 ns | 1.136× | 24070 ns | 22048 ns | 1.092× |
| old 3 | 37068 ns | 33488 ns | 1.107× | 24185 ns | 22087 ns | 1.095× |
| new 3 | 37299 ns | 32614 ns | 1.144× | 24135 ns | 22277 ns | 1.083× |

rind's times are the same at both commits. Both gaps were there at `958b6dd9`; that commit's official medians (1.094× and 1.087×) fell under 1.1× by spread.
