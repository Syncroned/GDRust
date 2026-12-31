"""Record player-x from live game memory during a run. Usage:
   record_real_x.py SECONDS -> writes /tmp/real_traj.csv (t,x1,x2,x3)"""
import struct, time, os, sys
pid = 948230
ADDRS = [0x9b42bc03d4, 0x9b42bc0468, 0x9b42bc04fc]
dur = float(sys.argv[1]) if len(sys.argv) > 1 else 30.0
mem = open(f'/proc/{pid}/mem','rb', buffering=0)
out = open('/tmp/real_traj.csv','w')
t0 = time.time()
while time.time() - t0 < dur:
    row = [time.time()-t0]
    for a in ADDRS:
        try:
            mem.seek(a); row.append(struct.unpack('<f', mem.read(4))[0])
        except Exception: row.append(float('nan'))
    out.write(','.join('%.4f'%r if isinstance(r,float) else str(r) for r in row)+'\n')
    time.sleep(0.008)
out.close()
print('done')
