# Asset Viewer MVP 7 Per-Format Capability Evidence

The provisional session observation now reports format-specific capabilities
instead of requiring consumers to infer them from global viewer features.
Every entry is explicitly limited to `selected-files` coverage.

| Format | Preview | Results | Item manifest/inspect | Picking | Appearance overrides | Controls | PNG capture |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SVG | selected files | complete | yes | yes | yes | pan, zoom, fit, reset | current viewport |
| GLB | selected files | complete, partial | yes | yes | yes | orbit, pan, zoom, fit, reset | current viewport |
| PNG | selected files | complete | no | no | no | pan, zoom, fit, reset | current viewport |
| JPEG | selected files | partial | no | no | no | pan, zoom, fit, reset | current viewport |
| CGM | selected files | complete, partial | yes | yes | yes | pan, zoom, fit, reset | current viewport |
| FBX | selected files | partial | yes | yes | yes | orbit, pan, zoom, fit, reset | current viewport |

JPEG is targetless and reports one source-scoped colour-management warning;
EXIF orientation application, ICC conversion, and unsupported JPEG profiles
remain outside the bounded admission. This is a product/API observation, not a claim of full source-format support or
a new engine capability contract. The existing global flags remain for session
mechanics; consumers use `formatProfiles` when availability depends on the
loaded format.

## Validation

- JavaScript lifecycle tests pass (`23` tests) with an exact deep capability
  observation.
- The C# package exposes typed `AssetViewerFormatCapabilityObservation`
  records in the NuGet assembly.
- The clean Blazor consumer restored a uniquely versioned local package,
  compiled its typed profile display without a product project reference, and
  published all five package-owned browser assets.
- External terminal-observer runs `43992-1788041666996268600` and
  `48684-1788041848936407600` completed after
  asserting PNG's item/picking/override exclusions, FBX's 3D controls and
  partial-only status, and CGM's complete/partial status set before running the
  full mixed-format and lifecycle witness. The latter confirms the final
  preview/inspect fields and completed with terminal closure.

Exact profile vocabulary remains prerelease and provisional. PNG capability
means only AR-0037 fixed-current-viewport browser capture; it does not admit
requested sizing, opacity, arbitrary files, or a durable asset/model API.
