# EFR32MG24 (Seeed XIAO MG24 Sense) first sha2 run, 2026-12-11

- Chip: EFR32MG24B220F1536IM48 over CMSIS-DAP with probe-rs 0.32.0, on alienware-001.
- Firmware: rind-hardware efr32mg24 (WIP), with the rind submodule at 532d0500d84d58c658fbd70053787c5db8ee5d02. Output over RTT, timed with the M33 DWT cycle counter. The core ran at the 19 MHz reset clock.
- The EFR32MG24 reset clock was subsequently confirmed to be 20 MHz rather than 19 MHz (cycle counts are unaffected; nanosecond figures assume 19 MHz and are ~5% high).
- Result: 8/8 KATs pass, 50 timing rows, 18,172 B peak heap. At 8 KB, in cycles/byte: SHA-256 is rind 40.9, RustCrypto 43.7, libcrux 40.0; SHA-512 is rind 138.6, RustCrypto 144.1, libcrux 138.5.
- ring was gated out (rind_no_ring) for this run. A local no_std import fix was applied to voprf.rs.
- The 78 MHz and ring rerun is in progress (RIN-20) and is not part of this set.
- Files: run-sha2.log (the raw RB lines), table.py, NOTES-session.md.
