"""Random corridor fuzzer: brute-force flip sequences through a death window.
Usage: LEVEL CHAINFILE WINDOW_START WINDOW_END TICKS_BUDGET [REMOVE_RANGE]
Randomly mutates input in the window: deletes existing presses in window, adds
random rhythmic/varied flip sequences. Batch sims truncated at window end for speed."""
import json, subprocess, sys, random, os
import concurrent.futures

LEVEL, CHAINFILE = sys.argv[1], sys.argv[2]
WS, WE = int(sys.argv[3]), int(sys.argv[4])
BUDGET = int(sys.argv[5]) if len(sys.argv) > 5 else WE + 800
chain = json.load(open(CHAINFILE))['presses']
rng = random.Random(os.getpid())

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

def variant(rng):
    # remove presses that start inside the window, then inject a random pattern
    kept = [p for p in chain if not (WS - 600 <= int(p.split(':')[0]) <= WE + 50)]
    # pattern: random taps at random spacing, sometimes clustered
    n = rng.randrange(2, 9)
    style = rng.random()
    taps = []
    if style < 0.4:
        # rhythmic: fixed spacing, random start
        sp = rng.choice((12, 15, 18, 22, 26, 30, 36, 45))
        start = rng.randrange(WS, WS + 60)
        t = start
        while t < WE + 100 and len(taps) < 12:
            taps.append(f'{t}:{rng.choice((4,6,8))}')
            t += sp + rng.choice((0, 0, 0, 2, -2, 5))
    elif style < 0.7:
        # clustered bursts
        for _ in range(n):
            base = rng.randrange(WS, WE)
            for k in range(rng.randrange(1, 4)):
                taps.append(f'{base + k * rng.choice((10,15,20,25))}:{rng.choice((4,6,8))}')
    else:
        # pure random scatter
        for _ in range(n):
            taps.append(f'{rng.randrange(WS, WE)}:{rng.choice((4,6,8,15,30))}')
    return canon(kept + taps)

def run_batch(jobs):
    lines = [f'{BUDGET}\t{",".join(c)}' for c in jobs]
    bf = f'/tmp/fuzz_batch_{os.getpid()}.txt'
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

def work(n):
    rr = random.Random(os.getpid() + n)
    jobs, meta = [], []
    for _ in range(n):
        c = variant(rr)
        jobs.append(c); meta.append(c)
    res = run_batch(jobs)
    return list(zip(meta, res))

base = run_batch([canon(chain)])[0]
print('base', base, flush=True)
best = (0.0, 0)
bestchain = None
ROUNDS = 2000
BATCHN = 24
with concurrent.futures.ProcessPoolExecutor(8) as ex:
    for roundi in range(ROUNDS):
        results = list(ex.map(work, [BATCHN] * 8))
        for batch in results:
            for c, r in batch:
                if r[0] > best[0] or (r[0] == best[0] and r[1] > best[1]):
                    best = r; bestchain = c
                    print(f'improved x{r[0]:.1f} t{r[1]} round{roundi}', flush=True)
        if roundi % 20 == 0:
            print(f'round {roundi} best x{best[0]:.1f}', flush=True)
        if bestchain and best[0] > base[0] + 3000:
            break
if bestchain:
    json.dump(bestchain, open(CHAINFILE + '.fuzzbest', 'w'))
    print('best chain saved', best, flush=True)
