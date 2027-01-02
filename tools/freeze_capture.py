#!/usr/bin/env python3
"""Freeze-frame capture at arbitrary x: teleport, settle, SIGSTOP, read exact
player x/y from memory, screenshot, SIGCONT. Position-exact references for
negative-diff comparison. Usage: sudo python3 freeze_capture.py x1 x2 ..."""
import sys, os, time, struct, ctypes, subprocess, signal, json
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

meta = {}
for target in [float(a) for a in sys.argv[1:]]:
    xbytes = struct.pack('<f', target)
    # teleport high so the player falls onto terrain rather than inside it
    ybytes = struct.pack('<f', 400.0)
    for _ in range(30):
        wr_mem(pid, XA, xbytes)
        wr_mem(pid, YA, ybytes)
        time.sleep(0.02)
    # hold x while the player lands and the camera settles
    for _ in range(60):
        wr_mem(pid, XA, xbytes)
        time.sleep(0.02)
    os.kill(pid, signal.SIGSTOP)
    time.sleep(0.15)
    xraw = rd_mem(pid, XA, 4)
    yraw = rd_mem(pid, YA, 4)
    px = struct.unpack('<f', xraw)[0] if xraw else None
    py = struct.unpack('<f', yraw)[0] if yraw else None
    out = f'/tmp/freeze_x{int(target)}.png'
    subprocess.run(['ffmpeg','-y','-loglevel','error','-f','x11grab','-video_size','2560x1920','-i',':0.0','-frames:v','1',out],
                   env=dict(os.environ, DISPLAY=':0.0'), capture_output=True)
    os.kill(pid, signal.SIGCONT)
    meta[out] = {'player_x': px, 'player_y': py, 'target': target}
    print(f'x{target}: player_x {px:.2f} player_y {py:.2f}')
json.dump(meta, open('/tmp/freeze_meta.json','w'), indent=1)
print('meta written /tmp/freeze_meta.json')
