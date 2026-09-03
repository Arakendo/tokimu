# Hello Material Factors Web

Browser/WASM counterpart to `hello-material-factors`. It stages the same five
procedural opaque factor cases and fixed directional light through Tokimu's
browser WGPU backend. A terminal DOM state and observation text let an external
browser observer distinguish complete from failed execution under ADR-0017.

The feature and semantic limits from AR-0040 Alternative C remain in force.

Build the ignored browser artifacts from a clean checkout with:

```powershell
& corpus/campaigns/textured-presentation/hello-material-factors-web/build-web.ps1
```

Then serve `web/` with `web/serve.ps1`. A conforming external observer must
wait for the document element's `data-state` to become `complete` or `failed`
and retain the `#status` observation. Building the module alone is not browser
provider evidence and does not satisfy ADR-0017 terminal-outcome closure.
