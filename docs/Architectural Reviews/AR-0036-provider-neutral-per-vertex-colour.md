# AR-0036: Provider-Neutral Per-Vertex Colour

| Field | Value |
| --- | --- |
| Status | Under Review |
| Opened | 2026-08-27 |
| Last reviewed | 2026-08-27 |
| Scope | Presentation geometry / renderer capability / external-format adapters |
| Trigger | A fidelity-gated VRML97 witness has per-vertex colours that cannot lower through the current provider-neutral `Mesh`. |
| Related ADRs | ADR-0003, ADR-0012 |
| Related evidence | `vrml97-corpus`, `gltf-corpus`, AR-0011, AR-0022, `docs/roadmap.md` |
| Admission exception | None |

## Architectural Question

Does Tokimu own an optional provider-neutral per-vertex colour stream aligned
with mesh positions, or should source formats retain that data without generic
mesh lowering until a broader vertex-attribute contract is earned?

## Context

`tokimu-render::Mesh` currently owns triangle-list positions, normals, and an
optional position-aligned texture-coordinate stream. It has no vertex-colour
stream or general vertex-layout descriptor.

The selected VRML97 `per-vertex-color` fixture now preserves complete ordered
`coordIndex`, `Coordinate.point`, and `Color.color` arrays. Its fidelity gate
also proves that `colorIndex` and `colorPerVertex` are omitted in both the
pinned X3D source and derived VRML97, authorizing the normative per-vertex
binding for that selected case. Source observation is complete, but preparation
stops before applying the colours because the generic mesh cannot express the
result.

This is not solely VRML vocabulary. The pinned Khronos `BoxVertexColors` GLB
witness independently decodes 24 `COLOR_0` values as provider-independent
RGBA source data. It likewise stops before renderer mesh lowering. The roadmap
also anticipates optional vertex colour, but roadmap intent is not admission
evidence and its description predates the current three-dimensional `Mesh`.

## Trigger And Evidence

- VRML source evidence: eight source points, six contours, and eight RGB
  colours are retained with complete ordered source-to-derived equivalence.
- VRML binding evidence: selected `colorIndex` and `colorPerVertex` fields are
  proven absent on both sides, so this witness uses the VRML97 normative
  per-vertex default. No binding has yet been applied.
- GLB source evidence: `BoxVertexColors.glb` independently retains 24 RGBA
  `COLOR_0` values aligned with its decoded primitive positions.
- Current shared contract: `Mesh` validates only positions, normals, and
  optional UV alignment. WGPU upload and shader validation likewise have no
  colour vertex semantic.
- Existing renderer colour: materials and command overrides supply uniform
  colour. They cannot preserve one colour per prepared vertex.
- Automated validation: VRML source observation, default Box preparation, and
  default IndexedFaceSet preparation pass natively and for WASM; full workspace
  tests pass before this review opens.
- Missing evidence: no native/browser presentation of one vertex-colour mesh,
  no shader semantic, no provider upload path, no interpolation conformance,
  and no decision on RGB-to-RGBA alpha or colour-space interpretation.

## Ownership Analysis

- Source adapters own format grammar, source identities, binding/index rules,
  defaults, component encodings, and provenance.
- Presentation geometry may own one colour value aligned with each prepared
  mesh position if independent consumers prove that meaning is stable.
- Shader and material contracts own whether a pipeline consumes vertex colour
  and how it combines with material/texture inputs.
- Renderer backends own buffer packing, vertex formats, interpolation
  realization, and GPU resources.

The generic mesh must not own VRML `Color`, glTF `COLOR_0`, source indices,
palette rules, or source colour-space defaults. A colour stream must not imply
that every shader consumes it.

## Dependency Direction

```text
Current:

VRML / GLB source colour
    -> importer-owned arrays
    -> honest preparation stop

Candidate:

source-specific binding
    -> prepared position-aligned generic colour stream
    -> shader-declared vertex-colour semantic
    -> backend vertex-buffer realization
```

No renderer code may depend on VRML or glTF types. No source adapter may choose
backend vertex formats or shaders.

## Alternatives Considered

### Alternative A: Keep Vertex Colour Source-Only

- Benefits: no stable contract change; preserves current honest boundary.
- Costs: two source producers cannot reach ordinary mesh presentation without
  losing colour.
- Failure mode: repeated importers grow private preparation stops around a
  broadly useful but never admitted attribute.

### Alternative B: Add One Optional Position-Aligned RGBA Stream To `Mesh`

- Benefits: mirrors the existing optional UV alignment rule; sufficient for
  the demonstrated VRML and GLB source shapes after importer-owned expansion.
- Costs: requires validation, shader semantic, WGPU upload, native/browser
  evidence, and an explicit colour-space/alpha boundary.
- Failure mode: the apparently narrow stream silently dictates colour
  encoding, interpolation, material combination, or shader behavior.

### Alternative C: Admit A General Named Vertex-Attribute Layout

- Benefits: could cover colour and future tangent, joint, weight, or custom
  attributes without repeatedly extending `Mesh`.
- Costs: substantially larger public vocabulary with no demonstrated authored
  shader consumer and many unresolved format/type rules.
- Failure mode: one colour witness prematurely selects a general vertex-format
  system and leaks provider layout concerns upward.

### Alternative D: Rewrite Colours As Materials Or Textures

- Benefits: uses existing renderer resources.
- Costs: changes vertex binding into topology/material splitting or synthetic
  sampling data; may amplify geometry and erase source meaning.
- Failure mode: a local workaround appears visually plausible while breaking
  identity, interpolation, or source-to-prepared attribution.

## Findings

1. Existing generic mesh meaning is insufficient for both demonstrated
   vertex-colour source producers.
2. Uniform material colour and draw overrides are not semantic substitutes for
   a position-aligned colour stream.
3. VRML provides one exact binding witness; GLB provides independent source
   pressure but not yet independent generic lowering or presentation evidence.
4. Alternative B is the smallest candidate that could express both witnesses.
   It is not yet admitted because shader consumption, alpha, colour space,
   interpolation, and cross-target realization remain unproven.
5. Alternative C is broader than the current evidence and must not be inferred
   from the older roadmap entry.
6. The corpus-private comparison confirms that the two sources converge only
   after different importer work: VRML has eight RGB values bound through
   source coordinate identity and still needs triangle-list expansion, while
   GLB exposes 24 already position-aligned decoded RGBA values.
7. Alpha provenance is not presently symmetrical. VRML `Color` has no alpha
   component; the GLB decoded representation contains opaque alpha but does not
   retain whether the source accessor was VEC3 or VEC4. Choosing RGBA as the
   generic stream is therefore plausible storage, but not yet an authorized
   statement that alpha has identical source meaning.

## Disposition

**Under Review.** Preserve vertex colours as source evidence and do not change
the stable `Mesh` or renderer contract yet. Run a corpus-private semantic
comparison and a deliberately feature-gated Alternative-B presentation proof
before selecting admission, continued incubation, or no change.

## Consequences

- VRML MVP 3 remains paused at the per-vertex-colour witness.
- Default Box and default IndexedFaceSet preparation remain valid bounded
  successes through the existing mesh contract.
- No material splitting, synthetic texture baking, or backend escape hatch is
  permitted as a VRML-local workaround.
- Normal arrays and transforms may remain source evidence while this question
  is active; they do not answer the colour contract.

## Required Follow-Up

- [x] Compare the VRML and GLB source/binding shapes in one corpus-private
      report without introducing a shared type.
- [ ] Define a feature-gated optional RGBA-stream experiment with fixed
      position alignment and explicit failure behavior.
- [ ] Define whether source RGB expansion to RGBA is importer-owned and retain
      alpha provenance.
- [ ] Define whether values are linear presentation colours, encoded source
      values, or deliberately unspecified before shader consumption.
- [ ] Prove native and browser/WASM provider realization with a shader that
      explicitly declares vertex-colour consumption.
- [ ] Retain a negative test proving a mesh colour-count mismatch rejects
      before provider upload.
- [ ] Decide whether a second prepared consumer is sufficient for narrow
      Alternative B admission or whether a non-importer caller is required.

## Reopening Triggers

This review is already active. If deferred or closed, reopen when:

- a third independent producer needs the same position-aligned colour stream;
- an authored shader or non-importer tool requires vertex colour;
- the narrow RGBA stream cannot represent one selected source without loss;
- backend evidence shows the narrow contract requires a general layout; or
- colour-space or material-combination semantics cannot remain separate.

## Review History

### Cycle 1 -- 2026-08-27

- Status entering review: Proposed
- New evidence: fidelity-gated VRML97 per-vertex colour and independent Khronos
  GLB `COLOR_0` source evidence; current `Mesh` contract audit.
- Participants or reviewers: Tokimu maintainer and Codex.
- Findings: current mesh cannot express either source stream; Alternative B is
  the narrow hypothesis, while general vertex layouts remain unearned.
- Disposition: Under Review.
- Resulting ADR or documentation change: none; stable renderer changes remain
  prohibited pending follow-up evidence.

### Cycle 2 -- 2026-08-27

- Status entering review: Under Review
- New evidence: executable corpus-private comparison of VRML RGB/source-index
  binding with GLB decoded RGBA/position alignment.
- Participants or reviewers: Codex implementation pass; maintainer review
  pending.
- Findings: common prepared-stream pressure is real, but source binding and
  alpha provenance differ. A generic RGBA stream cannot define source alpha
  meaning by itself.
- Disposition: remain Under Review.
- Resulting ADR or documentation change: none; proceed only after selecting the
  bounded alpha and colour-space premise for a feature-gated experiment.

## References

- `docs/Plans/Standalone/vrml97-importer-corpus.md`
- `docs/Libraries/vrml97-corpus-testing.md`
- `docs/Architectural Reviews/AR-0011-tosumu-backed-tasset-canonical-asset-output.md`
- `docs/Architectural Reviews/AR-0022-textured-mesh-coordinate-and-sampling-boundary.md`
- `corpus/lib/vrml97-corpus`
- `corpus/lib/gltf-corpus`
- `corpus/lib/vrml97-corpus/tests/vertex_colour_pressure.rs`
- `crates/tokimu-render/src/mesh.rs`
- `docs/roadmap.md`
