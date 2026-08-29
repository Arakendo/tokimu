# VRML97 Importer Corpus

## Status

MVP 0 was reopened on 2026-08-26 after the first authorized derived-corpus
conversion failed semantic-fidelity review. The failure was traced to Web3D
stylesheet revision 40046. Immutable revision 35289 preserves the selected
authored values with the same Saxon-HE 10.9 processor, and ten named
source-to-derived sentinels now guard that bounded fidelity.

MVP 1 has a working bounded corpus-private lexer and reduced diagnostic matrix,
including native and WASM validation. MVP 2 now retains the selected source
identity, declarations, fields, defaults, topology, URLs, and inert behavior
without producing presentation geometry. MVP 0 through MVP 2 are complete
without claiming original NIST bytes or general conversion conformance.

## Purpose

Build a bounded, reproducible VRML97 importer corpus from the NIST VRML Test
Suite preserved by the Web3D Consortium, then use that corpus to develop a Rust
importer without making VRML nodes Tokimu's shared scene vocabulary.

The governing flow is:

```text
pinned Web3D X3D source and historical reference evidence
                    |
                    v
pinned deterministic VRML97 conversion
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

The corpus authority is a bounded derived selection from the maintained Web3D
ConformanceNist archive:

- Web3D describes the original suite as covering the entire VRML97
  specification and containing open-source scenes with reference images and
  movie clips.
- The maintained ConformanceNist archive reports 761 converted X3D models in 66
  directories and retains a link to the original NIST VRML Test Suite.
- The maintained archive is an X3D conversion. Its inventory is useful
  provenance and differential evidence, but it is not counted as 761 native
  VRML97 importer fixtures.
- The selected `.wrl` files are generated with immutable revision 35289 of
  Web3D's `X3dToVrml97.xslt`, Saxon-HE 10.9, XML Resolver 1.2, and an immutable
  X3D 3.0 DTD closure.
- Every selected source and derived output has a SHA-256 hash, feature claim,
  expected importer stage/outcome, dependency list, historical-reference flag,
  and retained conversion-diagnostic expectation.

The corpus therefore distinguishes:

```text
derived .wrl from pinned X3D
    -> importer input authority
       authority = derived-from-pinned-x3d

pinned X3D encoding
    -> source provenance and conversion input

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

MVP 0 established this concrete shape:

```text
third-party/fixtures/vrml97-corpus/
    README.md
    selection-v1.json
    upstream-x3d/
    upstream-evidence/
    derived-from-pinned-x3d/

corpus/lib/vrml97-corpus/
scripts/prepare-vrml97-corpus.ps1
scripts/verify-vrml97-corpus.ps1
docs/Libraries/vrml97-corpus-testing.md
```

The selected source and generated bytes are vendored because their bounded
prepared footprint is approximately 1.35 MB including the retained 1.16 MB
catalog. Conversion JARs and DTD tooling remain in `target/` and are not
vendored. Preparation uses immutable URLs and hashes; verification is offline.

## Delivery Model

Each MVP has its own start gate. Completing an earlier MVP does not authorize a
later semantic layer automatically. Parking after any MVP is valid if the next
step would require a new shared ownership decision.

| MVP | Outcome | Initial gate state |
| --- | --- | --- |
| 0 | Provenance, license, archive inventory, bounded selection | Complete with bounded fidelity sentinels |
| 1 | Bounded VRML97 syntax decode and diagnostics | Complete |
| 2 | Importer-owned source scene observation | Complete |
| 3 | Static geometry and transform lowering | Paused on per-vertex-colour contract finding |
| 4 | Appearance and local resource lowering | Waiting on MVP 3 |
| 5 | Routes, time, sensors, and behavior study | Architectural gate not satisfied |
| 6 | Native/browser presentation and reference comparison | Waiting on static pipeline |
| 7 | Coverage hardening and admission review | Waiting on corpus evidence |

## MVP 0: Acquisition, Provenance, And Selection

Status: complete with bounded authority. The candidate retains
`authority = derived-from-pinned-x3d`; its admission status is
`candidate-conversion-fidelity-sentinels-pass`.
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

A follow-up archival audit on 2026-08-26 exhausted the obvious public paths
without recovering a reproducible original-source package:

- the Library of Congress format description independently identifies an
  Internet Archive capture of the historical NIST VTS landing page;
- current NIST publications and papers preserve fixture descriptions and even
  excerpts of original `#VRML V2.0 utf8` source, but do not expose a bounded
  downloadable fixture tree;
- the preserved Web3D resource pages advertise VRML97 encodings as generated
  representations of X3D examples, while the version-controlled
  `GroupingNodes/Transform` directory at repository directory revision `39433`
  still contains `.x3d` sources and reference media only; and
- an exact historical `.wrl` archive, its complete dependency closure, and its
  original redistribution notice were not obtained from a stable byte URL.

Search-result excerpts, rendered historical pages, and isolated source quoted
inside papers are discovery evidence only. They are not a reproducible corpus
package and must not be reconstructed into purported original fixtures.

The source decision was made explicitly on 2026-08-26:

Use Web3D-generated `.wrl` encodings derived from attributed, immutable X3D
source, with no claim that they are original NIST VRML inputs. The conversion
toolchain is itself pinned evidence rather than an ambient convenience.

The v1 denominator is 13 selected derived VRML97 fixtures from 13 pinned X3D
models. The maintained catalog's 761 converted X3D models across 66 directories
is reported separately. Ten of the selected source models declare historical
image/movie evidence; none of that media is counted as an importer oracle.

One selected `EXTERNPROTO` source emits an expected converter warning because
the external URL deliberately renames a prototype. The warning is retained and
verified. It is not silently treated as a fully faithful conversion.

### Conversion Fidelity Finding

The first pinned Web3D stylesheet/Saxon profile produced deterministic hashes
while omitting source-authored semantic fields. Representative retained
falsifiers were:

```text
test_translationX.x3d
    9 explicit translation attributes
derived test_translationX.wrl
    0 translation fields

multicolor_indexedfaceset_vertices.x3d
    explicit coordIndex and Coordinate point values
derived output
    neither field emitted

indexedfaceset_imagetexture_entire.x3d
    explicit ImageTexture url
derived output
    url omitted

PositionInterpolator/simple.x3d
    explicit key and keyValue
derived output
    both omitted

Appearance/material.x3d
    3 explicit diffuseColor values
derived output
    0 diffuseColor fields
```

Changing Saxon versions and DTD expansion did not restore the values. The
official published Web3D stylesheet was then matched by SHA-256 to immutable
Subversion revision 35289. With the same Saxon-HE 10.9 processor it preserves
all selected values. The defect was the initial revision-40046 stylesheet pin,
not the parser or Saxon.

Preparation and offline verification now require ten named source-to-derived
sentinels covering an explicitly absent Box field, translations, indexed
geometry and coordinates, texture URLs and repeat flags, all selected material
fields, interpolator keys/key values, open-line topology, point topology, and
complete per-vertex colour and normal arrays with selected binding fields
proven absent.
The Box sentinel proves that the selected Box exists while
`size` is absent in both pinned X3D and derived VRML; the normative default is
therefore not inferred from converter loss. The revision-40046
outputs remain historical falsifier evidence in repository history; generated
files are never hand-repaired.

Two independent XSLT implementations were inspected as future pressure, not
silently adopted as corpus tooling:

- `F:\LocalSource\FastXSLT` is an early feature-enumerated private slice with
  no broad conformance claim or production transform surface yet. Commit
  `c85babd0d35d4e28c3b542f34c3e700b8cd00a74` records this Tokimu workflow as
  its proposed CR-0001 and keeps the representative transform pending.
- `F:\LocalSource\TS XSLT` (`weaver-xslt`, commit
  `0bd1b8c17fa30f552d0b057bef98e34282317d9e`) rejects the real Web3D
  stylesheet structurally at unsupported `xsl:output media-type` rather than
  producing guessed output.

Both are useful future independent callers for the fidelity sentinels. Neither
currently replaces the pinned Saxon conversion evidence.

### Start Gate

- [x] Record the authoritative Web3D archive page, original NIST suite link,
      archive URL, revision or retrieval date, and published checksums.
- [x] Read and retain the applicable Web3D/NIST license text.
- [x] Confirm whether original `.wrl` files and their external dependencies are
      present in the downloadable or version-controlled archive: not recovered
      from the maintained tree or stable historical package.
- [x] Decide whether selected bytes may be vendored or must be reproducibly
      downloaded: vendor the bounded selected sources/outputs/evidence and
      retain a hash-checked preparation path; do not vendor conversion JARs.
- [x] Distinguish discoverable historical-page/source excerpts from a
      reproducible original fixture package.

### Work

- Inventory all file encodings, directories, extensions, sizes, dependencies,
  reference images/movies, and duplicate conversions.
- Establish the denominator separately for native `.wrl`, converted X3D, and
  reference artifacts.
- Select a small derived-source `v1` matrix containing:
  - header/comments and scalar/multi-value fields;
  - `Group` and nested `Transform`;
  - `Shape`, `Appearance`, `Material`, and primitive geometry;
  - `IndexedFaceSet`, `IndexedLineSet`, and `PointSet`;
  - coordinate, normal, color, and texture-coordinate bindings;
  - `DEF`/`USE` sharing;
  - one local texture resource;
  - one `PROTO`, one `EXTERNPROTO`, and one `ROUTE` retained-source case;
  - one animation/interpolator reference case;
  - a retained but unexecuted routed animation case.
- Refine parser-negative evidence into a separate Tokimu-authored reduced
  diagnostic matrix after MVP 1 selects exact parser ceilings. Do not pretend
  malformed or limit-triggering inputs were derived from Web3D source.
- Give each selected fixture a source path, feature claim, expected importer
  stage, expected outcome, dependency list, and retained reference evidence.

### Completion Gate

- [x] Every candidate byte has a reproducible origin and checksum.
- [x] License/redistribution disposition is explicit.
- [x] Selected count and coverage are reported against audited denominators.
- [x] Reference images/movies are labelled as evidence, not universal pixel
      oracles.
- [x] No X3D conversion is misreported as original/native NIST VRML input.
- [x] Derived output preserves selected explicit authored semantic sentinels.

## MVP 1: Bounded VRML97 Syntax Decode

Status: complete. The corpus-private
`vrml97-corpus` crate validates the exact VRML97 header, UTF-8, comments,
identifiers, finite numeric tokens, strings/escapes, booleans, `NULL`, balanced
node/array delimiters, and the minimum lexical shape of `DEF`, `USE`, `ROUTE`,
`PROTO`, and `EXTERNPROTO` declarations. It retains byte/line locations,
declaration and structural counts, and a path-independent source fingerprint.
Native, strict Clippy, and `wasm32-unknown-unknown` validation pass. The 13
generated candidates pass the bounded conversion-fidelity gate. The current
13-fixture decoder test remains lexer evidence; field-aware source semantics
begin in MVP 2 rather than being inferred from token presence.

This is deliberately a structural token document, not a node-field AST. VRML
field boundaries depend on node/prototype field schemas; selecting and applying
those schemas belongs to MVP 2 source interpretation. Duplicate definitions,
unresolved references, prototype cycles, resource resolution, and behavior are
therefore not misclassified as lexical failures.

Default ceilings are 8 MiB source bytes, 1,000,000 tokens, 256 delimiter levels,
4 KiB identifiers, 1 MiB strings/comments, 1,000,000 direct array tokens, and
100,000 declaration markers. The decoder returns one attributed terminal error,
so diagnostic count is structurally bounded to one in this MVP.

### Start Gate

- [x] MVP 0 supplies selected bytes with bounded named fidelity sentinels.
- [x] Parser limits are selected before untrusted corpus bytes are decoded.
- [x] The first parser surface remains importer-local.

### Work

- Recognize the VRML97 header and reject unsupported encodings explicitly.
- Decode comments, identifiers, strings, numbers, booleans, balanced node/array
  structure, `NULL`, and the minimum lexical structure of `DEF`, `USE`,
  `ROUTE`, `PROTO`, and `EXTERNPROTO`. Defer field-aware grouping until the
  source node/prototype schemas are selected in MVP 2.
- Enforce limits for source bytes, token length/count, nesting, nodes, fields,
  array elements, string/URL sizes, prototype depth, and diagnostics.
- Preserve source locations and deterministic diagnostic ordering.
- Add negative tests for truncation, invalid numbers, invalid escapes,
  unmatched delimiters, and ceiling violations. Attribute duplicate definitions
  and unresolved references to MVP 2 source identity/reference interpretation.

### Completion Gate

- [x] Selected syntax fixtures with bounded fidelity sentinels decode
      deterministically on native.
- [x] Invalid inputs fail at the attributed stage with bounded
      diagnostics and no partial semantic output.
- [x] The parser compiles for `wasm32-unknown-unknown` without filesystem or
      browser-global assumptions.
- [x] No renderer, platform, or runtime dependency enters the importer.

## MVP 2: Importer-Owned Source Scene Observation

### Start Gate

- [x] MVP 1 is complete with stable source locations and limits.
- [x] Source identity and reference identity can remain distinct from Tokimu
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

#### Completed refinement: source identity and inert declarations

- [x] Added importer-private, non-interchangeable scope, source-node,
      reference-occurrence, and route identities.
- [x] Resolved `USE` occurrences to `DEF` source identities without duplicating
      the source node or creating prepared geometry. Repeated names resolve to
      the closest preceding `DEF` in the exact VRML97 name scope; prototype
      bodies do not capture outer `DEF` names.
- [x] Preserved `PROTO` body scope and `EXTERNPROTO` declaration identity
      without inventing a body scope for external declarations. Ordered
      bracketed or single-string external URL alternatives are retained but
      never fetched or resolved.
- [x] Retained prototype instances as source links without expanding them;
      direct or enclosing recursive prototype use and duplicate prototype names
      in one declaration scope reject before expansion.
- [x] Retained resolved `ROUTE` endpoints with `executed = false`; malformed and
      unresolved endpoints reject with attributed diagnostics.
- [x] Produced a path-independent identity fingerprint and proved all 13
      selected derived fixtures support the identity observation.
- [x] Proved a failed identity interpretation leaves the decoded syntax
      document available for diagnostics.

This identity refinement alone did not claim general field schemas or node
defaults, prototype expansion, external URL resolution, hierarchy, geometry,
ordinary node URL fields, or behavior execution. The bounded profiles below
subsequently close the selected MVP 2 denominator without making those broader
claims.

#### Completed refinement: selected node/field profiles

- [x] Added an importer-private `Box` source profile backed by the selected
      `default_box` witness and the normative VRML97 node definition.
- [x] Distinguished omitted `size` (resolved to the normative `2 2 2` default)
      from an explicitly authored size.
- [x] Added an end-to-end omission sentinel proving that the pinned X3D Box
      exists without `size` and the derived VRML Box remains without `size`.
- [x] Rejected non-positive components, duplicate `size`, and unknown Box
      fields without producing geometry.
- [x] Added an importer-private `Transform.translation` profile that retains
      all nine values from the selected `translation-x` witness, distinguishes
      the normative zero default in a Tokimu-authored diagnostic, skips the
      selected `children` list without interpreting hierarchy, and produces no
      matrix or geometry.
- [x] Admit each subsequent authored-value profile only after a named
      source-to-derived fidelity sentinel covers that field. The selected
      Transform translation witness already passes this gate for `translation`;
      it grants no authority over other Transform fields.
- [x] Added an importer-private `PositionInterpolator` sample profile backed
      by source-and-derived `key`/`keyValue` sentinels. It retains 13 ordered
      keys and 13 vector samples, accepts repeated nondecreasing keys, rejects
      out-of-range/decreasing keys and cardinality mismatches, and remains
      explicitly unevaluated.
- [x] Added an importer-private `IndexedFaceSet` source-topology profile backed
      by source-and-derived `coordIndex` and `Coordinate.point` sentinels. It
      retains the exact separator-bearing index stream, five source contours,
      and eight coordinate points; malformed tuples and invalid indices reject.
      No winding, fill, triangulation, normals, or mesh identity is inferred.
- [x] Added an importer-private `ImageTexture` source profile after extending
      its named fidelity sentinel to cover both explicit repeat flags and the
      ordered local and remote URL alternatives. It applies VRML97 repeat
      defaults, rejects malformed or unknown fields, and records that no
      resource resolution or network fetch was attempted.
- [x] Added an importer-private `Material` source profile after widening the
      selected witness sentinel to cover all three authored field sets and
      their conversion counts. It validates the VRML97 unit interval, retains
      explicit/default attribution, and deliberately creates no presentation
      material or renderer-specific shading meaning.
- [x] Added importer-private `IndexedLineSet` and `PointSet` source-topology
      profiles after adding complete numeric-sequence equivalence checks to the
      offline provenance gate. The selected witnesses retain 102 points, with
      the line witness additionally retaining 800 raw indices and 200 ordered
      open polylines. Neither profile creates presentation lines or points.
- [x] Added importer-private per-vertex `Color` and `Normal` array observation
      for the two remaining geometry witnesses. Complete arrays and topology
      are fidelity-gated; absent `colorIndex`, `normalIndex`,
      `colorPerVertex`, and `normalPerVertex` fields are verified absent on
      both sides before normative defaults are applied. No binding or geometry
      is produced.
- [x] Added an inert `Script` observation over the Tokimu-authored diagnostic.
      String payloads and source extent remain visible, while execution and
      resource resolution are explicitly false.
- [x] Selected and implemented the remaining node/field profiles needed by the
      13-fixture MVP 2 denominator.

The Box observation remains source-format meaning. It deliberately does not
tessellate, lower, or imply a provider-neutral box primitive.

The generated corpus is not generally released from quarantine. Revision
35289 is trusted only for the ten named sentinel claims. In particular, an
authored Transform profile may use the selected translation witness because
all nine translation values are counted in both evidence and derived output;
rotation, scale, center, and scale-orientation require their own fidelity
evidence before they can support semantic importer claims.

The PositionInterpolator observation likewise does not admit animation
evaluation. Its matching ROUTEs remain inert source declarations. The profile
only proves that one selected ordered sample table can be retained and
validated without turning it into runtime behavior.

The IndexedFaceSet observation is source topology rather than prepared
geometry. Contour splitting exists only as a checked view over the retained raw
index stream. MVP 3 must make any winding, face validity, triangulation, and
source-to-prepared derivation policy explicit.

The ImageTexture observation is source meaning, not an asset load. Its ordered
strings remain unresolved alternatives. Local path containment, dependency
provision, media decoding, and network policy remain gated to MVP 4 rather than
being inferred from a syntactically valid URL.

The Material observation retains VRML97 source fields, not a claim that those
fields equal Tokimu or provider shading parameters. Color-space treatment,
alpha realization, lighting behavior, and material lowering remain outside
MVP 2.

The open-line and point observations retain source topology only. Their large
arrays are compared numerically and in order across pinned X3D and derived
VRML97, rather than sampled by a short substring. Stroke width, joins, caps,
point size, clipping, and any provider realization remain unselected.

The color and normal observations remain unbound source arrays. The selected
fixtures prove the per-vertex flags are omitted and therefore use normative
defaults, but do not authorize index binding, vertex expansion, normal
generation, or presentation colour semantics. The Script diagnostic is
Tokimu-authored rather than derived-corpus authority and proves only visible,
inert retention of one bounded node.

### Completion Gate

- [x] Shared source identity is not collapsed into duplicated geometry.
- [x] Source identities use importer-private types and are never reused as
      semantic, prepared, persistence, or provider identities; no later-stage
      identity is manufactured in MVP 2.
- [x] Unsupported behavior remains visible and unexecuted. `ROUTE` declarations
      are inert, `Script` payloads are retained without execution or resource
      resolution, and other unsupported content remains decoded source tokens.
- [x] No public Tokimu scene/model graph is introduced.

## MVP 3: Static Geometry And Transform Lowering

### Start Gate

- [x] MVP 2 is complete.
- [x] The first selected lowering is stated using the existing provider-neutral
      triangle-list `Mesh`; no new geometry contract is required.
- [x] The first Box witness has explicit outward counter-clockwise winding and
      flat face-normal policy. Fill, indexed binding, and texture policy are not
      applicable to this primitive-only slice.

### Work

- Lower primitive geometry and selected indexed geometry under narrow profiles.
- Preserve authored topology separately from any deterministic triangulation.
- Apply nested transforms with explicit VRML transform order and finite-number
  checks.
- Exercise `ccw`, `solid`, `convex`, `creaseAngle`, per-vertex/per-face bindings,
  and malformed indices only where a fixture establishes expected meaning.
- Retain line and point topology instead of manufacturing triangle/fill meaning.

#### Completed refinement: default Box preparation

- [x] Lower the selected default Box observation into the existing generic
      triangle-list `Mesh` without adding VRML vocabulary to `tokimu-render`.
- [x] Preserve the source observation, source size, and an explicit preparation
      policy beside the derived mesh.
- [x] Prove deterministic 36-vertex output, outward flat normals, exact default
      bounds, explicit-size scaling, and failure-without-partial-output when a
      source-space value cannot be represented as finite `f32` geometry.

This first slice remains in VRML97 source coordinates and does not select a
world-space embedding. It does not authorize Cylinder lowering from the
translation witness, hierarchy composition, indexed-face triangulation, or
attribute binding.

#### Completed refinement: default IndexedFaceSet preparation

- [x] Extended the default IndexedFaceSet fidelity sentinel to prove `ccw`,
      `solid`, `convex`, `creaseAngle`, `Color`, and `Normal` remain omitted in
      both the pinned X3D source and derived VRML97 fixture.
- [x] Applied only the normative selected defaults and lowered five retained
      convex contours through deterministic counter-clockwise fan
      triangulation into the existing generic `Mesh`.
- [x] Produced 30 positions with normalized per-triangle flat normals while
      retaining the eight source points, five contours, default policy, and
      preparation-policy identity separately.
- [x] Proved malformed, missing, unrepresentable, or degenerate preparation
      fails before returning a partial mesh and leaves source truth unchanged.

#### Architectural finding: per-vertex colour has no generic mesh operation

The selected `per-vertex-color` witness now has complete, ordered, fidelity-
gated topology and colour arrays. `tokimu-render::Mesh` currently carries
positions, normals, and optional texture coordinates, but no provider-neutral
per-vertex colour stream. Applying this witness would therefore require a
stable renderer declaration change. Splitting faces into ad hoc materials or
baking colours into an unrelated texture would erase the source binding and is
not an authorized importer-local workaround.

MVP 3 is paused under AR-0036 pending review of whether per-vertex colour is
shared Tokimu mesh meaning, a narrower presentation attribute, or should remain
unsupported. The normal witness and transform composition remain unattempted;
neither result would resolve this contract gap.

### Completion Gate

- [ ] Prepared results are deterministic, finite, validated, and linked to
      named source inputs and preparation policy.
- [ ] Failed preparation preserves source truth and produces no partial mesh.
- [ ] No VRML terms appear in generic renderer declarations.
- [x] Any missing generic geometry operation becomes an Architectural Review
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
