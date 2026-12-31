#!/usr/bin/env python3
"""Completion-farm status: validates every chain file and reports progress."""
import json, subprocess, os, sys

ENDX = {'stereo-madness': 26384, 'back-on-track': 25005, 'polargeist': 27645,
        'dry-out': 24907, 'base-after-base': 25665, 'time-machine': 29475, 'cycles': 24225,
        'jumper': 26527, 'cant-let-go': 24707, 'blast-processing': 30645, 'xstep': 24973,
        'clutterfunk': 29463, 'theory-of-everything': 25515, 'electroman': 26025,
        'electrodynamix': 32715, 'hexagon-force': 30975, 'clubstep': 26623,
        'geometrical-dominator': 32075, 'deadlocked': 35295, 'fingerdash': 27105,
        'dash': 23745, 'theory-of-everything-2': 28751}
CHAINS = {'sm': 'stereo-madness', 'bt': 'back-on-track', 'pg': 'polargeist', 'do': 'dry-out',
          'bab': 'base-after-base', 'cy': 'cycles', 'ju': 'jumper', 'clg': 'cant-let-go',
          'bp': 'blast-processing', 'xs': 'xstep', 'tm': 'time-machine'}
rows = []
for prefix, lvl in sorted(CHAINS.items(), key=lambda z: z[1]):
    f = f'tools/{prefix}_chain_full.json'
    if not os.path.exists(f):
        continue
    chain = json.load(open(f))['presses']
    if not chain:
        rows.append((lvl, 0, 0, 'not started')); continue
    r = subprocess.run(['./target/release/gdrt','simulate',f'fixtures/official/{lvl}.gmd',
                        '--ticks','42000','--presses',','.join(chain)], capture_output=True)
    try:
        out = json.loads(r.stdout)
        x = out['final']['x']
        dead = out['dead']
        endx = ENDX[lvl]
        if x > endx:
            rows.append((lvl, x, len(chain), 'COMPLETE(cheese?)' if abs(out['final']['y']) > 1500 else 'COMPLETE'))
        else:
            rows.append((lvl, x, len(chain), f'{x/endx*100:.0f}%{" dead" if dead else ""}'))
    except Exception as e:
        rows.append((lvl, 0, len(chain), 'sim error'))
for lvl, x, n, status in rows:
    print(f'{lvl:25s} x{x:8.0f} {n:4d} presses  {status}')
