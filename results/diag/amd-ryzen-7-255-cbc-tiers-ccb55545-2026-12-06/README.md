<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Ryzen 7 255, AES-CBC at 32 B across the weekly bench's x86_64 tiers, steelhead99x/rind `ccb55545`, 2026-12-06

A reproduction attempt for the quest [AES-CBC decrypts 32 bytes on AMD as fast as aws-lc-rs](https://github.com/steelhead99x/rind/blob/main/quest/m2/speed/amd-cbc-decrypt-32b.md), whose gap (1.10 to 1.29× aws-lc-rs) came from AMD EPYC runners in the weekly bench.

`swole bench -- -p rind-bench --bench cipher --locked` at steelhead99x/rind main `ccb555450`, unpatched, pinned with `taskset -c 14` on an AMD Ryzen 7 255 (Zen 4, 8 physical / 16 logical CPUs, Oracle Linux Server 10.1). There were three rounds, interleaving the tiers, each started once the 1-minute load average was under 1.5 ([run.log](run.log)):

- `native<n>.json`: no denies.
- `x86_64<n>.json`: the weekly bench's x86_64 tier, `RIND_CPU_DISABLE_{adx,avx2,bmi2,sha}=1` and `OPENSSL_ia32cap=~0x0:~0x5e42f02b0128`, built with `RUSTFLAGS='--cfg rind_cpu_disable'`.
- `noavx<n>.json`: the same plus `RIND_CPU_DISABLE_avx=1`, and `OPENSSL_ia32cap=~0x1000000000000000:~0x5e42f02b0128`.

`native-only-ignored-denies/` is a first pass of the two denied tiers built without `--cfg rind_cpu_disable`, so rind ignored its denies: rind's 16 KB decrypt stayed on VAES there. It is kept as measured, but it is not a tier measurement.

## 32 B, rind against aws-lc-rs (ns, three rounds)

| tier | AES-128 decrypt rind | aws-lc-rs | AES-256 decrypt rind | aws-lc-rs | ratio |
|---|---|---|---|---|---:|
| native | 14.5, 14.5, 14.4 | 22.3, 22.2, 22.3 | 16.4, 16.4, 16.4 | 26.0, 25.9, 26.0 | 0.63 to 0.65× |
| x86_64 | 14.2, 14.3, 14.3 | 22.2, 22.3, 22.1 | 16.4, 16.3, 16.4 | 25.4, 25.4, 25.4 | 0.64× |
| no AVX | 14.2, 14.2, 14.2 | 22.2, 22.2, 22.1 | 16.4, 16.3, 16.4 | 25.3, 25.4, 25.5 | 0.64× |

The denies took effect: rind's AES-128 16 KB decrypt took 680 ns natively (VAES) and 1202 to 1212 ns on both denied tiers (AES-NI, level with aws-lc-rs's 1211 to 1214). The gap does not reproduce on this Zen 4.
