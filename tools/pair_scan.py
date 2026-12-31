"""Pair-scan: jump press + orb-activation press combos for the BT endgame wall."""
import json, subprocess
import concurrent.futures

chain = json.load(open('tools/bt_chain_full.json'))['presses']

def run(args):
    presses, tag = args
    tf = f'/tmp/pair_{tag}.json'
    subprocess.run(['./target/release/gdrt','simulate','fixtures/official/back-on-track.gmd',
                    '--ticks','40000','--presses',','.join(presses),'--trace',tf], capture_output=True)
    try:
        s = json.load(open(tf))
        s = s['samples'] if isinstance(s,dict) and 'samples' in s else s
        return s[-1]['x'], s[-1]['tick']
    except Exception:
        return 0.0, 0

cands=[]; meta=[]
# jump in the approach window, then a second press in the orb window (after clearing pillar)
for t1 in range(19020, 19076, 2):
    for d1 in (8, 20, 40):
        for t2 in range(t1+30, t1+120, 6):
            c = sorted(chain + [f'{t1}:{d1}', f'{t2}:12'], key=lambda p: int(p.split(':')[0]))
            cands.append((c, len(meta)%64)); meta.append((t1,d1,t2))
print('scanning', len(cands), 'pairs', flush=True)
best_x = 0
best_meta = None
BATCH = 2048
for i in range(0, len(cands), BATCH):
    batch = cands[i:i+BATCH]
    with concurrent.futures.ProcessPoolExecutor(8) as ex:
        out = list(ex.map(run, batch))
    for (x, t), m in zip(out, meta[i:i+BATCH]):
        if x > best_x:
            best_x = x; best_meta = m
            print(f'progress x{x:.0f} {m}', flush=True)
    if best_x > 25000:
        break
print('BEST', best_x, best_meta, flush=True)
if best_x > 24805:
    t1, d1, t2 = best_meta
    newchain = sorted(chain + [f'{t1}:{d1}', f'{t2}:12'], key=lambda p: int(p.split(':')[0]))
    seen=set(); clean=[]
    for p in newchain:
        if p in seen: continue
        seen.add(p); clean.append(p)
    json.dump({'presses': clean}, open('tools/bt_chain_full.json','w'))
    print('CHAIN UPDATED', flush=True)
