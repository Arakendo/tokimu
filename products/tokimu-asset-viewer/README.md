# Tokimu Asset Viewer

## Status

MVP 0 and MVP 1 are complete; bounded manifest, picking, view-control,
presentation-override, console, and initial format-expansion slices are
complete under the
[Asset Viewer campaign](../../docs/Plans/Asset-Viewer/README.md).

## Product Role

Tokimu Asset Viewer is a maintained first-party consumer intended for embedding
in ASP.NET and Blazor applications. It will deliver:

- a Razor Class Library / NuGet package;
- a Rust/WASM viewer session and version-matched browser assets;
- typed C# and TypeScript integration surfaces;
- interactive 2D vector and 3D mesh viewing;
- item manifests, selection, presentation hotspots, and diagnostics;
- bounded browser PNG capture for thumbnails; and
- a handoff-ready ASP.NET / Blazor sample.

This directory owns the deliverable. It does not own Tokimu engine semantics,
source-format meaning, database records, or corpus fixtures.

## Planned Layout

```text
src/
  Tokimu.AssetViewer.Blazor/
  tokimu-asset-viewer-wasm/
  client/
samples/
  Tokimu.AssetViewer.Blazor.Sample/
tests/
  packaging/
  browser/
  integration/
```

Subprojects are created only when their MVP start gate is satisfied. The
existing `corpus/consumers/aspnet-wasm-asset-workbench` remains the incubation
control and must not be copied wholesale into this product.

The first source projects are a prerelease Razor Class Library and a narrow
Rust/WASM product adapter. MVP 0 proved static-web-asset layout and .NET/browser
protocol agreement; the current `0.0.0-mvp1` package owns the bounded
host-session lifecycle, provisional Blazor wrapper, and a real caller-canvas
Tokimu WebGPU surface. Incubating, explicitly bounded adapters currently show
selected SVG, GLB, PNG, CGM, and FBX witnesses. Partial results keep omitted
source meaning visible through plain-language warnings and structured manifest
diagnostics. The session reports logical replacement counts, but does not claim
physical GPU reclamation. The product-private manifest provides
session/revision-scoped presentation target IDs; it is not a durable asset or
model contract. Current targets support set-scoped tint,
visibility, semantic emphasis, and reset without changing source observations;
opacity remains explicitly unavailable pending a proven transparent ordering
profile. Canvas-local wheel zoom, 2D middle-drag pan, 3D middle-drag orbit, and
Shift+middle-drag 3D pan complement the toolbar and keyboard controls while
using object-centric drag direction even though the adapter updates the camera;
modified browser chords remain unclaimed. The active MVP 3 slice adds a
bounded, scrollable browser console
projection whose commands reuse manifest, view, and presentation operations;
its full diagnostic vocabulary, history, and filtering remain incomplete.
AR-0037 additionally admits provisional current-viewport browser PNG capture
as a Blob or bounded C# byte result with committed revision, completeness,
warnings, camera observation, and source/output dimensions. Optional maximum
width and height bounds preserve aspect ratio and only downscale; they do not
crop, pad, upscale, or mutate the live surface. Exact dimensions,
transparent-background policy, cancellation, renderer readback, and
server/headless generation remain unavailable. Arbitrary source coverage also
remains unavailable.

Two opt-in local S1000D CGMs additionally exercise a bounded
`diagnostic-only` outline profile. That status means the view is useful for
inspection but is not a complete CGM image: exact line appearance, colours,
background, bundles, and extended controls are not reproduced. The selected
integer bicycle profile additionally shows its four callout digits through
Tokimu's built-in bitmap fallback font; exact font, alignment, and text
appearance remain explicitly approximate. These
profiles are selected and tested through local no-redistribution paths and are
never included in the NuGet package.

The package conformance consumer demonstrates the intended cache boundary: it
copies returned PNG bytes into an application-owned bounded cache and serves a
thumbnail grid without adding cache, database, or durable identity authority
to the viewer package.

## Evidence Boundary

Package-level black-box conformance belongs in
[`corpus/consumers/tokimu-asset-viewer-conformance`](../../corpus/consumers/tokimu-asset-viewer-conformance/DESIGN.md).
That consumer must install the package rather than reach into this source tree.
