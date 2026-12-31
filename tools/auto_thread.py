"""Automated wall-cracking: iteratively scans press-grid extensions and applies the best.
Usage: auto_thread.py LEVEL CHAINFILE [maxiter]"""
import json, subprocess, sys
import concurrent.futures

LEVEL = sys.argv[1]
CHAINF = sys.argv[2]
MAXITER = int(sys.argv[3]) if len(sys.argv) > 3 else 60

def run(args):
    presses, tag = args
    tf = f'/tmp/at_{tag}.json'
    subprocess.run(['./target/release/gdrt','simulate',LEVEL,
                    '--ticks','40000','--presses',','.join(presses),'--trace',tf], capture_output=True)
    try:
        s = json.load(open(tf))
        s = s['samples'] if isinstance(s,dict) and 'samples' in s else s
        return s[-1]['x'], s[-1]['tick']
    except Exception:
        return 0.0, 0

def run_many(cands):
    with concurrent.futures.ProcessPoolExecutor(8) as ex:
        return list(ex.map(run, cands))

def load():
    return json.load(open(CHAINF))['presses']
def save(c):
    json.dump({'presses': c}, open(CHAINF,'w'))

for it in range(MAXITER):
    chain = load()
    x0, t0 = run((chain, 63))
    if x0 > 24900 or not chain and x0 > 26300:
        print('COMPLETE-ish x', round(x0), flush=True)
    # candidate scans: (a) add press in window before death; (b) shorten last long hold + re-press
    cands = []
    for tt in range(max(1, t0-350), t0+5, 6):
        for d in (6, 12, 25, 40, 70):
            c = sorted(chain + [f'{tt}:{d}'], key=lambda p: int(p.split(':')[0]))
            cands.append((c, tt*1000+d))
    # hold shortening variants: for each long hold ending near death
    for p in chain:
        t, d = p.split(':'); t=int(t); d=int(d)
        if d >= 100 and t + d > t0 - 200 and t < t0:
            for short in (40, 60):
                base = [q for q in chain if q != p]
                for t2 in range(t+short+2, min(t+short+120, t0+5), 8):
                    c = sorted(base + [f'{t}:{short}', f'{t2}:40'], key=lambda z: int(z.split(':')[0]))
                    cands.append((c, 900000+t*1000+short))
    # dedupe identical chains
    uniq = {}
    for c, tag in cands:
        key = ','.join(c)
        if key not in uniq: uniq[key] = (c, tag)
    cands = list(uniq.values())
    results = run_many([(c, i%64) for i,(c,tag) in enumerate(cands)])
    best_i = max(range(len(results)), key=lambda i: results[i][0])
    bx, bt = results[best_i]
    if bx > x0 + 1:
        save(cands[best_i][0])
        print(f'iter{it}: x{round(x0)} -> x{round(bx)} tick{bt}', flush=True)
    else:
        # backtrack: drop the last 1-3 presses (by start tick) and retry scanning
        print(f'iter{it}: no progress at x{round(x0)} — backtracking', flush=True)
        ordered = sorted(chain, key=lambda p: int(p.split(':')[0]))
        best_bt = None
        for trim in (1, 2, 3):
            if len(ordered) <= trim: continue
            base = ordered[:-trim]
            btx, btt = run((base, 62))
            # rescan from the trimmed base
            cands2 = []
            for tt in range(max(1, btt-420), btt+5, 5):
                for d in (6, 12, 15, 25, 40, 70):
                    c = sorted(base + [f'{tt}:{d}'], key=lambda p: int(p.split(':')[0]))
                    cands2.append((c, tt*1000+d))
            uniq2 = {}
            for c, tag in cands2:
                key = ','.join(c)
                if key not in uniq2: uniq2[key] = (c, tag)
            cands2 = list(uniq2.values())
            res2 = run_many([(c, (i+32)%64) for i,(c,tag) in enumerate(cands2)])
            bi = max(range(len(res2)), key=lambda i: res2[i][0])
            if res2[bi][0] > x0 + 1:
                best_bt = cands2[bi][0]
                print(f'  trim{trim} cracked: x{round(res2[bi][0])}', flush=True)
                break
            else:
                print(f'  trim{trim} best x{round(res2[bi][0])}', flush=True)
        if best_bt:
            save(best_bt)
        else:
            print(f'iter{it}: backtrack exhausted at x{round(x0)} — stalling', flush=True)
            break
print('auto-thread done', flush=True)
