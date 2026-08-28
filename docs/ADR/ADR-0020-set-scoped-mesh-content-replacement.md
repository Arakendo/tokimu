# ADR-0020: Set-Scoped Mesh-Content Replacement

## Status

Accepted — 2026-08-28

## Context

ADR-0018 provides atomic whole-resource-set replacement, but its session
intentionally removes raw renderer mutation. Native Doom must keep that session
through map changes while application-owned doors, floors, scrolling walls,
sprites, and optional sky geometry continue to replace complete mesh payloads.
AR-0035 found that whole-set replacement per simulation change is safe but the
wrong semantic unit, while a generic arena loader or mutable-resource system is
broader than the evidence.

## Decision

Tokimu admits atomic replacement of the complete provider realization behind
one existing mesh identity in the current authoritative resource set.

`RenderMeshContentUpdateLifecycle` prepares an isolated candidate from a full
`Mesh` and commits it only after validating provider-session and current-set
scope. Dropping or failing a candidate leaves the prior mesh authoritative.
Commit preserves resource-set identity, so already scoped commands continue to
resolve the same logical mesh handle to the new complete realization.

Applications own geometry, semantic state, construction, and update policy.
`tokimu-render` owns the provider-neutral prepare/commit and failure invariants.
Providers own allocation, upload, synchronization, swap, drop, and reclamation.

## Ordering With ADR-0018

- A whole-set commit retires every mesh-update candidate prepared for the old
  set.
- Foreign and stale candidates reject before local mesh lookup.
- Mesh updates cannot target a staged whole-set candidate.
- The replacement session exposes neither its raw backend nor unscoped submit.

## Non-Decisions

This ADR does not admit partial vertex writes, a fixed-topology optimization,
general resource mutation, a dynamic-resource class, asset loading, a generic
arena `load` method, or physical GPU-memory reclamation guarantees.

## Verification

- prepared-candidate abandonment preserves presentation through the same
  scoped commands;
- successful commit retains set identity and reports mesh handle and vertex
  count;
- wrong-session and stale-set candidates reject before handle lookup;
- a whole-set commit deterministically stales an older mesh candidate; and
- native Doom map rotation retains one window/device/surface session while live
  mesh updates remain functional.

## References

- `docs/ADR/ADR-0018-atomic-staged-render-resource-set-replacement.md`
- `docs/ADR/ADR-0019-fixed-descriptor-set-scoped-texture-content-replacement.md`
- `docs/Architectural Reviews/AR-0035-scoped-mesh-content-replacement.md`
