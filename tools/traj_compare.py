#!/usr/bin/env python3
"""Compare replay-logged real-binary trajectory against the sim trace.

Pairs samples by x-position and reports y-divergence profile over x.
Usage: python3 tools/traj_compare.py /tmp/rlog.jsonl /tmp/sim_trace.json [run]
"""
import json, sys

rlog, simfile = sys.argv[1], sys.argv[2]
want_run = int(sys.argv[3]) if len(sys.argv) > 3 else None

sim = [json.loads(l) for l in open(simfile) if l.strip().startswith('{')] if simfile.endswith('.jsonl') else json.load(open(simfile))
# sim trace: list of dicts with x, y, mode
sx = [s['x'] for s in sim]
sy = [s['y'] for s in sim]

runs = {}
for line in open(rlog):
    try: j = json.loads(line)
    except Exception: continue
    if 'x' in j and 'y' in j:
        runs.setdefault(j['r'], []).append((j['x'], j['y']))

def sim_y_at(x):
    # binary search-ish: linear scan is fine for coarse use via index
    import bisect
    i = bisect.bisect_left(sx, x)
    if i <= 0: return sy[0]
    if i >= len(sx): return sy[-1]
    x0, x1 = sx[i-1], sx[i]
    if x1 - x0 < 1e-9: return sy[i]
    f = (x - x0) / (x1 - x0)
    return sy[i-1] * (1-f) + sy[i] * f

# aggregate ALL runs: median dy per 250u x-bin; samples within 80u of a run's
# death point are excluded (death-spiral pollution)
XOFF = 17.6
bins = {}
ndead = 0
for r, pts in sorted(runs.items()):
    if want_run and r != want_run: continue
    if len(pts) < 20: continue
    mx = max(p[0] for p in pts)
    for x, y in pts:
        lx = x + XOFF
        if lx < 100: continue
        if x > mx - 80:  # near-death samples excluded
            ndead += 1; continue
        b = int(lx // 250) * 250
        bins.setdefault(b, []).append(y - sim_y_at(lx))
print(f'{len(runs)} runs aggregated, {ndead} death-near samples excluded')
print('xbin  n  median_dy  mean_dy  p90abs')
for b in sorted(bins):
    ds = sorted(bins[b])
    med = ds[len(ds)//2]
    mean = sum(ds)/len(ds)
    p90 = sorted(abs(v) for v in ds)[int(len(ds)*0.9)]
    print(f'{b:6d} {len(ds):4d} {med:+9.2f} {mean:+8.2f} {p90:8.2f}')
