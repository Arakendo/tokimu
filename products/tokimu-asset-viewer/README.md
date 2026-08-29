# Tokimu Asset Viewer

## Status

Product ownership scaffold. Implementation is gated by MVP 0 of the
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

## Evidence Boundary

Package-level black-box conformance belongs in
[`corpus/consumers/tokimu-asset-viewer-conformance`](../../corpus/consumers/tokimu-asset-viewer-conformance/DESIGN.md).
That consumer must install the package rather than reach into this source tree.
