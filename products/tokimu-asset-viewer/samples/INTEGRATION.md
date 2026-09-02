# Asset Viewer Blazor Integration

## Supported handoff profile

This sample proves the prerelease package in an ASP.NET Core Blazor Web App
using Interactive Server rendering. It does not establish Interactive
WebAssembly, Blazor Hybrid, or cross-browser conformance.

The package contains its version-matched JavaScript, declarations, and WASM as
Razor Class Library static web assets. ASP.NET publishes those resources below
`_content/Tokimu.AssetViewer.Blazor/`; do not copy them into the application's
`wwwroot` or reference product source files. See Microsoft's
[Razor Class Library static-asset guidance](https://learn.microsoft.com/aspnet/core/razor-pages/ui-class).

## Install and render

Reference the NuGet package and enable interactive server components. The
minimum component use is:

```razor
<TokimuAssetViewer Class="viewer"
                   ShowFilePicker="true"
                   Ready="OnReady"
                   StartupFailed="OnFailure" />
```

`ShowFilePicker` is optional. When enabled, the browser reads one selected SVG,
GLB, PNG, CGM, or FBX directly and passes its bytes to the package WASM session.
The source file is not sent through the Blazor Server circuit. C# callers can
instead use `LoadAsync` or a format-specific load method with bytes they already
own.

The current file-picker ceiling defaults to 64 MiB and may only be lowered with
`MaximumSelectedFileBytes`. Importers and prepared presentations enforce their
own narrower structural limits after that outer gate.

## Result handling

After a successful load, call `GetManifestAsync()` when the host needs the
current item list. IDs are scoped to one viewer session and content revision;
do not store them as database asset IDs. The presentation status has four
relevant outcomes:

- `complete`: the demonstrated profile reports no omitted meaning;
- `partial`: usable content is visible and warnings name omitted details;
- `diagnostic-only`: an inspection view is visible but is not a complete image;
- `unavailable`: no current presentation can be used.

Warnings must remain visible in database detail views and thumbnail metadata.
A rejected replacement leaves the last committed view and manifest
authoritative. It does not make the rejected file successful.

The sample's catalog records are application-owned in-memory examples. Their
IDs may be persisted by a real host; viewer target IDs may not, because target
identity is scoped to one viewer session and committed content revision. The
cached thumbnail is produced through `CapturePngAsync` after the corresponding
record becomes the committed detail view. Tokimu does not choose the host's
database, cache lifetime, or record schema.

Local S1000D CGMs use the same CGM importer path. A filename never activates
CGM presentation. The viewer admits only files that pass the bounded structural
`diagnostic-only` predicate: complete finite lowering, explicit resolved line
state, inactive clipping, and fixed source/geometry/resource ceilings. The
result remains an inspection outline with source-scoped omission warnings.
Protected fixtures are not part of the package or sample.

## Hosting and base paths

Keep `<base href>` consistent with the deployed application path and retain
ASP.NET static-web-asset support. Validate these URLs in published output:

```text
_content/Tokimu.AssetViewer.Blazor/tokimu-asset-viewer.js
_content/Tokimu.AssetViewer.Blazor/wasm/tokimu_asset_viewer_wasm.js
_content/Tokimu.AssetViewer.Blazor/wasm/tokimu_asset_viewer_wasm_bg.wasm
```

Tokimu resolves its package module relative to the application's base URI. A
404 at one of these paths is a host/static-asset deployment failure, not an
importer failure.

## Live handoff witness

Run `samples/serve-sample.ps1` from a Tokimu checkout to build a fresh package
candidate and serve only the package-owned published application. Its
`?witness=1` mode performs a deterministic complete-SVG load, partial-GLB load,
bounded captures, hotspot observation, and rejected-successor containment
sequence. The page exposes the result through `#witness-result` and emits
bounded heartbeat and terminal records when launched through the repository's
external browser observer.

The page result proves the package transaction reached its expected state. The
observer result separately proves the browser/page lifecycle closed rather
than disappearing. Preserve both records; do not translate missing observer
evidence into a browser pass.

## WebGPU and browser policy

WebGPU is required by the current live viewer and is exposed through
`navigator.gpu`. Deploy over HTTPS; browsers treat WebGPU as a secure-context
feature. Localhost may be allowed for development, but that is not a production
deployment policy. See MDN's
[`navigator.gpu` reference](https://developer.mozilla.org/docs/Web/API/Navigator/gpu).

Do not maintain a package-local browser-version allowlist. Detect capability by
initializing the component and retain `StartupFailed` as the visible fallback
diagnostic. A missing adapter/device, rejected feature, or package-module load
failure must not be reported as a source-format problem.

For Content Security Policy, begin with the application's existing Blazor
policy, allow package scripts and WASM from `'self'`, and test the deployed
header. Browsers may require the narrower `'wasm-unsafe-eval'` `script-src`
expression for WebAssembly compilation; do not replace it with the broader
`'unsafe-eval'` merely to silence a failure. See MDN's
[`script-src` reference](https://developer.mozilla.org/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/script-src).

## Troubleshooting

| Symptom | Owning area | First check |
| --- | --- | --- |
| Package module returns 404 | ASP.NET host/deployment | Base path, `UseStaticFiles`, and published `_content` files |
| Protocol mismatch | Package/interop | Clear stale package caches and restore one version-matched NuGet candidate |
| `navigator.gpu` or adapter unavailable | Browser/platform | HTTPS, browser WebGPU support, device policy, and driver availability |
| File type rejected before loading | Product intake | Extension and configured byte ceiling |
| File accepted but cannot be shown | Importer/preparation | Viewer warning plus diagnostics console stage/code |
| Some details are missing | Bounded presentation | Preserve `partial` status and warnings; do not relabel as complete |
| S1000D file shows only an inspection outline | Bounded CGM presentation | This is expected `diagnostic-only` behavior for admitted local profiles |
| New file fails and old image remains | Replacement containment | Expected last-known-good behavior; inspect the rejected load diagnostic |
| Thumbnail capture rejects | Capture adapter | Load a presentable committed view before capture and stay within bounds |
| Page/window disappears | Host/browser terminal domain | Treat as failed/unknown under ADR-0017; do not assign a guessed GPU cause |

## Current non-decisions

The sample does not promise dependency-set intake, progress, cancellation,
opacity, exact-size thumbnails, background/alpha policy, server/headless
rendering, durable item identity, or complete support for any source format.
