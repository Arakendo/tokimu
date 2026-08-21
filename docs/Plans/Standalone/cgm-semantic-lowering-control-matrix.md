# CGM Semantic Lowering Control Matrix

| Field | Value |
| --- | --- |
| Status | Complete — separate source/default and generic-operation controls retained |
| Date | 2026-08-21 |
| Scope | `cgm-corpus` and `presentation-geometry-corpus` only |
| Governing review | AR-0034 |
| Shared-contract status | No new contract admitted |

## Purpose

Test whether the existing provider-neutral path, fill tessellation, and
rectangular clip operations can accept already-resolved CGM semantics without
CGM state crossing the boundary.

The pinned WebCGM corpus contains no single successfully inspected primitive
with every required fact. In particular, `INTSTL01` supplies explicit solid
fill, explicit indexed-colour resolution, and hidden edge state, while
`CLIPNG04` supplies an enabled subset clip but has a visible edge. The
experiment therefore uses independent controls. It must never report a
combined paint-and-clip mesh as an output of one CGM primitive.

## Authority and Direction

```text
CGM source record + CGM profile/default resolver
    -> corpus-private resolved semantic input
    -> generic VectorPath / fill rule / rectangle only
    -> existing tessellator or clip helper
    -> attributed control artifact
```

`cgm-corpus` owns source defaults, palette resolution, edge visibility, and
the decision to select a primitive. `ui-tools` receives only generic points,
fill rule, and rectangle coordinates. The renderer does not participate.

## Controls

### P1 — Explicit paint and hidden-edge control

Source: `INTSTL01`, selected closed primitive(s) with all of:

- explicit `INTERIOR STYLE SOLID`;
- fill colour resolvable from an explicit picture-local palette entry;
- explicit `EDGE VISIBILITY OFF`.

Expected lowering:

```text
closed provider-neutral path
    + chosen existing generic fill rule
    + resolved RGB observation
    + no stroke request
    -> generic fill tessellation
```

This control does not execute clipping. Its mesh artifact must identify the
exact source element and explain that the fill rule is the selected generic
control, not an assertion that all CGM interior styles use that rule.

Current evidence: `INTSTL01` source element 42 asserts the required three
source facts before invoking the existing nonzero generic-fill helper. Its
green indexed fill resolves through its picture-local palette and its rectangle
produces two finite, non-degenerate triangles. The separate 68-triangle
self-intersection result remains a generic tessellator regression, not P1.
This is test evidence only; the normal CGM artifact pipeline still does not
claim a CGM mesh artifact.

### C1 — Enabled subset-rectangle clipping control

Source: `CLIPNG04`, primitive snapshots under source elements 37 and 40, plus
the cell-array snapshot at source element 41 for source-only outcome evidence.

Premise:

- source rectangle is `[175, 250]..[750, 950]`;
- raw `CLIP INDICATOR` record is absent;
- FIPS PUB 128 Appendix E.4.4 supplies the CGM-profile default `On`;
- the suite documents the enabled clipped result.

Expected lowering:

```text
closed generic path eligible for rectangle clipping
    + normalized generic rectangle
    -> existing generic rectangle-clip helper
    -> finite clipped path artifact
```

This control does not suppress the source-visible edge or create an edge mesh.
It may prove only that an importer-owned effective `On` state supplies a
generic rectangle to the shared helper and that the result is finite and inside
that rectangle.

Current evidence: `CLIPNG04` source element 40 retains raw indicator absence,
derives effective `On` through the corpus-only documented-default resolver,
and produces a finite generic clipped path whose left bound is strictly inside
the original path's left bound. The source-visible edge remains retained and
unexecuted.

### Negative controls

- `CLIPNG01` has explicit `Off`; no rectangle-clip helper may run.
- Missing palette entries remain unresolved; they cannot produce P1 paint.
- Visible edge is not silently discarded to join P1 and C1.
- Raw absent indicator remains present in source artifacts even when C1 derives
  effective `On` in a corpus-private resolver.
- Cell arrays remain source/raster evidence; no texture or pixel decoding is
  introduced.

## Artifact and Attribution Requirements

Each control writes a separate deterministic JSON artifact below
`target/presentation-geometry-corpus/cgm-semantic-controls/`. P1 records its
generic fill output; C1 records its generic clipped-vector output. Every
downstream record retains:

- source fixture, element index, and byte offset;
- source fact versus derived CGM-default fact;
- generic operation selected (`fill`, `rectangle-clip`, or `none`);
- explicit statement of excluded semantics (edge, raster, bundles, or
  unresolved colour);
- failure stage and preservation of earlier source/vector artifacts.

No reference PNG differential result is an oracle for generic mesh geometry.
Reference imagery may only corroborate fixture selection and the expected
clipped-side direction.

## Acceptance

- [x] P1 produces finite, non-degenerate generic fill geometry without a
      stroke in a focused control test.
- [x] C1 produces finite generic clipped geometry inside the normalized
      rectangle in a focused control test.
- [x] `CLIPNG01` proves explicit `Off` blocks C1's operation.
- [x] Control artifacts retain source/default/derived provenance and do not
      contain a CGM type in shared geometry API surface.
- [x] Control artifacts describe P1 and C1 as independent controls, never as
      a composite CGM presentation result.

## Parking Criteria

Stop and return to AR-0034 if any condition requires:

- a shared CGM paint, bundle, palette, edge, or clip type;
- arbitrary polygon boolean clipping rather than the existing rectangle helper;
- source-raster/cell-array execution;
- a decision that P1 and C1 may be combined despite no corresponding upstream
  source primitive; or
- a new fill, edge, clip, or mesh public contract.

## Follow-up

The independent controls succeeded and AR-0034 closed with no new shared
contract. A future composite CGM rendering profile requires a genuine composite
source witness and a new review; this completed plan supplies no authority to
combine P1 and C1.

## References

- `docs/Architectural Reviews/AR-0034-cgm-semantic-lowering-boundary.md`
- `docs/Architectural Reviews/AR-0001-shared-vector-presentation-geometry.md`
- [FIPS PUB 128, Appendix E.4.4](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub128.pdf)
