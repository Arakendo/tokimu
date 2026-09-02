# Embeddable WASM CAD Asset Viewer And Blazor Consumer

## Status

| Field | Value |
| --- | --- |
| Status | Maintainer-parked 2026-09-02; reopen only on explicit maintainer request; completed evidence and unclosed gates are retained |
| Opened | 2026-08-29 |
| Consumer | Sustained ASP.NET / Blazor CAD database and asset-inspection application |
| Delivery target | NuGet-packaged Blazor integration plus a handoff-ready sample consumer |
| Product home | `products/tokimu-asset-viewer` |
| Black-box evidence home | `corpus/consumers/tokimu-asset-viewer-conformance` |
| Existing starting point | `corpus/consumers/aspnet-wasm-asset-workbench` |
| Consumer tier | Tier 2 while importer and model boundaries remain incubating; Tier 1 is a later admission target |
| Related plans | `consumer-corpora.md`, `typescript-shader-material-presentation-control.md`, `tokimu-console-command-window-corpus.md`, `vrml97-importer-corpus.md`, `step-importer-corpus.md`, `s1000d-cgm-gap-closure.md` |
| Related reviews | AR-0011, AR-0036, AR-0038 |
| Related decisions | ADR-0003, ADR-0004, ADR-0005, ADR-0012, ADR-0013, ADR-0017, ADR-0018, ADR-0019 |

No further MVP or refinement is authorized merely because a checklist item is
open. When the maintainer asks to resume this product, reassess the retained
working state and explicitly select the next bounded slice. In particular, the
current 32,768-point CGM viewer ceiling must not be widened without its planned
resource-pressure evidence.

## Purpose

Build and validate an embeddable Tokimu viewer that an ASP.NET or Blazor
application can place inside an ordinary page, feed with supported local asset
bytes, inspect through a typed API, and use for both interactive viewing and
browser-rendered PNG thumbnail generation.

The motivating application is a CAD-oriented database UI:

- a database record can show a small thumbnail on hover or in a result grid;
- clicking the record opens an interactive two-dimensional vector or
  three-dimensional mesh view;
- application code can enumerate addressable items and identify them without
  parsing the source format;
- application code can select, highlight, recolor, hide, or apply bounded
  opacity to an addressable item without mutating imported source truth;
- users can pan, zoom, orbit where appropriate, fit the view, and reset it;
- a scrollable embedded console exposes commands, diagnostics, importer state,
  available items, and current presentation state; and
- TypeScript and C# callers receive the same versioned observations rather
  than maintaining competing semantic models.

The final evidence must include:

1. a locally packable NuGet package containing the Blazor integration and its
   version-matched browser assets;
2. a clean ASP.NET / Blazor sample that consumes that package rather than
   repository-private source projects; and
3. source suitable for handing to an integrator as the supported composition
   example.

This plan is not permission to call every current importer, rendering
mechanism, or corpus-local schema a stable product API. Each later MVP has an
explicit start gate so missing engine work is identified before the consumer
quietly invents it.

This is also not a disposable demonstration that stops exerting pressure after
the first NuGet package builds. It is an actual Tokimu consumer and one of the
reasons Tokimu exists. The viewer, sample, support matrix, and regression
evidence are expected to evolve continuously as Tokimu admits more import,
preparation, presentation, diagnostics, and hosting capability. Repository
ownership does not make its findings less real; it does mean that claims of
independent external adoption remain separate.

## Repository Placement And Lifecycle

The maintained viewer is a first-party Tokimu product, not a corpus entry.
Its primary source and delivery assets live under:

```text
products/
  tokimu-asset-viewer/
    README.md
    src/
      Tokimu.AssetViewer.Blazor/     # Razor Class Library and NuGet package
      tokimu-asset-viewer-wasm/      # Rust/WASM viewer adapter
      client/                        # ES module and TypeScript declarations
    samples/
      Tokimu.AssetViewer.Blazor.Sample/
    tests/
      packaging/
      browser/
      integration/
```

The directories beneath `src`, `samples`, and `tests` are the intended MVP
destinations, not permission to scaffold all implementation before its start
gate. Product code may continue growing after the initial composition claim is
proved because supported delivery and maintenance are part of its purpose.

Black-box conformance remains corpus evidence:

```text
corpus/
  consumers/
    tokimu-asset-viewer-conformance/
```

That consumer must exercise a built NuGet package and published browser assets
without project references, private Rust modules, renderer reach-through, or
repo-relative runtime dependencies. It may own fixtures, host configuration,
external terminal observation, expected reports, and package-consumer tests.
It must stop growing when those conformance claims are proven; new product
features receive bounded additions only when they change a package claim.

The existing `corpus/consumers/aspnet-wasm-asset-workbench` remains the
incubating implementation and behavioral control while MVP 0 identifies what
can move. It is not renamed into the product wholesale. Evidence-only code,
fixtures, and privileged workspace composition stay in corpus; reviewed
delivery code moves into the product deliberately.

A prerelease product build may consume specifically declared incubating
adapters while this plan remains Tier 2. Such a dependency must be visible in
package status and prevents stable Tier 1 admission. Engine or product crates
must never depend on corpus fixtures, expected outputs, or test harnesses.

The controlling plan and its future studies/evidence live under
`docs/Plans/Asset-Viewer/`. This is a sustained campaign from its opening, not
a standalone plan awaiting proof that sustained work exists.

## Primary Composition Claim

```text
ASP.NET / Blazor application state
        |
        | C# component/service API or typed TypeScript API
        v
NuGet-delivered Blazor + JavaScript integration adapter
        |
        | names, bounded bytes, commands, and versioned observations
        v
Tokimu Rust/WASM viewer session
        |
        +--> source-format adapters
        +--> provider-neutral prepared vector / mesh presentation
        +--> provider-neutral diagnostics and presentation targets
        v
browser WebGPU/canvas presentation
        |
        +--> interactive viewport in a host-owned element
        +--> bounded PNG capture returned to the host
```

The ASP.NET host owns application records, authorization, persistence,
thumbnail caching, and page composition. Tokimu owns import interpretation,
prepared presentation meaning, target identity within its declared scope,
presentation commands, and diagnostics. Browser and WGPU mechanisms own pixels
and GPU resources but do not redefine imported or application meaning.

## Existing Evidence To Reuse

This plan starts from existing corpus evidence rather than a new viewer stack.

The ASP.NET WASM asset workbench already demonstrates:

- an ASP.NET 10 host with a TypeScript browser shell and Rust/WASM adapter;
- local byte intake without uploading source files to ASP.NET;
- bounded SVG, CGM, glTF/GLB, FBX, archive, and raster inspection;
- provider-neutral SVG/CGM contour previews;
- interactive static GLB and FBX triangle previews;
- orbit, wheel zoom, and view reset;
- provider-neutral presentation target enumeration;
- tint, opacity, visibility, reset, and higher-priority hotspot intent; and
- explicit unsupported and malformed-input diagnostics.

Other accepted or active evidence includes:

- ADR-0018 resource-set replacement for repeated asset/session replacement;
- ADR-0019 fixed-descriptor texture-content replacement for a rendered browser
  console or other stable raster resource;
- the Doom browser console's ordinary Tokimu presentation path;
- the console command-window corpus's bounded transcript, scrolling, prompt,
  and observation ownership work; and
- browser terminal observation under ADR-0017.

The current workbench is still a repository-owned Tier 2 corpus application.
It is not a reusable package, does not provide a stable C# component API, does
not prove multi-instance embedding, and does not yet return rendered PNG bytes
to .NET.

## Safe Attempt-To-View Policy

The viewer should try to present a recognized input whenever Tokimu can produce
a finite, safe, and honestly attributed partial result. A lowering limitation
is not automatically a reason to show a blank viewport.

```text
recognized source bytes
        |
        v
bounded inspect and semantic resolution
        |
        v
attempt the best currently admitted preparation profile
        |
        +-- complete lowering --> present normally
        |
        +-- safe partial lowering --> present available geometry/image
        |                            + persistent warning
        |                            + structured omitted/deferred facts
        |
        +-- no honest safe lowering --> retain inspection/manifest
                                       + explicit preview-unavailable outcome
```

A partial preview must never masquerade as complete source fidelity. When a
source construct, picture, primitive, material, colour stream, clip operation,
animation, topology fact, or dependency cannot be lowered:

- the viewport displays a visible warning badge or panel while the partial
  result is shown;
- the manifest reports `complete`, `partial`, or `unavailable` presentation
  status and uses explicitly source- or target-scoped warnings; target-scoped
  warnings require a current target ID while source-scoped warnings omit it;
- diagnostics name the source owner, import/preparation stage, reason, and
  omitted or substituted meaning;
- the PNG capture result carries the same warning/status metadata so the .NET
  application can badge or reject a thumbnail; and
- the host may choose a policy such as allow, warn, or require-complete without
  redefining Tokimu's semantic assessment.

The viewer must refuse presentation when a partial result would be unsafe,
unbounded, structurally invalid, or materially misleading. It must not invent
geometry, browser-native source parsing, default materials, topology, or
silently substituted semantics merely to produce pixels.

This distinction applies to raster images, two-dimensional vectors, and
three-dimensional geometry. “Attempt to view” means exercise Tokimu's best
authorized path and report its fidelity; it does not mean every recognized
file is guaranteed a preview.

## Vocabulary And Ownership

### Viewer session

A browser-resident Tokimu session associated with one host element and one
current imported presentation. It owns browser/WASM/provider resources and has
an explicit asynchronous disposal operation. A page may own more than one
session.

### Source input

A bounded primary file plus zero or more explicitly named dependencies. A
source input is not a host path, database record, URL fetch permission, or
persistent asset identity.

### Viewer manifest

A versioned observation describing what the current viewer session can
address. The first manifest may include:

- source format and importer/version/provenance observations;
- session and content revision;
- addressable presentation target ID, kind, optional source name, hierarchy
  path when legitimately known, bounds, and capabilities;
- available two-dimensional pictures/pages or three-dimensional views when the
  importer has established them;
- active diagnostics and unsupported/deferred facts;
- presentation completeness (`complete`, `partial`, or `unavailable`) plus
  source- or target-scoped lowering warnings; and
- supported operations for each target and for the viewer as a whole.

The first manifest is a consumer observation, not a canonical Tokimu model or
`.tasset` schema. Until AR-0011 selects broader asset identity, target IDs are
promised only for the scope explicitly demonstrated by their producer. The
host must use its own database identity for persistent records.

### Presentation target

The existing provider-neutral target identity used for a vector record, mesh
primitive, imported node, or renderable. Source names are inspection metadata,
not authoritative keys, because they may be absent or duplicated.

### Presentation override

Bounded application, selection, hover, warning, or hotspot intent resolved by
Tokimu without mutating imported material/source facts. Supported effects must
be reported as capabilities; a caller must not assume all target kinds support
all effects.

### PNG capture

A browser-rendered image of a requested viewport, size, background, camera, and
presentation state. It is not automatically a deterministic source conversion
or a server-side/headless renderer result.

### Console

A bounded command and observation session presented inside the viewer. The
console may use DOM/Blazor elements as its host projection, but command meaning,
diagnostics, history bounds, and item observations remain Tokimu-owned. It must
not become an operating-system shell or accept arbitrary JavaScript/WGSL.

## Delivery Shape Under Study

The working package name is **`Tokimu.AssetViewer.Blazor`**. The name and final
namespace remain provisional until the package corpus proves them.

The leading delivery shape is one Razor Class Library NuGet package containing:

- a Blazor component and C# service/facade;
- versioned C# DTOs for requests and observations;
- an ES module, `.d.ts` declarations, Rust/WASM module, and required static web
  assets exposed through Razor Class Library static-web-asset conventions;
- a runtime protocol/version handshake between the C# wrapper, JavaScript
  adapter, and WASM module; and
- package metadata, license notices, README, and reproducible build inputs.

This does not yet admit a separate npm package. A paired npm package should be
created only if an independent non-Blazor TypeScript consumer demonstrates
that NuGet-contained ES modules and declarations are an inadequate authoring
surface.

The package must not contain corpus fixtures, proprietary CAD data, WAD files,
machine-specific paths, a Rust toolchain, or build-time access to the Tokimu
source checkout.

## Provisional Consumer API Shape

The first implementation should keep these names provisional and corpus-local
until MVP 4 selects the public package surface.

### Blazor component

```razor
<TokimuAssetViewer @ref="viewer"
                   Class="asset-viewer"
                   Options="viewerOptions"
                   OnReady="OnReady"
                   OnSelectionChanged="OnSelectionChanged"
                   OnDiagnostic="OnDiagnostic" />
```

The component owns one browser host element, resize observation, focus and
pointer routing, and disposal. It does not own the application database record
or source asset bytes after the viewer session has accepted them.

### C# operations

The provisional service/component reference should be pressure-tested around:

```text
LoadAsync(primary, dependencies, loadOptions, cancellationToken)
UnloadAsync()
GetManifestAsync()
GetStateAsync()
SetTargetPresentationAsync(targetId, presentationPatch)
ClearTargetPresentationAsync(targetId, layer)
SelectAsync(targetId)
FitAllAsync()
FitTargetsAsync(targetIds)
SetViewAsync(viewRequest)
CapturePngAsync(captureOptions)
ExecuteConsoleCommandAsync(command)
OpenConsoleAsync() / CloseConsoleAsync()
DisposeAsync()
```

The exact .NET byte/stream types must be selected through real Blazor Web App
and Blazor WebAssembly consumers. Large files and PNGs must not be base64 JSON
by default. All byte transfers require explicit ceilings, cancellation, and
diagnostics.

### TypeScript operations

The ES module should offer the same semantic session through typed authoring
helpers:

```ts
const viewer = await createTokimuAssetViewer(host, options);
await viewer.load({ primary, dependencies });
const manifest = await viewer.getManifest();
await viewer.setTargetPresentation(targetId, {
  layer: "hotspot",
  tint: "#ff9d2e",
  opacityMultiplier: 0.45,
  emphasis: "hotspot"
});
const png = await viewer.capturePng({ maxWidth: 320, maxHeight: 200 });
await viewer.dispose();
```

TypeScript constructs bounded intent and displays observations. It must not
parse SVG, CGM, glTF/GLB, FBX, VRML, STEP, archive, or shader source to complete
Tokimu behavior.

## Interaction Profile

### Required first controls

- load/reload and clear;
- pan and zoom for two-dimensional sources;
- orbit, pan, zoom/dolly, and fit for three-dimensional sources;
- reset and canonical front/top/right/isometric views where the source has a
  meaningful three-dimensional frame;
- select by pointer and by manifest entry;
- fit selected, show/hide, isolate/restore, tint, hotspot, and clear override;
- bounded opacity only where the presentation capability reports support;
- PNG capture at thumbnail and viewport sizes;
- console open/close, focus, command submission, history, clear, and scroll;
  and
- accessible toolbar labels and keyboard alternatives.

Pointer capture, touch behavior, high-DPI resize, focus transfer, and host page
scrolling must be tested explicitly. Browser-reserved shortcuts such as
`Ctrl+W` must not be assigned to ordinary viewer movement. Platform-specific
binding conflicts are conformance failures, not user error.

### Deferred CAD controls

The following are useful but do not belong in the first contract without
independent evidence:

- section planes or clipping boxes;
- explode views and assembly constraints;
- measurement, snapping, annotation, markup, or editing;
- orthographic/perspective policy beyond the bounded view controls;
- animation or simulation playback;
- hidden-line, CAD edge, or technical-illustration rendering;
- arbitrary user shaders;
- persistent selection sets; and
- server-side conversion queues.

## Diagnostics And Console Profile

The first console command vocabulary should remain bounded and inspectable:

```text
HELP
STATUS
FORMATS
ITEMS [filter]
ITEM <target-id>
SELECTION
CAMERA
DIAGNOSTICS [filter]
FIT [ALL|SELECTED|<target-id>]
CLEAR
```

Commands that change presentation must route through the same typed operations
as C# and TypeScript callers. The console must not acquire privileged renderer
or importer access.

The console needs:

- a bounded transcript with independent vertical scrolling;
- visible current prompt, focus, and command outcome;
- bounded history and output truncation diagnostics;
- copyable structured observations;
- severity/source/stage filtering;
- stable item IDs in `ITEMS` output; and
- external terminal-outcome evidence for automated browser runs.

The initial package may reuse a consumer-local browser projection over the
existing command/observation semantics. Official Observation Shell or console
provider admission remains governed by its existing reviews and plans.

## Format Readiness Matrix

The package must publish a generated capability matrix. “Accepted bytes” and
“interactive preview” are separate claims.

| Format | Current evidence | Initial package disposition |
| --- | --- | --- |
| SVG | bounded lowering and contour preview | eligible for first 2D profile |
| CGM | bounded inspection and admitted contour lowering | eligible only for demonstrated pictures/elements; unsupported semantics remain visible |
| GLB | bounded structural decode and static triangle preview | eligible for first 3D profile |
| glTF + sidecars | bounded transient dependency resolution | eligible after package input/dependency transfer passes |
| FBX | bounded record inspection and static geometry lowering | Tier 2 preview while corpus adapter remains incubating |
| PNG/JPEG/BMP | bounded decode observation | image-view profile may be included; it does not prove vector/mesh preparation |
| VRML97 | importer corpus in progress; per-vertex colour gate open | inspect-only or excluded until its selected preparation profile passes and AR-0036 is resolved where required |
| STEP | corpus plan only; no admitted importer/presentation profile | explicitly unsupported in the first package |

The implementation must not market the package as a universal CAD viewer from
this matrix. Each release and manifest reports the exact supported operation
profile for its build.

For every recognized format, the matrix must separately report whether Tokimu
can inspect it, attempt preparation, show a complete preview, show a partial
preview with warnings, and capture that preview. A missing lowering feature
must therefore become visible consumer pressure rather than disappearing behind
a single `unsupported` label.

The interactive product uses one reusable viewport. Format expansion must not
create a second diagnostic canvas or a format-specific viewer beside it. A
successful load replaces the presentation in that viewport; a failed load
leaves the last successfully presented asset visible and explains the failure
in ordinary user language. Developer authority/provenance strings remain
available in structured diagnostics, but visible notices should say what can
and cannot be shown without requiring the user to understand Tokimu's internal
profile or lowering vocabulary.

## Architectural Start Gates

### Gate A: Cross-format manifest authority

The consumer may initially expose a versioned union of existing importer and
presentation observations. It must not stabilize a universal `Model`, `Node`,
`Part`, or durable object identity before AR-0011 selects that ownership.

Reopen or update AR-0011 before:

- promising target identity across changed source bytes or importer versions;
- storing viewer IDs as durable CAD database object IDs;
- defining one canonical hierarchy/material/animation schema across formats;
  or
- publishing a general asset-model NuGet contract.

### Gate B: Appearance and shader authority

Uniform tint, visibility, emphasis, and the existing bounded presentation
override may be reused. No browser or C# caller may upload arbitrary WGSL.

Before promising opacity for arbitrary intersecting 3D geometry, resolve the
continuous-blend ordering and depth limitations retained by ADR-0013 and
AR-0023. Before promising imported per-vertex colour, close AR-0036 and its
native/browser shader/provider gates.

The current `LitColor3d` pipeline uses a hard-coded world-space direction, and
the viewer's object-centric orbit is implemented as camera movement. AR-0038
therefore gates configurable lighting, camera-relative inspection lighting,
and true three-dimensional object transforms. Until that review closes, GLB
and FBX lighting remains partial and the product must not describe the current
face shading as imported or configurable lighting.

AR-0038 Cycle 3 now provides a feature-gated, direction-only world-space light
binding. The viewer derives its inspection direction from camera policy while
an independent native caller supplies a stationary world direction. This is
implementation evidence, not stable admission: actual-browser visual and
terminal closure remains required, and color, intensity, multiple lights,
shadows, PBR, and imported-light semantics remain outside the plan.

The first Cycle 4 browser replay exposed and retained a provider-layout defect:
the fragment shader's light binding had inherited vertex-only visibility from
the camera/instance layout helper, leaving the 3D surface background-only and
causing the PNG containment probe to reject it. The repaired release assets
subsequently passed manual live visual replay: the GLB witness presents and
camera-relative face illumination changes during orbit. ADR-0017 terminal
closure and review of the final stable name/update surface remain open.

### Gate C: PNG authority

Browser capture may proceed only after the experiment records:

- what is captured (viewport color after Tokimu presentation);
- size, alpha/background, color-space, and camera options;
- a maximum pixel and byte budget;
- asynchronous failure and cancellation behavior; and
- whether capture observes the last committed resource/presentation state.

A browser-generated PNG returned to C# does not establish server-side or
headless thumbnail generation. If the consuming CAD service requires PNG
generation without a browser page, stop and open a separate provider/hosting
review before implementing a hidden-browser or native-renderer dependency.

AR-0037 accepts provisional package capture of the already-presented canvas at
its current backing dimensions, plus optional aspect-preserving,
downscale-only `maxWidth` and/or `maxHeight` bounds. The package returns source
and encoded dimensions, committed completeness/warnings, and bounded bytes.
Exact sizing, crop/padding, upscaling, transparent-background policy,
cancellation, renderer readback, and server/headless generation remain closed.

### Gate D: Public package boundary

The package remains corpus-private until a clean sample installs the `.nupkg`
from a local feed and runs without project references, repo-relative paths, or
development servers. Selecting stable C# namespaces, lifetime, DTO versioning,
and compatibility policy occurs only after that proof.

### Gate E: Console authority

The viewer may compose the bounded command/session semantics already proven by
the console corpora. It must not promote an OS shell, arbitrary command
language, Ratatui mechanics, or renderer-private diagnostic access. Any broader
Observation Shell API remains gated by AR-0013 and its independent-host
requirements.

### Gate F: Security and provenance

No MVP may silently add URL fetching, host path access, source upload, archive
path traversal, unbounded allocation, user WGSL, or script execution. Each
importer and archive input retains its existing bounds and provenance. A new
external-resource mechanism requires a named provider and explicit host
authority.

## MVP 0: Boundary, Package, And Readiness Audit

### Start gate

Authorized by this plan. No stable API or package is created in this MVP.

### Deliverables

- [x] Inventory the exact reusable pieces in the asset workbench,
      presentation workbench, browser console, and WebGPU renderer.
- [x] Record a format-by-operation matrix for inspect, prepare, render,
      enumerate, select, override, and capture, including complete/partial/
      unavailable presentation status.
- [x] Freeze one simple 2D witness and one simple 3D witness with permitted
      redistribution and bounded expected observations.
- [x] Compare Blazor Web App interactive-server, interactive-WebAssembly, and
      standalone WebAssembly hosting implications without selecting semantics
      from a hosting model.
- [x] Prototype NuGet static-web-asset layout and version handshake on paper or
      in a packaging-only spike.
- [x] Decide the first PNG transport shape for small thumbnails and larger
      captures without base64-by-default.
- [x] Record every request that is blocked by Gates A through F.
- [x] Add deterministic acceptance reports for the selected witnesses.

### Acceptance criteria

- [x] No source-format semantics are duplicated in C# or TypeScript.
- [x] Browser PNG and headless/server PNG claims are separated.
- [x] The first public-looking manifest remains explicitly provisional.
- [x] The plan names the minimum reusable code to extract and the code that
      must remain corpus-local.
- [x] Every later MVP is either ready or has a concrete unmet start gate.

## MVP 1: Embeddable Browser Viewer Session

### Start gate

MVP 0 must show that an embeddable session can be formed from existing public
or explicitly incubating contracts without choosing a canonical asset model.

### Deliverables

- [x] Prove the refined host-element session prerequisite: protocol mismatch
      rejects before host mutation, duplicate ownership rejects, independent
      hosts coexist, and idempotent disposal releases/restores host ownership.
- [x] Add the provisional Blazor wrapper over that exact browser session with
      ready/failure callbacks, protocol validation, observation, and async
      disposal; no asset or renderer authority is claimed yet.
- [x] Bind a caller-owned canvas to the existing Tokimu browser WebGPU backend,
      package the generated WASM bindings, and retain a diagnostic triangle as
      surface/lifetime evidence rather than an asset preview.
- [x] Prove two independent surface owners, initialization-failure cleanup,
      idempotent disposal, and DPI-aware resize coordination at the browser
      adapter boundary.
- [x] Extract a corpus-private viewer session from the current monolithic asset
      workbench UI.
- [x] Mount the viewer into a caller-supplied element without owning the page.
- [x] Support two independent viewer instances on one page at the browser
      adapter boundary; live WebGPU lifecycle and pixel confirmation passed.
- [x] Implement bounded load, replace, and unload paths for the selected SVG
      and GLB profiles; live pixel and structural pressure passed.
- [x] Implement resize/DPI observation, focus, pointer capture, and disposal.
- [x] Preserve last-known-good content observation across failed replacement
      and use the applicable ADR-0018 lifecycle.
- [x] Return explicit readiness, capability, and terminal observations; the
      package-only Edge witness also recorded six balanced focus/capture/
      release cycles with no active capture left behind.

### Acceptance criteria

- [x] Mounting and disposal do not leak global event handlers or provider
      authority.
- [x] MVP 1 exposes no target-ID or command-resolution surface, so one session
      cannot resolve another session's identities; positive target isolation
      remains an MVP 2 requirement once target IDs exist.
- [x] A malformed successor leaves the current asset usable.
- [x] Repeated load/unload remains bounded in logical resource observations.
- [x] C# and TypeScript do not own provider-native objects.

## MVP 2: Manifest, Picking, Controls, And Presentation Overrides

### Start gate

MVP 1 must pass. The selected witnesses must expose legitimate addressable
presentation targets. Any request for durable cross-version asset identity is
parked at Gate A.

### Deliverables

- [x] Emit a versioned viewer manifest with target identity, optional source
      name, kind, bounds, hierarchy facts where known, and capability flags.
- [x] Add target lookup and deterministic unknown/ambiguous diagnostics.
- [x] Present safe partially lowered results with a persistent warning and
      target-scoped omitted/deferred facts.
- [x] Add pointer picking and selection observations without parsing source
      data in TypeScript.
- [x] Add 2D pan/zoom/fit and 3D orbit/pan/zoom/fit/reset controls.
- [x] Add tint, visibility, selection, hover, hotspot, and reset through the
      existing presentation-control layers.
- [ ] Add opacity only for the bounded profile whose ordering/depth behavior is
      explicitly reported.
- [x] Add toolbar and keyboard controls with browser-reserved binding tests.
- [x] Prove the imported source observation remains unchanged after overrides.

### Acceptance criteria

- [x] Authors can enumerate available items and address one without knowing the
      source grammar.
- [x] Selection by pointer and by ID names the same target.
- [x] Two items sharing source material may receive independent overrides.
- [x] Clearing one layer preserves independently owned hotspot/warning state.
- [x] Unsupported effects reject visibly rather than falling back.

## MVP 3: Scrollable Embedded Console And Diagnostics

### Start gate

MVP 2 must expose versioned state/manifest operations. Console integration must
remain within Gate E and reuse bounded session semantics.

### Deliverables

- [x] Add a console toggle and a scrollable transcript independent of viewport
      size.
- [x] Implement the bounded command profile in this plan; unsupported targeted
      fit variants reject explicitly.
- [x] Route view/presentation commands through the same typed viewer methods.
- [x] Add history bounds, output bounds, copyable observations, and filters.
- [ ] Surface importer, preparation, renderer/provider, interop, and host
      diagnostics with owner and stage attribution.
- [x] Keep the initial console on the plan-authorized DOM/Blazor projection;
      ADR-0019 presentation updates remain not applicable until Tokimu renders
      the console itself.

### Acceptance criteria

- [x] `ITEMS` agrees with the API manifest.
- [x] Console commands have no additional renderer/importer authority.
- [x] Long diagnostics scroll without resizing or corrupting the viewport.
- [x] Unknown commands and unavailable capabilities reject explicitly.
- [x] Opening, typing, submitting, scrolling, and closing survive browser
      terminal observation.

## MVP 4: Browser PNG Capture And Thumbnail Workflow

### Start gate

Gate C must be closed for browser capture. MVP 2 presentation state must have a
defined committed visibility boundary.

### Deliverables

- [x] Capture the current 2D or 3D view at its existing canvas backing size to
      bounded PNG bytes.
- [ ] Support explicit width, height, background/alpha, fit/camera, and target
      selection options where demonstrated.
  - [x] Provisional maximum-bounds package API: optional `maxWidth` and/or
        `maxHeight` preserve aspect ratio and only downscale. Externally
        observed Edge run `45788-1788047433869396600` produced `320x115` SVG
        and GLB PNGs from `998x360` committed views without live-canvas
        mutation; clean NuGet-only C# run `32168-1788047679883547200` also
        completed. Exact dimensions/background/camera/target options remain open.
- [x] Return a browser `Blob`/byte stream to TypeScript and a bounded async byte
      result to Blazor/C# without base64-by-default.
- [x] Add a thumbnail-grid/hover scenario with application-owned caching.
      Clean NuGet-only Edge run `49476-1788048053172497100` served and decoded
      two cached PNG endpoints, retained the partial GLB badge, and completed
      without source re-upload or server parsing.
- [x] Return presentation completeness and lowering warnings beside PNG bytes
      so the host can badge, accept, or reject partial thumbnails.
- [x] Record source asset revision, viewer state revision, fixed-current-view
      policy, and diagnostic outcome beside each capture.
- [x] Test capture after appearance change, after failed load, and immediately
      after successful whole-set replacement.
- [x] Establish structural tolerances appropriate to browser GPU output;
      do not claim cross-GPU pixel identity without evidence.

### Acceptance criteria

- [x] C# receives a valid PNG for both selected SVG and GLB witnesses through
      clean NuGet-only browser run `51420-1788045068677628000`.
- [x] Capture observes the last committed viewer state and never a partially
      staged resource set.
- [x] Oversized current-canvas captures reject at the pixel ceiling before
      browser encoding.
- [x] Thumbnail generation does not require source re-upload or server parsing;
      the consumer cache serves only previously returned bounded PNG bytes.
- [x] The report explicitly labels physical GPU completion/reclamation facts
      that remain unobserved.

## MVP 5: NuGet Package And Provisional C# API

### Start gate

MVP 1 through MVP 4 must prove a coherent viewer lifetime. Gate D must permit a
provisional packaging surface. This MVP does not by itself stabilize a general
asset model.

### Deliverables

- [x] Create the Razor Class Library package under a consumer/package boundary
      that does not add .NET dependencies to Tokimu engine crates.
- [x] Package version-matched JS, `.d.ts`, WASM, and required static assets.
- [x] Add protocol/version mismatch diagnostics before session creation.
- [x] Add the provisional C# component, async operations/observations/events,
      load/unload cancellation, and idempotent async disposal. Operations such
      as browser PNG encoding that do not admit cancellation report that fact
      explicitly rather than accepting an ineffective token.
- [x] Mechanically validate DTO wire-property equivalence so C# does not become a
      second semantic source of truth.
- [x] Add package README, license/notices, symbols/source-link policy, package
      metadata, and reproducible asset hashes.
  - [x] Package README, MIT expression, repository URL, description, authors,
        and tags are present and inspected in the package candidate.
  - [x] Add an explicit prerelease symbols/SourceLink policy and reproducible
        hashes for the packaged JS, declarations, and WASM assets.
  - [x] Add a generated and verified third-party notice covering the shipped
        WASM dependency closure, applicable license texts, and upstream NOTICE
        files. Cargo package SPDX fields alone are not accepted as sufficient
        distribution evidence.
- [x] Run `dotnet pack`, inspect `.nupkg` contents, and install from a local feed
      into a clean consumer.
- [x] Verify release/publish output has no repo-relative or developer-machine
      dependencies.

### Acceptance criteria

- [x] The clean consumer references only the NuGet package and ordinary .NET
      dependencies.
- [x] Static assets resolve under a non-root base path.
- [x] Package and runtime versions cannot drift silently.
- [x] Multiple clean-package C# components have isolated session scopes and
      deterministic disposal under simultaneous initialization. Edge run
      `38532-1788048914801414100` retained scopes 1 and 2, removed the disposed
      probe canvas, and left one ready main viewer.
- [x] The package contains no corpus fixtures or source-format parsing in C#.

## MVP 6: Handoff-Ready ASP.NET / Blazor Integration Sample

### Start gate

The local NuGet install test must pass. At least one supported Blazor hosting
model must have external browser terminal closure; supporting both interactive
server and WebAssembly requires separate evidence for each.

### Deliverables

- [x] Create a clean sample application outside the package project graph. Its
      verification uses a uniquely versioned local NuGet candidate and rejects
      product source references.
- [x] Demonstrate database-like records with cached thumbnails and click-to-view
      detail. The package-only sample keeps application-owned record IDs
      distinct from revision-scoped viewer target IDs, opens either bundled
      record in the shared detail viewer, and caches its bounded package-produced
      PNG in memory without selecting persistence or server parsing policy.
- [ ] Demonstrate direct file/stream intake, dependency sets, progress,
      cancellation, replacement, and failure containment.
  - [x] Add opt-in browser-local single-file intake for SVG, GLB, PNG, CGM,
        and FBX. The native input reads bytes in the browser, does not upload
        them to ASP.NET, routes through the existing load transaction, and
        preserves the prior committed view after rejection.
  - [x] Expose matching generic and format-specific C# byte loaders without
        adding source parsing to the Razor Class Library.
  - [x] Route selected CGMs through the importer-owned CGM path so structurally
        verified local S1000D witnesses can use the bounded diagnostic outline
        and fallback-callout work without redistributing protected fixtures or
        authorizing a result from a basename alone.
  - [ ] Add multi-file dependency-set/stream intake, progress, and cancellation;
        the single-file browser picker does not claim those semantics.
- [ ] Demonstrate manifest inspection, item list, pointer selection, hotspot,
      tint, visibility, bounded opacity, camera controls, console, and PNG
      capture.
  - [x] Demonstrate current-session manifest/item inspection, tint, visibility,
        fit/reset camera controls, console toggling, and bounded PNG capture in
        the package-only handoff sample.
  - [x] Add explicit pointer-selection and hotspot authoring examples over
        current session/revision target identity.
  - [ ] Opacity remains unavailable under the existing transparency gate.
- [x] Demonstrate one safe partial-lowering witness: the available presentation
      remains viewable while the viewport, manifest, console, and thumbnail
      result all retain the warning.
- [x] Include a TypeScript authoring example over the version-matched generated
      package declaration without requiring TypeScript for C#-only use. The
      package verifier retains declaration/runtime protocol and shape gates;
      the sample verifier checks the optional example's intended API calls.
- [x] Document content security policy, hosting/base-path rules, WebGPU feature
      detection, browser support/fallback diagnostics, and deployment without
      claiming an untested browser-version matrix.
- [x] Add a concise integration guide and troubleshooting table with explicit
      host, interop, importer/preparation, provider, and terminal-failure
      attribution.
- [x] Produce a reproducible handoff archive containing the clean sample source
      and its exact verified local NuGet candidate. The archive excludes build
      output, workspace-local feed paths, corpus paths, and protected CGMs.

### Acceptance criteria

- [ ] A maintainer can unpack/clone the sample, restore from the documented
      feed, build, run, load both witnesses, capture thumbnails, and inspect
      items without the Tokimu checkout.
  - [x] A generated 17-entry handoff archive restored and built from its bundled
        NuGet feed in an isolated target directory with no Tokimu source path.
  - [x] Add a deterministic package-only live witness and serving entry point.
        The page exercises complete SVG, partial GLB, bounded PNG capture,
        hotspot observation, and failed-successor containment, then emits a
        structured terminal result for the external ADR-0017 observer.
  - [ ] Retain external browser terminal evidence for running both bundled
        witnesses, inspecting items, and capturing their thumbnails from the
        unpacked handoff.
- [ ] Failure ownership is distinguishable among host, interop, importer,
      preparation, renderer/provider, and browser terminal domains.
- [ ] No browser disappearance is reported as success under ADR-0017.
- [ ] The sample clearly labels incubating formats and APIs.

## MVP 7: Format Expansion And CAD Pressure

### Start gate

The package/sample baseline must be stable enough that a new format tests the
importer/presentation seam rather than package mechanics. Each format must pass
its own corpus and provenance gates first.

Before claiming reliable in-session format switching, close the retained
heterogeneous replacement finding in AR-0032. The minimal gate is a
terminal-observed two-distinct-asset replacement in both orders, followed by a
mixed-format sequence. Homogeneous reload pressure is not substitute evidence.
Format-specific render work may proceed in isolated sessions while that gate is
open, but it must not be described as proving cross-format replacement.

### Deliverables

- [x] Add formats one at a time through the generated readiness matrix.
- [x] Replace the temporary two-view browser witness with one reusable product
      viewport and one file/sample selector shared by every enabled format.
- [x] Exercise at least three redistribution-permitted witnesses for every
      format exposed by the sample picker. The set should include one simplest
      success, one materially different supported case, and one partial or
      rejected case when the corpus provides one.
- [x] For every new importer capability, add or update a complete, partial, or
      unavailable viewer witness instead of waiting for total format support.
- [ ] Add PNG as the first raster presentation profile by reusing Tokimu-owned
      bounded image decode and ordinary texture presentation. Preserve image
      aspect ratio, alpha/background reporting, pixel/decoded-byte ceilings,
      and deterministic malformed/oversized rejection. Do not represent a
      raster image as vector or mesh source meaning.
- [x] Decide and report the PNG manifest disposition without inventing durable
      object identity: either one explicitly provisional image presentation
      target, or a targetless image presentation with picking/part overrides
      reported unavailable.
- [x] Add CGM presentation only for source cases whose importer-owned state has
      already been resolved and whose geometry lowers through existing generic
      fill, stroke, or clip operations. Begin with the demonstrated explicit
      solid-fill/no-edge cases and retain warnings for omitted edge, paint,
      open-path clipping, or other unresolved semantics.
- [x] Keep CGM source records and defaults in Rust. TypeScript and C# receive
      only the provisional manifest, presentation result, and attributed
      warnings; they must not interpret CGM element classes, bundles, palette
      state, or clipping defaults.
- [ ] Add external glTF dependency and archive intake only through bounded
      explicit resource-session inputs.
- [x] Add FBX static-triangle presentation by reusing the importer-owned
      source-to-prepared derivation already demonstrated by the FBX corpus.
      Retain Tier 2/incubating attribution and warn plainly when materials,
      textures, hierarchy, deformation, animation, or other source meaning is
      not shown.
- [x] Keep FBX source identity separate from prepared triangle identity and
      provider realization. A preview must not silently become a canonical
      Tokimu model or durable CAD object graph.
- [x] For PNG, CGM, and FBX, prove load, visible presentation, fit/reset,
      resize/DPI behavior, unload, malformed-input containment, and disposal in
      a fresh session before adding each format to mixed replacement pressure.
- [x] After the AR-0032 replacement gate closes, run terminal-observed mixed
      replacement in both 2D-to-3D and 3D-to-2D directions across SVG, PNG,
      CGM, GLB, and FBX. Inject failures between successful replacements and
      prove the last-known-good asset remains usable.
- [x] Make format-specific control availability explicit: raster and 2D vector
      content support pan/zoom/fit; 3D mesh content supports orbit/pan/zoom/fit;
      unavailable picking, item overrides, or object manifests are disabled
      and explained rather than displayed as working controls.
- [x] Replace user-facing phrases such as `bounded viewer profile`, `lowering
      adapter`, or `provider realization` with plain descriptions of missing
      visual details. Preserve the precise technical form in copyable
      diagnostics and conformance evidence.
- [ ] Add VRML only for profiles whose fidelity, preparation, colour, and
      behavior boundaries are closed.
- [ ] Begin STEP only after its importer corpus establishes retained B-rep/CAD
      meaning and a deliberate prepared presentation boundary.
- [ ] Record when a format pressures AR-0011, AR-0036, transparent ordering,
      clipping, or another architectural boundary and stop before local
      invention.

### Acceptance criteria

- [x] Every enabled format names its inspect/preview/manifest/override/capture
      capabilities independently.
- [x] The sample exposes one viewport and several selectable SVG, GLB, PNG,
      CGM, and FBX witnesses; it does not imply that a placeholder or diagnostic
      canvas is the asset presentation.
- [x] At least one PNG, one demonstrated CGM picture, and one static FBX mesh
      produce visible pixels through Tokimu-owned Rust/WASM preparation and the
      ordinary WebGPU presentation path.
- [x] Failed and partial loads use common-language notices, preserve structured
      owner/stage diagnostics, and do not erase the last-known-good view.
- [x] Terminal-observed mixed-format replacement completes without unexplained
      heartbeat loss, page disappearance, provider diagnostic, or stale-set
      aliasing before the sample claims format switching is reliable.
- [x] Unsupported source meaning remains visible in the manifest/diagnostics.
- [x] Adding a format does not add source grammar to TypeScript or C#.
- [x] No triangulated preview is described as preserving CAD B-rep semantics.

### MVP 7 progress — 2026-08-29

- [x] The first targetless PNG presentation profile decodes bounded PNG bytes
      in Rust, uploads top-down RGBA8 through the ordinary texture path, and
      presents one aspect-preserving 2D image without inventing selectable
      vector/mesh parts.
- [x] Three PNG fixtures completed in separate externally observed Edge runs:
      `WebCGM_Event.png` (`41888-1788034061166326600`),
      `interact-pick-BE-01.png` (`3324-1788034077321147500`), and
      `xcf-styles.png` (`27408-1788034081763051500`). Each run used a fresh
      session and terminated as `completed`; this is format-specific browser
      evidence, not mixed-replacement evidence.
- [x] PNG malformed/oversized last-known-good preservation, controls, DPI-aware
      resize, unload/reload, and disposal completed in terminal-observed run
      `3840-1788041228266427000`. Terminal-observed run
      `14856-1788041353254922600` then exercised all three PNG witnesses in the
      primary session and an explicit FBX-to-PNG-to-GLB transition. See
      `Evidence/mvp-7-png-presentation.md`.
- [x] PNG load diagnostics report the decoder-owned alpha mode and exact dark
      preview background without expanding the provisional manifest schema.
      This is current-presentation evidence, not future capture policy.
- [ ] Visual maintainer acceptance remains open for PNG.
- [x] FBX product presentation reuses the exact importer-owned source-to-
      prepared operations demonstrated by the corpus. Product wiring accepts
      only the three selected profiles; TypeScript and C# contain no FBX source
      interpretation.
- [x] FBX corpus pressure identifies three distinct static-triangle-ready
      fixtures for later consumer wiring: Maya 7500 cube (12 triangles), 3ds
      Max edge-visibility source (48 triangles), and Blender Suzanne
      multi-material source (968 triangles). Materials and edges remain
      unrendered source facts. The Maya 6100 ASCII fixture is source-only and
      must be removed from the preview-success picker.
- [x] All three selected FBX witnesses now produce partial static-shape
      presentation through ordinary WebGPU. Terminal-observed mixed-format run
      `28828-1788040443602881500` verifies their mesh/triangle inventories,
      manifest targets, plain-language limitations, orbit/fit controls, and
      continued 38-attempt replacement pressure. See
      `Evidence/mvp-7-fbx-static-presentation.md`.
- [x] Fresh-session FBX controls, DPI-aware resize, malformed and oversized
      last-known-good preservation, unload/reload, and disposal completed in
      terminal-observed runs `49368-1788040987439364100` and
      `23264-1788041046227246000`; the latter retains the compact lifecycle
      summary in the external terminal record.
- [ ] FBX appearance, hierarchy evaluation, transforms, edges, deformation,
      and animation remain outside the product profile. No model abstraction
      or wider FBX support is implied.
- [x] CGM corpus pressure and AR-0034 Cycle 25 authorize a three-file,
      eleven-item fill profile through existing generic nonzero fill:
      `INTSTL01` is the
      hidden-edge control; `COLVAL01` retains visible edges as not shown; and
      `COLTAB01` retains unresolved edge appearance. The latter two require
      plain-language partial-presentation warnings. The Rust/WASM adapter now
      validates those exact profiles, presents them through ordinary WebGPU,
      and exposes matching manifest and console status. Clipping, missing
      colours, defaults, bundles, and edge execution remain excluded.
- [x] Isolated terminal-observed Edge witnesses completed for `INTSTL01`
      (`12796-1788037399328916600`), `COLVAL01`
      (`42796-1788038554696912900`), and `COLTAB01`
      (`34524-1788038273811847600`). The mixed-format plus 27-replacement run
      completed as `42640-1788038014490105500` after bounding visible evidence
      output and adding task boundaries between replacement presentations.
- [x] CGM format-specific controls, DPI-aware resize, malformed and decoder-
      oversized last-known-good preservation, unload/reload, and disposal
      completed in terminal-observed run `48192-1788039759216693700`.
- [ ] One isolated `COLVAL01` attempt ended as unresolved heartbeat loss
      (`48184-1788038159531327100`) before an identical retry completed. Keep
      this intermittent browser observation open and unassigned under ADR-0017;
      it does not invalidate the successful run or establish a physical cause.
- [x] The provisional TypeScript and C# session observations now expose a
      `selected-files` capability profile for each enabled format. PNG
      explicitly reports no item manifest, picking, appearance overrides, or
      capture; 2D and 3D control sets and complete/partial result sets are
      format-specific. Clean-package compilation and terminal-observed browser
      runs `43992-1788041666996268600` and `48684-1788041848936407600`
      passed, with the latter covering the final preview/inspect fields. See
      `Evidence/mvp-7-format-capabilities.md`.

## MVP 8: Hardening, Admission, And Release Decision

### Start gate

The package must have one complete real consumer workflow, repeatable browser
evidence, and a stable enough provisional surface to review. This is the first
MVP allowed to propose Tier 1/public admission.

### Deliverables

- [ ] Run malformed, oversized, dependency, archive, cancellation, multi-view,
      repeated-replacement, and disposal pressure suites.
- [ ] Run native Rust, WASM, TypeScript, .NET build/test/pack, clean-package
      install, browser interaction, and external terminal-observer gates.
- [ ] Record frame, import, capture, memory/resource, and interop observations
      without converting local timings into universal guarantees.
- [ ] Review accessibility, keyboard conflicts, touch, high DPI, base paths,
      CSP, cache behavior, and offline loading.
- [ ] Decide whether the package/API is admitted, remains preview/incubating,
      splits into NuGet and npm deliverables, or is parked.
- [ ] Update the SDD, TypeScript design document, README, support matrix, and
      relevant ADR/AR records for only the decisions actually earned.

### Acceptance criteria

- [ ] Public claims match the tested format and hosting matrix.
- [ ] Stable APIs have at least the Blazor sample and one independent caller or
      an explicit ADR-0005 evidence exception.
- [ ] Source/model, presentation, renderer, platform, and host ownership remain
      structurally separated.
- [ ] Physical GPU reclamation, server-side rendering, durable object identity,
      and unsupported CAD semantics remain explicit non-decisions unless later
      evidence has closed them.

### Continuing-consumer acceptance

MVP 8 establishes a releasable baseline; it does not retire this plan or freeze
the viewer. After that baseline:

- every newly admitted relevant Tokimu importer or presentation capability is
  evaluated for the viewer support matrix;
- newly discovered lowering gaps are retained as consumer warnings and feed
  the responsible importer, presentation plan, or Architectural Review;
- previously partial witnesses are promoted to complete only when their
  omitted semantics are actually closed;
- NuGet, sample, API-version, browser, and handoff evidence is rerun for each
  supported release; and
- the consumer remains allowed to discover that an apparently convenient
  Tokimu API does not compose cleanly.

The project is already organized as the dedicated `Asset-Viewer` campaign.
Later checklists, studies, and evidence belong beside this controlling plan;
that organization does not turn product implementation into corpus evidence.

## Validation Matrix

| Concern | Required evidence |
| --- | --- |
| Rust semantics | focused unit/contract tests and native/WASM observation parity |
| WASM build | release `wasm32-unknown-unknown` build plus binding generation |
| TypeScript | strict typecheck, module import, API-version mismatch tests |
| .NET package | build, test, `dotnet pack`, package-content inspection, local-feed install |
| Blazor hosting | tested target matrix with non-root base path and publish output |
| Input safety | malformed/oversized files, dependency bounds, archive traversal, cancellation |
| Identity | session isolation, repeated identical load, unknown/ambiguous lookup, stale-set rejection |
| Presentation | independent targets, layered reset, unsupported capability diagnostics |
| Partial lowering | visible viewport warning, manifest/console attribution, PNG-result status |
| Interaction | mouse, keyboard, touch where claimed, pointer capture, focus, resize/DPI |
| Console | bounded scroll/history/output, item agreement, command authority |
| PNG | valid bytes, dimension/byte ceilings, committed-state capture, transport behavior |
| Lifetime | multiple viewers, repeated replacement, failed candidate preservation, disposal |
| Browser terminal | observer outside page/renderer failure domain per ADR-0017 |
| Handoff | clean machine/directory restore, build, run, load, inspect, capture |

## Security And Failure Requirements

- Treat all input bytes, names, archive entries, manifests, and console text as
  untrusted.
- Apply bounded source bytes, dependency counts, archive expansion, geometry,
  texture, target, diagnostic, console, and capture limits before large
  allocation.
- Never derive a host path from an asset-supplied name.
- Do not fetch external resources unless the host explicitly supplies a
  capability/provider and policy.
- Do not execute scripts, VRML behavior code, shader source, archive content,
  or console text.
- Escape all observations rendered through DOM or Blazor.
- Make unsupported WebGPU/browser capability visible and terminally classified;
  do not substitute a browser-native importer.
- Preserve last-known-good content after importer, preparation, provider,
  interop, or capture failure where the current session remains valid.
- Dispose event handlers, object URLs, WASM allocations, and provider sessions
  deterministically when a viewer is removed.

## Explicit Non-Goals

- A complete CAD system, editor, PLM database, or digital-twin platform.
- A universal canonical asset/model schema selected by this consumer.
- Server-side/headless PNG generation without a separate provider decision.
- Complete STEP, FBX, VRML, CGM, glTF, or SVG conformance.
- B-rep editing, tessellation policy, PMI interpretation, or assembly semantics
  not already earned by their importer corpora.
- Arbitrary TypeScript, JavaScript, shell, shader, or source-format execution.
- A general shader graph or public transparent-scene scheduler.
- Persistent database IDs derived automatically from viewer target IDs.
- Pixel-identical rendering across browsers, GPUs, and operating systems.
- A promise that all imported source facts are renderable.

## Parking And Architectural Escalation Rules

Ordinary implementation findings may be fixed within an authorized MVP:

- local packaging defects;
- generated binding/type drift;
- missing bounded diagnostics;
- event-handler or disposal leaks;
- incorrect control routing;
- a local PNG encoder/canvas-copy defect; or
- a sample/configuration/documentation gap.

Pause and open or update an Architectural Review before continuing when
evidence requires:

- a stable cross-format object/model hierarchy or durable identity;
- new provider-neutral mesh, vertex, paint, transparency, clipping, selection,
  camera, capture, or command semantics;
- a server-side/headless renderer or hidden-browser service;
- raw WGPU/backend access from C#, TypeScript, console, or package code;
- a new dependency direction into `tokimu-core` or `tokimu-runtime`;
- network/path/storage authority not explicitly supplied by the host;
- a general npm/TypeScript runtime or authoring model beyond the bounded
  integration adapter;
- contradictory native/browser meaning; or
- material performance/resource evidence that changes the ownership or
  transaction model.

## Completion Criteria

The first releasable baseline is complete only when:

- a versioned NuGet package embeds the browser module and exposes a reviewed
  Blazor/C# integration surface;
- a handoff-ready sample consumes the package without Tokimu project
  references;
- supported 2D and 3D witnesses load into an embedded element and expose a
  versioned item manifest;
- at least one safe partial-lowering witness remains viewable while warnings
  survive the viewport, manifest, console, and PNG result;
- item selection, hotspot/tint/visibility, bounded opacity, pan/zoom/orbit/fit,
  console diagnostics, and reset work through typed APIs;
- the host can obtain bounded browser-rendered PNG bytes for thumbnail use;
- TypeScript authors can inspect and command the same session without parsing
  source formats or owning renderer semantics;
- repeated load, failure, replacement, capture, multi-instance, and disposal
  behavior has native/WASM/browser/.NET evidence proportionate to risk;
- terminal outcomes are externally observed under ADR-0017; and
- all deferred CAD, format, identity, transparency, headless-rendering, and
  provider-lifetime claims remain explicitly labeled.

If the package can provide interactive browser viewing but server-side PNG is
still required, the browser package may complete with that limitation while a
separate headless-rendering plan is opened. The limitation must be visible in
the package API and documentation rather than hidden behind an unreliable
hosting trick.

After this baseline, the viewer remains an active consumer and regression
surface throughout Tokimu development. “Complete” describes the initial
delivery milestone, not the end of maintenance or architectural pressure.

## Local S1000D Compatibility Follow-Up

The 2026-09-01 audit of all 238 files under the optional local
`third-party-no-redist/S1000D` root is retained in the
[Local S1000D Asset Viewer Compatibility Audit And Action Plan](Studies/local-s1000d-asset-viewer-compatibility-audit-and-action-plan.md).
It found that the generic visible load failure hides materially different
intake, decode, lowering, admission, and resource-limit outcomes. The follow-up
begins with truthful product failure classification and a deterministic local
compatibility report. AR-0034 Cycle 32 subsequently admitted the bounded
structural predicate as product policy for `diagnostic-only` CGM outlines.
That rule replaced basename and exact-hash selection without admitting general
CGM presentation or any new shared renderer/importer contract. The 34 eligible
unique local contents remain a structural denominator, not 34 individual
visual-acceptance claims.
