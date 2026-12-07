<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Ryzen 7 255, SHA-1's context layout and the 64-byte gap, steelhead99x/rind `882df6e2`, 2026-12-06

The profile behind rind's [SHA-1/64B quest](https://github.com/steelhead99x/rind/blob/main/quest/m2/speed/amd-ryzen-9-3900x-sha1-64b.md), on an AMD Ryzen 7 255 (Zen 4, Oracle Linux Server 10.1). Every timing is `swole bench` on steelhead99x/rind main `882df6e2e` or a patch of it, pinned with `taskset -c 14`, with checkouts interleaved and each round started once the 1-minute load average was under 1.5 ([run.log](run.log)). The A/B rounds' tables use medians of three rounds.

## What it found

rind's SHA-NI loop runs as fast as RustCrypto's per block (about 25 ns from 1350 B up), but every call paid about 16 ns more. A 16-byte load of the chaining value `h` spanned two of the 16-byte stores that build a fresh `digest::Context`, because Rust's layout put `h` 8 bytes into `Sha1Context`. A load that spans two stores in flight cannot forward from them, and waits for both to reach the cache. That kept each call from overlapping the previous one. SHA-2's contexts were fixed the same way in kixel-ai/rind#764; SHA-1's were not.

## Sets

- `finish-prototype/` (`main<n>.json` against `proto<n>.json`, [patch.diff](finish-prototype/patch.diff)): the digest encoded from registers rather than through memory. It made no difference (rind `sha1/64B` 65.3 ns either way), which ruled the finish out.
- `perf-report/report-main.json`: `swole bench --report` of `--bench sha1` on main, every perf counter. The counted pass gives rind and RustCrypto about the same cycles at 64 B; the gap shows only in the timed pass.
- `repr-c-first-check/` (`rc-main<n>` against `rc-reprc<n>`): `#[repr(C)]` on `Sha1State` alone. rind `sha1/32B` went from 41.1 to 24.6 ns, and `sha1/64B` from 65.3 to 41.8.
- `fix/` (`fix-main<n>` against `fix-fix<n>`, [patch.diff](fix/patch.diff)): the change as proposed in steelhead99x/rind, `#[repr(C)]` on SHA-1's and MD5's states and contexts, timed on `--bench sha1 --bench hmac --bench md5`.

| row | main | fix | fix / main |
|---|---:|---:|---:|
| rind `sha1/32B` | 41.1 ns | 24.6 ns | 0.60 |
| rind `sha1/64B` | 65.3 ns | 41.4 ns | 0.63 |
| RustCrypto `sha1/64B` | 51.3 ns | 50.8 ns | 0.99 |
| rind `sha1/1350B` | 564.6 ns | 536.5 ns | 0.95 |
| rind `hmac-sha1/32B` | 122.1 ns | 109.0 ns | 0.89 |
| rind `md5/64B` | 139.1 ns | 138.8 ns | 1.00 |

With the fix, rind's `sha1/64B` is 0.81× RustCrypto's time on this host. Other libraries' rows moved within 1%, except aws-lc-rs's `hmac-sha1` at 32 and 64 B (0.96×). aws-lc-rs is unchanged between the two checkouts, so that shows the build-to-build noise.
