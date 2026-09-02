# Tokimu Asset Viewer

## Status

Development is maintainer-parked as of 2026-09-02 and reopens only on an
explicit maintainer request. MVP 0 and MVP 1 are complete; bounded manifest,
picking, view-control, presentation-override, console, and initial
format-expansion evidence remains retained under the
[Asset Viewer campaign](../../docs/Plans/Asset-Viewer/README.md). Open plan
items do not independently authorize more product work while parked.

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
selected SVG, GLB, PNG, JPEG, CGM, and FBX witnesses. Partial results keep omitted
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

The bounded SVG product profile normally uses a root `viewBox`. It additionally
accepts a root with both positive finite, unqualified, unitless numeric
`width` and `height` values by deriving an equivalent caller viewport. CSS or
physical units, percentages, partial dimensions, and aspect policy without a
`viewBox` remain outside the profile. SVG fill realization uses the importer's
explicit paint view, including SVG's implicit closure of fillable open
subpaths; source topology remains unchanged for other operations.

The Blazor component can opt into a browser-local file picker with
`ShowFilePicker="true"`. The picker accepts SVG, GLB, PNG, JPEG, CGM, and FBX files,
reads the selected bytes in the browser, and uses the same last-known-good load
transaction as the typed `LoadAsync` and format-specific C# methods. It does
not upload the source file to ASP.NET. Unsupported, oversized, or rejected
successor files leave the prior view in place and produce a stage-attributed
plain-language status: not enabled, decode failed, unsupported geometry,
current resource limit, or presentation failure. Last-known-good preservation
is reported separately from that cause. Exact diagnostic codes and source
errors remain available through the viewer console.

The bounded JPEG implementation is baseline sequential 8-bit grayscale or
YCbCr-family input within the existing raster byte, dimension, and decoded
allocation ceilings. It presents as an opaque, targetless partial raster with
one source-scoped warning that exact colours may differ. EXIF
orientation is observed by the decoder but not applied, ICC colour conversion
is unavailable, and progressive, arithmetic, CMYK, and extended-precision
inputs reject explicitly. Manifest schema v2 distinguishes source warnings
from target warnings without fabricating a raster item.

CGM files may enter one bounded `diagnostic-only` outline profile based on
decoded source structure rather than filename. That status means the view is
useful for inspection but is not a complete CGM image: text, exact line
appearance, colours, background, bundles, and extended controls are not
reproduced. Decode and complete finite lowering, explicit resolved line state,
inactive clipping, and fixed source/geometry/resource ceilings must all pass
before the viewer replaces its current content. Any omitted text or source
appearance remains visible as a source-scoped warning.

This rule was derived from opt-in local no-redistribution evidence but contains
no S1000D or basename vocabulary. Thirty-four unique local contents are
structurally eligible; that is not a claim that all 34 are individually
visually accepted or complete CGM presentations. Forty-six retained negative
contents continue to reject for explicit classifier reasons. Protected source
bytes are never included in the NuGet package or transmitted to ASP.NET.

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
