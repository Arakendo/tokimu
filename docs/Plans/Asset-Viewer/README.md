# Asset Viewer Campaign

## Status

| Field | Value |
| --- | --- |
| Status | Active |
| Controlling plan | [Embeddable WASM CAD Asset Viewer And Blazor Consumer](embeddable-wasm-cad-asset-viewer.md) |
| Product home | [`products/tokimu-asset-viewer`](../../../products/tokimu-asset-viewer/README.md) |
| Conformance home | [`corpus/consumers/tokimu-asset-viewer-conformance`](../../../corpus/consumers/tokimu-asset-viewer-conformance/DESIGN.md) |
| Current gate | MVP 0 boundary, format-readiness, and package-layout audit |
| Existing prototype | `corpus/consumers/aspnet-wasm-asset-workbench` |

## Purpose

This campaign owns the sustained delivery plan for Tokimu's embeddable
browser/WASM asset viewer, Blazor NuGet package, TypeScript adapter, PNG
thumbnail workflow, and handoff-ready ASP.NET consumer sample.

The product is an actual maintained first-party consumer and a continuing
source of architectural pressure. Corpus entries retain bounded evidence; they
do not own the product implementation.

## Navigation

- The controlling plan contains MVP gates, package/API candidates, safety,
  partial-lowering, validation, and release criteria.
- `Studies/` is reserved for bounded alternatives or architectural questions
  discovered by the product.
- `Evidence/` is reserved for reviewed reports and ledgers that should remain
  beside the campaign rather than inside generated build output.

## Next Action

Run MVP 0 against the existing ASP.NET/WASM asset and presentation workbenches.
Do not move their implementation wholesale. Inventory reusable contracts,
retain incubating behavior as corpus evidence, and identify the minimum
embeddable product session and package handshake.
