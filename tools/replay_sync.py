"""Synchronized chain replay: restarts the level, detects exact movement-start
via memory reading, then fires chain inputs clocked from that moment."""
import subprocess, time, json, struct, os, sys
nsys = sys
sys.path.insert(0, '/home/ubuntu/repos/gd-runtime/tools')
import xtest_keys

PID = 948230
XADDR = 0x9b42bc0468
presses = json.load(open('/home/ubuntu/repos/gd-runtime/tools/sm_chain_full.json'))['presses']
events = sorted((int(p.split(':')[0]), int(p.split(':')[1])) for p in presses)
last_tick = max(t+d for t, d in events)

def read_x(mem):
    try:
        mem.seek(XADDR)
        return struct.unpack('<f', mem.read(4))[0]
    except Exception:
        return None

# also record trajectory
mem = open(f'/proc/{PID}/mem','rb', buffering=0)
traj = open('/tmp/sync_traj.csv', 'w')

print('pausing'); subprocess.run(['xdotool','key','Escape']); time.sleep(1.2)
RX, RY = 1937, 1037
subprocess.run(['xdotool','mousemove',str(RX),str(RY),'click','1'])
time.sleep(0.25)
subprocess.run(['xdotool','mousemove',str(RX),str(RY),'click','1'])
print('waiting for movement start')
# poll x: first wait for the reset (x drops low after restart), then the first increase
deadline = time.time() + 8
armed = False
prev = None
t0 = None
x_start = None
while time.time() < deadline:
    x = read_x(mem)
    if x is not None and x < 160:
        armed = True
    if armed and x is not None and prev is not None and 0.05 < x - prev and x < 220:
        # require the player near spawn for a genuine start
        t0 = time.time() - 0.004
        x_start = x
        break
    prev = x
    time.sleep(0.003)
if t0 is None:
    print('ERROR: no movement detected'); sys.exit(1)
print('movement detected, x_start', round(x_start,1), '— firing chain')
acts = []
for t, d in events:
    acts.append((t, 'down')); acts.append((t+d, 'up'))
acts.sort()
ai = 0
end_t = t0 + last_tick/240.0 + 8
while time.time() < end_t:
    now = time.time()
    ticknow = (now - t0) * 240
    while ai < len(acts) and acts[ai][0] <= ticknow:
        (xtest_keys.down if acts[ai][1]=='down' else xtest_keys.up)()
        ai += 1
    x = read_x(mem)
    if x is not None:
        traj.write('%.4f,%.2f,%.1f\n' % (now-t0, x, ticknow))
    time.sleep(0.004)
traj.close()
print('done, inputs fired:', ai)
