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
| Accessor decoding | `FLOAT VEC3`, `UNSIGNED_SHORT` | `FLOAT VEC3`, `UNSIGNED_SHORT` | Rejects first unsupported animation path before model completion | interleaved `FLOAT VEC3` with `byteStride=24`, `UNSIGNED_SHORT` | `FLOAT VEC3` POSITION, NORMAL, and COLOR_0; `UNSIGNED_SHORT` | `FLOAT VEC3`, `FLOAT VEC2`, `UNSIGNED_SHORT` | shared `FLOAT VEC3` POSITION plus seven `UNSIGNED_SHORT` index streams | `FLOAT VEC3`, `UNSIGNED_SHORT` | `FLOAT VEC3`, `UNSIGNED_SHORT` | sparse `FLOAT VEC3` POSITION with ordered `UNSIGNED_SHORT` overrides | Bounded decoder pass |
| Position/index extraction | 3 vertices, 3 indices | 24 vertices, 36 indices | Not completed after animation rejection | 24 vertices, 36 indices; exact Box differential | 24 vertices, 36 indices | 24 vertices, 36 indices | 7 primitives; index counts 7, 12, 7, 7, 18, 6, 8 | Triangle: 3/3; square: 4/6 | 3 vertices, 3 indices | 14 positions, 36 indices | Structural pass |
| Normal extraction | Not supplied | 24 normals | Not completed after animation rejection | 24 interleaved normals; exact Box differential | 24 normals | 24 normals | Not supplied | 3 normals per primitive | 3 normals | Not supplied | Structural pass |
| `TEXCOORD_0` extraction | Not supplied | Not supplied | Not completed after animation rejection | Not supplied | Not supplied | 24 UV pairs | Not supplied | Not supplied | Not supplied | Not supplied | Structural pass |
| `COLOR_0` inventory | Not supplied | Not supplied | Not supplied | Not supplied | 24 `FLOAT VEC3` values decoded as RGBA with alpha 1 | Not supplied | Not supplied | Not supplied | Not supplied | Not supplied | Bounded decoder pass |
| Sparse accessor inventory | None | None | None | None | None | None | None | None | None | POSITION count 14 with 3 ordered overrides | Bounded reconstruction pass |
| Animation inventory | None | None | 1 animation, ordered rotation then translation channels | None | None | None | None | None | None | None | Source evidence pass |
| Animation decoding | None | None | Explicitly rejects channel 0 `rotation`; later translation is not cherry-picked | None | None | None | None | None | None | None | Unsupported boundary pass |
| Source material evidence | Red base-color factor | Red base-color factor | Present; lowering deferred | Red base-color factor | Not supplied | Material -> texture -> image chain | Not supplied | Not supplied | Not supplied | Not supplied | Structural pass, lowering deferred |
| External image reference | No | No | No | No | No | `CesiumLogoFlat.png` retained as source evidence | No | No | No | No | Structural pass, lowering deferred |
| Scene roots and node traversal | 1 root node | 1 root node | Inventory only; model decode rejected | 1 root plus child mesh node | 1 root node | 2 nodes, parent/child traversal | 7 roots | 2 independent scene roots | 2 roots sharing mesh 0 | 1 root node | Structural pass |
| Local and world transforms | Identity | Identity | Inventory only; model decode rejected | Column-major matrix and inherited world transform | Identity | Column-major matrix and inherited world transform | Identity | Identity | TRS translation for node 1 | Identity | Structural pass |
| Finite bounds | `[0,0,0]..[1,1,0]` | `[-.5,-.5,-.5]..[.5,.5,.5]` | Not completed after animation rejection | `[-.5,-.5,-.5]..[.5,.5,.5]` | `[0,0,0]..[1,1,1]` | `[-.5,-.5,-.5]..[.5,.5,.5]` | `[-.866,-1,0]..[.866,1,0]` per primitive | `[0,0,0]..[1,1,0]` per primitive | `[0,0,0]..[1,1,0]` | `[0,0,0]..[6,4,0]` | Structural pass |
| Tokimu model lowering | No | No | No | No | No | No | No | No | No | No | Not implemented |
| Tokimu mesh lowering | No | No | No | No | No | No | No | No | No | No | Not implemented |
| Renderer submission | No | No | No | No | No | No | No | No | No | No | Not implemented |
| Visual comparison | No | No | No | No | No | No | No | No | No | No | Not implemented |

The matrix describes capability evidence, not file-format conformance.

| Measure | Current | Interpretation | Notes |
| --- | --- | --- | --- |
| Variants with geometry accessors decoded | 9 / 10 selected | **90% of v1 selection** | Nine cases decode; BoxAnimated stops at an explicit unsupported rotation-animation boundary |
| Variants lowered into Tokimu model/mesh data | 0 / 10 | **0%** | Canonical model and mesh lowering remain unimplemented |
| Focused GLB boundary examples | 1 | Not a corpus-coverage metric | `hello-glb` proves source identity and renderer ownership boundaries |

The official importer progress number is therefore:

```text
10 source variants structurally inspected
9 source variants decoded into corpus-owned primitive evidence
1 source variant stopped at an explicit unsupported rotation-animation boundary
0 source variants lowered into Tokimu model or mesh data
```
