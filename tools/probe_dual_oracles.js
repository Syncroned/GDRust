// Generates executable-oracle traces for foundational cube dual-portal behavior.
// Run with: node tools/probe_dual_oracles.js > fixtures/traces/cube_dual_portals.json
global.window = {};
const fs = require('fs');
eval(fs.readFileSync(__dirname + '/../../gd-level-viewer/gdsim.js', 'utf8'));

function snapshot(state) {
  if (!state) return null;
  return {
    x: state.x,
    y: state.y,
    vy: state.vy,
    mode: state.mode,
    upsideDown: state.upsideDown,
    onGround: state.onGround,
    scale: state.scale,
    dead: state.dead ?? false,
  };
}

function runCase(specs, ticks, pressRanges = []) {
  const sim = window.GDSIM.create();
  sim.load(specs);
  sim.start({ x: 0, y: 15, speed: 0.9, maxHeight: 2790, winW: 569.6, winH: 320 });
  const samples = [];
  for (let tick = 1; tick <= ticks; tick++) {
    const held = pressRanges.some(([start, end]) => tick >= start && tick <= end);
    if (held) sim.push(); else sim.release();
    sim.step(0.25);
    samples.push({
      tick,
      player1: snapshot(sim.state()),
      dual: sim.dual(),
      player2: snapshot(sim.dual() ? sim.state2() : null),
    });
  }
  return samples;
}

const entry = { id: 286, x: 60, y: 15, bw: 41, bh: 91, mv: false };
const cases = {
  activation: runCase([entry], 160),
  input_hold: runCase([entry], 70, [[30, 39]]),
  exit_primary: runCase([entry, { id: 287, x: 120, y: -20, bw: 41, bh: 91, mv: false }], 100),
  exit_secondary: runCase([entry, { id: 287, x: 120, y: 100, bw: 41, bh: 91, mv: false }], 100),
  death_primary: runCase([entry, { id: 98, x: 100, y: 15, bw: 40, bh: 40, mv: false }], 90),
  death_companion: runCase([entry, { id: 98, x: 100, y: 100, bw: 40, bh: 40, mv: false }], 90),
  mode_both: runCase([entry, { id: 13, x: 110, y: 15, bw: 34, bh: 86, mv: false }], 110),
  mode_companion: runCase([entry, { id: 13, x: 110, y: 80, bw: 34, bh: 86, mv: false }], 110),
  mode_primary: runCase([entry, { id: 13, x: 110, y: -40, bw: 34, bh: 86, mv: false }], 110),
  pad_primary: runCase([entry, { id: 35, x: 110, y: 15, bw: 30, bh: 12, mv: false }], 110),
  pad_companion: runCase([entry, { id: 35, x: 110, y: 100, bw: 30, bh: 12, mv: false }], 110),
  pad_neither: runCase([entry, { id: 35, x: 110, y: -40, bw: 30, bh: 12, mv: false }], 110),
  mini_both: runCase([entry, { id: 101, x: 110, y: 15, bw: 30, bh: 80, mv: false }], 110),
  mini_companion: runCase([entry, { id: 101, x: 110, y: 80, bw: 30, bh: 80, mv: false }], 110),
  mini_primary: runCase([entry, { id: 101, x: 110, y: -40, bw: 30, bh: 80, mv: false }], 110),
  block_primary: runCase([entry, { id: 1, x: 110, y: 15, bw: 30, bh: 30, mv: false }], 110),
  block_companion: runCase([entry, { id: 1, x: 110, y: 100, bw: 30, bh: 30, mv: false }], 110),
  block_neither: runCase([entry, { id: 1, x: 110, y: -40, bw: 30, bh: 30, mv: false }], 110),
};
for (const y of [15, 80, -40]) {
  cases['gravity_inverse_' + (y === 15 ? 'both' : y === 80 ? 'companion' : 'primary')] = runCase([entry, { id: 11, x: 110, y, bw: 34, bh: 86, mv: false }], 110);
}

for (const [name, id] of [['ball', 47], ['ufo', 111], ['wave', 660], ['robot', 745], ['spider', 1331], ['swing', 1933]]) {
  cases['mode_' + name + '_both'] = runCase([entry, { id, x: 110, y: 15, bw: 34, bh: 86, mv: false }], 110);
  cases['mode_' + name + '_companion'] = runCase([entry, { id, x: 110, y: 80, bw: 34, bh: 86, mv: false }], 110);
}
console.log(JSON.stringify({ cases }, null, 2));
