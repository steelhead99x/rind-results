#!/bin/bash
cd ~/q1206
O=~/tgt-q-1206/release/deps/oprf-a413f4c9b52396a1
P=~/tgt-q-1206/release/deps/p384-9cee546c79d77281
OR="oprf_ristretto255_blind::rind oprf_ristretto255_blind::rustcrypto oprf_ristretto255_evaluate::rind oprf_ristretto255_evaluate::rustcrypto oprf_ristretto255_finalize::rind oprf_ristretto255_finalize::rustcrypto"
PR="p384_ecdsa_sign::rind p384_ecdsa_sign::verified_garbage p384_ecdsa_sign_digest::rind p384_ecdsa_sign_digest::verified_garbage p384_keygen::rind p384_keygen::verified_garbage"
for r in 1 2 3; do
  for b in $OR; do ./prof.sh time $r $O rind-bench/benches/oprf.rs::$b 30 3000; done
  for b in $PR; do ./prof.sh time $r $P rind-bench/benches/p384.rs::$b 30 4000; done
done
for b in oprf_ristretto255_blind::rind oprf_ristretto255_blind::rustcrypto; do ./prof.sh perf 1 $O rind-bench/benches/oprf.rs::$b 30 10000; ./prof.sh dwarf 1 $O rind-bench/benches/oprf.rs::$b 20 5000; done
for b in p384_ecdsa_sign::rind p384_ecdsa_sign::verified_garbage; do ./prof.sh perf 1 $P rind-bench/benches/p384.rs::$b 30 10000; ./prof.sh dwarf 1 $P rind-bench/benches/p384.rs::$b 20 5000; done
echo PROFDONE
