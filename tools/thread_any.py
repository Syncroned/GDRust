"""Generic press-grid scanner: thread_any.py LEVEL CHAINFILE lo hi [step]"""
import json, subprocess, sys, os
import concurrent.futures

LEVEL = sys.argv[1] if len(sys.argv) > 1 else 'fixtures/official/stereo-madness.gmd'
CHAINF = sys.argv[2] if len(sys.argv) > 2 else 'tools/sm_chain_full.json'

def run(args):
    presses, tag = args
    tf = f'/tmp/thx_{tag}.json'
    subprocess.run(['./target/release/gdrt','simulate',LEVEL,
                    '--ticks','40000','--presses',','.join(presses),'--trace',tf], capture_output=True)
    try:
        s = json.load(open(tf))
        s = s['samples'] if isinstance(s,dict) and 'samples' in s else s
        return s[-1]['x'], s[-1]['tick']
    except Exception:
        return 0.0, 0

if __name__ == '__main__':
    chain = json.load(open(CHAINF))['presses']
    x, t = run((chain, 63))
    print('base x', round(x,1), 'tick', t)
    lo, hi = int(sys.argv[3]), int(sys.argv[4])
    step = int(sys.argv[5]) if len(sys.argv) > 5 else 3
    cands = []
    meta = []
    for tt in range(lo, hi, step):
        for d in (15,25,40,70):
            c = sorted(chain + [f'{tt}:{d}'], key=lambda p: int(p.split(':')[0]))
            cands.append((c, len(meta) % 64)); meta.append((tt, d))
    with concurrent.futures.ProcessPoolExecutor(8) as ex:
        out = list(ex.map(run, cands))
    res = sorted(zip(out, meta), key=lambda z: -z[0][0])
    for (x2, dt), (t2, d) in res[:10]:
        print(f'{t2}:{d} -> x{x2:.0f} t{dt}')
