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

Date: 2026-12-28. Release build, no input, death-reset loop over 10,000 fixed steps unless noted. These are hot-loop physics measurements, not frame pacing or rendering performance. External GMDs are local-only fixtures and are not redistributed.

| scene | objects | parse average | simulation cost | throughput | death resets |
| --- | ---: | ---: | ---: | ---: | ---: |
| `gamemode-test.gmd` | 115 | 0.143 ms | 121.7 ns/tick | 8,219,791 ticks/s | 87 |
| `rainbow-gun-layout.gmd` | 7,609 | 12.44 ms | 212.7 ns/tick | 4,700,872 ticks/s | 33 |
| `rainbow-gun.gmd` | 52,529 | 150.75 ms | 487.0 ns/tick | 2,053,543 ticks/s | 41 |
| `signal-drift.gmd` | 79,199 | 269.71 ms | 293.4 ns/tick | 3,408,314 ticks/s | 5 |

Earlier first-pass result on `gamemode-test.gmd` before static-collision broad phasing: 0.229 ms parse average, 220.7 ns/tick, 4,530,893 ticks/s and 877 death resets over 100,000 ticks. The VM hardware is not the reference hardware; treat these as regression measurements only.

Not implemented:

- Frame timing instrumentation.
- CPU/GPU timestamp separation.
- Draw-call counting.
- Object visibility/culling statistics.
- Memory usage statistics.
- Automated benchmark levels.
- Benchmark history database.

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

- 2026-12-28: Added a deterministic 100-unit uniform-grid broad phase around static rectangular solids and hazards. Query results are sorted into original object order before narrow-phase evaluation, preserving existing behavior. On the VM, `gamemode-test.gmd` improved from 220.7 ns/tick to 121.7 ns/tick, while 52k-79k-object external layouts became practical to simulate in the bench harness. Parsing remains the dominant large-level startup cost and is unoptimized.

