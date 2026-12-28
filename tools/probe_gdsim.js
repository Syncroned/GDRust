// Development oracle probe for gd-level-viewer's machine-translated Geometry Dash executable slice.
// Usage: node tools/probe_gdsim.js > fixtures/traces/cube_hold_normal.json
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run({ speed = 0.9, ticks = 240, hold = true } = {}) {
  const sim = window.GDSIM.create();
  sim.load([]);
  sim.start({ x: 0, y: 15, speed, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    if (hold && tick === 2) sim.push();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', speed, ticks, hold, samples };
}
process.stdout.write(JSON.stringify(run(), null, 2));
