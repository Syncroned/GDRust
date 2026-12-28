# Visual Parity

Last updated: 2026-12-28

## Canonical target

Geometry Dash 2.2 rendering is the primary visual reference. The goal is elimination of visible differences, not merely a high aggregate similarity score.

## Current implementation status

Implemented:

- Headless `wgpu` offscreen render target.
- Deterministic clear-color capture.
- PNG readback path.

Not implemented:

- Original asset ingestion.
- Sprite atlas decoding.
- Object rendering.
- Background/ground layers.
- Color channels.
- Blending and glow.
- Camera transforms.
- Particles/trails.
- Automated screenshot alignment and difference images.

## Asset policy

Original assets should be loaded from a legitimately available Geometry Dash installation or supplied asset package at runtime. They must not be committed to this repository unless redistribution rights are clear.

`../gd-level-viewer/assets` contains publicly distributed sprite sheets used by that project, but ownership and redistribution constraints require caution. Treat them as a research reference, not as automatically licensed project assets.

## Comparison workflow plan

For equivalent level positions and input/camera state:

1. Capture original Geometry Dash output.
2. Capture Rust renderer output.
3. Normalize resolution, aspect ratio and presentation timing.
4. Generate pixel-difference images.
5. Categorize differences by subsystem: object placement, texture, color, alpha, ordering, camera, animation or effect.
6. Track metrics while manually inspecting largest visible discrepancies.

## Known differences

No visual parity exists yet beyond a blank deterministic capture path.
