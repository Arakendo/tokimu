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

The Blazor component can opt into a browser-local file picker with
`ShowFilePicker="true"`. The picker accepts SVG, GLB, PNG, CGM, and FBX files,
reads the selected bytes in the browser, and uses the same last-known-good load
transaction as the typed `LoadAsync` and format-specific C# methods. It does
not upload the source file to ASP.NET. Unsupported, oversized, or rejected
successor files leave the prior view in place and produce a plain-language
status; technical details remain available through the viewer console.

Three opt-in local S1000D CGMs additionally exercise bounded
`diagnostic-only` outline profiles. That status means the view is useful for
inspection but is not a complete CGM image: exact line appearance, colours,
background, bundles, and extended controls are not reproduced. The selected
integer bicycle profile additionally shows its four callout digits through
Tokimu's built-in bitmap fallback font; exact font, alignment, and text
appearance remain explicitly approximate. These
profiles are selected and tested through local no-redistribution paths and are
never included in the NuGet package.
Selecting one of those local files through the picker benefits from the same
basename-candidate plus structural-verification path as the S1000D browser
witness. A recognized file may therefore produce the bounded
`diagnostic-only` outline and fallback callout labels, but its name alone never
authorizes that result and no protected bytes are transmitted or packaged.

The package conformance consumer demonstrates the intended cache boundary: it
copies returned PNG bytes into an application-owned bounded cache and serves a
thumbnail grid without adding cache, database, or durable identity authority
to the viewer package.

The maintained package-only handoff application is under
[`samples/Tokimu.AssetViewer.Blazor.Sample`](samples/Tokimu.AssetViewer.Blazor.Sample).
It exposes browser-local file selection plus C# manifest, item, presentation,
view, console, and PNG-capture examples. Its verifier always builds a unique
local package version so a stale global NuGet cache cannot impersonate current
evidence. See [`samples/INTEGRATION.md`](samples/INTEGRATION.md) for deployment
and troubleshooting guidance.

## Evidence Boundary

Package-level black-box conformance belongs in
[`corpus/consumers/tokimu-asset-viewer-conformance`](../../corpus/consumers/tokimu-asset-viewer-conformance/DESIGN.md).
That consumer must install the package rather than reach into this source tree.
