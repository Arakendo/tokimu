# PBR And Material Texture Presentation Corpus

## Status

Active / incubating. MVP 0 and MVP 1 CPU Slices 0-1 completed on 2026-09-02.
AR-0040 Cycle 3 completed the feature-gated fixed-factor provider path and
native execution; live browser closure and CPU/pixel comparison remain open in
[AR-0040](../../Architectural%20Reviews/AR-0040-three-dimensional-material-parameter-execution.md).
Later MVPs are independently gated and do not inherit admission merely because
an earlier material feature succeeds.

This is a corpus campaign, not an implementation commitment to a universal
`PbrMaterial`, a material graph, or source-faithful glTF/FBX presentation.

## Purpose

Tokimu now retains useful glTF and FBX material evidence and already owns a
narrow renderer contract for supplied UVs, point/linear sampling, and
clamp/repeat addressing. Its built-in lit path can present finite normals, and
AR-0038 contains an experimental explicit directional-light input. Those facts
are enough to begin a material-texture study, but they do not yet establish a
physically based material contract.

This campaign will determine, one independently reviewable meaning at a time,
whether Tokimu needs provider-neutral presentation inputs for:

- base colour and opacity;
- metallic and roughness response;
- colour versus linear/data texture interpretation;
- tangent-space normal maps;
- ambient-occlusion maps;
- emissive presentation;
- height, bump, parallax, and displacement inputs;
- image-based lighting and environment maps; and
- advanced surface and volume effects, including transmission and subsurface
  scattering.

The campaign deliberately separates what is useful now from expensive or
semantically unsettled later work. A later MVP starts only when its start gate
is satisfied.

## Immediate Need Versus Later Study

| Horizon | Needed capability | Reason |
| --- | --- | --- |
| Now | Explicit colour/data interpretation and a CPU material reference | Prevents sRGB colour, linear scalar data, and packed channels from being treated as interchangeable bytes. |
| Now | Minimal direct-lit base-colour, metallic, and roughness factors | Exercises material facts already retained by the glTF corpus without requiring environment lighting or a general material system. |
| Near | Base-colour texture multiplied by its factor | Reuses ADR-0012 and provides the smallest useful textured material presentation. |
| Near | Metallic/roughness, normal, and AO data maps | Tests the missing linear/data-image path called out by AR-0006. Each map has different channel and geometry requirements and is admitted separately. |
| Later | Emissive, categorical cutout, sidedness, and continuous transparency | Emissive is a material term; cutout already has ADR-0013; blending and ordering remain independently gated. |
| Later | Mips, anisotropy, HDR, environment lighting, and image-based lighting | Requires new sampling, preprocessing, precision, and lighting ownership evidence. |
| Later | Height, bump, parallax, tessellation, and displacement | These alter shading, apparent depth, geometry, bounds, or topology in materially different ways. |
| Much later | Clearcoat, sheen, anisotropy, iridescence, transmission, volume, and subsurface scattering | These add lobes, light transport, thickness, multi-pass, or volume semantics that the current renderer has not earned. |

## Governing Boundaries

- ADR-0012 owns only supplied mesh UVs and the admitted point/linear and
  clamp/repeat sampler vocabulary. It explicitly does not admit normal maps,
  mipmaps, anisotropy, or a material graph.
- ADR-0013 owns caller-declared categorical cutout. It does not admit general
  transparency, PBR, or automatic interpretation of source alpha.
- AR-0006 keeps encoded formats, provider-neutral image meaning, presentation
  requirements, and renderer resources distinct. Its missing linear/data
  texture evidence is a direct input to this campaign.
- AR-0038 keeps inspection-light policy distinct from camera, object transform,
  source lights, and general scene lighting. Its direction-only binding remains
  experimental until that review reaches admission.
- AR-0040 owns the active question of how bounded material parameters may
  become shader-visible for 3D presentation. It admits no provider path yet.
- AR-0011 does not admit a canonical model or material artifact. glTF and FBX
  may supply independent corpus pressure, but neither format owns the shared
  presentation vocabulary.
- Whole-set and in-set resource authority remain governed by ADR-0018 and
  ADR-0019. This plan does not add a backend escape hatch or general mutable
  material/resource API.

The ownership direction under study is:

```text
encoded source + importer-owned material facts
        -> caller-resolved presentation requirement
        -> corpus-private material calculation
        -> provider-neutral renderer inputs, if admitted
        -> native or browser provider execution
```

Source-format extensions, packed-channel conventions, unit conversions, UV-set
selection, tangent generation, and default resolution remain importer or
preparation concerns. WGSL bindings, WGPU textures, samplers, buffers, and
pipeline layouts remain provider mechanisms.

## Evidence Rules

Every executable profile must retain four distinct observations:

1. source facts and pinned provenance;
2. resolved/prepared material inputs, including colour space and channel use;
3. CPU semantic-reference output or structural calculation evidence; and
4. provider execution evidence from native and browser targets.

A screenshot is visual evidence, not proof of source fidelity or
cross-platform pixel identity. A decoded texture is not proof that it was
sampled with the right colour interpretation. Equal-looking output is not
permission to collapse source, prepared, renderer, and provider identities.

At least one procedural first-party case must accompany source-format cases.
Stable admission requires two independent callers or producers asking for the
same smallest provider-neutral meaning.

## Reusable Slice Pattern

Each MVP repeats the applicable parts of this slice sequence:

### Slice 0: Freeze Scope And Sources

- pin fixtures, specifications, generator versions, licenses, hashes, and
  intended observations;
- record the pre-change behavior and unsupported cases;
- define resource ceilings and the exact feature combinations in scope; and
- name source facts that must not cross into shared renderer APIs.

### Slice 1: Semantic Shadow

- resolve source facts into corpus-private, provider-neutral values;
- compute a deterministic CPU reference or structural fingerprint;
- test defaults, invalid ranges, non-finite inputs, channel selection, and
  failure attribution; and
- avoid GPU types and stable public API changes.

### Slice 2: Provider Prototype

- implement only the feature-gated or corpus-private renderer/provider seam
  needed by the shadow;
- preserve existing unlit, lit-colour, textured, and cutout callers;
- reject incompatible inputs before provider lookup or allocation; and
- prove failed preparation leaves the prior committed presentation valid.

### Slice 3: Native Execution

- execute through native WGPU with adapter, pipeline, resource, and presented
  result observations;
- compare bounded CPU and provider calculations where practical;
- record first-use, warm-use, allocation, and update measurements as
  observations rather than universal budgets; and
- retain negative and device/provider failure evidence.

### Slice 4: Browser/WASM Execution

- compile and execute the same semantic profile through browser WebGPU;
- retain readiness, adapter/device, resource-limit, and first-present states;
- use an observer outside the browser failure domain for terminal conformance
  claims required by ADR-0017; and
- do not call WASM compilation or shader compilation a presented-frame proof.

### Slice 5: Independent Caller And Admission Review

- exercise a second caller or producer without source-format vocabulary in the
  renderer seam;
- compare native/browser results at the promised semantic level;
- update the controlling AR and, only if stable admission is earned, add or
  revise an ADR and the SDD; and
- explicitly park rejected or uneconomic features without widening the API.

## MVP 0: Material Evidence And Colour/Data Baseline

**Semantic-shadow slice completed on 2026-09-02.** This MVP is threadless,
renderer-neutral, and did not require a new AR. Evidence is retained in
[the MVP 0 inventory](Evidence/pbr-material-mvp0-inventory.md).

### Deliverables

- [x] Inventory current glTF, FBX, raster-image, textured-box, lighting, and
  Asset Viewer material evidence without claiming full corpus coverage.
- [x] Pin a small fixture matrix containing:
  - a procedural constant-factor swatch;
  - one base-colour texture witness;
  - one metallic/roughness texture witness;
  - one tangent-space normal-map witness;
  - one AO witness when an authoritative source is available; and
  - explicit malformed/range/channel negative cases.
- [x] Record which inputs are colour (`sRGB` interpretation) and which are
  linear/data; never infer this solely from PNG/JPEG/container identity.
- [x] Pin the working linear colour space and primaries separately from input
  transfer functions and final output transfer/tone policy.
- [x] Add one same-content witness in which identical decoded image bytes are
  requested once as colour and once as linear/data, proving that image identity
  does not determine texture-use interpretation.
- [x] Define a corpus-private material observation with explicit factors,
  texture-use intent, UV-set identity, channel mapping, and provenance.
- [x] Keep corpus-private material identity, primitive assignment, decoded
  image identity, semantic texture-use identity, and provider realization
  identity distinguishable. Exercise material reuse and one image reused by
  more than one semantic texture use without promoting shared asset vocabulary.
- [x] Retain whether a texture input is imported, generated, painted, packed,
  or baked as corpus provenance only; do not admit those labels as stable
  texture classes.
- [x] Add a deterministic CPU reference for a minimal direct-lit
  metallic-roughness calculation. Pin the selected equations, constants,
  coordinate spaces, clamping, and output transfer; do not label an
  approximation as normative glTF conformance.
- [x] Add an unlit control that uses the same resolved base colour so lighting
  defects can be distinguished from colour/preparation defects.
- [x] Record unsupported source terms without dropping them or pretending that
  the MVP consumes them.

### Acceptance Criteria

- [x] Colour and data inputs with identical bytes produce distinct declared
  preparation observations.
- [x] Invalid and non-finite factors fail at semantic preparation without GPU
  allocation.
- [x] Reordering source records or changing machine paths does not alter the
  semantic fingerprint.
- [x] The same decoded image content can produce distinct colour and data-use
  observations without duplicating or changing its content identity.
- [x] No `PbrMaterial`, material graph, renderer binding, or source-format type
  is admitted.

### Parking Criteria

Park after the CPU/reference evidence if the source profiles cannot agree on a
smaller shared meaning than source-retained material facts. That is a valid
result.

## MVP 1: Minimal Direct-Lit Metallic-Roughness Factors

This is the first rendering MVP and the smallest feature useful to current GLB
and FBX corpus work.

**CPU Slices 0-1 completed on 2026-09-02.** AR-0040 Cycle 2 authorizes the
feature-gated provider prototype; no stable API is admitted.

### Start Gate

- MVP 0 is complete.
- Light direction and coordinate space are explicit. AR-0038 either admits a
  narrow direction input or this remains a clearly feature-gated corpus
  experiment.
- The profile fixes one direct directional light, finite normals, output
  transfer/tone policy, and the exact metallic-roughness calculation.
- The reference ledger explicitly selects dielectric F0 or IOR assumption,
  Fresnel approximation, normal-distribution function, geometry/masking term,
  roughness remapping, energy-conservation rule, denominator guards, and
  numeric comparison tolerances.
- Light colour and intensity are fixed experiment constants unless independent
  evidence first earns them as presentation inputs. The ledger states whether
  intensity is unitless or has physical units; MVP 1 must not imply units that
  it does not model.
- If implementation requires a stable public binding-layout change, new light
  lifecycle authority, scene-light ownership, or a broad material type, stop
  and update/open the appropriate AR before coding.

### Slices And Deliverables

- [x] Slice 0: select constant-factor dielectric, rough metal, smooth metal,
  mixed-factor, unlit, and malformed controls.
- [x] Slice 1: compare CPU results across representative normals, light/view
  directions, and boundary factor values.
- [x] Slice 2: prototype base-colour factor plus metallic and roughness factors
  in a corpus-private provider path with no texture inputs.
- [ ] Slice 3: retain native structural, visual, failure-preservation, and
  bounded timing evidence.
  - [x] Native structural execution and provider diagnostics.
  - [x] Failed successor preserves the committed resource set.
  - [x] Bounded local call-timing ledger, explicitly not a performance proof.
  - [ ] Retained visual observation.
- [ ] Slice 4: retain equivalent browser/WASM evidence and externally observed
  terminal closure.
  - [x] Browser/WASM caller, build, and generated glue.
  - [ ] Live WebGPU execution and external ADR-0017 terminal observation.
- [ ] Slice 5: exercise one importer-produced material and one procedural
  caller before reviewing the smallest shared contract.
  - [x] Procedural and pinned glTF factors both enter the native committed set.
  - [ ] Provider output comparison to the CPU reference within a declared
    tolerance.
- [ ] Exercise at least two primitive assignments, material reuse, and one
  required-input failure. A candidate commits as one material presentation or
  leaves the entire prior committed material authoritative; individual inputs
  must not become partially visible.

### Acceptance Criteria

- [ ] Metallic and roughness changes are independently observable and match the
  bounded CPU reference within a declared tolerance.
- [ ] Camera, light, geometry, normal, and material responsibilities remain
  distinguishable.
- [ ] No environment lighting, shadows, imported lights, textures, or general
  material graph is implied.

## MVP 2: Base-Colour Texture

### Start Gate

- MVP 1 has a reproducible direct-light baseline.
- ADR-0012 UV and sampler contracts are sufficient for the selected cases.
- Base-colour image interpretation and factor multiplication are explicit.
- Mip and anisotropy requirements are absent or explicitly rejected.

### Slices And Deliverables

- [ ] Slice 0: pin procedural orientation/checker cases plus one independent
  imported base-colour texture case.
- [ ] Slice 1: resolve sRGB sampling, linear calculation, alpha exclusion, UV
  set, transform, sampler intent, and factor multiplication.
- [ ] Slice 2: add only the base-colour sampled input to the MVP 1 prototype.
- [ ] Slices 3-4: compare native and browser output, failure containment, and
  resource observations.
- [ ] Slice 5: determine whether the existing texture/material seam suffices or
  a narrower reviewed binding is needed.

### Acceptance Criteria

- [ ] The same texture bytes declared as colour versus data do not silently
  share interpretation.
- [ ] Missing UVs, unsupported UV sets/transforms, and incompatible texture
  preparation reject explicitly.
- [ ] Texture failure preserves the last committed material presentation.

## MVP 3: Linear/Data Material Maps

This MVP contains three separately admitted slices. Passing one does not admit
the others.

### Start Gate

- AR-0006 has been updated with MVP 0-2 evidence and authorizes a bounded
  linear/data texture experiment.
- Provider-neutral intent distinguishes colour from linear/data before backend
  allocation.
- Channel selection, UV set, scale/strength, defaults, and malformed behavior
  are explicit for the selected map.

### MVP 3A: Metallic-Roughness Map

- [ ] Pin separate-channel procedural inputs and an imported packed-map witness.
- [ ] Resolve source packing during preparation; shader/provider APIs must not
  acquire glTF channel names.
- [ ] Prove scalar factor multiplication and unused-channel independence.
- [ ] Run reusable Slices 0-5 on native and browser.

### MVP 3B: Tangent-Space Normal Map

- [ ] Pin flat, axis-tilted, handedness, seam, mirrored-UV, and invalid-vector
  fixtures.
- [ ] Define ownership of supplied tangents, tangent handedness, normal matrix,
  map scale, normalization, and fallback when tangents are absent.
- [ ] Pin the tangent-space channel convention: RGB-to-signed remap, positive-
  or negative-Y convention, supplied versus reconstructed Z, scale application,
  and rejection or recovery policy for zero/non-finite vectors.
- [ ] Do not silently generate tangents until a deterministic preparation
  policy is reviewed.
- [ ] Compare CPU tangent-basis transforms with native and browser execution.
- [ ] Include two primitives that share geometry or image content but select
  different UV/material requirements, plus mirrored-UV and seam controls.

Start gate addition: if a stable tangent stream, normal-matrix contract, or
general 3D instance transform is required, pause for architectural review.

### MVP 3C: Ambient-Occlusion Map

- [ ] Pin white/no-occlusion, black/full-effect, gradient, alternate UV-set,
  packed-channel, and malformed cases.
- [ ] State that AO modulates only the selected indirect/ambient approximation;
  it must not darken direct lighting merely because that is easy in a shader.
- [ ] Resolve source channel and strength before the renderer boundary.
- [ ] Run native/browser evidence with and without an indirect-light term.

Start gate addition: the MVP 1 light model must contain an independently named
ambient/indirect term. If it has only direct lighting, AO stays retained but
unexecuted rather than acquiring fabricated meaning.

### MVP 3 Acceptance Criteria

- [ ] Each map can be enabled, omitted, and made invalid independently.
- [ ] Data maps bypass sRGB colour decoding by declared intent.
- [ ] Packed source layout is preparation evidence, not renderer vocabulary.
- [ ] Provider/resource ceilings and failed-successor preservation are proven.

## MVP 4: Emissive, Coverage, Sidedness, And Transparency

### Start Gate

- Earlier MVPs provide a stable opaque baseline.
- Emissive output transfer and exposure are fixed for the experiment.
- Categorical cutout uses ADR-0013 exactly.
- Continuous blending, sorting, depth-write policy, and two-sided normal
  behavior require their own evidence and review before execution.
- Straight versus premultiplied alpha is a declared preparation/presentation
  policy for any future blended slice; encoded alpha bytes do not choose it.

### Slices And Deliverables

- [ ] 4A: emissive factor and texture, including black/no-emission and bounded
  high-value cases.
- [ ] 4B: categorical cutout composed with the material profile without
  changing ADR-0013 semantics.
- [ ] 4C: single- and double-sided rasterization plus back-face normal policy.
- [ ] 4D: continuous transparency only after AR-0023 selects ordering and depth
  authority; otherwise retain it as unsupported source evidence.
- [ ] For every admitted slice, run the reusable native/browser/failure and
  independent-caller gates.

This MVP does not bundle alpha, culling, and PBR into one enum.

## MVP 5: Mips, HDR, And Environment Lighting

### Start Gate

- Real fixtures require minification quality or environment-driven response.
- Mip source/generation, filter selection, level-of-detail behavior, HDR
  precision, cube/equirectangular mapping, and preprocessing ownership are
  reviewed.
- A new or updated AR selects whether irradiance, specular prefiltering, and a
  BRDF lookup are prepared assets, presentation requirements, or provider
  mechanisms.

### Slices And Deliverables

- [ ] 5A: explicit mip-chain requirement and deterministic preparation
  evidence; anisotropy remains separate.
- [ ] 5B: higher-precision/HDR decoded and prepared image witness.
- [ ] 5C: diffuse environment response.
- [ ] 5D: specular environment response with roughness-dependent levels.
- [ ] 5E: browser/native resource, preprocessing, and performance evidence.

### Parking Criteria

Park if the selected workload is slower, larger, or less predictable than the
inspection/product need justifies. Performance evidence may conclude that a
feature does not yet pay for itself.

## MVP 6: Height, Bump, Parallax, And Displacement

These terms must not be treated as aliases:

| Technique | Changes | Does not automatically change |
| --- | --- | --- |
| Bump/height-derived normal | Shading normal | silhouette, depth, bounds, topology |
| Parallax mapping | Sample coordinate/apparent surface depth | mesh topology and true silhouette |
| Vertex displacement | Vertex position, normals, bounds | topology unless explicitly tessellated |
| Tessellation/displacement | Geometry density and position | source topology identity |

### Start Gate

- One real consumer identifies which row it needs and supplies meaningful scale
  and unit semantics.
- Height interpretation, zero/reference level, units, channel, UV set, and
  filtering are explicit.
- Any geometry-changing technique has reviewed ownership for rebuilt normals,
  bounds/culling, prepared-geometry identity, picking, shadows, and failure
  containment.
- A new AR is required before a geometry-changing displacement contract enters
  stable renderer or asset APIs.

### Slices And Deliverables

- [ ] 6A: retain height data and CPU sampling evidence without rendering.
- [ ] 6B: study height-derived normals as a shading-only operation.
- [ ] 6C: study parallax with grazing-angle and boundary controls.
- [ ] 6D: study true displacement only after geometry ownership is selected.
- [ ] Run native/browser comparison and explicit unsupported/fallback cases for
  each technique independently.

## MVP 7: Additional Surface Lobes And Transmission

Candidate slices are clearcoat, sheen, specular/IOR, anisotropy, iridescence,
transmission, and volume/attenuation. Each is a separate slice, not a field
added pre-emptively to a universal material record.

### Start Gate

- A pinned source witness and an independent caller need the same semantic.
- Its coordinate, unit, energy, layer-composition, texture-channel, and absence
  behavior are defined.
- Transmission/volume work has reviewed background sampling, ordering, depth,
  thickness, refraction, and offscreen-render ownership.
- Browser/native providers can expose the required limits and failure states.

### Deliverables

- [ ] Create one mini-matrix and CPU reference per selected lobe.
- [ ] Compare the lobe in isolation before composing it with previous MVPs.
- [ ] Measure shader/resource amplification and reject unbounded variant growth.
- [ ] Admit only lobes with independent evidence; retain all others as source
  observations.

## MVP 8: Subsurface Scattering

Subsurface scattering is intentionally last. A colour tint or wrapped diffuse
term must not be called SSS merely because it makes skin look softer.

### Start Gate

- A real product/corpus caller requires light transport beneath a surface.
- The review selects a bounded technique: for example screen-space diffusion,
  thickness-based transmission, a profile-based approximation, or another
  explicitly named method.
- Required inputs such as thickness, profile/radius, scale/units, masks,
  transmission colour, and light interaction are owned and validated.
- Multi-pass targets, temporary resources, ordering, transparency, shadows,
  capture behavior, and performance budgets have an architectural owner.
- A dedicated AR is required before implementation beyond a CPU/corpus shadow.

### Slices And Deliverables

- [ ] 8A: source/authoring evidence and technique comparison with falsifiers.
- [ ] 8B: CPU or offline semantic shadow under fixed lights and thickness.
- [ ] 8C: corpus-private single-provider prototype with bounded buffers/passes.
- [ ] 8D: native execution and failure/resource pressure.
- [ ] 8E: browser execution and externally observed terminal closure.
- [ ] 8F: independent caller and admission review.

### Acceptance Criteria

- [ ] The result is named as the demonstrated approximation, not universal SSS.
- [ ] Missing thickness/profile data never triggers an undisclosed visual
  fallback.
- [ ] Capture, viewport, and diagnostics agree about completeness.
- [ ] Failure leaves the last committed presentation intact.

## Platform And Deployment Matrix

| Layer | Required evidence |
| --- | --- |
| CPU/headless | Deterministic resolved inputs, reference calculations, fingerprints, and typed failures. |
| Native WGPU | Adapter/device, resource and pipeline observations, presented result, failure containment, and bounded timing. |
| Browser WebGPU/WASM | Same semantic profile, explicit readiness/present, device and limit observations, and ADR-0017 terminal closure. |
| Asset Viewer | Only after the maintainer reopens the parked product; use partial/unavailable warnings and package APIs without making the product the semantic owner. |
| Package/deployment | Only for admitted product features; verify shipped WASM closure, notices, no protected corpus payloads, and clean-install behavior. |

Exact pixel equality across GPUs or browsers is not a default requirement.
Semantic parameter propagation, bounded numerical comparisons, structural
manifests, and deliberately selected visual discriminators are the primary
evidence. Any stronger image-comparison tolerance must be documented per MVP.
CPU numeric tolerances, visual discriminator cases, and third-party reference
images are separate evidence classes. A Khronos or other upstream reference
render must retain its provenance and must not silently become Tokimu's pixel
golden.

## Cross-Cutting Negative Matrix

Every applicable MVP must exercise:

- missing, wrong-sized, non-finite, and out-of-range values;
- colour/data interpretation mismatch;
- working-space/primary mismatch and output-transfer confusion;
- unsupported texture channel, UV set, transform, or sampler need;
- incompatible mesh streams or absent tangent basis;
- material/primitive assignment mismatch, missing required input, and atomic
  preservation of the prior complete material presentation;
- texture transforms, UV-origin conventions, and vertex-colour composition
  when a selected MVP first needs them;
- normal/tangent validity after skinning or morph preparation when a deformed
  witness first enters the campaign;
- resource-ceiling rejection before provider allocation;
- failed replacement preserving the previous committed result;
- stale/foreign set identity rejection before resource lookup;
- browser unavailable, device loss, and unexplained termination; and
- a source term retained but deliberately not presented.

## Architectural Stop Conditions

Return for review before continuing when evidence requires:

- a stable/public material or light contract change;
- a general texture-requirement, shader-graph, material-graph, or variant
  system;
- new asset/model identity or cross-format canonical material vocabulary;
- renderer-owned source defaults, channel conventions, or format extensions;
- mip, HDR, environment, transparency-ordering, shadow, or multipass ownership;
- geometry-changing displacement, bounds, picking, or prepared-identity rules;
- resource update authority beyond ADR-0018/ADR-0019;
- material performance or shader-variant growth that changes an accepted
  budget; or
- a native/browser semantic contradiction or unresolved provenance/licensing
  issue.

Ordinary importer defects, missing local diagnostics, test gaps, and
corpus-private implementation details may be repaired inside the active MVP.

## Campaign Acceptance And Closure

Each MVP is independently complete or parkable. The campaign may successfully
end with only a bounded metallic-roughness subset admitted. Completion never
requires implementing every feature listed here.

For any stable admission:

- the smallest semantic has two independent callers/producers;
- source, preparation, presentation, and provider ownership remain distinct;
- native and browser evidence exists at the promised level;
- failures are explicit and preserve prior committed authority;
- public API is no broader than the demonstrated cases;
- the SDD and controlling ADR/AR are updated; and
- non-decisions and reopening triggers are recorded.

If those conditions are not met, retain the corpus evidence and park the MVP
without promoting its local vocabulary.

## Current Next Actions

1. Run the prepared `hello-material-factors-web` witness in a browser and close
   its terminal result with an observer outside the page/GPU failure domain.
2. Retain native and browser visual observations plus bounded timing data.
3. Define and execute the smallest honest provider-output comparison to the CPU
   reference before reassessing Alternatives A and B in AR-0040.

## References

- [ADR-0012: Supplied Mesh Texture Coordinates And Sampling Policy](../../ADR/ADR-0012-supplied-mesh-texture-coordinates-and-sampling-policy.md)
- [ADR-0013: Caller-Declared Categorical Cutout Surfaces](../../ADR/ADR-0013-caller-declared-categorical-cutout-surfaces.md)
- [AR-0006: Raster Image Requirement Pipeline](../../Architectural%20Reviews/AR-0006-raster-image-requirement-pipeline.md)
- [AR-0011: Tosumu-Backed `.tasset` Canonical Asset Output](../../Architectural%20Reviews/AR-0011-tosumu-backed-tasset-canonical-asset-output.md)
- [AR-0023: Textured Surface Alpha And Depth Policy](../../Architectural%20Reviews/AR-0023-textured-surface-alpha-and-depth-policy.md)
- [AR-0038: Directional Light And Viewer Orbit Ownership](../../Architectural%20Reviews/AR-0038-directional-light-and-viewer-orbit-ownership.md)
- [AR-0040: Three-Dimensional Material-Parameter Execution](../../Architectural%20Reviews/AR-0040-three-dimensional-material-parameter-execution.md)
- [Textured Box GLB And PNG Corpus](textured-box-glb-png-corpus.md)
- [Textured Surface Alpha-Policy Comparative Corpus](textured-surface-alpha-policy-comparative-corpus.md)
- [TypeScript Shader And Material Presentation Control](../Standalone/typescript-shader-material-presentation-control.md)
- [Embeddable WASM CAD Asset Viewer](../Asset-Viewer/embeddable-wasm-cad-asset-viewer.md)
- [Tokimu Software Design Document](../../Tokimu%20Software%20Design%20Document.md)
