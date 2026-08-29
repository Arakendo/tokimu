# Asset Viewer MVP 7 FBX Static Presentation Evidence

| Field | Result |
| --- | --- |
| Status | Complete for three selected static-triangle profiles |
| Import authority | `fbx-corpus` source records and explicit source-to-prepared derivation |
| Product authority | Incubating Asset Viewer adapter; not a provider-neutral model contract |
| Provider | Browser WebGPU through the ordinary resource-set session |
| Completeness | Partial; retained source appearance and organization are not fully presented |

## Demonstrated Profiles

| Fixture | Encoding | Prepared result | Manifest targets | Omitted source meaning |
| --- | --- | ---: | ---: | --- |
| `maya_cube_7500_ascii.fbx` | ASCII 7500 | 12 triangles | 1 | scene organization and appearance |
| `max_edge_visibility_7500_ascii.fbx` | ASCII 7500 | 48 triangles | 2 | visible-edge information |
| `blender_suzanne_multimaterial_7400_binary.fbx` | binary 7400 | 968 triangles | 1 | multiple material appearances |

The Rust/WASM adapter accepts only these three named profiles and checks the
expected mesh and triangle inventories before committing presentation. It uses
the existing FBX byte decoders, source-scene resolver, and static-geometry
lowering. TypeScript dispatches bytes and presents results; it does not parse
FBX or manufacture model meaning.

Each prepared source geometry becomes one revision-scoped `mesh-primitive`
target. The target path retains its FBX geometry source ID, and an importer-
resolved model relationship is reported when present. These are provisional
session identities, not durable asset, model, mesh, or provider identities.

All three results are deliberately `partial`. The viewport and manifest use a
plain-language warning that names the omitted meaning. No material, texture,
edge, hierarchy evaluation, deformation, or animation behavior is invented.
Suzanne's encoding-local source name is not safe for the provisional manifest;
the display name is omitted with the existing `source-name-omitted` warning
while its numeric-source-derived target ID remains stable for the revision.
The legacy `maya_cube_6100_ascii.fbx` source remains excluded because its named
connection graph is unresolved and therefore cannot authorize a successful
preview.

## Browser And Replacement Evidence

External terminal-observer run `28828-1788040443602881500` completed with:

- all three selected FBX files decoded, prepared, committed, and presented;
- the expected `1`, `2`, and `1` manifest target counts;
- partial status and `fbx-static-shape-preview-incomplete` warnings;
- 3D orbit and fit operations through the existing view controls;
- continued CGM, SVG, PNG, and GLB exercise in the same viewer session;
- 38 load attempts, 33 committed loads, 5 injected failures, and 2 unloads;
- the disposal probe removing its canvas; and
- one live viewer canvas remaining at terminal completion.

Later mixed-format run `14856-1788041353254922600` repeated all three FBX
profiles and added an explicit FBX-to-PNG-to-GLB transition. It completed after
42 load attempts, 37 committed loads, 5 injected failures, and 2 unloads.

Two earlier launches (`41056-1788040299992622700` and
`43464-1788040370682990800`) never acknowledged the page and were classified
as unresolved disappearances. Their Edge logs report repeated GPU-process exits
during restricted startup. They remain failed observations under ADR-0017 and
are not attributed to FBX or rewritten as successful runs. The subsequent
properly authorized GUI launch used a fresh profile and completed.

Physical GPU reclamation and full FBX presentation remain unobserved.

Fresh-session lifecycle runs `49368-1788040987439364100` and
`23264-1788041046227246000` completed after
exercising the Maya cube through orbit, pan, zoom, fit, reset, DPI-aware resize,
malformed and 64 MiB-plus-one-byte rejection, unload, successor reload, and
disposal. Both rejected candidates preserved the previous manifest and content.
The latter retained the compact terminal summary: canvas width changed from
`480` to `640` device pixels, both rejection flags were true, the reload
committed revision `3`, disposal left zero probe canvases, and the page retained
exactly one user-facing viewer canvas.

Two structured failures during construction remain retained as ordinary test
findings. Run `47428-1788040878719385900` showed that rejecting an entire file
for an unsafe optional display name was too strong; the adapter now omits that
name with an attributed warning. Run `46028-1788040947908746400` showed that a
`hidden` disposal probe has no layout box and therefore cannot prove resize;
the probe now receives an off-screen, invisible layout box during the check.
Neither failure was counted as successful lifecycle evidence.

## Validation

- release WASM build and binding generation completed;
- `cargo test -p tokimu-asset-viewer-wasm` passed (`7` tests);
- `cargo test -p fbx-corpus` passed its unit, selection, mutation, and budget
  suites;
- `cargo test --workspace` passed;
- browser session lifecycle tests passed (`22` tests);
- the WASM target compiles with the new FBX dependency;
- package conformance rebuilt the release WASM assets, packed the prerelease
  NuGet, and verified its package-owned static-web-asset path without a product
  source-project reference;
- strict WASM Clippy remains blocked only by the seven previously recorded
  WGPU `Arc` warnings outside this slice.

## Deliberate Exclusions

- a canonical or provider-neutral model artifact;
- FBX transform, hierarchy, material, texture, edge, skin, morph, or animation
  presentation;
- arbitrary FBX files beyond the three selected witnesses;
- durable source identity or persistence vocabulary;
- PNG capture or thumbnail metadata conformance.
