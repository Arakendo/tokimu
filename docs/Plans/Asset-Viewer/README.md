# Asset Viewer Campaign

## Status

| Field | Value |
| --- | --- |
| Status | Active |
| Controlling plan | [Embeddable WASM CAD Asset Viewer And Blazor Consumer](embeddable-wasm-cad-asset-viewer.md) |
| Product home | [`products/tokimu-asset-viewer`](../../../products/tokimu-asset-viewer/README.md) |
| Conformance home | [`corpus/consumers/tokimu-asset-viewer-conformance`](../../../corpus/consumers/tokimu-asset-viewer-conformance/DESIGN.md) |
| Current gate | Local S1000D compatibility follow-up; truthful failure classification before format/profile expansion |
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

The 2026-09-01 local S1000D audit found that the importers are ahead of the
product admission layer: all 199 CGM copies decode and 181 fully vector-lower,
but only eight copies match one of the three deliberately selected viewer
profiles. The three local SVGs expose two separate gaps, while all ten PNGs are
statically compatible candidates and JPEG remains disabled at product intake.
The viewer currently collapses these different outcomes into one generic load
failure.

Begin Slice 1 of the
[Local S1000D Asset Viewer Compatibility Audit And Action Plan](Studies/local-s1000d-asset-viewer-compatibility-audit-and-action-plan.md):
classify product-visible failures truthfully without widening any format
profile. Then add the deterministic local compatibility report. Reopen
AR-0034 before replacing exact CGM profile hints with structural diagnostic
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
