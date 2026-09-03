# Hello Material Factors

This native corpus witness exercises AR-0040 Alternative C. Five procedural
materials carry only opaque linear base-colour, metallic, and perceptual
roughness factors through one feature-gated renderer binding and pipeline.

The materials, pipeline, mesh, camera, and commands stage and commit as one
ADR-0018 resource set. A deliberately incompatible successor candidate omits
the factors; validation rejects it and the prior set remains presentable.

This witness does not admit a stable PBR material, textures, maps, alpha,
emissive response, dynamic material updates, camera-position input, generic
parameter packing, or provider-independent pixel equivalence. The shader pins
a fixed +Z viewer direction and uses AR-0038's experimental world-directional
light.
