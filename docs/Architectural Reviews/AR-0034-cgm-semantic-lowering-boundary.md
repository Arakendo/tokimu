# AR-0034: CGM Semantic Lowering Boundary

| Field | Value |
| --- | --- |
| Status | Incubating |
| Opened | 2026-08-21 |
| Last reviewed | 2026-08-21 |
| Scope | Presentation-geometry capability / external-format adapter |
| Trigger | The pinned WebCGM corpus reaches finite provider-neutral paths, but CGM mesh and enabled clipping require unresolved source-semantic interpretation. |
| Related ADRs | ADR-0003, ADR-0004, ADR-0012, ADR-0013 |
| Related evidence | `cgm-corpus`, `presentation-geometry-corpus`, AR-0001, selected WebCGM fixtures |
| Admission exception | None |

## Architectural Question

Before CGM can produce mesh evidence, may a bounded CGM importer translate
explicit source fill, edge, colour, and enabled rectangular clipping semantics
into existing provider-neutral presentation contracts, or does the evidence
require a new semantic contract?

## Context

`cgm-corpus` currently owns binary decoding, CGM picture lifecycle, ordered
attribute/control state, primitive records, direct and explicitly table-backed
colour observations, and source provenance. It lowers selected primitives into
finite `VectorPath` records while retaining CGM-owned fill, edge, stroke, and
clip intent beside those paths. It intentionally stops before mesh production.

That stop is deliberate. A CGM closed contour plus `INTERIOR STYLE SOLID` is
not by itself a provider-neutral fill command: source defaults, bundles,
palette resolution, edge visibility/width, and enabled clipping determine the
meaning of an eventual presentation operation. Similarly, a decoded clip
rectangle with `CLIP INDICATOR OFF` is source evidence, not clipping execution.
`CLIPNG01` retains an explicit `OFF` control. `CLIPNG02` and `CLIPNG04` retain
rectangles but no explicit indicator record, although the pinned suite
documentation describes their intended indicator as `on`. The public FIPS 128
CGM profile text records that `CLIP INDICATOR` defaults to `on`; that resolves
the absence as CGM importer semantics, not a shared-geometry default.
`CLIPNG04` supplies the required subset-rectangle/clipped-result witness in
the suite documentation. Its affected rectangle explicitly has a visible
edge, however, so it cannot also serve as the proposed no-edge fill witness.

AR-0001 already incubates provider-neutral paths, fill topology, tessellation,
and rectangular clipping. This review must determine whether constrained CGM
semantics can honestly lower into those existing concepts. It must not turn
CGM element/state vocabulary into shared vector or renderer APIs.

## Trigger And Evidence

- Corpus examples: all 27 selected WebCGM fixtures inspect deterministically;
  13 selected cases reach the source-to-vector boundary and one polygon-set
  case reaches an explicit vector boundary.
- Automated tests: source records preserve exact element index/offset and
  ordered picture-local attribute/control snapshots; all admitted paths are
  finite with topology and source provenance assertions.
- Shared geometry evidence: the `INTSTL01` self-intersection at source element
  35 / byte offset 350 now tessellates as 68 finite non-degenerate triangles
  after the generic nonzero-fill repair. This proves a tessellator regression,
  not CGM mesh admission.
- Source state evidence: explicit solid interior, explicit direct and
  picture-local indexed colours, edge visibility, edge/line widths, caps,
  joins, and clip controls are retained. CGM defaults, bundles, missing
  palettes, paint selection, and enabled clipping execution are not resolved.
- CGM default-state evidence: FIPS PUB 128, Appendix E.4.4, states that the
  default `CLIP INDICATOR` value is `on`. `webCGMsuite.xml` identifies `CLIPNG02` as
  `CLIP INDICATOR = 'on'` with a full-extent rectangle and `CLIPNG04` as `on`
  with a subset rectangle and clipped result. Both binary files omit an
  explicit indicator record. The omission is therefore preserved as raw
  provenance; the documented default is sufficient evidence for a later
  importer-owned CGM profile resolver, which is not implemented yet.
- Reference provenance: all selected cases have pinned upstream source and
  reference-image identities. The PNGs are source evidence only, not Tokimu
  rendering or differential-image authority.
- Missing evidence: no importer-resolved enabled clip result, independent
  consumer request for CGM paint/edge semantics, or stable provider-neutral
  CGM paint translation has been tested.
- Upstream selection audit: a corpus-private scan of the 353 pinned upstream
  CGM files found no successfully inspected primitive that combines closed
  geometry, explicit solid fill, an explicitly resolvable fill colour,
  explicit hidden edge, and a non-`Off` clip rectangle. The requested
  composite profile is therefore not already available as one upstream witness.

## Ownership Analysis

- CGM importer ownership: encodings, elements, profile rules, picture
  lifecycle, ordered attributes/controls, defaults/bundles/palette rules, and
  source diagnostics/provenance.
- Presentation-geometry ownership: provider-neutral path topology, accepted
  fill rule, stroke expansion, rectangular clip contract, tessellation, and
  mesh data.
- Renderer ownership: execution, GPU resources, sampling/depth/alpha behavior,
  and physical resource lifetime.
- Corpus ownership: fixture selection, stage assertions, artifacts, and
  evidence labels.

No proposal may make presentation geometry own CGM defaults, bundles, element
identifiers, colour-table grammar, or picture state. No proposal may make the
renderer infer CGM paint or clipping policy from raw importer records.

## Dependency Direction

```text
Current:
CGM source -> CGM inspection/state -> CGM primitive lowering -> VectorPath
                                                          -> honest mesh stop

Candidate:
CGM source -> CGM semantic resolution -> existing provider-neutral
             fill/edge/rectangular-clip input -> tessellation -> mesh
```

The candidate direction remains one-way. `ui-tools` and renderer code must not
depend on `cgm-corpus`, CGM types, or WebCGM fixtures.

## Alternatives Considered

### Alternative A: Preserve Source State And Stop At Vector Paths

- Benefits: current honest boundary; no unproven semantic translation.
- Costs: CGM cannot provide mesh or image corpus evidence.
- Failure mode: importer-specific work accumulates without testing whether the
  shared geometry boundary can represent a stateful producer.

### Alternative B: Translate A Bounded Explicit CGM Profile Into Existing Contracts

- Benefits: reuses AR-0001 path/fill/tessellation and rectangular-clip
  semantics; keeps CGM grammar at the importer boundary.
- Costs: requires precise source-default, palette, edge, and clip evidence;
  may split fill, edge, and clip translation into separate constrained slices.
- Failure mode: an apparently small adapter guesses source behavior or promotes
  a CGM-specific policy as generic presentation meaning.

### Alternative C: Add A General Shared CGM Paint Or Mutable Style Contract

- Benefits: one apparent vocabulary for format state.
- Costs: imports external-format semantics into a provider-neutral capability
  before independent consumers justify them.
- Failure mode: shared vector/renderer APIs acquire defaults, bundles, or
  palette behavior that only CGM needs.

### Alternative D: Render CGM Directly From The Importer

- Benefits: can produce pixels quickly.
- Costs: duplicates fill, edge, clipping, mesh, and renderer integration.
- Failure mode: creates a parallel presentation pipeline and hides the shared
  boundary question.

## Findings

1. The current importer/vector boundary is sound: CGM source state and
   provenance remain importer-owned, while shared vector paths remain free of
   CGM vocabulary.
2. `INTSTL01` establishes that the shared nonzero tessellator can process one
   selected source contour without degenerates. It does not establish that CGM
   chooses nonzero fill, a fill colour, an edge operation, or a clip operation.
3. Existing rectangular clipping and fill machinery are candidates for reuse,
   not authority to reinterpret CGM controls.
4. The selected clipping fixtures establish the CGM default needed by an
   importer-owned effective-state resolver: absent `CLIP INDICATOR` is `On`
   for this profile, while explicit `Off` remains `Off`. The resolver remains
   unimplemented. `CLIPNG04` is a valid enabled-rectangle clipping witness,
   but its visible-edge state excludes it from a no-edge fill profile.
5. A new shared contract is not yet justified. The first investigation must
   determine whether existing provider-neutral inputs are sufficient.
6. Mesh, image, and reference-PNG comparison remain unadmitted until semantic
   resolution is independently evidenced and stage attribution is complete.

## Disposition

**Incubating.** Continue CGM source/vector corpus work, but do not create mesh
output, execute clipping, or add a shared paint/edge API yet. The
suite-documented subset-rectangle witness is now pinned and its default-state
rule is evidenced for a future CGM-boundary resolver. Before a composite
fill-and-clip experiment, select or add an upstream fixture that also has
explicit solid fill, resolved colour, and explicit no-edge state. Open a
separate review if that experiment demonstrates that existing fill, edge, or
clip inputs are insufficient.

## Consequences

- CGM remains an example-side, evidence-producing external-format adapter.
- The current vector-only artifacts remain the authoritative CGM output.
- Any future paint-to-mesh experiment must identify its precise CGM source
  premise, provider-neutral input, expected stage, and failure containment.
- Upstream reference images may guide fixture selection or manual inspection,
  but cannot replace source, semantic, vector, or mesh assertions.

## Required Follow-Up

- [x] Add a pinned upstream fixture with a suite-documented `CLIP INDICATOR ON`
      and a geometry outcome that distinguishes enabled clipping from no
      clipping. `CLIPNG04` is retained as source-only evidence with its exact
      source/reference hashes and subset rectangle; its omitted binary
      indicator is retained as provenance; the documented CGM default supports
      a later importer-owned effective-`On` resolver.
- [ ] Write a corpus-private explicit-source paint/edge resolution proposal;
      distinguish explicit values from CGM defaults, bundles, and missing
      palette entries.
- [ ] Select an upstream fixture whose one primitive simultaneously carries
      explicit solid fill, a resolved explicit colour, explicit hidden edge,
      and the enabled subset rectangle, or deliberately define a multi-fixture
      control matrix. The 353-fixture upstream audit found no such single
      successfully inspected primitive. `INTSTL01` supplies the first three
      paint/edge facts; `CLIPNG04` supplies enabled subset clipping but has a
      visible edge.
- [ ] Test whether one explicit solid-fill, no-edge, enabled-rectangle profile
      can lower through existing provider-neutral contracts without CGM types.
- [ ] Add mesh-stage failure attribution before any CGM mesh success claim.
- [ ] Obtain a second, independent producer or consumer before admitting a new
      shared fill, edge, or clipping contract.

## Reopening Triggers

- An enabled-clip fixture establishes a result that existing rectangular clip
  semantics cannot represent.
- A bounded explicit CGM profile succeeds through existing contracts with
  source, vector, mesh, and diagnostic evidence.
- Two independent producers require the same missing paint, edge, or clipping
  semantic.
- A proposed adapter requires a CGM type or provider object to cross into
  shared geometry or renderer APIs.
- Existing provider-neutral semantics cause a falsifiable mismatch against
  pinned CGM source evidence.

## Review History

### Cycle 1 -- 2026-08-21

- Status entering review: Proposed
- New evidence: 26 pinned binary fixtures, 13 source-to-vector cases,
  preserved source-state/provenance, the `INTSTL01` tessellator regression
  repair, explicit `CLIPNG01` controls, and `CLIPNG02` suite documentation
  that exposes a default-state question without a clipped-output witness.
- Participants or reviewers: maintainer and Codex
- Findings: the remaining CGM blocker is semantic interpretation, not binary
  decoding or generic vector geometry. Existing shared contracts are plausible
  reuse candidates but have not earned authority over CGM source state.
- Disposition: Incubating; authorize evidence acquisition and corpus-private
  translation study only.
- Resulting ADR or documentation change: none.

### Cycle 2 -- 2026-08-21

- Status entering review: Incubating
- New evidence: the local pinned suite identifies `CLIPNG04` as an enabled
  subset-rectangle clipping case with a clipped geometry/cell-array reference
  outcome. Its source and reference hashes are now in the selected manifest;
  the importer retains the exact subset rectangle and observes that the binary
  omits an explicit indicator record.
- Findings: the source witness is sufficient to falsify a future clipping
  experiment, but it does not supply CGM paint, edge, raster, or mesh
  semantics.
- Disposition: remain Incubating; source evidence acquired, execution remains
  deliberately unadmitted.
- Resulting ADR or documentation change: none.

### Cycle 3 -- 2026-08-21

- Status entering review: Incubating
- New evidence: the publicly available FIPS PUB 128 CGM profile text records
  that the default `CLIP INDICATOR` is `on`. This independently corroborates
  the WebCGM suite's documented `on` state for `CLIPNG02` and `CLIPNG04` when
  their binary source omits the control record.
- Findings: effective clip-indicator resolution belongs wholly to the CGM
  importer/profile layer. The raw record remains absent in provenance; if a
  later bounded profile adds the resolver, shared geometry receives only its
  already-resolved generic rectangular clip input. `CLIPNG04` cannot be the
  entire proposed fill candidate because its affected geometry specifies a
  visible edge.
- Disposition: remain Incubating; the enabled-clip default has source evidence
  but no executable resolver, while a single-profile fill/no-edge/clip witness
  and mesh-stage attribution remain open.
- Resulting ADR or documentation change: none.

### Cycle 4 -- 2026-08-21

- Status entering review: Incubating
- New evidence: a corpus-private scan of all 353 pinned upstream CGM files
  searched successfully inspected primitives for one source-level composite of
  closed geometry, explicit solid fill, explicitly resolvable colour, explicit
  hidden edge, and a non-`Off` clip rectangle. It found none.
- Findings: joining `INTSTL01` paint/edge evidence with `CLIPNG04` clipping
  evidence would manufacture a source profile that no retained upstream
  primitive demonstrates. The next experiment needs either a deliberately
  documented multi-fixture control matrix or a newly acquired upstream
  composite witness.
- Disposition: remain Incubating; do not implement a composite paint/clip
  adapter on stitched source semantics.
- Resulting ADR or documentation change: none.

## References

- `docs/Architectural Reviews/AR-0001-shared-vector-presentation-geometry.md`
- `docs/ADR/ADR-0003-capability-ownership-boundary.md`
- `docs/ADR/ADR-0012-supplied-mesh-texture-coordinates-and-sampling-policy.md`
- `docs/ADR/ADR-0013-textured-surface-alpha-and-depth-policy.md`
- `docs/Libraries/cgm-corpus-testing.md`
- [FIPS PUB 128, Appendix E.4.4: CGM clipping default](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub128.pdf)
- `corpus/lib/cgm-corpus`
- `corpus/lib/presentation-geometry-corpus`
