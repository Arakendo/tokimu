# VRML97 Importer Corpus

## Status

MVP 0 source audit paused on 2026-08-26 at a provenance decision. No corpus
bytes, importer crate, or provider-neutral scene/model contract are admitted by
this document. The maintained Web3D archive is reproducible and permissively
licensed, but it has not yet supplied authoritative native `.wrl` inputs.

## Purpose

Build a bounded, reproducible VRML97 importer corpus from the NIST VRML Test
Suite preserved by the Web3D Consortium, then use that corpus to develop a Rust
importer without making VRML nodes Tokimu's shared scene vocabulary.

The governing flow is:

```text
pinned VRML97 source and reference evidence
                    |
                    v
bounded VRML tokenizer/parser
                    |
                    v
importer-owned source scene observation
                    |
                    v
explicit lowering of proven cases
                    |
                    v
existing Tokimu presentation/asset operations
```

## Source Basis

The primary candidate is the original NIST VRML Test Suite and its maintained
Web3D ConformanceNist archive:

- Web3D describes the original suite as covering the entire VRML97
  specification and containing open-source scenes with reference images and
  movie clips.
- The maintained ConformanceNist archive reports 761 converted X3D models in 66
  directories and retains a link to the original NIST VRML Test Suite.
- The maintained archive is an X3D conversion. Its inventory is useful
  provenance and differential evidence, but it must not be counted as 761
  native VRML97 importer fixtures without auditing the actual `.wrl` sources.

The first acquisition slice must therefore distinguish:

```text
original .wrl source
    -> importer input authority

converted X3D encoding
    -> differential/reference evidence only

reference image/movie
    -> intended presentation or behavior evidence
       (not automatically a pixel-perfect oracle)
```

## Goals

- Pin a reviewable, redistributable VRML97 fixture selection with exact
  provenance, hashes, upstream paths, and license evidence.
- Decode VRML97 syntax with explicit size, nesting, reference, and resource
  limits.
- Preserve source node identity, `DEF`/`USE`, `ROUTE`, prototype declarations,
  field values, URLs, and source ordering before lowering.
- Attribute failures to acquisition, tokenization, parsing, source semantic
  interpretation, resource resolution, preparation, or presentation.
- Prove bounded static geometry and appearance cases through existing Tokimu
  operations before considering any new shared contract.
- Retain scene behavior and interaction cases as architectural pressure rather
  than inventing a runtime event model inside the importer.
- Exercise native and WASM-compatible decode paths where the selected fixtures
  and resource policy permit it.
- Report selected coverage against the audited upstream denominator honestly.

## Non-Goals

- Claiming VRML97 or X3D conformance certification.
- Implementing all 761 converted X3D examples.
- Treating X3D XML, JSON, or binary encodings as VRML97 parser input.
- Executing Java, ECMAScript, or arbitrary `Script` node content.
- Unrestricted network retrieval for `Inline`, `EXTERNPROTO`, texture, movie,
  audio, or anchor URLs.
- Making VRML nodes, fields, events, routes, or bindable-node rules part of
  `tokimu-core` or `tokimu-render`.
- Defining a monolithic canonical model or scene graph as a side effect of
  importer work.
- Pixel-perfect comparison against historical browser/player screenshots.
- Adding audio, navigation, collision, sensors, or interaction semantics before
  a focused corpus witness and ownership review require them.

## Ownership Boundaries

### VRML importer

Owns VRML97 lexical grammar, source node and field interpretation, defaults,
`DEF`/`USE`, prototype and route declarations, source URL lists, source ordering,
and VRML-specific diagnostics.

It may preserve unsupported nodes and fields as bounded source evidence. It
must not silently reinterpret unsupported behavior as Tokimu behavior.

### Asset and presentation preparation

Own provider-neutral identities and operations only after independent evidence
earns them. Static meshes, transforms, paths, materials, textures, lights, and
cameras should use existing contracts when their meaning is sufficient.

Any prepared geometry is a derived observation. It does not replace the
importer-owned source scene or source identity.

### Runtime and renderer

Runtime owns application lifecycle and any future evaluated behavior. The
renderer owns ordinary realization and submission; it must not acquire VRML
node, routing, prototype, sensor, or URL vocabulary.

## Proposed Repository Shape

Names remain provisional until MVP 0 confirms the archive shape:

```text
third-party/fixtures/vrml97-corpus/
    README.md
    provenance.json
    inventory.json
    selection-v1.toml
    upstream/                 # only if redistribution is verified

corpus/lib/vrml97-corpus/
scripts/prepare-vrml97-corpus.ps1
scripts/verify-vrml97-corpus.ps1
docs/Libraries/vrml97-corpus-testing.md
```

Downloaded archives and generated inventories must not be committed until the
license and repository-size disposition is explicit. A preparation script may
instead reproduce the local corpus from a pinned archive and checksums.

## Delivery Model

Each MVP has its own start gate. Completing an earlier MVP does not authorize a
later semantic layer automatically. Parking after any MVP is valid if the next
step would require a new shared ownership decision.

| MVP | Outcome | Initial gate state |
| --- | --- | --- |
| 0 | Provenance, license, archive inventory, bounded selection | Ready for source audit |
| 1 | Bounded VRML97 syntax decode and diagnostics | Waiting on MVP 0 |
| 2 | Importer-owned source scene observation | Waiting on MVP 1 |
| 3 | Static geometry and transform lowering | Waiting on MVP 2 |
| 4 | Appearance and local resource lowering | Waiting on MVP 3 |
| 5 | Routes, time, sensors, and behavior study | Architectural gate not satisfied |
| 6 | Native/browser presentation and reference comparison | Waiting on static pipeline |
| 7 | Coverage hardening and admission review | Waiting on corpus evidence |

## MVP 0: Acquisition, Provenance, And Selection

Status: blocked before byte selection by the native-source authority gate.
Web3D publishes a roughly 380 MB ConformanceNist archive with MD5
`3a7035c0f3ec306a084dc8de0ff77ab8` and an SVN source tree. The repository root
reported revision `39871` during the 2026-08-26 audit. Its BSD-style Web3D
license permits redistribution with notice retention.

The maintained archive is explicitly described as an automatic conversion of
the NIST VRML Test Suite into X3D. A read-only SVN inventory of
`GroupingNodes/Transform` found 25 `.x3d` models plus JPEG/MPEG references and
no `.wrl` model; the expected `test_translationX.wrl` path returns 404. The
published original NIST URL now redirects to the general NIST Information
Technology Laboratory page rather than exposing the historical fixture tree.
This sample does not establish a complete archive denominator, but it is enough
to falsify the assumption that the maintained tree can simply be counted as
native VRML97 input.

Continuing requires a deliberate source decision:

1. locate a lawful, immutable archive of the original NIST `.wrl` inputs and
   retain the Web3D conversions as differential/reference evidence; or
2. redefine the first corpus as Web3D-generated `.wrl`/ClassicVRML encodings
   derived from attributed X3D source, with no claim that they are original
   NIST VRML inputs.

The second option can still test syntax and many scene semantics, but it changes
the corpus authority and denominator. It must not be adopted silently merely
to get parser bytes.

### Start Gate

- [x] Record the authoritative Web3D archive page, original NIST suite link,
      archive URL, revision or retrieval date, and published checksums.
- [x] Read and retain the applicable Web3D/NIST license text.
- [ ] Confirm whether original `.wrl` files and their external dependencies are
      present in the downloadable or version-controlled archive.
- [ ] Decide whether selected bytes may be vendored or must be reproducibly
      downloaded.

### Work

- Inventory all file encodings, directories, extensions, sizes, dependencies,
  reference images/movies, and duplicate conversions.
- Establish the denominator separately for native `.wrl`, converted X3D, and
  reference artifacts.
- Select a small `v1` matrix containing at least:
  - header/comments and scalar/multi-value fields;
  - `Group` and nested `Transform`;
  - `Shape`, `Appearance`, `Material`, and primitive geometry;
  - `IndexedFaceSet`, `IndexedLineSet`, and `PointSet`;
  - coordinate, normal, color, and texture-coordinate bindings;
  - `DEF`/`USE` sharing;
  - one local texture resource;
  - one `PROTO`, one `EXTERNPROTO`, and one `ROUTE` retained-source case;
  - one animation/interpolator reference case;
  - malformed, oversized, deeply nested, missing-resource, and unsupported-
    behavior cases.
- Give each selected fixture a source path, feature claim, expected importer
  stage, expected outcome, dependency list, and retained reference evidence.

### Completion Gate

- [ ] Every selected byte has a reproducible origin and checksum.
- [ ] License/redistribution disposition is explicit.
- [ ] Selected count and coverage are reported against audited denominators.
- [ ] Reference images/movies are labelled as evidence, not universal pixel
      oracles.
- [ ] No X3D conversion is misreported as native VRML input.

## MVP 1: Bounded VRML97 Syntax Decode

### Start Gate

- [ ] MVP 0 is complete.
- [ ] Parser limits are selected before untrusted corpus bytes are decoded.
- [ ] The first parser surface can remain importer-local.

### Work

- Recognize the VRML97 header and reject unsupported encodings explicitly.
- Decode comments, identifiers, strings, numbers, booleans, node blocks,
  arrays, field declarations, `NULL`, `DEF`, `USE`, `ROUTE`, `PROTO`, and
  `EXTERNPROTO` syntax.
- Enforce limits for source bytes, token length/count, nesting, nodes, fields,
  array elements, string/URL sizes, prototype depth, and diagnostics.
- Preserve source locations and deterministic diagnostic ordering.
- Add negative tests for truncation, invalid numbers, invalid escapes,
  unmatched delimiters, duplicate definitions, unresolved references, and
  ceiling violations.

### Completion Gate

- [ ] Selected syntax fixtures decode deterministically on native.
- [ ] Invalid and unsupported inputs fail at the attributed stage with bounded
      diagnostics and no partial semantic output.
- [ ] The parser compiles for `wasm32-unknown-unknown` without filesystem or
      browser-global assumptions.
- [ ] No renderer, platform, or runtime dependency enters the importer.

## MVP 2: Importer-Owned Source Scene Observation

### Start Gate

- [ ] MVP 1 is complete with stable source locations and limits.
- [ ] Source identity and reference identity can remain distinct from Tokimu
      logical asset and prepared geometry identity.

### Work

- Resolve bounded node/field defaults and `DEF`/`USE` references into an
  importer-owned observation.
- Retain prototype definitions, instances, routes, URLs, source order, and
  unsupported fields without executing behavior.
- Detect invalid reference and prototype cycles according to the selected
  source profile.
- Produce a deterministic structural report and fingerprint that excludes
  machine-specific absolute paths.
- Prove failed interpretation leaves the decoded source observation available
  for diagnostics.

### Completion Gate

- [ ] Shared source identity is not collapsed into duplicated geometry.
- [ ] Source, semantic, prepared, persistence, and provider identities do not
      alias implicitly.
- [ ] Unsupported behavior remains visible and unexecuted.
- [ ] No public Tokimu scene/model graph is introduced.

## MVP 3: Static Geometry And Transform Lowering

### Start Gate

- [ ] MVP 2 is complete.
- [ ] Every selected lowering can be stated using existing provider-neutral
      operations.
- [ ] Fill, winding, normal, color, texture-coordinate, and index binding
      policies are explicit for the chosen witnesses.

### Work

- Lower primitive geometry and selected indexed geometry under narrow profiles.
- Preserve authored topology separately from any deterministic triangulation.
- Apply nested transforms with explicit VRML transform order and finite-number
  checks.
- Exercise `ccw`, `solid`, `convex`, `creaseAngle`, per-vertex/per-face bindings,
  and malformed indices only where a fixture establishes expected meaning.
- Retain line and point topology instead of manufacturing triangle/fill meaning.

### Completion Gate

- [ ] Prepared results are deterministic, finite, validated, and linked to
      named source inputs and preparation policy.
- [ ] Failed preparation preserves source truth and produces no partial mesh.
- [ ] No VRML terms appear in generic renderer declarations.
- [ ] Any missing generic geometry operation becomes an Architectural Review
      finding rather than an importer-local workaround.

## MVP 4: Appearance And Bounded Resources

### Start Gate

- [ ] MVP 3 supplies stable geometry and transform observations.
- [ ] A local-only resource policy and resource-space limits are defined.
- [ ] Color, alpha, texture sampling, and sidedness remain explicitly
      source-to-presentation translations rather than assumed equivalence.

### Work

- Resolve selected `Material`, `ImageTexture`, and `TextureTransform` cases.
- Resolve only corpus-packaged resources through an explicit resource provider;
  never fetch ambient network URLs during tests.
- Diagnose missing, unsupported, oversized, cyclic, and escaping resource paths.
- Compare reference presentation qualitatively and with bounded structural or
  image observations where meaningful.

### Completion Gate

- [ ] Resource access is deterministic and confined to the selected corpus.
- [ ] Missing resources cannot fabricate a successful material.
- [ ] Native and browser paths consume the same Rust import/preparation unit.
- [ ] Material translation does not settle AR-0011's broader cross-format model
      vocabulary.

## MVP 5: Behavior And Interaction Study

### Start Gate

Do not begin behavior execution merely because routes parse. Require:

- [ ] static import and presentation are mature enough to isolate behavior;
- [ ] selected fixtures establish exact timing/event/route expectations;
- [ ] ownership of scene time, event queues, sensors, bindable nodes, and
      navigation has been compared with Tokimu runtime semantics;
- [ ] `Script` execution remains excluded or has its own security/provenance
      review;
- [ ] an Architectural Review authorizes any new provider-neutral behavior
      contract.

### Work

- First build a source-only route/time/interpolator trace oracle.
- Compare whether existing runtime/app operations can consume a bounded trace.
- Keep sensor, navigation, collision, audio, anchor, and script families
  parked until individually witnessed and owned.

Parking with retained, unexecuted behavior is acceptable and preferable to
inventing a VRML-shaped runtime.

## MVP 6: Native And Browser Presentation

### Start Gate

- [ ] At least one static geometry and appearance profile is complete.
- [ ] Native and WASM builds share importer and preparation code.
- [ ] Reference comparisons name what they prove and what remains subjective.

### Work

- Add headless structural replay for the selected static cases.
- Present a bounded native gallery and browser gallery through ordinary Tokimu
  renderer contracts.
- Capture externally observed browser terminal outcomes for lifecycle claims in
  accordance with ADR-0017.
- Report decode, preparation, resource, draw, and diagnostic counts separately.

### Completion Gate

- [ ] Native and browser structural observations agree for selected inputs.
- [ ] Browser survival/presentation claims have external terminal closure.
- [ ] No TypeScript parser or parallel semantic implementation exists.

## MVP 7: Hardening And Admission Review

### Start Gate

- [ ] The bounded matrix has positive, malformed, unsupported, resource, and
      cross-target witnesses.
- [ ] Coverage gaps are explicit against the audited archive.
- [ ] At least one independent importer or consumer pressures any proposed
      shared vocabulary.

### Work And Completion Gate

- Run formatting, strict Clippy, workspace tests, WASM build, corpus verification,
  and deterministic replay.
- Publish the operational corpus guide under `docs/Libraries/`.
- Update AR-0011 only with evidence actually produced by the VRML corpus.
- Open a new review before admitting scene hierarchy, routing, animation,
  navigation, sensors, or interaction contracts not already owned by Tokimu.
- Record one of: existing contracts suffice, bounded importer-private support,
  accepted new contract, or parked architectural pressure.

## Initial Fixture Matrix

| Family | First evidence sought | Expected authority |
| --- | --- | --- |
| Syntax | header, fields, arrays, declarations | parser structure |
| Hierarchy | group and nested transform | source scene observation |
| Identity | `DEF`/`USE` | shared source identity |
| Geometry | primitives and indexed faces | source topology plus derived mesh |
| Lines/points | indexed lines and point set | non-fill topology retention |
| Appearance | material and local image texture | bounded translation evidence |
| Prototype | local and external declaration | retained source structure only |
| Behavior | time sensor, interpolator, route | trace evidence, no execution initially |
| Interaction | one sensor/bindable witness | architectural pressure only |
| Invalid | malformed, oversized, missing resource | bounded attributed failure |

## Evidence And Documentation Requirements

Every corpus run should retain:

- source URI/path, retrieval date, upstream revision, and content hash;
- license and redistribution disposition;
- selected feature and expected stage/outcome;
- configured resource ceilings;
- decode/source/preparation/presentation observations;
- deterministic diagnostics and structural fingerprints;
- native/WASM target and build profile;
- reference artifact relationship and comparison authority;
- unsupported feature classification without coverage inflation.

## Architectural Stop Conditions

Return to architectural review before:

- creating a public scene/model graph or artifact/link vocabulary;
- assigning VRML routes or sensors to Tokimu runtime semantics;
- executing scripts or retrieving ambient network resources;
- changing renderer contracts for VRML-specific presentation;
- treating converted X3D output as semantic truth over original VRML;
- collapsing authored topology, prepared geometry, and provider realization;
- defining navigation, collision, audio, or bindable-node authority.

## References

- [Web3D ConformanceNist archive](https://www.web3d.org/x3d/content/examples/Conformance/index.html)
- [Web3D X3D Resources: VRML Test Suite and preserved archives](https://www.web3d.org/x3d/content/examples/X3dResources.html)
- [ConformanceNist SVN source](https://svn.code.sf.net/p/x3d/code/www.web3d.org/x3d/content/examples/ConformanceNist/)
- [ConformanceNist archive checksum](https://www.web3d.org/x3d/content/examples/X3dExamplesConformanceNist.zip.MD5)
- [Web3D archive license](https://www.web3d.org/x3d/content/examples/ConformanceNist/license.html)
- [Web3D X3D Examples and open-source use](https://www.web3d.org/examples)
- [VRML97 specification](https://www.web3d.org/documents/specifications/14772/V2.0/)
- `docs/Architectural Reviews/AR-0011-tosumu-backed-tasset-canonical-asset-output.md`
- `docs/Libraries/khronos-gltf-corpus-testing.md`
- `docs/Libraries/fbx-corpus-testing.md`
- `docs/ADR/ADR-0001-engine-boundaries.md`
- `docs/ADR/ADR-0003-capability-ownership-boundary.md`
- `docs/ADR/ADR-0017-observable-terminal-failure-and-host-crash-conformance.md`
- `docs/Tokimu Software Design Document.md`
