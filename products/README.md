# Tokimu Products

`products/` contains maintained first-party deliverables built with Tokimu.
Products differ from corpus entries:

- a product exists to be packaged, released, documented, and used;
- its implementation may continue growing after one architectural claim is
  proven;
- it consumes Tokimu contracts and must not move application truth into engine
  or provider layers; and
- it supplies real architectural pressure but does not count as independently
  owned external adoption merely because it is application-shaped.

Black-box conformance for a product belongs under `corpus/consumers/`. Corpus
fixtures and harnesses must not become product runtime dependencies.

## Products

- [`tokimu-asset-viewer`](tokimu-asset-viewer/README.md) — embeddable Rust/WASM
  asset viewer, Blazor NuGet integration, TypeScript adapter, PNG capture, and
  handoff-ready ASP.NET sample. Implementation begins at the gates in the
  [Asset Viewer campaign](../docs/Plans/Asset-Viewer/README.md).
