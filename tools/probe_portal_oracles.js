// Development oracle probes for cube entry into game-mode portals.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run(name, portalId, ticks = 100) {
  const sim = window.GDSIM.create();
  sim.load([{ id: portalId, x: 100, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 34, bh: 86, mv: false }]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, samples };
}
const out = path.join(__dirname, '../fixtures/traces');
fs.writeFileSync(path.join(out, 'cube_to_ship_portal.json'), JSON.stringify(run('cube_to_ship_portal', 13), null, 2));
