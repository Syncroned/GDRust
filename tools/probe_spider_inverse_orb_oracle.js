// Development oracle probe for airborne inverse-gravity spider-orb activation.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
const sim = window.GDSIM.create();
sim.load([
  { id: 11, x: 30, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 90, mv: false },
  { id: 1331, x: 60, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 34, bh: 86, mv: false },
  { id: 3004, x: 50, y: 35, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false },
]);
sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
for (let tick = 1; tick <= 100; tick++) {
  if (tick === 30) sim.push();
  if (tick === 31) sim.release();
  sim.step(0.25);
  samples.push({ tick, ...sim.state(), camera: sim.camera() });
}
fs.writeFileSync(path.join(__dirname, '../fixtures/traces/spider_inverse_orb_airborne.json'), JSON.stringify({
  source: 'gd-level-viewer/gdsim.js machine-translated executable slice',
  name: 'spider_inverse_orb_airborne',
  samples,
}, null, 2));
