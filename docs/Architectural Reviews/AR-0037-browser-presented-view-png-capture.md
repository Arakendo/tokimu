# AR-0037: Browser Presented-View PNG Capture

| Field | Value |
| --- | --- |
| Status | Closed -- Accepted provisional maximum-bounds package extension; no ADR |
| Opened | 2026-08-29 |
| Last reviewed | 2026-08-29 |
| Scope | Asset Viewer browser adapter / capture transaction |
| Trigger | The Asset Viewer can present bounded 2D and 3D content, but Gate C withholds PNG capture until capture authority, state, bounds, and result semantics are selected. |
| Related ADRs | ADR-0003, ADR-0017, ADR-0018, ADR-0019 |
| Related evidence | Asset Viewer MVP 1-3 browser evidence; MVP 7 PNG/CGM/FBX presentation evidence |
| Admission exception | None |

## Architectural Question

May the browser Asset Viewer expose a bounded asynchronous PNG of the last
committed presented viewport through browser canvas capture, or must Tokimu own
a GPU readback or dedicated re-render transaction to preserve state,
background, size, and diagnostic guarantees?

## Context

The current session owns a caller-mounted browser WebGPU canvas, one
authoritative resource set, committed presentation and view observations, and
explicit complete/partial/unavailable status. TypeScript and Blazor can observe
that state but cannot obtain image bytes.

MVP 4 asks for browser thumbnails and viewport captures. It does not authorize
server/headless rendering, deterministic cross-GPU pixels, arbitrary render
targets, or a new renderer readback API. Gate C requires the first browser
capture to name its captured state, dimensions, alpha/background, colour
space, byte and pixel ceilings, asynchronous failure behavior, and relation to
the last committed presentation.

## Trigger And Evidence

- The same browser viewer presents selected SVG, GLB, PNG, CGM, and FBX inputs.
- Resource-set replacement has an atomic committed visibility boundary under
  ADR-0018; failed replacement preserves the prior presentation.
- Target presentation overrides submit through the current scoped resource set.
- The canvas backing dimensions already follow bounded CSS/DPI resize.
- Presentation completeness and warnings are committed in the manifest.
- Browser terminal outcomes are externally observed under ADR-0017.
- No evidence yet establishes that browser canvas encoding reliably captures
  the presented WebGPU pixels, that it preserves alpha as intended, or that a
  requested rescale has acceptable filtering and memory behavior.

## Ownership Analysis

- Tokimu owns which committed viewer state is eligible for capture, request
  bounds, completeness/warning attribution, and success/failure observation.
- The browser adapter may own HTML canvas encoding mechanics and Blob/byte
  transport.
- The renderer owns provider submission, but does not yet own a general texture
  readback or capture service.
- The application owns thumbnail caching and whether partial results are
  acceptable.
- Capture must not acquire source-format parsing, durable asset identity,
  server filesystem access, or physical GPU reclamation authority.

## Dependency Direction

```text
committed viewer state + presented canvas
  -> bounded browser capture adapter
  -> PNG Blob / bytes + capture observation
  -> TypeScript / Blazor consumer
```

No browser canvas, Blob, or JavaScript promise may enter Tokimu engine crates.

## Alternatives Considered

### Alternative A: Capture The Already-Presented Canvas

- Benefits: smallest browser-only mechanism; observes the caller-visible
  viewport; no renderer readback API or second render authority.
- Costs: browser encoding and canvas capture behavior need live evidence;
  resizing may require a second browser canvas; physical completion is not
  directly observed.
- Failure mode: capture returns cleared, stale, transparent, or implementation-
  dependent pixels while claiming the committed view.

### Alternative B: Read Back A WGPU Texture And Encode It

- Benefits: explicit provider completion and pixel ownership can be modeled.
- Costs: introduces staging buffers, mapping, row-layout handling, encoder
  ownership, and provider-specific completion behavior not otherwise required.
- Failure mode: a thumbnail request grows into a general renderer readback API
  without independent pressure.

### Alternative C: Re-Render Into A Dedicated Capture Target

- Benefits: explicit requested dimensions, camera, and background; avoids
  scaling a viewport snapshot.
- Costs: requires an additional surface/texture and a second rendering
  transaction whose consistency with the live committed set must be proven.
- Failure mode: live and capture views diverge or capture observes a partially
  staged set.

### Alternative D: DOM Or Browser Screenshot Capture

- Benefits: can include overlays and surrounding UI.
- Costs: captures product chrome rather than Tokimu presentation and is not an
  embeddable viewer operation.
- Failure mode: a screenshot is mislabeled as a renderer/view capture.

## Findings

1. The first experiment must be corpus-private and fixed to the current canvas
   backing dimensions. Requested rescaling is a later experiment.
2. The candidate capture may begin only while the session has committed
   presentable content; `unavailable` must reject before encoding.
3. Its result must snapshot the current content revision, view observation,
   presentation status, and warnings before asynchronous encoding starts.
4. The first ceiling is checked pixel count before calling the browser encoder;
   encoded bytes receive a second ceiling before being returned.
5. Browser cancellation cannot be promised merely because the caller abandons
   a Promise. The first experiment may report non-cancellable browser encoding;
   stable cancellation remains unselected.
6. Alpha/background and colour-space claims must describe observed output, not
   infer them from the source image or future capture policy.
7. Server/headless PNG generation is a separate provider/hosting decision.
8. Edge/WebGPU run `35872-1788043984916702600` captured the committed SVG and
   GLB canvases at `998x360`. Both decoded as fully opaque PNGs, retained their
   committed camera/revision, and contained non-background pixels.
9. The SVG capture encoded to 7,169 bytes with background RGBA
   `[245,247,250,255]`; the GLB capture encoded to 7,701 bytes with background
   RGBA `[6,9,13,255]`. Both remained below the experimental 16,777,216-pixel
   and 33,554,432-byte ceilings.
10. The partial GLB capture retained its target-scoped
    `glb-material-presentation-deferred` warning. The experiment did not turn a
    partial viewport into a complete thumbnail claim.
11. Unavailable state rejected before encoding. After a malformed successor
    rejected, the SVG capture retained content revision `3` and the exact
    encoded fingerprint `8487ea31`.
12. Browser canvas encoding offers no demonstrated cancellation mechanism, and
    physical GPU completion remains unobserved.
13. The package implementation exposes Blob and bounded-byte transports over
    the same capture observation. It does not add a renderer readback API.
14. Edge run `16972-1788044944918764400` completed with the package Blob path
    for complete SVG and partial GLB views. Edge run
    `51420-1788045068677628000` completed through a clean NuGet-only Blazor
    consumer: C# received a 10,446-byte complete SVG PNG and a 15,683-byte
    partial GLB PNG carrying the deferred-material warning.
15. The first clean-consumer attempt, `37324-1788044851543783700`, closed as a
    structured importer-stage failure because its authored SVG omitted the
    required `viewBox`. Correcting that fixture did not change capture behavior.
16. Exact requested dimensions are not a neutral extension. Stretch distorts
    the viewport, cover-crop removes visible content, contain-fit needs a new
    bar/background policy, and resizing the live canvas mutates presentation.
17. An aspect-preserving `maxWidth`/`maxHeight` constraint can instead derive a
    smaller PNG from the committed capture without changing its content,
    camera, background, or live surface. Whether that is sufficient for the
    thumbnail-grid caller requires corpus evidence.
18. Edge/WebGPU run `39364-1788046522929002600` exercised that hypothesis for
    both selected views. Each `998x360` capture became `320x115`; SVG encoded to
    1,689 bytes and GLB to 1,970 bytes. Both decoded with alpha range 255-255,
    did not upscale, and did not mutate the live canvas.
19. The experiment uses browser 2D-canvas default resampling. It establishes
    operational suitability for thumbnail bounds, not a cross-browser filter
    or pixel-identity guarantee.
20. The first package implementation tried to draw the live WebGPU canvas
    directly into a smaller 2D canvas. Edge run `49460-1788047333572567100`
    completed but decoded both thumbnails with alpha range 0-0 and identical
    1,280-byte output. The result correctly falsified that implementation
    mechanism; it did not satisfy the admitted presentation claim.
21. The corrected package first encodes the committed viewport, then decodes
    and downsamples that snapshot. Edge run `45788-1788047433869396600`
    completed externally: SVG and GLB both produced `320x115` output from
    `998x360` sources with alpha range 255-255, at 2,034 and 2,433 bytes. The
    partial GLB warning remained attached and the live canvas did not change.
22. Clean NuGet-only Blazor consumer run `32168-1788047679883547200`
    completed externally after C# supplied `AssetViewerPngCaptureOptions` with
    `320x200` maxima and validated bounded SVG and partial GLB results. The
    consumer has no product project reference.

## Disposition

Accepted as a provisional Asset Viewer product/browser-adapter transaction.
`capturePng()` may encode the current committed viewport at its existing canvas
backing dimensions or accept optional `maxWidth` and/or `maxHeight` bounds. A
bound fits the encoded result within the supplied axis while preserving aspect
ratio and only downscaling. It never implies an exact dimension. Capture must
return bounded bytes plus source/output dimensions, revision, camera,
completeness, and warning observations. No ADR is required because no renderer
or engine contract changes. Exact-size stretch, crop, letterbox/padding,
background policy, live resize, dedicated re-render, upscaling, cancellation,
server/headless generation, renderer readback, and compatibility stability
remain unadmitted.

## Consequences

- The package may encode the current canvas directly for unscaled capture. A
  downscale must derive from that committed encoded snapshot rather than draw
  the live WebGPU canvas directly into a 2D canvas.
- One supplied maximum constrains only that axis; two supplied maxima fit
  within both. Larger maxima leave the current dimensions unchanged.
- Any transparent-output, stale-frame, or browser/provider inconsistency is an
  architectural finding, not permission to silently composite or re-render.
- Physical GPU completion and reclamation remain unobserved unless a provider
  reports them explicitly.

## Required Follow-Up

- [x] Capture one committed 2D view at its current backing dimensions.
- [x] Capture one committed 3D view at its current backing dimensions.
- [x] Validate PNG signature, dimensions, decoded alpha/background samples,
      pixel ceiling, and encoded-byte ceiling.
- [x] Prove unavailable state rejects and failed successor load preserves the
      captured committed revision.
- [x] Record browser terminal closure; provider diagnostics remain limited to
      the existing viewer observation rather than a new capture channel.
- [x] Review whether Alternative A earns a provisional package transaction.
- [x] Admit the narrow Blob and C# bounded-byte package transports.
- [x] Test aspect-preserving downscale-only `maxWidth`/`maxHeight` output for
      complete 2D and partial 3D captures without changing the live canvas.
- [x] Decide whether maximum bounds are sufficient for the thumbnail-grid
      consumer or whether exact-size output needs a separate policy review.

## Reopening Triggers

- canvas encoding cannot capture the WebGPU presentation reliably;
- explicit output dimensions require re-render rather than bounded resampling;
- alpha or colour-space behavior differs across target browsers;
- a server/headless consumer requests the same operation; or
- capture requires renderer-private access or weakens resource-set authority.

## Review History

### Cycle 1 -- 2026-08-29

- Status entering review: Proposed
- New evidence: Asset Viewer committed-state, lifecycle, multi-format, and
  partial-presentation evidence; no capture execution yet.
- Participants or reviewers: project maintainer and implementation agent.
- Findings: current-canvas capture is the smallest honest experiment; stable
  API and requested-size semantics remain unselected.
- Disposition: Incubating; authorize Alternative A experiment only.
- Resulting ADR or documentation change: none.

### Cycle 2 -- 2026-08-29

- Status entering review: Incubating
- New evidence: live Edge/WebGPU run `35872-1788043984916702600` captured one
  complete SVG view and one partial GLB view, validated decoded output, rejected
  unavailable state, and preserved an exact capture after failed replacement.
- Participants or reviewers: implementation agent; maintainer review pending.
- Findings: current-canvas capture is viable for fixed-current-viewport opaque
  PNG output; requested sizing, cancellation, and headless generation remain
  unproven and separable.
- Disposition: Under Review; package admission pending.
- Resulting ADR or documentation change: none.

### Cycle 3 -- 2026-08-29

- Status entering review: Under Review
- New evidence: package Blob run `16972-1788044944918764400`; clean NuGet-only
  Blazor byte-transport run `51420-1788045068677628000`; 23 browser lifecycle
  tests including unavailable and pixel-limit rejection.
- Participants or reviewers: project maintainer and implementation agent.
- Findings: the narrow fixed-current-viewport transaction survives both
  TypeScript and C# package boundaries without renderer authority.
- Disposition: Closed -- Accepted as a provisional product/browser-adapter
  transaction; no ADR.
- Resulting ADR or documentation change: Asset Viewer MVP 4 package API and
  evidence updates.

### Cycle 4 -- 2026-08-29

- Status entering review: Closed -- Accepted product-local transaction
- New evidence: consumer pressure for requested thumbnail dimensions; live
  Edge/WebGPU experiment `39364-1788046522929002600`; corrected package run
  `45788-1788047433869396600`; and clean NuGet-only C# consumer run
  `32168-1788047679883547200` for complete SVG and partial GLB.
- Participants or reviewers: project maintainer and implementation agent.
- Findings: exact dimensions conflate scaling, crop, background, and live-view
  mutation. Maximum aspect-preserving bounds are the narrowest separable
  hypothesis and passed without live-surface mutation.
- Disposition: Closed -- Accepted as a provisional maximum-bounds package
  extension; no ADR. Exact-size output remains a separate reopening trigger.
- Resulting ADR or documentation change: Asset Viewer package API, TypeScript
  declarations, C# wrapper, tests, and MVP 4 evidence updated.

## References

- `docs/Plans/Asset-Viewer/embeddable-wasm-cad-asset-viewer.md`
- `docs/Plans/Asset-Viewer/Evidence/mvp-0-boundary-readiness-and-packaging-evidence.md`
- `docs/ADR/ADR-0017-observable-terminal-failure-and-host-crash-conformance.md`
- `docs/ADR/ADR-0018-atomic-staged-render-resource-set-replacement.md`
