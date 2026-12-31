"""Interactive ship threading: scans a press grid, reports best extensions."""
import json, subprocess, sys
import concurrent.futures

def run(args):
    presses, tag = args
    tf = f'/tmp/th_{tag}.json'
    subprocess.run(['./target/release/gdrt','simulate','fixtures/official/stereo-madness.gmd',
                    '--ticks','40000','--presses',','.join(presses),'--trace',tf], capture_output=True)
    try:
        s = json.load(open(tf))
        s = s['samples'] if isinstance(s,dict) and 'samples' in s else s
        return s[-1]['x'], s[-1]['tick']
    except Exception:
        return 0.0, 0

def scan(chain, lo, hi, step=3, durs=(15,25,40,70), tag0=0):
    cands = []
    meta = []
    for t in range(lo, hi, step):
        for d in durs:
            c = sorted(chain + [f'{t}:{d}'], key=lambda p: int(p.split(':')[0]))
            cands.append((c, (tag0 + len(meta)) % 64)); meta.append((t, d))
    with concurrent.futures.ProcessPoolExecutor(8) as ex:
        out = list(ex.map(run, cands))
    res = sorted(zip(out, meta), key=lambda z: -z[0][0])
    return res

if __name__ == '__main__':
    chain = json.load(open('tools/sm_chain_full.json'))['presses']
    x, t = run((chain, 63))
    print('base x', round(x,1), 'tick', t)
    lo, hi = int(sys.argv[1]), int(sys.argv[2])
    step = int(sys.argv[3]) if len(sys.argv) > 3 else 3
    res = scan(chain, lo, hi, step)
    for (x, dt), (t2, d) in res[:12]:
        print(f'{t2}:{d} -> x{x:.0f} t{dt}')
