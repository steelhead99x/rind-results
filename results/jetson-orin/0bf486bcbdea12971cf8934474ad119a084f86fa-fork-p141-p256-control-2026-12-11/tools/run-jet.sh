#!/bin/bash
# Jetson control for #141: build main and head harnesses offline, then 9 interleaved rounds.
cd ~/jet141; set -u
[ -x ~/rust/bin/cargo ] || { tar xJf rust-1.98.1-aarch64-unknown-linux-gnu.tar.xz && rust-1.98.1-aarch64-unknown-linux-gnu/install.sh --prefix=$HOME/rust --without=rust-docs >/dev/null; }
export PATH=$HOME/rust/bin:$PATH CARGO_HOME=$HOME/jet141/cargo-home
rm -f build.done; for v in main head; do (cd h-$v && CARGO_TARGET_DIR=$HOME/jet141/target-$v cargo build --release --offline > ../build-$v.log 2>&1); echo "$v rc=$?" >> build.done; done
grep -q "main rc=0" build.done && grep -q "head rc=0" build.done || { echo BUILD FAILED > jet.done; exit 1; }
CORE=3; : > rounds.jsonl
timeout 10 taskset -c $CORE sh -c 'while :; do :; done'
for r in $(seq 1 9); do
  if [ $((r % 2)) = 1 ]; then order="main head"; else order="head main"; fi
  for v in $order; do f0=$(cat /sys/devices/system/cpu/cpu$CORE/cpufreq/scaling_cur_freq)
    out=$(taskset -c $CORE ./target-$v/release/p256-pi-ab)
    f1=$(cat /sys/devices/system/cpu/cpu$CORE/cpufreq/scaling_cur_freq)
    echo "$out" | while read -r line; do [ -n "$line" ] && echo "{\"round\":$r,\"variant\":\"$v\",\"f0\":$f0,\"f1\":$f1,\"thr0\":\"na\",\"thr1\":\"na\",\"load0\":0,${line#\{}"; done >> rounds.jsonl
  done
done
echo "ALLDONE" > jet.done
