#!/usr/bin/env python3
"""Read live player trajectory from the running 2.2091 binary under Wine.

Usage (needs root or ptrace_scope=0):
  sudo python3 tools/real_traj.py [--seconds N] [--out FILE]

Locates the player x/y addresses by scanning for the (x,y) float32 pair with
y~105 grounded and sawtooth-rising x, then streams tick-indexed CSV samples.
Addresses are re-resolved each run via scan; cache is in /tmp/xy_addr.json.
"""
import os, sys, time, json
import numpy as np

def find_pid():
    import subprocess
    out = subprocess.run(['pgrep','-f','GeometryDash.exe'], capture_output=True, text=True).stdout.split()
    # pick the actual game process by RSS (largest)
    best, best_rss = None, 0
    for p in out:
        try:
            rss = int([l.split()[1] for l in open(f'/proc/{p}/status') if l.startswith('VmRSS')][0])
            if rss > best_rss:
                best, best_rss = int(p), rss
        except Exception:
            pass
    return best

def regions(pid):
    out = []
    for line in open(f'/proc/{pid}/maps'):
        parts = line.split()
        if 'rw' not in parts[1]: continue
        path = parts[5] if len(parts) > 5 else ''
        if path and not path.startswith('['): continue
        start, end = (int(x,16) for x in parts[0].split('-'))
        out.append((start, end-start))
    return out

def snapshot(pid, regs):
    mem = os.open(f'/proc/{pid}/mem', os.O_RDONLY)
    data = []
    for start, size in regs:
        try:
            data.append((start, os.pread(mem, size, start)))
        except OSError:
            data.append((start, b''))
    os.close(mem)
    return data

def resolve_addrs(pid):
    """scan for (x,y) pairs: y stays 100..110 while x sawtooths. Returns (xaddr,yaddr)."""
    regs = regions(pid)
    snaps = [snapshot(pid, regs)]
    for _ in range(7):
        time.sleep(0.45)
        snaps.append(snapshot(pid, regs))
    ysets = []
    for snap in snaps:
        s = set()
        for start, buf in snap:
            n = len(buf)//4*4
            arr = np.frombuffer(buf[:n], dtype=np.float32)
            for i in np.nonzero((arr > 104.9) & (arr < 105.1))[0]:
                s.add(start + i*4)
        ysets.append(s)
    # intersect only the first 3 snapshots: candidates airborne in later
    # snapshots would drop out, biasing toward non-player lookalike values
    common = set.intersection(*ysets[:3])
    def val_at(snap, addr):
        for start, buf in snap:
            if start <= addr < start + len(buf):
                off = addr - start
                if off + 4 <= len(buf):
                    return np.frombuffer(buf[off:off+4], dtype=np.float32)[0]
        return None
    best = None
    for ya in common:
        xa = ya - 4
        vs = [val_at(snaps[k], xa) for k in range(8)]
        if any(v is None for v in vs): continue
        if all(1.0 <= v <= 30000 for v in vs):
            inc = sum(1 for a,b in zip(vs,vs[1:]) if b > a + 50)
            rst = sum(1 for a,b in zip(vs,vs[1:]) if b < a - 50)
            # true gameplay sawtooth: both rising segments and resets must appear
            if inc >= 2 and rst >= 1:
                score = inc + rst
                if best is None or score > best[2]:
                    best = (xa, ya, score, vs)
    if best is None:
        return None, None
    print('scan series:', ['%.1f' % v for v in best[3]])
    return best[0], best[1]

def main():
    out_path = '/tmp/real_traj.csv'
    seconds = 8.0
    args = sys.argv[1:]
    for i,a in enumerate(args):
        if a == '--seconds': seconds = float(args[i+1])
        if a == '--out': out_path = args[i+1]
        if a == '--xaddr': pass
    pid = find_pid()
    print('pid', pid)
    cache = '/tmp/xy_addr.json'
    if os.path.exists(cache):
        xaddr, yaddr = json.load(open(cache))
    else:
        print('resolving addresses...')
        xaddr, yaddr = resolve_addrs(pid)
        json.dump([int(xaddr), int(yaddr)], open(cache,'w'))
    print('xaddr', hex(xaddr), 'yaddr', hex(yaddr))
    mem = os.open(f'/proc/{pid}/mem', os.O_RDONLY)
    out = open(out_path,'w')
    out.write('t,x,y\n')
    t0 = time.time()
    while time.time()-t0 < seconds:
        try:
            x = np.frombuffer(os.pread(mem,4,xaddr), dtype=np.float32)[0]
            y = np.frombuffer(os.pread(mem,4,yaddr), dtype=np.float32)[0]
            out.write(f'{time.time()-t0:.4f},{x:.3f},{y:.3f}\n')
        except OSError:
            pass
        time.sleep(0.004)
    out.close(); os.close(mem)
    print('wrote', out_path)

if __name__ == '__main__':
    main()
