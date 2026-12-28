// Development oracle probe for mini wave floor/ceiling bounds and diagonal motion.
const fs = require('fs');
const path = require('path');
global.window = {};
eval(fs.readFileSync(path.join(__dirname, '../../gd-level-viewer/gdsim.js'), 'utf8'));
const sim = window.GDSIM.create();
sim.load([
  { id: 660, x: 15, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 25, bh: 75, mv: false },
  { id: 101, x: 30, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 31, bh: 90, mv: false },
]);
sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
for (let tick = 1; tick <= 170; tick++) {
  if (tick === 30) sim.push();
  sim.step(0.25);
  samples.push({ tick, ...sim.state(), camera: sim.camera() });
}
fs.writeFileSync(
  path.join(__dirname, '../fixtures/traces/wave_mini_bounds.json'),
  JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name: 'wave_mini_bounds', samples }, null, 2),
);
