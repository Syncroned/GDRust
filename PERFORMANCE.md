# Performance

Last updated: 2026-12-28

## Policy

Performance is independent of correctness. Never optimize away behavior or numerical fidelity. Profile before optimizing and benchmark every meaningful optimization.

## Reference hardware supplied by the user

- AMD Ryzen 7 3800X
- AMD Radeon RX 7800 XT 16 GB
- 32 GB RAM
- SSD storage
- Windows

This VM is the development environment, not the final benchmark environment.

## Initial engineering targets

- 240 FPS minimum high-refresh target.
- 360 FPS primary high-refresh target.
- 500+ FPS ambitious target.
- 1000+ FPS uncapped lightweight-scene target.

## Current implementation status

Implemented:

- `wgpu` headless capture path.
- Dependency structure suitable for GPU batching work.
- `gdrt bench` command measuring parse time and fixed-step simulation throughput.

## VM regression baselines

Date: 2026-12-28. Release build, no input, death-reset loop over 10,000 fixed steps unless noted. The first table below was captured before the VM was resized to 8 vCPUs. These are hot-loop physics measurements, not frame pacing or rendering performance. External GMDs are local-only fixtures and are not redistributed.

| scene | objects | parse average | simulation cost | throughput | death resets |
| --- | ---: | ---: | ---: | ---: | ---: |
| `gamemode-test.gmd` | 115 | 0.111 ms | 122.6 ns/tick | 8,158,470 ticks/s | 87 |
| `rainbow-gun-layout.gmd` | 7,609 | 5.73 ms | 206.7 ns/tick | 4,836,858 ticks/s | 33 |
| `rainbow-gun.gmd` | 52,529 | 44.76 ms | 240.7 ns/tick | 4,154,347 ticks/s | 41 |
| `signal-drift.gmd` | 79,199 | 64.17 ms | 247.8 ns/tick | 4,035,915 ticks/s | 5 |

Earlier first-pass result on `gamemode-test.gmd` before static-collision broad phasing: 0.229 ms parse average, 220.7 ns/tick, 4,530,893 ticks/s and 877 death resets over 100,000 ticks. The VM hardware is not the reference hardware; treat these as regression measurements only.

Not implemented:

- Frame timing instrumentation.
- CPU/GPU timestamp separation.
- Draw-call counting.
- Object visibility/culling statistics.
- Memory usage statistics.
- Automated benchmark levels.
- Benchmark history database.

## Current VM regression snapshot

Date: 2026-12-28. Latest release build on the resized 8-vCPU VM, no input, death-reset loop over 10,000 fixed steps, five parse iterations. These measurements include the currently implemented portal/pad/ring/spider/teleport dispatch checks and therefore are not directly comparable with the earlier smaller-collision-system baseline.

| scene | objects | parse average | simulation cost | throughput | death resets |
| --- | ---: | ---: | ---: | ---: | ---: |
| `gamemode-test.gmd` | 115 | 0.120 ms | 189.8 ns/tick | 5,269,098 ticks/s | 87 |
| `rainbow-gun.gmd` | 52,529 | 23.69 ms | 375.7 ns/tick | 2,661,904 ticks/s | 41 |
| `signal-drift.gmd` | 79,199 | 42.62 ms | 381.6 ns/tick | 2,620,307 ticks/s | 5 |


## Interaction-expanded regression snapshot

Date: 2026-12-28. Release build on the resized 8-vCPU VM, no input, death-reset loop over 100,000 fixed steps. This snapshot includes rotated/scaled collision fixtures, collision-block recognition, toggle-orb interaction dispatch, dynamic grouped collision synchronization and breakable-brick removal. It is a workload/configuration measurement, not a like-for-like comparison with the 10,000-tick table above.

| scene | objects | parse average | simulation cost | throughput |
| --- | ---: | ---: | ---: | ---: |
| `gamemode-test.gmd` | 115 | 0.100 ms | 221.9 ns/tick | 4,506,695 ticks/s |
| `signal-drift.gmd` | 79,199 | 35.55 ms | 209.1 ns/tick | 4,783,073 ticks/s |


## Benchmark suite plan

Scene matrix:

1. Empty level.
2. Simple layout.
3. Dense object layout.
4. Heavy decoration.
5. Heavy glow.
6. Heavy particles.
7. Complex triggers.
8. Large 2.2 levels.
9. Camera-heavy levels.
10. Extreme stress tests.

Metrics:

- Average FPS.
- 1% and 0.1% lows.
- CPU frame time.
- GPU frame time.
- Simulation time.
- Render submission time.
- Draw calls.
- Objects processed/visible.
- CPU/GPU memory use.
- Resource upload time.
- Frame pacing.
- Input-to-display latency where measurable.

## Experiments log

- 2026-12-28: Added a deterministic 100-unit uniform-grid broad phase around static rectangular solids and hazards. Query results are sorted into original object order before narrow-phase evaluation, preserving existing behavior. On the VM, `gamemode-test.gmd` improved from 220.7 ns/tick to 121.7 ns/tick, while 52k-79k-object external layouts became practical to simulate in the bench harness. Parsing remains the dominant large-level startup cost.


- 2026-12-28: Reduced large-level parse/startup cost without changing the preserved key/value representation. Numeric object keys and short values now use inline compact strings, object/property vectors reserve capacity from delimiter counts, and gzip/zlib decompression uses the optimized pure-Rust `zlib-rs` backend through `flate2`. `signal-drift.gmd` parse time improved from 269.71 ms to 64.17 ms (about 4.2x), and `rainbow-gun.gmd` from 150.75 ms to 44.76 ms (about 3.4x). Remaining parse cost is dominated by constructing hundreds of thousands of preserved key/value entries.


- 2026-12-28: Parallelized large object-string parsing with Rayon while preserving object/property order, and reduced container decode copies by pre-sizing gzip output from the ISIZE footer plus moving valid UTF-8 instead of lossy-copying it. On the resized 8-vCPU VM, hot large-level package loads measure about 28-32 ms for `signal-drift.gmd` (79,199 objects) and 15-20 ms for `rainbow-gun.gmd` (52,529 objects), down from the prior 64.17/44.76 ms regression entries measured before this work on the smaller VM. Small levels remain on the deterministic sequential parser below 4,096 objects; large-parse ordering is covered by a 5,000-object test.


## Runtime-orchestration benchmark snapshot

`gdrt bench --runtime` now measures trigger orchestration, camera updates, dynamic collision synchronization and death-respawn behavior rather than the isolated physics kernel. On `signal-drift.gmd` (79,199 objects), 1,000 fixed steps measured about 551.6µs/tick (about 1,813 ticks/s, roughly 7.6× the 240Hz real-time rate) on the VM. This section of the level keeps multiple move tweens and area effects active, with 873 candidate objects in the final dynamic-collision refresh set, so it is a stress case rather than a typical steady-state measurement. The benchmark includes respawn snapshot restoration when deaths occur.

Supporting optimizations added for this measurement:

- trigger target, spawn-group, touch and collision-trigger lookup indices are precomputed instead of scanning every scene object/trigger each tick;
- area effects reset and recompute only affected group members;
- dynamic collision transforms are cached by object ordinal and refreshed only for tween/area/activation candidates;
- dynamic collision broad-phase data is shared copy-on-write across mode kernels;
- dynamic collision synchronization is horizontally windowed around the player because only player-near interaction geometry can affect gameplay.

The windowed/cached dynamic path is a performance-oriented reconstruction and still requires oracle validation for fast long-distance animated collision geometry.

### Renderer startup/compositing snapshot

Release-build measurements on the session VM, 640×360 output, externally supplied HD assets:

| Level | Objects | Wall time |
|---|---:|---:|
| `gamemode-test.gmd` | 115 | 0.47 s |
| `signal-drift.gmd` | 79,199 | 0.61 s |

These are cold CLI render invocations, so they include GMD parsing, sprite-sheet extraction, runtime-generated glow synthesis, trigger precomputation and one headless wgpu compositing pass. They are not sustained in-game frame-rate measurements.

A repeat runtime-orchestration benchmark after the trigger-state additions measured `signal-drift.gmd` at 497.8 µs/tick (2,009 fixed steps/s) for 1,000 steps. The ±1000-unit dynamic-collision insertion window is retained because insertion uses each object's transformed position and scaled width every dirty tick; objects that teleport or move into range are inserted before they can intersect normal player movement. Removing the window reduced throughput to about680 steps/s without a known correctness benefit. Rotated/warped collision dimensions still make this broad-phase approximate.

A subsequent dynamic-collision optimization merged solid/hazard synchronization into the existing interaction-binding pass, replaced per-binding hash-set candidate probes with sorted ordinal probes, and reused precomputed scene group membership for dynamic teleport targets. On the same VM and workload, the 1,000-step runtime measurement improved to 364.9 µs/tick (2,741 fixed steps/s, about 11.4× the 240Hz real-time rate), while isolated physics remained at 199.7 ns/tick (about 5.01 million fixed steps/s). Runtime-orchestration measurements in this stress section vary with active trigger state; treat the exact value as a regression snapshot rather than a stable real-time guarantee.

A post-slope/force validation repeat on the same VM measured 382.9 µs/tick (2,612 fixed steps/s, about 10.9× the 240Hz real-time rate) over 1,000 runtime-orchestrated steps on `signal-drift.gmd`, with 873 final collision candidates. This small regression from 364.9 µs/tick is the current correctness-inclusive regression baseline; no behavior was removed to improve it.

A dynamic-collision candidate lookup optimization replaced per-binding binary probes with reusable generation marks. Five-run medians for 10,000 runtime-orchestrated ticks on the session VM measured 5,044 fixed steps/s on `signal-drift.gmd` and 2,226 fixed steps/s on `rainbow-gun.gmd`. These workloads remain trigger-state dependent and noisy, but the change is algorithmic and does not alter collision or trigger semantics.


- 2026-12-28: Removed per-tick cloning of large tween target arrays, cached tween/area collision-candidate ordinals until trigger structure changes, and reused the hot-path candidate output vector. Paired 10,000-tick `rainbow-gun.gmd` runtime-orchestration measurements on the noisy session VM improved from about1,261 fixed steps/s before this work to roughly1,700-1,845 fixed steps/s after it. `signal-drift.gmd` spot measurements ranged from about1,668 to2,661 fixed steps/s under heavy VM contention. These runtime stress measurements vary substantially with active trigger state, so the structural allocation/lookup reduction is the stable part of the result.

- 2026-12-29: Filtered tween/area collision candidates to ordinals that own dynamic gameplay-collision bindings or feed grouped teleport-target dependencies, avoiding repeated copies and generation-mark probes for unrelated decorative animated objects. Three consecutive 10,000-tick `rainbow-gun.gmd` runtime-orchestration measurements produced 1,861.6, 1,870.2 and 1,934.8 fixed steps/s (median 1,870.2) on the noisy session VM. As with prior runtime stress figures, the filtering/lookup reduction is the stable algorithmic result; exact throughput remains state- and contention-dependent.

- 2026-12-29: Post-checkpoint-object regression snapshot on the noisy session VM: 100,000-tick runtime-orchestration runs measured 2,768 fixed steps/s on `signal-drift.gmd` and 4,613 fixed steps/s on `rainbow-gun.gmd` (36.1 s and 21.7 s wall), while isolated physics-only throughput measured about4.0M and 18.6M ticks/s respectively. The runtime figures span the full trigger-state evolution of a long attempt rather than the earlier 10,000-tick medians, so they are not directly comparable with prior snapshots; no optimization or behavior change accompanied this measurement.
