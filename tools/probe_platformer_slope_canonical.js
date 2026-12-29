// Canonical platformer slope probes using the metadata-corrected machine-oracle harness.
// Unlike the legacy probes, objects receive valid unique ids and exact x64 slope metadata
// (uphill byte + direction enum at object+0x440/0x444), so pre-slope strips are live and
// the geometry matches real 2.2091 gameplay. Direction 0 is the unrotated object-289
// triangle ascending left-to-right; direction 2 is its flipX mirror.
global.window = {};
require('/home/ubuntu/oracle/gdsimcanon.js');
const fs = require('fs');
function run(label, objects, start, input, ticks, releaseTick) {
    const sim = window.GDSIM.create();
    sim.load(objects);
    sim.start({ x: start, y: 15, speed: .9, maxHeight: 2790, winW: 569.6, winH: 320 });
    const { M, L, F, run: r } = sim.debugMem;
    M.wr8(L.player + 2936, 1);
    r(F.push, { rcx: L.player, rdx: input });
    const samples = [];
    for (let t = 0; t <= ticks; t++) {
        if (t) {
            if (releaseTick && t === releaseTick) r(F.release, { rcx: L.player, rdx: input });
            sim.step(.25, true);
        }
        const a = sim.state();
        samples.push({ tick: t, x: a.x, y: a.y, vx: M.rdf64(L.player + 2816), vy: a.vy, onGround: a.onGround, dead: !!a.dead });
    }
    fs.writeFileSync(
        `/home/ubuntu/repos/gd-runtime/fixtures/traces/${label}.json`,
        JSON.stringify({ source: 'gd-level-viewer/gdsim.js x64 machine-translated executable slice, metadata-corrected canonical slope harness', platformer: true, ticks, samples }, null, 2)
    );
    console.log(label, samples.filter((s, i) => i % 60 === 0).map(s => `${s.tick}:${s.x.toFixed(1)},${s.y.toFixed(1)}`).join(' '));
}
const dummy = { id: 1, x: -500, y: 15, rot: 0, sx: 1, sy: 1, bw: 30, bh: 30, mv: false };
const slope30 = { id: 289, x: 100, y: 15, rot: 0, sx: 1, sy: 1, bw: 30, bh: 30, mv: false };
const slope60x30 = { id: 289, x: 100, y: 15, rot: 0, sx: 2, sy: 1, bw: 60, bh: 30, mv: false };
const slope60x15 = { id: 289, x: 100, y: 15, rot: 0, sx: 2, sy: .5, bw: 60, bh: 15, mv: false };
run('platformer_cube_slope_right_canonical', [dummy, slope30], 50, 3, 180);
run('platformer_cube_slope_right_wide_canonical', [dummy, slope60x30], 50, 3, 200);
run('platformer_cube_slope_right_shallow_canonical', [dummy, slope60x15], 50, 3, 200);
run('platformer_cube_slope_right_release_canonical', [dummy, slope30], 50, 3, 180, 60);
run('platformer_cube_slope_left_wall_canonical', [dummy, slope30], 150, 2, 100);
