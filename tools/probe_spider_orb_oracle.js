// Development oracle probe for airborne spider-orb activation.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
const sim = window.GDSIM.create();
sim.load([
  { id: 1331, x: 60, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 34, bh: 86, mv: false },
  { id: 3004, x: 70, y: 60, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false },
]);
sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
for (let tick = 1; tick <= 100; tick++) {
  if (tick === 2 || tick === 35) sim.push();
  if (tick === 3 || tick === 36) sim.release();
  sim.step(0.25);
  samples.push({ tick, ...sim.state(), camera: sim.camera() });
}
fs.writeFileSync(path.join(__dirname, '../fixtures/traces/spider_orb_airborne.json'), JSON.stringify({
  source: 'gd-level-viewer/gdsim.js machine-translated executable slice',
  name: 'spider_orb_airborne',
  samples,
}, null, 2));
