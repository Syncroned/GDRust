// Development oracle probes for automatic jump-pad behavior.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run(name, id, bw, bh, ticks = 240) {
  const sim = window.GDSIM.create();
  sim.load([{ id, x: 100, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw, bh, mv: false }]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, samples };
}
const out = path.join(__dirname, '../fixtures/traces');
for (const [name, id, bw, bh] of [
  ['cube_yellow_pad', 35, 25, 4],
  ['cube_pink_pad', 140, 25, 5],
  ['cube_gravity_pad', 67, 25, 6],
  ['cube_red_pad', 1332, 29, 7],
]) {
  fs.writeFileSync(path.join(out, `${name}.json`), JSON.stringify(run(name, id, bw, bh), null, 2));
}
