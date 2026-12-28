// Development oracle probe for inverse-gravity spider-pad repeated activation.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
const sim = window.GDSIM.create();
sim.load([
  { id: 11, x: 30, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 90, mv: false },
  { id: 3005, x: 150, y: 240, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false },
]);
sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
sim.setMode('spider', 0, 105);
const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
for (let tick = 1; tick <= 170; tick++) {
  sim.step(0.25);
  samples.push({ tick, ...sim.state(), camera: sim.camera() });
}
fs.writeFileSync(path.join(__dirname, '../fixtures/traces/spider_inverse_pad_teleport.json'), JSON.stringify({
  source: 'gd-level-viewer/gdsim.js machine-translated executable slice',
  name: 'spider_inverse_pad_teleport',
  samples,
}, null, 2));
