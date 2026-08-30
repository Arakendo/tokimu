# Asset Viewer MVP 4 Browser Current-Canvas Capture Experiment

| Field | Result |
| --- | --- |
| Review | AR-0037 |
| Authority | Corpus-private fixed-current-viewport experiment |
| Browser run | `35872-1788043984916702600` |
| Terminal outcome | `completed` |
| Package API | Provisional fixed-current-viewport transaction admitted |
| Server/headless claim | None |

The experiment encoded the already-presented, caller-mounted WebGPU canvas
through the browser PNG encoder. It did not add a package method, renderer
readback operation, second render target, or requested-size resampling path.

## Results

| Observation | SVG | GLB |
| --- | ---: | ---: |
| Content revision | 3 | 15 |
| Presentation status | complete | partial |
| Backing dimensions | 998x360 | 998x360 |
| Pixels | 359,280 | 359,280 |
| Encoded bytes | 7,169 | 7,701 |
| Decoded background RGBA | `[245,247,250,255]` | `[6,9,13,255]` |
| Decoded alpha range | 255-255 | 255-255 |
| Pixels different from background | 5,899 | 8,944 |
| Encoded fingerprint | `8487ea31` | `24c2a037` |

Both results had the PNG signature `89504e470d0a1a0a`, decoded to the exact
canvas dimensions, stayed below the 16,777,216-pixel and 33,554,432-byte
experimental ceilings, and retained their committed camera observations.

The GLB result retained `presentationStatus=partial` and the target-scoped
`glb-material-presentation-deferred` warning. The experiment therefore did not
launder an incomplete viewport into a complete thumbnail.

## Controls

- capture from an unavailable session rejected before browser encoding;
- a malformed SVG successor rejected without changing the current manifest;
- recapturing afterward retained revision `3` and fingerprint `8487ea31`;
- asynchronous encoding did not change the manifest, warnings, or camera; and
- external observer run `35872-1788043984916702600` closed as `completed`.

## Limits

- Browser encoding cancellation is not supported by this experiment.
- Physical GPU completion and reclamation are unobserved.
- Output is opaque because the current presented backgrounds are opaque; this
  does not select transparent capture semantics.
- Requested output dimensions, resampling, dedicated re-render, TypeScript and
  C# result DTOs, NuGet admission, and application caching remain unselected.
- Canvas/browser output is not asserted to be pixel-identical across GPUs or
  browsers.

## Package Promotion Evidence

The accepted product adapter exposes one TypeScript Blob result and one bounded
byte result for Blazor/C#. Both carry the same capture observation. Live package
Blob run `16972-1788044944918764400` repeated the complete SVG and partial GLB
cases. Clean NuGet-only Blazor run `51420-1788045068677628000` then received:

- complete SVG: revision `1`, `1150x495`, 10,446 PNG bytes; and
- partial GLB: revision `2`, 15,683 PNG bytes, with
  `glb-material-presentation-deferred` retained.

The consumer has no product project reference. Its pinned Khronos Box bytes are
an attributed consumer-owned witness and are not included in the NuGet package.
The earlier run `37324-1788044851543783700` is retained as a structured
importer-stage failure: the first authored SVG omitted the importer-required
`viewBox`; fixing that fixture did not alter capture semantics.

## Maximum-Bounds Thumbnail Experiment

AR-0037 Cycle 4 separately tested aspect-preserving downscale-only maximum
bounds. Edge/WebGPU run `39364-1788046522929002600` completed with:

| Observation | SVG | GLB |
| --- | ---: | ---: |
| Source capture | 998x360 | 998x360 |
| Maximum bounds | 320x200 | 320x200 |
| Result | 320x115 | 320x115 |
| Encoded bytes | 1,689 | 1,970 |
| Decoded alpha range | 255-255 | 255-255 |
| Live canvas mutated | no | no |

The experiment uses browser 2D-canvas default resampling and `contain` without
bars. It neither stretches nor crops content, adds no bar/background policy,
does not upscale, and does not resize or re-render the live viewport.

## Maximum-Bounds Package Confirmation

The first package implementation directly drew the live WebGPU canvas into a
smaller 2D canvas. Edge run `49460-1788047333572567100` completed, but both
outputs were transparent (`alpha 0-0`) and identically 1,280 bytes. This is
retained as a falsified implementation mechanism, not successful capture
evidence.

The package was corrected to encode the committed viewport first and then
decode/downscale that snapshot. Externally observed Edge run
`45788-1788047433869396600` completed with:

| Observation | SVG | GLB |
| --- | ---: | ---: |
| Source capture | 998x360 | 998x360 |
| Maximum bounds | 320x200 | 320x200 |
| Package result | 320x115 | 320x115 |
| Encoded bytes | 2,034 | 2,433 |
| Decoded alpha range | 255-255 | 255-255 |
| Live canvas mutated | no | no |

The package result retains source and output dimensions, the committed camera,
revision, completeness, and warnings. The GLB result remained partial with its
plain-language deferred-material warning. AR-0037 accepts this narrow package
extension; exact dimensions and all crop/padding/background policies remain
unadmitted.

Clean NuGet-only Blazor consumer run `32168-1788047679883547200` also completed
externally. Its C# component supplied `AssetViewerPngCaptureOptions(MaxWidth:
320, MaxHeight: 200)` for complete SVG and partial GLB captures and rejected any
result exceeding either maximum. The consumer has no product project reference.

## Application-Owned Thumbnail Grid

Clean NuGet-only Blazor run `49476-1788048053172497100` retained those returned
PNG bytes in a consumer-owned cache bounded to eight entries and 4 MiB. The
application assigned its own record keys, exposed PNG-only HTTP endpoints, and
rendered a two-card hover/focus grid. The browser fetched both endpoints with
HTTP 200 (`1,599`-byte SVG and `3,677`-byte GLB), decoded both images, and found
the GLB `partial` badge before the external observer reported `completed`.

Cache hits did not call the viewer again, re-send source bytes, or parse SVG or
GLB on the server. Tokimu owns the capture observation; the consumer owns cache
keys, copies, byte/entry ceilings, eviction order, endpoint URLs, and UI policy.
The cache keys are application record IDs and are not Tokimu target or durable
asset identities.
