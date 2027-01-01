"""Iteratively apply best press-timing shift until no improvement."""
import json, subprocess, sys, os
import concurrent.futures

LEVEL, CHAINFILE = sys.argv[1], sys.argv[2]
SAVE = sys.argv[3] if len(sys.argv)>3 else CHAINFILE+'.shifted'

def canon(chain):
    evs=[]
    for p in chain:
        t,d=p.split(':'); evs.append((int(t),int(d)))
    evs.sort()
    out=[]
    for t,d in evs:
        end=t+d
        if out and t<=out[-1][1]: out[-1]=(out[-1][0],max(out[-1][1],end))
        else: out.append((t,end))
    return [f'{t}:{e-t}' for t,e in out]

def run_batch(jobs):
    lines=[f'42000\t{",".join(c)}' for c in jobs]
    bf=f'/tmp/sg_batch_{os.getpid()}.txt'
    open(bf,'w').write('\n'.join(lines)+'\n')
    r=subprocess.run(['./target/release/gdrt','simulate-batch',LEVEL,'--batch-file',bf],capture_output=True,text=True)
    out=[]
    for line in r.stdout.strip().split('\n'):
        try:
            d=json.loads(line); f=d.get('final',{}); out.append((f.get('x',0.0),f.get('tick',0)))
        except Exception: out.append((0.0,0))
    return out

def load():
    d=json.load(open(CHAINFILE))
    ps=d['presses'] if isinstance(d,dict) else d
    return [p if isinstance(p,str) else f"{p['tick']}:{p.get('duration',8)}" for p in ps]

chain = canon(load())
base = run_batch([chain])[0]
bestx = base[0]
print(f'start x{bestx:.1f}', flush=True)
for it in range(60):
    parsed=[(int(p.split(':')[0]),int(p.split(':')[1])) for p in chain]
    deathtick = base[1]
    jobs=[]; meta=[]
    for i,(t,d) in enumerate(parsed):
        if t > deathtick + 60: continue
        for dt in (-15,-10,-6,-4,-2,2,4,6,10,15):
            nt=t+dt
            if nt<1: continue
            variant=parsed.copy(); variant[i]=(nt,d)
            jobs.append(canon([f'{a}:{b}' for a,b in variant]))
            meta.append((i,t,dt,d))
        # also duration variants
        for dd in (-8,-4,4,8):
            nd=d+dd
            if nd<2: continue
            variant=parsed.copy(); variant[i]=(t,nd)
            jobs.append(canon([f'{a}:{b}' for a,b in variant]))
            meta.append((i,t,100+dd,d))
    if not jobs: break
    B=64
    with concurrent.futures.ProcessPoolExecutor(6) as ex:
        chunks=[jobs[i:i+B] for i in range(0,len(jobs),B)]
        res=[]
        for chunk_out in ex.map(run_batch,chunks): res.extend(chunk_out)
    scored=sorted(zip(res,meta),key=lambda z:(-z[0][0],-z[0][1]))
    (x,tk),(i,t,dt,d)=scored[0]
    if x <= bestx + 1:
        print(f'iter{it}: no improvement, stop x{bestx:.1f}', flush=True)
        break
    parsed[i]=(t+dt if dt<100 else t, d if dt<100 else d+dt-100)
    chain=canon([f'{a}:{b}' for a,b in parsed])
    bestx=x; base=(x,tk)
    print(f'iter{it}: press#{i} t{t}{dt:+d} -> x{x:.1f} t{tk}', flush=True)
    json.dump({'presses':chain}, open(SAVE,'w'))
print(f'final x{bestx:.1f}', flush=True)
