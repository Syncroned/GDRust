#!/usr/bin/env python3
"""Position-triggered chain replay with per-frame trajectory logging.

Loops forever: fires chain presses when memory-x crosses each press target,
logs (t_wall, x, y) every poll to a rotating jsonl file, auto-restarts the
attempt after death by nudging space. Output: /tmp/rlog_<run>.jsonl lines.
"""
import os, sys, time, json
sys.path.insert(0, '/home/ubuntu/repos/gd-runtime/tools')
import real_traj
import subprocess
WID = subprocess.run(['xdotool','search','--name','Geometry Dash'], capture_output=True, text=True, env=dict(os.environ, DISPLAY=':0.0', XAUTHORITY='/home/ubuntu/.Xauthority')).stdout.split()[0]
ENV = dict(os.environ, DISPLAY=':0.0', XAUTHORITY='/home/ubuntu/.Xauthority')
def down():
    subprocess.Popen(['xdotool','keydown','--window',WID,'space'], env=ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
def up():
    subprocess.Popen(['xdotool','keyup','--window',WID,'space'], env=ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

CHAIN = sys.argv[1] if len(sys.argv) > 1 else '/home/ubuntu/repos/gd-runtime/tools/sm_chain_full.json'
OUT = sys.argv[2] if len(sys.argv) > 2 else '/tmp/rlog.jsonl'
XOFF = 17.6
SPEED = 311.5801048278809 / 240.0  # level-x per tick

presses = json.load(open(CHAIN))['presses']
events = sorted((int(p.split(':')[0]), int(p.split(':')[1])) for p in presses)
# press target x in level space: tick * SPEED, fired early by 14u of latency
targets = [(t * SPEED - 26.0 - XOFF, t, d) for t, d in events]



def memxy(pid, xa, ya):
    import struct
    try:
        mem = os.open(f'/proc/{pid}/mem', os.O_RDONLY)
        xb = os.pread(mem, 4, xa); yb = os.pread(mem, 4, ya)
        os.close(mem)
        return struct.unpack('<f', xb)[0], struct.unpack('<f', yb)[0]
    except Exception:
        return None, None

run = 0
while True:
    run += 1
    pid = real_traj.find_pid()
    if not pid:
        time.sleep(5); continue
    try:
        addrs = real_traj.resolve_addrs(pid)
    except Exception:
        time.sleep(5); continue
    xa, ya = addrs
    # wait for a fresh attempt: x small and stable-ish
    x, y = memxy(pid, xa, ya)
    if x is None:
        time.sleep(3); continue
    time.sleep(0.2)
    eidx = 0
    held_until = 0.0
    logf = open(OUT, 'a')
    logf.write(json.dumps({'run': run, 't': time.time(), 'start': True}) + '\n')
    lastx = x
    still = 0
    t0 = time.time()
    while time.time() - t0 < 240:
        x, y = memxy(pid, xa, ya)
        if x is None: break
        now = time.time()
        logf.write(json.dumps({'r': run, 'x': round(x, 2), 'y': round(y, 2), 't': round(now - t0, 3)}) + '\n')
        # fire presses whose target mem-x has been crossed
        while eidx < len(targets) and x >= targets[eidx][0]:
            down()
            held_until = now + targets[eidx][2] / 240.0
            eidx += 1
        if held_until and now >= held_until:
            up()
            held_until = 0.0
        # death detection: x stops rising
        if x < lastx - 100:
            if held_until: up()
            logf.write(json.dumps({'r': run, 'end': lastx, 'eidx': eidx, 'reset': True}) + '\n')
            logf.close()
            break
        if abs(x - lastx) < 0.5: still += 1
        else: still = 0
        lastx = x
        if still > 60:  # ~2s stationary = dead/finished
            if held_until: up()
            logf.write(json.dumps({'r': run, 'end': x, 'eidx': eidx}) + '\n')
            logf.close()
            break
        time.sleep(0.033)
    try: logf.close()
    except Exception: pass
    time.sleep(1.0)
