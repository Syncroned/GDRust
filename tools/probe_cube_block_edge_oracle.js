// Development oracle probe for permissive cube block-edge landing and lethal side contact.
const fs = require('fs');
const path = require('path');
global.window = {};
eval(fs.readFileSync(path.join(__dirname, '../../gd-level-viewer/gdsim.js'), 'utf8'));
function run(centerX) {
  const sim = window.GDSIM.create();
  sim.load([{ id: 1, x: centerX, y: 30, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false }]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= 180; tick++) {
    if (tick === 30) sim.push();
    if (tick === 55) sim.release();
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  return { centerX, samples };
}
fs.writeFileSync(
  path.join(__dirname, '../fixtures/traces/cube_block_edges.json'),
  JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', cases: [run(178), run(180)] }, null, 2),
);
