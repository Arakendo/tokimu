# CGM Presentation Geometry Corpus

## Status

As of 2026-07-28, acquisition, v1 selection, and the first bounded binary
inspection and bounded real-VDC slices are complete. WebCGM 2.1 Test Suite Release 1.2 is pinned from
the dated OASIS archive with provenance, exact archive and selected-case
hashes, a generated inventory, and a 27-case geometry-first selection. Offline
verification reproduces 955 files, 353 CGM files, 341 reference PNGs, and all
70 selected cases. The example-side `cgm-corpus` library decodes binary element
framing, metafile/picture lifecycle, and the selected integer/real VDC
descriptor profiles for all 70 fixtures. `VDCEXT05` now retains its explicit
fixed-32 real extent and lowers eight real-coordinate polyline/rectangle
primitives into finite vector evidence. The resolved profile preserves VDC type
and precision, color precisions, direct-color value extent, picture scaling mode, color selection mode,
source-ordered VDC extent, explicit selected line-type, line/fill/edge attribute
mutations, and picture-body clipping controls. Every decoded primitive carries
a deterministic snapshot of the explicit source attributes and controls active
at its position. The selected standard `INTERIOR STYLE` value is classified as
an explicit solid source interior; all other style values remain source data.
Colour attributes retain direct or indexed source bytes. Explicit source-color
resolution is diagnostic-only; CGM standard defaults, bundles, paint selection,
and renderer style conversion remain deliberately unresolved. No CGM importer
or first-party capability has been admitted yet.

The binary profile now exposes a deliberately narrow direct-RGB normalization
helper: a caller may normalize exactly three direct source components only when
the metafile declares a non-degenerate component range and the components fall
inside it. `COLVAL01` proves the nonstandard declared `0..100` component range;
`COLRMD01` supplies direct primitive colours against its declared `0..255`
range. Corpus artifacts record each successful normalized RGB observation as
CGM-source evidence, separately from generic paint records. This still does
not create a renderer-facing fill or edge style. The selected binary profile
also preserves explicit 8-bit `COLOR TABLE` entries as picture-local source
state and resolves indexed colours only when a matching explicit entry exists.
It does not invent CGM standard palette values for missing indices. Default
values, bundles, alpha, edge-width interpretation, and CGM interior/edge
execution remain deferred.

When a closed primitive explicitly combines `INTERIOR STYLE SOLID` with a
resolvable source fill colour, its `cgm.json` artifact records a solid-fill
candidate. This is deliberately one step short of provider-neutral paint: it
does not select an edge style, infer defaults, apply clipping, tessellate a
mesh, or render pixels.

`corpus/focused/data-interchange/hello-cgm` is the first visible consumer. It loads `POLYLN01.cgm`
through `cgm-corpus` and presents source identity, lifecycle, VDC descriptor
state, explicit attribute and primitive counts, element-class counts, and
source order. The adapter currently lowers the selected polyline, polygon,
rectangle, circle, ellipse, open circular-arc, and open elliptical-arc forms
into provider-neutral paths; mesh and renderer evidence remain deliberately
absent.

`corpus/consumers/aspnet-wasm-asset-workbench` is a separate browser consumer
of the same inspection and lowering contracts. Its CGM preview is intentionally
outline-only: a closed source contour describes topology, not admitted CGM fill
intent. The workbench groups deferred source elements by named CGM feature and
count while the corpus artifacts retain every source occurrence. This keeps the
interactive view useful without weakening the raw diagnostic evidence needed
for future paint, text, palette, and clipping slices.

The fifteen admitted geometric primitive fixtures are registered in
`presentation-geometry-corpus` as `source -> vector` cases. The harness
consumes only `cgm-corpus` inspection and lowering results, so no binary CGM
parser or source-format terminology is duplicated in the shared corpus runner.
For example, `cgm/webcgm/ellipse` currently reports 27 finite lowered
primitives, 27 contours, and 180 flattened points; `cgm/webcgm/circular-arc`
reports 31 finite open paths; and `cgm/webcgm/elliptical-arc` reports 55. This
is structural source-to-vector evidence only; it is not CGM fill, stroke,
mesh, or image evidence.

`POLYGN02` and `POLYGN03` are independent polygon comparison controls. Their
finite closed contours pass through the same existing vector boundary as
`POLYGN01`, while their source-side fill and edge state remains diagnostic
evidence only. They corroborate the bounded closed-contour claim without
admitting CGM paint, edge execution, or a new shared geometry contract.

All 70 selected fixtures are now registered in the runner at their honest
stage boundary. `ALLELM01` stops at `source` as broad lifecycle and element
inventory evidence, while `VDCEXT01` stops at `source` as VDC descriptor
evidence. `VDCEXT05` records source bytes, decoded real-number provenance, and
vector artifacts without treating real VDC as integer VDC. `CLIPNG05` adds two distinct raw-absent clip
rectangle snapshots in one picture and remains source-only: this demonstrates
state succession, not a composite clipping presentation claim. `CLIPNG02`,
`CLIPNG04`, `APNTXT01`, `CHRHGT01`, `CHRORI01`, `TXTALN01`,
`CHRSPA01`, `TXTPTH01`, `CELARY01`, `POLYMK01`, and `COLRMD02` are also source-only because they
currently exercise clip-control, text, and raster boundaries rather than
admitted vector behavior. `APNTXT01`
preserves bounded restricted-text and append-text source records, including
active source state, positions, restriction values, final flags, and strings.
`CHRHGT01`, `CHRORI01`, `TXTALN01`, `CHRSPA01`, and `TXTPTH01` independently
retain text presentation state such as character height, encoded character
spacing, up/base orientation vectors, text-path direction, and alignment
source values. This is not a claim of font selection, shaping, layout, glyph
generation, glyph placement, or renderer text output.
`INTSTL04` is a separate source-only hatch-style control: its authored fill
primitives retain the standard source value `Other(3)`, their explicit
hatch-index snapshots, and lower only with `SourceOther(3)` intent. It does
not admit generic hatch geometry, pattern selection, or paint realization.
`INTSTL05` independently retains the standard pattern source value `Other(2)`
and its active pattern-index snapshots. It does not decode a pattern table or
admit generic pattern geometry, paint, or mesh realization.
`INTSTL06` independently combines pattern source state, explicit edge-visibility
snapshots, six 8x8 pattern-table headers, and a source-inverted VDC extent. Its
first pattern-filled primitive retains an absent pattern-index snapshot rather
than receiving an importer-invented default. It remains source-only: neither
pattern nor edge realization is claimed.
`INTSTL03` independently retains the standard empty interior-style value
`Other(4)` over six fill-area primitives. Its explicit edge-visibility
transition is preserved, while empty/no-fill and edge presentation semantics
remain unadmitted.
`INTSTL02` is a complementary hollow-style default boundary. Its six fill-area
primitives retain no explicit `INTERIOR STYLE` record, although the upstream
suite documents the intended hollow behavior. [FIPS PUB 128 Appendix E.4.8](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub128.pdf)
independently establishes `hollow` as the CGM default. The importer therefore
preserves raw absence beside a documented-default-hollow source observation and
the explicit edge-visibility transition; neither becomes generic fill, boundary,
or edge presentation semantics.
`BGCOLR04` retains its indexed picture-descriptor background-colour source
value. It does not select a renderer clear colour or create a background paint
or compositing contract.
`SPECMD03` retains ordered line-width, marker-size, and edge-width
specification-mode snapshots from picture descriptor and picture body. Those
encoded unit conventions do not select a width conversion or stroke, marker,
or edge realization.
`SPECMD05` independently retains all four selected line-width unit conventions
(scaled, fractional, millimetre, and absolute) alongside its marker and edge
mode state. It likewise creates no conversion or presentation realization.
`COLTAB01` independently retains its five ordered 8-bit colour-table chunks;
the primitive snapshots retain authored indices 241 and 242. That source palette
does not become paint or text realization.
`SCLMOD01` independently retains metric scaling and its encoded calibration
bytes. It does not select coordinate conversion or physical presentation units.
`DEFVAL01` is the default-value control: its initial polyline, polymarker,
rectangle, and cell array have no explicit presentation attributes, before
later annotation records introduce explicit source state. Its suite explicitly
says foreground and background colours are device dependent, so the importer
retains raw absence rather than selecting paint, line/marker/edge values,
clipping, or raster realization.
`MDRTST01` supplies a real `METAFILE DEFAULTS REPLACEMENT` element. It remains
a retained opaque source record with a framing-only embedded-element inventory:
applying its inherited defaults is importer-owned policy and has not been
admitted by this corpus slice.
`MDRTST02` independently supplies two defaults-replacement elements. They are
retained separately in importer inspection and generated `cgm.json` artifacts
as opaque source records with their own framing inventories; repeated source
records do not authorize implicit inherited-state execution.
`MITRLM01` independently retains its class-5 mitre-limit mutation as the exact
encoded bytes `[0, 2]` beside ordinary open polyline geometry. The active value
survives in later primitive snapshots, but is not decoded into a generic stroke
limit or used to expand stroke geometry.
`LINCAP02` independently retains six authored line-end/dash-cap pairs as exact
four-byte source values beside 13 finite open paths. It corroborates source
state succession without decoding either selector into generic cap, dash, or
stroke-expansion behavior.
`PATTBL01` retains 64 pattern-table headers, their 16-bit color-index source
profile, and encoded payload spans. It does not decode pattern cells or create
generic texture, sampling, paint, or mesh semantics.
`PATTBL02` independently verifies the same source-only preservation across
nine non-square and square table dimensions from 8x8 through 32x32.
`POLYBZ01`, `POLYBZ02`, and `POLYBZ04` are source-only curve-boundary evidence.
Their class-4, element-26 records preserve the CGM continuity indicator and
integer VDC control-point sequence. `POLYBZ01` contributes eight ordered
continuity-1 records; independent `POLYBZ02` preserves a uniform continuous-mode
source control; and `POLYBZ04` supplies both observed source values,
continuity-1 and continuity-2. None lower to generic cubic segments yet: these
values remain CGM grammar until record-to-segment continuity behavior has
a deliberate source-to-vector policy before entering the shared
presentation-geometry contract.
`CELARY01` similarly preserves a bounded cell-array header: its three VDC
corners, dimensions, local colour precision, representation, active state, and
encoded payload size. This is source-raster evidence only; it does not decode
pixels, choose a texture format, create image resources, or render a raster.
`REALPR01` separately retains an upstream real-precision profile witness at
the source boundary. Its binary lifecycle and integer geometry remain
inspectable, while the real-precision descriptor is explicitly diagnostic and
real-valued line-width and marker-size bytes remain raw source data. It does
not claim real-number decoding, generic width/size semantics, or vector output.
`POLYMK01` preserves polymarker point records plus explicit marker type, raw
marker-size bytes, and marker colour in active CGM source state, but does not
mistake marker symbols for ordinary vector paths or claim a provider-neutral
marker realization. Source-only markers are excluded from the admitted vector
candidate stream, so they do not block independent path records in the same
CGM picture.
`COLRMD02` retains its exact source-order sequence of direct/indexed colour-mode
records together with explicit colour-table mutations. It remains source-only:
that provenance does not claim a complete colour-resolution or paint profile
for its full fixture.
Thirty-two cases reach a successful source-to-vector
boundary; `PLGSET01` reaches the same boundary as an explicit expected
unsupported lowering.
A source report records decoded element, picture, primitive, text-record,
cell-array, and attribute
counts, together with the number of primitives that carry explicit state, an
enabled clip indicator, or a clip rectangle. It also records how many pictures
declare a VDC extent, metric scaling mode, or direct-color value extent. These
are observations of CGM
source state, not claims that the shared vector layer has resolved CGM paint,
clipping, or coordinate-normalization behavior. `CLIPNG01` records ten
primitives with an inherited clip rectangle and an explicit `OFF` indicator;
independent `CLIPNG03` retains a subset rectangle under an explicit `OFF`
indicator as a second no-execution control;
`CLIPNG02` broadens that source-only evidence with an inherited rectangle but
no explicit binary indicator record. FIPS PUB 128 Appendix E.4.4 documents
that the CGM `CLIP INDICATOR` default is `on`, matching the pinned suite's
documented `on` state. `CLIPNG04` is a separate source-only enabled-clipping
witness: suite metadata documents `ON` and an authored subset rectangle, while
the binary retains the rectangle but also omits an explicit indicator. The raw
omission remains provenance; the corpus-private CGM-profile resolver may
derive effective `On` before handing a generic rectangle to the C1 control.
Its intended clipped primitives and cell-array boundary remain source evidence
only. No fixture is admitted as ordinary-pipeline clipping execution, and
their normal vector stages still report only finite provider-neutral paths.
`CLIPNG05` now supplies a separate corpus-private sequential control: its
elements 32 and 34 each resolve their own documented-default `On` snapshot and
carry distinct normalized source rectangles. The existing generic rectangle
clip helper deliberately rejects both because they are open polylines. This is
an expected boundary, not an importer defect: ordered source state is retained,
but provider-neutral open-path clipping has not been admitted.

`PLGSET01` and `PLGSET02` are registered as expected source-to-vector
boundaries. `PLGSET01` retains six source point/edge records with close-edge
semantics; `PLGSET02` independently retains open visible/invisible edge
records. Both report `polygon-set point/flag topology` as intentional
unsupported lowering instead of being silently omitted or coerced into an
ordinary polygon.

`AR-0034-cgm-semantic-lowering-boundary.md` is closed with no shared semantic
contract admitted. The bounded evidence confirms that importer-owned CGM
resolution can supply already-resolved generic fill or rectangle-clip inputs
to existing presentation geometry operations for the demonstrated closed-path
control. `CLIPNG05` is instead an attributed open-path clipping falsifier.
`CLIPNG04` still has a visible
edge and cannot be joined with the no-edge `INTSTL01` control to claim a
composite profile. Bundles, palette behavior beyond the selected explicit
entry, edge realization, raster execution, and composite CGM presentation
remain CGM-owned or unadmitted interpretation. The ordinary CGM pipeline still
ends at source-to-vector output; no CGM mesh or image output is admitted.

The first AR-0034 control matrix now writes two separate test artifacts below
`target/presentation-geometry-corpus/cgm-semantic-controls/`. P1 identifies
`INTSTL01` element 42's explicit solid, palette-resolved green, hidden-edge
fill input and its two generic nonzero-fill triangles. C1 identifies
`CLIPNG04` element 40's raw-absent/documented-default-`ON` clip state and its
generic clipped-path bounds, while explicitly excluding its visible-edge and
cell-array semantics. These controls are intentionally not a combined CGM
render result and do not change the normal source-to-vector CGM artifacts.

Asset Viewer pressure now has an explicit corpus-side readiness inventory. A
first bounded nine-file selection established the strict profile `closed +
explicit solid + explicit hidden edge + explicitly resolvable colour + no
clip`: exactly three `INTSTL01` primitives (source elements 42, 45, and 48)
produce 34 finite, non-degenerate generic fill triangles. `COLRMD02` remains
excluded because its one-component direct-colour records are not an explicitly
resolvable RGB value under the alternating source colour modes.

A subsequent census of all 70 selected presentation cases identifies a
strictly bounded three-file partial-fill experiment without adding CGM source
meaning to shared geometry. `INTSTL01` remains the complete fill-only control.
`COLVAL01` contributes six explicit-colour solid fills and 12 triangles while
retaining explicit visible edges as unrendered source meaning. `COLTAB01`
contributes two explicitly palette-resolved solid fills and four triangles
while retaining unspecified edge meaning. The experiment produces 50 finite,
non-degenerate triangles total and attaches plain-language warnings to the
latter two files. Clipped primitives, unresolved colours, defaults, bundles,
and edge execution remain excluded. AR-0034 Cycle 25 accepts the narrow
consumer authority to expose these results through the Asset Viewer's existing
completeness model: `INTSTL01` is complete for the demonstrated hidden-edge
profile, while `COLVAL01` and `COLTAB01` are partial with explicit omitted-edge
warnings. This does not turn the ordinary CGM source-to-vector pipeline into a
general CGM mesh pipeline.

The browser adapter validates the exact file/profile facts before preparing
ordinary nonzero-fill meshes. No CGM types cross into TypeScript or C#.
Manifest and console status retain per-target warning attribution, while the
visible warning panel deduplicates repeated plain-language messages. Isolated
Edge witnesses and the mixed-format Asset Viewer witness completed under an
external terminal observer. PNG capture is not implemented yet, so this cycle
makes no claim about capture metadata; the consumer plan requires future
capture metadata to preserve the same completeness status.

A corpus-private scan of all 353 pinned upstream CGM files found no
successfully inspected primitive that simultaneously carries closed geometry,
explicit solid fill, an explicitly resolvable colour, explicit hidden edge,
and a non-`OFF` clip rectangle. The next lowering experiment therefore cannot
quietly stitch `INTSTL01` paint/edge state and `CLIPNG04` clipping state into a
fictional source primitive. It must either retain those fixtures as separate
controls or acquire a genuine composite witness.

Each passing CGM corpus invocation now writes `source.cgm`, `cgm.json`, and
`graph.json` below `target/presentation-geometry-corpus/<case-id>/`. A
`cgm.json` artifact preserves each bounded decoder diagnostic occurrence with
its source offset, class, and element ID. A deterministic provider-owned
`deferred_features` summary groups those records for presentation, but the raw
occurrences remain the authoritative source evidence; grouped counts do not
imply that a deferred feature has been lowered or rendered. The same provider
summary drives the browser workbench, which independently chooses display
ordering and truncation. The summary names only deferred source elements the
bounded profile explicitly recognizes;
unknown identifiers remain conservatively addressed by class and ID.
Decoded text records are retained separately from diagnostics so consumers can
inspect source text without conflating preservation with rendered text.
Decoded cell-array headers are likewise retained separately from diagnostics,
so consumers can inspect raster source metadata without conflating preservation
with decoded pixels or renderer texture state.
`vector.json` exists only for a successful source-to-vector case. Source-only
and expected-boundary cases therefore preserve their valid inspection evidence
without fabricating vector output; an expected boundary records its vector node
as `expected-failure` and `not-produced`. Successful vector cases record
`mesh` as an expected non-production state until CGM source paint can be
resolved into provider-neutral fill and edge intent without guessing defaults.
Source-only and expected-boundary rewrites also clear every stale vector, mesh,
and image artifact, so an earlier capability experiment cannot make a deferred
case appear renderable.

An explicit-solid-fill probe on `INTSTL01.cgm` remains intentionally stopped
before mesh admission. The probe identified one authored self-intersecting
polygon (source element 35 at byte offset 350) rather than a CGM decode or
lowering defect. Its intersection creates a zero-width edge of each scanline
band; the shared nonzero fill tessellator previously emitted that collapsed
half as two zero-area triangles. The shared tessellator now omits only those
empty halves, retaining the two legitimate lobes: the probe deterministically
produces 68 finite, non-degenerate triangles. `INTSTL01` remains an honest
source-to-vector case because CGM paint and edge intent are still source
semantics, not provider-neutral mesh/rendering policy. This is retained as a
targeted shared vector/fill regression, not normalized into CGM rendering
success.
These artifacts preserve the pinned source hash, decoder counts, normalization
and flattening identity, and the first intentional boundary at which the
pipeline stops.

This plan begins after the current SVG presentation-geometry work is stable
enough that a new producer can exercise the shared boundary without obscuring
existing SVG failures.

## S1000D No-Redistribution Pressure

A 2026-09-01 local-only scan of `third-party-no-redist/S1000D` found 199 CGM
files representing 80 unique byte contents across five issue directories.
Three files use the integer-VDC profile and 196 use the real-VDC profile. The
bounded importer now decodes all 199 files. Of those, 181 fully lower 393,280
primitives; the other 18 retain real `POLYBEZIER` records and stop explicitly
at the unadmitted cubic-topology boundary.

The scanner reports source, vector, and presentation outcomes independently.
By unique content, source inspection is 80 `complete`; vector lowering is 73
`complete` and 7 `unavailable`; presentation is 80 `diagnostic-only` because no
bounded S1000D presentation profile has yet been admitted. These are local
compatibility observations, not CGM conformance claims.

The duplicate-aware scanner is opt-in and writes only non-reconstructable
compatibility evidence below `target/`:

```powershell
cargo run -p cgm-corpus --bin s1000d-cgm-scan -- --root third-party-no-redist/S1000D
```

The first bounded presentation experiment is also local-only and explicitly
diagnostic:

```powershell
cargo run -p cgm-corpus --bin s1000d-cgm-diagnostic-stroke -- --root third-party-no-redist/S1000D --file Issue4.1/ICN-07GB6-BIKECI0001-001-01.CGM
```

A separate broad real-coordinate pressure profile can be selected explicitly:

```powershell
cargo run -p cgm-corpus --bin s1000d-cgm-diagnostic-stroke -- --profile s1000d-real-mixed-path-diagnostic-outline-pressure-v1 --root third-party-no-redist/S1000D --file Issue2.3/ICN-S1000DBIKE-AAA-D000000-0-U8025-00502-A-04-1.CGM --output target/cgm-corpus/s1000d/diagnostic-stroke-real.json
```

It verifies a uniform generic stroke over the selected 2,097-polyline witness
and emits only metadata/range evidence under `target/`. It does not claim CGM
line width, type, colour, text, background, bundle, or extended-control
realization. Profile-local ceilings bound source, decoded structure, generated
geometry, range-table, diagnostic, and grouped-resource counts; stable geometry
and range fingerprints support repeated-pressure comparison.

Visual review found that the integer bicycle witness's four long leader lines
terminate at positioned `TEXT` records. The importer now retains those ordinary
source records rather than merely counting their element headers. They contain
the labels `1` through `4` with explicit positions, final flags, character
height, orientation, and text-colour state. A product-private experiment maps
only this observed upright, single-digit profile through `ui-tools`' built-in
bitmap provider. It treats the source position as an approximate left-baseline
anchor, maps source height and axis order explicitly, retains
`diagnostic-only`, and warns that exact font, alignment, and text appearance
are not reproduced. Unsupported text, orientation, alignment, path, spacing,
colour, or extent state rejects before presentation. AR-0034 Cycle 27 retains
the accepted product-private mapping without admitting shared CGM text-layout
meaning. A maintainer-observed Edge run confirmed all four digits at their
leader-line endpoints and the visible approximation warning. Separate
ADR-0017 external-observer runs subsequently completed for the integer profile
(`46768-1788315286278755200`) and real profile
(`48228-1788315298832238500`) after malformed-successor containment,
unload/reload, and a further committed replacement.

The selected integer source also retains its encoded character-expansion
factor, standard `EDGE JOIN` indicator, and explicit 16-bit picture-body VDC
integer-precision override. These are importer-owned source snapshots only:
they do not change the diagnostic stroke or fallback glyph realization. The
selected witness consequently reports 83 deferred diagnostics. The only
remaining unnamed controls are two class-3 element-19 records: their source
class, element ID, offsets, framing, and occurrence count remain retained, but
their semantics are unresolved because this campaign has no authoritative
element-19 mapping. They are not named from memory or secondary implementation
folklore.

The real profile keeps the integer policy's 100,000-triangle ceiling and uses
separately evidenced limits of 32,768 points, 524,288 vertices, and 4 MiB of
estimated position-only mesh data. These are diagnostic-profile limits, not
general CGM presentation or Asset Viewer limits.

### AR-0034 structural diagnostic-outline classification

The 2026-09-02 schema-v6 local scan adds a corpus-private classifier instead
of widening the Asset Viewer's three exact S1000D profiles. Two repeated scans
produced byte-identical JSON with SHA-256
`25091328f1da0ce8dcc9892de5dbfd389903e77c3eb0c2c63a51dd39f6b63ee2`.
Across 80 unique payloads it classified 34 as bounded diagnostic-outline
candidates and rejected 46:

| Deterministic rejection reason | Unique payloads |
| --- | ---: |
| point ceiling exceeded | 29 |
| line colour unresolved or absent | 9 |
| primitive lowering incomplete | 7 |
| source text requires separately reviewed fallback | 1 |

The classifier also rejects multiple pictures, empty primitive sets,
unexecuted metafile defaults, active or unresolved clipping, unresolved line
type/width, and source/primitive/contour ceilings. It retains deferred feature
kinds in every result. Passing does not mean those features are realized; it
means the source is eligible for a separately bounded, visibly
`diagnostic-only` outline experiment.

The two already reviewed real-coordinate profiles pass the generic predicate.
The integer bicycle profile correctly does not, because its four labels rely on
the separately reviewed product-private fallback-text mapping. A newly selected
candidate, source hash
`077b9440e0675016df5088e9ba7c58c084a7e40c8bfdf2f557b16185d7ebac3f`,
then completed the corpus-only structural stroke probe with 2,407 primitives,
16,678 source points, 258,378 generated vertices, 86,126 triangles, and
3,100,536 estimated mesh bytes. Its grouped geometry fingerprint is
`edb9709067b66dd67d094effdc9f16d7b58474e0e8500984f5a285ca35d63919`;
its source-range fingerprint is
`616adb4dafbf7f6150b656d0a4f01b176ef3bb03901f149de4576904e0b6e399`.
The artifact remains below `target/asset-viewer/` and contains no CGM payload.

This is mechanism and selection evidence, not product admission. Manual/live
inspection of a newly accepted candidate and review of its retained omissions
remain required before replacing filename-specific Asset Viewer profiles.

Its framing-only descriptor inventory observes one raw real-VDC profile across
all 196 real-coordinate files. FIPS PUB 128 / ANSI X3.122-1986 Part 3 attributes
that profile as explicit IEEE floating-32, with the standards-defined fixed-32
VDC default active before its picture-body override. Both source-value layouts
are decoded with retained bytes and precision provenance. Omitted extents retain
`standard-default` provenance rather than masquerading as explicit source data.

This evidence does not expand the pinned redistributable WebCGM denominator,
does not make the local files ordinary CI dependencies, and does not establish
complete S1000D or CGM presentation. The staged importer, resource, and Asset
Viewer closure work is controlled by
[`S1000D CGM Gap Analysis And Closure Plan`](../Plans/Standalone/s1000d-cgm-gap-closure.md).

## Purpose

Build a deliberately selected Computer Graphics Metafile corpus that tests
whether CGM geometry can lower through Tokimu's provider-neutral presentation
geometry contracts:

```text
CGM fixture
    -> CGM decoding and profile interpretation
    -> CGM-owned semantic commands and attributes
    -> provider-neutral vector and paint records
    -> fill or stroke geometry
    -> mesh and diagnostic artifacts
```

The work is an engineering corpus, not a claim of complete CGM, WebCGM, CALS,
or ISO conformance. Its first purpose is to add an independent presentation
geometry producer and expose ownership, decoding, primitive-lowering,
attribute-state, topology, and diagnostic problems.

The key question is:

> Which CGM primitives naturally lower into Tokimu's presentation geometry
> without making CGM semantics part of the vector capability?

## Motivation And Existing Evidence

Tokimu already exercises presentation geometry through independent producers:

- UI surfaces;
- SVG documents and Lucide icons;
- font outlines;
- generated and synthetic geometry.

CGM adds useful pressure because it is a stateful graphics metafile rather than
an XML vector document or font outline. It can test whether the shared boundary
is genuinely producer-neutral while introducing different source semantics:

- ordered metafile elements;
- explicit picture and picture-body lifecycles;
- stateful line, edge, fill, color, and clipping attributes;
- several source encodings;
- geometric primitives that overlap with SVG but arrive through different
  format rules.

The conversation in `docs/Conversations/CGM Corpus Tests.md` identifies the
WebCGM test suite as the first acquisition candidate and the NIST CGM
conformance-testing report as methodology evidence. Both sources must be
verified and pinned during acquisition rather than treated as implicitly
available.

## Architectural Thesis

CGM is a source format and profile family. It must not become Tokimu's
canonical vector model.

```text
CGM importer
    owns encodings, element classes, metafile state, pictures, profiles,
    source attributes, source diagnostics, and provenance

Presentation geometry
    owns provider-neutral paths, contours, paint intent, clipping contracts,
    fill/stroke expansion, topology, and tessellation

Renderer
    owns GPU execution, uploads, batching, resource lifetime, and caches

Corpus harness
    owns case registration, stage artifacts, structural assertions,
    fingerprints, replay, and reports
```

CGM text, raster data, hyperlinks, DOM behavior, and profile-specific
interaction must not be disguised as vector geometry merely because they can
appear in the same metafile.

## Goals

- Acquire a reproducible, license-reviewed CGM fixture source.
- Preserve upstream fixtures verbatim and record exact provenance.
- Inventory profiles, encodings, case categories, and reference artifacts.
- Select a small geometry-first v1 corpus with a reason for every case.
- Decode one verified source encoding without silent recovery.
- Model enough CGM state to lower selected primitives correctly.
- Reuse the existing presentation-geometry artifact and validation pipeline.
- Distinguish format decoding, semantic interpretation, vector lowering,
  tessellation, and rendering failures.
- Report corpus coverage honestly against pinned denominators.
- Keep unsupported CGM and WebCGM semantics explicit and diagnostic.
- Gather evidence about whether the shared vector boundary survives a new,
  structurally different producer.

## Non-Goals

- Complete ISO 8632 or WebCGM conformance.
- Supporting every CGM encoding in the first milestone.
- Implementing WebCGM DOM APIs, scripting, hyperlinks, or browser behavior.
- Implementing CGM text, font selection, or text layout as vector paths.
- Implementing embedded raster images in the first geometry profile.
- Supporting CALS, ATA, S1000D, or another application profile merely because
  fixtures use CGM.
- Replacing SVG, UI, font, or Lucide providers with CGM abstractions.
- Exposing CGM element names through `VectorPath` or renderer contracts.
- Creating `tokimu-cgm` before an independent consumer and admission review
  justify promotion.
- Treating reference-image similarity as the sole geometry authority.
- Bulk-importing every available fixture before focused cases produce useful
  diagnostics.

## Upstream Candidates

### WebCGM test suite

The first acquisition candidate is the CGM Open WebCGM test suite:

```text
https://www.cgmopen.org/resources/test/
```

The acquisition slice must determine:

- whether the downloadable archive is still reachable;
- the archive's exact version and hash;
- its license or redistribution terms;
- which WebCGM versions and profiles are represented;
- which files are source CGM, reference images, XCF, HTML, scripts, or support
  material;
- which CGM encodings occur in the suite;
- whether individual cases can run independently from the original browser
  harness.

Site availability is not a fixture guarantee. If the original archive cannot
be fetched reproducibly, record the failure and investigate a trustworthy
mirror without representing the mirror as the original source.

### NIST methodology

The NIST report _Detailed Design Specification for Conformance Testing of
Computer Graphics Metafile (CGM) Interpreter Products_ is methodology and
historical evidence:

```text
https://www.nist.gov/publications/detailed-design-specification-conformance-testing-computer-graphics-metafile-cgm
```

It does not count as an executable fixture corpus unless associated test data
is located, its provenance is verified, and its redistribution terms permit
local inclusion.

## Proposed Fixture Layout

```text
third-party/fixtures/webcgm-test-suite/
    provenance.json
    README.md
    upstream/
    selected/
        selection-v1.toml
        feature-matrix.md
```

Rules:

- `upstream/` preserves the acquired source files verbatim.
- `selected/selection-v1.toml` references upstream files instead of copying
  them.
- reduced fixtures, if needed, live under `selected/derived/` and record their
  source case and every deliberate semantic removal.
- license and provenance records remain adjacent to the fixture source.
- downloaded archives and temporary extraction directories do not become
  additional authoritative copies.
- generated artifacts belong under the existing corpus artifact root, not
  beside third-party source fixtures.

## Coverage Accounting

The WebCGM suite may mix geometry, DOM, interaction, hyperlink, profile, and
reference-image cases. Tokimu must therefore report several denominators
separately:

1. Total upstream test cases in the pinned suite.
2. Total upstream source CGM files.
3. Total cases classified as geometry-relevant.
4. Unique upstream geometry cases represented by the selection.
5. Selected encoding variants.
6. Derived or synthetic cases.
7. Cases reaching decode, semantic, vector, mesh, image, or explicit
   unsupported stages.
8. Feature capability status from the matrix.

The primary geometry-selection metric is:

```text
unique upstream geometry cases represented
------------------------------------------ x 100
geometry-relevant cases in the pinned suite
```

Also publish the broader suite percentage:

```text
unique upstream cases represented
--------------------------------- x 100
all cases in the pinned suite
```

Neither percentage is a conformance score. Passing several derived cases from
one source does not increase unique upstream coverage.

The current acquisition and selection baseline is:

```text
955 acquired upstream files
353 acquired CGM source files
341 acquired reference PNG files
232 published static case IDs
129 geometry-classified CGM files
70 selected unmodified static cases
37 selected geometry-classified cases
69 lifecycle-decoded cases
70 corpus-runner cases
33 source-only corpus-runner cases
34 source-to-vector corpus-runner passes
1 expected source-profile boundary
2 expected source-to-vector topology boundaries
0 conformance claims
```

The 70 selected cases represent 19.8% of the 353 CGM files in the archive.
This is a source-file ratio, not the geometry-selection metric and not a
conformance score. The 37 selected geometry-classified cases represent 28.7%
of the current 129-case geometry denominator; this remains scope evidence,
not a conformance score.

The generated `inventory.json` classifies every source CGM file once using
its upstream module plus stable filename evidence. The classification is a
scope map, not a conformance judgment: it separates geometry pressure from
text, raster, DOM, hyperlink, interaction, profile, and support material.
Unknown semantics remain conservatively classified as profile or support
rather than being counted as geometry.

The geometry-relevant denominator is the generated
`inventory.json.classification.categories.geometry` count. Re-run
`scripts/prepare-webcgm-corpus.ps1` to regenerate this evidence from the
pinned archive.

Current generated classification totals:

| Category | CGM sources | Scope |
| --- | ---: | --- |
| Geometry | 129 | Primitive and presentation-geometry pressure |
| Text | 56 | Character, font, encoding, and text scenarios |
| Raster | 8 | Cell arrays and raster-color scenarios |
| DOM | 25 | WebCGM structure, node, and XCF scenarios |
| Hyperlink | 5 | WebCGM linking scenarios |
| Interaction | 22 | Dynamic, animation, view, and interaction scenarios |
| Profile | 87 | Descriptors and profile-specific behavior outside v1 geometry |
| Support | 21 | Inventory, target, historical, or comparison helpers |

## First Selection Profile

The first selection should favor independent, bounded geometry evidence.
Candidate case IDs must be verified against the acquired suite before they are
added to the manifest.

| Priority | Capability | Intended evidence |
| --- | --- | --- |
| 1 | Metafile and picture lifecycle | descriptor order, picture boundaries, explicit defaults |
| 1 | VDC extent and scaling | source coordinate normalization without renderer assumptions |
| 1 | Polyline | open path, line attributes, stroke evidence |
| 1 | Polygon | closed contour, fill and edge distinction |
| 1 | Rectangle | primitive lowering and finite bounds |
| 1 | Circle | curved closed geometry through shared flattening |
| 1 | Ellipse | non-circular radii and orientation |
| 2 | Circular and elliptical arcs | endpoint, center, direction, closure, and arc type |
| 2 | Polygon set | multiple contours, visibility flags, and topology pressure |
| 2 | Fill style and color | stateful attribute resolution into paint intent |
| 2 | Line, edge, cap, and join attributes | separation of source state from shared stroke expansion |
| 2 | Clipping rectangle | CGM clip state lowered into the admitted clipping boundary |
| 2 | Transform or mapping pressure | source coordinate mapping and composed presentation geometry |
| 3 | Multiple pictures | lifecycle reset and independent state |
| 3 | Cell array | explicit deferred raster boundary |
| 3 | Text | explicit deferred text/presentation boundary |

The v1 selection should contain roughly 10 to 25 focused cases. More cases are
admitted only after failures remain attributable to a stable stage.

## Candidate Intermediate Model

The first importer should not lower raw element bytes directly into
`VectorPath`. Introduce an example-side CGM semantic record sufficient to make
source ownership and state resolution observable:

```rust
pub struct CgmDocument {
    pub source: CgmSourceInfo,
    pub metafile: CgmMetafileDescriptor,
    pub pictures: Vec<CgmPicture>,
}

pub struct CgmPicture {
    pub name: Option<String>,
    pub descriptor: CgmPictureDescriptor,
    pub records: Vec<CgmPresentationRecord>,
}

pub struct CgmPresentationRecord {
    pub primitive: CgmPrimitive,
    pub resolved_style: CgmResolvedStyle,
    pub clip: Option<CgmClipState>,
    pub source_element: CgmElementIdentity,
}
```

These are candidate shapes, not admitted engine APIs. They should preserve:

- picture lifecycle;
- VDC type, extent, precision, and mapping decisions;
- element identity and source offsets;
- resolved state at each primitive;
- primitive-specific source parameters;
- unsupported elements and profile diagnostics;
- source provenance.

Only after state is resolved should a CGM adapter produce provider-neutral
vector and paint records.

## Encoding Policy

CGM defines binary, character, and clear-text encodings. WebCGM fixture
inventory must establish which encodings are actually present.

The first implementation admits exactly one encoding based on fixture evidence.
Preference should go to the encoding that:

- is used by the selected geometry cases;
- can be identified deterministically;
- has available normative or trustworthy decoding references;
- permits bounded parsing with explicit length and precision checks.

Other encodings must produce an explicit `unsupported-encoding` diagnostic.
Encoding detection must not guess based on partial successful parsing.

## Structural Validation

Every admitted case should validate applicable invariants:

- bounded and deterministic decoding;
- valid element class, ID, length, partition, and parameter boundaries;
- supported precision and coordinate types;
- explicit metafile, picture, and picture-body lifecycle;
- finite source and normalized coordinates;
- finite and ordered VDC extents;
- resolved line, edge, fill, color, and clipping state;
- preserved open and closed topology;
- no silently discarded primitives or trailing parameters;
- finite vector bounds;
- finite mesh vertices and indices;
- indices within range;
- no unexpected zero-area triangles;
- expected contour and connected-component counts;
- output bounded by the resolved clipping region when clipping is admitted;
- repeatable fingerprints for identical input and policy.

State resets at metafile and picture boundaries need dedicated tests. A
stateful interpreter that leaks one fixture's attributes into another is a
corpus failure even when the resulting geometry remains finite.

## Artifact Model

Reuse the stage-aware artifacts already established by
`presentation-geometry-corpus`:

```text
source metadata
decode.json
cgm.json
vector.json when lowering succeeds
mesh.json
mesh-fingerprint.json
graph.json
report.json
contours.svg
mesh.svg
optional deterministic CPU image
optional separately labeled native screenshot
```

CGM-specific artifacts should add:

- source encoding and profile;
- element counts by class and ID;
- source offsets or record identities;
- metafile and picture descriptors;
- VDC type, precision, extent, and normalization policy;
- resolved attribute-state changes;
- unsupported element inventory;
- reference-image identity when supplied upstream.

Structural artifacts are authoritative for geometry validation. Reference
images are complementary evidence and do not replace stage assertions.

The first stage whose artifact diverges is the owning diagnostic boundary.

## Failure Semantics

Failures must be explicit and stage-owned:

| Boundary | Example failure |
| --- | --- |
| Acquisition | unreachable archive, hash mismatch, unclear redistribution terms |
| Encoding | unsupported encoding, truncated command, invalid partition or length |
| CGM semantics | invalid element order, unsupported precision, missing picture body |
| State resolution | invalid color index, undefined bundle, leaked picture state |
| Primitive lowering | unsupported primitive, malformed polygon set, non-finite arc |
| Vector | lost closure, unsupported topology, invalid clip |
| Mesh | tessellation error, non-finite vertex, degenerate output |
| Reference evidence | missing or mismatched reference image identity |

The importer must not:

- silently skip unknown primitives while claiming a structural pass;
- substitute a different precision, fill style, or encoding;
- flatten CGM text into placeholder rectangles;
- treat raster data as a vector pass;
- use a reference image to infer missing source semantics;
- continue across a malformed element boundary when the next offset is not
  trustworthy.

Unsupported cases should still emit source, provenance, decode, graph, and
report artifacts when those stages are valid.

The current runner follows this rule for the selected v1 profile: source-only
cases emit `source.cgm`, `cgm.json`, and `graph.json`; the polygon-set boundary
also records an expected non-produced vector graph node; and only successful
lowerings write `vector.json`.

## Implementation Location

Incubate reusable CGM parsing and lowering under:

```text
corpus/lib/cgm-corpus/
```

Register CGM presentation cases through:

```text
corpus/lib/presentation-geometry-corpus/
```

Add a focused visual browser only after structural artifacts are useful:

```text
corpus/ui/hello-ui-cgm/
```

Do not create `tokimu-cgm` during this plan.

## Implementation Slices

### Slice 0: Verify Sources And Ownership

Deliverables:

- [x] Verify the CGM Open suite location and archive availability.
- [x] Locate and record version, profile, license, and redistribution terms.
- [x] Record the NIST report as methodology evidence.
- [x] Search the repository for an existing CGM parser, fixture, or overlapping
      geometry importer before adding a new abstraction.
- [x] Record the proposed importer, vector, renderer, and corpus ownership
      boundaries.

Acceptance criteria:

- [x] At least one lawful, reproducible fixture source is identified, or the
      plan records a concrete acquisition blocker.
- [x] No fixture is committed without provenance and redistribution evidence.
- [x] CGM semantics remain importer-owned.
- [x] No first-party crate or new engine boundary is introduced.

### Slice 1: Acquire And Inventory The Upstream Suite

Deliverables:

- [x] Add a bounded preparation script under `scripts/`.
- [x] Download or ingest the exact upstream archive without silently selecting
      a moving latest version.
- [x] Verify and record the archive hash.
- [x] Preserve upstream contents verbatim.
- [x] Inventory file types, case IDs, profiles, encodings, reference images,
      harness files, and support assets.
- [x] Add `provenance.json`, fixture `README.md`, and source license records.
- [x] Keep temporary archives and extraction work outside authoritative fixture
      paths and out of Git.

Acceptance criteria:

- [x] Re-running preparation either reproduces the same fixture identity or
      fails with a useful mismatch diagnostic.
- [x] The inventory supplies stable denominators for total cases, source CGM
      files, geometry-relevant cases, and encodings.
- [x] Upstream source files are byte-identical to the pinned archive.
- [x] The preparation script does not rewrite selected manifests or reviewed
      artifacts implicitly.

### Slice 2: Classify And Select Corpus V1

Deliverables:

- [x] Classify upstream cases as geometry, text, raster, DOM, hyperlink,
      profile, interaction, or support material.
- [x] Create `selection-v1.toml`.
- [x] Create `feature-matrix.md`.
- [x] Select 10 to 25 high-return geometry cases.
- [x] Record capability, reason, expected stage, encoding, profile, and explicit
      unsupported boundaries for every case.
- [x] Record reference-image identity without treating it as structural truth.

Acceptance criteria:

- [x] Every selected case has one authoritative upstream source.
- [x] Selection and coverage counts are reproducible from the inventory.
- [x] Text, raster, DOM, hyperlink, and interaction cases are not reported as
      geometry failures.
- [x] No derived fixture is counted as another unique upstream case.

### Slice 3: Decode One Encoding Safely

Deliverables:

- [x] Create `corpus/lib/cgm-corpus`.
- [x] Detect and admit one verified fixture encoding.
- [x] Decode bounded element headers, lengths, partitions, parameters, and
      source offsets.
- [x] Decode the minimal metafile and picture lifecycle.
- [x] Preserve unsupported elements as structured diagnostics.
- [x] Add malformed, truncated, oversized, and unsupported-encoding tests.

Acceptance criteria:

- [x] One selected fixture decodes deterministically into inspectable elements.
- [x] Invalid lengths and partitions cannot panic or read out of bounds.
- [x] Unknown and unsupported elements identify class, ID, picture, and source
      offset where available.
- [x] Other encodings fail explicitly.
- [x] Decoding performs no rendering and creates no `VectorPath`.

### Slice 4: Resolve CGM State And Coordinates

Deliverables:

- [~] Decode the required VDC type, precision, extent, scaling, and color
      descriptors for selected cases. Integer VDC type/precision, color
      precisions, direct-color value extent, picture scaling mode, color
      selection mode, and source VDC extent are inspected; color normalization
      is available only for explicit direct values and explicit picture-local
      palette entries.
- [~] Model metafile, picture, and picture-body state transitions. Picture
      descriptors attach to the lifecycle model, and every primitive captures
      an explicit CGM presentation-state snapshot; standard defaults, bundles,
      and missing-palette resolution remain pending.
- [~] Resolve line, edge, fill, color, and clipping attributes needed by v1.
      The selected line width/color, interior style, fill color, edge
      width/color/visibility, line cap, and line join records are preserved as
      picture-local source-state mutations and snapshots. The demonstrated
      standard solid interior value is classified, and an explicitly resolvable
      fill colour produces a source-only solid-fill candidate without producing
      a renderer fill. `CLIP RECTANGLE` and
      `CLIP INDICATOR` are preserved as distinct picture-body control state
      and snapshotted with later primitives; they are not yet applied to vector
      geometry. Explicit 8-bit picture-local colour-table entries resolve
      indexed source colours only when present in the primitive snapshot;
      standard palettes, bundles, defaults, and
      provider-neutral paint resolution remain pending.
- [~] Reset descriptor state at documented lifecycle boundaries. A two-picture
      fixture verifies that VDC extent, color-selection mode, and explicit line
      width do not leak into the second picture; clip-state evidence remains
      pending.
- [~] Record normalization and source-to-presentation transforms. The
      descriptor model exposes a renderer-independent source-order
      VDC-to-unit-square normalization helper, and the admitted primitive
      adapter consumes it after resolving source-space primitive semantics.

Acceptance criteria:

- [x] Selected primitives carry deterministic explicit source-state snapshots
      and distinguish demonstrated solid source interiors from unadmitted
      style values. Explicitly resolvable solid fills appear as source-only
      candidates; provider-neutral paint resolution remains deferred.
- [x] Two pictures cannot leak explicit style or clipping state into one
      another in the bounded binary decoder tests.
- [x] Unsupported precision and color models fail at the CGM semantic stage.
      Real VDC coordinates, non-16-bit integer VDC precision, and non-8-bit
      direct/indexed colour precision return explicit semantic diagnostics
      before primitive or paint interpretation.
- [x] Normalization produces finite coordinates and preserves orientation.
      The VDC helper preserves source corner ordering, rejects degenerate
      extents, and uses wide intermediate arithmetic so full signed coordinate
      ranges cannot overflow before producing finite normalized coordinates.
- [x] Renderer dimensions do not influence semantic interpretation. VDC
      normalization accepts only source extent and source point inputs; the
      focused regression coverage has no renderer or window dependency.

### Slice 5: Lower Basic Primitives

Deliverables:

- [x] Lower polyline, polygon, rectangle, circle, ellipse, and bounded open
      circular and elliptical arcs. The seven admitted forms now
      lower to the shared `VectorPath` contract. Circle and ellipse flattening
      are deterministic in source VDC space before normalization; ellipses use
      their CGM conjugate-diameter endpoints.
- [~] Preserve open versus closed source topology. The admitted straight forms
      retain explicit topology in the CGM adapter and `VectorContour`.
- [x] Keep fill and edge intent distinct. Lowered primitives now expose a
      CGM-owned presentation record that distinguishes open-line stroke intent
      from closed fill and edge intent, including explicit visible or hidden
      edges. Raw source colours and widths remain provenance until colour
      normalization, palette, and default-style policy are established.
- [~] Reuse shared vector and flattening contracts where they already exist.
      The closed P1 control separately reuses existing generic nonzero fill;
      stroke execution remains unadmitted because no bounded source profile
      establishes it.
- [x] Emit `cgm.json` and `vector.json` through the shared corpus artifact
      writer. The records preserve CGM source evidence separately from the
      provider-neutral lowered paths.

Acceptance criteria:

- [x] At least five semantically distinct selected cases reach vector evidence.
      `POLYLN01`, `POLYGN01`, `RCTNGL01`, `CIRCLE01`, `ELLIPS01`, `CIRARC01`,
      and `ELLARC01` lower deterministically with finite paths and structural
      bounds.
- [~] Primitive bounds and contour counts match expected structural evidence.
      The selected paths now assert finite bounds, topology, and deterministic
      circle/ellipse contour counts; fixture-specific expected bounds remain
      pending artifact emission.
- [x] No CGM element names or profile types enter shared vector contracts. CGM
      state, provenance, and primitive topology remain on `CgmVectorPrimitive`;
      the shared value is only `ui_tools::VectorPath`.
- [x] Unsupported primitives emit explicit diagnostics without being dropped.
      `PLGSET01` reaches an expected `UnsupportedPrimitiveLowering` boundary
      whose source evidence remains available in `cgm.json`.
- [x] Repeated runs produce identical normalized vector fingerprints. The
      corpus emits an order-preserving `vector-fingerprint.json` beside every
      admitted `vector.json`, and focused coverage re-emits a selected case to
      prove byte-identical structural evidence.

### Slice 6: Add Arcs, Polygon Sets, And Clipping

Deliverables:

- [x] Lower selected open circular and elliptical arc forms through the CGM
      adapter. `CIRARC01` resolves center/start/end/radius; `ELLARC01` resolves
      conjugate diameters with start/end vectors.
- [~] Preserve arc direction and closure semantics. The admitted open forms
      sweep counter-clockwise with endpoint-inclusive deterministic samples;
      `CRARCC01` and `ELARCC01` preserve their chord-versus-pie closure
      selectors and lower each to distinct finite closed `VectorPath`
      contours: pie adds the source center before generic closure, while chord
      closes arc end to start. `CRARC301` and its independent comparison
      witnesses `CRARC302` and `CRARC303` reconstruct finite circumcircles and
      select open start-to-end sweeps through their source intermediate
      points. `CRAR3C01` separately preserves chord/pie closure over the same
      source-selected circle reconstruction. These cases do not admit paint or
      mesh execution.
- [~] Preserve one bounded polygon-set source profile. `PLGSET01` now decodes
      its ordered 16-bit VDC point records with explicit `visible`,
      `invisible`, `close-visible`, and `close-invisible` edge semantics.
      Vector lowering rejects the profile explicitly until its multi-boundary
      topology can be modeled without treating it as an ordinary polygon.
- [~] Preserve one admitted clipping-rectangle profile. `CLIPNG01` decodes
      `CLIP RECTANGLE` and `CLIP INDICATOR` into explicit CGM control state;
      C1 separately proves importer-resolved rectangular clipping through the
      existing generic helper, while ordinary-pipeline clipping remains
      deferred without a composite source witness.
- [x] Add focused synthetic cases for ambiguous or malformed boundaries exposed
      by upstream inputs. Partial polygon-set records and unknown clip
      indicators fail during CGM decoding before any vector geometry exists.

Acceptance criteria:

- [x] Arc endpoints, direction, closure, and bounds are structurally asserted.
      `CIRARC01` verifies the counter-clockwise source sweep and its endpoint
      samples; `ELLARC01` verifies its source-derived conjugate-basis
      endpoints remain inside finite lowered bounds.
- [x] Polygon-set topology is rejected explicitly until its point/flag
      semantics can be preserved.
- [x] The separate C1 control output remains within its importer-resolved clip
      region. The ordinary source-to-vector pipeline does not execute clipping.
- [ ] Synthetic diagnostics do not increase upstream coverage.
- [x] Source/decode failure is attributed to the source stage before vector
      lowering, and the explicit polygon-set boundary is attributed to CGM
      vector lowering. P1/C1 retain separate generic-operation attribution;
      the ordinary pipeline correctly reports no CGM mesh production.

### Slice 7: Integrate Mesh And Stage Artifacts

Deliverables:

- [x] Register fourteen admitted primitive and source-state passes plus one
      expected polygon-set topology boundary with
      `presentation-geometry-corpus`. Mesh-stage registration waits for
      resolved provider-neutral paint intent.
- [x] Emit `source.cgm`, `cgm.json`, `vector.json`, and `graph.json` for each
      admitted source-to-vector case. `cgm.json` includes source-only
      primitive snapshots (kind, active attributes, and controls), while
      `vector.json` remains provider-neutral. `graph.json` explicitly marks
      mesh as not produced while paint intent remains unresolved.
- [~] Record decoder, normalizer, flattening, stroke, and tessellator algorithm
      identities. Source/vector artifacts record input hash and CGM flattening;
      stroke and tessellator identities remain intentionally unavailable until
      a paint-to-mesh slice is admitted.
- [~] Add structural assertions for finite geometry, indices, degenerates,
      bounds, contours, and components. Every admitted source-to-vector case
      now verifies exact primitive provenance, finite geometry and bounds, and
      source-declared open/closed contour topology. Mesh indices, components,
      and mesh degenerates remain pending until CGM paint-to-mesh is admitted.
- [x] Investigate `INTSTL01` explicit-solid-fill degenerates without admitting
      any CGM mesh artifact. One source self-intersection produced two
      zero-width scanline halves in the shared tessellator; its generic repair
      retains 68 finite, non-degenerate triangles. CGM still stops at
      source-to-vector because a composite CGM paint-and-edge profile remains
      unadmitted.
- [x] Clear stale downstream artifacts after an earlier-stage failure. Source
      and expected-boundary cases remove stale vector, mesh, and image outputs;
      successful vector-only cases also remove stale mesh outputs before
      writing their honest graph boundary.

Acceptance criteria:

- [~] P1 retains finite generic closed-fill control geometry. No open-stroke
      or composite CGM mesh result is admitted, so this criterion remains
      incomplete for the ordinary CGM pipeline.
- [x] The first intentional downstream boundary is visible in `graph.json`.
      Current cases end at provider-neutral vectors and label mesh as an
      expected non-production state; a full failure report remains pending.
- [x] Ordinary corpus runs and read-only comparisons do not mutate reviewed
      golden artifacts. A test snapshots reviewed bytes around both operations;
      generated diagnostics continue to target `target/` only.
- [x] Golden updates are explicit and case-scoped. Stable hashed case IDs map
      to distinct reviewed directories, and only the explicit `bless`/
      `bless-all` commands call the fixture-writing workflow.
- [x] The corpus harness contains no duplicate CGM parser or lowering logic.
      It consumes the `cgm-corpus` inspection and lowering APIs and projects
      their attributed results into generic corpus reports and artifacts.

### Slice 8: Add Visual And Reference Evidence

Deliverables:

- [ ] Save deterministic CPU images through the existing screenshot helper.
- [ ] Record dimensions, color assumptions, source stage, and image hash.
- [x] Associate upstream reference images by case identity when available.
      All 70 selected cases retain upstream PNG paths and SHA-256 values in
      `selection-v1.toml`; `verify-webcgm-corpus.ps1` verifies that reference
      provenance beside the pinned source corpus. These images remain upstream
      reference evidence, never generated Tokimu output.
- [ ] Add optional manual native-window screenshots as separately labeled
      evidence.
- [ ] Evaluate differential image comparison only after structural stages are
      stable.

Acceptance criteria:

- [ ] Image evidence never replaces source, semantic, vector, or mesh
      assertions.
- [ ] Reference images are never reported as generated Tokimu output.
- [ ] Color-space, antialiasing, and tolerance policy are recorded before
      differential comparison.
- [ ] Headless structural validation remains usable without a window or GPU.

### Slice 9: Expand The Selection By Feature

Deliverables:

- [x] Add cases in small primitive- or state-oriented batches. Each expansion
      records one bounded primitive, descriptor, attribute, or source-state
      target and recalculates the selection inventory.
- [x] Prioritize independent upstream cases over many variations of one source.
      Comparison controls such as `POLYGN02`, `ELLIPS02`, `CRARCC02`, and
      `LINCAP02` are separately authored upstream fixtures with retained hashes.
- [x] Add the independent `DPLYLN01` disjoint-polyline witness and preserve
      each source point pair as a separate open contour through the existing
      vector boundary.
- [x] Add the independent `POLYMK01` polymarker witness as source-only
      evidence, including explicit marker type, raw size, and colour state;
      marker realization remains unadmitted.
- [x] Add the independent `POLYGN02` polygon control and prove it remains a
      finite closed contour through the existing vector boundary without
      inferring CGM paint or edge execution.
- [x] Add the second independent `POLYGN03` polygon control and retain its
      closed-contour evidence at the same source-to-vector boundary.
- [x] Add the independent `POLYBZ02` continuous PolyBezier control. After the
      local S1000D campaign supplied real-coordinate pressure, it and the
      discontinuous/comparison controls lower importer-side to ordinary open
      contours while preserving source continuity and control points.
- [x] Add the independent `PLGSET02` open-edge control as an expected
      topology boundary without synthesizing generic contours or edge output.
- [x] Add the independent `CLIPNG03` explicit-`OFF` subset-rectangle control
      and retain ordinary non-clipping vector lowering.
- [x] Add `COLRMD02` as source-only evidence for exact direct/indexed
      colour-mode ordering and colour-table mutations without claiming a
      composite CGM paint profile.
- [x] Add `ELLIPS02` as an independent conjugate-diameter ellipse control
      through the existing finite closed-path lowering.
- [x] Add `ELLIPS03` as an independent ellipse control retaining source
      edge-width state beside the same existing vector lowering.
- [x] Add `ELLARC02` as an independently rotated elliptical-arc control.
      Its source start/end vectors select rays into the rotated ellipse; the
      existing adapter lowers the resulting finite open sweep without treating
      those vectors as literal endpoint coordinates.
- [x] Add `LINSTL02` to preserve source dash line-type state beside ordinary
      open paths without admitting provider-neutral dash realization.
- [x] Add `LINSTL06` as a contrasting arrow line-type source control while
      retaining ordinary open paths and withholding generic arrow realization.
- [x] Add `EDGSTL01` to retain explicit source edge types 2–5 beside ordinary
      closed paths; implicit type-1 remains unresolved without admitting
      generic edge patterns.
- [x] Add `EDGCOL01` to retain explicit indexed edge-colour source state beside
      ordinary closed paths without claiming generic paint or edge realization.
- [x] Add `LINCOL01` as an independent line-colour source-state control beside
      ordinary open paths without claiming provider-neutral paint realization.
- [x] Add `REALPR01` as a real-precision source boundary. Its unsupported
      descriptor is retained as a diagnostic and real-valued attribute bytes
      remain raw rather than becoming guessed generic width or marker-size
      semantics.
- [x] Add `CRARCC02` as an independent chord-closed circular-arc control
      through the existing finite closed-path lowering.
- [x] Add `MITRLM01` as an independent encoded mitre-limit source-state
      control beside ordinary open paths without selecting generic stroke
      expansion.
- [x] Add `LINCAP02` as an independent line-end/dash-cap source-state control.
      Its six exact encoded pairs remain CGM evidence beside finite open paths;
      generic cap, dash, and stroke expansion remain unadmitted.
- [x] Recalculate all coverage denominators after every admitted batch. The
      current pinned selection is 70/353 source files and 37/129
      geometry-classified files; its runner disposition is 38 vector passes,
      30 source-only cases, no expected source-profile boundary, and two
      expected topology boundaries.
- [x] Preserve explicit expected-invalid and expected-unsupported cases:
      `VDCEXT05` graduated after attributed real-VDC support, while `PLGSET01`
      and `PLGSET02` retain their expected lowering boundaries.
- [x] Record runtime and keep focused local execution practical. A release
      `run-prefix cgm/` observation completed the then-selected 69 cases,
      including diagnostic artifact emission, in 746.804 ms on 2026-08-25;
      the 70-case selection completed in 812.478 ms after adding `LINCAP02`.
      The runner
      reports end-to-end elapsed time and supports stable case-ID prefixes.
      These are corpus observations, not an importer-only budget or performance
      guarantee.

Acceptance criteria:

- [x] Every batch has a named capability target and likely owning stage. The
      pinned manifest records capability, reason, and expected disposition;
      the checklist records why later presentation stages remain withheld.
- [x] Passing case count is not substituted for upstream coverage. Source-file
      and geometry-classified denominators remain separately reported beside
      runner dispositions, and neither is described as conformance.
- [~] Broad runs can be filtered by exact case or stable case-ID prefix. The
      prefix covers producer and curated case families without adding a CGM-
      specific runner path; primitive, profile, encoding, and stage filters
      remain parked until a second producer demonstrates shared filter
      vocabulary rather than CGM-specific metadata.
- [x] Unsupported cases remain useful evidence rather than silent exclusions.
      Expected source and topology boundaries remain registered, attributed,
      artifact-producing cases and contribute to the selection inventory.

### Slice 10: Architectural Review

Deliverables:

- [x] Record whether CGM is a genuinely independent producer of the shared
      presentation-geometry boundary. Thirty-eight selected source-to-vector
      cases consume importer output through existing `VectorPath` contracts.
- [x] Record whether native curve ownership remains importer-side or gains new
      pressure for shared curve representation. Admitted CGM arcs and
      PolyBezier cubics flatten importer-side into ordinary paths. Continuous
      and discontinuous PolyBezier topology remains source-owned, so no shared
      native-curve representation is earned.
- [x] Record whether stateful paint and clipping resolution expose missing
      provider-neutral contracts. Separate resolved fill and rectangular-clip
      controls reuse existing generic operations. `CLIPNG05` retains pressure
      for open-path clipping without admitting it or a composite CGM profile.
- [x] Evaluate whether `cgm-corpus` remains example support or has a real
      non-example consumer. `presentation-geometry-corpus` consumes its public
      inspection and lowering APIs independently of the visible example.
- [x] Keep parser/provider promotion separate from presentation-geometry
      findings. The parser remains corpus support and no first-party provider
      or capability promotion follows from the vector evidence.
- [x] Update the SDD, roadmap, Architectural Review, or ADR only when observed
      evidence changes an accepted boundary. AR-0034 records No Change; the SDD
      and ADR set therefore require no boundary revision for this cycle.

`AR-0034` confirms CGM as independent source-to-vector pressure and closes
with no shared-contract change. It demonstrates separate importer-resolved
paint and clipping controls through existing generic operations, while
withholding a composite profile, edge execution, raster execution, CGM mesh,
and capability-promotion claims.

Acceptance criteria:

- [x] The review distinguishes source-format support from geometry capability
      evidence.
- [x] No shared contract is proposed; the independent-producer promotion gate
      is therefore not invoked.
- [x] No crate is promoted solely because the fixture corpus exists.
- [x] Deferred text, raster, interaction, encoding, profile, and composite
      presentation questions remain documented.

## First Working Milestone

The first milestone is:

```text
one pinned CGM geometry fixture
    -> one verified encoding
    -> metafile and picture lifecycle
    -> one polyline and one polygon
    -> CGM semantic artifact
    -> provider-neutral vector artifact
    -> finite stroke and fill meshes
    -> stage report and deterministic fingerprints
```

This milestone does not require arcs, text, raster data, WebCGM interaction,
reference-image comparison, all encodings, a visual browser, or a first-party
CGM crate.

## Validation

Focused validation should include:

```powershell
cargo test -p cgm-corpus
cargo test -p presentation-geometry-corpus --lib
cargo fmt --all
```

Before a checkpoint that changes shared public APIs, also run:

```powershell
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Acquisition validation should verify:

- archive and selected-source hashes;
- fixture counts and selection references;
- license and provenance presence;
- no missing support files;
- no implicit network access during ordinary tests.

## Risks And Mitigations

### The Corpus Becomes A General CGM Product

Risk: geometry testing expands into complete profile, DOM, browser, text, and
raster support.

Mitigation: admit cases by current architectural question and record every
other feature as an explicit boundary.

### Stateful Interpretation Leaks Into Vector

Risk: shared geometry types begin carrying CGM bundles, element classes, or
picture state.

Mitigation: resolve source state into provider-neutral records before vector
lowering.

### Multiple Encodings Obscure Semantic Failures

Risk: binary, character, and clear-text decoding are implemented together and
make failures difficult to localize.

Mitigation: admit one verified encoding first and preserve encoding-neutral
semantic tests separately.

### Reference Images Become The Authority

Risk: a visually similar output hides incorrect topology, state, or source
interpretation.

Mitigation: require semantic, vector, and mesh evidence before image
comparison.

### Upstream Availability Or Licensing Is Unclear

Risk: an old suite disappears or cannot lawfully be redistributed.

Mitigation: verify provenance and terms before committing fixtures; retain the
plan and inventory tooling even if acquisition must stop.

### Format Parser Becomes Engine Architecture

Risk: a test importer is promoted because it handles many fixtures.

Mitigation: keep it under example support until a real application consumer
and architectural review justify admission.

### Bulk Coverage Produces Unactionable Failures

Risk: hundreds of cases fail across unrelated semantics.

Mitigation: start with a small selected profile, filter by stage and feature,
and expand only after artifacts localize failures.

## Acceptance Criteria

This plan is complete when:

- a lawful upstream source is pinned with reproducible provenance;
- suite and geometry-relevant denominators are recorded;
- a versioned selection and feature matrix explain every admitted case;
- one encoding decodes with bounded failure semantics;
- metafile, picture, state, and coordinate semantics are inspectable;
- basic primitives, at least one arc, and one clipping case reach the shared
  vector boundary or an explicit unsupported boundary;
- open stroke and closed fill cases produce deterministic structural artifacts;
- CGM, vector, mesh, and optional image failures are distinguishable;
- source-format semantics do not leak into vector or renderer contracts;
- coverage reporting makes no conformance claim;
- architectural review records what CGM establishes about shared presentation
  geometry and what remains importer-specific.

## Graduation Criteria

The CGM importer or corpus support should be considered for promotion beyond
`corpus/lib` only when:

- at least one non-example consumer needs CGM import;
- public semantic contracts have survived independent fixtures and another
  caller;
- encoding, state, and primitive diagnostics are stable;
- provider implementation details do not leak through public APIs;
- promotion simplifies ownership compared with continued incubation;
- an Architectural Review explicitly recommends admission.

Until then, CGM remains an evidence-producing external format adapter.

## References

- `docs/Libraries/README.md`
- `docs/Conversations/CGM Corpus Tests.md`
- `docs/Libraries/w3c-svg-corpus-testing.md`
- `docs/Libraries/khronos-gltf-corpus-testing.md`
- `docs/Plans/Standalone/presentation-geometry-corpus-harness.md`
- `docs/testing-strategy.md`
- `docs/ADR/ADR-0003-capability-ownership-boundary.md`
- `docs/Architectural Reviews/AR-0001-shared-vector-presentation-geometry.md`
- `corpus/lib/presentation-geometry-corpus`
- CGM Open WebCGM test resources:
  `https://www.cgmopen.org/resources/test/`
- NISTIR 5146:
  `https://www.nist.gov/publications/detailed-design-specification-conformance-testing-computer-graphics-metafile-cgm`
- FIPS PUB 128 / ANSI X3.122-1986 CGM standard:
  `https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub128.pdf`
