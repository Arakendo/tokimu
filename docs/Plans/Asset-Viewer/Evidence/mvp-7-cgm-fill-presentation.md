# Asset Viewer MVP 7 CGM Fill Presentation Evidence

| Field | Result |
| --- | --- |
| Status | Complete for three bounded CGM fill profiles |
| Architectural authority | AR-0034 Cycle 25 |
| Product authority | Incubating Asset Viewer adapter; not a general CGM renderer |
| Provider | Browser WebGPU through the ordinary resource-set session |
| Capture claim | None; browser PNG capture is not implemented |

## Demonstrated Profiles

| Fixture | Accepted source profile | Result | Manifest targets | Warning |
| --- | --- | --- | ---: | --- |
| `INTSTL01.cgm` | explicit solid fill, resolved colour, hidden edge, no clip | complete | 3 | none |
| `COLVAL01.cgm` | explicit solid fill and colour, visible edge retained but omitted | partial | 6 | `cgm-visible-edges-not-shown` |
| `COLTAB01.cgm` | explicit solid fill, palette-resolved colour, unresolved edge, no clip | partial | 2 | `cgm-edge-appearance-unresolved` |

The Rust/WASM adapter accepts only these named, structurally validated source
profiles. It reuses CGM corpus decoding/lowering and generic nonzero-fill
tessellation. TypeScript receives the provisional manifest and attributed
warnings; it does not interpret CGM records, defaults, bundles, palettes, or
clipping rules.

Each partial result keeps per-target structured warnings in the manifest. The
visible panel presents the same plain-language limitation once even when
several targets carry it. The embedded console's `STATUS` result is checked
against the committed manifest. Existing scoped commands and ordinary viewer
controls remain in use.

## Terminal-Observed Browser Evidence

The following Edge runs were observed outside the page and classified as
`completed`:

- `INTSTL01`: `12796-1788037399328916600`
- `COLVAL01`: `42796-1788038554696912900`
- `COLTAB01`: `34524-1788038273811847600`
- single-viewer SVG/CGM/FBX-warning/GLB sequence plus 27 logical replacements:
  `42640-1788038014490105500`
- `COLVAL01` controls/resize/malformed/oversized/unload/reload/disposal lifecycle:
  `48192-1788039759216693700`

The mixed run retained the exact complete/partial status and warning codes for
all three CGM files while also exercising last-known-good replacement behavior.
Its physical GPU reclamation behavior remains unobserved.

The lifecycle run keeps the accepted partial result authoritative while it:

- applies pan, zoom, fit, and reset without changing the manifest;
- resizes the CSS host and verifies the canvas backing size against the current
  device-pixel ratio;
- rejects malformed bytes and a 16 MiB-plus-one-byte source at the CGM decoder
  boundary without changing the last-known-good content or manifest;
- commits an empty resource set on unload, then reloads the same source into a
  newer content revision; and
- disposes the session and removes its owned canvas.

One isolated `COLVAL01` attempt, `48184-1788038159531327100`, stopped
heartbeating while Edge remained live and was classified as an unresolved
disappearance. The source was still readable, and an identical retry
completed. Under ADR-0017 this event remains a failed observation with no
guessed physical cause; it is not rewritten as a successful run.

## Ordinary Harness Findings

Three harness defects were found and corrected:

- warning conformance now checks the warning element's visibility rather than
  merely its existence;
- replacement pressure yields at visibility-independent task boundaries rather
  than relying on foreground-only animation frames;
- the full evidence object remains available in page memory, while the visible
  report is bounded so browser layout is not overwhelmed by diagnostic JSON.

These changes do not alter CGM interpretation or presentation authority.

## Deliberate Exclusions

- edge realization;
- clipped primitives and open-path clipping;
- missing or unresolved fill colours;
- CGM defaults, bundles, and defaults-replacement execution;
- raster/cell-array, text, marker, interaction, and animation presentation;
- a general CGM mesh pipeline;
- PNG capture or thumbnail metadata conformance.

Any future PNG capture must carry the same committed completeness status and
warning metadata rather than silently promoting a partial view to complete.
