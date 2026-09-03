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
| Accessor decoding | `FLOAT VEC3`, `UNSIGNED_SHORT` | `FLOAT VEC3`, `UNSIGNED_SHORT` | geometry plus `FLOAT SCALAR` times, `FLOAT VEC4` rotations, and `FLOAT VEC3` translations | interleaved `FLOAT VEC3` with `byteStride=24`, `UNSIGNED_SHORT` | `FLOAT VEC3` POSITION, NORMAL, and COLOR_0; `UNSIGNED_SHORT` | `FLOAT VEC3`, `FLOAT VEC2`, `UNSIGNED_SHORT` | shared `FLOAT VEC3` POSITION plus seven `UNSIGNED_SHORT` index streams | `FLOAT VEC3`, `UNSIGNED_SHORT` | `FLOAT VEC3`, `UNSIGNED_SHORT` | sparse `FLOAT VEC3` POSITION with ordered `UNSIGNED_SHORT` overrides | Bounded decoder pass |
| Position/index extraction | 3 vertices, 3 indices | 24 vertices, 36 indices | meshes: 96/186 and 224/576 | 24 vertices, 36 indices; exact Box differential | 24 vertices, 36 indices | 24 vertices, 36 indices | 7 primitives; index counts 7, 12, 7, 7, 18, 6, 8 | Triangle: 3/3; square: 4/6 | 3 vertices, 3 indices | 14 positions, 36 indices | Structural pass |
| Normal extraction | Not supplied | 24 normals | 96 and 224 normals | 24 interleaved normals; exact Box differential | 24 normals | 24 normals | Not supplied | 3 normals per primitive | 3 normals | Not supplied | Structural pass |
| `TEXCOORD_0` extraction | Not supplied | Not supplied | Not supplied | Not supplied | Not supplied | 24 UV pairs | Not supplied | Not supplied | Not supplied | Not supplied | Structural pass |
| `COLOR_0` inventory | Not supplied | Not supplied | Not supplied | Not supplied | 24 `FLOAT VEC3` values decoded as RGBA with alpha 1 | Not supplied | Not supplied | Not supplied | Not supplied | Not supplied | Bounded decoder pass |
| Sparse accessor inventory | None | None | None | None | None | None | None | None | None | POSITION count 14 with 3 ordered overrides | Bounded reconstruction pass |
| Animation inventory | None | None | 1 animation, ordered rotation then translation channels | None | None | None | None | None | None | None | Source evidence pass |
| Animation decoding | None | None | one LINEAR rotation channel plus one LINEAR translation channel | None | None | None | None | None | None | None | Bounded decoder pass |
| Source material evidence | Red base-color factor | Red base-color factor | Present; lowering deferred | Red base-color factor | Not supplied | Material -> texture -> image chain | Not supplied | Not supplied | Not supplied | Not supplied | Structural pass, lowering deferred |
| External image reference | No | No | No | No | No | `CesiumLogoFlat.png` retained as source evidence | No | No | No | No | Structural pass, lowering deferred |
| Scene roots and node traversal | 1 root node | 1 root node | 4 nodes traversed | 1 root plus child mesh node | 1 root node | 2 nodes, parent/child traversal | 7 roots | 2 independent scene roots | 2 roots sharing mesh 0 | 1 root node | Structural pass |
| Local and world transforms | Identity | Identity | finite local/world transforms | Column-major matrix and inherited world transform | Identity | Column-major matrix and inherited world transform | Identity | Identity | TRS translation for node 1 | Identity | Structural pass |
| Finite bounds | `[0,0,0]..[1,1,0]` | `[-.5,-.5,-.5]..[.5,.5,.5]` | `[-.335,-.5,-.335]..[.335,.5,.335]`; `[-.5,-.5,-.5]..[.5,.5,.5]` | `[-.5,-.5,-.5]..[.5,.5,.5]` | `[0,0,0]..[1,1,1]` | `[-.5,-.5,-.5]..[.5,.5,.5]` | `[-.866,-1,0]..[.866,1,0]` per primitive | `[0,0,0]..[1,1,0]` per primitive | `[0,0,0]..[1,1,0]` | `[0,0,0]..[6,4,0]` | Structural pass |
| Tokimu model lowering | No | No | No | No | No | No | No | No | No | No | Not implemented |
| Tokimu mesh lowering | No | No | No | No | No | No | No | No | No | No | Not implemented |
| Renderer submission | No | No | No | No | No | No | No | No | No | No | Not implemented |
| Visual comparison | No | No | No | No | No | No | No | No | No | No | Not implemented |

The matrix describes capability evidence, not file-format conformance.

The pinned repository-wide inventory contains 148 logical models and 333
advertised source variants across 14 variant kinds. The executable selection
contains 20 logical models and 21 source variants. The verifier reports these
as `20/148` logical-model and `21/333` source-variant coverage; passing decoder
tests are never substituted for those repository-wide denominators.

## Expansion v1

`TriangleWithoutIndices/glTF-Embedded/TriangleWithoutIndices.gltf` adds a
self-contained upstream witness whose sole TRIANGLES primitive has three
POSITION values and deliberately omits the `indices` property. Source
inspection verifies that omission before the bounded decoder prepares
sequential `[0, 1, 2]` indices for its corpus-owned primitive evidence. The
prepared values are not reported as authored index identity, and this does not
admit a canonical indexed-mesh contract.

`Box With Spaces/glTF/Box With Spaces.gltf` adds a space-bearing model/source
path and external buffer URI plus three percent-encoded external image URIs.
The buffer resolves within the selected fixture tree; image URI spelling and
the base-color, metallic/roughness, and normal texture-to-image references
remain exact source evidence. External image bytes are pinned as dependencies
but are not decoded or normalized into provider paths or resources.

`Unicode❤♻Test/glTF/Unicode❤♻Test.gltf` adds non-ASCII directory, source,
buffer, image, material, and mesh names. The external buffer resolves on the
host filesystem and exact UTF-8 source strings survive inspection and bounded
decode without transliteration. These strings remain importer-owned source
evidence rather than durable Tokimu asset identity.

`SimpleMaterial/glTF-Embedded/SimpleMaterial.gltf` adds an untextured material
with explicit base-color, metallic, and roughness factors. The bounded decoder
retains those finite source values and the primitive-to-material reference;
BRDF evaluation, color management, and renderer material semantics remain
unclaimed.

`InterpolationTest/glTF-Binary/InterpolationTest.glb` is tracked separately
from the closed ten-case v1 denominator. It adds one independently authored
logical model with nine animation channels covering STEP, LINEAR, and
CUBICSPLINE scale, rotation, and translation. The bounded decoder retains five
ordered values per channel and, for CUBICSPLINE, five incoming and five
outgoing source tangents. Rotation values are validated as unit XYZW
quaternions; their derivative tangents are deliberately not treated as
quaternions. No sampling, interpolation execution, or runtime animation
contract is claimed.

`RiggedSimple/glTF-Binary/RiggedSimple.glb` adds a second expansion model. Its
single primitive retains 160 `UNSIGNED_SHORT VEC4` JOINTS_0 records and 160
finite normalized `FLOAT VEC4` WEIGHTS_0 records. The source skin retains two
joint-node references, its skeleton root, two finite column-major inverse-bind
matrices, and the node-to-skin reference. Joint indices are checked against the
referenced skin. This is importer-owned source evidence only: no deformation,
pose evaluation, skeleton capability, or renderer contract is claimed.

Reduced accessor evidence extends the same source profile to normalized
unsigned-byte and unsigned-short `VEC4` `WEIGHTS_0` storage. Integer weights
without `normalized=true` reject, and decoded vectors retain the existing
finite unit-interval and unit-sum checks. This changes storage coverage only;
deformation evaluation remains unclaimed.

`MorphPrimitivesTest/glTF-Binary/MorphPrimitivesTest.glb` adds the third
expansion model. Its two primitives retain independent 21- and 9-element
POSITION-delta target streams plus the mesh's single finite default weight.
Target counts are checked against their base POSITION streams and default
weight arity. No target application, animated weights, deformation, or shared
morph capability is claimed.

`BoxTextured/glTF-Binary/BoxTextured.glb` adds an expansion variant of the
existing BoxTextured logical model. It retains the primitive-to-material,
material-to-texture, texture-to-image/sampler, and image-to-buffer-view chain,
including the 3,750 encoded PNG bytes. Fixed PBR factors and explicit sampler
values remain importer-owned source evidence. The PNG is not decoded and no
renderer material, texture, sampler, or upload contract is claimed.

Required-extension negotiation is now a deterministic decode boundary:
required names must also be listed in `extensionsUsed`; unknown required
extensions reject before buffers or accessors are interpreted; unknown
optional names remain inspectable. Required `EXT_meshopt_compression` is
accepted only when the existing optional decoder feature is present. This is
extension-policy evidence, not admission of additional extension semantics.

Reduced local fixtures complement the official SimpleSparseAccessor witness
without entering either upstream denominator. One shared sparse-overlay helper
now covers finite `FLOAT SCALAR`, `VEC2`, `VEC3`, `VEC4`, and `MAT4` accessors.
Together the upstream and reduced cases exercise unsigned-byte,
unsigned-short, and unsigned-int sparse indices over both implicit-zero and
explicit base storage. Sparse integer attributes and sparse index accessors
now use the same bounded ordering, range, and replacement-value validation for
`JOINTS_0` unsigned vectors and primitive-index unsigned scalars. This admits
storage decoding only; it does not admit deformation execution or a canonical
indexed-mesh contract.

The expansion selection now also retains finite `FLOAT VEC4` tangent source
values from both primitives in `VertexColorTest.glb`, including their authored
handedness component. The same fixture independently exercises a `FLOAT VEC4`
`COLOR_0` stream. Tangent retention does not execute normal mapping or admit a
renderer tangent contract.

Reduced accessor evidence extends normal and tangent storage to normalized
signed-byte and signed-short vectors. The signed minimum maps to `-1.0` rather
than escaping the normalized interval, and unnormalized integer direction
attributes reject. This does not validate or execute a tangent basis.

Reduced accessor evidence also decodes normalized unsigned-byte and
unsigned-short `VEC3`/`VEC4` `COLOR_0` values into the glTF-defined unit
interval. `VEC3` receives opaque alpha and `VEC4` preserves normalized authored
alpha. Integer colors without the required `normalized=true` declaration
reject explicitly. This is source-storage decoding, not color-space or
renderer material meaning.

The same reduced profile accepts normalized unsigned-byte and unsigned-short
`VEC2` `TEXCOORD_0` storage and rejects integer texture coordinates without
the normalization declaration. Sampling, wrapping, UV-set selection, and
renderer texture semantics remain outside this storage evidence.

`Cameras.gltf` adds an independent perspective/orthographic source witness.
The importer retains finite projection parameters and exact node-to-camera
references, but it does not select an active camera, build projection matrices,
or admit a shared camera artifact. Its embedded octet-stream data URI also
exercises bounded base64 buffer acquisition under the declared buffer length.

`DirectionalLight.glb` supplies the first required `KHR_lights_punctual`
witness. The admitted subset retains one directional record's source name,
linear RGB color, nonnegative intensity, and node reference. Point and spot
types reject explicitly; illumination, shadows, exposure, and renderer light
bindings remain outside this importer evidence.

`diagnostic-v1.toml` separately registers fourteen reduced or test-correlated
diagnostic witnesses: four malformed-input rejections, two unsupported
boundaries, two supported sparse-storage cases, one material-default case, one
normalized-integer color case, one normalized-integer weight case, one
normalized-integer texture-coordinate case, one normalized signed direction-
attribute case, and one exact differential comparison. Each record is filterable
by evidence kind, importer-owned stop stage, and expected outcome. These test
witnesses are not upstream source variants and do not enter either coverage
denominator.

| Measure | Current | Interpretation | Notes |
| --- | --- | --- | --- |
| Variants with geometry accessors decoded | 10 / 10 selected | **100% of v1 selection** | All selected cases decode into bounded corpus-owned evidence |
| Expansion variants decoded | 11 / 11 selected | **100% of expansion-v1** | Reported separately from v1; non-indexed geometry, path/URI handling, animation, skin, morph, tangent/color, camera/light, and explicit material/texture source evidence only |
| Variants lowered into Tokimu model/mesh data | 0 / 10 | **0%** | Canonical model and mesh lowering remain unimplemented |
| Focused GLB boundary examples | 1 | Not a corpus-coverage metric | `hello-glb` proves source identity and renderer ownership boundaries |

The official importer progress number is therefore:

```text
10 source variants structurally inspected
10 source variants decoded into corpus-owned primitive evidence
0 selected source variants stopped before bounded decode
1 expansion variant retains omitted source indices and prepares sequential triangle indices
1 expansion variant resolves a space-bearing buffer path and retains encoded image URIs
1 expansion variant preserves Unicode paths, URIs, and source names
1 expansion variant retains explicit base-color, metallic, and roughness factors
1 expansion variant decoded into corpus-owned animation source-key evidence
1 expansion variant decoded into corpus-owned skin source evidence
1 expansion variant decoded into corpus-owned morph source evidence
1 expansion variant decoded into embedded texture/material source evidence
0 source variants lowered into Tokimu model or mesh data
```
