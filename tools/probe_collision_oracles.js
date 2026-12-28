// Development oracle probes for basic static solid collision, using gd-level-viewer's translated executable slice.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run(name, specs, { ticks = 120, hold = false } = {}) {
  const sim = window.GDSIM.create();
  sim.load(specs);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    if (hold && tick === 2) sim.push();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
    if (sim.died) break;
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, specs, hold, samples };
}
const out = path.join(__dirname, '../fixtures/traces');
fs.writeFileSync(path.join(out, 'cube_block_side_death.json'), JSON.stringify(run('cube_block_side_death', [{ id: 1, x: 100, y: 15, rot: 0, sx: 1, sy: 1, bw: 30, bh: 30 }], { ticks: 80 }), null, 2));
fs.writeFileSync(path.join(out, 'cube_block_landing_hold.json'), JSON.stringify(run('cube_block_landing_hold', [{ id: 1, x: 100, y: 45, rot: 0, sx: 1, sy: 1, bw: 30, bh: 30 }], { ticks: 100, hold: true }), null, 2));
fs.writeFileSync(path.join(out, 'cube_block_ceiling_death.json'), JSON.stringify(run('cube_block_ceiling_death', [{ id: 1, x: 30, y: 75, rot: 0, sx: 1, sy: 1, bw: 30, bh: 30 }], { ticks: 40, hold: true }), null, 2));
fs.writeFileSync(path.join(out, 'cube_spike_death.json'), JSON.stringify(run('cube_spike_death', [{ id: 8, x: 100, y: 15, rot: 0, sx: 1, sy: 1, bw: 30, bh: 30 }], { ticks: 80 }), null, 2));
