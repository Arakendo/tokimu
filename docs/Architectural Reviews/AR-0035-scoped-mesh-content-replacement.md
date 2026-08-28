# AR-0035: Scoped Mesh-Content Replacement

| Field | Value |
| --- | --- |
| Status | Accepted — ADR-0020 |
| Opened | 2026-08-28 |
| Last reviewed | 2026-08-28 |
| Scope | Foundational rendering service / presentation-resource authority boundary |
| Trigger | Native Doom map replacement must retain one window, device, surface, and resource-set session while live geometry continues to change |
| Related ADRs | ADR-0017, ADR-0018, ADR-0019, ADR-0020 |
| Related evidence | AR-0030, AR-0032, AR-0033; native Doom doors, moving floors, scrolling walls, sprites, and viewer-relative sky |

## Architectural Question

What is the smallest renderer contract that permits application-owned live mesh
geometry to change after the application enters ADR-0018's replacement-enabled
session, without restoring raw backend access or weakening stale-set rejection?

## Evidence And Ownership

Native Doom has five concrete callers: door sidewalls, moving sector planes,
scrolling wall texture coordinates, camera-facing Thing sprites, and optional
viewer-relative sky-depth geometry. The Doom application owns their meaning,
source state, construction, and update timing. The renderer owns only isolated
provider preparation, current-set scope validation, atomic realization swap,
and provider allocation.

The browser Doom workbench independently proves that whole maps can already be
staged and atomically committed while retaining one provider session. Native
Doom could not adopt that boundary because its live meshes still used ordinary
same-handle `WgpuBackend::upload_mesh` calls, and the replacement session
correctly exposes no raw backend escape.

## Alternatives

- Whole-set replacement for every live mesh change is correct but makes map
  identity turn over during ordinary simulation and rebuilds unrelated assets.
- Submission-local geometry fits some one-frame data, but current evidence does
  not cover retained door/floor identities or scoped ordering among existing
  commands.
- A general mutable-resource or arena API exceeds the evidence and would blur
  application and provider ownership.
- Atomic replacement behind one existing mesh identity matches all five callers
  and mirrors the already proven authority/failure shape of ADR-0019.

## Findings

1. The need is mesh realization replacement, not asset loading and not renderer
   ownership of Doom state.
2. A complete candidate GPU mesh can be allocated before current state changes.
3. Existing commands may retain their current-set identity and mesh handle.
4. Foreign and retired candidates can be rejected before handle lookup using
   the ADR-0018 provider authority and resource-set identity.
5. The evidence does not justify partial vertex writes, topology constraints,
   descriptor vocabulary, general resources, or physical reclamation promises.

## Disposition

**Accepted — atomic set-scoped replacement behind an existing mesh identity.**
Create ADR-0020. Keep source geometry and policy application-owned; expose no
raw backend, unscoped submission, generic arena loader, or general mutation API.

## Reopening Triggers

- partial-region streaming or fixed-topology writes become a measured need;
- a provider cannot preserve the prepare/drop/commit invariant;
- mesh replacement needs synchronization distinct from current frame ordering;
- evidence supports or contradicts a shared general resource-update contract.

