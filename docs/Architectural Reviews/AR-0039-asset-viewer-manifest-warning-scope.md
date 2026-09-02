# AR-0039: Asset Viewer Manifest Warning Scope

| Field | Value |
| --- | --- |
| Status | Closed -- Accepted product contract; no ADR |
| Opened | 2026-09-02 |
| Last reviewed | 2026-09-02 |
| Scope | Asset Viewer product manifest / TypeScript and Blazor package contract |
| Trigger | The provisional targetless JPEG profile needs to disclose source-level colour limitations consistently, but every manifest warning currently requires an item target ID |
| Related ADRs | ADR-0005, ADR-0017, ADR-0018 |
| Related reviews | AR-0006, AR-0037 |
| Related evidence | Asset Viewer MVP 7 format evidence, local S1000D compatibility audit, JPEG scanner and live browser/package witnesses |
| Admission exception | None |

## Architectural Question

How should the Asset Viewer manifest represent warnings that apply to the
loaded source or committed presentation as a whole rather than to one
inspectable item, without weakening item identity or creating a second
completeness authority?

This review does not select a general Tokimu diagnostic model. It is limited to
the prerelease Asset Viewer manifest and its TypeScript/Blazor transports.

## Context

The current manifest gives every warning a required `targetId`. That shape was
earned by GLB, FBX, CGM, and source-name evidence in which an omitted or
approximate result could be attributed to a concrete item in the current
content revision.

The provisional JPEG route is deliberately targetless. A raster image is
presented as one committed viewport resource, but it does not manufacture an
inspectable mesh or vector-record item. The selected local JPEG witnesses have
no EXIF orientation or ICC profile, decode successfully through a bounded
baseline profile, and present through the existing sampled-raster path. The
decoder nevertheless reports unspecified colour space, and the product does
not perform ICC colour conversion. That limitation applies to the loaded
source/presentation, not to an item.

```text
loaded JPEG source
    -> bounded decode (`color_space = unspecified`)
    -> targetless sampled-raster presentation
    -> source/presentation warning required
    -> no truthful `targetId` exists
```

An empty or fabricated target ID would weaken the manifest's item-identity
contract. A viewport-only message would make UI state a second authority and
would not reliably flow into the console, authoring API, or PNG capture
metadata.

## Trigger And Evidence

- Corpus evidence: all 20 local S1000D JPEG copies decode; they represent eight
  distinct decoded fingerprints. Every witness is baseline SOF0, 8-bit YCbCr,
  has no EXIF orientation, and has no ICC profile.
- Browser evidence: all 20 provisional JPEG loads presented in an externally
  observed Edge/WebGPU run. A focused lifecycle captured a bounded PNG,
  rejected a malformed successor, preserved the last-known-good revision, and
  unloaded successfully.
- Package evidence: a unique clean NuGet-only Blazor consumer loaded the
  provisional package without a product project reference. Package and
  protected-payload audits passed.
- Existing warning evidence: every current `ViewerManifestWarning` constructor
  attributes a warning to an actual vector or mesh target. TypeScript exposes
  `targetId: string`, and JavaScript forwards it to diagnostics and capture.
- Product consistency requirement: viewport, manifest, console, authoring API,
  and PNG capture must describe the same committed completeness and warnings.
- Missing evidence: no existing targetless format exercises a source-level
  warning; no stable warning-scope vocabulary has been selected; no second
  independent product consumes such warnings.

Observed execution proves that the JPEG mechanism works. It does not prove
that its current `complete` result is honest enough to admit without an
explicit colour-management warning.

## Ownership Analysis

- The encoded-format provider owns JPEG syntax, bounded profile validation,
  decoded colour-space observation, EXIF/ICC discovery, and exact decoder
  diagnostics.
- The Asset Viewer product owns whether a committed preview is `complete`,
  `partial`, `diagnostic-only`, or `unavailable`, plus the warning attribution
  transported to its consumers.
- A manifest item ID owns identity only for an inspectable item in the current
  session/content revision. It must not be fabricated to carry source-level
  information.
- The browser UI, console, TypeScript wrapper, Blazor wrapper, and PNG capture
  consume one committed manifest result. None should independently infer a
  different completeness policy.
- The renderer owns sampled-texture execution and must not acquire JPEG,
  manifest-warning, or product-completeness semantics.
- `tokimu-core`, `tokimu-runtime`, and the provider-neutral renderer must not
  acquire this product DTO vocabulary.

The candidate meaning is frontend/product-owned warning attribution, not a new
engine diagnostic service.

## Dependency Direction

```text
source/import observation + product presentation policy
    -> one committed Asset Viewer manifest
        -> viewport warning panel
        -> bounded console diagnostics
        -> TypeScript authoring observation
        -> Blazor DTO
        -> PNG capture observation
```

The manifest may distinguish warning scope. Downstream consumers may not
reclassify provider facts or create synthetic target identity. No engine crate
depends on the product DTO.

## Alternatives Considered

### Alternative A: Nullable Target ID Implies Source Scope

- Shape: keep one warning array and change `targetId` to `string | null`; null
  implicitly means the warning applies to the source/presentation.
- Benefits: smallest serialized and migration change; current item warnings
  remain structurally similar.
- Costs: scope is inferred from absence; future session-, source-,
  presentation-, and item-level distinctions cannot be stated directly.
- Failure mode: consumers treat null as missing data or attach inconsistent
  meanings to it.

### Alternative B: Explicit Scope With Conditional Target ID

- Shape: add a narrow `scope` discriminator, initially `source` or `target`;
  source warnings carry no target ID and target warnings require one.
- Benefits: states the actual attribution; preserves item identity; one warning
  array and one completeness authority continue through every transport.
- Costs: changes the prerelease manifest schema and all typed consumers;
  runtime validation must enforce the discriminator/ID invariant.
- Failure mode: the scope vocabulary grows speculatively or consumers ignore
  the conditional relationship.

### Alternative C: Separate Source And Target Warning Collections

- Shape: add `sourceWarnings` beside the existing target-scoped `warnings`.
- Benefits: makes target IDs remain unconditionally required in their current
  collection; consumers cannot confuse the two serialized shapes.
- Costs: duplicates collection/transport/presentation logic and makes global
  ordering less obvious.
- Failure mode: viewport, console, capture, and authoring surfaces omit one
  collection or disagree about ordering/completeness.

### Alternative D: Create A Synthetic Raster Target

- Shape: manufacture an item solely so the warning has a `targetId`.
- Benefits: no warning DTO change; might later enable raster inspection.
- Costs: claims item identity, picking, bounds, or authoring meaning that the
  targetless raster profile has not earned.
- Failure mode: a diagnostic workaround becomes accidental durable raster-item
  semantics.

### Alternative E: Keep The Warning Outside The Manifest

- Shape: display a UI notice or emit a console diagnostic without changing the
  committed manifest.
- Benefits: no package DTO change.
- Costs: creates multiple completeness authorities; capture and API consumers
  can report `complete` while the viewport reports a limitation.
- Failure mode: the warning disappears in non-visual consumers or after
  capture, replacement, or package transport.

### Alternative F: Do Not Admit JPEG Yet

- Shape: retain the successful mechanism as evidence but keep JPEG disabled at
  product intake.
- Benefits: preserves the current target-only contract and avoids premature
  scope vocabulary.
- Costs: withholds a bounded working format from the consumer product.
- Failure mode: product admission remains unnecessarily behind demonstrated
  decoder/provider capability, or a later caller repeats the same workaround.

## Findings

1. A targetless warning is not a malformed target warning. It has different
   attribution and should be represented honestly if admitted.
2. Warning scope and `presentationStatus` are one committed product result.
   Splitting source warnings into UI-only state would violate that authority.
3. Synthetic or empty target IDs are falsified by the existing meaning of item
   identity and must not be used as compatibility placeholders.
4. This pressure does not require a renderer, kernel, general diagnostic, or
   durable asset-identity contract.
5. Alternative B is the leading hypothesis because it makes attribution
   explicit while preserving one ordered warning stream. It must remain narrow
   to `source` and `target` until other scopes are evidenced.
6. Alternative A is mechanically smaller but encodes semantics as absence.
   Alternative C is honest but introduces parallel result channels and ordering
   obligations that the current caller does not require.
7. JPEG admission should remain provisional until the chosen shape is applied
   consistently to Rust serialization, JavaScript, TypeScript, C#, warning UI,
   console diagnostics, capture metadata, tests, and package evidence.
8. The selected local files only justify a warning about unspecified source
   colour interpretation and unavailable ICC conversion. They do not justify
   general EXIF, ICC, CMYK, progressive, arithmetic, or higher-precision JPEG
   support.

## Disposition

Accepted as a prerelease Asset Viewer product-manifest contract. Alternative B
adds an explicit `source` or `target` scope to the single ordered warning
stream. A source warning omits `targetId`; a target warning requires an ID that
resolves in the current content revision. The manifest schema advances to
`tokimu-asset-viewer-manifest-mvp2-v2`. No ADR is required because the contract
remains product/frontend-owned and does not change an engine or renderer
boundary.

## Consequences

- The bounded JPEG profile may be admitted as `partial` with its source-scoped
  colour-management warning.
- Current target warnings and item identity remain unchanged during review.
- Any accepted migration must bump the prerelease manifest schema rather than
  silently changing the meaning of the existing shape.
- Warning ordering, status derivation, capture snapshots, and failed-successor
  preservation must remain deterministic.
- GIF, SWF, CGM structural admission, colour conversion, physical GPU
  reclamation, and general image capability admission remain separate.

## Required Follow-Up

- [x] Record the targetless JPEG evidence and current target-only invariant.
- [x] Compare nullable, explicit-scope, split-collection, synthetic-target,
      UI-only, and non-admission alternatives.
- [x] Obtain maintainer disposition for the warning representation.
- [x] Bump the prerelease manifest schema and update Rust,
      JavaScript, TypeScript, C#, UI, console, capture, and package transports.
- [x] Prove target warnings still require a current item ID and source warnings
      cannot carry one.
- [x] Mark JPEG `partial` with one plain-language source warning and verify that
      the same committed warning reaches viewport, manifest, console, and PNG
      capture.
- [x] Repeat failure-containment, package-only install, protected-payload, and
      externally observed browser closure gates.
- [x] Return to AR-0034 structural CGM admission only after this product-result
      gate is closed or JPEG is explicitly parked.

## Reopening Triggers

After disposition, reopen when:

- a warning applies to a session or presentation state that is neither source
  nor item scoped;
- another product independently needs the same warning representation;
- a consumer cannot enforce or transport the selected scope/target invariant;
- capture or replacement observes warnings from the wrong content revision;
- source-level limitations no longer make the admitted JPEG preview partial;
  or
- the manifest is promoted from a prerelease product DTO into a shared Tokimu
  contract.

## Review History

### Cycle 1 -- 2026-09-02

- Status entering review: Proposed
- New evidence: bounded scan of 20 local JPEG files; 20 successful provisional
  browser presentations; focused capture/failure/unload lifecycle; clean
  package-only consumer; and audit of the current target-only warning shape.
- Participants or reviewers: implementation agent; maintainer review pending.
- Findings: the provider mechanism works, but its colour-management limitation
  is source scoped and cannot be represented without weakening the current DTO
  or creating a second authority.
- Disposition: Under Review; Alternative B is the leading candidate and JPEG
  admission remains provisional.
- Resulting ADR or documentation change: AR-0039 opened; no ADR or stable API
  change.

### Cycle 2 -- 2026-09-02

- Status entering review: Under Review
- New evidence: maintainer acceptance of Alternative B; manifest schema v2
  implementation; Rust and browser invariant tests; package DTO/hash
  verification; uniquely versioned clean consumer package
  `0.0.0-local.ar0039-v2`; protected-payload audit; and externally observed
  Edge/WebGPU run `5912-1788363077391287400`.
- Participants or reviewers: project maintainer and implementation agent.
- Findings: one explicit warning stream preserves completeness authority. The
  live run carried the same source warning through the partial manifest,
  visible viewport panel, null-target console diagnostic, and 320×180 PNG
  capture, then preserved it after a malformed successor.
- Disposition: Closed -- Accepted as a prerelease product contract; no ADR.
- Resulting ADR or documentation change: manifest schema
  `tokimu-asset-viewer-manifest-mvp2-v2`, package DTO migration, and narrow JPEG
  partial-presentation admission.

## References

- `docs/Architectural Reviews/AR-0006-raster-image-requirement-pipeline.md`
- `docs/Architectural Reviews/AR-0037-browser-presented-view-png-capture.md`
- `docs/Plans/Asset-Viewer/embeddable-wasm-cad-asset-viewer.md`
- `docs/Plans/Asset-Viewer/Evidence/mvp-7-format-capabilities.md`
- `docs/Plans/Asset-Viewer/Studies/local-s1000d-asset-viewer-compatibility-audit-and-action-plan.md`
- `products/tokimu-asset-viewer/src/tokimu-asset-viewer-wasm/src/lib.rs`
- `products/tokimu-asset-viewer/src/Tokimu.AssetViewer.Blazor/wwwroot/tokimu-asset-viewer.d.ts`
