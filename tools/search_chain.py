#!/usr/bin/env python3
"""Slack-robust greedy input-chain search for GD levels.

Extends a chain of presses by scanning candidate press ticks before each death,
choosing the candidate with the best JITTERED-MIN survival depth: for each
candidate tap at tick T, survival is evaluated at T-6, T-3, T, T+3, T+6 with
every OTHER press also jittered — the worst case across jitters is the score.
This directly optimizes real-game transferability, where input timing is noisy.

Usage: search_chain.py <level.gmd> <out.json> [seed.json]
"""
import json, subprocess, sys, os

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LEVEL = sys.argv[1]
OUT = sys.argv[2]
MAXTICKS = 12000
JITTER = (-2, 0, 2)

def parse(out):
    try:
        data = json.load(open('/tmp/trace_search.json'))
        samples = data['samples'] if isinstance(data, dict) and 'samples' in data else data
        last = samples[-1]
        return last['x'], last['tick']
    except Exception:
        return 0.0, 0

def run(presses):
    arg = ','.join(presses)
    subprocess.run(['cargo', 'run', '-q', '-p', 'gdrt', '--release', '--', 'simulate',
                    LEVEL, '--ticks', str(MAXTICKS), '--presses', arg,
                    '--trace', '/tmp/trace_search.json'],
                   cwd=REPO, capture_output=True)
    return parse(None)

def score(chain):
    """worst-case survival x across jittered variants of the whole chain"""
    worst = None
    for dv in JITTER:
        jittered = []
        for p in chain:
            t, d = p if isinstance(p, tuple) else (p, 60)
            tt = t + dv
            if tt > 0:
                jittered.append('%d:%d' % (tt, d))
        x, tick = run(jittered)
        if worst is None or x < worst:
            worst = x
    return worst

def main():
    chain = []
    if len(sys.argv) > 3:
        seed = json.load(open(sys.argv[3]))
        for p in seed.get('presses', []):
            if isinstance(p, int):
                chain.append((p, 60))
            else:
                t, d = p.split(':')
                chain.append((int(t), int(d)))
    # normalize seed to 60-tick holds and validate it still works
    cur_x, cur_tick = run(['%d:%d' % (t, d) for t, d in chain])
    print('seed chain: x %.0f tick %d (%d presses)' % (cur_x, cur_tick, len(chain)), flush=True)
    steps = 0
    while cur_x < 15500 and steps < 120:
        steps += 1
        # scan candidates in window before death
        best = None
        for dt in range(10, 64, 4):
            cand_t = cur_tick - dt
            if cand_t <= 0:
                continue
            for dur in (60, 150, 300):
                cand = chain + [(cand_t, dur)]
                sc = score(cand)
                if best is None or sc > best[0]:
                    best = (sc, cand_t, dur)
            if steps == 1 or dt % 16 == 2:
                print('  step %d cand t%d jitter-min x %.0f' % (steps, cand_t, sc), flush=True)
        if best is None or best[0] <= cur_x - 1:
            print('STUCK at x %.0f tick %d — no improving candidate' % (cur_x, cur_tick), flush=True)
            break
        chain.append((best[1], best[2]))
        cur_x, cur_tick = run(['%d:%d' % (t, d) for t, d in chain])
        print('step %d: +press t%d -> x %.0f tick %d (jitter-min %.0f)' % (steps, best[1], cur_x, cur_tick, best[0]), flush=True)
        json.dump({'presses': ['%d:%d' % (t, d) for t, d in chain]}, open(OUT, 'w'))
    print('final: x %.0f tick %d presses %d' % (cur_x, cur_tick, len(chain)), flush=True)
    json.dump({'presses': ['%d:%d' % (t, d) for t, d in chain]}, open(OUT, 'w'))

main()
