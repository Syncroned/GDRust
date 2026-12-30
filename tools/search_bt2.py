#!/usr/bin/env python3
"""Backtracking greedy input-chain search. When the scan finds no improving
candidate, pops the last press, forbids that (depth, tick) pair, and rescans.
Explores alternative timings systematically instead of dying at local optima.
Usage: search_bt2.py <level.gmd> <out.json> [maxticks]
"""
import json, subprocess, sys, os

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LEVEL = sys.argv[1]
OUT = sys.argv[2]
MAXTICKS = int(sys.argv[3]) if len(sys.argv) > 3 else 16000

def run(presses):
    arg = ','.join('%d:%d' % p for p in presses)
    subprocess.run(['cargo', 'run', '-q', '-p', 'gdrt', '--release', '--', 'simulate',
                    LEVEL, '--ticks', str(MAXTICKS), '--presses', arg,
                    '--trace', '/tmp/trace_bt_' + os.path.basename(OUT) + '.json'],
                   cwd=REPO, capture_output=True)
    try:
        data = json.load(open('/tmp/trace_bt_' + os.path.basename(OUT) + '.json'))
        samples = data['samples'] if isinstance(data, dict) and 'samples' in data else data
        return samples[-1]['x'], samples[-1]['tick']
    except Exception:
        return 0.0, 0

def main():
    chain = []
    forbidden = {}
    if len(sys.argv) > 4:
        seed = json.load(open(sys.argv[4]))
        for p in seed.get('presses', []):
            t, d = str(p).split(':') if ':' in str(p) else (str(p), '60')
            chain.append((int(t), int(d)))
    cur_x, cur_tick = run(chain)
    print('start: x %.0f tick %d' % (cur_x, cur_tick), flush=True)
    steps = 0
    best_ever = cur_x
    while steps < 400:
        steps += 1
        depth = len(chain)
        fb = forbidden.setdefault(depth, set())
        best = None
        for dt in range(8, 90, 3):
            cand_t = cur_tick - dt
            if cand_t <= 0:
                continue
            if any(abs(cand_t - t) < 6 for t, _ in chain):
                continue
            for dur in (40, 90, 180, 360):
                if (cand_t, dur) in fb:
                    continue
                x, tick = run(chain + [(cand_t, dur)])
                if best is None or x > best[0]:
                    best = (x, tick, cand_t, dur)
        if best is not None and best[0] > cur_x + 0.5:
            chain.append((best[2], best[3]))
            cur_x, cur_tick = best[0], best[1]
            if cur_x > best_ever:
                best_ever = cur_x
                print('step %d: +(%d,%d) -> x %.0f tick %d [%d presses]' % (steps, best[2], best[3], cur_x, cur_tick, len(chain)), flush=True)
                json.dump({'presses': ['%d:%d' % p for p in chain]}, open(OUT, 'w'))
            continue
        if not chain:
            print('EXHAUSTED at x %.0f — no chain progress possible' % cur_x, flush=True)
            break
        last = chain.pop()
        forbidden.setdefault(len(chain), set()).add(last)
        cur_x, cur_tick = run(chain)
        print('step %d: BACKTRACK pop %s -> x %.0f (depth %d)' % (steps, last, cur_x, len(chain)), flush=True)
    json.dump({'presses': ['%d:%d' % p for p in chain]}, open(OUT, 'w'))
    print('final x %.0f best %.0f presses %d' % (cur_x, best_ever, len(chain)), flush=True)

main()
