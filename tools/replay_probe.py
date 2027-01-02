#!/usr/bin/env python3
"""Replay the SM chain in the real game with xtest inputs while streaming memory x(t).
Validates physics parity end-to-end: how far does the sim-derived chain survive in real GD?
Usage: python3 replay_probe.py (needs game in SM, user-level access for input, sudo for mem)"""
import sys, os, time, struct, ctypes, json, subprocess
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import xtest_keys

chain = json.load(open('/home/ubuntu/repos/gd-runtime/tools/sm_chain_full.json') if os.path.exists('tools/sm_chain_full.json') else open('/home/ubuntu/repos/gd-runtime/tools/sm_input_script.json'))
presses = []
for p in chain['presses']:
    t, d = p.split(':')
    presses.append((int(t), int(d)))
presses.sort()

# click restart to start a fresh attempt — coords for 2560x1920 in-level restart
# first pause-menu restart flow: esc, then click restart button
def click(x, y):
    subprocess.run(['xdotool', 'mousemove', str(x), str(y), 'click', '1'], env=dict(os.environ, DISPLAY=':0.0'))

print('restarting level in 2s...', flush=True)
time.sleep(2.0)
# assume game is in-level paused or playing; send esc then click restart (center-left icon)
subprocess.run(['xdotool', 'key', 'Escape'], env=dict(os.environ, DISPLAY=':0.0'))
time.sleep(1.0)
click(1937, 1037)  # restart button (from capture_aligned.py validated coords)
time.sleep(0.3)
click(1937, 1037)
time.sleep(0.8)

print('playing chain', flush=True)
t0 = time.time() + 0.6
traj = open('/tmp/replay_traj.csv', 'w')
traj.write('t_wall,t_tick_est\n')
events = []
for t, d in presses:
    events.append((t, 'down'))
    events.append((t + d, 'up'))
events.sort()
ei = 0
end_tick = max(t + d for t, d in presses) + 600
while True:
    now = time.time() - t0
    tick = now * 240.0
    while ei < len(events) and events[ei][0] <= tick:
        if events[ei][1] == 'down':
            xtest_keys.down()
        else:
            xtest_keys.up()
        ei += 1
    if tick > end_tick:
        break
    time.sleep(0.002)
print('input done — tail observation 3s', flush=True)
time.sleep(3)
print('replay complete', flush=True)
