<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Ryzen 7 255, three quiet `admin/bench-report` runs at upstream kixel-ai/rind `958b6dd9`, 2026-11-29

Schema-1 host JSONs from `admin/bench-report run` on an AMD Ryzen 7 255 (8 physical / 16 logical CPUs, Oracle Linux Server 10, rustc 1.98.1) at upstream kixel-ai/rind main `958b6dd92fbb118ac6c25df42d1c0052dd1771e1`. Each run has status `ok`, 615 results, `load.noisy` false, and an empty `refused` map. The `pinned_cpus` field is empty in these JSONs although the wrapper set RIND_PINNED_CPUS=3,11; this upstream commit's harness does not appear to record it, and that was not verified.

Build cost (`admin/build-cost`) completed with status `ok` on all three runs; the numbers are in each run JSON's `build_cost`. rind median build time 7.29 s, 1362296 bytes stripped (run 1).

`cargo xtask host-report` / `admin/bench-report render --from` was not run: the report step stopped at the 10% gap gate, so there is no published schema-1 host JSON for this host, and no `benchmarks/gaps.toml` decisions were added or invented. Paths, usernames, hostnames, the machine id and IPs are scrubbed from the JSONs (`machine` and `build_cost.host.hostname` read `redacted`); no result number was edited.

## Runs

Times are the JSON `started`/`finished` values (UTC).

| Run | Started (UTC) | Finished (UTC) | `load.noisy` | other busy CPUs during run (limit 1.6) | results |
|---|---|---|---|---:|---:|
| run-1 | 2026-11-30 04:10:54 | 2026-11-30 04:26:15 | no | 0.41 | 615 |
| run-2 | 2026-11-30 04:34:37 | 2026-11-30 04:48:07 | no | 0.42 | 615 |
| run-3 | 2026-11-30 04:56:29 | 2026-11-30 05:10:01 | no | 0.41 | 615 |

## Gaps

`gaps_of()` at SLOWER=1.1, every library except rind and rind variants as a rival (OpenSSL and verified-garbage count). Ratios are rind's time over the fastest other library's.

| Operation | median of 3 | run-1 | run-2 | run-3 | vs |
|---|---:|---:|---:|---:|---|
| rsa2048-pkcs1-sha256-verify | 1.133× | 1.139× | 1.124× | 1.133× | verified-garbage |
| rsa2048-pss-sha256-verify | 1.105× | 1.100× | 1.107× | 1.105× | verified-garbage |
| aes128-gcm/1350B | ≤1.1× | ≤1.1× | 1.101× | ≤1.1× | verified-garbage |

## Comparison with rind `81531498` on the same host (same day)

Against the earlier 81531498 run on this host: the aes256-gcm-open/32B (1.16×), aes128-gcm/1350B (1.14×) and sha1/64B (1.29×) gaps are not present here (aes256-gcm-open/32B rind 0.756× its 81531498 time; aes128-gcm/1350B rind 0.991×; this upstream catalog has no sha1 or md5 rows). rsa2048-pkcs1-sha256-verify remains a gap (1.133× here, 1.123× before; rind time 0.996×), and rsa2048-pss-sha256-verify is a new gap (1.105×, up from just under 1.1× before).


## Files

- `run-1.json`, `run-2.json`, `run-3.json`: the schema-1 reports, scrubbed as above.
