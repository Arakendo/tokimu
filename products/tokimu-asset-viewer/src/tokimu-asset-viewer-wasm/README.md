# Tokimu Asset Viewer WASM Adapter

This product adapter binds a caller-owned browser canvas to Tokimu's existing
WebGPU renderer. Its MVP 1 surface presents a bounded Tokimu-owned triangle so
host composition, resize, multi-instance lifetime, and disposal can be proven
before source-format lowering is attached.

It owns no canonical model, importer semantics, target manifest, or host page.
The diagnostic triangle is presentation/lifecycle evidence, not an asset
preview.

The next MVP 1 refinement consumes the declared Tier 2 `gltf-corpus` adapter
for one bounded profile only: one static rigid-affine triangle-list GLB
primitive. Decode/profile failure occurs before ADR-0018 staging; successful
loads atomically replace the current set. This does not admit a canonical model
or general GLB presentation contract.

The parallel SVG profile uses the existing `ui-tools` provider and generic fill
tessellator. It admits bounded opaque fill-only, unstroked, unclipped records
and rejects unsupported paint or geometry before staging. Both adapters remain
Tier 2 dependencies rather than product-owned source semantics.
