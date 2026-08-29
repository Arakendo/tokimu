# Asset Viewer MVP 0 Boundary, Readiness, And Packaging Evidence

## Record

| Field | Value |
| --- | --- |
| Status | Complete |
| Date | 2026-08-29 |
| Authority | Repository and executable corpus evidence; not a stable viewer API or release claim |
| Product | `products/tokimu-asset-viewer` |
| Incubation control | `corpus/consumers/aspnet-wasm-asset-workbench` |
| Package spike | `Tokimu.AssetViewer.Blazor` `0.0.0-mvp0` |
| Next gate | MVP 1 embeddable browser viewer session |

## Finding

The existing ASP.NET/WASM asset workbench contains enough bounded behavior to
start an embeddable viewer session without selecting a canonical cross-format
asset model. It does not contain a product renderer or reusable host API that
can be copied unchanged.

The package-layout spike proves that a `net8.0` Razor Class Library can carry a
version-matched ES module through NuGet static web assets. The spike contains
no viewer component, Rust/WASM binary, manifest, or compatibility promise.

## Existing Boundary Inventory

| Existing behavior | Current owner/shape | Product disposition |
| --- | --- | --- |
| File selection and drop | monolithic TypeScript DOM shell | replace with host-element/session input adapter; do not copy page ownership |
| Source byte classification | Rust/WASM workbench engine | reuse behavior only through reviewed importer/session boundaries |
| Resource dependencies | Rust/WASM `ResourceSession`; explicit names and bytes | leading input-session mechanism; add product lifecycle and structured observations |
| Archive intake | bounded corpus archive providers | optional Tier 2 profile; never a package/runtime fixture dependency |
| Asset observation | private schema-1 JSON record | useful seed, but insufficient as a stable manifest |
| Vector preview | provider-neutral contours drawn by browser Canvas | retain as diagnostic control; select product presentation path in MVP 1 |
| Mesh preview | provider-neutral triangles projected, culled, and sorted in TypeScript Canvas code | do not promote as product 3D semantics; use it as an orientation/control witness |
| Raster decode | normalized Rust/WASM observation | no pixel preview currently; product must add an honest presentation path |
| Target identity | provider-neutral `(kind, key)` plus optional source name | reuse within demonstrated load/content scope; no durable database identity claim |
| Presentation control | Rust-owned tint, opacity, visibility, emphasis, layers | reuse bounded intent; retain transparency and vertex-colour gates |
| Orbit/zoom/reset | TypeScript diagnostic mesh view | useful interaction evidence, not yet general camera/presentation authority |
| PNG capture | absent | implement only after Gate C committed-state and byte-budget rules |
| Console | absent in asset workbench | compose existing console evidence after manifest operations exist |
| .NET API | none; ASP.NET is a static host | new provisional wrapper required |
| Multi-instance/disposal | not demonstrated | required by MVP 1 |

### Important renderer finding

The current mesh preview is not Tokimu WebGPU rendering. TypeScript performs
camera projection, screen-space winding, depth ordering, and Canvas drawing.
That is valid diagnostic evidence and has explicit orientation tests, but it
cannot silently become the maintained product's renderer contract.

MVP 1 may retain it as the A/control view while composing the product session
with an existing Tokimu browser presentation path. If that composition cannot
be expressed through current contracts, work must pause at the responsible
renderer/preparation boundary rather than make the TypeScript shell a scene
renderer.

## Format And Operation Matrix

| Format/profile | Inspect | Prepare current preview | Targets | Overrides | Current fidelity status | PNG |
| --- | --- | --- | --- | --- | --- | --- |
| SVG selected rectangle | yes | Canvas contours | vector records | yes | bounded selected-profile preview; broader SVG fidelity unproven | absent |
| CGM `POLYLN01` | yes | Canvas outline paths | vector records | yes | partial; fill, edge, and colour semantics visibly deferred | absent |
| GLB `Box` | yes | 12 provider-neutral triangles into diagnostic Canvas view | mesh primitive | yes | partial presentation; materials, textures, lighting, and animation deferred | absent |
| glTF `Box.gltf` + `Box0.bin` | yes with explicit resource session | diagnostic Canvas triangles | mesh primitive | yes | partial; external buffer resolution proven, broader dependencies deferred | absent |
| static FBX cube | yes | diagnostic Canvas triangles | mesh primitive | yes | partial; transforms/materials/textures/deformation/animation deferred | absent |
| PNG/JPEG/BMP | yes, normalized raster observation | none | none | no | inspection only | absent |
| ZIP/TAR/7z | bounded manifest/materialization | first supported entry may be inspected | depends on entry | depends on entry | container is not itself a preview | absent |
| VRML97 | not wired into workbench | none | none | no | importer corpus only; AR-0036 open where vertex colour is required | absent |
| STEP | no importer | none | none | no | unavailable | absent |

This matrix proves the need for the plan's `complete`, `partial`, and
`unavailable` presentation status. The workbench already emits honest prose
for several partial cases, but does not encode completeness or target-scoped
omissions as a product manifest contract.

## Frozen MVP Witnesses

### Two-dimensional witness

`third-party/fixtures/w3c-svg-1.1-2nd-edition/selected/derived/shapes-rect-01-geometry.svg`

- existing automated evidence: a non-empty provider-neutral contour preview;
- purpose: input/session, 2D fit/pan/zoom, target manifest, and PNG path; and
- non-claim: complete browser SVG or complete W3C presentation fidelity.

### Three-dimensional witness

`third-party/fixtures/khronos-gltf-sample-assets/upstream/Models/Box/glTF-Binary/Box.glb`

- existing automated evidence: exactly 12 provider-neutral preview triangles,
  finite centered geometry, outward winding, and stable target IDs for
  identical bytes;
- purpose: 3D camera, selection, override, manifest, and PNG path; and
- non-claim: material, texture, lighting, animation, or canonical model
  semantics.

### Partial-lowering witness

`third-party/fixtures/webcgm-test-suite/upstream/static10/POLYLN01.cgm`

- existing automated evidence: non-empty stroke-only outline geometry; and
- purpose: prove a safe partial view remains visible while warning metadata
  survives viewport, manifest, console, and capture.

## Hosting Comparison

| Host | Browser execution | Byte-path consequence | MVP disposition |
| --- | --- | --- | --- |
| ASP.NET static host | ES module and Rust/WASM execute in browser | direct `File`/`Blob` path; C# need not see source bytes | retain as the simplest TypeScript control |
| Blazor WebAssembly | .NET, JS, and Rust/WASM execute in browser | local interop still needs bounds/copy accounting | required package consumer profile |
| Blazor Web App interactive server | JS and Rust/WASM remain in browser; component state may be server-side | C# byte/PNG results may cross the SignalR circuit | test separately; prefer direct browser intake and explicit thumbnail transfer |

The package should therefore own one browser ES-module/WASM session and thin
host adapters. It should not build separate viewer semantics for each Blazor
hosting mode.

## Provisional PNG Transport Decision

The first browser capture path will produce a bounded browser `Blob` or byte
stream. TypeScript callers receive the blob without base64 conversion. Blazor
callers receive a bounded asynchronous stream/byte result only when C# asks for
the PNG.

For interactive-server hosting, transferring PNG bytes over the circuit is an
explicit host cost. The sample may cache returned bytes in its application
database, but Tokimu does not own that cache. Full-size capture and thumbnail
ceilings remain separate. Server/headless generation remains outside this
decision.

## NuGet Static-Web-Asset Spike

The packaging spike added:

- `Microsoft.NET.Sdk.Razor` with a provisional `net8.0` target so a stable
  baseline can be consumed by later .NET hosts;
- package ID `Tokimu.AssetViewer.Blazor` and prerelease version
  `0.0.0-mvp0`;
- one static ES module at
  `_content/Tokimu.AssetViewer.Blazor/tokimu-asset-viewer.js`;
- one .NET protocol constant with the same value; and
- a verifier that packs the project, inspects the `.nupkg`, loads the packaged
  assembly, reads the packaged module, and proves protocol agreement.

The locally installed SDK is a .NET 10 preview and reports `NETSDK1057`; the
package itself targets `net8.0`. Final target compatibility remains a package
admission question, not a conclusion inferred from this build host.

Observed verifier result:

```json
{
  "status": "complete",
  "authority": "mvp0-packaging-spike-not-viewer-api",
  "package": "Tokimu.AssetViewer.Blazor.0.0.0-mvp0.nupkg",
  "targetFramework": "net8.0",
  "protocol": "tokimu-asset-viewer-mvp0-v1",
  "staticWebAsset": "_content/Tokimu.AssetViewer.Blazor/tokimu-asset-viewer.js"
}
```

## Gate Status

| Gate | MVP 0 result |
| --- | --- |
| A: cross-format manifest | open for durable/canonical meaning; provisional viewer observation is permitted |
| B: appearance/shader | uniform target overrides available; broad transparency and AR-0036 vertex colour remain gated |
| C: PNG | browser-capture requirements and transport selected; implementation not begun |
| D: package | static-web-asset and protocol packaging spike passes; clean install remains later |
| E: console | existing semantics may be composed after manifest operations; no privileged shell admitted |
| F: security/provenance | existing byte/resource/archive bounds identified; must be carried into product session |

## Validation

The following passed after the initial repository commit and before this record:

- `cargo test --manifest-path corpus/consumers/aspnet-wasm-asset-workbench/engine/Cargo.toml`
  - 24 engine tests;
  - 5 GLB/FBX pressure tests;
  - 2 linked-artifact shadow tests;
- `npm run typecheck` in the asset workbench;
- `npm run test:orientation` with 3 passing Canvas projection/orbit tests;
- `cargo build --manifest-path .../engine/Cargo.toml --target wasm32-unknown-unknown`;
  and
- the package verifier now retained as
  `products/tokimu-asset-viewer/tests/packaging/verify-package.ps1`.

The first sandboxed package attempt could not read the user NuGet
configuration. The same command completed with ordinary host access. The first
verifier then used an invalid PowerShell `Select-Object -Single` parameter; the
local harness was corrected to require exactly one matching package. A later
regex quoting defect in the strengthened protocol comparison was also corrected.
Neither failure changed package or viewer semantics.

## MVP 1 Readiness

MVP 1 is authorized to begin with two refinements:

1. separate browser session/lifecycle/input concerns from the monolithic
   workbench DOM; and
2. hold the TypeScript Canvas mesh view as a diagnostic control while proving
   which existing Tokimu browser presentation path belongs in the maintained
   product.

MVP 1 must return early if the second refinement requires a new stable camera,
scene, preparation, or renderer authority rather than ordinary composition of
existing contracts.
