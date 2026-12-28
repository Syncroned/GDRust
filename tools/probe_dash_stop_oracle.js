// Development oracle probe for stop-dash modifier collision.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
const sim = window.GDSIM.create();
sim.load([
  { id: 1704, x: 45, y: 75, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 36, bh: 36, mv: false },
  { id: 1829, x: 100, y: 75, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false },
]);
sim.start({ x: 0, y: 75, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
for (let tick = 1; tick <= 130; tick++) {
  if (tick === 34) sim.push();
  sim.step(0.25);
  samples.push({ tick, ...sim.state(), camera: sim.camera() });
}
fs.writeFileSync(path.join(__dirname, '../fixtures/traces/cube_dash_stop_modifier.json'), JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name: 'cube_dash_stop_modifier', samples }, null, 2));
