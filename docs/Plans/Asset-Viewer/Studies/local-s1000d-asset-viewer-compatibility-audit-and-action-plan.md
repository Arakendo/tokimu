# Local S1000D Asset Viewer Compatibility Audit And Action Plan

## Status

| Field | Value |
| --- | --- |
| Status | Maintainer-parked with the parent Asset Viewer campaign on 2026-09-02 |
| Audit date | 2026-09-01 |
| Campaign | [Asset Viewer](../README.md) |
| Controlling plan | [Embeddable WASM CAD Asset Viewer And Blazor Consumer](../embeddable-wasm-cad-asset-viewer.md) |
| Related closed plan | [S1000D CGM Gap Closure](../../Standalone/s1000d-cgm-gap-closure.md) |
| Architectural gate | [AR-0034](../../../Architectural%20Reviews/AR-0034-cgm-semantic-lowering-boundary.md) Cycle 32 accepted bounded structural `diagnostic-only` admission |
| Next action | None while parked; on explicit maintainer reopening, select a bounded resource-ceiling or visual-evidence slice |

The latest retained pressure is that 31 S1000D contents exceed the product's
32,768-point diagnostic-viewer ceiling, reaching 51,223 points in the observed
inventory. This is parked as an explicit resource-envelope question; it does
not authorize a larger cap and is not classified as a CGM decode failure.

## Purpose

This record preserves the 2026-09-01 audit of the local
`third-party-no-redist/S1000D` tree against the Asset Viewer product. It exists
because the viewer's generic load failure made healthy importer behavior look
like widespread file corruption or decode failure.

The central finding is:

> The importers are ahead of the Asset Viewer's product-admission and
> presentation profiles. The viewer currently aggregates distinct intake,
> decode, lowering, admission, and resource-limit outcomes into one generic
> user-facing failure.

This is local compatibility evidence. The protected fixture payloads remain
outside source control and outside every NuGet/package artifact.

## Audited Denominator

The local tree contained 238 file copies:

| Format | Files | Current picker accepts format | Current product result from audit |
| --- | ---: | --- | --- |
| CGM | 199 | yes | Audit baseline: 8 copies matched three basename profiles; current rule classifies 34/80 unique contents as structurally eligible |
| PNG | 10 | yes | 10 are statically compatible candidates; individual live browser loads were not executed in this audit |
| SVG | 3 | yes | 0 fit the current product profile |
| JPEG | 20 | no | rejected at format intake |
| GIF | 2 | no | rejected at format intake |
| SWF | 4 | no | rejected at format intake |
| **Total** | **238** | **212 reach a format route** | **18 current presentation candidates, including 10 statically assessed PNG copies** |

The issue-directory accounting is:

| Issue | Total | CGM | PNG | SVG | JPEG | GIF | SWF | Current candidates |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Issue 2.3 | 40 | 39 | 0 | 0 | 0 | 0 | 1 | 1 |
| Issue 3 | 40 | 39 | 0 | 0 | 0 | 0 | 1 | 1 |
| Issue 4.1 | 49 | 40 | 2 | 0 | 6 | 1 | 0 | 4 |
| Issue 5 | 52 | 41 | 3 | 0 | 6 | 0 | 2 | 5 |
| Issue 6 | 57 | 40 | 5 | 3 | 8 | 1 | 0 | 7 |

“Current candidate” means that static intake and known product-profile checks
do not already exclude the file. It is not a blanket live-browser pass.

## Findings

### Finding 1: the ordinary UI collapses distinct failure stages

The ordinary user sees a variation of “Tokimu could not show this file; the
previous view was kept.” The console may retain the exact code, but the visible
message does not distinguish:

1. format not enabled by the product;
2. source decode failure;
3. successful decode followed by semantic/lowering failure;
4. successful lowering rejected by the product-admission profile;
5. candidate exceeding a product resource ceiling; or
6. a partial preview that committed with known omissions.

This is an ordinary product-diagnostic defect. It does not require a new
renderer or importer contract to correct the visible classification.

The intended plain-language ladder is:

- **Not enabled in this viewer yet**
- **File could not be decoded**
- **File decoded, but some geometry is not supported**
- **File exceeds this viewer's current limits**
- **File could not be presented**
- **Partial preview shown — some details are omitted**

The console must continue to retain the exact stage, diagnostic code, source
format, filename, and last-known-good preservation observation.

### Finding 2: CGM decode is healthy; product admission is narrow

The initial retained CGM inventory established:

- 199/199 file copies decode;
- 80 unique contents decode;
- 181 file copies / 73 unique contents fully vector-lower;
- 18 file copies / 7 unique contents retain the explicit real-PolyBezier
  continuity/topology boundary; and
- no decode-stage failures remain in this local inventory.

Slice 7 later closes that PolyBezier boundary: the current inventory is
199/199 file copies and 80/80 unique contents fully vector-lowerable, with zero
decode or lowering failures. The historical denominator remains here to make
the capability change explicit.

At the time of the initial audit, the Asset Viewer recognized only these
S1000D basename hints, each followed by a profile-specific structural check:

- `ICN-07GB6-BIKECI0001-001-01.CGM` — 3 identical copies;
- `ICN-S1000DBIKE-AAA-D000000-0-U8025-00502-A-04-1.CGM` — 3 identical copies;
- `ICN-C0419-S1000D0380-001-01.CGM` — 2 identical copies.

All other S1000D CGM names rejected before source inspection with the then-current
“partial fill profile unavailable” outcome. Filename whitelisting was valid
evidence scaffolding; it is now the principal product bottleneck.

AR-0034 Cycle 32 subsequently retired this scaffolding. The current product
uses the reviewed bounded structural predicate for `diagnostic-only` outlines;
it does not claim general or complete CGM presentation.

### Finding 3: two small SVGs expose one bounded viewport gap

`ICN-B6865-GHS02-001-01.SVG` and `ICN-B6865-GHS07-001-01.SVG` each contain:

- a numeric root `width="70"` and `height="70"`;
- no root `viewBox`;
- three opaque fill-only paths;
- no stroke on those paths; and
- a small, bounded source payload.

The viewer selects `SvgViewportSource::DocumentViewBox`, so both files reject
before geometry because that policy requires a root `viewBox`. They are useful
witnesses for a deliberately narrow unitless-width/height viewport policy.
They do not authorize general CSS length, physical unit, nested viewport, or
SVG layout semantics.

### Finding 4: the large SVG is a separate technical-illustration campaign

`ICN-C0419-S1000D0360-001-01.SVG` is not another instance of the small-symbol
problem. Its source contains at least:

- 1,471 `line` elements;
- 525 `polyline` elements;
- 17 `text` elements;
- 17 `path` elements plus other geometry; and
- predominantly stroked technical-illustration content.

The current product profile allows at most 64 records and requires every
record to be opaque, filled, unstroked, and unclipped. The file therefore has
multiple independent blockers: stroke realization, text completeness,
record/resource pressure, and the eventual honest completeness label.

The small SVG slice must not silently authorize this file.

### Finding 5: the PNG set fits the current static decode envelope

All ten PNG file copies, representing seven unique contents, have statically
compatible headers:

- dimensions from 68×37 through 1120×875;
- 8-bit RGB, RGBA, or indexed colour;
- standard compression and filter methods;
- no interlacing; and
- dimensions and source sizes below current product ceilings.

This establishes compatibility with the decoder's header/profile rules, not a
ten-file live-browser execution claim. Slice 2 must execute the actual product
path and retain per-file outcomes.

### Finding 6: JPEG is product plumbing pressure; GIF and SWF remain parked

Twenty JPEG files are rejected at the picker/session intake boundary even
though the shipped Rust/WASM closure already includes bounded JPEG-decoder
machinery. JPEG therefore appears to be an ordinary product integration and
evidence gap, subject to confirming decoder limits and browser/package
behavior.

The two GIF and four SWF files have no admitted product route. They remain
parked. SWF in particular must not introduce script or behavior execution as
an accidental consequence of image viewing.

### Finding 7: generic failure text obscures last-known-good success

Preserving the previous committed view after a failed candidate is correct.
The UI should report both facts independently:

- why the candidate stopped; and
- that the prior view remains current.

“Previous view kept” is containment evidence, not a substitute for the failure
classification.

## Action Plan

### Slice 1 — truthful product failure classification

**Authority:** ordinary product diagnostics; no format/profile expansion.

- [x] Define internal stage categories for intake, decode, interpretation,
  lowering, admission, resource limit, provider/presentation, and partial
  success.
- [x] Map existing exact diagnostics into the plain-language outcomes
  above without discarding the exact code.
- [x] Show candidate outcome and last-known-good preservation as separate UI
  facts.
- [x] Keep console and diagnostic APIs exact and bounded.
- [ ] Add component and browser tests covering at least one witness per visible
  category.
  - [x] The Node browser-session harness covers intake, admission, decode,
    lowering, resource, provider/presentation, partial success, and
    last-known-good containment.
  - [ ] Retain live-browser visible-status confirmation; the 2026-09-02
    environment exposed no controllable browser instance, so absence is not a
    pass under ADR-0017.
- [x] Verify malformed or unsupported input cannot inject DOM/console markup.

#### Slice 1 evidence — 2026-09-02

The browser adapter now classifies failures internally without changing the
public `load()` exception shape. Programmatic callers still receive the
original exception. The file-picker status uses `textContent`, reports the
candidate cause separately from last-known-good preservation, and directs
technical users to the console. The console records the classified owner,
stage, and product code while retaining the exact original error as its
message.

The focused Node run passed 28/28 tests. It includes an inert hostile-filename
witness and verifies that intake failures do not increment load attempts. The
package verifier passed with 21 DTO shapes, four asset hashes, 20 package
entries, zero CGM payloads, and zero protected paths. The separate local
no-redistribution audit passed across 238 local files / 102 unique payloads with
zero tracked, generated, WASM, or package payload matches. Live-browser
confirmation remains unobserved because browser discovery returned no
available instance.

**Acceptance:** normal users can tell whether a file is disabled, malformed,
partially understood, too large, or partially displayed; existing load
transaction and last-known-good semantics are unchanged.

### Slice 2 — deterministic local compatibility report

**Authority:** local no-redistribution evidence; no package payload inclusion.

- [x] Add an optional local audit runner over an explicitly supplied S1000D
  root.
- [x] Record, per file: extension intake, decoder result, semantic inspection,
  lowering, product admission, presentation/candidate status, exact diagnostic,
  and resource counts.
- [x] Report both file-copy and unique-content denominators.
- [x] Mark absent local protected fixtures as skipped evidence, not pass or
  workspace failure.
- [x] Ensure generated reports and paths cannot enter NuGet/static web assets.
- [x] Execute all ten PNGs through the actual decoder/product preparation path.
- [x] Retain a reviewed summary without protected payloads.

The preparatory runner and browser host deliberately split authority. The
PowerShell step records the protected tree's metadata and the real CGM corpus
scanner's source/lowering outcomes beneath ignored `target/`. The browser host
then loads enabled formats through the actual product session and merges only
terminal stage, exact diagnostic, completeness, warning-code, and resource
count observations. Neither artifact contains source bytes, and neither is a
package input. Live execution and external terminal closure remain required
before the final two checklist items can close.

#### Slice 2 evidence — 2026-09-02

The metadata preparation repeated byte-for-byte with SHA-256
`83986884a8896c3970b9f5c005a4ec296c9a33db9217a55ba20b6088f174790a`.
It accounts for 238 file copies / 102 unique contents, including 199 CGMs / 80
unique CGMs. The generated input contains no absolute workspace path and no
payload/data/byte-array field. A missing fixture root emits `skipped`; an
output path outside the workspace rejects before directory creation.

Two externally observed Edge runs then produced the same 857-byte compact
terminal summary and both closed as `completed`. Each run gave all 238 files
one terminal outcome:

| Format | Files | Presented | Rejected by enabled product route | Not enabled at intake |
| --- | ---: | ---: | ---: | ---: |
| CGM | 199 | 8 diagnostic-only | 191 | 0 |
| PNG | 10 | 10 complete | 0 | 0 |
| SVG | 3 | 0 | 3 | 0 |
| JPEG | 20 | 0 | 0 | 20 |
| GIF | 2 | 0 | 0 | 2 |
| SWF | 4 | 0 | 0 | 4 |

The terminal-stage totals are 18 presentation successes, 194 admission
rejections, and 26 intake rejections. The first live pass exposed an ordinary
diagnostic mapping gap: the two small no-`viewBox` SVGs were correctly rejected
by the established profile but mislabeled as provider presentation failures.
The classifier now attributes the exact `DocumentViewBox` policy failure to
product admission; its focused regression test passes. The final externally
retained records are
`target/browser-terminal-observer-38140-1788359884389551100.terminal.json`
and `target/browser-terminal-observer-11532-1788359916663050400.terminal.json`.
They are generated local evidence, not tracked package inputs.

**Acceptance:** satisfied. The report is deterministic, all protected inputs
remain local, every file has one stage-attributed outcome, and all ten PNGs
executed through the actual browser product path.

**Acceptance:** every one of the 238 local file copies receives one explicit
stage-attributed terminal outcome and the report reproduces deterministically.

### Slice 3 — small GHS SVG viewport profile

**Start gate:** confirm the two witnesses use positive finite unitless numeric
root width/height, omit `viewBox`, and otherwise remain inside the existing
fill-only SVG profile.

- [x] Use the existing caller-viewport seam to derive `[0, 0, width, height]`
  only for the admitted unitless width/height case.
- [x] Reject physical/CSS units, percentages, missing dimensions, non-positive
  values, and conflicting viewport meaning explicitly.
- [x] Prove both GHS witnesses present through native importer tests and the
  browser product path.
- [x] Retain path colours and transforms without claiming general SVG layout.
- [x] Add a negative witness proving the policy does not expand to the large
  technical SVG.

**Acceptance:** both GHS files open honestly; no generic SVG viewport/layout
contract is implied.

#### Slice 3 evidence — 2026-09-02

The product now inspects the parsed root only to choose between the established
document-`viewBox` policy and the existing caller-viewport seam. The fallback
accepts both unqualified root dimensions only when each is a positive finite
unitless number. Units, percentages, partial/non-positive dimensions, and
`preserveAspectRatio` without `viewBox` reject under the explicit product
profile. Synthetic unit tests cover the positive and negative matrix.

The first browser run after viewport selection exposed an ordinary product
lowering defect: the Asset Viewer passed source topology directly to generic
fill tessellation instead of using the importer's already-tested
`SvgVectorRecord::path_for_fill()` view. Switching to that existing SVG
implicit-closure operation required no new semantic contract.

The rebuilt-WASM Edge run closed as `completed` with terminal record
`target/browser-terminal-observer-20388-1788360484666945100.terminal.json`.
Both 70×70 GHS SVGs presented completely, increasing SVG outcomes to two
presented / one rejected and complete presentations to 12. The large technical
SVG still rejects before provider work at its explicit importer text-profile
boundary. Its stroke, text, and resource campaign remains separate.

**Acceptance:** satisfied. Both positive witnesses present through the actual
browser product path; the large witness remains bounded; no shared SVG layout
or CSS-length contract was added.

### Slice 4 — JPEG product path

**Start gate:** verify the existing bounded decoder owns every JPEG feature
needed by the selected local witnesses and identify any progressive/colour
profile/orientation exclusions before product admission.

- [x] Add `.jpg`/`.jpeg` picker and TypeScript session routing.
- [x] Reuse the targetless raster presentation profile where its semantics
  genuinely match PNG.
- [x] Preserve source orientation/colour limitations as plain warnings or
  explicit rejection; do not silently invent EXIF/ICC behavior.
- [x] Exercise representative and boundary local files, repeated replacement,
  failed successor preservation, capture, package install, and browser terminal
  closure.

**Acceptance:** admitted JPEGs use a bounded product path with accurate
capability reporting and no change to GIF/SWF status.

#### Slice 4 evidence — 2026-09-02

The new corpus-private directory scanner ran the existing inspector and pinned
decoder across all 20 local JPEG copies. The generated metadata/pixel-evidence
report reproduced byte-for-byte with SHA-256
`393f7afaa649e9b0b5ef0cd86a539ec8953c8635552999abd7cc029813ae4dfe`.
All 20 inputs decoded and represent eight distinct decoded fingerprints. Every
file is baseline SOF0, 8-bit YCbCr, between 323×171 and 745×600, and between
10,801 and 80,138 source bytes. None declares EXIF orientation or an ICC
profile. Progressive, arithmetic, CMYK, 12-bit, EXIF-transform, and ICC
conversion behavior therefore remain outside this product admission.

The first provisional run routed `.jpg` and `.jpeg` to canonical format
`jpeg`, exposed a targetless complete raster manifest, and used the same bounded texture/presentation
shape as PNG, and preserves unspecified decoded colour-space meaning rather
than claiming colour management. The 29-test browser-session suite passes.

The externally observed local audit closed as `completed` in
`target/browser-terminal-observer-36036-1788361315553708300.terminal.json`.
All 20 JPEG copies initially presented completely. The retained JPEG lifecycle witness
captured a 320×180 PNG (68,843 bytes), rejected a malformed successor at
`import/source-decode-failed`, preserved the last-known-good revision, and
unloaded cleanly. The overall local summary is now 40 presentations (32
complete and eight diagnostic-only), 192 admission rejections, and six parked
GIF/SWF intake rejections.

Package verification passed with 21 DTO shapes, four asset hashes, 20 package
entries, eight static web assets, and no protected paths/payloads. A unique
`0.0.0-local.jpeg-slice` package also published the handoff Blazor sample with
no product project reference or server-side source parsing.

That result exposed the remaining admission gap. The JPEG decoder
correctly retains `color_space=unspecified`, while provider presentation uses
the existing sampled raster path. Honest disclosure cannot currently be made
consistent across the viewport, manifest, console, and PNG capture because
`ViewerManifestWarning` requires a target ID and the raster profile is
deliberately targetless. An empty/fabricated target would weaken manifest
identity, while a UI-only warning would create a second completeness authority.
AR-0039 accepted explicit `source`/`target` warning scope and advanced the
prerelease manifest to `tokimu-asset-viewer-manifest-mvp2-v2`. JPEG now commits
as `partial` with no targets and one source-scoped
`jpeg-colour-management-unavailable` warning. Target warnings still require a
current target ID, while source warnings are rejected if they carry one.

Focused Edge/WebGPU run `5912-1788363077391287400` closed as `completed`. A
browser-generated 8×4 JPEG carried the same warning through the committed
manifest, visible panel, null-target console diagnostic, and 320×180 PNG
capture (2,098 bytes). A malformed successor preserved the exact committed
warning. The package gate passed 21 DTO shapes, four hashes, 20 entries, and
eight static assets. The uniquely versioned clean consumer
`0.0.0-local.ar0039-v2` published without a product project reference. The
protected-payload audit passed 238 files / 102 unique payloads with no exact
package or WASM matches.

**Acceptance:** satisfied. JPEG is narrowly admitted as targetless partial
presentation under the demonstrated baseline profile. GIF and SWF remain
unchanged and disabled.

### Slice 5 — AR-0034 reopening for structural CGM diagnostic admission

**Architectural gate:** do not implement a generalized S1000D product predicate
until AR-0034 records and accepts the authority.

The review should compare exact-basename admission with a corpus-derived
structural predicate resembling:

```text
source decodes within limits
AND every required primitive lowers finitely
AND retained omissions do not make an outline misleading
AND clip/default/paint/text state is either represented or disclosed
AND bounded geometry/provider ceilings pass
    -> diagnostic-only outline candidate
```

The review must decide:

- what “required primitive” means without source-filename folklore;
- which omitted semantics make an outline misleading rather than partial;
- whether text and fill may be omitted independently;
- how completeness agrees across viewport, manifest, console, and PNG capture;
- how per-file resource ceilings are selected without admitting an unbounded
  renderer workload; and
- which retained source facts must reject before provider allocation.

**Acceptance:** an explicit accepted or parked disposition. Acceptance may
authorize an implementation slice; it does not itself claim 73 unique CGMs
are presentable.

#### Corpus-private classifier evidence — 2026-09-02

- [x] Bump the local scan to schema v6 and emit one deterministic structural
  candidate result per unique payload.
- [x] Retain an explicit reason and deferred-feature inventory for every
  candidate or rejection.
- [x] Re-run the 80-unique-content scan twice and confirm identical report
  SHA-256 `25091328f1da0ce8dcc9892de5dbfd389903e77c3eb0c2c63a51dd39f6b63ee2`.
- [x] Observe a selective result: 34 candidates and 46 rejections (29 point
  ceiling, nine unresolved/absent line colour, seven incomplete lowering, one
  source-text fallback boundary).
- [x] Confirm the two reviewed real-coordinate controls pass while the integer
  fallback-text control remains outside the generic predicate.
- [x] Produce bounded grouped geometry for one newly classified candidate:
  2,407 primitives, 16,678 points, 258,378 vertices, 86,126 triangles, and
  3,100,536 estimated mesh bytes.
- [x] Inspect that newly classified candidate through a safely restricted live
  browser witness and compare the result with its retained omissions. The
  first run `43076-1788366166913141500` exposed omitted source text and a flat
  camera aspect defect. Text is now explicitly counted and warned rather than
  rendered; the shared Asset Viewer flat camera is aspect-aware. Updated run
  `32956-1788366854785254500` completed, and the maintainer accepted the tire
  and overall geometry proportions.
- [x] Return to AR-0034 for disposition before any product predicate replaces
  the exact selected profiles. Cycle 32 accepts the bounded structural rule
  for `diagnostic-only` product presentation only.
- [x] Remove basename and exact-source-hash admission from the normal product
  path. An arbitrary file name now reaches the same rule; source structure and
  ceilings are authoritative.
- [x] Pressure all 34 eligible unique contents through the grouped diagnostic
  preparation profile: 34 completed, zero failed.
- [x] Retain the 46 negative classifications and their reason denominator: 29
  point ceiling, nine unresolved/absent line colour, seven incomplete
  lowering, and one separately reviewed source-text fallback boundary.
- [x] Re-run the least-authority protected browser witness through the promoted
  rule. Final external observer run `38176-1788368852389826600` completed with
  `diagnostic-only`, 21 retained deferred feature kinds, seven explicitly
  deferred text records, capture metadata, and failed-successor preservation.

**Current result:** Slice 5 is complete. The classifier's bounded predicate is
now the Asset Viewer product rule for diagnostic outlines. This does not make
the 34 eligible contents individually visually accepted, does not call them
complete or partial CGM presentations, and does not admit shared engine
semantics. Any change in the 34/46 boundary must be retained as an explicit
classifier diff before product behavior widens.

### Slice 6 — large technical SVG campaign

**Start gate:** Slices 1–3 complete; do not reuse the small-symbol result as
authority.

- [ ] Inventory stroke width, cap, join, dash, transform, text, and resource
  profiles from the actual witness.
- [ ] Determine which existing generic open-path/stroke operations suffice.
- [ ] Establish bounded batching/record ceilings with failure preservation.
- [ ] Decide whether fallback text can produce an honest partial presentation
  using already accepted text-provider semantics.
- [ ] Escalate if new provider-neutral stroke, text layout, clipping, batching,
  or resource authority is required.

**Acceptance:** either a bounded technical-illustration partial profile or a
precise retained blocker. No “SVG supported” aggregate claim.

### Slice 7 — real-PolyBezier lowering campaign

- [x] Keep the 18 file / 7 unique-content denominator explicit.
- [x] Study continuity flags, segment topology, finite subdivision, diagnostic
  attribution, and deterministic output independently of viewer admission.
- [x] Prove the importer/lowering operation in corpus tests before exposing it
  to the product.
- [x] Re-run the local compatibility report after any lowering change.

**Acceptance:** all seven unique witnesses either lower through an explicitly
owned operation or remain precise unsupported topology cases.

#### Slice 7 evidence — 2026-09-02

The CGM continuity indicator supplies the source-owned topology needed for a
bounded importer operation: continuity 1 uses independent groups of four
control points; continuity 2 uses one initial point followed by groups of three
for connected cubic segments. Both integer and real VDC now flatten each cubic
with the existing fixed 32-segment importer profile and emit only ordinary
finite open `VectorPath` contours. Source record, offset, continuity, control
points, state, and presentation intent remain attributable. The shared
presentation-geometry corpus independently consumes all three selected WebCGM
PolyBezier controls without gaining a native-curve or CGM-specific contract.

The complete local scan now reports 199/199 files and 80/80 unique contents as
fully lowerable, with zero lowering boundaries. Two consecutive reports were
byte-identical at SHA-256
`3058b80b369108114b6c39c67c23dbcaa4e39ce4b8e630959e0242144b228bd8`.
The existing structural product rule moved from 34 eligible / 46 rejected to
37 eligible / 43 rejected: three former PolyBezier boundaries became eligible;
two remain over the point ceiling and two remain rejected by unresolved line
colour. All 37 eligible unique contents completed bounded native diagnostic
preparation. No ceiling or paint policy changed to obtain that result.

One newly eligible 7,514-byte PolyBezier witness then completed through the
real browser/WebGPU product path under external observer run
`39384-1788375142815744300`. It committed 134 targets / 4,568 triangles as
`diagnostic-only`, retained 20 deferred text records and all appearance
warnings, captured a 640×400 PNG, and preserved the committed revision after a
malformed successor. The observer classified the page `completed` in 1,213 ms.

**Acceptance:** satisfied. All seven witnesses lower through the importer-owned
operation; product eligibility changes only where the previously accepted
structural predicate already permits it.

### Parked — GIF and SWF

No work begins without a consumer requirement and a separate provenance,
security, and execution-authority assessment. The viewer must not delegate SWF
execution to the browser or another hidden runtime.

## Tomorrow-Morning Restart Checklist

Start with Slice 1 only:

1. Re-read this audit and the current Asset Viewer load/diagnostic flow.
2. Preserve the existing dirty worktree; do not assume all pending files belong
   to this slice.
3. Inventory existing exact error codes emitted by the JavaScript adapter and
   WASM surface.
4. Add an internal classification table and tests before changing visible text.
5. Exercise these minimum witnesses:
   - a CGM that fails the structural product predicate;
   - one malformed source;
   - one structurally rejected CGM (for example point or line-colour policy);
   - one resource-limit failure;
   - one partial success; and
   - one failed successor that preserves the prior view.
6. Stop if classification requires changing the stable public result/exception
   shape rather than only product-visible diagnostics; review that API decision
   before widening it.

After Slice 1 passes, begin Slice 2. Do not jump directly to generalized CGM
admission because the corpus numbers look favorable.

## Validation Expectations

Focused code slices should use, as applicable:

```powershell
cargo test -p cgm-corpus
cargo test -p raster-image-corpus
cargo test -p ui-tools
cargo test -p tokimu-asset-viewer-wasm
cargo check -p tokimu-asset-viewer-wasm --target wasm32-unknown-unknown
node --test products/tokimu-asset-viewer/tests/browser/session-lifecycle.test.mjs
```

Package/browser claims additionally require:

- Asset Viewer package-only Blazor consumer verification;
- the no-redistribution package audit;
- clean repeated replacement and failed-successor containment; and
- an external terminal observer under ADR-0017.

Shared-code checkpoints retain the workspace gates:

```powershell
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Parking And Completion Criteria

This action plan may return to Parked when:

- visible failure classification is stage-truthful;
- the deterministic 238-file report exists;
- the two small GHS SVGs and the ten PNG files have actual product-path
  outcomes;
- JPEG is either admitted narrowly or retained with exact blockers;
- AR-0034 has accepted or parked structural CGM diagnostic admission; and
- large SVG, real-PolyBezier, GIF, and SWF work each have an explicit next gate
  rather than an aggregate “unsupported” label.

Completion does not mean complete S1000D, CGM, SVG, or raster-format support.
It means the product reports what each stage actually knows and can capitalize
on importer capabilities only through reviewed, bounded presentation profiles.

## Evidence And References

- `target/cgm-corpus/s1000d/final-inventory.json` — generated local inventory;
  not a package artifact
- [S1000D CGM Gap Closure](../../Standalone/s1000d-cgm-gap-closure.md)
- [AR-0034 CGM Semantic Lowering Boundary](../../../Architectural%20Reviews/AR-0034-cgm-semantic-lowering-boundary.md)
- [MVP 7 CGM Fill Presentation](../Evidence/mvp-7-cgm-fill-presentation.md)
- [MVP 7 PNG Presentation](../Evidence/mvp-7-png-presentation.md)
- [`tokimu-asset-viewer-wasm`](../../../../products/tokimu-asset-viewer/src/tokimu-asset-viewer-wasm/src/lib.rs)
- [`raster-image-corpus` PNG decoder](../../../../corpus/lib/raster-image-corpus/src/png.rs)
- [`ui-tools` SVG document lowering](../../../../corpus/lib/ui-tools/src/svg/document.rs)
