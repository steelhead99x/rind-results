<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# RindBench 15.0 (rind-devbench): iPad Pro M4, one Full run, 2026-11-29

This follows the v14.1 Full runs in [devbench-v14.1-ipad-full-2026-11-22](../devbench-v14.1-ipad-full-2026-11-22/README.md). The app is RindBench 15.0 (build 22). The report is a bench-report host result (schema 1) with `device`, `timing` and `toolchain` blocks added, as the app wrote it. `cpu` is the string `Apple M4`, the same shape as the v14.1 reports; it was not rewritten into a `cpu.model` object.

This is **one Full run**: 3 rounds of 10 samples of 100 ms each, with a 300 ms warm-up per row, OpenSSL included. In the report, `ns` is the median of the per-round medians, and `ns_low` / `ns_high` are the min and max per-round median. Thermal state was not recorded, and iPadOS does not let the app pin a core. The start line names 674 operations, so the run log has 2,022 row events (674 × 3). That catalog is smaller than the v14.1 Full set (1,959 operations). The report contains 674 results and 0 errors. Status is `ok`, with a final `done` and `report` line. No number was edited.

The rind commit the app reported is `9c89e20406861e13afd7ed30bb1888583d8a32da` ("Keep iOS collector lookup and Battle links current") on steelhead99x/rind branch `codex/rindbench-by-kixel`. That commit is not on `main`.

There was no Jetsam kill during the run. One `cpu_resource` diagnostic started at the run's start (Date/Time 2026-11-29 15:17:37.213 -0800); Action taken was none, and the recorded footprint was 20.42 MB → 22.28 MB.

## What was measured

| | M4 |
|---|---|
| Device | iPad16,6, Apple M4 (3 performance + 6 efficiency cores, 9 logical) |
| OS | iPadOS 27.2.1 |
| App | RindBench 15.0 (build 22) |
| rind commit | `9c89e2040686` (`codex/rindbench-by-kixel`, not main) |
| Started (UTC) | 2026-11-29 23:17:37 |
| Finished (UTC) | 2026-11-30 00:07:44 |
| Results | 674 operations, 0 errors, 3 rounds each |
| Libraries | rind, aws-lc-rs, ring, RustCrypto, graviola, libcrux, OpenSSL, verified-garbage, fips205, tls (rustls) |
| Toolchain | rustc 1.98.1, `aarch64-apple-ios` |

## Files

- `m4/`: one run, as the app wrote it. `<run_id>.json` is the bench-report document. `<run_id>.jsonl` is the full run log: a `start` line with config, crate versions and device, then every `row`, then `round`, `done` and the same `report`.
- `tools/headline.py`: prints rind and the other libraries for the headline operations, straight from the `.json` (copied from the v14.1 tree).
- `headline.txt`: its output for this run.

## Headline operations

`ns` as recorded in the report: rind, then the fastest other library (OpenSSL and verified-garbage count; rind variants do not). `headline.txt` lists every library.

| Operation | M4 |
|---|---|
| Ed25519 verify | rind 12.86 µs; graviola 16.33 µs |
| Ed25519 sign | rind 3940.2 ns; graviola 4082.1 ns |
| ChaCha20-Poly1305, 1350 B | rind 712.9 ns; verified-garbage-dit-held 702.2 ns |
| ML-KEM-768 keygen | rind 8105.1 ns; aws-lc-rs 6380.1 ns |
| ML-KEM-768 encaps | rind 8033.1 ns; aws-lc-rs 6894.6 ns |
| ML-DSA-65 sign | rind 42.12 µs; aws-lc-rs 61.93 µs |
| SHA3-256, 1350 B | rind 1852.6 ns; rustcrypto 1273.3 ns |
| SHA-512, 1350 B | rind 1444.3 ns; rustcrypto 719.8 ns |
| SPAKE2+ P-256 prover start | rind 26.55 µs; rustcrypto 271.21 µs |
| SPAKE2+ P-256 verifier start | rind 89.96 µs; rustcrypto 679.07 µs |
| SPAKE2+ P-256 prover finish | rind 63.41 µs; rustcrypto 408.00 µs |
| SPAKE2+ P-256 verifier finish | rind 16.4 ns; rustcrypto 32.8 ns |
| TLS 1.3 full handshake, X25519 | rind 123.32 µs; graviola 144.88 µs |
| TLS 1.3 full handshake, X25519MLKEM768 | rind 149.29 µs; graviola 176.62 µs |

## Gaps

`admin/bench-report` `gaps_of()` at SLOWER=1.1, host loop only (OpenSSL and verified-garbage count; `rind-dit-held` is a rind variant). 20 operations, ratio = rind / fastest other:

| Ratio | Operation | vs |
|---:|---|---|
| 2.006649× | sha512/1350B | rustcrypto |
| 1.991390× | sha512/16KB | rustcrypto |
| 1.623229× | sha512/64B | ring |
| 1.556335× | sha3-256/64B | rustcrypto |
| 1.555192× | quic-header-protection/aes128 | aws-lc-rs |
| 1.508095× | sha3-512/64B | rustcrypto |
| 1.476053× | sha3-512/16KB | openssl |
| 1.463453× | sha3-256/16KB | openssl |
| 1.454958× | sha3-256/1350B | rustcrypto |
| 1.447162× | sha3-512/1350B | rustcrypto |
| 1.321101× | mlkem1024-keygen | aws-lc-rs |
| 1.293874× | mldsa65-load-verify | aws-lc-rs |
| 1.278788× | mldsa65-keygen | aws-lc-rs |
| 1.272689× | quic-header-protection/aes256 | aws-lc-rs |
| 1.270380× | mlkem768-keygen | aws-lc-rs |
| 1.182536× | mlkem512-keygen | aws-lc-rs |
| 1.182401× | mlkem1024-encaps | aws-lc-rs |
| 1.165258× | mlkem512-encaps | aws-lc-rs |
| 1.165134× | mlkem768-encaps | aws-lc-rs |
| 1.103542× | aes128-gcm/16KB | verified-garbage-dit-held |

No `benchmarks/gaps.toml` decisions were added for these.
