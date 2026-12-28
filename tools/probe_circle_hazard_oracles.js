// Development oracle probes for Geometry Dash's imperfect object-circle collision.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
for (const [name, y] of [
  ['cube_saw_center_death', 15],
  ['cube_saw_offset_death', 0],
]) {
  const specs = [{ id: 98, x: 200, y, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 43, bh: 43, mv: false }];
  const sim = window.GDSIM.create();
  sim.load(specs);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= 170; tick++) {
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  fs.writeFileSync(path.join(__dirname, `../fixtures/traces/${name}.json`), JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, specs, hold: false, samples }, null, 2));
}
