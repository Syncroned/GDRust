"""Meta-loop: alternate beam_thread rounds with shift_greedy escapes on one wall."""
import subprocess, sys, os, time, json

LEVEL, CHAINFILE = sys.argv[1], sys.argv[2]
slug = os.path.basename(CHAINFILE).replace('_chain_full.json','')
LOG = f'/tmp/{slug}_meta.log'

def log(msg):
    line = f'[{time.strftime("%H:%M")}] {msg}'
    print(line, flush=True)
    open(LOG,'a').write(line+'\n')

def xpos():
    try:
        # read last iter line from beam log for current best
        pass
    except Exception: pass

for round_no in range(200):
    # beam round: run beam_thread for a bounded time
    beam = subprocess.Popen(['python3','-u','tools/beam_thread.py',LEVEL,CHAINFILE,'4000'],
        stdout=open(f'/tmp/{slug}_beam.log','w'), stderr=subprocess.STDOUT, cwd='/home/ubuntu/repos/gd-runtime')
    time.sleep(600)
    beam.terminate()
    try: beam.wait(timeout=10)
    except Exception: beam.kill()
    # shift escape round
    sg = subprocess.run(['python3','-u','tools/shift_greedy.py',LEVEL,CHAINFILE,CHAINFILE],
        capture_output=True, text=True, cwd='/home/ubuntu/repos/gd-runtime', timeout=900)
    tail = (sg.stdout or '').strip().splitlines()
    log(f'round{round_no}: shift says: {tail[-1] if tail else "?"}; beam tail: {open(f"/tmp/{slug}_beam.log").read().strip().splitlines()[-1][:60] if os.path.exists(f"/tmp/{slug}_beam.log") else "?"}')
    if tail and 'COMPLETE' in open(f'/tmp/{slug}_beam.log').read():
        log('COMPLETE')
        break
