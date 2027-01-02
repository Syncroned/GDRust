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

best = None
for r, pts in sorted(runs.items()):
    if want_run and r != want_run: continue
    mx = max(p[0] for p in pts)
    if best is None or mx > best[0]:
        best = (mx, r, pts)

if best is None:
    print('no runs'); sys.exit()
mx, r, pts = best
print(f'run{r}: {len(pts)} samples, max_x {mx:.0f}')
# divergence profile in 500-wide x bins
XOFF = 17.6  # mem-x behind sim/level x
bins = {}
for x, y in pts:
    lx = x + XOFF  # convert mem-x to level-x
    if lx < 100 or lx > mx: continue
    b = int(lx // 500) * 500
    d = y - sim_y_at(lx)
    bins.setdefault(b, []).append(d)
print('xbin  n  mean_dy  maxabs_dy')
for b in sorted(bins):
    ds = bins[b]
    print(f'{b:6d} {len(ds):4d} {sum(ds)/len(ds):+8.2f} {max(abs(v) for v in ds):8.2f}')
