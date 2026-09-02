# Asset Viewer Integration Sample

`Tokimu.AssetViewer.Blazor.Sample` is the maintained package-only ASP.NET /
Blazor handoff sample. It has no project reference into Tokimu and does not
parse source formats on the server.

The sample demonstrates:

- browser-local SVG, GLB, PNG, CGM, and FBX selection;
- application-owned catalog records whose package-produced PNG thumbnails are
  cached in memory and reopen into the same detail viewer;
- complete, partial, diagnostic-only, and rejected presentation reporting;
- current-session manifest and item inspection;
- fit/reset, tint, visibility, and console calls through the C# package API;
- bounded PNG capture without re-uploading the selected source file; and
- last-known-good preservation after a rejected replacement.

The source includes one Tokimu-authored SVG and the Khronos glTF Sample Assets
`Box.glb` witness so a recipient can exercise complete 2D and partial 3D
presentation without the Tokimu checkout. The GLB remains sample-application
evidence and is not included in `Tokimu.AssetViewer.Blazor`. Its Cesium / CC BY
4.0 attribution is retained in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)
and in the visible sample UI.

Create the package in a local feed, then restore and run the sample:

```powershell
& products/tokimu-asset-viewer/samples/verify-sample.ps1
```

The verifier creates a uniquely versioned package candidate to prevent an old
global NuGet cache entry from masquerading as current evidence. After it
passes, run the versioned published output below
`target/asset-viewer/sample-publish` or
restore the project from the generated local feed with the version reported by
the verifier.

For local interaction, verify and serve the package-only published sample with:

```powershell
& products/tokimu-asset-viewer/samples/serve-sample.ps1
```

The script prints the ordinary sample URL and a deterministic `?witness=1`
URL. Witness mode loads the bundled complete SVG and partial GLB, captures both
as bounded PNGs, applies and observes a hotspot, and proves that a rejected GLB
successor leaves the committed Box authoritative. It reports `complete` or
`failed` in the page, but that page-owned result is not terminal conformance by
itself. Run the printed `hello-browser-terminal-observer` command from another
terminal to retain the external terminal outcome required by ADR-0017.

To generate a self-contained source-plus-package handoff archive:

```powershell
& products/tokimu-asset-viewer/samples/build-handoff.ps1
```

The archive pins the exact verified NuGet candidate through a generated
`Directory.Build.props` and excludes `bin`, `obj`, corpus paths, and protected
CGM files.

For a handoff outside this repository, replace the restore source with the
directory or registry containing `Tokimu.AssetViewer.Blazor`. The sample's
package version can be overridden with
`-p:TokimuAssetViewerPackageVersion=<version>`.

The current picker accepts one self-contained file. Dependency sets, streaming
progress, cancellation, requested exact-size capture, and opacity controls are
not claimed by this sample yet. The catalog intentionally models the boundary
of a CAD database consumer without selecting a database, persistence schema, or
server-side source parser.

See [INTEGRATION.md](INTEGRATION.md) for package usage, hosting/base-path,
WebGPU, CSP, result-status, deployment, and troubleshooting guidance.
Applications with an existing frontend build can also use the optional
[TypeScript authoring example](Authoring/README.md) with the declaration shipped
by the same NuGet package. The C# sample does not require TypeScript tooling.
