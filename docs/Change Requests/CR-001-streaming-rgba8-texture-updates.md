# CR-001: Streaming RGBA8 Texture Updates

| Field | Value |
| --- | --- |
| Status | Upstream implementation ready; publication and consumer validation pending |
| Upstream | Tokimu |
| Consumer | `DMX Project/apps/visual-output` |
| Blocked slice | Tokimu texture preview and Spout2 output |
| Pinned revision inspected | `da21046212130ff61a76d7d840b2463d5055d3bd` |
| Local revision inspected | `da788e978ab15820b812c4b3a2605147543890cc` |
| Opened | 2026-08-01 |
| Upstream resolution | Implemented in the current Tokimu working tree; publish a revision before pinning the consumer. |

## Request

Provide a public Tokimu render API that allocates an RGBA8 texture once and
updates its complete pixel payload in place on subsequent frames. Texture color
space must be explicit at creation.

## Consumer Need

Tokimu Visual Output serializes a 1920 x 1080 RGBA8 `PixelFrame` at a 60 fps
target. Preview and Spout must consume the same frame without recreating GPU
textures or material bindings during steady-state rendering.

## Current Behavior

`WgpuBackend::upload_texture` creates a new `wgpu::Texture`, writes the initial
bytes, creates a view, and replaces the `TextureHandle` entry on every call.
Neither inspected revision exposes an in-place update operation. Texture
creation also hardcodes `Rgba8UnormSrgb`.

Calling `upload_texture` every frame would hide the missing capability behind
resource churn and violate the consumer's accepted performance contract.

## Required Behavior

- Create an RGBA8 texture with an explicit linear or sRGB color-space choice.
- Update an existing `TextureHandle` using borrowed RGBA8 bytes.
- Keep texture, view, sampler, handle, and dependent material binding identity
  stable across updates.
- Reject a missing handle.
- Reject dimensions that differ from the allocated texture.
- Reject payload lengths other than `width * height * 4`.
- Distinguish texture allocations/replacements from texture writes in renderer
  statistics.
- Preserve point filtering and clamp addressing for this consumer.

The Tokimu owner controls API naming and internal design. One representative
consumer-facing shape is:

```rust
pub fn update_texture_rgba8(
    &mut self,
    handle: TextureHandle,
    width: u32,
    height: u32,
    rgba8: &[u8],
) -> Result<(), WgpuBackendError>;
```

## Non-Goals

- Partial rectangle updates.
- Texture resizing through the update operation.
- Async upload scheduling.
- Spout integration inside Tokimu.
- HNode- or DMX-specific renderer types.
- Selecting the final consumer color space without golden-frame evidence.

## Upstream Acceptance

Tokimu tests demonstrate:

1. Initial upload records one texture allocation.
2. Repeated updates preserve the original handle-backed GPU resource.
3. Updates record writes without allocations, replacements, or new material
   bindings.
4. Missing handles, mismatched dimensions, and invalid byte lengths fail with
   stable errors.
5. Point filtering and clamp addressing remain effective.
6. Linear RGBA8 maps to `Rgba8Unorm`; sRGB RGBA8 maps to
   `Rgba8UnormSrgb`.
7. The public facade re-exports everything needed by a consumer using `render`.

## Prepared Upstream Handoff

The requested bounded API is implemented by the following Tokimu surface:

```rust
let descriptor = Rgba8TextureDescriptor::new(
    1920,
    1080,
    Rgba8TextureColorSpace::Srgb, // consumer-selected pending golden evidence
);

backend.create_texture_rgba8(texture_handle, descriptor, pixel_frame.bytes())?;
// Bind the texture handle into the preview material once here.

backend.update_texture_rgba8(
    texture_handle,
    1920,
    1080,
    pixel_frame.bytes(),
)?;
```

`create_texture_rgba8` rejects duplicate handles. `update_texture_rgba8`
preserves the existing texture and view identity, requires the original
dimensions, and rejects missing handles or invalid RGBA8 payload lengths.
The implementation uses point filtering and clamp addressing for this bounded
consumer contract.

Tokimu has no local DMX, HNode, Spout, or OBS source. Consumer integration,
Spout output, golden-frame review, and the final linear/sRGB choice remain the
consumer's work after a published Tokimu revision is available.

## Consumer Integration Acceptance

After an upstream commit or release is available:

1. Record its revision in `Upstream resolution` above.
2. Update the Tokimu Git pin and `Cargo.lock` deliberately.
3. Allocate one 1920 x 1080 texture during renderer initialization.
4. Update it from `PixelFrame` bytes on subsequent frames.
5. Verify a channel change appears in preview by the next frame.
6. Verify renderer stats report no steady-state texture or material recreation.
7. Validate the chosen texture color space against reviewed HNode golden output.
8. Run formatting, strict Clippy, all tests, and the manual preview gate.

## Supporting Analysis

See [Tokimu Streaming Texture Requirement](../architecture-reviews/tokimu-streaming-texture.md)
for the consumer architecture decision and rejected per-frame upload workaround.
