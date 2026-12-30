// Canonical leftward-climb platformer slope probes: mirrored (flipX, direction 2)
// object-289 variants with valid unique ids and exact x64 slope metadata.
// Wide = sx2 60x30; fast-runup = 30x30 with a longer flat approach so the player
// reaches terminal horizontal velocity before slope contact.
global.window = {};
require('/home/ubuntu/oracle/gdsimcanon.js');
const fs = require('fs');
function run(label, objects, start, input, ticks) {
    const sim = window.GDSIM.create();
    sim.load(objects);
    sim.start({ x: start, y: 15, speed: .9, maxHeight: 2790, winW: 569.6, winH: 320 });
    const { M, L, F, run: r } = sim.debugMem;
    M.wr8(L.player + 2936, 1);
    r(F.push, { rcx: L.player, rdx: input });
    const samples = [];
    for (let t = 0; t <= ticks; t++) {
        if (t) sim.step(.25, true);
        const a = sim.state();
        samples.push({ tick: t, x: a.x, y: a.y, vx: M.rdf64(L.player + 2816), vy: a.vy, onGround: a.onGround, dead: !!a.dead });
    }
    fs.writeFileSync(
        `/home/ubuntu/repos/gd-runtime/fixtures/traces/${label}.json`,
        JSON.stringify({ source: 'canonical corrected harness', platformer: true, ticks, samples }, null, 2)
    );
    console.log(label, samples.filter((s, i) => i % 60 === 0).map(s => `${s.tick}:${s.x.toFixed(1)},${s.y.toFixed(1)}`).join(' '));
}
const dummy = { id: 1, x: -500, y: 15, rot: 0, sx: 1, sy: 1, bw: 30, bh: 30, mv: false };
const slope30m = { id: 289, x: 100, y: 15, rot: 0, sx: 1, sy: 1, bw: 30, bh: 30, mv: false, fx: true };
const slope60x30m = { id: 289, x: 100, y: 15, rot: 0, sx: 2, sy: 1, bw: 60, bh: 30, mv: false, fx: true };
run('platformer_cube_slope_leftward_wide_canonical', [dummy, slope60x30m], 170, 2, 220);
run('platformer_cube_slope_leftward_fast_runup_canonical', [dummy, slope30m], 170, 2, 220);
