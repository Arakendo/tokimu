# Optional TypeScript Authoring

[`asset-viewer-authoring.ts`](asset-viewer-authoring.ts) shows direct browser
module use for applications that already have a TypeScript build. The Blazor
sample does not execute or require this file.

Compile the example against the `tokimu-asset-viewer.js` and
`tokimu-asset-viewer.d.ts` pair from the same NuGet package. The declaration is
published at:

```text
wwwroot/_content/Tokimu.AssetViewer.Blazor/tokimu-asset-viewer.d.ts
```

Copy both files into the example's module-resolution input or map
`./tokimu-asset-viewer.js` to that version-matched pair in the host's frontend
build. Do not resolve the JavaScript from one package version and declarations
from another.

The example deliberately surfaces manifest warnings and treats item IDs as
session/revision-scoped inspection identities. It does not interpret source
formats or claim durable asset identity.
