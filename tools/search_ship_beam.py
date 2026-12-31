"""Beam search over ship-section input sequences.
State = chain prefix. Candidates = single press (start tick, duration) appended.
Score = sim survival x at fixed tick horizon. Keeps top-N beams by x."""
import json, subprocess, sys

LEVEL = 'fixtures/official/stereo-madness.gmd'
CHAINFILE = 'tools/sm_chain_full.json'
OUT = 'tools/sm_chain_full.json'
MAXTICKS = 40000
BEAM = 6

import concurrent.futures, tempfile, os
def run_one(args):
    presses, tag = args
    tf = f'/tmp/bs_{tag}.json'
    subprocess.run(['./target/release/gdrt','simulate',LEVEL,'--ticks',str(MAXTICKS),
                    '--presses',','.join(presses),'--trace',tf], capture_output=True)
    try:
        s = json.load(open(tf))
        s = s['samples'] if isinstance(s,dict) and 'samples' in s else s
        return s[-1]['x'], s[-1]['tick']
    except Exception:
        return 0.0, 0

_pool = concurrent.futures.ProcessPoolExecutor(8)
_counter = [0]
def run_many(list_of_presses):
    out = list(_pool.map(run_one, [(p, i % 64) for i, p in enumerate(list_of_presses)]))
    return out
def run(presses):
    return run_one((presses, 99))

chain = json.load(open(CHAINFILE))['presses']
base = sorted(chain, key=lambda p: int(p.split(':')[0]))
x0, t0 = run(base)
print('start x', round(x0), 'tick', t0, flush=True)

beams = [(x0, list(base))]
curx = x0
for step in range(30):
    frontier = []
    dead_tick = t0 if step == 0 else None
    for bx, bc in beams:
        if bx > curx + 200:
            frontier.append((bx, bc)); continue
        # candidate presses around the death window
        # find death tick of this beam
        x, dt = run(bc)
        lo = dt - 260
        cands = []
        for start in range(max(lo, dt-400), dt+10, 8):
            for dur in (20, 40, 70, 110):
                cands.append(sorted(bc + [f'{start}:{dur}'], key=lambda p: int(p.split(':')[0])))
        for (cx, ct), cand in zip(run_many(cands), cands):
            frontier.append((cx, cand))
    # dedupe by chain content, keep best
    seen = {}
    for cx, cand in frontier:
        key = ','.join(cand)
        if key not in seen or cx > seen[key][0]:
            seen[key] = (cx, cand)
    ranked = sorted(seen.values(), key=lambda z: -z[0])[:BEAM]
    best = ranked[0]
    print('step', step, 'best x', round(best[0]), 'beam xs', [round(z[0]) for z in ranked], flush=True)
    if best[0] > curx:
        curx = best[0]
        json.dump({'presses': best[1]}, open(OUT,'w'))
        print('  PROGRESS saved, presses:', len(best[1]), flush=True)
        beams = ranked
        if curx > 26380:
            print('LEVEL COMPLETE'); break
    else:
        # no progress: widen beam mutations — trim last presses of best beams
        print('  no progress — trying trims', flush=True)
        for bx, bc in list(ranked):
            for trim in (1,2):
                if len(bc) > trim:
                    tc = bc[:-trim]
                    cx, ct = run(tc)
                    seen[','.join(tc)] = (cx, tc)
        ranked = sorted(seen.values(), key=lambda z: -z[0])[:BEAM]
        beams = ranked
        print('  after trims best x', round(ranked[0][0]), flush=True)
        if round(ranked[0][0]) <= round(curx) and step > 2:
            pass
print('final x', round(curx), flush=True)
