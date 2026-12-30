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
XA, YA = real_traj.resolve_addrs(PID)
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
prev = rd(XA)
while True:
    x, y = rd(XA), rd(YA)
    if x < 10 and prev > 300 and 100 < y < 112: break
    prev = x; time.sleep(0.002)
print('respawn detected, starting chain')

# Build the entire key-event timeline as ONE xdotool invocation launched at t0:
# sleep/keydown/keyup sequence — xdotool-internal sleeps are far more accurate
# than per-press process spawns (~50-100ms overhead each at 4.17ms/tick scale).
events = []
SHIFT = 0.0
for a in args:
    if a.startswith('shift='): SHIFT = float(a.split('=')[1])
for tick, dur in presses:
    events.append(((tick - SHIFT) / 240.0, 'keydown'))
    events.append(((tick - SHIFT) / 240.0 + dur / 240.0, 'keyup'))
events.sort()
cmds = []
prev_t = 0.0
for et, kind in events:
    dt = et - prev_t
    if dt > 0.0005:
        cmds += ['sleep', f'{dt:.4f}']
    cmds += [kind, 'space']
    prev_t = et
os.system('xdotool search --name "Geometry Dash" windowactivate 2>/dev/null')
time.sleep(0.05)
t0 = time.time()
subprocess.Popen(['xdotool'] + cmds)
samples = []
deadline = t0 + 60
while time.time() < deadline:
    now = time.time() - t0
    samples.append((now, rd(XA), rd(YA)))
    x = samples[-1][1]
    if len(samples) > 30 and x < 10 and max(s[1] for s in samples) > 300:
        print(f'player died/respawned at t={now:.2f}s — stopping')
        break
    time.sleep(0.002)
os.close(mem)
with open(OUT, 'w') as f:
    f.write('t,x,y\n')
    for t, x, y in samples: f.write(f'{t:.4f},{x:.3f},{y:.3f}\n')
print(f'wrote {len(samples)} samples to {OUT}, max_x={max(s[1] for s in samples):.0f}')
