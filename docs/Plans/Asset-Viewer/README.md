# Asset Viewer Campaign

## Status

| Field | Value |
| --- | --- |
| Status | Maintainer-parked as of 2026-09-02 |
| Controlling plan | [Embeddable WASM CAD Asset Viewer And Blazor Consumer](embeddable-wasm-cad-asset-viewer.md) |
| Product home | [`products/tokimu-asset-viewer`](../../../products/tokimu-asset-viewer/README.md) |
| Conformance home | [`corpus/consumers/tokimu-asset-viewer-conformance`](../../../corpus/consumers/tokimu-asset-viewer-conformance/DESIGN.md) |
| Current gate | None while parked; reopen only on an explicit maintainer request |
| Existing prototype | `corpus/consumers/aspnet-wasm-asset-workbench` |

## Purpose

This campaign owns the sustained delivery plan for Tokimu's embeddable
browser/WASM asset viewer, Blazor NuGet package, TypeScript adapter, PNG
thumbnail workflow, and handoff-ready ASP.NET consumer sample.

The product is an actual maintained first-party consumer and a continuing
source of architectural pressure. Corpus entries retain bounded evidence; they
do not own the product implementation.

## Navigation

- The controlling plan contains MVP gates, package/API candidates, safety,
  partial-lowering, validation, and release criteria.
- `Studies/` is reserved for bounded alternatives or architectural questions
  discovered by the product.
- `Evidence/` is reserved for reviewed reports and ledgers that should remain
  beside the campaign rather than inside generated build output.

## Next Action

No implementation slice is authorized while this campaign is parked. Reopen
only when the maintainer explicitly asks to resume the Asset Viewer. On
reopening, first reconcile the retained working tree and validation evidence,
then select a new bounded slice from the controlling plan rather than assuming
that the previously active task remains current.

The latest retained product finding is a CGM resource-envelope pressure point,
not an importer decode defect: 31 rejected S1000D contents exceed the current
32,768-point diagnostic-viewer ceiling, with observed inputs reaching 51,223
points. Do not raise that ceiling without a separately authorized native and
browser pressure slice covering triangle, vertex, mesh-byte, allocation, and
failure-preservation behavior. Canvas/backing-buffer aspect correction has
been implemented and externally observed, but the related changes remain part
of the parked working state until deliberately reviewed and committed.

### Retained campaign history

The 2026-09-01 local S1000D audit found that the importers are ahead of the
product admission layer: all 199 CGM copies decode and 181 fully vector-lower,
but only eight copies match one of the three deliberately selected viewer
profiles. The three local SVGs exposed two separate gaps, all ten PNGs were
statically compatible, and JPEG initially stopped at product intake. The
subsequent slices close truthful error classification, the two small SVG
viewports, and bounded partial JPEG presentation; structural CGM admission is
the remaining gate.

Slices 1 through 3 of the
[Local S1000D Asset Viewer Compatibility Audit And Action Plan](Studies/local-s1000d-asset-viewer-compatibility-audit-and-action-plan.md):
now classify product-visible failures truthfully and provide a deterministic
238-file local compatibility report without widening any format profile. Two
externally observed Edge runs reproduced the same summary: eight CGMs and all
ten PNGs presented, three SVGs and 191 CGMs retained admission blockers, and 26
disabled raster/SWF files stopped at intake. Begin the narrow small-GHS SVG
viewport slice next. Reopen AR-0034 before replacing exact CGM profile hints
with structural diagnostic admission. The two small 70×70 GHS SVGs now use a
strict unitless root-size fallback through the existing caller-viewport seam
and present completely; the large technical SVG remains rejected at its
separate text/stroke profile boundary. All 20 local baseline 8-bit YCbCr JPEGs
now execute through the same targetless raster shape as PNG, including package
and externally observed failure/capture lifecycle evidence. AR-0039 admits
explicit source/target warning scope in manifest schema v2; JPEG now presents
as partial with one source-scoped colour-management warning that agrees across
the viewport, manifest, console, and capture. Return to AR-0034 structural CGM
admission.

### Prior campaign state

MVP 1 is complete for its bounded host-session and selected SVG/GLB profiles.
The package-only Blazor consumer passes under a non-root base path with current
package pixels, explicit capability observations, balanced live pointer
capture/release evidence, and external terminal closure.

The first MVP 2 slice now exposes a product-private, session/revision-scoped
manifest for the selected SVG and GLB witnesses. Exact lookup rejects foreign,
stale, unknown, and ambiguous identities deterministically. A textured GLB is
retained as a safe partial-lowering witness with a target-scoped material
manifest warning. A visible session-owned viewport panel now consumes that
same committed warning without creating another lowering-status authority.
Product-private CPU picking over current prepared triangles names the
same SVG/GLB target as exact manifest lookup. Product-private 2D pan/zoom/fit
and 3D orbit/pan/zoom/fit/reset operations execute without changing the
manifest or source observation. The toolbar exposes canvas-local commands while
Ctrl/Meta/Alt chords remain browser-owned. Target-scoped opaque presentation
overrides and the bounded console are now implemented.

MVP 7 has added targetless PNG presentation and a narrowly admitted CGM fill
profile. `INTSTL01` presents completely for the demonstrated hidden-edge case;
`COLVAL01` and `COLTAB01` present as partial with plain-language edge warnings
that agree across the manifest, visible panel, and console. Isolated and
mixed-format Edge witnesses have external terminal closure. FBX remains the
next format gap; CGM clipping, edge realization, defaults, missing colours,
and general mesh authority remain outside the admitted profile.

MVP 0 evidence is retained in
[`Evidence/mvp-0-boundary-readiness-and-packaging-evidence.md`](Evidence/mvp-0-boundary-readiness-and-packaging-evidence.md).
MVP 1 evidence is retained in
[`Evidence/mvp-1-host-session-lifecycle-evidence.md`](Evidence/mvp-1-host-session-lifecycle-evidence.md).
Bounded CGM presentation evidence is retained in
[`Evidence/mvp-7-cgm-fill-presentation.md`](Evidence/mvp-7-cgm-fill-presentation.md).
