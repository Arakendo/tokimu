# AR-0034: CGM Semantic Lowering Boundary

| Field | Value |
| --- | --- |
| Status | Closed -- No Change; bounded product-private fallback callouts accepted |
| Opened | 2026-08-21 |
| Last reviewed | 2026-09-01 |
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

## References

- `docs/Architectural Reviews/AR-0001-shared-vector-presentation-geometry.md`
- `docs/ADR/ADR-0003-capability-ownership-boundary.md`
- `docs/ADR/ADR-0012-supplied-mesh-texture-coordinates-and-sampling-policy.md`
- `docs/ADR/ADR-0013-textured-surface-alpha-and-depth-policy.md`
- `docs/Libraries/cgm-corpus-testing.md`
- `docs/Plans/Standalone/cgm-semantic-lowering-control-matrix.md`
- [FIPS PUB 128, Appendix E.4.4: CGM clipping default](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub128.pdf)
- `corpus/lib/cgm-corpus`
- `corpus/lib/presentation-geometry-corpus`
