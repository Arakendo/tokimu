# Khronos glTF Sample Assets Fixtures

This directory preserves a pinned, deliberately small selection from the
official Khronos glTF Sample Assets repository for Tokimu importer corpus
work.

Tokimu does not claim complete glTF conformance by carrying these files. The
current selection validates source acquisition, glTF JSON and GLB structure,
bounded accessor decoding, scene traversal, and explicit unsupported topology.

## Layout

```text
upstream/Models/       Verbatim selected Khronos model subtrees
upstream/LICENSES/     License texts required by the selected models
selected/              Tokimu selection and feature records
provenance.json        Source repository and pinned revision
```

The complete upstream repository is intentionally not vendored. Showcase
models and textures are much larger than the first importer proof requires.
`scripts/prepare-khronos-gltf-corpus.ps1` acquires the exact selected files
from the pinned revision.

## Current Selection

- `Triangle/glTF/Triangle.gltf` plus `Triangle.bin`
- `Box/glTF-Binary/Box.glb`
- `BoxAnimated/glTF-Binary/BoxAnimated.glb`
- `BoxInterleaved/glTF-Binary/BoxInterleaved.glb`
- `BoxVertexColors/glTF-Binary/BoxVertexColors.glb`
- `VertexColorTest/glTF-Binary/VertexColorTest.glb` (expansion variant)
- `Cameras/glTF-Embedded/Cameras.gltf` (expansion variant)
- `DirectionalLight/glTF-Binary/DirectionalLight.glb` (expansion variant)
- `BoxTextured/glTF/BoxTextured.gltf` and dependencies
- `BoxTextured/glTF-Binary/BoxTextured.glb` (expansion variant)
- `MeshPrimitiveModes/glTF/MeshPrimitiveModes.gltf` and buffer
- `MultipleScenes/glTF/MultipleScenes.gltf` and buffers
- `SimpleMeshes/glTF/SimpleMeshes.gltf` and buffer
- `SimpleSparseAccessor/glTF/SimpleSparseAccessor.gltf` and buffer

The closed `selection-v1.toml` denominator remains the ten cases above.
`selected/expansion-v1.toml` begins the next deliberately bounded batch with
`InterpolationTest/glTF-Binary/InterpolationTest.glb` and
`RiggedSimple/glTF-Binary/RiggedSimple.glb`, and
`MorphPrimitivesTest/glTF-Binary/MorphPrimitivesTest.glb`, plus the embedded
image variant `BoxTextured/glTF-Binary/BoxTextured.glb`, the tangent/color
witness `VertexColorTest/glTF-Binary/VertexColorTest.glb`, the projection
source witness `Cameras/glTF-Embedded/Cameras.gltf`, and the required-extension
source witness `DirectionalLight/glTF-Binary/DirectionalLight.glb`; expansion results
are reported separately rather than rewriting the v1 coverage claim.

Selected upstream metadata and source variants are retained locally so later
comparisons can use the same logical models without changing the v1 coverage
numerator. `BoxInterleaved` provides an independent upstream differential
witness for interleaved position and normal accessors with `byteStride=24`.

Model-specific provenance and license declarations remain in each model
directory. Full CC0 and CC-BY-4.0 license texts are under
`upstream/LICENSES/`.

## Validation

```powershell
pwsh -NoProfile -File .\scripts\verify-khronos-gltf-corpus.ps1
cargo test -p gltf-corpus
```

The tests stop at corpus-owned decoded model evidence. They do not yet prove a
shared first-party Tokimu model capability or general renderer lowering.
