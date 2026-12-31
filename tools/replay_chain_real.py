"""Replay a tick:duration press chain in the real game under Wine with
lossless video capture for later analysis. Game must be at/near level start
(auto-respawn makes timing approximate; we restart via pause menu)."""
import subprocess, time, sys, json, os

presses = json.load(open('/home/ubuntu/repos/gd-runtime/tools/sm_chain_full.json'))['presses']
events = []
for p in presses:
    t, d = p.split(':')
    events.append((int(t), int(d)))
events.sort()
last_tick = max(t + d for t, d in events)
duration_s = last_tick / 240.0 + 8.0

os.makedirs('/tmp/chainreal', exist_ok=True)
subprocess.run('rm -f /tmp/chainreal/out.mkv', shell=True)
# lossless h264 video, NOT png frames (png capture starves the game)
cap = subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','x11grab',
    '-video_size','2560x1920','-framerate','60','-i',':0.0+0,0',
    '-c:v','libx264','-preset','ultrafast','-crf','0','/tmp/chainreal/out.mkv'])
time.sleep(1.0)

# restart the level: the game auto-respawns; press escape to pause then click restart
print('pausing')
subprocess.run(['xdotool','key','Escape'])
time.sleep(1.2)
subprocess.run(['ffmpeg','-y','-loglevel','error','-f','x11grab','-video_size','2560x1920','-framerate','1','-i',':0.0+0,0','-frames:v','1','/tmp/chainreal/pause.png'])
# restart button at pause menu — measured previously ~(1280, 800) in 2560x1920? verify from pause.png later; use prior coords scaled
RX, RY = 1937, 1037
subprocess.run(['xdotool','mousemove',str(RX),str(RY),'click','1'])
time.sleep(0.3)
subprocess.run(['xdotool','mousemove',str(RX),str(RY),'click','1'])
subprocess.run(['ffmpeg','-y','-loglevel','error','-f','x11grab','-video_size','2560x1920','-framerate','1','-i',':0.0+0,0','-frames:v','1','/tmp/chainreal/postclick.png'])
print('restarted, waiting for input-enable')
# inputs are ignored until the player starts moving (~0.5s after respawn)
time.sleep(0.55)
t0 = time.time()
print('running chain, duration', round(duration_s,1), 's')
held = False
end_time = t0 + duration_s
# build a merged timeline of keydown/keyup events
acts = []
for t, d in events:
    acts.append((t, 'down'))
    acts.append((t + d, 'up'))
acts.sort()
for tick, kind in acts:
    target = t0 + tick / 240.0
    now = time.time()
    if target > now:
        time.sleep(target - now)
    subprocess.run(['xdotool', 'keydown' if kind == 'down' else 'keyup', 'space'])
print('chain done, tail capture')
time.sleep(6)
cap.terminate()
time.sleep(1)
print('done')
