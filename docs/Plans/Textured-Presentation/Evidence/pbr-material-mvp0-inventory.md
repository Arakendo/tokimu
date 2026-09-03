# PBR/Material MVP 0 Inventory And Semantic Shadow

| Field | Value |
| --- | --- |
| Status | MVP 0 semantic-shadow slice complete |
| Date | 2026-09-02 |
| Authority | Corpus-private evidence; no renderer, asset, light, or material contract |
| Implementation | `corpus/lib/material-texture-study` |
| Fixture record | `corpus/lib/material-texture-study/fixture-manifest.md` |

## Existing Evidence Inventory

| Boundary | Existing evidence | Limitation retained |
| --- | --- | --- |
| glTF source | `SimpleMaterial` retains explicit base-colour, metallic, and roughness factors plus primitive assignment. `BoxTextured` retains material/texture/image/sampler relationships. `Box With Spaces` retains base-colour, metallic/roughness, and normal-texture references. | These are importer-owned source facts. No BRDF, image decode, packed-channel resolution, normal-map evaluation, or renderer material follows automatically. |
| FBX source | `fbx-corpus` retains source materials, named properties, texture/layered-texture connections, and polygon material-slot assignments. | FBX shading models, property translation, colour space, texture slot meaning, and equivalence with glTF remain unresolved. It supplies identity/relationship pressure, not an MVP 0 factor translation. |
| Raster-image preparation | PNG/JPEG/BMP converge on normalized decoded images. `TextureUse` distinguishes `ColorSrgb` from `LinearData`. | The shared preparation helper still rejects `LinearData`; AR-0006 remains open. |
| Renderer texture execution | `Rgba8TextureDescriptor` distinguishes linear and sRGB allocation. ADR-0012 admits supplied UVs and bounded sampler intent. `hello-texture-color-space` uses identical bytes under distinct renderer interpretations. | No provider-neutral material texture-use requirement, normal map, AO, mip, HDR, or PBR binding is admitted. |
| Lighting | AR-0038 has a feature-gated direction-only light binding and CPU comparison evidence. | Stable light direction, colour, intensity, physical units, multiple lights, shadows, and source-light interpretation remain unadmitted. |
| Product | Asset Viewer has real GLB/FBX inspection pressure and explicitly labels incomplete material presentation. | The product is parked until maintainer reopening and is not an MVP 0 implementation target. |

## Fixture Selection

Seven pinned Khronos source files now cover explicit factors, base-colour
relationships, embedded/external image relationships, and retained future
normal/metallic-roughness map pressure. Their sizes and SHA-256 values are in
the fixture manifest.

The executable source-pressure tests deliberately translate only the three
finite `SimpleMaterial` factor fields into the semantic shadow. `Box With
Spaces` is decoded only to prove that the future data-map relationships remain
available. It does not authorize channel conventions or shader execution.

No AO source file is pinned in the selected checkout. The upstream inventory's
model name is discovery evidence, not a fixture. AO selection therefore remains
an explicit MVP 3C item rather than a reason to fetch or fabricate data during
MVP 0.

## Corpus-Private Observation

The new shadow distinguishes:

```text
one decoded image-content identity
    -> colour texture-use identity
    -> linear/data texture-use identity

material identity
    -> zero or more texture-use identities

primitive identity
    -> material assignment
```

One deterministic two-pixel RGBA8 record is referenced by both colour and data
uses. The content fingerprint stays shared while interpretation, channel, UV
set, and semantic-use identity remain distinct. Two primitives reuse one
material, while a third uses a second material. Collection order is excluded
from the semantic fingerprint.

Imported provenance must be repository-relative. Machine-specific and parent-
relative paths reject. Generated provenance is retained as corpus evidence;
painted, packed, and baked labels exist only as non-stable observation values
for later falsification.

Candidate preparation validates the entire observation before commit. A
missing texture input rejects the candidate and leaves the prior revision and
fingerprint unchanged. This is a corpus semantic shadow, not renderer resource
or persistence transaction authority.

## Pinned Direct-Light Reference

The exact profile is documented in the study `DESIGN.md`. It uses linear sRGB
D65, unitless white light at intensity one, dielectric F0 `0.04`, Schlick
Fresnel, GGX/Trowbridge-Reitz distribution, direct-light Schlick-GGX masking,
minimum perceptual roughness `0.045`, Lambert diffuse with metallic/Fresnel
energy reduction, and denominator guard `1e-6`.

There is no exposure, tone map, output transfer, environment contribution,
shadow, AO, or physical light unit. The profile is glTF-inspired corpus math,
not normative glTF conformance or Tokimu's permanent PBR model.

The pinned non-normal-incidence dielectric sample is:

```text
base colour = [0.8, 0.25, 0.1]
metallic = 0
roughness = 0.5
light direction = normalize([0.3, 0.8, 0.5])
view direction = [0, 0, 1]
normal = [0, 0, 1]
direct linear result = [0.12526694, 0.040383454, 0.017233413]
unlit control = [0.8, 0.25, 0.1]
numeric tolerance = 1e-7 per channel for this CPU implementation
```

Smooth/rough and dielectric/metal controls produce independently different
results. Boundary factors, facing/tilted normals, ordinary/grazing/back-facing
light directions, and view direction are exercised independently.
Non-finite/out-of-range factors and invalid directions reject before
calculation. Light colour and intensity are deliberately absent as candidate
inputs: this profile fixes them to unitless white and one.

## Validation

Completed:

- `cargo test -p material-texture-study` — 13 passed;
- `cargo clippy -p material-texture-study --all-targets -- -D warnings` — passed;
- `cargo check -p material-texture-study --target wasm32-unknown-unknown` — passed;
- `cargo test --workspace` — passed;
- `cargo fmt --all` — applied; and
- `git diff --check` — passed.

The build emitted only filesystem incremental-cache hard-link fallback warnings
while compiling on the current Windows volume. Those warnings did not alter
test or Clippy results.

The full-workspace strict Clippy command reached an unrelated existing failure:
`hello-doom-visibility-conformance` triggers `clippy::large-enum-variant` for
`OrderedAuthorityResolution` in `relational_classifier.rs`. The material study
passes the same strict Clippy settings; this slice did not alter the DOOM type
to make an unrelated validation gate green.

## Findings And Next Gate

MVP 0 demonstrates that the repository can preserve material relationships,
same-content/different-use texture meaning, working colour-space declaration,
path-independent semantic fingerprints, atomic candidate validation, and one
fully named CPU calculation without a renderer or canonical model contract.

MVP 1 must not start its provider slice until AR-0038 either admits the needed
direction input or explicitly retains the light as a feature-gated corpus
experiment. Light colour and intensity remain fixed constants. Any need for a
stable material binding, canonical assignment identity, scene lighting, or a
broader public API is an architectural pause.

### MVP 1 provider-gate finding

Repository inspection after the CPU slices found that:

- `MaterialDefinition` and `MaterialParameterValue` can describe finite named
  float/vector parameters and `ShaderModuleDefinition` can validate semantic
  material binding declarations;
- provider execution still lowers through `Material`, whose WGPU binding owns
  only base colour and one optional texture/sampler;
- `PipelineKind::LitColor3d` consumes that fixed material binding and the
  feature-gated AR-0038 directional-light group;
- `PipelineKind::CustomWgsl2d` is the only caller-authored WGSL execution path
  and explicitly selects 2D pipeline meaning, despite the backend's common
  vertex layout; and
- the WGPU provider does not currently realize arbitrary
  `MaterialDefinition` values as shader-visible buffers.

A live MVP 1 prototype therefore cannot be implemented honestly through the
existing contract. The available choices would select architecture:

1. add a narrow built-in metallic/roughness material binding and pipeline;
2. make the typed material-parameter model executable through a bounded 3D
   shader path; or
3. create a corpus-private WGPU path that bypasses renderer authority.

Alternative 3 is rejected as a workaround because it would provide weaker
evidence and evade the structural renderer boundary. Alternatives 1 and 2
change stable/public provider-neutral meaning and require review. No provider
implementation was started. The decision is now owned by
[AR-0040](../../../Architectural%20Reviews/AR-0040-three-dimensional-material-parameter-execution.md).
