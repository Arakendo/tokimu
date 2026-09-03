# Material Texture Study

## Status

Corpus-private MVP 0 semantic shadow. This crate is executable evidence for the
PBR and material texture campaign; it is not an engine material capability.

## Boundary

The study keeps these identities separate:

```text
decoded image content
    -> declared semantic texture use
    -> material observation
    -> primitive assignment
```

It also pins one direct-lit, metallic-roughness CPU calculation so later GPU
experiments have a named comparator. The calculation is a Tokimu corpus profile
inspired by common metallic-roughness practice. It is not normative glTF
conformance and is not a stable Tokimu PBR contract.

No renderer, WGPU, source importer, filesystem, asset-store, or product type is
used by this crate. Importers remain responsible for source defaults, packed
channels, UV selection, and provenance. Later preparation work may translate
those facts into these temporary observations.

## Pinned CPU Reference

`direct_light_reference` uses:

- linear sRGB with D65 primaries as its working space;
- a unitless white directional light with intensity `1`;
- dielectric F0 of `0.04` (the equivalent IOR is not inferred or exposed);
- Schlick Fresnel;
- GGX/Trowbridge-Reitz normal distribution;
- direct-light Schlick-GGX masking for view and light terms;
- perceptual roughness clamped to `0.045`, then squared for alpha;
- Lambert diffuse reduced by both Fresnel and metallic response;
- denominator guard `1e-6`;
- no exposure, tone mapping, output transfer, environment light, shadows, AO,
  or multiple scattering compensation.

The returned values are linear working-space values and may exceed `1`. Tests
compare this calculation numerically; reference images remain a separate
evidence class.

## Non-Goals

- A `PbrMaterial`, canonical material, asset graph, or renderer binding.
- Image decoding or GPU upload.
- Normal-map, AO, emissive, alpha, IBL, height, displacement, or SSS execution.
- Source-faithful glTF or FBX presentation.
- Physical light units or a universal BRDF.

