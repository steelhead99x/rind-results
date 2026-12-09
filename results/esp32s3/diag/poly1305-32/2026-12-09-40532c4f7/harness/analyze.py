#!/usr/bin/env python3
# Usage: analyze.py <raw-dir> [earlier-compare.md]
# Reads raw/round-N/{base,pr}/run-1.jsonl, checks every run (image name,
# 240 MHz, 80 MHz flash, all known-answer checks pass, done), and prints a
# Markdown table: per row, the median over rounds of each image's per-run
# median cycles, each side's spread ((max-min)/median), the ratio pr/base of
# the medians, and the range of the five paired per-round ratios.
import json, os, re, statistics, sys

raw = sys.argv[1]
earlier = {}
if len(sys.argv) > 2:
    for line in open(sys.argv[2]):
        m = re.match(r"\| `([^`]+)` \| ([\d,]+) \| ([\d,]+) \| ([\d.]+) \|", line)
        if m and "/rind/" in m.group(1):
            earlier[m.group(1)] = (int(m.group(2).replace(",", "")), int(m.group(3).replace(",", "")), float(m.group(4)))

rounds = sorted(int(d.split("-")[1]) for d in os.listdir(raw) if d.startswith("round-"))
data = {"base": {}, "pr": {}}
checks = {"base": [0, 0], "pr": [0, 0]}
for r in rounds:
    for side in ("base", "pr"):
        d = os.path.join(raw, f"round-{r}", side)
        recs = [json.loads(l) for l in open(os.path.join(d, "run-1.jsonl"))]
        log = open(os.path.join(d, "run-1.log")).read()
        start = next(x for x in recs if x["type"] == "start")
        assert start["image"] == side and start["cpu_hz"] == 240_000_000, (r, side, start)
        assert "Boot SPI Speed : 80MHz" in log, (r, side)
        assert recs[-1]["type"] == "done", (r, side)
        for x in recs:
            if x["type"] == "check":
                checks[side][0 if x["pass"] else 1] += 1
            if x["type"] == "result" and not x["id"].startswith("harness/"):
                data[side].setdefault(x["id"], {})[r] = x["cycles"]["median"]

order = ["32B", "quic-128B", "quic-256B", "quic-512B", "1200B", "1350B", "16KB"]
groups = ["chacha20poly1305/rind", "chacha20poly1305-open/rind", "xchacha20poly1305/rind", "chacha20poly1305/rustcrypto"]
print(f"Rounds: {len(rounds)}. Known-answer checks: base {checks['base'][0]} passed, {checks['base'][1]} failed; pr {checks['pr'][0]} passed, {checks['pr'][1]} failed.\n")
hdr = "| Row | HACL* cycles (spread) | 26-bit cycles (spread) | 26-bit / HACL* | per-round range |"
if earlier:
    hdr += " 2026-11-12 |"
print(hdr)
print("|---|---:|---:|---:|---:|" + ("---:|" if earlier else ""))
out = []
for g in groups:
    for s in order:
        rid = f"{g}/{s}"
        a = [data["base"][rid][r] for r in rounds]
        b = [data["pr"][rid][r] for r in rounds]
        ma, mb = statistics.median(a), statistics.median(b)
        sa, sb = (max(a) - min(a)) / ma * 100, (max(b) - min(b)) / mb * 100
        pr = [data["pr"][rid][r] / data["base"][rid][r] for r in rounds]
        row = f"| `{rid}` | {ma:,.0f} ({sa:.2f}%) | {mb:,.0f} ({sb:.2f}%) | {mb/ma:.3f} | {min(pr):.3f}-{max(pr):.3f} |"
        if earlier:
            e = earlier.get(rid)
            row += f" {e[2]:.3f} |" if e else " - |"
        print(row)
        out.append({"id": rid, "base": a, "pr": b, "base_median": ma, "pr_median": mb, "ratio": mb / ma, "paired": pr})
json.dump({"rounds": rounds, "checks": checks, "rows": out}, open(os.path.join(os.path.dirname(os.path.abspath(raw)), "summary.json"), "w"), indent=1)
