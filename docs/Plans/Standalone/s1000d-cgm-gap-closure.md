# S1000D CGM Gap Analysis And Closure Plan

| Field | Value |
| --- | --- |
| Status | Closed — selected-profile campaign complete; broader semantics and protected-source redistribution parked |
| Date | 2026-09-01 |
| Scope | Local `third-party-no-redist/S1000D` CGM compatibility, importer evidence, and bounded Asset Viewer presentation |
| Governing review | AR-0034; reopen only on its named semantic triggers |
| Related plans | CGM corpus testing, CGM semantic lowering control matrix, Asset Viewer |
| Fixture authority | Local evaluation material; no redistribution or package inclusion |
| Next action | Close live replacement/failure containment evidence before Asset Viewer integration |

## Purpose

Close the observed gap between Tokimu's bounded WebCGM evidence and the local
S1000D CGM collection without turning “the parser accepted some bytes” into a
claim of complete technical-illustration presentation.

The work should make every unique local CGM accountable at four separate
boundaries:

```text
binary/source inspection
    -> source-semantic retention
    -> provider-neutral vector lowering
    -> bounded consumer presentation
```

Each file must end with an explicit `complete`, `partial`, `diagnostic-only`,
or `unavailable` outcome and an attributed stopping reason. No file is silently
excluded from the denominator.

## Discovery Baseline

An uncommitted, read-only scan on 2026-09-01 used the current default CGM
decode limits and inspected every `.CGM` file below the local S1000D root. It
did not copy or modify the fixtures.

### Inventory

| Issue directory | CGM files |
| --- | ---: |
| Issue 2.3 | 39 |
| Issue 3 | 39 |
| Issue 4.1 | 40 |
| Issue 5 | 41 |
| Issue 6 | 40 |
| Total | 199 |

The permanent duplicate-aware inventory identifies **80 unique byte contents**
within those 199 files. File and unique-content counts are therefore retained
as separate denominators throughout this plan.

The first sweep observed:

- 3 files decode under the current integer-VDC profile;
- 196 files reject at `VDC TYPE 1` before primitive interpretation because
  real VDC coordinates are intentionally unsupported;
- the 3 decoded files are byte-identical copies of
  `ICN-07GB6-BIKECI0001-001-01.CGM` in Issues 4.1, 5, and 6;
- their shared SHA-256 is
  `CDA28D1F650B1B266F26CB3756C28A6022926E8BD4ECE1A59068BAD6D6718253`;
- each decoded copy contains 2,293 elements, one picture, 2,097 primitives,
  and 93 deferred diagnostics;
- all 2,097 current non-marker primitives in each copy lower to finite
  provider-neutral vector geometry;
- no text or cell-array records were observed in that decoded witness; and
- all 101 current `cgm-corpus` unit and integration tests pass.

This is one unique structural/vector success, not three independent capability
witnesses and not a complete presentation result.

### Current Product Result

The Asset Viewer accepts only three exact, structurally checked WebCGM fill
profiles: `INTSTL01`, `COLVAL01`, and `COLTAB01`. It also caps the current
profile at 32 presented primitives. Consequently none of the local S1000D CGMs
are currently accepted by the product, including the 2,097-primitive decoded
witness.

## Gap Matrix

| Boundary | Current evidence | Gap | Closure evidence |
| --- | --- | --- | --- |
| Provenance | Local no-redistribution tree with five issue directories | No reproducible compatibility inventory or duplicate accounting | Deterministic local-only manifest with relative paths, sizes, hashes, issue labels, and explicit fixture authority |
| Binary lifecycle | One unique integer-VDC asset succeeds | 196 assets stop at real VDC before primitive interpretation | Standards-attributed real-VDC descriptor and value decoding with bounded typed failures |
| Coordinate semantics | Integer VDC preserves source axis order and normalizes through wide intermediates | Real precision, encoding, range, non-finite, and normalization rules are unimplemented | Source-value preservation plus finite, orientation-preserving normalized output tests |
| Primitive inspection | 2,097 primitives in the integer witness inspect and lower | Primitive and attribute gaps behind the real-VDC stop are unknown | Full post-real-VDC census grouped by element, primitive, diagnostic, and failure stage |
| Paint/edge/clip | Three WebCGM fill profiles have narrow AR-0034 authority | S1000D fill, line, edge, defaults, bundles, palette, clip, and background facts are not classified | Per-witness resolved/retained/omitted matrix; no guessed presentation meaning |
| Text/raster | Existing importer retains selected WebCGM text and cell-array source records | S1000D usage is unknown behind the current decode stop | Counted source inventory and explicit diagnostic-only/unavailable outcomes until separate semantics are earned |
| Presentation scale | Existing S1000D vector witness has 2,097 primitives | Asset Viewer profile limit is 32; naive one-resource-per-primitive expansion is unmeasured | Bounded preparation/resource study with a selected batching or rejection policy |
| Consumer admission | Filename-specific WebCGM profiles only | No structurally validated S1000D profile | One selected local-only profile with honest result status, warnings, manifest, controls, capture metadata, and failure containment |
| Coverage | Raw file count is known | Repeated issue copies inflate apparent evidence | File and unique-content denominators reported separately at every stage |

## Ownership And Dependency Boundaries

The existing direction remains binding:

```text
S1000D CGM bytes
    -> cgm-corpus owns CGM encoding, precision, source state, defaults,
       bundles, palette lookup, picture order, and provenance
    -> existing provider-neutral path/fill/stroke/clip inputs only after
       source meaning is legitimately resolved
    -> Asset Viewer owns bounded product policy, completeness labels,
       warnings, interaction, capture, and resource budgets
    -> renderer owns execution and provider resources, never CGM grammar
```

Real-VDC parsing and normalization are importer work. They do not require a
shared Tokimu coordinate abstraction if finite generic points can be produced
without losing source provenance. `ui-tools`, `tokimu-render`, TypeScript, and
C# must not acquire CGM real-number, precision, bundle, element, or S1000D
vocabulary.

## Result Vocabulary

The closure report must distinguish:

- **complete** — every semantic feature claimed by the selected bounded
  presentation profile is realized;
- **partial** — useful geometry is presented and every known omitted or
  unresolved source feature is reported consistently;
- **diagnostic-only** — source structure or generic outlines are visible, but
  the result is not represented as the source's intended presentation;
- **unavailable** — no honest bounded presentation can be produced; the
  importer reports the precise stopping stage and preserves prior committed
  viewer content.

“Decoded,” “lowered,” and “visible” are observations, not synonyms for
`complete`.

## No-Redistribution Evidence Policy

- Do not add S1000D source bytes, converted files, screenshots, embedded data,
  or reconstructable derivatives to Git, NuGet, npm, WASM, test packages, or
  generated documentation.
- Ordinary CI and clean-package conformance must not require the local tree.
- Opt-in tests should receive the root through an explicit path or environment
  capability and report `not-run-local-fixtures-unavailable` when absent.
- Generated inventories and diagnostic artifacts belong below `target/` by
  default. A hand-authored summary may record counts, relative identities,
  hashes, and non-reconstructable observations.
- Never fetch or redistribute a replacement corpus implicitly.
- If licensing or provenance is insufficient for a proposed retained artifact,
  stop that artifact path while continuing non-retaining local inspection.

## MVP 0 — Reproducible Compatibility Inventory

### Start gate

Ready now. This slice adds corpus-private diagnostics only and changes no
source-format, vector, renderer, or product contract.

### Deliverables

- [x] Add a corpus-private scanner that accepts an explicitly supplied S1000D
      root and never assumes the directory exists.
- [x] Emit a deterministic report below `target/cgm-corpus/s1000d/` containing
      relative path, issue directory, byte size, SHA-256, unique-content group,
      decode outcome, failure stage, and bounded counts.
- [x] Report both `199 files` and the unique-content denominator; never use the
      file count as independent semantic evidence.
- [x] Record decoded element, picture, primitive, attribute, text, cell-array,
      pattern-table, colour-table, and deferred-diagnostic counts.
- [x] Group typed failures without erasing representative byte offsets or
      source identities.
- [x] Add an opt-in test proving deterministic output and absence-safe behavior
      without making local fixtures a workspace-test prerequisite.

### Acceptance

- Two runs over unchanged inputs produce identical semantic inventory and
  fingerprints.
- The baseline reproduces 199 files, 3 decoded copies, 196 real-VDC rejections,
  and one unique decoded content group.
- The scanner neither writes inside the source tree nor copies source payloads
  into its report.

### Retained evidence

The completed MVP 0 v1 local scan reports 199 files, 80 unique contents, 3
decoded copies, 196 `unsupported-vdc-type` rejections, and one unique decoded
content group. Two unchanged-input runs produced the identical report SHA-256:
`5F603792F459C88A162F04DD4A18BFB13437424A533FC54FFD84DC27E5EDF82C`.

Framing-only inspection, which deliberately does not interpret numeric values,
found two raw descriptor profiles:

- 3 files: `VDC TYPE=0000`, `INTEGER PRECISION=0010`,
  `REAL PRECISION=000000090017`, `VDC INTEGER PRECISION=0010`, and
  `VDC REAL PRECISION=000000090017`;
- 196 files: `VDC TYPE=0001`, `INTEGER PRECISION=0010`,
  `REAL PRECISION=000000090017`, no VDC integer-precision record, and
  `VDC REAL PRECISION=000000090017`.

At MVP 0 these byte strings were inventory facts, not decoded precision
semantics. MVP 1 closed that gate through FIPS PUB 128 rather than inferring
their meaning from fixtures.

The MVP 1 descriptor sub-slice deliberately bumped the report schema to v2.
Its pre-coordinate baseline stopped all 196 real-VDC files at
`real-vdc-coordinate-interpretation-not-admitted`; two runs produced the same
SHA-256 `CA83E5E6D60CF488B19D7B64E1C5AD416AE4999E89952C81A113BCBCBF321CF2`.
MVP 2 supersedes that stopping point with the retained results below.

## MVP 1 — Real-VDC Descriptor And Numeric Profile

### Start gate

Satisfied on 2026-09-01. MVP 0 identified the exact descriptor records and
precision profiles used by the 196 blocked files. FIPS PUB 128, which adopts
ANSI X3.122-1986, Part 3, defines the three binary REAL PRECISION and VDC REAL
PRECISION fields and establishes `(0,9,23)` as 32-bit IEEE floating point. It
also establishes fixed `(1,16,16)` as the default VDC real precision before an
explicit picture-body override. Fixture behavior was not used to infer either
layout.

### Deliverables

- [x] Inventory every real-VDC and real-precision descriptor combination in
      the local collection before choosing the first supported subset.
- [x] Add importer-owned source types that distinguish integer and real VDC
      without changing provider-neutral path coordinate meaning.
- [x] Decode only the evidenced real-number representations and precision
      combinations; reject all others with typed profile diagnostics.
- [x] Preserve encoded/source values and precision provenance separately from
      normalized presentation coordinates.
- [x] Reject truncated, malformed, out-of-range, non-finite, and unsupported
      representations before primitive interpretation.
- [x] Retain `VDCEXT05` and synthetic malformed inputs as negative controls;
      update their expected stage only when the new profile genuinely covers
      them.

### Acceptance

- Real-VDC descriptor decoding has standards attribution and bounded tests.
- Integer-VDC coordinate and lowering artifacts remain unchanged; precision
  records may deliberately move from opaque diagnostics to descriptor state.
- Unsupported real profiles still fail explicitly rather than falling back to
  integer interpretation.

### Retained evidence

- FIPS PUB 128 / ANSI X3.122-1986 Part 3 clauses 5.4, 5.5, 7.3, and 7.5
  establish the admitted fixed-32 and IEEE floating-32 layouts and descriptor
  fields.
- Exact source bytes, active precision, and finite decoded values are retained
  separately from presentation normalization.
- Truncated values, IEEE non-finite values, malformed precision records, and
  unadmitted 64-bit profiles reject with typed errors.
- `VDCEXT05` originally stopped before coordinate interpretation; MVP 2 later
  promoted it to an explicit fixed-32 real-VDC source-to-vector witness.
- The then-current 105 focused unit/integration tests passed. Existing
  integer-VDC lowering counts remained 6,291 across the three duplicate
  S1000D files.

## MVP 2 — Real Coordinate Primitive Interpretation

### Start gate

MVP 1 must produce a complete, validated coordinate profile for at least one
blocked S1000D file. Do not decode primitive coordinates using a guessed or
partially known precision.

### Deliverables

- [x] Interpret VDC extents and primitive coordinates through checked wide
      intermediates while retaining source precision and ordering.
- [x] Normalize only non-degenerate finite extents into finite generic points.
- [x] Preserve descending axes and source corner order exactly as the integer
      profile does.
- [x] Cover every primitive coordinate form used by the first admitted
      S1000D subset; leave other forms at typed unsupported boundaries.
- [x] Add repeatability, finite-bounds, orientation, degenerate-extent, extreme
      magnitude, and malformed-coordinate tests.
- [x] Compare structurally equivalent integer and real synthetic witnesses
      without asserting byte or floating-point identity.

### Acceptance

- At least one formerly blocked real-VDC file reaches complete picture
  lifecycle and primitive inventory.
- No non-finite coordinate reaches `VectorPath`, tessellation, the renderer,
  manifest, or PNG capture.
- Existing integer witnesses remain green.

### Retained evidence

- FIPS PUB 128 / ANSI X3.122-1986 Part 3 binary-encoding defaults establish a
  real VDC extent of `(0.0,0.0)` through the largest representable value below
  `(1.0,1.0)` when the source omits `VDC EXTENT`. The importer records
  `standard-default` separately from `explicit-source` extent provenance.
- `VDCEXT05` retains its explicit fixed-32 extent and lowers eight real
  polyline/rectangle primitives into finite vector evidence.
- The local S1000D profile additionally retains and lowers real polylines,
  polygons, circles, circular arcs, ellipses, and elliptical arcs. It retains
  real `POLYBEZIER` source records but rejects their still-unadmitted cubic
  topology at vector lowering.
- The duplicate-aware v2 report now records all **199/199 files decoded**:
  **181 files** fully lower **393,280 primitives**, while **18 files** stop at
  the explicit real-polybezier lowering boundary. There are no decode-stage
  rejections and no non-finite vector outputs. The report SHA-256 is
  `BDF37C5AE98DCA6B36FA7ABA8A12ABFF405AD2F338863A3C0FCF114C28DE9DC4`.

## MVP 3 — Post-Decode S1000D Feature Census

### Start gate

At least one representative from each observed real-VDC precision profile must
reach primitive inspection. Otherwise the census would merely restate the
first descriptor blocker.

### Deliverables

- [x] Re-run all 199 files and group results by unique content as well as issue
      directory.
- [x] Inventory primitive kinds, presentation attributes, clip state,
      defaults-replacement records, bundles, palettes, text, cell arrays,
      patterns, backgrounds, and unsupported element classes.
- [x] Distinguish retained source facts, resolvable source semantics, generic
      lowering candidates, and unresolved presentation requirements.
- [x] Select a small representative fixture matrix by unique feature pressure,
      not by convenient filenames or issue count.
- [x] Preserve each newly exposed failure as a stage-specific corpus outcome;
      do not silently skip an unsupported primitive to inflate file success.

### Acceptance

- Every unique content group has an inspection outcome and next blocking
  feature, if any.
- The report states how many files are structurally decoded, vector-eligible,
  presentation-eligible, diagnostic-only, and unavailable.
- New semantic pressure is routed to AR-0034 rather than implemented through a
  CGM-local renderer shortcut.

### Census evidence and representative matrix

The v5 report counts each SHA-256 content group once for feature totals. All
**80/80 unique contents decode**; **73** are fully vector-lowerable and **7**
retain the real-polybezier lowering boundary. Across unique contents the
source inventory contains 2,097 integer polylines and 167,031 admitted real
primitives: 106,604 polylines, 515 polygons, 536 circles, 50,858 circular
arcs, 772 ellipses, and 7,729 elliptical arcs. A further 67 real polybeziers
remain source-only topology pressure.

The first review matrix is local/no-redistribution and intentionally uses one
representative per distinct pressure rather than one per issue directory:

| Pressure | Representative | Outcome |
| --- | --- | --- |
| Integer baseline and rare integer-only element forms | `Issue4.1/ICN-07GB6-BIKECI0001-001-01.CGM` | 2,097/2,097 primitives lower |
| Broad real conic/path profile | `Issue2.3/ICN-S1000DBIKE-AAA-D000000-0-U8025-00502-A-04-1.CGM` | 1,776/1,776 primitives lower |
| Dense real polybezier boundary | `Issue5/ICN-C0419-S1000D0358-001-01.CGM` | source decodes; 30 polybeziers keep the picture at the explicit topology boundary |
| Rare class-2 element 17 pressure | `Issue2.3/ICN-S1000DBIKE-AAA-DA24000-0-C0419-12345-A-04-1.CGM` | 51/51 primitives lower; extended source meaning remains diagnostic |

The report also retains element-class/ID counts, deferred source features,
explicit/raw-absent clip state, and explicit/defaulted real-extent provenance
per file. It assigns independent source, vector, and presentation outcomes so
that one successful stage cannot imply the next:

- source inspection: 199 files / 80 unique contents `complete`;
- vector lowering: 181 files / 73 unique contents `complete`, and 18 files /
  7 unique contents `unavailable` at the explicit picture-level PolyBezier
  boundary; and
- presentation: 199 files / 80 unique contents `diagnostic-only`, with zero
  presentation-eligible contents until a bounded S1000D profile is admitted.

Two unchanged-input v5 runs produced the identical report SHA-256
`D08384CB547FB245128C1DAF41DC38F64F661AD90DB000AAC7B8FA2F3175D18D`.
This closes the MVP 3 census without claiming that retained text, paint,
edges, or extended elements are shown.

## MVP 4 — Bounded S1000D Presentation Profile

### Start gate

The post-decode census must identify one genuine source witness whose intended
result can be expressed through already-owned generic operations, or whose
omissions can be honestly represented by the existing partial/diagnostic-only
consumer model. Do not construct a profile by combining unrelated fixtures.

### Deliverables

- [x] Evaluate the existing 2,097-primitive integer witness first because its
      decoding and vector lowering already succeed.
- [x] Record which of its deferred diagnostics affect visible completeness,
      which are source-only metadata, and which prevent presentation.
- [x] Decide per selected witness whether output is resolved fill/stroke,
      partial presentation, diagnostic outline, or unavailable.
- [x] Reuse existing generic fill, stroke, and rectangular-clip operations
      only after asserting the exact importer-owned premises they require.
- [x] Carry omitted edge, dash, cap, width, clip, text, raster, pattern,
      background, palette, and defaults meaning into structured and
      plain-language warnings.
- [x] Define one diagnostic-only warning/status record that the manifest,
      visible warning, console, and future PNG metadata must reuse; live
      propagation remains an MVP 6 integration deliverable.

### Acceptance

- One selected S1000D source produces finite, non-degenerate generic geometry
  or an explicit unavailable result with no guessed semantics.
- The result does not claim complete S1000D, WebCGM, ATA illustration, or CGM
  conformance.
- No CGM or S1000D type crosses the provider-neutral geometry boundary.

### Selected diagnostic profile evidence

The integer representative remains the first MVP 4 candidate. All 2,097
primitives are finite open polylines with source-defined stroke intent. Their
explicit direct line colours resolve through the retained colour-value extent,
but this does not yet prove effective CGM paint because aspect-source/bundle
and extended attribute meaning remains unexecuted. Its 83 deferred diagnostics
separate into:

- 72 class-0 structural delimiter records retained without execution;
- 9 metafile metadata/descriptor records;
- 2 unknown class-3 element-19 controls. Their framing, source offsets, class,
  element ID, and occurrence counts remain retained, but their semantics are
  unresolved because the accessible authoritative WebCGM profile stops its
  control-element table at element 16 and no authoritative element-19 mapping
  is available to this campaign. They must not be named from memory or a
  secondary implementation.

The four source `TEXT` records and their active `TEXT COLOR` are now retained
as importer-owned source state rather than counted as deferred diagnostics.
The importer also retains the source character-expansion factor, the standard
class-5 element-45 `EDGE JOIN` indicator, and the explicit picture-body
16-bit VDC integer-precision override. None of those source facts selects text
layout or edge realization. Their bounded product-private fallback
presentation is recorded below; exact CGM text appearance remains outside this
diagnostic profile.

The selected result is therefore **diagnostic-only**, not complete or partial
CGM presentation. Its first execution profile may use a uniform, explicitly
product-chosen inspection stroke only if it reports that source line widths,
line types, effective paint/bundle policy, four text records, background, and
unclassified extended controls are not reproduced. The diagnostic operation
must not represent the resolved raw line colours as effective CGM paint until
aspect-source semantics are resolved.

The local-only `s1000d-cgm-diagnostic-stroke` probe structurally requires the
single-picture, 2,097-integer-polyline profile and no unexecuted metafile
defaults replacement or clipping state. With a uniform normalized inspection
half-width of `0.001`, existing generic stroke tessellation produces **63,220
finite triangles**. Fifteen degenerate source contours produce no stroke
geometry and are explicitly counted and warned about. Four source `TEXT`
records remain omitted. The artifact is metadata-only under
`target/cgm-corpus/s1000d/diagnostic-stroke.json` and retains diagnostic-only
authority.

This exercise also found an ordinary generic-stroke containment defect: an
open contour whose repeated points normalized to one position could index a
missing second point. The helper now returns an empty bounded result and has a
regression test; no S1000D-specific behavior was added to `ui-tools`.

## MVP 5 — Scale, Resource, And Identity Pressure

### Start gate

A selected profile must be semantically valid before optimizing its execution.
Do not batch or discard primitives merely to make the 32-primitive product
limit disappear.

### Deliverables

- [x] Measure decode, semantic resolution, lowering, tessellation, logical
      resources, commands, CPU time, and estimated source/mesh bytes for the
      2,097-primitive witness and selected real-VDC representatives.
- [x] Compare bounded rejection, per-primitive realization, and product-private
      grouping by compatible resolved presentation state.
- [x] Preserve session/revision-scoped source-element lookup and picking where
      grouping is used; do not imply durable S1000D object identity.
- [x] Select explicit source-byte, element, primitive, contour, point,
      triangle, resource, command, diagnostic, and elapsed-work ceilings.
- [x] Prove preparation failure leaves the last committed viewer content and
      capture result authoritative.
- [x] Exercise repeated load/replacement/unload without claiming physical GPU
      reclamation that is not observed.

### Acceptance

- The selected witness either fits a measured bounded execution policy or is
  rejected with a resource-specific diagnostic before unsafe allocation.
- Any grouping remains product/corpus-private unless independent callers earn
  shared renderer meaning.
- Raising the current limit is supported by measurements, not by the desire to
  make one fixture pass.

### Initial scale evidence

The selected witness contains 8,774 source points. The diagnostic stroke probe
produces 189,660 vertices / 63,220 triangles, approximately 2,275,920 bytes of
position-only triangle data. A naive realization would require 2,082 non-empty
meshes and commands. One product-private grouped mesh and command can retain a
2,097-entry source-element-to-vertex-range table, including zero-length ranges
for the 15 degenerate contours. These source element numbers are session-local
lookup evidence, not durable object identity. One 27-run local debug pressure
sample observed approximately 3.6–5.5 ms inspection, 3.0–6.0 ms lowering, and
105.6–122.8 ms tessellation with geometry fingerprinting; those timings are
observations, not budgets or guarantees.

The probe now enforces profile-local ceilings of 1 MiB source bytes, 4,096
elements, 2,100 primitives, 4,096 contours, 16,384 points, 250,000 diagnostic
vertices, 100,000 triangles, 3 MiB estimated mesh data, 4,096 source ranges,
one grouped mesh/command, 256 source diagnostics, and 16 warnings. These are
bounded diagnostic-profile limits, not general CGM or Asset Viewer limits.
Wall-clock timings remain observations rather than flaky machine-independent
acceptance gates.

Across 27 repeated native debug preparations, geometry retained one SHA-256
`6E1F168597CC375B5AA50ABB9B1DFCA50B808DDCF8104625D19A105F4D38ACC3`
and the source-element range table retained one SHA-256
`A35E847EE8ACADB9AC0FAF7AAFFDD59D4DAB33DDA1C7C83E045511A224393B40`.
A broad real-VDC file deliberately fails the integer profile predicate with a
nonzero exit, and that failed successor leaves the last successful metadata
artifact byte-for-byte unchanged. This is corpus-artifact containment evidence;
it does not substitute for the MVP 6 live viewer-session failure test.

The broad real-coordinate representative
`Issue2.3/ICN-S1000DBIKE-AAA-D000000-0-U8025-00502-A-04-1.CGM` now has a
separate `s1000d-real-mixed-path-diagnostic-outline-pressure-v1` policy. Its
1,776 admitted real paths and conics contain 26,337 points and produce 270,984
vertices / 90,328 triangles, approximately 3,251,808 bytes of position-only
triangle data, with no degenerate contours. A naive realization would require
1,776 meshes and commands; the same corpus-private grouping produces one mesh
and command with 1,776 source-element ranges.

The real policy inherited the integer ceilings until retained failures showed
the exact mismatches: 26,337 points exceeded 16,384; 270,984 vertices exceeded
250,000; and 3,251,808 mesh bytes exceeded 3 MiB. Only the real policy was then
widened to 32,768 points, 524,288 vertices, and 4 MiB mesh data. Its 100,000
triangle ceiling and all source, element, primitive, contour, range, grouped
resource, diagnostic, and warning ceilings remain unchanged. These staged
rejections are the evidence for the larger real-coordinate limits.

Across 27 repeated native debug preparations, the real geometry retained one
SHA-256
`7BCA9C23934C2FF699A4DE98FE5D1ABC5965976536007166E9C624D3C523AEB3`
and its source-element range table retained one SHA-256
`C1BB8FFB8962BE3D46D47A8502A9C2690C15A942289D41695F58C70950529990`.
The same sample observed approximately 8.5–11.1 ms inspection, 8.3–11.2 ms
lowering, and 151.4–160.1 ms tessellation. Those measurements are retained as
elapsed-work observations, not machine-independent pass/fail deadlines; all
deterministic resource ceilings are enforced before committing the artifact.

## MVP 6 — Asset Viewer Integration

### Start gate

MVP 4 must establish honest presentation status and MVP 5 must establish a
bounded execution policy. If either is missing, the product may expose only an
inspection/unavailable result.

### Deliverables

- [x] Replace filename-only acceptance for the selected S1000D case with a
      bounded, importer-owned structural/profile predicate while retaining
      exact conformance fixtures.
- [x] Keep source bytes in Rust/WASM; TypeScript and C# consume only the
      versioned session observation, manifest, warnings, and commands.
- [x] Exercise load, replace, unload, resize/DPI, pan, zoom, fit, reset,
      selection where meaningful, console scrolling, and disposal.
- [x] Preserve partial or diagnostic-only labeling in viewport warnings,
      manifest targets, `STATUS`, and PNG capture metadata.
- [x] Capture current-viewport and bounded-thumbnail PNGs without promoting a
      diagnostic preview to complete presentation.
- [x] Add a local-only browser witness that obtains the fixture through an
      explicitly supplied path and never packs it into NuGet static assets.

### Integration implementation checkpoint

The product adapter now recognizes the two selected local basenames only as a
profile-selection hint. The supplied bytes must independently satisfy the
integer or real structural, semantic, and bounded-work predicates before any
resource-set commit. Both paths prepare one product-private grouped diagnostic
mesh while retaining revision-scoped source-element manifest targets,
source-byte spans, and CPU picking triangles. Diagnostic targets expose only
`inspect`; source appearance overrides are not implied by the grouped mesh.

`s1000d-cgm-host.html` is a local-only witness for both no-redistribution
fixtures. It asserts `diagnostic-only` manifest and PNG metadata, exact measured
target/triangle counts, one grouped mesh/command, malformed-successor
last-known-good preservation, unload, and reload. The witness fetches the CGM
from `third-party-no-redist/` at run time; no source bytes or derived geometry
enter package assets. Live browser confirmation and ADR-0017 terminal closure
remain open because no controllable browser was available at this checkpoint.

A 2026-09-01 manual Edge observation subsequently exercised the witness's
integer profile, real profile, and disposal control successfully. This is
retained as human-observed product evidence only: it does not close the
automated assertions, replacement/unload/resize matrix, or ADR-0017 external
terminal-observer requirements.

### Callout-text completeness finding

Visual review of the integer bicycle witness identified four leader lines with
missing labels. The importer had counted their class-4 element-4 `TEXT`
records but had not retained their parameters. Source-only decoding now
preserves all four records: strings `1` through `4`, explicit positions and
final flags, character height `285`, upright orientation, and source colour
state. The diagnostic artifact retains those records while continuing to count
them as omitted from presentation.

AR-0034 Cycle 27 now records a product-private fallback mapping experiment. It
accepts only the four observed final single-digit records, preserves the source
position as an approximate left-baseline anchor, maps character height and
upright axis order explicitly, resolves the retained text colour, and rejects
unobserved alignment, path, spacing, orientation, colour, or extent state. The
Asset Viewer remains `diagnostic-only` and warns that Tokimu's built-in bitmap
fallback font does not reproduce exact font, alignment, or text appearance.
Native mapping/failure tests and the WASM build pass. A 2026-09-01
maintainer-observed Edge run confirmed all four labels at their leader-line
endpoints and the visible fallback warning, closing AR-0034 Cycle 27 with No
Change. Subsequent external-observer runs completed for both selected profiles;
the visual pass remains attributed separately and is not treated as lifecycle
evidence.

### Acceptance

- At least one unique local S1000D CGM is visibly useful in the Asset Viewer or
  is rejected with a precise, plain-language limitation.
- Malformed and unsupported successors preserve last-known-good content.
- The NuGet package and handoff sample remain independently usable without the
  no-redistribution corpus.

## MVP 7 — Closure Sweep And Review

### Start gate

The selected local browser witness must pass focused native/WASM tests and the
ordinary package build before a broad sweep is treated as release evidence.

### Deliverables

- [x] Re-run the complete 199-file local inventory under final bounded limits.
- [x] Report file and unique-content denominators for decode, inspection,
      vector lowering, complete, partial, diagnostic-only, and unavailable.
- [x] Run selected native and browser witnesses under externally observed
      terminal closure according to ADR-0017.
- [x] Verify no protected path or exact source payload entered Git, generated
      package assets, NuGet, npm, WASM data sections, or handoff output.
- [x] Record that arbitrary semantic/lossy-derivative absence is not provable
      by byte scanning and remains governed by provenance review and the
      no-redistribution boundary.
- [x] Update CGM corpus, Asset Viewer capability, and AR-0034 evidence with only
      the claims actually demonstrated.
- [x] Decide whether remaining gaps are ordinary importer backlog, retained
      architectural pressure, or explicit permanent exclusions.

### Acceptance

- Every unique local CGM has an attributed terminal stage and reason.
- At least the current integer witness and one real-VDC witness reach the
  strongest honest stage their source semantics permit.
- Browser survival claims have an observer outside the browser failure domain.
- No unsupported feature is silently omitted from completeness metadata.

### Closure sweep checkpoint

The 2026-09-01 final local inventory remains stable at 199 files / 80 unique
contents. All 199 decode. By unique content, source inspection is 80 complete;
vector lowering is 73 complete and 7 unavailable at the retained real
polybezier topology boundary; presentation is 0 complete, 0 partial,
80 diagnostic-only, and 0 unavailable. Across file copies, 181 fully lower and
18 stop at the same explicit polybezier boundary. The integer and real selected
diagnostic artifacts retain their previously recorded geometry and source-range
fingerprints. The integer artifact now also retains four positioned callout
records as omitted-presentation evidence.

Package verification now fails if any `.cgm` payload or any
`third-party-no-redist`/`S1000D` path enters the NuGet archive and reports the
package/static-asset denominators. This is a package-entry and allowlisted-
asset boundary. The opt-in exact-payload audit additionally compared 80 unique
protected payloads against 12,135 tracked paths (86 same-size hash candidates),
eight generated/static-handoff files, one shipped WASM, and all 19 current
NuGet entries. It found zero exact payload matches, zero protected tracked
paths, and zero npm archives. This closes exact source-payload and protected-
path leakage for the current candidate; arbitrary semantic/lossy derivatives
and provenance review remain outside byte-scan authority. The campaign parks
that broader claim instead of converting a bounded exact-payload audit into a
general non-derivation guarantee.

### Post-closure PolyBezier extension — 2026-09-02

The retained real-PolyBezier boundary was subsequently closed without changing
shared presentation contracts. Correct continuity-specific point cadence and
fixed importer-side cubic flattening now make all 199 file copies / 80 unique
contents fully lowerable. Two deterministic scan reports matched at SHA-256
`3058b80b369108114b6c39c67c23dbcaa4e39ce4b8e630959e0242144b228bd8`.
The already accepted diagnostic classifier moved from 34/46 to 37 eligible /
43 rejected: three newly lowerable contents satisfy its unchanged rules; the
other four remain excluded by point or line-colour policy. All 37 eligible
unique contents completed the bounded native diagnostic preparation. This
extension does not retroactively make the outlines complete CGM presentations
or admit a shared native-curve contract.

The final browser witness performs one successful load, one malformed
successor attempt, unload, reload, and one further committed replacement. It
requires lifecycle totals of four attempts, three commits, one failure, and
one unload while retaining the last committed capture across the failed
successor. Both selected profiles then completed under the ADR-0017 external
observer:

- integer profile: run `46768-1788315286278755200`, terminal record
  `target/browser-terminal-observer-46768-1788315286278755200.terminal.json`;
- real profile: run `48228-1788315298832238500`, terminal record
  `target/browser-terminal-observer-48228-1788315298832238500.terminal.json`.

Both records classify the subject as `completed`, observe sequence 4, and
terminate the browser only after the terminal record. Two earlier sandboxed
GUI launch attempts never reached subject acknowledgement and remain failed,
non-acceptance observations; they are not reclassified or counted as passing
evidence. Physical GPU reclamation remains unobserved.

### Remaining-gap disposition

The closure sweep classifies the remaining work instead of treating every
omitted source feature as an importer defect:

- **Ordinary importer backlog:** retain and classify additional source
  descriptor/attribute/control records when a selected fixture needs them;
  improve diagnostics and bounded failure messages without assigning new
  presentation meaning. This includes the still-unknown class-3 element-19
  records, whose source identity is retained while semantics remain unresolved
  pending an authoritative mapping. Character expansion, edge join, and
  picture-body VDC integer precision are now retained as source state without
  realization.
- **Retained architectural pressure:** real `POLYBEZIER` flattening, open-path
  clipping, exact text layout/font selection, source-faithful line
  type/width/cap/join realization, background composition, bundles/defaults,
  palettes/patterns, raster content, and extended controls. These require
  focused evidence and review before they can change shared presentation
  meaning; open-path clipping remains parked under AR-0034 Cycle 7.
- **Explicit exclusions for this phase:** general CGM or S1000D conformance,
  arbitrary-file presentation, interactive WebCGM behavior, exact typography,
  physical GPU reclamation guarantees, redistribution of the protected local
  corpus, and an npm distribution profile. The two admitted Asset Viewer
  profiles remain local, basename-hinted, structurally verified diagnostic
  witnesses rather than general format support.

This disposition closes the classification deliverable without closing the
retained architectural questions or converting exclusions into permanent
engine policy.

### Plan disposition

MVP 0 through MVP 7 satisfy their bounded acceptance criteria for this
campaign. The plan closes with two structurally verified local Asset Viewer
profiles, full attributed inventory accounting, explicit diagnostic-only
presentation, last-known-good containment, externally observed browser
termination, and an exact-payload no-redistribution gate.

Closure does not admit general CGM/S1000D presentation, name class-3 element
19, solve the retained geometry/paint/text/control pressure, prove physical GPU
reclamation, or authorize protected-source redistribution. Future work must
enter through the ordinary importer backlog or the architectural stop
conditions below; it must not silently reopen this plan by widening either
selected diagnostic profile.

## Architectural Stop Conditions

Pause future implementation and reopen or create an Architectural Review if it
requires any of the following:

- CGM real-number or S1000D vocabulary in shared vector, renderer, TypeScript,
  C#, or engine-core APIs;
- a new provider-neutral edge, dash, cap, join, width, open-path clip, pattern,
  raster, text-layout, or background-composition contract;
- execution of CGM bundles or metafile-defaults replacement without a focused
  importer policy and failure/ordering matrix;
- a durable asset/object identity inferred from S1000D filenames or CGM source
  element positions;
- a stable renderer batching/resource contract selected solely to fit the
  2,097-primitive witness;
- hidden backend access, unscoped submission, or a separate CGM renderer;
- a licensing/provenance decision that would retain or redistribute protected
  source material; or
- contradictory source/reference evidence that the existing generic operation
  cannot represent honestly.

Open-path clipping pressure remains parked under AR-0034 Cycle 7. This plan
does not independently admit it.

## Validation

Focused validation should include:

```powershell
cargo test -p cgm-corpus
cargo test -p presentation-geometry-corpus --lib
cargo test -p tokimu-asset-viewer-wasm
cargo check -p tokimu-asset-viewer-wasm --target wasm32-unknown-unknown
```

For shared-code checkpoints:

```powershell
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Browser claims require the Asset Viewer witness plus ADR-0017 external terminal
observation. A missing local S1000D root is a reported skipped local-evidence
condition, not a workspace failure and not a pass.

## Completion And Parking Criteria

This plan is complete when:

- the no-redistribution inventory is deterministic and duplicate-aware;
- the broad real-VDC blocker is either supported for the observed profiles or
  retained as a precise permanent exclusion;
- every unique file has a stage-attributed outcome;
- at least one integer and one real-VDC witness reach their strongest honest
  lowering/presentation stage;
- the Asset Viewer can safely attempt the selected witness and preserve result
  completeness across manifest, warning, console, and PNG metadata;
- resource behavior is bounded and failure preserves last-known-good content;
- external terminal observation closes selected browser survival claims; and
- the current package candidate contains no protected path or exact fixture
  payload, while broader derivative/provenance claims remain explicitly parked
  outside byte-scan authority.

The plan is now closed under that parking rule: unavailable authoritative
element-19 semantics, protected-source provenance limits, and unadmitted
presentation operations remain explicit. The retained inventory, exact
unsupported profiles, and product-visible limitations must not later collapse
into “CGM unsupported” or “CGM supported.”

### Post-closure bounded profile extension: Issue 6 `0380`

Asset Viewer upload testing exposed
`Issue6/ICN-C0419-S1000D0380-001-01.CGM` as a useful file that decoded and
lowered in the corpus but was rejected because it did not match either selected
product profile. The Issue 5 and Issue 6 copies are byte-identical at SHA-256
`978F6A6BDFDE9ECE2BB3B8AEDFA2515CDC6657AEDF54F930D86A14C481BDB842`.
The existing final inventory already attributes all 2,131 primitives as
lowerable real mixed paths with explicit clip-off state, resolved indexed line
colours, and no defaults replacement.

A named corpus-private probe retained the same diagnostic-only semantics and
produced 2,131 contours, 31,334 points, 327,018 vertices, and 109,006 triangles
using 3,924,216 estimated mesh bytes. It first rejected at the existing
100,000-triangle ceiling, then completed after only the new profile's ceiling
was raised to 125,000. Its other real-profile ceilings remain unchanged except
for bounded primitive headroom of 2,200. The product therefore admits this
basename only as a hint to the independently checked 2,131-primitive structural
and semantic predicate; arbitrary S1000D CGMs remain unavailable rather than
falling through to a generic outline.

## References

- `docs/Libraries/cgm-corpus-testing.md`
- `docs/Architectural Reviews/AR-0034-cgm-semantic-lowering-boundary.md`
- `docs/Plans/Standalone/cgm-semantic-lowering-control-matrix.md`
- `docs/Plans/Asset-Viewer/embeddable-wasm-cad-asset-viewer.md`
- `docs/Plans/Asset-Viewer/Evidence/mvp-7-cgm-fill-presentation.md`
- `corpus/lib/cgm-corpus`
- `corpus/lib/presentation-geometry-corpus`
- `products/tokimu-asset-viewer`
- FIPS PUB 128 / ANSI X3.122-1986 CGM standard:
  `https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub128.pdf`
