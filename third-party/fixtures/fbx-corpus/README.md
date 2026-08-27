# FBX Corpus Fixtures

This directory contains a deliberately selected subset of the public `ufbx`
repository test data. It is evidence for FBX importer development, not an
official Autodesk conformance suite and not Tokimu's canonical model format.

## Pinned Source

- Repository: `https://github.com/ufbx/ufbx.git`
- Revision: `fcc5d6ba444cfd3eb80677dba5e37e493941abe5`
- Tag at selection: `v0.23.0`
- License used for redistribution: MIT alternative in upstream `LICENSE`

The upstream repository is dual-licensed under MIT or the Unlicense. Tokimu
retains the complete upstream notice and selects the MIT alternative for these
fixtures.

## Layout

```text
upstream/
    LICENSE
    data/
        selected FBX inputs
        selected OBJ reference outputs
selected/
    selection-v1.toml
    feature-matrix.md
```

The files under `upstream/` are byte-identical copies from the pinned revision.
The selection manifest records every FBX source and dependency checksum.

## Scope

Selection v1 contains:

- 33 FBX cases;
- 22 logical scenes;
- 12 ASCII and 18 binary encodings;
- Blender, Maya, 3ds Max, and synthetic failure cases;
- FBX versions 5800, 6100, 7400, 7500, and 7700;
- 13 OBJ reference artifacts used only as optional structural evidence.

The selection is 33 of 1,456 FBX files (2.27%) in the pinned repository
inventory. The full-repository count is acquisition evidence recorded at the
pinned revision; only the 33 selected files are vendored and locally
recountable. Selection success must not be reported as broad FBX compatibility.

The selection covers minimal cubes, version and encoding pairs, big-endian
binary data, UV sets, instancing, axis variants, external and embedded texture
source evidence, materials, Unicode names,
layered and held-interpolation animation source evidence, a larger n-gon
topology witness, skinning, blend shapes, and expected-invalid input.

The complete upstream repository contains substantially more exporter and fuzz
coverage. It is intentionally not vendored. Run the preparation script when a
fresh byte-identical copy of the selected files is needed:

```powershell
pwsh -NoProfile -File .\scripts\prepare-ufbx-fbx-corpus.ps1
```

Blender's official `blender-test-data` repository was also reviewed as an
independent exporter source. It is not part of this selection: its current
multi-gigabyte Git LFS distribution, fixture-specific redistribution terms,
and bounded pinned acquisition remain unresolved. No Blender test-data bytes
are copied here.

Ordinary tests and verification never access the network:

```powershell
pwsh -NoProfile -File .\scripts\verify-ufbx-fbx-corpus.ps1
```

Filtered diagnostic runs use exact reviewed-manifest metadata. Filters may be
combined; omit them to run the full selection at the requested stage:

```powershell
cargo run -p fbx-corpus --bin selection_runner -- `
  --exporter maya --version 7700 --encoding binary `
  --feature camera-source --stage source
```

Supported stages are `records`, `source`, `geometry`, `transforms`,
`materials`, `animation`, `skinning`, and `morph`. Rejection is reported as a
diagnostic stage observation because expected-invalid and intentionally
unsupported cases are useful corpus results rather than runner failures.

## Boundary

These fixtures may shape an FBX importer and provider-neutral imported-model
evidence. They do not admit `ufbx` types, FBX object graphs, transform quirks,
or material classes into Tokimu engine contracts.
