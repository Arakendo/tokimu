# CAD Painter Workspace Corpus Campaign

| Field | Value |
| --- | --- |
| Status | Parked -- design and activation gates retained; no implementation authorized |
| Purpose | Test whether Tokimu can support a surface-oriented painting application with switchable 3D, working-UV, output-UV, and texture views |
| Product destination | A future maintained application under `products/`, not an engine subsystem |
| Evidence location | Focused mechanisms in `corpus/lib/`; application-shaped compositions in `corpus/consumers/`; deployment evidence in a product package and handoff sample |
| Source discussion | [`On CAD Painter App`](../../../docs/Conversations/On%20CAD%20Painter%20App.md) |
| Related evidence | Asset Viewer, AR-0011 linked-asset incubation, ADR-0012 supplied UVs, ADR-0018/0019/0020 resource transactions, presentation control, UI/text corpus |

## Campaign Question

Can Tokimu support a painter in which one authoritative surface-oriented paint
document is observed and edited through interchangeable views of:

- the prepared 3D surface;
- a human-oriented working UV chart;
- the asset's output/runtime UV chart; and
- the derived output texture?

The campaign must answer this without making `tokimu-render` own paint layers,
UV unwrapping, CAD topology, source-format identity, or application documents.

## Interaction Decision

The four representations are distinct meanings, but they are **not** four
mandatory panes. The default workspace is one primary view plus an optional
secondary view. Each pane may switch among the available representations.

Supported layout intent:

```text
single view
  3D | Working UV | Output UV | Texture

split view
  primary view + secondary view
  either pane may select any compatible representation

temporary focus
  maximize either pane, then restore the prior split
```

The first useful default is `3D + Working UV`. A user may hide the secondary
pane, maximize either view, switch the secondary pane to Output UV or Texture,
or swap the two panes. A permanent three-way split is neither required nor an
acceptance criterion.

View changes must preserve document selection, active tool, active layer,
surface focus, and committed paint state. A view owns presentation and local
navigation state; it does not own paint truth.

## Semantic Model Under Test

```text
imported source facts
        |
        v
source surface identity
        |
        +---- explicit preparation derivation ----> prepared triangles
        |                                                |
        |                                                +-> 3D view
        |
        +---- working-chart derivation -----------> working UV view
        |
        +---- output-coordinate relationship ----> output UV view
                                                         |
paint document                                           v
  strokes / layers / masks                         bake / projection
  surface associations                                  |
  tool parameters                                       v
  document revisions                              output texture view
```

The paint document is authoritative. A raster shown in a working UV pane is a
derived authoring representation, not document truth. A brush sample should
ultimately be attributable to a prepared triangle or stable source surface plus
barycentric coordinates, so it can be observed through more than one UV chart.

The campaign must keep these identities distinct:

| Identity | Meaning |
| --- | --- |
| Source surface | Imported face/surface evidence and provenance |
| Prepared triangle | One derived render/picking triangle under an explicit preparation revision |
| Working-chart region | Human-oriented parameterization of one or more source surfaces |
| Output-UV region | Runtime/export parameterization used by the destination texture |
| Provider realization | Current GPU mesh, texture, binding, or pipeline object |
| Paint document item | Stable application-owned stroke, layer, mask, or relationship identity |

No single `AssetId`, mesh handle, source index, or GPU handle may silently stand
for all six meanings.

## Ownership Boundary

### Painter application owns

- paint-document identity, revisions, save/load, undo, and redo;
- brush, stroke, layer, mask, blend, channel, and tool semantics;
- working-chart identity and human-oriented layout policy;
- output-chart selection and export/bake policy;
- cross-mesh seam relationships and their meaning;
- workspace panes, view toggles, shortcuts, and authoring workflow;
- warning policy for unsupported or partially imported source meaning; and
- project persistence and database integration.

### Tokimu capabilities may own after evidence

- provider-neutral prepared mesh streams;
- camera, input, picking primitives, and presentation control;
- bounded texture and mesh replacement transactions;
- reusable triangle/barycentric intersection operations;
- generic geometry, UV parameterization, packing, projection, and dilation
  operations when independent callers establish shared meaning;
- renderer-neutral diagnostics and performance observations; and
- native/browser platform mechanisms behind explicit capability boundaries.

### Providers and backends own

- source-format decoding;
- concrete unwrap/packing algorithms;
- font, image, and shader realization;
- WGPU/WebGPU resources, command encoding, and physical reclamation; and
- browser, window, filesystem, clipboard, and download mechanisms.

The renderer must not receive paint-layer, brush, CAD, GLB, FBX, STEP, working
chart, or seam-class vocabulary.

## Current Tokimu Starting Evidence

The campaign may reuse, but must not overstate, these demonstrated seams:

- native and browser WebGPU mesh presentation;
- one caller-supplied UV stream per current renderer mesh;
- set-scoped atomic resource replacement;
- fixed-descriptor texture-content replacement;
- set-scoped mesh-content replacement;
- object/record target manifests, CPU picking, tint, visibility, selection,
  hotspot intent, view controls, diagnostics, and PNG capture in the Asset
  Viewer product;
- multiple independent viewer sessions and disposal evidence;
- Rust/WASM, JavaScript/TypeScript, Razor Class Library, NuGet, and Blazor
  static-web-asset packaging evidence; and
- provider-neutral text/UI concepts still incubating in corpus support.

These do not establish a paint document, triangle-level durable identity,
barycentric pick result, multiple UV parameterizations, unwrapping, packing,
reprojection, seam continuity, render-to-texture, PBR channels, or a painter
product API.

## Campaign Stages

### Stage 0 -- Surface Identity And Deterministic CPU Control

#### Start gate

- Select one lawful, pinned, triangulated mesh fixture with explicit output UVs.
- Record source, prepared geometry, output-UV, and material provenance.
- AR-0011 must either admit the minimum source/prepared derivation vocabulary
  or explicitly authorize a corpus-private shadow for this experiment.

#### Deliverables

- A threadless CPU artifact with stable triangle work identities.
- Ray hit results containing prepared triangle identity and finite barycentric
  coordinates.
- Deterministic interpolation from barycentric coordinates to output UV.
- Explicit rejection of stale geometry/preparation revisions before lookup.
- Structural fingerprints independent of repository location and GPU output.

#### Acceptance

- The same input produces the same hit/UV artifact across repeated native runs.
- Failed preparation preserves the last-known-good source evidence.
- No renderer or source-format handle becomes durable surface identity.

### Stage 1 -- Existing-UV Base-Colour Painter Control

#### Start gate

- Stage 0 identity and correspondence evidence passes.
- The selected texture descriptor and bounded update frequency fit ADR-0019.

#### Deliverables

- One mesh, one existing output UV set, and one base-colour texture.
- CPU-authored brush marks in the 2D texture/output-UV view.
- Atomic texture commits; abandoned or failed candidates preserve prior pixels.
- Bounded undo/redo and deterministic paint-document revision evidence.
- One-pane and split-pane view toggles with state preservation.

#### Acceptance

- Painting does not rebuild backend, device, surface, or the entire resource
  set per pointer sample.
- A failed texture update leaves the previous committed viewport and document
  revision presentable.
- No claim is made about layers, masks, PBR channels, or 3D projection.

### Stage 2 -- 3D Surface Painting And Cross-View Selection

#### Start gate

- Existing-output-UV painting is deterministic and bounded.
- Picking has an explicitly reviewed triangle/barycentric result shape.

#### Deliverables

- Paint from a 3D hit into the existing output texture through barycentric UV
  interpolation.
- Cross-highlight the same surface in 3D, Output UV, and Texture views.
- Preserve selection while panes toggle, hide, maximize, restore, and swap.
- Attribute every rejected sample to bounds, stale identity, missing UV,
  backface/tool policy, or unavailable presentation meaning.

#### Acceptance

- 2D and 3D painting of the same controlled sample resolve to the same output
  surface region within an explicit tolerance.
- Pointer capture, resize/DPI changes, and view switching cannot commit an
  unowned or stale stroke.

### Stage 3 -- One Product-Private Working UV Chart

#### Start gate

- A single-mesh caller demonstrates that existing output UVs are materially
  worse for authoring than a derived chart.
- The experiment may remain corpus-private; no renderer mesh-stream expansion
  or public chart API is implied.

#### Deliverables

- One derived working chart for a subset of one mesh.
- Explicit links from working-chart triangles to prepared/source triangles.
- Cross-highlighting among 3D, Working UV, Output UV, and Texture views.
- A controlled case where the working chart is upright/readable while the
  output island is rotated or packed differently.
- Failure containment when chart derivation or correspondence validation fails.

#### Acceptance

- Working-chart edits do not mutate source or output UVs.
- Paint remains associated with surface/document identity rather than working-
  chart pixels alone.
- No `uv2` renderer convention is admitted merely to make the experiment easy.

### Stage 4 -- Reprojection And Output Bake

#### Start gate

- Stage 3 proves complete triangle correspondence for the selected case.
- Bake visibility, overlap, sampling, padding, and colour-space policies are
  explicitly selected for a bounded fixture.

#### Deliverables

- Reproject committed paint from the working chart to the output chart.
- Handle one deliberately different seam arrangement.
- Produce bounded padding/dilation around output islands.
- Retain source dimensions, output dimensions, chart revisions, warnings, and
  deterministic CPU structural evidence.

#### Acceptance

- No crop, overlap, hidden-island, or seam policy is inferred silently.
- Failed bake preserves the prior committed output texture.
- Image comparison supplements rather than replaces relationship evidence.

### Stage 5 -- Multi-Mesh Authoring Workspace

#### Start gate

- A real caller needs one working chart spanning at least two meshes.
- Surface relationships survive independent source/preparation identities.
- An architectural review selects ownership of cross-mesh seam meaning.

#### Deliverables

- One application-owned chart containing bounded subsets from multiple meshes.
- Explicit seam relationships with at least continuous and intentional-seam
  controls; names remain provisional until evidence earns broader vocabulary.
- Cross-mesh paint and output bake with independent destination atlases.
- Resource, overlap, and repeated-update pressure evidence.

#### Acceptance

- Adjacency is never inferred merely because two UV islands touch.
- One mesh failing replacement cannot partially commit a multi-mesh paint
  transaction.
- The renderer remains unaware of working charts and seam classes.

### Stage 6 -- Maintained Product And Integration Handoff

#### Start gate

- At least one useful painting workflow passes native and browser evidence.
- Public TypeScript/C# transaction shape is reviewed separately from corpus-
  private mechanisms.
- Package licensing, provenance, and third-party notices are complete.

#### Deliverables

- A maintained product beneath `products/`.
- Versioned Rust/WASM, TypeScript, and C# APIs.
- A NuGet package with package-owned JavaScript/WASM/static assets.
- An ASP.NET/Blazor handoff sample that consumes only the package.
- A documented compatibility and unsupported-feature matrix.

## Platform And Web Deployment Test Plan

Deployment claims are staged. A successful build is not a successful native
window, browser, package, or hosted application observation.

### Target matrix

| Target | Required evidence |
| --- | --- |
| Headless native | Deterministic document, triangle/barycentric, UV correspondence, bake structure, bounds, and failure artifacts |
| Native window/WGPU | Real pointer input, view toggles, texture updates, resize, device diagnostics, repeated load/edit/unload, and orderly terminal outcome |
| Browser WebGPU/WASM | Equivalent bounded workflow, pointer capture, wheel/drag controls, DPI/resize, canvas focus, download/capture behavior, and page lifecycle observation |
| Package-only Blazor | Clean consumer references packed NuGet only; package-owned static assets resolve under ASP.NET static-web-asset routing |
| Hosted subpath | Base-path-safe dynamic module and WASM resolution under a non-root path such as `/tools/painter/` |
| Production-style HTTPS | WebGPU secure-context startup, cache/version behavior, reload, navigation away/back, and explicit unsupported-browser result |

### Input and workspace tests

- Toggle each available representation in a single pane.
- Open and close the secondary pane without losing document selection or edits.
- Maximize, restore, and swap panes while retaining view-local navigation.
- Verify wheel zoom and documented pointer-drag gestures in every compatible
  view.
- Verify pointer capture release on pointer-up, cancellation, focus loss,
  view switch, pane removal, unload, and disposal.
- Avoid browser-reserved destructive chords; retain the Ctrl+W lesson as a
  platform-binding test case rather than a graphics failure.
- Exercise keyboard-only access and visible focus for view and tool controls.

### Lifecycle and containment tests

- Create two independent sessions; edit and dispose one without affecting the
  other.
- Repeat load, edit, texture commit, view switch, unload, and reload under one
  retained provider session.
- Inject source decode, preparation, brush, texture allocation, commit, and
  bake failures; each must preserve the last-known-good document and viewport.
- Reject stale picks, strokes, chart mappings, and bake candidates before
  successor resource lookup.
- Resize and change device-pixel ratio during an active but uncommitted stroke;
  commit or cancellation behavior must be explicit.
- Navigate away, refresh, and dispose without an unexplained page, worker,
  renderer process, or browser disappearance.

### Browser and deployment diagnostics

- Surface adapter/device acquisition, source/load stage, document revision,
  active view, selected surface, dirty texture regions, commit outcome, and
  last terminal classification.
- Keep console output bounded and scrollable; do not insert unbounded evidence
  graphs into visible layout.
- Observe browser completion with an external terminal observer according to
  ADR-0017. Launcher handoff, exit code zero, and page acknowledgement remain
  distinct evidence.
- Retain browser logs and terminal records without guessing GPU, memory, or
  driver causes for unknown termination.

### Package and cache tests

- Pack from a clean release-WASM build and verify package hashes/notices.
- Install into a clean Blazor consumer with no product source reference.
- Resolve ES modules and WASM through `_content/<package>/` at root and hosted
  subpaths.
- Verify version-matched JS/WASM assets across upgrade, downgrade, stale-cache,
  and hard-refresh scenarios; mismatches fail explicitly.
- Confirm source models, paint documents, proprietary CAD inputs, corpus
  fixtures, and generated user textures do not enter the NuGet package.
- Treat thumbnails and saved documents as host-owned application data, not
  package caches or Tokimu engine state.

### Performance and pressure evidence

- Record brush samples, dirty pixels/tiles, texture bytes, commit count,
  document revisions, meshes, triangles, working-chart regions, and bake work.
- Compare sequential CPU controls before adding worker or thread mechanisms.
- Bound pointer-to-visible-update latency with application-supplied budgets;
  observations do not become universal renderer guarantees.
- Exercise repeated updates and staged failure without claiming physical VRAM
  reclamation unless independently observable.
- Browser workers and native parallel execution require their own execution-
  policy gates; the campaign must not spawn private pools per domain.

## Fixtures And Evidence Policy

- Start with a tiny first-party or lawfully redistributable triangulated mesh,
  explicit output UVs, and a high-contrast texture.
- Add one deliberately rotated output island and one different-seam witness.
- Add multi-mesh evidence only at Stage 5.
- Retain source hashes, preparation policy, triangle/UV correspondence, chart
  revision, paint-document revision, and structural fingerprints.
- Visual images are review aids. They do not replace semantic identity,
  correspondence, containment, and terminal-lifecycle assertions.
- CAD B-rep, STEP topology, source parametric surfaces, and proprietary models
  are outside the first campaign denominator.

## Architectural Stop Conditions

Pause and open or update an Architectural Review before:

- admitting stable source/prepared/surface/chart identity vocabulary;
- changing the stable renderer mesh from one UV stream to multiple UV streams;
- adding a public unwrap, pack, bake, seam, brush, layer, mask, or paint-
  document contract;
- making the renderer own painting, chart, source-format, or CAD semantics;
- making a GPU/provider handle durable document identity;
- adding render targets, renderer readback, compute painting, or a render graph;
- admitting broad material/PBR channel semantics, normal-map baking, or a
  material graph;
- introducing native threads or browser workers outside ADR-0006 policy;
- defining cross-mesh adjacency or continuity from proximity alone;
- changing TypeScript/C# public package transactions; or
- retaining or redistributing source data without established provenance.

## Falsifiers

The campaign should park or revise its direction if:

- surface identity cannot survive ordinary importer preparation changes;
- a working chart cannot map deterministically to output UVs without becoming
  the authoritative document;
- failed edits or bakes can corrupt the last-known-good document or texture;
- native and browser paths require incompatible document semantics;
- texture-update amplification makes interactive painting unjustifiable under
  measured workloads;
- multi-mesh charting requires CAD/source-specific meaning in shared renderer
  contracts; or
- the working chart provides no measurable workflow benefit over output-UV
  painting for the selected real caller.

## Parking Disposition

This campaign is intentionally parked after the design record. No crate,
product, trait, public API, renderer feature, fixture acquisition, or executable
consumer is authorized by this document.

Activation begins only when a maintainer explicitly selects Stage 0 and its
start gate is satisfied. Work should proceed one stage at a time; completing a
stage does not implicitly authorize the next stage or admit its provisional
vocabulary.

## References

- [`On CAD Painter App`](../../../docs/Conversations/On%20CAD%20Painter%20App.md)
- [`Tokimu Software Design Document`](../../../docs/Tokimu%20Software%20Design%20Document.md)
- [`Tokimu Asset Viewer`](../../../products/tokimu-asset-viewer/README.md)
- [`ADR-0006 Native Execution Policy`](../../../docs/ADR/ADR-0006-native-execution-policy.md)
- [`ADR-0012 Supplied Mesh Texture Coordinates`](../../../docs/ADR/ADR-0012-supplied-mesh-texture-coordinates-and-sampling-policy.md)
- [`ADR-0017 Observable Terminal Failure`](../../../docs/ADR/ADR-0017-observable-terminal-failure-and-host-crash-conformance.md)
- [`ADR-0018 Atomic Resource-Set Replacement`](../../../docs/ADR/ADR-0018-atomic-staged-render-resource-set-replacement.md)
- [`ADR-0019 Texture-Content Replacement`](../../../docs/ADR/ADR-0019-fixed-descriptor-set-scoped-texture-content-replacement.md)
- [`ADR-0020 Mesh-Content Replacement`](../../../docs/ADR/ADR-0020-set-scoped-mesh-content-replacement.md)
- [`AR-0011 Canonical Asset Output`](../../../docs/Architectural%20Reviews/AR-0011-tosumu-backed-tasset-canonical-asset-output.md)
