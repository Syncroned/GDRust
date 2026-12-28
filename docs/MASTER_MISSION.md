# MASTER ENGINEERING MISSION: Geometry Dash Rust Runtime

## Mission

Build a high-performance, highly accurate Rust implementation of the Geometry Dash level runtime and player.

The ultimate objective is to create an independent Rust-based Geometry Dash player capable of loading original `.gmd` level files and reproducing their behavior with **1:1 visual, physical and functional parity with the original Geometry Dash game**.

This is a multi-day autonomous engineering mission. You are expected to research, reverse-engineer, implement, benchmark, compare, validate, refactor and continuously improve the implementation without waiting for approval after every milestone.

Do not approach this as a prototype or a simplified clone.

Treat this as the development of an alternative Geometry Dash engine.

Your priorities, in order of importance:

1. Functional accuracy.
2. Physics accuracy.
3. Visual accuracy.
4. Compatibility across Geometry Dash versions.
5. Rendering performance.
6. Maintainability and architectural quality.

Performance is an independent objective. Do not sacrifice correctness to achieve higher FPS.

---

# 1. Core technology requirements

The entire implementation must be written in Rust.

### Rendering

Use `wgpu` as the rendering foundation.

Do not use:
- Bevy.
- Macroquad.
- SDL-based rendering abstractions.
- OpenGL as the primary renderer.
- WebView-based rendering.
- Electron or Tauri.
- Pre-existing game engines that impose unnecessary overhead.

The renderer must be custom-built around wgpu.

Use native window integration and support rendering into an existing application window where the host application permits it.

Use appropriate Rust libraries for:
- Native window handles.
- Mathematical operations.
- Parallel processing.
- Image decoding.
- Audio.
- Input handling.
- Compression and decompression.
- Serialization.

Prefer lightweight dependencies and avoid unnecessary abstraction layers.

### GPU architecture

Build a renderer that makes extensive use of GPU capabilities.

Investigate and implement where beneficial:

- GPU instancing.
- Aggressive draw-call batching.
- Indirect drawing where supported.
- Persistent GPU resource management.
- Efficient vertex and index buffers.
- Texture atlases.
- Texture arrays.
- GPU-side transformations.
- Efficient sprite rendering.
- Frustum and viewport culling.
- Render-pass consolidation.
- Asynchronous resource uploads.
- Shader specialization.
- Pipeline caching.
- Bind-group caching.
- Efficient buffer updates.
- Multi-threaded CPU-side preparation.
- Minimized CPU-GPU synchronization.
- Reduced allocation overhead.
- SIMD where beneficial.
- Parallel object processing.
- Efficient memory layouts.
- Cache-friendly object storage.

Investigate GPU-driven rendering and compute-based approaches where they actually outperform simpler solutions.

Do not implement optimizations merely because they sound impressive. Benchmark them.

Maintain compatibility with different GPU backends supported by wgpu.

---

# 2. Geometry Dash source research and reverse engineering

You have two important research resources:

1. The source code of Silicate.
2. The Geometry Dash executable, which can be analyzed using zword.

Both are central to this mission.

## 2.1 Silicate

Use Silicate's source code as a major reference for understanding Geometry Dash behavior.

Study its implementation thoroughly before making assumptions about how Geometry Dash works.

Pay particular attention to:

- Player physics.
- Collision handling.
- Collision boxes.
- Collision ordering.
- Gravity.
- Velocity.
- Acceleration.
- Jump calculations.
- Slope interactions.
- Orb interactions.
- Pad interactions.
- Portal transitions.
- Game modes.
- Dual mode.
- Platformer mode.
- Trigger execution.
- Object updates.
- Frame timing.
- Player state transitions.

Do not simply copy Silicate's architecture.

Extract the underlying behavioral knowledge and implement an independent Rust equivalent.

Use Silicate to identify known behaviors, edge cases and implementation details.

Where Silicate and actual Geometry Dash disagree, the original game takes precedence.

## 2.2 Geometry Dash binary analysis

Use zword to decompile and analyze the Geometry Dash executable efficiently.

The objective is to identify the original implementation details that are necessary for accurate compatibility.

Develop a systematic reverse-engineering workflow.

Investigate:

- Relevant game classes.
- Player update routines.
- Collision functions.
- Trigger execution.
- Object initialization.
- Camera handling.
- Rendering behavior.
- Level loading.
- Object serialization.
- Game mode transitions.
- Timing and frame-dependent behavior.
- Version-specific changes.

Prioritize targeted analysis over indiscriminate decompilation.

Use symbol information, cross-references, call graphs, strings, structure layouts and function relationships wherever available.

Maintain a reverse-engineering notebook documenting:

- Identified functions.
- Their likely responsibilities.
- Relevant addresses and offsets.
- Observed behavior.
- Confidence levels.
- Supporting evidence.
- Version differences.

Do not treat decompiler output as authoritative source code. Verify conclusions through testing against the original executable.

Do not bypass licensing, DRM or access controls. Keep the implementation and reverse-engineering artifacts within the scope of authorized interoperability research.

---

# 3. Exact physics replication

This is one of the most important parts of the project.

The Rust implementation must reproduce Geometry Dash's physics as closely as technically possible, including subtle numerical and timing differences.

Do not approximate the physics using conventional platformer mechanics.

Do not replace original behavior with mathematically cleaner alternatives.

Reproduce the behavior of the original game, including its quirks.

### Physics research

Investigate and reproduce:

- Player position.
- Horizontal movement.
- Vertical movement.
- Gravity.
- Jump strength.
- Jump buffering.
- Input timing.
- Collision resolution.
- Ground detection.
- Ceiling collisions.
- Wall collisions.
- Slopes.
- Rotation.
- Gravity inversion.
- Speed portals.
- Size portals.
- Game mode portals.
- Orbs.
- Pads.
- Teleportation.
- Dual interactions.
- Spider teleportation.
- Swing behavior.
- Platformer movement.
- Death conditions.
- Respawning.
- Checkpoints.

Account for differences between the different Geometry Dash versions.

### Deterministic simulation

Implement a deterministic simulation architecture.

Keep physics and rendering independent.

Rendering FPS must never dictate simulation speed.

Investigate the original game's actual update behavior rather than automatically assuming that a fixed timestep reproduces it.

The simulation must account for:

- Update ordering.
- Input sampling.
- Frame boundaries.
- Floating-point precision.
- Numerical rounding.
- Collision ordering.
- Trigger timing.
- Object update ordering.

Preserve original numerical behavior wherever possible.

Do not normalize values, silently clamp values or introduce alternative numerical representations without proving that they preserve the original behavior.

### Differential physics testing

Build a dedicated comparison framework.

The original Geometry Dash executable and the Rust implementation must be capable of receiving equivalent inputs and being compared.

Record:

- Player X and Y coordinates.
- Velocity.
- Rotation.
- Gravity direction.
- Game mode.
- Collision state.
- Grounded state.
- Death state.
- Active portals.
- Relevant trigger states.
- Camera state.

Compare the resulting state at equivalent simulation points.

Produce detailed reports containing:

- Absolute differences.
- Relative differences.
- First point of divergence.
- Maximum observed deviation.
- Accumulated deviation.
- Relevant input history.
- Relevant object interactions.

Distinguish between actual behavioral mismatches and harmless differences caused by observation timing.

The target is exact behavioral equivalence, not merely visually similar movement.

---

# 4. Visual parity with Geometry Dash

The renderer must reproduce the original Geometry Dash appearance as closely as possible.

Use actual Geometry Dash assets where legitimately available to the project.

Do not substitute generic placeholder graphics in the final implementation.

Visual fidelity must be continuously compared against the original game.

### Reproduce all visual elements

Investigate and implement:

- Blocks.
- Spikes.
- Slopes.
- Decorations.
- Backgrounds.
- Ground layers.
- Portals.
- Orbs.
- Pads.
- Collectibles.
- Particles.
- Player icons.
- Trails.
- Death effects.
- Glow.
- Blending.
- Color channels.
- Gradients.
- Pulses.
- Object outlines.
- Rotation.
- Animation.
- Texture filtering.
- Layer ordering.
- Z-order.
- Transparency.
- Color correction.
- Camera effects.

### Lighting and effects

Reproduce the original game's visual effects, including:

- Glow.
- Bloom.
- Blending.
- Color triggers.
- Alpha triggers.
- Pulse triggers.
- Shake effects.
- Chromatic effects where applicable.
- Screen transitions.
- Particle effects.
- Trail rendering.
- Background effects.

Pay particular attention to effect ordering.

Two implementations can use identical colors and textures but still look different because of blending order, alpha handling, filtering or render-pass differences.

### Pixel-level comparison

Build an automated screenshot comparison workflow.

For equivalent level positions and gameplay states:

1. Capture the original Geometry Dash output.
2. Capture the Rust renderer output.
3. Normalize capture dimensions and presentation conditions.
4. Compare the images.
5. Generate difference images.
6. Identify the largest discrepancies.
7. Categorize discrepancies by rendering subsystem.
8. Fix the discrepancies.
9. Repeat.

Track visual similarity quantitatively.

Use image-difference metrics, but do not rely exclusively on a single similarity score.

Also inspect:
- Object positioning.
- Texture alignment.
- Color accuracy.
- Alpha composition.
- Edge quality.
- Animation timing.
- Camera alignment.

The goal is to eliminate visible differences, not simply achieve a high aggregate similarity score.

---

# 5. Complete level and trigger compatibility

The implementation must support the complete Geometry Dash level runtime.

Do not stop after implementing the basic object types.

Every supported feature must be investigated, implemented and tested.

### Core gameplay

Implement all relevant:

- Game modes.
- Cube.
- Ship.
- Ball.
- UFO.
- Wave.
- Robot.
- Spider.
- Swing.
- Platformer.
- Dual mode.
- Gravity changes.
- Speed changes.
- Size changes.
- Teleportation.
- Checkpoints.
- Death and respawn.
- Movement and collision behavior.

### Trigger system

The trigger system must receive particular attention.

Implement the full set of applicable trigger functionality, including:

- Move triggers.
- Rotate triggers.
- Scale triggers.
- Follow triggers.
- Follow-player triggers.
- Static triggers.
- Toggle triggers.
- Spawn triggers.
- Stop triggers.
- Touch triggers.
- Collision triggers.
- Color triggers.
- Pulse triggers.
- Alpha triggers.
- Shake triggers.
- Animation triggers.
- Event triggers.
- Time controls.
- Camera controls.
- Camera offset.
- Camera rotation.
- Camera zoom.
- Camera edge limits.
- Camera movement.
- Camera easing.
- Camera duration.
- Camera follow behavior.
- Camera target behavior.

### Geometry Dash 2.2

2.2 support is mandatory.

Do not treat 2.2 as an optional future feature.

Investigate and implement the complete relevant 2.2 feature set, especially:

- Camera controls.
- Camera movement.
- Camera zoom.
- Camera rotation.
- Camera edge controls.
- Camera easing.
- Camera targeting.
- Camera offset.
- Camera follow behavior.
- Advanced trigger interactions.
- Event triggers.
- Animation triggers.
- Platformer-specific functionality.
- New object behaviors.
- New gameplay mechanics.
- New level data fields.

Investigate the actual 2.2 binary and level serialization format rather than relying exclusively on third-party documentation.

The same applies to every other version-specific feature.

### UI triggers

UI triggers must be implemented with particular care.

Investigate their behavior and reproduce the relevant interface state changes.

Do not assume UI triggers are cosmetic or can be ignored.

Maintain a clear distinction between:
- Gameplay state.
- Camera state.
- UI state.
- Object state.
- Global level state.

Implement their interactions and timing accurately.

---

# 6. GMD file support

I will provide `.gmd` files from different Geometry Dash updates.

These files are the primary input material for development and testing.

Build a robust GMD ingestion system.

### Requirements

- Preserve original object data.
- Preserve unknown fields.
- Preserve original numerical values.
- Preserve object ordering.
- Handle different update versions.
- Support large levels.
- Handle malformed or incomplete data safely.
- Preserve trigger configuration.
- Preserve object IDs and references.
- Handle version-specific serialization differences.

Do not silently discard information that the current implementation does not understand.

Unknown objects and properties must remain available for future implementation.

### Version compatibility

Build a version-aware parsing architecture.

Each input level should be associated with the appropriate Geometry Dash format version whenever that information can be established.

Do not assume all GMD files share an identical schema.

Create test fixtures from every supplied level.

Maintain a regression suite that ensures previously supported levels continue working after changes.

### GMD analysis tools

Build internal tools that can:

- List objects.
- Identify object IDs.
- Inspect trigger configuration.
- Extract level metadata.
- Detect unknown properties.
- Identify version-specific structures.
- Summarize object counts.
- Detect potentially unsupported features.

I will continue providing additional levels as the project progresses.

Every new level must expand the regression suite.

---

# 7. Performance engineering

Performance is a major objective, not an afterthought.

The target is the highest practical FPS achievable without compromising simulation or visual correctness.

Use my available hardware as an initial benchmark environment:

- AMD Ryzen 7 3800X.
- AMD Radeon RX 7800 XT 16 GB.
- 32 GB RAM.
- SSD storage.
- Windows.

### Performance targets

Use the following as initial engineering targets, not guaranteed performance claims:

- 240 FPS: minimum high-refresh target.
- 360 FPS: primary high-refresh target.
- 500+ FPS: ambitious target.
- 1000+ FPS: uncapped lightweight-scene target.

The renderer must scale gracefully with increasing object counts and visual complexity.

### Benchmarking

Build an automated benchmark suite using real levels.

Measure:

- Average FPS.
- 1% lows.
- 0.1% lows.
- CPU frame time.
- GPU frame time.
- Simulation time.
- Render submission time.
- Draw calls.
- Objects processed.
- Objects visible.
- Memory usage.
- GPU memory usage.
- Resource upload time.
- Frame pacing.
- Input-to-display latency where measurable.

Benchmark different scene types:

1. Empty level.
2. Simple layout.
3. Dense object layout.
4. Heavy decoration.
5. Heavy glow.
6. Heavy particle effects.
7. Complex trigger sequences.
8. Large 2.2 levels.
9. Levels with extensive camera movement.
10. Extreme stress-test levels.

### Optimization policy

Profile before optimizing.

Never assume the GPU is the bottleneck.

Identify whether the bottleneck is:

- CPU-side object processing.
- Simulation.
- GPU execution.
- Draw-call submission.
- Memory bandwidth.
- Resource management.
- Synchronization.
- Presentation.
- Driver overhead.

Investigate every meaningful bottleneck.

Maintain a benchmark history so that performance regressions are immediately visible.

Do not optimize away functionality.

---

# 8. Architecture

Design the project as a modular Rust engine.

Suggested subsystem boundaries:

- `core`: Main engine and lifecycle.
- `window`: Native window integration.
- `renderer`: wgpu rendering backend.
- `shaders`: WGSL shaders.
- `assets`: Asset loading and management.
- `level`: GMD parsing and level representation.
- `objects`: Game object definitions.
- `physics`: Player physics and collision.
- `simulation`: Deterministic update system.
- `triggers`: Trigger execution and scheduling.
- `camera`: Camera behavior.
- `ui`: UI state and rendering.
- `audio`: Sound and music.
- `particles`: Particle system.
- `input`: Input handling.
- `versioning`: Version-specific compatibility.
- `testing`: Differential testing.
- `benchmark`: Performance testing.
- `tools`: Development and analysis utilities.

These are initial boundaries, not mandatory directory names.

You may adjust the architecture as necessary, provided subsystem responsibilities remain clear.

Avoid excessive abstraction.

Prioritize predictable execution, efficient data layouts and maintainability.

---

# 9. Development workflow

This is a multi-day autonomous task.

Do not stop after producing a basic implementation.

Do not ask me for permission before every implementation decision.

Make reasonable engineering decisions independently.

### Initial reconnaissance

Before substantial implementation:

1. Inspect the complete workspace.
2. Locate and inspect Silicate.
3. Locate and inspect zword.
4. Identify available Geometry Dash binaries.
5. Determine the available GMD fixtures.
6. Inspect existing build infrastructure.
7. Establish the initial technical architecture.
8. Identify unknowns and research priorities.
9. Create a persistent engineering notebook.
10. Create a prioritized implementation roadmap.

Do not waste time writing a massive architecture document before validating the critical assumptions.

Build working infrastructure early.

### Continuous development loop

Repeat the following process throughout the session:

1. Research an original Geometry Dash behavior.
2. Identify supporting evidence.
3. Implement its Rust equivalent.
4. Create or extend automated tests.
5. Compare against original Geometry Dash.
6. Fix discrepancies.
7. Benchmark performance.
8. Profile regressions.
9. Optimize.
10. Document the results.

Keep the implementation buildable throughout development.

Avoid large, untested rewrites.

### Autonomous research

When encountering an unknown behavior:

- Inspect Silicate.
- Search the relevant zword decompilation output.
- Inspect related functions.
- Analyze available GMD files.
- Design a targeted experiment.
- Compare the original and Rust implementations.
- Record the conclusion.

Do not invent behavior when evidence can be obtained.

When evidence is incomplete, explicitly document the uncertainty.

### Persistence

This session may run for days.

Maintain persistent project documentation so that work can continue after context resets or session restarts.

Create:

`PROJECT_STATUS.md`
- Current development status.
- Completed functionality.
- Remaining functionality.
- Known bugs.
- Current priorities.

`RESEARCH.md`
- Reverse-engineering discoveries.
- Silicate findings.
- Binary analysis.
- Version differences.
- Verified behavior.

`PHYSICS_PARITY.md`
- Physics test coverage.
- Comparison results.
- Known discrepancies.
- Numerical tolerances.
- First divergence information.

`VISUAL_PARITY.md`
- Screenshot comparison results.
- Known rendering differences.
- Completed visual systems.
- Outstanding discrepancies.

`PERFORMANCE.md`
- Hardware.
- Benchmark configurations.
- Performance history.
- Bottlenecks.
- Optimization experiments.

`COMPATIBILITY.md`
- Supported Geometry Dash versions.
- Supported objects.
- Supported triggers.
- Unsupported features.
- Version-specific differences.

Update these documents continuously.

Commit coherent milestones where Git is available.

---

# 10. Acceptance criteria

The project is not complete merely because it can display a GMD level.

The following criteria define success.

### Level compatibility
- Original GMD files load correctly.
- Object ordering is preserved.
- Version-specific data is handled.
- Unknown data is preserved.
- Large levels can be processed.

### Physics
- Player movement matches the original.
- Collision behavior matches the original.
- Game mode transitions match.
- Trigger timing matches.
- Edge cases are covered by regression tests.
- Differential testing identifies and documents discrepancies.

### Visuals
- Original assets are reproduced accurately.
- Object positioning matches.
- Colors and blending match.
- Camera behavior matches.
- Effects and animation timing match.
- Screenshot differences are systematically minimized.

### Features
- All relevant game modes work.
- The full relevant trigger system is implemented.
- 2.2 camera functionality is implemented.
- UI triggers are implemented.
- Platformer functionality is implemented.
- Version-specific mechanics are handled.

### Performance
- High-refresh rendering works correctly.
- Rendering and simulation are independent.
- Large levels remain responsive.
- CPU and GPU bottlenecks are measured.
- Optimizations are benchmarked and documented.

### Stability
- No recurring crashes.
- No silent data corruption.
- No unexplained physics divergence.
- No major memory leaks.
- Regression tests remain passing.

Do not mark a feature as complete simply because its basic implementation exists.

A feature is complete only after it has been tested against the original game.

---

# 11. Autonomous prioritization

When deciding what to work on next, use this priority order:

1. Infrastructure required for testing and comparison.
2. GMD parsing and version compatibility.
3. Core player physics.
4. Collision and game mode behavior.
5. Basic rendering and original assets.
6. Object rendering parity.
7. Trigger system.
8. Camera and UI functionality.
9. Advanced visual effects.
10. Performance optimization.
11. Remaining edge cases and obscure behaviors.

This order can be changed when research demonstrates that another dependency must be implemented first.

Do not spend several hours polishing a visual effect while fundamental physics behavior remains incorrect.

Likewise, do not postpone performance profiling until the end.

---

# 12. Final instructions

You are responsible for carrying this project as far as possible during the entire autonomous session.

Do not settle for:
- A proof of concept.
- A basic level viewer.
- An approximate physics implementation.
- A renderer that only handles simple objects.
- A partial 2.2 implementation.
- A clone that merely looks similar in screenshots.
- An implementation that works only with one supplied level.

Build the infrastructure needed to systematically approach full compatibility.

When blocked, investigate alternatives rather than abandoning the task.

When an implementation proves incorrect, replace it rather than building more features on top of it.

When a performance optimization makes the implementation less accurate, reject it.

When the original game behaves unexpectedly, reproduce the observed behavior rather than correcting it.

**The objective is a high-performance, independently implemented Rust Geometry Dash runtime whose behavior and appearance are indistinguishable from the original wherever tested.**

Begin with workspace reconnaissance and source research. Then establish the differential testing infrastructure and start implementing the engine.

Work autonomously for the entire available session. Do not stop at the first successful build.