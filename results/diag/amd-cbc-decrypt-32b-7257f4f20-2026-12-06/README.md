<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# AES-CBC at 32 B across the weekly bench's x86_64 tiers, steelhead99x/rind `7257f4f20`, 2026-12-06

A reproduction attempt for the quest [AES-CBC decrypts 32 bytes on AMD as fast as aws-lc-rs](https://github.com/steelhead99x/rind/blob/main/quest/m2/speed/amd-cbc-decrypt-32b.md), whose gap (1.10 to 1.29× aws-lc-rs) came from AMD EPYC runners in the weekly bench. An earlier run on a Ryzen 7 255 (Zen 4) did not reproduce it ([steelhead99x/rind-results#115](https://github.com/steelhead99x/rind-results/pull/115)). These runs cover the two classes that were still open: Zen 3 and Zen 5.

`swole bench -- -p rind-bench --bench cipher --locked` at steelhead99x/rind `7257f4f20fd` (an empty claim on fork main), unpatched. Each host ran three rounds, interleaving the tiers, each started once the 1-minute load average was under 1.5 (see each host's `run.log`):

- `native<n>.json`: no denies.
- `x86_64<n>.json`: the weekly bench's x86_64 tier, `RIND_CPU_DISABLE_{adx,avx2,bmi2,sha}=1` and `OPENSSL_ia32cap=~0x0:~0x5e42f02b0128`, built with `RUSTFLAGS='--cfg rind_cpu_disable'`.
- `noavx<n>.json`: the same plus `RIND_CPU_DISABLE_avx=1`, and `OPENSSL_ia32cap=~0x1000000000000000:~0x5e42f02b0128`.

## Ryzen 5 7535HS (Zen 3+, AMD family 19h, 6 cores / 12 threads)

Pinned with `taskset -c 11`. Raw reports are in [ryzen-5-7535hs/](ryzen-5-7535hs/).

| tier | AES-128 decrypt rind | aws-lc-rs | AES-256 decrypt rind | aws-lc-rs | ratio |
|---|---|---|---|---|---:|
| native | 18.5, 18.6, 18.4 | 28.0, 27.6, 27.9 | 21.0, 21.2, 20.9 | 32.0, 31.7, 31.6 | 0.65 to 0.68× |
| x86_64 | 19.1, 18.9, 18.8 | 27.9, 28.1, 27.9 | 21.8, 21.6, 21.8 | 31.2, 31.5, 31.2 | 0.67 to 0.70× |
| no AVX | 19.0, 18.8, 18.8 | 27.9, 27.9, 27.7 | 37.1, 21.8, 21.8 | 63.2, 31.2, 31.2 | 0.68 to 0.70× |

The 37.1 and 63.2 ns pair is one noisy round; both libraries slowed together, and the ratio stays in the same band. The denies took effect: rind's AES-128 16 KB decrypt took about 870 ns natively (VAES) and about 1400 to 1419 ns on both denied tiers (AES-NI, level with aws-lc-rs's 1409 to 1424). The gap does not reproduce on this Zen 3+.

## Ryzen AI 9 HX 470 (Zen 5, AMD family 1Ah, 12 cores / 24 threads)

Pinned with `taskset -c 3`, a Zen 5 performance core (up to 5.3 GHz), not a Zen 5c efficiency core. Raw reports are in [ryzen-ai-9-hx-470/](ryzen-ai-9-hx-470/).

| tier | AES-128 decrypt rind | aws-lc-rs | AES-256 decrypt rind | aws-lc-rs | ratio |
|---|---|---|---|---|---:|
| native | 12.1, 11.9, 12.0 | 20.1, 18.4, 18.5 | 14.4, 14.3, 14.2 | 21.3, 20.7, 21.1 | 0.60 to 0.65× |
| x86_64 | 12.0, 11.9, 11.9 | 19.9, 19.8, 19.9 | 14.3, 14.2, 14.2 | 21.7, 21.4, 21.4 | 0.60 to 0.67× |
| no AVX | 11.9, 11.9, 12.0 | 19.7, 20.0, 20.0 | 14.1, 14.3, 14.2 | 21.2, 21.3, 21.4 | 0.60 to 0.67× |

The denies took effect: rind's AES-128 16 KB decrypt took about 601 to 607 ns natively (VAES) and about 1106 to 1116 ns on both denied tiers (AES-NI, level with aws-lc-rs's 1109 to 1118). The gap does not reproduce on this Zen 5 either.

The 32-byte AES-CBC decrypt gap recorded on AMD EPYC runners does not reproduce on Zen 3+, Zen 4, or Zen 5 in these pinned `swole bench` runs.
