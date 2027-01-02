#!/usr/bin/env python3
"""Position-triggered chain replay with freeze-frame captures at target x positions.
Natural play means all color triggers fire — captures are color-correct references.
Usage: sudo python3 replay_freeze.py CHAIN.json X1 X2 ..."""
import sys, os, time, json, struct, ctypes, signal, subprocess
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import xtest_keys, real_traj

def main():
    chain_file = sys.argv[1]
    targets = sorted(float(a) for a in sys.argv[2:])
    presses = []
    for p in json.load(open(chain_file))['presses']:
        t, d = p.split(':')
        presses.append((int(t), int(d)))

    pid = real_traj.find_pid()
    xa, ya = real_traj.resolve_addrs(pid)
    xa = int(xa, 16) if isinstance(xa, str) else xa
    ya = int(ya, 16) if isinstance(ya, str) else ya
    print('pid', pid, 'XA', hex(xa), 'YA', hex(ya), flush=True)

    mem = open(f'/proc/{pid}/mem', 'rb', buffering=0)
    def rd(addr):
        mem.seek(addr)
        return struct.unpack('<f', mem.read(4))[0]

    def press_key():
        xtest_keys.down()
    def release_key():
        xtest_keys.up()

    print('waiting for fresh attempt...', flush=True)
    nudges = 0
    while True:
        x1 = rd(xa); time.sleep(0.02); x2 = rd(xa)
        if x1 < 100 and 16 <= x2 < 200 and x2 >= x1:
            break
        # the game does not auto-restart after death — nudge with space every
        # ~2s while waiting, otherwise the harness waits forever on a corpse
        nudges += 1
        if nudges % 100 == 0:
            press_key(); time.sleep(0.05); release_key()

    events = []
    for tick, dur in presses:
        events.append((16.0 + 311.58 * tick / 240.0, 'down', tick))
        events.append((16.0 + 311.58 * (tick + dur) / 240.0, 'up', tick + dur))
    events.sort()
    eidx = 0
    tidx = 0
    max_x = 0.0
    t_start = time.time()

    while True:
        x = rd(xa)
        max_x = max(max_x, x)
        while eidx < len(events) and x >= events[eidx][0] - 14.0:
            _, act, _ = events[eidx]
            if act == 'down':
                press_key()
            else:
                release_key()
            eidx += 1
        if tidx < len(targets) and x >= targets[tidx]:
            tx = targets[tidx]
            os.kill(pid, signal.SIGSTOP)
            time.sleep(0.12)
            fx = rd(xa); fy = rd(ya)
            subprocess.run(['import', '-window', 'root', '-crop', '2560x1920+0+0',
                            f'/tmp/nat_{int(tx)}.png'], env=dict(os.environ))
            json.dump({'player_x': fx, 'player_y': fy, 'target': tx},
                      open(f'/tmp/nat_{int(tx)}.json', 'w'))
            print(f'captured {int(tx)}: x={fx:.1f} y={fy:.1f}', flush=True)
            os.kill(pid, signal.SIGCONT)
            time.sleep(0.05)
            tidx += 1
        if x < max_x - 100 and max_x > 400:
            print(f'DEATH at max_x={max_x:.1f}', flush=True)
            break
        if eidx >= len(events) and tidx >= len(targets):
            time.sleep(3)
            print(f'done max_x={max_x:.1f}', flush=True)
            break
        if time.time() - t_start > 500:
            print('timeout', flush=True)
            break
        time.sleep(0.002)
    release_key()

if __name__ == '__main__':
    main()
