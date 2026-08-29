# Derived VRML97 Corpus Testing

## Candidate authority

The generated selection has bounded conversion-fidelity authority. The first
pin to Web3D stylesheet revision 40046 was deterministic but omitted explicit
authored fields. Immutable revision 35289 preserves the selected authored
values under Saxon-HE 10.9, and the preparation and offline verification paths
now execute named source-to-derived sentinels.

That authority is claim-specific rather than a generic release from
quarantine. A sixth sentinel proves the selected default Box exists in both
representations while `size` occurs zero times in each, so applying the
normative VRML97 default is not justified by an accidentally erased field.

Tokimu's first VRML97 corpus uses generated inputs with an explicit authority:

```text
authority = derived-from-pinned-x3d
```

It does not contain recovered original NIST `.wrl` files. The maintained Web3D
ConformanceNist X3D sources are pinned and converted through a pinned Web3D
stylesheet and XSLT processor. Historical reference media remains comparison
evidence, not source-byte or pixel-parity authority.

## Prepare

Preparation requires Java and network access:

```powershell
pwsh -NoProfile -File .\scripts\prepare-vrml97-corpus.ps1
```

The script:

1. verifies the manifest authority;
2. downloads hash-pinned Saxon-HE 10.9, XML Resolver 1.2, Web3D stylesheet,
   and X3D 3.0 DTD closure into `target/vrml97-tool-cache`;
3. downloads the 13 selected immutable X3D sources, one local texture
   dependency, archive catalog, README, and license;
4. converts each source to VRML97 with the pinned arguments;
5. retains converter diagnostics beside every generated fixture;
6. requires the one known `EXTERNPROTO` rename warning and rejects unexpected
   conversion warnings; and
7. verifies every source, dependency, evidence file, and derived output hash;
   and
8. requires named Box-field-omission, translation, indexed-geometry,
   texture-URL, material, interpolator, open-line, and point-topology fidelity
   sentinels.

The JARs and DTD tooling are cache inputs, not vendored fixture authority.

## Verify Offline

```powershell
pwsh -NoProfile -File .\scripts\verify-vrml97-corpus.ps1
```

Verification performs no network access. It checks:

- the derived authority labels in the manifest and corpus documentation;
- exactly 13 selected derived fixtures and 13 pinned sources;
- source and derived SHA-256 hashes;
- retained dependency closure;
- VRML97 headers;
- expected conversion diagnostics; and
- the retained archive README, catalog, and license hashes; and
- named source-to-derived semantic-fidelity sentinels.

The reported denominators are intentionally separate:

```text
selected importer inputs
    13 derived VRML97 fixtures / 13 pinned X3D source models

maintained upstream inventory
    761 converted X3D models / 66 directories

historical original NIST VRML97 inputs
    not recovered; no denominator claimed
```

## Evidence Limits

Passing preparation or verification proves acquisition, byte integrity,
deterministic conversion, and preservation of the named authored sentinels. It
does not prove:

- that a generated file is byte-identical to an original NIST VRML input;
- VRML97 conformance;
- semantic equivalence between every X3D construct and generated VRML97;
- historical browser/player pixel parity; or
- any Tokimu scene, animation, navigation, sensor, or behavior contract.

Parser-negative fixtures introduced during MVP 1 must be labelled as
Tokimu-authored reduced diagnostics. They must not inherit the
`derived-from-pinned-x3d` authority merely because they use a `.wrl` suffix.

## MVP 1 Syntax Decoder

The corpus-private decoder lives in `corpus/lib/vrml97-corpus`. It produces a
bounded structural token document with byte/line locations, balanced delimiter
evidence, declaration counts, and a path-independent fingerprint. It does not
claim field-aware node semantics. The selected files are now eligible inputs
for bounded importer work, but the existing 13-fixture test itself remains
lexer evidence only.

```powershell
cargo test -p vrml97-corpus
cargo clippy -p vrml97-corpus --all-targets -- -D warnings
cargo check -p vrml97-corpus --target wasm32-unknown-unknown
```

The nine cases in `diagnostic-v1.json` have the separate authority
`tokimu-authored-reduced-diagnostic`. Five malformed cases reject lexically,
two limit seeds reject under named test ceilings, and the missing-resource and
`Script` cases decode structurally while remaining deferred to their attributed
resource and behavior stages.

## MVP 2 Source Identity Observation

The importer-private `source` module adds a bounded identity observation over
the decoded token document. Distinct types represent source scopes, `DEF`
nodes, `USE` occurrences, and `ROUTE` declarations. Repeated `USE` occurrences
retain their own occurrence identity while resolving to one shared `DEF`
identity. No prepared geometry or public Tokimu scene/model graph is produced.
Repeated `DEF` names remain legal and `USE` resolves to the closest preceding
definition in the exact source scope, following the VRML97 name-scope rule.
Prototype body scopes do not capture an outer `DEF`.

Internal `PROTO` bodies receive nested source scopes. `EXTERNPROTO`
declarations are retained without inventing a local body scope. Resolved
`ROUTE` endpoints remain inert (`executed = false`); malformed or unresolved
declarations reject at the identity interpretation stage. A failure at this
stage leaves the already decoded syntax document available for diagnostics.
Ordered `EXTERNPROTO` URL alternatives are retained in both bracketed-list and
single-string source forms, but are never fetched or resolved.
Prototype instances retain a link to their preceding declaration and remain
unexpanded. A direct or enclosing recursive instance rejects before expansion.

The crate tests exercise these invariants and require successful identity
observation for all 13 selected derived fixtures. This evidence does not yet
establish general node/field defaults, prototype expansion, external URL
resolution, hierarchy, geometry, or behavior semantics.

The first bounded node/field profile observes `Box.size`. It records whether
the value was explicit or resolved from the normative `2 2 2` default, rejects
invalid or unsupported Box fields, and produces no geometry. This is one
selected-profile witness, not broad VRML97 node-schema coverage. Its selected
default case is authorized by a three-link chain: the pinned source contains an
empty Box, the derived source contains the corresponding empty Box, and the
importer applies the normative VRML97 default. Future authored-value profiles
need their own named fidelity sentinel; the existing Transform sentinel covers
only `translation`, not every Transform field.

The second bounded profile observes only `Transform.translation`. The selected
fixture retains all nine source-authored translations and its fidelity sentinel
counts all nine generated fields. `children` is skipped as opaque source syntax;
the profile does not establish hierarchy, transform composition, matrices, or
geometry. A Tokimu-authored diagnostic covers the normative zero default, while
unsupported Transform fields reject until separately selected and evidenced.

The third bounded profile retains `PositionInterpolator.key` and `keyValue`
from the selected `simple` witness. Both authored arrays and both derived arrays
are guarded by named fidelity sentinels. The importer validates nondecreasing
keys in `[0, 1]`, vector grouping, and one-to-one sample cardinality while
leaving evaluation false and all matching ROUTEs unexecuted.

The fourth bounded profile retains `IndexedFaceSet.coordIndex` and its inline
`Coordinate.point` values. The manifest checks both authored X3D fields and
both derived VRML fields. The profile preserves the exact `-1`-separated source
index stream, exposes checked contour groupings, validates coordinate tuple and
index ranges, and produces no triangles or provider-neutral mesh.

The fifth bounded profile retains `ImageTexture.url`, `repeatS`, and `repeatT`.
Its manifest sentinel proves both explicit repeat flags and both ordered URL
alternatives survive conversion. The importer applies the VRML97 repeat
defaults when omitted but never resolves a path, opens a packaged dependency,
or fetches a remote URL during source observation.

The sixth bounded profile retains the selected `Material` fields with
explicit/default attribution and unit-interval validation. The sentinel covers
all three selected material nodes and every authored field value. This remains
VRML97 source evidence: it creates no provider-neutral presentation material
and makes no color-space, lighting-model, or alpha-realization claim.

The seventh and eighth bounded profiles retain `IndexedLineSet` and `PointSet`
source topology. Their complete coordinate and index arrays pass ordered
numeric-sequence equivalence checks between pinned X3D and derived VRML97. The
profiles validate tuple and index bounds while leaving stroke and point
realization false.

The ninth and tenth bounded profiles retain the selected `Color.color` and
`Normal.vector` arrays alongside their `IndexedFaceSet` topology. The manifest
requires complete ordered numeric equivalence and proves that binding/index
fields omitted by the selected X3D sources remain omitted in derived VRML97.
The importer applies only the normative per-vertex defaults and performs no
attribute binding, vertex expansion, normal generation, or presentation
colour lowering.

The Tokimu-authored `Script` diagnostic also has an explicit inert observation:
its string payload and source extent remain visible, while execution and
resource resolution remain false. This is diagnostic authority, not a claim
about converted NIST script behavior.

## MVP 3 Bounded Preparation

The first preparation profile lowers only the selected default `Box`
observation into `tokimu-render`'s existing provider-neutral triangle-list
`Mesh`. It uses the generic cube topology, scales it to the retained source
size, and records the corpus-private preparation policy
`vrml97-box-source-space-triangle-list-outward-flat-normals-v1`.

The source observation remains unchanged and authoritative. Preparation rejects
before producing a mesh if a validated `f64` source size cannot be represented
as finite positive `f32` geometry. This slice makes no hierarchy, transform,
material, indexed-face, or world-space embedding claim.

The second preparation profile covers the selected all-default
`IndexedFaceSet`. Its sentinel additionally proves that `ccw`, `solid`,
`convex`, `creaseAngle`, `Color`, and `Normal` are absent in both pinned and
derived sources. Five retained convex contours lower by deterministic
counter-clockwise fan triangulation to 30 generic mesh positions with
normalized flat triangle normals. Source topology and applied defaults remain
separate from the derived mesh.

Preparation is intentionally paused before the per-vertex-colour witness.
`tokimu-render::Mesh` has no provider-neutral colour stream, and inventing one
or translating colours into unrelated material/texture mechanics would cross a
stable presentation-contract boundary. This is retained as an architectural
finding rather than hidden inside the VRML importer.

AR-0036's first executable comparison keeps VRML and GLB observations in
separate corpus-private report types. VRML retains eight RGB values against
eight source coordinates and six contours; GLB retains 24 decoded RGBA values
already aligned to 24 decoded positions. Both reach the same missing generic
operation, but their source binding and alpha provenance are not collapsed.
