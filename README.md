# GDRust

GDRust is a modular Geometry Dash 2.2-first Rust runtime research and implementation project.

The objective is exact behavioral, physical, visual and functional compatibility with Geometry Dash 2.2. This is not intended to become a simplified clone or a lowest-common-denominator engine.

## Current commands

```sh
cargo check --workspace
cargo test --workspace --no-fail-fast
cargo run -p gdrt -- inspect path/to/level.gmd
cargo run -p gdrt -- objects path/to/level.gmd
cargo run -p gdrt -- simulate path/to/level.gmd --ticks 5000
cargo run -p gdrt -- bench path/to/level.gmd --runtime
cargo run -p gdrt -- render-level path/to/level.gmd --assets path/to/assets --objects path/to/object.json --output out.png --ticks 800
cargo run -p gdrt -- play path/to/level.gmd --assets path/to/assets --objects path/to/object.json   # interactive windowed play
cargo run -p gdrt -- render-probe out.png
```

## Documentation

Start with:

- `PROJECT_STATUS.md`
- `RESEARCH.md`
- `PHYSICS_PARITY.md`
- `VISUAL_PARITY.md`
- `PERFORMANCE.md`
- `COMPATIBILITY.md`
- `docs/MASTER_MISSION.md`

## Legal/asset note

Geometry Dash assets, executables and third-party level files are not included. Use only legitimately available game files and keep reverse-engineering work within authorized interoperability research. Local comparison fixtures can be placed in `fixtures/external/`, which is intentionally ignored so copyrighted level data is not redistributed.
