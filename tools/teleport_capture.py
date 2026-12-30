#!/usr/bin/env python3
"""Teleport the player to arbitrary x positions in the live game via memory
writes, then capture the resulting frame. Enables deep-level visual comparison
without input scripting.

Usage: sudo env PYTHONPATH=... python3 teleport_capture.py x1 x2 x3 ...
Writes pngs /tmp/teleport_x<N>.png
"""
import sys, os, time, struct, ctypes, subprocess
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import real_traj

libc = ctypes.CDLL('libc.so.6', use_errno=True)
class IOVec(ctypes.Structure):
    _fields_ = [('iov_base', ctypes.c_void_p), ('iov_len', ctypes.c_size_t)]

def rd_mem(pid, addr, size):
    buf = ctypes.create_string_buffer(size)
    local = IOVec(ctypes.cast(buf, ctypes.c_void_p), size)
    remote = IOVec(ctypes.c_void_p(addr), size)
    n = libc.process_vm_readv(pid, ctypes.byref(local), 1, ctypes.byref(remote), 1, 0)
    return buf.raw if n == size else None

def wr_mem(pid, addr, data):
    buf = ctypes.create_string_buffer(data, len(data))
    local = IOVec(ctypes.cast(buf, ctypes.c_void_p), len(data))
    remote = IOVec(ctypes.c_void_p(addr), len(data))
    return libc.process_vm_writev(pid, ctypes.byref(local), 1, ctypes.byref(remote), 1, 0)

pid = real_traj.find_pid()
print('pid', pid)
for attempt in range(8):
    XA, YA = real_traj.resolve_addrs(pid)
    if XA:
        break
    print(f'scan attempt {attempt+1} failed, retrying...')
    time.sleep(2)
else:
    print('scan failed'); sys.exit(1)
XA, YA = int(XA), int(YA)
print('XA', hex(XA), 'YA', hex(YA))

targets = [float(a) for a in sys.argv[1:]]
for target in targets:
    # write x repeatedly for a moment — physics may overwrite; keep player airborne-safe y high
    xbytes = struct.pack('<f', target)
    ybytes = struct.pack('<f', 200.0)
    for _ in range(30):
        wr_mem(pid, XA, xbytes)
        wr_mem(pid, YA, ybytes)
        time.sleep(0.02)
    # let it settle a few frames
    time.sleep(0.4)
    out = f'/tmp/teleport_x{int(target)}.png'
    subprocess.run(['ffmpeg','-y','-loglevel','error','-f','x11grab','-video_size','2560x1920','-i',':0.0','-frames:v','1',out],
                   env=dict(os.environ, DISPLAY=':0.0'), capture_output=True)
    xnow = rd_mem(pid, XA, 4)
    print(f'x{target}: captured, x now reads', struct.unpack('<f', xnow)[0] if xnow else '?')
