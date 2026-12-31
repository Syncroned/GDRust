#!/usr/bin/env python3
"""Ball-section evolutionary planner: evolves flip sequences evaluated at surface-contact
ticks. Fitness = survival x. Usage: ball_ga.py LEVEL CHAINFILE PORTAL_TICK [generations]"""
import json, subprocess, sys, random, os
import concurrent.futures
os.chdir('/home/ubuntu/repos/gd-runtime')

LEVEL, CHAINFILE = sys.argv[1], sys.argv[2]
GENS = int(sys.argv[3]) if len(sys.argv) > 3 else 400
random.seed()

def sim(presses):
    last = max((int(p.split(':')[0]) for p in presses), default=0)
    r = subprocess.run(['/home/ubuntu/repos/gd-runtime/target/release/gdrt','simulate',LEVEL,
                        '--ticks',str(min(42000,last+2600)),'--presses',','.join(presses)], capture_output=True)
    try:
        out = json.loads(r.stdout)
        x = out['final']['x']
        if out.get('max_abs_y', 0) > 1500: x = min(x, 1.0)
        return x, out['final']['tick']
    except Exception:
        return 0.0, 0

def sim_batch(args):
    return sim(args[0]), args[1]

base = json.load(open(CHAINFILE))['presses']
# seed: current chain + random flip perturbations in the ball region
def rnd_chain(rng):
    c = list(base)
    # add a random rhythm of taps in the last 2000-tick window
    tmax = max((int(p.split(':')[0]) for p in c), default=6000)
    t = rng.randint(6900, 7100)
    while t < tmax + 1200:
        c.append(f'{t}:5')
        t += rng.randint(28, 130)
    return sorted(c, key=lambda p: int(p.split(':')[0]))

POP = 24
pop = [list(base)] + [rnd_chain(random) for _ in range(POP - 1)]
for gen in range(1, GENS + 1):
    with concurrent.futures.ProcessPoolExecutor(8) as ex:
        results = list(ex.map(sim_batch, [(c, i) for i, c in enumerate(pop)], chunksize=3))
    scored = sorted([(r[0][0], r[0][1], pop[r[1]]) for r in results], key=lambda z: (-z[0], -z[1]))
    best = scored[0]
    print(f'gen{gen}: best x{best[0]:.0f} t{best[1]}', flush=True)
    if gen % 10 == 0:
        json.dump({'presses': best[2]}, open(CHAINFILE + '.ga', 'w'))
    # selection: top 6 survive, rest mutated offspring
    survivors = [list(c) for _,_,c in scored[:6]]
    pop = [list(c) for c in survivors]
    while len(pop) < POP:
        parent = list(random.choice(survivors))
        rng = random
        op = rng.random()
        ball_presses = [p for p in parent if int(p.split(':')[0]) > 6800]
        if op < 0.4 and ball_presses:
            # mutate: shift a random ball press
            victim = rng.choice(ball_presses)
            t, d = victim.split(':')
            nt = max(2, int(t) + rng.randint(-30, 30))
            parent[parent.index(victim)] = f'{nt}:{d}'
        elif op < 0.7:
            # add a tap at random time in ball window
            t = rng.randint(6900, max(7100, max(int(p.split(':')[0]) for p in parent) + 200))
            parent.append(f'{t}:5')
        elif ball_presses:
            # drop a press
            victim = rng.choice(ball_presses)
            parent.remove(victim)
        pop.append(sorted(parent, key=lambda p: int(p.split(':')[0])))
print('ga done', flush=True)
