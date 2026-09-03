# Khronos glTF Corpus Testing

## Purpose

Tokimu intends to use a deliberately selected subset of the Khronos glTF
Sample Assets as a model-import and mesh-geometry corpus. The corpus will
exercise the 3D asset pipeline at stable ownership boundaries:

```text
Khronos glTF or GLB fixture
    -> glTF parsing and format lowering
    -> Tokimu-owned model and mesh data
    -> structural validation and diagnostic artifacts
    -> format-agnostic renderer submission
```

This will be an engineering corpus, not a claim of complete glTF conformance.
Its purpose is to expose container, accessor, scene-graph, transform, mesh,
attribute, material, texture, animation, and renderer-boundary problems using
independent, standards-based input.

glTF and GLB are source formats. They must not become Tokimu's canonical model
representation.

## Goals

- Preserve a pinned, dependency-complete Khronos selection.
- Validate containers, accessors, topology, scenes, transforms, and selected
  animation evidence at distinct stages.
- Lower source data into provider-neutral evidence before renderer submission.
- Compare future glTF and FBX results without either format defining the model.
- Report logical-model, source-variant, feature, and executable coverage
  separately.

## Non-Goals

- Complete glTF conformance or extension coverage.
- Making `gltf-corpus` a production importer by default.
- Exposing glTF JSON, accessor, extension, or provider types to renderers.
- Treating a plausible render as proof of source or transform correctness.
- Admitting a first-party model capability from one importer alone.

## Current Status

As of 2026-09-02, the source-structural and bounded-decoder slices are
implemented and pinned to Khronos `glTF-Sample-Assets` revision
`2bac6f8c57bf471df0d2a1e8a8ec023c7801dddf`.

| Measure | Count | Percentage | Meaning |
| --- | ---: | ---: | --- |
| Pinned Khronos sample-asset revision | 1 / 1 | **100%** | The v1 source revision is recorded locally |
| Logical upstream models represented | 20 / 148 | **13.51% of pinned models** | The closed v1 denominator retains its 10 models; ten additional feature-focused models plus one binary variant of BoxTextured are registered separately in expansion-v1 |
| Upstream source variants represented | 21 / 333 | **6.31% of pinned variants** | Ten closed-v1 variants and eleven expansion variants are checksum-pinned; this is selection coverage, not compatibility |
| Source variants structurally inspected | 10 / 10 selected | **100% of v1 selection** | JSON/external-buffer and GLB framing are validated; BoxInterleaved checks interleaved accessors; SimpleSparseAccessor checks ordered sparse POSITION reconstruction; BoxVertexColors checks authored RGB with opaque-alpha expansion |
| Variants with geometry accessors decoded | 10 / 10 selected | **100% of v1 selection** | All selected cases decode into bounded corpus-owned evidence |
| Variants lowered into a shared first-party Tokimu model | 0 / 10 | **0%** | `DecodedModel` remains corpus-owned incubation evidence |
| Focused GLB boundary examples | 2 | Not a corpus-coverage metric | `hello-glb` adapts a Khronos box into renderer-neutral `Mesh`; `hello-hole-punch` exercises local meshopt and animation evidence |
| Expansion variants structurally inspected and decoded | 11 / 11 selected | **100% of expansion-v1** | Animation, skin, morph, tangent/color, camera/light, non-indexed geometry, space/Unicode paths and URIs, and explicit material-factor source evidence is retained; execution and provider realization are not claimed |
| Focused `gltf-corpus` tests | 77 / 77 | **100% of current tests** | 53 unit tests, 23 Khronos-selection integration tests, and one resource-budget observation |

The official importer progress number is therefore:

```text
10 source variants structurally inspected
10 source variants decoded into corpus-owned primitive evidence
0 selected source variants stop before bounded decode
1 expansion variant retains omitted source indices and prepares sequential triangle indices
1 expansion variant resolves a space-bearing buffer path and retains encoded image URIs
1 expansion variant preserves Unicode paths, URIs, and source names
1 expansion variant retains explicit base-color, metallic, and roughness factors
1 expansion variant decoded into corpus-owned animation source-key evidence
1 expansion variant decoded into corpus-owned skin source evidence
1 expansion variant decoded into corpus-owned morph source evidence
1 expansion variant decoded into embedded texture/material source evidence
1 expansion variant decoded into tangent and vertex-color source evidence
1 expansion variant decoded into camera source evidence
1 expansion variant decoded into directional-light source evidence
0 source variants lowered into a shared first-party Tokimu model capability
```

The repository-wide percentages are selection coverage against the pinned
revision's 148 logical models and 333 source variants. They are not glTF
conformance or compatibility scores, and must remain tied to that revision.

## Existing Evidence

`corpus/focused/data-interchange/hello-glb` is the current executable GLB boundary proof. It:

- records the pinned Khronos `Box.glb` source as Tokimu-owned asset identity;
- decodes its triangle primitive through the format-specific `gltf-corpus`
  helper;
- expands its indexed positions and normals into the renderer's current
  non-indexed Tokimu-owned `Mesh` contract;
- submits that mesh without exposing GLB meaning to the renderer;
- keeps simulation and rendering ownership separate.

It does **not** admit canonical glTF/GLB importer semantics, model resources,
materials, textures, or a general asset pipeline. The renderer still receives
only Tokimu `Mesh` geometry. This example is evidence for the importer boundary,
not an importer-capability admission.

This distinction is intentional:

```text
GLB bytes -> glTF importer -> Tokimu model/mesh -> renderer
```

## Upstream Fixtures

The upstream reference is the current Khronos glTF Sample Assets repository.
The earlier `glTF-Sample-Models` repository is archived. The selected revision
is preserved under:

```text
third-party/fixtures/khronos-gltf-sample-assets/
    provenance.json
    upstream/
    selected/
        selection-v1.toml
        feature-matrix.md
```

`upstream/` contains verbatim selected model subtrees rather than the complete
repository. The selection manifest references files in that tree instead of
duplicating them. This keeps the first proof small while retaining exact source
and model-level license records.

Every selected case should record:

- logical model ID;
- source path and encoding variant;
- pinned upstream revision;
- license and provenance;
- capability under test;
- reason for admission;
- expected stage or explicit unsupported boundary;
- required external buffers, images, and extensions.

## Coverage Accounting

glTF Sample Assets commonly provide more than one encoding of the same logical
model. For example, one model may have separate `.gltf`, embedded, binary
`.glb`, or extension-specific variants. These are useful independent pipeline
cases, but they are not independent model designs.

Report these measures separately:

1. Total logical models in the pinned upstream revision.
2. Unique logical models represented by the selection.
3. Selected source variants.
4. Variants that reached parse, lowering, validation, and render stages.
5. Local synthetic or reduced fixtures.
6. Explicitly unsupported cases.
7. Feature capability status from the feature matrix.

The primary coverage calculation should be:

```text
unique logical upstream models represented
------------------------------------------ x 100
logical models in the pinned revision
```

Variant coverage should be reported independently:

```text
selected source variants exercised
---------------------------------- x 100
source variants in the pinned revision
```

Do not report a procedural cube, several encodings of one Box model, or local
malformed fixtures as several unique upstream models.

## First Selection

The first selection should be small and diagnostic. Candidate model names must
be verified against the pinned upstream revision before admission.

| Capability | Candidate pressure | Intended evidence |
| --- | --- | --- |
| Minimal geometry | Triangle or equivalent | positions, indices, primitive mode, bounds |
| Indexed mesh | Box or equivalent | shared vertices, triangle winding, normals |
| Binary container | GLB variant of the minimal box | GLB chunks, offsets, embedded buffer |
| Interleaved attributes | BoxInterleaved GLB | shared buffer view, accessor offsets, and byte stride |
| Vertex colors | BoxVertexColors GLB | authored `FLOAT VEC3 COLOR_0`, opaque-alpha expansion, and unit-interval validation |
| Sparse accessors | SimpleSparseAccessor glTF | base values, three ordered sparse overrides, and bounded POSITION reconstruction |
| Texture coordinates | BoxTextured or equivalent | UV attributes and image references |
| Multiple primitives | MeshPrimitiveModes or equivalent | primitive separation and explicit unsupported-topology evidence |
| Shared mesh instances | SimpleMeshes | two nodes referencing one mesh and TRS transforms |
| Node hierarchy | a small hierarchical model | local/world transforms and traversal |
| Materials | a small PBR sample | provider-neutral material lowering |
| Animation | AnimatedCube or equivalent | channels, samplers, time bounds |
| Skinning | SimpleSkin or equivalent | joints, inverse bind matrices, weights |
| Morph targets | a focused morph sample | target deltas and weight semantics |

Initial implementation should stop after geometry, indexing, attributes,
transforms, and explicit diagnostics are stable. Materials, textures,
animation, skinning, and morph targets should enter in separate batches so a
failure has one likely owner.

## Synthetic Mesh Fixtures

Khronos models should be complemented by small Tokimu-owned fixtures that
isolate structural failure classes:

```text
primitives/
    single-triangle
    quad
    cube
    tetrahedron
    sphere

topology/
    open-cube
    duplicate-face
    reversed-face
    non-manifold-edge
    zero-area-triangle

attributes/
    hard-normals
    smooth-normals
    missing-normal
    mirrored-uv
    tangent-seam

transforms/
    negative-scale
    non-uniform-scale
    rotated-parent
    distant-origin
```

Synthetic fixtures do not increase Khronos coverage. They provide focused
regression evidence when an upstream model reveals a problem.

## Canonical Import Result

The importer should lower format data into Tokimu-owned meaning before
rendering:

```text
ImportedModel
    scene hierarchy
    named nodes and transforms
    meshes and primitives
    vertex attribute streams
    index data
    bounds
    material references
    texture resource references
    optional skeletons
    optional animations
    optional morph targets
    metadata and provenance
```

This is an evolving candidate model, not an admitted public contract. The
corpus should discover which fields remain stable across a building, crate,
vehicle, person, animal, and future non-glTF importer.

Physics, clothing, navigation, and attachment semantics are Tokimu capability
questions. They must not be presented as glTF guarantees merely because a
source file contains related metadata or extensions.

## Structural Validation

Every imported primitive should produce bounded diagnostics for at least:

- finite positions, normals, tangents, UVs, colors, and weights;
- indices within the referenced vertex range;
- triangle-compatible index counts where triangle topology is expected;
- finite local and world transforms;
- finite bounds containing every position;
- zero-area triangles;
- approximately unit-length normals where supplied;
- valid joint and weight references where skinning is admitted;
- external resource resolution;
- declared, required, supported, and unsupported extensions.

Topology diagnostics should leave room for:

- boundary edge count;
- non-manifold edge count;
- connected component count;
- duplicate vertices and triangles;
- winding consistency;
- Euler characteristic.

Not every valid model is closed or manifold. Such findings should usually be
reported, not universally rejected.

## Diagnostic Artifacts

For each selected case, preserve stage-specific evidence:

```text
reports/<case-id>/
    input.json
    source-manifest.json
    model.json
    mesh.json
    topology.json
    attributes.json
    transforms.json
    bounds.json
    report.json
    wireframe.png
    normals.png
    uv.png
    depth.png
    final.png
```

Structural artifacts are authoritative for importer and geometry validation.
Saved CPU images, GPU captures, and native-window screenshots are complementary
evidence and must be labeled by source. A visually plausible render does not
prove correct accessors, transforms, topology, normals, or resource ownership.

The first stage whose artifact diverges is the owning diagnostic boundary.

## Validation Commands

The current boundary example can be built with:

```powershell
cargo check -p hello-glb
```

It can be inspected manually with:

```powershell
cargo run -p hello-glb
```

The initial format-specific corpus harness validates glTF JSON, external
buffers, GLB headers, chunk bounds, JSON-first ordering, structural inventory,
and the first geometry accessors:

```powershell
pwsh -NoProfile -File .\scripts\verify-khronos-gltf-corpus.ps1
cargo test -p gltf-corpus
```

The v1 decoder accepts triangle primitives with `FLOAT VEC3` positions,
optional `FLOAT` or normalized signed-byte/signed-short `VEC3` normals,
optional `FLOAT` or normalized unsigned-byte/
unsigned-short `VEC2` `TEXCOORD_0` streams,
optional `FLOAT` or normalized unsigned-byte/unsigned-short `VEC3`/`VEC4`
`COLOR_0` streams, optional `FLOAT` or normalized signed-byte/signed-short
`VEC4` tangents, and unsigned scalar indices. RGB colors acquire the
glTF-defined opaque alpha. It validates buffer-view bounds, byte offsets and
strides, finite values, attribute counts, index ranges, triangle counts, and
computed bounds. `BoxTextured` also verifies that a required external PNG can
be pinned and retained as source evidence. The inspector records PBR
base-color factors and material-to-texture-to-image references, validates those
references, and stops before image, sampler, material, or renderer lowering.
The selected material evidence now retains base-color, metallic/roughness, and
normal texture indices with source-inventory bounds checks, but does not decode
external images or execute those relationships. Source-level scenes decode root nodes, child links,
finite local transforms, and deterministic world-transform traversals.
`MeshPrimitiveModes` additionally records and decodes all seven core primitive
modes while preserving each mode and its own element-count rules. This is
corpus-owned importer evidence and does not imply renderer lowering. The
decoder still does not produce a shared first-party Tokimu model or scene
resource; examples adapt its corpus-owned evidence into the current `Mesh`
contract. The bounded
`hole_punch1.glb` animation corpus additionally proves a narrow
`EXT_meshopt_compression` importer profile: `ATTRIBUTES` and `TRIANGLES`
views, plus the `EXPONENTIAL` post-filter, reconstruct logical GLB buffers
before ordinary accessor decoding. It also admits finite, strictly ordered
linear translation tracks as decoded importer evidence. Meshopt remains an
external importer mechanism; the renderer and runtime do not depend on it.

## Implementation Slices

### Slice 0: Acquire And Select

Deliverables:

- [x] Pin a Khronos revision and preserve selected model subtrees.
- [x] Record provenance, dependencies, reasons, and expected boundaries.
- [x] Add offline fixture verification and a feature matrix.
- [x] Inventory every logical model and advertised source variant from the
      pinned revision's official `Models/model-index.json`: 148 logical models,
      333 source variants, and 14 variant kinds.

Acceptance criteria:

- [x] Selected bytes and dependencies verify without network access.
- [x] Logical models and source variants are reported separately.
- [x] Repository-wide coverage is reproduced offline from the pinned model
      index and reported separately from selected executable coverage.

### Slice 1: Inspect Containers And Documents

Deliverables:

- [x] Validate glTF JSON and GLB headers, lengths, and chunk ordering.
- [x] Inventory buffers, views, accessors, scenes, nodes, meshes, materials,
      textures, images, extensions, and primitive modes.
- [x] Preserve all core source topology modes as structured evidence.

Acceptance criteria:

- [x] All ten selected variants reach deterministic structural inspection.
- [x] Malformed references and container bounds fail explicitly.
- [x] Inspection performs no rendering.

### Slice 2: Decode Bounded Geometry And Scenes

Deliverables:

- [x] Decode bounded positions, normals, UVs, scalar indices, and triangle
      primitives.
- [x] Decode roots, child links, TRS or matrix transforms, and world traversal.
- [x] Validate finite values, counts, bounds, strides, and index ranges.
- [x] Decode all ten selected variants, preserve all core primitive modes, and
      retain bounded LINEAR translation and rotation channels.

Acceptance criteria:

- [x] All ten selected cases produce deterministic corpus-owned model evidence.
- [x] Scene cycles and invalid references fail before lowering.
- [x] glTF-native objects do not enter renderer contracts.

### Slice 3: Prove Renderer And Animation Boundaries

Deliverables:

- [x] Adapt the Khronos box into the current renderer-neutral `Mesh`.
- [x] Exercise multiple meshes and transforms with `hello-hole-punch`.
- [x] Decode one narrow linear translation-track profile.
- [x] Exercise one bounded `EXT_meshopt_compression` profile.

Acceptance criteria:

- [x] Rendering receives Tokimu mesh data rather than glTF objects.
- [x] Animation state and held clip results remain application/runtime owned.
- [x] Meshopt remains importer-side and optional.

### Slice 4: Establish Canonical Model Evidence

Status: parked at the AR-0011 vocabulary-admission gate on 2026-09-02. Seven
real glTF/FBX comparisons establish recurring geometry/hierarchy, deformation,
morph, animation, material, camera, and light relationship pressure while
falsifying a premature monolithic canonical model. The camera and light cases
repeat source identity plus hierarchy attachment, but keep projection,
illumination, coordinate, and unit meanings importer-owned. A corpus-private
linked source/prepared shadow proves mechanical viability but does not admit
shared vocabulary.

Deliverables:

- [ ] Define provider-neutral model, node, mesh-reference, material-reference,
      and animation artifacts shared by more than one importer.
- [ ] Lower selected glTF cases into those artifacts.
- [x] Compare selected glTF and FBX cases through shared relationship
      observations while retaining source-format differences explicitly.
- [x] Compare independent camera and light source attachments without
      selecting active-camera, projection-translation, illumination, or shadow
      semantics.
- [x] Emit deterministic corpus-private stage reports and a source-observation
      fingerprint without admitting either as a stable contract.

Acceptance criteria:

- [ ] At least two independent importers pressure every proposed shared field.
- [x] Source transforms and extensions remain inspectable before normalization.
- [x] No first-party model capability is admitted solely from glTF evidence.

### Slice 5: Expand And Harden

Deliverables:

- [x] Add reduced-fixture coverage for additional sparse floating accessor
      forms: `SCALAR`, `VEC2`, `VEC3`, `VEC4`, and `MAT4` share one overlay
      implementation; unsigned-byte, unsigned-short, and unsigned-int sparse
      index widths are exercised across implicit-zero and explicit bases.
- [x] Extend the same bounded sparse overlay rules to `JOINTS_0` unsigned
      vectors and primitive-index unsigned scalars without admitting
      deformation execution or canonical indexed-mesh meaning.
- [x] Add the first selected-extension policy batch: required extensions must
      also appear in `extensionsUsed`, unknown required extensions reject
      before document decoding, unknown optional extensions remain inspectable,
      and required `EXT_meshopt_compression` tracks the decode feature.
- [x] Add the first texture/material source-evidence batch:
      `BoxTextured.glb` retains fixed PBR factors, material/texture/sampler/image
      references, and the encoded PNG buffer-view payload without decoding the
      image or admitting renderer material semantics.
- [x] Add an independent tangent/color source-evidence witness:
      `VertexColorTest.glb` retains finite `FLOAT VEC4` tangents, including the
      source handedness component, and `FLOAT VEC4` vertex colors without
      executing normal mapping or admitting renderer tangent semantics.
- [x] Decode reduced normalized unsigned-byte and unsigned-short `COLOR_0`
      storage for `VEC3` and `VEC4`, including opaque-alpha expansion and
      explicit rejection when integer storage omits `normalized=true`.
- [x] Decode reduced normalized unsigned-byte and unsigned-short `TEXCOORD_0`
      storage for `VEC2` without admitting sampling or UV-set semantics.
- [x] Decode reduced normalized signed-byte and signed-short normal/tangent
      storage, including signed-minimum clamping, without admitting tangent-
      space evaluation.
- [x] Add an independent camera source-evidence witness: `Cameras.gltf`
      retains perspective and orthographic parameters plus node references,
      while active-camera selection and shared projection meaning remain
      unclaimed. Its embedded buffer uses one exact bounded base64 data-URI
      profile.
- [x] Add a required-extension directional-light source witness:
      `DirectionalLight.glb` retains bounded color, intensity, and node
      reference data while point/spot lights and all illumination execution
      remain explicitly outside the admitted importer profile.
- [x] Add an upstream non-indexed primitive witness:
      `TriangleWithoutIndices.gltf` preserves the absence of an authored
      `indices` property before preparing sequential triangle indices as
      corpus-owned decoder output.
- [x] Add an upstream external-resource naming witness:
      `Box With Spaces.gltf` resolves its space-bearing source and buffer paths
      while retaining three percent-encoded image URIs as source evidence;
      external image decoding and provider realization remain deferred.
- [x] Add an upstream Unicode naming witness: `Unicode❤♻Test.gltf` resolves
      non-ASCII source and buffer paths and retains exact material, mesh, and
      image names without promoting those strings to durable asset identity.
- [x] Add an upstream untextured material-factor witness:
      `SimpleMaterial.gltf` retains explicit base-color, metallic, and
      roughness factors without admitting their renderer evaluation.
- [x] Retain and validate base-color, metallic/roughness, and normal texture
      indices from the selected material witnesses without decoding images or
      admitting sampling and shading semantics.
- [x] Cover omitted material defaults and reject base-color, metallic, or
      roughness factors outside their source-defined unit intervals.
- [x] Add the first animation-form expansion batch without changing the closed
      v1 denominator: `InterpolationTest.glb` preserves STEP, LINEAR, and
      CUBICSPLINE scale/rotation/translation source keys and cubic tangents.
- [x] Add the first skin-source expansion batch: `RiggedSimple.glb` preserves
      paired JOINTS_0/WEIGHTS_0 streams, skin joint-node references,
      inverse-bind matrices, and node-to-skin identity without admitting
      deformation or a shared skeleton contract.
- [x] Extend reduced `WEIGHTS_0` storage coverage to normalized unsigned-byte
      and unsigned-short `VEC4` accessors while preserving finite unit-range
      and unit-sum validation.
- [x] Add the first morph-source expansion batch:
      `MorphPrimitivesTest.glb` preserves POSITION deltas independently for
      two primitives and validates their shared mesh-level default weight
      arity without admitting deformation execution.
- [x] Add the first explicitly registered malformed, unsupported, and
      differential batch. `diagnostic-v1.toml` keeps reduced test witnesses
      separate from pinned upstream coverage, assigns every case an
      importer-owned diagnostic stage, and records expected rejection or exact
      equality.
- [x] Constrain external buffer URIs to non-empty local relative paths without
      lexical parent-directory segments, while preserving valid nested,
      space-bearing, and Unicode paths. This is URI-profile evidence, not a
      general filesystem or symlink-containment guarantee.
- [x] Record corpus-local runtime, allocation-request, requested-byte, and
      selected-artifact ceilings with a headless native observation over every
      selected and expansion variant.

Acceptance criteria:

- [x] Every admitted and reduced diagnostic batch has a named feature and
      owning importer stage.
- [x] Unsupported cases remain visible and filterable by `kind`, `stage`, and
      `expected` in `diagnostic-v1.toml`.
- [x] Passing counts are not substituted for pinned-revision coverage; the
      verifier reports selected cases against 148 models and 333 variants.
- [x] Structural validation remains headless and deterministic.

The native `budget_observation` test reads source paths directly from both
selection manifests and decodes all 21 variants under one allocation-request
observer. After adding the explicit material-factor witness, its debug
observation on 2026-09-02 was:

| Metric | Observation | Corpus-local ceiling |
| --- | ---: | ---: |
| Vendored selected artifact bytes | 844,388 | 1,048,576 |
| Decode allocation requests | 5,006 | 10,000 |
| Decode requested bytes | 3,911,206 | 4,194,304 |
| Decode elapsed time | 32.298 ms | 30 seconds |

These are coarse regression ceilings owned by this test corpus under ADR-0007,
not portable importer-performance guarantees, allocator live-set measurements,
or engine defaults. Allocation observations count allocator requests and bytes
requested while decoding; they do not claim physical memory residency. The
large elapsed-time margin is intended to catch hangs or catastrophic changes
without turning development-machine timing into architecture.

## Current Exclusions

The following are currently unimplemented or explicitly deferred:

- canonical `.gltf` and `.glb` importer semantics beyond structural corpus
  inspection;
- sparse accessor decoding remains corpus-owned source evidence: bounded
  floating `SCALAR`, `VEC2`, `VEC3`, `VEC4`, and `MAT4`, `JOINTS_0` unsigned
  vectors, and primitive-index unsigned scalars are admitted without canonical
  deformation or indexed-mesh meaning;
- canonical indexed-mesh import beyond corpus-owned decoded evidence;
- normalized-integer color and signed normal/tangent streams are retained as
  bounded source evidence; color-space interpretation, normal-map evaluation,
  and renderer tangent semantics remain unimplemented;
- canonical scene and node hierarchy import;
- canonical material, texture, sampler, and image lowering beyond bounded
  source evidence; normalized integer `TEXCOORD_0` storage is retained, while
  sampling, UV-set selection, encoded image decoding, and provider upload
  remain deferred;
- runtime animation sampling, skeleton/deformation execution, and morph-target
  evaluation beyond the admitted source-key, skin, and morph evidence;
- active-camera selection and projection execution; perspective/orthographic
  source parameters and node references are retained only as importer evidence;
- point/spot lights and all glTF illumination execution; the bounded
  `KHR_lights_punctual` directional source record and node reference are
  retained without renderer semantics;
- compression and mesh extensions beyond the admitted
  `EXT_meshopt_compression` profile, including Draco;
- extension execution beyond the admitted `EXT_meshopt_compression` profile;
  optional unknown extensions remain source inventory rather than executable
  semantics;
- reference-viewer image comparison;
- complete glTF conformance.

Unsupported features should stop at a structured diagnostic boundary. They
must not silently disappear while the case is reported as passing.

`CorpusDiagnosticStage` names the corpus-owned stop boundaries: container,
source document, extension negotiation, external buffer acquisition, and
accessor decode. This is diagnostic classification for this importer study,
not a shared Tokimu asset-pipeline stage contract. The reduced diagnostic
manifest registers malformed GLB framing and accessor ranges, unsupported
required extensions, supported sparse integer/index storage, normalized
integer color/weight/texture-coordinate storage, normalized signed
normal/tangent storage, and the exact Box/BoxInterleaved differential witness.
Reduced cases do not change the pinned Khronos variant or logical-model
denominators.

## How To Expand The Corpus

Add cases in small feature-oriented batches:

1. Pin one upstream revision and record its inventory.
2. Select a minimal logical model and one source variant.
3. Record provenance, capability, reason, dependencies, and expected boundary.
4. Parse and emit source/container diagnostics before lowering.
5. Lower into Tokimu-owned model and mesh artifacts.
6. Validate structural invariants before rendering.
7. Add fixed diagnostic views only after structural output is stable.
8. Register local reduced fixtures for isolated regressions.
9. Update the feature matrix and both coverage calculations.

The highest-return order is:

1. GLB container and glTF JSON structure.
2. Buffers, buffer views, accessors, positions, and indices.
3. Primitive topology, winding, bounds, and normals.
4. Nodes, hierarchy, and transform composition.
5. UVs, textures, and simple material references.
6. Multiple meshes, primitives, and material slots.
7. Animation, skinning, and morph targets.
8. Optional extensions and malformed-input hardening.

## Architectural Boundary

The intended ownership remains:

```text
glTF importer
    owns glTF/GLB syntax, containers, accessors, and extension semantics

Tokimu assets/model capability
    owns stable asset identity, canonical model meaning, resource references,
    diagnostics, and lifecycle contracts

Tokimu mesh/geometry capability
    owns renderer-neutral vertex/index attributes, bounds, and topology

Renderer
    owns GPU execution, uploads, batching, pipelines, and cache lifetime
```

The renderer must never parse glTF, retain importer-native objects, or treat a
GLB file path as renderable truth. Importers must not define physics,
animation, or other Tokimu capability semantics solely according to one source
format.

Repeated pressure from glTF, OBJ, CAD, procedural geometry, and future physics
meshes may justify shared first-party model or mesh contracts. That decision
requires architectural review; the corpus itself does not admit a capability.

## Completion Criteria

The bounded glTF corpus is healthy when:

- fixture identity and dependencies verify offline;
- selected cases have deterministic structural and decoder results;
- malformed and unsupported features stop at named stages;
- source variants, logical models, examples, and passing tests are reported
  separately;
- renderer submission receives only Tokimu-owned geometry;
- broader coverage can expand without making glTF the canonical model.

## Graduation Criteria

Promotion beyond `corpus/lib/gltf-corpus` requires:

- at least one non-example consumer;
- importer-neutral model contracts pressured by another source format;
- stable lifecycle, diagnostics, and asset-reference semantics;
- no glTF parser, extension, or provider types in public Tokimu model APIs;
- an architectural review that distinguishes importer admission from model,
  mesh, material, and animation capability admission.

## References

- `docs/Libraries/README.md`
- `docs/Libraries/fbx-corpus-testing.md`
- `docs/Libraries/w3c-svg-corpus-testing.md`
- `docs/testing-strategy.md`
- `docs/roadmap.md`
- `docs/Conversations/GLB Model Data.md`
- `docs/Conversations/3D Vector Reusability.md`
- `docs/Conversations/3D Formats.md`
- `corpus/focused/data-interchange/hello-glb/DESIGN.md`
- `corpus/focused/data-interchange/hello-glb/src/main.rs`
