# ESP32-S3 swole run 2026-12-12

Rind-hardware esp32/swole-port (c08d918 + swole-ctors-fix.diff) @ kixel-ai/rind fd93b5c6 (+0002 patch), IDF v5.5.1, esp rustc 1.97.0.0, built+flashed on alienware-001 (see metadata.txt)

| image | board | rows registered | KAT checks | failed | result rows | done |
|---|---|---|---|---|---|---|
| sha2 | /dev/ttyACM2 <mac> | 68 | 22 | 0 | 76 | true |
| aes_gcm | /dev/ttyACM2 <mac> | 167 | 14 | 0 | 173 | true |
| chacha20poly1305 | /dev/ttyACM2 <mac> | 56 | 14 | 0 | 58 | true |
| xchacha20poly1305 | /dev/ttyACM2 <mac> | 21 | 14 | 0 | 23 | true |
| cipher | /dev/ttyACM2 <mac> | 49 | 29 | 0 | 51 | true |
| x25519 | /dev/ttyACM2 <mac> | 9 | 4 | 0 | 11 | true |
| p256 | /dev/ttyACM2 <mac> | 27 | 4 | 0 | 29 | true |
| ed25519 | /dev/ttyACM4 <mac> | 12 | 4 | 0 | 14 | true |
| sha3 | /dev/ttyACM4 <mac> | 54 | 23 | 0 | 56 | true |
| hmac | /dev/ttyACM4 <mac> | 138 | 8 | 0 | 140 | true |
| hkdf | /dev/ttyACM4 <mac> | 38 | 4 | 0 | 40 | true |
| mlkem | /dev/ttyACM4 <mac> | 23 | 3 | 0 | 25 | true |

Total KATs: 143 pass / 0 fail across 12 images. No panics, no OOM, no error lines.

Build notes: sha2 first link failed on .init_array orphan (IDF wants .ctors) -> swole-ctors-fix.diff; p256 first link failed 'call8 out of range' in ring C -> CFLAGS_xtensa_esp32s3_espidf=-mlongcalls (see build/p256.build-attempt1-fail.log). sha2.attempt1-truncated.log = first flash cut short by a bug in my monitor script (rst:0x match), rerun is sha2.log.
