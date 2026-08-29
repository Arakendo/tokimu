# Asset Viewer MVP 3 Bounded Console Evidence

## Scope

This slice adds a package-owned DOM/Blazor console projection over the existing
Asset Viewer session. It does not give the console renderer, importer, source
grammar, filesystem, JavaScript-evaluation, or shell authority.

The bounded vocabulary includes `HELP`, `CLEAR`, `STATUS`, `FORMATS`, `ITEMS`,
`ITEM`, `SELECTION`, `CAMERA`, `DIAGNOSTICS`, `FIT`, `RESET`, `SELECT`, `SHOW`,
and `HIDE`. View and presentation commands call the same typed session
operations exposed to TypeScript and C#. Unknown commands and unsupported
target-specific fit requests reject explicitly and remain visible in the
transcript.

## Bounds

- command input: 1,024 UTF-16 code units;
- one output line: 4,096 code units;
- transcript: 200 lines and 32,768 code units;
- command history: 64 entries;
- attributed diagnostic history: 128 entries;
- transcript owns independent vertical scrolling; and
- the transcript is returned as ordinary copyable text.

These are product-adapter bounds, not general Tokimu console semantics.

## Evidence

- 19 browser-session tests pass, including `ITEMS`/manifest agreement, typed
  view and presentation routing, unknown-command rejection, and open/close;
- the Blazor component builds with typed console open, close, toggle, execute,
  and transcript operations; and
- Edge/WebGPU run `32444-1788031087062537100` completed through the external
  terminal observer with reason `asset-viewer-mvp3-live-bounded-console-witness`.
- package-only Edge/WebGPU run `38092-1788031592900471900` completed through
  the external terminal observer with reason
  `asset-viewer-package-non-root-host-with-bounded-console`.
- Edge/WebGPU run `48712-1788031886833067100` completed after the read-only
  `CAMERA` refinement, observing finite current 2D and 3D view profiles and a
  3D reset transition.

The live witness opened the console, compared `ITEMS` with all four SVG
manifest targets, resolved `ITEM` and `SELECTION`, selected through the ordinary
presentation operation, typed and submitted `STATUS` through the input element,
forced transcript and history eviction, retained an unknown-command diagnostic,
observed the partial GLB warning through an attributed preparation diagnostic,
and closed the console.

A follow-on input refinement adds wheel zoom, 2D middle-drag pan, 3D
middle-drag orbit, and Shift+middle-drag 3D pan. Ctrl, Meta, and Alt modified
wheel/drag gestures remain browser-owned. Pointer release after middle-drag
does not invoke picking.

The package-only witness restored a uniquely versioned local NuGet candidate,
published a consumer with no product project reference, served it below
`/tokimu-asset-viewer/`, and exercised the NuGet-provided Blazor component API.
The component opened the console, executed `HELP` and `STATUS`, and read the
resulting transcript before terminal success. The consumer declares
console-only logging; it does not require authority to write the Windows Event
Log.

`CAMERA` and the matching TypeScript/C# observation now report the current
product-owned view profile: content revision, mode, center, and the applicable
2D zoom or 3D distance/yaw/pitch values. The observation explicitly excludes
provider camera handles and adds no camera mutation authority.

## Remaining Gate

Target-specific fit, interop/host diagnostic injection, and richer diagnostic
source integration remain open. Unsupported parts reject rather than
fabricating observations. No stable general console abstraction is admitted by
this slice.
