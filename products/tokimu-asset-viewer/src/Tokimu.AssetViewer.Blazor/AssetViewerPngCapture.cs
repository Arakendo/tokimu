using System.Text.Json.Serialization;

namespace Tokimu.AssetViewer.Blazor;

/// <summary>
/// Provisional fixed-current-viewport browser PNG capture result under AR-0037.
/// The byte array is bounded to 32 MiB by the browser adapter.
/// </summary>
public sealed record AssetViewerPngCaptureByteResult(
    [property: JsonPropertyName("bytes")] byte[] Bytes,
    [property: JsonPropertyName("observation")] AssetViewerPngCaptureObservation Observation);

/// <summary>
/// Describes exactly which committed browser viewport was encoded.
/// </summary>
public sealed record AssetViewerPngCaptureObservation(
    [property: JsonPropertyName("kind")] string Kind,
    [property: JsonPropertyName("schemaVersion")] string SchemaVersion,
    [property: JsonPropertyName("contentRevision")] long ContentRevision,
    [property: JsonPropertyName("presentationStatus")] string PresentationStatus,
    [property: JsonPropertyName("warnings")] IReadOnlyList<AssetViewerManifestWarning> Warnings,
    [property: JsonPropertyName("camera")] AssetViewerCameraObservation Camera,
    [property: JsonPropertyName("width")] int Width,
    [property: JsonPropertyName("height")] int Height,
    [property: JsonPropertyName("pixels")] long Pixels,
    [property: JsonPropertyName("encodedBytes")] int EncodedBytes,
    [property: JsonPropertyName("mediaType")] string MediaType,
    [property: JsonPropertyName("background")] string Background,
    [property: JsonPropertyName("alpha")] string Alpha,
    [property: JsonPropertyName("colorSpace")] string ColorSpace,
    [property: JsonPropertyName("cancellation")] string Cancellation,
    [property: JsonPropertyName("physicalGpuCompletion")] string PhysicalGpuCompletion,
    [property: JsonPropertyName("authority")] string Authority);
