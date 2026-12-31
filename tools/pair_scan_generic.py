"""Generic pair-scan: two-press combos in a window before the wall. Usage: LEVEL CHAINFILE LO HI"""
import json, subprocess, sys
import concurrent.futures

LEVEL, CHAINFILE = sys.argv[1], sys.argv[2]
LO, HI = int(sys.argv[3]), int(sys.argv[4])
chain = json.load(open(CHAINFILE))['presses']

def canon(chain):
    events = []
    for p in chain:
        t, d = p.split(':'); events.append((int(t), int(d)))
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
    lines = [f'42000\t{",".join(c)}' for c in jobs]
    bf = f'/tmp/ps_batch_{__import__("os").getpid()}.txt'
    open(bf, 'w').write('\n'.join(lines) + '\n')
    r = subprocess.run(['./target/release/gdrt', 'simulate-batch', LEVEL, '--batch-file', bf], capture_output=True, text=True)
    out = []
    for line in r.stdout.strip().split('\n'):
        try:
            d = json.loads(line); f = d.get('final', {})
            out.append((f.get('x', 0.0), f.get('tick', 0)))
        except Exception:
            out.append((0.0, 0))
    return out

def chunk(args):
    jobs, meta = args
    res = run_batch(jobs)
    return list(zip(meta, res))

cands = []; meta = []
for t1 in range(LO, HI, 15):
    for d1 in (6, 15, 30):
        for off in (25, 50, 90, 140):
            t2 = t1 + off
            if t2 >= HI + 60: continue
            for d2 in (6, 15, 30):
                c = canon(chain + [f'{t1}:{d1}', f'{t2}:{d2}'])
                cands.append(c); meta.append((t1, d1, t2, d2))
print('scanning', len(cands), 'pairs', flush=True)
base = run_batch([canon(chain)])[0]
print('base', base, flush=True)
BATCH = 256
chunks = [(cands[i:i+BATCH], meta[i:i+BATCH]) for i in range(0, len(cands), BATCH)]
results = []
with concurrent.futures.ProcessPoolExecutor(8) as ex:
    for r in ex.map(chunk, chunks):
        results.extend(r)
results.sort(key=lambda z: -z[1][0])
for m, r in results[:12]:
    print(m, '->', r, flush=True)
