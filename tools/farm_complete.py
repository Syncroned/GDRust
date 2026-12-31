#!/usr/bin/env python3
"""Validate a completion chain, generate montage, report. Usage: farm_complete.py LEVEL CHAINFILE"""
import json, subprocess, sys, os
sys.path.insert(0, '/home/ubuntu/repos/gd-runtime')
os.chdir('/home/ubuntu/repos/gd-runtime')

lvl, chainf = sys.argv[1], sys.argv[2]
ENDX = {'stereo-madness': 26384, 'back-on-track': 25005, 'polargeist': 27645,
        'dry-out': 24907, 'base-after-base': 25665, 'time-machine': 29475, 'cycles': 24225,
        'jumper': 26527, 'cant-let-go': 24707, 'blast-processing': 30645, 'xstep': 24973,
        'clutterfunk': 29463, 'theory-of-everything': 25515, 'electroman': 26025,
        'electrodynamix': 32715, 'hexagon-force': 30975, 'clubstep': 26623,
        'geometrical-dominator': 32075, 'deadlocked': 35295, 'fingerdash': 27105,
        'dash': 23745, 'theory-of-everything-2': 28751}
endx = ENDX[lvl]
chain = json.load(open(chainf))['presses']
chainstr = ','.join(chain)
subprocess.run(['./target/release/gdrt','simulate',f'fixtures/official/{lvl}.gmd',
                '--ticks','42000','--presses',chainstr,'--trace','/tmp/fc.json'], capture_output=True)
s = json.load(open('/tmp/fc.json'))
s = s['samples'] if isinstance(s,dict) and 'samples' in s else s
cross = [x for x in s if x['x'] > endx]
if not cross:
    print(f'{lvl}: NOT complete — max x{max(x["x"] for x in s):.0f}')
    sys.exit(1)
ctick = cross[0]['tick']
print(f'{lvl}: COMPLETE — crossed x{endx} tick {ctick} mode {cross[0]["mode"]} y{cross[0]["y"]:.0f} ({len(chain)} presses)')
prev=None; trans=[]
for x in s:
    if x['mode'] != prev: trans.append((x['mode'], round(x['x']))); prev=x['mode']
print('transitions:', trans)
# montage: 8 frames spread across the run
xticks = [int(ctick * f) for f in (0.1, 0.25, 0.4, 0.55, 0.7, 0.82, 0.92, 1.0)]
frames = []
for i, t in enumerate(xticks):
    st = min(s, key=lambda z: abs(z['tick'] - t))
    cx = max(0, st['x'] - 320)
    subprocess.run(['./target/release/gdrt','render-level',f'fixtures/official/{lvl}.gmd',
        '--assets','/home/ubuntu/gd2091/resources-backup','--objects','/home/ubuntu/repos/gdplayer-source/assets/object.json',
        '--output',f'/tmp/fc_f{i}.png','--width','960','--height','540','--ticks',str(st['tick']),
        '--camera-x',str(int(cx)),'--presses',chainstr], capture_output=True)
    frames.append(f'/tmp/fc_f{i}.png')
from PIL import Image
imgs = [Image.open(f) for f in frames]
w, h = imgs[0].size
out = Image.new('RGB', (w*2, h*4))
for i, im in enumerate(imgs):
    out.paste(im, ((i%2)*w, (i//2)*h))
mout = f'docs/{lvl.replace("-","_")}_completion_montage.png'
out.save(mout)
print('montage:', mout)
