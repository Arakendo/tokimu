# glTF Corpus Feature Matrix

| Capability | Triangle glTF | Box GLB | BoxAnimated GLB | BoxInterleaved GLB | BoxVertexColors GLB | BoxTextured glTF | MeshPrimitiveModes glTF | MultipleScenes glTF | SimpleMeshes glTF | SimpleSparseAccessor glTF | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Pinned source provenance | Yes | Yes | Yes | Yes | Yes | Yes | Yes | Yes | Yes | Yes | Structural pass |
| glTF 2.0 JSON | Yes | Embedded JSON chunk | Embedded JSON chunk | Embedded JSON chunk | Embedded JSON chunk | Yes | Yes | Yes | Yes | Yes | Structural pass |
| External binary buffer | Yes | No | No | No | No | Yes | Yes | Two buffers | Yes | Yes | Structural pass |
| GLB header and length | No | Yes | Yes | Yes | Yes | No | No | No | No | No | Structural pass |
| GLB JSON-first chunk order | No | Yes | Yes | Yes | Yes | No | No | No | No | No | Structural pass |
| GLB BIN chunk | No | Yes | Yes | Yes | Yes | No | No | No | No | No | Structural pass |
| Scene/node/mesh inventory | Yes | Yes | 1 scene, 4 nodes, 2 meshes | 1 scene, 2 nodes, 1 mesh | 1 scene, 1 node, 1 mesh | Yes | 1 scene, 7 nodes, 7 meshes | 2 scenes, 2 nodes, 2 meshes | 1 scene, 2 nodes sharing 1 mesh | 1 scene, 1 node, 1 mesh | Structural pass |
| Primitive topology inventory | `TRIANGLES` | `TRIANGLES` | `TRIANGLES` | `TRIANGLES` | `TRIANGLES` | `TRIANGLES` | `POINTS` through `TRIANGLE_FAN` | `TRIANGLES` | `TRIANGLES` | `TRIANGLES` | Source evidence pass |
| Accessor decoding | `FLOAT VEC3`, `UNSIGNED_SHORT` | `FLOAT VEC3`, `UNSIGNED_SHORT` | Rejects first unsupported animation path before model completion | interleaved `FLOAT VEC3` with `byteStride=24`, `UNSIGNED_SHORT` | Rejects unsupported `COLOR_0` before model completion | `FLOAT VEC3`, `FLOAT VEC2`, `UNSIGNED_SHORT` | Triangle mode only | `FLOAT VEC3`, `UNSIGNED_SHORT` | `FLOAT VEC3`, `UNSIGNED_SHORT` | Rejects sparse POSITION accessor before model completion | Triangle decoder pass |
| Position/index extraction | 3 vertices, 3 indices | 24 vertices, 36 indices | Not completed after animation rejection | 24 vertices, 36 indices; exact Box differential | Not completed after attribute rejection | 24 vertices, 36 indices | Inspected; non-triangle modes reject explicitly | Triangle: 3/3; square: 4/6 | 3 vertices, 3 indices | Not completed after sparse rejection | Structural pass |
| Normal extraction | Not supplied | 24 normals | Not completed after animation rejection | 24 interleaved normals; exact Box differential | Not completed after attribute rejection | 24 normals | Not decoded | 3 normals per primitive | 3 normals | Not supplied | Structural pass |
| `TEXCOORD_0` extraction | Not supplied | Not supplied | Not completed after animation rejection | Not supplied | Not supplied | 24 UV pairs | Not decoded | Not supplied | Not supplied | Not supplied | Structural pass |
| `COLOR_0` inventory | Not supplied | Not supplied | Not supplied | Not supplied | 24 `FLOAT VEC3` values | Not supplied | Not decoded | Not supplied | Not supplied | Not supplied | Source evidence pass; decoding deferred |
| Sparse accessor inventory | None | None | None | None | None | None | Not decoded | None | None | POSITION count 14 with 3 overrides | Source evidence pass; reconstruction deferred |
| Animation inventory | None | None | 1 animation, ordered rotation then translation channels | None | None | None | None | None | None | None | Source evidence pass |
| Animation decoding | None | None | Explicitly rejects channel 0 `rotation`; later translation is not cherry-picked | None | None | None | None | None | None | None | Unsupported boundary pass |
| Source material evidence | Red base-color factor | Red base-color factor | Present; lowering deferred | Red base-color factor | Not supplied | Material -> texture -> image chain | Not decoded | Not supplied | Not supplied | Not supplied | Structural pass, lowering deferred |
| External image reference | No | No | No | No | No | `CesiumLogoFlat.png` retained as source evidence | No | No | No | No | Structural pass, lowering deferred |
| Scene roots and node traversal | 1 root node | 1 root node | Inventory only; model decode rejected | 1 root plus child mesh node | Inventory only; model decode rejected | 2 nodes, parent/child traversal | 7 roots | 2 independent scene roots | 2 roots sharing mesh 0 | Inventory only; model decode rejected | Structural pass |
| Local and world transforms | Identity | Identity | Inventory only; model decode rejected | Column-major matrix and inherited world transform | Inventory only; model decode rejected | Column-major matrix and inherited world transform | Identity | Identity | TRS translation for node 1 | Inventory only; model decode rejected | Structural pass |
| Finite bounds | `[0,0,0]..[1,1,0]` | `[-.5,-.5,-.5]..[.5,.5,.5]` | Not completed after animation rejection | `[-.5,-.5,-.5]..[.5,.5,.5]` | Not completed after attribute rejection | `[-.5,-.5,-.5]..[.5,.5,.5]` | Not decoded | `[0,0,0]..[1,1,0]` per primitive | `[0,0,0]..[1,1,0]` | Not completed after sparse rejection | Structural pass |
| Tokimu model lowering | No | No | No | No | No | No | No | No | No | No | Not implemented |
| Tokimu mesh lowering | No | No | No | No | No | No | No | No | No | No | Not implemented |
| Renderer submission | No | No | No | No | No | No | No | No | No | No | Not implemented |
| Visual comparison | No | No | No | No | No | No | No | No | No | No | Not implemented |

The matrix describes capability evidence, not file-format conformance.

| Measure | Current | Interpretation | Notes |
| --- | --- | --- | --- |
| Variants with geometry accessors decoded | 6 / 10 selected | **60% of v1 selection** | Six cases decode; four stop at explicit unsupported topology, animation, attribute, or sparse-accessor boundaries |
| Variants lowered into Tokimu model/mesh data | 0 / 10 | **0%** | Canonical model and mesh lowering remain unimplemented |
| Focused GLB boundary examples | 1 | Not a corpus-coverage metric | `hello-glb` proves source identity and renderer ownership boundaries |

The official importer progress number is therefore:

```text
10 source variants structurally inspected
6 source variants decoded into corpus-owned primitive evidence
4 source variants stopped at explicit unsupported topology, animation, attribute, or sparse-accessor boundaries
0 source variants lowered into Tokimu model or mesh data
```
