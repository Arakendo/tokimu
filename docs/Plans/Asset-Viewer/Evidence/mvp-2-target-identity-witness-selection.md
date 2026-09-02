# Asset Viewer MVP 2 Target-Identity Witness Selection

## Record

| Field | Value |
| --- | --- |
| Status | Bounded provisional manifest and lookup experiment complete |
| Date | 2026-08-29 |
| Authority | Current-session presentation inspection only; no durable asset, canonical model, or cross-import identity |
| Related review | AR-0011 remains incubating |

## Identity Scope

The first viewer manifest may address only presentation units already retained
by the selected importer profiles. Every ID is scoped to one viewer session and
one successfully committed content revision. Replacing or unloading content
invalidates every prior target before lookup.

The IDs do not promise stability across changed source bytes, importer
versions, sessions, package versions, preparation policies, or future source
profiles. A CAD host must continue to use its own database identity.

## Selected Witnesses

### SVG vector records

The bounded SVG adapter already emits ordered `SvgVectorRecord` values and
retains an exact source span and transformed bounds for each record. The first
manifest therefore addresses each prepared record as:

```text
vector-record:session/<session-scope>/revision/<content-revision>/svg/record/<ordered-record-index>
```

The ordered index is importer-local evidence for the current source revision,
not an SVG element ID. The selected fixture has four independently prepared
records, making it sufficient to prove enumeration and exact-ID lookup without
inventing source names.

### GLB mesh primitive

The bounded GLB adapter admits exactly one triangle-list primitive and exactly
one usable rigid-affine scene instance. The importer already retains
`PrimitiveLocation { mesh, primitive }`; the first manifest therefore
addresses the prepared presentation unit as:

```text
mesh-primitive:session/<session-scope>/revision/<content-revision>/glb/mesh/<mesh-index>/primitive/<primitive-index>
```

An optional source-facing name may come from the one admitted scene node, but
the name remains inspection metadata and never becomes the selection key.
Multiple instances remain rejected by the existing profile, so this identity
does not silently collapse distinct renderables.

## Manifest Boundary

The manifest is a versioned product-private observation containing:

- content revision and source-format observation;
- presentation completeness for the bounded admitted profile;
- current-revision target ID, kind, optional source name, prepared bounds, and
  narrowly reported operations; and
- explicit authority text denying durable or canonical identity.

The implementation reuses the corpus-private `PresentationTargetId` validator
for provider-neutral kind/key construction. It does not promote that corpus
crate, add a canonical asset/model type, or change renderer handles.

## Required Falsifiers

- A failed replacement leaves the prior revision and manifest authoritative.
- Successful replacement invalidates old revision-scoped references before
  target lookup.
- Unload produces an empty manifest at a new revision.
- Exact IDs are unique within one manifest.
- Unknown IDs and duplicate source-name lookup reject deterministically.
- TypeScript and C# receive observations only; neither parses SVG or GLB
  source grammar.

## Deferred Meaning

Hierarchy schemas, durable object IDs, material/animation/deformation identity,
cross-version stability, persistent database keys, and a general Tokimu model
remain outside this experiment and remain governed by AR-0011.

## Implemented Observation

The product-private WASM adapter now emits schema
`tokimu-asset-viewer-manifest-mvp2-v1`. That historical schema was superseded
by AR-0039's `tokimu-asset-viewer-manifest-mvp2-v2`, which adds explicit
source/target warning scope without changing target identity. The TypeScript and C# surfaces expose
that observation without parsing source grammar. Resolution accepts an exact
current target ID or a unique bounded source name and rejects foreign-session,
stale-revision, unknown, and ambiguous references before target lookup.

Successful replacement commits a new content revision and manifest. Failed
replacement preserves the exact prior manifest object. Unload advances the
revision and commits an empty `unavailable` manifest. Caller-supplied file
names and source names are bounded and reject or produce an attributed warning
rather than entering the observation unchecked.

The selected `BoxTextured.glb` witness is safely presented with
`presentationStatus = partial` and the target-scoped structured warning
`glb-material-presentation-deferred`. Vertex-colour meaning remains rejected
under AR-0036, and deformation inputs remain outside the bounded GLB profile;
neither is silently discarded behind a `complete` claim.

The session now also renders a persistent `role=status` viewport panel from
this same committed warning. It remains visible while partial content is
authoritative, clears on unload, and does not create a second lowering-status
source of truth. Edge/WebGPU run `35640-1788026709600900400` completed after
asserting the visible target-attributed warning for `BoxTextured.glb`.

## Validation Evidence

- six Rust product-adapter tests pass, including session/revision identity;
- strict product-adapter Clippy passes (Cargo reports only its filesystem
  hard-link cache fallback);
- sixteen browser-session tests pass, including failure preservation, layered
  presentation operations, and all
  target-resolution rejection classes;
- the release WASM binding build and Blazor project build pass;
- the local NuGet candidate contains the version-matched JavaScript, TypeScript
  declarations, WASM module, WASM bytes, and .NET assembly; and
- Edge/WebGPU run `45264-1788025712778496500` completed through the observer
  outside the page failure domain with reason
  `asset-viewer-mvp2-live-manifest-witness`.

An earlier observed run (`43264-1788025349450886200`) rejected structurally
because JavaScript supplied a Number to a generated `u64`/BigInt binding. The
session scope was narrowed to a checked `u32`; the completed run above proves
the repaired browser boundary. The failure is retained as interop evidence,
not rewritten as a WebGPU failure.

The follow-on picking refinement retains the current prepared triangles in the
product session and performs a CPU ray test using the same current camera. It
does not add renderer picking authority or parse source grammar in TypeScript.
Both the SVG record-center witness and the GLB center-ray witness resolve to
the same current target returned by exact manifest lookup. Edge/WebGPU run
`37780-1788026318127570000` completed with the outside-page observer and the
explicit reason `asset-viewer-mvp2-live-manifest-and-picking-witness` after
exercising both hit paths, replacement pressure, and the partial GLB witness.

The first view-control refinement keeps camera state product-private. It
provides bounded 2D pan/zoom/fit and 3D orbit/pan/zoom/fit/reset operations,
updates the existing current-set camera, and leaves the source observation,
manifest object, target IDs, and content revision unchanged. Edge/WebGPU run
`34516-1788027006767420700` completed after executing the SVG and GLB control
profiles and restoring each fit/reset view.

The session-owned toolbar exposes pan, zoom, fit, reset, and GLB-only orbit
buttons. Canvas-local unmodified arrow/zoom/fit/reset keys are handled; orbit
uses Shift+Arrow. Ctrl, Meta, and Alt chords are ignored before command
selection and are not prevented. Edge/WebGPU run
`35876-1788027461681446200` completed after asserting SVG orbit controls were
disabled, GLB orbit controls were enabled, an ordinary Arrow key was owned,
and Ctrl+W remained browser-owned without changing view state.

The presentation refinement composes the existing provider-neutral
`presentation-control` layers with set-scoped per-draw material overrides. It
does not mutate imported source facts, replace source materials, or expose a
raw renderer/backend route. Equal SVG source colors deliberately share one
source material (four records, two materials), while two targets using that
shared material receive independent tint overrides. The live witness also
proves visibility, reset, hotspot-over-selection precedence, and that clearing
selection preserves independently owned hotspot state. Opacity rejects
explicitly because transparent ordering and depth behavior remain unproven.
Edge/WebGPU run `45888-1788028643927446600` completed through the outside-page
observer with reason
`asset-viewer-mvp2-live-manifest-picking-warning-view-and-presentation-witness`.
