# Asset Viewer Product Tests

Product-local package construction, protocol/version, and narrow integration
tests belong here. Black-box downstream-consumer evidence remains under
`corpus/consumers/tokimu-asset-viewer-conformance`.

`packaging/verify-package.ps1` builds the product WASM adapter, generates its
browser bindings, packs the Razor Class Library, and inspects the NuGet static
web assets. It also reflects over 21 packaged C# wire records and requires their
explicit JSON property sets to match the corresponding types in the packaged
TypeScript declaration. This is a transport-shape drift gate; JavaScript keeps
authority over literal values and product semantics.
The same package inspection validates the four SHA-256 entries in the packaged
asset manifest and rejects PDB or `.snupkg` output under the explicit prerelease
symbol policy.
`packaging/third-party-notices.test.ps1` proves the product-local notice gate
rejects a stale generated notice and changed or missing pinned license
supplements. The normal package verifier regenerates the release-WASM closure,
requires the notice to match, and verifies the exact notice bytes in the
`.nupkg`.
`browser/session-lifecycle.test.mjs` proves host ownership,
replacement accounting, isolation, failure/disposal behavior, and provisional
manifest resolution without claiming live WebGPU. `browser/webgpu-host.html`
is the retained two-surface SVG/GLB, partial-lowering, manifest, and
replacement-pressure witness. Run
`browser/serve-webgpu-witness.ps1` to rebuild the WASM adapter and serve that
witness from the workspace root.

`browser/s1000d-cgm-host.html` is an opt-in, local-only witness for the two
bounded S1000D diagnostic-outline profiles. It reads fixtures directly from
`third-party-no-redist/S1000D` at runtime and therefore is neither ordinary CI
evidence nor a package asset. With the witness server running, use `?fixture=0`
for the integer profile, `?fixture=1` for the broad real-coordinate profile,
and `?fixture=2` for the Issue 6 `0380` real mixed-path profile.
Each run checks diagnostic-only manifest/capture authority, source-element
targets, view controls, console status, resize/DPI handling,
malformed-successor containment, unload, reload, and a further committed
replacement. Its lifecycle gate requires four load attempts, three committed
loads, one failed load, and one unload. Add `&dispose=1` when the run should
also prove final canvas release rather than leave the image visible for
inspection. The integer witness also requires four source-positioned
callout digits, 53 fallback bitmap cells, and a plain-language approximation
warning; the real-coordinate witness admits no fallback text.

`packaging/verify-s1000d-no-redistribution.ps1` is an opt-in local audit. With
the protected fixture root present and the current NuGet candidate already
built, it verifies that no protected path or exact CGM payload appears in Git,
generated static/handoff files, the package archive, or the shipped WASM, and
that no npm archive exists for the product's currently unadmitted npm profile.
Its result explicitly does not claim detection of arbitrary semantic or lossy
derivatives and does not replace provenance review.

```powershell
& products/tokimu-asset-viewer/tests/packaging/verify-s1000d-no-redistribution.ps1
```
