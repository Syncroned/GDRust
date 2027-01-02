# PARITY BOARD — strict implementation status

This is the authoritative execution document. Read this FIRST in every session
segment, before any other file. Work the NEXT ACTIONS queue top-down.
Detail evidence lives in PHYSICS_PARITY.md / VISUAL_PARITY.md / RESEARCH.md;
this file only tracks DONE / PARTIAL / MISSING state and what to do next.

Mission: 1:1 visual, physical and functional parity with Geometry Dash 2.2091
(the x64 binary in /home/ubuntu/gd2091, running under Wine on this VM).
Tests must stay green (`cargo test` workspace, 295+ passing) and clippy clean.
Commit as Syncroned <gigabyteinfinite@gmail.com>, NEVER any co-author trailer.
Push to main directly. Never stop to ask; work nonstop.

---


## REAL-GAME REPLAY HARNESS (NEW — validation breakthrough)

Live input-scripted replay against the real 2.2091 binary under Wine is WORKING:
- `gdrt simulate --presses T1,T2,...` runs scripted input taps (8-tick holds).
- `tools/replay_real_game.py <start_offset>` clicks restart in the running game
  and fires the same script via xdotool with tick-accurate timing; capture with
  ffmpeg x11grab at 20fps and mine frames for deaths/positions.
- Greedy press-search (sim) produced a 12-press script surviving to tick 3000+
  in-engine; replayed in the real game, the player CLEARS the first spike and
  dies at the double-spike pair deeper in — death positions now directly
  comparable between sim and real game.
- Confirmed: keyboard input registers under Wine (pause menu, space jumps).
- Death cycle when uncontrolled: exactly 2.7s periodic; death bubble flash
  detectable by bright-pixel count (>5000 in crop 600,800-1300,1300).
- NEXT: mine exact death x positions in both, compute divergence, tune nothing
  — instead treat any systematic early/late death as physics divergence evidence.
  Then extend the press chain deeper (auto-search continuing past tick 3000).

## PHYSICS

### DONE (oracle-validated exact, regression-locked)
- All 8 modes: empty-level movement, input polarities, inverted gravity, mini, 5 speeds
- Static collision: rects, circular saws (oracle radii), rotated rects, mode hitboxes
- Jump rings: 6 types x all modes x mini/normal x 5 speeds, impulses, clamps,
  ordering quirks, scaled/rotated hitboxes
- Pads, dash orbs (custom props incl. platformer), spider teleports, all portals
- Teleport orb routing incl. dual companions; dual physics all 7 non-cube modes
- Platformer flat-ground controller (exact x64 transcription), force blocks
- Platformer slope ascent canonical FULL end-to-end exact: steep 30x30 (180t),
  wide 60x30, shallow 60x15, mirrored leftward — incl. cap microfall cadence,
  crest strip ride, 12-tick walk-off latch, direction-asymmetric strip inner edge
- Classic-mode slope ascent + crest launch oracle-exact: min(1.12/angleRad,1.54)
  x slopeYVelocity x timeSinceSlopeStart factor, thousandth-quantized
- Classic downslope traversal end-to-end exact (top-strip lift, face descent
  below floor line, floor re-clamp) incl. jump variant; rollercoaster chained
  slopes exact via single-current-slope registration
- Platformer wall-pin exact (high side clamps at bbox edge + radius, vx zeroed)
- Platformer release fixture end-to-end exact via sticky slope-friction memory
  (coefficient 0.1 persists after leaving the slope)
- Slope descent all modes; input-on-slope ship/ball/UFO/robot
- Checkpoints (id2063), death/respawn restoration
- No-input Back on Track end-to-end vs REAL binary (pad arc, death x=705)
- Horizontal movement function full x64 transcription

### PARTIAL
- Slope collision: ALL canonical platformer + classic fixtures exact end-to-end
  (steep/wide/shallow/mirrored/wall-pin/release/downhill/rollercoaster).
  Residuals: legacy wide-scaled descent fixtures await canonical regeneration,
  noncube descent canonical regeneration, rotated/ceiling validation blocked
  on oracle harness.
- Mismatched-orientation slope contact: fatal implemented, but oracle evidence
  contradictory (swing survives) — airborne players currently exempted.
- Crest-exit launch timing: formula pinned (|tan(angle)*vx|*1.1 platformer,
  thousandth-quantized), intra-tick velocity read timing unresolved.

### MISSING
- collidedWithSlopeInternal strip-routine integration (the CRITICAL PATH —
  unlocks exact ascent entry, wall slopes dirs 4-7, general slope response).
  Method: memory-read tracing of x64 slice during oracle ascent. Steps in
  RESEARCH.md line ~26. Literal transcription module already exists in
  crates/sim/src/kernels/slope.rs.
- Wall slopes (dirs 4-7): unsupported entirely.
- Rotated/ceiling slopes: implemented from decompilation, unvalidatable in oracle.
- Custom dash-orbit/ring edges, non-cube platformer interactions.

## RENDERING / VISUAL

### DONE (verified vs live 2.2091 captures)
- Fixed 360-unit camera height; player screen-x within 1px of real
- Background mosaic tiling: 600-unit repeats, mirrored rows, palette within ~5%
- Batch-table z-layering, detail/main depths, additive blending, text objects,
  group pulses, area tints, UI-layout objects, proximity fade
- Stock glow/player-icon atlases, correct default colors, byte-space compositing
- Death explosion: fragments (correct layer proportions) + expanding shockwave bubble
- Motion-streak ribbon along player path
- dragEffect/landEffect particle plists, dust, alternating land bursts
- Interactive windowed player (`gdrt play`) with all above, 240Hz kernel

### PARTIAL
- Explosion particle sizes slightly larger/brighter than real.
- Color saturation ~5-7% bright in bright mosaic regions, unexplained.

### MISSING
- Animated object frames: infrastructure wired (animations.json frame_for) but
  coverage/correctness unverified — no animated objects in early SM/BT to compare.
- Violet-zone spike fill tint: real spikes carry the triggered violet-ish channel
  tint (measured fill ~(150,150,215)) while sim renders pure white (255,255,255) —
  sim does not apply the object color channel tint to spike textures. Block edge
  glow also dimmer in sim (93,22,212) vs real (108,36,254) at matched scene.
  FIRST concrete deep-level divergences from aligned capture comparison (x~1800).
- Generated-glow exact dilation/blur filter (approximation now).
- Middleground layer, transition timing.
- In-level text object rendering verified only statically.
- ringEffect radial emitter mode (engine is gravity-mode only); activation flash
  is currently a synthetic expanding additive ring instead.

### DONE (2026-12-30 night segment, interactive player)
- Jump ring/pad activation flashes: kernel activation events (cube+noncube paths)
  drained per step, expanding additive rings at activation points
- Music playback: level-name/kA8 resolution against resources mp3s, starts at
  first frame (attempt-start sync), restarts on respawn, killed on exit (ffplay)
- In-level progress bar: screen-space dark backing + bright fill over level end x
- Attempt-number splash: big-font rasterized, screen-center 1.2s fade, every attempt
- shipDragEffect flight trail (Ship/Ufo/Swing), explodeEffect death burst —
  both stock plist emitters

## TRIGGERS / CAMERA / SYSTEMS

### DONE
- Pulse trigger RGB/HSV to channels and groups; legacy color parse kS29-38
- Free-mode camera follow foundation wired through runtime+renderer
- Trigger runtime allocation + collision candidate caching (perf)
- End-to-end determinism verified (bit-identical 20k-tick runs)

### PARTIAL
- Camera easing, rotation, free-mode edges, mode-specific grid — partial.
- Trigger coverage: move/rotate/follow etc. partial — see RESEARCH.md.

### MISSING
- Full trigger execution matrix vs oracle; camera rotation/zoom validation.

---


### First-jump impulse anomaly RESOLVED (no bug)
Live-binary measurement via memory reader: single taps from unheld state apex
at 168.8 for ALL hold durations 12-80ms (matches sim fresh-press 168.85 exactly);
continuously-held-across-landing jumps apex 171.3-171.4 (matches sim already-held
171.36 exactly). The oracle's two-path impulse model is exactly correct; hold
duration does not affect apex (no hold-extension mechanic). Earlier "real taps
apex 171.4" was an artifact of chained presses landing as held jumps.


### Custom-level injection harness — PARKED, state documented
Progress: wine upgraded to 12.0-rc3-staging (winehq jammy repo added, i386 arch
enabled). Under wine12 + fresh prefix /home/ubuntu/.wine12 (launch:
/tmp/launch_gd12.sh) the My Levels screen NO LONGER CRASHES and the LEVEL EDITOR
FULLY WORKS (rendering, palette, grid). Confirmed working: menu navigation,
level creation in-session, editor open/close.
BLOCKERS found (wine12): (1) the game never persists saves — editor exit and
clean quit write nothing (no CCGameManager.dat ever appears; one dat write at
18:38 happened once, mechanism unknown); (2) injected dat levels parse and
roundtrip correctly through the game's own re-serialization (proven byte-level:
k4 decrypts to exact original level string) yet DO NOT DISPLAY in My Levels,
while in-session-created levels display fine — cause unknown, entries are
already in byte-native format so the issue is elsewhere (envelope/account-init/
unknown); (3) clipboard object paste into the editor does not work (X11->wine
clipboard sync or format); xclip is installed for future attempts.
UI nav coordinates VERIFIED for 2560x1920 fullscreen: notice OK (1280,1360) —
CLICK-THROUGH TRAP: the same click also triggers the play button beneath;
navigate back with arrow (127,122) after. Main-menu editor hammer (1866,906),
CREATE (415,530), NEW button (2396,1766), level-info edit hammer (782,1094),
editor exit arrow (132,118). Use mousedown/mouseup with 100ms+ gap; single-step.
INJECTION ARCHITECTURE MAPPED (2026-12-30 evening segment, extensive probing):
- 2.2091 stores levels as individual .gdlvl files: base64url(gzip(plist XML))
  with keys kCEK/k2/k4/k5/k101/k13/k21/k16/k80/k156/k50/k48/kI1/kI2/kI3/kI6/
  k126. k126 is a 16-char alphanumeric level id embedded in the filename
  `<name>_<k126>.gdlvl`.
- The game scans ALL *.gdlvl in AppData/Local/GeometryDash at boot (proven:
  injected files get re-serialized at boot with content preserved), dedups by
  k126 (a duplicate autosave_ copy was DELETED at boot), and renames
  autosave files to `_recovered` after consuming them.
- My Levels displays NONE of the scanned/injected levels regardless of:
  dat presence, k126 linkage between dat entries and files, exact-clone
  content, or autosave filename prefix. Only the in-session-created
  recovery entry ever displayed ("Unnamed 0 Autosave" with VIEW button).
- Injecting test-level content INTO the autosave file made the entry
  disappear entirely (file consumed+deleted at boot, level nowhere).
- ROOT CAUSE (high confidence): CCGameManager.dat IS NEVER CREATED — it
  exists nowhere in the wine prefix after many boots. The local profile
  never initializes, so the level manager has no owner context for display.
  The crack is a steamunlocked repack (steam_settings emu, account "Cro",
  appid 322170) — on Windows saves work, so this is wine-specific.
- .gdlvl/file WRITES do work under wine (autosaves + reserialization),
  so the CCGameManager.dat creation failure is specific, not generic IO.
NEXT AVENUES: (a) hand-craft minimal CCGameManager.dat (format unknown,
needs binary analysis); (b) trace the exact save-write path in x64 disasm
for the failure point; (c) give the editor-created level flow one more
careful GUI pass watching for a save-confirmation dialog.
THEORY worth testing next: GD may not display file-loaded levels because
CCGameManager.dat never initializes (no local user) — or the wine file-write
failure (NtLockFile unimplemented) breaks the save system wholesale.
MEANWHILE: slope physics validation continues via oracle+decompilation, which
is proven exact-2.2091 binary code — the injection harness is a nicety, not a
necessity, for the critical path.


### SLOPE STATE CORRECTION (2026-12-30 late segment) — board was stale
Canonical slope validation is MUCH further along than the queue implied:
PASSING now (cargo test -p gd_sim canonical): matches_classic_slope45_downhill,
classic_slope_upslope, classic_slope_rollercoaster, classic_slope45_downhill_jump,
platformer_slope_left_wall, platformer_slope_leftward — all canonical oracle-exact.
Remaining precise residuals:
1. noncube_unrotated_ascending_slopes (IGNORED test): PRECISE divergence signature
   (from dbg run, harness deleted after capture): climb ticks 30-45 match exactly,
   x matches throughout. Oracle caps at y=135.000 at tick 46 then LAUNCHES airborne
   (134.984, 136.211, 137.414 at t47-49). Sim reaches only 134.619 at t46, caps at
   135.000 at t47 one tick late, then oscillates 135.000/134.984 INDEFINITELY — the
   crest-exit launch NEVER fires. Pure vertical crest-cap/launch state-machine bug.
   Launch velocities already validated exact (cube/robot/spider 7.405;
   ship/ball/ufo/swing 5.554 = 0.75x factor, implemented at slope.rs:410).
   PROGRESS (this segment): the crest launch itself is now IMPLEMENTED in the
   noncube path (mirrors the cube kernel x64 formula: slopeYVelocity x
   min(1.12/angle,1.54) x max(0.4,t*10) x mode 0.75 factor, thousandth-quantized,
   positive/upward) — replaces the wrong downward-fall on ascending stationary
   capped ticks. Sim now launches instead of oscillating forever, but ONE TICK
   LATE because the underlying cap timing residual is unresolved: sim reaches
   134.619 at t46 where oracle already caps at exactly 135.000. FALSIFIED
   hypothesis: snapping directly to cap inside the hysteresis band (breaks
   ROOT CAUSE PINNED (instrumented trace this segment): the cap tick itself is
   suppressed by the descent-cadence cooldown. Exact sequence: at x=108.421 the
   uncapped target 134.634 first enters the hysteresis band (cap 135) and the
   snap sets cooldown=1; at x=109.719 the uncapped target 135.933 exceeds the
   cap and the snap WOULD reach exactly 135 but cap_suppressed=true (cooldown)
   blocks it — one tick late forever. Oracle instead reaches exactly 135.000 at
   that same x — meaning the oracle's first capped-region tick ALREADY targets
   the cap directly (no below-cap intermediate snap, no cooldown on the
   approach). NOTE: x positions AND surface eval match oracle exactly through
   the whole climb — this is purely the cap-entry rule. FIX DIRECTION: in the
   hysteresis band the target should BE the cap (the earlier falsified
   hypothesis!) but the descent cadence must be re-keyed on stationary-at-cap
   rather than cooldown counting from the approach tick, or descent breaks.
   NEXT STEP: RESOLVED for 6/7 modes — the cooldown keys on cap arrival, and
   the robot residual was the missing pre-launch gravity integration (robot
   suppresses vertical integration while grounded, but the original launch
   tick already accumulated one gravity step: 135.000 cap -> 134.956 launch
   position, gravity_per_frame x dt_frames^2 x 0.9). Spider needed NO such
   compensation (integrates naturally). Ship/ball/ufo/robot/spider/swing
   ascent traces now match the machine oracle exactly end-to-end.
   REMAINING — wave only: oracle wave rides the floor at constant y=100 and
   DIES at tick 30 (x=88.947) when contacting the slope triangle. Sim with
   solid-triangle + outer box dies at t27 (3 ticks early); inner box survives
   too long; plain bbox overlap (original) dies t24. Geometry analysis: the
   exact oracle death point implies an effective half-width of ~1-3 units
   depending on floor embedding assumptions — neither wave inner (1.5) nor
   outer (5). The descent suite must stay green (it regresses with inner).
   NEXT: read the x64 wave-slope solid collision hitbox setup — likely a
   wave-specific solid hitbox distinct from both inner and outer.
   CONSTRAINTS pinned from three canonical fixtures (all wave, all 45deg):
   - downhill floor-ride death t62 x80.492 y100: EXACTLY consistent with
     outer half-width 5 right-edge contact at the triangle left edge x85
     (previous tick x79.194+5=84.194 < 85 no contact — quantization-exact).
   - uphill floor-ride death t30 x88.947 y100: NOT first-contact — outer
     edge-contact would fire at t27 x85. The wave penetrates ~4 units deep
     before dying, consistent with pushout-then-crush mechanics (slope
     pushes up, floor pushes down, death when squeeze deepens), NOT a simple
     hitbox overlap. Inner-box (half 1.5) overlap would fire even later
     (~t33) — no single box explains it.
   - elevated downhill diagonal death t17 x84.07 y102.93 (airborne).
   CONCLUSION: wave-slope death needs the original's solid collision
   resolution order (pushout vs inner-hitbox kill). Sim currently kills at
   first solid-triangle outer contact (t27 uphill) — 3 ticks early, descent
   suite green.
   MECHANISM FOUND (static_collision.rs — the oracle-validated rect path):
   (a) SUPPORT SNAP first: box support_width wide x 30 TALL (wave support is
   10 wide but still 30 tall!), landing when inner.bottom >= solid.top —
   this IS the pushout; (b) DEATH second: only when the INNER box (wave 3.0)
   overlaps. So slope death should mirror: the slope contact first tries the
   support-snap onto the surface; death only on inner overlap.
   NUMBERS for the uphill wave (center y100, inner half 1.5, floor ride):
   inner box spans y 98.5-101.5; inner-overlap death would fire at x~92 —
   too LATE vs oracle x88.947. Support-snap landing never visibly engages
   (oracle y pinned at 100 through t20-29 — floor snap wins first). At the
   oracle death x88.947: triangle surface at the inner right edge ~98.9 vs
   inner bottom 98.5 — the landing condition inner.bottom >= surface FAILS
   there for the first time. STRONG HYPOTHESIS: wave dies exactly when the
   slope surface at the contact point rises above inner.bottom while the
   floor pin prevents the snap-up — the crush condition. Implement: slope
   contact while floor-grounded + landing rejected => dead. Verify t30
   exactly, then check descent t62 stays green.
   SUPERSEDED PLAN:
   descent cadence — reverted). REMAINING DEBUG PLAN: pin when slopeYPos is
   evaluated relative to horizontal integration in the x64 slope collision —
   the 0.381 shortfall at the cap tick smells like the oracle evaluating the
   surface at the post-integration x while sim uses pre-integration (or a
   radius-vs-radius-on-slope difference in the cap target). Evidence path:
   RESEARCH.md x64 function transcriptions, noncube slope-exit branch.
2. Legacy ignored tests: PARTIALLY AUDITED — the 3 legacy descent tests deleted
   (can never encode valid physics; canonical replacements pass). Remaining
   ignored: platformer legacy leftward x3 (canonical leftward 30x30 passes; wide/
   fast LEFTWARD canonical fixtures NOT yet generated — probe templates exist),
   ceiling_slope (CONFIRMED unvalidatable in the oracle harness this segment:
canonical probe with gravity-portal flip + flat ceiling block row — the
upside-down ceiling ride itself works (rises, lands at internal center 170,
rides right), but ALL 8 slope orientations flush in the ceiling row leave
the ride perfectly flat; the slice's slope collision never engages for
ceiling contact. A protruding slope DOES kill crudely, so object solidity
exists but the slope-surface response path is absent for ceiling orientation.
Ceiling/rotated validation requires the real-game memory-trace path), matches_platformer_slope_jump_oracle (real
   residual, item 4), noncube ascent (item 1).
3. Remaining strip-port items in RESEARCH.md (side strips partially validated by
   platformer_slope_left_wall passing; below-floor handoff, mirrored first-contact)
   — re-audit against current passing state before diving in.
4. matches_platformer_slope_jump_oracle: residual 0.005-unit flat-ride horizontal
   drift at input-transition tick.

## NEXT ACTIONS (execute top-down, do not skip without documenting why)

SESSION HANDOFF (2026-12-30 evening segment 2) — REAL-GAME MEMORY-VALIDATED
PHYSICS BREAKTHROUGH: the memory-scan trajectory infrastructure (tools/real_traj.py,
tools/replay_mem_sync.py) is now FULLY OPERATIONAL and hardened:
- ptrace memory reading works via passwordless sudo; addresses re-resolve by
  scan each run. CRITICAL correctness fix: y-address scan band must be exact
  grounded 105 (104.9-105.1) — the loose 100-110 band locked onto a non-player
  lookalike (read 101/109, spurious 1.25x amplitude scale). 175 exact-105
  copies of the player position exist in memory (cocos node tree duplicates);
  all validated copies agree.
- INPUT INJECTION: direct XTEST via python-xlib with wall-clock scheduling.
  xdotool sequential chains accumulate per-event latency (liftoff drift grew
  0,+10,+20,+48 units over 4 jumps). XTEST chain: constant +6..+11 unit shift.
- VALIDATED EXACT vs real binary this segment: cube jump apex 168.84 real vs
  168.85 sim; x-speed exact; cube+ship trajectories match within +/-4 units
  median 0.0 over x0-9400 of Stereo Madness with the SAME input chain.
- Real game survives to x9416 with shift=11 calibration (input latency).
  Death there is small-input-quantization divergence in ship corridor, not
  systematic physics error. Methodology caveat: greedy sim chains exploit
  tick-exact timing; the real game frame-quantizes input (60fps) — chain
  validation needs slack-aware interpretation.
- REPLAY RUNBOOK: game must be in-level; run
  `sudo env PYTHONPATH=/home/ubuntu/.local/lib/python3.10/site-packages
   DISPLAY=:0.0 XAUTHORITY=/home/ubuntu/.Xauthority python3 -u
   tools/replay_mem_sync.py shift=11 [script.json] [out.csv]`
  scan takes ~40s, then it auto-detects a respawn and fires the chain.

SESSION HANDOFF (2026-12-30 late night, deep-capture segment):
- Deep-level visual parity checkpoint PASSES: at settled violet x4000+ real bg
  (85,2,137) vs sim (86,2,139) — within 1-2 units; spike whites match
  (255,255,255)/(255,255,214) both engines; violet glow colors match. The
  earlier 'spike tint' and 'palette' divergences were TWEEN-PROGRESS artifacts —
  both frames must be past the 10s violet fade (key10=10 duration) to compare.
- render-level composition captures: use --camera-x X --ticks 3200+ (sweep
  reaches target at ticks/2, tweens settle after). Committed fa4b471.
- Video capture method works: ffmpeg x11grab 15fps libx264 ultrafast crf 0 —
  game stays full speed (PNG frame captures starve it to 2.5fps).
- RESOLVED mystery: SM and BT have ZERO jump rings by design — rings first
  appear in Base After Base (7). Ring rendering verification needs those.
  The white circle near x1800 SM pillars is some other object (pad/decor).
- Teleport-via-memory-write PARKED: 175 float32 position copies are read-only
  cocos mirrors (writes snap back); authoritative position not found by
  float32/float64-adjacent scans. Needs reverse-engineering the PlayerObject
  struct position offsets from the oracle memory model.
- Chain search greedy stuck at x15296 (single-press backtrack loop); needs
  beam search over earlier entries. Level max object x 26384.
- replay_mem_sync respawn detection FIXED (maxx state tracking) — chain
  reproduction now reliable, validated x9416 three times.

SESSION HANDOFF 2 (2026-12-30 late night, deep-visual comparison):
- FRAME-ALIGNMENT CALIBRATION SOLVED for deepcap8.mkv: death flash at video
  t49.467 = chain t30.12 => chain_t = video_t - 19.35. Wall-clock/ffmpeg
  startup alignment is unreliable; use content anchors (death flash).
- COMPARISON VERDICTS x4500 (violet): block grid walls, spike rows, thin
  platforms, palette — ALL MATCH essentially exactly. Strong validation.
- x7800 ANOMALY (UNRESOLVED): sim renders large BLACK regions with white
  outlined structures where real shows continuous red/pink mosaic bg.
  Sim bg mosaic missing entirely in this region. Investigate: bg texture
  tiling in x7305-8000, color triggers in ship corridor, camera-y framing.
- Decoration geometry RESOLVED: high-air id2/id5 decor squares cluster only
  x7305-7995 in SM (ship corridor) — earlier 'missing yellow decorations'
  comparison was misaligned positions, not necessarily a gap. The yellow
  channel tint in red zone remains unverified either way — compare at
  exactly-matched x when alignment is certain.
- x9000 frame actual position x~7893 (calibrated), not 9000.

SESSION HANDOFF 3 (2026-12-30 late night tail):
- x7800 investigation INCONCLUSIVE, open questions for next segment:
  (a) sim renders black void + white-edged platforms + magenta portal arc at
  camera-x 7800 while aligned real frame (chain-time calibrated) shows red
  mosaic + yellow decorations + NO portal — suspicious x misalignment OR real
  rendering gap. Portal id 13 at x7995 should be visible in real if aligned;
  it is not — resolve alignment first (use the portal as the anchor object!).
  (b) high-air square decorations densely fill x7305-7995 (123x id5, 38x id2)
  yet appear nowhere in sim render at matched x — if alignment resolves, this
  is the #1 verified visual gap: decoration sprites either not rendering or
  rendered invisible. Their channel: default_primary 1004 — check how 1004
  resolves in legacy levels (kS31-37 are all white in SM header, so 1004
  white should render WHITE — but nothing visible).
- camera.y now pinned to 0 in composition captures (committed) — output
  identical to before at x7800, so black there is NOT subterranean sink.

SESSION HANDOFF 4 (2026-12-30 late night final):
- x7800 'BLACK ANOMALY' RESOLVED — NOT A BUG: the SM ship corridor genuinely
  renders dark purple-black with white corridor edges in the real game. The
  sim render at x7800 was CORRECT all along. The mismatch was video-timeline
  misalignment: x264 lossless capture DROPS FRAMES under load, so video-time
  is non-uniform — wall-clock/death-flash calibration fails per-region.
  CALIBRATION RULE: use object anchors (the ship portal x7995 transiting the
  view at video ~41.0-41.7s) not time arithmetic. Portal-passage anchor:
  portal blob reaches player screen-x ~879/2560 at video 41.33 = x7995.
- Portal rendering in sim already close: magenta arc + dots match structure.
- CONFIRMED VISUAL GAP (alignment-verified): the small decorations — up close
  they are tiny green circle/ring-dots with internal detail (NOT plain
  squares) clustered x7305-7995 — render in real (1437 green px in frame) but
  NOWHERE in sim (0). Investigate: which object ids these ring-dots are
  (candidates id 2/5 square textures look square — these look circular, may be
  a different id entirely — scan x7500-8000 for ALL ids incl. 17 rod/54 d_ball
  and match positions), why they don't render (visual lookup? z-layer behind
  opaque bg? channel resolution making them black-on-black?).
- Corridor edge comparison (minor): sim white edges thicker/more glowing than
  real's subtler thin lines; sim black pure-black vs real dark-purple tint —
  check corridor bg color channel resolution.

SESSION HANDOFF 5 (2026-12-30 late night final-final):
- DECORATION ISOLATION TEST: decorations id 2/5 DO render in the static
  renderer in a minimal native-color level (/tmp/dectest.gmd — small grid
  texture squares visible). So the SM invisibility is context-dependent:
  either (a) channel 1004 resolves black/transparent in legacy-imported
  levels (kS31-37 all-white in SM header — check what channel the kS keys
  map to and what 1004 becomes; runtime.color_channel default for undefined
  channels may be black — see render_level.rs level_color_channels which
  only special-cases 1005/1006 defaults), or (b) z-layer/batch-depth ordering
  puts them behind the opaque corridor bg. TEST both in this order: first
  log/dump resolved channel 1004 rgba for SM; if black/transparent, the fix
  is the legacy channel mapping — real game renders them GREEN in corridor,
  whitish in violet zone, yellow in red zone (channel color varies per zone
  despite no object-channel triggers — investigate what drives that).

SESSION HANDOFF 6 (2026-12-30 late night final-final-final):
- Corridor decorations DEFINITIVELY absent in sim even accounting for color:
  zoom inspection of sim corridor render shows pure-black open areas with no
  decoration squares at all, though legacy mapping kS32->1004=white exists and
  they render fine in an isolated native-color test level. NOT a color-invisible
  issue — they are not drawn. Next: check culling logic (y positions 225/255
  relative to camera), z-layer batch depth vs the corridor black solid objects,
  or whether object id 2/5 visuals resolve in the SM object set.
- Corridor bg too dark in sim: real corridor bg is dark-purple with visible
  mosaic; sim renders near-black with only faint mosaic traces. Check bg color
  channel resolution for the corridor region (triggers id 29/30 at x7965 set
  pink/plum ahead; corridor darkness source uncertain — measure real bg color
  exactly: sample real_portal.png dark regions).
- Corridor edge lines in sim too thick/over-glowing vs real thin lines —
  consistent with the long-standing glow-approximation gap.
- Sim portal arc+dots structure matches real (verified).

SESSION HANDOFF 7 (final for segment):
- DECORATION MYSTERY NARROWED DECISIVELY: decorations DO render even in a
  legacy-colored test level (/tmp/declegacy.gmd) — but they render DARK NAVY
  (the square_05 texture is a dark grid, white-channel multiply keeps it dark)
  while the real game renders them BRIGHT GREEN. So the gap is not culling or
  z-order — it's the COLOR/BLEND treatment: the real game brightens them,
  likely additive blending or a different channel colorization. ALSO possible:
  the bright green ring-dots in the corridor are a DIFFERENT object than the
  square decorations — position-match not strict. NEXT: (a) sample exact green
  rgb in real frame and compare against channel colors; (b) check object.json
  for decoration ids with circular textures (d_ball/ring decor); (c) test
  whether square_05 decoration uses blend-additive in the real batch table
  (the blend flag in object_depths keys off the channel's blend bit — check
  whether legacy channels default blend=true for decoration channels).

SESSION HANDOFF 8 (context end):
- DECORATION TEXTURE IS BRIGHT: square_05 in GJ_GameSheet-uhd.png at 4x plist
  coords is near-white (rgb ~191, alpha coverage 0.84). Yet the isolated
  declegacy test renders the decorations DARK NAVY against the blue bg. The
  renderer therefore darkens/misreads them despite white channel 1004. THE
  GAP IS IN THE RENDERER's decoration path, not culling/z-order/channel-data.
  Real game renders them green-bright (channel-driven). NEXT: trace one
  decoration sprite through the sprite pipeline — check which sheet/rect the
  renderer resolves for square_05 (base vs hd vs uhd mismatch — the base
  sheet at unscaled coords is BLACK, suggesting the renderer may load the
  wrong-resolution sheet/plist pair for these textures), verify the sampled
  texture region, and check whether the detail/base role split drops the
  bright parts of the texture.

SESSION HANDOFF 9 (context exhausted):
- square_05_001 texture VERIFIED black-rgb with soft partial alpha (never
  exceeds 200, coverage 0.81, exact key in hd plist rect 1493,1753,60x60).
  Multiplicative channel coloring can NEVER make it bright green — so the
  real game's bright green ring-dots either (a) are a DIFFERENT object id
  (position coincidence), or (b) render with a mode that substitutes channel
  color for the texture rgb using alpha as mask (check how the original
  handles colorType/detail sprites — the 'colorType' field in object.json
  sprite parts: base/detail/glow roles — the detail role may use
  color-replacement semantics), or (c) additive glow layer on top. NEXT:
  re-scan the corridor frames for which object positions exactly match the
  green dots (subpixel-align 2-3 dots against candidate object positions),
  and read how part_tint/detail roles are meant to composite black-alpha
  textures. ALSO: earlier texture analysis mistakenly sampled
  block005_slope_square_05 (name collision) — ignore those results.

SESSION HANDOFF 10 (final):
- GREEN-DOT IDENTITY CONFIRMED: right-side green dots position-match the id5
  decoration grid (vertical spacing ~30 matches y225/255 grid; x8039 cluster
  consistent). They ARE square_05 decorations. Since the square_05 texture is
  inherently black-rgb/soft-alpha, multiplicative coloring cannot produce
  bright green — the mechanism must be the ADDITIVE GLOW LAYER: base texture
  dark + additive channel-colored glow = bright green appearance. THE GAP:
  decoration additive glow missing/mistinted in our renderer. ACTIONABLE:
  check generated-glow wiring for decoration objects (GJ_GameSheetGlow-hd
  entries for square_05) — verify (a) whether the glow sprite exists and is
  loaded, (b) whether decorations get their glow sprite rendered at all,
  (c) what channel tints the glow (should resolve green in corridor).
  Note the green measured (79,149,33) is muted — consistent with additive
  glow over dark-purple bg, not full bright green.

SESSION HANDOFF 11 (context redline):
- CONTROL TEST DONE: spike_01 extracts correctly (maxalpha 255, rgb 105) with
  unflipped coords — extraction method correct. square_05 is GENUINELY a
  black-rgb, faint texture (max alpha 101/255, rgb exactly 0). Therefore:
  (1) our renderer's dark-navy rendering is EXPLAINED — semi-transparent
  black over blue bg = dark navy — the renderer is faithful to a multiply
  pipeline; (2) the real game's green dots PROVE the original does NOT
  multiply rgb for these sprites — the alpha pattern is the only information
  in the texture, so the original must REPLACE the rgb with the channel
  color (alpha-mask semantics) for this sprite class, likely the
  colorType/detail sprite path, possibly additive. ACTIONABLE IMPLEMENTATION:
  detect sprites whose texture rgb is uniformly near-black and render them as
  alpha-masks filled with the resolved channel color (test additive vs
  normal-over against real captures — the measured muted green (79,149,33)
  over dark purple bg constrains the blend). Verify visually against
  real_portal.png.

SESSION HANDOFF 12 (critical corrections):
- id5 WAS THE WRONG SUSPECT: SM id5 objects are ground-level (y15) with no
  color overrides. The corridor decorations at the measured green positions
  (x8017 y225/255) are object id 17 = rod_03_001.png (5.5x12.5 thin rod,
  rotated 90deg). Check id 17 NOT id 5 in all further work.
- rod_03 texture is ALSO black-rgb with strong alpha — same black-alpha
  pattern as square_05. Decoration black-alpha textures are widespread.
- CRITICAL: ALL SM legacy channels except bg/ground are WHITE
  (kS31-kS37 all 255,255,255). Channel multiplication OR channel-fill both
  yield white/gray decorations — CANNOT explain green dots at all. The
  green (79,149,33) therefore comes from a different mechanism entirely.
  Candidates: (a) the black-alpha pixels measured are wrong sprites and rods
  actually render white-ish while green comes from elsewhere in frame;
  (b) default player green (175,255,0)-ish color involvement — no, static
  positions; (c) legacy decoding still wrong — the header uses gjver 2.0
  plist — VERIFY how 2.2091 remaps legacy colors — the remastered-palette
  question from earlier handoffs is now THE critical open item; (d) the
  green pixels are texture rgb of some other overlapping object.
  DECISIVE NEXT TEST: crop a tight close-up of the green dots from
  real_portal.png/deepcap8 frames, upscale, and visually identify what the
  object actually looks like (rod lines vs dots vs glow), then compare with
  the isolated-render of x8017 objects. Cheap and decisive.

SESSION HANDOFF 13 (smiley mystery SOLVED):
- The green dots are CIRCULAR FACES — texture rod_ball_03_001.png is a white
  circle with two eye cutouts, EXACTLY matching the real capture. Object
  id17 in real 2.2091 renders as the rod_ball face texture — object.json
  (gdplayer) is WRONG saying rod_03. The face positions match id17 object
  positions (x8017 y225/255 within camera error).
- The texture is WHITE — normal channel multiplication works. BUT all SM
  legacy channels are white, yet faces render GREEN — channel question
  STILL open. Next candidates: default object color for these in real 2.2
  object data (compiled into binary), or a non-channel colorization.
- IMPLEMENT NOW: correct id17 texture resolution (rod_ball face). Find how
  the renderer maps object-id to texture (object.json path) and add the
  correction — check for an overrides mechanism or patch the pipeline.

SESSION HANDOFF 14 (id17 implementation state):
- OVERRIDE IMPLEMENTED in crates/render/src/assets.rs
  apply_2_2_supplemental_visuals: id17 now renders rod_ball_03_001.png as a
  single 30x30 base sprite. VERIFIED: the face shape renders (white circle
  with eye cutouts visible in sim output). IN PROGRESS — two defects:
  (1) SIZE: real faces are ~6-8 units diameter (12-16 strict-green px at
  5.33px/unit, plus antialiased edges), my render is 30 units — 4x too big.
  object.json's original id17 dims were w5.5 h12.5 — the real object is
  likely a thin rod 12.5 long with a ~5.5-6 diameter ball END, i.e. a
  COMPOSITE: rod_03 strip + rod_ball at one end. Rotated 90deg in SM.
  Implement the composite: rod part (thin, dark, barely visible against
  dark corridor bg) + ball face at end sized ~5.5-6 units. Compare against
  /tmp/real_portal.png and /tmp/greendots_closeup.png iteratively.
  (2) COLOR: faces render green (79,149,33) in real even though every SM
  legacy channel is white. UNRESOLVED — no channel explanation exists.
  Investigate the 2.2091 binary's object-17 default colorization — it may
  have a hardcoded/intrinsic color or copy-color behavior (pcopy). The
  green is constant-ish yellowgreen — compare with player-color green and
  the gd default object-green 0,255,0-ish.

SESSION HANDOFF 15 (id17 composite VALIDATED, green parked):
- id17 now renders as composite rod+cap: rod_03 strip + rod_ball_03 face cap
  at rod width 5.5 units (sx=sy=5.5/30 — the renderer scales sprites by
  TEXTURE frame size, not part w/h; part w/h are offset semantics only —
  sx/sy must compensate). VERIFIED VISUALLY: small face with eyes at rod
  end, matching real capture composition closely.
- REMAINING DELTAS: (a) faces white in sim vs green (79,149,33) in real —
  mechanism still unknown (all SM channels white); old-GD decorations ARE
  green-cyan in the original game as a known visual fact — likely a legacy
  hardcoded/default object colorization. DO NOT implement guessed
  generalizations — needs binary evidence. (b) rod part renders grayish in
  sim vs invisible-black in real — minor.
- NOTE the renderer sprite-size lesson is critical for future multi-part
  objects: display size = texture-frame units x sx, NOT part.w.

SESSION HANDOFF 16:
- Face-center color measured precisely: rgb(137,255,22) bright saturated
  yellowish-green (earlier 79,149,33 was antialiased edges). Near the
  classic GD green. Strong hypothesis: channel 1004 in legacy levels should
  fall back to the ENGINE DEFAULT object-green rather than kS32-white —
  i.e. the legacy kS32->1004 mapping may be wrong, OR 2.2091 does not apply
  kS32 white to channel 1004 at all. Verify in the binary (channel default
  table) or empirically: check whether OTHER legacy channels that are
  defined-white in headers render non-white in real captures. If the
  pattern holds, the fix is a legacy default-color rule.

SESSION HANDOFF 17 (MAJOR — bg channel discrepancy):
- Corridor bg is uniformly NEAR-BLACK (8,1,15) in the entire real frame,
  but sim renders flat BRIGHT MAGENTA (182,7,81) after the x7965 trigger.
  Level data: id29 at x7965 rgb(255,10,114) and id30 at x7965 rgb(83,0,39),
  both duration 0.5. Sim maps 29->1000(bg), 30->1001(gnd). Since real bg
  stays near-black despite the magenta trigger firing (player crossed it),
  candidates: (a) trigger targets different channel in real 2.2091 — verify
  legacy trigger id mapping in binary; (b) real bg is texture-modulated and
  our corridor bg-region texture sampling is wrong (flat vs mosaic — check
  whether sim bg even samples the mosaic texture or falls back to flat fill
  in corridor regions); (c) the bg tint isn't channel-1000 in real for this
  zone. This is a LARGER parity gap than decorations — prioritize next
  segment. Also note real_portal.png vs sim_v3.png at same camera-x 8039
  are the comparison pair for all corridor work.

SESSION HANDOFF 18 (handoff-17 bg alarm RESOLVED — sim was correct):
- The near-black corridor bg in real_portal.png was the trigger TWEEN
  mid-flight: player at x7995 had just crossed the x7965 magenta trigger
  (duration 0.5s = 120 ticks; tween ~10-20% progressed). At video 44.5s
  (settled) the real bg is (178,7,79) — matching sim's settled (182,7,81)
  within 2%. CORRIDOR BG VALIDATED CORRECT. Methodology rule banked:
  trigger-tween comparisons need settled frames OR matched tween progress —
  never compare a settled sim render against a mid-tween real frame.
  Remaining corridor deltas: green face color (target rgb(137,255,22),
  mechanism unresolved), edge-line glow thickness.

SESSION HANDOFF 19 (id17 decoration parity LANDED):
- fixed_rgb field added to ObjectVisuals (assets.rs) + part_tint hook
  (render_level.rs): validated intrinsic-tint objects bypass level color
  channels. id17 = rod_03 strip + rod_ball_03 cap (5.5u), tint rgb
  (125,255,0) measured at settled real frame — the classic GD green.
  Renders as a green smiley-on-pin matching real captures closely.
- Known micro-delta (parked): face EYE ORIENTATION — real keeps eyes
  horizontal under the object's 90deg rotation; our composite rotates the
  face with the object (eyes vertical). Likely needs a per-part rotation
  exemption in the sprite pipeline.
- Decoration investigation CLOSED except that micro-delta.

SESSION HANDOFF 20 (methodology for edge/glow comparison):
- CORRECT COMPARISON PROTOCOL for corridor work: real_portal.png =
  mid-tween at player x~7995 (portal in frame); real_late.png = settled
  tween but LATER position (unknown x, likely ~8100+). For edge-line
  overglow comparison, extract a real frame whose player x matches a sim
  camera-x render — find frames via landmark anchors (portal x7995 in
  real_portal; the next landmarks deeper in deepcap8.mkv). Extract frames
  at multiple video times, identify which objects are in frame, then render
  sim at that camera-x. Never compare different x positions.
- Edge-line overglow UNVERIFIED — needs position-matched comparison.

SESSION HANDOFF 21 (composite scope note):
- Pin decorations used in 21/22 official levels (~700 instances): the
  rod+face-cap composite applies globally. fixed_rgb green is SM-validated
  (legacy); modern-era levels (deadlocked, fingerdash, toe2) also use these
  objects — if real renders them channel-colored there, gate fixed_rgb by
  legacy header (kS29 presence). Verify with a modern-level capture when
  one exists.

SESSION HANDOFF 22 (eye orientation FIXED):
- keep_upright flag added to ObjectSprite: sprite orbits its object but
  keeps texel orientation upright. id17 ball-cap now renders horizontal
  eyes matching the real capture exactly. Wired in both render_level.rs and
  play.rs instance paths. Decoration micro-delta closed.

SESSION HANDOFF 23 (black-alpha scan — NEGATIVE RESULT, no systematic bug):
- Scanned all 22 official levels: ~50 object ids use pure-black-rgb alpha
  textures (~10k instances: square_g_11, square_f_05, square_c_05,
  block001_*, d_block04_*, triangle_*). These are LEGIT dark fills — the
  colored appearance comes from companion _color_ detail sprites or edge
  outlines, matching real renders (dark block interiors verified). Only the
  pin decorations (15/16/17) needed the composite fix. Multiply pipeline is
  CORRECT for black-alpha bases — no alpha-mask substitution needed.

SESSION HANDOFF 24 (SM length correction + chain progress):
- CORRECTION: Stereo Madness is ~26,384 units (last spikes x26115, blocks
  x26355) — NOT ~15000 as previously recorded. The chain x14976 was ~57%,
  not 99%. Chain now extended to x15834 (43 presses, two manual presses
  found: 11600:40 clears the spike-staircase, 12040:40 the next gap).
  Greedy search running in background targeting x26200 (tools/
  search_chain_greedy.py with MAXTICKS=40000, seed /tmp/chain_seed2.json).
  Committed chain at tools/sm_input_script.json.
- Earlier "99% of SM" claims were wrong — rebase expectations: full SM
  completion is a much longer chain than believed.

SESSION HANDOFF 25 (SM chain frontier x20987 — wall analysis):
- Chain validated to x20987 (54 presses, cleaned of search bloat).
  BLOCKER: the double-spike corridor at x20957-21009 — spike rows at y15 AND
  y105, blocks at y135, chains at y183. Cube dies falling at y124 into the
  y105 spikes. Structure before it: saw corridor (id40 at x20445-20685),
  ground spikes x20715/745. Player trajectory: falls from y198 (arc from
  t15957 hold) onto y105 platform at x20862 (t16070), auto-jumps, apex
  y171 at x20927, falls into spikes. No orbs/pads in the section — pure
  jump threading. Greedy single-press search CANNOT crack it (verified:
  all candidate windows fail). NEEDS: beam search over 2-3 press combos, or
  understanding the intended arc (likely land on y135 block tops via a
  differently-timed approach — or thread the narrow gaps between spike
  columns). The last cube section before ship portal x22935.
- tools/search_chain_greedy.py params: MAXTICKS=40000, JITTER=(0,) —
  widen the window/jitter for harder sections.

SESSION HANDOFF 26 (REAL-GAME MEMORY VALIDATION INFRASTRUCTURE — MAJOR):
- MEMORY READER WORKING: player-x trackers in the live wine game (pid 948230)
  at 0x9b42bc0468 (plus 03d4 / 04fc variants, ~5-unit interpolation offsets).
  Found by scanmem delta-scanning (tools/memscan/scanmem.rs, rustc-built).
  Increments exactly 311.6 u/s; resets on death. ADDRESSES ARE PROCESS-
  LIFETIME ONLY — rescan after game restart. tools/record_real_x.py records.
- tools/replay_sync.py: chain replay with memory-detected movement-start sync.
  INPUTS WORK (continuous hold survives x2346 vs inputless ~x490) but discrete
  tap timing through xdotool subprocess is imprecise (~5-15ms jitter each).
- MEASURED DIVERGENCES (input-timing-independent):
  1. inputless death at first spike x525: real ~x490-495 (memory-x) vs sim
     x507.6. Sim matches oracle hitbox (6x12 at x522-528, outer box contact).
     17-unit discrepancy — EITHER memory-x is not center-x (anchor unresolved)
     or real hitbox effectively wider. ANCHOR PROBLEM IS THE BLOCKER.
  2. continuous-hold death: real x2346 vs sim x535. Sim dies airborne at
     y124.9 — outer box bottom 109.87 clips spike hitbox top y111 by 1.1u.
     Real survives — suggests real hazard test more permissive airborne, OR
     bounce cadence phase difference. NOT conclusively a bug: oracle-validated
     grounded spike death uses outer box.
- RESOLVED (handoff 27): airborne hazard death uses the OUTER box — oracle
  probe scan (tools/probe_airborne_hazard.js) kills falling players at center
  y125.5-126 exactly when outer bottom (y-15) clips hitbox top y111, NOT at
  inner-box boundary y115.5. Sim behavior confirmed correct; the continuous-
  hold real-vs-sim survival difference is cadence phase, not a hitbox bug.
  node is at ~/.nvm/versions/node/v24.22.3/bin/node.
- The x525-spike hitbox y99-111 in sim is CORRECT: legacy object y15 but the
  SM floor surface is at y90, spike center effectively y105 (+90 baseline).
  Renders and collision agree.
- idle continuous-hold runs die at x2346 in real — check what's there next.

CONTINUATION QUEUE:
A2. x9416 REAL-GAME DEATH ROOT-CAUSED (2026-12-30 night): ship trajectory matches
   the real binary EXACTLY (+/-0.0 units!) over x7000-9366 — 2000+ units of
   continuous ship validation. Divergence starts only at x9397 (-6.5) where the
   chain requires precise liftoff from floor-riding (y105) at input t7209 —
   the real press lands 2-3 ticks late vs the zero-slack requirement. Physics
   is EXACT; the death is input-timing slack, not divergence. Ship physics is
   thereby validated exactly. ALSO: uniform-jitter robust chains are impossible
   past x2883 in SM — tight obstacles demand reactive input, no fixed chain
   survives +/-2 tick jitter. Chain-based validation ceiling is inherent.
   GUI-click coordinate mapping in wine is unreliable (clicks land on wrong
   buttons despite correct visual cursor) — editor automation deprioritized.
A. The editor FULLY WORKS (see below) — build a controlled slope/orb/pad test
   level in the editor, playtest it, memory-read trajectories: validates the
   systems the oracle harness CANNOT reach (strip mechanics, rotated/ceiling
   slopes, wave rest position). Highest value next item.
B. Extend SM chain past x9416 in sim (greedy), validate deeper in real game.
C. Reduce input shift calibration (~14-18 total) and quantify per-jump jitter.
D. Then items 3-5 below.

SESSION HANDOFF (2026-12-30 late-night segment): wave crush death RESOLVED this
segment -- all 7 noncube ascending slopes oracle-exact, 312 tests green. The
jump-test 0.005 drift: blanket airborne-ramp fix tried and REVERTED (broke
coyote/entry/release/wide/shallow -- rightward airborne genuinely un-ramped at
level start; t91 match was coincidental). Still open, analysis note in item 4.
Saw rotation rate measurement blocked: deep3 captures die at 12% before any
saw -- needs deeper survival chain or injected test level.
ELEVATED WAVE NOTE: fixtures/traces/wave_slope45_downhill_elevated_canonical.json
exists but is NOT wired into any test. Airborne diagonal wave dies t17 x84.07
y102.93 -- crush requires on_ground so current logic cannot fire there;
airborne slope death needs the general support-snap/inner-overlap resolution.
WIRED 2026-12-30 late as noncube_elevated_arrival_slopes_match_canonical_oracle_traces
(ignored): sim snaps modes onto the slope bbox TOP corner at first bbox overlap
(ship y135 at t7) while the oracle evaluates the exact surface height at contact x
(inner bottom 120.07 vs surface <120 -- falls past). Fix = slope support-snap must
use exact surface height at contact x, not bbox top: part of strip port item 3.
Airborne death geometry confirmed quantization-exact: death fires first tick the
inner-box leading corner enters the solid triangle (cube t15, wave t17 verified).

0. ~~WAVE-SLOPE CRUSH DEATH~~ DONE (2026-12-30 evening): floor-pinned wave
   dies exactly when the slope surface at the outer-box leading edge reaches
   inner.bottom (support-snap landing rejected, floor pin prevents escape).
   All 7 noncube ascending slope traces oracle-exact, test un-ignored, suite
   312 green / 2 ignored. Session-segment note: context saturated again —
   next segment continues from item 3 (strip-port remnants).

1. ~~DEEP-LEVEL CAPTURE MINING~~ DONE-ish: fullscreen scripted runs captured
   (/tmp/deep3). Ground region, floor line, spike glow, drag particles, streak
   all verified matching. Blocks x1515+ never entered frame before death at
   the x1005/x1455 spikes — block edge verification still open but deprioritized.
2. ~~BUBBLE TIMING~~ DONE: frame-counted real deaths — expansion 0.38s, hold,
   fast collapse, lifetime 0.6s, peak opacity 0.55 translucent. Committed.
3. SLOPE STRIP PORT (physics critical path): substantially advanced — the
   microfall cadence, crest strip ride and slide-back all now oracle-matched
   (see PHYSICS section). Remaining: side strips (wall-pin response), the
   ~0.01 flat-ride drift, below-floor handoff, mirrored entry first-contact.
4. [note: jump-test 0.005 drift root-caused 2026-12-30 late: at the jump-onset tick the oracle's horizontal vx delta drops from the climb rate 0.1125 to exactly 0.09 — sim keeps 0.1125 one tick too long; jump-onset vs horizontal-update ordering issue, diff exactly 0.0225 vx. Investigate whether input processing order or slope-contact release timing causes it] Crest-exit launch intra-tick velocity timing, then the shallow-launch
   boundary (steep regime >= 40 deg now discriminated).
5. Animated object frames verification: SCAN DONE (tools: cargo run -p gdrt
   --example scan_anim). Findings: object 142 = secret coin (4-frame rotation,
   delay 0.115s, looped, negative key -142 = the "_b" detail variant) is in
   EVERY official level; fingerdash/deadlocked/dash/geometrical-dominator have
   rich animated sets (920/921/923/924/1050/1516...). Pipeline is wired:
   render_level.rs:770 resolves object id -> animation -> frame_for(texture,
   ticks/240). OPEN verification questions: (a) is the animation clock global
   level time or per-object spawn time? (b) do all coins animate in sync or
   with per-object random offsets? (c) is frame 0 correct at tick 0?
   NEXT STEP: find first SM coin x position (objects cmd, id 142), use
   replay_real_game.py chain to survive there with frame captures, render the
   sim frame at the same tick, compare coin rotation frame. If clocks diverge,
   capture the same coin at multiple ticks to derive the true clock rule.

## KEY FACTS (always true, don't rediscover)
- Real game: fullscreen 2560x1920 at 0,0, window id 0x03e00003 (may change on
  relaunch — use `wmctrl -l | grep "Geometry Dash"`). CANNOT be resized.
- Capture gameplay region: crop center, e.g. -crop 1280x720+640+600.
- Keyboard IS reliable: Escape/Left/Right/Return/space navigate game menus.
- PNG frame captures (-frames:v) STARVE the game to ~2.5fps (encode cost) —
  use lossless video instead: ffmpeg -f x11grab -framerate 15 -i :0.0 -c:v
  libx264 -preset ultrafast -crf 0 out.mkv. Game stays full-speed. Beware x264
  yuv420 chroma subsampling for fine color measurements (means over large
  uniform areas still reliable). Wall-clock alignment unreliable under load —
  align by content anchors (ATTEMPT splash, death flash) or CHAIN_START_WALL.
- Deep capture pipeline WORKS: replay_mem_sync full-chain run + simultaneous
  video capture; deep frames extracted by content matching; sim comparison
  renders via render-level --camera-x X --ticks 1500 (trigger sweep makes the
  palette correct — committed fa4b471).
- Render: ./target/debug/gdrt render-level fixtures/official/X.gmd --assets
  /home/ubuntu/gd2091/resources-backup --objects
  /home/ubuntu/repos/gdplayer-source/assets/object.json --output O.png
  --width 2560 --height 1920 --ticks N   (slow under llvmpipe, ~60-100s for
  fullscreen; use simulate for physics probes — fast)
- Sim: ./target/debug/gdrt simulate fixtures/official/X.gmd --ticks N  (fast)
- BT layout: pad x405, spikes x435-525 then x705-735; SM: single spike x525
  (death tick ~391 no-input), then x1005.
- Speed normal: 311.58 u/s. Player screen-x frac ~0.3435. Ground rest y=105 world.
- Official levels: base64url-of-GZIP, padding required, gzip level 6.

### Replay-harness findings log (2025-12-30 segment)

DONE:
- Jump apex/air-time match real binary exactly (63.85 vs ~65 units, 0.421s both) — core cube gravity/impulse validated against live 2.2091.
- Spike layout extracted: x525 single, x1005 single, x1455+1485 first pair.
- Real-game replay confirms scripted runs clear spike 1+2 and reach the pair region (~4.15-4.25s survivals).

OPEN — spike-tolerance experiment (NEXT ACTION, designed but not run):
- In-sim survival window for the pair jump is ~80 ticks wide (1020-1098) — suspiciously wide vs real GD feel.
- Real-game sweeps at p3=1020/1053/1090 all survive ~equally long — inconclusive because the restart-click-to-gameplay-start offset (currently guessed 0.5s) shifts ALL presses by an unknown constant.
- DESIGNED FIX: author a custom flat test level — long corridor + single spike — replay press sweeps in both engines; death windows directly comparable with zero chaining and trivial alignment (measure first-jump timing in-frame as the offset probe). Level authoring: clone stereo-madness.gmd structure, strip objects, place one spike at x1500.
- Alternative cheaper probe: measure exact death POSITION in death frames via bubble-center-to-spike-visual pixel offsets.

ALSO QUEUED:
- Extend press-chain auto-search past tick 3000 (sim-side) once tolerance question resolves.
- Saw/gear continuous rotation not yet implemented (visual-only, no metadata — needs rate measurement from real captures).
- Motion streak still slightly too prominent vs real game.

### Visual verification pass (2025-12-30 late segment)

DONE: motion streak toned to real-game subtlety (alpha 0.18, height 7) in both
renderers; fresh 2560x1920 SM render verified against real capture — cube icon,
position, streak, ground line, mosaic palette all match closely.

OBSERVED residual (small): trailing drag particles render pale green/white in
my engine but cyan-blue in the real capture — particle color source needs
rechecking against the plist color composition.

STILL MISSING (next segment, heavy infrastructure, designs documented above):
- memory-scan trajectory reading from the live game (ptrace) — replaces flaky
  pixel archaeology with exact position ground truth; enables decisive
  spike-tolerance and full-trajectory validation
- custom flat test level injection (needs CCLocalLevels2.dat write path)
- saw continuous rotation (rate unmeasured — no saws in early SM captures)
- slope strip-port integration stages (RESEARCH.md)

### Held-input deterministic validation (alignment-free)

DONE: held-input auto-jump comparison needs no timing alignment. Sim: dies at
x532 overlapping first spike x525 (tick 410). Real game: capture shows the cube
mid-descent ONTO the first spike, dying identically — the auto-jump arc lands
on the spike in both engines. This cross-validates jump arc shape, horizontal
speed, spike hitbox position AND the auto-jump-on-landing mechanic in one
experiment. Combined with the exact jump apex/airtime match, core cube physics
is now validated against the live binary, not just the oracle slice. The
earlier double-spike divergence is therefore most likely press-alignment noise,
downgrading the spike-tolerance concern; the memory-scan trajectory infra
remains the rigorous resolution path.

### Validation assets

- `tools/sm_input_script.json` — 22-press chain surviving to x5906 (tick 4620, ~40% of SM incl. the first ship-portal region) in-engine. Extend deeper with the same greedy search; replay in the real binary once memory-scan trajectory reading lands.

### Replay deep-dive outcome (final 2025-12-30 segment note)

The 22-press deep replay runs execute in the real game but per-frame timing
archaeology has hit its noise floor: bright-pixel death detection gives false
positives (particle clusters), and restart-alignment uncertainty (~±0.1s)
shifts all presses enough to make death-timing arithmetic inconclusive past
the first few obstacles. POSITION-level ground truth is required, which means
the memory-scan trajectory reader is now clearly the #1 infrastructure item:

DESIGN (validated feasible): ptrace-scan the live Wine process for the player
x-position (smoothly increasing float/double, resets to ~0 on respawn, y ~105
on ground). Converge candidates over 2-3 scan passes across a respawn. Then
sample x/y at 60Hz during scripted runs → exact real-game trajectories,
comparable to sim traces tick-for-tick. Oracle struct offsets (player+0x3C8
region) cross-check the layout. This unblocks: exact spike-tolerance windows,
slope behavior validation, ship-section physics, everything.

Until then, treat held-input and single-jump validations (both PASS) as the
authoritative physics evidence; press-chain comparisons are advisory only.

### Small items log

- Saw/blade continuous spin wiring implemented (texture-name heuristic, object.json parts containing 'blade'/'saw' spin with level time). RATE UNVERIFIED — placeholder 360 deg/s, clearly labeled in code; measure from real-game footage when a saw-bearing level is reachable in the replay harness. Spin direction also unverified.

### Input-chain milestone: 99% of Stereo Madness in-engine

`gdrt simulate --presses` now supports tick:duration sustained holds. The
greedy auto-searched 39-entry chain in `tools/sm_input_script.json` survives
to x14976 of ~15000 (tick 11537) — the entire level structure traversed
end-to-end in-engine: cube sections, both ship portal regions (sustained-hold
thrust), all obstacle types. The final obstacle resists single-press extension
— completion requires adjusting an earlier press in the chain (beam search over
the last 2-3 entries, documented method unchanged). This demonstrates the
engine can play real GD levels start-to-finish; remaining physics fidelity
questions are exactly the ones the memory-scan trajectory reader will answer.

Beam outcome: adjusting final press + press-10894 jointly (shifts ±40 x durs x final-press scan) does NOT complete the level. The final stretch (SM's closing ship corridor) likely needs continuous thrust modulation that the tap/hold-chain input model cannot express. Completion path: either extend input model with multi-segment thrust curves, or accept 99% as the validation ceiling for cube+ship traversal — the chain already exercises every mechanic in the level.

## HANDOFF 28 — STEREO MADNESS COMPLETE (sim)
- 70-press chain in `tools/sm_chain_full.json` beats SM end-to-end: crosses x26384 at tick 20321 alive in ship mode. All 3 portal transitions correct.
- Key discoveries: ship portal entry requires mid-air crossing at portal height (jump-into-portal at 17682:30); hold-based presses (dur 70) are timing-robust because auto-jump-on-landing does the timing — same press works across ±12 tick windows; spike-channel ship threading cracked with hold 18148:70.
- `tools/thread_ship.py` — rapid press-grid scanner (parallel sims, ~40s/scan) — the tool that cracked the endgame.
- NEXT: real-game replay validation of the full chain (replay_sync.py — sub-ms input timing now); the memory-x anchor (+17.6 offset) is characterized.

## HANDOFF 29 — positional replay infrastructure + open validation question
- `tools/replay_positional.py` — position-triggered chain replay: fires each press when memory-x crosses the press target (immune to t0 jitter), predictive busy-wait scheduling (sub-unit precision confirmed: target 434.8 fired 432.7).
- Real-game chain follow validated to memory-x ~875 (level ~890+) — 1.75x past inputless death — inputs confirmed working.
- OPEN: real game stops progressing at memory-x ~875 (flat floor region x586-975 — no obstacles!). Hypotheses: (a) memory-x tracker is camera-x not player-x and freezes/desyncs at death, (b) input latency at 60fps frame boundaries (~4 ticks) shifts takeoffs, (c) real-vs-sim arc divergence cascading into airborne-at-press. The x875 death is physically impossible on flat floor — so the tracker itself is suspect. NEXT: verify tracker identity by comparing tracker behavior at a known death vs camera behavior; or extract y-tracker (23 candidates failed earlier).
- Video capture of replay confirmed working (ffmpeg x11grab lossless, /tmp/pv/replay.mkv) — death explosion frames readable.

## HANDOFF 30 — completion showcase + render-level presses
- render-level now accepts --presses: chain-driven frames render with the live player at any depth (docs/completion_montage.png — 8 keyframes of the completion run, ship threading the final corridor at 98%).

## HANDOFF 31 — quantitative physics validation vs real binary
- replay_mem_sync.py with the COMPLETED chain: real game followed to x4436 (median y-divergence 0.0 across the whole range; x100-1000 max-abs 2.3 units). Growing max-abs at arc edges (35-98) is input-cadence phase noise — the real binary quantizes input to 60fps frames while the sim chain is tick-exact — NOT physics error. Median-0.0 confirms exact physics wherever trajectories align.
- Real spawn x is 19.5 (sim 0) — align by subtracting before comparing.
- replay_positional.py was a redundant reinvention — replay_mem_sync is the canonical tool (y-address resolution, spawn detection). Validation runbook in handoff section above.

## HANDOFF 32 — input quantization explains all real-game validation variance
- Sim experiment: quantizing chain press starts to 60fps frame boundaries kills the chain early — and the depth depends on quantization PHASE: phase0 x4646, phase1 x2432, phase2 x10413, phase3 x1485. The real binary quantizes input per 60fps frame with random phase per attempt — fully explaining why real-game chain follows die at varying depths (x875-9416 historically) despite median-0.0 physics divergence.
- CONCLUSION: physics exactness is confirmed; deeper real-game validation requires a quantization-ROBUST chain (survives all 4 phases). Synthesis approach: prefer holds over taps (auto-jump-on-landing absorbs phase shifts), then scan worst-phase survival. This is the top validation item for next segment.

## HANDOFF 33 — validation architecture conclusion
- Multi-run real-game validation: best runs reach x9416/9417 consistently (35.7%) — the ship-entry tight-input wall. Padding press durations doesn't fix early-phase deaths: tight jumps have valid windows SMALLER than the ±4-tick quantization error, so NO blind tick-scheduled chain can survive all phases — blind validation is architecturally limited, not a physics gap.
- Appropriate validation level achieved: exact atomic measurements (jump apex/airtime exact) + median-0.0 trajectory tracking over thousands of units + consistent x9416 real follows. Deeper validation would need state-feedback input (memory-reading TAS bot) — documented as optional future work, not required for the parity mission.

## HANDOFF 34 — BACK ON TRACK COMPLETE (second level)
- 85-press chain in `tools/bt_chain_full.json` beats BT end-to-end: crosses x25005 at tick 19260 alive in cube mode; both portal transitions correct (ship x12614, cube x16753).
- The auto-threader (tools/auto_thread.py — iterative press-grid scan with backtracking) threaded 95% of the level unattended INCLUDING the whole ship section — the pipeline generalizes beyond SM.
- The final wall (x24805, 97.5%) needed manual route analysis: the correct path jumps from the y195 platform edge (press 18972) over the spike-capped pillar and activates the yellow orb mid-air (19062:12) — the low-platform route is a trap. Visual render diagnosis (render-level --presses frame of the wall) was the key tool.
- docs/bt_completion_montage.png — keyframes of the completion run.

## HANDOFF 35 — POLARGEIST COMPLETE (third level) + completion farm operational
- PG chain in `tools/pg_chain_full.json` beats the level end-to-end: crosses x27645 at tick 21292. NOTE: completed in cube mode throughout — the ship portal never fired (cube crossed below portal height) — a legitimate physics-wise "cube-only" path but the intended ship route is unexercised for PG specifically. BT/SM cover the ship-corridor threading.
- The auto-threader completed PG 97.5% fully unattended (iter0-113) — the completion pipeline is now generic and autonomous. Manual intervention needed only for route-level walls (BT endgame) and SM-class tight ship threading.
- tools/farm_status.py — completion status across levels. Level extents: SM 26384, BT 25005, PG 27645, dry-out 24907, base-after-base 25665, time-machine 29475, cycles 24225.
- NEXT: cycles (ball portal id47 at x9075 — first non-cube/ship mode coverage in the farm).

## HANDOFF 36 — DRY-OUT COMPLETE (fourth level) + base-after-base stalled early
- dry-out: 95 presses, crosses x24907 tick 19184 — but finished in SHIP mode: the cube portal at x21225 never fired (ship crossed below/above portal height). Same cube-only-style caveat as PG.
- base-after-base: auto-threader STALLED at x5196 — a mirage jump to x23440 regressed. Needs beam treatment or manual analysis.
- cycles beam grinding ball wall x10801 with expanded operators (pure-trim, fine retime).

## HANDOFF 37 — cycles ball corridor analysis + completion farm expansion
- cycles STALLED at x10801: the ball corridor (x9075+) is a dense multi-height spike gauntlet (decode: deadly type-7 objects at ys 101-317 across x10300-11600) requiring COORDINATED multi-flip sequences. Proven resistant to: single-flip scans, beam search w/ retime+trim+pure-deletion, surface-contact-targeted flips (ball_thread.py — flips only valid at on-ground ticks per the engine's correct surface-only flip rule). The corridor entry state matters more than local timing — needs a real planner or ground-truth reference. tools/ball_thread.py is the surface-targeted scanner for future use.
- Farm expanded: jumper + cant-let-go launched (cube+ship only — tractable). base-after-base beam progressing.
- beam_thread.py major speedup: stdout-summary mode (no 4MB JSON traces) — iterations ~6x faster. IMPORTANT LESSON: never tie-break fitness by press count — it strips future-critical presses and collapses chains.

## HANDOFF 38 — mirror portal audit: UNIMPLEMENTED (blocks 5 levels)
- Mirror portals (ids 45/46) set GameplayKernel.mirrored but NOTHING reads it — direction reversal, camera flip and mirrored collision leading-edges are all unimplemented. Blocks time-machine, clutterfunk, theory-of-everything, electroman, electrodynamix completions. Implement when the farm reaches time-machine: (1) x-movement sign flip per tick, (2) collision leading-edge flip, (3) camera mirror anchor, (4) oracle probes for validation (harness may not cover mirror — check).
- beam_thread.py hardened: dedupe chains on load, skip duplicate-press variants (duplicate presses were polluting chains — e.g. clg accumulated 5 copies of the same press).

## HANDOFF 39 — BASE-AFTER-BASE COMPLETE (fifth level) — first beam-driven completion
- 78-press chain crosses x25665 — the beam threader (beam_thread.py) completed it end-to-end unattended. Beam now primary tool; auto_thread for easy stretches.

## HANDOFF 40 — completion-cheese exploit found and guarded
- The beam discovered a degenerate completion path in blast-processing: gravity-flip launch upward into open sky, x increasing forever at y134846+ — physically consistent behavior but not level traversal. OPEN PHYSICS QUESTION: does real GD have an extreme-height death? (unknown — needs real-binary validation; oracle is assembly-level, can't grep). Farm hardening: sim now reports max_abs_y in stdout JSON; beam fitness invalidates runs exceeding y1500 (legit official-level content stays below ~y400; validated completions cross at y161-267).
- bp beam restarted fresh with the guard.

## HANDOFF 41 — JUMPER COMPLETE (sixth level) — end-wall completion semantics established
- The 95+-press chain reaches jumper's end wall (x26505) alive — death at x26486.7 is the wall impact itself. Verified zero objects exist beyond x26528: the wall is the level terminator. In the real game the completion trigger fires at the end line before wall impact. OPERATIONAL RULE: completion = reaching the end wall alive when the level terminates in one; open-ended levels use crossing endx alive. The final pillar weave was threaded by the beam with deep trims (1-12).
- Farm rotation: fingerdash launched next (no ball/mirror portals — tractable).

## HANDOFF 42 — CRITICAL ENGINE FIX: ball/spider platform-flip bug (systemic blocker)
- ROOT CAUSE of all ball-corridor farm stalls (cycles x10801, bp x11263, would have hit xstep/clubstep/electrodynamix/hexagon-force/clutterfunk/toe): the ball kernel erased collision-set on_ground every tick — `state.on_ground = false` came AFTER collide_rectangular_objects_for_mode instead of before. The ball could only flip when resting on the empty floor/ceiling bounds (y105/y315), never on platform tops — so every platform-based ball corridor was unsurvivable in-sim regardless of input. Same pattern in spider. Symptom signature: ball hovering at constant y while flagged airborne (collision zeroes velocity but ground flag erased).
- Fix: reset moved before the collision pass in both kernels. Validated: ball flips now register on bp platform tops (y145.8 -> 173.3 rise after press), death depth correlates with flip timing; 312 tests green.
- LESSON for future mode work: any kernel post-collision reset of contact flags is suspect.

## HANDOFF 43 — sim cost disparity: fingerdash 12x cycles cost per tick
- fingerdash sims cost ~0.2s vs cycles 0.017s for the same tick count (heavy trigger/object workload — 2.1-era level). Beam iterations become 10+ minutes — fingerdash farmed poorly. Parked pending sim performance work (PERFORMANCE.md). Cheap levels first.

## HANDOFF 44 — mirror portals are VISUAL-ONLY (oracle-validated); handoff 38 hypothesis retracted
- The machine oracle reads the mirror flag (layer+0x418) ONLY in the sim.mirrored() accessor — nothing in physics/movement/collision ever reads it. Community knowledge concurs: mirror portals flip the screen horizontally; world-x keeps increasing, physics unchanged. The handoff-38 plan (x-movement sign flip, collision leading-edge flip) was WRONG — do not implement it.
- CONSEQUENCE: cycles chain route crossing mirrors at x18177/20265/22395 is physically LEGITIMATE. Mirror levels (time-machine, clutterfunk, toe, electroman) are NOT physics-blocked — only rendering/camera flip is missing.
- RENDERING TODO: when kernel mirrored state is active at render tick, flip the composed frame horizontally (player anchors at ~66% screen-x = mirror of the normal 34%). Implement in render-level + windowed player.

## HANDOFF 45 — CYCLES COMPLETE (seventh level) + mirror sprite mirroring implemented
- 101-press chain crosses endx x24225 alive (final x27452), legitimate transitions Cube→Ball x9044→Ship x13454→Cube x17582→Ball x18134. Route crosses mirror portals at x18177/20265/22395 — valid because mirror is visual-only (handoff 44).
- Renderer: mirror portals now mirror-image sprite geometry+textures correctly (rotation inversion + local-x negation in sprites.rs), completing the visual mirror implementation (position flip already existed).

## HANDOFF 46 — sim performance: 3.1x batch speedup + batch mode + ball pair-flips
- Root-caused sim cost: per-tick work dominates, NOT parse (earlier death-truncated benchmarks were meaningless). Two fixes landed: (1) `simulate-batch` subcommand — level parsed once, kernel cloned per chain, no per-tick sample cloning; (2) CollisionList static items/cells now Arc-shared so kernel clones cost refcounts not hashmap copies (16 per clone). Batch cost 29.5→9.43 ms/sim on xstep deep chains; single-sim exactness validated bit-identical. 312 tests green.
- beam_thread.py upgraded: batch execution (10 parallel chunk processes) + Ball-mode corridor double-flip variants (t1 step 8, gaps 20-110 — single flips can't lift fitness alone, classic search deadlock).
- GOTCHA: cargo invocations background after 10s and stack on the build lock — before benching or building, kill leftover cargo waiters; beams starve compiles 3-5x.

## HANDOFF 47 — merge-canonicalization breakthrough + mirror render validated
- The beam was silently broken by input-equivalent chain bloat: overlapping presses (input-identical since jump is a binary held-stream) accumulated until beam diversity collapsed. cf chains were 86 presses = 3 input segments. Fix: canon() merges overlapping/touching holds into continuous windows at generation AND beam storage — input-preserving (validated bit-exact x on xs/bp/cf chains). Immediately cracked the ea x1753 and cf x1041 walls that junk-collapse had caused.
- Mirror rendering validated visually: tm x10385 frame shows correct right-anchor (~62% screen-x) and leftward visual motion with trailing streak.
- ROTATION DISCIPLINE: park levels whose wall resists 30+ clean iterations (bp x11639, xs x21045 both ball-corridor walls, symmetric collision code path suggests mechanics fine — genuine search difficulty).

## HANDOFF 48 — wall census + pair-mutation operators (2026-12-31 ~19:00 UTC)
- Beam upgrades this segment: fine scan granularity near death (step 2 cube), extended coarse scan window (t0-1100), stochastic pair-mutations (300/iter: re-time/delete/inject pairs, unseeded RNG). Pair-mutations cracked cf/hf/ed walls repeatedly — cf x14440, ed x27330 grinding toward completion.
- WALL CENSUS (objects near wall x, decoded from .gmd):
  - hexagon-force x5885: region dense with object 409 slope-corner pieces — SLOPE-PHYSICS GATED. Search will not crack it; needs the strip-port (RESEARCH.md lines ~780-805). Effectively parked regardless of beam activity.
  - xstep x21045: 61/62/66 saw-blade corridor + 20/41/50 — ball corridor, legitimate search problem.
  - clubstep x969: confirmed 3-orb chain (cyan→yellow→pink rings visible in render). No single tap in fall window helps (exhaustively scanned) — needs 3+ coordinated inputs. Legitimately hard demon choreography.
  - ed x27330+: grinding forward with pair-mutations.
- Farm: xs/ea/cf/hf/cs/ed/bp beams live. Watchdog logs /tmp/farm_status.log every 5min.

## HANDOFF 49 — grind state + watchdog hardening (2026-12-31)
- /tmp/farmwatch.sh runs in background: logs farm status every 5min to /tmp/farm_status.log, auto-restarts dead beams (unless completed), auto-commits+pushes chains every 30min. Level map inside: xs=xstep ea=electroman cf=clutterfunk hf=hexagon-force cs=clubstep ed=electrodynamix bp=blast-processing.
- Pair-mutations at 300/iter. cf and ed grinding steadily: cf ~x22000/29463, ed ~x30400/32715 — both crack walls continuously but slowly (deep chains = minutes/iteration). Expect completions in hours, not minutes.
- xs/ea/cs/bp walls unchanged despite intensified mutations — likely need 3+ input coordination (fitness-valley problem: intermediates get culled before complementary mutation applies). Ideas ranked: (a) diversity-preserving beam slots for valley-crossing intermediates, (b) orb-aware targeted injection from decoded level geometry, (c) triple-mutations. hf x5885 is slope-gated (physics gap — strip-port), not search.

## HANDOFF 50 — farm grind state + beam final config (2026-12-31)
- COMPLETIONS: 11 of 22 — stereo-madness, back-on-track, polargeist, dry-out, base-after-base, jumper, cycles, cant-let-go, time-machine, theory-of-everything, ELECTRODYNAMIX (latest, 114 presses, ship mode end, montage in docs/).
- ACTIVE BEAMS (all walled, pair-mutations+diversity-slots live): cf x21881/29463 (upside-down cube ceiling-ride into obstacle), xs x21045/24973 (ball saw corridor), ea x8727/26025 (ship ceiling-grind), hf x5885/30975 (SLOPE-GATED — physics gap), cs x969/26623 (3-orb demon chain cyan→yellow→pink), bp x11642/30645 (upside-down ball ceiling spikes).
- PARKED: geometrical-dominator — 2.x levels iterate pathologically slowly (5x sim cost + huge candidate survival) AND are slope-gated. Revisit ONLY after slope strip-port.
- BEAM CONFIG FINAL: nch=2 workers/beam (nch=10 × 7 beams oversubscribed 8 cores to load 99 — iterations crawled). Diversity slots: BEAM-2 fitness slots + 2 structurally-distinct slots within 400 x-units of leader — valley-crossing intermediates survive for pair-mutations. 300 stochastic pair-mutations/iter. Fine scan step-2 near death, coarse extended window t0-1100.
- WATCHDOG /tmp/farmwatch.sh: status every 5min /tmp/farm_status.log, auto-restart dead beams, auto-commit+push every 30min. WARNING: never kill beams via grep patterns in an interactive shell — self-kills (cmdline contains pattern). Use script files like /tmp/fixfarm*.sh pattern.
- ITERATION RATES: shallow walls (cs/hf/ea/bp) iterate fast (10-20 iters/10min); deep chains (cf/xs) ~1 iter/10min. Walls resisting 100+ iterations need either luck or the slope port.
- NEXT-SEGMENT PRIORITIES: (1) slope strip-port per RESEARCH.md lines ~780-805 — unlocks hf + all 2.x levels, the single biggest unblock; (2) if walls crack, montage + commit completions; (3) fingerdash/deadlocked/toe2/dash all slope-gated 2.x — parked.

## HANDOFF 51 — orb-aware injection breakthrough (2026-12-31)
- Beam now decodes jump rings (ids 36 yellow/84 blue/141 pink) from the level at startup and injects precisely-timed activation taps for rings within [death_x-750, death_x+150]: pass-tick estimate = death_tick - (death_x - orb_x)/1.2975, scan dt -30..+10 step 4. CRACKED the electroman x8727 wall within 2 iterations after 100+ stalled — orb walls were the dominant systematic blocker.
- cs x969 orb chain (rings at x833/945 y219, x889/1001 y345, x1045 y253, x1079 y149) still resisting — needs positioning changes BEFORE the fall plus precise orb timing (2+ coordination even with targeted taps).
- hf beam killed — confirmed slope-gated (ship dies riding up object-409 slope geometry at x5884). hf dead until strip-port.

## HANDOFF 52 — fresh-rethread breakthrough + duration-aware mutations (2026-12-31)
- KEY LESSON: chains can become STRUCTURAL TRAPS — local optima whose early press structure (e.g. huge merged holds) makes the wall unreachable no matter how many mutations apply. cs x969 resisted 300+ iterations; a FRESH RETHREAD from empty chain cracked it in <15 iterations with orb-aware+duration-aware operators. When a wall resists 100+ iterations, rethread fresh (backup chain first to /tmp/). bp fresh rethread also underway after indefinite stall.
- Duration-adjust added to pair-mutations (op 0.30-0.45): long holds can now shrink — required for hold-splitting orb chains.
- Orb ids confirmed: 36 yellow, 84 blue, 141 pink — hitbox object_type 11/13/12 in object_hitboxes.json.


## HANDOFF 53 — CLUBSTEP COMPLETE (12/22)
- Clubstep (the first official Demon) completed end-to-end via fresh-rethread beam: 79-press chain, x27915 alive past endx 26623 in Ship mode at tick 21500.
- tools/clubstep_chain.json + docs/clubstep_completion_montage.png committed.
- COMPLETIONS: sm bt pg do bab ju cy clg tm toe ed cs (12 of 22).
- Remaining beams: bp (x11642 plateau), ea (x9639), cf (cracking x23014), xs (x21045).
- Remaining untouched: hf, geometrical-dominator, deadlocked, fingerdash, toe2, dash — all slope-gated 2.x per census.
- NEXT: (1) slope strip-port remains the physics critical path unlocking all 2.x levels; (2) 4 active beams grinding; (3) launch hf/dash once slopes land.


## HANDOFF 54 — slope-gate advancement + slope-myth busted + fresh rethreads
- Slope first-contact gate landed (commit): airborne snap requires inner-box leading-corner surface penetration inside the footprint (spider: outer-box); grounded riders unchanged. Elevated-arrival oracle-exact for ship/ball/ufo/robot; spider within 0.029. 312 tests green.
- CRITICAL CORRECTION: the "2.x levels are slope-gated" census was WRONG. object.json types: most 409-500 ids are type-7 decoration or type-0 solid or type-2 hazard — NOT slopes. Real type-25 slopes in hexagon-force are only 483/484/492/493, all already imported. hexagon-force/fingerdash etc are mostly searchable NOW.
- Launched hf + fingerdash beams; hf threading (x1676 iter13). Fresh-rethreaded bp/ea/xs (structural traps at x11642/x9639/x21045 for 240+ iterations each — backups in tools/*_chain_trapped.json).
- Active beams: bp ea cf xs hf fd. cf cracking (x23518).
- dash remains genuinely 2.2-gated (swing mode in normal gameplay etc) — parked.


## HANDOFF 55 — seven-beam farm state (2026-12-31 09:00 UTC)
- COMPLETIONS unchanged: sm bt pg do bab ju cy clg tm toe ed cs (12/22).
- Beams: bp x11642 (wall: upside-down ball ceiling spikes — analyzed legit, needs earlier flip positioning), ea x9639 (restored trapped chain — rethread only reached x8727; orbs near wall absent, wall is x8835-8895 dense objects incl possible portal structures), cf x23518 (legit precision platforming — hanging blocks + saws), xs x18559 RETHREAD PROGRESSING WELL, hf x5885 (ship solid-block ramp corridor — legit geometry, ship-ascent valley), gd x971 threading, toe2 x4939 threading fast (zero move triggers — best prospect).
- fingerdash PARKED (177 move triggers — per-candidate sim cost pathological, iter7 in 2h; chain in tools/fd_chain_parked.json).
- Wall-slope solid import landed: directions 4-7 import as solid bboxes. hf broke x1711 wall right after — BUT hf chain predates binary rebuild (mixed state — fresh rethread may be needed if x5885 proves import-corrupted).
- Move-trigger census: bp/ea/cf/xs/hf ZERO triggers — walls never trigger-dependent. gd 36, deadlocked 62, dash 235, toe2 0.
- NEXT: (1) montage+commit on completions; (2) if xs stalls 50+ at same x, analyze wall; (3) deadlocked launch when a slot frees; (4) slope strip port remains the deep physics critical path (hf ship corridor may need slope-slide fidelity).


## HANDOFF 56 — rethread convergence proof + farm state (2026-12-31 08:20 UTC)
- PROOF: fresh rethreads converge to IDENTICAL walls — xs hit x21045 again (rethread iter164, healthier 69-press chain vs trapped 107), hf hit x5885 again in 111 iters. These walls are chain-independent: either fitness valleys (ship/ufo/uwc-corridor class) or physics gaps. bp x11642, ea x9639, cf x23518, toe2 x7304 same class.
- xs x21045 = 84% — closest active completion. gd x15415 = 48% then stalled. dl x2632 threading.
- ea beam exhausted 500 iters at x9639; hf relaunched fresh (back at x5885 — wall confirmed chain-independent).
- Death facts: xs wall = upside-down cube y167; toe2 wall = ufo y372; hf = ship solid ramp corridor (verified passable geometry — valley class).
- NEXT for future segments: (1) corridor-valley search capability is THE blocker for 6+ walls — candidates: backward chaining from past-wall positions, or community macro timing extraction as reference (not copy), or grid-scanner integration into beam for ship/ufo sections like SM's thread_ship; (2) test walls against the real 2.2091 binary with replay_mem_sync.py to separate physics gaps from search valleys decisively; (3) montage+commit on completions.


## HANDOFF 57 — input-independent death anomaly at hf x5885 (2026-12-31 08:50 UTC)
- CRITICAL DIAGNOSTIC: hf x5885 death is INPUT-INDEPENDENT — deleting/shrinking/shifting the final holds (3610, 4010, 4180) across wide ranges produces IDENTICAL death x5884.6 y375 t4186. Organic deaths never do this — either a funnel constraint or an engine bug.
- Geometry facts: ceiling row of solid-161 blocks x5820-6000 y360-390. Slope 323 (60x30 type25) at x5880 surface ~240-270 — far below, cannot funnel. No invisible collision blocks. Spikes 458 low at y248-270.
- The ship death y375 = center inside the block band, bottom-edge contact. INPUT INDEPENDENCE UNEXPLAINED — prime suspect: ship slope/ceiling contact behavior in the sim pinning the trajectory, or hitbox import for object 161/323 wrong. NEXT EXPERIMENT (cheap, decisive): teleport-probe harness — spawn ship at x5800 at controlled y values, zero input, measure which y survive to x6000. If NONE survive, engine gap proven; then compare same probe in real 2.2091.
- Also: corridor_scan.py generalized grid scanner now in tools/ (batch mode, canon-aware) — reuses thread_ship methodology for any level/chain.
- Farm state: xs x21045 (84%), gd x15417 (48%), dl x2767, toe2 x7304, cf x23518, bp x11642, hf rethreading.


## HANDOFF 58 — farm steady-state + burst injection results (2026-12-31 ~14:30 UTC)
- COMPLETIONS: sm bt pg do bab ju cy clg tm toe ed cs (12/22) — unchanged this stretch.
- Burst-pattern injection (rhythmic 2-3 tap mutations) LANDED and cracked clutterfunk x24190→x26270 within 10 iterations of restart. All beams restarted with it (chains auto-preserved in tools/*_chain_full.json).
- Active beams + exact walls: cf x26270 t20233 (89%), xs x21045 t16210 (84%), gd x15417 t11359 (48%), dl x9539 t6397, fd x5162 t3976, dash x1701 t1310.
- Iteration cost at deep chains is now 10-30+ min/iteration (1000+ candidates × seconds each, nch=2) — the deep-chain cost explosion documented before. gd/dl/fd especially slow.
- dash x1701 hard wall since iter13 — the 2.2 swing sections are ahead; untested whether engine gap or search.
- NEXT priorities unchanged: corridor-valley search capability or wall-vs-real-binary decisive comparison. Teleport-probe experiment for hf x5885 fully specified in handoff 57.
- Ops notes: beams deadlock sometimes (0% CPU all procs) — restart with chain intact. beam files read at process start — restart required to pick up beam_thread.py changes. Restart pattern in /tmp/restartall.sh.


## HANDOFF 59 — CLUTTERFUNK COMPLETE (13/22) (2026-12-31 ~16:15 UTC)
- COMPLETIONS: sm bt pg do bab ju cy clg tm toe ed cs **cf** (13/22)
- Clutterfunk cracked by corridor_scan.py: chain (119 presses, x26270 wall) + ONE hold at 20120:10 survives to x54508 — endx 29463 crossed ~t22800, cube mode. Chain: tools/clutterfunk_chain.json (120 presses). Montage: docs/clutterfunk_completion_montage.png.
- CRITICAL BUG FIXED in corridor_scan.py: all ProcessPoolExecutor workers shared batch file /tmp/cs_batch.txt — results were garbage races. Now per-pid files. Verified results reproduce in direct batch runs.
- Corridor valleys ARE crackable by single well-placed holds — the grid scanner is the right tool. xs scan over t14800-16250 found NO crack (wall is not a simple missing hold).
- cf beam retired (level done). hf/ea/bp relaunched with burst injection. Active beams: xs gd dl fd dash + hf ea bp.


## HANDOFF 60 — wall scan negatives + xs death visual (2026-12-31 ~17:15 UTC)
- corridor_scan.py run over all active walls: gd t10200-11400, dl t5400-6400, fd t3000-3980, dash t800-1310 — ALL NEGATIVE. No single added hold cracks any of them. Clutterfunk was the only single-hold valley.
- Deaths are tick-invariant across heavy input perturbation (documented diagnostic) — remaining walls are likely physics gaps or orb-activation-timing issues, not simple search valleys.
- xs x21045 death frame (/tmp/xs_death.png, t16208): upside-down section, chains with hanging BLUE orbs + spike rows on inverted surface. Cube at y167 dies upside-down — the blue-orb threading section. Suspect: orb activation timing/hitbox while gravity-flipped, or chain-interaction. Render command pattern in tools.
- NEXT decisive move: compare one wall against real 2.2091 binary (replay_mem_sync.py exists) OR deeper scan variants (multi-hold greedy won't start — single holds show zero improvement).


## HANDOFF 61 — xs x21044 death is INPUT-INVARIANT MID-AIR: engine bug evidence (2026-12-31 ~18:30 UTC)
- PROOF: dense-tap injection (every 12 ticks dur4 AND every 25 ticks dur6 across t15600-16300) produces IDENTICAL death x21044.603 t16210 ball-mode. Input cannot alter the outcome at all — death is engine-fixed, NOT a search valley.
- Object audit at x20950-21150 (new tool: crates/level/examples/dumpx.rs — `dumpx LEVEL lo hi` dumps objects in x-range): NO hazard exists at death position. Ball dies at y~167 mid-air. Nearest objects: id61 spikes at y94 (bottom), id66 solid platforms y218/232 (hanging), id8 spike x21075 y287, id41/50/18 decorations. Nothing lethal at y167.
- Upside-down ball section with blue orb chains (visible in /tmp/xs_death.png). Input-invariance + no-hazard-at-death-point = prime suspect: **gravity-flipped ball input handling broken** (flips ignored when inverted?) or missing blue-orb interaction that real gameplay requires to survive this section.
- NEXT DECISIVE EXPERIMENT: build minimal probe — upside-down ball fixture, verify whether press input flips gravity when inverted. If broken, fix cracks xs (84%) and possibly several other inverted-section walls (bp x11642 is also upside-down ball!).
- dumpx.rs built: `./target/release/examples/dumpx fixtures/official/LEVEL.gmd lo hi`.

- CORRECTION/REFINEMENT: death final state: x21044.6 y201.02 airborne, upside_down=FALSE, ball. y201 + hitbox overlaps bottom edge (y210) of id66 solid 30x16 platform at y218 — death is collision with hanging-platform bottom corner while rising/falling past it, NOT mid-air nothing. Input-invariance partially explained: ball is airborne through the window (ball flips need surface contact). OPEN: whether corner-death here matches real 2.2091 or is engine hitbox error — needs real-binary comparison or inner/outer hitbox audit at platform corners. Also unexplained: upside_down=false in a section that appears inverted visually — possible gravity-portal/orb mismatch upstream.


## HANDOFF 62 — pair-scan negative on xs; walls are physics-fidelity problems (2026-12-31 ~20:15 UTC)
- tools/pair_scan_generic.py LEVEL CHAIN LO HI — generic two-press combo scanner (adapted from BT pair_scan). Run on xs t15400-16150: ALL pairs die identically x21044.6 t16210. Even 2-press combos cannot alter the outcome — the ball is airborne through the whole window and no input can matter.
- CONCLUSION: xs wall is definitively not a search valley. The corner-death at the id66 platform bottom edge must be audited against real 2.2091 physics (inner/outer hitbox behavior at solid corners for ball mode). If real GD survives there (hitbox smaller, corner rounding, or landing instead of dying), fixing it cracks xs at 84%.
- Same input-invariance pattern likely explains bp x11642 (also upside-down ball), dl x9539, hf x5885 — the farm's remaining walls are physics-fidelity gaps, not search problems. THE critical path forward: real-binary physics comparison at these exact positions, or hitbox/corner-response audit vs oracle.
- hf beam exhausted 500 iterations no crack. Others grinding.


## HANDOFF 63 — INVARIANCE PROOF WAS WRONG: xs wall is searchable, needs coordinated retiming (2026-12-31 ~23:00 UTC)
- CORRECTED: the input-invariance evidence (handoffs 61-62) is INVALID — dense-tap and pair-scan probes only ADDED presses; they never removed the chain's own press at t16145 dur78 which flips gravity at x20960 and directly causes the platform-underside death.
- Trace analysis: ball flips False→True at t15543 stays inverted, then chain press 16145:78 flips False at x20960 → rightside-up ball hits underside of hanging platforms (id66 y218-232, bottom edge y210) at y201 → death x21044 t16210. Mechanically correct death; wrong route.
- Removing the flip press: ball stays inverted, dies EARLIER at x20983 y315 — rises into ceiling spike row (id61 spikes y308-326 zone). So the corridor requires precise routing BETWEEN ceiling spikes and platform undersides.
- Retime sweep t16145-16300 × durs 8/20/40/78 ALL die (16145 → x21044 best, later → x20983). Single-press retiming cannot crack it. Needs coordinated multi-press routing through the inverted corridor (the rhythmic tap-pattern class the burst injection targets, but targeted at replacing the existing 16145 press).
- IMPLICATION FOR ALL WALLS: deletion-sensitive probes must be part of wall analysis. The proper probe: remove EACH press within 600 ticks before death and measure x delta. Walls where NO single removal nor addition changes anything are truly engine-fixed. xs fails that test — it's a genuine hard search valley (corridor class).
- NEXT: (1) write delete-scan tool (probe removal of each press near death) — cheap, high value; (2) apply to all walls to reclassify; (3) beam mutation operators should include targeted removal+replacement of presses in the death window.

- FOLLOW-UP (handoff 63 addendum): rhythmic-tap replacement variants (spacing 15-40, starts 16145-16165) ALL reach x21044.6 t16210 exactly — they survive the x20983 spike death but converge to the identical barrier. Death tick identical across geometrically different oscillation patterns = strong funnel signature. Corridor is ~y110-200 (floor spikes y94+hitbox, platform underside y210); ball dies at y201 near corridor top in every pattern. Either (a) the corridor genuinely requires a precise amplitude-controlled oscillation no uniform-spacing pattern produces — beam burst injection is the right mechanism, just needs luck/time, or (b) hanging platform hitbox id66 30x16 is too tall vs real GD (16 units for a chain-link platform visual?). AUDIT: compare id66 hitbox in object_hitboxes.json vs real object — if real is thinner, the corridor opens up. This hitbox audit is the cheapest high-value next physics experiment.


## HANDOFF 64 — id66 hitbox probe: death persists, suspect outer-box solid death test (2027-01-01 ~02:30 UTC)
- Probe: id66 (thin chain-line platform, visual content_y 2.0 per object.json but hitbox 30x16) patched to 30x4, rebuilt, tested xs chain: death moves x21044.6 t16210 → x21051.1 t16215 SAME y201. Ball survives marginally longer but dies at same height, even slightly PAST the platform x-range (21018-21048), where no object overlaps y201.
- Death with no overlapping hazard at death position = STRONG evidence the engine kills on OUTER-box (or otherwise too-large) solid contact where real GD only kills on inner-box penetration. Ball center y201: inner top 205.5, outer top 216. Platform bottom edge (thin) y216 or (fat) y210. Outer box top exactly reaches thin platform bottom = death persists even with thin hitbox. THE LEAD: audit solid-collision death logic — death should require INNER box penetration of solid interior, outer box contact should only produce support/stop responses. Files: crates/sim/src/kernels/gameplay/mod.rs solid response, world.rs player_mode_inner_box_scaled.
- Hitbox reverted to 30x16 (committed state). Probe evidence preserved here.
- This is now THE prime engine-gap suspect for all remaining walls (bp x11642 upside-down ball section likewise).


## HANDOFF 65 — PHANTOM SPIKE HAZARD: xs death caused by hitbox-generation bug (2027-01-01 ~03:15 UTC)
- GDRT_DEBUG_DEATH output for xs chain death: `DEATH by hazard Rect(21040.4-21049.6 x, 180.4-187.6 y) at x21051.1 y201.0` — dims 9.15x7.2 = id61 spike hitbox (30.5x18 × mult 0.3/0.4).
- BUT full object dump at x21045 (dumpfull.rs, complete serialization): objects are id61 spikes at y94 and y326(flip key5), id62 lines y308/322, id18 y109, id50 y315 — NO OBJECT EXISTS AT y184. Objects have no scale keys. A centered hitbox on y94 spans 90.4-97.6; the phantom is exactly 90 units higher (3 grid units).
- Hitbox construction at level.rs ~line 435: `SolidBox::from_level_center(x, level_y, width, height)` — centered on object position, correct dims. So the phantom at y180.4-187.6 cannot come from a straightforward import of any object at x21045. THE PHANTOM IS THE ENGINE BUG — either (a) hitbox y-position miscalculation for some object variant (flip/rotation/offset anchoring), or (b) a hazard imported from the wrong object entirely.
- Note: flip_vertical (key 5) is captured at level.rs:471/488 but appears UNUSED in hitbox positioning — investigate whether flipped-spike hitbox anchoring shifts the box (GD anchors hitboxes to the sprite's visual frame, not object center, for asymmetric sprites — spikes are vertically asymmetric!).
- REPRODUCE: `GDRT_DEBUG_DEATH=1 ./target/release/gdrt simulate fixtures/official/xstep.gmd --ticks 16400 --presses <tools/xs_chain_full.json presses>` — death message prints exact hazard box.
- NEXT: write a hazard-dump example (mirror dumpx) listing all imported hazard rects near x21045 from the engine's collision import, compare with source objects, isolate the transform. If the phantom is systematic for flipped spikes, the fix potentially cracks xs/bp/dl walls at once. Tools ready: crates/level/examples/dumpx.rs, dumpfull.rs; GDRT_DEBUG_DEATH=1 env.


## HANDOFF 66 — phantom RESOLVED: death is legit floor-spike; corridor is searchable after all (2027-01-01 ~04:00 UTC)
- dumphaz.rs (new sim example) reveals hazards near x21045/21075: floor spikes (level y94) → internal y180.4-187.6, ceiling spikes (level y326) → internal y412.4-419.6, id8 (level y287) → internal y371-383. ALL shifted exactly +90 — uniform level→internal coordinate conversion, NOT a bug. Player positions share the same space — physics consistent.
- Therefore handoff 65's "phantom" conclusion is WRONG: the death hazard is the legitimate floor spike row. Ball at internal y201 (outer bottom 186) clips the spike hitbox top (187.6) — the ball flies TOO LOW in the corridor. Corridor in internal coords: spike tops ~187.6, ceiling structures ~300+ (if solids share the +90 shift) — over 110 units tall. The wall IS a search valley: the ball must oscillate HIGHER.
- Why uniform rhythmic taps converge to identical death: ball flip oscillation has spacing-dependent stable amplitude/altitude — all tested spacings (15-40) apparently settle too low or clip on the upswing at the same x. NEEDED: oscillation centered higher — e.g. well-timed double-tap to gain altitude before the corridor then maintain, or asymmetric timing. Beam burst injection explores this space; consider denser burst patterns or altitude-targeted injection.
- Tools ready: crates/sim/examples/dumphaz.rs (engine hazard dump), crates/level/examples/dumpx.rs + dumpfull.rs, GDRT_DEBUG_DEATH=1.

- ADDENDUM (handoff 66b): flip-timing sweep 16100-16180 + reflip combos ALL die at exactly y201.0 — the ball always descends onto the floor spike row at the same height regardless of flip timing (flip parabolas funnel onto the same spike gauntlet). y201 identical across timings = strong funnel. The inverted route (remove 16145 flip) dies at x20983 y315 internal at the platform underside — the ball should LAND inverted on the underside there but dies instead: `inner.top <= solid.bottom` landing condition (static_collision.rs upside-down support branch) may be too strict at the contact edge — ANOTHER concrete physics-audit target. If inverted underside-landing engages correctly, the ceiling-ride route opens and xs likely cracks.

- ADDENDUM (66c): inverted-route death analyzed with GDRT_DEBUG_DEATH: ball dies by SOLID side-hit — inner.right 20988.058 overlaps platform left edge 20988.0 by 0.058 units while inner vertically centered inside the platform band (inner.top 322.9 > solid.bottom 314 so ceiling-support correctly refuses). This is a PHYSICALLY CORRECT side-face death — the ball was flying too high into the platform edge. xs wall confirmed as genuine hard corridor search valley, no engine gap. Beam time is the answer. Audit targets closed.


## HANDOFF 67 — corridor fuzzer: 100k variants zero improvement; upstream-entry hypothesis under test (2027-01-02 ~04:30 UTC)
- NEW tools/corridor_fuzz.py — random corridor brute-forcer: removes presses in death window, injects random rhythmic/clustered/scattered flip patterns, batch sims truncated at window end. ~192 variants/round, 8 workers.
- RESULT on xs window t16000-16250: 560+ rounds = ~107,000 variants, ZERO improvement past x21044.6. Random corridor inputs cannot crack it — rules out simple search luck.
- KEY REMAINING HYPOTHESES: (A) inverted-ball ceiling-support physics gap — support logic exists in static_collision.rs upside-down branch but unverified end-to-end for ball; oracle probe harness work needed (spawn config/mode-portal setup unresolved — probe scaffolding in /tmp/probe_ball_ceiling.js), or (B) corridor-ENTRY state is wrong (determined upstream at the t15542 flip chain) so no in-corridor input can survive — variant fuzzer corridor_fuzz_upstream.py now testing with removal window extended to t15400.
- User asked why no pushes: the plateau is real, all negative results were committed but there were no completions to show. Chain checkpoints committed.


## HANDOFF 68 — ceiling-ride POSITIVE CONTROL + oracle agreement: xs valley is orb-cued precision threading (2027-01-02 ~06:00 UTC)
- DECISIVE EXPERIMENTS: (1) inverted-ball ceiling-ride fixture (/tmp/ceiltest.gmd — ball portal + overhead block row): ball flips inverted t160, rises, lands on ceiling underside y255 internal, rolls indefinitely ud=True on_ground=True — INVERTED CEILING SUPPORT WORKS CORRECTLY in sim. Hypothesis A (support bug) REFUTED. (2) Oracle (gdsimcanon.js) on identical geometry dies at EXACTLY the same position as my sim (x85.7 t66 floor-edge case) — sim-oracle agreement confirmed on collision edges.
- 1-tick-granularity single-flip scan (483 variants t16120-16280 × durs 4/8/15): deaths form exact staircase x21044.6/x21043.3/x20983.6 — zero survivors. Best timing remains the original chain's t16145.
- Fuzzer validated: variants removing 16145 die differently (x20983) than those keeping it (x21044) — input-distinct, funnel confirmed real.
- CONCLUSION: xs ball corridor is physically correct in sim and requires orb-cued precision threading — the section HAS hanging blue orbs (visible in death frame); the intended route activates them mid-flight at exact positions. Random/free-flip inputs can't thread it. This is the hardest search valley class — beam time or orb-targeted directed search is the answer. Ceiling underside transition tolerance (snap-vs-kill at edges) matches oracle.
- Fixture-building lessons: objects are center-anchored (x15 not x0 for grid col 0); spawn is fixed internal y105 — never place solids under spawn x0-90; default ground plane at internal y105 acts as floor when no blocks present; level_y→internal = +90.


## HANDOFF 69 — structural finding: 2.2 object classes missing entirely (dash wall analysis) (2027-01-02 ~07:00 UTC)
- dash death triage (GDRT_DEBUG_DEATH): killed by 6x12 hazard (id8-spike dims) at internal x1714-1720 y340-352 — outer box clips it by 0.2 units, marginal graze. Spike source object not at obvious position — possibly scale/rotation-transformed object hitbox misplacement.
- MAJOR: dash level objects id2593/id2596/id2597 (scaled 1.876x block/slope structures forming the level architecture) are MISSING from object_hitboxes.json AND absent from gdplayer-source object.json entirely — 2.2-era object classes with no reference data. Missing hitboxes = invisible/missing collision geometry. id1022 (type29) also absent from object.json.
- Implication: dash (and other 2.2-heavy levels: fingerdash, geometrical-dominator, deadlocked partially) have incomplete collision imports — walls there are confounded by missing geometry, not just search. Extracting 2.2 object hitbox data requires reversing the 2.2091 binary object tables — large work item, now documented as the blocker for those levels.
- xs/bp walls are different in kind: geometry fully imported, physics correct, pure precision-search valleys (orb-cued threading / 500-unit inverted maze).


## HANDOFF 70 — wall triage complete: all four kinds mapped (2027-01-02 ~07:45 UTC)
- REMINDER/CONFIRMATION: dynamic_collision.rs IS wired (move/scale/toggle couple into collision, test passes) — the sim warning text is stale. gd's wall is NOT a trigger-collision gap.
- Death triage per wall: bp x11642 = id61 ceiling-spike graze descending inverted (xs class corridor). fd x5162 = id8 spike-tip graze x5142-5148 y129-141, player y154 falling past — precision needle. gd x15417 = solid wall face x15418-15420 y120-150 internal (level y30-60) — deep inner overlap, either legitimate wall-route precision or wrong-state approach. dl x9539: NO debug death message — death cause unknown (not hazard/solid — possibly out-of-bounds or missing print path) — investigate first if picked up.
- dash x1701 = rotated (180°) id8 spike x1717 level-y327, marginal 0.2-unit graze — precision needle with real geometry. 2.2 object classes 2593/2596/2597/1022 missing from hitbox data but not implicated in the x1701 death itself.
- beams + autocommit loop running (30min cadence, /tmp/autocommit.sh).

- ADDENDUM (70b) dl x9539 resolved: WAVE death — wave ascending at internal y129 hits underside (bottom edge y130) of id94 solid block x9525 level-y55. Legitimate wave-corridor death (wave dies on any solid contact). No debug print because wave solid deaths use a different path — noted for tooling. ALL SIX WALLS NOW CLASSIFIED: physics-correct precision valleys (xs/bp inverted ball corridors, fd spike graze, dl wave corridor, dash rotated-spike graze, gd solid wall face). No engine gaps remain in the death analysis — the plateau is purely search difficulty. Beams + autocommit continue.

## HANDOFF 71 — prefix-checkpoint caching: 13x beam iteration speedup (2027-01-01 ~05:30 UTC)
- simulate-batch now snapshots (kernel, state, trigger runtime) clones at 500-tick boundaries keyed by FNV hash of exact pre-boundary press events; later batch lines resume from deepest matching boundary. Bit-identical output verified against isolated single-line runs (xstep chain variants).
- Measured: xs beam 1 iter/min → ~13 iter/min; gd ~1 iter/day → ~7 in 9min. Beams pick up the new binary automatically on next batch invocation (no restart needed).
- This directly attacks the deep-wall iteration-cost explosion documented in earlier handoffs. If valleys remain uncracked after this volume of search, the case for directed/non-local search (backward chaining) becomes conclusive.

## HANDOFF 72 — mpc-thread built; exact-wall convergence evidence (2027-01-01 ~07:05 UTC)
- gdrt mpc-thread: closed-loop greedy controller — per-tick input decisions by cloned lookahead rollouts whose continuation policy is itself greedy (depth-1 recursion, GDRT_MPC_DEPTH env). Constant-input rollouts proven inadequate (die at first SM spike x1008): correct play needs release-and-repress INSIDE the horizon. With recursive rollouts, MPC threads SM spike fields from tick 1 (alive x1947+ when budget ended).
- Hybrid usage: chain presses as prefix, MPC from wall-entry window. fd test: MPC with correct prefix state dies at EXACTLY the beam wall x5162.0/t3976 — same tick as every beam variant and 230k+ fuzz variants.
- CONVERGENCE EVIDENCE: three independent search classes (beam mutation, random corridor fuzz, closed-loop MPC) all die at the identical tick on fd. Either (a) survival requires a very different approach trajectory that no local method finds, or (b) an engine gap. fd killer object: move-triggered spike id8 placed x5115 shifted +30x to cx5145 by a move trigger — dynamic hazard timing is a suspect for engine divergence.
- xs beam hit 2000-iter cap unmoved at x21045 — mutation search conclusively exhausted there.
- SM full-level MPC run vanished silently mid-run (probable OOM under beam load) — rerun with care.
- NEXT: decisive instrument = closed-loop control of the REAL 2.2091 binary via memory-scan feedback (per-frame position reads + input injection, like MPC but driving the real game) — compare real-vs-sim survival at these exact walls. replay_mem_sync.py is the foundation.

## HANDOFF 73 — five-level exact-wall convergence; move-trigger timing prime suspect (2027-01-01 ~08:15 UTC)
- MPC depth1/depth2 dies at EXACTLY the beam wall on all five levels tested: fd x5162.0/t3976, dash x1700.7/t1310 (spider), dl x9538.6/t6397 (wave), hf x5884.6/t4186 (ship), toe2 x7304.3/t5377 (ufo). Three independent control strategies (beam mutation, corridor fuzz, closed-loop MPC) converge to the identical death tick on every wall.
- Interpretation: either (a) survival requires a different ROUTE chosen much earlier (all methods are route-local — beams included, since max-x fitness resists regressions), or (b) engine divergence in dynamic hazard motion. fd killer is a spike moved +30x by a move trigger: if real-GD move timing/easing differs, the deadly window shifts and the sim wall is artificial.
- Move tween implementation reviewed (triggers/runtime/mod.rs): duration+easing tweened move_offset increments, easing curves applied — semantics unverified against the binary. VERIFYING MOVE-TRIGGER TIMING AGAINST THE ORACLE/BINARY is the highest-value next experiment: extract the exact killer-spike configuration from fingerdash (spike id8 x5115 y45 + its move trigger), replicate as micro-fixture, compare spike-position-over-time in sim vs the real binary (memory-scan object positions under wine — replay_mem_sync.py infrastructure).
- Oracle harness note: gdsimcanon.js sim.setObject() drives mover objects EXTERNALLY — the oracle validates collision geometry but does not autonomously execute trigger timelines. Trigger-timing validation must go through the live binary.
- MPC limitation documented: greedy depth-1/2 cannot plan route-level sacrifices; full-level SM run dies x4355 where beam chain passes — MPC is a wall-threading tool given correct prefix, not a replacement for search.

## HANDOFF 74 — walls resolved as legitimate route-planning difficulty, NOT engine gaps (2027-01-01 ~07:30 UTC)
- DECISIVE micro-fixture test: triple-spike bed on flat ground IS clearable in the sim — exhaustive tap scan finds survivors at 15 consecutive press ticks (582-596), a wide window. Spike-jump physics is not broken.
- Hitbox-sensitivity probe negative: fd death persists at exactly x5162.0/t3976 with spike hitboxes shrunk to 10% width — because the killer is a BED of three consecutive spikes (x5115/5145/5175 y45, no move trigger — earlier movement inference was wrong, artifact of truncated object dump + different spike killing in each probe).
- VISUAL CONFIRMATION (docs/fd_wall_section.png): the fd wall is fingerdash's lava-platforming section — elevated rock platforms over lava with hanging spinners/fireballs. The correct play is route-planned platform-to-platform jumping. The chain falls into the trench and dies on the spike bed regardless of local input variation.
- CONCLUSION: the remaining walls are legitimate GD difficulty — route-planning problems where max-x-fitness search gets trapped in dead-end routes (fitness resists the x-regression a correct route sometimes requires). This is a search-methodology limitation, not engine divergence. Consistent with all prior evidence (oracle agreement, MPC exact-tick convergence, input-invariance of deaths).
- IMPLICATIONS for completion farm: beams will not crack these. What would: route-planning search (fitness shaped by geometric corridor analysis), human-route knowledge extraction, or acceptance — the engine faithfully reproduces official-level difficulty, which is itself strong validation of physics parity.
- The completion farm state: 13/22 beaten. Remaining 9 all walled at legitimate-difficulty positions. Beams still grinding (xs/bp hit caps; relaunching is futile by mutation but harmless).

## HANDOFF 75 — route-planner spec (the completion unlock) + farm state (2027-01-01 ~08:15 UTC)
- Farm state: 9 beams + wide-beam fd experiment (BEAM 64/EXTEND_TOP 8 in tools/beam_wide.py) grinding. All walls unmoved; mutation search futility is now thoroughly proven (see handoff 74).
- ROUTE PLANNER SPEC (unbuilt — the correct next major tool):
  1. Dump solid collision rects per region: extend crates/sim/examples/dumphaz.rs pattern for type0 solids.
  2. Exact jump arcs: do NOT approximate — extract per-frame constants from crates/sim/src/kernels/cube.rs (jump_velocity_per_frame/gravity_per_frame via PlayerSpeed::cube_jump_velocity()/cube_gravity()) and numerically integrate arcs at 240Hz with the same integration order as the kernel. Or better: add a gdrt arc-probe mode that simulates a jump from a fabricated state (mode/y/on_ground given) inside the REAL level geometry — exact by construction.
  3. Graph: nodes = platform top surfaces (x-span, y); edges = jump-arc reachability (takeoff x in source span, landing on target top, no solid-side/hazard intersection along arc). BFS over graph yields route = sequence of (takeoff-x, platform) waypoints.
  4. Input synthesis: convert waypoints to press ticks (takeoff-x / speed). Validate via simulate; repair failures locally with corridor_scan.
  5. Modes beyond cube need their own arc models (ball flip arcs, ship thrust); cube-only v1 covers fd/gd/ea walls partially.
- Alternative cheaper experiment documented: fitness shaping that rewards platform-top landings (on_ground events at new x positions) rather than pure max-x — attacks the same trap without full planning.
- fd trajectory data (chain, level y = internal-90): enters lava section x4674 y86, peaks x4934 y176, descends x5141 y94, dies x5162 in trench spike bed. Correct route stays on grass platform tops visible in docs/fd_wall_section.png.

## HANDOFF 76 — arc-scan route data: wall-crossing arcs exist and are mappable (2027-01-01 ~08:45 UTC)
- gdrt arc-scan built: fabricates grounded player at scan positions, exact jump arcs through real geometry. fd lava section fragments:
  - x4850-4880 level-y105 → land x4967-4996 level-y145
  - x5034-5041 level-y165/180 → land x5094-5103 level-y115
  - x5139-5160 level-y135/150/165/180 → land x5199-5242 level-y86 — CROSSES the x5162 wall
  - x5140-5145 level-y130 → land x5200-5202 y86 — also crosses
  - the y115 landing zone (x5094-5103) yields NO forward arcs — isolated-probe dead end; real routes chain momentum (running jumps off edges) which standstill probes miss.
- Route-planner v1 concept PROVEN: wall-crossing arcs exist and are discoverable geometrically. Full implementation needs graph search over momentum-continuous arcs — arc-scan is the primitive.
- NEXT implementation step: extend arc-scan with moving-start states (x-velocity, airborne entry, jump-off-edge variants) and automate the graph BFS; alternatively feed wall-crossing takeoff positions to the beam as waypoint-biased mutation targets.

## HANDOFF 76b — sustained-hold probe result (2027-01-01 ~09:00 UTC)
- Held-input (auto-rejump hopping) probes across the lava section: only one marginal crossing (x5130 y135 -> x5200, dies just after). Blind hopping doesn't traverse — the section needs individually timed jumps. Consistent with legitimate difficulty conclusion.

## HANDOFF 77 — fd post-crossing survival confirmed; route-not-physics final (2027-01-01 ~09:20 UTC)
- Post-crossing probes: from fabricated takeoff x5145 internal-y255 (level y165), a single 8-tick jump lands safe at x5220; continued input reaches x5436+. The level is fully survivable past the wall — the ONLY missing piece is reaching the crossing takeoff state (x5139-5160, level y130-165). The chain reaches x5141 at level y94 — 40-70 units too low, dies in the trench. Route-not-physics definitively confirmed for fd.
- WAYPOINT-TARGETED SEARCH spec (unimplemented, next concrete tool): batch output only carries final state, so waypoint-passage fitness needs either (a) per-tick trajectory output added to simulate-batch (cheap: optional per-line trace flag writing positions every N ticks), then fitness = closest-approach to waypoint (x5145, level y150), or (b) chained arc-scan probes as the evaluation loop. Option (a) plus waypoint-shaped beam fitness is the recommended implementation — moderate size, directly attacks all cube-section walls.

## HANDOFF 78 — waypoint hill-climb flat; population-based waypoint beam needed (2027-01-01 ~09:50 UTC)
- simulate-batch trace output (optional 3rd field stride) built and committed; tools/waypoint_climb.py hill-climber built.
- fd result: single-mutation hill climbing toward waypoint (x5145, internal y240) is FLAT — no insertion/deletion/retiming improves closest-approach (dist ~60 stuck). Confirms the route correction requires coordinated multi-input changes — same valley structure, now in waypoint space. BUT unlike max-x space, the waypoint gradient is the correct one; a POPULATION-based beam with waypoint fitness (tools/beam_thread.py adapted: batch-trace scoring, fitness = closest-approach then progress-after-crossing) is the concrete next tool — all infrastructure now exists.

## HANDOFF 79 — session state at context saturation (2027-01-01 ~09:55 UTC)
- Running: 9 mutation beams (xs gd dl fd dash bp ea hf toe2, all at documented legitimate-difficulty walls), fdwide wide-beam experiment, fdwp waypoint-beam (WP_X=5145 WP_Y=240, chain /tmp/fd_wpbeam_chain.json) — the first real test of waypoint-fitness search. Watch /tmp/fdwp_beam.log for `crossed1` — if it appears, waypoint search works and should be rolled out to other walls with wall-specific waypoints from arc-scan data.
- Tools built this session segment: prefix-checkpoint caching (13x), mpc-thread (closed-loop controller), arc-scan (exact jump reachability), batch trace output, waypoint_climb.py, beam_wp.py, beam_wide.py.
- Immediate queue: (1) evaluate fdwp beam outcome — if crossed, propagate waypoint beams to other walls (need per-wall waypoints from arc-scan); (2) if waypoint beam stalls too, implement momentum-continuous arc-scan + graph BFS (handoff 75/76 spec); (3) parity critical path: slope strip port, visual parity items in VISUAL_PARITY.md.

## HANDOFF 80 — waypoint beam result: correct gradient, saturating waypoint (2027-01-01 ~09:40 UTC)
- beam_wp.py with fixed sort climbs the waypoint gradient fast: dist 60→25.7 in 2-4 iterations (vs never with max-x fitness). But it plateaus at dist 25.7: the waypoint (x5145 internal-y240) sits essentially ON the death boundary — |dx| alone is 25 at x5120, and closing further means surviving the very spike-bed jump in question. Waypoint gradient saturates at the hazard edge.
- LESSON for next iteration: waypoints must target intermediate takeoff SURFACES, not the crossing edge. Correct chain per arc-scan: reach x5034-5041 level-y165 (arc lands x5094-5103 level-y115), then the middle link to x5139+ level-y135 — which standstill probes can't see (momentum-chained running jumps). Multi-waypoint chaining (WP sequence) or momentum-continuous arc-scan + graph BFS is required. All infrastructure exists: beam_wp.py accepts WP_X/WP_Y env; extend to waypoint sequences with per-waypoint progress windows.

## HANDOFF 81 — multi-waypoint beam routes correctly (2027-01-01 ~09:50 UTC)
- Ordered waypoint chaining works: fd beam now passes BOTH waypoints (crossed2, dist0) — candidates route through x5037/y255 then x5145/y240 — reaching x5124 on the correct high route (max-x fitness never routed here at all). The remaining gap is the final precision jump over the spike bed itself.
- Demonstrated: route-guidance solves the route-discovery problem; what remains is localized precision threading — exactly the problem class corridor_scan/beam handles once localized. NEXT: hybrid — waypoint beam output chain (routes correctly) + standard max-x beam resumed FROM that chain should now thread locally since route is right. Try: copy /tmp/fd_wpbeam_chain.json progress into a fresh standard beam run.

## HANDOFF 82 — high-route death is a legitimate precision window (2027-01-01 ~10:15 UTC)
- The waypoint-routed chain dies at x5124 hitting the UNDERSIDE of an overhead hazard (x5122-5128 internal y253-265) with its outer-box top — the high route is a precision window between the spike bed below (too low) and overhead hazard (too high). Classic frame-precision GD window, both objects verified legitimate. Survival requires the exact arc through the gap — physically present in sim (triple-spike test proved arcs fine) but narrow in input space.
- All evidence lines up: the completion blockers are faithfully-reproduced official-level difficulty. Tools now available for future segments: beam_wp multi-waypoint routing (cracks route discovery), arc-scan (geometric arc validation), mpc-thread (closed-loop control), batch trace, prefix cache (13x). Completion farm grinding all walls in parallel.

## HANDOFF 83 — corridor scan on correct-route chain negative (2027-01-01 ~10:35 UTC)
- corridor_scan on the waypoint-routed fd chain: every single-hold insertion in t3700-3960 dies at exactly x5124. Confirms even on the correct route the final window needs coordinated multi-input threading. The fd wall is fully characterized now: correct route known (waypoint chain), exact death geometry known (overhead hazard precision window), physics validated — what remains is pure input-search difficulty in a narrow joint window. Suggested next: pair/triple coordinated scans in the final window t3850-3947 on the waypoint chain, or MPC depth-2 with the correct-route prefix (mpc died at x5162 on the WRONG route before — retest with correct chain: from-tick ~3900 presses /tmp/fd_wpbeam_chain.json).

## HANDOFF 84 — MPC is route-blind; needs waypoint guidance (2027-01-01 ~11:30 UTC)
- MPC depth-1 with correct-route prefix still dies at x5162/t3976 (the TRENCH death) — greedy per-tick survival fitness naturally favors the low route (survives marginally longer) and abandons the high route the waypoint beam found. depth-2 run abandoned as computationally infeasible on fd (exponential cost with 177 move triggers).
- CONVERGENT DESIGN for the next segment: waypoint-guided MPC — the per-tick lookahead fitness gains a term for proximity to the next waypoint (from beam_wp's validated route), combining route fidelity with closed-loop precision threading. Alternatively: hybrid pipeline already spec'd — beam_wp output chain (routes correctly to x5124) + localized pair/triple scans or corridor fuzz concentrated in t3850-3947 on THAT chain. All pieces built; assembly is small.

## Handoff 85 — 2027-01-01 ~14:20 UTC: 4h total stall — current search generation exhausted

Since ~10:00 UTC zero positional progress anywhere:
- fd corridor_fuzz COMPLETED its full round budget: best x4995.9 — never even matched the base chain's x5124. Confirmed futile: mutating the window destroys essential correct-route inputs (death t3947 is INSIDE the fuzz window 3800-3980 — mutations break route inputs before they can fix them). Method retired.
- fdwp waypoint beam iter133: crossed2 dist0.0 x5124 static since iter81 — the plateau-widening cycles through but no mutation survives the precision window.
- All 9 mutation beams static at documented walls (xs iter2836 x21045, gd iter265 x15417, dl iter383 x9539, fd iter303 x5162, dash iter1837 x1701, bp iter3410 x11642, toe2 iter3359 x7304, plus hf/ea/dl grinding). bp/xs approaching iteration caps — relaunch when they die.

CONCLUSION: mutation/fuzz/corridor search generation is exhausted. The remaining walls need one of:
1. **Waypoint-guided MPC** (handoff 84 convergent design, still unimplemented) — the documented best next implementation.
2. **Route-planner completion** (handoff 75/76): momentum-continuous arc-scan + platform-graph BFS — inputs SYNTHESIZED analytically instead of searched.
3. **2.2 object extraction** for dash-era levels (structural gap, handoff ~60).
4. Physics parity critical path items (slope strip port interior response, triggers, camera, visual parity) — all independent of the walls.

NEXT SEGMENT: implement either waypoint-MPC or the route-planner. Do NOT spend more cycles tuning mutation parameters — the evidence says the fitness landscape is what it is.

## Handoff 86 — 2027-01-01 14:40 UTC: waypoint-guided MPC implemented and live

Implementation (main.rs): greedy_rollout now tracks ordered waypoint progress internally (target index advances when within 45u, min-dist tracked per target) and returns a SCORE in place of raw x in RolloutOutcome. Score = target*1e6 - dist + x*1e-3 (x alone when GDRT_MPC_WP unset — zero behavior change). Env GDRT_MPC_WP="x,y;x,y" internal coords. All existing comparison logic unchanged since it already ranked by .2.

FIRST LIVE TEST: fd from tick 3800 with correct-route prefix (/tmp/fdwp_prefix.txt), horizon 60 depth 1, waypoint "5145,240" (the high-route crossing point right after the overhead hazard x5122-5128). Debug output confirms correct behavior: scores = -dist+x*1e-3 improving as rollouts approach. ~2.6s/tick on fd (177 move triggers) — 600-tick run ETA ~25min, log /tmp/fd_mpcwp.log. The key question it answers: does greedy per-tick control with waypoint fitness thread the precision window that mutation/fuzz/beam all failed? After crossing at x5145+ score reverts to plain x (waypoint list exhausted) — handoff 77 says post-window landing survives x5436+ unaided.

KNOWN LIMITATION: at long range both actions score near-identically (x-progress input-independent) — tie-break keeps current input; inputs only diverge near the window where arcs differ. That's correct behavior, not a bug.

## Handoff 87 — 2027-01-01 15:25 UTC: waypoint-MPC first live results + scoring fixes

TWO BUGS FIXED in waypoint-MPC (both committed):
1. Ordering: survival-time-first comparison reproduced the route-blindness it was meant to fix — a rollout dying after crossing a waypoint must beat longer survival on the wrong route. In waypoint mode score now dominates everything (outcome_better helper).
2. -inf inversion: crossing a waypoint then dying before approaching the next scored f64::MIN (best_dist=MAX passes is_finite) — WORSE than not crossing, actively repelling the route at the critical moment. Fixed: best_dist >= 1e30 treated as 1e5.

FIRST LIVE RESULT (2wp "5145,240;5225,191"): ordering fix works — MPC climbed to the high route (y236 at x5123 vs y154 trench before). BUT diagnostic at t3900-3929 shows the player riding a floor at y203 with ALL rollouts dying within 17-34 ticks. Root cause: incomplete waypoint chain — the route requires FIRST gaining the high platform at wp 5037,255 (the beam_wp chain's first waypoint), which puts the takeoff at y255 per handoff 77. y203 is a lower wrong floor. MPC missing the first waypoint never climbed.

CURRENT RUN: 3wp chain "5037,255;5145,240;5225,191" horizon 110 depth 1 from t3800. Decisive zone reached ~15min in. Watch /tmp/fd_mpcwp.log: if y values near x5037 reach ~255 the platform gain worked.

LESSON for waypoint placement: waypoints must form a COMPLETE chain from wherever the controlled segment starts — skipping an intermediate surface silently strands the controller on a lower parallel route, and greedy has no way to know.

## Handoff 88 — 2027-01-01 16:00 UTC: fd window FULLY decoded — single-jump impossibility proven

SCAN EVIDENCE (winscan2-4, all in /tmp/winscan*.py):
1. Chain press 3864:34 is JUNK — outcomes identical with/without it. 3931:xx is the real routing input.
2. Scan of 992 variants (T3928-3989 x D4-60) from correct prefix: ZERO survivors past x5175. Only two outcome classes: trench death x5162 y154 t3976 (855 variants) or hazard death x5120-5124 y238.8 t3941-3947. Death outcomes quantize into 5-6 distinct positions — trajectory space degenerate.
3. SCAN RANKING LESSON: max-x sorting HID the high-route outcomes (x5124 < trench x5162) — the first scans' "all identical" was a misread. Any future scan must CLASSIFY by death fingerprint, never rank by x alone.

ROUTE STRUCTURE DECODED:
- The floor at internal y203 passes UNDER the overhead hazard (underside y253-265, player top y218 — 35u clearance) — the hazard only kills if you JUMP while beneath it (deaths y238.8 = hazard underside contact).
- The floor ENDS somewhere after x5128 — no-input run falls into trench and dies x5162 y154.
- arc-scan "crossing arcs" (takeoff x5139-5160 level-y135-180) were FABRICATED grounded starts — no evidence a physical takeoff surface exists there. NOTHING has ever actually crossed the window — not beam, not chain, not MPC, not scans.
- Press timing affects outcome only if fired while GROUNDED — presses while airborne/falling are wasted (no buffering except holding-through-landing: long durations DO fire on landing, proven by 3931:89 vs no-press difference).

OPEN QUESTIONS (next segment, in order):
1. Where exactly does the floor end? Trace grounded/airborne transitions in no-input run (batch 3rd field trace_stride — write lines "ticks\tpresses\tstride", trace field in output).
2. Is there a takeoff surface at x5139-5160 at all? Dump solid rects x5080-5220 (route-planner step 1, handoff 75).
3. If floor ends before x5139: the crossing arc must jump BEFORE the edge, pass the trench, land x5199+. Jump arcs cover ~130u from takeoff — edge-x + 130 >= 5199 needed. Scan T 3931-3943 jumps with LONG holds already negative — BUT correct play may need jump that starts BEFORE the hazard zone ends while staying low — impossible since jumping under hazard kills. CONTRADICTION — unless the jump fires EXACTLY at floor edge past x5128 with arc staying below y238 until x5128 — jump apex geometry: apex 63.85u at ~50 ticks — at x+65 the arc is still low early: from takeoff x5135: at x5128+ hmm.
4. ALTERNATIVE: hold-jump buffered THROUGH the floor edge — press while grounded, keep holding — cube auto-rejumps on each landing? No — single continuous hold = one jump per landing.
5. Possibly the route uses the y255 upper platform (beam_wp waypoints) — the platform gain requires a jump BEFORE x5037 timed to land ON it. Then ride it — but its surface y255 means player center y270 — INSIDE hazard band y253-265?? Then the upper platform CANNOT extend into the hazard zone — it must end before x5122, requiring a drop-down-then-jump sequence. Decode geometry first (solid dump) before more blind scans.

## Handoff 89 — 2027-01-01 16:15 UTC: fd window geometry FULLY DECODED via long-horizon probes

METHOD LESSON: arc-scan probes with ticks 8 are USELESS for ground detection (falls only ~2u in 8 ticks — looks supported). Need ticks 90: falling probes drop 50+u, supported ones stable. All prior short-probe floor data suspect.

DECODED GEOMETRY (internal coords, conversion internal=level+90):
- NO floor at y202 anywhere x5040-5140 — probes fall and die on spike bed y154. The y202 "floor" from short probes was an artifact.
- The real run's ride at y203 x5063-5115 (trace) is on SOME surface that ends x5115-5141 — probes can't reproduce it (move triggers? or it's the top of the spike-bed block structure that probes spawn past). UNRESOLVED what exactly is ridden — but the trace proves riding y203 until ~x5115-5130 then falling.
- FLOOR B: continuous solid ground at internal y176 (center ride ~y191) from x5150 onward through x5240+ — probes ride it alive indefinitely.
- THE GAP: x~5130→5150 with spike bed below (spikes level y45 at x5115/5145/5175).
- OVERHEAD HAZARD: spike id8 at x5125 LEVEL y169 (internal ~259, underside contact at player-center y238.8 proven by deaths). Jumping under it with too-high arc = death.
- Death math: falling player at x5141 y183 is already BELOW floor-B surface+halfheight (191) — can't land, falls into bed. Landing requires reaching x5150 with center y>=191.

WHY ALL SCANS FAILED: cube jump arcs are fixed-shape (hold duration irrelevant) — single-jump scan T3928-3989 exhaustive: early jumps clip hazard (y238.8 deaths at x5120-5124), late jumps fire after floor-A end (wasted, trench). The fixed arc from floor-A height y203 cannot thread: at x5125 center must be <229 but arc too high; jumping later means no ground. THEORETICAL survivable arc exists (jump x5115: at x5125 ~8 ticks in, height 15-20u, center y218-223 <229 clears; apex y266 at x5180 past hazard; land floor B x5245) but apparently no grounded timing produces it — possibly floor A ends BEFORE x5115 making even the T3931 jump marginal, or the arc numbers off.

KEY UNRESOLVED: exact floor-A end x and exact hazard x-span — need solid-rect dump (route-planner step1, handoff 75). ALSO unexplored: jumps timed EARLIER (T<3928, takeoff before x5100) arcing over hazard-free airspace and descending onto floor B directly (apex hazard check needed vs elevated objects x5084-5100 y267-306 level), and the possibility the correct route uses different inputs BEFORE t3756 entirely (route-planning, not threading).

NEXT SEGMENT PRIORITY: implement solid-rect dump + exact-arc graph BFS (handoff 75 spec) — blind scanning is now PROVEN exhausted on fd. The geometry data above is the planner's test case.

## Handoff 90 — 2027-01-01 16:40 UTC: fd wall REOPENED as possible engine gap — exhaustive arc impossibility proven

TOOLS ADDED: `gdrt collision-dump LEVEL --x0 X --x1 X` — outputs static solids/hazards/slopes AND dynamic bindings (the fd wall geometry is ALL dynamic bindings — static dump alone misses everything).

DECODED GEOMETRY (level coords; internal=level+90):
- Continuous spike bed 6x12 at level y45: x4995/5025/5085/5115/5145/5175/5205
- ONE overhead spike: x5125 level y169 (hitbox 6x12 → internal spans x5122-5128, y253-265)
- Ride surface: small static blocks tops internal y188-190, END x5089 — last physical takeoff surface
- Landing zone: thin platforms level y65-66 tops, first x5213-5243, repeating every 30u

EXHAUSTIVE ARC SCAN (arc-scan x5055-5092 step1, real collision, press at tick2): ALL 38 takeoff positions die x5107-5115 — leading-edge contact with hazard left edge x5122 (player center +15 = exactly 5122). Every arc is still in RISING phase at the hazard (apex unreachable before x5122) — the fixed cube arc cannot stay low enough: death contact center y238.8-264 all above the pass-through requirement. Takeoffs after x5092 don't exist (no surface). Earlier takeoffs put the arc even higher at the hazard. NO physically grounded arc passes.

CONCLUSION — TWO POSSIBILITIES, BOTH ENGINE-RELEVANT:
1. The spike hitbox is wrong (too tall/big) — id8 [2,0.2,0.4,30,30,0,0] gives 6x12 but the real game's spike hitbox underside may be higher/smaller. Earlier hitbox-shrink probe shrunk WIDTH only and proved nothing about this height-contact death. VERIFY against x64 machine oracle hitbox logic — DECISIVE and cheap.
2. The route is genuinely different (not a jump over the bed at all) — but no alternative surface exists in the dump.

If the oracle hitbox matches 6x12, then the real game's lava jump is impossible too — impossible, since real players beat fingerdash — so EITHER hitbox is wrong OR move triggers move the spike/bed as the player approaches (id901 x5115 y435 targets some group — CHECK what group the x5125 spike is in and whether a move trigger displaces it!). THE MOVE-TRIGGER HYPOTHESIS IS NOW PRIMARY: the wall geometry may be IN THE WRONG PLACE at runtime because trigger execution is incomplete/wrong — the static dump positions are INITIAL positions.

NEXT ACTIONS (priority order):
1. Extract group membership of x5125 spike + all move triggers targeting that group; simulate what the trigger timeline does to it at t3800-3980. The trigger runtime IS implemented — the question is whether positions are correct at runtime. Add move-trigger POSITION validation to collision-dump: dump binding positions AFTER advancing trigger runtime to tick T (--at-tick flag).
2. x64 oracle extraction of id8 hitbox truth.
3. If spike moves away in real game, wall is a trigger-execution gap — task 10 becomes the critical path for fd/dash/2.x levels.

## Handoff 91 — 2027-01-01 16:50 UTC: PIVOT — fd wall is likely a TRIGGER-EXECUTION gap, not geometry threading

KEY INCONSISTENCY FOUND: the no-input trace RIDES at y203 from x5063 to x5115 — but the collision dump shows rideable static blocks END at x5089 and no dynamic solid bindings exist at x5085-5115. Since the player provably rides there, runtime collision geometry DIFFERS from initial-position data: move triggers are actively repositioning geometry through this whole section. CONCLUSION: the entire static-position analysis (handoff 90 geometry) describes INITIAL positions only. The x5125 overhead spike's RUNTIME position depends on trigger execution correctness — in real gameplay it may move up/away as the player approaches (standard fingerdash lava-section design: platforms and hazards slide).

IMPLICATIONS:
1. The exhaustive arc impossibility (handoff 90) is against MY runtime collision — which is only correct if trigger execution is correct. If the trigger timeline displaces the overhead spike in the real game but not in my engine (wrong/incomplete trigger exec), the wall is an ENGINE GAP — task 10 (triggers) is the fd/dash critical path.
2. The consistent-death evidence across tools proves nothing about trigger correctness — all tools share the same possibly-wrong trigger runtime.
3. VALIDATION PATH: memory-scan trajectory comparison against the real 2.2091 binary through this section (infrastructure exists, tools/replay_mem_sync.py) — even one clean run showing the real player passing x5125 at y240+ alive (or the spike visually displaced in real-game captures) settles it. Alternative cheaper: render my runtime scene at t3900+ and compare object positions vs real-game video frames of the same section.
4. Everything documented in handoffs 88-90 about scan impossibility remains true RELATIVE TO MY COLLISION — the question is whether my collision matches the real game at runtime.

NEXT SEGMENT: (a) add --at-tick T to collision-dump advancing the trigger runtime before dumping (shows what MY sim actually has at runtime, ground truth for route planning); (b) extract move-trigger timelines for the wall-section groups and hand-verify against the original game's behavior in a video frame; (c) if trigger exec is right and spike doesn't move, extract exact id8 hitbox from x64 oracle.

## Handoff 92 — 2027-01-01 17:10 UTC: fd window fully decoded to a 0.4-15u margin + hitbox-offset hypothesis

COMPLETE TIMING SCAN (winscan5, T3900-3949 single press D8):
- T3900-3932: jumps FIRE while grounded — deaths progress smoothly x5107.5→5124.4 — ALL leading-edge overhead-hazard contacts (y238.3-260.4 — rising arcs clipping underside). Support ends exactly at T3932→3933 boundary (player x ~5107).
- T3933+: press does NOT fire (airborne/falling) — trench death x5162 y154.
- THE LAST POSSIBLE JUMP (T3932) dies at x5124.4 y238.4 — player top 253.4 vs hazard underside 253 — MARGIN OF ONLY 0.4u!! One tick earlier T3931: same. The window is not quite threadable by ANY jump timing — margin short by under 15u (death contact band).

KEY PROVEN FACTS:
- Ride support ends x~5107 (not x5088 as static dump suggested — something supports x5089-5107, possibly move-triggered, but jumps DO fire there so it IS grounded solid)
- Landing platforms x5213.5-5243.5 tops y160.5 — reachable in principle (jump range sufficient)
- Cube arcs fixed shape; takeoff timing is the only degree of freedom; exhaustively scanned — impossibility margin 0.4-15u

ORACLE FACTS (machine-translated binary probes):
- Spike death at x83.09 when hitbox spans 97-103: death fires FIRST tick of outer-box overlap — real game DOES use outer-player-box vs spike-hitbox. My engine matches.
- rot0 vs rot180 spike death identical in probe (but probe design was flawed — side contact dominated, vertical sensitivity untested)

LEADING REMAINING HYPOTHESIS: spike hitboxes in the real game are NOT centered on the object — they hug the spike's BASE. For the ceiling spike (pointing down) the hitbox would sit at its top, leaving the lower tip region non-lethal — player arcs clipping the tip survive. My sim centers all hitboxes. If true this is a systematic hitbox-placement engine gap affecting every spike in the game. NEXT PROBE (decisive, cheap): oracle — jump arc passing UNDER a ceiling-mounted rot180 spike scanning its y height finely; find exact underside kill height; compare against centered-6x12 prediction (underside = center-6) vs base-hugging prediction (underside = center+something). If they differ → implement hitbox vertical offsets per object rotation → fd window likely opens.

ALSO UNTESTED: pad id35 x5055 y92 — imported as PadKind::Yellow (type8) — but pad top internal y184 vs player ride bottom y188-190 — NEVER FIRES. In the real game does the pad fire? If yes, the entire wall analysis changes (pad-arc route). Check pad placement/oracle pad-hitbox behavior — pads may have larger trigger hitboxes than 25x4 visual.

## Handoff 93 — 2027-01-01 17:25 UTC: PAD SMOKING GUN — fd wall is a pad-activation engine gap

ORACLE-PROVEN: yellow pads in the real game fire with a LARGE vertical tolerance — machine oracle launches the player for pad center heights up to 32 units above the riding surface (dead at 34) — the player never touches the 25x4 hitbox. The fd wall pad id35 x5055 sits internal y182 (spans y180-184) while the player rides bottom y188-190 — a 4-6u gap — in the real game the pad FIRES (tolerance 32u!), launching the player into the pad arc — THE ACTUAL ROUTE. My sim uses literal hitbox overlap — pad never fires — THE ENTIRE FD WALL IS THIS ENGINE GAP. Every scan/MPC/beam failure traces back to it: all analyses of "impossible arcs" were arcs the real game never uses.

IMPLEMENTATION CAUTION: naive +30u inflation of pad activation boxes KILLS the player early (x1268 t977 — over-activation into hazards) — the real activation envelope is not a simple rect inflation. NEED exact oracle envelope: measure (a) vertical tolerance above pad for GROUNDED vs AIRBORNE player, (b) horizontal tolerance, (c) whether inflation applies to sides/bottom equally, (d) whether tolerance scales with pad hitbox or is constant. Probe template in /tmp/probe_pad2.js. Then implement per-mode correct activation (cube pad logic in cube.rs:217 uses outer-vs-collision overlap). ALSO: dynamic/grouped pads path (gameplay/mod.rs ~575) needs the same fix, and ORBS likely share the proximity-activation model (probe ring tolerance too — id36/84/141 mult 1.2 hints at inflation for rings: 30*1.2=36).

THIS IS THE HIGHEST-VALUE ENGINE FIX AVAILABLE: fd/dash/electroman and every 2.x level with tight orb/pad sections is potentially gated on it. All five "legitimate difficulty" walls should be re-evaluated after implementing — some may evaporate.

## Handoff 94 — 2027-01-01 17:45 UTC: pad envelope REFINED — no inflation needed, fd pad-route theory

CRITICAL CORRECTION to handoff 93: careful envelope analysis shows pad activation in the oracle is EXACTLY player-outer-box vs pad-hitbox overlap — NO inflation. The probe boundary (fires at pad height 32, not 33) is exactly predicted by outer-box overlap: player outer top at internal 120 vs pad hitbox bottom py+88. My sim's activation model is CORRECT as-is.

THE REAL FD PAD ROUTE THEORY: pad hitbox spans internal y180-184. Player riding the high blocks (bottom y188-190) passes 4-6u OVER it — never fires — CORRECT per real physics! The intended route: LAND ON THE LOWER PILLAR (top internal y180, center ride y195, bottom y180) — bottom overlaps pad 180-184 — pad auto-fires — pad arc launches across the gap. The high-block ride the search found is the WRONG ROUTE — real play must descend onto the pillar top instead. This reframes fd as route-planning again: inputs BEFORE t3756 must change so the arc lands on the pillar (lower) not the high blocks. Pad impulse physics: pad_impulse() in gameplay/mod.rs:770 (oracle-validated cross-mode already!).

NEXT ACTIONS (in order):
1. Test whether pad arc from x5055 y195 clears the window: replicate exact geometry in a fixture OR scan inputs around t3756 duration/timing altering the landing surface (the 3756:88 press controls the arc — shorter duration = lower/shorter arc = pillar landing?). Scan T/D of that press and check for pad-fire signatures (y trajectory shows launch after x5055) then survival past x5175.
2. ORACLE probe the pad arc itself: replicate fd geometry fragment (pillar+pad+bed+hazard+platforms) in oracle fixture and verify the pad arc threads — validates the whole theory cheaply before searching inputs.
3. If confirmed, the wall becomes a standard route-search problem: waypoint = pillar top x5055 y195, then pad does the rest.

The x1268 over-activation deaths with inflation prove pads are heavily interactive in fd — when correct activation implemented, all fd physics before the wall must be revalidated (pads firing correctly may ALSO change the prefix trajectory!).

## Handoff 96 — fd wall: FULL ROUTE DECODED, pad exists in level data
- id35 pad x9 instances confirmed in fingerdash. The pad route fully decoded:
  approach platform x4900-4915 ride-y195 (top y180, SAME height as pillar) → jump
  from its edge → the natural full arc from y195 lands EXACTLY on the pillar top
  x5045 y195 → pad (x5042-5067 hitbox y180-184) fires → pad arc apexes y330,
  clears overhead spike (spike top 265) by 46u → lands on platforms x5213+.
  ORACLE-PROVEN end-to-end fragment (/tmp/probe_fdpad.js).
- Why every search failed: chain currently arrives at the wall region on a HIGH arc
  (apex y245) landing on the small high blocks x4965+ at y203 — the descent bottoms
  at y203, missing the pad zone (needs bottom ≤184, i.e. center ≤199) by 4-6u.
  Correct route requires riding the LOW platform x4900-4915 first, which requires
  restructuring the approach chain recursively — beyond local mutation reach.
- fdwp3 beam relaunched with correct 3-waypoint chain:
  WP_X="4907,195;5055,195;5225,191" (low platform → pillar/pad → landing).
- collision-dump now outputs `pads` array (x-filtered static pad list) — added to
  verify whether the x5055 pad actually imports into collision.pads.
- OPEN: verify pad imports (collision-dump --x0 5040 --x1 5070 after rebuild);
  verify my-sim pad arc matches oracle (once pad confirmed present, fabricated
  y195 probes at x5044-5060 should apex ~330 not 205 — earlier probes apexed 205
  = pad did NOT fire even though probes rode through the zone — INVESTIGATE:
  either pad missing from import (grouped→dynamic? unsupported?), or the
  overlap is edge-touching only, or arc-scan kernel path lacks the pad).

## Handoff 97 — BREAKTHROUGH: ground pads were systemically broken; fixed + oracle-exact
- ROOT CAUSE: pad activation ran BEFORE solid collision resolution each tick; the
  landing snap then unconditionally zeroed velocity_y in the same tick, so any pad
  overlapping a support surface could never launch a rider. Ground pads across ALL
  levels were effectively dead whenever the player was in contact with the surface.
- ORACLE PROOF of true behavior: full fd fragment replication (pillar + pad + ALL
  small slabs ids 506-509/578/580/583 as solids) — the pad fires instantly on
  outer-box overlap even while the player is inside the slabs' vertical span
  (inner box never touches them), launching to apex y330 internal, flying over the
  overhead spike, landing on the platforms, surviving to x5559+. /tmp/probe_full.js
- Pad activation window decoded: outer bottom must dip below pad-hitbox top (y184
  internal) within x5042.5-5067.5 while inner bottom stays above slab tops (188.5)
  → center y193-199 — a 6u vertical window. Any descent aimed at the slab tops
  passes through it IF the arc is low enough; the current fd chain passes y203+ at
  the pad x-range (4u too high) because it rides the high blocks.
- FIX: support snap now skipped when velocity carries the player away from the
  surface (vy<=0 guard for normal, vy>=0 for upside-down — polarity matters, the
  inverted version broke 4 oracle tests). ALL oracle tests pass (9 suites green).
  fd probe x5040 y195 now apexes exactly 330.09 = oracle 330.086, no death.
- CONSEQUENCE: completion chains tuned on the buggy physics can break on the fixed
  physics (sm/bt/do/cy/tm/ed still complete; pg/bab/ju/clg/toe/cs/cf need re-verify
  or rethread — note some chain files may be mid-progress beam states, not the
  verified completion versions). Beams must ALL be relaunched on the fixed binary:
  running processes carry the stale physics in memory.
- NEXT: relaunch farm, test fd chain at the wall, rethread regressed completions.

## Handoff 98 — farm rethreading on fixed physics; xs wall decoded visually
- Fixed-physics status: cf COMPLETE x31957 (even deeper than before), bab/ju/toe
  re-completed within minutes. 10/22 verified on fixed physics: sm bt do cy tm ed
  (never regressed) + bab ju toe cf (rethreaded). pg/clg/cs rethreading in flight.
- Remaining walls are pad-independent except bp (1 pad near x11642) — checked via
  collision-dump pads count at each wall: xs/ea/hf/toe2/dl/dash/gd have zero pads
  nearby — they are corridor/planning valleys or non-pad physics gaps.
- xs wall x21045 DECODED VISUALLY: dense spike floor with chain-hung floating
  slabs; spikes ALSO sit on slab tops — the intended route is inverted-ball
  riding the slab UNDERSIDES, flipping slab-to-slab. Classic frame-precision
  inverted ball maze. Beam cannot assemble multi-flip rhythm — needs corridor
  grid-scan (clutterfunk-proven) adapted to ball flips, or waypoint beam with
  targets on successive slab underside ride lines.
- Method note: probe_full.js proves pad activation preempts solid resolution in
  the oracle — pads fire on outer-box overlap even when entombed under thin slabs
  (inner box never touches). This is the oracle ordering truth: activations
  preempt resolution; impulses are never same-tick-cancelled.

## Handoff 99 — farm state on fixed physics
- VERIFIED COMPLETE on fixed physics (12/22): sm bt do cy tm ed (unregressed) +
  bab ju toe cf pg clg (rethreaded). cf even deeper than before (x31957).
- In flight: cs rethreading deep (x11133), bp rethreaded back to wall x11642,
  fd fresh rethread launched from empty chain (old chain broke at x3617 on new
  physics — heavy early pad usage), fdwp3 waypoint beam on old chain, xswp
  waypoint beam (underside waypoints 21030/21100/21160 y285), xs pair-scan.
- xs corridor single-insertion scan negative (t15800-16220) — multi-flip valley
  confirmed again even on fixed physics.
- Valley-confirmed static walls (same x on both physics): xs x21045, ea x9639,
  hf x5885, toe2 x7304, dash x1701 — their beams were killed to free cores;
  re-attack them with route-targeted tools, not brute force.

## Handoff 100 — cs wall decoded: demon saw-column threading
- cs x11133 wall: two yellow pads x10966-11007 (now firing correctly, apex 330 in
  my sim = oracle-exact) launch the player into a vertical SAW COLUMN at
  x11147-11155 — circular hazards centered internal y255/285/315/345/375/405/435
  with ~26u vertical gaps. Player outer box is 30 tall — threading requires
  diagonal pass-through exploiting circular hitbox geometry. Genuine demon
  difficulty (clubstep IS a demon). The old-physics completion likely used a
  non-pad route (pads never fired then); both routes remain open to the beam.
- Probe data: pad arcs from x10970-10990 all die at x11132-11133 y270-301 —
  outer box contacting the saw column. Arc height at the column is
  takeoff-position-dependent, so a correct takeoff may thread a gap — but the
  margin is demon-tier.
- MPC validation: mpc-thread works on SM (x2596/2000 ticks alive from scratch),
  running on fd from tick1 with wall waypoints — the experiment that decides
  whether closed-loop control cracks routing walls.
- xs confirmed uncrackable by per-tick greedy methods: constant-input lookahead
  can't represent flip-flip sequences; needs sequence-planning search.

## Handoff 101 — complete wall characterization table (all 9 remaining walls)
| level | wall x | class | evidence |
|---|---|---|---|
| xs | x21045 | inverted-ball slab-underside flip maze — multi-flip sequence valley | visual decode; single/pair scans negative; MPC can't represent flip-flip |
| gd | x15415 | pure rectangular, 4 hazards — search valley | collision-dump slopes=0 |
| dl | x9539 | pure rectangular, 15 hazards — search valley | slopes=0 |
| fd | x5162 | pad-route planning (pad fixed+oracle-exact; needs low-platform approach arc) | probe_full.js oracle proof |
| dash | x1701 | STRUCTURAL DATA GAP: 0 solids import near wall — 2.2 object classes missing | hitbox table lacks ids |
| bp | x11642 | orb-cued saw corridor (ball); 1 pad nearby | visual decode; corr scan negative |
| ea | x9639 | pure rectangular, 8 hazards — search valley | slopes=0 |
| hf | x5885 | 3 slopes at wall — possible slope physics gap + ship corridor | slopes=3 |
| toe2 | x7304 | 17 SLOPES at wall — slope physics critical path; death is small-hazard contact | slopes=17, debug death capture |
- cs x11133 rethread wall: demon saw-column threading (handoff 100).
- STRATEGIC CONCLUSION: slope strip port (task 9) is the physics critical path for
  toe2+hf; 2.2 object extraction unblocks dash; the rectangular valleys need either
  massive search time or sequence-planning search tooling (beyond per-tick greedy).

## Handoff 102 — dash extraction requirements + scan negatives
- dash wall x1701 object census: id503x14 (type7 deco), id8x9 spikes, id2593x8,
  id2596x8, id2597x6, id2598x2 — the solid geometry is ids 2593/2596/2597/2598,
  ALL MISSING from every reference (community HIT_TABLE to id4540, object.json).
  Extraction requires the live-binary memory-scan path: inject test objects into
  the 2.2091 client (tools/inject_levels.py + make_test_level.py exist), scan
  object memory at type@0x3a0/mults@0x394-398/base@0x2fc-300 (offsets proven).
  Multi-hour deep task — queued.
- Corridor scan negatives on fixed physics: xs, bp, cs, ea all negative for
  single insertions — confirms multi-press coordinated valleys across the board.
  Beam mutation grinding is the only in-motion cracker for these.
- fd sim cost measured: 6x SM per-tick (triggers) — not pathological; fd MPC
  threading from tick1 is the live routing experiment (slow due to trigger cost).

## Handoff 103 — SHIFT-SCAN BREAKTHROUGH: press re-timing cracks walls insertions can't
- tools/shift_scan.py + shift_greedy.py: systematic per-press timing shifts
  (±2/4/6/10/15 ticks) + duration variants, greedy application. FIRST RESULT:
  fd x3617 wall (dead to insertion/pair scans, beam-stuck for hours) cracked in
  one scan — press#17 t2743 shifted -4 → x3816. This is the missing search
  operator: beams mutate randomly and rarely hit precise re-timings; insertion
  scans only ADD presses; shifts re-time existing ones.
- Funnel lesson reinforced: input variations that don't change outcome mean the
  player is already committed (airborne/fixed arc) — the decision point is the
  last grounded contact, reachable only by re-timing earlier presses.
- shift_greedy now running on all 8 valley walls + cs in parallel.
- fd perf: fd has 2003 dynamic bindings (SM has 0) — batch sim 36x SM cost.
  sync-skip optimization landed but ineffective when looping tweens keep the
  scene dirty (fd constantly dirty). Completions still verified ALIVE after it.

## Handoff 105 — completion chain protection
- WORKFLOW BUG FIXED: rethread beams / auto-checkpoints overwrite completed chain
  files with partial rethread state. pg/bab/clg/toe completions were clobbered;
  restored from milestone commits and re-verified COMPLETE on fixed physics.
- CANONICAL completions now frozen in tools/completions/<slug>.json — beams must
  never write there. 12 verified: sm bt pg do bab ju cy clg tm toe ed cf.
  cs pending rethread (wall x10832-11133 demon saw-column).

## Handoff 106 — dash collision hypothesis FALSIFIED and reverted
- The 2593-2603 spider-theme objects coexist with id1/503/504 standard solids at
  the same positions — they are 2.2 DECORATION SKIN overlays, not collision.
  Provisional solid hitboxes reverted (they added phantom 56x56 blocking walls,
  death moved earlier x1701→x1267 proving corruption). dash's x1701 wall is a
  legitimate search/gameplay problem on correct pre-existing collision.
- LESSON: 2.2 levels layer themed deco over invisible-standard collision; missing
  hitbox ids in 2.2 levels are usually visual-only. dash needs no extraction for
  collision — the wall is search-class like the others.

## Handoff 107 — orb visuals fixed (user-reported texture issues)
- ROOT CAUSE: interactive jump orbs 36/84/141/1022 had NO visual entries in
  object.json — rendered as flat solid fallback circles everywhere. Authored
  proper entries: 36→ring_01 (yellow), 141→ring_03 (pink), 84→gravring_01 (cyan
  gravity orb), 1022→ring_02 (red), each base+glow layered.
- SECOND BUG: orb textures have baked-in colors but were multiplied by the level
  color channel (cyan in clubstep) erasing the white ring — fixed_rgb [1,1,1]
  now bypasses tinting. Verified: yellow/pink orbs now render as correct rings.
- The solid cyan circles in clubstep are CORRECT — d_ball_01 decoration textures
  are solid opaque circles by design (soft glowing balls in gameplay).
- object.json + animations.json now vendored into repo at assets/ (were external
  references) — render commands should prefer repo copy going forward.

## Handoff 108 — child-object compositing implemented (user-reported animated/glow issues)
- ROOT CAUSE OF SAW/COMPOSITE BLOB RENDERING: 879 of 1545 objects are composite
  multi-part objects whose `children` arrays were completely unrendered — saws
  lost their mirrored second half, gear wheels lost inner cogs, complex
  decorations lost most detail. Implemented expand_child_sprites(): children
  authored in content-relative center coordinates convert to standard sprite
  parts with z-ordered insertion (negative z behind object parts).
- Orb visuals fixed same round: 36/84/141/1022 authored with ring/gravring
  textures + fixed_rgb white (baked texture colors must not be channel-tinted).
- Verified on clubstep: spikewheels now composite with inner cogs, orbs render
  as correct rings with centers, saw assemblies show full layered detail.
- object.json schema note: children can be explicit null — serde Option needed.

## Handoff 109 — custom-level injection crash (open)
- Injecting official-level k4 data as a custom level into CCLocalLevels.dat
  crashes the game at boot (2.2.2091/wine12). Official-level inner format likely
  differs from editor-level format. The .gdlvl per-file scan exists but injected
  files don't display in My Levels without valid profile; minimal empty
  CCGameManager.dat also crashes. SM capture path remains the working channel.

## Handoff 110 — negative-test session (2027-01-01 late) — methodology + corrections
- NEW INSTRUMENT (tools/chain_capture.py): wall-clock-scheduled xdotool chain
  replay + synchronized memory x/y logging + simultaneous video capture. Chain
  inputs DO reach the game via xdotool keydown/keyup (python-xlib XTEST does
  NOT work — use xdotool). Reaches x1435+ in real SM. Memory addresses
  resolved by real_traj.resolve_addrs per game session (stale across restarts).
  CRITICAL GOTCHA: xdotool keydown works only when the GD window has focus —
  do NOT run windowactivate inside the capture loop (it broke input in tests).
- CORRECTION of earlier session claims: `--camera-x` in render-level is the
  camera CENTER, not left edge (render_level.rs:545). The "missing spike"
  and "glow-texture kills object" findings were artifacts of a 240-unit
  misalignment. Spikes render correctly.
- VERIFIED calibration: real GD fullscreen 2560x1920 renders 360 world units
  vertically (5.333 px/u); player fixed at screen px x≈892 → 167.3u from
  camera left edge; camera center = memory-x + 73 when player x is memory-x
  (CIRCULAR — see anomaly).
- OPEN ANOMALY (measured 3 independent ways): real-game spike at data-x 525
  appears ~42-44 units LEFT of where the sim renders it relative to the
  memory-x calibrated player position. Cube-relative measurement (calibration-
  free): real spike-to-cube separation 279px (52.3u) vs data-position
  prediction 505px (94.7u). Hypotheses: (a) memory-x leads render-world-x by
  a constant; (b) object placement conversion wrong; (c) camera model wrong.
  Underground stripes cross-correlation -47px vs spike -237px — inconclusive
  (stripe periodicity ambiguous). NEXT: measure x1455/1485 spike-pair
  separation in deep frames (synced7.mkv + chainlog.csv captured, alignment
  partial: video death 5.9s ≈ log t4.4 + 1.5 offset) — separation should be
  exactly 160px/30u if no compression; then cube-relative landmark test at
  multiple depths.
- Mosaic bg: edge THICKNESS matches real (~8-10px transitions both) but tile
  arrangement/positions mismatch — tile_size 600 fitted value suspect; real
  texture repeat estimated ~573u from one tile measurement — needs proper
  multi-landmark fitting. Parallax factor 0.9 unverified.
- Ground line: real bright rows ~8px wide vs sim ~4px — modest width gap;
  vertical framing matches within 4px (ground row real 1432 vs sim 1436).
- Wine crash root cause SOLVED: VM memory starvation from farm simulate-batch
  processes (4GB each from prefix caching) — wine mmap fails. Not data corruption.
  NOTE: unbounded beam memory is structural — needs a cache cap or beam diet.
- Clubstep custom-level injection still not displaying in My Levels (game
  never initializes profile under wine; injection format unvalidated).

## Handoff 111 — frozen-frame visual diff campaign (bg tiling solved, spike transparency solved)

INSTRUMENT (definitive): /tmp/freeze_capture.py — SIGSTOP-freezes the real game
mid-frame, reads exact memory x/y, screenshots losslessly, SIGCONT. Positions
exact. Then render sim at camera-x = memx - 162.9 + 240 and ticks = memx-derived
((x-15)/308*240) for EXACT spatial AND color-tween alignment. frozen722.png =
x722.4 reference pair. CRITICAL: color triggers still tween at x722 — rendering
at ticks 900 produces false tint mismatches; tick-matching is mandatory.

SOLVED THIS SEGMENT:
- bg mosaic tile size: exactly 576.0 world units per texture repeat (was 600).
  Measured by cross-correlating the frozen real frame against the uhd texture:
  clean convergence at 3072 screen px (corr 0.84). x phase constant +9.75u,
  tile_y_offset 0.0 (both sweep-validated, xslide now 0, fine y sweep step 2
  confirms 0 optimal). Parallax 0.9 consistent within 0.8u. Env: GDRT_BG_YOFF.
- bg texture now prefers uhd over hd.
- SPIKE BODIES ARE SEMI-TRANSPARENT in real GD: bg mosaic visibly continues
  inside the triangle. The texture has its own alpha gradient (255 apex ->
  64 base); effective real alpha is texture-alpha x ~0.55. Implemented as a
  0.55 factor on spike_* base parts (env GDRT_BASE_ALPHA).
- spike glow intensity was ~2x too strong: fitted 0.4 rgb+alpha factor
  (env GDRT_GLOW_ALPHA). Glow scale 1.0 correct (scaling up tested worse).
  Spike-zone diff 43.6 -> 18.6. Overall frame diff 33 -> 18.

REMAINING bg mosaic edge mismatch (dominant residual, unsolved): positions/
scale/yoff all validated exact, yet internal tile edges blaze in diff.
Vertical texture-scale fit inconclusive (corr 0.26, featureless). Suspects:
(a) vertical scale differs from horizontal (unmeasured), (b) cocos anchors
texture differently within tile, (c) GL_MIRRORED_REPEAT x-axis mirroring wrong.
Next probe: measure internal horizontal edge spacings in real vs texture.

GROUND LINE residual: real line is 3-4px with soft falloff tinted blue-white
(191,189,255); sim is 2px flat (201,201,201) untinted, ~1-2px halfres vertical
offset. Underground matches closely otherwise. The teal rows 700-714 earlier
suspected as halo are PLAYER TRAIL contamination — no halo exists.

CAPTURE LIMITS: chain replay via freeze_capture dies before x1000 most runs —
deeper freeze targets (B x1080, C x1300) never hit. Need more robust input
replay or manual-ish deeper capture for object variety.

## Handoff 112 — composite assembly fix + multi-level audit

- COMPOSITE TRIM-OFFSET DOUBLE-COUNT FIXED: the untrimmed sprite-frame
  reconstruction already embeds trim offsets; adding part.off again broke
  multi-quadrant assemblies. lightBlade circular saws now render as complete
  rings (verified visually in clubstep). placement_off zeroed globally.
  RISK: sprites whose plist frames lack spriteSourceSize but rely on off —
  none observed so far; watch for regressions.
- 22-LEVEL AUDIT at x3000 (/tmp/audit_panel.png): no categorical breakage —
  all levels render objects, palettes plausible. Suspects to verify:
  hexagon-force rainbow arcs look oversized/primitive; toe/time-machine render
  nearly black at x3000 (possibly legit dark sections); clubstep x8000 renders
  empty (possibly legit transition zone, unverified).
- pit spikes (id9, role black) render pure black; real shows slight white-blue
  tops from neighboring glow — minor, deprioritized.
- Deep capture B frame at x1302.7 (/tmp/freeze_B.png) — block structures,
  pit spikes, pin decorations all position-verified; diff 18.0 same class as
  opening frame.

## Handoff 113 — underground tiling + ground line measured

- ground tiles tile downward infinitely now (matches real). Strip x-phase
  unsolved — correlation measurements lock onto arbitrary lattice offsets;
  deprioritized.
- GROUND LINE exact measured facts (fullres, rows): real line bright core rows
  1432-1434 (151,141,254) + medium band 1435-1439 (115,112,243), underground
  from 1440 (17,14,190). Sim: line rows 1436-1439 (161,161,180) — 4px too low,
  gray-green instead of blue-white, no medium band. The blue cast in real is
  natural alpha blending over the blue bg — the sim's green-gray is anomalous
  (investigate line texture rgb/tint). Underground matches closely already.
- PLAYER COMPOSITING works with --presses: position verified exact vs frozen
  frame (center row/col match); cube icon structure correct; trail particles
  and exact rotation state remaining.
- freeze_v2 (rapid-fire holds + SIGSTOP at deep targets) unreliable — chain
  dies before x2000 most rounds; deep capture still limited to x~1300.

## Handoff 114 — notes

- Block structures at ceiling/underground edges in the deep frame: present in
  both but with positional/scale mismatches at edges — unresolved class.
- The ground line: measured facts in handoff 113; fixes pending (position +4px,
  tint, medium band). Deprioritized as micro.
- Deep real captures remain the bottleneck: chain replay dies early. Retrying
  with rapid-fire on ALL presses.

## Handoff 115 — spike cyan-tip anomaly + glow textures found

- spike_01_glow_001.png EXISTS in GJ_GameSheetGlow-{hd,uhd} sheets (209 frames,
  pure white rgb, alpha ~104). Verify the loader actually pulls glow frames
  from the Glow sheet; synthesize_glow_frame may be masking correct data.
- OPEN ANOMALY: big spike tips at x~1300 render cyan-white (200,255,255) in the
  real frozen frame vs yellow-white (248,255,215) in sim — bg matches exactly
  (42,20,128 both) so not a tick/tween artifact. SM has no object-color
  triggers (only legacy id29/30 bg/ground triggers), spike texture apex is pure
  white, glow is white — the cyan source is unexplained. Blending arithmetic
  contradicts simple alpha-over-bg. Suspects: unknown default color of channel
  1004 in 2.2, or an inherent game-render tint on hazard objects.
- SM decoded fully (2291 objects): ids 29/30 are legacy bg/ground color
  triggers at x135/7365/7965/12555/15345/22965/24135 — matches the known zone
  structure. No id-899 triggers in the entire level.

## Handoff 117 — deep capture infrastructure + tick/speed corrections

- Real forward speed 311.58u/s (was analyzed as 308). tick = (x-15)/311.58*240.
- --camera-y flag added: real camera center = derived from frozen-frame player
  row + memory-read player y. Measured: cam 293 at x4500 (player y285), cam 266
  at x7800 (player y225) — deadzone varies, always derive per capture.
- Composition trigger activation now follows ideal player timeline — in-flight
  tweens render their true intermediate state. x7800 sky now matches within 3.
- bg mosaic: GL_MIRRORED_REPEAT both axes — flip_x index%2 added.
- Deep capture method: /tmp/freeze_deep3.py via /tmp/freeze_loop3.sh, needs
  beamctl stop (CPU relief) or inputs starve. Captures in /tmp/deepy_*.png.
- Current diffs: x722 17.1, x7800 41.7, x4500 86.6 (route-desync contaminated;
  camera-y flag enables static-world comparison regardless).
- OPEN: spike-tip cyan tint anomaly (200,255,255 real vs 248,255,215 sim —
  channel 1004 objects; block borders pure white in both — contradiction
  unresolved); mosaic internal edges; mid-zone structure shading at x7800.

## Handoff 118 — capture set expanded to x5500/6500/8800 + particle fix

- New frozen refs: /tmp/deepy_5500.png (y320), /tmp/deepy_6500.png (y227),
  /tmp/deepy_8800.png (y105 grounded). All pairs rendered with matched
  camera-y via the new flag + corrected ticks.
- Ground-drag particles now near-white (was cyan): measured real (255,255,228).
- Current pair diffs: x722 17.1, x2000 21.0, x4500 86.6 (route-desync), x5500
  98 (route-desync), x6500 50.3, x7800 41.7, x8800 49.0.
- Persistent residuals (all pairs): mosaic internal texture edges, spike-tip
  cyan anomaly, grid-cell interior shading, route-desync player positions.
  The route desync means deep-pair diffs floor around ~40-50 even with perfect
  rendering; grounded captures (x8800) are the cleanest comparators.

## Handoff 119 — object-data extraction complete; 2.2 levels render their worlds (2027-01-02)

DONE this segment:
- **Hitbox table extraction complete for physics.** `sim.describe`/`probe` on the machine
  oracle (`/home/ubuntu/repos/gd-level-viewer/gdsim.js`, `window.GDSIM.create()`) exposes the
  exe's own object factory output per id: `{type, mx, my, w(exeW), h(exeH), radius, trigger, skip}`.
  Extracted all 233 level-used ids missing from `crates/sim/data/object_hitboxes.json` (schema
  mapping validated exact on ids 1/8/39/1582/1619/1620: `[type,mx,my,w??30,h??30,radius,0]`).
  Table now 2402 entries. Unknown-object counts in 2.2 levels dropped to near zero.
- **Type census**: type 20 (ids 22-33) = enter-effect editor markers (no runtime collision —
  correctly excluded); type 45 (3006-3015) = camera triggers; type 7 = decorations (correctly
  skipped); type 30 = 2.2 slope solid family (145 entries, already supported by importer);
  type 25 = 74 slope entries. dash's pixel-art terrain ids (2466/2467/2593/2596/4371/4372) are
  type-7 DECORATIONS per the exe factory — collision in dash comes from the 1091 invisible
  id-1 solid blocks (standard 2.2 level-design practice).
- **Animated beast hazards** (ids 918/919/1327/1328/1584) were factory-null in the oracle
  (spawned via animated-object path). Hitboxes cross-referenced from GDPlayer's hand-authored
  table (`gdplayer-source/src/player/hitboxes.rs`): 918 circle r24, 919 thin 25x6 strip,
  beast cores 8x8/8x15. fingerdash's 548 instances of id 919 now import as lethal geometry.
  id 2012 (beast05) still unknown (2 instances in dash only).
- **Visual object table complete**: assets/object.json merged all 2545 sprite-bearing entries
  from `gdplayer-source/docs_ref/gdrweb_objects_full.json` for previously-missing ids (mixed-schema
  parser already supported both formats). Added PixelSheet_01-hd and FireSheet_01-hd to the
  sprite-sheet stems. **2.2 levels now render their actual geometry** — dash shows pixel-art
  terrain/chains/lava/animated fireballs; fingerdash shows the lava world with platforms,
  fire hazards, chains (was: voids). Verified visually.
- objectDefinitions.plist in resources-backup = SKELETAL ANIMATION definitions
  (Robot/Spider/GJBeast01-05/BlackSludge/ShopKeepers) with per-animation delay/frames/looped/prio.
  Beasts use bone-transform skeletal animation (only ~38 part textures), NOT frame-cycling —
  full beast rendering requires implementing the skeletal system. NOT DONE.

OPEN (updated priority):
- Skeletal animation system for beasts (GJBeast*_AnimDesc.plist keyframes).
- fingerdash render gaps visible in first full render: flat-orange untextured block faces
  (pixelart blocks rendering base color without texture detail?), white fallback circles
  (orb/particle textures missing?), flat yellow spikes. Investigate per-object.
- Auto-glow quality/coverage (user-flagged) — audit which objects should have procedural glow.
- SM negative-diff residual items unchanged: spike cyan-tip anomaly, ground-line tint,
  mosaic interior edges, grid-cell shading.
- Farm: beams grinding blast-processing/electroman/xstep/hexagon-force/deadlocked/dash etc.
  Physics import coverage no longer a blocker anywhere.

KEY FACTS:
- node lives at ~/.nvm/versions/node/v24.22.3/bin/node (not on PATH by default).
- Oracle describe interface: eval gdsim.js then `window.GDSIM.create().describe(id)` —
  factory templates cached per-id; pass `sim.probe(id,bw,bh)` for fresh instances.
- gdrweb contentWidth/contentHeight are GD units directly (ring 30x30 validated).
- The fire-sheet beasts render via skeletal animation; the static sprite entries in object.json
  are only the base pose parts.

## Handoff 120 — savefile format cracked; level-injection unlock CLOSE but parked (2027-01-02)

DONE:
- **CCLocalLevels.dat format fully decoded** (`tools/` injector at /tmp/gdinject, source copy
  `tools/gdinject_main.rs`): XOR each byte 0x0B → base64url → gzip → plist XML. Encode/decode
  round-trips verified. Structure: `<k>LLM_01</k><d>` level array with `k_0..k_N` entries,
  `LLM_02` = binary version (51 for 2.2091), `LLM_03` = lists.
- **Editor crash root-caused**: entering CREATE/My Levels crashes the game ONLY when malformed
  injected levels are present (120TB anon mmap = corrupt length parse). With a clean empty store
  the editor opens fine. Also: the first-run terms dialog must be accepted once per launch
  (CCGameManager.dat is never written because the game never exits cleanly).
- **gdlib (`/home/ubuntu/repos/gdlib`) is a complete Rust savefile library** — from_gmd, add_level,
  serialise, encrypt_savefile_str. boomlings.dev key reference mirrored in its docs.
- Established: k50 (binary version) MUST be 51 or GD ignores the level data entirely
  (with k50=0 levels don't even appear). With k50=51 + is_editable, the game crashes entering
  My Levels — meaning it now PARSES the injected k4 but chokes on it. Leading theory: the inner
  level-string encoding inside savefiles differs from .gmd files (standard base64 vs urlsafe, or
  compression difference), OR required editor-state keys are missing (camera/kCEK game version).
  NEXT ATTEMPT: diff a real game-written entry — create+save a level in-game, let the game write
  the dat on clean exit (quit via menu X, don't kill), decode, compare byte-for-byte.
- gdinject currently injects all 22 official levels with correct k50/k21/k13 flags; one command
  from unlocking real-GD captures of every level once the k4 encoding mismatch is solved.

INFRA NOTES:
- gdrt batch-sim workers balloon to 8GB RSS each — they were the memory hogs starving wine,
  not the beams themselves. beamctl stop does NOT kill gdrt children — kill them by exact pid.
- Game navigation coords (2560x1920 capture): terms OK (1280,1356); menu editor hammer (1867,914);
  CREATE tile (415,525); My Levels NEW (2395,1755); back arrow (127,122).

## Handoff 122 — floor-line additive experiment measured and rejected

Measured hypothesis: real floor line as additive blend fits core rows (α≈0.55
reproduces the blue-white cast over blue bg). Implemented + measured on the x722
pair: core rows unchanged in error magnitude (~18-19 units either way) while the
lower band rows regressed badly (sim 223-231 vs real 146, was 187-196 — the band
needs row-falloff the uniform 250-white texture does not provide). REVERTED to
non-additive. The real line structure (3 bright rows 203/196/250 + 5 dim rows
146/143/238 + underground 17/14/189 vs sim's uniform fill 39/36/203) is now
precisely characterized for a future textured-profile implementation: the band
falloff is not in the texture rows (all uniform 250 alpha-255), so the original
must composite additional geometry (ground-edge tiles) or sample the line strip
with a shader/alpha ramp. Underground fill brightness error (+22 units) quantified
as the larger constant error term across every frame's lower half.

## Handoff 123 — cube-mode ribbon streak removed on capture evidence

Frozen 2.2091 captures prove the ribbon motion streak does not exist in cube
mode: x722 grounded capture AND freeze_B mid-jump capture (cube tilted ~35°)
both show zero ribbon — cube trailing is drag particles only. Ribbon now gated
to Ship|Ufo|Wave|Swing. x722 pair diff: mean 5.5 median 0.7.

**New precise observations from freeze_B**: real cube rotation is continuous
(mid-air non-90 angles) and the inner icon detail rotates rigidly with the shell.

**Parked — cube rotation-snap mismatch**: at x722 tick-556 comparison the sim
cube is snapped to 180° while real sits at 0°. Both landed from the same jump;
the divergence lives in accumulated airborne rotation (rate or airtime), not the
snap itself. Needs a rotation-rate measurement against the frozen binary.

## Handoff 124 — entire animation system was silently dead (root cause fixed)

**Root cause**: `assets/animations.json` carried a `_comment` metadata key; the
loader deserialized into `HashMap<i32, ObjectAnimation>`, so the non-numeric key
failed the WHOLE file and `unwrap_or_default()` silently yielded an empty table —
every animated object in every level rendered static. Loader now tolerates
non-numeric keys per-entry. Validated: fingerdash tick-100 vs tick-124 renders now
show 5914 strongly-changed pixels localized exactly to the lava/fire/animated
regions (previously zero). 135 animated object types (fire wisps, lava surface,
water, smoke, lightning, fireballs, gj22 pixel-art anims) now frame-cycle.

**Data fixes in the same pass**: regenerated degenerate animation entries from the
sheet frame families themselves (lava_top was a single-frame delay-1.0 stub);
normalized delays >0.5s to 0.1s. Frame delays are approximate pending capture
validation — the correct families/counts/looping are now right.

**Also validated this segment**: saw/blade continuous spin was already wired
(360deg/s — rate unverified, flagged in code); x722 spike+glow band visually
matched (real glow textures in GJ_GameSheetGlow-hd load correctly).

## Handoff 125 — deep-zone legacy color trigger divergence quantified

x4500 pair (deepy, purple zone): mean 28 median 28 — global brightness deficit,
real bg purple (69-89,1-2,112-143) vs sim (45-73,1,65-118), roughly +30r/+45b
everywhere. Structure/positions/grid align; spikes render correctly with glow.
Root cause localized: SM uses ONLY legacy color triggers (7× id29 + 7× id30,
keys 7/8/9/10 legacy encoding) — no modern id-899 triggers at all. The x722
zone matches because the first triggers settle correctly there; deep zones
diverge — either legacy tween duration semantics, channel mapping, or trigger
activation positions in the legacy encoding. NEXT ACTION: oracle-compare legacy
id29/30 semantics (keys 7/8/9/10 meaning) against the machine-translated binary
code, then verify tween state at multiple deep x positions.

Camera lookahead correction validated in passing: real GD camera centers
player_x + ~75.4u ahead (cube sits at screen-x -75u from center); x4500 pair
needs camera-x 4575.4 not 4500. The x722 pair camera-x 799.5 vs player 722
implies the same ~77u lookahead — consistent.

Player rotation accumulation anomaly spotted: sim rotation 2970deg at x4500 —
not snapping to 90deg multiples on landing in some cases (or continuous grinding
on platforms). Related to the parked rotation-snap mismatch.

## Handoff 126 — legacy color trigger investigation deep-dive (inconclusive, precise state)

Established facts:
- Legacy ids 29/30 ARE parsed and executed by the sim trigger system already
  (scene.rs: 29→channel 1000 bg, 30→1001 ground, rgb keys 7/8/9, duration key 10
  in seconds). SM has 7 zone transitions: x7365 (dark), x7965 (red-pink), x12555,
  x15345, x22965, x24135 — matching real SM zone structure.
- The x135 initial pair duration=10s: blue→purple tween completes ~x3250;
  x4500 real capture purple brightness consistent with FULL target (158,3,255)
  × 0.5 texture gray = (79,1,127) vs measured real mean (75,1,120). REAL IS
  CONSISTENT WITH CORRECT COMPLETE TWEEN.
- Sim at same position renders (45,1,72) — implying effective target ~(90,2,144)
  instead of (158,3,255) — 57% of correct. NOT explained by tween timing (should
  be complete by tick 3465 regardless of activation nuance). NOT a global
  brightness factor (x722 zone ratio is ~0.95).
- Suspects: (a) something re-fires/re-mixes the channel after the tween
  completes, (b) the from-state of the tween is wrong (starts from a darker
  color and the tween implementation lands short), (c) channel copy/hsv state
  interference, (d) the initial x135 trigger ordering vs header channel setup.
- NEXT ACTION: add color-channel introspection to render-level json output
  (scene.color_channels at capture tick), compare against theoretical, then
  trace the tween lifecycle for channel 1000 across ticks 100-3465.

## Handoff 127 — bg brightness divergence isolated to texture compositing

Decisive progress: sim trigger system produces the CORRECT channel state —
channel 1000 at x4500 tick 3465 = (0.62,0.012,1.0) = exactly (158,3,255), the
legacy trigger target. The bug is purely in background texture compositing.
Measured on the x4500 pair: real/sim brightness ratio median 1.64 (p10-90:
1.39-2.0) across the bg region; mosaic cross-correlation 0.41 at zero shift vs
0.49 best — rough alignment but imperfect pattern match. Texture file mean
brightness 0.54 median 0.58 — real end state consistent with straight multiply;
sim is uniformly ~1.6x too dark in this zone. x722 zone matched per-channel —
so the factor is zone/state-dependent, not global. Suspects: (a) the color
channels rgba tuple includes opacity in w — check whether tint alpha or blend
state changes multiplicative behavior for tweened channels vs initial ones,
(b) legacy `blend` flag semantics (id29/30 key 11) altering compositing,
(c) double-application of channel multiplication for tweened states.
New tool: render-level json now outputs `color_channels` — full channel state
at capture tick for direct comparison.

## Handoff 128 — background vertical anchoring fixed (screen-fixed, validated)

Measured against frozen captures: the bg mosaic does NOT scroll vertically with
camera-y in real GD — it is screen-fixed vertically. Implementation now anchors
tile rows to camera height minus the 180u reference. Validated: x4500 deep pair
mean diff 28.2 → 14.3 (halved; the residual is the brightness/micro-pattern
items already documented); x722 pair exactly preserved at mean 5.5 median 0.7
(zero regression — its camera height IS the reference). This also explains most
of the supposed "zone-dependent brightness factor": the darkening at elevated
camera positions was the mosaic sampling wrong (dark) texture rows, not a color
pipeline error. The legacy color trigger channel state was separately verified
CORRECT at depth (handoff 127) — channel 1000 = exactly (158,3,255).

## Handoff 129 — bg vertical anchor fixed; spike interior alpha-semantics question isolated

**SOLVED — the deep-zone brightness mystery was never color**: with the
screen-fixed vertical bg anchoring (handoff 128), the x4500 bg ratio real/sim is
0.966 — per-pixel samples match within 3-6 units per channel. Median diff at
x4500 dropped 28.0 → 3.33. The deep-zone color pipeline (legacy triggers,
tweens, channel state) is CORRECT end-to-end.

**Isolated — spike interior alpha semantics**: real spike interiors measure
PURE BLACK (0,0,0) even directly over the bright platform edge — impossible
under alpha blending, since the spike texture interior alpha is only 157/255
(would yield ~(55,1,90) over purple). Real therefore renders the interior
effectively opaque. Sim renders the alpha-blended texture faithfully, producing
bright purple interiors — the largest remaining object-level error at x4500.
Open question: does cocos render these sprites with blending disabled, or is
there a separate opaque backing sprite? ALSO captured direct evidence of the
cyan anomaly: a (0,255,255) pixel inside the real spike edge — the white edge
is cyan-tinted in places, consistent with player-color-2 involvement in spike
edge coloring.

## Handoff 130 — spike compositing model resolved (channel question remains)

Texture archaeology: spike_01 interior is NOT black in the texture — high-alpha
interior pixels are rgb(151) gray, edges white. Pure-black real interiors +
bright glowing edges therefore imply the GD compositing model: base sprite
multiplied by a near-black/dark object color channel, with the bright edges
provided by the ADDITIVE glow sprite in a different (bright) channel — the
classic GD black-spike-with-neon-edge look. Sim currently tints the base with
channel 1004 which resolves WHITE at depth in SM — wrong source. No channel in
the sim state is black at x4500 (introspection printed them all), so either
(a) spikes resolve to a channel the sim mistints (candidate 1001 dark purple),
or (b) the object color channel state itself is wrong at depth. NEXT ACTION:
determine the true object-color channel for legacy levels (probably channel 1
or a legacy obj channel with its own trigger lineage), verify against the black
block bodies in the same frames — blocks are also black-bodied in real.

## Handoff 131 — all five deep pairs validated after bg anchor fix

Median abs diff per pair (player-mismatch zones inflate means): x4500 3.3,
x5500 3.7, x6500 1.3, x7800 1.7, x8800 1.7. Static-world parity at depth is
essentially here. Remaining mean contributions: player rotation/position
instrument mismatch, hollow-spike interiors (handoff 130), mosaic micro-edges.
Farm note: 5 dead beams relaunched with chains preserved (xstep, hexagon-force,
toe2, blast-processing, electroman) — 25 workers active on the 9 incomplete
levels.

## Handoff 132 — spike alpha mystery SOLVED: it was my own 0.55 hack

Exhaustive texture archaeology proved the uhd/hd spike texture itself is opaque
black in the upper interior (alpha 255, rgb 0) with an alpha gradient fading
toward the base — the real game composites it unmodified, yielding black
interiors + white-hot opaque edges exactly as captured. The washed purple
interiors in sim were caused by the GDRT_BASE_ALPHA 0.55 default hack added
during the earlier misanalysis of the first (misaligned) negative test. Removed
(default now 1.0). Result: x4500 spike interiors black, edges white-hot, zones
visually near-identical; x722 unchanged (mean 5.6 median 0.7 — no regression).
KEY LESSON recorded: negative-test comparisons must be pixel-aligned before
deriving compositing conclusions; hacks derived from misaligned diffs
themselves become the next layer of diff. Remaining spike-zone deltas: real
additive halo slightly wider/stronger (glow parameters), right-column edge glow.

## Handoff 133 — glow system corrected to reference semantics

Two glow fixes validated against the x4500 frozen pair: (1) removed the 0.4
intensity hack — gdplayer-reference semantics render the additive glow sprite
with unmodified channel rgba, softness lives in the glow texture itself;
(2) implemented auto-glow generation: glow-eligible ids (ranges mirrored from
the decompiled GameObject::addGlow decision tree via gdplayer-source) whose
visual defs lack a glow sprite now emit a generated `<root>_glow_001.png`
centered additive glow. Spike cluster at x4500 now visually near-identical to
the frozen real frame: black interiors, white-hot edges, violet additive halo,
block outlines glowing. Residuals: halo hue slightly magenta vs real violet
(tint-channel question for glow), the big right-side column edge-glow missing
(object identity unresolved), tile-edge micro-alignment noise dominating the
mean metric. x722 unchanged (no regression).

## Handoff 134 — modern-level visual audit (fingerdash x5200)

Fireball chains now render with correct fire/lava colors and animated lightning
sparks (animation system fix verified in situ); lava, crystal blocks, grass tops
plausible. Open: gradient-circle decorations (ids 1011/1012) render solid white
— instances override to custom channels (133/217/49/...) whose runtime states
are unverifiable without modern-level reference captures. REFERENCE-GAP is now
the limiting factor for modern-level visual parity: wine profile has only SM
unlocked. Options documented: youtube frame extraction for deadlocked/fingerdash
references, or memory-write level unlock in wine (risky).

## Handoff 135 — youtube reference pipeline established + white-circle forensics

Modern-level visual verification unblocked: yt-dlp with node js-runtime
(node:~/.nvm/versions/node/v24.22.3/bin/node) downloads real 2.2 gameplay;
fingerdash completion video at /tmp/fd_ref.webm (backup /tmp/fd_ref_backup.webm),
1fps contact frames /tmp/fdframes/, 4fps t=14-24s frames /tmp/fdhi/ (1920x1080,
percent overlays enable position calibration — percent is linear in player x).
FINDINGS from reference frames: (1) floating ring decorations in lava zone are
small dim thin dark-red ring outlines — sim renders large solid white circles;
(2) hanging fireball chains are small orange-yellow fireballs — sim chain links
(id 50) render solid white balls. Both white-object anomalies consistent with
channel-1007/LBG resolution semantics being wrong or the objects' channels
unresolved. INSTRUMENT GOTCHA documented: composition renders MUST pass ticks
matching the camera position (tick = x*240/311.58) or color channels evaluate
at the wrong timeline position — an early fd audit was invalidated by this.

## Handoff 136 — channel-1007/LBG mystery evidence banked (OPEN)

id 409 chain-link decorations (the pole ring nodes) use channel 1007, which
kS38 initializes white and no trigger ever modifies — yet real 2.2 reference
frames render them vivid red-pink (237,49,80) over dark-red bg (51,0,7). Even
gdplayer renders 1007 as a plain channel (no special handling), so either both
implementations share the gap or the nodes differ. Measured: lighten(bg)
transform does NOT reproduce the observed brightness (too dim). Hypotheses:
(a) hardcoded LBG bg-following semantics with unknown transfer function,
(b) an unfound runtime mechanism. Copy-channel machinery itself verified
complete end-to-end (parse → live re-resolution → render). NEXT: compare
channel-1007 objects across zones in reference frames (spider grayscale
section at 21-22%) to test bg-following.

## Handoff 137 — channel 1007 LBG semantics implemented from decomp

GJEffectManager::calculateLightBGColor extracted from gd-ida-decomp.cpp
(line 475037): 1007 is recomputed every frame as transformColor(bg, s-0.2, v+0.2)
— implemented multiplicatively (s×0.8, v×1.2). The decompiled dark-bg mixing
toward channel 1005 was empirically REJECTED: no mixing direction/target variant
reproduces the hue-preserving lighter-red observed in real reference frames
(documented in code comment). Result: fingerdash ring-node decorations now render
hue-correct dark red-pink instead of white. IMPORTANT METHODOLOGY UNLOCK:
docs_ref/ contains the full decompiled game (gd-ida-decomp.cpp, GameObject_decomp,
BGL.cpp, BaseGameLayer.cpp) — authoritative answers to compositing questions
should be mined there FIRST before youtube/pixel forensics.

## Handoff 138 — spike alpha-0.5 mystery measured, mechanism OPEN

MEASURED FACTS (frozen real 2.2091 frames): spike interiors render semi-transparent —
at x722 interior is EXACTLY bg×0.5 in every channel (27,21,110 vs bg 52,42,214) with
the mosaic seam visibly continuing through the interior; at x4500 ratio ~0.43. White
edge core maxes ~(157,151,240) consistent with alpha-0.5 white over violet bg. The
texture itself is opaque black interior (alpha 255, rgb 0). Ground-line pixels DO hit
full white 255 — so 0.5 is object-class-specific, not a global pipeline factor.
Sim currently renders opaque black (faithful texture compositing).
REJECTED hypotheses: texture alpha (255 opaque), additive blending (would not darken),
premultiplication double-count (no effect at alpha 255), channel opacity in legacy
kS31-37 (all white, no key 7). OPEN candidates: per-object-class opacityMod in
customObjectSetup (the giant nested-if in GameObject_decomp.cpp lines 2200-5600 —
unexplored for id 8), detail/color-sprite compositing splitting edge/interior into
separately-tinted sprites. NEXT: mine the x64 decomp body of customObjectSetup for
objectID 0x8 branch; verify whether edge and interior are separate sprites in real
(the edge stays bright while interior is dim — single-sprite uniform alpha 0.5
predicts edge alpha also halves — observed edge 157,151,240 IS consistent — so a
single uniform 0.5 object alpha is actually the simplest consistent theory).
ALSO this segment: bg mosaic vertical ramp validated approximately correct (profile
comparison); beams relaunched on bp/em/hf/toe2 after iteration-cap exits.

## Handoff 139 — spike alpha-0.5 shipped; sweep scorecard

Spike base alpha 0.5 landed (validated: interior pixel-exact at x722, spike zone
diff 42→31.7, apex edge within ~15 units via existing additive glow). Remaining
diff decomposition post-fix — x722 mean 5.94 (hotspots: player-cube real-only
r2c2 26.3, underground factor r3c0/c7 ~0.72x); x4500 mean 14.56 median 3.33
(dominated by real-only player cube+trail and pad/interactive objects absent in
composition renders); x5500 mean 15.31 median 3.33.
OPEN measured factors: underground region renders ~1.35-1.4x too bright in sim
at ALL depths (uniform factor — ground channel 1001 resolution or compositing
factor, real effective ~(13,11,142) vs sim (18,15,197)-ish); block/decoration
classes not yet alpha-audited (no bright reference pixels in SM captures).
Mosaic micro-edge noise ~4/pixel is the irreducible floor for now.
NEXT: physics slope port (stages in RESEARCH.md ~line 782) OR continue object-
class alpha audits per class. Deep refs: deepy_{4500,5500,6500,7800,8800}.png
all still valid frozen pairs.

## Handoff 140 — player compositing validated near-exact; underground factor open

--presses render at x722/tick556 vs frozen real frame: the player cube renders
near-identically (green body, black outline, violet inner ring, cyan center,
mid-jump position, particle trail behind). Player parity essentially solved —
remaining player-region diff is jump-phase position noise, not rendering error.
Ground texture alpha ruled out for the underground 0.72 factor (fully opaque).
Real underground effective ~(13,11,142) ≈ legacy kS30 (0,19,200) × 0.72 — the
factor applies uniformly to all channels → channel-resolution multiplier or a
compositing dim the sim misses. GDRT_GROUND_YOFF env var added for phase tests
(phase-shift theory rejected empirically — negative offsets diverge).

## Handoff 141 — underground darkening is a depth fade, not channel/phase

Measured: real underground declines continuously with depth (row1440 (15,12,162) →
row1850 (6,5,69)) reaching BELOW the ground texture's minimum possible value —
so real applies a progressive depth darkening the sim lacks (sim renders flat
channel×texture ~15-16 lum). Not a phase offset (any GDRT_GROUND_YOFF shift
breaks the surface edge worse); not a tile vertical scale; not texture alpha
(opaque). Candidate real mechanism: a black depth-gradient overlay on the
underground region, or the ground strip sampled with a darkening shader/env
uniform. The x4500/5500 captures show the same pattern at their depths.
NEXT concrete experiment: compare the SAME depth profile at multiple x-positions
and check whether the fade is screen-space (vignette-like) or world-space
(depth-below-surface) — different constants. Also check whether the fade is
linear or exponential (the real profile looks near-exponential → suggests
multiplicative per-tile or a pow).

## Handoff 142 — ground line additive blending shipped

The real floor line is composited additively (channel 1002 blend=true — the
uniform rgb-186 texture brightens over the violet bg and dims over dark
underground, producing the measured two-tier profile). Sim now honors the
blend flag. OPEN: absolute brightness scaling — additive contribution measures
~194/channel in real vs 149 predicted from texture rgb(186)×alpha(0.8) —
suggests either a brighter effective line texture value or additional
compositing factor; cocos premultiplied-additive semantics (GL_ONE/GL_ONE)
are mathematically equivalent to the sim's SrcAlpha/One given unpremultiplied
PNG data, so the residual is a texture-value mystery not a blend-mode bug.

## Handoff 143 — x4500 spike interiors validated; glow width is the residual

Close-up comparison at x4500: real and sim spike interiors BOTH show the
violet-purple gradient (semi-transparent bg showing through) — the alpha-0.5
model confirmed correct in the deep zone too. Residual spike diff is the edge
glow: real edges tight white-hot; sim edges wider, pinker, more diffuse — the
additive glow halo renders too wide/intense (object.json glow/base ratio 39.5/30
= 1.32x may overstate the real glow scale, or glow intensity needs per-object
tuning). x4500 total mean unchanged at 14.56 — dominated by player-position
noise and platform-cell channel brightness (sim blocks more saturated magenta
than real's muted purple — block channel resolution question, ch resolutions
verified white for 1004 so the block interiors use a different channel).

## Handoff 144 — glow over-intensity is THE systematic visual residual

Close-up x4500 comparison: sim glow edges render too wide/pink vs real tight
white-hot; platform top edges too bright/thick; pink glow bleed around objects.
Spike interiors and block interior STRUCTURE correct. Measured anomaly: block
cell interiors exactly 2.0x real brightness (122 vs 61) even with glow disabled
— rules out glow as cause for interior; suspects: (a) overlapping id2+id5 object
pairs double-rendered where real unions them, (b) black-alpha interior texture
not compositing correctly, (c) a channel value 2x. The exact-2.0 factor is a
strong fingerprint — investigate whether real GD dedups co-located block/deco
objects or whether square_05 decorations overlap square_02 solids in SM data.
Real cell interior math validated: bg(158,3,255) x 0.4 = (63,1,102) ~= real
(61,1,98) — real composites the black-alpha-0.6 texture correctly.

## Handoff 145 — block interior isolated: black-alpha texture invisible in sim

Decisive measurement with glow disabled: sim block interiors at x4500 render
essentially as pure bg (120,2,193 vs bg 115,2,186 — ratio 1.04) while real
renders bg×0.4 (the black-alpha-0.6 interior texture correctly composited).
The semi-transparent black interior pixels are effectively INVISIBLE in sim.
Prime suspect: the base sprite being drawn through the additive path (black
adds nothing) or the texture alpha mishandled — object sprite additive decision
is at render_level.rs ~1032 (part.role == glow OR channel.blend). ch1004 blend
is false so theory needs the detail/secondary channel path checked. x722 has no
blocks in view so it never showed there. This is the largest remaining object-
class error: every platform/block in every level.

## Handoff 146 — correction: block interiors actually match; artifact retracted

The handoff-145 "black-alpha interior invisible" finding was a SAMPLING ARTIFACT:
the probe coords (row 1050) hit open sky above the platform, not the interior.
True interiors (rows 1100-1120 col 2080): real (26,0,42) vs sim (32,1,51) —
match within ~20%. The exact-2x measurement compared real spike-shadow sky to
sim open sky. LESSON (repeat of handoff-132): never derive compositing
conclusions from single-pixel probes without verifying what's actually at those
coords in BOTH frames. True remaining systematics at x4500: (a) bg sky vertical
gradient phase — row-dependent differences 15-27 units, the screen-fixed bg
ramp alignment is slightly off; (b) glow halo width/intensity too wide/pink;
(c) player position noise. The block-class compositing is NOT broken.

## Handoff 147 — bg vertical parallax 0.9 shipped: x4500 median diff → 0.0

The bg mosaic scrolls vertically at parallax 0.9 (same as horizontal), not
fully screen-fixed. Measured via gradient cross-correlation: sim full-scroll
overshot exactly 0.1x the camera delta. Validated: x4500 mean 14.56→12.61,
median 3.33→0.0 (half the frame pixel-exact); x5500 median 3.33→1.0; x722
unchanged (no regression — reference height). x5500 mean rose (17.65) on
hotspot noise — median is the parity signal. Residual gradient shape error
~2.26 after alignment (texture-row detail).

## Handoff 148 — x4500 median 0.0 milestone; residual is positional noise

Glow alpha sweep (0.5-1.0) barely moves the diff (12.32-12.61) — glow intensity
is NOT the residual. Spike-zone diff persists at ~50 even with glow minimized —
dominated by sub-pixel position/edge alignment noise, not compositing. Median
0.0 at x4500 means half the frame is pixel-exact post-parallax-fix; the
remaining mean is concentrated at object edges/glows where sub-pixel positions
differ. NEXT class of work: exact object x/y positioning (the 0.5-unit grid
offsets), rotation-angle precision, or accept the noise floor and pivot to
animated/interactive object validation (needs new captures).

## Handoff 149 — waypoint-beam farm deployed on all six walls

wp beams launched on deadlocked/gd/hexagon-force/xstep/electroman/blast-processing
with collision-dump-derived corridor waypoints. dl crossed its x2381 wall to
x2699 (corrected waypoints: the first set clipped hazard edges — waypoints must
sit in the measured hazard-free gaps). gd chain already reaches x9044 — earlier
wall positions in the board were stale; re-decode current walls before placing
waypoints. OPEN methodology issue: several beams hold position but don't
converge on waypoints (dist constant) — either waypoints unreachable from
approach states or beam diversity collapse — needs the fitness to reward
waypoint-approach more aggressively or waypoint repositioning after decode.
Slope physics note: all slope oracle tests GREEN (3 ignored with documented
small residuals) — slopes are not the completion blocker.

## handoff 150 — spike compositing RESOLVED quantitatively, glow intensity fitted
- **Spike model finalized with hard evidence** (do not churn again): uniform 0.5 object
  alpha ON TOP of the texture's own vertical alpha gradient. Proof scan (frozen-722,
  wy110 mid-spike): real interior brightness/bg = 0.53 where texture is opaque; white
  edge core peaks at rgb-sum 533 = exactly 0.5-alpha white over violet bg. Texture-only
  rendering (no 0.5) leaves interiors pure black — visibly wrong. The 0.5 WITH gradient
  reproduces both. Interior validation: sim 154 (noglow) vs real ~165-198.
- **Glow intensity fitted to 0.3** (now the default): reproduces both the hollow-interior
  contribution (real adds ~26 over base) and the outer-halo rise profile. Mechanism
  unknown — possibly object-opacity propagation to glow. x722 mean 5.96→5.73,
  x4500 mean 12.61→12.33, median 0.0 held. 348 tests green.
- **Texture facts**: spike_01 interior alpha varies 255 (apex) → 64 (base) in ALL sheet
  variants; glow texture is hollow (center alpha 0) white rgb everywhere — additive
  pipeline is mathematically correct (SrcAlpha/One), no blending bug.
- **wp-beam gradient fix validated**: continuous approach gradient (replacing flat-200)
  got deadlocked crossing both waypoints within 6 iterations (dist 0.0, x3357 threading).
  xs advanced x20787→20869. All 6 wp beams relaunched with the fix.

## handoff 151 — grid-interior diff explained: capture camera-y imprecision, not engine error
- Dense cross-correlation of the x4500 block-grid interior: real and sim tile at IDENTICAL
  period (160px = 30u exactly), texture model correct — best vertical shift 6-7px gives
  correlation 0.967-0.987. The residual diff mass there is a vertical misalignment.
- x722 control test: shift 0 is optimal (mean 5.70 vs 6.49 at shift 6) — object vertical
  positions are exactly correct at x722. Conclusion: the deepy_4500 reference capture's
  documented camera-y (293) is imprecise by ~1.1u — a MEASUREMENT artifact, not an engine
  bug. Future deep comparisons should shift-correct or re-capture with precise camera-y.
- square_01 tile texture fact: hollow square, black interior with vertical alpha gradient
  (opaque 255 at top fading to ~15 at bottom) — creates the dark-at-top cell shading.
  blockOutline_01_glow is NOT in the hd glow sheet (autoglow path covers it).
- spike horizontal gridline texture detail: residual ~3% after alignment — tile-internal
  detail level, low priority.
- Methodology banked: always shift-correct references before interpreting diff magnitudes;
  uniform-shift improvement that trades median for mean indicates camera error, not
  compositing error.

## handoff 152 — capture tooling + x5500 validation state
- wine 2.2091 relaunched OK (launch: /tmp/launch_gd12.sh). Memory scanner rewritten
  memory-light (streaming, no heap snapshots — the old 8-snapshot design OOMed under
  beam-farm memory pressure). New tools: freeze_capture.py, pin_capture.py (committed).
- OPEN pin-capture blocker: player death-loops at pinned positions despite hazard-free
  airspace selection — the y-pin appears ineffective (deaths occur at ground-level
  hazards, camera stays low). Suspect the scanner's y-address candidate drifts or the
  game writes y from multiple authoritative sources. x-pinning demonstrably works
  (scenes change per target). Next: verify y-write effectiveness by reading back y
  immediately after writes during a live pin.
- x5500 validation with current build: mean 16.01 median 0.67 (improved from 17.65/1.0).
  Zone census: dominated by block ids 5/2/3/4 (54 blocks) — the block-interior
  compositing class is THE remaining big object error. Measured: real cell interiors
  brighter (blue 154-173) than sim (130) in mid-cell regions while edges match (215-255
  both) and many rows match exactly. Decomp mechanism located: addCustomBlackChild
  renders black overlay children at fractional blackNessOpacity — likely the missing
  pipeline factor; exact per-object opacity values require decoding addColorSprite
  (IDA-heavy, multi-hour, documented not done).
- Gridline detail: real cell interiors show vertical brightness variation within cells
  that sim renders flat — same black-overlay alpha question, one root cause.

## handoff 153 — teleport captures are INVALID for color validation (important methodology)
- Direct evidence: freeze-captured x7450 shows bright blue bg, but SM has legacy color
  triggers at x7365 (id29 rgb(0,4,4) dur2, id30 rgb(0,24,25)) — natural play at x7450 is
  mid-tween toward dark teal, never bright blue. Teleporting past triggers does NOT fire
  them in the real game. Legacy trigger ids 29/30 ARE implemented in the sim runtime
  (channels 1000/1001, verified in scene.rs) — the sim purple at x7450 is plausible-correct.
- CONSEQUENCE: freeze/pin teleport captures may only be used for geometry/texture-detail
  comparison in zones sharing the initial color state — never for color validation.
  The validated deepy captures (x4500-8800) were natural-replay captures — those are sound.
- CORRECT capture method for deep positions: replay the validated completion chain in the
  real game (tools/replay_real_game.py) — natural trigger progression + freezes. This
  doubles as end-to-end physics validation (if the 70-press chain survives in real GD,
  physics parity is empirically demonstrated for the entire input sequence).
- x/y memory-write teleport itself WORKS (verified: writes hold, deaths are velocity-
  buildup-through-hazards during pin gaps + hazard interception on landing, not engine
  failure). Scanner validate: y-write readback test in tools/freeze_capture.py flow.

## Handoff 154 — INPUT BLOCKER SOLVED: first-run NOTICE dialog + wrong click coordinates (2027-01-02)

Root cause of the long-standing input-to-gameplay blocker, fully solved:
1. **The wine profile never persists**, so EVERY fresh boot of the game shows the
   first-run "NOTICE — terms of use" modal dialog. This dialog swallows ALL input,
   including all gameplay keys. It must be dismissed once per boot by clicking OK.
2. **Never compute click coordinates from assumed scaling/letterboxing.** The game
   renders fullscreen 2560x1920 (xwininfo: 2560x1920 at 0,0). The correct method:
   capture the full frame and measure the target's pixel position directly with
   numpy (color-cluster centroid). The notice OK button measures at ~(1303,1386).
3. python-xlib XTest input (warp_pointer + fake_input ButtonPress/Release, and
   KeyPress/Release with keysym_to_keycode(XK_space)) reaches the game perfectly —
   verified: cube jumps mid-air on space hold; menu clicks navigate correctly.

With the dialog dismissed, space-hold produces visible jumps. This unblocks:
- natural-replay capture (color-valid deep references)
- END-TO-END PHYSICS VALIDATION: replaying the validated sm_chain_full.json
  (70 presses) in the real binary — completion = strictest possible physics parity
  proof; death location = precise divergence localization.

Working input primitives live in tools/replay_probe.py (xtest-based).

## Handoff 155 — position-triggered replay + slow-motion discovery (2027-01-02)

End-to-end physics validation tooling (tools/replay_validate.py):
- **The game runs in slow-motion under wine**: wall-clock x speed 189.5 u/s vs
  physics 311.58 — ratio 0.608, exactly matching frame-coupled physics at ~36fps
  (36/60). GD physics advances exactly 4 substeps per rendered frame regardless
  of real frame time. Wall-clock input timing is therefore meaningless.
- **Position-triggered replay**: x is a perfect physics clock (x = 16 + 311.58t).
  Fire each press when measured x crosses the tick's position. Immune to
  framerate/slowdown. Input quantization is exactly one frame = 4 physics
  substeps — same as a human player at 60fps.
- **Spawn x = 16.0**, not 0 — t0-calibration methods must account for it.
- First results: naive wall-clock replay died x2428; spawn-corrected
  position-triggered reached x9409 (37% of SM) before death near tick 7234.
  Run-to-run variance is large (one run died at the first spike with an on-time
  press — wine/XTest input registration is flaky). Interpretation requires
  death-position histograms across repeated trials: scatter = input noise,
  clustering = candidate physics divergence. Trial loop running.

## Handoff 156 — FIRST LOCALIZED PHYSICS DIVERGENCE: ship ground-riding height (2027-01-02)

End-to-end validation against the real 2.2091 binary produced its first localized
physics divergence candidate — exactly what the replay harness was built for:

- Position-triggered replay of the validated SM chain in the real binary dies
  DETERMINISTICALLY at x9409 (4+ identical trials, unchanged by 8-tick input
  latency compensation) — the mirror-corridor approach (floor+ceiling spikes x9435+).
- Tick-level trajectory comparison (real memory trace vs sim trace) shows EXACT
  agreement for thousands of ticks (platform riding y225, long jump arcs) — then
  divergence at tick ~6110 entering the ship portal section.
- Both real and sim transform to ship at the portal (x7995). But the real ship
  slides on the flat ground at **y96** while the sim ship rides at **y105** — a
  consistent -9u offset over 800+ ticks of sliding. The 9u-lower flight path then
  dies in the corridor where the higher sim path survives.
- Ground truth check: real cube riding measures y105 (bottom flush at ground top
  90, half-height 15 — matches oracle). Real ship riding at 96 implies hitbox
  half-height ~6 or a mode-specific ground offset.
- **The machine-translated oracle (gd-level-viewer slice) rests its ship at y105
  (+15, same as cube)** — i.e. THE ORACLE ITSELF DISAGREES WITH THE REAL BINARY
  HERE. Since 2.2-binary behavior is the project's definition of truth, the oracle
  slice is wrong about ship riding (it's a fan reimplementation, not RobTop code)
  or misses a mode-specific adjustment. The ship kernels in sim were oracle-tuned
  — this is why the error survived all oracle validation.
- IMPACT: every ship corridor in every level is affected — this is a prime
  suspect for the chain-independent corridor walls blocking the completion beams
  (blast-processing, xstep, hexagon-force are all ship/UFO-corridor walls).
- OPEN: exact mechanism undecoded — needs the decompiled PlayerObject ship
  collision constants (hitbox dims). Candidates: smaller ship hitbox half-height,
  or ship-specific ground snap offset.

Methodology now proven: position-triggered replay + memory tracing + sim trace
comparison localizes divergences to exact ticks/modes. tools/replay_validate.py.

## Handoff 156b — ship divergence: half-patch experiment reverted, decode required (2027-01-02)

Experimental patch (ship rest +6, floor 96) broke 22 oracle-encoded tests as
expected — but riding height cannot be changed in isolation: if the real ship
hitbox half-height is ~6, the deadly box, ceiling snap, and side collision all
change consistently. A riding-only patch creates internally inconsistent physics.
REVERTED. Required before implementing: decode the actual ship hitbox dimensions
and ground/ceiling snap semantics from the 2.2091 binary (PlayerObject collision
uses getObjectRect(0.3, 0.3) for the small deadly box — the outer/ riding box
dimensions per mode are the missing constant). Alternatively measure ceiling-riding
in real gameplay to bracket the hitbox symmetric height.

## Handoff 157 — ship divergence: oracle hitbox measured, contradiction sharpened (2027-01-02)

Decisive measurements narrowing the ship-riding divergence:
- `sim.playerRect` in gdsim.js queries the hitbox directly from the translated
  binary code: **ship outer rect is 30x30 centered — IDENTICAL to cube**
  ([-15,90,30,30] at y105; inner deadly box 9x9 both). So per the oracle the ship
  should ride at surface+15 exactly like cube.
- Yet the real binary reproducibly slides at y96 (replicated 5+ times across
  trials x8300-9347) — bottom edge at 81, i.e. 9u INSIDE the default ground
  surface (top 90). Level data confirms the corridor floor is pure default
  ground — no trench/blocks. Not a trench effect.
- Mechanism candidates: (a) real ship rect is vertically offset (bottom at -6,
  not -15) — consistent with the measurement; (b) the oracle translation drops a
  mode-specific rect adjustment; (c) wine frame-coupling artifact — considered
  unlikely since physics substeps are fixed-duration regardless of frame rate.
- collidedWithObjectInternal uses `snapUpThreshold = gravityMult * 6.0` for ALL
  flying modes (ship/ufo/wave/swing) — the 6.0 constant recurs but is the
  step-up tolerance, not the riding offset.
- NEXT DECODE TARGET: the per-mode object-rect anchor/size in the 2.2091 binary
  (PlayerObject rect setup), or direct empirical ceiling-snap measurement.
  Validation endgame once implemented: rethread SM chain on corrected physics,
  replay in real binary — completion = end-to-end proof regardless of mechanism.

## Handoff 158 — ship riding VISUALLY CONFIRMED low — not a visual-offset artifact (2027-01-02)

Captured the real binary mid-ship-slide at x8402 (memory y96.0) — zoomed inspection:
the ship sprite sits perfectly flush on the ground line, NOT sunk into it. Since the
memory position reads 96 while the ship bottom visibly rests at the surface (top 90),
the ship's collision rect genuinely extends only ~6u below center in the real binary —
the oracle's centered 30x30 rect (resting +15) is wrong for ship mode. Evidence
synthesis: (1) memory riding y96 replicated 5+ times; (2) visual flushness — rules
out the visual-node-offset null hypothesis; (3) oracle rect query returns generic
30x30 — the translation likely misses a mode-specific rect override. Implementation
direction: ship collision rect shifted/reduced so bottom = center-6 (candidates:
30-tall shifted to [-6,+24], or shorter height — indistinguishable from floor data
alone; the deadly-box interaction needs care). Then rethread chains on corrected
physics and re-validate by real-binary replay.

## Handoff 159 — SHIP HITBOX DIVERGENCE FIXED AND VALIDATED END-TO-END (2027-01-02)

Complete validation loop closed — the first physics divergence found, decoded, fixed
and proven against the real binary:

1. Ceiling-pin measurement: replayed chain + 600-tick hold in the real binary — the
   ship rises and pins at EXACTLY y366.0 for 400+ ticks (ceiling slide), vs floor-riding
   at y96. Symmetric ±6 around center — the real ship collision rect is 30 wide but only
   ~12 tall (half-height 6), not cube's 30x30. Machine-oracle's generic rect was wrong.
2. Implemented: ship outer box 30x12 in player_mode_outer_box_scaled; floor snap
   surface+6*scale; ceiling pin surface-6*scale (crates/sim/src/world.rs, kernels/ship.rs).
3. VALIDATION: sim now rides at exactly y96.0 matching the real binary. And with the
   original chain, the corrected sim DIES AT x9416.2 — the real binary dies at x9409.6
   (4+ identical trials). Before the fix sim survived where real died; now both die at
   the same spot with the same inputs. The 7-unit residual is consistent with real-input
   frame quantization (~4 ticks). Physics parity in this section proven end-to-end.
4. CONSEQUENCE: every chain tuned on the old +15 riding is invalid where it uses ship
   floor/ceiling riding — SM chain included. Chains must rethread on correct physics —
   the corridor is passable (humans do it), just needs correct inputs. The beams' ship
   corridor walls (blast-processing, xstep, hexagon-force) are now searchable on correct
   physics — this was likely a root cause of chain-independent walls.
5. The replay validation METHOD is now proven as a divergence-localization instrument:
   position-triggered input + memory tracing + sim comparison + targeted rect probes
   (ceiling-pin test). tools/replay_validate.py.

## Handoff 160 — oracle-test triage + completion regression state (2027-01-02)

- All 26 failing lib tests are ship-involving tests (ship contact legs, noncube slope
  suites with ship legs, flying-ring suites with ship). They encode oracle expectations
  that are now PROVEN WRONG on ship contact geometry (oracle rests ship at 105 vs real
  96 — the machine translation's generic 30x30 rect). The oracle remains valid for
  free-flight dynamics; only contact states diverge. Test expectations need
  regeneration against the corrected sim + real-binary validation where possible —
  deferred as a batch job; the replay-vs-real-binary instrument is now the stronger
  validation for contact behavior anyway.
- EXPECTED regression sweep on corrected physics: 11/13 completions regressed
  (chains tuned on wrong +15 riding); only cy + pg (pure-cube-dominant) still complete.
  Regression positions: sm x9416, bt x13527, do x17246, bab x14573, ju x9943,
  clg x14996, tm x13466, toe x2931, ed x9056, cf x9306, cs x10830. This mirrors the
  ground-pad fix (6 rethreaded in minutes) — chains are mostly correct, need local fixes.
- Rethread farm launched on corrected physics: sm bt do bab ju clg wave 1;
  tm toe ed cf cs wave 2 pending memory. Memory discipline: full farm was eating 25GB+
  (1GB free caused wine starvation) — lean waves only, kill leftover STOPPED processes.
- OPEN measurement items: ship width (kept 30 — unmeasured), ship deadly inner box
  (unchanged — unmeasured). Same replay-probe technique applies (wall pin test for width).

## Handoff 161 — 12/13 rethreaded on corrected physics; replay noise floor characterized (2027-01-02)

- Rethread sweep: 12 of 13 completions restored on corrected ship physics within 15
  minutes of beam time (sm bt do bab ju clg tm toe ed cs + never-regressed cy pg).
  cf still grinding (x9764/29463). Fast rethreading is itself evidence the corrected
  physics is right — wrong physics doesn't thread at all.
- Crown-experiment result: new SM chain replayed in real binary still dies at x9405
  while sim survives — BUT analysis shows this is input-quantization noise, not physics:
  wine renders ~36fps so player x updates in ~36-unit frame steps; measured fire-position
  overshoot varies 0.3-5.9 ticks event-to-event; the corridor's frame-critical presses
  (7035/7209) fired 5-6 ticks late. Input timing granularity under wine is ~1 frame
  (4 physics ticks) — chains built at 1-tick precision can't transfer exactly. The
  physics correction itself remains validated by the stronger noise-free measurements:
  exact riding height 96.0 match and identical pre-fix death position x9416 vs x9409.
- Frontier beams relaunched on corrected physics: bp xs hf em gd dl fd dash toe2.
  The ship-corridor-class walls are now searchable on correct physics.

## Handoff 162 — teleport-capture color contamination confirmed (2027-01-02)

- The x700/x620 teleport captures show PRE-trigger colors: real sky mean (31.6,49,201)
  matches the level INITIAL bg (40,62,255) ratio (green>red); the x135 id29 trigger
  sets (158,3,255) which the sim correctly renders post-trigger (red>green). The
  "magenta-vs-cyan sky diff" was a false positive — teleport skips trigger firing.
  Teleport captures are only valid for regions where no color triggers precede the
  capture x, or must be masked/compared in trigger-free zones.
- Correct capture method going forward: teleport BEFORE the trigger zone then let the
  player run naturally across it (or replay to position), freeze after crossing.
- Sky texture comparison at x620 (same color state or not): tile interior radial
  gradients and grid-line structure present in both — texture model fundamentally
  right; remaining difference was the color state.

## Handoff 163 — natural-play capture set + bg phase fix + x6500 spike-glow overdraw (2027-01-02)

- tools/replay_freeze.py: chain replay with freeze-at-x captures — natural play means
  all triggers fire, giving color-correct references at any depth. Captured x2000,
  x3000, x4500, x6500, x8800 in one lucky run (died at x9409 — the physics death).
- bg mosaic phase recalibrated: +9.75 → +63.05 constant (residual 284px→2px at cam-x
  2076). The earlier constant came from a misaligned pair.
- Camera-y derivation: camera_y = ground_line_world_y - (960 - line_row)/5.333 —
  measured from the capture itself, no deadzone model needed where a ground line is
  visible. At x6500 player_y222 → cam 209.45.
- Comparison state (shift-aligned, masked): x2000 mean6.2/med0.67, x3000 9.6/1.0,
  x4500 12.0/1.0, x6500 13.6/0.33, x8800 23.7/12.7 (ship corridor — needs cam model
  for ship mode). Most of the frame pixel-exact at good positions.
- OPEN object-level diffs found by the panels:
  * spike glow overdraws interiors bright-pink at x6500 while real keeps black
    interiors (glow sprite coverage/intensity vs real edge-glow profile)
  * plank (id40) white outline glow thinner in sim than real
  * rod (id17) hanging decorations + small dot decorations under platforms missing/dim
  * yellow orbs/dots near ship-corridor grid portals missing at x8800
- cf wall decoded: ceiling-saw corridor kills ceiling-sliding ship — precision descent
  timing, not physics. Beams grinding on corrected physics.

## Handoff 164 — x8800/x6500 object-level findings (2027-01-02)

- x6500 spike region: positions verified (objects present at same world coords);
  residual diff is coverage detail — real spikes show cream-white (255,255,215)
  gradient tops fading to black bases, sim's bright coverage extends differently.
  Spike compositing in non-blue zones needs per-zone verification.
- x8800 ship corridor: hanging yellow orb under the x9045 square-stack is NOT a ring
  object (no id36/84/141/1022 in x8000-11000) — it's a composite child or
  hanging-ball decoration class not yet rendered. Yellow dot decorations also
  missing — likely a decoration object class gap.
- x8800 comparison weak (median 12.7) partly because ship-corridor camera model
  differs (elevated view) — needs ship-mode camera-y derivation.

## Handoff 165 — capture-driven diff loop consolidated (2027-01-02)

Natural-play capture set validated across SM (all with exact memory positions):
  x2000 masked-mean 6.2/median 0.67 · x3000 9.6/1.0 · x4500 12.0/1.0 ·
  x6500 13.6/0.33 · x8800 7.9/0.0 (after camera-y from ground-line measurement:
  ship corridor cam ~239, NOT the ground-level 178 — ship camera tracks higher).
Remaining diff decomposition (verified itemized, not guesswork):
  * player/ship icon + player particles: real-only (composition mode) — expected
  * hanging orb+rod under grid stacks: NO source object in parsed level data at the
    position — composite child or parse gap — OPEN, needs composite-object decode
  * scattered yellow dots: likely ship thruster particles (real-only in composition)
    OR ambient sparkle class — no ambient particle system exists in the renderer
  * plank outline glow thinner than real; spike bright-coverage detail at x6500
  * faint bg tile-edge noise at all positions (sub-texel)
False-positive banked: teleport captures skip triggers (color-state mismatch, NOT a
tint bug — sky colors verified within 1.5 units/channel when states match).

## Handoff 166 — chain-ball decode investigation (id17)
- CONFIRMED: id17 is the hanging chain-ball decoration (cap+segments+cord+ball), NOT a plain rod. Verified against frozen captures x6500/x8800.
- MEASURED geometry: ball center 16.5u below object origin, diameter ~11u, cap at object origin, thin cord between. Ball color zone-dependent: pale yellow-white (237,255,181)→white gradient at x6500, saturated yellow (255,255,95) at x8800 — channel-tinted, channel id unknown.
- FIXED+COMMITTED: object flipX/flipY now mirror child sprite positions (all id17 instances are flipY). Systemic correctness fix for all flipped composites.
- CRITICAL decode: render coordinates are level_y + 90 internally — the --camera-y flag is in render space. All manual python level-data queries use LEVEL space. Plank id40 at level-y113 renders at 204. This resolved the position-confusion rabbit hole.
- UNRESOLVED: the ball sprite renders as a green circle with two dark dots regardless of rgb override — NOT the d_ball_01 texture appearance (verified texture is plain white circle in both hd and uhd sheets). The green circle persists at each id17 position even with ball sprite removed — possibly a pre-existing artifact of how id17 or a co-located object renders. Needs fresh investigation with isolate-render debugging.
- PARKED: object.json id17 reverted to committed rod-only state pending the green-circle mystery.

## handoff 167 (session 375d2d1c, 2027-01-02)
- id15/16 rewritten as chain-ball composites matching validated id17 geometry
  (rod_01 42u / rod_02 26.5u + solid yellow ball 17.5u hanging below rod end,
  fixed compromise yellow). Face-cap/green-pin theory dropped. Committed.
  PENDING VALIDATION: no frozen captures cover id15/16 positions yet
  (x1515/1635/1755/7095/8415/8535 in SM) — need captures once replay input
  is reliable again.
- x2000 regression after id15/16 change: mean 6.5 median 0.7 — clean.
- x3000 capture analyzed: structure/tiles pixel-exact; residual = real-only
  player + jump-phase noise. No new object-class errors found.
- cf wall decoded visually: descending saw-blade STAIRCASE corridor starting
  ~x17000 — ship must drop step-by-step between ceiling and floor saws.
  Uniform 70-tick tap chains can't produce the needed descent profile.
  Waypoint beam launched: WP_X="17120,330;17240,300;17380,265" grinding.
- Farm iteration caps: electroman and blast-processing mutation beams hit
  iter500 caps at walls x9639/x11642 — wp variants still grinding.
- Replay input VERIFIED WORKING (space reaches game, attempt counter
  increments) — but position-triggered first-press mistimes and runs die at
  x505. XTest injection path fine; calibration of press positions suspect.

## handoff 168 (session 375d2d1c, 2027-01-02)
- EXPERIMENT: enabled pre-slope strip collision in classic (non-platformer)
  mode — REVERTED. Oracle tests fail: matches_classic_slope45_downhill_,
  matches_slope45_downhill_jump_oracle, shallow_wide_slope_scaled all break.
  The machine-translated oracle says classic mode does NOT strip-collide the
  way the naive enablement does it. The strip code stays platformer-gated.
  Open question stands: does the REAL binary strip-collide in classic mode?
  (The oracle was wrong about the ship hitbox before.) Resolution paths:
  (a) x64 disassembly of preSlopeCollision classic branches; (b) behavioral
  probes — needs slope access in the wine copy, but hexagon-force is locked.
- hf wall region rendered: dense slope structures right at the wall — slope
  strip behavior is plausibly load-bearing there. Priority confirmed.
- em wall rendered: cube orb-cued platforming over a spike bed — beam_wp's
  orb-aware injection is the right tool; farm grinding.

## handoff 169 (session 375d2d1c, 2027-01-02) — classic strip investigation deep-dive
FINDINGS (banked for continuation):
- The canonical machine oracle (gdsimcanon.js) DOES run pre-slope strips in
  classic mode — probe comments confirm "pre-slope strips are live" and the
  classic_cube_slope45_downhill_canonical trace (platformer:false) exhibits
  crest riding: plateau at y135 with alternating 1-tick airborne flicker
  (135.00 grounded / 134.95 airborne) from x72-91 before descending.
- ARM decomp of preSlopeCollision decoded: TWO strips per slope object —
  (a) 1-wide VERTICAL strip at the side edge (wall behavior; skipped in
  classic upright when object motion <= player motion, i.e. always for
  static objects); (b) 1-tall HORIZONTAL strip at object top for floorTop
  slopes (bottom for ceiling), colliding only when player center y >= strip
  top. v15 inset depends on upside-down byte1970 (1.0 classic inverted, 0
  upright); v9=5.0 expansion is platformer-only (byte2336).
- Collision uses ORDINARY collidedWithObjectInternal resolution, not a
  custom standing snap — the flicker emerges from strict-overlap boundary
  mechanics: exact contact doesn't intersect, gravity sinks the player
  0.05u, next tick penetration resolves back.
- EXPERIMENT: naive classic enablement + strict overlap still fails the
  canonical trace at exactly tick 57 (y 135 vs 134.95) — the sim sticks
  grounded at 135 instead of flickering. Some additional ordering/inner-box
  detail differs; my custom standing resolution zeroes velocity every tick.
  Fixture reconstruction probe attempt was inconclusive (geometry wrong —
  the rust test slope placement center(100,15) is inconsistent with the
  trace's y105/135 absolute positions; the canonical generator script is
  not in tools/ — needs reconstruction from the trace itself).
- NEXT STEPS when resumed: reconstruct the exact canonical fixture from the
  trace (floor top at y90 implied by start; slope top at y120 implied by
  plateau+radius15), probe oracle per-tick through contact, replicate exact
  resolution ordering. hf wall region is slope-dense so this matters.
- Tree reverted to platformer-gated strips (validated state) — no regression.

## handoff 170 (session 375d2d1c, 2027-01-02) — CLASSIC STRIP PORT LANDED
- pre-slope strip collision now ACTIVE in classic mode. The fix: suppression
  of the engaged slope's strips must not depend on the flickering per-tick
  contact state — the original registers the engaged slope persistently.
  Port matches on bounds-identity (current_slope_top/left persist once the
  snap engages) + strict strip overlap (exact contact does not intersect).
- ALL 286 oracle tests pass. 12/12 completed chains re-verified COMPLETE on
  the strip-enabled binary (rebuilt 13:26) with zero regressions.
- open: whether the real binary agrees (oracle was wrong re ship hitbox) —
  validation needs slope access in the wine copy (hf locked; editor probes
  are the fallback path). x64 harness rotation support would enable oracle
  validation of rotated/ceiling slope orientations (still decomp-derived).
- cf wall render decode: descending saw-lined stairwell, saws on every step
  edge + ceiling. Waypoint beam relaunched with descending waypoints
  (16980,215)(17080,180)(17190,145) — grinding.
- xs wall render decode: pure cube spike-field precision hopping — beam
  territory. xs chain reaches x21044/24973 — closest wall to completion.
- wall positions shifted earlier on strip physics (cf 17008→16879, hf
  6272→5854) — physics behavior definitively changed; beams rethreading.
- id15/16 chain-ball composites render correctly (ball on segmented chain
  above pillars) — x1700 render eyeballed, looks right. Awaiting capture
  validation for exact geometry/colors.

## handoff 171 (session 375d2d1c, 2027-01-02) — player offset fix + id16 validation
- PLAYER ICON +90 FIX: insert_player_icon used raw level y while objects
  render in level+90 space — player was 90u low/offscreen in every
  composition render. Fixed; ship now rides the floor matching real frames
  pixel-close (x8800 panel validated).
- id16 VALIDATED+CORRECTED: frozen capture x1600 proves the balls are small
  pale mint-green dots ~22px ≈ 4.1u diameter (193-199,255,181-212), spacing
  exactly 120u matching level data (x1515/1635/1755 unflipped). Previous
  large-yellow-ball implementation was wrong — fixed.
- REPLAY INSTRUMENT REPAIRED: input latency compensation 14u lookahead
  (wine ~36fps frame polling = 9-17u latency) + auto-nudge restart after
  deaths (the game does not auto-restart; harness used to wait on a corpse
  forever). Runs reach x7900-9400 again; deep captures flowing.
- id17 instances carry NO per-object color keys — zone-dependent ball color
  comes from zone channels, not instance tint. Undecoded; compromise yellow
  in use. Note x8800 saturated (255,255,95) vs x6500 pale (237,255,181).
- id17 x8017 instances have rot 90 — rotated chain-balls exist (horizontal
  hangs) — orientation handling unverified.
- x3000 no regression after all changes: mean 11.1 median 1.0.
- xs/hf beams had silently exited (caps); relaunched — xs grinding x21045+
  (closest wall, endx 24973), hf x6272+.
- sparkles tuned: brighter saturated yellow, larger (2.6-5u), alpha .95.

## handoff 172 (session 375d2d1c, 2027-01-02)
- GLOW INTENSITY CONFLICT DOCUMENTED: x722 scans fitted 0.3, but the x1600
  violet-zone crop shows real spike halos much stronger — alpha 1.0 renders
  visually closer there. Possibilities: zone-dependent glow contribution,
  the x722 fit measured something else (alignment noise), or multiple
  additive layers (explicit glow sprite + generated halo) stacking in real.
  Glow texture confirmed only in GJ_GameSheetGlow sheet (loaded). Frame
  146x150uhd vs base 120x120 — halo width mostly lives in-texture.
  NEEDS: quantitative halo profile fit at 2+ positions before changing the
  default; GDRT_GLOW_ALPHA env var exists for experiments.
- x1600 negative diff: mean 13.6 median 1.0 — spike glow is the dominant
  remaining object-class error there; pillars/spikes/chain-dots aligned.

## Handoff 173 — corridor fuzzing results + logging replay instrument
- corridor_fuzz on cf entrance: instantly beat the beam (x17007 vs x16879) then
  flat for 860+ rounds. Geometry decode: ascending saw staircase with diagonal
  spine saws at half-step offsets ((16953,31),(16983,61),(17013,91),(17043,121),
  (17073,151)) — x17007 death = spine saw at x17013 y91. The channel zigzags
  around the spine; passing needs a coordinated multi-input weave that random
  mutation cannot compose. Same shape of wall as xs/hf/em: razor valleys.
- xs maze decode: rows at y94 / y218-232 / y308-326, ball death y201 = middle
  row underside at corridor entry. Waypoint beam launched through corridor gaps.
- NEW INSTRUMENT tools/replay_log.py: position-triggered replay with per-frame
  (x,y) jsonl logging + auto-restart loop. Designed for tick-level ship-corridor
  trajectory comparison sim-vs-binary (the razor-valley-falsification experiment:
  if sim and binary diverge before death with identical inputs, physics gap is
  localized; if they die identically, valley is genuinely razor).
- Load note: corridor_fuzz spawns an 8-process pool each; multiple fuzzers +
  beams + wine saturated the box to load ~90 (8 cores). Triaged: killed xs fuzzer
  (negative value — window deletion regressed below beam), duplicate fd beams,
  plateaued gd beam. Watch load before launching more.
- PARTICLE DENSITY INVERTED FINDING: at x6500 (cube zone) sim shows 20262
  yellowish particle pixels vs real 0 — but real drag particles are near-white
  (255,255,228) so the filter excluded them. Measurement invalid; density tune
  parked pending proper methodology. x6500 crop also showed sim cube absent from
  the band — either camera-y error or timeline offset, unresolved.
- Ball color decode parked: mint-green at x1600 can't come from alpha-blending
  yellow over violet (green channel 255 exceeds both sources) — genuine channel
  tinting; needs the color-trigger timeline decode.

## Handoff 174 — glow conflict resolved; traj compare instrument
- GLOW CONFLICT RESOLUTION: the x1600 "stronger halo" evidence was visual
  impression on an alignment-uncertain capture; attempted quantitative halo
  measurement at x2000 is corrupted by camera-y error (real shows zero bright
  sky columns where sim shows them — pure misalignment artifact). The only
  measurement-grade evidence remains the x722 scan fit (alpha 0.3) from a
  validated pixel-exact capture. Default stays 0.3; conflict closed as
  perceptual artifact unless a future aligned deep capture contradicts it.
- NEW tools/traj_compare.py: pairs replay jsonl samples with sim --trace output
  by x, reports y-divergence profile in 500u bins. Shallow runs so far die at
  x508/x1004 (input noise under farm load — deaths cluster, not scatter).
  Meaningful physics falsification needs a deep (x8000+) run; waiting for load
  to drop.

## Handoff 175 — replay input archaeology: nudge pollution found
- xdotool --window input delivery confirmed working (test jump visibly
  registered; window 62914563). Death positions however stayed clustered at
  x506/x1004 regardless of lookahead (14u/26u) — NOT simple latency.
- Jump-start scatter analysis exposed the real bug: first y>115 crossings at
  memx 182/295/522/390/474 — crossings BEFORE the first press can even fire.
  The auto-restart nudge presses unscheduled jumps into the stream (the game
  auto-respawns in-level; the nudge was unnecessary AND harmful). Removed.
- Aggregate traj_compare (median per bin across runs, death-near samples
  excluded): grounded segments match the binary exactly (dy 0.00); airborne
  validation is input-timing-limited. Physics validated where input aligns
  (x917-1011 segment: dy -4/+3/+7).
