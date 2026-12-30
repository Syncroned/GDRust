# Project Status

Last updated: 2026-12-30

## Current state

The repository contains the initial Rust workspace for a Geometry Dash 2.2-first runtime.

Implemented and test-covered:

- Workspace structure with independent `gd_level`, `gd_sim`, `gd_testkit`, `gd_render`, and `gdrt` crates; the application CLI now isolates the large level-compositing pipeline in `render_level.rs` rather than keeping it embedded in `main.rs`.
- Initial `.gmd`, `.gdlvl`, `.gmd2` and compressed `.lvl` container detection/ingestion.
- GD shortened plist tag parsing (`<k>`, `<s>`, `<i>`, `<d>`, `<t/>`, `<f/>`) plus standard plist tags.
- Metadata storage that preserves entry order, scalar lexical text and unknown keys.
- Embedded `k4` decoding with gzip/zlib/deflate detection.
- Level object-string parsing that preserves object order, property order, unknown properties and numeric lexical text, with compact inline strings and pre-sized vectors for faster large-level startup.
- Initial level inspection CLI: object counts, IDs, trigger count, metadata/header keys and coordinate bounds.
- Deterministic fixed-step simulation scheduling independent of render frame rate.
- First oracle-validated cube kernel for flat ground, unrotated rectangular solids and breakable-brick static contact (including permissive block edges, inverted underside landing and orientation-specific edge input timing) and rectangular spike hazards. Collision Block type39 is oracle-validated as nonphysical trigger-reference geometry rather than solid collision.
- Embedded collision metadata for 2170 object IDs, with a repeatable extraction script.
- End-to-end `gdrt simulate` command that imports supported collision geometry from parsed GMDs.
- Oracle-validated jump rings for all six ordinary impulse types at normal and mini cube scale, plus robot/ball/spider cross-mode coefficients, mini scaling, scale-dependent floor centers, exact fresh-prior-contact/pre-movement activation ordering and mode-specific input-consumption behavior, and oracle-validated ship/UFO/wave/swing flying-ring activation, including boundary-inclusive edge contact, exact positive first-contact scale boundaries, quarter-rotated axis swapping with arbitrary non-quarter rotations oracle-validated to preserve unrotated axes, independent horizontal scale boundaries, wave-specific scale boundaries and ship/swing non-uniform vertical hitbox scaling.
- First horizontal follow-camera approximation for the reference viewport.
- Oracle-validated normal movement for all 2.2 game modes in empty floor/ceiling bounds.
- Modular dispatcher kernel with imported mode/speed portals and an oracle-exact cube-to-ship transition probe.
- Initial custom `wgpu` sprite renderer with external atlas loading and a static level rendering command.
- Oracle-validated cube movement across all five player speeds and speed-dependent wave diagonal, ball flip and robot jump/gravity motion across the full speed table, plus oracle-validated inverted-gravity movement for ship, UFO, robot, swing-copter input gravity toggling, a stateful deadzone follow camera validated across all empty-level mode/input traces, and oracle-validated yellow/pink/gravity/red jump-pad behavior across all seven non-cube modes and mini cube pad scaling.
- Oracle-validated yellow/pink/gravity jump pads and rings, imported from real level object data (rings currently at 1e-5 trace tolerance).
- Differential trace comparison infrastructure with first-divergence and accumulated/maximum deviation reporting.
- Headless `wgpu` offscreen capture foundation with PNG readback.
- Oracle-validated extended jump orbs, red pads, non-platformer dash-orb hold/release behavior and dash-stop modifiers; platformer cube dash force, rotation, Speed, End Boost, Max Duration, Stop Slide and Allow Collide wall interaction are additionally oracle-validated, with horizontal/rotated and partial custom-property cross-mode platformer dash behavior validated across all eight modes.
- Oracle-validated mini-player solid collision and level-start mode/speed/mini/gravity application.
- Uniform-grid static collision broad phase preserving narrow-phase object ordering.
- Oracle-validated imperfect circular hazard collision with imported explicit/shared object radii.
- Oracle-probed green gravity modulator behavior, including per-tick gravity toggling and velocity halving.
- Oracle-validated normal-gravity and inverse-gravity spider pad teleport behavior plus airborne spider-orb input teleport, including normal and inverse orientation-imposed gravity targets and the spider-specific 27x27 outer interaction rectangle.
- Oracle-backed mirror-portal state transitions and horizontal screen-mirror projection support.
- Exact-x64-transcribed and oracle-validated platformer movement: `kA22` activation, mode-independent directional acceleration/reversal across all eight modes, release friction, terminal overshoot oscillation, bidirectional wall/ceiling stopping, narrow platform-edge support with twelve-tick coyote jump availability, left-boundary death, foundational dynamic force blocks with oracle-backed sliding/input interaction and circular overlap, jumping while moving, property137 ice-block acceleration/friction, Player Control key541 input release, and reconstruction-backed Player Control key543 boost-latch clearing.
- Oracle-validated foundational cube dual-portal behavior: activation copies the primary player into an opposite-gravity companion with inverted vertical velocity, steps that companion once on the activation tick, reproduces dual flat-boundary velocity accumulation, independent ship-mode, mini-portal, rectangular-solid and yellow-pad activation, hazard/death-plane propagation, and exit portals preserve the touching player's state (the companion winning simultaneous overlap).
- Oracle-validated unrotated descending floor-slope collision for normal-gravity no-input cube traversal, including capped-slope microfall oscillation, endpoint exit behavior and one validated jump-from-slope input sequence; the corresponding unrotated descending platformer 30x30, 60x30 and 60x15 traces are also oracle-matched through the exact x64 horizontal controller transcription, including contact-side terminal behavior, angular slope force, slope-boost friction, endpoint separation quirks, one validated buffered jump/right-input sequence, and full 180-tick steep leftward ascent with cap microfall/coyote-exit behavior.
- Machine-oracle-validated flying-mode ring coefficients, prior-contact touched-ring ordering, pre-movement activation, boundary-inclusive edge contact, uniform scaling, exact positive first-contact scale boundaries, quarter-rotated axis swapping, arbitrary-angle unrotated-axis behavior, independent horizontal scale boundaries, wave-specific scale boundaries, ship/swing non-uniform vertical scaling and mode-specific input/terminal response for ship, UFO, wave and swing; teleport portal/orb target resolution remains explicitly oracle-unvalidated.
- Deterministic practice-checkpoint snapshot primitives capturing player, gameplay-kernel latch state and camera state; dynamic object/trigger restoration and death/respawn orchestration remain separate incomplete work.
- Layered mode-specific player icon rendering through the stock 2.2 icon atlas, with ship/UFO cube riders, correct fresh-installation colors and corrected player depth insertion above opaque environment layers; texture compositing now uses non-sRGB byte-space multiplication matching the original cocos2d pipeline.
- Foundational exact-format player particles: stock `dragEffect.plist`/`landEffect.plist` data drives a deterministic gravity-mode cocos particle emitter; continuous cube ground dust and alternating landing bursts render additively through `square.png` with executable-derived offsets, flip behavior and strengthened primary player colors.
- Initial modular trigger scene/runtime foundation for crossing, touch, spawn-delay, group-toggle, move, rotate, scale, alpha, color, pulse-state, camera zoom/offset/rotation and player-lock movement triggers, including the reconstructed GD easing table and static/copying/HSV-transformed color-channel state; it is unit-tested; move/scale/alpha/toggle/color state and RGB/HSV pulse application are coupled to rendering, while collision coupling is partial and oracle validation is incomplete.

Not implemented / not canonical yet:

- Collision remains a first-pass oracle model; rectangular objects, circular hazards and several unrotated descending-slope cases are covered across cube and non-cube modes, but rotated/ceiling slopes, broader slope-input combinations, generalized endpoint behavior, platforms, moving objects, brick-destruction visual effects and much richer original collision semantics are missing.
- Toggle orbs, rotated spider interaction variants, complete platformer mechanics, checkpoint respawn orchestration/dynamic-object restoration and most advanced 2.2 systems are missing; dual mode is oracle-validated only for foundational cube boundary, hazard, pad, solid, mini-portal and ship-portal cases rather than full object/mode interactions, and teleport orb ordering/repetition, primary hitbox boundaries and dual cube/non-cube direct player2 input routing are oracle-validated; full direct-player2 non-cube dual movement/input traces now match across all seven non-cube modes, including continuously held secondary teleport-orb routing.
- Trigger execution is foundational only: basic move/rotate/scale/alpha/color/pulse/player-lock/area/toggle/spawn behavior exists, plus reconstruction-backed UISettings startup layout/collision removal, but gameplay-coupled triggers, exact pulse filtering/copy-channel behavior, tint oracle validation and trigger oracle validation generally are missing.
- Camera behavior includes the oracle-validated stateful deadzone follow behavior for empty-level mode/input traces plus decompilation-backed camera zoom/offset/rotation trigger tweens, exact zoom target normalization/clamping, static/edge foundations shared by simulation and fixed-step rendering, runtime-camera synchronization of zoom/rotation/offset/shake trigger output, and exact Mode Camera state transitions and padding-scaled vertical deadzones, but free-mode/grid integration and exact camera easing/static/mode motion are missing.
- Object rendering is partial and now includes foundational screen-space UI object anchoring above gameplay, but still lacks generated glow assets/validation, exact color inheritance, detail-separated executable batch ordering, child hierarchies, ship/land/burst particles, trails, camera effects, exact UI resizing/layer behavior and exact visual parity.
- Real user-supplied `.gmd` comparison fixtures are available locally but intentionally excluded from the public repository; no redistributable real-level regression corpus exists yet.
- No binary-derived reverse-engineering notebook entries verified against Geometry Dash 2.2.
- Benchmark history exists in `PERFORMANCE.md`, but no sustained automated regression dashboard exists.

## Verification snapshot

- Workspace tests pass: 295 `gd_sim` tests green, 15 ignored as documented canonical
  targets with exact divergence points; clippy clean.
- Interactive windowed play works: `gdrt play` runs levels with the full gameplay
  kernel at 240 Hz, keyboard/mouse input, death respawn and canonical camera,
  verified live on the VM display (visual simplifications documented in
  VISUAL_PARITY.md).
- Canonical slope harness: two machine-oracle harness defects found and corrected
  (`tanf` implemented as atan, `atanf` implemented as tan — both copy-paste defects).
  All canonical slope fixtures regenerated against the corrected harness; legacy
  pre-correction fixtures are documented noncanonical.
- Canonical corrected-harness platformer slope validation: shallow (60x15) and wide
  (60x30) direction-0 fixtures match the machine oracle exactly for their full
  200-tick traces including engagement, ascent, terminal regime, crest and exit
  launch; the steep 45-degree fixture matches through tick 98 of the ascent with
  exact opposing force (accel x 1.4375) and doubled force-regime friction (0.1).
- The slope angle is exactly atan(height/width) as in the original's
  GameObject::getSlopeAngle; the earlier "effective angle transformation" was the
  harness atanf artifact and has been removed from the engine.
- Crest mechanics resolved: the sustained plateau is the pre-slope top strip acting
  as solid ground (x64 memory: all slope flags clear), not slope contact.
- End-to-end determinism validated: two independent 20,000-tick headless runs of
  `rainbow-gun.gmd` produce bit-identical player state with full trigger orchestration.

## Immediate priorities

1. Complete the canonical slope port: exact `collidedWithSlopeInternal` transcription
   including pre-slope strip collision (top strip implemented for platformer, gated
   on slope engagement; side strips and strip inset bytes pending), the crest
   re-contact cadence, the velocity-direction-relative `slopeUphill` inversion
   (release slide-back), and mirrored force-regime horizontal exactness. Canonical
   ignored targets: steep entry (tick 99), release (tick 84), leftward (tick 47).
2. Canonical descent validation needs elevated-arrival probes: floor-level approach
   rams the descending slope's wall corner (fatal for every non-cube mode at tick 28,
   correctly), so real descent behavior must be probed arriving from above.
3. Extend trigger execution coverage further and validate against machine-oracle
   traces where the slice permits.
4. Validate renderer batch ordering and advance generated glow, color channels,
   background/ground geometry, animation and screenshot comparison.
5. Resolve the portal-inversion slope contradiction documented in RESEARCH.md.

## Repository layout

- `crates/level`: level containers, plist data, object strings and inspection.
- `crates/sim`: deterministic simulation interfaces and canonical-version seams.
- `crates/testkit`: differential state comparison and reports.
- `crates/render`: headless `wgpu` capture foundation.
- `crates/app`: `gdrt` development CLI.
- `docs/MASTER_MISSION.md`: user-supplied engineering mission.
- `RESEARCH.md`: reverse-engineering evidence and open questions.
- `PHYSICS_PARITY.md`: physics comparison status.
- `VISUAL_PARITY.md`: visual comparison status.
- `PERFORMANCE.md`: benchmark and optimization log.
- `COMPATIBILITY.md`: version, object, trigger and format support matrix.

## Verification status

Latest verification after cross-mode fixed-point ring oracle work:

- `cargo clippy --workspace --all-targets -- -D warnings`: passing.
- `cargo test --workspace --no-fail-fast`: passing, including 306 `gd_sim` tests (339 workspace tests total).
- Current release benchmark snapshot is recorded in `PERFORMANCE.md`: 5.27M ticks/s on 115 objects and about 2.62-2.66M ticks/s on 52k-79k-object local fixtures. These numbers include the expanded portal/pad/ring/spider/teleport dispatch checks and are not directly comparable with the earliest collision-only baseline.
- Local external fixture ingestion: 115, 7,609, 52,529 and 79,199 objects across four user-supplied GMDs.


Recent runtime integration: the trigger runtime now advances inside `gdrt simulate` alongside fixed-step gameplay and reports resulting trigger/camera/group state, but trigger transforms are still not coupled back into collision or live rendering.


Renderer integration now supports fixed-step pre-simulation before capture, including follow-camera conversion and mode-specific visual player rotation. Robot/spider animated icons and vehicle rider composition remain incomplete.


Pre-simulated rendering now applies reconstructed camera trigger zoom/offset/rotation transforms, static-camera centering, edge-camera clamps and mirror-portal screen mirroring to captures; camera triggers still await direct oracle validation.

- LevelRuntime checkpoint orchestration now steps physics, follow camera and triggers together, captures trigger and Time Warp state in practice checkpoints, restores latest checkpoints, and falls back to a full attempt restart.

- Runtime collision now rebuilds dynamic grouped solids/hazards from trigger state each tick and shares them across primary, dual and mode-specific kernels.

- Trigger runtime now includes foundational item counters, item edit/compare, timers, count watchers, and timer-controlled group spawning.

- LevelRuntime now reconstructs the viewer/documented one-second death pause before automatic checkpoint/attempt respawn; death animation detail and wall-frame timing remain incomplete.


## Interactive player state (2026-12-29, second pass)

`gdrt play` now renders with near headless-parity visual composition (see
VISUAL_PARITY.md "Interactive player maturity"). Objects tint correctly, the
layered player icon renders, particles execute, dynamic trigger transforms and
camera effects apply in the windowed path. Workspace: 295+33 tests passing,
clippy clean. Critical path unchanged: slope strip port per RESEARCH.md.

## 2026-12-29 official-level validation

Official main levels (1–22, base64url-of-gzip `.txt` resources) decode
correctly and load: Stereo Madness is 2291 objects / 19 triggers. Legacy
pre-2.0 color headers (`kS29`–`kS38`) are now parsed, fixing classic-level
palettes. Real 2.2091 gameplay capture under Wine achieved for direct
visual comparison. Commit `4cbd684`.

## Real-game automation findings (2026-12-30)

- Geometry Dash 2.2091 runs under Wine fullscreen; x11grab/ffmpeg capture works.
- Input coordinate mapping: clicks use exact real screen coordinates; the x11grab
  framebuffer capture is SHIFTED approximately +290px vertically relative to real
  input space (real_y = capture_scaled_y * scale + 290 at 2560x1920).
- Menu path: NOTICE dismiss (click anywhere in dialog) -> main menu play triangle ->
  level-select carousel -> the big play banner at top center enters the level
  (real click position ~(1280, 400)). Keyboard Left/Right arrows navigate the carousel.
- **Official level files are integrity-checked**: ANY modification to Resources/levels/N.txt
  (even removing one object, correct gzip level 6 + base64 padding) makes the level
  fail to load and bounce back to the menu. Hazard-stripping official levels is NOT viable.
- The cracked/Goldberg build does not persist CCGameManager2.dat/CCLocalLevels.dat anywhere
  on disk (no save files written), so save-file level injection needs the file created from scratch.
- Open path for deep-level reference capture: custom-level injection (format documented in
  community), memory patching for invincibility, or practice-mode progression.

## Windowed player visual parity progress (2026-12-30)

`gdrt play` now matches the headless compositor for: exact batch-table z-layering
(object_depths incl. blend-upshift and detail depths, sort by depth/z_order/ordinal),
text objects (id 914 bitmap font), group pulses, area tints, HSV channel transforms,
animated frames, dynamic move/rotate/scale/opacity trigger transforms, particles,
death explosion. Verified live: Stereo Madness renders with correct palette,
layering, spike glow, ground rows, floor line.
Confirmed NOT a gamma issue: textures and surface are both non-sRGB (Rgba8Unorm),
so the multiply math matches cocos2d byte-space exactly; the bg brightness gap is
therefore in the effective channel color, not the pipeline — see VISUAL_PARITY.md.
Known issue: large levels (Rainbow Gun, 79k objects) take >25s to reach the window
in the player — compose_statics startup cost needs profiling/optimization.

## 2026-12-30 addendum — live-game visual calibration round

- Corrected a session-long measurement error (mislabeled window size) and
  confirmed the fixed 360-unit visible-height camera against the real
  fullscreen game: cube measurement gives 5.33 px/unit x 360 = 1920px
  exactly. Player horizontal screen position matches within 1px of 2560.
- Death explosion shockwave bubble, motion-streak ribbon and corrected
  fragment proportions implemented in both renderers, each visually fitted
  against live 2.2091 captures; interactive player verified live.
- First live-game physics validation: no-input Back on Track behavior
  (pad arc over first spikes, death at x=705 spike pair) matches between
  the real binary and the sim.
- Static compositing side-by-sides for Stereo Madness and Back on Track
  now match closely: palette within ~5%, mosaic scale/structure, spike
  glow, ground composition, cube appearance.
- Deep-level real captures (past the first no-input death) remain
  unmined; scripted input timing is the documented approach.
