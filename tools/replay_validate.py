#!/usr/bin/env python3
"""Replay a validated press chain in the real GD binary (wine) and detect completion/death.

End-to-end physics validation: if the real game completes the level on the same
inputs the sim validated, physics parity is proven at the strictest level.
Requires: game booted, notice dialog dismissed, inside the level (or will navigate).

Usage: sudo python3 tools/replay_validate.py tools/sm_chain_full.json
"""
import json, struct, ctypes, subprocess, time, os, sys, threading

env = dict(os.environ, DISPLAY=':0.0')

def xtest_setup():
    from Xlib import display
    return display.Display()

def keycode_space(d):
    from Xlib import XK
    return d.keysym_to_keycode(XK.XK_space)

def press_key(d, kc):
    from Xlib import X
    from Xlib.ext import xtest
    xtest.fake_input(d, X.KeyPress, kc); d.sync()

def release_key(d, kc):
    from Xlib import X
    from Xlib.ext import xtest
    xtest.fake_input(d, X.KeyRelease, kc); d.sync()

def click(d, x, y):
    from Xlib import X
    from Xlib.ext import xtest
    root = d.screen().root
    root.warp_pointer(x, y); d.sync(); time.sleep(0.05)
    xtest.fake_input(d, X.ButtonPress, 1); d.sync(); time.sleep(0.05)
    xtest.fake_input(d, X.ButtonRelease, 1); d.sync()

# memory reading
libc = ctypes.CDLL('libc.so.6', use_errno=True)
class IOVec(ctypes.Structure):
    _fields_ = [('iov_base', ctypes.c_void_p), ('iov_len', ctypes.c_size_t)]

def make_reader(pid):
    def rd(addr):
        buf = ctypes.create_string_buffer(4)
        l = IOVec(ctypes.cast(buf, ctypes.c_void_p), 4); r = IOVec(ctypes.c_void_p(addr), 4)
        libc.process_vm_readv(int(pid), ctypes.byref(l), 1, ctypes.byref(r), 1, 0)
        return struct.unpack('<f', buf.raw)[0]
    return rd

def main():
    chain_file = sys.argv[1] if len(sys.argv) > 1 else 'tools/sm_chain_full.json'
    chain = json.load(open(chain_file))
    presses = []
    for p in chain['presses']:
        t, dur = p.split(':')
        presses.append((int(t), int(dur)))
    print(f'chain: {len(presses)} presses, last tick {presses[-1][0]}')

    pid = subprocess.run(['pgrep', '-f', '[G]eometryDash.exe'], capture_output=True, text=True).stdout.split()
    if not pid:
        print('game not running'); sys.exit(1)
    pid = pid[0]
    print('game pid', pid)

    # resolve memory addresses — prefer cache, scan only if missing
    xa = ya = None
    if os.path.exists('/tmp/xy_addr.json'):
        xa, ya = json.load(open('/tmp/xy_addr.json'))
        xa, ya = int(xa), int(ya)
        print(f'cached addrs x={xa:#x} y={ya:#x}')
    else:
        sys.path.insert(0, 'tools')
        import real_traj
        xa, ya = real_traj.resolve_addrs(pid)
        if xa is None:
            print('scan failed'); sys.exit(1)
        xa, ya = int(xa), int(ya)
    print(f'addrs x={xa:#x} y={ya:#x}')
    rd = make_reader(pid)

    d = xtest_setup()
    kc = keycode_space(d)

    # POSITION-TRIGGERED REPLAY: x is a perfect physics clock (x = 16 + 311.58*phys_t
    # under frame-coupled physics). Wine runs the game slow-motion (~0.6x) which makes
    # wall-clock timing meaningless; firing presses when x crosses each tick's position
    # is immune to framerate/slowdown. Input quantization is one frame = exactly 4
    # physics substeps, same as a human at 60fps.
    print('waiting for fresh attempt...')
    while True:
        x1 = rd(xa)
        time.sleep(0.02)
        x2 = rd(xa)
        if x1 < 100 and 16 <= x2 < 200 and x2 >= x1:
            break
    print(f'attempt start detected at x={x2:.1f} — position-triggered replay running')

    events = []
    for tick, dur in presses:
        events.append((16.0 + 311.58 * tick / 240.0, 'down', tick))
        events.append((16.0 + 311.58 * (tick + dur) / 240.0, 'up', tick + dur))
    events.sort()

    death = None
    max_x = 0.0
    log = []
    trace = []

    eidx = 0
    end_x = events[-1][0]
    settle_until = None
    t_start = time.time()
    while True:
        x = rd(xa)
        y = rd(ya)
        trace.append((round(time.time() - t_start, 4), round(x, 3), round(y, 3)))
        max_x = max(max_x, x)
        while eidx < len(events) and x >= events[eidx][0] - 2.6:  # full-frame lead (4 ticks)
            _, act, tk = events[eidx]
            if act == 'down':
                press_key(d, kc)
            else:
                release_key(d, kc)
            log.append((tk, act, round(x, 1)))
            eidx += 1
        if eidx >= len(events) and settle_until is None:
            settle_until = time.time() + 8.0
            print(f'all events fired, watching for completion (max_x so far {max_x:.0f})')
        if x < max_x - 100 and max_x > 400 and settle_until is None:
            death = (max_x, log[-1] if log else None)
            break
        if settle_until and x < max_x - 100:
            death = (max_x, log[-1] if log else None)
            break
        if settle_until and time.time() > settle_until:
            break
        if time.time() - t_start > 400:
            death = ('timeout', None)
            break
        time.sleep(0.002)

    try:
        import csv
        with open('/tmp/replay_trace.csv', 'w', newline='') as f:
            w = csv.writer(f)
            w.writerow(['t_wall', 'x', 'y'])
            for row in trace:
                w.writerow(row)
    except Exception as e:
        print('trace write failed', e)
    release_key(d, kc)  # safety: never leave the key held
    if death:
        print(f'DEATH at max_x={death[0]} last_event={death[1]}', flush=True)
    else:
        print(f'NO DEATH — level completed in real GD on the sim-validated chain. max_x={max_x:.0f}')
    print('event log tail:', log[-4:])

if __name__ == '__main__':
    main()
