// Development oracle probes for jump ring behavior.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run(name, id, ticks = 160) {
  const sim = window.GDSIM.create();
  sim.load([{ id, x: 45, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 36, bh: 36, mv: false }]);
  sim.start({ x: 0, y: 75, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    if (tick === 34) sim.push();
    if (tick === 35) sim.release();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, samples };
}
const out = path.join(__dirname, '../fixtures/traces');
fs.writeFileSync(path.join(out, 'cube_yellow_ring_early_hold.json'), JSON.stringify((() => {
  const sim = window.GDSIM.create();
  sim.load([{ id: 36, x: 45, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 36, bh: 36, mv: false }]);
  sim.start({ x: 0, y: 75, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= 80; tick++) {
    if (tick === 1) sim.push();
    if (tick === 40) sim.release();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name: 'cube_yellow_ring_early_hold', samples };
})(), null, 2));
fs.writeFileSync(path.join(out, 'cube_yellow_ring_continuous_hold.json'), JSON.stringify((() => {
  const sim = window.GDSIM.create();
  sim.load([{ id: 36, x: 45, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 36, bh: 36, mv: false }]);
  sim.start({ x: 0, y: 75, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= 190; tick++) {
    if (tick === 1) sim.push();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name: 'cube_yellow_ring_continuous_hold', samples };
})(), null, 2));
for (const [name, id] of [
  ['cube_yellow_ring', 36],
  ['cube_pink_ring', 141],
  ['cube_gravity_ring', 84],
  ['cube_green_ring', 1022],
  ['cube_black_ring', 1330],
  ['cube_red_ring', 1333],
]) {
  fs.writeFileSync(path.join(out, `${name}.json`), JSON.stringify(run(name, id), null, 2));
}
