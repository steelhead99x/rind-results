<!-- SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0 -->
# ESP32-S3 swole, 12 images, at kixel-ai/rind `fd93b5c6` (2026-12-12)

One pass of the 12 rind-bench swole images on two ESP32-S3 boards, revision v0.2, core 1 at 240 MHz. Every start record in the clean logs has `cpu_hz` 240000000, `idf` `v5.5.1`, `rind_backend` `portable`, and `profile` `release`. Every boot line in those logs reports `Boot SPI Speed : 80MHz` and an 8 MB flash.

Flashed on `alienware-001` from 08:50 to 09:01 Pacific on 2026-12-12 (`metadata.txt` is timestamped 09:05). [summary.md](summary.md) is the run's own table. [metadata.txt](metadata.txt) is the toolchain record.

## Tree

- Upstream [kixel-ai/rind `fd93b5c6ee05ec28c0147c62495b075c9002f56a`](https://github.com/kixel-ai/rind/commit/fd93b5c6ee05ec28c0147c62495b075c9002f56a) (`fd93b5c6`) plus the `0002` patch. metadata.txt records the applied submodule as `d008a4f9eec35494b271032aec2de0f1c12c5a31`.
- rind-hardware `09120e3` (base `8dc9811` plus `rind-hardware-0001`) and the uncommitted `swole-ctors-fix.diff` named in metadata.txt. summary.md records the swole port as `c08d918` plus that diff (`.init_array` placed in `.ctors` on espidf).
- rustc 1.97.0-nightly (8ea53bcd7 2026-07-08) (esp 1.97.0.0), ESP-IDF v5.5.1, xtensa-esp-elf GCC 14.2.0 (`esp-14.2.0_20241119`), espflash 4.2.0.
- `CFLAGS_xtensa_esp32s3_espidf=-mlongcalls`.

## Boards

| Port | MAC | Images |
|---|---|---|
| `/dev/ttyACM2` | `<mac>` | sha2, aes_gcm, chacha20poly1305, xchacha20poly1305, cipher, x25519, p256 |
| `/dev/ttyACM4` | `<mac>` | ed25519, sha3, hmac, hkdf, mlkem |

## Result

12 of 12 images finished. 143 known-answer checks, every one `pass: true`, 0 failed. 696 result rows in [results-all.csv](results-all.csv) and [results-all.jsonl](results-all.jsonl). The twelve clean serial logs have no panic, Guru Meditation, abort, or OOM line.

| image | board | rows registered | KAT checks | failed | result rows | done |
|---|---|---:|---:|---:|---:|---|
| sha2 | `/dev/ttyACM2` `<mac>` | 68 | 22 | 0 | 76 | true |
| aes_gcm | `/dev/ttyACM2` `<mac>` | 167 | 14 | 0 | 173 | true |
| chacha20poly1305 | `/dev/ttyACM2` `<mac>` | 56 | 14 | 0 | 58 | true |
| xchacha20poly1305 | `/dev/ttyACM2` `<mac>` | 21 | 14 | 0 | 23 | true |
| cipher | `/dev/ttyACM2` `<mac>` | 49 | 29 | 0 | 51 | true |
| x25519 | `/dev/ttyACM2` `<mac>` | 9 | 4 | 0 | 11 | true |
| p256 | `/dev/ttyACM2` `<mac>` | 27 | 4 | 0 | 29 | true |
| ed25519 | `/dev/ttyACM4` `<mac>` | 12 | 4 | 0 | 14 | true |
| sha3 | `/dev/ttyACM4` `<mac>` | 54 | 23 | 0 | 56 | true |
| hmac | `/dev/ttyACM4` `<mac>` | 138 | 8 | 0 | 140 | true |
| hkdf | `/dev/ttyACM4` `<mac>` | 38 | 4 | 0 | 40 | true |
| mlkem | `/dev/ttyACM4` `<mac>` | 23 | 3 | 0 | 25 | true |

ELF hashes are in [build/elf-sha256.txt](build/elf-sha256.txt). Flash order is in [acm2/progress.txt](acm2/progress.txt) and [acm4/progress.txt](acm4/progress.txt).

## Left out

`acm2/progress.txt` records a first sha2 flash that stopped before `done` (`done_line=0` at 08:51:37) and the completing flash at 08:52:03, whose log is [acm2/sha2.log](acm2/sha2.log). The truncated serial log from that first flash is not in this tree. The first p256 link failed (`call8 out of range`); the image that ran is the rebuild with `-mlongcalls`, and that failed link log is not in this tree either. summary.md describes both. The same file names `swole-ctors-fix.diff`; that diff is not copied here.

Home-directory paths in the logs are written as `~`, and MAC addresses as `<mac>`, the same replacements the publish scrubber uses. The times, cycle counts, and check results are the captured values. The file listing in `build/elf-sha256.txt` names the owner as `<user>`.

This directory is that one swole pass: `summary.md`, `metadata.txt`, the two result tables, the twelve serial logs, both progress files, and `build/elf-sha256.txt`. The `d6ca9a75` pin beside it is unchanged, and this pass's numbers stay here.
