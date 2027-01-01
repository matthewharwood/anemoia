# Technical Artist research

## Distinguish edge data from display math

[First Light's UI loader](../../../../prototypes/first-light/src/ui/ink.rs) loads multiple named images with linear filtering and uses an unmultiplied RGBA input constructor. [egui Color32 documentation](https://docs.rs/egui/latest/egui/struct.Color32.html) describes the premultiplied internal representation in gamma-encoded sRGBA. Check the exact egui and ecolor sources selected by [the prototype lockfile](../../../../prototypes/first-light/Cargo.lock). Supplying data already multiplied to an input that expects straight alpha can darken edges. Confirm it against the actual decoder.

[Bevy’s atlas layout API](https://docs.rs/bevy/latest/bevy/prelude/struct.TextureAtlasLayout.html) describes grid spacing. [GPU Gems on tile sampling](https://developer.nvidia.com/gpugems/gpugems2/part-ii-shading-lighting-and-shadows/chapter-12-tile-based-texture-mapping) explains the boundary problem and discusses alternatives to padding. Empty spacing, extruded edge texels and correctly generated lower resolutions have different effects. Only pursue this branch if the failing asset is packed. If replacing a neighbor changes a fringe, identify which sample footprint crossed the boundary.

[Bevy’s slice model](https://docs.rs/bevy/latest/bevy/ui/prelude/struct.TextureSlicer.html) separates corners, edges and center. If corners change only on very small panels, inspect minimum size and corner scaling before redrawing. Online examples may describe a different Bevy release. Confirm the active implementation in the locked workspace.

## Diagnostic pairs

- The same portrait is sharp alone but shows its neighbor’s color in a grid. Hold transforms still while replacing just the neighbor. A static halo in both renders weakens the packing diagnosis.
- Corners wobble during a smooth pan at fixed scale. Compare snapped and fractional coordinates, then check artwork-to-hit-target alignment. A visually clean rounded position can still produce an invisible clickable strip.
- A faint outline follows every single sprite over white. Inspect the straight input, stored pixel and final source-over calculation before changing any asset.

## Test this specialist

[WebGPU Fundamentals’ mip-level demonstration](https://webgpufundamentals.org/webgpu/lessons/webgpu-textures.html) makes it possible to separate the level selected from the actual texels stored in that level. Use the same distinction for the active renderer when it generates mipmaps.

Seed separate diagnostic samples with contamination during downsampling and a clean mip chain sampled across a boundary. Inspect each level without filtering before changing the runtime sampler. Then fix the level, vary filtering and replace the neighboring tile. Score the earliest correctly identified divergent stage. Keep an unpacked image with a similar alpha halo as a control. A sampling fix cannot restore an already contaminated mip.
