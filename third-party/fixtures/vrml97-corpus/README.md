# Derived VRML97 Corpus

> **Candidate derived corpus — bounded fidelity only.** The first pin to
> stylesheet revision 40046 was deterministic but erased explicit authored
> values. Revision 35289 is now pinned because named source-to-derived
> sentinels preserve translations, indexed geometry, texture URLs, material
> colour, and interpolator data. This establishes bounded conversion fidelity,
> not general VRML97 conformance or historical-source identity.

This corpus does **not** contain recovered original NIST VRML97 inputs.

Every `.wrl` fixture under `derived-from-pinned-x3d/` is deterministically
generated from a pinned Web3D `ConformanceNist` X3D source. Its authority is:

```text
authority = derived-from-pinned-x3d
```

Historical NIST/Web3D images and movies are comparison evidence only. They do
not prove that a generated `.wrl` is byte-identical to the original NIST input
or that Tokimu must reproduce a historical player pixel-for-pixel.

## Evidence chain

```text
pinned Web3D X3D source
    -> pinned X3dToVrml97.xslt
    -> pinned Saxon-HE processor and X3D DTD closure
    -> derived VRML97 fixture
    -> Tokimu parser/importer evidence
```

`selection-v1.json` records the immutable source URL and revision, source and
derived SHA-256 hashes, generator inputs, conversion diagnostics, dependency
closure, feature claim, and whether historical reference media is declared.

`diagnostic-v1.json` is a separate Tokimu-authored reduced matrix. Those files
carry `authority = tokimu-authored-reduced-diagnostic`; they are not converted
Web3D/NIST fixtures. Limit seeds name the deliberately smaller test ceiling
that makes them reject, while missing-resource and `Script` cases decode as
syntax and remain deferred to their attributed later stages.

The v1 denominator is **13 selected derived VRML97 fixtures generated from 13
pinned Web3D ConformanceNist X3D source models**. It is not a denominator of
original NIST `.wrl` files. The maintained Web3D catalog separately reports 761
converted X3D models across 66 directories.

That is a derived-corpus denominator, not a denominator of original NIST input.
The manifest makes ten named fidelity checks executable. The checks guard one
selected omission/default boundary plus the explicit fields that revision
40046 previously erased: an empty Box with no `size`, nine translations,
indexed topology and coordinates, texture URLs, material colour, and
interpolator keys/key values, complete open-line topology, and complete point
coordinates. The final two checks cover complete per-vertex colour and normal
arrays plus their topology, and prove selected binding/index fields remain
absent on both sides. The material check covers every authored field in all
three selected nodes. These checks grant only claim-specific authority, not
general conversion equivalence.

The default IndexedFaceSet check also proves that its selected `ccw`, `solid`,
`convex`, `creaseAngle`, colour, and normal fields remain omitted on both
sides. That absence authorizes only the normative-default preparation profile;
it does not establish general IndexedFaceSet conversion equivalence.

## Preparation

Preparation requires Java and network access. Tool JARs are cached under
`target/vrml97-tool-cache` and are never corpus authority by ambient version.
The exact artifacts and hashes are pinned in the manifest.

```powershell
pwsh -NoProfile -File .\scripts\prepare-vrml97-corpus.ps1
pwsh -NoProfile -File .\scripts\verify-vrml97-corpus.ps1
```

Verification is offline. It checks the selected sources, dependency, generated
outputs, retained archive evidence, and authority labels against the manifest.

## License

Selected Web3D source models, generated derivatives, and the retained archive
evidence use the Web3D Consortium open-source license retained at
`upstream-evidence/license.txt`. The selected source metadata also retains the
NIST derivative/disclaimer notices carried by Web3D.

Saxon-HE is downloaded as conversion tooling under MPL-2.0. XML Resolver is
downloaded as conversion tooling under the Apache License 2.0. Neither JAR is
vendored as a corpus fixture.
