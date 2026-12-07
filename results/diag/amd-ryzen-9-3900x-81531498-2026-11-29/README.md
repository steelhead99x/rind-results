<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Ryzen 9 3900X, three quiet `admin/bench-report` runs at rind `81531498` (steelhead99x/rind#371 head), 2026-11-29

These are schema-1 host JSONs from `admin/bench-report run` on an AMD Ryzen 9 3900X (12 physical / 24 logical CPUs, Oracle Linux Server 10.3, Linux 6.12.0-208.112.5.4.el10uek.x86_64, rustc 1.98.1), pinned to physical core 11 (CPUs 11,23). The rind commit is `81531498de4af87a269e0adab370c5e3ad78df20`. Each run has status `ok`, 633 results, `load.noisy` false, and an empty `refused` map. The wrapper recorded bench-rc=1 only because of the gap gate.

Build cost (`admin/build-cost`) completed with status `ok` on all three runs; the numbers are in each run JSON's `build_cost`. rind median build time 7.82 s, 1364568 bytes stripped (run 1).

`cargo xtask host-report` / `admin/bench-report render --from` was not run: the report step stopped at the 10% gap gate, so there is no published schema-1 host JSON for this host, and no `benchmarks/gaps.toml` decisions were added or invented. Paths, usernames, hostnames, the machine id and IPs are scrubbed from the JSONs (`machine` and `build_cost.host.hostname` read `redacted`); no result number was edited.

## Runs

Times are the JSON `started`/`finished` values (UTC).

| Run | Started (UTC) | Finished (UTC) | `load.noisy` | other busy CPUs during run (limit 2.4) | results |
|---|---|---|---|---:|---:|
| run-1 | 2026-11-30 03:50:10 | 2026-11-30 04:06:00 | no | 0.34 | 633 |
| run-2 | 2026-11-30 04:15:53 | 2026-11-30 04:28:16 | no | 0.06 | 633 |
| run-3 | 2026-11-30 04:38:01 | 2026-11-30 04:50:23 | no | 0.06 | 633 |

## Gaps

`gaps_of()` at SLOWER=1.1, every library except rind and rind variants as a rival (OpenSSL and verified-garbage count). Ratios are rind's time over the fastest other library's.

| Operation | median of 3 | run-1 | run-2 | run-3 | vs |
|---|---:|---:|---:|---:|---|
| mlkem768-keygen | 1.563× | 1.563× | 1.562× | 1.563× | verified-garbage |
| sha1/64B | 1.210× | 1.210× | 1.210× | 1.210× | rustcrypto |
| p384-ecdsa-sign | ≤1.1× | ≤1.1× | 1.101× | ≤1.1× | verified-garbage |

## Comparison with gaming-001 at `d7f03362` (same day)

The earlier [`gaming-001-d7f03362-2026-11-29`](../gaming-001-d7f03362-2026-11-29/README.md) set (Ryzen 9 5900XT, a different host and rind commit) recorded mlkem768-keygen 1.256×–1.277× vs verified-garbage and sha1/64B 1.278×–1.306× vs rustcrypto. Here mlkem768-keygen is a larger gap (about 1.56×), and sha1/64B is a smaller one (about 1.21×). rind's own mlkem768-keygen time is 1.295× the gaming-001 time and its sha1/64B time is 0.847×. The two hosts and commits differ, so this is a comparison of runs, not of a single change.


## Files

- `run-1.json`, `run-2.json`, `run-3.json`: the schema-1 reports, scrubbed as above.
