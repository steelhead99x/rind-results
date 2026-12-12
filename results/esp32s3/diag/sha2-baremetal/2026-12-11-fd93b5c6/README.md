# ESP32-S3 SHA-2 bare-metal check at kixel-ai/rind fd93b5c6, 2026-12-11

- Board: ESP32-S3 d8:3b:da:75:b9:7c on alienware-001 /dev/ttyACM2. CPU at 240 MHz, flash at 80 MHz.
- Image: a bare-metal esp-hal 1.3.0 image (esp rustc 1.100.0.0), rind fd93b5c6 with default-features=false. The image sha256 is in images.sha256, and the harness source is in harness/.
- Timing: CCOUNT median of 21 samples after 3 warmups. All 5 KATs pass.
- Baseline: Dec 6 ESP-IDF rind-hardware image at d6ca9a75 (results/esp32s3/d6ca9a75.../). ring was not rebuilt; its numbers are from Dec 6.
- Result: SHA-256 runs at 0.79-0.83x of ring at every size. SHA-512 is about 30x faster than d6ca9a75 and runs at 1.08-1.10x of ring.
- Caveat: this is one boot with a different harness and placement from the baseline, so it is a diagnostic. The same-image swole ESP-IDF run with 3 boots is still pending. See results.txt.
