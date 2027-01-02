#!/usr/bin/env python3
"""Beam-search level completion threader.
Expands candidate chains (add one press / trim tail presses) in parallel,
keeps top-K by (survival x, death tick). Handles all modes via duration mix."""
import json, subprocess, sys, os
import concurrent.futures

LEVEL, CHAINFILE = sys.argv[1], sys.argv[2]
MAXITER = int(sys.argv[3]) if len(sys.argv) > 3 else 300
BEAM = 8
import os as _os
WPS = []
for pair in _os.environ.get('WP_X', '').split(';'):
    if not pair:
        continue
    px, py = pair.split(',')
    WPS.append((float(px), float(py)))
if not WPS and _os.environ.get('WP_Y'):
    WPS = [(float(_os.environ.get('WP_X', '0')), float(_os.environ.get('WP_Y', '0')))]
WPX = WPS[0][0] if WPS else 0
WPY = WPS[0][1] if WPS else 0
WP_ON = len(WPS) > 0 and WPX > 0
EXTEND_TOP = 2
ENDX = {'stereo-madness': 26384, 'back-on-track': 25005, 'polargeist': 27645,
        'dry-out': 24907, 'base-after-base': 25665, 'time-machine': 29475, 'cycles': 24225,
        'jumper': 26527, 'cant-let-go': 24707, 'blast-processing': 30645, 'xstep': 24973,
        'clutterfunk': 29463, 'theory-of-everything': 25515, 'electroman': 26025,
        'electrodynamix': 32715, 'hexagon-force': 30975, 'clubstep': 26623,
        'geometrical-dominator': 32075, 'deadlocked': 35295, 'fingerdash': 27105,
        'dash': 23745, 'theory-of-everything-2': 28751}
lvl_name = os.path.basename(LEVEL).replace('.gmd','')
endx = ENDX.get(lvl_name, 25000)

# orb-aware injection: decode level, collect jump-ring positions (yellow 36,
# blue 84, pink 141). Orb-chain walls need precise activation timing that
# random mutations almost never hit — target them directly.
def decode_orbs(path):
    import re, base64, gzip
    try:
        x = open(path, encoding='utf8', errors='replace').read()
        m = re.search(r'<k>k4</k><s>([^<]+)</s>', x)
        raw = base64.urlsafe_b64decode(m.group(1) + '==')
        try: s = gzip.decompress(raw).decode('utf8', errors='replace')
        except Exception: s = raw.decode('utf8', errors='replace')
        out = []
        for o in s.split(';')[1:]:
            p = o.split(',')
            if len(p) < 6: continue
            try: oid, ox, oy = int(p[1]), float(p[3]), float(p[5])
            except Exception: continue
            if oid in (36, 84, 141):
                out.append((ox, oy))
        return out
    except Exception:
        return []
ORBS = decode_orbs(LEVEL)

def canon(chain):
    # merge overlapping/touching hold windows into single continuous holds —
    # jump input is a binary held/not-held stream, so overlapping presses are
    # input-equivalent to one continuous hold. This is the true canonical form:
    # without it the beam fills with junk near-duplicates and diversity collapses.
    def key(p): return int(p.split(':')[0])
    iv = sorted((int(p.split(':')[0]), int(p.split(':')[0]) + int(p.split(':')[1])) for p in chain)
    merged = []
    for s, e in iv:
        if merged and s <= merged[-1][1]:
            merged[-1] = (merged[-1][0], max(merged[-1][1], e))
        else:
            merged.append((s, e))
    return [f'{s}:{e - s}' for s, e in merged]

def load():
    ps = canon(json.load(open(CHAINFILE))['presses'])
    seen = set(); out = []
    for p in ps:
        if p not in seen:
            seen.add(p); out.append(p)
    return out
def save(chain):
    json.dump({'presses': chain}, open(CHAINFILE, 'w'))

def run(args):
    presses, tag = args
    tf = f'/tmp/beam_{tag}.json'
    try: os.remove(tf)
    except OSError: pass
    last = max((int(p.split(':')[0]) for p in presses), default=0)
    ticks = str(min(42000, last + 2600))
    r = subprocess.run(['/home/ubuntu/repos/gd-runtime/target/release/gdrt','simulate',LEVEL,
                    '--ticks',ticks,'--presses',','.join(presses)], capture_output=True,
                   cwd='/home/ubuntu/repos/gd-runtime')
    try:
        out = json.loads(r.stdout)
        f = out['final']
        x = f['x']
        if out.get('max_abs_y', 0.0) > 1500.0:
            x = min(x, 1.0)  # cheese guard: out-of-level flight invalidates the run
        return x, f['tick'], out['dead'], f.get('mode','Cube')
    except Exception:
        return 0.0, 0, True, 'Cube'

def batch_chunk(args):
    chunk, tag = args
    bf = f'/tmp/batch_{tag}.txt'
    with open(bf, 'w') as f:
        for presses, _ in chunk:
            last = max((int(p.split(':')[0]) for p in presses), default=0)
            ticks = min(42000, last + 2600)
            stride = 4 if WP_ON else 0
            f.write(f"{ticks}\t{','.join(presses)}\t{stride}\n")
    r = subprocess.run(['/home/ubuntu/repos/gd-runtime/target/release/gdrt','simulate-batch',LEVEL,
                        '--batch-file',bf], capture_output=True, cwd='/home/ubuntu/repos/gd-runtime')
    out = []
    lines = r.stdout.decode().splitlines()
    for i in range(len(chunk)):
        try:
            o = json.loads(lines[i])
            f_ = o['final']; x = f_['x']
            if o.get('max_abs_y', 0.0) > 1500.0:
                x = min(x, 1.0)
            if WP_ON:
                widx = 0
                dist = 1e9
                for tr in o.get('trace', []):
                    _tt, tx, ty = tr
                    if widx >= len(WPS):
                        break
                    wx, wy = WPS[widx]
                    if tx < wx - 250:
                        continue
                    dd = abs(tx - wx) + abs(ty - wy)
                    if dd < dist:
                        dist = dd
                    if dd < 45:
                        widx += 1
                        dist = 1e9 if widx < len(WPS) else 0.0
                if widx < len(WPS) and dist == 1e9:
                    # never entered window of current waypoint: score by remaining
                    # horizontal gap so the beam gets a continuous approach gradient
                    # even before the window (flat 200 gave no signal and stalled).
                    dist = 45.0 + max(0.0, WPS[widx][0] - x) / 10.0
                crossed = widx
                out.append((x, f_['tick'], o['dead'], f_.get('mode','Cube'), dist, crossed))
            else:
                out.append((x, f_['tick'], o['dead'], f_.get('mode','Cube'), 0.0, 0))
        except Exception:
            out.append((0.0, 0, True, 'Cube', 1e9, 0))
    return out

def batch_results(jobs):
    # split jobs into 10 chunks; each chunk runs in ONE sim process (level parsed once per chunk)
    nch = 2
    chunks = [jobs[i::nch] for i in range(nch)]
    chunks = [c for c in chunks if c]
    order = []
    with concurrent.futures.ProcessPoolExecutor(len(chunks)) as ex:
        parts = list(ex.map(batch_chunk, [(c, f'{os.getpid()}_{ci}') for ci, c in enumerate(chunks)]))
    res = {}
    for chunk, part in zip(chunks, parts):
        for job, r in zip(chunk, part):
            res[id(job)] = r
    return [res[id(j)] for j in jobs]

def variants(chain, t0, mode, x0=0.0):
    """candidate expansions of chain around death tick t0"""
    out = []
    def key(p): return int(p.split(':')[0])
    # add-press candidates — duration mix depends on mode
    if mode == 'Ball':
        durs = (5, 7)
        step = 2
    elif mode in ('Ship', 'Wave', 'Swing'):
        durs = (25, 45, 70)
        step = 5
    elif mode in ('Ufo', 'Robot', 'Spider'):
        durs = (5, 8, 14, 25)
        step = 4
    else:
        durs = (6, 10, 25, 70)
        step = 2
    def covered(tt, dd):
        for q in chain:
            qt, qd = int(q.split(':')[0]), int(q.split(':')[1])
            if qt <= tt and tt + dd <= qt + qd:
                return True
        return False
    # fine granularity near death (tight windows), coarse further back
    scan = [tt for tt in range(max(2, t0 - 700), t0 + 8) if tt % step == 0]
    scan += [tt for tt in range(max(2, t0 - 1100), t0 - 700, 8)]
    for tt in scan:
        for d in durs:
            if not covered(tt, d):
                out.append(sorted(chain + [f'{tt}:{d}'], key=key))
    if mode == 'Ball':
        # corridor double-flips: flip up early, flip back down 20-110 ticks later.
        # single flips often can't improve fitness on their own (the pair is only
        # survivable together), so the plain scan deadlocks on ball corridors.
        for t1 in range(max(2, t0 - 700), t0 - 20, 8):
            for gap in range(20, 120, 15):
                t2 = t1 + gap
                if t2 > t0 + 4:
                    continue
                out.append(sorted(chain + [f'{t1}:5', f'{t2}:5'], key=key))
    # trim tail presses near death — pure deletion AND trim+re-add
    for trim in (1, 2, 3, 4, 6, 9, 12):
        if len(chain) > trim:
            base = chain[:-trim]
            out.append(base)
            for tt in range(max(2, t0 - 460), t0 + 8, 12):
                for d in durs:
                    out.append(sorted(base + [f'{tt}:{d}'], key=key))
    # remove single presses at any depth — counterproductive mid-chain inputs
    # are a known wall cause; tail trims can't reach them once later presses pile on
    keyc1 = sorted(chain, key=key)
    for i in range(max(0, len(keyc1) - 14), len(keyc1)):
        t = int(keyc1[i].split(':')[0])
        if t > t0 - 900:
            out.append(keyc1[:i] + keyc1[i+1:])
    # re-time recent presses (essential for bang-bang modes)
    keyc0 = sorted(chain, key=key)
    for i in range(len(keyc0) - 1, max(0, len(keyc0) - 7), -1):
        t, d = keyc0[i].split(':'); t, d = int(t), int(d)
        if t > t0 - 500:
            for dt in (-40, -20, -10, -5, -3, -2, -1, 1, 2, 3, 5, 10, 20, 40):
                if t + dt > 2:
                    nc = keyc0[:]; nc[i] = f'{t+dt}:{d}'
                    out.append(sorted(nc, key=key))
            # micro-adjust tap duration — jump height fine control for tight clearances
            for dd in (-3, -2, -1, 1, 2, 3):
                if d + dd >= 3:
                    nc = keyc0[:]; nc[i] = f'{t}:{d+dd}'
                    out.append(sorted(nc, key=key))
    # orb-targeted taps: for rings near the death point, inject precisely-timed
    # activation taps (estimate pass tick from constant horizontal speed 1.2975/tick)
    for ox, oy in ORBS:
        if x0 - 750 < ox < x0 + 150:
            t_est = t0 - (x0 - ox) / 1.2975
            for dt in range(-30, 12, 4):
                tt = int(t_est + dt)
                if 2 <= tt:
                    out.append(sorted(chain + [f'{tt}:6'], key=key))
    # stochastic pair-mutations: walls often need two coordinated changes where
    # neither alone improves fitness (e.g. re-time the positioning jump AND tap
    # the orb). Sampled random pairs cover the joint space over iterations.
    import random
    rng = random.Random()
    keyc2 = sorted(chain, key=key)
    for _ in range(300):
        nc = list(keyc2)
        for _mut in range(2):
            op = rng.random()
            if op < 0.30 and nc:
                # re-time a random recent press
                idx = rng.randrange(max(0, len(nc) - 8), len(nc))
                t, d = nc[idx].split(':'); t, d = int(t), int(d)
                t = max(2, t + rng.choice((-30, -15, -6, -3, -1, 1, 3, 6, 15, 30)))
                nc[idx] = f'{t}:{d}'
            elif op < 0.45 and nc:
                # re-duration a random recent press — hold-splitting requires
                # shortening long holds, without it orb chains are unreachable
                idx = rng.randrange(max(0, len(nc) - 8), len(nc))
                t, d = nc[idx].split(':'); t, d = int(t), int(d)
                if d > 30:
                    d = max(5, d - rng.choice((10, 25, 60, 120, 200)))
                else:
                    d = max(4, d + rng.choice((-3, -1, 1, 3, 8)))
                nc[idx] = f'{t}:{d}'
            elif op < 0.7 and len(nc) > 3:
                # delete a random press
                idx = rng.randrange(max(0, len(nc) - 8), len(nc))
                nc.pop(idx)
            else:
                # inject in the death window: single tap, or a burst of 2-3 evenly
                # spaced taps — ship/ufo corridor valleys require rhythmic press
                # patterns that single-insertion mutations cannot assemble.
                tt = rng.randrange(max(2, t0 - 700), t0 + 4)
                if rng.random() < 0.4:
                    nb = rng.choice((2, 2, 3))
                    spacing = rng.choice((15, 25, 40, 60))
                    dd = rng.choice((5, 6, 8))
                    for k in range(nb):
                        nc.append(f'{tt + k * spacing}:{dd}')
                else:
                    dd = rng.choice((5, 6, 8, 12))
                    nc.append(f'{tt}:{dd}')
        nc = canon(sorted(set(nc), key=key))
        if nc != keyc2:
            out.append(nc)
    # shorten the last long hold before death
    keyc = sorted(chain, key=key)
    for i in range(len(keyc) - 1, max(0, len(keyc) - 8), -1):
        t, d = keyc[i].split(':'); t, d = int(t), int(d)
        if d >= 25 and t < t0:
            for cut in (d - 10, d - 20, 12):
                if 4 <= cut < d:
                    nc = keyc[:]; nc[i] = f'{t}:{cut}'
                    for tt in range(t + cut, t0 + 8, 12):
                        for nd in (6, 25, 70):
                            out.append(sorted(nc + [f'{tt}:{nd}'], key=key))
            break
    return out

beam = [load()]
best_ever = None
it = 0
while it < MAXITER:
    it += 1
    # expand the top EXTEND_TOP beams
    scored = []
    base_meta = []
    jobs = []
    expansions = []
    base_evals = None
    if WP_ON:
        base_evals = batch_results([(ch, f'base{it}_{bi}') for bi, ch in enumerate(beam[:EXTEND_TOP])])
    for bi, ch in enumerate(beam[:EXTEND_TOP]):
        if WP_ON:
            bx, bt, bd, bm, bdist, bcross = base_evals[bi]
            base_meta.append((ch, bx, bt, bm, bdist, bcross))
        else:
            x0, t0, dead, mode0 = run((ch, f'base{it}_{bi}'))
            base_meta.append((ch, x0, t0, mode0, 0.0, 0))
        if base_meta[-1][1] > endx:
            print(f'COMPLETE x{base_meta[-1][1]:.0f}')
            save(ch)
            sys.exit(0)
    for bi, (ch, x0, t0, mode0, _dd, _cc) in enumerate(base_meta):
        for vi, v in enumerate(variants(ch, t0, mode0, x0)):
            v = canon(v)
            if len(set(v)) != len(v):
                continue
            expansions.append(v)
            jobs.append((v, f'i{it}_b{bi}_v{vi}'))
    uniq = {}
    for v, j in zip(expansions, jobs):
        uniq.setdefault(tuple(v), (v, j))
    expansions = [u[0] for u in uniq.values()]
    jobs = [u[1] for u in uniq.values()]
    results = batch_results(jobs)
    cand = []
    for v, res in zip(expansions, results):
        x, t, dead, _m, dist, crossed = res
        if WP_ON:
            cand.append(((crossed, -dist, x, t), v))
        else:
            cand.append(((x, t), v))
    # include untouched beams as candidates too
    for ch, x0, t0, _m, d0, c0 in base_meta:
        if WP_ON:
            cand.append(((c0, -d0, x0, t0), ch))
        else:
            cand.append(((x0, t0), ch))
    if WP_ON:
        cand.sort(key=lambda z: (-z[0][0], -z[0][1], -z[0][2], -z[0][3]))
    else:
        cand.sort(key=lambda z: (-z[0][0], -z[0][1]))
    # dedupe by chain signature
    seen = set(); nbeam = []
    for score, v in cand:
        sig = ';'.join(v[-4:])
        if sig in seen: continue
        seen.add(sig)
        nbeam.append((score, v))
        if len(nbeam) >= BEAM - 2: break
    # diversity slots: structurally distinct chains at lower fitness survive, so
    # valley-crossing intermediates (repositioned jump, missing the complementary
    # tap) live long enough for pair-mutations to complete the combination.
    def shape(v):
        return (len(v), tuple(p.split(':')[1] for p in v[-3:]))
    shapes = {shape(v) for _, v in nbeam}
    added = 0
    for score, v in cand:
        if added >= 2: break
        sig = ';'.join(v[-4:])
        if sig in seen: continue
        sh = shape(v)
        if sh in shapes: continue
        if score[0] < nbeam[0][0][0] - 400: continue  # not too far behind
        seen.add(sig); shapes.add(sh)
        nbeam.append((score, v)); added += 1
    beam = [canon(v) for _, v in nbeam]
    top = nbeam[0]
    save(top[1])
    import shutil; shutil.copy(CHAINFILE, CHAINFILE + ".bak")
    if WP_ON:
        print(f'iter{it}: crossed{top[0][0]} dist{-top[0][1]:.1f} x{top[0][2]:.0f} t{top[0][3]} presses={len(top[1])}', flush=True)
    else:
        print(f'iter{it}: x{top[0][0]:.0f} t{top[0][1]} presses={len(top[1])}', flush=True)
    stall_key = (top[0][0], round(top[0][1], 1) if WP_ON else top[0][0]) if WP_ON else top[0]
    if best_ever and stall_key == best_ever and it % 25 == 0:
        print('plateau — widening beam', flush=True)
        BEAM = min(16, BEAM + 4); EXTEND_TOP = min(6, EXTEND_TOP + 1)
    best_ever = stall_key
print('beam done', flush=True)
