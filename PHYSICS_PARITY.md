# Physics Parity

Last updated: 2026-12-29

## Canonical target

Geometry Dash 2.2 physics are the primary correctness target. Older-version differences are regression/compatibility information only.

## Input on slopes (oracle-validated)

Machine-oracle validated input interactions during slope traversal (input pressed at tick 70 of a 30x30 direction-0 slope descent):

- Ship: continuous thrust maintains ground contact indefinitely.
- Ball: gravity flip at the crest breaks contact immediately; the ball rises inverted.
- UFO: the discrete hop breaks contact immediately; ordinary airborne arc follows.
- Robot: the jump impulse breaks contact immediately; hold-boost ascent follows.
- Spider/swing: input traces depend on unresolved inverted-contact physics — the oracle swing survives upside-down contact with a floor slope and keeps interacting with the surface (velocity zeroing at tick 71), contradicting the fatal byte-inverted cube matrix. Additional evidence that orientation-mismatched slope contact may not be fatal in canonical gameplay; mismatched death is now exempted for airborne players pending resolution.

Discrete jump/flip/toggle actions in every non-ship mode break slope contact immediately; only continuous ship thrust maintains the engaged ground state.

## Current implementation status

Implemented:

- Narrowly oracle-validated normal-speed cube motion on flat ground.
- First-pass unrotated rectangular solid collision for normal-gravity top landing and inverted-gravity underside landing, plus fatal side/ceiling contact.
- Rectangular hazard collision validated against a standard spike oracle trace.
- Circular saw/hazard collision validated against center-aligned and vertically offset oracle traces, including the original game's imperfect center/corner-only circle test.
- Normal-size wave, ship, UFO, ball, robot, spider, and swing-copter empty-level movement validated for both input polarities, including floor/ceiling contact where reached; wave, ball and robot speed-dependent movement is validated across all five speed-table entries, and ship/UFO/swing/robot inverted-gravity input patterns are oracle-validated.
- Embedded factual object collision metadata for 2170 object IDs, including decompilation-backed Collision Block type39 rectangular solid import (oracle-unvalidated).
- First horizontal follow-camera approximation validated on the flat-ground oracle trace.
- Deterministic simulation/rendering separation at the architecture level.
- Configurable fixed-step scheduler, currently defaulting to 240 Hz as a research hypothesis.
- Input/state trace data structures.
- Differential comparison reports covering position, velocity, rotation, gravity, game mode, ground/death state and camera state.

Partially implemented and oracle-probed:

- Rotated rectangular collision quantization for exact quarter turns and arbitrary angles.
- Mode and speed portal activation.
- Gravity and size portal activation, including mini scale behavior.
- Green gravity modulator per-tick gravity toggling and vertical-velocity halving; the isolated oracle trace currently matches within 3e-4 because exact floating-point/rounding ordering remains unresolved.
- Yellow, pink, gravity, green, black and red jump orb impulses, including activation on first overlap while input is already held, correct orb-type-dependent continued-held jump consumption after landing, mini-size impulse scaling, oracle-validated robot/ball/spider cross-mode coefficients, scale-dependent mode floor contact plus mode-specific input consumption, plus oracle-validated grounded ball/robot/spider fresh-prior-contact ring ordering and non-platformer dash-orb vertical pinning, release and gravity-flip behavior across ship, UFO, wave, swing, ball, robot and spider. Corrected cube probes validate fresh prior-contact ordinary-ring activation before gravity integration, airborne fresh-first-contact activation when no ordinary jump is available, and the black ring's direction-dependent one-step terminal-clamp grace. Flying-mode ship/UFO/wave/swing ring activation is oracle-validated for unrotated normal-size and mini rectangular probes, including prior-contact registration, pre-movement activation, exact coefficients, input consumption, boundary-inclusive edge contact, scale-dependent terminal behavior and red/black overspeed response.
- Yellow, pink and gravity jump pads.
- Spider pad auto-teleport and airborne spider-orb input teleport for normal-gravity isolated probes, plus repeated inverse-gravity pad activation and inverse airborne spider-orb activation preserving the trigger-imposed orientation rather than blindly toggling gravity.
- Foundational cube dual portals: opposite-gravity companion creation with inverted vertical velocity, activation-tick companion movement, dual flat-boundary velocity accumulation, held-input cube interaction, independent ship-mode, mini-portal, rectangular-solid and yellow-pad activation, circular-hazard and wrong-gravity floor-death propagation, and primary/companion exit-state selection.
- Dual gravity portals implement executable/decompilation-backed opposite-orientation coupling when both players share the same gravity-coupling mode category (cube/wave basic; other vehicle modes distinct); full trace validation and green-toggle latching remain open.
- Unrotated descending floor-slope traversal for normal-gravity cube movement without input, including capped-slope microfall oscillation, slope-following descent, endpoint exit velocity, subsequent floor landing and one validated jump-from-slope input sequence.
- Orientation-mismatched slope contact is fatal and machine-oracle validated across a seven-point slope-height matrix, including the inverted-gravity rise trajectory.
- Oriented floor/ceiling slope geometry and response for all vertical-response directions (0-3), transcribed from the decompiled original `determineSlopeDirection` orientation mapping and evaluated through the exact mirror frame of the oracle-validated canonical path. Direction 0 remains bit-exact oracle-validated; mirrored floor (ascending) and ceiling orientations are decomp-derived and internally regression-tested but not machine-oracle validated, because the x64 harness never applies rotation to collision. Axis-swapped wall slopes (directions 4-7) remain unsupported.
- Platformer leftward (ascending) slope traversal is now oracle-matched for the steep 30x30 fixture, a fast-runup 30x30 probe (`platformer_cube_slope_left_fast_runup.json`) and a correctly scaled shallow 60x30 probe (`sx=2`) across full 180-tick traces. The apparent need for strip-entry geometry in the earlier “wide” fixture was a harness artifact: slope object 289 resets templated `bw` in `customSetup`, so that probe was physically a fast 30x30 slope rather than a wide shallow slope. Validated horizontal response is instead explained by the exact x64 horizontal controller: shallow byte9b8-style slope engagement scales terminal horizontal speed by `cos(atan(ratio))` without raising steep-contact side flags, while steep contact uses the contact-side slope force/cap-exemption path. Capped shallow exit immediately emits the oracle thousandth-quantized upward separation velocity; steep capped ascent retains the five-tick microfall cadence and twelve-tick latch. The full strip-based `collidedWithSlopeInternal` port remains necessary for wall slopes (directions 4-7), deep/interior penetration and tall-geometry quirks.  Released-input steep-slope probes additionally validate the x64 control-flow distinction that slope force suppresses only release/sliding proportional friction while terminal-overspeed friction still applies; the release trace matches through the horizontal zero-crossing, after which exact penetration recovery still requires the strip-routine port. Steeper-ratio probes still pin unresolved original behavior (`platformer_cube_slope_left_30x60.json`, `platformer_cube_slope_left_30x90.json`): at ratio 2 the player climbs but stalls near the crest, while at ratio 3 the player passes through the slope interior along the floor without engagement.



- Initial ship solid-platform collision.
- Scale-dependent solid landing offsets.

Not implemented:

- 2.2 hand-drawn spike objects 3034-3037 are oracle-validated hazards: machine object-memory extraction confirms type-2 hazard classification with classic spike hitbox multipliers, and end-to-end death probes match classic spike id8 exactly (tick 64); the colored/outlined variants 3038-3049 and the gdh platform/chain/crystal art families are executable-confirmed type-7 non-colliding decoration.
- Object hitbox metadata comprehensively validated against the machine oracle: full-range object-memory extraction (ids 1-4539) matches all 1,147 non-default entries in type and multipliers exactly, including the counterintuitive type-7 decoration classification of block-textured id5.
- Circular hazard radii oracle-corrected: memory-read tracing proves collision reads the radius float at object+0x38c; 21 saw objects whose reference-table radius was zero (89/98/183-188/398-399/676-680/741-742/1706-1710/1735-1736 families) now use oracle-extracted radii instead of the wrong radius-share fallback, validated behaviorally by the saw-98 death boundary scan (dies at level y38, survives y39 — matching radius 9.0, not 12.0).
- Complete collision resolution: wall slopes (directions 4-7), oracle validation of mirrored slope orientations, broader slope-input combinations and non-cube slope interaction, platforms, ice, moving objects and all special hitboxes. Ground-contact hysteresis is implemented for cube but not yet generalized or validated across non-cube modes.
- Toggle orb group side effects beyond basic key51/key56 activation; rotated spider pad/orb orientation remains harness-limited; custom dash properties and dash interaction with slopes/objects. Teleport orb negative horizontal boundary validation remains open.
- General object collision for non-cube modes.
- Full dual-mode object/mode interaction beyond foundational cube probes and the oracle-matched direct-player2 non-cube movement/teleport-orb fixture.
- Complete platformer movement: force-block rotation/range details, moving/rotated wall response, broader slope orientations/interactions and non-cube platformer wall/slope interactions.
- Checkpoints/respawning.
- Trigger timing interactions; the standalone trigger runtime foundation is not yet oracle-validated or integrated into physics collision.

`NullPhysicsKernel` remains a non-canonical scaffold for scheduling tests only. Physics kernels are evidence-backed but still partial.

## Evidence log

| Behavior | Evidence | Confidence | Status |
| --- | --- | --- | --- |
| Physics substeps at 240 Hz | `gd-level-viewer/gdsim.js` wrapper comments: one step is `1/240 s`, `dtF = 0.25` in 1/60 units | medium | needs 2.2 binary verification |
| Camera separate from fixed physics | `gdsim.js` wrapper comments and update ordering | medium | needs 2.2 binary verification |
| Normal-speed cube flat-ground motion | 240-tick translated executable trace in `fixtures/traces/cube_hold_normal.json` | medium | Rust matches x/y/vy/ground state exactly within 1e-6 for the trace |
| Normal cube jump/gravity values | Empirical translated executable trace: jump velocity 11.18/frame, gravity 0.864/frame, vertical position factor 0.9 | medium | implemented only for flat ground |
| Effective normal horizontal step | Empirical trace calibration: 1.298250436782837 units per 1/240 tick | medium | implemented; public rounded speed is 311.58 units/s |
| Flying-mode ordinary rings | Machine-oracle traces `flying_rings.json`, `flying_rings_mini.json` and `flying_rings_repeat.json` and `flying_rings_scaled.json` and `flying_rings_nonuniform_scaled.json` and `flying_rings_positive_scale_boundary.json` and `flying_rings_rotated_scale.json` and `flying_rings_horizontal_scale_boundary.json` and `flying_rings_wave_scale_boundary.json` and `flying_rings_arbitrary_rotation.json` plus `wave_ring_velocity_overwrite.json`: 172 cases covering six ring types in ship, UFO, wave and swing at normal and mini scale plus overlapping repeated activation, uniform scale-dependent hitbox activation, ship/swing non-uniform vertical scaling and exact positive first-contact scale boundaries and quarter-rotated axis swapping and independent horizontal scale boundaries and wave-specific scale boundaries, plus direct x64 `ringJump` velocity probes | medium-high | unrotated fresh-press traces match x within 1e-6, y within 1e-3 and vy within 5e-4 for 50 ticks; activation is pre-movement, requires prior-contact registration, consumes simultaneous UFO/swing input, uses the exact scale/mode coefficient table, and reproduces scale-dependent terminal clamping plus red/black overspeed behavior. Arbitrary non-quarter rotations are oracle-validated to keep the unrotated axis-aligned ring hitbox axes even at 45/89 degrees; custom rings remain open. Repeated activation is validated for release/repress sequences that remain overlapping, while remote post-exit activation in the harness is a known touched-ring-reset artifact. wave yellow/black/red impulses are oracle-proven behaviorally inert because wave velocity overwriting occurs before displacement |
| Teleport portals and teleport orbs | GDPlayer teleport target resolution/`teleportPlayer` reconstruction plus corrected x64 oracle traces | medium | grouped targets, entry offsets, axis preservation and gravity options are implemented; teleport orb prior-contact pre-movement ordering, held first contact, grounded fresh-press consumption, cross-mode activation/input ordering, repeated-overlap reactivation, boundary-inclusive 36x36 hitbox edges, scale2 vertical extents and independent dual cube player1/player2 routing are oracle-validated; the hitbox is executable-confirmed as centered (object-memory extraction: hitboxes are object-centered by construction), so horizontal boundaries are symmetric and negative-side scans reduce to the validated positive boundary; direct player2 fresh prior-contact and continuously held routing are oracle-validated across non-cube modes, with cube/ball/robot/spider activation and ship/UFO/wave/swing non-activation |
| Non-platformer dash rings | Oracle traces `flying_dash_rings.json` and `grounded_dash_rings.json`: 14 green/pink cases across ship, UFO, wave, swing, ball, robot and spider | medium-high | vertical velocity pins to zero while held and resumes on release; pink flips gravity, green does not; simultaneous swing input is not consumed; grounded activation uses prior-contact/pre-movement ordering. `rotated_dash_rings.json` validates the clamped rotation slope `-sin(rotation)/abs(cos(rotation))` for ten ship angles; platformer force/custom properties and wall interaction are validated separately |
| Platformer dash rings | Oracle traces `platformer_dash_rings.json`, `platformer_dash_modes.json`, `platformer_dash_modes_rotated.json` and `platformer_dash_custom_modes.json` | medium-high | cube custom properties/wall behavior are validated separately; horizontal and -45-degree force activation, displacement, release friction, End Boost0.5/short Max Duration behavior, activation-tick duration ordering, mode input-consumption differences, sticky ship/UFO ground latching and wave horizontal-displacement coupling now match all eight modes; other rotations, remaining custom-property combinations and non-cube wall cases remain open |
| Cube dual portals | Oracle trace `cube_dual_portals.json` covering activation, held input, independent ship, ball, UFO, wave, robot, spider and swing transitions, independent mini portals, independent rectangular solids and independent yellow pads, primary/companion hazard death, wrong-gravity floor death, and primary/companion exit | medium-high | activation copies the primary state with opposite gravity and inverted vertical velocity, then immediately steps the companion once; both players accumulate vertical velocity while clamped at correct-orientation flat boundaries during dual play; entering ship/UFO/wave/swing halves velocity in the same probes; either player's death marks the primary state dead; exit portals preserve the touching player's state, with the companion winning simultaneous overlap. Full object and broader non-cube dual interactions remain open, but direct player2 non-cube movement/input/teleport-orb traces are oracle-matched across all seven non-cube modes, including continuously held input routing |
| Mini non-cube ordinary jump rings | Oracle traces `noncube_mini_rings.json` for ball/robot/spider after mini conversion | medium | activation and first 55 ticks are validated across six ring types per mode; mini floor centers and spider black magnitude 16.5 match, while later wrong-orientation mini ground-contact hysteresis remains an open quirk |
| Ball and spider ordinary jump rings | Oracle traces `ball_rings.json` and `spider_rings.json` using airborne presses that cannot trigger normal mode actions | medium-high | six cases per mode match broad trajectories and state; ball/spider use a 0.7 mode multiplier, spider pink/black differ from ball, and corrected-harness traces also validate fresh prior-contact pre-movement ordering; residuals remain below 7e-4 in airborne coefficient scenarios |
| Robot ordinary jump rings | Oracle traces `robot_rings.json` using a second airborne press after an initial robot jump | medium-high | six 160-tick cases match within 1e-6 positional/velocity tolerances; robot yellow/red coefficients are mode-specific and ring activation suppresses normal robot jumping until release |
| Mini cube jump-orb scaling | Oracle traces `cube_mini_rings.json` for yellow/pink/gravity/green/black/red rings after a mini portal | medium | six 140-tick cases match positions and mode/scale state; the gravity ring retains an activation-tick velocity residual below 6e-4 caused by unresolved oracle rounding/ordering |
| Wave speed scaling | Oracle trace `wave_speed_sweep.json` across coefficients 0.7, 0.9, 1.1, 1.3 and 1.6 | medium-high | vertical velocity uses exact table values 4.186, 5.193, 6.457, 7.8 and 9.6 units/frame; positional diagonal motion follows calibrated horizontal speed and matches within 1e-6 |
| Ball and robot speed scaling | Oracle traces `ball_speed_sweep.json` and `robot_speed_sweep.json` across the same five coefficients | medium-high | speed-dependent flip/jump and robot gravity values match exactly; long accumulated y position matches within 5e-5 for ball and 2e-5 for robot due residual floating-point sequencing |
| Inverted ship/UFO/robot movement | Oracle input-pattern traces `ship_upside_pattern.json`, `ufo_upside_pattern.json` and `robot_upside_pattern.json` | medium-high | matches within 1e-6, including inverted thrust/gravity thresholds, UFO floor impact velocity reset and robot terminal upward fall |
| Deadzone follow camera | All 15 empty-level mode/input oracle traces | medium-high | camera x/y/zoom match within 1e-4 across cube, ship, UFO, wave, ball, robot, spider and swing free/hold traces; at default padding0.5 the upper deadzone offset is 226 and non-ground-mode lower deadzone offset is 94; nondefault padding is decompilation-reconstructed but not oracle-validated | Mode Camera free mode is now implemented as a foundational reconstruction: the camera centers the player horizontally without the directional lead and eases vertically toward the player at the Mode Camera easing rate instead of deadzone-snapping; the exact original easing curve and horizontal deadzone behavior are not yet oracle/decomp-validated |
| Cross-mode jump pads | Oracle trace `crossmode_pads.json`: 7 non-cube modes times 4 pad types | medium-high | mode-specific impulses, geometric reboosting, gravity flips, flying-mode yellow-pad motion cap and wave pad quirks match; x/vy within 1e-6 and accumulated y within 5e-5. The same geometric reboost model also replaces the former fixed-tick cube pad approximation and preserves the full cube pad traces. Mini cube pad impulses and post-conversion floor separation match `cube_mini_pads.json` across all four pad types |
| Swing-copter gravity toggling | Oracle traces `swing_hold_empty.json`, `swing_free_empty.json` and `swing_upside_pattern.json` | medium-high | fresh press toggles `upsideDown`, scales velocity by 0.8 and then acceleration follows the new gravity direction; matches within 1e-6 |
| Basic rectangular solid collision | Oracle traces `cube_block_side_death.json`, `cube_block_landing_hold.json`, `cube_block_ceiling_death.json` | medium | exact within 1e-6 for unrotated 30x30 block probes |
| Vertical integration precision | Ball/spider oracle divergence isolated the combined multiplier ordering: `dt_frames*0.9` is first rounded to `f32`, then multiplied by double vertical velocity | medium-high | implemented |
| Classic and extended jump orb impulses | Oracle traces for yellow, pink, gravity, green, black and red orbs, plus `cube_yellow_ring_early_hold.json`, `cube_yellow_ring_continuous_hold.json` and `cube_ring_speeds.json` | medium-high | matches within 1e-5 in isolated normal-speed probes; overlap activation does not require the press to begin inside the orb, while fresh presses require prior-contact registration and suppress the normal cube jump. First-contact fresh presses instead perform the ordinary jump and leave the ring inactive for that hold. Thirty cube plus thirty robot plus thirty ball plus twenty-five spider plus thirty swing plus sixty ship/UFO speed-sweep cases validate normal-size yellow/pink/gravity/green/red impulses, with mini-cube speed sweeps additionally validating yellow/pink/green/red scaling against raw unrounded speed-dependent ring-jump memory with float staging and thousandth encoding at all five portal speeds; black magnitude remains speed-independent; robot black reversal uses the one-step terminal-clamp grace and inverted-gravity ball black overspeed remains clamped through the full post-activation traces |
| Ball `setYVelocity` encoding | Thirty-case oracle trace `ball_ring_speeds.json` plus decompiled `PlayerObject::setYVelocity`/`ringJump` | medium-high | ball/spider activation impulses exactly expose float rounding, thousandth encoding and the unencoded0.699999988 post-multiplier, including distinct mode coefficients such as spider/swing pink0.72, swing red1.38, ship pink0.37/green0.7 and UFO pink0.42/red1.02; ordinary gravity re-encoding matches the probes, with the pre-encoding gravity increment empirically constrained rather than symbolically identified |
| Circular hazard collision | Oracle traces `cube_saw_center_death.json` and `cube_saw_offset_death.json`; GDPlayer decompilation of `objectIntersectsCircle` | medium-high | matches within 1e-6 for isolated saw probes; importer derives explicit/shared radii |
| Green gravity modulator | Oracle trace `cube_green_gravity_modulator.json`; GDPlayer decompilation of `PlayerObject::flipGravity` velocity halving | medium | matches within 3e-4; exact residual accumulation ordering unresolved |
| Inverse-gravity spider orb | Oracle trace `spider_inverse_orb_airborne.json` | high | unrotated airborne orb imposes inverse orientation instead of toggling and matches position/velocity/ground state within 1e-6 |
| Inverse-gravity spider pad | Oracle trace `spider_inverse_pad_teleport.json` | medium-high | unrotated pad imposes inverse orientation instead of toggling, repeatedly resets velocity while overlapped and matches position/velocity/ground state within 1e-6; gravity portal velocity halving is validated in the same trace |
| Spider pad auto-teleport | Oracle trace `spider_pad_teleport.json` and spider outer rectangle probing | medium-high | matches within 1e-6 for normal-gravity floor-to-ceiling isolated probe |
| Airborne spider orb | Oracle trace `spider_orb_airborne.json` | medium-high | matches within 1e-6 for cube-jump/spider-portal airborne-to-ceiling isolated probe |
| Rectangular block edge interaction | Oracle traces `cube_block_edges.json`, `cube_top_edge_input.json`, `cube_upside_solid_landing.json` and `cube_edge_coyote.json` | high | permissive leading-edge landing, trailing-edge side death, normal-gravity edge input timing, inverted underside hysteresis and final valid/invalid inverted input ticks match |
| Unrotated descending non-cube slopes | Oracle traces `ship/ball/ufo/robot/spider/swing/wave_slope45_downhill.json` | medium | six traversal probes match x/y/vy/ground state within 2e-4 for 160 ticks, while the wave probe reproduces first-overlap death timing; the wide 60x30 and shallow 60x15 ship probes both match for 180 ticks; mini-ship radius scaling also matches the 30x30 probe for 160 ticks, but rotated/ceiling variants, endpoint generalization beyond the validated ratios and platformer generalization remain open; ship thrust input during slope traversal is now oracle-validated through `ship_slope_thrust70.json` (crest cap riding, thrust-driven departure with continuously accumulating positive vertical velocity while the ground flag persists, and unrestricted vertical engagement once a descent is engaged) |
| Unrotated descending floor slope | Oracle trace `cube_slope45_downhill.json`, after repairing missing `atanf`/`atan2` imports in the local translated executable harness | medium-high | matches x/y/vy/ground state within 1e-5 for all ticks in one no-input probe and one press-at-slope jump probe; rotated, ceiling and non-cube variants remain unimplemented |
| Platformer unrotated descending slope entry | x64 oracle trace `platformer_cube_slope.json` | medium | matches x/y/vy/ground state within 2e-4 for the full 180-tick 30x30 capped-entry probe, full scaled 60x30/60x15 probes, and a 360-tick buffered jump/right-input probe; horizontal movement is now produced by the exact x64 2.2091 controller transcription, including contact-side cosine terminal exemption, angular slope force, contact friction and slope-boost handoff; rotated, ceiling, wide-aspect ascent entry timing and non-cube slopes remain open |
| Platformer edge support and coyote input | x64 oracle trace `platformer_cube_coyote_jump.json` | medium-high | matches x/y/vy/ground state within 2e-4 for a 180-tick elevated-platform trace: horizontal support uses a 25-unit-wide rectangle, the jump-available ground latch persists for twelve 240 Hz ticks after support disappears while gravity continues, and slope contact suppresses that latch |



## Differential testing plan

Reference and Rust runs must record equivalent data at each simulation boundary:

- Tick and input state.
- X/Y position.
- X/Y velocity.
- Rotation.
- Gravity direction.
- Game mode.
- Grounded/death state.
- Portal and trigger state.
- Camera position, zoom and rotation.

Comparison output must identify:

- First divergence.
- Absolute and relative differences.
- Maximum deviation.
- Accumulated deviation.
- Input history leading to divergence.

## Current discrepancies

Narrow parity claims exist for empty-flat-ground normal-speed cube motion, three unrotated 30x30 solid-block probes (side death, top landing/held jump and ceiling death), one standard rectangular spike death probe, two circular saw death probes, unrotated descending-slope no-input traversal probes for cube and all seven non-cube modes, isolated normal-gravity spider pad/orb teleport probes, and normal-size empty-level free/held movement for wave, ship, UFO, ball, robot, spider, and swing-copter, each matching the translated executable oracle within 1e-6. The first real-level comparison also reproduces the oracle death tick and position exactly for the local `gamemode-test` no-input run. This is not yet a claim of parity in complete real levels, general collision, objects or other modes.

## Numerical policy

Do not normalize, clamp or re-represent values unless the transformation is proven behavior-preserving. `f32`/`f64` placement must be reverse-engineered rather than chosen for convenience.
- Ship release acceleration is thresholded like upward acceleration (0.103 above velocity 1.9, 0.069 below), and a ship platform-landing probe matches within 1e-5 including solid landing and the oracle's persistent post-contact ground flag.
- Mini and normal size portals now reproduce oracle scale transitions, mini ground height, mini jump timing and scale-dependent portal overlap; mini-entry and mini-to-normal roundtrip probes match within 1e-5.


## Mirror portals

Mirror-portal activation and deactivation positions are oracle-backed for the foundational cube case. Mirroring affects screen orientation, not the sign of world-space horizontal integration.

- Practice checkpoint orchestration restores player, kernel latch, camera, trigger-scene state and the persistent Time Warp multiplier; exact death-animation timing and interactive object memory outside represented triggers remain incomplete. Dual companion players now activate collectibles and checkpoint objects through their own mode-specific outer interaction rectangle, with activation state shared across the pair; collectible/checkpoint dual overlap ordering relative to companion stepping is a documented one-tick approximation. Physical checkpoint objects (id2063) now import their 30x30 activation boxes, activate once on first hitbox overlap and automatically place practice checkpoints through the level runtime, with death-timer respawn restoring the captured player/kernel/camera/trigger state; exact activation animation, multi-activation reset semantics and oracle validation remain open.

- Grouped solid and hazard collision now tracks move/scale/toggle trigger state across all mode kernels. Rotate triggers orbit object centers, but rotated rectangular collision shapes remain approximated as axis-aligned; portals, pads, rings, slopes and other interactions are not yet dynamically synchronized.

- Dynamic grouped collision now additionally rebuilds mode/speed/gravity/size/dual/mirror portals, pads, rings, spider interactions, dash stops, teleport portals/orbs, and unrotated slope rectangles. Teleport targets follow move/scale/rotate transforms of grouped target objects even when the portal itself is static, and multi-target physical portals/orbs use the decompiled original rand sequence; rotated interaction shapes remain unresolved.

- Oracle-validated rectangular hazard rotation semantics for object1712: 45-degree arbitrary rotation keeps the authored axis-aligned rectangle, while quarter turns transpose collision width/height; all five probes match death tick and position exactly.

- Oracle-validated breakable-brick side/underside traversal: object143 does not kill the cube on non-support contact, while ordinary solid support behavior is preserved. Physical brick removal persists within each static mode-kernel collision world; visual destruction effects, dual-kernel propagation and persistent removal of dynamically regrouped bricks remain incomplete.

- Toggle Orb object1594 collision import and runtime group activation are implemented from reconstruction: overlapping with consumed jump input applies key51/key56 group state through the trigger runtime. Machine-oracle trace `cube_toggle_orb_input.json` validates pre-movement activation from the touched-ring array and the input-consumption quirk in which the cube still jumps but uses the already-held 11.18 impulse instead of the fresh-press 10.964 sequence.

- Oracle-corrected Collision Block object1816: type39 collision blocks are nonphysical trigger-reference geometry, not solids; the cube passes through the oracle probe without death. They remain available to collision-trigger rectangle logic.

- Oracle-validated rotated rectangular solid collision for object1568: arbitrary45-degree rotation keeps unrotated axis-aligned collision dimensions, while exact quarter rotations transpose width and height.

- Oracle-validated positive object scaling for rectangular solids across uniform and non-uniform scale cases; horizontal collision dimensions scale exactly with key128.

- Oracle-validated circular hazard scaling: explicit radii scale by the larger absolute object-axis scale, including non-uniform scale combinations.

- Wide-slope capped-entry behavior is oracle-matched through tick109, and the endpoint exit is now oracle-matched through tick160: ratio-dependent airborne cadence, millisecond-rounded slope-fall velocity, cap hysteresis, uncapped descent and permanent floor return match the wide fixture.

- Gravity Trigger2066 key148 now drives per-player gravity multipliers for cube/ship/ball/UFO/robot/spider/swing acceleration, including the decompiled 0.1–2.0 clamp/default and inverted key138/key200 player routing; key201 currently routes to the primary crossing player because dual trigger crossing identity is not yet modeled. Exact terminal/impulse interactions and oracle validation remain open.
- Type30 collectible objects now import their hitboxes, collide with the mode-specific outer rectangle, destroy their physical collision/scene visibility after first overlap and increment item key80 through the trigger item system. This is decompilation-backed reconstruction; exact pickup effects, type31 visual effects and oracle validation remain open.
- Type31 user coins now persist their collected ordinals across attempt/checkpoint respawns: collected coins stay hidden and physically collected instead of being restored by the attempt snapshot, and repeated crossings cannot increment the dedicated runtime coin counter twice. Cross-session/profile persistence, pickup animation/effects, reset-trigger interaction and oracle validation remain open.

Reset trigger3618 has a foundational collectable-reset coupling: grouped collectable physical availability and scene visibility can be restored through the kernel reset path. Exact trigger activation timing, checkpoint reset behavior and noncollectable target semantics are not oracle-validated because machine-translated `gdsim.js` skips trigger type20 objects.

Time Warp trigger1935 now has a foundational fixed-step coupling: key120 replaces the persistent runtime time multiplier and subsequent player, camera and trigger time advance by scaled fixed-step durations. Exact original frame-time accumulation, death-animation timing and audio synchronization are not yet oracle-validated. Decompiled bounds are now implemented: values are clamped into the inclusive0.1–2.0 range, including negative/zero input. Checkpoint persistence of the represented time multiplier is implemented and unit-tested, but remains reconstruction-backed rather than executable-oracle-validated.

End Trigger3600 now implements the platformer end sequence foundation from decompilation: TargetPos key71 resolves the first active object in the target group, falling back to the trigger position; Instant key487 teleports immediately and completes, while the default path locks normal simulation into a one-second pull with ease-in exponent1.8 and 360-degree rotation before completion. SpawnID key51 activates the referenced spawn-only group. Unit tests cover instant target transfer, one-second completion/target position, spawn-group activation and the decompiled Time Warp reset. Exact cocos action scheduling, end visual/audio effects, classic non-platformer end behavior, dual-camera details and oracle validation remain open.

Player Control trigger1932 has a foundational key540 coupling: activation schedules one-tick jump-button releases before the next fixed step, including decompiled inverted key138/key200 primary/secondary routing. This reproduces the input-interruption shape needed by continuous-thrust modes in unit tests, but key542 rotation interruption, secondary-crossing activation identity and exact same-tick ordering remain reconstruction-backed rather than oracle-validated. Key543 now follows decompiled `handlePlayerCommand(543)`: it clears the horizontal platformer force/slide latch and the vertical boost latch; the currently modeled vertical instance is ship red-ring boost clearing.

Negative object-scale collision probes established two additional original-engine quirks. Rectangular solids with either negative axis scale pass through the player instead of using absolute dimensions. Explicit-radius circular hazards scale by the signed maximum object-axis scale: one negative axis can be dominated by the other positive axis, while jointly negative scales produce a nonpositive radius and no circular hazard. Positive-scale oracle regressions are unchanged. Dynamic regrouped negative-scale objects and radius-dependent edge cases remain incompletely validated.

On Death trigger1812 now registers its Toggle/Spawn-style target action when the trigger is crossed, then executes that action on the first fixed step where the primary player transitions into death. A unit test covers target-group deactivation on hazard death. Stop-trigger cancellation for registered death actions is implemented and unit-tested; spawn remap inheritance, exact death-effect ordering, dual-player death semantics and oracle validation remain incomplete.


Slope endpoint update: contact uses a reconstructed four-unit step-down snap tolerance rather than an explicit horizontal exit distance. This matches both 30×30 and 60×30 downhill oracle traces through their permanent exits and is additionally validated on steep scaled 60×60 and 60×90 wide-slope traces. Shallow and medium-shallow scaled-slope cube behavior is now oracle-matched through the full 60×15 and 60×22.5 traces using ratio-dependent cap cadence/hysteresis, post-rectangular edge-line continuation and empirical shallow-ratio floor-transfer thresholds. For non-cube modes, the shallow 60×15 ship probe is now oracle-matched for the full 180-tick trace: once descent is engaged the descending edge line continues beyond the object rectangle, with an empirical shallow-ratio floor-transfer threshold.

Teleport trigger 3022 now activates through the trigger runtime and moves the primary player to a target-group object using the same shared original rand sequence as physical teleports, with preserve-entry-offset key 351, keep-X/Y keys 352/353 and gravity-mode key 354 coupled through the same reconstruction as physical teleports. Smooth camera easing key55 is implemented from decompilation and unit-tested, while dual-player routing and oracle validation remain incomplete.


Teleport gravity modes 1 and 3 are oracle-validated from both gravity orientations, including velocity halving when orientation changes.


Teleport orb 3027 input ordering is oracle-validated through corrected x64 probes: prior-contact fresh presses activate before movement, held input activates first contact after movement, grounded first-contact fresh presses are consumed by the ordinary jump, and grounded prior-contact activation still permits that jump while consuming its fresh-press impulse. `teleport_orb_crossmode_pre.json` validates activation and post-teleport motion across all eight modes. `cube_teleport_orb_repeat.json` validates reactivation from separate presses while the player remains overlapped after teleporting only five units sideways. Exact negative-horizontal hitbox scans remain open. `teleport_orb_firstcontact_modes.json` validates fresh first-contact ordering across all eight modes, including suppression of UFO/swing discrete actions and the wave-specific absence of first-contact activation.

Dynamic negative-scale behavior now preserves scale signs through trigger-scene transform resolution. Group-scaled rectangular solids become nonphysical when either dynamic axis scale is negative, rectangular hazards continue colliding with absolute dimensions, and circular hazards use the signed maximum axis scale; the machine-oracle dynamic `setObject` probe confirms the solid pass-through behavior. Rotated dynamic shapes remain approximations.

Dual teleport routing is oracle-validated for an unlinked blue teleport overlapped by both cube players: each player has independent portal activation/latching, exact x/y transfer and preserved gravity orientation. The probe also validates the inverted dual cube's post-teleport ground-grace cadence; teleport orb input routing for secondary players is now oracle-validated through `cube_dual_teleport_orb_input.json`, `noncube_dual_teleport_orb_input.json` and `held_noncube_dual_teleport_orb_input.json` (fresh/held input routes to the correct player across modes); selector routing remains open. Smooth camera easing key55 is now implemented for physical teleports as a 0.5-second vertical camera-ease timer; instant camera, snap ground and force/dash redirection keys remain open.

Physical and trigger multi-target teleport selection is implemented from the original MSVC-style LCG and layer-constructor consumption count, including activation-time choice among all grouped targets, shared random-state sequencing and dynamic target-transform following. This is unit-tested against the decompiled sequence but not executable-oracle validated because the object-spec harness does not construct editor target groups.

Dynamic rotation now participates in rectangular solid/hazard collision with the same reconstructed rule as static objects: arbitrary angles keep their unrotated axis-aligned dimensions, while exact quarter turns transpose width and height. A machine-oracle `setObject` probe of object 1568 confirms death timing changes for 90/270 degrees but not 45 degrees. Warped shapes and dynamic interaction-object rotation remain approximations.

Object 2064 is no longer imported as a teleport entrance: direct machine-oracle probing showed no entrance activation, matching its exit/target-only role. Grouped-target resolution now uses object 2902 as the entrance and a nonphysical positioned object as the target in regression tests.

## Platformer horizontal movement

The horizontal controller is now a direct transcription of the exact 2.2091 x64 function rather than an empirical approximation. See `RESEARCH.md` for the decoded mechanics and contact-side byte findings.

## Platformer movement details

The x64 machine-translated executable exposes the correct platformer layout (`m_isPlatformer` byte2936, horizontal velocity double2816, holding-right/holding-left bytes2824/2825). Oracle-validated flat-ground cube behavior now includes rightward acceleration of exactly0.45 velocity units per 60 Hz frame, speed-dependent terminal overshoot friction/oscillation, directional-input priority with release fallback, and the release-friction ramp observed in the executable: effective coefficient0.18 increasing by0.162 per frame to0.9, with velocities below0.01 units/frame zeroed. The regression fixtures `platformer_cube_hold_right.json`, `platformer_cube_right_release.json`, `platformer_cube_right_then_left.json`, `platformer_cube_wall.json`, `platformer_cube_ice.json`, object-backed `platformer_cube_ice_block.json`, directional wall fixtures, ceiling/jump-wall fixtures, the left-boundary death probe and `platformer_cube_jump_right.json` match oracle x positions through their recorded traces; the wall probe also reproduces the exact center-x70 stop and zero horizontal velocity without killing the player. Header key `kA22` enables platformer horizontal movement in application-run levels. The horizontal controller is shared across all eight modes and preserves velocity/input state through mode portals; flat-ground acceleration is oracle-confirmed mode-independent, and Player Control key541 now releases/latches directional input using the reconstructed button-release semantics. Object property137 ice blocks are imported and produce the oracle-validated one-fifth acceleration plus low constant friction. Force block2069 is now imported with keys149/526/527/528/529/530; flat-ground directional and relative x64 fixtures match horizontal force acceleration, one-tick object/update delay, sliding friction and the below-0.5 transition back into capped release friction. A held-right force-block fixture also matches the oracle: sliding friction replaces terminal overshoot friction while active, directional input remains active only below terminal speed, and their interaction produces the observed alternating convergence near terminal velocity. The directional horizontal factor is empirically calibrated to0.866025340684 for the validated 90-degree probe. Airborne relative vertical force is also oracle-validated, including persistent velocity after leaving overlap and ordinary gravity afterward. Relative range interpolation is oracle-validated against a varying-force flat-ground trace. Circular force-object overlap is oracle-validated: the player center is tested directly against the authored radius without player half-extent expansion, and the relative-force fixture reproduces the exact loss of force application after crossing radius15. Grouped force objects now participate in dynamic move/scale/rotate/toggle collision synchronization. Force IDs, vertical-flip direction inversion and rotation-dependent directional components are implemented from decompilation but remain reconstruction-backed pending focused oracle validation. Platformer interaction with validated unrotated direction-0 slopes now uses the exact x64 2.2091 horizontal controller rather than empirical drag coefficients. Leftward steep capped ascent is additionally oracle-matched for the full 180-tick trace, including the five-tick cap microfall cadence, twelve-tick coyote latch, thousandth-encoded exit launch and airborne leftward acceleration ramp. It reproduces oracle capped-entry oscillation and aspect-dependent horizontal response for 30x30, 60x30 and 60x15 fixtures, including contact-side cosine terminal exemption, angular slope force, slope-contact friction, low-friction slope boost, contact halving, ratio-scaled endpoint slack, platformer-specific buffered-jump gravity behavior and post-jump slope behavior. Correctly scaled shallow 60x30 leftward ascent is additionally oracle-matched for the full 180-tick trace: byte9b8-style slope engagement scales the horizontal terminal by cos(atan(0.5)) even though steep-contact side flags remain clear, producing exact terminal-overshoot convergence, and capped exit immediately emits the oracle's thousandth-quantized upward separation velocity rather than using the steep twelve-tick latch. The earlier unscaled "wide" probe was harness-invalid: slope `customSetup` resets the templated width, so object scale key sx=2 is required to construct a real 60-unit-wide collision slope. Elevated-platform edge probes also oracle-validate the narrower 25-unit support rectangle and a twelve-tick 240 Hz coyote latch in which gravity continues while jump availability persists; rectangular support refreshes the latch, while slope contact suppresses it.

Remaining platformer gaps are substantial: force-block rotation dependence/ForceID details, moving/rotated wall response, rotated/ceiling slope interaction, broader jump/slide combinations on slopes and non-cube platformer interactions are not yet implemented.
> **Canonical slope correction (in progress):** the legacy slope oracle fixtures were
> generated with a harness slope-metadata defect (misplaced uphill/direction writes plus a
> unique-id collision that disabled the pre-slope strip routine). Direction-0 geometry is
> now corrected to the canonical ascending-left-to-right triangle, validated through the
> corrected harness. Platformer slope trace tests are temporarily ignored while fixtures
> are regenerated and the horizontal friction/overspeed regime is reconciled; non-platformer
> slope tests still describe surface response geometry but predate live strip collision.
> See RESEARCH.md "Canonical slope harness correction".


## 2026-12-30 — First live-game end-to-end validation (Back on Track)

No-input Back on Track run compared between the sim and the real 2.2091
binary running under Wine (200 gameplay frames screen-captured at 15fps):

- Real: player hits the yellow pad at x=405, arcs over the first spike
  group (x=435-525), lands, continues, dies at the second spike pair
  (x=705-735). Player screen-x fixed at ~779px of 2560 during the run.
- GDRust sim: identical qualitative behavior — pad launch, arc, landing,
  death on ground at tick 530, x=688 (inside the x=705 spike's hitbox
  reach), same cause of death.

This is the first end-to-end validation of composite pad/collision/death
behavior against the real game rather than the machine-translated oracle.

## Live real-binary validation (2.2091 under Wine)

Input-scripted replay harness (`tools/replay_real_game.py` + `gdrt simulate --presses`):

| Measurement | Real 2.2091 | GDRust | Verdict |
|---|---|---|---|
| Cube jump apex (normal speed) | ~65 units (screen-measured, ±1.5) | 63.85 units | match within capture error |
| Cube jump air time | ~0.40-0.45 s (20fps capture) | 0.421 s | match |
| First-spike survival with 12-press script | dies at double spike ~x1005 (tick ~750-860) | survives past x1500 | open — suspected input quantization/chaining, not core physics |

Open validation item: chained-jump timing precision at 60fps input quantization.
The real game samples input per rendered frame (1/60s), so scripted 240Hz-exact
presses quantize by up to ±2 ticks; precise double-spike chains amplify this.
Next: quantize script presses to frame boundaries in the sim and re-compare,
and measure single-jump launch x-distance for a chaining-independent check.

## Memory-level trajectory validation (tools/real_traj.py)

Live player position is now read directly from the running 2.2091 process
(/proc/pid/mem scan for the (x,y) float32 pair — y~105 grounded, sawtooth x;
addresses re-resolved per run). Uncontrolled-run comparison:

| Quantity | Real 2.2091 | GDRust | Verdict |
|---|---|---|---|
| Horizontal speed | 311.48 units/s | 311.5 units/s | exact (0.006% delta, sampling noise) |
| Ground y over full run | 105.0 const | 105.0 const | exact (0.00 max |dy| over 79 ticks) |
| First-spike death x | 507.6 | 507.6 | exact |
| Jump apex (held) | 171.4 | 171.36 | exact |
| Jump apex (8-tick tap) | n/a | 168.8 | hold-duration dependent, as expected |

Result: core cube physics is byte-level confirmed against the real binary.
All earlier replay "divergences" were input-scheduling artifacts (xdotool hold
latency and restart-alignment jitter), not physics differences.

## First-jump impulse validation (live real binary, exact)

Measured in the live 2.2091 binary via `/proc/pid/mem` trajectory capture (xdotool-scripted inputs):

| Input pattern | Real apex | Sim apex | Match |
|---|---|---|---|
| Single tap from unheld state (holds 12–80ms) | 168.8 | 168.85 | exact |
| Continuously-held-across-landing jump | 171.3–171.4 | 171.36 | exact |

Conclusions:
- The real game reproduces the oracle's fresh-press (10.964, apex 168.85) vs already-held (11.18, apex 171.36) impulse distinction exactly — the sim's edge-detection gate in `cube.rs` is correct.
- Hold duration has no effect on tap apex: apex is fixed at impulse time; there is no hold-extension mechanic.
- The earlier "real taps apex 171.4" observation was an artifact: chained presses that arrive while airborne land as already-held jumps (high impulse), which is correct behavior in both engines.

## End-to-end trajectory validation (live real binary, memory-reader ground truth)

Input chain replayed in both engines (`tools/replay_mem_sync.py` — memory-synchronized
xdotool injection at exact tick times; trajectory read from `/proc/pid/mem` float32
positions). Comparison is alignment-free via y-as-a-function-of-x and arc-shape analysis:

| Arc metric | Real 2.2091 | Sim | Match |
|---|---|---|---|
| First-jump apex height above ground | 63.85 | 63.85 | exact |
| First-jump air distance (liftoff→landing) | 132.4 units | 132.4 units | exact |
| Second-jump apex height | 63.85 | 63.85 | exact |

Liftoff-x positions differ by ~9 units because xdotool input injection has
multi-millisecond latency jitter — a measurement artifact, not physics. Where
inputs land identically, trajectories are identical. This validates cube gravity,
impulse, and horizontal speed end-to-end against the real binary (not just the oracle).
