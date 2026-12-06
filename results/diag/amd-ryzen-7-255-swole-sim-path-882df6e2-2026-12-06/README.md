<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Ryzen 7 255, `swole sim` counts against the checkout's path, steelhead99x/rind `882df6e2`, 2026-12-06

The test behind [steelhead99x/rind#439](https://github.com/steelhead99x/rind/issues/439). `swole sim --benchmarks <list> -- -p rind-bench --bench=sha1` (30 benchmarks, 150 measures) ran in three checkouts of main `882df6e2e`: `~/p439/aaaa`, `~/p439/bbbb`, and `~/p439/` plus a 32-character directory name (`cccc/` here). Each run's target dir was inside its checkout unless noted.

| file | what varied | measures differing from `aaaa/sim.json` |
|---|---|---:|
| `*/sim2.json` | a re-run in each checkout | 0 against its own `sim.json` |
| `bbbb/sim.json` | another checkout, path the same length | 0 |
| `cccc/sim.json` | a checkout with a longer path | 17 (estimated cycles, at most 0.76%) |
| `aaaa/pad<n>.json` | `RIND_SIM_PAD` of n bytes in the environment | 0 |
| `aaaa/longtarget.json` | `aaaa`'s checkout, target dir `aaaa/target_` plus 28 `x` (65 characters) | 17, the same values as `cccc` |
| `cccc/shorttarget.json` | `cccc`'s checkout, target dir `~/p439/t` (26 characters) | 0 |
| `aaaa/selfab.json` | `swole sim HEAD`, main against itself, the base built under `~/.cache/swole` | 0 of 666 between base and head |

The counts follow the length of the bench binary's path, under the target dir. The checkout's path and the environment don't move them.
