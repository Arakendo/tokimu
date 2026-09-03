# PBR/Material MVP 1 Provider Experiment

Date: 2026-09-02  
Review: AR-0040 Cycle 3  
Authority: corpus-private provider evidence; not a stable material contract

## Implemented Boundary

Feature `tokimu-render/experimental-material-factors` adds one fixed opaque 3D
pipeline and one 32-byte material uniform containing:

- linear base-colour factor (`vec4<f32>`, alpha required to equal one);
- metallic factor (`f32` in `[0, 1]`);
- perceptual roughness factor (`f32` in `[0, 1]`); and
- two padding floats owned by the provider layout.

The feature depends on AR-0038's experimental world-directional light. The
shader uses the MVP 1 CPU reference's GGX/Schlick calculation and pins a fixed
`+Z` viewer direction. It introduces no texture, sampler use, environment term,
normal map, AO, emissive input, transparency, material graph, generic packing,
or factor-update transaction.

Each factor value is associated with the existing `MaterialHandle` and stages
with the complete ADR-0018 resource set. Enabling the feature adds exactly one
uniform buffer and one group-0 binding entry per uploaded material, including a
neutral unused placeholder for legacy materials sharing the layout. It adds one
experimental pipeline family. There is no new resource identity.

## Native Provider Observation

`cargo run -p hello-material-factors` compiled and ran through native WGPU. The
committed set contained five materials, one mesh, one pipeline, one camera, and
five draws. Four materials were procedural controls; the middle material was
prepared from the pinned Khronos `SimpleMaterial` glTF factors without passing
glTF vocabulary into `tokimu-render`.

Observed terminal record:

```text
status=ready; review=AR-0040; alternative=C-feature-gated-fixed-binding; target=native-wgpu; materials=5; factors-per-material=6-f32-plus-padding; extra-uniform-buffers-per-material=1; extra-bind-group-entries-per-material=1; experimental-pipelines=1; resource-set=2; stage-prepare-commit-us=21767; rejected-successor=MissingExperimentalMaterialFactors(99); rejected-successor-us=3852; prior-preserved=true; light-space=world; light-buffer-write=false; dynamic-material-updates=false; textures=false; timing=local-call-observation-not-performance-proof; authority=corpus-private-provider-experiment
resource-set-commit=WgpuResourceSetCommitObservation { retired_queued_draws: 0, retired_materials: 0, retired_textures: 0, retired_meshes: 0, retired_pipelines: 0, retired_cameras: 0, committed_queued_draws: 5, committed_materials: 5, committed_textures: 0, committed_meshes: 1, committed_pipelines: 1, committed_cameras: 1, retained_instance_bindings: 0 }
status=complete; review=AR-0040; target=native-wgpu; committed-draws=5; first-present-call-us=5475; stage-prepare-commit-us=21767; rejected-successor-us=3852; provider-diagnostics=0; timing=local-call-observation-not-performance-proof; physical-gpu-completion=unobserved; authority=corpus-private-provider-experiment
```

The light update reports no buffer write because it occurred before the first
presentation lazily allocated the light binding. This is existing AR-0038
behavior, not evidence of a material update.

An incompatible successor used the experimental pipeline with material handle
99 but omitted its factors. Candidate validation returned
`MissingExperimentalMaterialFactors(99)` before commit. Resource set 2 remained
current and then presented five draws. Per-draw material overrides are also
explicitly rejected for this pipeline rather than deriving an ambiguous factor
set.

The one local debug observation measured 21,767 microseconds for successful
stage preparation plus commit, 3,852 microseconds for the rejected successor,
and 5,475 microseconds for the first presentation call. These are bounded local
call observations only. They are not a performance requirement, provider work
completion measurement, benchmark, or physical GPU reclamation claim.

## Browser/WASM State

`hello-material-factors-web` compiles for `wasm32-unknown-unknown`. Its
checked-in `build-web.ps1` creates ignored release `wasm-bindgen` browser assets
from a clean checkout. The reproduced release artifacts are a 483,194-byte
WASM module and a 48,957-byte JavaScript module. Its page exposes terminal DOM
states `complete|failed` for an external ADR-0017 observer and stages the same
five factor cases through browser WGPU.

Live browser execution is not yet evidence. The current automation environment
reported `No browser is available`, so there is no externally observed DOM
terminal state, visual result, browser provider diagnostic count, or browser
survival claim. The temporary loopback server was stopped. AR-0040 browser
follow-up remains open.

## Validation

- `cargo test -p material-texture-study`: 13 passed.
- `cargo test -p tokimu-render --features experimental-material-factors --lib`:
  76 passed.
- `cargo test -p tokimu-render --lib`: 69 passed with the feature absent.
- strict Clippy passed for `tokimu-render` with and without the feature.
- strict Clippy passed for both new corpus callers and the material study.
- `cargo check -p tokimu-render --target wasm32-unknown-unknown --features experimental-material-factors`
  passed.
- `cargo check -p hello-material-factors-web --target wasm32-unknown-unknown`
  passed.
- `cargo check --workspace` passed; pre-existing warnings remain outside this
  study.
- `cargo test --workspace` passed, including the new callers and all doctests;
  pre-existing warnings remain outside this study.

## Remaining Claims Not Earned

- Browser WebGPU execution and ADR-0017 terminal closure.
- Pixel/readback comparison against the CPU reference or a declared tolerance.
- Maintainer-retained native and browser visual observations.
- Repeated/release provider performance measurements or requirements.
- Stable Alternative A or typed Alternative B admission.
- Any factor update, texture, map, alpha, environment, or general PBR contract.
