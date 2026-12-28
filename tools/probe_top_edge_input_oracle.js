// Development oracle probe for cube input timing at a normal-gravity block edge.
const fs = require('fs');
const path = require('path');
global.window = {};
eval(fs.readFileSync(path.join(__dirname, '../../gd-level-viewer/gdsim.js'), 'utf8'));
function run(secondPressTick) {
  const sim = window.GDSIM.create();
  sim.load([{ id: 1, x: 178, y: 30, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false }]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= 190; tick++) {
    if (tick === 30) sim.push();
    if (tick === 55) sim.release();
    if (tick === secondPressTick) sim.push();
    if (tick === secondPressTick + 2) sim.release();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { pressTick: secondPressTick, samples };
}
fs.writeFileSync(
  path.join(__dirname, '../fixtures/traces/cube_top_edge_input.json'),
  JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', cases: [run(161), run(162)] }, null, 2),
);
