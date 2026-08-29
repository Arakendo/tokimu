# Tokimu Asset Viewer

## Status

MVP 0 and MVP 1 are complete; bounded MVP 2 manifest, picking, view-control,
and presentation-override slices are complete under the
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
protocol agreement; the current `0.0.0-mvp1` package adds the bounded
host-session lifecycle, provisional Blazor wrapper, and a real caller-canvas
Tokimu WebGPU surface. Its diagnostic triangle proves surface composition only.
Two Tier 2 incubating profiles can atomically load the opaque fill-only SVG
rectangle witness and the single-primitive rigid-affine GLB Box witness through
ADR-0018. The decoded Box parent rotation is baked into prepared positions and
normals; scale, shear, reflection, and multiple instances remain outside the
profile. The session reports logical replacement counts, but does not
claim physical GPU reclamation. The product-private manifest provides
session/revision-scoped presentation target IDs for these two profiles and an
attributed partial-lowering warning for the textured GLB witness. It is not a
durable asset/model contract. Current targets support set-scoped tint,
visibility, semantic emphasis, and reset without changing source observations;
opacity remains explicitly unavailable pending a proven transparent ordering
profile. Canvas-local wheel zoom, 2D middle-drag pan, 3D middle-drag orbit, and
Shift+middle-drag 3D pan complement the toolbar and keyboard controls while
using object-centric drag direction even though the adapter updates the camera;
modified browser chords remain unclaimed. The active MVP 3 slice adds a
bounded, scrollable browser console
projection whose commands reuse manifest, view, and presentation operations;
its full diagnostic vocabulary, history, and filtering remain incomplete. A
general format surface and PNG capture remain unavailable.

## Evidence Boundary

Package-level black-box conformance belongs in
[`corpus/consumers/tokimu-asset-viewer-conformance`](../../corpus/consumers/tokimu-asset-viewer-conformance/DESIGN.md).
That consumer must install the package rather than reach into this source tree.
