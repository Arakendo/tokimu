# Tokimu Asset Viewer Package Conformance

This is the black-box downstream consumer for the maintained
[`products/tokimu-asset-viewer`](../../../products/tokimu-asset-viewer/README.md)
deliverable.

The first conformance slice is an executable ASP.NET Core / interactive Blazor
host which references only the locally packed `Tokimu.AssetViewer.Blazor`
NuGet candidate. Run `verify-package-consumer.ps1` to rebuild the package,
restore the clean consumer, publish it, and verify that the package-owned
JavaScript, TypeScript declarations, and WASM bindings survive static-web-asset
publication. Each run uses a unique candidate version so NuGet cannot silently
reuse an older global-cache entry.

Run `serve-package-consumer.ps1` to host the restored package at
`/tokimu-asset-viewer/`. The page emits ADR-0017-compatible heartbeat and
terminal records when launched through `hello-browser-terminal-observer`.
Package JS/WASM resolution, the cyan diagnostic triangle, and external terminal
closure have passed in Edge. The current package-only gate additionally opens
the bounded console, executes `HELP` and `STATUS`, and reads its transcript
through the NuGet-provided C# component API. It then captures a complete SVG
and partial Khronos Box GLB through optional `320x200` maximum bounds, validates
both PNG signatures and downscale observations, and retains the GLB lowering
warning before reporting terminal success. Broader viewer features remain
governed by the product plan.

The consumer then copies the returned PNGs into its own bounded in-memory cache
under application record IDs and serves them through PNG-only endpoints to a
hover/focus thumbnail grid. The external observer waits until both images
decode and the partial-result badge exists. This cache is sample application
policy and is not part of the Tokimu package.

The same host mounts a second package component alongside the main viewer,
verifies its session scope differs, then disposes and removes it. Package
instances share only the asynchronous WASM module-initialization operation;
each still owns a distinct browser session scope, surface, canvas, and content
lifecycle. The external completion gate requires the probe to be gone and
exactly one ready viewer canvas to remain.

The host also prints the package's explicit MVP 1 capability record. Press and
release the pointer over the canvas, then choose **Refresh observation** to
inspect canvas-local focus/capture/release accounting. These counters prove
host ownership only; they are not pan, orbit, selection, or authoring controls.

See [DESIGN.md](DESIGN.md) for its authority and stop rule.
