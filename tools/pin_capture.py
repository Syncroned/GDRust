#!/usr/bin/env python3
"""Pin-capture: hold the player at exact (x,y) via continuous memory writes while
the camera lerps into position, freeze, capture. Position-exact scene references
regardless of terrain hazards. Usage: sudo python3 pin_capture.py x1 x2 ..."""
import sys, os, time, struct, ctypes, subprocess, signal, json, threading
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
print('pid', pid, flush=True)
cache = '/tmp/xy_addr.json'
if os.path.exists(cache):
    XA, YA = json.load(open(cache))
    # validate cached addrs still move (process may have restarted)
    v = rd_mem(pid, int(XA), 4)
    if v is None:
        XA = YA = None
else:
    XA = YA = None
if not XA:
    for attempt in range(8):
        r = real_traj.resolve_addrs(pid)
        if r and r[0]:
            XA, YA = int(r[0]), int(r[1])
            json.dump([XA, YA], open(cache, 'w'))
            break
        print(f'scan attempt {attempt+1} failed, retrying...', flush=True)
        time.sleep(2)
    else:
        print('scan failed'); sys.exit(1)
XA, YA = int(XA), int(YA)
print('XA', hex(XA), 'YA', hex(YA), flush=True)

meta = {}
stop = threading.Event()
def pin_loop(xa, ya, xv, yv):
    xb = struct.pack('<f', xv); yb = struct.pack('<f', yv)
    while not stop.is_set():
        wr_mem(pid, xa, xb)
        wr_mem(pid, ya, yb)
        time.sleep(0.008)

for target in [float(a) for a in sys.argv[1:]]:
    stop.clear()
    # pin at moderate height — camera centers on the player vertically
    t = threading.Thread(target=pin_loop, args=(XA, YA, target, 300.0))
    t.start()
    time.sleep(2.2)  # camera lerp settle
    os.kill(pid, signal.SIGSTOP)
    time.sleep(0.15)
    out = f'/tmp/pin_x{int(target)}.png'
    subprocess.run(['ffmpeg','-y','-loglevel','error','-f','x11grab','-video_size','2560x1920','-i',':0.0','-frames:v','1',out],
                   env=dict(os.environ, DISPLAY=':0.0'), capture_output=True)
    os.kill(pid, signal.SIGCONT)
    stop.set(); t.join()
    meta[out] = {'pin_x': target, 'pin_y': 300.0}
    print(f'x{target}: captured', flush=True)
json.dump(meta, open('/tmp/pin_meta.json','w'), indent=1)
print('done', flush=True)
