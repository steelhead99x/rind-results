<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# ESP32-S3 poly1305-32 A/B at kixel-ai/rind#1572 (2026-12-09)

A rerun of the [2026-11-12 set](../diag/poly1305-32/README.md) on the head of
[kixel-ai/rind#1572](https://github.com/kixel-ai/rind/pull/1572), which ports
the 26-bit Poly1305 upstream. It settles that PR's `## Waiting` item for
steelhead99x, option A: five interleaved rounds at the head.

| Image | rind commit | Poly1305 |
|---|---|---|
| `pr` | [`40532c4f7adef57a1cba7ad5e1a785e2710d76ba`](https://github.com/kixel-ai/rind/commit/40532c4f7adef57a1cba7ad5e1a785e2710d76ba), the PR head | `low::generic::poly1305_32`, five 26-bit limbs in `u32`s, sums in 16-bit halves on Xtensa; `build.rs` sets `rind_poly1305_32` for `xtensa-esp32s3-*` |
| `base` | [`5372e5fbc500d320862b4cd41238d5f46b58f28f`](https://github.com/kixel-ai/rind/commit/5372e5fbc500d320862b4cd41238d5f46b58f28f), the PR's merge base with upstream main | HACL*'s, from libcrux-hacl-rs 0.0.7 |

The two images are the same firmware source built against the two trees.
`images.sha256` lists the ELFs; they are not committed. The `pr` ELF links
`<rind::low::generic::poly1305_32::Poly1305>::blocks`, and the `base` ELF has
no `poly1305_32` symbol.

## Result

The 26-bit Poly1305 is faster at every row: ChaCha20-Poly1305 seal 0.632x to
0.711x HACL*'s cycles, open 0.649x to 0.726x, XChaCha20-Poly1305 seal 0.636x
to 0.777x. RustCrypto's ChaCha20-Poly1305 seal, the same code in both images,
is 1.000x at every size. Every image's per-run medians repeat to within 0.23%
across the five rounds, and no paired per-round ratio moves by more than 0.002.

[table.md](table.md) has the full table; [summary.json](summary.json) has
every per-round value.

| Row | HACL* cycles | 26-bit cycles | 26-bit / HACL* | 2026-11-12 |
|---|---:|---:|---:|---:|
| `chacha20poly1305/rind/32B` | 12,541 | 8,912 | 0.711 | 0.696 |
| `chacha20poly1305/rind/quic-128B` | 20,559 | 13,976 | 0.680 | 0.716 |
| `chacha20poly1305/rind/quic-256B` | 34,092 | 22,527 | 0.661 | 0.724 |
| `chacha20poly1305/rind/quic-512B` | 61,168 | 39,628 | 0.648 | 0.729 |
| `chacha20poly1305/rind/1200B` | 135,562 | 86,442 | 0.638 | 0.730 |
| `chacha20poly1305/rind/1350B` | 153,507 | 98,374 | 0.641 | 0.734 |
| `chacha20poly1305/rind/16KB` | 1,742,141 | 1,101,234 | 0.632 | 0.735 |
| `chacha20poly1305-open/rind/32B` | 12,638 | 9,178 | 0.726 | 0.699 |
| `chacha20poly1305-open/rind/quic-128B` | 20,722 | 14,258 | 0.688 | 0.718 |
| `chacha20poly1305-open/rind/quic-256B` | 34,318 | 23,017 | 0.671 | 0.726 |
| `chacha20poly1305-open/rind/quic-512B` | 61,533 | 40,535 | 0.659 | 0.731 |
| `chacha20poly1305-open/rind/1200B` | 136,354 | 89,945 | 0.660 | 0.731 |
| `chacha20poly1305-open/rind/1350B` | 154,393 | 103,556 | 0.671 | 0.735 |
| `chacha20poly1305-open/rind/16KB` | 1,751,763 | 1,137,499 | 0.649 | 0.737 |
| `xchacha20poly1305/rind/32B` | 49,821 | 38,694 | 0.777 | 0.490 |
| `xchacha20poly1305/rind/quic-128B` | 57,828 | 44,074 | 0.762 | 0.614 |
| `xchacha20poly1305/rind/quic-256B` | 71,372 | 52,661 | 0.738 | 0.618 |
| `xchacha20poly1305/rind/quic-512B` | 98,459 | 69,950 | 0.710 | 0.627 |
| `xchacha20poly1305/rind/1200B` | 172,844 | 116,419 | 0.674 | 0.644 |
| `xchacha20poly1305/rind/1350B` | 190,854 | 128,118 | 0.671 | 0.663 |
| `xchacha20poly1305/rind/16KB` | 1,780,012 | 1,131,444 | 0.636 | 0.719 |

Against 2026-11-12:

- ChaCha20-Poly1305 at 128 B and up gains more than before (0.632x to
  0.688x, was 0.716x to 0.737x). The 26-bit path's own cycles fell (16 KB seal
  1,101,234, was 1,184,190), and HACL*'s rose (1,742,141, was 1,610,381).
  These are different rind trees, a different harness binary and so a
  different code layout. At 32 B the ratio is about the same (0.711x, was 0.696x).
- XChaCha20-Poly1305's short rows gain less (32 B 0.777x, was 0.490x). Each
  seal draws a 24-byte nonce from the system RNG and runs HChaCha20. At 32 B
  those cost about 276,000 cycles more than a ChaCha20-Poly1305 seal in
  2026-11-12 (288,956 against 12,879), and about 37,000 here (49,821 against
  12,541). That cost is the same in both images. When it was large, it hid
  most of the row, so the ratio here is closer to the ChaCha20-Poly1305 one. At 16 KB, where the nonce does not count,
  the ratio is 0.636x (was 0.719x).

## Board

- ESP32-S3 (QFN56) rev v0.2, 8 MB flash, console on USB-Serial/JTAG
  (`Chip type: esp32s3 (revision v0.2)`). Its MAC ends `f2:f0`; `run.log`
  keeps only that suffix and drops the serial port. The 2026-11-12 README
  records no MAC, so it may or may not be that board.
- CPU at 240 MHz: each run's start record has `"cpu_hz": 240000000`. Its
  clock record counts 240,000,825 CCOUNT cycles in 1,000,002,000 ns of the
  SYSTIMER, which runs from the 40 MHz crystal.
- Flash at 80 MHz: every run log has `Boot SPI Speed : 80MHz` (10/10).
  ESP-IDF's default 16 KB instruction cache. PSRAM is off. The benches run on
  core 1 at priority 20. The watchdogs are off, and no radio is started.

## Harness and method

- [harness/](harness/): the firmware (`harness/firmware`), the criterion
  shim it times with (`harness/criterion-esp`, copied unchanged from
  [rind-hardware `8dc9811`](https://github.com/steelhead99x/rind-hardware/tree/8dc9811/criterion-esp)),
  and the scripts that built, ran, and summarised it (`build.sh`, `rounds.sh`, `analyze.py`).
- The firmware times rind alone. It does not include rind-bench's bench files,
  as rind-hardware's images do. At this rind, those files use swole's
  `#[bench]` and aws-lc-rs rows, and rind-hardware's criterion shim does not
  take the first. aws-lc does not build for Xtensa. It times the rows rind-bench's
  `chacha20poly1305.rs` and `xchacha20poly1305.rs` time for rind, at
  `AEAD_ROWS`'s sizes, labels and AADs (32 B AAD; 13 B for the `quic-*` rows).
  Seal reuses one 64-byte-aligned buffer. Open copies a ciphertext rind sealed
  into the buffer and opens it, as rind-bench's `Open` does. XChaCha20-Poly1305
  seals with `RandomizedNonceKey`, a fresh random nonce each call. RustCrypto's
  `chacha20poly1305` 0.11.0 seal is timed as a control. No Poly1305-only row
  is timed: rind has no public Poly1305 API, and the 2026-11-12 table had no
  such row either.
- Known-answer checks run before any timing. They check RFC 8439 section
  2.8.2 seal and open, and rind against RustCrypto for seal and open at every
  length from 0 to 300 B and at each row's length (AADs from 0 to 39 B). They
  check that a flipped tag is refused, and XChaCha20-Poly1305 both ways
  against RustCrypto. 35 of 35 passed on each image, and none failed.
- Timing as in rind-hardware: CCOUNT, 0.2 s of warm-up, then 11 to 51
  samples of at least 2 ms each. A run's value for a row is the median over
  its samples, in cycles per call.
- Profile as the 2026-11-12 table (rind-hardware's `esp32/Cargo.toml`):
  release, opt-level 3, `lto = false`, codegen-units 16, `panic = "abort"`.
  libcrux-hacl-rs builds at opt-level 2, because the esp LLVM aborts on it at 3
  (rind's UPSTREAM.md, "The esp LLVM cannot compile libcrux-hacl-rs at
  opt-level 3"). The PR's `admin/esp32s3-poly1305` builds it at `s` for its
  disassembly check. Opt-level 2 is what the earlier table and rind-hardware used.
- Toolchain: esp rustc 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0),
  target `xtensa-esp32s3-espidf`, `-Z build-std=std,panic_abort`, ESP-IDF
  v5.5.1, xtensa-esp-elf GCC esp-14.2.0_20241119, esp-idf-svc 0.53.0,
  esp-idf-sys 0.38.1, embuild 0.33.7, espflash 4.7.0. `harness/firmware/Cargo.lock`
  pins the rest.
- Interleaving: five rounds, and each round flashes both images once. `base`
  goes first in odd rounds and `pr` first in even rounds. Each flash is
  rind-results' `cargo xtask run-all <img-dir> --runs 1` (espflash
  `--flash-freq 80mhz`, then one capture to the firmware's `done` line).
  2026-12-09 21:17:55 to 21:20:42 UTC. [run.log](run.log) is the driver's
  output. The rounds where espflash found the image already on the board
  skipped writing the flash, but still reset the board.
- [analyze.py](harness/analyze.py) asserts each run's image name, clock,
  flash speed, and `done` line. It takes the median over the five rounds of each
  image's per-run medians, the spread ((max - min) / median) of each, the
  ratio of the medians, and the range of the five paired per-round ratios.

```sh
ESP_DEPS=... LIBCLANG_PATH=... harness/build.sh base <rind at 5372e5fbc>
ESP_DEPS=... LIBCLANG_PATH=... harness/build.sh pr <rind at 40532c4f7>
XTASK=<rind-results>/target/release/xtask ESPFLASH=espflash PORT=<port> harness/rounds.sh
python3 harness/analyze.py raw ../diag/poly1305-32/README.md > table.md
```

## Raw logs

`raw/round-<n>/<image>/run-1.log` holds the serial console byte for byte,
timestamped by the capture. `run-1.jsonl` holds its `RB:` records, and
`runs.json` holds the capture's status. Nothing was removed.

## What it does not show

- One board, one toolchain, one build of each tree. Layout moves short rows on
  this chip (rind-hardware's README); the RustCrypto control did not move
  between the two images.
- No constant-time claim. That is the PR's `admin/esp32s3-poly1305` check.
- The nRF52840 row is not rerun. It waits on `thumbv7em` reaching the portable
  backend, as the PR says.
