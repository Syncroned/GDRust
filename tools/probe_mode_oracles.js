// Development oracle probes for mode-specific empty-level movement.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run(name, mode, { ticks = 240, hold = false } = {}) {
  const sim = window.GDSIM.create();
  sim.load([]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  sim.setMode(mode, 0, 105);
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    if (hold && tick === 1) sim.push();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, mode, hold, samples };
}
const out = path.join(__dirname, '../fixtures/traces');
for (const mode of ['wave', 'ship', 'ufo', 'ball', 'robot', 'spider', 'swing']) {
  for (const hold of [false, true]) {
    const name = `${mode}_${hold ? 'hold' : 'free'}_empty`;
    fs.writeFileSync(path.join(out, `${name}.json`), JSON.stringify(run(name, mode, { hold }), null, 2));
  }
}
