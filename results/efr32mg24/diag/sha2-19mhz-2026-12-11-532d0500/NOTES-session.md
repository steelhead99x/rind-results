# MG24 follow-up, 2026-12-11 (alienware-001), ~20:10 local on alienware / ~23:10 EST

## probe-rs
- Installed probe-rs-tools v0.32.0 (git 48f5e4d), the prebuilt release tarball, into ~/.cargo/bin: probe-rs, cargo-flash, cargo-embed. Nothing was compiled.
- USB permissions: the probe showed as "(inaccessible)". Added /etc/udev/rules.d/52-seeed-xiao-mg24.rules:
    SUBSYSTEM=="usb", ATTR{idVendor}=="2886", ATTR{idProduct}=="0062", MODE:="666", TAG+="uaccess"
  Reloaded the rules and triggered only 2886:0062. /dev/bus/usb/003/030 is now crw-rw-rw-. Did not touch the ESP boards or /dev/ttyACM1, 2 or 4.
- probe-rs list:
    [0]: Seeed Studio XIAO MG24 (Sense) CMSIS-DAP -- 2886:0062-1:0FD8D6E1 (CMSIS-DAP)
    [1]: ESP JTAG -- 303a:1001:8C:BF:EA:8F:2D:F8 (EspJtag) (inaccessible)
    [2]: ESP JTAG -- 303a:1001:D8:3B:DA:75:B9:7C (EspJtag) (inaccessible)
  (The ESP JTAG probes stay inaccessible, which is fine and keeps them out of the way. ALWAYS pass --probe 2886:0062:0FD8D6E1.)
- probe-rs info --probe 2886:0062:0FD8D6E1 fails with "The connected chip could not automatically be determined", even with --chip. probe-rs cannot autodetect Silicon Labs parts, so pass --chip on every command.
- SWD works with --chip EFR32MG24B220F1536IM48:
    probe-rs read ... b32 0x0FE08000 16 -> DEVINFO PART=0x011804c4 (family 24 = MG24, device number 1220 = B220). This confirms EFR32MG24B220F1536IM48.
    probe-rs read ... b32 0x08000000 8 -> 20001008 08000171 0800265d ... There is an existing image at the start of flash, probably Seeed's factory/Arduino demo (SP 0x20001008, reset 0x08000171). It was NOT erased or flashed.

## Firmware port (scratch checkout, not pushed)
- Checkout: ~/rind-mg24/rind-hardware, a local clone of ~/rind-prcheck/rind-hardware at 8dc9811 (origin main). ~/rind-work/rind-hardware was left alone because the re-pin worker uses it.
- rind submodule: d6ca9a75 (the current pin) with patches 0001-0005 applied by git am on branch hardware/applied, plus one local fix:
    efr32mg24/rind-local-patches/0001-fix-oprf-import-Vec-from-alloc-for-no_std-builds.patch
  At d6ca9a75, rind/src/high/oprf/voprf.rs uses Vec without importing it from alloc, so every no_std build of rind fails (12 errors).
  The RP2040 and nRF52840 boards would hit this too. Check whether it is still present at fd93b5c.
- New dir efr32mg24/ (modelled on rp2040/):
    Cargo.toml (cortex-m, cortex-m-rt, critical-section, embedded-alloc, rtt-target 0.6, criterion-esp shim, rind path dep, the same library list as rp2040; fat LTO; libcrux-p256 at opt-level s)
    .cargo/config.toml (target thumbv8m.main-none-eabihf, target-cpu=cortex-m33, getrandom custom, runner "probe-rs run --chip EFR32MG24B220F1536IM48 --probe 2886:0062"; flip-link left as a TODO because it is not installed)
    memory.x (FLASH 0x08000000 1536K, RAM 0x20000000 256K)
    env.sh (toolchain 1.98.1); build.rs and Cargo.lock copied from rp2040
    src/board.rs: DWT_CYCCNT timer; CPU at the HFRCODPLL reset clock, assumed 19 MHz (TODO: DPLL to 78 MHz, and check against a timer); RTT output; seeded SplitMix64 getrandom (TODO: SE TRNG); HardFault/panic print and halt with bkpt
    src/main.rs: rp2040 main with usb:: replaced by board:: RTT, and a start record with chip efr32mg24 / board xiao-mg24
- First build (sha2) failed in the firmware crate. esp32/src/vectors.rs gates its ring rows on cfg(not(all(target_os="none", not(target_has_atomic="ptr")))), so it expects ring on any bare-metal target with atomics (the nRF52840 path), and Cortex-M33 has atomics.
  ring needs a C cross compiler. alienware has neither arm-none-eabi-gcc nor clang, and .tools/ring-nrf (ring 0.17.14 + patches/ring-0.17.14-thumbv7em.patch) is not present in any checkout here.
- LOCAL WORKAROUND (scratch only, a decision for Kyle): added cfg rind_no_ring to the 8 ring gates in esp32/src/vectors.rs (cfg(not(any(rind_no_ring, all(...))))) and passed --cfg rind_no_ring in efr32mg24/.cargo/config.toml. The ring rows in the bench files were already compiled out by build.rs, as on the RP2040.
  With that, cargo build --release --features sha2 -j 2 (niced, ionice, taskset 12-15) finishes cleanly. Note that the global CARGO_TARGET_DIR is ~/.cargo-target, so the ELF went to ~/.cargo-target/thumbv8m.main-none-eabihf/release/rind-bench-efr32mg24.
  env.sh now sets CARGO_TARGET_DIR=efr32mg24/target for later builds.
- Flash backup before the first flash: ~/rind-mg24/backup/flash-0x08000000-1536K.txt (probe-rs read b32 text dump of all 1536 KB, sha256 7994f6af...). Data runs up to 0x0817e000, so there is factory code plus something in the top page (NVM3/user data?).
- SMOKE TEST PASSED: probe-rs run --probe 2886:0062:0FD8D6E1 --chip EFR32MG24B220F1536IM48 <elf> flashed the board in about 5.5 s and streamed RTT:
    start record: chip efr32mg24, board xiao-mg24, cpu_hz 19000000 (assumed), heap 98304, timer dwt, rng splitmix64
    8/8 KAT checks pass (sha256/sha512 for rind, rustcrypto, libcrux), checks-done failed=0
    50 sha2 results, then a done record with heap_used_max 18172. The run took about 50 s.
    Sample medians (cycles/byte): sha256 8KB rind 40.9, rustcrypto 43.7, libcrux 40.0; sha512 8KB rind 138.6, rustcrypto 144.1, libcrux 138.5; sha512 64B rind 306, rustcrypto 303, libcrux 285
  Log: /workspace/rind-followups/mg24/run-sha2.log (alienware: ~/rind-mg24/run-sha2.log).
  The cycle counts come from DWT and are good. The ns values assume 19 MHz and have not been checked against a timer.
  The EFR32MG24 reset clock was subsequently confirmed to be 20 MHz rather than 19 MHz (cycle counts are unaffected; nanosecond figures assume 19 MHz and are ~5% high).
- The board now runs the sha2 image. The factory image is gone from the low flash pages; it can be restored from the backup dump.

## Next
1. Kyle decides between (a) real ring on M33 (Arm GNU toolchain + an extended thumbv7em patch) and (b) upstreaming the rind_no_ring gate.
2. Kyle decides how to carry the voprf.rs Vec import fix (a rind-hardware patch, or check it at fd93b5c after the re-pin).
2b. Build and run the other 11 images.
3. DPLL 78 MHz clock bring-up and a clock cross-check; SE TRNG; an xtask Board::Efr32mg24 entry; a README row.
