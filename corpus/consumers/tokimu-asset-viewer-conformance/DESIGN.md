# Tokimu Asset Viewer Package Conformance Consumer

## Status

Active. The first slice proves package-only restore, compile, publish, non-root
static-web-asset propagation, live browser WebGPU initialization, and external
terminal closure. Feature conformance grows only with package claims.

## Purpose

Prove that an ordinary ASP.NET / Blazor application can install and use the
Tokimu Asset Viewer package without repository-private access.

This entry is evidence, not the maintained viewer product. The product lives at
`products/tokimu-asset-viewer`.

## Consumer Claim

```text
clean ASP.NET / Blazor host
        |
        v
local-feed Tokimu.AssetViewer.Blazor package
        |
        v
package-owned JS/WASM/static assets
        |
        v
bounded viewer observations and pixels
```

The conformance consumer must not reference product source projects, import
private Rust modules, parse source formats in C# or TypeScript, or use
repository-relative runtime assets.

## Intended Evidence

- package restore, build, publish, and non-root static-web-asset resolution;
- API/runtime protocol version agreement;
- supported 2D and 3D load/view/manifest/control scenarios;
- visible complete, partial, and unavailable lowering outcomes;
- PNG thumbnail bytes and warning metadata returned to the host;
- application-owned bounded thumbnail caching and decoded hover-grid images;
- multi-instance, replacement, failure containment, and disposal behavior;
- scrollable console and diagnostic attribution; and
- externally observed browser terminal closure under ADR-0017.

## Tier

The target is Tier 1 package-consumer evidence. While the package is prerelease
or exposes explicitly incubating importer profiles, reports must retain that
status and must not claim stable Tier 1 conformance.

## Stop Rule

This entry stops growing when the declared package claims are covered. Product
features and UI polish belong in `products/tokimu-asset-viewer`; new conformance
work is added here only when a package claim changes or a regression witness is
needed.
