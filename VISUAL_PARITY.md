# Visual Parity

Last updated: 2026-12-29

## Canonical target

Geometry Dash 2.2 rendering is the primary visual reference. The goal is elimination of visible differences, not merely a high aggregate similarity score.

## Current implementation status

Implemented:

- Mass supplemental 2.2 object rendering: the vendored community object-id/texture mapping (frqubit `objectids.yml` reference data) now fills single-sprite visuals for objects missing from the GDPlayer database — 426 supplemental object types in the local stress level — using actual atlas frame dimensions. Layering, color channels, multi-part composition and editor-only texture filtering are not yet correct for these entries, but previously invisible 2.2 decorations, platforms, spikes and particles now render at all.
- 2.2 checkpoint objects (id2063) now render through hand-authored supplemental visual metadata (base/color/glow frames at 17x31.5/19x33.5/24.5x39 GD units), verified end-to-end in a synthetic headless render; the supplemental table in `gd_render::assets` is the extension point for further 2.2 objects missing from the GDPlayer reference database.
- Custom headless `wgpu` renderer with offscreen render targets and PNG readback.
- External sprite-atlas/plist ingestion without committing proprietary assets.
- Static level sprite compositing from both the compact `object.json` metadata schema and the complete gdrweb object-metadata schema, including interactive orb/pad/portal sprite compositions that were absent from the compact database. Trigger/editor-only objects are suppressed through the trigger scene rather than rendered as gameplay sprites.
- Uniform/per-axis object scale, object opacity, rotation and horizontal/vertical flip transforms for root sprites and simple child parts.
- Initial background/ground color-channel rendering.
- Base/detail/black role tinting with primary and secondary color-channel inheritance, including static copy-channel and HSV resolution.
- Dedicated additive blending pipeline for metadata glow roles and channel blending flags using the original `GL_SRC_ALPHA, GL_ONE` blend behavior.
- Layered player icon compositing for cube/ship/UFO/ball/wave/swing primary, secondary and white detail frames through the stock 2.2 `GJ_GameSheetIcons` atlas, including reconstructed ship/UFO cube riders and fresh-installation default green/cyan colors. Level channels1005/1006 remain object references to player colors rather than save-data overrides; robot/spider currently use the cube fallback pending animated composite sprites, and save-file icon/color selection is unimplemented.
- Non-sRGB byte-space texture sampling and render-target compositing, matching cocos2d/OpenGL multiplication semantics; validated quantitatively against live Geometry Dash 2.2091 Stereo Madness captures, with dominant ground texels aligning at approximately `(0, 14, 160)`.
- Aspect-correct 360-unit-high gameplay projection: horizontal visibility now derives from output aspect ratio, matching live 2.2091 geometry (at 4:3 the ground line sits 75% down the screen and the default cube follows at 34.4% across, matching the original capture within a pixel). The stock `floorLine_001` strip is stretched across the gameplay width instead of the prior approximate rectangle.
- Foundational cocos2d gravity-mode particle execution: `dragEffect.plist` and `landEffect.plist` are parsed directly from 2.2091 resources; continuous player ground dust and alternating landing bursts execute plist lifetimes, velocity cones, gravity, size/color interpolation and additive blending. Particle start colors use the executable-reconstructed strengthened primary player color, the ground emitter uses the binary-derived contact offset, and landing systems use the decompiled position/flip/reset behavior. Randomness uses deterministic xorshift noise rather than the original CRT `rand()` stream, and activation/orientation behavior remains limited to upright non-flying ground contact.
- Camera zoom, offset and rotation transform support in the sprite projection path, coupled to fixed-step trigger execution in `render-level`; foundational static-camera centering and edge-camera clamps use the same runtime constraints as simulation.
- Foundational 2.2 UISettings object layout: target/reference groups, center and edge anchoring, group-parent deltas, screen-space projection above gameplay, and removal of UI objects from collision.

Not implemented / incomplete:

- The user-supplied 2.2091 `GJ_GameSheetGlow` atlas is now loaded, so exact stock additive glow frames render for objects such as spikes and block outlines. Runtime-synthesized glow remains only a fallback for frames absent from that atlas; exact legacy-asset coverage and glow filtering validation are still open.
- Exact color-channel inheritance, trigger-driven player-color override edge cases, lightness adjustment, copy-channel pulse interactions and exact area-tint ordering.
- Generated object glow, child-object hierarchies, animations and editor-specific decorations.
- Validation of the newly ported executable batch-depth ordering across main/detail sprites, blend states and player depth; remaining ordering gaps include generated children and effects outside the static object batches.
- Moving objects and trigger-driven visual state.
- Background/ground sprite geometry, parallax, line details and texture variation.
- Exact camera-trigger composition with the follow camera, static-camera exits and free-object camera modes. Static-camera/edge constraints and runtime camera reporting now propagate the aspect-correct viewport, but UISettings layout still uses the legacy reference-size reconstruction pending exact 2.2 anchoring validation.
- Ship/ring/death/dash particle variants, player streak trails, exact CRT random-stream parity, screen effects, exact UI layering/resizing behavior, text spacing and editor/helper rendering.
- Automated screenshot alignment, perceptual comparison and categorized pixel-difference reports.

## Asset policy

Original assets should be loaded from a legitimately available Geometry Dash installation or supplied asset package at runtime. They must not be committed to this repository unless redistribution rights are clear.

`../gd-level-viewer/assets` contains publicly distributed sprite sheets used by that project, but ownership and redistribution constraints require caution. Treat it as a local comparison input, not as redistributable project content.

## Comparison workflow plan

For equivalent level positions and input/camera state:

1. Capture original Geometry Dash output.
2. Capture the Rust renderer output.
3. Normalize resolution, aspect ratio and presentation timing.
4. Generate pixel-difference images.
5. Categorize differences by subsystem: object placement, texture, color, alpha, ordering, camera, animation or effect.
6. Track metrics while manually inspecting largest visible discrepancies.

## Known differences

The renderer can produce recognizable static object compositions for local comparison levels, but it is not yet visually equivalent to Geometry Dash 2.2. Major ordering, color, generated-glow, background/ground, animation, camera-effect and particle gaps remain.

- Mode-specific visual player rotation is reconstructed and advanced independently from collision hitboxes; airborne cube rotation now uses x64 oracle rotation speeds of 415.3846 degrees/second normal-size and 540 degrees/second mini, with gravity-dependent sign.

- Static level rendering now uses level-selected tiled background/ground textures, ground line coloring, black below-ground fill, and center-based internal camera projection.

- `render-level` supports optional fixed-step pre-simulation, rendering the resulting mode icon, visual rotation, mini scale, gravity flip, and follow-camera position. Player insertion now accounts for dynamically inserted background/ground sprites, fixing the regression where opaque environment layers could completely hide the player.

- Object rendering supports Geometry Dash 2.2 split-axis warp/shear transforms from keys131/132.

- Text object914 rendering decodes key31 base64url text and rasterizes centered bitmap-font lines using the level font setting kA18.
- Rendered objects and text now consume simulated move/scale/alpha/toggle trigger state; rotation-center orbiting and gameplay collision coupling remain incomplete.
- Rotate/scale trigger center orbiting is now represented in object positions; lock-object-rotation suppresses only visual spin, matching reconstructed semantics.

- Object sprites now use trimmed atlas frame dimensions and cocos-style signed trim offsets, including offset sign inversion under flips. This corrects composite decoration placement without yet implementing full child hierarchies or generated glow assets.

- Static object frame animations are now selected from `animations.json` using simulation time, including looping and non-looping clamp behavior; synchronized child/detail animation composition remains incomplete.

- Object color slots now implement reconstructed base/detail/color-object inheritance, object HSV keys 41–44, lighter channel 1012, per-slot opacity, and dynamic post-simulation channel state rather than only initial static colors.
- Pulse trigger rendering now applies RGB and HSV pulse envelopes to targeted color channels and object groups, including progress-scaled HSV strength, sequential same-target composition, exclusive replacement state from the trigger runtime, and main/detail-only gates.
- Area Tint trigger rendering now consumes per-object runtime tint state: RGB tints lerp toward live referenced channels by distance-scaled strength, HSV tints use progress-scaled transforms, and main/detail-only gates match the reconstructed slot filtering.

- Gameplay-invisible block/object ids now render with the reconstructed proximity flash: horizontal player distance within 120 units interpolates opacity from a 0.05 faint ghost to 0.95 near the player, and object key96 suppresses glow sprites.





Object opacity composition no longer squares property35 alpha: color-channel opacity is resolved independently and the object's static/dynamic alpha multiplier is applied once at sprite emission.

Sprite extraction now reconstructs untrimmed cocos frames using `spriteSourceSize` and `spriteOffset` before upload. This preserves authored content sizes for heavily trimmed objects (for example cogwheels and blade traps) instead of shrinking them to their cropped atlas rectangles. Rotated packed texels are restored counter-clockwise, matching cocos2d-x's rotated-frame UV mapping.

Cocos rotated sprite-sheet frames now use the width/height-exchanged sheet allocation before rotation. This imports frames such as `d_gradient_01_001.png` whose upright texture rectangle would otherwise fall outside sheet bounds; the local signal-drift render consequently reports no missing textures. Rotation direction now follows the documented cocos2d-x mapping, but still requires visual comparison against original gameplay.

Runtime-generated additive glow silhouettes are now synthesized for object glow frames absent from the supplied sprite sheets. The generated frame uses the source sprite alpha, a circular dilation kernel, target dimensions reconstructed from object metadata, and white RGB so color-channel tinting still applies. This removes missing glow textures in the local gamemode-test render, but the exact original dilation/blur filter is not yet reverse engineered and remains a visual approximation.

Background/Ground/MiddleGround triggers3029–3031 now update runtime environment IDs from key533. The renderer uses triggered background/ground IDs after pre-simulation, falling back to header values when no trigger fired. MiddleGround state is tracked but a middleground layer renderer, transition timing and activation oracle validation remain missing.

Hide Player1612 and Show Player1613 now control runtime player visibility, including renderer omission after pre-simulation. The renderer now emits both primary and dual companion mode icons when a dual player exists, with per-player position, mode frame, mini scale, gravity flip and visual rotation. Exact player2 color ownership, Hide/Show dual-player routing, transition ordering and oracle validation remain open.


### UI object foundation

UISettings object 3613 now reconstructs the decompiled startup positioning pass for group 51 relative to the main object in group 71. Keys 385/386 select automatic, center or edge anchoring; keys 387/388 apply the reconstructed screen-scale factors. Group parents anchor first and propagate their delta to the rest of the group. Positioned UI objects are removed from physical collision and rendered in screen space above the gameplay layer, independent of camera pan/zoom/rotation/mirroring. This is reconstruction-backed and unit-tested, but exact multi-display resizing, nested/group-edge cases, UI animations and executable-oracle validation remain incomplete.

### Camera shake foundation

Camera shake trigger 1520 is imported with duration/strength/interval keys 10/75/84, capped at strength 100, advanced deterministically and composited into the rendered camera offset. The noise sequence is a deterministic reconstruction rather than the original process-global `rand()` sequence; exact frame-update timing and randomized sign-mode behavior remain unvalidated.

### Static camera foundation

Static Camera trigger 1914 now parses keys 10/30/71/85/101/110/212/213/453/454/465 and implements a foundational center override: the camera tweens to the main object in group 71, honors the reconstructed axis-mode split, follows that object when key 212 is enabled, and key 110 exits static control. The resulting center constraint is shared by `LevelRuntime` and fixed-step `render-level` captures. Smooth-velocity blending, exact exit transitions, camera bounds interaction, edge/mode/free camera systems and oracle validation remain incomplete.

### Edge camera foundation

Edge Camera trigger 2062 now parses direction key 164 and target group 51. Directions are reconstructed as left/right/top/bottom camera bounds using the group's main object position, with dynamic trigger motion respected each tick and clamping applied after normal/static camera control. The same zoom-aware clamps are applied in `LevelRuntime` and fixed-step `render-level` captures. Exact interaction with level-height defaults, zoom-dependent padding, free/edge camera modes and oracle validation remain incomplete.

## Interactive player (2026-12-29)

`gdrt play` provides windowed interactive gameplay: full GameplayKernel simulation
at the canonical 240 Hz fixed step, keyboard/mouse input, death respawn, canonical
deadzone camera. Verified live on the VM display: level sprites, glow, spike
geometry and ground render recognizably; simulation confirmed advancing correctly
(player dies at the first spike of gamemode-test at the correct position).

Known v1 visual gaps: object color-channel tinting not applied (objects render
white-tinted), player icon frame composition simplified to a single base frame
(the layered validated `insert_player_icon` pipeline is headless-only for now and
the single-frame icon is not yet visibly correct in the windowed path), sprite
part offsets/scales approximate, no particles/text/trigger tweens. The correct
fix is extracting the headless compositing pipeline into shared form rather than
extending the simplified path.


## Interactive player maturity (2026-12-29, second pass)

The windowed `gdrt play` player advanced from simplified-v1 to near headless-parity composition:

- Object tints resolve through the shared color-channel pipeline (`part_tint` /
  `level_color_channels`, now crate-visible in `render_level.rs`).
- Environment composition matches the headless recipe exactly: parallax background
  tiles, black below-ground fill, 128-unit tiled ground row, floor line strip.
- Static object parts compose with the exact rotation-aware transform math
  (rotation-delta axis angles, independent 128/129 scale keys, frame-derived
  dimensions, placement offsets, flip composition).
- Player renders through the shared layered icon composer (vehicle plus cube rider,
  primary green / secondary cyan defaults) — the earlier "invisible player" report
  was a misdiagnosis caused by screenshotting the wrong window (the Wine-copy game)
  and by death-phase timing; the icon pipeline itself was correct.
- Stock 2.2091 drag/land particle emitters execute per step, primary-colored,
  cleared on respawn.
- Dynamic trigger transforms (move/rotate/scale tweens, group/area opacity) apply
  per frame to statically composed parts; texture uploads cached by frame name.
- Camera trigger effects apply: zoom clamping/constraints, offsets, shake,
  rotation, mirroring.
- Death respawn performs a full attempt reset: fresh kernel, fresh trigger runtime,
  fresh camera, player restored to start configuration.

Remaining windowed gaps: text objects, animated object frames, death explosion
particles, orb/portal pulse flashes, exact rotated-part motion during rotation
tweens (approximated as translation + part-local rotation), UI layer, shader
effects, and any pulse-flash object effects beyond static channel resolution.

## Official-level comparative validation (2026-12-29)

The 22 official main-level inner strings were extracted from the 2.2091
resources into `fixtures/official/` (gitignored — copyrighted game data,
local validation only). Two findings:

- **Legacy color headers**: pre-2.0 levels store colors as individual
  `kS29`–`kS38` header entries instead of the packed `kS38` channel
  string. The scene importer now falls back to the legacy key mapping
  (bg/ground/line/object channels/player colors), restoring correct
  colors for classic-era levels. Validated visually: Stereo Madness now
  renders with the correct blue background/ground palette.
- **Real-game comparison infrastructure**: the user-provided 2.2091 copy
  runs under Wine and is UI-automatable via xdotool (menu → level select
  → gameplay captured). First ground-truth gameplay capture obtained
  (Stereo Madness first-spike death, explosion fragments, NEW BEST
  popup). Confirmed layout correspondence with the engine render:
  correct spike glow, ground strip proportion, floor line, palette.
  Remaining comparative work: frame-aligned captures with matched
  viewport aspect, death explosion fragments (not yet implemented),
  attempt/NEW-BEST UI layer.

## Open calibration item: background brightness (2026-12-30)

A/B pixel comparison vs real 2.2091 Stereo Madness capture: my background is
uniformly dimmer than the real game (real dominant flat fill ~(32,41,182), mine
~(22,34,139) at matched positions; legacy channel 1000 = rgb(40,62,255) parsed
correctly from kS29). The gap is not a uniform scalar per channel, so either the
multiply happens in a different gamma space in cocos2d or the bg sprite uses
additional brightening. Suspect sRGB/linear multiply mismatch in the wgpu pipeline.
Needs a controlled experiment: single-color test level in the real game vs rendered.

## Lossless real-game color measurements (2026-12-30, decisive capture)

IMPORTANT: earlier video-frame comparisons were corrupted by x264 chroma loss.
Lossless x11grab captures of live 2.2091 Stereo Madness gameplay show:
- Background dominant flat fills: (32,32,150), (34,34,161), (36,36,172) — R==G
  EXACTLY in every sample. Brightest gridline pixels (44,44,209).
- Ground dominant: (46,46,215) bright rows, (9,13,158)/(11,16,198) darker rows —
  again R==G in the bright rows.
- But legacy kS29 parses to rgb(40,62,255) and kS30 to rgb(0,19,200) — R!=G in
  both. The real rendered colors are therefore NOT the parsed legacy values:
  either the legacy key semantics differ from the assumed 1/2/3=rgb, or the game
  re-encodes/overrides these channels. Inferred effective bg tint from texel-215
  flat fill: ~(38,38,178). Unresolved — next step is reading the kS29 parse path
  in the binary (string at file offset 0x788b20, single xref; kS38 at 0x78896c).
- Texture pipeline confirmed byte-space correct: textures Rgba8Unorm + non-sRGB
  surface = cocos2d multiply semantics exactly. Only the tint VALUE is wrong.

Reference capture: real gameplay pause-resume frame showed correct expected
spike glow bloom, player icon green/yellow two-layer composition, particle
trail — all matching renderer features already implemented.

## Legacy color key-4 lead (2026-12-30)

gdplayer-source docs_ref/color-string.md: color property key 4 is **PlayerColor** —
when set, the channel copies one of the player's icon colors instead of the static
rgb. SM's kS29 has 4_0. If 0 is a valid player-color index (not "none"), the bg would
copy player col1/col2 — explaining the R==G measurements (icon colors are usually
saturated single-hue). Alternatively 2.2 may treat absent kS38 differently for
official levels. Both hypotheses testable by reading the binary parse path or by
checking the player's configured colors in the cracked build (no save file persists,
so colors would be defaults: col1 green-ish, col2 cyan — green has g>r, so col1 copy
does NOT explain r=g; the mechanism remains open).


## CORRECTION: true gameplay color measurements (2026-12-30, same day)

The "lossless" measurements above sampled the PAUSE MENU violet overlay, not gameplay
bg — the r==g equality was overlay contamination. True gameplay measurements (capture
v4, death-explosion frame, pause fully dismissed):
- bg dominant fills: (42,30,161), (47,34,182), (43,31,166); brightest gridline (63,46,243)
- ground rows: (17,11,157), brightest (21,14,196)
- In BOTH, red exceeds green — but naive kS29 parse rgb(40,62,255) and kS30 rgb(0,19,200)
  have green exceeding red. The gridline-inferred bg tint ~(63,46,243) is close to
  rgb(62,40,255) — i.e. keys 1/2 SWAPPED vs the naive parse. But a universal key swap
  contradicts Back on Track's known pink theme (parsed 255,4,181 would become green-cyan),
  so the truth is unresolved: candidates are key reordering, a 2.2 remastered-color
  override for official levels, or a different legacy import path. The level files DO
  carry only legacy keys (no kS38) for levels 1-6, and their entries clearly match each
  level's classic theme colors. Resolution requires the binary parse path (kS29 string
  at file offset 0x788b20) or live memory inspection of the color channel structs.
- Pipeline remains confirmed byte-space correct; only the legacy tint VALUES are wrong.

## 2026-12-30 — Back-on-Track decisive color experiment + background tiling

- **No r/g swap mechanism exists.** Entered Back on Track in the real 2.2091
  (Wine): gameplay renders pure magenta — measured center (200,3,142) scales
  almost exactly from the kS30-era parse (255,4,181) at uniform texture
  multiplier ~0.78. If the Stereo-Madness hue inversion were a global r/g
  swap, BT would render teal (4,255,181). It does not. The swap hypothesis is
  dead; the legacy parse stays as-is.
- SM residual: real SM gameplay shows red > green where the multiply of the
  parsed (40,62,255) with the grayscale background texture predicts green >
  red. Since BT proves per-channel multiplicative tinting is correct, the SM
  divergence implies an additional color contribution in SM's background
  compositing specific to its channel setup — unresolved; candidate: color
  triggers active at level start, or 2.2-era remastering of SM specifically
  (SM is the level with the most 2.2 showcase treatment).
- **Background tiling implemented**: the texture now tiles in rows/columns at
  512-unit native density with horizontal GL_REPEAT semantics (per the
  createBackground decompilation) instead of one stretched tile. Measured
  brightness parity improved: at screen mid-height mine (33,52,216) vs real
  (52,38,200) — magnitude now comparable (previously 24,36,152). Hue ordering
  still diverges per the unresolved SM-specific contribution above.
- Navigation/verification path: ESC closes dialogs in the real game; arrow
  keys navigate the level select; Enter starts the level. xdotool click
  coordinates are unreliable for small buttons (input coordinate shift vs
  capture pixels unresolved); keyboard input is reliable.

## 2026-12-30 — Hue mystery SOLVED: legacy color triggers

- Stereo Madness contains 7 legacy bg color triggers (id 29); the first at
  x=135 fades bg from the start blue (40,62,255) to violet (158,3,255) over
  10s. All real-gameplay measurements showing red>green violet were of the
  TRIGGERED color — no inversion ever existed. Implemented ids 29-32 as
  color triggers targeting fixed channels (1000/1001/1002/1004) with the
  modern trigger key layout (7/8/9 rgb, 10 duration, 11 blend).
- Post-fix measurements: SM mid-screen mine (47,40,198) vs real (52,38,200)
  — near-exact. BT exact as noted above. Residual vertical-gradient
  differences (top of screen darker in mine) point to tile vertical
  alignment/gradient curve as the next refinement.

## 2026-12-30 — Fixed pixel-scale rendering discovery + bg tile scale

- **GD PC renders at fixed pixels-per-unit, not fixed visible height**: the
  background tile period measured identical (772px) in a 2560x1920 fullscreen
  and a 1280x720 window, and the cube measured ~113px in both. Larger windows
  literally show more of the world (a known GDPC community fact). Measured
  scale ~3.767 px/unit; render-level now derives visible height as
  height_px/3.767 instead of a fixed 360 units. The windowed player still
  uses the 360-unit camera pending validation of this model's effect on
  camera-trigger math.
- Background tile scale empirically fitted to 600 world units per texture
  repeat from live-capture mosaic comparison (the decompiled scale chain is
  bgScale = max(winW/480, winH/320) in design points, but the points/pixels
  conversion could not be pinned analytically; autocorrelation and visual
  sweep disagree somewhat, so 600 is a best-fit compromise). Vertical
  mirroring implemented (GL_MIRRORED_REPEAT per createBackground for most bg
  ids): alternate tile rows flip vertically.
- Remaining bg gaps: exact tile scale, vertical gradient correspondence
  (real shows brighter top region than mine), horizontal parallax factor.

## 2026-12-30 — Capture calibration correction

- The supposedly-resized 1280x720 game window was in fact fullscreen
  2560x1920 the whole time (wmctrl resize never applied): every capture
  was a crop of the fullscreen view. This invalidated the fixed
  pixels-per-unit hypothesis; corrected measurements (unrotated cube
  ~140px green fill of 1920px vertical -> ~158px sprite -> 5.3 px/unit ->
  360 world units visible) support the original fixed 360-unit visible
  height at all resolutions. render-level reverted to 360.
- Tile-scale sweep against correct fullscreen reference: 600 world units
  per repeat visually matches the real mosaic scale; smaller sizes produce
  visible mirrored-gradient banding that the real game does not show
  (with a 600-unit tile the mirrored row boundary lies outside the
  360-unit visible height). tile_size = 600 retained.

## 2026-12-30 — Death effect and motion streak parity

- Death explosion now includes the expanding additive shockwave bubble
  (procedural radial-gradient circle, bright core to 55% radius, ~0.4s
  lifetime) in both renderers, visually fitted against live captures.
- Secondary-layer explosion fragments scale by the icon frame ratio
  (26/121) so cyan pieces match composed-icon proportions.
- Motion-streak ribbon implemented: rotated additive segments along the
  last ~84 ticks of player positions through the stock streak_01 texture,
  matching the curved white streak visible in real jump arcs.
- Remaining gaps from live comparison: exact bubble expansion timing,
  trail width profile (real slightly softer), particle sizes vs real.
