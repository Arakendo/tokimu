# AR-0038: Directional Light And Viewer Orbit Ownership

| Field | Value |
| --- | --- |
| Status | Incubating — explicit direction-only binding prototype implemented |
| Opened | 2026-08-29 |
| Last reviewed | 2026-08-29 |
| Scope | Foundational presentation semantics and Asset Viewer frontend |
| Trigger | Rotating the Asset Viewer GLB/FBX box changes the view but leaves face illumination attached to the model |
| Related ADRs | ADR-0003, ADR-0012, ADR-0014, ADR-0018 |
| Related evidence | Asset Viewer GLB/FBX witnesses, `PipelineKind::LitColor3d`, AR-0028, AR-0029, Asset Viewer plan |
| Admission exception | None |

## Architectural Question

Does Tokimu need a narrow provider-neutral directional-light presentation
contract, or should the Asset Viewer first own a product-private camera light
while its object-centric orbit controls continue to be realized by camera
movement?

## Context

`PipelineKind::LitColor3d` currently sounds more complete than its contract. Its
built-in shader contains one hard-coded direction and Lambert-like ambient plus
diffuse shading. The shader receives positions and normals, but no light
resource, light identity, color, intensity, space, or lifecycle.

The Asset Viewer realizes its object-centric `orbit` interaction by moving the
camera around stationary, source-prepared geometry. Mesh normals remain in the
same world orientation. The hard-coded light direction also remains in world
space, so each model face keeps the same illumination while the camera moves.
That behavior is internally consistent for a stationary object under a
stationary world light, but it conflicts with the interaction's user-facing
impression that the object itself is being rotated for inspection.

The Asset Viewer plan explicitly retains lighting as an unproven GLB/FBX
presentation detail. Adding a light binding, changing the stable camera uniform,
or admitting a general 3D instance transform would each select new shared
meaning. This review prevents that choice from entering through a local shader
repair.

## Trigger And Evidence

- Corpus examples: `hello-3d-mono`, `hello-3d-stereo`, `hello-glb`, and the
  Asset Viewer use `PipelineKind::LitColor3d`.
- Product witness: orbiting the Asset Viewer box changes visible faces while
  the brightness assigned to each face remains unchanged.
- Source audit: the built-in shader hard-codes
  `normalize(vec3<f32>(0.35, 0.85, 0.45))`, uses a fixed `0.20 + diffuse *
  0.80` response, and forwards normals without transforming them.
- Binding audit: the standard shader layout contains material color/texture,
  the existing two-dimensional instance parameters, and one camera
  view-projection matrix. There is no light binding.
- Camera audit: Asset Viewer orbit updates `SurfaceCameraProfile::RigidModel`
  and uploads a replacement camera; it does not rotate model geometry.
- Independent consumers: several corpus callers use the built-in lit pipeline,
  but only the Asset Viewer currently supplies direct interaction pressure for
  inspection lighting.
- Missing evidence: no native/browser witness compares illumination under
  object rotation, camera orbit, and light movement; no second caller requires
  configurable light semantics; textured lighting and imported PBR semantics
  remain unproven.

## Ownership Analysis

The renderer may own provider-neutral presentation inputs needed by a built-in
lighting operation. A WGPU adapter may own buffers, bind groups, shader
realization, numerical upload layout, and provider diagnostics. The Asset
Viewer may own an inspection policy such as keeping a lamp near the viewer.

None of these layers may reinterpret GLB/FBX material or light nodes, mutate
source geometry, own simulation/world truth, or claim physically based
rendering from this experiment. A camera light is a viewer presentation policy,
not a source light and not evidence that camera state owns world illumination.

## Dependency Direction

```text
Current:

mesh positions + world-space normals
    -> LitColor3d hard-coded shader constants
camera orbit
    -> view-projection upload only

Candidate shared direction:

caller-owned light observation or product policy
    -> narrow tokimu-render light presentation value
    -> provider-private light binding and shader realization

Candidate product-private control:

Asset Viewer camera profile
    -> product-private inspection-light direction
    -> feature-gated viewer shader/provider experiment
```

No light or provider object belongs in `tokimu-core`. No WGPU type may cross
the renderer boundary.

## Alternatives Considered

### Alternative A: Retain The Hard-Coded World Light

- Benefits: no API, resource, binding, or lifecycle change; current output is
  physically coherent for a stationary model and stationary light.
- Costs: inspection orbit continues to look like shading is painted onto the
  object; the `LitColor3d` name continues to conceal fixed policy.
- Failure mode: callers infer configurable or camera-relative lighting that
  does not exist.

### Alternative B: Product-Private Camera Light

- Benefits: matches common model-viewer inspection behavior; supplies a narrow
  visual witness without defining general scene lighting.
- Costs: requires a truthful way to provide camera-relative illumination to
  the shader without corrupting the camera matrix or source normals.
- Failure mode: a viewer convenience becomes an undocumented shared shader or
  camera-uniform contract.

### Alternative C: Provider-Neutral Directional Light

- Benefits: gives the existing lit pipeline an explicit input; can distinguish
  world-, view-, or caller-resolved direction and can support independent
  consumers.
- Costs: introduces light value, coordinate-space, binding, update, default,
  absence, and lifecycle decisions before broad evidence exists.
- Failure mode: a minimal directional input grows prematurely into scene
  lights, shadows, attenuation, PBR, or a lighting graph.

### Alternative D: True Three-Dimensional Object Transform

- Benefits: object-centric controls would actually rotate model geometry and
  normals beneath a stationary world light.
- Costs: Tokimu currently exposes only a bounded two-dimensional instance
  transform; admitting 3D model transforms is a separate reusable contract.
- Failure mode: lighting pressure silently selects transform hierarchy,
  normal-matrix, nonuniform-scale, and source-node semantics.

### Alternative E: Import GLB/FBX Lights And Materials

- Benefits: may eventually reproduce authored appearance.
- Costs: conflates a basic inspection-light need with source-format material,
  light-node, color-space, and PBR interpretation.
- Failure mode: the Asset Viewer claims source-faithful rendering before the
  importer and presentation boundaries are admitted.

## Findings

The observed invariant shading is explained by current code and is not a lost
normal stream: GLB/FBX preparation supplies finite normals, the model remains
stationary, and both normals and the hard-coded direction stay in world space.

The current shader nevertheless lacks an explicit light contract. Treating the
view-projection matrix as a normal transform would mix projection with
direction semantics and is rejected as a workaround. Rewriting source normals
on every camera move would also confuse presentation policy with source-derived
geometry and resource replacement.

Alternative B is the smallest first experiment. Alternative C remains the
leading shared-contract candidate only if the product-private experiment and
an independent caller require the same directional-light meaning. Alternative
D is related but must not be admitted as a side effect of this review.

## Disposition

**Incubating.** Authorize a corpus/product-private camera-light experiment and
comparison witness. Do not yet add a stable light resource, widen the camera
uniform, admit a 3D instance transform, or claim imported-light/PBR fidelity.

## Consequences

- Asset Viewer GLB/FBX presentation remains `partial` while lighting semantics
  are incubating.
- `LitColor3d` remains compatible during the experiment; any product-private
  shader must be clearly labeled and feature/test scoped.
- The experiment must name the light's coordinate space and show illumination
  changing independently from mere visibility changes as the inspection view
  or object orientation changes.
- Existing 2D, textured, cutout, DOOM, and custom-shader paths must remain
  unchanged.

## Required Follow-Up

- [x] Add a CPU semantic shadow that compares a fixed normal under stationary
      world light, camera-relative inspection light, and explicit object
      rotation.
- [x] Build one product/corpus-private browser WGPU camera-light witness without
      changing the stable shader binding or camera contract.
- [x] Record native or headless structural evidence for the same illumination
      calculation.
- [x] Verify that failed light preparation preserves the last committed
      presentation and its completeness/warnings.
- [x] Identify one independent non-Asset-Viewer caller before considering a
      stable provider-neutral directional-light value.
- [x] Review whether a truthful provider experiment is possible through
      existing custom-shader/material seams; reopen before widening a stable
      binding layout.
- [ ] If shared admission is later selected, update the SDD and add an ADR that
      explicitly bounds direction, coordinate space, color/intensity, update
      authority, and non-goals.

## Reopening Triggers

- a second independent caller needs the same explicit directional-light input;
- the product-private experiment cannot be expressed without a stable binding
  or camera-uniform change;
- true object transformation is independently admitted and changes the
  smallest viable solution;
- textured 3D presentation requires the same lighting contract; or
- native and browser providers cannot preserve the same bounded calculation.

## Review History

### Cycle 1 -- 2026-08-29

- Status entering review: Proposed
- New evidence: Asset Viewer orbit observation and source/binding audit.
- Participants or reviewers: Tokimu maintainer and Codex.
- Findings: current shading is a hard-coded world-light result; no explicit
  light contract exists; camera orbit is not object rotation.
- Disposition: Incubating; authorize only a product/corpus-private camera-light
  experiment.
- Resulting ADR or documentation change: none.

### Cycle 2 -- 2026-08-29

- Status entering review: Incubating.
- New evidence: a product-private CPU shadow proves that stationary world
  lighting remains invariant across camera yaw, while camera-relative light
  and explicit object rotation each change the same face's bounded Lambert
  intensity.
- Seam audit: the current custom-shader surface provides material
  color/texture, a two-dimensional instance transform, and a combined
  view-projection matrix. It cannot receive a truthful camera-relative light
  direction without repurposing an existing semantic binding, mixing
  projection into normal transformation, recompiling/replacing the resource
  set for every view change, or widening the stable binding contract.
- Findings: the semantic comparison is demonstrated, but a live product
  witness is correctly blocked at the stable renderer binding gate. Existing
  material, texture, instance, and camera values must not be used as disguised
  light storage.
- Disposition: remain Incubating and return for review before changing the
  binding layout or admitting a light update transaction.
- Resulting ADR or documentation change: none.

### Cycle 3 -- 2026-08-29

- Status entering review: Incubating.
- Maintainer selection: prototype an explicit direction-only light binding;
  do not make camera, material, texture, or instance data secretly carry light
  meaning.
- Implementation evidence: feature-gated `tokimu-render` now validates and
  normalizes one `ExperimentalWorldDirectionalLight`, exposes its binding as a
  distinct shader semantic at group 3, and updates its WGPU uniform without
  camera, mesh, material, pipeline, command, or resource-set replacement.
- Product evidence: Asset Viewer GLB/FBX load derives a world-space inspection
  direction from its product-private camera policy. Subsequent orbit commits
  report the direction, provider buffer-write status, and unchanged resource
  set before presenting.
- Independent caller: `hello-3d-mono` supplies an explicit stationary
  world-space direction while independently rotating cube positions and
  normals. It does not derive lighting from its camera.
- Failure containment: non-finite and zero directions reject while constructing
  the candidate value, before any provider update can occur. The update method
  accepts only a validated value.
- Validation: 70 feature-enabled `tokimu-render` tests and its compile-fail
  authority test pass; 8 Asset Viewer tests pass; native `hello-3d-mono`
  compiles under strict Clippy; wasm32 Asset Viewer compilation and release
  binding generation pass.
- Browser status: release browser assets were generated and the local witness
  served, but the browser-control runtime could not start. No live visual or
  externally observed terminal-success claim is made for this cycle.
- Findings: the narrow binding and independent-update mechanics are viable.
  Actual-browser visual/terminal evidence remains the admission blocker; the
  experimental names and feature gate remain appropriate.
- Disposition: remain Incubating pending the live browser witness and review of
  the final stable name/update surface. No light color, intensity, multiple
  lights, shadows, PBR, or imported-light semantics are admitted.
- Resulting ADR or documentation change: none.

### Cycle 4 -- 2026-08-29

- Status entering review: Incubating; live browser replay of the Cycle 3
  prototype.
- Browser failure evidence: the SVG witness initially presented, then the
  viewer surface became background-only when the GLB/FBX `LitColor3d`
  pipelines were compiled. WebGPU reported that fragment-stage group 3,
  binding 0 was not visible in the supplied vertex-only layout. Subsequent
  invalid pipelines produced invalid command buffers, and the PNG containment
  probe correctly failed with
  `capture-experiment-contained-only-background`. The unrelated favicon 404
  is not attributed as a renderer failure.
- Finding: pipeline tuple ordering and set-scoped light authority were intact.
  The directional-light layout constructor had reused the vertex-only
  camera/instance uniform-layout helper even though the light is consumed by
  the fragment shader.
- Ordinary implementation repair: the experimental directional-light layout
  now declares an explicit fragment-visible uniform binding rather than
  inheriting camera/instance visibility.
- Validation after repair: 71 feature-enabled `tokimu-render` tests plus its
  compile-fail authority test pass; 8 Asset Viewer tests pass; strict targeted
  renderer and Asset Viewer Clippy pass; wasm32 compilation and release WASM
  binding generation pass.
- Browser replay evidence: the rebuilt release witness presents the GLB box
  again, remains interactive through object-centric orbit, and visibly changes
  face illumination with the camera-relative inspection direction. The earlier
  background-only failure remains retained rather than being erased by the
  successful replay.
- Terminal status: this manual visual replay did not run under an observer
  outside the browser failure domain. No ADR-0017 terminal-success claim is
  inferred from the screenshot or continued interactivity.
- Disposition: the repaired live visual gate passes. Remain Incubating pending
  externally observed terminal closure and review of the final stable
  name/update surface.
- Resulting ADR or documentation change: none.

## References

- `crates/tokimu-render/src/pipeline.rs`
- `crates/tokimu-render/src/shader.rs`
- `products/tokimu-asset-viewer/src/tokimu-asset-viewer-wasm/src/lib.rs`
- `docs/ADR/ADR-0003-capability-ownership-boundary.md`
- `docs/Architectural Reviews/AR-0028-coordinate-frame-handedness-and-directional-conformance.md`
- `docs/Architectural Reviews/AR-0029-camera-view-and-projection-construction-ownership.md`
- `docs/Plans/Asset-Viewer/embeddable-wasm-cad-asset-viewer.md`
