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

## First VM baseline

Date: 2026-12-28. Scene: local-only `gamemode-test.gmd` (115 objects), release build, no input, death-reset loop over 100,000 fixed steps. This is a hot-loop baseline, not frame pacing or rendering performance.

- Parse average: 0.229 ms.
- Simulation throughput: 4,530,893 ticks/s.
- Simulation cost: 220.7 ns/tick.
- Death resets during loop: 877.

The VM hardware is not the reference hardware; treat these as regression measurements only.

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

No optimization experiments yet.
