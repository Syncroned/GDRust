import subprocess, time, os, sys

PRESSES = [350, 696, 1053, 1140, 1233, 1782, 1879, 2127, 2292, 2463, 2662, 2856]
TAP_SECONDS = 8/240.0
# restart button center in actual screen coords (scaled from menu screenshot)
RX, RY = 2135, 1143
START_OFFSET = float(sys.argv[1]) if len(sys.argv) > 1 else 0.5

os.makedirs('/tmp/replayrun', exist_ok=True)
subprocess.run('rm -f /tmp/replayrun/f*.png', shell=True)
cap = subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','x11grab','-video_size','2560x1920','-framerate','20','-i',':0.0+0,0','-frames:v','500','/tmp/replayrun/f%04d.png'])
time.sleep(0.6)
print('clicking restart')
subprocess.run(['xdotool','mousemove',str(RX),str(RY),'click','1'])
t0 = time.time() + START_OFFSET
for tick in sorted(PRESSES):
    target = t0 + tick/240.0
    now = time.time()
    if target > now:
        time.sleep(target - now)
    subprocess.run(['xdotool','keydown','space'])
    time.sleep(TAP_SECONDS)
    subprocess.run(['xdotool','keyup','space'])
print('script done')
time.sleep(5)
cap.terminate()
print('done')
