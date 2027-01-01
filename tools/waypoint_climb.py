"""Waypoint-targeted hill climber: mutate a chain to maximize close approach to a
waypoint state (wx, wy internal), instead of max-x. Attacks route-trap walls where
max-x fitness resists the correct route. Usage:
  python3 waypoint_climb.py LEVEL CHAINFILE WX WY [TLO THI]
"""
import json, subprocess, sys, os, random
import concurrent.futures

LEVEL, CHAINFILE = sys.argv[1], sys.argv[2]
WX, WY = float(sys.argv[3]), float(sys.argv[4])
TLO, THI = int(sys.argv[5]) if len(sys.argv) > 5 else 0, int(sys.argv[6]) if len(sys.argv) > 6 else 10**9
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

def run_batch(jobs):
    lines = [f'{ticks}\t{",".join(c)}\t4' for ticks, c in jobs]
    bf = f'/tmp/wp_batch_{os.getpid()}.txt'
    open(bf, 'w').write('\n'.join(lines) + '\n')
    r = subprocess.run(['./target/release/gdrt', 'simulate-batch', LEVEL, '--batch-file', bf],
                       capture_output=True, text=True)
    out = []
    for line in r.stdout.strip().split('\n'):
        try:
            d = json.loads(line)
            # closest approach to waypoint across trace
            best = 1e9; bx = 0.0
            for t, x, y in d.get('trace', []):
                if x < WX - 200:
                    continue
                dist = abs(x - WX) + abs(y - WY)
                if dist < best:
                    best = dist; bx = x
            fx = d['final']['x']
            # candidates that cross past the waypoint score by progress instead
            crossed = fx > WX + 30 and not d['dead']
            out.append((best, bx, fx, crossed, d['final']['tick'], d['dead']))
        except Exception:
            out.append((1e9, 0.0, 0.0, False, 0, True))
    return out

def batch_results(jobs):
    chunksize = 24
    chunks = [jobs[i:i + chunksize] for i in range(0, len(jobs), chunksize)]
    results = []
    with concurrent.futures.ProcessPoolExecutor(8) as ex:
        for res in ex.map(run_batch, chunks):
            results.extend(res)
    return results

def variants(chain):
    """generate mutations: insert/delete/retime presses in the approach window"""
    out = []
    events = sorted((int(p.split(':')[0]), int(p.split(':')[1])) for p in chain)
    # insert taps/holds across the window
    for t in range(TLO, THI, 6):
        for dur in (6, 12, 25):
            out.append(canon(chain + [f'{t}:{dur}']))
    # delete each press in window
    for i, (t, d) in enumerate(events):
        if TLO - 200 <= t <= THI + 200:
            v = [p for j, p in enumerate(chain) if j != i]
            out.append(canon(v))
    # retime presses +- few ticks
    for i, (t, d) in enumerate(events):
        if TLO - 200 <= t <= THI + 200:
            for dt in (-8, -4, 4, 8):
                v = list(chain)
                v[i] = f'{t + dt}:{d}'
                out.append(canon(v))
    return out

chain = json.load(open(CHAINFILE))['presses']
budget = THI + 800
best_chain = chain
best_score = None
for it in range(1, 200):
    vs = variants(best_chain)
    jobs = [(budget, v) for v in vs]
    results = batch_results(jobs)
    scored = []
    for v, (dist, bx, fx, crossed, dt, dead) in zip(vs, results):
        # fitness: crossed dominates; else minimize distance, tiebreak by further x
        score = (1 if crossed else 0, -dist, fx)
        scored.append((score, v, dist, fx, dead))
    scored.sort(key=lambda z: (-z[0][0], z[0][1], -z[0][2]))
    top = scored[0]
    cur = batch_results([(budget, best_chain)])[0]
    cur_score = (1 if cur[3] else 0, -cur[0], cur[2])
    if top[0] > cur_score:
        best_chain = top[1]
        best_score = top[0]
        json.dump({'presses': best_chain}, open(CHAINFILE + '.wp', 'w'))
        print(f'iter{it}: improved dist{-top[0][1]:.1f} x{top[3]:.0f} crossed={top[0][0]}', flush=True)
        if top[0][0] == 1:
            print(f'CROSSED waypoint region: x{top[3]:.0f}', flush=True)
            break
    else:
        print(f'iter{it}: no improvement (best dist{-cur_score[1]:.1f} x{cur[2]:.0f})', flush=True)
        if it > 12:
            print('hillclimb stalled', flush=True)
            break
print('climb done', flush=True)
