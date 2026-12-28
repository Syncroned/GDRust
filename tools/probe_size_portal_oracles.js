// Development oracle probes for size-portal physics.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run(name, id, ticks = 180) {
  const sim = window.GDSIM.create();
  sim.load([{ id, x: 20, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 31, bh: 90, mv: false }]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  sim.push();
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, samples };
}
const out = path.join(__dirname, '../fixtures/traces');
fs.writeFileSync(path.join(out, 'cube_mini_size_portal.json'), JSON.stringify(run('cube_mini_size_portal', 101), null, 2));
fs.writeFileSync(path.join(out, 'cube_normal_size_portal.json'), JSON.stringify(run('cube_normal_size_portal', 99), null, 2));

{
  const sim = window.GDSIM.create();
  sim.load([
    { id: 101, x: 20, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 31, bh: 90, mv: false },
    { id: 99, x: 250, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 31, bh: 90, mv: false },
  ]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  sim.push();
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= 240; tick++) {
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  fs.writeFileSync(path.join(out, 'cube_size_portal_roundtrip.json'), JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name: 'cube_size_portal_roundtrip', samples }, null, 2));
}

{
  const sim = window.GDSIM.create();
  sim.load([
    { id: 101, x: 20, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 31, bh: 90, mv: false },
    { id: 1, x: 200, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false },
  ]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  sim.push();
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= 220; tick++) {
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  fs.writeFileSync(path.join(out, 'cube_mini_size_portal_block.json'), JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name: 'cube_mini_size_portal_block', samples }, null, 2));
}
