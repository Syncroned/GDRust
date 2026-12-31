"""Beam search over the x20987 wall. Starts from the validated 54-press chain
(prefix presses up to tick 15957 included), explores press candidates in a
window, keeps the N best trajectories by progress x, expands iteratively."""
import json, subprocess, sys, os

CHAIN = json.load(open('/home/ubuntu/repos/gd-runtime/tools/sm_chain_full.json'))['presses']
BASE = ','.join(CHAIN)
SIM = './target/release/gdrt'
LEVEL = 'fixtures/official/stereo-madness.gmd'

def run(presses, ticks=40000):
    p = subprocess.run([SIM, 'simulate', LEVEL, '--ticks', str(ticks), '--presses', presses,
                        '--trace', '/tmp/bm.json'], capture_output=True, cwd='/home/ubuntu/repos/gd-runtime')
    try:
        s = json.load(open('/tmp/bm.json'))
        s = s['samples'] if isinstance(s, dict) and 'samples' in s else s
        return s[-1]['tick'], s[-1]['x'], s[-1]['y'], s[-1].get('dead')
    except Exception:
        return 0, 0.0, 0.0, True

BEAM = 6
# candidates: list of (presses_suffix, x, tick)
frontier = [(BASE, 20987.0, 16166)]
seen_best = 20987.0
# press window: ticks from last ground contact region through the fall
for round_no in range(12):
    cands = []
    base_tick = 16060 + round_no * 0  # window fixed around corridor
    for suffix, bx, bt in frontier:
        for t in range(16060, 16160, 5):
            for dur in (20, 40, 80):
                combo = suffix + f',{t}:{dur}'
                tick, x, y, dead = run(combo)
                if tick >= 16166 and x > seen_best - 80:
                    cands.append((x, tick, combo, dead))
    if not cands:
        print(f'round {round_no}: no candidates'); break
    cands.sort(reverse=True)
    best = cands[0]
    print(f'round {round_no}: best x{best[0]:.0f} t{best[1]} dead={best[3]}')
    if best[1] > 16500 or best[0] > 21100:
        print('CLEARED WALL:', best[2][-120:])
        json.dump({'presses': best[2].split(',')}, open('/tmp/beam_out.json','w'))
        break
    # dedupe frontier by combo, keep BEAM
    frontier = []
    for x, tick, combo, dead in cands:
        if len(frontier) >= BEAM: break
        frontier.append((combo, x, tick))
    seen_best = max(seen_best, best[0])
