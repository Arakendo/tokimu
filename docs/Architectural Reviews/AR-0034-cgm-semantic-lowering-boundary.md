# AR-0034: CGM Semantic Lowering Boundary

| Field | Value |
| --- | --- |
| Status | Closed -- No Change; bounded product-private structural diagnostic admission accepted |
| Opened | 2026-08-21 |
| Last reviewed | 2026-09-02 |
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
   for this profile, while explicit `Off` remains `Off`. The corpus-private
   resolver preserves that raw-versus-effective distinction. `CLIPNG04` is a
   valid enabled-rectangle clipping witness,
   but its visible-edge state excludes it from a no-edge fill profile.
5. No new shared contract is justified for the demonstrated cases; existing
   provider-neutral inputs are sufficient.
6. Mesh, image, and reference-PNG comparison remain unadmitted until semantic
   resolution is independently evidenced and stage attribution is complete.
7. The first control-matrix tests demonstrate that existing generic operations
   accept the two narrow inputs independently: `INTSTL01` supplies an explicit
   solid/resolved-colour/hidden-edge fill control to the nonzero tessellator,
   and `CLIPNG04` supplies a default-resolved enabled rectangle to the generic
   clip helper. Neither test combines their source semantics or claims a CGM
   presentation result.
8. Separate P1 and C1 artifacts retain each source element, raw versus derived
   clip fact, selected generic operation, output boundary, and excluded source
   semantics. Their schema serializes an artifact label for CGM edge intent,
   rather than expanding CGM source types merely to serve JSON diagnostics.

## Reopened Product-Admission Question

The local S1000D audit exposes a later, product-owned question that does not
change the earlier shared-geometry disposition:

> May the Asset Viewer select a bounded `diagnostic-only` outline from decoded
> and fully vector-lowered CGM structure rather than from an exact source
> basename/profile constant, while rejecting any retained fact that would make
> the outline materially misleading?

The current three S1000D profiles require an exact basename plus fixed
primitive counts, coordinate family, source-colour form, and resource ceilings.
Across the protected local inventory, 199 files / 80 unique contents decode;
181 files / 73 unique contents fully vector-lower. Eighteen files / seven
unique contents stop at the explicit real-PolyBezier boundary. Only eight
copies currently pass one of the three selected product profiles.

Full vector lowering is necessary but not sufficient for presentation. It does
not by itself prove that clipping is absent or executed, that omitted text is
nonessential, that source colour resolves, that defaults replacement is
irrelevant, or that fixed diagnostic stroke and background choices cannot
mislead. The inventory also retains 8,389 deferred diagnostics, 12 source text
records, changing paint/edge facts, unknown/private elements, and resource
sizes far beyond the original small CGM fill profile.

AR-0039 now provides honest source-scoped warning attribution. It solves how a
whole-file diagnostic omission is reported; it does not decide which omissions
are safe enough to present.

### Structural-admission alternatives

#### Alternative S-A: Retain Exact Selected Profiles

- Benefits: strongest known source expectations and live evidence; no new
  product policy.
- Costs: the viewer rejects many files the importer can decode and lower.
- Failure mode: filename/profile scaffolding becomes permanent product
  capability and hides importer progress.

#### Alternative S-B: Corpus-Derived Structural Diagnostic Predicate

- Candidate inputs: one bounded picture; no unexecuted defaults replacement;
  complete finite primitive lowering; admitted open/closed topology; no
  enabled or unresolved clipping; resolvable source colour required by the
  diagnostic outline; explicit resource ceilings; and a reviewed text/paint/
  edge omission classification.
- Benefits: bases admission on current source facts rather than filename;
  reuses existing vector/stroke/provider operations; keeps `diagnostic-only`
  and source warnings explicit.
- Costs: requires a corpus-private classifier and rejection matrix before the
  product can know which omissions are materially misleading.
- Failure mode: a permissive predicate turns “fully lowerable” into an
  unsupported claim of useful or faithful CGM presentation.

#### Alternative S-C: Admit Every Fully Lowerable CGM

- Benefits: immediately exposes 73 unique contents.
- Costs: conflates geometry conversion with source presentation meaning.
- Failure mode: clips, text, paint, defaults, or controls disappear behind a
  generic diagnostic warning even when their omission changes the illustration
  materially.

#### Alternative S-D: Let The Importer Mark `diagnostic-only`

- Benefits: the importer already sees all source facts.
- Costs: moves consumer usefulness/completeness policy into the format adapter.
- Failure mode: importer output becomes a product admission decision and other
  consumers inherit Asset Viewer policy.

### Reopened findings

1. Exact basenames are evidence selectors, not a durable product capability
   boundary.
2. The 73 unique fully lowerable contents justify a structural experiment, not
   immediate product admission.
3. Alternative S-C is falsified by retained clip, text, paint, defaults, and
   unknown-control state that vector lowering intentionally does not execute.
4. Alternative S-D violates the existing ownership split: the importer owns
   facts and failures; the Asset Viewer owns whether an approximate outline is
   useful and honestly labeled.
5. Alternative S-B is the leading hypothesis. Its first implementation must be
   corpus-private and must emit a reason for every accepted and rejected unique
   content before replacing any basename gate.
6. File-wide approximation warnings should use AR-0039 source scope. Per-target
   warnings remain reserved for omissions attributable to one current target.
7. No new shared CGM, geometry, stroke, text, renderer, or diagnostic contract
   is proposed.

## Disposition

**Cycle 6 disposition: Closed -- No Change.** Existing provider-neutral fill and rectangular-clip
operations suffice for the two independently demonstrated, explicitly
attributed CGM inputs. No shared CGM paint, edge, clip, mesh, or renderer
contract is admitted. The normal CGM pipeline remains source-to-vector; P1/C1
are corpus-private generic-operation controls, not a composite CGM rendering
profile.

Cycle 24 reopens the review without changing that accepted boundary. The new
question is whether an application may label a result as partial presentation
when explicit solid fill and colour lower through existing generic operations,
while source edge meaning remains retained and visibly reported as not
rendered. No new shared geometry operation is proposed.

**Cycle 25 disposition: Closed -- No Change.** The Asset Viewer may present the
three demonstrated fill profiles through its existing `complete` / `partial` /
`unavailable` result-completeness model. `INTSTL01` is complete only for its
explicit-solid, resolved-colour, hidden-edge profile. `COLVAL01` is partial and
reports that requested visible edges are not shown. `COLTAB01` is partial and
reports that edge appearance is unresolved. The authority is consumer result
labeling, not admission of CGM mesh, edge, paint, clipping, or source-default
semantics as shared contracts.

Reopen or create a new review only if one genuine source primitive requires a
causally coupled fill, edge, clip, raster, or other presentation outcome that
existing provider-neutral operations cannot express without CGM vocabulary.

**Cycle 28 disposition: Reopened -- Incubating.** Authorize only a
corpus-private Alternative S-B classifier over the 80 unique local contents.
It must report deterministic accepted/rejected reasons, preserve the seven
real-PolyBezier boundaries, and demonstrate that clip, defaults, text,
colour/line state, resource ceilings, and unknown controls are never silently
discarded. Do not replace the Asset Viewer's exact selected profiles until the
classifier evidence is reviewed.

## Consequences

- CGM remains an example-side, evidence-producing external-format adapter.
- The ordinary CGM pipeline remains source-to-vector. Its separate P1/C1
  generic-operation controls do not alter that output boundary.
- Any future CGM paint-to-mesh experiment must identify one precise source
  premise, provider-neutral input, expected stage, and failure containment.
- Upstream reference images may guide fixture selection or manual inspection,
  but cannot replace source, semantic, vector, or mesh assertions.
- A consumer may expose the three bounded fill profiles only while the
  committed manifest, visible warning, console status, and any future capture
  metadata agree on result completeness. The current product has no PNG
  capture capability, so no capture-conformance claim is made by this cycle.
- Per-target structured warnings remain retained even when identical
  plain-language warning messages are deduplicated in the visible panel.

## Required Follow-Up

- [x] Add a pinned upstream fixture with a suite-documented `CLIP INDICATOR ON`
      and a geometry outcome that distinguishes enabled clipping from no
      clipping. `CLIPNG04` is retained as source-only evidence with its exact
      source/reference hashes and subset rectangle; its omitted binary
      indicator is retained as provenance; the documented CGM default supports
      a later importer-owned effective-`On` resolver.
- [x] Write and execute a corpus-private explicit-source paint/edge resolution
      control; distinguish explicit values from CGM defaults, bundles, and
      missing palette entries.
- [x] Deliberately define and execute a multi-fixture control matrix after the
      353-fixture upstream audit found no single composite witness. P1 and C1
      remain separate and attributable.
- [x] Test the independent explicit solid-fill/no-edge and
      enabled-rectangle-clip inputs through existing provider-neutral
      contracts without CGM types.
- [x] Retain control-stage output attribution and preserve the normal
      source-to-vector CGM boundary; no CGM mesh success claim is made.
- [x] Determine that no new shared fill, edge, or clipping contract is needed
      for the bounded controls; therefore no additional producer/consumer gate
      is required for a contract admission that is not proposed.
- [x] Decide the reopened result-completeness question: allow bounded partial
      fill presentation through the existing consumer result model without
      admitting new shared CGM semantics.
- [x] Demonstrate complete/partial manifest state, visible warning agreement,
      and console-status agreement in isolated browser witnesses.
- [x] Exercise all three profiles in the mixed-format Asset Viewer witness with
      explicit task boundaries and external terminal closure.
- [x] Build a corpus-private structural diagnostic-admission classifier over
      all 80 unique local S1000D contents; do not put the predicate in the
      importer or product yet.
- [x] Emit one deterministic acceptance/rejection reason per unique content,
      including explicit clip, defaults replacement, text, colour/line state,
      unknown-control, topology, geometry, and resource-limit findings.
- [x] Compare classifier-accepted contents against the three selected profiles
      and manually inspect at least one newly accepted content before product
      promotion. The selected-profile comparison and new-candidate bounded
      geometry probe are complete; the corrected aspect-aware live appearance
      was accepted by the maintainer.
- [ ] Reopen for disposition after the classifier establishes whether the
      predicate is useful, overly restrictive, or materially misleading.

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

### Cycle 5 -- 2026-08-21

- Status entering review: Incubating
- New evidence: the corpus-private documented-default resolver preserves raw
  absence and reports effective `On` for `CLIPNG02/04`; explicit `Off` remains
  effective `Off`. P1 successfully invokes the existing nonzero fill helper
  only after asserting `INTSTL01` source element 42's source-solid,
  resolvable-colour, and source-hidden-edge facts. C1 successfully invokes the
  existing generic rectangle clip helper for `CLIPNG04` source element 40, retains its
  source-visible edge as unexecuted state, and verifies that clipping trims the
  rectangle's left side.
- Findings: existing generic fill and rectangle-clip operations are sufficient
  for these two independent control inputs. This does not establish a unified
  CGM paint/clip lowering profile, a CGM mesh artifact, or renderer output.
- Disposition: remain Incubating; explicit control-stage artifact attribution
  exists. Keep P1/C1 separate before evaluating broader admission.
- Resulting ADR or documentation change:
  `docs/Plans/Standalone/cgm-semantic-lowering-control-matrix.md`.

### Cycle 6 -- 2026-08-21

- Status entering review: Incubating
- New evidence: P1 and C1 each retain a deterministic JSON control artifact
  with source element/offset, source versus derived state, generic operation,
  finite output boundary, and excluded semantics. `CLIPNG01` confirms that
  explicit `Off` does not execute clipping.
- Findings: the demonstrated translation boundary needs no new shared semantic
  contract. CGM-specific default/colour/edge resolution stays importer-owned;
  shared geometry receives only already-resolved generic inputs.
- Disposition: Closed -- No Change. Retain existing generic contracts and the
  normal source-to-vector CGM pipeline. A composite CGM presentation profile
  remains unadmitted pending a genuine composite source witness.
- Resulting ADR or documentation change: none.

### Cycle 7 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `CLIPNG05` is a pinned upstream multiple-area clipping witness.
  Its element 32 and element 34 open polylines retain different clip-rectangle
  snapshots, and both preserve a raw-absent indicator that the importer-owned
  documented-default resolver identifies as effective `On`.
- Findings: the existing generic axis-aligned rectangle helper is correctly
  limited to closed polygon contours. It rejects both `CLIPNG05` open paths
  with `convex clipping requires closed polygon contours`. This is not an
  importer defect and must not be bypassed with CGM-local segment clipping.
  Open-path clipping has distinct topology: one path may yield zero, one, or
  several ordered open fragments without acquiring fill or closure semantics.
- Disposition: Closed -- No Change. Retain `CLIPNG05` as an attributed
  open-path clipping falsifier. Provider-neutral open-path/segment clipping is
  identified as new pressure, but no shared capability is admitted from one
  CGM caller. A later review requires independent caller evidence or an
  explicit maintainer admission decision.
- Resulting ADR or documentation change: `docs/Libraries/cgm-corpus-testing.md`.

### Cycle 8 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `INTSTL06` is a pinned independent pattern-style fixture with
  a source-inverted VDC extent, six 8x8 pattern-table headers, per-primitive
  pattern-index snapshots, and an explicit edge-visibility transition. The
  first pattern-filled primitive retains an absent pattern index; later
  primitives retain indices 2 through 6. Its six fill primitives remain
  structurally lowerable with `SourceOther` fill intent only.
- Findings: source coordinate ordering, pattern-table records, pattern-index
  state, and edge visibility can remain importer-owned facts without a generic
  pattern, edge, or texture realization. The absent initial pattern index is
  retained rather than replaced with an importer-invented default.
- Disposition: Closed -- No Change. This adds independent source-state and
  orientation evidence only; it neither admits pattern/edge realization nor
  changes the retained open-path clipping pressure from Cycle 7.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 9 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `INTSTL03` independently retains CGM's standard empty
  interior-style source value `Other(4)` across six closed fill-area
  primitives. The first three retain explicit visible edges and the latter
  three explicit hidden edges.
- Findings: the importer preserves empty-interior and edge state precisely,
  while the existing source-only lowering intentionally reports `SourceOther`
  instead of manufacturing generic no-fill or edge presentation semantics.
- Disposition: Closed -- No Change. This is source-boundary evidence, not an
  admission of generic empty-fill or edge behavior.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 10 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `INTSTL02` is an upstream hollow-style fixture, but its six
  fill-area primitives contain no binary `INTERIOR STYLE` record. They do
  retain an explicit visible-to-hidden edge transition. The suite documentation
  describes hollow output. FIPS PUB 128 Appendix E.4.8 independently identifies
  hollow as the CGM default interior style.
- Findings: raw source absence remains preserved beside an importer-owned,
  documented-default-hollow source observation. It cannot be passed as generic
  presentation meaning: the source-only lowering continues to report only
  `SourceOther`, with no generic fill, boundary, or edge operation.
- Disposition: Closed -- No Change. Retain `INTSTL02` as a default-state
  control; the importer may resolve the documented source default while empty,
  hollow, and edge presentation semantics remain unadmitted.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 11 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `BGCOLR04` supplies an indexed background-colour record in the
  picture descriptor. The importer retains its encoded index zero value and
  exact descriptor provenance.
- Findings: a CGM picture-descriptor background colour is source state, not
  renderer clear, paint, or compositing policy. Retention requires no new
  shared presentation contract.
- Disposition: Closed -- No Change.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 12 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `SPECMD03` orders explicit line-width, marker-size, and
  edge-width specification modes in its picture descriptor and picture body.
  Primitive source snapshots retain both absolute and scaled observations.
- Findings: CGM unit conventions are importer-owned source state. They do not
  select conversion to presentation dimensions, strokes, markers, or edges.
- Disposition: Closed -- No Change.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 13 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `SPECMD05` independently exercises scaled, fractional,
  millimetre, and absolute line-width conventions beside explicit marker-size
  and edge-width modes.
- Findings: retaining broader CGM source-unit vocabulary still requires no
  provider-neutral unit conversion or presentation realization contract.
- Disposition: Closed -- No Change.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 14 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `COLTAB01` emits five ordered 8-bit colour-table updates and
  its primitive snapshots retain the authored black/white indices used by the
  fixture.
- Findings: an importer-owned indexed source palette is not generic paint,
  text, or renderer colour policy.
- Disposition: Closed -- No Change.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 15 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `SCLMOD01` supplies metric scaling plus an encoded calibration
  factor in the picture descriptor.
- Findings: CGM scaling calibration remains importer-owned source data. It
  does not select a coordinate conversion or physical-unit contract.
- Disposition: Closed -- No Change.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 16 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `DEFVAL01` begins with three graphical primitives and one cell
  array carrying raw default presentation state, before later annotation
  records introduce explicit source state. The suite explicitly identifies
  foreground and background colours as device dependent.
- Findings: raw absence is evidence, not an invitation to synthesize device
  paint, widths, marker glyphs, edge behavior, clipping, or raster realization.
  The fixture remains a source-state control only.
- Disposition: Closed -- No Change. Existing generic geometry is not given
  CGM-default authority.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 17 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `MDRTST01` contains a real CGM `METAFILE DEFAULTS
  REPLACEMENT` element followed by a polymarker witness.
- Findings: the element is retained as an explicit opaque importer source
  record; applying inherited source defaults would require a deliberately
  selected CGM importer policy and is not made generic presentation meaning.
- Disposition: Closed -- No Change. No default-replacement execution is
  admitted.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 18 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `MDRTST02` independently contains two `METAFILE DEFAULTS
  REPLACEMENT` elements.
- Findings: repeated source replacement records remain separately visible as
  opaque source records. Their presence does not authorize guessed inherited
  source state or presentation behavior.
- Disposition: Closed -- No Change. CGM defaults-replacement execution remains
  unadmitted.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 19 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: the generated corpus `cgm.json` projection now retains the
  ordered opaque `METAFILE DEFAULTS REPLACEMENT` records already preserved by
  importer inspection. `MDRTST02` confirms both records survive artifact
  writing with source locations and nonempty parameter payloads.
- Findings: source-record retention must remain visible to reviewed corpus
  evidence; artifact projection does not execute embedded defaults or assign
  them presentation meaning.
- Disposition: Closed -- No Change. Defaults-replacement execution remains
  importer policy and is unadmitted.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and corpus artifact tests.

### Cycle 20 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: `MDRTST01` and `MDRTST02` defaults-replacement payloads are
  structurally valid embedded binary-CGM streams. The importer now retains
  each embedded record's relative byte offset, framing length, parameter
  length, class, and identifier without assigning a CGM semantic role.
- Findings: embedded record framing can be validated and inspected without
  treating it as a second metafile lifecycle or executing inherited defaults.
  This strengthens source provenance only; descriptor, attribute, ordering,
  inheritance, and failure semantics remain unresolved importer policy.
- Disposition: Closed -- No Change. No embedded-default execution or shared
  presentation contract is admitted.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and source-artifact tests.

### Cycle 21 -- 2026-08-24

- Status entering review: Closed -- No Change.
- New evidence: the pinned WebCGM suite identifies `MDRTST01` as a single
  `METAFILE DEFAULTS REPLACEMENT` redefinition and `MDRTST02` as two ordered
  redefinitions affecting later styled and clipped source output. Importer
  tests pin their independent embedded-record inventories.
- Finding: applying defaults replacement would no longer be structural source
  preservation. It would select an ordered CGM inheritance policy, including
  which embedded descriptor, control, and attribute records alter later
  effective state, and how malformed or unsupported embedded records contain
  failure. This is importer-owned semantic authority, not a shared
  presentation-geometry concern.
- Disposition: Park defaults-replacement execution pending a focused
  importer-only policy study with standards-based source semantics and an
  explicit failure/ordering matrix. No CGM state crosses the existing generic
  boundary and no shared contract is admitted.
- Resulting ADR or documentation change: none.

### Cycle 22 -- 2026-08-25

- Status entering review: Closed -- No Change; defaults-replacement execution
  parked.
- New evidence: `MITRLM01` independently supplies one class-5 mitre-limit
  mutation with the exact encoded bytes `[0, 2]`. The importer retains that
  value in later primitive source-state snapshots while the fixture's ordinary
  polylines continue through the existing provider-neutral vector boundary.
- Findings: preserving an encoded CGM real-number attribute does not authorize
  decoding it into Tokimu stroke style or executing source join geometry. The
  existing source-state and vector contracts remain sufficient for this
  bounded witness.
- Disposition: Closed -- No Change. Mitre-limit interpretation and stroke
  expansion remain unadmitted; defaults-replacement execution remains parked.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 23 -- 2026-08-25

- Status entering review: Closed -- No Change; defaults-replacement execution
  parked.
- New evidence: `LINCAP02` independently supplies six encoded combinations of
  line-end and dash-cap selectors. The importer retains the exact four-byte
  values in later primitive snapshots while all 13 ordinary open paths remain
  finite through the existing provider-neutral vector boundary.
- Findings: preserving changing CGM cap selectors does not authorize decoding
  them into a provider-neutral cap or dash style, nor executing stroke
  expansion. Existing source-state and vector contracts remain sufficient for
  the bounded witness.
- Disposition: Closed -- No Change. Cap, dash, and stroke realization remain
  unadmitted; defaults-replacement execution remains parked.
- Resulting ADR or documentation change:
  `docs/Libraries/cgm-corpus-testing.md` and the pinned selection manifest.

### Cycle 24 -- 2026-08-29

- Status entering review: Closed -- No Change; an Asset Viewer consumer asks
  for several honest CGM previews and explicitly permits partial presentation
  when missing lowering remains visible as a warning.
- New evidence: a corpus-private census inspects all 70 selected presentation
  cases and separates complete fill candidates, visible-edge partial
  candidates, unresolved-edge partial candidates, clipped candidates, and
  unresolved colours. A three-file experiment selects only explicit solid,
  explicitly resolved, unclipped closed fills. `INTSTL01` contributes three
  hidden-edge primitives and 34 triangles. `COLVAL01` contributes six
  visible-edge primitives and 12 triangles. `COLTAB01` contributes two
  palette-resolved primitives with unspecified edge meaning and four
  triangles. All 50 triangles are finite and non-degenerate.
- Finding: existing generic nonzero fill is mechanically sufficient for all
  three files. The new architectural question is result completeness, not a
  missing fill operation: may the latter two be presented as fill-only partial
  results when the application displays respectively “visible edges are not
  shown” and “edge appearance is unresolved”? Silently calling either result
  complete would contradict retained source evidence. Adding edge execution,
  applying clipping, or resolving missing colours remains outside this slice.
- Disposition: Reopened -- Incubating. Preserve the corpus-private experiment
  and warning text. Do not promote it into normal CGM mesh output or the Asset
  Viewer until the partial-presentation authority is accepted or rejected.
- Resulting documentation change: `docs/Libraries/cgm-corpus-testing.md` and
  `docs/Plans/Asset-Viewer/embeddable-wasm-cad-asset-viewer.md`.

### Cycle 25 -- 2026-08-29

- Status entering review: Reopened -- Incubating; bounded partial-fill
  presentation under review.
- New evidence: the product-private Rust/WASM adapter structurally validates
  the exact three-file source profiles before preparing ordinary nonzero-fill
  meshes. Isolated Edge runs completed for `INTSTL01`, `COLVAL01`, and
  `COLTAB01`; manifest and console status agree, warnings are visible only for
  partial results, and repeated per-target messages are deduplicated for the
  reader. The full single-viewer mixed-format and 27-replacement witness also
  completed under an observer outside the page.
- Ordinary findings resolved: the live harness originally mistook a hidden
  warning element for a visible one, depended on foreground-only animation
  frames, and inserted its full evidence graph into a visible `pre`, causing
  Edge layout to stop heartbeating. The witness now checks actual visibility,
  yields at visibility-independent task boundaries, and retains the full
  object in page memory while presenting a bounded summary.
- Retained limitation: one isolated `COLVAL01` rerun ended as an unresolved
  heartbeat disappearance during load and immediately failed conformance under
  ADR-0017. An identical retry completed. No physical cause is assigned; this
  intermittent observation is retained separately from the successful claim.
- Disposition: Closed -- No Change. Accept the narrow consumer
  partial-presentation authority described above. No shared geometry or CGM
  presentation contract is added.
- Resulting documentation change: `docs/Libraries/cgm-corpus-testing.md`, the
  Asset Viewer plan, and its MVP 7 CGM evidence ledger.

### Cycle 26 -- 2026-09-01

- Status entering review: Closed -- No Change; bounded partial-presentation
  authority accepted.
- New evidence: the integer S1000D bicycle witness visibly contains four
  leader-line callouts whose labels were absent from the diagnostic outline.
  Importer inspection now retains the ordinary positioned `TEXT` records as
  source data. They contain the strings `1`, `2`, `3`, and `4`, explicit source
  positions, final flags, character height `285`, upright orientation vectors,
  and source colour state. This source retention is tested independently and
  does not select a font, layout, glyph realization, or renderer command.
- Finding: the missing labels are meaningful illustration content, not
  incidental decoration. Existing ADR-0004 text semantics and the `ui-tools`
  bitmap provider may be mechanically sufficient for a product-private
  diagnostic fallback, but mapping CGM character height, baseline/alignment,
  orientation, colour, and fallback-font disclosure into that capability is a
  new completeness decision. The existing warning explicitly says text is not
  shown, so silently adding approximate labels would contradict the reviewed
  profile just as surely as silently omitting them does today.
- Architectural question: may the bounded S1000D diagnostic profile present
  these four single-character callouts through an explicitly identified
  fallback text provider, while retaining `diagnostic-only` status and warning
  that exact font and text appearance are not reproduced?
- Disposition: Reopened -- Incubating. Positioned source-text retention is an
  importer correction and may remain. Product rendering is paused pending a
  focused mapping/failure experiment and review; no new shared text, CGM, or
  renderer contract is admitted.
- Resulting documentation change:
  `docs/Plans/Standalone/s1000d-cgm-gap-closure.md` and
  `docs/Libraries/cgm-corpus-testing.md`.

### Cycle 27 -- 2026-09-01

- Status entering review: Reopened -- Incubating; focused fallback-text
  mapping authorized for evidence.
- Experiment: the Asset Viewer maps only the integer bicycle witness's four
  final single-character labels (`1` through `4`) through `ui-tools`' built-in
  bitmap provider. Source position becomes an explicitly approximate
  left-baseline anchor; character height and source axis order determine glyph
  scale and orientation; retained `TEXT COLOR` determines the fallback
  material. Exact font and alignment are not claimed.
- Failure boundary: any other text, record form, orientation, text path,
  spacing, alignment, unresolved/differing colour, missing/degenerate extent,
  or unexpected text count rejects before candidate presentation. The broad
  real-coordinate witness continues to admit no text fallback.
- Completeness: the result remains `diagnostic-only`. Its manifest and PNG
  metadata retain that status and add the plain-language warning that callout
  numbers use Tokimu's built-in bitmap fallback font and do not reproduce exact
  font, alignment, or text appearance. Existing line/background/control
  warnings remain.
- Evidence: importer retention and mapping/failure unit tests pass, and the
  release WASM target builds. The browser witness now asserts four callouts,
  53 glyph cells, two grouped meshes, 54 commands, and the fallback warning.
  A 2026-09-01 maintainer-observed Edge run confirmed that all four digits are
  visible at their leader-line endpoints and that the approximation warning is
  visible. Subsequent updated-witness runs completed under the ADR-0017
  external observer for both the integer profile
  (`46768-1788315286278755200`) and real profile
  (`48228-1788315298832238500`). Those runs separately prove terminal closure,
  malformed-successor containment, unload/reload, and a further committed
  replacement; the maintainer visual pass remains only appearance evidence.
- Disposition: Closed -- No Change. Accept the bounded product-private fallback
  mapping and its explicit `diagnostic-only` completeness warning. No new
  shared CGM, text, renderer, or layout contract is admitted. Any broader text
  form or fidelity claim requires new evidence and review.

### Cycle 28 -- 2026-09-02

- Status entering review: Closed -- No Change; three selected S1000D profiles
  remain product-private.
- New evidence: deterministic audit of 199 files / 80 unique contents with zero
  decode failures; 181 files / 73 unique contents fully vector-lower; 18 files
  / seven unique contents retain the real-PolyBezier boundary; only eight file
  copies pass the three exact selected product profiles. AR-0039 now carries
  whole-file omissions as source-scoped warnings.
- Participants or reviewers: implementation agent; maintainer review pending
  after classifier evidence.
- Findings: filename selection is not a durable capability boundary, but full
  vector lowering alone is insufficient. Product usefulness depends on a
  reviewed classification of clip, defaults, text, paint/edge, unknown-control,
  and resource facts.
- Disposition: Reopened -- Incubating. Authorize a corpus-private Alternative
  S-B classifier only; do not widen product admission yet.
- Resulting ADR or documentation change: AR-0034 and the local compatibility
  action plan updated; no ADR or stable API change.

### Cycle 29 -- 2026-09-02

- Status entering review: Reopened -- Incubating; only the corpus-private
  Alternative S-B classifier is authorized.
- New evidence: scan schema v6 classifies all 80 unique local payloads with one
  deterministic result and retained deferred-feature inventory. Two scans are
  byte-identical at SHA-256
  `25091328f1da0ce8dcc9892de5dbfd389903e77c3eb0c2c63a51dd39f6b63ee2`.
  Thirty-four payloads are candidates and 46 reject: 29 exceed the point
  ceiling, nine lack resolved line colour, seven do not fully lower, and one
  requires the separately reviewed source-text fallback.
- Controls: the two reviewed real-coordinate S1000D profiles pass the generic
  predicate. The integer bicycle profile rejects because generic admission
  must not silently inherit its exact four-label fallback exception.
- Mechanism probe: one newly classified candidate (source hash
  `077b9440e0675016df5088e9ba7c58c084a7e40c8bfdf2f557b16185d7ebac3f`)
  produced one bounded grouped outline: 2,407 primitives, 16,678 source
  points, 258,378 vertices, 86,126 triangles, and 3,100,536 estimated mesh
  bytes. Geometry and source-range fingerprints are retained without copying
  the protected source.
- Finding: structural classification can replace filename folklore as a
  corpus experiment and remains selective under explicit ceilings. It has not
  yet proved visual usefulness or that each candidate's deferred semantics can
  be omitted without misleading the user.
- Live-evidence boundary: the current browser witness can render only the three
  admitted product profiles. Letting it render this candidate would itself be
  the product admission under review. The existing workspace-wide audit server
  is also unsuitable for this step because it makes protected local paths
  fetchable over loopback. A new corpus-only rendered derivative would require
  an explicit no-redistribution/provenance decision. None of those authorities
  are inferred from the successful geometry probe.
- Disposition: Remains Reopened -- Incubating. Do not widen Asset Viewer CGM
  admission. A safely restricted live/manual inspection of at least one newly
  accepted candidate and review of its retained omissions are the next gate;
  first select whether that inspection uses a provisional product profile or a
  separately authorized corpus-only visual artifact.
- Resulting documentation change: `corpus/lib/cgm-corpus/DESIGN.md`,
  `docs/Libraries/cgm-corpus-testing.md`, and the local Asset Viewer
  compatibility action plan.

### Cycle 30 -- 2026-09-02

- Status entering review: Reopened -- Incubating; maintainer authorized one
  exact provisional product profile for visual inspection, not structural
  admission.
- Authority shape: the profile is selected by source SHA-256
  `077b9440e0675016df5088e9ba7c58c084a7e40c8bfdf2f557b16185d7ebac3f`
  and then revalidates the candidate's 2,407-primitives real-coordinate shape,
  complete lowering, explicit line type/width, resolved indexed line colour,
  absent text/defaults/active clipping, and fixed resource ceilings before
  provider allocation. Filename alone grants no authority.
- Least-authority host: a dedicated loopback TCP witness exposes six exact
  routes: page, observer script, product JavaScript, WASM JavaScript, WASM
  binary, and one opaque fixture route. Direct protected-workspace and
  arbitrary-workspace requests both return 404. It performs no directory
  mapping, enumeration, source copy, or package inclusion.
- Live evidence: ADR-0017 observer run `43076-1788366166913141500` completed in
  1,346 ms. The real product path committed 2,407 targets / 86,126 triangles in
  one grouped mesh and command, retained `diagnostic-only` plus three
  source-scoped warnings, encoded a 640×400 PNG (54,682 bytes), and preserved
  the committed revision after a malformed successor.
- Remaining evidence: the browser remains open for maintainer appearance
  inspection. Automated terminal closure proves execution and containment, not
  whether the outline is visually useful or its omissions are harmless.
- Disposition: exact provisional product execution is demonstrated; AR-0034
  remains incubating until the maintainer records the visual result. This run
  admits neither the other 33 candidates nor the structural classifier as
  product policy.

### Cycle 31 -- 2026-09-02

- Maintainer visual finding: the first exact-profile presentation was not yet
  acceptable. The source contains seven deferred real-VDC text records, and
  circles appeared horizontally stretched on the 960×600 canvas.
- Text disposition: text realization remains out of scope by maintainer choice,
  but omission must be precise. The exact profile now validates the seven
  retained class-4 text diagnostics, reports `deferred-text-records=7`, and
  commits a dedicated source-scoped warning that seven text records are not
  shown. A changed text count rejects the exact profile.
- Aspect diagnosis: CGM lowering was not the immediate screen-space defect.
  The Asset Viewer's shared flat-view path used `Camera::default()` with an
  identity projection, causing equal 2D world distances to inherit the
  rectangular canvas's pixel ratio. Other Tokimu presentation callers already
  use the aspect-aware orthographic camera.
- Ordinary product fix: every Asset Viewer flat presentation now begins with
  `Camera::orthographic_2d_with_height(width, height, 2.0)` before applying the
  existing center and zoom view transform. This covers SVG, CGM, PNG, and JPEG
  without changing source geometry or renderer contracts. A unit test proves
  equal world-axis distances produce equal pixel distances on a 960×600
  surface.
- Updated live evidence: observer run `32956-1788366854785254500` completed the
  aspect-aware exact profile with explicit seven-record text deferral in 1,236
  ms, again with 2,407 targets / 86,126 triangles, PNG capture, and
  failed-successor preservation. The maintainer then accepted the corrected
  tire and overall geometry proportions; omitted text remains explicitly
  acceptable only because its seven-record deferral is visible.
- Disposition: the exact provisional profile's evidence is accepted. AR-0034
  is ready for the separate structural-admission disposition; this observation
  alone does not admit the other 33 candidates.

### Cycle 32 -- 2026-09-02

- Status entering review: the maintainer accepted the exact candidate's
  corrected aspect and explicit seven-record text deferral, then authorized
  replacement of filename-specific admission with the bounded structural
  predicate for `diagnostic-only` results.
- Product rule: a CGM is eligible only when bounded decode produces exactly one
  picture; no defaults replacement, retained ordinary text, raster/table
  payload, active/unresolved clipping, or unsupported coordinate/primitive
  family is present; every primitive lowers to a finite path; line type, width,
  and indexed colour are explicit and resolvable; and source, element,
  diagnostic, primitive, contour, point, vertex, triangle, and mesh-byte
  ceilings all pass before resource-set replacement.
- Completeness: eligibility always commits `diagnostic-only`. Deferred text
  diagnostics and other source-appearance omissions remain source-scoped
  warnings shared by the viewport, manifest, console, and PNG capture. The
  rule does not claim complete or partial CGM presentation.
- Negative evidence: the deterministic denominator remains 80 unique local
  contents: 34 structurally eligible and 46 rejected (29 point ceiling, nine
  unresolved/absent line colour, seven incomplete lowering, one separately
  reviewed source-text fallback boundary). Moving a content item across that
  boundary requires an explicit classifier diff and renewed evidence.
- Pressure evidence: all 34 eligible unique contents completed the existing
  grouped diagnostic-stroke preparation under the admitted ceilings. The
  protected browser witness, loaded under a non-authoritative arbitrary file
  name, completed through the final product rule in external observer run
  `38176-1788368852389826600`; it retained 2,407 targets, 86,126 triangles,
  21 deferred source-feature kinds, seven deferred text diagnostics, PNG
  metadata, and last-known-good state after a malformed successor.
- Removed scaffolding: three basename checks and the exact-source-hash product
  exception no longer grant admission. The restricted one-file server and
  historical exact-profile evidence remain useful provenance and
  least-authority witnesses, but the served name and hash do not select product
  semantics.
- Disposition: Closed -- No Change to shared Tokimu contracts. Accept the
  bounded structural predicate as Asset Viewer product policy for
  `diagnostic-only` CGM outlines. No shared CGM, renderer, clipping, paint,
  text, or model contract is admitted, and the 34 eligible contents are not
  thereby individually visually accepted.

### Cycle 33 -- 2026-09-02

- Reopened evidence: the remaining 18 file copies / seven unique local S1000D
  contents all stopped at real `POLYBEZIER`, creating focused pressure to
  distinguish an importer defect from a missing shared curve contract.
- Source rule: the authoritative CGM point association distinguishes
  discontinuous continuity 1 (independent four-point cubic groups) from
  continuous continuity 2 (one initial point plus three points for each
  connected cubic). The decoder now validates those distinct cadences instead
  of incorrectly imposing the continuous `3n+1` rule on both modes.
- Operation: integer and real VDC PolyBezier records flatten importer-side with
  the existing fixed 32-segment curve approximation. Discontinuous groups emit
  separate ordered open contours; continuous segments share each junction once
  in one ordered open contour. Source identity, offset, state, continuity, and
  control points remain retained beside the provider-neutral result.
- Independent consumer: the presentation-geometry corpus now consumes the
  `POLYBZ01`, `POLYBZ02`, and `POLYBZ04` outputs as ordinary finite open
  `VectorPath` artifacts while retaining their CGM source artifacts. It gains
  no native cubic, curve evaluator, or CGM vocabulary.
- Corpus result: two complete local scans reproduced byte-for-byte at SHA-256
  `3058b80b369108114b6c39c67c23dbcaa4e39ce4b8e630959e0242144b228bd8`.
  All 199 files / 80 unique contents now lower completely. The unchanged
  structural product rule moves from 34/46 to 37 eligible / 43 rejected; three
  former PolyBezier boundaries become eligible, while four remain rejected by
  the existing point-ceiling or line-colour rules. All 37 eligible unique
  contents completed bounded native diagnostic preparation.
- Browser result: one newly eligible 7,514-byte witness completed the unchanged
  structural product route in external observer run
  `39384-1788375142815744300`. It committed 134 targets / 4,568 triangles as
  `diagnostic-only`, retained 20 deferred text records and its source warnings,
  captured a 640×400 PNG, and preserved the last-known-good revision after a
  malformed successor. The observer classified the page `completed`.
- Limit: fixed subdivision is deterministic diagnostic approximation, not an
  adaptive error bound, exact source appearance, provider-native curve, fill,
  stroke, or universal quality contract.
- Disposition: Closed -- No Change. PolyBezier continuity and approximation
  remain CGM-importer policy; existing generic open paths suffice downstream.
  No shared curve contract or product-policy widening is admitted.

## References

- `docs/Architectural Reviews/AR-0001-shared-vector-presentation-geometry.md`
- `docs/ADR/ADR-0003-capability-ownership-boundary.md`
- `docs/ADR/ADR-0012-supplied-mesh-texture-coordinates-and-sampling-policy.md`
- `docs/ADR/ADR-0013-textured-surface-alpha-and-depth-policy.md`
- `docs/Libraries/cgm-corpus-testing.md`
- `docs/Plans/Standalone/cgm-semantic-lowering-control-matrix.md`
- [FIPS PUB 128, Appendix E.4.4: CGM clipping default](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub128.pdf)
- [NISTIR 4775, CGM conformance requirements including POLYBEZIER continuity](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir4775.pdf)
- `corpus/lib/cgm-corpus`
- `corpus/lib/presentation-geometry-corpus`
