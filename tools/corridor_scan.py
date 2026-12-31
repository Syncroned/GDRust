"""Generic hold-grid corridor scanner: greedily extends a chain through corridor valleys."""
import json, subprocess, sys, os
import concurrent.futures

LEVEL = sys.argv[1]
CHAINFILE = sys.argv[2]

def canon(chain):
    events = []
    for p in chain:
        t, d = p.split(':')
        events.append((int(t), int(d)))
    events.sort()
    out = []
    for t, d in events:
        end = t + d
        if out and t <= out[-1][1]:
            out[-1] = (out[-1][0], max(out[-1][1], end))
        else:
            out.append((t, end))
    return [f'{t}:{e - t}' for t, e in out]

def run_batch(jobs):
    lines = []
    for chain in jobs:
        lines.append(f'42000\t{",".join(chain)}')
    bf = f'/tmp/cs_batch_{os.getpid()}.txt'
    open(bf, 'w').write('\n'.join(lines) + '\n')
    r = subprocess.run(['./target/release/gdrt', 'simulate-batch', LEVEL, '--batch-file', bf],
                       capture_output=True, text=True)
    out = []
    for line in r.stdout.strip().split('\n'):
        try:
            d = json.loads(line)
            f = d.get('final', {}); out.append((f.get('x', 0.0), f.get('tick', 0)))
        except Exception:
            out.append((0.0, 0))
    return out

def scan(chain, lo, hi, step=3, durs=(10, 18, 30, 50, 90), workers=8):
    jobs = []
    meta = []
    for t in range(lo, hi, step):
        for d in durs:
            jobs.append(canon(chain + [f'{t}:{d}']))
            meta.append((t, d))
    out = []
    B = 64
    with concurrent.futures.ProcessPoolExecutor(workers) as ex:
        chunks = [jobs[i:i+B] for i in range(0, len(jobs), B)]
        for chunk_out in ex.map(run_batch, chunks):
            out.extend(chunk_out)
    res = sorted(zip(out, meta), key=lambda z: (-z[0][0], -z[0][1]))
    return res

if __name__ == '__main__':
    chain = canon(json.load(open(CHAINFILE))['presses'])
    base = run_batch([chain])[0]
    print('base x', round(base[0], 1), 'tick', base[1])
    lo, hi = int(sys.argv[3]), int(sys.argv[4])
    step = int(sys.argv[5]) if len(sys.argv) > 5 else 3
    res = scan(chain, lo, hi, step)
    for (x, dt), (t2, d) in res[:15]:
        print(f'{t2}:{d} -> x{x:.0f} t{dt}')
