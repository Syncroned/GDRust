"""Completion farm status: validates all chain files and reports progress."""
import json, subprocess, sys, os

LEVELS = {
    'stereo-madness': 26384,
    'back-on-track': 25005,
    'polargeist': 27645,
    'dry-out': 24907,
    'base-after-base': 25665,
    'cant-let-go': None,
    'jumper': None,
    'time-machine': 29475,
    'cycles': 24225,
}
CHAINS = {
    'stereo-madness': 'tools/sm_chain_full.json',
    'back-on-track': 'tools/bt_chain_full.json',
    'polargeist': 'tools/pg_chain_full.json',
}
for lvl, maxx in LEVELS.items():
    cf = CHAINS.get(lvl)
    if not cf or not os.path.exists(cf): continue
    chain = json.load(open(cf))['presses']
    r = subprocess.run(['./target/release/gdrt','simulate',f'fixtures/official/{lvl}.gmd',
                        '--ticks','42000','--presses',','.join(chain),'--trace','/tmp/fs.json'], capture_output=True)
    s = json.load(open('/tmp/fs.json'))
    s = s['samples'] if isinstance(s,dict) and 'samples' in s else s
    x = s[-1]['x']
    end = maxx or 99999
    status = 'COMPLETE' if x > end else f'{x/end*100:.1f}%'
    print(f'{lvl}: x{x:.0f} {status} ({len(chain)} presses)')
