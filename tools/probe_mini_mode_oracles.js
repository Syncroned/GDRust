// Development oracle probes for mini non-cube empty-level movement.
const fs = require('fs');
const path = require('path');
global.window = {};
eval(fs.readFileSync(path.join(__dirname, '../../gd-level-viewer/gdsim.js'), 'utf8'));
function run(name, portal, events, ticks) {
  const sim = window.GDSIM.create();
  sim.load([
    { id: portal, x: 15, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 25, bh: 75, mv: false },
    { id: 101, x: 30, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 31, bh: 90, mv: false },
  ]);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [{ tick: 0, ...sim.state(), camera: sim.camera() }];
  for (let tick = 1; tick <= ticks; tick++) {
    for (const [press, release] of events) {
      if (tick === press) sim.push();
      if (tick === release) sim.release();
    }
    sim.step(0.25);
    samples.push({ tick, ...sim.state(), camera: sim.camera() });
  }
  fs.writeFileSync(
    path.join(__dirname, `../fixtures/traces/${name}_mini_movement.json`),
    JSON.stringify({ source: 'gd-level-viewer/gdsim.js machine-translated executable slice', name, samples }, null, 2),
  );
}
run('ship', 13, [[30, 100]], 100);
run('ufo', 111, [[30, 33], [50, 53]], 100);
run('ball', 47, [[30, 33]], 100);
run('robot', 745, [[30, 100]], 100);
run('spider', 1331, [[30, 33]], 100);
run('swing', 1933, [[30, 33], [50, 53]], 100);
