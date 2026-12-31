"""Position-triggered chain replay: fires each press when memory-x crosses the
press's target level-x (1.298*tick), eliminating t0-detection jitter.
memory-x runs ~17.6 behind level-x; releases are timed by duration after firing."""
import subprocess, time, json, struct, sys
sys.path.insert(0, '/home/ubuntu/repos/gd-runtime/tools')
import xtest_keys

PID = 948230
XADDR = 0x9b42bc0468
XOFF = 17.6  # memory-x = level-x - XOFF
SPEED = 311.6 / 240.0  # level-x per tick

presses = json.load(open('/home/ubuntu/repos/gd-runtime/tools/sm_chain_full.json'))['presses']
events = sorted((int(p.split(':')[0]), int(p.split(':')[1])) for p in presses)

def read_x(mem):
    try:
        mem.seek(XADDR)
        return struct.unpack('<f', mem.read(4))[0]
    except Exception:
        return None

mem = open(f'/proc/{PID}/mem','rb', buffering=0)
traj = open('/tmp/pos_traj.csv', 'w')

print('pausing'); subprocess.run(['xdotool','key','Escape']); time.sleep(1.2)
RX, RY = 1937, 1037
subprocess.run(['xdotool','mousemove',str(RX),str(RY),'click','1'])
time.sleep(0.3)
subprocess.run(['xdotool','mousemove',str(RX),str(RY),'click','1'])
time.sleep(0.3)

# wait until player is genuinely moving at low x (fresh run)
print('waiting for fresh movement')
deadline = time.time() + 10
started = False
while time.time() < deadline:
    x = read_x(mem)
    if x is not None and 100 < x < 200:
        # confirm increasing
        time.sleep(0.05)
        x2 = read_x(mem)
        if x2 is not None and x2 > x + 5:
            started = True
            break
    time.sleep(0.01)
if not started:
    print('ERROR no start'); sys.exit(1)
print('fresh run detected — position-triggered chain firing')

# pending presses: each fires when memory-x >= speed*tick - XOFF - small lead
LEAD = 10.0  # fire slightly early to compensate poll latency
pending = [[SPEED*t - XOFF - LEAD, t, d, False] for t, d in events]
releases = []  # (release_time, )
end = time.time() + 100
while time.time() < end:
    now = time.time()
    x = read_x(mem)
    if x is not None:
        traj.write('%.4f,%.2f\n' % (now, x))
        for p in pending:
            if not p[3] and x >= p[0] - 30:
                # predictive: compute exact crossing time from position delta, busy-wait
                gap = p[0] - x
                if gap > 0:
                    eta = (gap / (SPEED * 240.0))
                    target_t = time.time() + eta
                    while time.time() < target_t:
                        pass
                    x = read_x(mem) or x
                xtest_keys.down()
                p[3] = True
                now = time.time()
                releases.append(now + p[2]/240.0)
                traj.write('# press tick %d fired at memx %.1f target %.1f\n' % (p[1], x, p[0]))
    while releases and releases[0] <= now:
        xtest_keys.up()
        releases.pop(0)
    if all(p[3] for p in pending) and not releases:
        # keep recording a bit then stop
        time.sleep(3)
        break
    time.sleep(0.002)
traj.close()
print('done, presses fired:', sum(1 for p in pending if p[3]), '/', len(pending))
