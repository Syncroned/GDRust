"""Iterative corridor scanner: repeatedly insert the best single press until no improvement."""
import json, subprocess, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from corridor_scan import scan, canon, run_batch

LEVEL, CHAINFILE = sys.argv[1], sys.argv[2]
LO, HI = int(sys.argv[3]), int(sys.argv[4])
chain = canon(json.load(open(CHAINFILE))['presses'])
base = run_batch([chain])[0]
bestx = base[0]
print(f'start x{bestx:.0f} t{base[1]}', flush=True)
for it in range(40):
    lo = max(LO, base[1] - 400)
    hi = min(HI, base[1] + 30)
    res = scan(chain, lo, hi, 3, workers=4)
    if not res or res[0][0][0] <= bestx + 1:
        print(f'iter{it}: no improvement, stop at x{bestx:.0f}', flush=True)
        break
    (x, dt), (t2, d) = res[0]
    chain = canon(chain + [f'{t2}:{d}'])
    bestx = x
    print(f'iter{it}: +{t2}:{d} -> x{x:.0f} t{dt}', flush=True)
    json.dump({'presses': chain}, open(CHAINFILE + '.corridor', 'w'))
    base = (x, dt)
print(f'final x{bestx:.0f}', flush=True)
