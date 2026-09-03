# AR-0040: Three-Dimensional Material-Parameter Execution

| Field | Value |
| --- | --- |
| Status | Incubating — Alternative C native evidence complete; browser pending |
| Opened | 2026-09-02 |
| Last reviewed | 2026-09-02 |
| Scope | Foundational presentation semantics and renderer capability/backend boundary |
| Trigger | The material-texture corpus can resolve and calculate bounded metallic/roughness inputs, but the WGPU provider cannot make those typed values visible to a 3D shader through an existing honest contract |
| Related ADRs | ADR-0001, ADR-0003, ADR-0012, ADR-0013, ADR-0018, ADR-0019 |
| Related evidence | PBR/material MVP 0 inventory, `material-texture-study`, AR-0006, AR-0011, AR-0038, TypeScript shader/material plan |
| Admission exception | None |

## Architectural Question

How may validated caller-resolved material parameters become shader-visible for
three-dimensional presentation without turning one metallic-roughness
experiment into a universal material graph, making source formats own renderer
vocabulary, or bypassing Tokimu's renderer authority?

This review does not ask which complete PBR model Tokimu should adopt. It asks
only for the smallest honest execution boundary needed to compare the already
proven CPU material calculation with native and browser providers.

## Context

The PBR/material corpus completed its renderer-neutral MVP 0 and the first two
CPU slices of MVP 1. The shadow distinguishes decoded image content, semantic
texture use, material identity, primitive assignment, provenance, and provider
realization. It also pins one explicitly limited, glTF-inspired direct-light
metallic-roughness calculation with fixed white unitless light.

Tokimu already contains two related but disconnected shapes:

- `MaterialDefinition`, `MaterialParameterDeclaration`, and
  `MaterialParameterValue` describe bounded, typed, provider-neutral material
  parameters; and
- the WGPU provider executes the older `Material` shape containing base colour,
  one optional texture, and one sampler.

`ShaderModuleDefinition` can validate that semantic shader bindings name
compatible material parameters, but the provider does not turn arbitrary
material-instance values into shader-visible resources. The only caller-authored
WGSL pipeline kind is `CustomWgsl2d`. Reusing it for a 3D material experiment
would contradict its declared meaning even though the backend currently uses a
common physical vertex layout.

AR-0038 supplies a feature-gated explicit directional-light binding, not a
material binding. Putting metallic or roughness into camera, light, base colour,
texture, or two-dimensional instance fields would disguise meaning rather than
exercise a valid seam.

## Trigger And Evidence

- Corpus implementation: `material-texture-study` has 13 passing tests and
  compiles for `wasm32-unknown-unknown` without renderer dependencies.
- CPU reference: metallic and roughness are independently observable across
  dielectric/metal, smooth/rough, boundary-factor, normal, light-direction,
  view-direction, and unlit controls.
- Source pressure: pinned Khronos `SimpleMaterial` supplies explicit finite
  factors and primitive assignment; `Box With Spaces` retains later
  base-colour, metallic/roughness, and normal-texture relationships.
- Identity pressure: two primitives reuse one material, one decoded image
  content has distinct colour and data uses, and invalid candidate preparation
  preserves the prior committed observation.
- Semantic model audit: `MaterialDefinition` already supports bounded named
  float/vector/color/texture/boolean parameters and validates shader
  compatibility.
- Provider audit: WGPU material allocation and binding still consume only the
  fixed execution `Material`; arbitrary `MaterialInstance` parameters are not
  uploaded or bound.
- Pipeline audit: built-in 3D kinds have fixed shaders and bindings;
  caller-authored WGSL is declared only as `CustomWgsl2d`.
- Existing light evidence: AR-0038's direction-only binding remains
  feature-gated and has not admitted general light colour, intensity, scene
  lights, shadows, or PBR.
- Independent pressure: a procedural CPU caller and glTF source caller agree on
  the three factor inputs. FBX retains material/property relationships but does
  not yet justify the same factor translation.
- Missing evidence: no honest provider prototype, native or browser frame,
  arbitrary-parameter WGPU binding, second source-format factor producer,
  material update lifecycle, or measured shader/binding amplification exists.

The full workspace test suite passed after the CPU work. Focused strict Clippy
passed. Full-workspace strict Clippy remains blocked by an unrelated existing
large-enum warning in the DOOM visibility corpus; this is not material evidence.

## Ownership Analysis

Applications, authoring tools, or source-preparation adapters own the resolved
material values they request. Importers own source defaults, property names,
extensions, packed channels, and translation diagnostics. A glTF or FBX term
must not become a renderer binding merely because the first witness used it.

`tokimu-render` may own a bounded provider-neutral declaration that states which
material values a shader requires, validates value/type/range compatibility,
and associates a fully prepared material instance with a draw. It may also own
the atomic boundary at which an execution-ready material candidate becomes
current, if later evidence requires updates.

The backend owns uniform/storage buffers, alignment, bind-group layouts, shader
modules, upload mechanics, caches, and platform limits. Backend layout choices
must not become authoring or importer vocabulary.

The shader owns how declared inputs participate in its calculation. It does not
own asset acquisition, encoded image interpretation, source-format defaults, or
application material identity.

This work does not belong to `tokimu-core` or `tokimu-runtime`. It must not own
world state, source scene hierarchy, canonical asset identity, lighting policy,
texture residency, renderer scheduling, or a general graph of material nodes.

Material definition identity, material instance identity, primitive assignment,
semantic parameter identity, renderer resource identity, and provider binding
identity must not alias implicitly.

## Dependency Direction

```text
Current:

caller/source preparation
    -> corpus-private MaterialFactors
    -> CPU reference only

MaterialDefinition + ShaderModuleDefinition
    -> semantic compatibility validation
    -X-> WGPU execution

legacy Material(base colour + texture + sampler)
    -> fixed WGPU material binding
    -> built-in 2D/3D pipelines

Candidate:

caller-resolved material values
    -> bounded tokimu-render material/shader compatibility contract
    -> execution-ready material candidate
    -> provider-private buffer/layout/upload realization
    -> declared 3D shader calculation
```

The candidate direction must not introduce a dependency from `tokimu-render` to
glTF, FBX, raster decoders, products, TypeScript tooling, or WGPU public types.

## Alternatives Considered

### Alternative A: Narrow Built-In Metallic-Roughness Pipeline

Add one fixed 3D pipeline and material binding containing base-colour factor,
metallic, and roughness values, composed with the experimental direction-only
light.

- Benefits: smallest provider implementation; fixed layout and calculation are
  straightforward to validate; little shader-authoring machinery.
- Costs: adds a specialized built-in pipeline and another execution material
  shape; future base-colour/data maps may force repeated layouts or replacement.
- Failure mode: the first corpus profile becomes Tokimu's de facto universal
  PBR material and accumulates every later lobe as another field.

### Alternative B: Execute Typed Material Parameters Through Bounded 3D Shaders

Extend the existing semantic material/shader model so a bounded 3D custom or
declared shader can receive validated `MaterialInstance` values through
provider-owned packing and binding.

- Benefits: reuses an existing provider-neutral model, supports independent
  authoring pressure, and lets shader requirements rather than source formats
  name inputs.
- Costs: requires packing/layout rules, update/lifecycle semantics, platform
  limits, texture/sampler composition, diagnostics, and compatibility behavior
  broader than three scalar factors.
- Failure mode: a bounded parameter seam quietly becomes a runtime material
  graph, reflection system, arbitrary descriptor API, or provider-shaped ABI.

### Alternative C: Feature-Gated Fixed Corpus Binding

Add a feature-gated, explicitly experimental material-factor binding and 3D
pipeline inside `tokimu-render`, without promising the final public name or
general parameter execution.

- Benefits: gathers real native/browser layout, shader, failure, and performance
  evidence with minimal commitment; mirrors AR-0038's successful experimental
  posture.
- Costs: temporary code and migration; can duplicate Alternative A mechanics;
  still requires a structurally honest renderer-owned boundary.
- Failure mode: experimental types acquire production callers and become stable
  through inertia without an admission review.

### Alternative D: Reuse Existing Material, Camera, Light, Or Instance Fields

Encode metallic/roughness into base colour components, a dummy texture, camera
data, the directional-light buffer, or the two-dimensional instance transform.

- Benefits: may avoid a new layout in the shortest implementation.
- Costs: destroys semantic ownership and produces misleading compatibility and
  diagnostics.
- Failure mode: unrelated values become ambient storage whose accidental ABI
  cannot later be corrected safely.

### Alternative E: Corpus-Owned Raw WGPU Prototype

Build the entire provider path beside `tokimu-render` and compare its output to
the CPU shadow.

- Benefits: maximum experimental freedom and no immediate public renderer API.
- Costs: bypasses resource-set, pipeline, diagnostic, native/WASM composition,
  and failure-containment authority; teaches little about the actual missing
  renderer seam.
- Failure mode: a successful screenshot is mistaken for evidence that Tokimu's
  renderer contract can support the feature.

### Alternative F: Remain CPU-Only

Retain the semantic shadow and park provider execution.

- Benefits: no premature API and no renderer complexity.
- Costs: cannot test shader/binding viability, browser limits, visual behavior,
  or practical cost.
- Failure mode: source importers continue accumulating material facts without a
  path to presentation, encouraging ad hoc product adapters later.

## Findings

The CPU evidence is sufficient to justify studying provider execution. It is
not sufficient to select a general material model, shader-authoring ABI,
material update transaction, or PBR contract.

Alternative D is semantically invalid and Alternative E contradicts the
renderer-authority purpose of the experiment. Alternative F remains an honest
parking outcome. Alternatives A, B, and C are viable candidates. Alternative C
is the narrowest way to gather provider evidence, but the review must still
define exactly which experimental values, binding group, update boundary, and
pipeline compatibility it authorizes before implementation.

The existing typed material definitions make Alternative B credible but do not
prove it is the smallest or final execution contract. Their current existence
must not be treated as prior architectural admission of arbitrary runtime
parameter binding.

No current evidence requires dynamic material updates. The first provider
prototype may stage factors with the resource set. In-set update authority must
not be inferred from ADR-0019's texture-content transaction.

## Disposition

**Incubating.** Alternative C is authorized as the first provider experiment:
one feature-gated fixed 3D material-factor binding for opaque base-colour,
metallic, and roughness factors, composed only with AR-0038's experimental
directional-light input. This is evidence machinery, not stable API admission.
Do not add textures, normal maps, AO, emissive, transparency, dynamic material
updates, a material graph, generic parameter packing/reflection, arbitrary
descriptor layouts, or a raw-WGPU corpus bypass.

## Consequences

- PBR/material MVP 0 remains complete and useful independently of this review.
- MVP 1 provider Slice 2 now exists behind `experimental-material-factors`; it
  is evidence machinery and no stable API is admitted.
- Existing default-feature material and pipeline behavior remains unchanged.
- glTF and FBX importers may retain source facts but must not lower them into a
  guessed renderer material.
- No texture maps, AO, emissive, transparency, environment lighting,
  displacement, or advanced lobes are admitted by this review.
- Any prototype must preserve native/WASM parity posture, resource-set
  authority, explicit diagnostics, and failed-candidate containment.

## Required Follow-Up

- [x] Select Alternative C as the first provider experiment and name
  its exact factor, pipeline, binding, and lifecycle boundaries.
- [x] If Alternative C is selected, implement a feature-gated provider path
  with no source-format vocabulary and no raw backend exposure.
- [x] Validate malformed/non-finite/range and incompatible material/pipeline
  inputs before provider allocation or lookup.
- [x] Prove that failed candidate preparation preserves the prior complete
  material presentation.
- [ ] Execute the fixed corpus matrix through native WGPU and record structural,
  visual, allocation, and bounded timing evidence.
  - [x] Structural execution, allocation amplification, provider diagnostics,
    and failed-successor containment.
  - [x] Bounded local call-timing evidence, without provider-completion or
    performance-guarantee claims.
  - [ ] Retained visual observation.
- [ ] Execute the same profile through browser WebGPU/WASM and obtain external
  terminal closure under ADR-0017.
- [x] Exercise the glTF `SimpleMaterial` caller and the procedural caller
  without passing glTF names through the renderer seam.
- [x] Measure binding/pipeline amplification before considering typed general
  parameter execution.
- [ ] Reassess Alternatives A and B only after the feature-gated evidence.
- [ ] If stable admission is earned, create or revise an ADR and update the SDD;
  otherwise remove or retain the prototype under an explicit incubation gate.

## Reopening Triggers

This review is active. After disposition, reopen when:

- a second independent product or source adapter needs the same executed
  parameter semantics;
- a painter/authoring caller requires material values to update without whole-
  set replacement;
- a native or browser provider cannot preserve the selected fixed layout;
- texture maps require a materially different binding/resource model;
- typed parameter packing causes material, pipeline, or shader variants to
  exceed measured limits;
- provider details leak into importer, authoring, or public renderer types; or
- a simpler composition through an admitted shader/material contract becomes
  available.

## Review History

### Cycle 1 -- 2026-09-02

- Status entering review: Proposed.
- New evidence: completed PBR/material MVP 0 inventory and semantic shadow;
  fixed direct-light CPU matrix; glTF factor/data-map source pressure; audit of
  semantic material definitions, fixed WGPU material execution, 3D built-ins,
  and the 2D-only custom WGSL seam.
- Participants or reviewers: Tokimu maintainer and Codex working review.
- Findings: the CPU semantic is executable and bounded, but no current honest
  renderer path can make metallic/roughness values visible to a 3D shader.
  Reusing unrelated bindings and bypassing `tokimu-render` are rejected controls;
  fixed built-in, typed 3D parameter, and feature-gated fixed-binding options
  remain under review.
- Disposition: Under Review; no provider implementation or ADR admitted.
- Resulting ADR or documentation change: AR-0040 opened and linked from the
  PBR/material campaign.

### Cycle 2 -- 2026-09-02

- Status entering review: Under Review.
- New evidence: no new provider execution; maintainer review compared the fixed
  built-in, typed generic parameter, feature-gated fixed binding, CPU-only, and
  bypass alternatives against the completed CPU/source evidence.
- Participants or reviewers: Tokimu maintainer and Codex working review.
- Findings: Alternative A would canonize the first metallic-roughness profile
  before provider pressure exists. Alternative B asks packing/layout/runtime
  parameter questions broader than the three proven factors. Alternative C can
  measure the actual provider seam and binding/pipeline amplification while
  remaining reversible. Material factors need no in-set update authority yet
  and must stage with their resource set.
- Disposition: Incubating; authorize Alternative C with opaque
  `baseColorFactor`, `metallicFactor`, and `roughnessFactor` only, plus the
  already experimental direction-only light. All textures, data maps,
  emissive, alpha/transparency, updates, material graphs, reflection, and
  arbitrary layouts remain outside.
- Resulting ADR or documentation change: AR-0040 and the PBR/material plan
  authorize MVP 1 provider Slice 2 behind an explicit feature gate; no ADR or
  stable API admitted.

### Cycle 3 -- 2026-09-02

- Status entering review: Incubating; Alternative C authorized.
- New evidence: feature-gated 32-byte fixed factor uniform; one added material
  binding per material; native WGPU execution of five committed draws with zero
  provider diagnostics; failed-successor preservation; procedural and pinned
  glTF callers; default-feature, strict-Clippy, workspace, and WASM builds;
  prepared browser witness and reproducible release glue generation.
- Participants or reviewers: Tokimu maintainer and Codex working review.
- Findings: existing `MaterialHandle` and ADR-0018 staging preserve per-material
  identity without a second resource or update path. The feature costs one
  buffer and binding entry per uploaded material plus one pipeline family. A
  missing factor set rejects before candidate commit. The experiment pins a
  fixed +Z view direction because camera-position semantics are not admitted.
  Browser execution remains unobserved because no browser surface was available
  to the external observer.
- Disposition: continue incubating. Native structural provider evidence is
  sufficient to keep Alternative C; it is not sufficient to choose stable
  Alternative A or typed Alternative B. Browser terminal closure, visual/timing
  evidence, and CPU/provider output comparison remain required.
- Resulting ADR or documentation change: provider evidence retained in
  `pbr-material-mvp1-provider-experiment.md`; no ADR or SDD change.

## References

- `corpus/lib/material-texture-study`
- `docs/Plans/Textured-Presentation/pbr-and-material-texture-corpus.md`
- `docs/Plans/Textured-Presentation/Evidence/pbr-material-mvp0-inventory.md`
- `docs/Plans/Standalone/typescript-shader-material-presentation-control.md`
- `docs/Architectural Reviews/AR-0006-raster-image-requirement-pipeline.md`
- `docs/Architectural Reviews/AR-0011-tosumu-backed-tasset-canonical-asset-output.md`
- `docs/Architectural Reviews/AR-0038-directional-light-and-viewer-orbit-ownership.md`
- `docs/ADR/ADR-0012-supplied-mesh-texture-coordinates-and-sampling-policy.md`
- `docs/ADR/ADR-0013-caller-declared-categorical-cutout-surfaces.md`
- `docs/Tokimu Software Design Document.md`
