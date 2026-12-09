// SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0

//! rind's ChaCha20-Poly1305 (seal and open) and XChaCha20-Poly1305 (seal)
//! rows on the ESP32-S3, at rind-bench's `AEAD_ROWS` sizes and AADs, timed
//! with rind-hardware's criterion-esp shim (CCOUNT, 0.2 s warm-up, 11-51
//! samples of >= 2 ms, median). The same source builds against two rind
//! trees, so the only difference between the images is rind's Poly1305.
//! RustCrypto's ChaCha20-Poly1305 seal is a control: its code is the same in
//! both images. Known-answer checks run before any timing.

use esp_idf_svc::sys;

const KEY: [u8; 32] = [0; 32];
const NONCE: [u8; 12] = [0; 12];
const AAD: &[u8] = &[0; 32];
const QUIC_AAD: &[u8] = &[0; 13];
/// rind-bench's `AEAD_ROWS`, in its order and with its labels.
const ROWS: [(usize, &str, &[u8]); 7] = [
    (32, "32B", AAD),
    (1200, "1200B", AAD),
    (1350, "1350B", AAD),
    (16384, "16KB", AAD),
    (128, "quic-128B", QUIC_AAD),
    (256, "quic-256B", QUIC_AAD),
    (512, "quic-512B", QUIC_AAD),
];

fn ccount() -> u32 {
    // SAFETY: reads a special register; no memory is touched.
    unsafe { sys::xthal_get_ccount() }
}

fn wall_ns() -> u64 {
    // SAFETY: a read of a free-running hardware timer.
    unsafe { sys::esp_timer_get_time() as u64 * 1000 }
}

fn hex(s: &str) -> Vec<u8> {
    let s: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    s.chunks(2)
        .map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}

fn check(name: &str, ok: bool) -> bool {
    criterion::emit(&format!(
        "{{\"type\":\"check\",\"check\":\"{name}\",\"library\":\"rind\",\"pass\":{ok}}}"
    ));
    ok
}

/// A deterministic byte stream for the cross-checks.
fn fill(seed: u32, out: &mut [u8]) {
    let mut x = seed.wrapping_mul(0x9e37_79b9) | 1;
    for b in out {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *b = x as u8;
    }
}

fn rind_key(key: &[u8; 32]) -> rind::aead::Key {
    rind::aead::Key::new(&rind::aead::CHACHA20_POLY1305, key).unwrap()
}

/// RFC 8439 2.8.2, then rind against RustCrypto at every length 0..=300 and
/// at each row's length (seal, open, and a flipped tag refused), then
/// XChaCha20-Poly1305 both ways against RustCrypto. Returns whether all pass.
fn checks() -> bool {
    use chacha20poly1305::{AeadInOut, KeyInit};
    let mut all = true;

    let key: [u8; 32] = hex("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f")
        .try_into()
        .unwrap();
    let nonce: [u8; 12] = hex("070000004041424344454647").try_into().unwrap();
    let aad = hex("50515253c0c1c2c3c4c5c6c7");
    let pt = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
    let want_ct = hex(concat!(
        "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d63dbea45e8ca9671282fafb69da92728b",
        "1a71de0a9e060b2905d6a5b67ecd3b3692ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc",
        "3ff4def08e4b7a9de576d26586cec64b6116"
    ));
    let want_tag = hex("1ae10b594f09e26a7e902ecbd0600691");
    let k = rind_key(&key);
    let mut buf = pt.to_vec();
    let tag = k
        .seal_in_place_separate_tag(rind::aead::Nonce::assume_unique_for_key(nonce), &aad, &mut buf)
        .unwrap();
    all &= check(
        "chacha20poly1305/rfc8439-2.8.2",
        buf == want_ct && tag.as_ref() == &want_tag[..],
    );
    let opened = k
        .open_in_place_separate_tag(
            rind::aead::Nonce::assume_unique_for_key(nonce),
            &aad,
            tag,
            &mut buf,
        )
        .map(|p| p == &pt[..])
        .unwrap_or(false);
    all &= check("chacha20poly1305-open/rfc8439-2.8.2", opened);

    let mut lens: Vec<usize> = (0..=300).collect();
    lens.extend(ROWS.iter().map(|r| r.0));
    let (mut seal_ok, mut open_ok, mut forge_ok) = (true, true, true);
    let mut xseal_ok = true;
    let mut xopen_ok = true;
    for (i, &len) in lens.iter().enumerate() {
        let mut key = [0u8; 32];
        fill(i as u32 + 1, &mut key);
        let mut nonce = [0u8; 12];
        fill(i as u32 + 1000, &mut nonce);
        let mut aad = vec![0u8; i % 40];
        fill(i as u32 + 2000, &mut aad);
        let mut pt = vec![0u8; len];
        fill(i as u32 + 3000, &mut pt);

        let rc = chacha20poly1305::ChaCha20Poly1305::new_from_slice(&key).unwrap();
        let mut want = pt.clone();
        let want_tag = rc
            .encrypt_inout_detached((&nonce).into(), &aad, want.as_mut_slice().into())
            .unwrap();
        let k = rind_key(&key);
        let mut got = pt.clone();
        let tag = k
            .seal_in_place_separate_tag(rind::aead::Nonce::assume_unique_for_key(nonce), &aad, &mut got)
            .unwrap();
        seal_ok &= got == want && tag.as_ref() == want_tag.as_slice();
        let mut ct = want.clone();
        open_ok &= k
            .open_in_place_separate_tag(
                rind::aead::Nonce::assume_unique_for_key(nonce),
                &aad,
                tag,
                &mut ct,
            )
            .map(|p| p == &pt[..])
            .unwrap_or(false);
        let mut bad: [u8; 16] = tag.as_ref().try_into().unwrap();
        bad[i % 16] ^= 1 << (i % 8);
        let mut ct = want.clone();
        forge_ok &= k
            .open_in_place_separate_tag(
                rind::aead::Nonce::assume_unique_for_key(nonce),
                &aad,
                rind::aead::Tag::try_from(&bad[..]).unwrap(),
                &mut ct,
            )
            .is_err();

        // XChaCha20-Poly1305: rind seals, RustCrypto opens; RustCrypto seals
        // under a fixed nonce, rind opens.
        let xk = rind::aead::RandomizedNonceKey::new(&key);
        let xrc = chacha20poly1305::XChaCha20Poly1305::new_from_slice(&key).unwrap();
        let mut sealed = pt.clone();
        let n = xk.seal_in_place_append_tag(&aad, &mut sealed).unwrap();
        let n24: [u8; 24] = n.as_ref().try_into().unwrap();
        let (body, t) = sealed.split_at_mut(len);
        xseal_ok &= xrc
            .decrypt_inout_detached((&n24).into(), &aad, body.into(), (&*t).try_into().unwrap())
            .is_ok()
            && body == &pt[..];
        let mut xn = [0u8; 24];
        fill(i as u32 + 4000, &mut xn);
        let mut ct = pt.clone();
        let t = xrc
            .encrypt_inout_detached((&xn).into(), &aad, ct.as_mut_slice().into())
            .unwrap();
        ct.extend_from_slice(&t);
        xopen_ok &= xk
            .open_in_place(rind::aead::RandomNonce::from(xn), &aad, &mut ct)
            .map(|p| p == &pt[..])
            .unwrap_or(false);
    }
    all &= check("chacha20poly1305/agrees-with-rustcrypto-0..300-and-rows", seal_ok);
    all &= check("chacha20poly1305-open/agrees-with-rustcrypto-0..300-and-rows", open_ok);
    all &= check("chacha20poly1305-open/refuses-flipped-tag", forge_ok);
    all &= check("xchacha20poly1305/rustcrypto-opens-rind", xseal_ok);
    all &= check("xchacha20poly1305-open/rind-opens-rustcrypto", xopen_ok);
    all
}

/// A zeroed buffer starting on a 64-byte boundary, as rind-bench's `Buf`.
struct Buf {
    bytes: Vec<u8>,
    start: usize,
    len: usize,
}

impl Buf {
    fn zeros(len: usize) -> Self {
        let bytes = vec![0; len + 63];
        let start = bytes.as_ptr().addr().wrapping_neg() % 64;
        Self { bytes, start, len }
    }
    fn get(&mut self) -> &mut [u8] {
        &mut self.bytes[self.start..self.start + self.len]
    }
}

fn benches() {
    use chacha20poly1305::{AeadInOut, KeyInit};
    let mut c = criterion::Criterion::default();

    let mut g = c.benchmark_group("chacha20poly1305");
    for (len, label, aad) in ROWS {
        g.throughput(criterion::Throughput::Bytes(len as u64));
        let key = rind_key(&KEY);
        let mut buf = Buf::zeros(len);
        g.bench_function(criterion::BenchmarkId::new("rind", label), |b| {
            b.iter(|| {
                key.seal_in_place_separate_tag(
                    rind::aead::Nonce::assume_unique_for_key(NONCE),
                    aad,
                    buf.get(),
                )
                .unwrap()
            })
        });
        let rc = chacha20poly1305::ChaCha20Poly1305::new_from_slice(&KEY).unwrap();
        let mut buf = Buf::zeros(len);
        g.bench_function(criterion::BenchmarkId::new("rustcrypto", label), |b| {
            b.iter(|| {
                rc.encrypt_inout_detached((&NONCE).into(), aad, buf.get().into())
                    .unwrap()
            })
        });
    }
    g.finish();

    // As rind-bench's `Open`: each call copies a ciphertext rind sealed into
    // the buffer, then opens it.
    let mut g = c.benchmark_group("chacha20poly1305-open");
    for (len, label, aad) in ROWS {
        g.throughput(criterion::Throughput::Bytes(len as u64));
        let key = rind_key(&KEY);
        let mut ct = Buf::zeros(len);
        let tag = key
            .seal_in_place_separate_tag(rind::aead::Nonce::assume_unique_for_key(NONCE), aad, ct.get())
            .unwrap();
        let tag: [u8; 16] = tag.as_ref().try_into().unwrap();
        let mut buf = Buf::zeros(len);
        g.bench_function(criterion::BenchmarkId::new("rind", label), |b| {
            b.iter(|| {
                let out = buf.get();
                out.copy_from_slice(ct.get());
                key.open_in_place_separate_tag(
                    rind::aead::Nonce::assume_unique_for_key(NONCE),
                    aad,
                    rind::aead::Tag::try_from(&tag[..]).unwrap(),
                    out,
                )
                .is_ok()
            })
        });
    }
    g.finish();

    // As rind-bench's xchacha20poly1305 rind row: a fresh random nonce per
    // seal, the tag appended to a Vec with room for it.
    let mut g = c.benchmark_group("xchacha20poly1305");
    for (len, label, aad) in ROWS {
        g.throughput(criterion::Throughput::Bytes(len as u64));
        let key = rind::aead::RandomizedNonceKey::new(&KEY);
        let mut buf = Vec::with_capacity(len + 16);
        buf.resize(len, 0u8);
        g.bench_function(criterion::BenchmarkId::new("rind", label), |b| {
            b.iter(|| {
                buf.truncate(len);
                key.seal_in_place_append_tag(aad, &mut buf).unwrap()
            })
        });
    }
    g.finish();
}

fn harness_checks() {
    let (w0, c0) = (wall_ns(), ccount());
    let mut spins = 0u64;
    while wall_ns() - w0 < 1_000_000_000 {
        spins += 1;
    }
    let (w1, c1) = (wall_ns(), ccount());
    criterion::emit(&format!(
        "{{\"type\":\"clock\",\"wall_ns\":{},\"cycles\":{},\"spins\":{spins}}}",
        w1 - w0,
        c1.wrapping_sub(c0)
    ));
    let mut c = criterion::Criterion::default();
    c.bench_function("harness/empty/iter", |b| b.iter(|| ()));
}

const STACK: usize = 64 * 1024;

fn main() {
    sys::link_patches();
    esp_idf_svc::hal::task::thread::ThreadSpawnConfiguration {
        name: Some(c"bench"),
        stack_size: STACK,
        priority: 20,
        pin_to_core: Some(esp_idf_svc::hal::cpu::Core::Core1),
        ..Default::default()
    }
    .set()
    .unwrap();
    let thread = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(run)
        .unwrap();
    thread.join().unwrap();
    // Idle afterwards; the host capture ends on the "done" line.
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

fn run() {
    criterion::set_clock(ccount);
    criterion::set_wall_clock(wall_ns);
    // SAFETY: plain reads of the clock tree and of this task's core.
    let (cpu_hz, core) = unsafe {
        (
            sys::esp_rom_get_cpu_ticks_per_us() * 1_000_000,
            sys::xTaskGetCoreID(sys::xTaskGetCurrentTaskHandle()),
        )
    };
    assert_eq!(cpu_hz, 240_000_000, "the benchmarks assume 240 MHz");
    criterion::set_config(criterion::Config::ESP32S3_240MHZ);
    criterion::emit(&format!(
        concat!(
            "{{\"type\":\"start\",\"chip\":\"esp32s3\",\"cpu_hz\":{},\"core\":{},",
            "\"idf\":\"{}\",\"rind_backend\":\"portable\",\"image\":\"{}\",\"profile\":\"{}\",",
            "\"free_heap\":{}}}"
        ),
        cpu_hz,
        core,
        // SAFETY: ESP-IDF's version string is static and NUL-terminated.
        unsafe { core::ffi::CStr::from_ptr(sys::esp_get_idf_version()) }.to_string_lossy(),
        env!("RIND_POLY_IMAGE"),
        if cfg!(debug_assertions) { "debug" } else { "release" },
        // SAFETY: a read of the heap's statistics.
        unsafe { sys::esp_get_free_heap_size() },
    ));
    let ok = checks();
    harness_checks();
    if ok {
        benches();
    } else {
        criterion::emit("{\"type\":\"skipped\",\"id\":\"*\",\"reason\":\"failed a known-answer check\"}");
    }
    criterion::emit("{\"type\":\"done\"}");
}
