#!/usr/bin/env bash
# Waits for alienware to be quiet, then runs the documented kixel-ai/rind#1432 load-aware sweep.
# Protocol source: benchmarks/load/README.md at PR head cb019f4a88f435a685a8ec7a98f79936ca279ef5
# Never touches sync-up, turbo or governor settings.
set -u
B=$HOME/bench/pr1432
SRC=$B/src
RES=$B/results
STATE=$B/STATE
LOG=$B/run.log
LOCK=$HOME/bench/.lock-1432-sweep
CPU=5          # P-core (Arrow Lake, no SMT); same CPU for all passes. Pilot used CPU 5 too.
ROUNDS=5
HEAD=cb019f4a88f435a685a8ec7a98f79936ca279ef5
mkdir -p "$RES"
state(){ echo "$(date -Is) $*" | tee -a "$STATE" >> "$LOG"; }
log(){ echo "$(date -Is) $*" >> "$LOG"; }

# --- lock (exit cleanly if held by a live process) ---
if [ -e "$LOCK" ]; then
  op=$(head -1 "$LOCK" 2>/dev/null)
  if [ -n "$op" ] && kill -0 "$op" 2>/dev/null; then state "lock held by live pid $op; exiting cleanly"; exit 0; fi
  log "removing stale lock (pid $op)"; rm -f "$LOCK"
fi
( set -o noclobber; echo $$ > "$LOCK" ) 2>/dev/null || { state "lost lock race; exiting cleanly"; exit 0; }
cleanup(){ rc=$?; if [ "$(head -1 "$LOCK" 2>/dev/null)" = "$$" ]; then rm -f "$LOCK"; fi; state "exit rc=$rc lock released"; }
trap cleanup EXIT
trap 'state "signal received"; exit 143' INT TERM

busy_jobs(){
  # exact process names (no kworker false matches) plus anything running out of rind-work/sync-up
  { pgrep -x 'lean|lake|cargo|rustc|cargo-nextest|nextest|charon|charon-driver|swole' 2>/dev/null
    pgrep -f 'rind-work/sync-up/(admin|\.tmp|target)' 2>/dev/null; } | sort -u | grep -vx "$$" | tr '\n' ' '
}
load1(){ cut -d' ' -f1 /proc/loadavg; }
wait_quiet(){
  local ok=0 j l
  while :; do
    j=$(busy_jobs); l=$(load1)
    if [ -z "$j" ] && awk -v l="$l" 'BEGIN{exit !(l<1.5)}'; then ok=$((ok+1)); else ok=0; fi
    echo "$(date -Is) waiting: pids=[$j] load1=$l consecutive_quiet=$ok" >> "$LOG"
    echo "$(date -Is) waiting pids=[$j] load1=$l quiet_checks=$ok/2" > "$B/WAITING"
    [ "$ok" -ge 2 ] && return 0
    sleep 60
  done
}

state "runner start pid=$$ head=$HEAD cpu=$CPU rounds=$ROUNDS"
wait_quiet; rm -f "$B/WAITING"
state "host quiet (2 consecutive checks); starting"

cd "$SRC" || exit 2
[ "$(git rev-parse HEAD)" = "$HEAD" ] || { state "ERROR checkout is not $HEAD"; exit 2; }
{
  echo "date: $(date -Is)"; echo "head: $(git rev-parse HEAD)"; uname -a; nproc
  lscpu | grep -E 'Model name|Thread|Core|Socket|max MHz'
  for f in scaling_governor energy_performance_preference; do echo "cpu$CPU $f: $(cat /sys/devices/system/cpu/cpu$CPU/cpufreq/$f 2>&1)"; done
  echo "no_turbo: $(cat /sys/devices/system/intel_pstate/no_turbo 2>&1)  (read only; never modified)"
  echo "loadavg: $(cat /proc/loadavg)"; nix --version; quest --version 2>&1 | head -1
  ls -l /sys/class/powercap/*/energy_uj 2>&1 | head -5
} > "$RES/env.txt" 2>&1

# one pass; retried (after waiting for quiet again) only if the collector's own idle check aborts it
run_pass(){
  local mode=$1 out=$RES/$2.json n=0 rc
  [ -e "$out" ] && { state "$mode: $out already exists, skipping"; return 0; }
  while [ $n -lt 20 ]; do
    n=$((n+1))
    state "$mode: attempt $n start"
    nix develop --command quest gate benchmarks/load/collect "$mode" --cpu $CPU --rounds $ROUNDS --out "$out" > "$RES/$2.attempt$n.log" 2>&1
    rc=$?
    log "$mode attempt $n rc=$rc"
    if [ $rc -eq 0 ] && [ -s "$out" ]; then state "$mode: done -> $out"; return 0; fi
    if grep -qE 'CPUs busy' "$RES/$2.attempt$n.log" 2>/dev/null; then
      state "$mode: aborted by host idle check ($(grep -h 'CPUs busy' "$RES/$2.attempt$n.log" | tail -1)); waiting for quiet and retrying"
      rm -f "$out"; wait_quiet; rm -f "$B/WAITING"; continue
    fi
    state "$mode: FAILED rc=$rc (see $RES/$2.attempt$n.log)"; return 1
  done
  state "$mode: gave up after $n attempts"; return 1
}

fail=0
run_pass sweep  sweep         || fail=1
run_pass quiet  quiet-rerun   || fail=1
# Shared last: the collector adds no workers; it records whatever ordinary load the host has then.
run_pass shared shared        || fail=1

if [ -s "$RES/sweep.json" ] && [ -s "$RES/quiet-rerun.json" ]; then
  extra=""; [ -s "$RES/shared.json" ] && extra="--shared $RES/shared.json"
  benchmarks/load/summarize "$RES/sweep.json" "$RES/quiet-rerun.json" $extra --first-look 5 > "$RES/ratios.csv" 2> "$RES/summarize.err" \
    && state "summarize -> $RES/ratios.csv" || state "summarize FAILED (see summarize.err)"
fi
[ $fail -eq 0 ] && state "all done" || state "finished with failures"
exit $fail
