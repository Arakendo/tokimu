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
    [property: JsonPropertyName("presentation")] string? Presentation,
    [property: JsonPropertyName("console")] AssetViewerConsoleObservation Console,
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
    [property: JsonPropertyName("formatProfiles")] IReadOnlyDictionary<string, AssetViewerFormatCapabilityObservation> FormatProfiles,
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
    [property: JsonPropertyName("mouseViewControls")] bool MouseViewControls,
    [property: JsonPropertyName("presentationOverrides")] bool PresentationOverrides,
    [property: JsonPropertyName("opacity")] bool Opacity,
    [property: JsonPropertyName("pngCapture")] bool PngCapture,
    [property: JsonPropertyName("console")] bool Console);

/// <summary>
/// Provisional capability report for one enabled source format. Coverage is
/// intentionally limited to selected files rather than claiming full format
/// support.
/// </summary>
public sealed record AssetViewerFormatCapabilityObservation(
    [property: JsonPropertyName("coverage")] string Coverage,
    [property: JsonPropertyName("preview")] bool Preview,
    [property: JsonPropertyName("presentationStatuses")] IReadOnlyList<string> PresentationStatuses,
    [property: JsonPropertyName("itemManifest")] bool ItemManifest,
    [property: JsonPropertyName("inspectItems")] bool InspectItems,
    [property: JsonPropertyName("picking")] bool Picking,
    [property: JsonPropertyName("appearanceOverrides")] bool AppearanceOverrides,
    [property: JsonPropertyName("controls")] IReadOnlyList<string> Controls,
    [property: JsonPropertyName("pngCapture")] bool PngCapture);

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

public sealed record AssetViewerConsoleObservation(
    [property: JsonPropertyName("open")] bool Open,
    [property: JsonPropertyName("lines")] int Lines,
    [property: JsonPropertyName("characters")] int Characters,
    [property: JsonPropertyName("history")] int History,
    [property: JsonPropertyName("truncations")] int Truncations);

/// <summary>
/// Read-only current viewer-camera profile. This does not expose a renderer or
/// provider camera handle.
/// </summary>
public sealed record AssetViewerCameraObservation(
    [property: JsonPropertyName("kind")] string Kind,
    [property: JsonPropertyName("contentRevision")] long ContentRevision,
    [property: JsonPropertyName("mode")] string Mode,
    [property: JsonPropertyName("center")] IReadOnlyList<double> Center,
    [property: JsonPropertyName("zoom")] double? Zoom,
    [property: JsonPropertyName("distance")] double? Distance,
    [property: JsonPropertyName("yaw")] double? Yaw,
    [property: JsonPropertyName("pitch")] double? Pitch,
    [property: JsonPropertyName("authority")] string Authority);

public enum AssetViewerPresentationLayer
{
    Application,
    Selection,
    Hover,
    Warning,
    Hotspot
}

public enum AssetViewerEmphasis
{
    Selected,
    Hovered,
    Warning,
    Hotspot
}

public sealed record AssetViewerColor(
    [property: JsonPropertyName("red")] double Red,
    [property: JsonPropertyName("green")] double Green,
    [property: JsonPropertyName("blue")] double Blue);

public sealed record AssetViewerTargetPresentationObservation(
    [property: JsonPropertyName("kind")] string Kind,
    [property: JsonPropertyName("targetId")] string TargetId,
    [property: JsonPropertyName("contentRevision")] long ContentRevision,
    [property: JsonPropertyName("resolved")] AssetViewerResolvedPresentation Resolved,
    [property: JsonPropertyName("activeLayers")] IReadOnlyList<string> ActiveLayers,
    [property: JsonPropertyName("opacityAuthority")] string OpacityAuthority,
    [property: JsonPropertyName("authority")] string Authority);

public sealed record AssetViewerResolvedPresentation(
    [property: JsonPropertyName("color")] AssetViewerColor Color,
    [property: JsonPropertyName("opacity")] double Opacity,
    [property: JsonPropertyName("visible")] bool Visible,
    [property: JsonPropertyName("emphasis")] string? Emphasis);
