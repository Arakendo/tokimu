# Asset Viewer MVP 3 Bounded Console Evidence

## Scope

This slice adds a package-owned DOM/Blazor console projection over the existing
Asset Viewer session. It does not give the console renderer, importer, source
grammar, filesystem, JavaScript-evaluation, or shell authority.

The initial vocabulary is intentionally incomplete: `HELP`, `CLEAR`, `STATUS`,
`ITEMS`, `FIT`, `RESET`, `SELECT`, `SHOW`, and `HIDE`. View and presentation
commands call the same typed session operations exposed to TypeScript and C#.
Unknown commands reject explicitly and remain visible in the transcript.

## Bounds

- command input: 1,024 UTF-16 code units;
- one output line: 4,096 code units;
- transcript: 200 lines and 32,768 code units;
- transcript owns independent vertical scrolling; and
- the transcript is returned as ordinary copyable text.

These are product-adapter bounds, not general Tokimu console semantics.

## Evidence

- 17 browser-session tests pass, including `ITEMS`/manifest agreement, typed
  view and presentation routing, unknown-command rejection, and open/close;
- the Blazor component builds with typed console open, close, toggle, execute,
  and transcript operations; and
- Edge/WebGPU run `40240-1788028894131681100` completed through the external
  terminal observer with reason `asset-viewer-mvp3-live-bounded-console-witness`.

The live witness opened the console, compared `ITEMS` with all four SVG
manifest targets, selected through the ordinary presentation operation, typed
and submitted `STATUS` through the input element, forced transcript eviction
past 200 lines, retained an unknown-command diagnostic, and closed the console.

A follow-on input refinement adds wheel zoom, 2D middle-drag pan, 3D
middle-drag orbit, and Shift+middle-drag 3D pan. Ctrl, Meta, and Alt modified
wheel/drag gestures remain browser-owned. Pointer release after middle-drag
does not invoke picking.

## Remaining Gate

The complete planned vocabulary (`FORMATS`, `ITEM`, `SELECTION`, `CAMERA`, and
attributed/filterable `DIAGNOSTICS`), bounded command history, truncation
diagnostics, and package-consumer live confirmation remain open. No stable
general console abstraction is admitted by this slice.
