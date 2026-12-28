// Development oracle probe for cube ground-contact hysteresis after leaving a solid edge.
const fs = require('fs');
const path = require('path');
global.window = {};
eval(fs.readFileSync(path.join(__dirname, '../../gd-level-viewer/gdsim.js'), 'utf8'));
function run(pressTick) {
  const sim = window.GDSIM.create();
  sim.load([
    { id: 11, x: 50, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 25, bh: 75, mv: false },
    { id: 1, x: 150, y: 200, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false },
  ]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= 180; tick++) {
    if (tick === pressTick) sim.push();
    if (tick === pressTick + 2) sim.release();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { pressTick, samples };
}
fs.writeFileSync(
  path.join(__dirname, '../fixtures/traces/cube_edge_coyote.json'),
  JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', cases: [run(148), run(149)] }, null, 2),
);
