#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]

extern crate alloc;
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("RB:{{\"type\":\"panic\",\"msg\":\"{}\"}}", info);
    loop {}
}

#[unsafe(no_mangle)]
unsafe extern "Rust" fn __getrandom_v03_custom(dest: *mut u8, len: usize) -> Result<(), getrandom::Error> {
    unsafe { core::ptr::write_bytes(dest, 0x5a, len) };
    Ok(())
}

#[inline(always)]
fn ccount() -> u32 {
    let c: u32;
    unsafe { core::arch::asm!("rsr.ccount {0}", out(reg) c, options(nomem, nostack)) };
    c
}

fn hex(d: &[u8]) -> alloc::string::String {
    use core::fmt::Write;
    let mut s = alloc::string::String::new();
    for b in d { let _ = write!(s, "{:02x}", b); }
    s
}

const SHA256_ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const SHA512_ABC: &str = "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f";
const SHA384_ABC: &str = "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7";
// SHA-256 of 1,000,000 'a' (FIPS 180-2 long message), checked streamed in 1000-byte updates.
const SHA256_MILLION_A: &str = "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0";
const SHA512_MILLION_A: &str = "e718483d0ce769644e2e42c7bc15b4638e1f98b13b2044285632a803afa973ebde0ff244877ea60a4cb0432ce577c31beb009c5c2c49aa2e4eadb217ad8cc09b";

#[esp_hal::main]
fn main() -> ! {
    let _p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(esp_hal::clock::CpuClock::max()));
    esp_alloc::heap_allocator!(size: 64 * 1024);
    // Let USB-serial-JTAG settle so the monitor sees the first lines.
    let t0 = ccount(); while ccount().wrapping_sub(t0) < 240_000_000 {}
    println!("RB:{{\"type\":\"start\",\"image\":\"sha2-baremetal\",\"rind\":\"fd93b5c\",\"cpu_mhz\":240}}");

    use rind::digest::{digest, Context, SHA256, SHA384, SHA512};
    let mut failed = 0;
    let mut check = |name: &str, got: &[u8], want: &str| {
        let ok = hex(got) == want;
        if !ok { failed += 1; }
        println!("RB:{{\"type\":\"check\",\"check\":\"{}\",\"library\":\"rind\",\"pass\":{}}}", name, ok);
    };
    check("sha256/fips180-abc", digest(&SHA256, b"abc").as_ref(), SHA256_ABC);
    check("sha384/fips180-abc", digest(&SHA384, b"abc").as_ref(), SHA384_ABC);
    check("sha512/fips180-abc", digest(&SHA512, b"abc").as_ref(), SHA512_ABC);
    let chunk = [b'a'; 1000];
    for (name, alg, want) in [("sha256/million-a", &SHA256, SHA256_MILLION_A), ("sha512/million-a", &SHA512, SHA512_MILLION_A)] {
        let mut ctx = Context::new(alg);
        for _ in 0..1000 { ctx.update(&chunk); }
        check(name, ctx.finish().as_ref(), want);
    }
    println!("RB:{{\"type\":\"checks-done\",\"failed\":{}}}", failed);

    let buf = alloc::vec![0u8; 16384];
    let sizes: [(usize, &str); 6] = [(32, "32B"), (64, "64B"), (1200, "1200B"), (1350, "1350B"), (8192, "8KB"), (16384, "16KB")];
    for (alg, an) in [(&SHA256, "sha256"), (&SHA512, "sha512")] {
        for &(n, sn) in &sizes {
            let input = &buf[..n];
            for _ in 0..3 { core::hint::black_box(digest(alg, core::hint::black_box(input))); }
            let mut s = [0u32; 21];
            for x in s.iter_mut() {
                let a = ccount();
                core::hint::black_box(digest(alg, core::hint::black_box(input)));
                *x = ccount().wrapping_sub(a);
            }
            s.sort_unstable();
            let med = s[10];
            println!("RB:{{\"type\":\"result\",\"id\":\"{}/rind/{}\",\"ns\":{:.3},\"cycles\":{{\"median\":{},\"min\":{},\"max\":{}}},\"samples\":21}}",
                an, sn, med as f64 / 0.240, med, s[0], s[20]);
        }
    }
    println!("RB:{{\"type\":\"done\"}}");
    loop {}
}
