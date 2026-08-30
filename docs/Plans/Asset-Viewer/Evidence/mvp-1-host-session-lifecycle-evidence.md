# Asset Viewer MVP 1 Host-Session Lifecycle Evidence

## Record

| Field | Value |
| --- | --- |
| Status | Complete for the bounded MVP 1 profiles |
| Date | 2026-08-29 |
| Authority | Product host, Tokimu WebGPU surface, and bounded SVG/GLB profile proof; no general asset, model, or manifest authority |
| Module | `Tokimu.AssetViewer.Blazor/wwwroot/tokimu-asset-viewer.js` |
| Next refinement | None in MVP 1; MVP 2 remains separately gated |

## Refinement Under Test

Before a viewer can own asset or provider resources, the product needs one
explicit browser-session owner for a caller-supplied host element.

The first MVP 1 refinement proves:

- protocol mismatch rejects before host mutation;
- one host cannot be owned by two live sessions;
- two different hosts can own independent sessions;
- disposal is idempotent;
- disposal releases the host for a successor session; and
- a caller-owned preexisting marker is restored rather than destroyed.

The implementation uses a module-private `WeakMap` only to enforce host
ownership. The map does not contain application, asset, simulation, or renderer
truth. Disposed sessions remove their entry.

The prerelease Razor Class Library now also contains a provisional
`TokimuAssetViewer` component. It imports the package-owned module through the
static-web-asset path, verifies protocol agreement before creating a session,
projects ready/startup-failure callbacks, exposes a bounded lifecycle
observation, and disposes the browser session and module asynchronously. The
component initializes a real Tokimu WebGPU surface whose diagnostic content may
be atomically replaced by the bounded SVG or GLB MVP 1 profile.

## Real Tokimu Surface Refinement

Repository inspection established that `WgpuBackend::for_window` already
accepts a caller-supplied `HtmlCanvasElement`. No new renderer, platform,
camera, or provider contract was needed. The product now contains a narrow
`tokimu-asset-viewer-wasm` adapter which:

- receives the canvas created inside the caller's host element;
- creates the ordinary Tokimu browser WebGPU backend;
- uploads one bounded diagnostic triangle through existing mesh, material,
  pipeline, camera, command, and presentation contracts;
- exposes resize and provider observations; and
- releases its provider ownership on disposal.

The triangle is deliberately not described as a source asset. Its authority is
`mvp1-tokimu-webgpu-host-surface-no-asset-or-model-authority`. The existing
workbench's TypeScript Canvas projection remains the asset-preview control; it
was not copied into the product or promoted into renderer semantics.

The browser session now creates and removes its canvas, initializes the WASM
surface explicitly, coordinates device-pixel-ratio dimensions, installs a
`ResizeObserver` where available, and disconnects that observer before
releasing the surface. A failed provider initialization releases both the host
claim and provisional canvas, allowing a successor session.

Pointer ownership is likewise element-local: the canvas is keyboard-focusable,
focuses itself on pointer down, captures only that pointer ID, releases on
pointer up/cancel, and removes all three listeners before disposal. No window or
document input handler is installed, and no browser-reserved keyboard chord is
claimed by this refinement.

## Explicit Boundary

The current session writes `initializing` or `ready` while live and
returns this observation:

```text
kind=tokimu-asset-viewer-session
protocol=tokimu-asset-viewer-mvp1-v1
state=initializing|ready|disposed
surface=<provider observation or null>
authority=mvp1-host-webgpu-session-with-incubating-svg-and-glb-profiles
```

The session now has one deliberately narrow load experiment: a bounded GLB may
replace the current resource set only when the incubating glTF adapter resolves
exactly one triangle-list primitive with one finite rigid-affine scene instance
within the declared source and triangle ceilings. The decoded transform is
baked into ordinary prepared positions and normals. Scale, shear, reflection,
multiple instances, and general hierarchy remain rejected. Decode and profile
validation occur before provider staging. Candidate allocation and presentation
use ADR-0018, so a failed successor does not replace the current content. This
is not a general GLB model contract, does not expose target IDs, and does not
claim a manifest.

The product's dependency on `gltf-corpus` is an explicitly declared Tier 2
incubating adapter. Its source-format meaning has not moved into TypeScript,
C#, `tokimu-core`, or `tokimu-render`. The product cannot reach Tier 1 while
that dependency remains provisional.

The corresponding 2D experiment uses the existing `ui-tools` SVG provider and
generic fill tessellator. It admits one bounded profile: one to sixty-four
opaque, filled, unstroked, unclipped vector records under the parser's admitted
SVG profile and the shared 20,000-triangle ceiling. Per-record SVG fill rule and
resolved solid colour are lowered before staging; each record becomes ordinary
mesh/material commands. Stroke, transparency, clipping, missing colour, empty
geometry, parse failure, and resource-limit failure reject before the
authoritative set changes. This keeps SVG grammar and defaults out of the
browser and C# adapters.

## Validation

`node --test products/tokimu-asset-viewer/tests/browser/session-lifecycle.test.mjs`
passes nine tests:

1. explicit immutable protocol observation;
2. two independent host sessions;
3. duplicate live ownership rejection and successor reuse;
4. protocol rejection before host claim;
5. idempotent disposal with caller marker restoration;
6. failed surface initialization cleanup and successor reuse;
7. failed successor content load preserves the prior committed content
   observation; and
8. pointer focus/capture remains canvas-local and disposal removes every input
   listener; and
9. 27 replacement attempts, including five injected failures and three
   unloads, retain exact logical accounting while a second session remains
   untouched.

The session observation now reports `loadAttempts`, `loadsCommitted`,
`loadsFailed`, and `unloadsCommitted`. These are logical adapter-boundary
counts. They do not claim physical GPU allocation, overlap, or reclamation
evidence. The provider observation also reports the current ADR-0018 resource
set so a live run can correlate successful commits with provider-set turnover.

`cargo test -p tokimu-asset-viewer-wasm` and a
`wasm32-unknown-unknown` check pass. The package verifier now builds the release
WASM adapter, runs `wasm-bindgen`, and requires both generated binding files in
the NuGet static-web-asset inventory. The resulting package reports authority
`mvp1-host-webgpu-and-bounded-svg-glb-package-not-general-asset-api`.

The in-app browser-control runtime could not start in this environment, so the
maintainer ran the retained `webgpu-host.html` witness directly. The live run
completed two independent browser WebGPU surfaces, the bounded SVG and GLB
loads, 27 GLB replacement attempts with five expected malformed-source
failures, two unloads, exact last-known-good preservation, resource-set
turnover through set 27, and independent disposal with zero remaining canvases
for the disposed session. This is live structural lifecycle and logical
pressure evidence; it does not claim physical GPU reclamation.

The same run exposed an ordinary renderer defect before pixel presentation
could be accepted. The surviving GLB surface cleared successfully but appeared
black. WGPU presentation used the diagnostic frame draw count to decide whether
to encode the authoritative queued draws. Atomic resource-set commit transfers
the candidate draw queue but does not replace the provider session's diagnostic
tracker, so a session initialized exclusively through a staged set could have
real queued work and a zero diagnostic draw count. The renderer now gates
execution on the queued draw collection itself. Diagnostics no longer authorize
behavior. The corrected witness keeps both SVG and GLB surfaces alive for
visual inspection and uses a third hidden session solely for disposal proof. A
new live run was still required before accepting either pixel result.

The first rerun after that repair made all four SVG records and the GLB draw
visible while retaining both content canvases and disposing the independent
probe. It therefore accepts the SVG pixel witness and confirms that the GLB
geometry reaches the surface. The Box appeared as a flat rectangular
silhouette, however: the product had used the generic alpha-blended,
non-depth-writing pipeline defaults for an opaque closed model. The bounded GLB
profile now selects the already-proven opaque model state (opaque blend,
less-equal depth test, depth writes, and back-face culling). This is product
pipeline composition through existing contracts, not new renderer meaning. A
the next hard-refresh tested the corrected Box presentation.

That rerun remained a canvas-aspect-stretched rectangle, which localized the
remaining defect to camera lifetime rather than mesh preparation. The
element-local `ResizeObserver` could resize after a successful load, while the
surface's resize path unconditionally replaced camera handle 1 with the flat
default camera. The surface now retains a product-private camera profile:
flat SVG/diagnostic content retains the identity camera, while rigid GLB
content rebuilds its perspective projection for the new aspect ratio and
preserves its fitted view. A focused test proves wide and square resizes produce
different model projections without changing the view. The final live rerun
shows a bounded perspective cube with three distinct visible faces while the
SVG surface remains correct. This accepts both pixel witnesses; no shared
camera contract changed.

The bounded witness loads the frozen W3C-derived rectangle SVG and Khronos Box
GLB into two independent surfaces. It then applies 27 replacement attempts to
the GLB session, including five malformed-source failures and two unloads,
while checking that each failed attempt preserves the preceding content
observation. The sibling script `serve-webgpu-witness.ps1` rebuilds the package
WASM and serves the witness from the workspace root. Build, binding, package,
mocked host-lifecycle evidence, and structural observations do not substitute
for pixel confirmation; the retained maintainer screenshot supplies that
separate evidence for this bounded witness.

The NuGet verifier also passes after requiring both the ES module and its
TypeScript declaration file in the package. The .NET assembly and ES module
retain the same protocol string, and the Razor component compiles into the
package assembly.

The black-box conformance consumer now restores a uniquely versioned
`Tokimu.AssetViewer.Blazor` MVP 1 candidate from the generated local feed,
builds and publishes an interactive
Blazor host with no product `ProjectReference`, and verifies four package-owned
browser assets in publish output: the ES module, TypeScript declarations, WASM
binding module, and WASM binary. Its report authority is
`mvp1-clean-blazor-package-publish-not-live-browser-conformance`.

The first component build exposed a missing Razor import for
`JsonPropertyName`; adding the explicit serialization namespace resolved it.
An attempted reflection check for the component then correctly showed that an
isolated package assembly cannot resolve `Microsoft.AspNetCore.Components`
without a host dependency context. The verifier now uses reflection only for
the dependency-free protocol type; successful Razor compilation remains the
component-presence gate until the clean-host package test can instantiate it.

The first clean-consumer publish then exposed missing routing and interactive
render-mode imports in the new host scaffold. Package restore had succeeded;
publish rejected the incomplete Razor composition. Adding only the ordinary
Blazor namespaces resolved the host defect, and the complete package-only
publish rerun passed.

The live package-only host then supplied the remaining Gate D evidence under
the explicit `/tokimu-asset-viewer/` path base. Its first externally observed
run closed as a structured failure because Production hosting had not activated
the standard ASP.NET static-web-asset manifest; the page loaded, but the
package module correctly returned 404. Enabling `UseStaticWebAssets` made the
package JS and WASM resolve below the non-root path without copying them into
the consumer.

The next run reached `ready`, but its black diagnostic canvas exposed stale
NuGet evidence: the fixed prerelease version allowed the global cache to supply
an older candidate. The verifier now assigns each conformance candidate a
unique prerelease version and passes that exact version through pack, restore,
publish, and run. The final current-candidate run presents the cyan Tokimu
triangle, reports matching protocol/session readiness, and closes as
`completed` under the external browser observer. A second observer run closed
the browser after the terminal record; catching `JSDisconnectedException` from
both the browser `dispose` call and JS object-reference disposal left no Blazor
circuit disposal failure. This proves current-package pixels, non-root static
assets, version selection, and terminal closure without a product project
reference. It does not make the MVP 1 package stable.

The first live witness run then rejected the Khronos Box because the initial
profile incorrectly described it as identity-transformed. The fixture actually
contains an authored parent matrix which rigidly rotates its axes. The importer
had preserved that fact and the viewer gate correctly rejected it. The repaired
bounded profile admits one proper rigid-affine instance, bakes the decoded
matrix into prepared geometry, computes camera bounds from transformed
positions, and retains explicit rejection for scale, shear, reflection,
projection, and multiple-instance cases. Focused tests freeze the exact Khronos
Box axis conversion and the rejected transform families.

## Clean C# Multi-Component Disposal

The package-only Blazor consumer now mounts a main viewer and a temporary
disposal probe. The first attempt initialized both concurrently and then waited
for the probe from the main component's `Ready` workflow. Edge run
`18916-1788048420355520900` retained the page error `closure invoked
recursively or after being dropped` and closed as a structured timeout. That
run is failed evidence, not session-isolation success.

The failure exposed two ordinary package-lifecycle defects rather than a need
for shared viewer state. The JavaScript adapter now shares one cached
asynchronous WASM module-initialization operation while retaining an independent
session scope, surface, canvas, and content lifecycle for every component. A
failed module initialization clears the cached operation so a later attempt may
retry. The consumer also waits for the probe's `Ready` callback to unwind
through a parent render boundary before disposal, avoiding re-entrant disposal
without a timing delay. Disposed state is authoritative for the component's
`IsReady` property.

The sequential diagnostic control, externally observed Edge run
`4324-1788048595519815100`, completed with distinct session scopes 1 and 2.
After the module-initialization correction, externally observed Edge run
`38532-1788048914801414100` mounted both clean-package components in the same
initial render and also completed with scopes 1 and 2. The probe reported
not-ready after disposal, its host and canvas disappeared, exactly one ready
viewer canvas remained, and the main viewer continued through capture and
thumbnail decoding. This establishes simultaneous clean-package C# component
initialization, session isolation, and deterministic disposal. It does not
admit shared surface/session state or a general browser resource registry.

## Packaged DTO Drift Gate

The package verifier now reads both sides from the built `.nupkg`: it reflects
over 21 C# observation/request records in the packaged assembly and extracts
the corresponding property sets from the packaged TypeScript declaration. All
C# wire properties require an explicit `JsonPropertyName`; missing types,
missing attributes, added fields, and removed fields fail package verification.
The declaration uses private named aliases for formerly anonymous nested wire
objects so the comparison does not export or admit new product concepts.

Package candidate `0.0.0-mvp1.dto-audit` passed with
`validatedDtoTypes=21`. The live clean consumer separately exercises the
representative session, manifest, picking, camera, presentation, console, and
PNG capture payloads through Blazor JSON interop. This gate establishes exact
wire-property agreement, not duplicate C# authority over TypeScript literal
unions or viewer semantics.

## Packaged Asset Integrity And Debug Policy

The package now carries `ASSET-HASHES.sha256` for its JavaScript adapter,
TypeScript declaration, wasm-bindgen module, and WebAssembly binary. Candidate
`0.0.0-mvp1.hash-audit` rebuilt the release WASM and passed package-local
verification with `validatedAssetHashes=4`. The verifier resolves each relative
manifest entry inside the `.nupkg`, rejects missing/traversing paths, computes
SHA-256 over the packed bytes, and requires an exact digest match.

The prerelease policy is also explicit: no PDB or `.snupkg` is shipped and
SourceLink support is not claimed. Package inspection rejects unexpected symbol
artifacts. The repository URL remains ordinary provenance metadata rather than
a SourceLink guarantee.

The product-local notice generator closes the final MVP 5 packaging gap without
creating a repository-wide licensing subsystem. It walks the Cargo
`wasm32-unknown-unknown` normal-library graph rooted at
`tokimu-asset-viewer-wasm`, excluding dev, build, native-only, and
proc-macro-only packages. The current closure contains 87 third-party library
packages and retains 50 deduplicated exact license/NOTICE texts. Every inventory
row records the Cargo checksum or pinned local source, declared expression,
selected branch, repository, retained-text hash, provenance, and explicit
release-WASM closure role.

Disjunctive expressions select MIT only when an exact upstream MIT text exists;
conjunctive expressions retain every branch. Unknown expressions, absent or
ambiguous texts, stale generated output, unused supplements, dependency drift,
and changed or missing supplements fail verification. Nine published crate
archives omitted their selected text. Those cases use hash-pinned files from
the exact upstream VCS revision. `hexf-parse 0.2.1` was the exceptional witness:
its tag and crate metadata declare CC0-1.0 but contain no license file, so the
supplement pins Creative Commons' official CC0 1.0 legal code and records both
facts instead of attributing the repository's later 0BSD file retroactively.

Candidate `0.0.0-mvp1.notices` passed package inspection with the generated
notice at the NuGet root. A uniquely versioned clean install/publish also passed
without a product project reference. The package's other shipped files were
audited separately: its JS, declarations, .NET component, and styles are
Tokimu-authored, while wasm-bindgen-generated glue is covered by the retained
Rust dependency entry. The drift falsifier rejects stale notice output and
changed or missing pinned supplement bytes.

The complete `cargo test --workspace` run passes, including the new product
adapter. Focused native strict Clippy, `wasm32-unknown-unknown` check, Rust
formatting, both .NET format checks, Node lifecycle tests, package verification,
clean-consumer publish, and `git diff --check` also pass. Strict WASM Clippy
remains blocked by the previously retained WGPU `Arc` target warnings; this
slice does not reinterpret or suppress them.

The provisional session observation now carries an explicit capability record
instead of asking hosts to infer support from method presence. MVP 1 reports
SVG/GLB load, replacement, unload, DPI-aware resize, and canvas-local
focus/pointer capture. It explicitly reports manifest, target IDs, picking,
PNG capture, and console support as unavailable. The same observation carries
canvas-local focus-request, capture, release, and active-capture counts; these
are adapter-ownership evidence, not camera-control semantics. The Node witness
freezes these values and the clean NuGet consumer compiles a package-only
refresh/readout path for manual live confirmation.

## Final Live Capability And Input Witness

The uniquely versioned package-only host reported the explicit capability
record in Edge and retained the cyan diagnostic triangle. Six real canvas
pointer cycles then produced `focus-requests=6`, `captures=6`, `releases=6`,
and `active-captures=0`. The absence of visual motion is expected: MVP 1 owns
canvas-local focus and pointer lifetime, while pan, orbit, selection, and other
controls remain gated to MVP 2.

## Remaining MVP 1 Work

None. MVP 1 is complete for its bounded host-session and selected SVG/GLB
profiles. This does not start MVP 2 or stabilize the provisional package API.

The live SVG/GLB pixel witness, failed-successor preservation, provider-set
turnover, logical pressure counts, and independent disposal are accepted.
The package-only non-root browser host, current-candidate triangle, and external
terminal closure are also accepted. Physical reclamation remains outside this
MVP claim.
