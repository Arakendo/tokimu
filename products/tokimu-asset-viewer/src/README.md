# Asset Viewer Product Source

This directory contains the NuGet/Razor Class Library and the MVP 1 Rust/WASM
surface adapter. The browser TypeScript session binds them to a caller-owned
host without owning the page.

The current WASM adapter uses existing Tokimu renderer contracts to present a
diagnostic triangle. Do not mistake it for asset lowering. Do not place corpus
fixtures, expected evidence, or private test reach-through here. Product source
consumes reviewed Tokimu boundaries; it does not define source-format or
renderer semantics locally.
