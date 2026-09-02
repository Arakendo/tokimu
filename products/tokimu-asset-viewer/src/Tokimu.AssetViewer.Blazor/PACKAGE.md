# Tokimu.AssetViewer.Blazor Preview

This prerelease package delivers a version-matched browser module through
Blazor static web assets.

It now contains the first MVP 1 host-element lifecycle proof plus a real
caller-element-scoped Tokimu WebGPU surface, including protocol agreement,
exclusive host ownership, independent sessions, resize coordination,
deterministic disposal, and a provisional Blazor component over that exact
session. The surface accepts bounded, explicitly incubating SVG opaque-fill and
selected multi-format profiles and replaces or unloads them through the
ADR-0018 resource-set transaction. It now exposes an explicitly provisional,
session/revision-scoped presentation manifest and exact/unique-name target
lookup for those profiles, bounded picking and controls, and AR-0037 current-
viewport browser PNG capture with optional maximum width/height bounds. Bounds
preserve aspect ratio, only downscale, and never crop, pad, or mutate the live
surface. Capture returns committed completeness, warnings, source/output
dimensions, view metadata, and bounded bytes; it does not provide exact output
dimensions, transparent-background policy, cancellation, renderer readback,
or server/headless generation. This is not general asset, model, durable
identity, or cross-version manifest authority. A compatibility guarantee
remains gated by the
[Asset Viewer campaign](https://github.com/Arakendo/Tokimu/tree/main/docs/Plans/Asset-Viewer).

The bounded SVG profile accepts either the established root `viewBox` policy
or a product-local fallback where both root `width` and `height` are positive
finite unitless numbers. It does not admit CSS/physical units, percentages,
partial dimensions, or general SVG viewport/layout semantics.

Multiple component instances may initialize concurrently and own separate
browser session scopes, surfaces, canvases, and content lifecycles. Package
instances share only the asynchronous initialization of the package-owned WASM
module. Disposing one instance does not dispose or expose another instance.

Set `ShowFilePicker="true"` on `TokimuAssetViewer` to expose the package-owned
local file picker. It reads SVG, GLB, PNG, JPEG, CGM, and FBX bytes in the browser and
does not upload source files to the ASP.NET host. The picker uses the existing
transactional load path, keeps the last committed view after rejection, and
reports complete, partial, or diagnostic-only results in ordinary language.
Rejected candidates are classified separately as a format/profile not enabled
by this viewer, source decode failure, unsupported geometry preparation,
resource-limit rejection, or presentation failure. The visible status reports
that classification separately from whether a prior committed view was kept;
the bounded console retains the exact diagnostic code and source error.
The `LoadAsync` method and format-specific methods expose the same enabled
formats to C# callers. CGM files remain subject to importer-owned structural
checks; the opt-in S1000D diagnostic profiles are not filename-only fallbacks
and no S1000D fixture ships in this package.

The JPEG route is limited to the bounded baseline sequential 8-bit grayscale/YCbCr
decoder profile. It is targetless, opaque, and partial; one source-scoped
warning discloses that exact colours may differ. EXIF orientation is not applied,
ICC colour conversion is unavailable, and unsupported JPEG frame/component
profiles reject before provider presentation. Manifest schema v2 requires
source warnings to omit `targetId` and target warnings to carry a current ID.

Package verification mechanically compares the explicit JSON property names of
the packaged C# transport records with the packaged TypeScript declaration.
The C# records transport observations; they do not independently define valid
literal values, source-format meaning, or viewer semantics.

`ASSET-HASHES.sha256` records the SHA-256 digest of each package-owned
JavaScript, TypeScript declaration, and WASM asset. Package verification checks
those digests against the bytes in the `.nupkg`. This prerelease package does
not ship PDB or `.snupkg` symbol artifacts and does not claim SourceLink support;
the repository URL identifies the corresponding source project. Symbol and
SourceLink publication may be selected for a stable package later.

`THIRD-PARTY-NOTICES.md` is generated from the pinned, WASM-targeted normal
dependency closure and ships at the package root. It records 87 redistributed
Rust library packages, selected license branches, Cargo checksums, exact license
and NOTICE hashes, supplement provenance, and the 50 deduplicated retained
texts. Build/dev/native-only and proc-macro-only packages are excluded. The
package's remaining JavaScript, declarations, .NET assembly, and CSS are
Tokimu-authored; wasm-bindgen's generated glue is covered by the retained Rust
dependency notice.
