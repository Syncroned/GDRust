# Project Status

Last updated: 2026-12-28

## Current state

The repository contains the initial Rust workspace for a Geometry Dash 2.2-first runtime.

Implemented and test-covered:

- Workspace structure with independent `gd_level`, `gd_sim`, `gd_testkit`, `gd_render`, and `gdrt` crates.
- Initial `.gmd`, `.gdlvl`, `.gmd2` and compressed `.lvl` container detection/ingestion.
- GD shortened plist tag parsing (`<k>`, `<s>`, `<i>`, `<d>`, `<t/>`, `<f/>`) plus standard plist tags.
- Metadata storage that preserves entry order, scalar lexical text and unknown keys.
- Embedded `k4` decoding with gzip/zlib/deflate detection.
- Level object-string parsing that preserves object order, property order, unknown properties and numeric lexical text.
- Initial level inspection CLI: object counts, IDs, trigger count, metadata/header keys and coordinate bounds.
- Deterministic fixed-step simulation scheduling independent of render frame rate.
- First oracle-validated cube kernel for flat ground, unrotated rectangular solids and rectangular spike hazards.
- Embedded collision metadata for 2170 object IDs, with a repeatable extraction script.
- End-to-end `gdrt simulate` command that imports supported collision geometry from parsed GMDs.
- First horizontal follow-camera approximation for the reference viewport.
- Oracle-validated normal movement for all 2.2 game modes in empty floor/ceiling bounds.
- Modular dispatcher kernel with imported mode/speed portals and an oracle-exact cube-to-ship transition probe.
- Initial custom `wgpu` sprite renderer with external atlas loading and a static level rendering command.
- Oracle-validated cube movement across all five player speeds.
- Oracle-validated yellow/pink/gravity jump pads and rings, imported from real level object data (rings currently at 1e-5 trace tolerance).
- Differential trace comparison infrastructure with first-divergence and accumulated/maximum deviation reporting.
- Headless `wgpu` offscreen capture foundation with PNG readback.

Not implemented / not canonical yet:

- Physics coverage is limited to normal-speed cube flat-ground motion plus narrow unrotated rectangular solid/hazard probes; general object collision and all other gameplay behavior remain unimplemented.
- No collision system.
- No trigger execution.
- No camera implementation.
- No object rendering or original asset pipeline.
- Real user-supplied `.gmd` comparison fixtures are available locally but intentionally excluded from the public repository; no redistributable real-level regression corpus exists yet.
- No binary-derived reverse-engineering notebook entries verified against Geometry Dash 2.2.
- No benchmark history.

## Immediate priorities

1. Acquire or generate VM-side 2.2 reference fixtures without accessing the user's machine.
2. Build zword and establish a repeatable binary-analysis workflow.
3. Extract verified physics constants and update ordering from available evidence.
4. Expand the validated cube kernel beyond the flat-ground case.
5. Expand real-level parser regression tests without redistributing copyrighted fixtures.
6. Implement the first sprite batching path and screenshot comparison metrics.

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

Latest local verification before initial public push:

- `cargo test -p gd_level --lib`: passing, 6 tests.
- `cargo test -p gd_sim --lib`: passing, 26 tests.
- Local external fixture ingestion: 115, 7609, 52529 and 79199 objects across four user-supplied GMDs.
- `cargo clippy --workspace --all-targets -- -D warnings`: passing.
- `cargo test --workspace --no-fail-fast`: passing, 29 tests.
