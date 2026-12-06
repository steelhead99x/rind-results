<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Ryzen 7 255, OPRF ristretto255 blind and P-384 signing profiles, steelhead99x/rind `6ce8630f`, 2026-12-06

The profiles behind two planning quests on an AMD Ryzen 7 255 (Zen 4, Oracle Linux Server 10.1): [OPRF blind](https://github.com/steelhead99x/rind/blob/main/quest/m2/speed/amd-ryzen-7-255-oprf-blind.md) against RustCrypto and [P-384 signing](https://github.com/steelhead99x/rind/blob/main/quest/m2/speed/amd-ryzen-7-255-p384-sign.md) against verified-garbage. The bench targets were built once at steelhead99x/rind main `6ce8630f6` (`cargo bench -p rind-bench --bench oprf --bench p384 --no-run` in the `.#bench` shell) and run directly through swole's harness (`SWOLE_BENCH=<row> SWOLE_TIME=1`), pinned with `taskset -c 14`, each run started once the 1-minute load average was under 1.5 ([prof.sh](prof.sh), [run.sh](run.sh)).

## Sets

- `timing/`: each row's samples, 30 a run, 3000 calls a sample for OPRF and 4000 for P-384, three interleaved rounds (seven for the blind rows). Each number below is the median of the rounds' median samples.
- `perf/`: `perf record -e cycles:u -F 20000`, 300,000 calls a row, flat by symbol. The DWARF call graphs were dropped: the assembly kernels carry no unwind info, so they attribute nothing.
- `callgrind/`: Callgrind over 1000 calls, collecting only inside the row's function (`--toggle-collect`), inclusive costs and callers with call counts. Instructions, not cycles: they give the call structure and counts, `perf/` gives the time.

## OPRF ristretto255 blind

| row | rind | RustCrypto | ratio |
|---|---:|---:|---:|
| blind | 37.35 µs (37.16 to 37.54) | 33.16 µs (32.66 to 36.62) | 1.13 |
| evaluate | 27.38 µs | 26.89 µs | 1.02 |
| finalize | 29.25 µs | 36.64 µs | 0.80 |

RustCrypto's blind is bimodal across runs: 32.66 to 33.16 µs in four rounds, 35.57 to 36.62 in three. rind's moved under 0.4 µs.

rind's blind, by share of cycles: variable-base multiplication 61% (about 22.7 µs); the two Elligator maps 24% (about 8.9 µs, `Fe::sqrt_ratio_m1` with 254 `bignum_sqr_p25519` calls a map); two encodings 12% (about 4.4 µs, one `bignum_invsqrt_p25519` each, of which `hash_to_group`'s identity check is one); `expand_message_xmd` and SHA-512 about 2%. RustCrypto: AVX2 multiplication 61%, `FieldElement51::pow2k` and its multiplications 27% (two maps and one encoding).

## P-384 ECDSA signing

| row | rind | verified-garbage | ratio |
|---|---:|---:|---:|
| sign | 24.15 µs (24.09 to 24.24) | 22.29 µs (22.25 to 22.34) | 1.083 |
| sign a digest | 24.03 µs | 22.14 µs | 1.085 |
| key generation | 17.83 µs | 17.71 µs | 1.007 |

| per signature | rind | verified-garbage |
|---|---:|---:|
| `vg_p384_mul_base_adx` | 64.3%, 15.5 µs | 69.6%, 15.5 µs |
| SHA-512 compressions | 13.5%, 3.25 µs (31 calls) | 10.0%, 2.22 µs |
| inversion mod n | 8.2%, 1.97 µs | 8.1%, 1.81 µs |
| inversion mod p | 7.3%, 1.76 µs | 8.1%, 1.80 µs |

rind's 31 compressions: 1 hashes the 6-byte message, and the nonce takes 30, 14 of them key setups for 7 HMACs, each keyed afresh, and 16 the HMACs' message and outer blocks. Of the 7 HMACs, 2 are SP 800-90A's update at the end of `generate`, which a signer that draws one nonce never uses. verified-garbage runs RFC 6979's 5 HMACs.

No number was edited.
