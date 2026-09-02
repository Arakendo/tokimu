# Local S1000D Asset Viewer Compatibility Audit And Action Plan

## Status

| Field | Value |
| --- | --- |
| Status | Active |
| Audit date | 2026-09-01 |
| Campaign | [Asset Viewer](../README.md) |
| Controlling plan | [Embeddable WASM CAD Asset Viewer And Blazor Consumer](../embeddable-wasm-cad-asset-viewer.md) |
| Related closed plan | [S1000D CGM Gap Closure](../../Standalone/s1000d-cgm-gap-closure.md) |
| Architectural gate | Reopen [AR-0034](../../../Architectural%20Reviews/AR-0034-cgm-semantic-lowering-boundary.md) before generalizing CGM product admission |
| Next action | Implement Slice 1, truthful product failure classification, without widening any format profile |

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
| CGM | 199 | yes | 8 copies match one of three exact admitted basename profiles; 191 reject before decode |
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
- **File is valid, but exceeds this viewer's current limits**
- **Partial preview shown — some details are omitted**

The console must continue to retain the exact stage, diagnostic code, source
format, filename, and last-known-good preservation observation.

### Finding 2: CGM decode is healthy; product admission is narrow

The retained CGM inventory establishes:

- 199/199 file copies decode;
- 80 unique contents decode;
- 181 file copies / 73 unique contents fully vector-lower;
- 18 file copies / 7 unique contents retain the explicit real-PolyBezier
  continuity/topology boundary; and
- no decode-stage failures remain in this local inventory.

The Asset Viewer currently recognizes only these S1000D basename hints, each
followed by a profile-specific structural check:

- `ICN-07GB6-BIKECI0001-001-01.CGM` — 3 identical copies;
- `ICN-S1000DBIKE-AAA-D000000-0-U8025-00502-A-04-1.CGM` — 3 identical copies;
- `ICN-C0419-S1000D0380-001-01.CGM` — 2 identical copies.

All other S1000D CGM names reject before source inspection with the current
“partial fill profile unavailable” outcome. Filename whitelisting was valid
evidence scaffolding; it is now the principal product bottleneck.

This audit does **not** authorize replacing the whitelist with general CGM
presentation. A structural diagnostic-outline profile changes product
authority and must pass the AR-0034 reopening gate in Slice 5.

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

- [ ] Define internal stage categories for intake, decode, interpretation,
  lowering, admission, resource limit, provider/presentation, and partial
  success.
- [ ] Map existing exact diagnostics into the five plain-language outcomes
  above without discarding the exact code.
- [ ] Show candidate outcome and last-known-good preservation as separate UI
  facts.
- [ ] Keep console and diagnostic APIs exact and bounded.
- [ ] Add component and browser tests covering at least one witness per visible
  category.
- [ ] Verify malformed or unsupported input cannot inject DOM/console markup.

**Acceptance:** normal users can tell whether a file is disabled, malformed,
partially understood, too large, or partially displayed; existing load
transaction and last-known-good semantics are unchanged.

### Slice 2 — deterministic local compatibility report

**Authority:** local no-redistribution evidence; no package payload inclusion.

- [ ] Add an optional local audit runner over an explicitly supplied S1000D
  root.
- [ ] Record, per file: extension intake, decoder result, semantic inspection,
  lowering, product admission, presentation/candidate status, exact diagnostic,
  and resource counts.
- [ ] Report both file-copy and unique-content denominators.
- [ ] Mark absent local protected fixtures as skipped evidence, not pass or
  workspace failure.
- [ ] Ensure generated reports and paths cannot enter NuGet/static web assets.
- [ ] Execute all ten PNGs through the actual decoder/product preparation path.
- [ ] Retain a reviewed summary without protected payloads.

**Acceptance:** every one of the 238 local file copies receives one explicit
stage-attributed terminal outcome and the report reproduces deterministically.

### Slice 3 — small GHS SVG viewport profile

**Start gate:** confirm the two witnesses use positive finite unitless numeric
root width/height, omit `viewBox`, and otherwise remain inside the existing
fill-only SVG profile.

- [ ] Use the existing caller-viewport seam to derive `[0, 0, width, height]`
  only for the admitted unitless width/height case.
- [ ] Reject physical/CSS units, percentages, missing dimensions, non-positive
  values, and conflicting viewport meaning explicitly.
- [ ] Prove both GHS witnesses present through native importer tests and the
  browser product path.
- [ ] Retain path colours and transforms without claiming general SVG layout.
- [ ] Add a negative witness proving the policy does not expand to the large
  technical SVG.

**Acceptance:** both GHS files open honestly; no generic SVG viewport/layout
contract is implied.

### Slice 4 — JPEG product path

**Start gate:** verify the existing bounded decoder owns every JPEG feature
needed by the selected local witnesses and identify any progressive/colour
profile/orientation exclusions before product admission.

- [ ] Add `.jpg`/`.jpeg` picker and TypeScript session routing.
- [ ] Reuse the targetless raster presentation profile where its semantics
  genuinely match PNG.
- [ ] Preserve source orientation/colour limitations as plain warnings or
  explicit rejection; do not silently invent EXIF/ICC behavior.
- [ ] Exercise representative and boundary local files, repeated replacement,
  failed successor preservation, capture, package install, and browser terminal
  closure.

**Acceptance:** admitted JPEGs use a bounded product path with accurate
capability reporting and no change to GIF/SWF status.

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

- [ ] Keep the 18 file / 7 unique-content denominator explicit.
- [ ] Study continuity flags, segment topology, finite subdivision, diagnostic
  attribution, and deterministic output independently of viewer admission.
- [ ] Prove the importer/lowering operation in corpus tests before exposing it
  to the product.
- [ ] Re-run the local compatibility report after any lowering change.

**Acceptance:** all seven unique witnesses either lower through an explicitly
owned operation or remain precise unsupported topology cases.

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
   - an unadmitted S1000D CGM basename;
   - one malformed source;
   - one retained real-PolyBezier lowering failure;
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
