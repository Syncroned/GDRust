// Canonical vertical-drop slope probes: platformer stationary drops at fixed x
// positions onto unmirrored/mirrored 45-degree floor slopes. Pins the exact
// slope-entry dispatch geometry: engagement extends down the extrapolated
// low side, cuts exactly at the high edge (world evidence 2026-12-30).
global.window = {};
require('/home/ubuntu/oracle/gdsimcanon.js');
const fs = require('fs');
function run(label, x0, fx) {
  const sim = window.GDSIM.create();
  sim.load([
    { id: 1, x: -500, y: 15, rot: 0, sx: 1, sy: 1, bw: 30, bh: 30, mv: false },
    { id: 289, x: 100, y: 15, rot: 0, sx: 1, sy: 1, fx, bw: 30, bh: 30, mv: false },
  ]);
  sim.start({ x: x0, y: 35, speed: .9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const { M, L } = sim.debugMem;
  M.wr8(L.player + 2936, 1);
  const samples = [];
  for (let t = 0; t <= 80; t++) {
    if (t) sim.step(.25, true);
    const a = sim.state();
    samples.push({ tick: t, x: a.x, y: a.y, vx: M.rdf64(L.player + 2816), vy: a.vy, onGround: a.onGround, dead: !!a.dead });
  }
  fs.writeFileSync(`/home/ubuntu/repos/gd-runtime/fixtures/traces/${label}.json`,
    JSON.stringify({ source: 'canonical corrected harness, platformer vertical drop', ticks: 80, samples }, null, 2));
  const land = samples.find(s=>s.onGround);
  console.log(label, land ? `land t${land.tick} y${land.y.toFixed(2)}` : 'no-land', land && land.dead ? 'dead' : '');
}
for (const x of [80, 85, 100, 110]) run(`platformer_drop_upslope_x${x}_canonical`, x, false);
for (const x of [85, 92, 100, 110]) run(`platformer_drop_downslope_x${x}_canonical`, x, true);
