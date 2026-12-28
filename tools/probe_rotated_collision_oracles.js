// Development oracle probes for quarter-turned rectangular solid collision.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run(name, object, ticks = 160) {
  const sim = window.GDSIM.create();
  sim.load([object]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
    if (sim.state().dead) break;
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, samples };
}
const out = path.join(__dirname, '../fixtures/traces');
fs.writeFileSync(path.join(out, 'cube_rotated_plank_side_death.json'), JSON.stringify(run('cube_rotated_plank_side_death', { id: 40, x: 200, y: 7, rot: 90, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 14, mv: false }), null, 2));
fs.writeFileSync(path.join(out, 'cube_diagonal_plank_side_death.json'), JSON.stringify(run('cube_diagonal_plank_side_death', { id: 40, x: 200, y: 15, rot: 45, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 14, mv: false }), null, 2));
