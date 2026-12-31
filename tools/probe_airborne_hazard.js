// Probe: does airborne hazard contact use the outer or inner player box?
// Player starts airborne at x100 at height SCAN_Y, falls while moving right
// past a spike (id8) at x200 y15. Records death tick/x/y per start height.
const fs = require('fs');
const path = require('path');
global.window = {};
const gdsimPath = process.argv[2] || '/home/ubuntu/oracle/gdsimcanon.js';
eval(fs.readFileSync(gdsimPath, 'utf8'));
const out = [];
for (let sy = 40; sy <= 200; sy += 10) {
  const specs = [{ id: 8, x: 200, y: 15, rot: 0, sx: 1, sy: 1, fx: false, fy: false, bw: 30, bh: 30, mv: false }];
  const sim = window.GDSIM.create();
  sim.load(specs);
  sim.start({ x: 100, y: sy, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  let death = null;
  let lastState = null;
  for (let tick = 1; tick <= 300; tick++) {
    sim.step(0.25);
    const s = sim.state();
    lastState = { tick, x: s.x, y: s.y, dead: s.dead };
    if (s.dead) { death = lastState; break; }
    if (s.x > 320) break;
  }
  out.push({ start_y: sy, death });
}
console.log(JSON.stringify(out, null, 1));
