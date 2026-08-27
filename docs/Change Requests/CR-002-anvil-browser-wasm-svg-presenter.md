# CR-002: Reusable Browser/WASM SVG Presenter

| Field | Value |
| --- | --- |
| Status | Open |
| Upstream | Tokimu |
| Consumer | `Anvil/Tools/KnowledgeBase` |
| Consumer adoption | Optional replacement for native browser SVG presentation |
| Pinned revision inspected | `2f70d968` (`origin/main`, 2026-08-23 inspection) |
| Local revision inspected | `1abcb81f` |
| Opened | 2026-08-23 |
| Upstream resolution | Pending |

## Request

Provide a reusable Tokimu browser/WASM contract that accepts caller-supplied
SVG bytes, lowers the supported SVG profile through Tokimu's existing
`ui-tools` provider, and presents the resulting provider-neutral vector
geometry in a caller-owned browser canvas or equivalent bounded presentation
surface.

The contract must be consumable by an ASP.NET-hosted browser application
without copying the asset-workbench consumer or depending on Tokimu's full
demo shell.

## Consumer Need

Anvil stores Knowledge Base media in its SQLite database and serves it through
authenticated APIs. PNG, JPEG, GIF, WebP, and SVG currently render through
ordinary browser image elements.

Anvil keeps image presentation behind a renderer seam so a future deployment
can choose Tokimu's data-only SVG path without changing stored URLs, Markdown,
or the media API. Native browser presentation is the current default and is
not blocked on this request. Tokimu already has most of the required evidence:

- `ui-tools::parse_svg_document_vector_records_with_viewport` lowers a bounded
  SVG profile into provider-neutral paths, paint intent, and diagnostics;
- `presentation-geometry-corpus` and the selected W3C SVG corpus exercise the
  lowering contract;
- `aspnet-wasm-asset-workbench` exports `inspect_asset`, returns a serializable
  vector preview, and draws SVG contours in a TypeScript browser shell; and
- the inspected SVG pipeline rejects unsupported external `<use>` references
  and reports unsupported or malformed features explicitly.

The missing piece for that optional renderer is a small reusable downstream
surface. The existing asset-workbench WASM artifact includes archive, raster,
glTF, FBX, CGM,
resource-session, and presentation-control behavior that Anvil does not need,
and its generated bindings are intentionally ignored. `tokimu-wasm` is a demo
application entry point rather than an SVG component API.

## Anvil Integration Requirements

- Accept SVG bytes supplied by Anvil; do not require direct database access,
  authenticated URL fetching, or knowledge of Anvil's persistence model.
- Use Tokimu's declared SVG profile and return provider-neutral presentation
  records, bounded work outcomes, and diagnostics.
- Draw Tokimu-produced geometry into an Anvil-supplied presentation surface.
- The adapter must not insert the source SVG into the DOM, create an `<img>` or
  `<object>` pointing at the source, execute scripts, resolve network
  references, read files, or silently fall back to browser-native SVG.
- Report whether input is renderable, unsupported, invalid, or over a declared
  resource limit.

These requirements apply when Anvil selects the Tokimu renderer. Anvil retains
its current native-browser renderer as a separate implementation.

## Required Behavior

### Rust/WASM boundary

- Accept a logical source name plus UTF-8 SVG bytes or text.
- Enforce explicit maximum source bytes, XML depth/events/attributes, lowered
  records, contours, flattened points, and tessellation/drawing work before
  returning a successful presentation.
- Use the existing `ui-tools` SVG importer and a declared viewport policy;
  do not add a second SVG parser.
- Return a versioned, serializable observation containing:
  - outcome (`renderable`, `unsupported`, or `invalid`);
  - resolved viewport/aspect information needed by the presenter;
  - contours and closure;
  - fill/stroke color and opacity;
  - fill rule;
  - stroke width, cap, join, miter, and admitted dash behavior;
  - stable bounded diagnostics; and
  - counts useful for consumer telemetry.
- Preserve the distinction between malformed XML, unsupported SVG semantics,
  and resource-limit rejection.
- Do not expose Rust/WASM memory views whose lifetime can outlive the call.

### Browser presentation adapter

- Provide a documented ES-module entry point suitable for an existing React or
  plain TypeScript application.
- Initialize one WASM module and reuse it across multiple SVG previews.
- Render Tokimu-produced records into a caller-supplied canvas or similarly
  isolated surface with responsive fit/letterboxing and device-pixel-ratio
  handling.
- Provide explicit loading, empty, unsupported, invalid, and renderer-failure
  outcomes; do not silently show the native SVG instead.
- Support disposal or cancellation so stale article previews cannot overwrite
  a newer selection.
- Keep the source bytes and parsed observation out of global mutable state.
- Work under an authenticated ASP.NET static-file deployment with no network
  access required by the renderer.

### Packaging and downstream pinning

- Produce reproducible JS/WASM artifacts from a documented command using the
  pinned Rust toolchain and `wasm-bindgen` version.
- State which source files are authoritative and whether generated artifacts
  are published, committed, or rebuilt by consumers/CI.
- Provide a version or exact Git revision that Anvil can pin without referring
  to a developer's local Tokimu checkout.
- Keep the reusable artifact materially narrower than the full asset
  workbench; Anvil should not pull archive, glTF, FBX, CGM, raster-decoder, or
  resource-session dependencies merely to display SVG.
- Supply license/provenance information required to redistribute the JS/WASM
  output with Anvil.

## Suggested Consumer Shape

Naming and internal design remain Tokimu-owned. One representative boundary is:

```ts
const presenter = await createTokimuSvgPresenter({
  wasmUrl: "/knowledge-base/tokimu-svg/tokimu_svg.wasm",
  limits: { sourceBytes: 8 * 1024 * 1024 }
});

const result = await presenter.render({
  canvas,
  sourceName: "architecture.svg",
  bytes,
  signal
});

if (result.status !== "renderable") {
  showDiagnostic(result.diagnostic);
}
```

An equivalent lower-level split between `inspectSvg` and `drawSvgObservation`
is acceptable if it keeps Tokimu-produced geometry authoritative and makes
lifecycle/error handling explicit.

## Non-Goals

- Anvil database access, authentication, or persistence behavior inside Tokimu.
- DOM/native-browser SVG rendering inside the Tokimu adapter. Anvil's separate
  native-browser renderer remains a valid caller-owned choice.
- Full SVG 1.1/2 conformance beyond Tokimu's declared and tested profile.
- Network resolution, linked images/fonts/stylesheets, external `<use>`, or
  script execution.
- Editing, animation, hit testing, or round-trip SVG serialization.
- Moving Anvil UI concepts into `tokimu-core`, `tokimu-runtime`, or another
  Native Ring crate.
- Requiring the asset workbench's archive and 3D format dependencies.

## Upstream Acceptance

Tokimu evidence demonstrates:

1. A small reusable WASM package can parse and present a supported SVG in a
   caller-owned browser surface without native SVG elements.
2. The package consumes `ui-tools`; it does not duplicate SVG parsing.
3. Fill, stroke, opacity, viewBox/aspect fit, transforms, `<use>` fragments,
   and clip paths either render according to the declared profile or return an
   explicit unsupported diagnostic.
4. Malformed XML, script-only input, external references, unsupported
   features, excessive nesting, excessive geometry, and oversized bytes fail
   with bounded stable outcomes.
5. Repeated renders reuse the initialized module; cancellation/disposal keeps
   stale results from replacing current presentation.
6. Browser tests verify device-pixel-ratio sizing, responsive resizing,
   transparent backgrounds, and no DOM/native-SVG fallback.
7. The generated dependency closure excludes unrelated asset-workbench format
   providers and has a documented reproducible build.
8. Native unit/corpus tests plus a real browser observation cover at least one
   selected W3C SVG fixture and one Anvil-shaped stored-media fixture.
9. Documentation defines the supported SVG profile, resource limits, result
   meanings, and browser adapter lifecycle.
10. A published revision and artifact/pinning procedure are available to the
    Anvil consumer.

## Consumer Integration Acceptance

Anvil already admits `image/svg+xml` media under its existing 8 MB
limit, serves it through authenticated endpoints with `nosniff`, renders it as
an ordinary image, preserves an `.svg` media URL classifier, and centralizes
image markup behind a renderer seam. After Tokimu publishes a satisfying
revision:

1. Add Tokimu to Anvil through a reproducible pinned dependency rather than a
   machine-local path.
2. Add the Tokimu canvas adapter as an explicit SVG renderer choice while
   retaining ordinary raster preview behavior and the current native SVG
   choice until product policy changes it.
3. Continue serving authenticated source without exposing an unauthenticated
   route.
4. Route SVG Markdown presentation through the existing renderer seam; do not
   change stored media URLs or article Markdown.
5. Surface Tokimu's unsupported/invalid diagnostics in the KB preview.
6. Verify an adopted SQLite SVG row, a new SVG upload, article save/reload, and
   cross-article cancellation in a real browser.
7. Pin the Tokimu revision/artifact and add its build or restore step to CI.
8. Run Anvil data, server, and supported-browser suites before declaring the KB
   SVG parity item complete.

## Supporting Evidence

- `corpus/lib/ui-tools/src/svg/`
- `corpus/lib/presentation-geometry-corpus/`
- `corpus/consumers/aspnet-wasm-asset-workbench/engine/src/lib.rs`
- `corpus/consumers/aspnet-wasm-asset-workbench/Client/main.ts`
- `docs/Libraries/w3c-svg-corpus-testing.md`
- `docs/ADR/ADR-0003-capability-ownership-boundary.md`
