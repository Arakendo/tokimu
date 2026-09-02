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

`browser/jpeg-source-warning-host.html` is the focused AR-0039 witness. It
generates a tiny JPEG in the browser, loads it through the real WASM/provider
path, and requires the same source-scoped warning in the manifest, visible
warning panel, console diagnostic, and PNG capture metadata. A malformed
successor must preserve the committed warning. It uses no protected fixture.

`browser/s1000d-cgm-host.html` is retained opt-in, local-only S1000D evidence
from before structural admission. It reads fixtures directly from
`third-party-no-redist/S1000D` at runtime and therefore is neither ordinary CI
evidence nor a package asset. The generic product rule no longer selects those
files by basename. Real-coordinate fixtures that satisfy the bounded
structural predicate enter the same `diagnostic-only` profile as any other CGM;
the historical integer fallback-text witness remains outside that generic
predicate because its source text requires separate reviewed handling.

`packaging/verify-s1000d-no-redistribution.ps1` is an opt-in local audit. With
the protected fixture root present and the current NuGet candidate already
built, it verifies that no protected path or exact protected payload appears in Git,
generated static/handoff files, the package archive, or the shipped WASM, and
that no npm archive exists for the product's currently unadmitted npm profile.
Its result explicitly does not claim detection of arbitrary semantic or lossy
derivatives and does not replace provenance review.

`browser/prepare-s1000d-compatibility-audit.ps1` prepares a deterministic,
metadata-only index of an explicitly supplied local S1000D tree. It invokes the
real CGM corpus scanner for CGM source and vector-lowering outcomes, records
relative paths, hashes, byte counts, and format counts, and writes only beneath
the ignored `target/` tree by default. Missing protected fixtures produce a
`skipped` result rather than a pass or workspace failure.

With the normal witness server running, open
`browser/s1000d-compatibility-audit-host.html` to exercise each enabled file
through the actual Asset Viewer browser session. The host records one
stage-attributed terminal product outcome per file and can download the
metadata-only result. It does not embed source bytes, enter the NuGet package,
or establish conformance without external terminal closure under ADR-0017.
When using `hello-browser-terminal-observer`, append
`tokimu_operation=asset-viewer-local-s1000d-compatibility-audit` to give the
retained terminal record the correct operation identity.

`browser/serve-ar0034-exact-provisional.ps1` is the narrow retained AR-0034
visual-inspection host. It verifies one protected fixture's explicitly supplied
SHA-256 before binding, then exposes only the selected allowlisted witness page,
terminal-observer script, product JavaScript, two WASM binding files, and one
opaque `/fixture/current.cgm` route. It has no directory mapping or browsing.
The default retains the original exact-candidate witness; the allowlisted
`ar0034-polybezier-host.html` page provides focused evidence for one newly
lowerable PolyBezier candidate. The fixture hash limits host authority only; it
does not select product semantics. The arbitrary served filename enters the
bounded structural `diagnostic-only` rule without enabling protected-path
access or package inclusion.

```powershell
& products/tokimu-asset-viewer/tests/browser/prepare-s1000d-compatibility-audit.ps1
& products/tokimu-asset-viewer/tests/browser/serve-webgpu-witness.ps1
```

```powershell
& products/tokimu-asset-viewer/tests/packaging/verify-s1000d-no-redistribution.ps1
```
