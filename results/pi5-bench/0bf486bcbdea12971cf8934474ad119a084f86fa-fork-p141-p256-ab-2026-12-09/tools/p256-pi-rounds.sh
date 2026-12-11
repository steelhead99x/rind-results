#!/bin/bash
# p256-pi-rounds.sh ROUNDS CORE: interleaved main/head rounds of the #141 harness.
# Each run is pinned to CORE; order rotates per round; the clock and throttle
# state are read before and after each run. Writes rounds.jsonl.
set -u
R=${1:-7}; C=${2:-3}; cd ~/p141-ab
f=/sys/devices/system/cpu/cpu$C/cpufreq/scaling_cur_freq
thr() { vcgencmd get_throttled 2>/dev/null | cut -d= -f2; }
: > rounds.jsonl
for r in $(seq 1 $R); do
  if [ $((r % 2)) -eq 1 ]; then order="main head"; else order="head main"; fi
  for v in $order; do
    # warm the core so ondemand reaches its top clock
    timeout 10 taskset -c $C sh -c 'while :; do :; done' 2>/dev/null
    f0=$(cat $f); t0=$(thr); l0=$(cut -d' ' -f1 /proc/loadavg)
    out=$(taskset -c $C ./target-$v/release/p256-pi-ab)
    f1=$(cat $f); t1=$(thr)
    echo "$out" | while read -r line; do
      echo "{\"round\":$r,\"variant\":\"$v\",\"f0\":$f0,\"f1\":$f1,\"thr0\":\"$t0\",\"thr1\":\"$t1\",\"load0\":$l0,${line#\{}" >> rounds.jsonl
    done
    sync
  done
done
echo DONE >> rounds.done
