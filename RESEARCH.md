# Research Notebook

Last updated: 2026-12-29

## x64 binary analysis infrastructure (2.2091 offline copy)

The user supplied an offline copy of Geometry Dash 2.2091 (x64 PE, stripped). Confirmed provenance: the oracle slice's function table entries (`collide` 0x31aae0, `pre` 0x502570) are exact function-start boundaries in the 2.2091 binary `.pdata` table — the machine-translated slice was built from this exact binary version, and its struct offsets (player+0xB00 horizontal velocity double, +0xB78 platformer byte, object+0x3A0 type/+0x3C8 position) are the real binary struct offsets. The game runs under Wine 6.0.3 on the VM with correct rendering, enabling live visual comparison and `/proc/pid/mem` memory tracing of real gameplay.

Execution tracing of the oracle slice (per-tick `executed` function sets, cleared per step) isolated the slope-contact execution path: contact-only functions 0x2a4e90 (FNV hashmap insertion — the slope-registration map), 0x4eef20, 0x4eb3b0, 0x4ef5b0, 0x84c80, 0x501e70, 0x294fc0, plus the shared flat-path functions. Full x64 disassembly of all 34 path functions (9,729 lines) is vendored locally in `docs/re/slope-path-disasm.txt` (gitignored — reverse-engineered disassembly is not redistributed in the public repo). Platformer-byte (0xB78) reference density identifies 0x4eb830 (1577 insns, 9 refs) and 0x4edb90 (1156 insns, 14 refs) as the primary collision-response and platformer logic candidates. 0x4eef20 reads like the slope dispatcher: loads player+0x938 double, scales it, calls 0x4eb3b0, branches on platformer byte 0xB78 and orientation bytes 0xB61/0xB62, tail-calls 0x4ef5b0. Deep transcription of these remains the critical-path work for ascent/wall slopes.


## Exact platformer horizontal controller transcription (x64 2.2091)

The shared horizontal movement function at RVA 0x4e8310 has now been transcribed from the x64 binary and oracle memory-write traces. Key exact mechanics: acceleration/friction use the executable's 0.9-scaled frame step while position integration uses the unscaled fixed-step frame count; input acceleration is `dt * 0.5` with a 1.5x turn multiplier, terminal-speed friction is proportional rather than clamping, release friction ramps by game mode, slope contact uses coefficient 0.1, sliding/slope-boost states bypass the ramp, and ice/slope-boost apply the executable's 0.15 friction scale. Slope terminal speed is multiplied by `cos(angle)` only when the collision-side byte 0x694 is clear; oracle probes prove that byte is contact-side dependent (rightward descent sets it, leftward ascent clears it), producing the original asymmetric slope response. Shallow 60-wide direction-0 slopes do not raise the slope side-contact flags at all and therefore use ordinary flat-ground horizontal convergence. All four previously failing platformer slope descent fixtures now match exactly after replacing the empirical controller with this transcription. Follow-up memory tracing also resolved steep leftward capped ascent: cap contact uses a five-tick microfall cadence, the twelve-tick platformer coyote latch persists across that cadence, the exit launch is thousandth-rounded horizontal velocity times 0.864, and airborne leftward acceleration follows the executable startup ramp from 0.2 to 1.0 over the first half second.

## Slope strip collision decompilation transcription (preSlopeCollision)

The ARM32-decompiled `PlayerObject::preSlopeCollision` (lines 154084-154380, ~242 effective lines) establishes the original slope edge-contact architecture:

- Slope collision is rectangle-strip-based, not triangle-based, for edge contact. Thin strips (1 unit wide/tall) are constructed at the slope bounding-box edges and passed to the standard `collidedWithObjectInternal` response — the same routine as solid objects.
- Vertical strip placement depends on `slopeWallLeft` (decompiled true for directions 2/3/4/6): when false the strip sits at the bounding box RIGHT edge (`x+width−1`, width 1), when true at the LEFT edge. Height is the full bounding height minus twice a small inset (inset is 1.0 only for non-platformer gravity-flipped players and 5.0 for upside-down platformer players; upright platformer players use zero inset).
- Horizontal strip placement depends on `slopeFloorTop` (true for directions 1/3/5/6): a strip across the bounding width sits at the bottom edge (or top edge for floorTop), again minus insets.
- Guards: the vertical strip is skipped once the player center passes inside the bounding box on the approach side (for the right-edge strip, collision requires player center x strictly greater than the bounding maxX); moving-object delta and speed-distance guards can skip strips for fast-moving objects.
- When neither strip collides, the routine registers the slope in a player-side lookup map and tracks a "current slope object" (player field 345) with position-based priority — the surface-following logic in `collidedWithSlopeInternal` (~815 effective lines) then handles the sloped-surface snap.

Unsolved implementation contradiction: inserting the vertical strip with standard platformer wall response (positional pushout plus horizontal velocity zeroing) blocks slope entry entirely — the player pins at the strip boundary — while the oracle demonstrably climbs continuously through the edge region. Either the strip response in `collidedWithObjectInternal` is not a full positional reset (velocity-only or partial resolution), the resolution axis for thin strips is vertical in the entry geometry, or the surface-snap interplay lifts the player over the strip before horizontal contact. The exact interaction requires memory-read tracing of the x64 slice during oracle ascent (observing which collision branches fire per tick) rather than further static analysis; this remains the documented next step for the slope port. The newly added wide 60x30 leftward-ascent oracle fixture makes the entry-timing aspect concrete: the oracle first engages nine units inside the rectangle, while the vertical-snap model engages as soon as the extrapolated target rises above the player center.

## Canonical policy

Geometry Dash 2.2 is the definitive reference implementation. Older versions are compatibility targets only. Differences must be documented and isolated behind explicit version-aware seams; they must not weaken or complicate the canonical 2.2 runtime.

## Available research artifacts on this VM

| Artifact | Location | Status | Use |
| --- | --- | --- | --- |
| Geode bindings | `../bindings` | cloned | Class/function names, member layout hints, version-specific addresses through 2.2091 |
| zword source | `../zword` | cloned, not yet built | Binary decompilation and cross-reference workflow |
| Silicate `slc` format | `../slc` | cloned | Replay/input format reference |
| Rust `slc` implementation | `../slc_oxide` | cloned | Replay parsing reference |
| Halogen | `../halogen` | cloned | Rust Broma parsing reference |
| GMD-API | `../GMD-API` | cloned | Container behavior for `.gmd`, `.lvl`, `.gmd2` |
| gdlib | `../gdlib` | cloned | Rust level/savefile parsing reference and object property tables |
| gd-level-viewer | `../gd-level-viewer` | cloned | Level parsing/rendering reference; contains `gdsim.js` machine-translated executable behavior |
| gdfile_converter | `../gdfile_converter` | cloned | Container format notes and conversion behavior |

## Important availability findings

- Silicate's official site states that Silicate is no longer source-available as of 2026-10-25. The mission assumption that Silicate source is directly available must therefore be treated as blocked unless a lawful source archive is supplied.
- No Geometry Dash executable was present anywhere under `/home/ubuntu` at initial reconnaissance.
- No `.gmd`, `.gdlvl`, `.gmd2` or `.lvl` fixture was present anywhere under `/home/ubuntu` at initial reconnaissance.
- The user directed work to use only this VM, so the Windows game installation must not be accessed through local-machine tooling.

## Evidence extracted so far

### Container formats

Verified from GMD-API and converter documentation:

- `.gmd` is normally plain XML using GD's shortened plist tags.
- `.lvl` is compressed plist data.
- `.gmd2` is a ZIP package containing `level.data`, optional `level.meta`, and optionally a song.
- `.gdlvl` is the official newer export format: URL-safe base64 of gzip-compressed plist XML.
- Embedded level data in `k4` is base64-encoded compressed data and decodes to the semicolon-separated object string.
- Historical files may use gzip, zlib or raw deflate compression. Auto-detection is required.

Confidence: high for container structure; real-file regression coverage is still missing.

### Object string structure

Verified from GMD-API, gdlib and gd-level-viewer:

- Decoded level data is `<header>;<object>;<object>...`.
- Header fields are comma-separated alternating keys and values.
- Object properties are comma-separated alternating keys and values.
- Object order is significant and must be preserved.
- Unknown keys/properties must be preserved.

Confidence: high.

### Simulation timing

Evidence from `gd-level-viewer/gdsim.js` comments and wrapper logic:

- Its translated executable wrapper describes one physics step as `1/240 s`.
- It passes `dtF = 0.25` in the game's `1/60 s` units.
- Camera update is separated from fixed physics stepping.

Confidence: medium. This is evidence from a machine translation of executable behavior, but it has not yet been independently verified against a Geometry Dash 2.2 binary in this session.

### Physics executable translation

`gd-level-viewer/gdsim.js` contains a large machine translation of Geometry Dash executable routines, including player update, collision, object activation, camera routines and memory-layout offsets. This is currently the richest local behavioral oracle.

Cautions:

- The translation's provenance and exact game version must be established before treating it as canonical 2.2 evidence.
- It must not be copied wholesale into the Rust implementation.
- It can guide targeted hypotheses, constants, state layout and update ordering, each of which must be validated independently.

### Circular hazard collision

GDPlayer's decompilation of `GJBaseGameLayer::objectIntersectsCircle` shows an intentionally imperfect test: the object circle center may be inside the player rectangle, or the circle may intersect any player rectangle corner. It is not a complete closest-point rectangle/circle intersection. Oracle sawblade probes independently reproduced the resulting non-monotonic horizontal death distances. Object radius data uses either an explicit object radius scaled by maximum object scale or a radius share multiplied by authored object width.

Confidence: medium-high for the oracle's behavior; direct 2.2 binary verification remains pending.

### Speed table and wave scaling

- Speed coefficients 0.7, 0.9, 1.1, 1.3 and 1.6 produce effective horizontal speeds of approximately 251.160078, 311.580105, 387.420130, 468.000126 and 576.000195 units/s in the translated executable. The minute excess over nominal values is floating-point calibration and is preserved for horizontal motion.
- Wave vertical velocity instead uses exact nominal table values 4.186, 5.193, 6.457, 7.8 and 9.6 units per 60 Hz frame. Actual wave positional displacement is diagonal with horizontal motion, so GDRust separates the reported vertical velocity table value from the position-integration magnitude.
- Ball flip impulse scales by speed table as 3.1860001266, 3.3540001333, 3.4260001361, 3.3690001339 and 3.3690001339 units/frame. Robot sustained jump impulse is exactly half the cube jump table (5.31, 5.59, 5.71, 5.615, 5.615), while its fall gravity table is 0.76, 0.776, 0.776, 0.78 and 0.78 units/frame. Ship, UFO, spider and swing vertical movement showed no speed-table dependence in initial input probes.

### Cross-mode jump pads

- Decompilation of `GJBaseGameLayer::getBumpMod` and `PlayerObject::propellPlayer` explains the apparently irregular cross-mode impulse table. Base pad power is multiplied by 16; pink uses mode coefficients 0.35 for ship, 0.4 for UFO, 0.7 for ball/spider and 0.65 otherwise; red uses 0.63 for ship, 0.6 for UFO and 1.25 otherwise; gravity pads use 0.8 before the gravity flip halves the result. Ball, spider and swing then scale pad velocity by 0.6, and non-normal player scale applies an additional 0.8 factor. Mini cube impulses are therefore 12.8 yellow, 8.32 pink, 5.12 gravity and 16 red.
- Pad boost persistence is geometric rather than a fixed mode-independent timer: while the player remains inside the pad hitbox, non-gravity pads repeatedly restore their impulse. This replaces the earlier fixed-tick cube approximation and exactly preserves the existing 240-tick cube pad traces. Different mode hitbox sizes, vertical movement rates and pad heights therefore produce different boost durations. Wave does not convert pad vertical velocity into positional motion, so it remains on the floor while its reported boost velocity persists until horizontal hitbox exit.
- Yellow pads have an additional flying-mode quirk in ship, UFO, wave and swing: while the yellow boost overlap persists, mode gravity/terminal clamping is suppressed and positional vertical motion uses a velocity magnitude capped at 8 even when reported velocity is higher. When the overlap ends, the reported velocity is clamped back to magnitude 8 after that tick's movement.
- Robot and swing terminal velocity is directional rather than a symmetric magnitude clamp. Positive launch velocity can exceed the falling terminal value; gravity only clamps velocity in the direction of gravitational fall.
- Mini size conversion can detach the cube from the floor on the following tick because the mini floor-center collision position is 6 units lower; held jump input is processed before that separation. The combined rule set matches all 28 no-input oracle cases (seven non-cube modes times yellow/pink/gravity/red pads), with x and reported vertical velocity within 1e-6 and accumulated y position within 5e-5.

### Follow-camera deadzone

- The horizontal camera-left position after each 240 Hz step is `playerX + 75 - viewportWidth / 2`; at the reference 569.6-unit-wide viewport this is the exact oracle offset.
- Vertical camera movement is stateful rather than a direct function of player height. Once the player is more than 226 units above camera y, the camera moves up to `playerY - 226`. In ship, UFO, wave, spider and swing modes, crossing below a 94-unit lower deadzone similarly moves the camera to `playerY - 94`.
- Cube, ball and robot instead reattach to the ground camera at y=0 while normally grounded, but still use the upper deadzone when inverted or launched high enough. This simple stateful rule matches every existing empty-level mode/input oracle trace within 1e-4.
- Camera easing, manual camera-trigger camera-motion integration, rotation, free mode, mode-specific grid behavior and section-dependent bounds remain separate unimplemented systems.

### Inverted-gravity mode movement and swing input

- Ship gravity inversion reverses thrust and gravity signs but preserves asymmetric acceleration thresholds. In the validated upside-down input pattern, free upward acceleration uses 0.103 below approximately 1.95 velocity and 0.069 above it, while held downward thrust uses 0.108 only at positive velocities at or above 1.9 and 0.086 otherwise. Terminal magnitudes invert to +6.4 free and -8.0 thrust.
- UFO gravity inversion mirrors jump impulse direction and uses gravity-sign-dependent acceleration/terminal velocity. An upside-down UFO hitting the floor while moving downward has vertical velocity reset to zero without becoming grounded because gravity immediately pulls it upward again.
- Swing-copter input is not a continuous thrust control: each fresh press toggles the player's `upsideDown` gravity state and multiplies current vertical velocity by 0.8. Release does not restore the prior direction. This corrects the earlier oversimplified held-input model while preserving the original empty-level hold trace.
- Robot inverted gravity uses the same speed-dependent gravity magnitude with opposite sign and reaches the inverted terminal velocity 15 in long open-space probes.

### Green gravity modulator

Object 2926 overlaps the player for multiple physics ticks and toggles gravity on each overlapping tick rather than latching once. `PlayerObject::flipGravity` halves vertical velocity when gravity changes. The oracle consequently oscillates gravity state every tick and converges toward small alternating vertical velocities. Residual sub-0.0003 accumulated position error remains under investigation and is likely floating-point/update-ordering related.

Confidence: medium for oracle behavior; direct 2.2 binary verification remains pending.

## Open research questions

1. Which exact Geometry Dash build generated `gdsim.js`, and does it match 2.2091?
2. How are speed portal object activations ordered relative to mode changes and collisions? The speed-table coefficients themselves are now identified as 0.7, 0.9, 1.1, 1.3 and 1.6.
3. What is the exact input sampling and ordering relative to physics substeps?
4. Which state variables use `f32`, `f64` or integer fixed-point-like behavior?
5. How does the original game order object activation, collision and trigger execution within a step?
6. How do 2.2 camera triggers interact with easing, zoom, rotation, edge limits and platformer mode?
7. Which behavior changed between 2.2 subversions, especially 2.200 through 2.2091?

## Reverse-engineering workflow plan

1. Build zword on the VM.
2. Establish a binary import directory outside Git for licensed executables if supplied through VM-side attachments or files.
3. Map function names/addresses from Geode bindings into zword queries.
4. Record each conclusion with evidence, confidence and version scope.
5. Validate conclusions through executable comparison where possible; otherwise mark them as inferred.


### Spider interaction objects

- `sim.playerRect()` reports a 27x27 outer rectangle for normal spider gameplay, unlike the cube's 30x30 rectangle. This difference exactly explains the observed spider-pad activation tick when using the authored 30x30 pad object rectangle; no unexplained pad-width shrink is needed.
- Object 3005 (type44) is the spider pad. In an isolated normal-gravity floor probe it activates without input, toggles gravity upside-down, moves the player directly to the section ceiling center and sets vertical velocity to +1 on the activation tick. The oracle marks the activation tick airborne, then grounded on the following tick while vertical velocity continues increasing by 0.129 per tick.
- Object 3004 (type43) is the spider orb. Its authored hitbox scale is 1.2x1.2 (36x36 at base size). In an airborne probe after a cube jump and spider portal, a fresh press while overlapping it toggles gravity and teleports to the section ceiling with the same +1 vertical velocity.
- Oracle input probes must use `sim.push()`/`sim.release()` around fixed `sim.step(0.25)` calls. The step argument is timestep, not input state; treating it as input produces invalid spider probes.
- Reverse-gravity/ceiling-mounted spider pad behavior has not yet been validated; simple upside-down placement probes did not activate and may require correct orientation semantics.

### Mini non-cube jump rings and floor contact

- Mini scaling multiplies ordinary non-cube ring impulses by 0.8 as in cube gameplay. Oracle integration impulses include ball/spider yellow/green 6.260, ball pink 4.821, spider pink 4.508, ball/spider gravity 2.505, ball/spider red 8.389, robot yellow 8.05 and robot red 11.448. Black impulses remain unscaled: 15 for ball/robot and 16.5 for spider.
- Mini floor contact is geometrically scale-dependent. Ball/robot mini floor center is 99 rather than 105, and spider mini floor center is 98.1 rather than 103.5. The spider black-ring trace confirms the corresponding mini ceiling center 351.9 after the buffered spider teleport.
- The first 55 ticks of all 18 mini ball/robot/spider ring cases are oracle-validated. Later green-ring traces expose a wrong-orientation mini ground-contact hysteresis in which `onGround` remains true while the player rises for more than a dozen ticks; that stateful contact behavior is not yet implemented and is deliberately not claimed.

### Ball and spider jump rings

- Airborne presses are the correct oracle probe shape for ball and spider rings: a grounded press is consumed by the normal mode action, while an airborne press cannot trigger that action and therefore activates an overlapping ordinary ring.
- Ball and spider both expose a 0.7 post-multiplier in `PlayerObject::ringJump`, but their type coefficients are separate. Their validated normal-speed integration impulses are yellow/green 7.826, gravity 3.131 and red 10.486. Ball pink is 6.026 while spider pink is 5.635.
- Spider black rings use magnitude 16.5 rather than 15; the following tick is clamped back to the directional 15 terminal velocity. Unlike ball/robot activation, the spider ring activation does not consume the underlying spider input: the black-ring oracle lands while still held and then performs the buffered spider teleport.
- Ball and spider physically clamp at both floor and ceiling regardless of gravity orientation. A surface matching gravity becomes grounded without necessarily zeroing horizontal-contact velocity state, while the wrong-orientation surface clamps position and zeroes vertical velocity without grounding. These quirks are required by the green/black ring traces.
- Ball/robot ring activation suppresses the normal mode action until release; this prevents black-orb floor contact from immediately retriggering a jump or ball flip while the same press remains held.

### Robot jump rings

- Ordinary rings do activate in robot gameplay, but probe design must avoid the input being consumed by a normal grounded robot jump. The validated setup uses an initial jump, release, then a second airborne press while overlapping the ring.
- Robot-specific impulses match `PlayerObject::ringJump`: yellow is 10.062 (0.9x the base 11.18) and red is 14.31 (1.28x base). Pink, gravity, green and black retain the cube impulses in normal-scale isolated probes.
- Ring activation consumes the press for normal robot jumping until release. Without that suppression, black-orb probes incorrectly jump again immediately after landing while the same input remains held.
- Upside-down robots that fall onto the normal floor clamp to the floor and zero velocity but do not become grounded; positive reverse gravity then separates them again. This is required by the green-ring oracle trace.

### Mini jump-orb scaling

- After a mini-size portal, ordinary cube orb impulses shrink: yellow/green 8.944, pink 6.44 and red 12.343 in the translated executable oracle. Gravity-ring post-flip output is 3.5775 on the activation tick but subsequent integration is consistent with an internal 3.577 velocity; this sub-6e-4 rounding/ordering discrepancy is documented rather than hidden by coordinate correction.
- Black orb terminal downward impulse remains magnitude 15 rather than scaling with mini size in the isolated probe.
- The six 140-tick `cube_mini_rings.json` cases also validate that orb activation still occurs on first overlap while input is already held after size conversion.

### Inverted solid underside contact

- An upside-down cube landing on the underside of an unrotated rectangular solid snaps its center to `solid.bottom - player radius`, zeroes vertical velocity and reports grounded. The first 138 ticks of `cube_upside_solid_landing.json` match exactly, including horizontal edge contact.
- After the player moves beyond the solid edge, gravity movement resumes immediately, but the reported `onGround` flag remains true for several additional ticks. This demonstrates that physical support and the exposed ground flag are separate state in the original engine.
- Edge behavior is orientation-sensitive rather than a single universal coyote timer. In the normal-gravity top-surface probe, movement and the exposed `onGround` flag end immediately at horizontal separation, but a press on the first separated tick still jumps because input is evaluated against the prior tick's grounded state; the next tick cannot jump. `cube_top_edge_input.json` validates ticks 161/162 as the exact boundary.
- Inverted underside contact has longer gameplay-significant hysteresis: a press at tick 148 still jumps after leaving the probe block edge, while tick 149 does not. GDRust models this as a ten-tick inverted cube ground latch while using separate physical support state for gravity and movement. `cube_edge_coyote.json` validates both boundary cases over 180 ticks.
- Leading-edge landing is extremely permissive: a block centered at x178 can be landed on from a tiny horizontal overlap, while moving the block to x180 turns the same trajectory into lethal side contact. `cube_block_edges.json` validates both outcomes.
- Similar wrong-orientation hysteresis appears in mini ball/spider floor traces, but cross-mode timing and semantics are not yet generalized.

### Color and pulse trigger reconstruction

- Color trigger `id899` uses target channel prop23 (with absent/zero/one resolving to channel 1), RGB props7–9, opacity gate prop36 plus opacity prop35, blend flag prop17, copy id prop50 and copy-opacity flag prop60. Trigger activation rewrites blending immediately and either replaces or linearly tweens the channel override over duration prop10; unlike object tweens, reconstructed ColorAction stepping ignores the easing selector. Copy actions fade toward the source channel's live color. Copy channels additionally support HSV adjustment strings in key10 of their kS38 entries, using additive hue and multiplicative/additive saturation/value transforms. Trigger prop49 carries trigger HSV data; color triggers can target player color1/2 through props15/16, using level channel1005/1006 definitions when present and reconstructed GD default player colors green `[175,255,0]` and cyan `[0,255,255]` otherwise. Rendered player icons now consume those channels instead of hardcoded icon colors.
- Player/camera-lock move behavior uses flags58/59 for player axes and141/142 for camera axes, with per-axis modifiers143/144 (zero behaves as one). Player and camera-axis movement are represented as continuous per-tick deltas during the trigger duration once the caller reports camera-center movement to the trigger runtime.

Pulse trigger `id1006` carries target prop51, group/channel selector prop52, RGB props7–9, fade-in/hold/fade-out props45–47 and exclusive flag86. The runtime represents envelope and exclusive replacement semantics. Renderer application now follows the reconstructed `colorForPulseEffect` ordering: channel pulses sequentially lerp resolved channel RGB toward RGB targets or HSV-transformed colors, relative HSV adjustments are progress-scaled, and group pulses apply after object/channel color resolution with main/detail gates. Exact copy-channel/player-color interactions and original visual oracle validation remain open.

### Object visual metadata

- The extracted `docs_ref/gdrweb_objects_full.json` database is substantially more complete than `assets/object.json`: it contains composite sprite definitions for interactive objects such as jump rings, pads, portals and teleport orbs that are absent from the compact database. Entries use `defaultBaseColorChannel`/`defaultDetailColorChannel`, `defaultZLayer`/`defaultZOrder` and sprite `texture`/`colorType`/content-geometry fields. GDRust now ingests both schemas without committing the database itself; exact special-class coloring and child-object hierarchies remain incomplete.

### Collision Block static geometry

- Object type39 currently consists of id1816 Collision Block in the extracted hitbox database. GDPlayer's collision reconstruction treats type39 alongside types0/21 as rectangular colliders; GDRust now imports it as static solid geometry. Dynamic collision-trigger/block-id behavior and oracle validation remain open because the machine oracle marks id1816 as skipped setup data rather than a simple static object.

### Area trigger reconstruction

- Area move/rotate/scale/fade/tint trigger ids3006–3010 and stop trigger3024 use target group prop51, center group71, special reference538, effect id225, length222, offsets220/252, front/back modifiers263/264, deadzone282, easing242/243 and optional outside easing248/249 gated by261. Direction prop262 maps1 horizontal,2 vertical and other values radial; props276 and283 control inside-out and double-arrow behavior.
- Runtime area effects are recomputed every step rather than tweened once: transform strength is `1 - easedProgress`, fade opacity is `to + (from-to) * rawProgress`, scale interpolation is `1 + (targetScale-1) * strength`, and move/rotate add scaled contributions. Stop Area removes active effects by effect id.
- The current implementation represents move/rotate/scale/fade state and player/center-group references. Screen-anchor references use the runtime's reported camera center and half viewport. Tint state is now propagated per object and applied by the renderer after group pulses: RGB tints lerp toward the referenced live channel by raw-distance-scaled strength, while HSV tints use progress-scaled adjustments with main/detail gates. Exact ordering remains oracle-unvalidated.

### Breakable brick collision

- Object type 21 (`id143`, Breakable Brick) behaves as ordinary static solid contact in the validated jump/landing trajectory. The oracle trace matches the type-0 block trajectory exactly through landing and continued contact. Destruction/destruction effects are separate behavior and remain unimplemented.

### Spider pad orientation and inverse gravity

- A new inverse-gravity oracle probe shows that an unrotated spider pad does not blindly toggle gravity. It imposes the pad's target orientation: a normally grounded spider becomes inverse, while an already inverse spider remains inverse. Repeated overlap reactivates the pad each tick, pinning the teleport velocity at 1.0 until the player leaves the pad hitbox; the next tick then exposes normal ceiling ground contact. A separate airborne inverse spider-orb probe confirms the same orientation-imposing behavior for input-activated orbs.
- The same probe validates that ordinary inverse gravity portals halve vertical velocity when flipping gravity rather than zeroing it. Rotated spider pad/orb orientation still cannot be oracle-probed reliably because the object-spec harness does not fully rebuild transformed object state, so rotation handling is decompilation-backed only.

### Trigger runtime reconstruction

- GDPlayer's trigger runtime documents the core activation model: non-spawn, non-touch triggers fire in x-order as the player/camera sweep crosses their x position; prop62 marks spawn-only triggers, prop11 marks proximity/touch triggers, and prop87/104 permits reactivation. Toggle triggers maintain disabled groups that also prevent member triggers from firing.
- Core object properties reconstructed for the initial foundation: move id901 uses target group prop51, delta props28/29, duration prop10, easing prop30 and easing-rate prop85; rotate id1346 uses degrees props68/69, center group prop71 and lock prop70; scale id2067 uses scale props150/151 and center group prop71; alpha id1007 uses opacity prop35 as a group-level opacity mod; toggle id1049 uses activation prop56; spawn id1268 uses delay prop63.
- GDPlayer also reconstructs `GameToolbox::getEasedValue` easing ids 0–18, including GD-specific ease-out power behavior, elastic rate periods, bounce, exponential, sine and back curves. GDRust now implements that table in a standalone trigger runtime. Color, area, lock-move, spawn-order and remaining trigger-to-collision/render coupling remain open; pulse RGB/HSV application is now coupled to rendering but not original-oracle validated.

### Teleport target resolution

- GDPlayer's reconstructed world builder documents the 2.2 teleport-linking rules: id747-style portals keep the player's x axis and target a synthesized marker at `y + prop54`; prop51 group-linked portals resolve through another object carrying that group in prop57/64/67; smooth teleport ids2064/2902 use the member object's full x/y position. Props351–354 control entry-offset preservation, x/y preservation and the gravity mode.
- `teleportPlayer` applies the target position, optionally preserving the player's offset from the portal center, then applies gravity mode 1 normal, 2 inverted or 3 toggle. GDRust implements this as a first decompilation-backed system because `gdsim.js` does not run the level-layer logic that synthesizes teleport marker objects.
- `getPortalTarget` chooses randomly when a target group contains multiple objects. The decompiled algorithm is the MSVC-style LCG `state = state * 214013 + 2531011`, output `(state >> 16) & 0x7fff`, index `floor(count * output / 32767)` with an exact 1.0 output remapped to zero. The layer constructor consumes 2000 values from the initially zeroed global state while filling its random shake table, so gameplay teleport selection starts after those 2000 advances. GDRust reproduces that sequence for physical teleport portals/orbs and teleport triggers, sharing one runtime state between them; exact interaction with other original consumers of the same global state remains a documentation caveat.

### Flying-mode ring factor table

- GDPlayer's annotated `PlayerObject::ringJump` reconstruction provides the missing flying-mode coefficients: yellow and green use the base jump impulse except ship green ×0.7; pink uses ship ×0.37, UFO ×0.42 and otherwise ×0.72; red uses ship ×1.0/1.4 mini, UFO ×1.02/1.36 mini and otherwise ×1.38; swing applies an additional ×0.6 damp. Flying black-orbit magnitudes are 14, or 11.2 for UFO.
- The same reconstruction shows why simultaneous swing input must not also flip gravity when a ring fires: `pushButton` processes the touched-ring array before the mode action. GDRust now restores pre-input swing orientation when a flying ring activates.
- Local x64 harness rectangle/array patches enabled machine-oracle activation traces. `flying_rings.json`, `flying_rings_mini.json`, `flying_rings_repeat.json` and `flying_rings_scaled.json` now validate unrotated ship/UFO/wave/swing behavior, mini coefficients/terminal response, overlapping repeated activation and uniform scale hitboxes. `flying_rings_nonuniform_scaled.json` additionally validates independent vertical scales 0.5/1/2: nine ship probes at vertical offsets -33/+33/+40 and three swing probes at the first-contact negative boundary -33. Those probes establish boundary-inclusive exact edge contact and independently scaled collision height. A first-contact upward-moving ship probe family, `flying_rings_positive_scale_boundary.json`, avoids that contamination and validates exact positive scale boundaries 24/25, 33/34 and 51/52 for vertical scales 0.5/1/2. Those boundaries match centered rectangle sums `18*scale + 15`, including inclusive exact contact. Earlier apparent asymmetric positive-contact activation is therefore a prior-overlap/touched-ring-reset harness artifact, not evidence for asymmetric ring hitboxes. `flying_rings_horizontal_scale_boundary.json` validates the same exact 24/25, 33/34 and 51/52 boundaries independently for horizontal scale. `flying_rings_wave_scale_boundary.json` uses green-ring gravity flips to validate the wave-specific ten-unit outer interaction size at exact scale boundaries 14/15, 23/24 and 41/42. `flying_rings_rotated_scale.json` validates quarter-rotated non-uniform scaling: rotations 90/270 transpose the independently scaled collision axes, matching the static level importer. Arbitrarily rotated and custom rings remain open.

### Mini non-cube movement coefficients

- `*_mini_movement.json` validates empty-level mini movement for all six non-cube, non-wave modes. Mini ship uses acceleration coefficients 0.127/0.101 thrust and 0.122/0.081 gravity with a thrust threshold of 2.0; a grounded fresh press first zeroes velocity. Mini UFO uses impulse 6.648 and gravity coefficients 0.101/0.152, with gravity suppressed on mini activation ticks.
- Mini ball uses flip impulse 2.813. Mini robot uses a 0.8-scaled jump impulse of 4.472 while retaining normal gravity; its held-boost expiry is one tick earlier than the normal-scale implementation because activation itself consumes the first boost tick.
- Mini spider teleports to scale-adjusted floor/ceiling centers (98.1/351.9 in the probe) and uses a 1.129 initial teleport velocity. Mini swing uses 1.5× gravity, scale-adjusted bounds, grounded fresh-press velocity reset and an empirically calibrated airborne direction-change factor. Swing and ship comparisons still carry sub-thousandth floating-point residuals.
- Size conversion into a non-cube mode clears the grounded latch for the following tick. This is required for mini robot/swing initial falling behavior, while cube conversion retains its previously validated deferred-detach behavior.

### Mini wave scale behavior

- In `wave_mini_bounds.json`, mini wave positional vertical movement is doubled even though the reported vertical velocity remains the normal-speed table value `5.193`. Normal wave positional motion is one horizontal-speed frame unit; mini wave moves two units per 240 Hz tick.
- Mini wave floor and ceiling centers are symmetrically inset by four units relative to normal scale: 96 and 384 versus 100 and 380. This corresponds to a ten-unit scale adjustment multiplied by `1 - scale`.
- Once the probe wave first contacts the floor before input, the oracle's exposed `onGround` flag remains true even while the wave rises through midair. GDRust reproduces this sticky flag as an oracle-observed compatibility quirk; whether it is a true gameplay flag or a harness-visible implementation artifact remains unresolved.


### Platformer slope horizontal response

The x64 platformer 30x30 unrotated descending-slope probe shows the same capped-entry vertical oscillation as classic cube movement, plus a distinct horizontal response. While slope engagement persists through the alternating grounded/airborne cadence, ordinary terminal overshoot friction is replaced by a persistent horizontal multiplier of approximately0.9983125 per240 Hz tick. Each grounded slope snap halves horizontal velocity after horizontal movement for that tick, so the pre-collision velocity determines displacement while the halved value is visible in player memory. The first separation from contact applies an additional one-time multiplier of approximately0.9791523 before the persistent drag cadence. These coefficients are empirical. Follow-up scaled probes show that horizontal halving and persistent drag are aspect-dependent: the 60x30 and 60x15 right-moving probes retain ordinary flat-ground horizontal convergence while slope contact continues. Platformer endpoint contact uses an empirical ratio-scaled horizontal slack of one per-tick travel unit scaled by `1 - height/width`, emits ratio-scaled slope-fall velocity on first separation, and does not continue along the post-rectangular edge line. The shallow capped exit has zero cap hysteresis. A 360-tick right-moving probe with jump input pressed during capped oscillation additionally validates buffered slope-landing jump execution: unlike classic cube buffering the platformer jump does not receive the fresh-press gravity correction, upward jumps escape slope collision response, and the steep-slope horizontal drag remains sticky even after leaving the slope and landing on ordinary floor. These facts are validated for the recorded right-moving unrotated descending fixtures only; they must not yet be generalized to other slope orientations, directions or modes.

### Object hitbox metadata oracle validation

Object memory layout in the x64 slice: base hitbox size floats at object+0x2fc/0x300, hitbox multipliers at +0x394/0x398, object type dword at +0x3a0, position at +0x3c8/0x3cc. Extraction across the full object-id range 1-4539 (tools/probe_oracle_hitbox_extraction.js) produced 1,147 non-default hitbox objects; every one matches the embedded metadata table exactly in type and multipliers, and objects absent from the extraction (including id5, oracle-confirmed type-7 decoration despite its block-like appearance, and id15) match the embedded type-7 decoration classification with matching probe behavior (cube passes through id5, dies on id2). The embedded collision metadata is therefore comprehensively oracle-validated rather than merely reference-transcribed. Note: circular hazard radii are covered by a follow-up extraction at object+0x38c (read-traced during hazard collision evaluation); twenty-one saw-family radii were oracle-corrected through it and behaviorally boundary-validated (saw98 dies at level y38, survives y39). The probe also establishes that mode portal id11 uses base25x75 and gravity ring families use 1.2 multipliers, consistent with existing entries.

### Orientation-mismatched slope contact

Constant-drag ascent experiment (negative result): the pinned 0.647 units/frame constant drag was implemented in the platformer controller gated on snap-target ascent detection, with the descent-tuned halving made descent-only. All descent fixtures still pass, but the leftward ascent test diverges at the FIRST contact tick (tick47 x119.3347 vs oracle 119.4288) with an error completely invariant to the drag coefficient — the divergence is geometric first-contact strip-response physics, not velocity drag. The strip-based collision response adjusts horizontal position/velocity at contact in a way the snap model cannot reproduce; porting collidedWithSlopeInternal remains the only viable path. The drag infrastructure is retained but unvalidated.

collidedWithSlopeInternal platformer direction resolution (decomp lines 157104+): for platformer players (byte2336 set), the slope direction interpretation depends on the SIGN of the horizontal velocity double at ARM32 offset +2216 — moving left (negative) keeps the object direction byte936 un flipped with v12=1, moving right flips direction and clears v12; non-platformer players resolve direction from orientation byte1970 instead. This means slope response in platformer mode is velocity-direction-relative, not object-orientation-relative — consistent with the pinned ratio-independent constant drag applying identically to leftward ascent regardless of slope ratio.

Machine-oracle probes with a directly inverted cube (upsideDown byte0x9c7 written after start) establish that meeting an unrotated slope's solid triangle from the wrong side is fatal: rising inverted cubes die on first solid-triangle contact, with death ticks scaling exactly with slope height (level y120/140/150/160/170/180/200 → ticks56/63/66/69/72/75/81). The full matrix matches GDRust's triangle-interior test exactly, simultaneously validating the inverted-gravity empty-level rise trajectory. Upright cubes meeting tall descending slope walls (heights45/60/90) do not die in the oracle: they climb or traverse and finish grounded, so slopes have no classic side-wall death in the validated probe family. Non-cube mode mismatch probes: robot (mode byte0x9c5) rises and dies identically to cube (ly140→66, ly180→79), validating cube-family mismatch death. Direct mode-byte writes for ship/UFO/ball/wave/spider/swing are harness-invalid: mode transition initialization does not re-run, leaving the player boundary-clamped at y75 (vy positive but position frozen), so those probes cannot yet validate or falsify mismatch death for flying modes; portal-driven transitions are required. Portal-inversion contradiction (open): direct byte-write inversion (upsideDown0x9c7 without portal rotation state) kills the rising cube on floor-slope underside contact, and byte-inverted cubes without slopes survive forever, proving the death is slope-caused. However a canonically portal-inverted cube (gravity portal id11 entry, which additionally sets flag bytes0x908/0x980 and rotation state) passes through the same slope underside harmlessly despite definite AABB/triangle overlap; zeroing those flag bytes does not restore death, and copying the rotation-state memory region into the byte scenario does not remove it. Two readings: (a) the byte-inverted state is non-canonical and real gameplay inversion never dies on mismatched slopes, or (b) the x64 slice lacks orientation/interior collision machinery for canonical inversion (consistent with the proven absent determineSlopeDirection/rotation handling) and the byte-write death — where collision code provably reads upsideDown and kills — is closer to real 2.2 behavior, which matches gameplay experience that slope interiors are fatal from the wrong side. GDRust currently implements (b): orientation-mismatched solid-triangle contact is fatal. Matched-orientation interior hits remain open.

### Rotated slope oracle limitation (x64 harness)

Dynamic memory-read tracing of the x64 machine slice (patching memory accessors and logging per-tick object reads) establishes that slope collision reads only the object vtable, position, scale, radius, hitbox multipliers, object type (dword0x3a0), orientation byte0x390 and flags0x28e/0x36d/0x3d2 — for both rot0 and rot90 objects, identically. Rotation never reaches collision behavior in the slice: applying rotation through the real machine-code virtual setRot writes only the cocos rotation floats (0x38-0x3f) and byte0x390 (1 for 90/270, 0 for 0/180), and rot90/180/270 trajectories are bit-identical to rot0. Sweeping byte writes across the object and comparing read-sets found no valid/direction gate: no direction field is ever read in surface, embedded or deep-overlap probes. The earlier belief that0x428/0x42c might be the x64 slope fields was circular evidence from a patched harness and is retracted; the original harness's writes at2936/2940 are outside the0x800 object slot and are player-field-confused guesses. `determineSlopeDirection` (win0x19c2c0) is absent from the translated slice, so the direction fields are never computed by machine code either. Rotated-slope oracle validation through this harness is therefore impossible without reconstructing major missing cocos transform/oriented-box machinery.

The ARM decompilation does provide the complete original logic: `determineSlopeDirection` writes valid byte936 and direction dword940 (ARM32 layout) from rotation modulo360 and flip state; `slopeYPos(x)` extrapolates the slope edge line beyond the object rectangle using the uphill flag with a ±4.0 adjustment when byte944 is set; `slopeFloorTop` is true for directions1/3/5/6 and `slopeWallLeft` for2/3/4/6; the player collision routine (decomp line157240+) implements the full oriented response including speed-scaled slide clamping, slope-angle cosine radius (`width/2 / cos(angle)`), deep-overlap escape and the ±4 orientation adjustment. Direction mapping: no-flip rot0/180/90/270 → 0/3/4/5; flipX adds the mirror set (rot180/0/90/270 → 1/2/6/7); flipY mirrors vertically (rot0/180/270/90 → 1/2/6/7); both flips → rot180/0/270/90 → 0/3/4/5. GDRust oriented-slope behavior should be ported from this decompilation and clearly marked decomp-derived until an oracle path exists.

### Static slope collision

- The unmodified local `gdsim.js` oracle was invalid for angle-dependent behavior because the x64 import implementations omitted `atanf` and double `atan2`; missing imports leave `X[0]` unchanged, making `atanf` act as an identity. For a 30x30 slope this produced the false radius `15/cos(1)` instead of `15/cos(atan(1))`. The local research harness is now patched with both imports; GDRust fixtures generated after the patch must not be mixed with pre-patch slope measurements.
- In a 30x30 unrotated id289 descending floor-slope probe, initial overlap snaps the cube center to the capped target `top + player radius` (135 internal for radius 15). Once uncapped, the target is `surfaceY(playerX) + radius / cos(atan(height / width))`; the oracle trajectory matches this formula exactly.
- The capped portion has a real oscillation quirk: one tick snaps to the cap and reports grounded/zero vertical velocity, while the next tick microfalls by one gravity integration step and reports the downhill slope velocity (`speed / 60 * height / width`, 5.193 for normal speed on a 45-degree slope). This is reproduced as original behavior, not smoothed away.
- On downhill exit, slope contact persists beyond the rectangular right edge until approximately `right + radius * cos(slopeAngle)`. The first exit tick reports the downhill slope velocity while the floor clamp positions the cube without grounding; the next tick grounds normally. GDRust currently implements only this oracle-covered unrotated descending floor-slope/no-input case; rotated, ceiling and non-cube slope behavior remain open. A 60x30 wide-slope probe validates the same uncapped slope-following formula, but its capped-entry oscillation has a wider airborne cadence and its endpoint threshold differs from the 45-degree case; those details are not yet implemented or claimed. A press begun one tick before a capped-slope snap is still treated as a fresh jump when the snap grounds the cube; GDRust reproduces this as slope-landing input buffering, validated by `cube_slope45_downhill_jump.json`.

### Jump orb input activation

- A yellow jump orb activates on the first tick its collision rectangle overlaps the player if the input is already held; the press does not need to begin inside the orb. In the probe, presses as early as tick1 still activate on first overlap at tick33, while a press released before overlap does not activate.
- `fixtures/traces/cube_ring_contact_order.json` validates the inverse edge for a grounded fresh press: if first contact and the press occur on the same tick, the ordinary cube jump happens and the ring remains inactive for that hold. If contact was registered before the press, the ring activates instead and the normal jump is suppressed. Corrected x64 probes additionally show that an airborne first-contact fresh press can activate the ring after movement because no ordinary grounded jump is available. Fresh prior-contact ordinary rings fire before the tick's gravity integration, so yellow/pink/red activation memory includes one same-tick gravity increment; non-platformer dash rings retain their separate post-movement ordering. Ring effects are ordered before flat-boundary clamping, so a green ring activated on the floor flips gravity but has its downward impulse clamped to zero on the activation tick.
- Activation is single-shot for that held input: continuing to hold does not repeatedly reset vertical velocity on subsequent overlapping ticks. Releasing clears the consumed orb-input state. This consumption does not suppress normal cube jumping after ordinary impulse orbs: the continuous-hold oracle jumps again immediately after landing, with the first post-landing jump using the already-held impulse 11.18 rather than the fresh-press 10.964 sequence. Dash-orb activation is different: the dash-stop oracle remains grounded while the same input is still held, so dash activation consumes the input for cube jumping until release.

### Toggle orb input consumption

`fixtures/traces/cube_toggle_orb_input.json` places toggle orb1594 on the cube path, touches it before a grounded press, then presses at tick60. The oracle activates the custom ring before cube movement through the touched-ring/`pushButton` path. Activation does not suppress the ordinary cube jump, but it consumes the fresh-press bit: the first jump uses the already-held impulse11.18 rather than the fresh-press10.964 sequence. GDRust now reproduces that ordering and impulse while preserving contact-triggered activation for input that is already held when overlap begins.

### Dash ring custom properties

Decompiled `DashRingObject::customObjectSetup` and its save-string path establish the 2.2 editor keys: 586 is Speed, 588 is End Boost, 590 is Max Duration, 587 is Allow Collide and 589 is Stop Slide. `startDashing` stores the source ring, stops rotation and computes a rotation-dependent dash slope for non-platformer players; platformer players instead use the ring rotation and Speed to construct a dash force vector. `stopDashing` applies End Boost as player force and invokes player-command 543 when Stop Slide is set.

`fixtures/traces/platformer_dash_modes.json` and `fixtures/traces/platformer_dash_modes_rotated.json` extend horizontal and -45-degree platformer dash validation across all eight modes. The same force displacement, release friction and mode-independent horizontal memory match the x64 oracle; spider/ball input is consumed, swing gravity input is not, ship/UFO can remain floor-grounded during a horizontal dash, and wave vertical displacement follows actual horizontal displacement rather than the non-platformer constant-speed diagonal. The ship's platformer low-gravity increment is0.055 rather than the non-platformer0.069. `fixtures/traces/platformer_dash_custom_modes.json` additionally validates End Boost0.5 and short Max Duration across all eight modes. Duration timing does not count the activation tick; the consumed held ship press leaves the input-held branch active with zero vertical acceleration after expiry, while consumed wave input falls in the unpressed direction and zeroes vertical velocity on normal-gravity floor contact. Other rotated angles, Speed/End Boost0/Stop Slide cross-mode probes and non-cube wall interaction remain cube-only or open. The rotated cross-mode fixture also exposes the original platformer sticky vehicle-ground latch: ship/UFO ground contact acquired before activation remains set even while the dash carries the player upward.

`fixtures/traces/platformer_dash_rings.json` now validates the foundational platformer cube behavior end-to-end. Activation is pre-movement through the touched-ring/`pushButton` path. The force vector is `speed*5.77` along the negative cocos rotation angle (positive rotations point downward), and platformer displacement applies that vector with the original 0.9 movement multiplier. Horizontal and vertical velocity memory remain pinned to the force while input is held; releasing or strict Max Duration expiry multiplies the active force by End Boost before ordinary platformer control/friction resumes. End Boost0 therefore stops immediately, while End Boost0.5/2 scale the post-release velocity. Ordinary dash release uses fixed force-sliding friction; Stop Slide instead reenters the ordinary elapsed friction ramp, which is already saturated in the long-hold probe. Wall probes validate Allow Collide: ordinary dashes report contact on the clamping tick and stop on the following update, while Allow Collide dashes remain active but pinned at the wall with horizontal velocity repeatedly zeroed. The x64 harness stores these custom fields at object offsets1864/1868/1872/1876/1877 and requires direct memory patches because authored custom keys do not propagate there; this is a harness caveat rather than original behavior.

Rotated non-platformer dash behavior required patching the effective x64 rotation input because object-spec rotation propagation is incomplete. With that harness caveat, `fixtures/traces/rotated_dash_rings.json` validates ten ship angles from -135 through 180. The vertical slope is `-sin(rotation) / abs(cos(rotation))`, clamped to ±tan(70°): diagonal angles follow their tangent, vertical-ish angles cap at the 70° slope, angles past 180 reverse vertical sign, and 0/180 remain horizontal. Downward diagonal dashes are clamped by the normal mode floor after the dash displacement.

`fixtures/traces/flying_dash_rings.json` and `fixtures/traces/grounded_dash_rings.json` validate the foundational non-platformer dash state in ship, UFO, wave, swing, ball, robot and spider. While input remains held, vertical velocity is pinned to zero and the mode kernel's ordinary vertical displacement is discarded; on the release tick, gravity or wave direction resumes from zero vertical velocity. Pink dash orb1751 flips gravity at activation, green dash orb1704 does not. Swing input is not consumed by either dash ring: the simultaneous press still flips swing gravity, so green and pink dash orbs end in opposite orientations in the paired probes. Grounded ball/robot/spider activation requires prior-contact registration and fires before movement, matching the same touched-ring/`pushButton` architecture used by flying rings.

### Cube dual-portal activation and exit

- Unlike mirror-portal probes, dual portal id286 and exit portal id287 execute in the machine-translated oracle. Dual activation copies the primary cube into a companion with opposite gravity and inverted vertical velocity. The companion is then stepped once during the activation tick, so its x position is one horizontal step ahead of the primary at the first visible dual sample; the one-step offset remains constant thereafter. `noncube_dual_teleport_orb_input.json` validates the exact first companion step for ship, ball, UFO, wave, robot, spider and swing, including the velocity inversion; wave activates later because its smaller outer rectangle first overlaps the dual portal on tick4.
- While dual play is active, the flat floor/ceiling boundary clamps position without zeroing accumulated vertical velocity. A normally grounded primary accumulates downward velocity while pinned at center y105, and the opposite-gravity companion accumulates upward velocity while pinned at ceiling center y345. Once dual ends, ordinary boundary contact zeroes velocity again.
- Dual exit is player-selective rather than simply preserving the original primary. A portal overlapped only by the primary exits with the primary state. A portal overlapped by the companion exits with the companion state, including position, vertical velocity and upside-down gravity. When both overlap, companion processing wins in the oracle probes.
- Hazard death is shared in the oracle harness: when either the primary or companion intersects a circular saw, the primary state reports dead while both dual players continue their fixed-step motion until an outer reset layer stops them. The companion hazard probe also validates the shared-radius saw calculation (`0.3 * 40 = 12` for id98) against the companion's independent collision pass.
- Mode portals act independently for the two dual players. Positioning a ship portal so only one player overlaps it produces persistent cube/ship divergence. In the same executable probes, entering ship/UFO/wave/swing halves the current vertical velocity after that tick's movement, while entering ball/robot/spider preserves it. This corrects the broader GDPlayer reconstruction comment that every mode portal halves velocity.
- Yellow pads also act independently. An inverse-gravity companion boosted downward by a yellow pad is not clamped by the ordinary floor in dual play. Normal-scale probes instead mark the shared player dead on the first tick the center falls below approximately y102 internal; yellow/red pad phase variants all show the first post-crossing center below that threshold. The exact scale/generalization of this wrong-gravity floor-death plane remains open.
- `cube_dual_portals.json` validates activation, a held-input cube jump during dual play, independent ship transitions, independent mini portals, independent rectangular solids and independent yellow pads, primary/companion circular-hazard death, wrong-gravity floor death, primary-only exit and companion-only exit. Full dual behavior with non-cube mode physics, orb interaction latches and camera behavior remains open.


### UISettings positioning reconstruction

Decompiled `positionUIObjects` scans UISettings object3613 after group data generation. Property51 is the UI target group and property71 supplies the reference main object. Keys385/386 select center/edge anchoring, with0/1 and0/5 using automatic side selection from the object/reference relation; keys387/388 scale offsets by the reconstructed half-screen ratios. Group parents anchor first and propagate the resulting delta to the rest of the group. `addUIObject` removes each object from ordinary sections, so UI-positioned physical objects no longer collide. GDRust reconstructs this startup pass in `sim::ui`, removes those objects from collision, and renders them screen-space above gameplay. Exact original resizing behavior, nested/group edge cases and UI trigger animation remain unvalidated.

### Camera trigger timing reconstruction

`gd-level-viewer`'s trigger timeline implements zoom trigger 1913 property 371, offset trigger 1916 properties 28/29 and rotation trigger 2015 property 68 with the same duration/easing fields as object tweens. Camera values fold sequentially: when a new action starts, it begins from the value the prior action had reached at that instant. Rotation property 70 is additive against the previous rotation target rather than merely adding the degrees to the current visible angle. This semantic is now represented in GDRust's trigger runtime with unit tests, but it is not executable-oracle validated and is not yet coupled to rendering or follow-camera composition. Decompiled `updateZoom` normalizes nonpositive zoom targets to1 and clamps positive targets to0.4–3.0; GDRust now applies that normalization while parsing camera-zoom triggers.


### Dual gravity coupling

Executable probes and decompiled `GJBaseGameLayer::flipGravity` establish that gravity flips are coupled in dual mode when both players have the same mode category for this check. Ship, ball, UFO, robot, spider and swing compare as their own modes; cube and wave both reduce to the basic category. When either player is flipped to a target orientation, the other player is flipped to the opposite orientation if its current orientation differs. This coupling explains why a high normal-gravity portal touched only by an inverted companion also inverted the lower primary in the executable probe. GDRust now implements this coupling for primary and secondary gravity-portal collision; unit coverage exists, but full trace validation and green-toggle latching remain open.

### Mode Camera state

Decompiled `updateCameraMode` always copies free-mode key111 and disable-gridsnap key370 into layer state. Key112 gates copying camera easing key113 and padding key114; easing clamps to1–40, padding to0–1, with defaults10 and0.5. GDRust now reproduces that trigger state transition exactly and couples padding into the follow-camera vertical deadzone. At default0.5 and zoom1 the decompiled padding formula reduces to the oracle-validated 226/94-unit upper/lower deadzones. Free-mode/grid behavior and exact easing motion remain uncoupled.

## Dual multi-mode portal probes

Extended machine-oracle dual probes now cover independent ball, UFO, wave, robot, spider and swing portals in addition to the original ship cases. They validate mode-dependent portal velocity halving in dual and the boundary behavior in which grounded dual players continue accumulating vertical velocity while their position remains clamped. The spider probes exposed that spider vertical integration is not suppressed by the exposed grounded flag: a normal spider starting slightly above its mode-specific floor center falls continuously into 103.5 rather than snapping, while a dual spider entering with large downward velocity clamps there immediately. Grounded mode entry into spider preserves the grounded state, as with cube, ball and robot. Robot is the remaining mode whose ordinary non-dual floor contact zeroes velocity; in dual its gravity integration continues while grounded and floor clamping preserves the accumulated velocity.


## Executable batch-depth reconstruction

`gd-level-viewer` documents the object layer as a set of sprite-sheet batch nodes whose depth is selected by object z layer, executable sprite-sheet kind and whether the object's color channel blends. The reconstructed tables are now ported into `gd_render::zorder`: `ZB_OFFZ` maps executable batch-node offsets to draw depths, `EXE_KIND` maps object ids to sheet kinds, and the row table selects depth ranges by z layer. Main and detail sprites use separate depths; when the primary channel blends and the detail sprite does not, the main sprite is evaluated one z layer higher. Within equal batch depths objects sort by z order and then insertion order. The executable player depth is 59, so static rendering now inserts the player between batch items below and above that boundary. Generated child sprites and non-batch effects remain outside this ordering model.


## Dual gravity-portal probe limitation

Additional inverse-gravity portal probes were generated for primary-only, companion-only and shared placements. Selective placements produced no measurable effect in the translated harness, while the shared placement produced repeated velocity attenuation without changing either player's exposed gravity orientation. This is inconsistent with independent portal semantics and appears to reflect the oracle's shared dual input/state-copying path rather than canonical gameplay. These traces are retained as negative evidence, but GDRust does not yet implement or claim dual gravity-portal behavior from them.


## Mirror-portal activation probes

Contrary to the first negative probes, the translated harness exposes mirror state through `sim.mirrored()`. An orange mirror portal id45 activates when the player's outer rectangle first overlaps it: with a portal centered at x60 and the normal 44×92 hitbox, activation occurs on tick18 at player x23.3685. Horizontal world motion remains positive; mirroring is a screen/layer transform rather than reversed world integration. A following blue portal id46 centered at x110 deactivates mirroring on tick57 at player x74.0003. Because the player still overlaps the orange portal at that point, overlapping portal resolution depends on level object ordering: the later blue portal wins. GDRust now reproduces these state transitions and exposes horizontal screen mirroring in sprite projection.


## Speed-portal activation semantics

The playable `gd-level-viewer` harness explains why physical speed-portal collision probes never activated inside `gdsim.js`: speed portals are not machine-executor collision interactions in that harness. The viewer builds a piecewise speed profile from portal center x positions and calls `sim.setSpeed` when the player's x has crossed the latest portal center. The change is checked before a step using the position left by the previous step, so a crossing during one fixed tick affects movement on the following tick. Duplicate or reordered portals resolve by greatest crossed center x, with later same-x portals replacing earlier ones. GDRust now uses this center-x/profile behavior rather than visual hitbox overlap; the portal hitbox remains preserved only as imported object data.


## Split object rotation keys

Large 2.2 levels use object keys 131 and 132 alongside legacy rotation key6. Viewer reconstruction identifies these as separate x-axis and y-axis angles rather than initial/target rotations: key131 is the x-axis angle when present, otherwise key6 is the x-axis fallback; key132 is the y-axis angle when present, otherwise key6 is the y-axis fallback. Equal angles are ordinary rotation, while `132-131` (or the corresponding fallback difference) produces the 2.2 warp/shear transform. GDRust exposes typed accessors, uses the x-axis angle in collision import, and applies the warp matrix in sprite rendering.


## Touch activation semantics

Viewer runtime reconstruction establishes two separate touch systems. Ordinary triggers with property11 are not proximity-activated by their radius: they become eligible only after the player crosses the trigger center x and are fired by a later primary-input press edge. Merely holding input through the crossing does not activate them. Object1595 (Touch Toggle) is separate: once its center x is crossed, input transitions control target group51 according to hold property81 and toggle mode82. Toggle mode0 flips an initially-on state, mode1 forces on, mode2 forces off; hold mode follows input down/up transitions, with mode2 inverted in the reconstructed runtime. Property198 value2 is player-2-only and ignored for the primary player.


## Non-cube slope traversal

Machine-oracle probes now cover the same unrotated 30x30 descending slope for ship, ball, UFO, robot, spider and swing-copter. All six share the cube capped-entry cadence and continuous downhill radius-on-slope contact, but endpoint behavior is mode-specific: robot continues below the empty-level floor like cube for two extra ticks, while the other tested modes transfer back to floor support earlier. Robot also accumulates one gravity step inside the capped airborne cadence even though its ordinary ground controller suppresses vertical integration. These behaviors are implemented only for the validated unrotated descending no-input case; player input, rotated/flipped/ceiling slopes and shallow aspect variants remain unresolved. The wide 60x30 ship variant is oracle-matched through 180 ticks. The shallow 60x15 variant now matches the full 180-tick trace using a four-tick cap cooldown that persists outside the capped region. Once descent is engaged, the original continues evaluating the descending edge line beyond the object rectangle; control transfers back to the floor using an empirical shallow-ratio threshold rather than the steeper-slope one-unit threshold. Mini-ship 30x30 traversal matches for 160 ticks, validating scale-dependent slope radius and floor-center behavior in this probe. Wave dies on the first strict rectangular overlap in the validated probe, matching tick 62 exactly.

## Flying touched-ring ordering

Decompilation reconstruction establishes that ring collision registration and flying activation are separate. `playerTouchedRing` adds the ring object to the player touched-ring array on every collision pass; flying-mode `pushButton` then iterates that array and invokes `ringJump`, while nonflying modes activate immediately from collision. Before each collision pass the layer resets the touched-ring array to the current-frame contact set. Consequently a press that only becomes visible on the same fixed tick as first contact is too early for flying activation; overlap must already have been registered by a prior update. The fixed-step runtime models this as a per-ring prior-overlap latch. This ordering is reconstruction-backed and unit-tested, but the translated executable harness has not yet produced direct flying-ring activation for oracle validation.

## Collision interaction triggers

Viewer runtime reconstruction defines the 2.2 collision interaction objects precisely enough for a first executable model. Collision block1816 belongs to the collision id stored in key80; its interaction rectangle is centered on the object, with half extents `15*abs(scale_x)` and `15*abs(scale_y)`, where scale combines uniform key32 with per-axis keys128/129. Continuous collision trigger1815 becomes eligible after its center x is crossed, compares block id key80 against either the player rectangle (keys138/200/201) or block id key95, and activates target group51 only on enter by default or on exit when key93 is set. Instant collision trigger3609 evaluates once when reached and activates key51 on hit or key71 on miss; unlike the continuous trigger, key201 is not a player-collision selector there. Player-touch toggle block3643 activates its group once per physical overlap entry. These rectangles use move offsets but intentionally do not include rotation/scale trigger transforms in the reconstructed viewer implementation.


## Visual player rotation

Viewer/decompilation reconstruction gives exact visual-only rotation update rules per mode. Ship and swing ease toward a velocity-angle clamped to ±70 degrees; UFO uses 35% of a ±60 degree clamp; wave snaps to ±45 degrees or ±63.4 degrees when mini; ball rotates by horizontal distance divided by a 15-unit radius (9 mini); robot/spider ease back to zero; airborne cube rotates 7.5 degrees per 60 Hz frame in the gravity direction and grounded cube eases toward the nearest quarter turn. GDRust now advances this visual rotation independently from collision hitboxes for primary and dual players.


## Camera output coordinate spaces

The machine camera object exposed by the viewer is a bottom-left corner in internal simulation coordinates: `camApply` converts it with `center_x=left+width/2` and `center_y=bottom+height/2-90` only because the editor view uses non-internal level y coordinates. For renderer/simulator internal coordinates the center is `left+width/2`, `bottom+height/2`. GDRust's sprite projection now treats `CameraStateLike.x/y` as that internal view center. A projection regression test covers center placement and positive-y direction; the previous implementation incorrectly treated camera-center offsets as if they were already screen coordinates, shifting every sprite half a viewport left/down.


## Warp sprite transforms

The renderer now applies the 2.2 two-axis object matrix: local x offsets follow the x-axis angle and local y offsets follow the potentially different y-axis angle. This is implemented both for each sprite quad and for child/part center placement. Flip interaction with warped objects and warped collision shapes remain incomplete.


## Bitmap text objects

Viewer reconstruction defines text object914: key31 is base64url UTF-8, the level font is header kA18 (0 uses bigFont, otherwise gjFontNN), lines are centered using each glyph xadvance/xoffset/yoffset, and font atlas pixels are divided by the asset quality factor (2 for HD, 4 for UHD) to produce level-unit dimensions. GDRust rasterizes the composed text into an image and renders it with the object warp/rotation/scale/color transform.


## Rotate and scale trigger transforms

Viewer reconstruction combines group move offsets first, scales object centers about the configured center object, then rotates them clockwise about the center. Lock object rotation suppresses the object visual spin but not the orbital position movement. Area rotations use the same visual rotation accumulator; exact independent area-center orbiting remains incomplete.


## Target and direction moves

Move trigger key100 targets the position of group71 relative to center group395 (or the target group itself when no center is provided); key101 filters the resulting axes. Key394 instead normalizes that vector to the distance in key396. Target-player flags138/200 aim at the player. Either mode disables ordinary player/camera locking. Scale keys153/154 invert the corresponding axis scale factors. GDRust recomputes target/center vectors every simulation step for timed tweens, using the reconstructed remaining-vector chase for target mode and eased progress increments for direction mode.


## Follow triggers

Trigger1347 copies the movement of center group71 into target group51 for its duration, scaled by x/y modifiers keys72/73. The runtime tracks the followed group center incrementally, so movement produced by other move/follow effects is propagated.

- Item systems are reconstructed as integer counters plus timer states. Pickup (1817), Count (1611), Instant Count (1811), Item Edit (3619), Item Compare (3620), Time (3614), Time Event (3615), and Time Control (3616) follow the viewer reconstruction; typed points/attempt values are placeholders and timer events are not yet oracle-validated.

- Sequence triggers use key435 group/count pairs with repeat expansion, minimum interval key437, pause reset key438 and end mode key436. Random trigger group selection honors key63 spawn delay. Time Control is object3617 in 2.2 (3616 is accepted as a compatibility alias). Follow Player Y uses keys90/91/105 for speed, delay and max-speed reconstruction.

- Spawn triggers propagate group remaps through nested spawn chains unless reset key581 is set, add explicit key442 remaps, sort spawn-order key115 when key441 is enabled, and process zero-delay spawns on the same tick.

- Stop trigger1616 affects running object tweens whose source trigger belongs to its target group: mode580=0 removes them,1 pauses elapsed time,2 resumes.

- Wide-slope follow-up: capped-entry airborne cadence scales with the slope aspect ratio (one airborne tick for 30x30, two for 60x30), slope-fall velocity is rounded to three decimals, and uncapping has roughly half-a-unit target hysteresis. These reproduce the oracle through tick109, but endpoint exit is still not solved.

### Wide-slope endpoint follow-up

Additional machine-oracle probes varied slope width through x scale factors0.5,0.75,1,1.5 and2 while holding height constant. Exit remains quantized to fixed-step positions, but the effective horizontal egress margin is neither the slope-angle cosine radius nor a constant45-degree diagonal radius alone. A combined constant-radius/previous-x experiment matched the width-60 endpoint but regressed the width-30 oracle by one tick, so it was discarded rather than kept as a hard-coded special case. The correct endpoint rule remains unresolved and must be derived from the decompiled slope collision routine or a denser oracle matrix.

### Arbitrary ring rotation hitboxes

A boundary scan over ship yellow rings with independent scale x0.5/y2 found identical activation cutoffs at rotations0,15,30,45,60,75 and89 degrees: horizontal extent remained the unrotated x-scaled boundary. Exact90-degree rotation transposed the axes as previously validated. A focused oracle fixture at0/45/89/90 degrees and boundary distances24/25/51/52 now confirms that arbitrary non-quarter ring rotation does not expand or rotate the collision rectangle; collision remains axis-aligned with the unrotated authored scale.

### Teleport harness target linkage

The translated executable uses x64 object layouts rather than the 32-bit-layout byte offsets printed by the IDA decompilation. Direct probing found the linked teleport target override pointer at object byte offset 1864 in the harness; writing a loaded object-749 pointer there activates `teleportPlayer` correctly. Object 747's real loader normally synthesizes this object 749 itself from teleport-offset property 54. This harness evidence validates basic linked teleport behavior but does not yet validate group-based unlinked portals or teleport-trigger activation.



Player Control trigger1932 decompilation: keys540–543 map to release jump, release platformer buttons 5/2/3, stop rotation and player command543. The exact player routing truth table is documented below; key541 directional release is now coupled to the reconstructed platformer input latch, while key542 remains unimplemented. Key543 invokes `handlePlayerCommand(543)`, which directly clears vertical boost byte1858 and horizontal platformer boost byte2372; byte2372 is the force/slide latch reconstructed in GDRust, while byte1858 also participates in red/black ring boost behavior. Platformer releases only run when the game-layer platformer flag is active in the original.

Gravity Trigger2066 decompilation: key148 is clamped to 0.1–2.0 and absent/small values become 0.1. Keys138/200 are inverted player-exclusion flags when key201 is false: key138 false applies player1 and key200 false applies player2. When key201 is true, only the player whose crossing activated the trigger receives the multiplier.

Teleport orb oracle method: object 3027 uses the same x64 target-override field at byte 1864 as teleport portals. Corrected object-rectangle harness probes resolve several ordering facts that the older harness obscured. Contact registered before a fresh press activates the orb before player movement, so the activation tick includes one normal horizontal/vertical integration after the teleport. Grounded first-contact fresh presses instead perform the ordinary cube jump and leave the orb inactive for that hold; after release, a later press while still overlapping activates normally. A grounded prior-contact activation does not suppress the ordinary cube jump, but consumes the fresh-press bit, so that jump uses the already-held impulse11.18. Already-held input activates on first contact after movement. `fixtures/traces/cube_teleport_orb.json`, `cube_teleport_orb_grounded.json` and `cube_teleport_orb_first_contact.json` validate these cube cases. `fixtures/traces/teleport_orb_crossmode_pre.json` validates pre-contact activation and subsequent motion across cube, ship, ball, UFO, wave, robot, spider and swing. `cube_teleport_orb_repeat.json` validates repeated activation while remaining overlapped, and `teleport_orb_firstcontact_modes.json` validates cross-mode ordering/input suppression. `teleport_orb_hitbox_boundaries.json` validates the logical 30x30 object size with1.2 hitbox multiplier: exact edge contact at ±33 units activates for a normal-size cube, ±51 at scale2, and the ship's positive horizontal boundary is33 while33.5 does not activate; contact is boundary-inclusive. The sharper positive-boundary scan also shows that ship first contact occurring only after the fresh-press movement does not activate, while the spider cross-mode probe requires its smaller outer rectangle and post-movement first-contact path. Negative horizontal boundary scans remain contaminated by the harness touched-contact reset artifact, and independent dual cube player1/player2 routing is oracle-validated. `fixtures/traces/noncube_dual_teleport_orb_input.json` extends direct player2 fresh prior-contact routing across non-cube modes: ball, robot and spider activate the orb and teleport only the companion, while ship, UFO, wave and swing do not activate it in the secondary post-movement pass. `fixtures/traces/held_noncube_dual_teleport_orb_input.json` validates the same mode split when player2 input is already held from tick20 through contact: ball, robot and spider activate, while ship, UFO, wave and swing do not despite vertically aligned overlap. Those probes use direct per-player mode functions. Fresh-routing cases use an unscaled orb vertically centered on the companion shortly before the press; held-routing cases vertically align unscaled orbs with the held-input companion approach, isolating input routing from scale/hitbox propagation differences.

Smooth teleport key55 is camera easing, not player interpolation. Decompiled `teleportPlayer` sets a 0.5-second layer timer and changes the post-teleport camera-limit threshold from60 to180 units. While that timer is active the camera update uses vertical easing coefficient30; at the canonical240 Hz step this applies `1/120` of the remaining vertical camera error per step. GDRust now implements that timer and interpolation for physical portals/orbs and teleport triggers. Instant-camera key464, snap-ground key510, redirect/static forces and redirect-dash key591 remain unimplemented.


Dual teleport oracle probe: with a dual portal, long ceiling solid and unlinked blue teleport at `(100,15)`, both cube players activate the same teleport independently one tick apart when their rectangles overlap it. A shared portal latch is therefore incorrect. The inverted companion retains `onGround` for nine ticks after teleporting away from its ceiling support, matching the dual ground-grace countdown rather than ordinary immediate airborne state.

`fixtures/traces/cube_dual_teleport_orb_input.json` validates teleport-orb player routing in dual mode. A direct player2 press activates an orb overlapping only the inverted companion and teleports only that companion after player movement; the same-tick player1 press instead performs the primary cube jump and does not route through the companion overlap. The original cube fixture does not distinguish scaled from unscaled vertical collision because the companion is close to the orb center. The later non-cube fixture avoids that ambiguity by vertically centering an unscaled orb on the companion for each mode. GDRust routes secondary orb activation from the independent player2 input state; prior-contact fresh presses activate in the secondary post-movement pass only for cube, ball, robot and spider, while ship/UFO/wave/swing do not activate there. The fixture now validates full74-tick primary and companion x/y/vertical-velocity/ground/gravity traces for direct player2 input across ship, ball, UFO, wave, robot, spider and swing, including teleport activation in ball/robot/spider and ordinary input response without teleport activation in ship/UFO/wave/swing. The held-input companion fixture validates the same routing split when input is continuously held before contact. These traces also validate a dual boundary quirk: while a correct-orientation ship/UFO remains ground-contacted in dual play, its accumulating vertical velocity uses the high gravity response until downward speed1.9 and the low response afterward, unlike the ordinary solo-contact path.

## Flying-mode ring activation oracle

The x64 machine-oracle ring path became probeable after reconstructing the CCArray backing layout used by `pushButton`: the array object's data pointer leads to count/capacity fields and a separate item-array pointer rather than inline items. Unrotated rectangular ring probes then reach `playerTouchedRing`, register contact on a prior collision update, and fire from `pushButton` before player movement. Pressing on the first contact tick is therefore too early; a press after the ring is already in the touched array activates before that tick's motion integration.

Direct post-`ringJump` x64 velocity probes establish the effective normal-size flying-mode impulses: ship yellow11.18, pink4.137, gravity4.472, green-7.826, black-14 and red11.18; UFO yellow11.18, pink4.696, gravity4.472, green-11.18, black-11.2 and red11.404; wave yellow11.18, pink8.05, gravity4.472, green-11.18, black-14 and red15.428; swing yellow6.708, pink4.83, gravity2.683, green-6.708, black-14 and red9.257. The corresponding effective mini impulses are ship yellow8.944, pink3.309, gravity3.578, green-6.261, black-14 and red12.522; UFO yellow8.944, pink3.756, gravity3.578, green-8.944, black-11.2 and red12.164; wave yellow8.944, pink6.44, gravity3.578, green-8.944, black-14 and red12.343; swing yellow5.366, pink3.864, gravity2.147, green-5.366, black-14 and red7.405. Raw memory probes can expose half-thousandth artifacts from the original integer/fraction velocity encoding, so end-to-end activation traces are the canonical evidence for these thousandth-scale effective values. Gravity rings therefore use net factor0.4 rather than the intuitive0.8, black rings are not mini-scaled, and red rings use mode-specific mini factors rather than uniform0.8 scaling. Negative signs here are the observed normal-gravity downward orientation; GDRust stores magnitudes and applies orientation/gravity rules separately.

`fixtures/traces/cube_ring_speeds.json` isolates speed-portal scaling for normal-size cube rings. Already-held input activates a first-contact ring after movement at tick30, avoiding normal-jump and pre-movement ordering contamination. Yellow/green impulses equal the speed-dependent base jump velocity (10.62, 11.18, 11.42, 11.23 and 11.23); pink uses factor0.72, gravity0.4 and red1.38, rounded to thousandths. Black remains a speed-independent magnitude15. `fixtures/traces/robot_ring_speeds.json` validates the same thousandth-rounded type-factor model for normal-size robot rings, with robot-specific yellow factor0.9 and red factor1.28. Its black-ring traces also validate the robot ordering distinction: held first-contact activation occurs after the clamping point and permits one reversing gravity integration beyond magnitude15, while fresh prior-contact activation in `robot_rings.json` is clamped immediately. `fixtures/traces/cube_mini_ring_speeds.json` validates broad mini-cube scaling for yellow, pink, green and red rings using mini factor0.8 inside the type impulse before thousandth encoding; fixed-point boundary values can still differ by one thousandth, red slow is therefore validated through activation rather than its accumulated tail, and mini gravity retains a distinct half-thousandth activation-memory residual that remains unresolved. Wave remains the cross-speed exception because wave movement overwrites ordinary impulse-ring velocity in the current probe family. `fixtures/traces/cube_black_clamp_order.json` resolves the black-cube terminal-clamp ordering: when black activation reverses vertical motion, one gravity integration may exceed magnitude15 before clamping resumes; when the player is already moving in the black impulse direction, the magnitude15 clamp applies immediately. This direction-dependent grace is now implemented and validated for already-held first contact, fresh prior contact and airborne fresh first contact.

`fixtures/traces/flying_rings.json` and `fixtures/traces/flying_rings_mini.json` each cover all six ordinary ring types in ship, UFO, wave and swing for 50 fixed steps with a fresh press at tick30 and release at tick38. Validated interactions include: ordinary normal-size UFO rings are clamped to ±8 once after gravity integration, while the mini probe impulse below the scale-dependent UFO ceiling is not clamped to the normal-size value; mini ship thrust/gravity terminal velocities are9.412/7.529 rather than8/6.4; ring activation consumes the simultaneous discrete UFO/swing press without making the next held tick look like a new press; red ship boosts bypass ordinary thrust clamping and decay through gravity rather than ship thrust; black overspeed launches bypass the normal swing/UFO terminal clamp and can pass magnitude15; ship black overspeed is restored toward terminal velocity by the input/gravity response rather than being hard-clamped; wave floor contact is strict-crossing rather than exact-equality contact; inverted-gravity wave input pinned at the floor zeroes vertical velocity without grounding; and black ring activation preserves the pre-existing wave ground latch, unlike ordinary rings. Wave non-gravity impulses are behaviorally inert: `fixtures/traces/wave_ring_velocity_overwrite.json` proves yellow, black and red traces exactly match a no-ring baseline despite activation, because wave movement overwrites vertical velocity before displacement; green/gravity rings remain observable through gravity orientation. `fixtures/traces/flying_rings_repeat.json` validates repeated activation for all six ring types across ship, UFO, wave and swing when input is released and pressed again while the player remains overlapping the ring: activation is again pre-movement and uses the same coefficients rather than a one-shot-per-level-object latch. Non-unit scaled, rotated/flipped and custom ring activation remain open. A longer-delayed black-ring probe can appear to reactivate after the player has left the ring because the local harness does not faithfully implement the original `resetTouchedRings(false)` collision-log cleanup. Decompilation shows that cleanup retains rings collision-registered during the previous frame but removes them after exit, so remote post-exit activation in that harness is an artifact and is not reproduced. Repeated overlapping activation is validated. `fixtures/traces/flying_rings_scaled.json` additionally validates uniform ring hitbox scaling for ship and swing: a center-forward ring scaled to0.5 has not yet been collision-registered when the press occurs and therefore does not activate, while scale1 and scale2 rings activate with unchanged impulse magnitudes.

## Platformer executable layout and input probes

ARM structure offsets do not apply to the x64 translated executable. Oracle probing against the generated x64 image established: platformer horizontal velocity double2816, holding-right byte2824, holding-left byte2825, direction-priority byte2826, and platformer-mode byte2936. `pushButton`/`releaseButton` are x64 functions at5202432/5203136. Corrected probes show flat-ground right acceleration of0.1125 velocity units per240 Hz tick (0.45 per60 Hz frame), an oracle release-friction ramp, and latest-still-held directional priority with fallback to the other held direction. These facts back the platformer movement implementation. Flat-ground same/opposite-direction acceleration, terminal overshoot oscillation, release friction and simple rectangular wall stopping are oracle-matched; sliding, moving/rotated walls, slopes and non-cube collision/object interactions remain unresolved. A direct oracle probe confirms flat-ground directional acceleration and velocity are identical across cube, ship, ball, UFO, wave, robot, spider and swing. Object property137 is ice; in the x64 executable object memory it is byte1305, while the player’s active ice flag is byte2864. Object-backed probes validate one-fifth acceleration and effective ice friction coefficient0.027 per60 Hz frame.

A focused elevated-platform probe establishes two additional platformer collision facts. Horizontal support uses a 25-unit-wide player rectangle rather than the 30-unit interaction rectangle: support is present at center x87.482 and absent at x88.786 when the supporting edge is x75. After separation the player continues to fall normally, yet `onGround`/jump availability remains true for twelve240 Hz ticks (three60 Hz frames): presses through the twelfth tick produce the ordinary11.18 jump impulse, while the thirteenth tick neither jumps nor retains the latch. Slope contact clears/suppresses this coyote latch; validated platformer slope traces expose immediate alternating contact state instead. One-tick jump presses released before landing do not buffer a later jump in the same probe family.

## Player Control trigger routing

Executable `activatePlayerControlTrigger` routing is not a simple mutually exclusive player selector. Keys 138 and 200 are independently checked: selecting neither or selecting both affects both players; key 138 alone affects player one, and key 200 alone affects player two. GDRust now mirrors this exact truth table for Player Control events. Key541 is implemented through the platformer input latch and key543 now clears the reconstructed horizontal slide latch plus the currently modeled ship red-ring vertical boost latch. Key542 still needs the rotation-state lifecycle.


- Force block x64 layout probe: allocation size1880; authored force key149 is effective at object byte1856 in the translated executable, Relative key528 at byte1868. Flat-ground probes establish horizontal acceleration0.9 force units per 60 Hz frame, friction after force application, one-tick touch/update delay, and sliding-state clearing below0.5 velocity units/frame. Directional probes carry an empirically calibrated effective horizontal factor of0.866025340684 for the validated 90-degree fixture; broader rotation dependence remains unresolved. Held directional input is not suppressed by sliding: it still applies below terminal speed, but sliding friction replaces terminal overshoot friction while active, yielding the oracle's alternating convergence near terminal velocity. Relative probes use the object/player center angle as decompiled. An airborne relative-force trace validates vertical acceleration0.9 force units per 60 Hz frame exactly: force is persistent velocity rather than a temporary impulse and ordinary gravity resumes after overlap ends. A circular force-circle relative-force trace validates center-point radial overlap: the player center is tested directly against radius15 with no player half-extent expansion, and force application stops as soon as the center distance crosses that radius. Decompiled `PlayerObject::touchedObject` caps the accumulated force vector length at9999 before use; GDRust now applies that cap to the combined per-tick force vector. `ForceBlockGameObject::calculateForceToTarget` also establishes nonrelative direction `(90 - rotation) degrees`, with vertically flipped objects rotated an additional180 degrees; that flip coupling is now imported for static and grouped force objects. Relative UseRange probes validate the decompiled interpolation: inside the radius, force varies from MaxForce at the object center toward MinForce at the radius edge.


## Practice checkpoints preserve Time Warp state

LevelRuntime practice snapshots now store the persistent Time Warp multiplier beside player, kernel, camera and trigger-scene state. Restoring the newest checkpoint restores the multiplier active when the checkpoint was placed; a full attempt restart restores the initial value of 1.0. This closes a deterministic-state restoration gap, but it is reconstruction-backed unit behavior rather than executable-oracle validation of the original checkpoint timing.


## Time Warp bounds

Decompiled `GJBaseGameLayer::updateTimeWarp(float)` clamps the persistent multiplier into the inclusive range0.1–2.0 before storing it. Values at exactly1.0 additionally route through a virtual reset path associated with audio/time state. GDRust now clamps key120 values on every Time Warp event; the audio reset path remains outside the represented runtime.


## Platformer end-time reset

`PlayLayer::playPlatformerEndAnimationToPos` calls the Time Warp update path with1.0 before locking players and starting end actions. GDRust therefore resets the persistent time multiplier when an End Trigger begins either instant completion or the one-second pull. The same decompiled path also stops camera-offset tweens while preserving their current values; that camera-tween detail is not yet represented.


## Cube shallow slope exits

Extending the engaged descending edge beyond the rectangular object end also reproduces cube scaled-slope exits. The full 60x22.5 medium-shallow oracle trace matches without an additional endpoint branch, while the 60x15 shallow trace requires an empirical transfer once the extrapolated target falls 3.2 units below the floor center. First separation emits the ratio-scaled slope-fall velocity even when the floor immediately snaps position, matching the oracle airborne tick. This remains validated only for unrotated descending no-input probes at the traced ratios.


## Runtime camera trigger composition

Camera zoom, offset, rotation and shake triggers already advanced reconstruction-backed trigger state, but `LevelRuntime` previously left the canonical camera at zoom1/rotation0 and did not reflect positional effects in its exported camera state. The runtime now synchronizes the trigger camera transform after each fixed step: zoom and rotation are copied into `CameraState`, zoom participates in static/edge-camera viewport constraints, and camera offset plus deterministic shake displacement are applied after those constraints. This is reconstruction-backed integration rather than executable-oracle validation; exact original ordering relative to edge/static cameras and free-mode motion remains open.


## Cube visual rotation speeds

Direct x64 player-memory probes after a normal jump expose the original rotation-speed field as415.3846 degrees/second for normal-size cube and540 degrees/second for mini cube. The value is positive in normal gravity and negative upside down, and did not vary across the five horizontal speed settings in the probe family. This validates the decompiled `runNormalRotation` coefficient path (`180 / 0.43333` normal, `180 / 0.33333` mini) independently of the still-incomplete visual rotation action state machine. Player Control key542 clears this rotation-speed state in the original; GDRust does not yet model the full restart/landing rotation-action lifecycle needed for that trigger effect.


## Grounded non-cube ring ordering resolution

The apparent conflict between older ball/robot/spider ring fixtures and newer contact-order probes was a harness artifact, not two different original behaviors. Re-running the same older scenarios with the corrected x64 object-rectangle harness changes activation-tick movement: fresh presses over already-touched rings fire before ball, robot and spider movement, while first-contact fresh presses perform the ordinary mode action. `fixtures/traces/grounded_ring_contact_order.json` validates this exact ordering for all three grounded modes. The older coefficient fixtures were regenerated with the corrected harness and continue to validate the same ring coefficients under their original airborne/second-press scenarios.

These probes also resolve same-tick gravity after fresh grounded ball/spider actions. Normal-size fresh ball flips end at3.483 velocity units/frame rather than the base3.354 impulse, and normal-size fresh spider teleports end at1.129 rather than1.0, because fresh `pushButton` actions occur before central movement gravity integration. Delayed buffered activation and mini-scale activation instead expose the unadjusted base values3.354/2.813 for ball and1.0/1.129 for spider.


## Ball fixed-point velocity encoding and speed-scaled rings

`fixtures/traces/ball_ring_speeds.json` validates thirty ball cases: six ring types across all five horizontal speeds. Ball impulses follow the original two-stage `setYVelocity`/`ringJump` ordering. The type/scaled impulse is first float-rounded, then thousandth-encoded by splitting integer and fractional parts; only after that encoding is it multiplied by the ball post-factor0.699999988 without a second encoding pass. Ordinary ball gravity additions pass through the same thousandth encoding. The probe family constrains the effective pre-encoding normal-gravity increment to approximately0.1292–0.1294 velocity units per240 Hz tick; GDRust currently uses0.1293. This detail matters because post-multiplied activation memory can retain sub-thousandth artifacts while later additions re-encode it.

The same fixtures resolved a vertical-integration precision detail: displacement uses the combined `dt_frames*0.9` multiplier after that product is rounded to `f32`, rather than multiplying by `dt_frames` and0.9 as separate rounded operations. Ball and spider vertical movement now use that operand ordering. Black ball rings remain validated only through first activation because terminal-clamp/repeated-contact ordering after activation is still unresolved. `fixtures/traces/spider_ring_speeds.json` extends the same fixed-point model to spider: spider uses the shared0.699999988 post-factor but has a distinct pink type coefficient0.72, while yellow/green, gravity and red use1.0,0.4 and1.34. Twenty-five yellow/pink/gravity/green/red cases across all five speeds match end-to-end. The grounded black cases in that fixture instead validate the input-consumption premise negatively: a fresh grounded press performs the ordinary spider teleport before any black-ring activation, so black-ring speed behavior still relies on the separate airborne coefficient fixture.


## Swing fixed-point rings

`fixtures/traces/swing_ring_speeds.json` validates all six ring types across all five speeds in swing mode. Swing uses the same `setYVelocity` thousandth encoding path as ball/spider, then applies its distinct post-factor0.600000024. Its normal-size type coefficients are yellow/green1.0, pink0.72, gravity0.4 and red1.38, matching the mode branches in `PlayerObject::ringJump`; mini impulses use the0.8 pre-encoding scale. Ordinary swing gravity additions also re-encode velocity. Activation rounding boundaries constrain the effective hidden normal-size gravity increment to roughly0.0862–0.0863 per240 Hz tick; GDRust uses0.08625, which also reproduces the mini 1.5× boundary behavior. Swing vertical movement uses the same combined f32 `dt_frames*0.9` multiplier ordering validated in ball/spider.


## Ship and UFO speed-scaled rings

`fixtures/traces/ship_ufo_ring_speeds.json` validates sixty cases: six ring types across all five speeds in both ship and UFO. Their impulses use the same float-rounded plus thousandth-encoded `setYVelocity` path without a ball/swing post-multiplier. Normal-size type coefficients are ship yellow1.0, pink0.37, gravity0.4, green0.7, red1.0 and UFO yellow/green1.0, pink0.42, gravity0.4, red1.02. Mini red rings use the scale-dependent coefficients from `PlayerObject::ringJump`: ship1.4 and UFO1.36 before the common0.8 mini scale. Ship and UFO vertical displacement also use the combined f32 `dt_frames*0.9` multiplier ordering. Yellow impulses are often hidden by the ordinary 8-unit terminal clamp in this probe family, but the clamp interaction itself is part of the validated traces.


## Raw ring jump velocity memory

Direct x64 player-memory scans show that `PlayerObject::ringJump` reads slightly unrounded speed-table jump velocities: slow10.620032, normal11.180031776428223, fast11.420032 and faster/fastest11.230032. Ordinary cube jumping exposes effective thousandth behavior and therefore keeps the existing calibrated values, but ring impulses must use the raw memory values before float rounding and `setYVelocity` encoding. This resolves the previously documented mini-cube red/slow one-thousandth boundary residual: the mini speed sweep is now compared at1e-5 without skipping that case. The same scan confirms the decompiled multiplication order: the type/flip product is rounded to `f32` before the mini0.8 factor is applied in float precision.

## Viewport Geometry (2.2091 visual validation)

Live Geometry Dash 2.2091 Stereo Madness captures establish that gameplay uses a 360-unit-high viewport whose width follows display aspect ratio. At 4:3, the ground surface at world y=90 with camera bottom y=0 lands exactly 75% down the screen, and the default cube follow position is 34.4% across the screen, consistent with a 480-unit-wide viewport and the 75-unit player lead. The machine-oracle harness instead uses the legacy 569.6-unit reference width, so oracle camera fixtures remain valid for camera arithmetic but do not define the output aspect. Vertical deadzone constants are legacy camera tuning values and are not half the viewport height.



## Player particle reconstruction (2.2091 resources/decompilation)

The stock player particle systems are cocos2d `CCParticleSystemQuad` instances parameterized directly by resource plists. `dragEffect.plist` supplies continuous ground dust (angle90±45, speed75±20, gravity y−300, lifespan0.3±0.15, maximum30 particles, additive `GL_SRC_ALPHA, GL_ONE`); `landEffect.plist` is a finite 0.02-second alternating two-system landing burst (maximum10 particles, zero base lifespan with ±0.6 variance, speed150±25, gravity y−500). Player colors are not raw icon colors: `GameToolbox::strongColor` leaves colors with any saturated byte unchanged, otherwise scales all channels by `255/max(channel)`, capped at1.5. The player color-update routine assigns strengthened primary color to drag/land particle start colors. Landing alternates systems 448/449, positions the emitter at `(0,-15*flip*scale)` relative to player center, multiplies angle/gravity by the vertical flip sign, and uses cocos `resetSystem`; continuous cube ground dust uses the executable-derived `(-10*scale,-13*scale)` center offset for upright movement.


## Scaled platformer slope ascent (x64 2.2091/zword)

The former `bw:60` “wide” slope probe was harness-invalid: object templates pass the requested size through `customSetup`, but slope object 289 resets its executable width to30, leaving scale1 and a physical30×30 collision object. Its apparently distinct behavior came only from the longer x170 run-up and therefore faster horizontal velocity. A correctly scaled probe must use object scale `sx:2`; direct object-memory inspection confirms the collision rectangle then becomes60×30.

The corrected60×30 leftward ascent trace resolves the previously supposed nine-unit delayed strip entry. Surface engagement begins at the first snapped contact and the position trace matches the vertical-snap model closely. The missing mechanism was horizontal-terminal scaling: player byte0x9b8 is set even on shallow slope contact while side-contact bytes0xb61/0xb62 remain clear. The x64 horizontal controller at RVA0x4e8310 multiplies terminal horizontal speed by `cosf` of the slope angle when byte0x9b8 is set, byte0x694 is clear and byte0x9c0 is clear. For the60×30 slope the angle is atan(0.5); ordinary0.05 terminal-overshoot friction then reproduces the oracle horizontal velocity exactly. This confirms that slope surface activity and steep side-contact response are separate states.

At capped shallow ascent exit the oracle clears the slope state immediately rather than using the steep slope's twelve-tick microfall latch. It emits a thousandth-quantized upward separation velocity (2.374 in the validated probe) while horizontal motion and position remain exactly continuous. GDRust currently reproduces this validated case with the oracle-pinned coupling `tan(angle)*|vx|*1.02`; the precise binary-side derivation of that coefficient inside the large collision-response routine remains a documented reverse-engineering target, so wall/interior strip response is still not claimed complete.
## Platformer slope release control flow (x64 2.2091)

The x64 horizontal controller does not globally skip friction after executing slope force. Its control flow suppresses the no-input/sliding proportional-friction path when the slope-force branch is active, but the separate terminal-overspeed comparison can still enter friction. A steep-slope left-input-release oracle trace confirms this distinction: release deceleration is exactly the velocity-independent opposing slope force (`0.129375` units/frame per tick for a 30x30 slope) rather than proportional friction, while pre-release capped ascent still requires terminal friction. After the horizontal velocity crosses zero, the oracle performs a one-tick gravity/penetration-recovery sequence before resuming downhill slope force; that sequence is collision-routine strip behavior and remains part of the `collidedWithSlopeInternal` port rather than horizontal-controller logic.

## Canonical slope harness correction (x64 2.2091)

A decisive harness defect was found in the legacy slope probes: `gdsim.js` writes slope
metadata to object+2936/2940, but the real x64 fields are the uphill byte at object+0x440
and the direction dword at object+0x444 (both verified against zword disassembly of the
2.2091 binary and the decompiled `GameObject::determineSlopeDirection`). The misplaced
writes also landed outside the 0x800 object slot. As a result every legacy slope probe ran
with direction 0 and uphill=false, a combination no real object can have: canonical
direction 0 is always uphill=true. Additionally the harness assigns unique id 0 to the
first placed object, which equals the player's initial colliding-slope id and disables the
entire `preSlopeCollision` strip routine through its identity early-out.

Canonical geometry, verified three independent ways (GJ_GameSheet sprite alpha mask,
decompiled `slopeYPos`, and the corrected machine harness): unrotated object 289 is a
triangle whose surface ascends left-to-right. All legacy "unrotated" fixtures therefore
described a horizontally mirrored world geometry that canonically belongs to flipX/rot180
orientations, with strip collision dormant and the crest/interior response partly
noncanonical.

Corrected-harness behavior (metadata patched to the real offsets, slope given a nonzero
unique id via a preceding dummy object):

- Object 289, input right: the player climbs the ascending surface, decelerating through
  terminal-overshoot friction plus the opposing slope force, oscillates across the crest,
  exits and returns to the floor. This is the first genuine ascent validation.
- Object 289, input left (approaching the high side): the player pins against the wall at
  the object edge with zero velocity. Wall pinning is genuine canonical behavior.
- flipX object 289 mirrors both results exactly.
- Canonical x64 memory reads during ascent show both slope-contact side flags raised
  together from the second contact tick (player+0x9b8 and +0x9b9), float+0x5f8 = pi/4 for a
  30x30 slope, byte+0x694 clear. The both-flags state makes the horizontal controller's
  flag-A-priority branch execute the opposing slope force even with input held; the
  resulting steady-state net deceleration is exactly input acceleration minus the
  1.4375-scaled opposing impulse (0.04921875 units/frame at 45 degrees with input held).
- The first five contact ticks additionally apply strong velocity-proportional overspeed
  friction whose exact coefficient interaction (the one-write/two-write friction pattern)
  is still being reconciled against the x64 controller disassembly.

The patched harness lives at `~/oracle/gdsimcanon.js` on the VM (not redistributed).
Canonical probes: `tools/probe_platformer_slope_canonical.js`. Legacy platformer slope
tests are ignored pending canonical regeneration; their fixtures are kept only as
historical artifacts of the defected harness state.

### Canonical ascent horizontal write pattern

Memory-write watch hooks on player+0xB00 during canonical rightward ascent show the x64
horizontal controller writes horizontal velocity twice per tick: the first write follows
input acceleration (plus any terminal-overshoot friction), the second follows the slope
force (plus any second friction application). In steady-state climb both writes are clean
(input acceleration, then exactly the 1.4375-scaled opposing impulse), while the first
five contact ticks include additional proportional friction inside both writes. This
two-write structure — not a single composite friction step — is the exact shape the Rust
controller must reproduce; reconciliation of the overspeed-regime coefficients is the
active work item.

### collidedWithSlopeInternal exact mechanics (ARM transcription + x64 memory verification)

The genuine slope-response routine is now transcribed from the decompilation and pinned
against canonical x64 memory reads:

- `slopeYVelocity = objectHeight * playerSpeed * speedMultiplier / objectWidth` — the
  slope-following vertical climb rate, visible at player+0x940 (per-frame scaling).
- `m_slopeVelocity = min(1.12 / slopeAngleRadians, 1.54) * slopeYVelocity` with sign/flip
  modifiers — visible at player+0x9BC (both shallow and wide probes cap the 1.54 factor:
  1.29825*1.54=1.9993 and 2.5965*1.54=3.9986 exactly).
- The snap target is `slopeYPos(playerX) + playerRadius/cos(slopeAngle)` clamped to
  `[minY, maxY + playerRadius]` for floor slopes; the cap flags (bool_e/bool_f) latch into
  player state (m_unk3e0/m_unk3e1) alongside the stationary-target memory m_unk3d0.
- Engagement tolerance `float_g` is 1.0 on fresh contact and 4.0 while already on the slope
  for uphill travel; fresh contact additionally requires overlap with the object rect
  inset vertically by 1.0.
- Platformer slopes test collision against a player rectangle expanded by 2 horizontally
  and 10 vertically.
- The platformer horizontal halving quirk is confirmed in the transcription: it requires
  |slopeAngleDegrees| > 40, vertical velocity below -5 and positive platformer x velocity.
- The capped-exit launch conversion is located exactly: when the slope-contact byte
  clears, `sub_1404eb830` (the post-collision slope-state update) computes the launch and
  passes it to the thousandth-quantizing `setYVelocity` (sub_1404fe2f0 — confirmed by
  memory-write watch: the launch write PC is 0x4fe2f0, called from 0x4eb830). The
  non-platformer launch is `|slopeVelocity| * max(0.4, timeSinceSlopeStart * 10)` (unity
  after a tenth second). The platformer branch replaces it with
  `sign(slopeVelocity) * |tan(slopeAngle) * horizontalVelocity| * 1.1` (constant
  0x140835288 = 1.100000023841858). Residual identification work: the exact horizontal
  velocity value read at the launch point reproduces oracle launches (1.368 at ratio 0.25,
  2.374 at ratio 0.5) only approximately from tick-boundary velocities, so the precise
  intra-tick timing of the +0xB00 read versus the horizontal controller's writes still
  needs pinning; the launch is also conditionally suppressed when |vx| is small compared
  to a cos(angle)-derived threshold.


## Harness tanf defect and canonical slope regeneration (x64 2.2091)

The machine-oracle harness implements the `tanf` import as `Math.atan` — a copy-paste
defect in the translation, same class as the earlier missing `atanf`. The real binary
calls the genuine `tanf`; patching the canonical harness to `Math.tan` resolved the
longstanding exit-launch contradiction exactly: the platformer slope-exit launch is
`|tan(slopeAngle) * horizontal velocity| * 1.1` narrowed through f32 and
thousandth-quantized, matching both the x64 zword decode and the independent ARM
decompilation (`fabs(tanf(angle) * hvel) * 1.10000002` inside `boostPlayer`). With the
defect active the oracle produced angle-scaled (not tangent-scaled) launches.

The correction affects every slope behavior the oracle produces, not just launches:
canonical regeneration shows materially different engagement timing, snap targets and
descent trajectories. All legacy slope fixtures (platformer and non-platformer descent)
were generated with the defect and are noncanonical; their tests are marked ignored
pending canonical regeneration and revalidation.

Canonical corrected-harness facts established since the fix:

- Fresh uphill platformer contact engages exactly when the snap target reaches the
  player position (the float_g tolerance vanishes through the slopeUphill XOR chain),
  gated horizontally by object-rect overlap; whichever gate binds later controls.
- The snap target line is exactly `ratio*x + intercept` with intercept depending only
  on the slope ratio, not width. The target exceeds the transcribed
  `surface + radius/cos(angle)` by a smooth ratio-dependent excess (0.041 at ratio
  0.25, 0.785 at 0.5, 9.91 at 0.8) whose exact derivation is still open; the engine
  carries an oracle-pinned interpolation table meanwhile.
- Slope-contact side flags player+0x9b8/0x9b9 rise together from the second contact
  tick for every ascending ratio, shallow through steep — not only steep ratios.
- Horizontal ascent response for sub-40-degree angles is a proportional friction
  (exactly vx * 0.01125 per tick) with alternating input application, not the steep
  opposing-force multiplier regime. The input-skip threshold and its angle dependence
  are still being transcribed.
- Steep (ratio 1) first contact jumps the player straight to the cap in a single tick
  and launches immediately after — the pre-slope strip response, still being ported.


## Canonical slope ascent solved end-to-end (corrected harness)

Following the tanf correction, the canonical platformer slope model is now exact for
sub-40-degree floor ascents: both the shallow (60x15, ratio 0.25) and wide (60x30,
ratio 0.5) corrected-harness fixtures match the machine oracle for their full
200-tick traces including engagement, ascent, terminal regime, crest and exit launch.

The unified exact model:

- **Effective angle transformation**: the original does not use atan(ratio). x64
  memory reads of the player angle field (+0x5f8) show a strictly ratio-dependent
  larger effective angle (0.2553 rad at ratio 0.25, 0.5463 at 0.5, 89.23 degrees at
  ratio 1.0). Every angle-dependent quantity uses it: radius-on-slope cosine,
  terminal cosine scaling, and the exit launch. Oracle-pinned dense table in the
  engine; exact derivation inside the x64 angle computation still open.
- **Snap target**: extrapolated surface line + radius/cos(effective angle), clamped
  to the cap (object top + radius). The earlier "radius excess" was exactly this
  cosine of the effective angle — no separate correction exists.
- **Contact persistence**: uphill contact holds only while the snap target strictly
  rises above the player; when the target stops rising (at the cap or past the slope
  end) contact is lost and the exit launch fires next tick. This unified rule explains
  the shallow crest exit, the wide crest exit and the steep instant-cap sequence with
  no special cases. Fresh contact engages exactly when the target reaches the player,
  horizontally gated by object-rect overlap.
- **Horizontal regime**: for effective angles below 40 degrees there is no slope force
  at all — horizontal physics is exactly flat-ground movement with the terminal scaled
  by cos(effective angle); the alternating input/friction pattern is ordinary
  terminal-overshoot friction at exactly vx * 0.05 * dt_scaled per tick. The opposing
  force regime engages only at 40+ degrees.
- **Exit launch**: matches effective-angle-in-radians * horizontal velocity * 1.1
  within thousandth quantization (shallow 1.397, wide 2.703, steep 6.773) — notably
  the angle in radians, not its tangent as the zword/ARM decompilations read. The
  trigonometric operand resolution is still open; oracle-pinned meanwhile.

Steep ratio-1 first contact snaps straight to the cap because the huge effective-angle
radius-on-slope drives the uncapped target far above it — no strip-specific mechanism
needed for the instant-cap itself. Remaining steep divergence: one exit-tick
horizontal decrement detail (tick 39 x off by 0.011) and subsequent launch timing.


## Harness atanf defect: the "effective angle" was never real

The canonical corrected harness still had one more copy-paste defect: its `atanf`
thunk was implemented as `Math.tan`. Since `GameObject::getSlopeAngle` is exactly
`atanf(height / width)` in the original, the harness-produced angle field was
`tan(ratio)` instead of `atan(ratio)` — the entire "effective angle transformation"
documented above was a harness artifact, not game behavior. With atanf corrected to
`Math.atan`:

- the player angle field reads exactly atan(ratio) (pi/4 at ratio 1, verified)
- the engine now uses plain `ratio.atan()` everywhere and the regenerated canonical
  shallow (60x15) and wide (60x30) platformer fixtures match end-to-end exactly
- the steep 30x30 fixture no longer instant-caps: it engages around tick 45 and
  genuinely climbs the 45-degree face; the engine matches through the ascent start
- steep x64 write decomposition: the opposing force at 45 degrees is exactly
  accel * 1.4375 subtracted in the first horizontal write (input skipped), and the
  overspeed friction is exactly vx * 0.0225 per tick (double the sub-40 coefficient);
  around tick 52 the write pattern inverts to input-then-force. The exact regime
  transition logic is being transcribed from the x64 horizontal controller rather
  than empirically fitted.

The launch, radius-on-slope and cosine terminal quantities now all use the genuine
geometric angle; no transformation table exists in the engine anymore.


## Crest mechanics resolved: the plateau is solid-standing, not slope contact

x64 memory watches across the canonical steep crest (ticks 92-118) show the sustained
y=135 plateau has ALL slope flags clear and zero slope velocity state: it is not slope
contact at all. The crest sequence is:

1. ascent target reaches the cap (maxY + radius); contact is lost when the target
   stops rising and the player falls briefly with gravity (vy -0.216, -0.432, ...)
2. the player re-lands exactly at cap height with vy zeroed and all slope state
   clear — this is the pre-slope horizontal strip at the object top acting through
   the ordinary solid collision response (preSlopeCollision transcription)
3. the standing persists while the player rect overlaps the object horizontally —
   drop probes show the plateau ending only when the center passes roughly one
   radius past the object right edge — then the player falls off

Drop probes onto the slope face (no input) land exactly on the slope surface line
at radius-on-slope height and slide down-face backward, confirming the snap itself
is unchanged for vertical arrivals. The exact strip construction bytes from the ARM
transcription (inset derivation, platformer +5 extension) still need x64 mapping;
the strip port is the active implementation work.

## Slope port integration plan (2026-12-29)

`crates/sim/src/kernels/slope.rs` now contains the literal transcription of
`collidedWithSlopeInternal` for static objects. Integration into the cube kernel
proceeds in validated stages, each gated on the canonical platformer fixtures
(shallow/wide end-to-end, steep through tick 98 must not regress):

1. **Contact-persistence substitution**: replace the empirical strict-rising
   platformer contact rule with the port's exact `bool_h`/`float_g` test
   (`upsideMod*posY >= upsideMod*newPlayerY` clears contact unless
   `bool_h && upsideMod*posY < upsideMod*(newPlayerY + float_g)`). This is the
   mechanism that controls the crest re-contact cadence. Verify against steep
   ticks 92-110.
2. **Velocity-direction-relative slopeUphill**: the port computes
   `goingLeft = platformerXVelocity < 0` per tick, inverting `slopeUphill` after
   reversal — the release slide-back mechanics (release fixture diverges tick 84).
3. **newPlayerY clamping**: replace the empirical snap with the exact
   `slopeYPos + (playerRadOnSlope - newSlopeScalar) * (floorTop ? -1 : 1)` plus
   bool_f/bool_e clamping at the bounding-box ends. Note playerRadOnSlope is
   `radius / cos(angle)`, slightly larger than the radius — the surface line
   target differs from the current implementation by the cos factor.
4. **unk3d0 stationary gate**: skip collision when the snap target is unchanged
   tick-over-tick — interacts with the cap clamp region.
5. **hitGround response**: zero vertical velocity on snap, preserve fast-fall
   velocity when `upsideMod*oldVelocity > upsideMod*5`, halve platformer
   horizontal velocity when angle > 40 and oldVelocity < -5.
6. **Pre-slope strips**: side strips and the exact inset bytes
   (this+1970/1971/2336) remain unmapped; the top strip is implemented. The
   ARM/x64 byte mapping needs the x64 disassembly of preSlopeCollision at
   binary RVA 0x502570 vicinity.
7. **Descending-ceiling branch** (slopeUpsideDown true path) is transcribed but
   unvalidated; the hazard-death sub-branches are simplified and need the x64
   death-flag verification before enabling.

## Binary analysis notes: legacy color parse (2026-12-30)

- kS29 string at file offset 0x788b20 (RVA 0x78a320, VA 0x14078a320). NO direct
  rip-relative xrefs and no absolute references anywhere in the binary — the key
  strings live in a contiguous 8-byte-aligned table (kS29 immediately followed by
  kS32 etc.) accessed by table-base + index, so xref scanning fails. Finding the
  parse path requires locating the table base reference instead: scan .text for
  rip-relative references to any string within the table region, then follow the
  indexing code. Alternatively inspect live memory of the running game: the color
  channel states are doubles/floats in the level/scene structs — scan for the
  parsed rgb values (40/255, 62/255, 1.0 as doubles or floats) during SM gameplay
  and compare against the rendered violet — determines definitively whether the
  parse or the rendering path diverges.

Live memory scan (2026-12-30): only ~7MB of the Wine process memory readable via
/proc/pid/mem chunked reads (main heaps inaccessible), but within that coverage the
byte triple (62,40,255) — the key-swapped SM bg color — appears once in heap memory
while naive-parse (40,62,255) appears zero times. Weak but consistent evidence for
the swapped interpretation. Proper scan requires ptrace-attach or scanning the full
wine memory layout including large heap mappings.

Additional binary-analysis dead ends recorded (2026-12-30): zero rip-relative xrefs
into the ENTIRE key-string table region (file 0x788000-0x78c000), exactly one qword
pointer into the region which proved to be an unrelated UI string table entry. The
level-key parse path therefore uses runtime-computed or wide-string references —
resolving it needs dynamic analysis (debugger/x64dbg-style tracing on the running
Wine process, or gdb attach with hardware watchpoints on the string memory) rather
than static scanning. All measurements needed to validate the answer are in
VISUAL_PARITY.md: real bg gridline tint ~(63,46,243) vs naive parse rgb(40,62,255)
vs swap hypothesis rgb(62,40,255).

### Legacy color parse RESOLVED (2026-12-30)

Full-memory scan of the running 2.2091 process (1.08GB scanned as root) settles
the legacy color parse contradiction definitively: the game heap contains
structured ccColor4B records `28 3e ff 84 00 00 00` = rgb(40,62,255) — exactly
the NAIVE kS29 parse — stored adjacent to rgb(40,71,255) and rgb(184,61,255)
(the other SM channel colors) in a color table. All (62,40,255) swap-triple hits
were coincidental byte sequences inside Wine system libraries, not game data.
The earlier red>green rendered-pixel observation therefore reflects the render
path, not a misparse: the stored channel is rgb(40,62,255) and the render
multiply/compositing produces the observed output. The red/green-swap hypothesis
is retired. Remaining open item: the ~5-7% brightness gap in bright mosaic
regions is a compositing/dithering difference, not a color-value error.
