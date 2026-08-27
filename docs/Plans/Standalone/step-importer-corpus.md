# STEP Importer Corpus

## Status

Planned as of 2026-08-26. No STEP bytes, parser, CAD kernel dependency, B-rep
contract, canonical model, or tessellation policy are admitted by this plan.
MVP 0 may begin with the NIST acquisition and profile audit.

## Purpose

Build a bounded, reproducible STEP importer corpus beginning with NIST AP203 and
AP242 validation cases, then use it to develop source-faithful Rust import
evidence without reducing STEP to "another triangle model format."

The governing flow is:

```text
pinned STEP Part 21 exchange file
                |
                v
bounded lexical and instance decode
                |
                v
importer-owned product/topology/geometry observation
                |
                +------------------------------+
                |                              |
                v                              v
source inspection / PMI                 explicit preparation
                                               |
                                               v
                                      derived presentation mesh
```

A derived mesh is useful output. It is not the authoritative replacement for
product structure, B-rep topology, analytic or spline geometry, units,
tolerances, validation properties, or PMI.

## Source Basis

The first corpus source is NIST's public Model-Based Enterprise PMI validation
collection:

- Fully-Toleranced Cases (FTC) and Combined Test Cases (CTC) include STEP AP203
  and AP242 files, many with graphical and semantic PMI.
- Simplified Test Cases (STC), developed in 2023, retain corresponding FTC
  geometry with less complicated PMI and publish AP242 files.
- FTC 07-10 and CTC 02/04 provide assembly pressure.
- NIST states that the test cases, CAD models, and STEP files may be used
  without restriction, requests acknowledgement, disclaims endorsement, and
  prohibits promotional use of the NIST logo.
- NIST reports that these cases are used by CAx-IF for STEP AP242 implementation
  testing.

CAx-IF and other benchmark rounds may become a second source after their exact
download access, revision, and redistribution terms are audited. Relevance is
not redistribution permission.

## Goals

- Pin a bounded AP203/AP242 corpus with exact files, schema declarations,
  provenance, hashes, use terms, and acknowledgements.
- Decode ISO 10303-21 exchange structure with explicit resource ceilings and
  deterministic diagnostics.
- Preserve entity instances, references, declared schemas, product structure,
  representation relationships, units, and source identity before selecting
  geometry meaning.
- Establish bounded source observations for B-rep topology and analytic/spline
  geometry without making a third-party CAD kernel the semantic owner.
- Keep assembly occurrence identity and transforms distinct from duplicated
  part geometry.
- Preserve semantic PMI, graphical PMI, validation properties, and tolerances
  as attributed source evidence until a consumer earns interpretation.
- Make tessellation an explicit, deterministic derived artifact with named
  inputs, policy, tolerances, diagnostics, and failure containment.
- Exercise native and WASM-compatible syntax/source decoding where practical.
- Report coverage by selected files, application protocols, schema editions,
  entity families, and supported semantic profiles without implying full STEP
  conformance.

## Non-Goals

- Implementing all of ISO 10303 or every application protocol.
- Claiming AP203, AP214, AP242, or CAx-IF certification.
- Vendoring copyrighted ISO EXPRESS schemas or standard text without a separate
  licensing review.
- Treating `.stp`, `.step`, and `.p21` as triangle-mesh containers.
- Defining a universal CAD kernel, modeling system, constraint solver, or CAM
  stack.
- Repairing invalid B-reps silently.
- Rendering or authoring PMI before its semantic ownership is selected.
- Making Open Cascade, STEPcode, or another library a stable dependency merely
  because it can read the selected files.
- Defining one monolithic `CanonicalModel` for STEP, GLB, FBX, and VRML.
- Allowing provider-specific topology or handles into Tokimu renderer APIs.
- Requiring browser tessellation of complex CAD models in the first corpus.

## Ownership Boundaries

### STEP importer

Owns Part 21 grammar, header/data sections, entity instance/reference decode,
declared schema/profile identification, source ordering, source-specific
defaults, and diagnostic attribution.

The importer may retain unknown entity names and bounded argument trees. It must
not pretend that syntactic decode proves schema-valid or geometrically valid
meaning.

### CAD semantic interpretation

Initially remains corpus/importer-private. It owns selected product structure,
representation, topology, geometry, unit, tolerance, validation-property, and
PMI interpretations under explicitly named AP/schema profiles.

If exact B-rep topology, analytic geometry, or PMI becomes a shared Tokimu
capability, that ownership must be selected by Architectural Review first.

### Preparation and renderer

Preparation may derive finite presentation geometry under an explicit policy.
The renderer consumes ordinary provider-neutral geometry and materials; it does
not own STEP entities, EXPRESS schema semantics, B-rep healing, tolerances,
assemblies, or PMI.

## Proposed Repository Shape

Names remain provisional through MVP 0:

```text
third-party/fixtures/step-corpus/
    README.md
    provenance.json
    inventory.json
    selection-v1.toml
    upstream/                 # only where redistribution is verified

corpus/lib/step-corpus/
scripts/prepare-nist-step-corpus.ps1
scripts/verify-step-corpus.ps1
docs/Libraries/step-corpus-testing.md
```

The corpus manifest must record each file's application protocol/schema,
edition where discoverable, source test case, part/assembly role, PMI class,
expected semantic stage, dependencies, and hash.

## Delivery Model

The plan uses gated MVPs because syntax decoding, schema interpretation, CAD
topology, geometry evaluation, PMI, assemblies, and tessellation are distinct
claims. A passing Part 21 parser does not authorize B-rep or presentation
semantics.

| MVP | Outcome | Initial gate state |
| --- | --- | --- |
| 0 | NIST provenance, license, profile inventory, bounded selection | Ready for source audit |
| 1 | Bounded Part 21 syntax and instance-reference decode | Waiting on MVP 0 |
| 2 | Importer-owned source instance graph and stage diagnostics | Waiting on MVP 1 |
| 3 | One bounded AP203 geometry/topology profile | Waiting on MVP 2 |
| 4 | Units, placements, analytic/spline geometry, tolerances | Waiting on MVP 3 |
| 5 | Product structure and assembly occurrences | Waiting on MVP 3 |
| 6 | AP242 PMI and validation-property retention | Waiting on MVP 2; interpretation gated |
| 7 | Explicit source-to-prepared tessellation study | Architectural gate not satisfied |
| 8 | Cross-target hardening and admission review | Waiting on prior evidence |

## MVP 0: Acquisition, Provenance, And Profile Selection

### Start Gate

- [ ] Record the NIST landing page, direct file URLs, retrieval date, test-case
      definitions, and any available published checksums.
- [ ] Retain NIST use/disclaimer text and acknowledgement requirements.
- [ ] Audit archive/container structure and exact `.stp`, `.step`, and `.p21`
      files before selecting cases.
- [ ] Identify each selected file's `FILE_SCHEMA` declaration rather than
      inferring its profile from the download directory name.
- [ ] Keep CAx-IF files out of the vendored selection until their terms are
      independently verified.

### Work

- Inventory NIST FTC, STC, CTC, and available assembly cases by:
  - AP/schema declaration and edition;
  - file size and entity count;
  - geometry-only, semantic PMI, graphical PMI, or combined role;
  - part versus assembly/product-structure role;
  - external dependencies and companion definitions/results.
- Select a small `v1` matrix containing:
  - one minimal geometry-only AP203 witness;
  - the AP242 counterpart for differential source evidence where available;
  - one simple planar/linear B-rep witness;
  - one curved analytic surface witness;
  - one spline/NURBS pressure witness;
  - one STC semantic-PMI witness;
  - one graphical-PMI witness;
  - one assembly occurrence/placement witness from FTC 07-10 or CTC 02/04;
  - explicit units and validation-property witnesses;
  - malformed/truncated, unresolved-reference, oversized-aggregate, unsupported-
    schema, and unsupported-entity fixtures generated or retained with clear
    provenance.
- Record expected outcomes by stage without assuming that a reference CAD image
  proves exact topology or tessellation.

### Completion Gate

- [ ] Every selected byte has a reproducible source and hash.
- [ ] Use, acknowledgement, and repository-size dispositions are explicit.
- [ ] The selected denominator is reported by actual file/profile, not by NIST
      web-page case count alone.
- [ ] AP/schema declarations and part/assembly relationships are recorded.
- [ ] No ISO schema or text is vendored without verified permission.

## MVP 1: Bounded Part 21 Decode

### Start Gate

- [ ] MVP 0 is complete.
- [ ] Resource ceilings are selected before decoding untrusted files.
- [ ] Syntax records can remain importer-local and schema-neutral.

### Work

- Decode ISO-10303-21 prologue/epilogue, `HEADER`, `DATA`, entity instances,
  comments, strings, binary/hex forms where selected, integers, reals, enums,
  omitted/derived markers, typed parameters, aggregates, and references.
- Preserve `FILE_DESCRIPTION`, `FILE_NAME`, and `FILE_SCHEMA` records with source
  locations and raw values.
- Support forward references without requiring source-order resolution.
- Enforce ceilings for source bytes, tokens, entity instances, aggregate depth
  and elements, string size, reference fan-out, diagnostics, and retained raw
  argument data.
- Reject malformed syntax, duplicate instance IDs, missing terminal sections,
  invalid escapes/numbers, and limit violations deterministically.

### Completion Gate

- [ ] Selected files produce deterministic header/entity/reference inventories.
- [ ] Invalid input produces bounded attributed diagnostics and no fabricated
      semantic graph.
- [ ] Syntax decode compiles for `wasm32-unknown-unknown` without filesystem or
      native CAD-kernel assumptions.
- [ ] Unknown entities remain bounded source records rather than decode failure
      unless a selected limit or grammar rule is violated.

## MVP 2: Source Instance Graph And Stage Attribution

### Start Gate

- [ ] MVP 1 is complete.
- [ ] Instance identity remains distinct from logical asset, semantic artifact,
      prepared geometry, persistence, and provider identity.
- [ ] Schema/profile support can be stated explicitly rather than guessed.

### Work

- Resolve bounded instance references into an importer-owned graph while
  preserving raw arguments and source order.
- Detect unresolved references and selected forbidden cycles without assuming
  every cycle is invalid across all STEP semantics.
- Classify entities by known/unknown and interpreted/uninterpreted profile.
- Produce deterministic inventories and repository-relative fingerprints.
- Attribute failures separately to container/syntax, reference resolution,
  schema/profile interpretation, topology, geometry evaluation, assembly, PMI,
  preparation, and presentation.
- Prove an interpretation failure leaves the decoded source graph inspectable.

### Completion Gate

- [ ] Syntax success is not reported as schema or geometry success.
- [ ] Unknown/uninterpreted entities remain visible in coverage reports.
- [ ] Failed later stages preserve source evidence.
- [ ] No public generic graph or canonical model is introduced.

## MVP 3: Bounded AP203 Topology And Geometry Profile

### Start Gate

- [ ] MVP 2 is complete on the selected geometry-only witness.
- [ ] The chosen AP/schema edition and exact supported entity set are recorded.
- [ ] Topological identity and analytic geometry identity remain distinct.
- [ ] Continuing requires no stable Tokimu CAD/B-rep contract.

### Work

- Interpret only the entity chain needed for one selected product/shape
  representation and manifold solid B-rep.
- Preserve shells, faces, bounds, loops, oriented edges, edges, vertices, and
  their orientation/reference relationships.
- Interpret the minimal Cartesian points, directions, vectors, axes,
  placements, lines, planes, and circles required by the witness.
- Validate finite values, reference domains, loop closure, orientation facts,
  and explicit manifold claims without silently healing source data.
- Retain a source topology report independent of any presentation mesh.

### Completion Gate

- [ ] Source topology can be inspected and fingerprinted without tessellation.
- [ ] Orientation and sharing are preserved rather than flattened into duplicate
      triangles.
- [ ] Unsupported topology/geometry fails at an explicit semantic stage.
- [ ] No renderer or mesh API is used as storage for source B-rep meaning.

## MVP 4: Units, Placements, Curves, Surfaces, And Tolerances

### Start Gate

- [ ] MVP 3 is complete for a planar witness.
- [ ] Unit normalization policy preserves source units and records derivation.
- [ ] Tolerance use is separated into source-declared, importer-policy, and
      preparation-policy values.
- [ ] Each added curve/surface family has a real selected witness and expected
      source relationships.

### Work

- Add selected SI/conversion-based units, representation contexts, and nested
  placements.
- Add analytic curve/surface families only as required by the selected cases.
- Add bounded B-spline/NURBS records with explicit degree, knot, multiplicity,
  weight, and control-point validation.
- Preserve trimming/boundary relationships separately from underlying surface
  definitions.
- Record validation properties and source tolerances without treating them as
  universal tessellation tolerances.

### Completion Gate

- [ ] Source-space observations remain reproducible before normalization.
- [ ] Evaluated points/derivatives, if implemented, are finite and bounded.
- [ ] Tolerance provenance is explicit.
- [ ] Unsupported or inconsistent geometry cannot silently degrade to a mesh.

## MVP 5: Assemblies And Product Structure

### Start Gate

- [ ] One selected NIST assembly's files and part relationships are completely
      inventoried.
- [ ] Part identity, product definition, representation identity, occurrence
      identity, and transform identity are distinguishable.
- [ ] No cross-format hierarchy vocabulary is admitted solely for this case.

### Work

- Interpret the minimum product/representation relationship chain needed by the
  selected assembly.
- Preserve repeated occurrences without duplicating authoritative part source.
- Resolve placements under a named convention and detect cycles/missing parts.
- Produce an assembly observation whose occurrences link to retained part
  observations and whose failure does not erase valid parts.

### Completion Gate

- [ ] Reused parts retain stable source identity and distinct occurrence
      identity/transforms.
- [ ] Missing or cyclic assembly relationships fail with bounded diagnostics.
- [ ] The result may pressure AR-0011 but does not settle a generic hierarchy or
      model contract.

## MVP 6: PMI And Validation Evidence

### Start Gate

- [ ] MVP 2 can retain all relevant entity records without data loss.
- [ ] Selected fixtures distinguish semantic PMI, graphical PMI, and validation
      properties.
- [ ] A consumer question is named before PMI meaning is lowered.

### Work

- First inventory and link PMI-related source entities without rendering or
  evaluating them.
- Compare AP203 geometry-only and AP242 counterparts only for claims supported
  by the NIST case documentation.
- Preserve datum, tolerance, annotation, presentation, and validation
  relationships as separate source evidence where selected.
- Open an Architectural Review before defining provider-neutral measurement,
  annotation, tolerance, or manufacturing semantics.

Parking with source-faithful, uninterpreted PMI is an acceptable result.

## MVP 7: Explicit Tessellation Study

### Start Gate

Do not begin because a viewer wants triangles. Require:

- [ ] selected source topology and geometry observations are validated;
- [ ] a named tessellation policy defines chord/angular tolerance, units,
      orientation, seams, degenerate handling, and resource limits;
- [ ] source and derived identities plus derivation links are explicit;
- [ ] failure preserves the source B-rep and produces no partial authoritative
      mesh;
- [ ] any third-party kernel candidate has license, native/WASM, determinism,
      diagnostics, and ownership evidence;
- [ ] an Architectural Review confirms whether existing presentation geometry
      operations suffice or a CAD geometry boundary is required.

### Work

- Build a corpus-private derived-mesh shadow for the smallest selected solid.
- Compare at least one independent implementation or trusted measurement where
  available without treating it as semantic authority.
- Validate finiteness, winding, adjacency expectations, closedness where
  applicable, deviation observations, deterministic fingerprints, and limits.
- Attribute decode, topology, geometry evaluation, and tessellation failures
  independently.

### Completion Gate

- [ ] Rebuilding under the same source/policy yields the same structural result
      or explicitly documents unavoidable provider variance.
- [ ] Changing policy creates a distinct derived identity without changing
      source identity.
- [ ] The renderer receives only ordinary prepared geometry.
- [ ] No claim is made that tessellation preserves all STEP/CAD meaning.

## MVP 8: Cross-Target Hardening And Admission Review

### Start Gate

- [ ] Positive, malformed, unsupported-schema, unsupported-entity, reference,
      topology, unit, assembly, PMI-retention, and preparation witnesses exist.
- [ ] Coverage is reported against the audited NIST selection.
- [ ] Native/WASM scope and any native-only geometry provider are explicit.

### Work And Completion Gate

- Run formatting, strict Clippy, workspace tests, WASM checks, corpus
  verification, resource-ceiling tests, and deterministic replay.
- Publish `docs/Libraries/step-corpus-testing.md` with exact commands and
  evidence authority.
- Compare any shared-asset pressure with AR-0011 without forcing STEP into a
  GLB/FBX-shaped model.
- Open a separate review if exact CAD topology, analytic geometry, assemblies,
  units/tolerances, or PMI require a new Tokimu-owned capability.
- Record one of: syntax/source importer only, existing generic operations
  suffice for a bounded profile, accepted CAD semantic boundary, or parked
  architectural pressure.

## Initial Fixture Matrix

| Family | First evidence sought | Expected authority |
| --- | --- | --- |
| Part 21 syntax | headers, data, values, references | syntax/source structure |
| Profile | `FILE_SCHEMA` AP203/AP242 declarations | supported-profile selection |
| Product | product-to-shape representation chain | source semantic relationship |
| Topology | solid, shell, face, loop, edge, vertex | source B-rep observation |
| Analytic geometry | line/plane/circle/cylinder | bounded geometry interpretation |
| Spline geometry | one B-spline/NURBS case | retained/evaluated source geometry |
| Units | SI and/or converted units | source unit plus explicit normalization |
| Assembly | repeated part occurrence and placement | source/occurrence identity |
| PMI | semantic and graphical examples | retained source evidence initially |
| Validation | NIST validation properties | comparison evidence, not self-certification |
| Invalid | malformed, unresolved, oversized, unsupported | bounded attributed failure |

## Evidence And Documentation Requirements

Every run should retain:

- source test case, direct URI/path, retrieval date, hash, and acknowledgement;
- Part 21 implementation level and `FILE_SCHEMA` values;
- selected application protocol/schema edition when known;
- configured source/entity/reference/aggregate/geometry ceilings;
- decoded, interpreted, uninterpreted, unsupported, and failed entity counts;
- product, representation, topology, geometry, assembly, PMI, and validation
  observations by stage;
- source and derived identities and derivation policy where preparation occurs;
- native/WASM target, provider, build profile, diagnostics, and timing authority;
- explicit statement that visual similarity or triangle count is not proof of
  equivalent CAD semantics.

## Architectural Stop Conditions

Return to architectural review before:

- admitting public B-rep, analytic geometry, CAD assembly, unit/tolerance, PMI,
  or manufacturing vocabulary;
- adopting a CAD kernel as semantic authority or mandatory provider;
- lowering unsupported or invalid source silently to repaired triangles;
- treating mesh preparation as canonical source truth;
- unifying STEP, GLB, FBX, or VRML under a monolithic model record;
- vendoring ISO schemas or standards without a verified license;
- interpreting PMI or tolerances beyond the selected consumer evidence;
- exposing STEP entity IDs or provider handles as Tokimu logical identities.

## References

- [NIST MBE PMI validation test cases and STEP downloads](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/mbe-pmi-0)
- [NIST STEP overview](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/step-nist)
- [NIST STEP File Analyzer and Viewer](https://www.nist.gov/services-resources/software/step-file-analyzer-and-viewer)
- [CAx Implementor Forum](https://www.mbx-if.org/home/cax/)
- `docs/Architectural Reviews/AR-0011-tosumu-backed-tasset-canonical-asset-output.md`
- `docs/Libraries/khronos-gltf-corpus-testing.md`
- `docs/Libraries/fbx-corpus-testing.md`
- `docs/ADR/ADR-0001-engine-boundaries.md`
- `docs/ADR/ADR-0003-capability-ownership-boundary.md`
- `docs/ADR/ADR-0005-admission-evidence-and-maintainer-exceptions.md`
- `docs/ADR/ADR-0017-observable-terminal-failure-and-host-crash-conformance.md`
- `docs/Tokimu Software Design Document.md`
