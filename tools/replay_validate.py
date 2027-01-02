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

    # resolve memory addresses
    sys.path.insert(0, 'tools')
    import real_traj
    xa, ya = real_traj.resolve_addrs(pid)
    print(f'addrs x={xa:#x} y={ya:#x}')
    rd = make_reader(pid)

    d = xtest_setup()
    kc = keycode_space(d)

    # wait for a fresh attempt start: x small and increasing
    print('waiting for fresh attempt...')
    while True:
        x1 = rd(xa)
        time.sleep(0.05)
        x2 = rd(xa)
        if x1 < 120 and x2 > x1 and x2 < 200:
            break
    t0 = time.time() - (x2 / 311.58)  # back-correct for distance already traveled
    print(f'attempt start detected at x={x2:.1f}, t0 set')

    # schedule presses
    events = []
    for tick, dur in presses:
        events.append((tick / 240.0, 'down'))
        events.append((tick + dur) / 240.0, 'up')
    events.sort()

    death = None
    max_x = 0.0
    stop = threading.Event()

    def monitor():
        nonlocal death, max_x
        prev_x = 0.0
        while not stop.is_set():
            x = rd(xa)
            max_x = max(max_x, x)
            if x < prev_x - 50 and prev_x > 300:
                death = ('reset', prev_x, time.time() - t0)
                return
            prev_x = x
            time.sleep(0.008)

    mon = threading.Thread(target=monitor)
    mon.start()

    start = time.time()
    for et, act in events:
        target = t0 + et
        while time.time() < target:
            if death: break
            time.sleep(0.001)
        if death: break
        if act == 'down':
            press_key(d, kc)
        else:
            release_key(d, kc)

    # watch aftermath
    end_watch = time.time() + 6.0
    while time.time() < end_watch and not death:
        time.sleep(0.05)
    stop.set()
    mon.join(timeout=2)

    elapsed_chain = presses[-1][0] / 240.0 + presses[-1][1] / 240.0
    if death:
        print(f'DEATH: x={death[1]:.1f} at t={death[2]:.2f}s (chain end t={elapsed_chain:.2f}s)')
    else:
        print(f'NO DEATH through end of chain +6s — max x={max_x:.1f} — LEVEL COMPLETE (or past chain end alive)')

if __name__ == '__main__':
    main()
