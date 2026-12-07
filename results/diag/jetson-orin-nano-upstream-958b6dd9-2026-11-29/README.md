<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Jetson Orin Nano, three `admin/bench-report` runs at upstream kixel-ai/rind `958b6dd9`, 2026-11-29

Schema-1 host JSONs from `admin/bench-report run` on a Jetson Orin Nano (Cortex-A78AE, 6 logical CPUs, Ubuntu 24.04, tegra kernel, rustc 1.98.1) at upstream kixel-ai/rind main `958b6dd92fbb118ac6c25df42d1c0052dd1771e1`, run on one core. Each run has status `ok`, 625 results, `load.noisy` false, and an empty `refused` map. The `pinned_cpus` field is empty in these JSONs; the wrapper pinned core 4 (the same as the earlier d7f03362 set), not verified in the JSON.

Build cost is `failed` on all three runs: `cargo generate-lockfile` for the libcrux build-cost fixture exited 101. The timed benches themselves finished with status `ok`; no number was edited.

`cargo xtask host-report` / `admin/bench-report render --from` was not run: there is no published schema-1 host JSON for this host, and no `benchmarks/gaps.toml` decisions were added or invented. Paths, usernames, hostnames, the machine id and IPs are scrubbed from the JSONs (`machine` and `build_cost.host.hostname` read `redacted`); no result number was edited.

## Runs

Times are the JSON `started`/`finished` values (UTC).

| Run | Started (UTC) | Finished (UTC) | `load.noisy` | other busy CPUs during run (limit 1.0) | results |
|---|---|---|---|---:|---:|
| run-1 | 2026-11-30 04:13:31 | 2026-11-30 04:42:05 | no | 0.03 | 625 |
| run-2 | 2026-11-30 04:42:22 | 2026-11-30 04:56:09 | no | 0.03 | 625 |
| run-3 | 2026-11-30 04:56:26 | 2026-11-30 05:10:14 | no | 0.03 | 625 |

## Gaps

`gaps_of()` at SLOWER=1.1, every library except rind and rind variants as a rival (OpenSSL and verified-garbage count). Ratios are rind's time over the fastest other library's.

No gap over 1.1× in the median of three or in any single run.

## Comparison with rind `d7f03362` on the same board (same day)

No consistent gaps either way: rind's p384-ecdsa-sign is 1.001× and chacha20poly1305/16KB 0.998× the d7f03362 time. Only mldsa65-sign moved over 1.10× (1.109×) on the rind rows. d7f03362 had one single-run gap (rustls-resumed-handshake-threads/x25519, 1.302× vs graviola, run 2), none in the median.


## Files

- `run-1.json`, `run-2.json`, `run-3.json`: the schema-1 reports, scrubbed as above.
