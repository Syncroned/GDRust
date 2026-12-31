#!/usr/bin/env python3
"""Ball-section threader: flip presses only valid at on-ground ticks.
Extracts surface-contact ticks from the trace of each dying run and scans
flip presses exactly there — massively constraining the search."""
import json, subprocess, sys
import concurrent.futures

LEVEL, CHAINFILE = sys.argv[1], sys.argv[2]
MAXITER = int(sys.argv[3]) if len(sys.argv) > 3 else 200

def load():
    return json.load(open(CHAINFILE))['presses']
def save(chain):
    json.dump({'presses': chain}, open(CHAINFILE, 'w'))

def run_trace(presses, tag):
    tf = f'/tmp/bt_{tag}.json'
    ticks = str(min(42000, max((int(p.split(':')[0]) for p in presses), default=0) + 2600))
    subprocess.run(['/home/ubuntu/repos/gd-runtime/target/release/gdrt','simulate',LEVEL,
                    '--ticks',ticks,'--presses',','.join(presses),'--trace',tf], capture_output=True,
                   cwd='/home/ubuntu/repos/gd-runtime')
    try:
        return json.load(open(tf))
    except Exception:
        return []

def summarize(s):
    if not s: return 0.0, 0, 'Cube'
    return max(x['x'] for x in s), s[-1]['tick'], s[-1].get('mode','Cube')

chain = load()
for it in range(1, MAXITER + 1):
    s = run_trace(chain, f'base{it}')
    x0, t0, mode0 = summarize(s)
    print(f'iter{it}: x{x0:.0f} t{t0} {mode0}', flush=True)
    # gather on-ground ticks in the window before death (ball flips must land on surface)
    ground_ticks = [x['tick'] for x in s if x.get('on_ground') and x['tick'] < t0 - 4 and t0 - 900 < x['tick']]
    # dedupe to transition starts (first tick of each grounded run)
    starts = []
    prev = -10
    for t in ground_ticks:
        if t > prev + 1: starts.append(t)
        prev = t
    cands = []
    meta = []
    for st in starts[-60:]:
        for off in (0, 1, 2):
            c = sorted(chain + [f'{st+off}:5'], key=lambda p: int(p.split(':')[0]))
            cands.append((c, f'i{it}_{len(meta)%200}'))
            meta.append(st+off)
    # also try deleting the last 1-2 presses combined with a fresh flip
    key = lambda p: int(p.split(':')[0])
    for trim in (1, 2):
        if len(chain) > trim:
            base = chain[:-trim]
            for st in starts[-30:]:
                c = sorted(base + [f'{st}:5'], key=key)
                cands.append((c, f'i{it}t{trim}_{len(meta)%200}'))
                meta.append(-trim*100000 + st)
    if not cands:
        print('no candidates — stuck', flush=True)
        break
    with concurrent.futures.ProcessPoolExecutor(8) as ex:
        results = list(ex.map(run_trace, [c for c,_ in cands], [t for _,t in cands], chunksize=4))
    best = None
    for c, r in zip([c for c,_ in cands], results):
        xx, tt, mm = summarize(r)
        score = (xx, tt)
        if best is None or score > best[0]:
            best = (score, c, mm)
    if best and best[0] > (x0, t0):
        chain = best[1]
        save(chain)
        print(f'  -> x{best[0][0]:.0f} t{best[0][1]} {best[2]}', flush=True)
    else:
        print('no improvement — wall', flush=True)
        break
print('ball thread done', flush=True)
