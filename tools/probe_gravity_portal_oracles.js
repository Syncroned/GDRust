// Development oracle probes for gravity portal behavior.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run(name, objects, ticks = 160) {
  const sim = window.GDSIM.create();
  sim.load(objects.map(([id,x]) => ({ id, x, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 25, bh: 75, mv: false })));
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, samples };
}
const out = path.join(__dirname, '../fixtures/traces');
fs.writeFileSync(path.join(out, 'cube_inverse_gravity_portal.json'), JSON.stringify(run('cube_inverse_gravity_portal', [[11,100]]), null, 2));
fs.writeFileSync(path.join(out, 'cube_gravity_portal_roundtrip.json'), JSON.stringify(run('cube_gravity_portal_roundtrip', [[11,100],[10,250]]), null, 2));
