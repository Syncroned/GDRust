"""Delete-scan: remove each press within the pre-death window one at a time, measure x delta.
Usage: LEVEL CHAINFILE [WINDOW] — classifies walls: if no removal changes anything, engine-fixed."""
import json, subprocess, sys
LEVEL, CHAINFILE = sys.argv[1], sys.argv[2]
WINDOW = int(sys.argv[3]) if len(sys.argv) > 3 else 700
chain = json.load(open(CHAINFILE))['presses']
# base run
def batch(lines):
    bf = '/tmp/del_batch.txt'
    open(bf, 'w').write('\n'.join(lines) + '\n')
    r = subprocess.run(['./target/release/gdrt', 'simulate-batch', LEVEL, '--batch-file', bf], capture_output=True, text=True)
    out = []
    for line in r.stdout.strip().split('\n'):
        try:
            d = json.loads(line); f = d.get('final', {})
            out.append((f.get('x', 0.0), f.get('tick', 0)))
        except Exception:
            out.append((0.0, 0))
    return out
base = batch(['42000\t' + ','.join(chain)])[0]
print('base', base, flush=True)
death_t = base[1]
# presses in window before death
inwin = [(i, p) for i, p in enumerate(chain) if death_t - WINDOW <= int(p.split(':')[0]) <= death_t + 5]
print('presses in window:', len(inwin), flush=True)
lines, meta = [], []
for i, p in inwin:
    kept = [q for j, q in enumerate(chain) if j != i]
    lines.append('42000\t' + ','.join(kept)); meta.append(p)
res = batch(lines)
for p, r in sorted(zip(meta, res), key=lambda z: -z[1][0]):
    delta = r[0] - base[0]
    flag = ' <-- extends' if delta > 5 else ''
    print(f'remove {p}: x{r[0]:.1f} t{r[1]} ({delta:+.1f}){flag}', flush=True)
