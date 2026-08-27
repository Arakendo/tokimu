# Reproducibility Does Not Establish Semantic Fidelity

A deterministic transformation proves that the same pinned inputs and tool
profile produce the same output. It does not prove that the output preserves
the source meaning needed by a downstream consumer.

Keep these claims separate:

```text
pinned source + pinned transformation + pinned tool
    -> reproducible output identity

named source facts survive in output
    -> bounded semantic-fidelity evidence

all source meaning survives
    -> broader conformance claim requiring broader evidence
```

Before admitting generated corpus data for semantic importer work, select
small, feature-specific sentinels on both sides of the transformation. A
sentinel should name an authored source fact and the exact derived fact that
must remain observable. Hash checks and sentinels should both run: the hash
detects transformation drift, while the sentinel prevents a consistently wrong
transformation from authenticating itself.

Do not hand-repair generated output. A repair creates a new authority chain and
hides whether the generator preserved the source. Instead, retain the failed
output as a falsifier, correct or replace the transformation profile, and
regenerate every affected derivative.

## VRML97 Evidence

The first Tokimu derived-VRML97 profile pinned Web3D stylesheet revision 40046.
It generated deterministic output while erasing explicit translations,
indexed topology and coordinates, texture URLs, material colours, and
interpolator values. The parser was not at fault.

The official Web3D-published stylesheet was traced by checksum to immutable
Subversion revision 35289. With the same Saxon-HE 10.9 processor it preserved
the selected fields. The corpus now checks six named source-to-derived
sentinels in addition to hashes, including a zero-occurrence check proving that
the selected Box `size` is absent on both sides of conversion. This establishes bounded fidelity for the
selected features; it still does not claim byte identity with original NIST
VRML97 files or general X3D-to-VRML97 equivalence.

## Reusable Rule

> Reproducibility establishes transformation identity; it does not establish
> semantic fidelity.

A converter implementation can be an independent future caller for these
sentinels without becoming corpus authority merely because it produces stable
bytes.
