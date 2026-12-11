#!/usr/bin/env python3
"""Summarize rounds.jsonl by #141's quest rule: median of per-round medians,
a round dropped for an op when the aws-lc-rs control moved >2% between the
two variants or the clock changed during a run."""
import json, statistics, sys
rows = [json.loads(l) for l in open(sys.argv[1]) if l.startswith("{")]
ops = ["p256-keygen", "p256-ecdsa-keygen", "p256-ecdh", "p256-ecdsa-sign", "p256-ecdsa-verify"]
by = {}
for r in rows:
    by.setdefault((r["op"], r["round"]), {})[r["variant"]] = r
print("| op | main µs | head µs | head/main | aws-lc-rs µs | main/aws | head/aws | clean rounds |")
print("|---|---:|---:|---:|---:|---:|---:|---:|")
verdict = {}
for op in ops:
    m, h, a, n, dropped = [], [], [], 0, []
    for (o, rnd), v in sorted(by.items()):
        if o != op or "main" not in v or "head" not in v: continue
        vm, vh = v["main"], v["head"]
        ctl = vh["aws_ns"] / vm["aws_ns"]
        clock = all(x["f0"] == x["f1"] for x in (vm, vh))
        if abs(ctl - 1) > 0.02 or not clock:
            dropped.append(rnd); continue
        m.append(vm["rind_ns"]); h.append(vh["rind_ns"]); a.append((vm["aws_ns"] + vh["aws_ns"]) / 2); n += 1
    if not n:
        print(f"| {op} | – | – | – | – | – | – | 0 |"); continue
    M, H, A = statistics.median(m), statistics.median(h), statistics.median(a)
    verdict[op] = H / M
    print(f"| {op} | {M/1000:.2f} | {H/1000:.2f} | {H/M:.3f} | {A/1000:.2f} | {M/A:.3f} | {H/A:.3f} | {n} (dropped {dropped or 'none'}) |")
need = ["p256-keygen", "p256-ecdh", "p256-ecdsa-sign"]
ok = all(op in verdict and verdict[op] <= 0.95 for op in need) and verdict.get("p256-ecdsa-verify", 9) <= 1.02
print()
print("Rule (keygen, ECDH, sign each ≥5% faster; verify ≤2% slower):", "PASS" if ok else "FAIL")
