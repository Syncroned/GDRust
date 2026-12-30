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

## PHYSICS

### DONE (oracle-validated exact, regression-locked)
- All 8 modes: empty-level movement, input polarities, inverted gravity, mini, 5 speeds
- Static collision: rects, circular saws (oracle radii), rotated rects, mode hitboxes
- Jump rings: 6 types x all modes x mini/normal x 5 speeds, impulses, clamps,
  ordering quirks, scaled/rotated hitboxes
- Pads, dash orbs (custom props incl. platformer), spider teleports, all portals
- Teleport orb routing incl. dual companions; dual physics all 7 non-cube modes
- Platformer flat-ground controller (exact x64 transcription), force blocks
- Platformer slope ASCENT canonical 60x30/60x15 end-to-end exact; steep through tick 98
- Slope descent all modes; input-on-slope ship/ball/UFO/robot
- Checkpoints (id2063), death/respawn restoration
- No-input Back on Track end-to-end vs REAL binary (pad arc, death x=705)
- Horizontal movement function full x64 transcription

### PARTIAL
- Slope collision: crest/exit oscillation cadence imperfect; top-strip ground
  behavior transcribed but not integrated. See RESEARCH.md "strip collision" section.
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
- Background gradient vertical phase: gameplay region matches (~215 red at ground)
  but tile gradient phase differs slightly at screen top. Refine tile y-offset.
- Bubble expansion timing/expansion profile approximate (real timing unpinned).
- Explosion particle sizes slightly larger/brighter than real.
- Color saturation ~5-7% bright in bright mosaic regions, unexplained.

### MISSING
- Animated object frames: infrastructure wired (animations.json frame_for) but
  coverage/correctness unverified — no animated objects in early SM/BT to compare.
- Block/structure edge-outline rendering unverified past x=1005 (needs deep-level
  real captures — see capture approach below).
- Generated-glow exact dilation/blur filter (approximation now).
- Middleground layer, transition timing, pad/ring activation flash visuals.
- In-level text object rendering verified only statically.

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

## NEXT ACTIONS (execute top-down, do not skip without documenting why)

1. GRADIENT PHASE: align background tile vertical phase so screen-top matches
   real (real smoothly brightens 138->215 top-to-bottom at fullscreen rows
   100->1300 col 1500; mine jumps dark->bright by row 400). Sample capture in
   /tmp/realfull.png (if lost, re-capture: game runs under Wine, import -window
   root). Adjust tile y-offset in crates/app/src/render_level.rs tiling block.
2. DEEP-LEVEL CAPTURE MINING: get real gameplay footage past x=1005 in Stereo
   Madness. Approach: practice mode OR scripted space-presses timed to attempt
   cadence (jump window ~0.15s before spike; first spike x=525 at tick ~391).
   Record with: ffmpeg -f x11grab -video_size 1280x720 -i :0.0+640,600 -framerate 15
   (game is fullscreen 2560x1920 at 0,0; gameplay is in the CENTER region).
   Then compare block/edge rendering at x=1005+ and fix discrepancies.
3. BUBBLE TIMING: pin real bubble expansion profile by counting frames in
   recorded death sequences (15fps captures in /tmp/smframes or re-record);
   adjust BUBBLE_EXPAND_SECONDS/BUBBLE_MAX_RADIUS in crates/render/src/explosion.rs.
4. SLOPE STRIP PORT (physics critical path): memory-read tracing of x64 slice
   during oracle ascent; integrate collidedWithSlopeInternal transcription.
   Full step list in RESEARCH.md. This is the single biggest physics blocker.
5. Crest-exit launch intra-tick velocity timing, then crest oscillation cadence.
6. Animated object frames verification: find levels with animated objects early
   (check animations.json ids vs level object ids), render, compare.

## KEY FACTS (always true, don't rediscover)
- Real game: fullscreen 2560x1920 at 0,0, window id 0x03e00003 (may change on
  relaunch — use `wmctrl -l | grep "Geometry Dash"`). CANNOT be resized.
- Capture gameplay region: crop center, e.g. -crop 1280x720+640+600.
- Keyboard IS reliable: Escape/Left/Right/Return/space navigate game menus.
- x264 video corrupts colors: use png frame captures (-frames:v) not mp4.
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
