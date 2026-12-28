// Development oracle probes for static slope behavior.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || path.join(__dirname, '../../gd-level-viewer/gdsim.js');
eval(fs.readFileSync(gdsimPath, 'utf8'));
function run(name, spec, inputAt = () => false, ticks = 160) {
  const sim = window.GDSIM.create();
  sim.load([spec]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    if (inputAt(tick)) sim.push(); else sim.release();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, samples };
}
const out = path.join(__dirname, '../fixtures/traces');
const base = { id: 289, x: 100, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false };
fs.writeFileSync(path.join(out, 'cube_slope45_downhill.json'), JSON.stringify(run('cube_slope45_downhill', base), null, 2));
fs.writeFileSync(path.join(out, 'cube_slope45_downhill_hold.json'), JSON.stringify(run('cube_slope45_downhill_hold', base, () => true), null, 2));
fs.writeFileSync(path.join(out, 'cube_slope45_downhill_jump.json'), JSON.stringify(run('cube_slope45_downhill_jump', base, tick => tick >= 56 && tick <= 100), null, 2));
fs.writeFileSync(path.join(out, 'cube_slope_wide_downhill.json'), JSON.stringify(run('cube_slope_wide_downhill', { ...base, id: 291, bw: 60, bh: 30 }), null, 2));
