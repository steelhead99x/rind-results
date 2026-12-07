<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# Snapdragon 8cx Gen 3 (native Windows 11 ARM64), one partial-set `swole-lite` run at steelhead99x/rind `5b18f323`, 2026-12-01

**Unofficial, single run, not from `admin/bench-report`.** `admin/bench-report` does not run on native Windows, so this set was timed with `swole-lite`, a small Windows-capable stand-in for `swole bench` (source: `swole-lite-main.rs`). It drives each swole-harness bench executable over the same `SWOLE_BENCH` / `SWOLE_TIME` protocol, and copies cargo-swole's rules: double the iterations until a sample takes at least 1 ms (or 50 ms of wall time), then take at least 10 samples and at least 1 s of samples, and report the median ns per call. It has no load gate and no noise flag. There is no schema-1 JSON, no `build_cost`, and no comparison table.

## Machine

Lenovo 21BYS03Y00, Snapdragon 8cx Gen 3 at 3.0 GHz (8 cores, 8 logical, max 2995 MHz), 15.4 GB RAM, Windows 11 Pro 10.0.26100 ARM 64-bit, on AC at 100% charge, Windows Balanced power plan. rustc/cargo 1.98.1 (`aarch64-pc-windows-msvc`), clang-cl 23.1.6 and lld-link 23.1.6 (no Visual Studio Build Tools; MSVC CRT and Windows SDK libs came from xwin). Built with `RUSTFLAGS='--cfg=codspeed -Cdebuginfo=limited -Cstrip=none'`. The CPU feature bits rind detected are in `rind-cpuid.json` (aes, neon, pmull, sha2, wide_mul; no sha3, sve2 or dit).

## What was measured

The rind commit is `5b18f32383d155d858b39d5fbd2282efa29c3866`, the head of the fork branch `merge-upstream-main-7210` ([steelhead99x/rind#379](https://github.com/steelhead99x/rind/pull/379)): fork main `d7f03362` merged with upstream kixel-ai/rind main `75df10c4`. It is not the comparable-set pin (`d6ca9a75`).

`cargo bench --no-run -p rind-bench --target aarch64-pc-windows-msvc` built 33 bench executables (exit 0, `build.log`). `bench-list.tsv` lists 1,937 benchmark names across them. **Only 655 were timed**, in 28 of the 33 executables (`selected-by-exe.tsv`, 655 rows). Not timed: `dit_toggle`, `jsonwebtoken`, `key_wrap`, `pbkdf2` and `rsa_gen`. The selection is a subset (for example `aes_gcm` has 376 names listed and 98 timed); the selection rule was not recorded with the run.

The run took 2026-12-01 18:36:25 to 18:47:55 -08:00 (`run.log`). Every selected row produced a result: `results.jsonl` has 655 rows, with no missing or extra names against `selected-by-exe.tsv`, and `run.log` has no error lines. Each row has `ns` (median), `min_ns`, `max_ns`, `samples` and `iterations`.

## Caveats

- One run only. There is no repeat, so no run-to-run spread.
- Not on the official harness and not gated for load. The `swole-lite` timing rules match cargo-swole, but its numbers have not been checked against `admin/bench-report` on this machine. Compare with the [WSL2 run on the same machine and commit](../snapdragon-8cx-gen3-wsl2-5b18f323-2026-12-01/README.md) only with that in mind.
- Windows ARM64 with clang-cl and lld-link, not the Nix dev shell, so C and assembly code was compiled by a different toolchain from the other hosts.
- The benchmark names use `\` path separators (`rind-bench\benches\aes_gcm.rs::...`), as `swole-lite` printed them.

## Files

- `results.jsonl`: the 655 timed rows, as written by `swole-lite`.
- `run.log`: the run's progress log, one line per benchmark.
- `selected-by-exe.tsv`: the 655 benchmarks timed, with their executable.
- `bench-list.tsv`, `bench-list.log`: all 1,937 benchmark names, and the per-executable counts.
- `build.log`, `build.ps1`: the build.
- `environment.txt`, `rind-cpuid.json`: the machine and toolchain.
- `run.ps1`, `env.ps1`, `swole-lite-main.rs`: the run wrapper, the build environment and the `swole-lite` source.

Paths in the scripts and logs have the user profile directory replaced with `<home>`. No result row was edited.
