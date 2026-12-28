// Development oracle probes for ship static collision.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run(name, ticks = 220) {
  const sim = window.GDSIM.create();
  sim.load([
    { id: 13, x: 20, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 34, bh: 86, mv: false },
    { id: 1, x: 200, y: 20, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false },
  ]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  sim.push();
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    if (tick === 55) sim.release();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, samples };
}
fs.writeFileSync(path.join(__dirname, '../fixtures/traces/ship_platform_landing.json'), JSON.stringify(run('ship_platform_landing'), null, 2));
