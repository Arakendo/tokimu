namespace Tokimu.AssetViewer.Blazor;

/// <summary>
/// Identifies the packaging-spike protocol shared by the .NET wrapper and its
/// version-matched browser module.
/// </summary>
/// <remarks>
/// This MVP 0 value proves package composition only. It is not a stable viewer
/// API or compatibility promise.
/// </remarks>
public static class AssetViewerProtocol
{
    public const string Version = "tokimu-asset-viewer-mvp1-v1";

    public const string ModulePath =
        "./_content/Tokimu.AssetViewer.Blazor/tokimu-asset-viewer.js";
}
