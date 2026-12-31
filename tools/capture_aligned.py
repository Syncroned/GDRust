"""Record video + memory-x trajectory simultaneously in one replay run.
Output: /tmp/aligned/run.mkv + /tmp/aligned/traj.csv with shared wall-clock timestamps."""
import subprocess, time, json, struct, sys, os
sys.path.insert(0, '/home/ubuntu/repos/gd-runtime/tools')
import xtest_keys

os.makedirs('/tmp/aligned', exist_ok=True)
PID = 948230
XADDR = 0x9b42bc0468

def read_x(mem):
    try:
        mem.seek(XADDR)
        return struct.unpack('<f', mem.read(4))[0]
    except Exception:
        return None

mem = open(f'/proc/{PID}/mem','rb', buffering=0)

# start video first
vid = subprocess.Popen(['ffmpeg','-y','-f','x11grab','-video_size','2560x1920','-i',':0',
                        '-c:v','libx264','-preset','ultrafast','-crf','0','-t','60','/tmp/aligned/run.mkv'],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(0.5)
print('video started, restarting level')
subprocess.run(['xdotool','key','Escape']); time.sleep(1.2)
subprocess.run(['xdotool','mousemove','1937','1037','click','1'])
time.sleep(0.3)
subprocess.run(['xdotool','mousemove','1937','1037','click','1'])

# record raw trajectory — no inputs, just observe how far inputs-free runs get + capture timing
t0 = time.time()
traj = open('/tmp/aligned/traj.csv','w')
end = time.time() + 55
while time.time() < end:
    x = read_x(mem)
    if x is not None:
        traj.write('%.4f,%.2f\n' % (time.time()-t0, x))
    time.sleep(0.004)
traj.close()
vid.wait()
print('done')
