"""Memory-synchronized input replay in the real 2.2091 binary.

Detects attempt respawn via /proc/pid/mem position reads, then fires the
press chain at exact tick times and records the full trajectory. Output CSV
is alignment-free comparable with the sim via y-as-a-function-of-x.

Usage:
  sudo env PYTHONPATH=... DISPLAY=:0.0 XAUTHORITY=... python3 replay_mem_sync.py PID [script.json] [out.csv]
"""
import os, sys, time, json, subprocess
import numpy as np

SCRIPT = '/home/ubuntu/repos/gd-runtime/tools/sm_input_script.json'
OUT = '/tmp/rt_chain.csv'
args = sys.argv[1:]

# Resolve pid and position addresses dynamically via real_traj (the hardcoded
# addresses from any single session go stale when the game restarts).
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import real_traj
PID = real_traj.find_pid()
# The scan needs to catch grounded moments; retry while the player cycles
# deaths/respawns until the band matches.
XA = YA = None
for attempt in range(6):
    try:
        XA, YA = real_traj.resolve_addrs(PID)
        if XA is not None:
            break
    except Exception:
        pass
    print(f'address scan attempt {attempt + 1} failed, retrying...')
    time.sleep(2.0)
if XA is None:
    raise SystemExit('address scan failed after retries')
for a in args:
    if a.endswith('.json'): SCRIPT = a
    elif a.endswith('.csv'): OUT = a
print(f'pid={PID} x@{XA:#x} y@{YA:#x}')

presses = []
for p in json.load(open(SCRIPT))['presses']:
    if isinstance(p, int): presses.append((p, 8))
    else:
        t, d = p.split(':'); presses.append((int(t), int(d)))
presses.sort()

mem = os.open(f'/proc/{PID}/mem', os.O_RDONLY)
def rd(a):
    try: return float(np.frombuffer(os.pread(mem, 4, a), dtype=np.float32)[0])
    except OSError: return float('nan')

print('waiting for respawn...')
# At death the position reads freeze at the death x, then reset to (0,0) for
# ~50ms, then settle at the spawn plateau x~1.3/y105. The fire moment matching
# the validated chain alignment is the first poll of that plateau: x<10 with
# y back in range, after having seen x past 300 in the previous life.
maxx = 0.0
while True:
    x, y = rd(XA), rd(YA)
    if x == x:  # NaN guard
        maxx = max(maxx, x)
        if x < 10 and maxx > 300 and 100 < y < 112:
            break
    time.sleep(0.002)
print('respawn detected, starting chain')
print('CHAIN_START_WALL', time.time(), flush=True)

# Direct XTEST injection with wall-clock scheduling: xdotool's sequential
# event processing adds per-event latency that accumulates over an 80-event
# chain (measured liftoff drift growing 0,+10,+20,+48 units by jump 4).
events = []
SHIFT = 0.0
for a in args:
    if a.startswith('shift='): SHIFT = float(a.split('=')[1])
for tick, dur in presses:
    # rapid-fire keydown repeats at frame rate during the hold: GD registers
    # jumps on keydown events, and XTEST keys don't autorepeat — without this,
    # a press that arrives while airborne never chains into a jump on landing
    start = (tick - SHIFT) / 240.0
    end = start + dur / 240.0
    if dur <= 40:
        # short cube taps: rapid-fire keydown repeats so a press that arrives
        # while airborne still chains into a jump on landing (XTEST keys don't
        # autorepeat; GD registers jumps on keydown events)
        t = start
        while t < end:
            events.append((t, 'keydown'))
            events.append((min(t + 1.0/240.0, end), 'keyup'))
            t += 1.0/60.0
    else:
        # long ship-thrust holds: sustained key state, thrust is level-triggered
        events.append((start, 'keydown'))
        events.append((end, 'keyup'))
events.sort()
from Xlib import X, display as xdisplay
from Xlib.ext import xtest
xd = xdisplay.Display()
kc = xd.keysym_to_keycode(32)  # XK_space
os.system('xdotool search --name "Geometry Dash" windowactivate 2>/dev/null')
time.sleep(0.05)
t0 = time.time()
samples = []
ei = 0
deadline = t0 + 60
while time.time() < deadline:
    now = time.time() - t0
    while ei < len(events) and events[ei][0] <= now:
        xtest.fake_input(xd, X.KeyPress if events[ei][1] == 'keydown' else X.KeyRelease, kc)
        xd.sync()
        ei += 1
    samples.append((now, rd(XA), rd(YA)))
    x = samples[-1][1]
    if len(samples) > 30 and x < 10 and max(s[1] for s in samples) > 300:
        print(f'player died/respawned at t={now:.2f}s — stopping')
        break
    time.sleep(0.0015)
os.close(mem)
with open(OUT, 'w') as f:
    f.write('t,x,y\n')
    for t, x, y in samples: f.write(f'{t:.4f},{x:.3f},{y:.3f}\n')
print(f'wrote {len(samples)} samples to {OUT}, max_x={max(s[1] for s in samples):.0f}')
