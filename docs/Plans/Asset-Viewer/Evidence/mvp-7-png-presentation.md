# Asset Viewer MVP 7 PNG Presentation Evidence

| Field | Result |
| --- | --- |
| Status | Complete for bounded targetless PNG presentation and lifecycle |
| Decode authority | `raster-image-corpus` bounded PNG decoder |
| Product authority | Incubating Asset Viewer image adapter |
| Provider | Browser WebGPU through the ordinary texture/resource-set path |
| Manifest disposition | Complete targetless image presentation |

The PNG adapter decodes bytes in Rust, uploads top-down RGBA8 pixels, and fits
the image into the current 2D view while preserving aspect ratio. A raster
image does not acquire invented vector, mesh, or durable image-part identity:
the committed manifest has no targets, and picking and per-part overrides stay
unavailable.

Each committed PNG load observation reports the decoder-owned source alpha
mode (`opaque`, `straight`, or `unspecified`) and the exact dark RGB preview
background (`rgb(0.025,0.035,0.05)`). These are presentation diagnostics, not
new durable manifest fields and not a promise about future PNG-capture
background policy.

Fresh isolated Edge/WebGPU runs exercised that diagnostic contract for all
three selected witnesses. Each completed with `source-alpha=opaque` and the
same explicit preview background:

- `WebCGM_Event.png`: `51776-1788043480835498500`;
- `interact-pick-BE-01.png`: `47360-1788043494199904600`; and
- `xcf-styles.png`: `43016-1788043498783419000`.

## Browser Evidence

Three isolated Edge runs completed for redistribution-permitted witnesses:

- `WebCGM_Event.png`: `41888-1788034061166326600`;
- `interact-pick-BE-01.png`: `3324-1788034077321147500`; and
- `xcf-styles.png`: `27408-1788034081763051500`.

Fresh off-screen session run `3840-1788041228266427000` additionally proved:

- pan, zoom, fit, and reset do not change the committed manifest;
- the canvas backing width follows a CSS/DPI resize from `480` to `640` device
  pixels;
- malformed bytes reject at the attributed PNG decoder boundary;
- a 64 MiB-plus-one-byte candidate rejects at the source-byte ceiling;
- both rejected candidates preserve the last-known-good image and manifest;
- unload commits an empty unavailable manifest;
- reload commits the same targetless image at successor revision `3`; and
- disposal reports `disposed` and removes the session-owned canvas.

The same terminal record also completed the mixed SVG, GLB, CGM, FBX, and PNG
viewer sequence and retained exactly one user-facing viewer canvas. Physical
GPU reclamation remains unobserved.

Terminal-observer run `14856-1788041353254922600` closed the remaining mixed-
session attribution gap. It presented all three PNG witnesses as complete,
targetless images, then explicitly committed FBX to PNG and PNG to GLB in the
same primary viewer. The run completed after 42 load attempts, 37 commits, 5
injected failures, and 2 unloads; retired target checks and last-known-good
failure checks remained active.

## Validation And Limits

- release WASM binding generation passed;
- isolated browser alpha/background assertions passed for all three selected
  PNG witnesses;
- browser session lifecycle tests passed (`22` tests);
- package-level and workspace validation were green for the preceding format
  slice, and this PNG continuation changes only browser evidence;
- strict WASM Clippy remains blocked by the previously recorded WGPU `Arc`
  warnings outside this adapter.

Visual maintainer acceptance remains open. Source alpha and the current preview
background are explicit in the load observation; typed capture metadata remains
unavailable because PNG capture has not been implemented.

The first isolated alpha/background browser attempt,
`38788-1788043445075565500`, closed as a structured harness failure because the
page treated the load observation string as a wrapper object. The assertion was
corrected without changing product behavior; this run is not presentation
conformance evidence.
