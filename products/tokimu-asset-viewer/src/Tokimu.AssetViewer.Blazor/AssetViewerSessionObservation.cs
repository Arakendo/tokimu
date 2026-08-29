using System.Text.Json.Serialization;

namespace Tokimu.AssetViewer.Blazor;

/// <summary>
/// Provisional MVP 1 observation of browser-session lifecycle state.
/// </summary>
public sealed record AssetViewerSessionObservation(
    [property: JsonPropertyName("kind")] string Kind,
    [property: JsonPropertyName("protocolVersion")] string ProtocolVersion,
    [property: JsonPropertyName("state")] string State,
    [property: JsonPropertyName("surface")] string? Surface,
    [property: JsonPropertyName("content")] string? Content,
    [property: JsonPropertyName("manifest")] AssetViewerManifest? Manifest,
    [property: JsonPropertyName("selectedTargetId")] string? SelectedTargetId,
    [property: JsonPropertyName("view")] string? View,
    [property: JsonPropertyName("capabilities")] AssetViewerCapabilityObservation Capabilities,
    [property: JsonPropertyName("lifecycle")] AssetViewerLifecycleObservation Lifecycle,
    [property: JsonPropertyName("input")] AssetViewerInputObservation Input,
    [property: JsonPropertyName("authority")] string Authority);

/// <summary>
/// Explicit provisional MVP 1 capability report. False values are deliberate
/// non-claims for later gated MVPs, not silent feature detection failures.
/// </summary>
public sealed record AssetViewerCapabilityObservation(
    [property: JsonPropertyName("formats")] IReadOnlyList<string> Formats,
    [property: JsonPropertyName("load")] bool Load,
    [property: JsonPropertyName("replace")] bool Replace,
    [property: JsonPropertyName("unload")] bool Unload,
    [property: JsonPropertyName("resizeDpi")] bool ResizeDpi,
    [property: JsonPropertyName("canvasFocusPointerCapture")] bool CanvasFocusPointerCapture,
    [property: JsonPropertyName("manifest")] bool Manifest,
    [property: JsonPropertyName("targetIds")] bool TargetIds,
    [property: JsonPropertyName("picking")] bool Picking,
    [property: JsonPropertyName("viewControls")] bool ViewControls,
    [property: JsonPropertyName("toolbarKeyboardBindings")] bool ToolbarKeyboardBindings,
    [property: JsonPropertyName("pngCapture")] bool PngCapture,
    [property: JsonPropertyName("console")] bool Console);

/// <summary>
/// Logical session-boundary accounting. These counts do not claim physical GPU
/// allocation or reclamation observations.
/// </summary>
public sealed record AssetViewerLifecycleObservation(
    [property: JsonPropertyName("loadAttempts")] int LoadAttempts,
    [property: JsonPropertyName("loadsCommitted")] int LoadsCommitted,
    [property: JsonPropertyName("loadsFailed")] int LoadsFailed,
    [property: JsonPropertyName("unloadsCommitted")] int UnloadsCommitted);

/// <summary>
/// Canvas-local input ownership evidence. Counts report adapter activity only;
/// they do not imply camera or authoring-control semantics.
/// </summary>
public sealed record AssetViewerInputObservation(
    [property: JsonPropertyName("focusRequests")] int FocusRequests,
    [property: JsonPropertyName("pointerCaptures")] int PointerCaptures,
    [property: JsonPropertyName("pointerReleases")] int PointerReleases,
    [property: JsonPropertyName("activePointerCaptures")] int ActivePointerCaptures);
