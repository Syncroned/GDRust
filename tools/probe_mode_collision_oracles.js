// Development oracle probes for non-cube rectangular object collision.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
for (const [name, portal] of [
  ['ball', 47],
  ['ufo', 111],
  ['robot', 745],
  ['spider', 1331],
  ['swing', 1933],
]) {
  const sim = window.GDSIM.create();
  sim.load([
    { id: portal, x: 20, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 34, bh: 86, mv: false },
    { id: 1, x: 200, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false },
  ]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= 170; tick++) {
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  fs.writeFileSync(path.join(__dirname, `../fixtures/traces/${name}_block_death.json`), JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name: `${name}_block_death`, samples }, null, 2));
}
