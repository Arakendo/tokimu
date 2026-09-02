# CGM Corpus

`cgm-corpus` is an example-side inspection and importer incubator for selected
WebCGM fixtures.

Its first boundary is deliberately source-structural:

```text
CGM bytes
    -> bounded binary element framing
    -> metafile and picture lifecycle
    -> inspectable elements and diagnostics
```

This crate does not define a Tokimu CGM capability. It performs no rendering,
mesh creation, or engine-state mutation. Its admitted primitive adapter can
lower bounded source geometry into `VectorPath` while preserving CGM-only
provenance and fill/edge/stroke intent beside that provider-neutral path. CGM
solid-interior classification is source evidence only. A bounded,
importer-owned resolver may retain a raw absent `CLIP INDICATOR` while deriving
the documented CGM-profile default `On`; explicit `Off` remains distinct. That
resolved fact may feed a corpus-private generic rectangle-clip control, just
as a selected explicit solid/no-edge palette-resolved input may feed a
corpus-private generic fill control. Neither control changes the ordinary
source-to-vector CGM pipeline or admits a composite CGM presentation profile.
Colour/palette policy beyond the selected explicit evidence, edge-width,
renderer policy, raster execution, and composite source semantics remain
inside this adapter until new evidence and review justify a different boundary.

Selected text fixtures preserve bounded positioned-text, restricted-text, and
append-text source records beside geometry. These records retain the source
position where present, restriction values where present, final flag, active
CGM state, and string, but do not select a font, shape or lay out text,
generate glyph outlines, or emit renderer commands. Text remains a
foundational presentation capability outside the CGM importer.

`CHRHGT01`, `CHRORI01`, `TXTALN01`, `CHRSPA01`, and `TXTPTH01` establish a
bounded source-state profile for text: integer character height, encoded
character spacing, up/base orientation vectors, text-path direction, alignment
enums, and encoded continuous-alignment values. These remain snapshots on CGM
text records; they are not interpreted as a font size, shaped run, layout
policy, glyph placement, or renderer command.

The selected cell-array fixture preserves bounded raster source metadata beside
geometry: its three VDC corners, dimensions, local colour precision,
representation, active source state, and encoded payload length. It does not
decode pixel data, select a texture representation, create image resources, or
emit renderer commands. Raster presentation remains outside this importer.

The current profile admits only binary encoding. Unknown elements remain
visible as structured diagnostics carrying class, element ID, picture, and
source offset.

Every retained attribute, primitive, text record, and cell-array header keeps
the exact source element index and byte offset that produced it. Selected-fixture
regression coverage verifies that those records remain within their owning
picture body, retain the corresponding importer-owned element classification,
and observe only the earlier attribute mutations named by their snapshot count.
This is source-provenance evidence for diagnostics and later lowering; it does
not make source elements part of provider-neutral vector contracts.

See `docs/Libraries/cgm-corpus-testing.md` for the corpus plan, fixture
provenance, selection policy, and graduation criteria.

## Local S1000D Compatibility Inventory

The optional S1000D scanner inventories a separately supplied,
no-redistribution fixture root without making that material a workspace-test or
package dependency:

```powershell
cargo run -p cgm-corpus --bin s1000d-cgm-scan -- --root third-party-no-redist/S1000D
```

The selected integer diagnostic-stroke profile can be exercised separately:

```powershell
cargo run -p cgm-corpus --bin s1000d-cgm-diagnostic-stroke -- --root third-party-no-redist/S1000D --file Issue4.1/ICN-07GB6-BIKECI0001-001-01.CGM
```

The broad real-coordinate pressure profile uses the same diagnostic-only
operation with independently measured point, vertex, and mesh-byte ceilings:

```powershell
cargo run -p cgm-corpus --bin s1000d-cgm-diagnostic-stroke -- --profile s1000d-real-mixed-path-diagnostic-outline-pressure-v1 --root third-party-no-redist/S1000D --file Issue2.3/ICN-S1000DBIKE-AAA-D000000-0-U8025-00502-A-04-1.CGM --output target/cgm-corpus/s1000d/diagnostic-stroke-real.json
```

It emits metadata and source-element vertex ranges below `target/`; it does not
copy the CGM. Its uniform stroke is explicitly a diagnostic outline, not CGM
line-style or paint realization. The probe enforces profile-local work/output
ceilings and fingerprints both grouped geometry and the source-element range
table so repeated local preparations can be compared without treating timings
as deterministic.

The default report is `target/cgm-corpus/s1000d/compatibility.json`. It contains
relative identities, hashes, duplicate groups, bounded structural counts, raw
numeric-descriptor bytes, typed stopping stages, and separate source, vector,
and presentation outcomes; it contains no source CGM payload. Presentation
remains `diagnostic-only` until a bounded product profile is admitted. Missing
local fixtures produce an explicit
`not-run-local-fixtures-unavailable` observation. Raw descriptor bytes are
inventory evidence only and must not be interpreted without an authoritative
CGM encoding source.

Scan schema `s1000d-local-compatibility-v6` also records an AR-0034
corpus-private diagnostic-outline classification for each unique payload. The
predicate is deliberately selective: it requires complete finite primitive
lowering, one nonempty picture, no source text, no unexecuted defaults, no
active or unresolved clipping, resolved line colour/type/width observations,
and fixed source/primitive/contour/point ceilings. Every result carries one
deterministic acceptance or rejection reason plus the retained deferred feature
kinds. `candidate` means only “worth bounded diagnostic-outline inspection”; it
does not admit the source into the Asset Viewer or claim faithful CGM/S1000D
presentation.

One such candidate can be probed without adding a filename profile:

```powershell
cargo run -p cgm-corpus --bin s1000d-cgm-diagnostic-stroke -- --profile ar-0034-structural-diagnostic-outline-candidate-v1 --root third-party-no-redist/S1000D --file Issue2.3/ICN-S1000DBIKE-AAA-DA00000-0-U8025-00504-A-04-1.CGM --output target/asset-viewer/ar0034-new-candidate-00504-a.json
```

That profile remains local and diagnostic-only. It preserves the same 1 MiB
source and 4 MiB estimated-mesh ceilings while bounding primitives, points,
generated vertices, triangles, ranges, diagnostics, and grouped resources.

The observed `(0,9,23)` descriptor meaning is attributed to FIPS PUB 128 / ANSI
X3.122-1986 Part 3, clauses 5.5, 7.3, and 7.5. The importer recognizes that
descriptor as 32-bit IEEE floating point and retains the standards-defined
fixed-32 default separately. The bounded real-coordinate profile preserves
explicit/defaulted extent provenance and lowers evidenced path, conic, and
PolyBezier forms through the same provider-neutral `VectorPath` boundary as
integer VDC. PolyBezier continuity remains CGM-owned: continuity 1 consumes
independent four-point cubic groups and emits separate open contours, while
continuity 2 consumes one initial point followed by three points per connected
cubic and emits one connected open contour. Cubics use the same fixed
32-segment importer-side approximation profile as the admitted CGM curve
families. This is deterministic diagnostic geometry, not a source-fidelity or
provider-neutral native-curve guarantee.
