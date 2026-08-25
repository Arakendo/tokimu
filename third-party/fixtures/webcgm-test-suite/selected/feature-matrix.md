# WebCGM Corpus Feature Matrix

This matrix records the intended v1 evidence boundary. A selected fixture is
not a passing conformance test until the corresponding parser and structural
artifact stages exist.

| Capability | Selected cases | Current status | Intended first evidence |
| --- | --- | --- | --- |
| Pinned source provenance | All 70 | Fixture ready | Archive and tree hashes |
| Binary encoding signature | 69 decoded plus `VDCEXT05` expected source-profile rejection | Lifecycle decoded / expected failure | Bounded element headers within the initial integer-only VDC profile |
| Metafile and picture lifecycle | 69 decoded plus `VDCEXT05` expected source-profile rejection | Lifecycle decoded / expected failure | Inspectable elements and picture boundaries within the initial integer-only VDC profile |
| Element inventory | `ALLELM01` | Source-only corpus case | broad lifecycle and element-count evidence without geometric lowering |
| VDC type, precision, scaling, and extent | `VDCEXT01` | Source-only corpus case | source-ordered VDC corners and picture-local descriptor state |
| VDC normalization | `VDCEXT01` | Helper decoded; source-only corpus case | source-order unit-square mapping; primitive consumer pending |
| Metric scaling calibration | `SCLMOD01` | Source-only corpus case | encoded picture-descriptor calibration retained without coordinate conversion or physical-unit policy |
| Real VDC source profile | `VDCEXT05` | Expected source-profile boundary | Typed `UnsupportedVdcType(1)` is retained as expected source-stage failure; no decoded source or vector artifact is fabricated |
| Polyline | `POLYLN01`, `LINSTL02`, `LINSTL06`, `LINCOL01` | Source-to-vector corpus cases | open `VectorContour`; dash, arrow, and line-colour source states remain explicit without choosing generic dash, arrow, or paint realization; stroke mesh pending |
| Disjoint polyline | `DPLYLN01` | Source-to-vector corpus case | each source point pair remains one separate open `VectorContour`; stroke mesh pending |
| Polymarker | `POLYMK01` | Source-only corpus case | source marker points, explicit type, raw size, and colour retained; provider-neutral marker realization remains unclaimed |
| Polygon | `POLYGN01`, `POLYGN02`, `POLYGN03` | Source-to-vector corpus cases | independently authored closed `VectorContour` controls; fill mesh pending |
| Rectangle | `RCTNGL01` | Source-to-vector corpus case | closed `VectorContour`; fill mesh pending |
| Circle | `CIRCLE01` | Source-to-vector corpus case | deterministic source-VDC flattening; fill mesh pending |
| Ellipse | `ELLIPS01`, `ELLIPS02`, `ELLIPS03` | Source-to-vector corpus cases | independent conjugate-diameter controls lower to finite closed paths; `ELLIPS03` also retains source edge-width state; fill and stroke mesh remain pending |
| Circular arc | `CIRARC01` | Source-to-vector corpus case | open counter-clockwise sweep; closure and stroke mesh pending |
| Circular arc close | `CRARCC01`, `CRARCC02` | Source-to-vector corpus cases | chord/pie selectors and an independent chord control lower to finite closed contours through existing `VectorPath`; paint and mesh remain pending |
| Elliptical arc close | `ELARCC01` | Source-to-vector corpus case | importer preserves CGM chord/pie selector over conjugate-diameter source geometry; both lower to finite closed contours through existing `VectorPath`; paint and mesh remain pending |
| Circular arc three point | `CRARC301` | Source-to-vector corpus case | importer reconstructs a finite circumcircle and selects the start-to-end sweep containing the source intermediate point; paint and mesh remain pending |
| Circular arc three point comparison | `CRARC302` | Source-to-vector corpus case | independent source witness confirms a three-point sweep retains open vector topology alongside ordinary construction polylines; paint and mesh remain pending |
| Circular arc three point orientation control | `CRARC303` | Source-to-vector corpus case | independent authored orientation control confirms source order continues to select an open finite sweep; paint and mesh remain pending |
| Circular arc three point close | `CRAR3C01` | Source-to-vector corpus case | importer preserves chord/pie selector while reconstructing the source-selected circle; both lower to finite closed contours; paint and mesh remain pending |
| Elliptical arc | `ELLARC01`, `ELLARC02` | Source-to-vector corpus cases | open conjugate-diameter sweeps, including an independently rotated basis; closure and stroke mesh remain pending |
| Polygon set | `PLGSET01`, `PLGSET02` | Expected source-to-vector boundaries | ordered 16-bit point records retain closed and independent open visible/invisible edge semantics; corpus runner reports the provider-neutral topology boundary explicitly |
| PolyBezier | `POLYBZ01`, `POLYBZ02`, `POLYBZ04` | Source-only corpus cases | Independent CGM continuity and integer VDC control-point records retained, including a continuous-mode control; shared cubic-path lowering remains unclaimed |
| Interior style | `INTSTL01`, `INTSTL02`, `INTSTL03`, `INTSTL04`, `INTSTL05`, `INTSTL06` | Source-to-vector and source-only corpus cases | standard solid source interior and explicit-palette solid-fill candidates retained beside finite vector paths; `INTSTL02` retains raw absent style state despite upstream hollow-style documentation; empty value 4, hatch value 3 with explicit hatch-index snapshots, and pattern value 2 with explicit pattern-index snapshots remain source state without generic empty, hatch, or pattern realization; `INTSTL06` independently retains pattern and edge snapshots through an inverted VDC extent |
| Pattern table | `PATTBL01`, `PATTBL02`, `INTSTL06` | Source-only corpus cases | 64 maximum-count and 9 varying-dimension source table headers with encoded payload spans retained under 16-bit color-index precision; `INTSTL06` independently supplies six 8x8 headers beside changing pattern-index state; pattern cells, textures, sampling, and paint remain deferred |
| Line caps | `LINCAP01`, `LINCAP02` | Source-to-vector corpus cases | active source state and an independent six-pair line-end/dash-cap comparison retained beside finite vector paths; provider-neutral cap and dash intent pending |
| Line joins | `LNJOIN01` | Source-to-vector corpus case | active source state retained beside finite vector paths; provider-neutral join intent pending |
| Mitre limit | `MITRLM01` | Source-to-vector corpus case | exact encoded source value retained beside finite open paths; real-number interpretation and generic stroke expansion remain pending |
| Edge type | `EDGSTL01` | Source-to-vector corpus case | explicit source edge types 2–5 retained beside finite closed paths; type-1 remains an unresolved CGM default and generic edge realization is pending |
| Edge color | `EDGCOL01` | Source-to-vector corpus case | indexed edge-colour source state retained beside finite closed paths; generic paint and edge realization remain pending |
| Clipping | `CLIPNG01`, `CLIPNG03` | Source-to-vector corpus cases; C1 negative controls | ordered clip controls retained beside finite vector paths; explicit `OFF` blocks C1 clipping execution |
| Additional clipping state | `CLIPNG02`, `CLIPNG05` | Source-only corpus cases | `CLIPNG02` broadens clip-control source evidence; `CLIPNG05` preserves two distinct raw-absent rectangle snapshots in one picture without claiming composite clip execution |
| Enabled subset clipping | `CLIPNG04` | Source-only corpus case; C1 generic clip control | suite documents `ON`; binary retains subset rectangle and raw indicator absence; the importer-owned resolver supplies a generic rectangle to C1, while paint, visible edge, raster, and ordinary-pipeline clipping remain deferred |
| Restricted and append text | `APNTXT01` | Source-only corpus case | source positions, restriction values, final flags, active state, and strings are retained; font selection, shaping, layout, glyph synthesis, and rendering deferred |
| Character height, orientation, and alignment | `CHRHGT01`, `CHRORI01`, `TXTALN01` | Source-only corpus case | repeated integer character heights, independently witnessed up/base orientation vectors and alignment enums, plus raw continuous-alignment values, are retained in text-record state; font selection, shaping, layout, glyph synthesis, and rendering deferred |
| Character spacing | `CHRSPA01` | Source-only corpus case | encoded real-number source bytes are retained in text-record state; spacing is not interpreted as a font metric or layout adjustment |
| Text path | `TXTPTH01` | Source-only corpus case | CGM path direction enum is retained in text-record state; it is not converted into glyph placement or a transform |
| Cell array | `CELARY01` | Source-only corpus case | three corners, dimensions, local precision, representation, state, and payload span are retained; texture/raster lowering deferred |
| Color selection mode | `COLRMD01`, `COLRMD02` | Source-to-vector and source-only corpus cases | finite first-picture direct-colour path evidence plus exact source-order direct/indexed mode records and colour-table mutations |
| Color value extent | `COLVAL01` | Source-to-vector corpus case | metafile-local direct RGB component range retained and narrowly normalizable; no paint conversion claimed |
| Background colour | `BGCOLR04` | Source-only corpus case | indexed picture-descriptor colour retained without selecting a renderer clear, paint, or compositing policy |
| Colour table | `COLTAB01` | Source-only corpus case | five ordered 8-bit palette updates and authored indices retained without paint or text realization |
| Width/size specification modes | `SPECMD03`, `SPECMD05` | Source-only corpus cases | ordered descriptor/body modes plus independent four-line-mode control retained without width conversion or realization |
| Real precision | `REALPR01` | Source-only corpus case | upstream fixed-point real-precision descriptor is retained as an explicit diagnostic; raw width and marker-size bytes do not become generic numeric semantics |
| Reference image identity | All 70 | Fixture ready | complementary PNG hash |
| General text presentation | None | Explicitly excluded | CGM source records do not own font selection, shaping, layout, glyph synthesis, or rendering |
| Cell arrays and raster | None | Explicitly excluded | future raster boundary |
| DOM, XCF, links, interaction | None | Explicitly excluded | future WebCGM profile work |

## Current Denominators

The generated `inventory.json` is authoritative for exact file counts. The
upstream publication describes approximately 345 tests; the archive contains
353 `.cgm` files because support/target files and test-case identity are not
one-to-one.

```text
70 selected unmodified static CGM sources
70 selected reference PNGs
69 selected cases reach complete lifecycle evidence
1 selected case reaches an expected source-profile failure
Selected decoded cases inspect explicit source-state attributes where present
Selected primitive records snapshot active explicit presentation state
5 primitive semantic cases
14 vector-lowered primitive families
33 source-only corpus-runner cases
34 source-to-vector corpus-runner passes
1 expected source-profile boundary
2 expected source-to-vector topology boundaries
0 mesh cases
0 conformance claims
```
