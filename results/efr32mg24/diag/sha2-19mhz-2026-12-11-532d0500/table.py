import json, re, sys, collections
rows = collections.OrderedDict(); start = None; checks = []; extra = []
ts = {}
for line in open(sys.argv[1], errors="replace"):
    m = re.search(r'(?:(\d\d):(\d\d):(\d\d\.\d+): )?RB:(\{.*\})\s*$', line.strip())
    if not m: continue
    t = int(m.group(1))*3600 + int(m.group(2))*60 + float(m.group(3)) if m.group(1) else 0.0
    try: d = json.loads(m.group(4))
    except Exception: continue
    ty = d.get("type")
    if ty == "start": start = d
    elif ty == "check": checks.append(d)
    elif ty in ("trng-check", "checks-done", "done"): extra.append(d)
    elif ty == "clock-check": ts[d["phase"]] = (t, d)
    elif ty == "result":
        parts = d["id"].split("/")
        alg, lib, size = parts[0], parts[1], "/".join(parts[2:])
        rows.setdefault((alg, size), {})[lib] = d
print("start:", json.dumps(start))
for e in extra: print(json.dumps(e))
if "begin" in ts and "end" in ts:
    dt = ts["end"][0] - ts["begin"][0]; cyc = ts["begin"][1]["spin_cycles"]
    print(f"clock-check: {cyc} DWT cycles took {dt:.3f} s host time -> {cyc/dt/1e6:.3f} MHz")
fails = [c for c in checks if not c.get("pass")]
print(f"KATs: {len(checks)-len(fails)}/{len(checks)} pass" + (f"; FAIL: {fails}" if fails else ""))
libs = ["rind", "ring", "rustcrypto", "libcrux"]
print()
print("| op | size | " + " | ".join(f"{l} cyc/B" for l in libs) + " | " + " | ".join(f"{l} us" for l in libs) + " | rind vs ring |")
print("|---|---|" + "---|" * (2*len(libs)+1))
for (alg, size), r in rows.items():
    cpb = [f'{r[l]["cycles_per_byte"]:.1f}' if l in r and "cycles_per_byte" in r[l] else "-" for l in libs]
    us = [f'{r[l]["ns"]/1000:.2f}' if l in r else "-" for l in libs]
    rat = f'{r["rind"]["ns"]/r["ring"]["ns"]:.2f}x' if "rind" in r and "ring" in r else "-"
    print(f"| {alg} | {size} | " + " | ".join(cpb) + " | " + " | ".join(us) + f" | {rat} |")
