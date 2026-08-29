# Asset Viewer MVP 4 Browser Current-Canvas Capture Experiment

| Field | Result |
| --- | --- |
| Review | AR-0037 |
| Authority | Corpus-private fixed-current-viewport experiment |
| Browser run | `35872-1788043984916702600` |
| Terminal outcome | `completed` |
| Package API | Not admitted |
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

