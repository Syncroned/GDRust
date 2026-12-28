// Development oracle probe for the 2.2 green gravity modulator (object 2926).
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
const specs = [{ id: 2926, x: 45, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false }];
const sim = window.GDSIM.create();
sim.load(specs);
sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
for (let tick = 1; tick <= 110; tick++) {
  sim.step(0.25);
  samples.push({ tick, ...sim.state(), camera: sim.camera() });
}
fs.writeFileSync(path.join(__dirname, '../fixtures/traces/cube_green_gravity_modulator.json'), JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name: 'cube_green_gravity_modulator', specs, hold: false, samples }, null, 2));
