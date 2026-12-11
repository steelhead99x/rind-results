//! P-256 A/B harness for steelhead99x/rind#141: rind and aws-lc-rs in one
//! process, alternating batches, median ns per call. One JSON line per op.
use std::hint::black_box;
use std::time::Instant;

const PUBLIC_KEY: &[u8; 65] = b"\x04\
\x62\xd5\xbd\x33\x72\xaf\x75\xfe\x85\xa0\x40\x71\x5d\x0f\x50\x24\x28\xe0\x70\x46\x86\x8b\x0b\xfd\xfa\x61\xd7\x31\xaf\xe4\x4f\x26\
\xac\x33\x3a\x93\xa9\xe7\x0a\x81\xcd\x5a\x95\xb5\xbf\x8d\x13\x99\x0e\xb7\x41\xc8\xc3\x88\x72\xb4\xa0\x7d\x27\x5a\x01\x4e\x30\xcf";
const VERIFY_KEY: &[u8; 65] = b"\x04\
\x29\x27\xb1\x05\x12\xba\xe3\xed\xdc\xfe\x46\x78\x28\x12\x8b\xad\x29\x03\x26\x99\x19\xf7\x08\x60\x69\xc8\xc4\xdf\x6c\x73\x28\x38\
\xc7\x78\x79\x64\xea\xac\x00\xe5\x92\x1f\xb1\x49\x8a\x60\xf4\x60\x67\x66\xb3\xd9\x68\x50\x01\x55\x8d\x1a\x97\x4e\x73\x41\x51\x3e";
const MESSAGE: &[u8] = b"\x31\x32\x33\x34\x30\x30";
const SIGNATURE: &[u8; 64] = b"\x2b\xa3\xa8\xbe\x6b\x94\xd5\xec\x80\xa6\xd9\xd1\x19\x0a\x43\x6e\xff\xe5\x0d\x85\xa1\xee\xe8\x59\xb8\xcc\x6a\xf9\xbd\x5c\x2e\x18\x4c\xd6\x0b\x85\x5d\x44\x2f\x5b\x3c\x7b\x11\xeb\x6c\x4e\x0a\xe7\x52\x5f\xe7\x10\xfa\xb9\xaa\x7c\x77\xa6\x7f\x79\xe6\xfa\xdd\x76";

fn batch(calls: u32, f: &mut dyn FnMut()) -> f64 {
    let t = Instant::now();
    for _ in 0..calls {
        f();
    }
    t.elapsed().as_nanos() as f64 / calls as f64
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn run(op: &str, batches: usize, calls: u32, rind: &mut dyn FnMut(), aws: &mut dyn FnMut()) {
    for _ in 0..3 {
        batch(calls / 5, rind);
        batch(calls / 5, aws);
    }
    let (mut r, mut a) = (Vec::new(), Vec::new());
    for i in 0..batches {
        if i % 2 == 0 {
            r.push(batch(calls, rind));
            a.push(batch(calls, aws));
        } else {
            a.push(batch(calls, aws));
            r.push(batch(calls, rind));
        }
    }
    println!("{{\"op\":\"{op}\",\"rind_ns\":{:.1},\"aws_ns\":{:.1}}}", median(r), median(a));
}

fn main() {
    let batches: usize = std::env::var("AB_BATCHES").ok().and_then(|s| s.parse().ok()).unwrap_or(31);
    let calls: u32 = std::env::var("AB_CALLS").ok().and_then(|s| s.parse().ok()).unwrap_or(500);
    let only = std::env::var("AB_OPS").unwrap_or_default();
    let want = |op: &str| only.is_empty() || only.split(',').any(|o| o == op);
    let aws_rng = aws_lc_rs::rand::SystemRandom::new();

    if want("p256-keygen") {
        run("p256-keygen", batches, calls,
            &mut || {
                use rind::agreement::*;
                let k = PrivateKey::generate(&ECDH_P256).unwrap();
                black_box(k.public_key());
            },
            &mut || {
                use aws_lc_rs::agreement;
                let k = agreement::EphemeralPrivateKey::generate(&agreement::ECDH_P256, &aws_rng).unwrap();
                black_box(k.compute_public_key().unwrap());
            });
    }
    if want("p256-ecdsa-keygen") {
        run("p256-ecdsa-keygen", batches, calls,
            &mut || {
                use rind::ecdsa::{KeyPair, sign};
                let k = KeyPair::generate(&sign::P256_SHA256_FIXED).unwrap();
                black_box(k.public_key().as_ref());
            },
            &mut || {
                use aws_lc_rs::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair};
                let k = EcdsaKeyPair::generate(&ECDSA_P256_SHA256_FIXED_SIGNING).unwrap();
                black_box(k.public_key().as_ref());
            });
    }
    if want("p256-ecdh") {
        run("p256-ecdh", batches, calls / 4,
            &mut || {
                use rind::agreement::*;
                let k = PrivateKey::generate(&ECDH_P256).unwrap();
                black_box(k.public_key());
                black_box(k.agree(PUBLIC_KEY).unwrap());
            },
            &mut || {
                use aws_lc_rs::{agreement, error};
                let k = agreement::EphemeralPrivateKey::generate(&agreement::ECDH_P256, &aws_rng).unwrap();
                black_box(k.compute_public_key().unwrap());
                let peer = agreement::UnparsedPublicKey::new(&agreement::ECDH_P256, PUBLIC_KEY);
                agreement::agree_ephemeral(k, peer, error::Unspecified, |m| {
                    black_box(m);
                    Ok(())
                })
                .unwrap();
            });
    }
    if want("p256-ecdsa-sign") {
        let rk = rind::ecdsa::KeyPair::generate(&rind::ecdsa::sign::P256_SHA256_FIXED).unwrap();
        let ak = aws_lc_rs::signature::EcdsaKeyPair::generate(
            &aws_lc_rs::signature::ECDSA_P256_SHA256_FIXED_SIGNING).unwrap();
        run("p256-ecdsa-sign", batches, calls,
            &mut || { black_box(rk.sign(MESSAGE).unwrap()); },
            &mut || { black_box(ak.sign(&aws_rng, MESSAGE).unwrap()); });
    }
    if want("p256-ecdsa-verify") {
        let ak = aws_lc_rs::signature::UnparsedPublicKey::new(
            &aws_lc_rs::signature::ECDSA_P256_SHA256_FIXED, VERIFY_KEY);
        run("p256-ecdsa-verify", batches, calls / 4,
            &mut || {
                use rind::ecdsa::{PublicKey, verify};
                PublicKey::new(&verify::P256_SHA256_FIXED, VERIFY_KEY).unwrap()
                    .verify(MESSAGE, SIGNATURE).unwrap();
            },
            &mut || { ak.verify(MESSAGE, SIGNATURE).unwrap(); });
    }
}
