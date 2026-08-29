# Asset Viewer Product Tests

Product-local package construction, protocol/version, and narrow integration
tests belong here. Black-box downstream-consumer evidence remains under
`corpus/consumers/tokimu-asset-viewer-conformance`.

`packaging/verify-package.ps1` builds the product WASM adapter, generates its
browser bindings, packs the Razor Class Library, and inspects the NuGet static
web assets. `browser/session-lifecycle.test.mjs` proves host ownership,
replacement accounting, isolation, failure/disposal behavior, and provisional
manifest resolution without claiming live WebGPU. `browser/webgpu-host.html`
is the retained two-surface SVG/GLB, partial-lowering, manifest, and
replacement-pressure witness. Run
`browser/serve-webgpu-witness.ps1` to rebuild the WASM adapter and serve that
witness from the workspace root.
