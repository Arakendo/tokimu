using System.Text.Json.Serialization;

namespace Tokimu.AssetViewer.Blazor;

/// <summary>
/// Provisional current-session presentation manifest. Target identities are
/// valid only for the reported session scope and content revision.
/// </summary>
public sealed record AssetViewerManifest(
    [property: JsonPropertyName("kind")] string Kind,
    [property: JsonPropertyName("schemaVersion")] string SchemaVersion,
    [property: JsonPropertyName("sessionScope")] long SessionScope,
    [property: JsonPropertyName("contentRevision")] long ContentRevision,
    [property: JsonPropertyName("source")] AssetViewerManifestSource? Source,
    [property: JsonPropertyName("presentationStatus")] string PresentationStatus,
    [property: JsonPropertyName("warnings")] IReadOnlyList<AssetViewerManifestWarning> Warnings,
    [property: JsonPropertyName("targets")] IReadOnlyList<AssetViewerManifestTarget> Targets,
    [property: JsonPropertyName("authority")] string Authority);

/// <summary>
/// Source- or target-scoped omitted or deferred presentation meaning. A
/// source warning has no target ID; a target warning requires a current ID.
/// </summary>
public sealed record AssetViewerManifestWarning(
    [property: JsonPropertyName("scope")] string Scope,
    [property: JsonPropertyName("code")] string Code,
    [property: JsonPropertyName("stage")] string Stage,
    [property: JsonPropertyName("targetId")] string? TargetId,
    [property: JsonPropertyName("message")] string Message);

/// <summary>
/// Source observation for the currently committed viewer content.
/// </summary>
public sealed record AssetViewerManifestSource(
    [property: JsonPropertyName("format")] string Format,
    [property: JsonPropertyName("fileName")] string FileName,
    [property: JsonPropertyName("sourceBytes")] long SourceBytes,
    [property: JsonPropertyName("importerAuthority")] string ImporterAuthority);

/// <summary>
/// One addressable prepared-presentation unit. Source names are optional
/// inspection metadata and are not authoritative keys.
/// </summary>
public sealed record AssetViewerManifestTarget(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("kind")] string Kind,
    [property: JsonPropertyName("sourceName")] string? SourceName,
    [property: JsonPropertyName("hierarchyPath")] string? HierarchyPath,
    [property: JsonPropertyName("sourceSpan")] AssetViewerSourceSpan? SourceSpan,
    [property: JsonPropertyName("bounds")] AssetViewerTargetBounds Bounds,
    [property: JsonPropertyName("supportedOperations")] IReadOnlyList<string> SupportedOperations);

public sealed record AssetViewerPickResult(
    [property: JsonPropertyName("target")] AssetViewerManifestTarget? Target,
    [property: JsonPropertyName("observation")] AssetViewerPickObservation Observation);

public sealed record AssetViewerPickObservation(
    [property: JsonPropertyName("kind")] string Kind,
    [property: JsonPropertyName("sessionScope")] uint SessionScope,
    [property: JsonPropertyName("contentRevision")] ulong ContentRevision,
    [property: JsonPropertyName("framebufferX")] double FramebufferX,
    [property: JsonPropertyName("framebufferY")] double FramebufferY,
    [property: JsonPropertyName("targetId")] string? TargetId,
    [property: JsonPropertyName("authority")] string Authority);

public sealed record AssetViewerSourceSpan(
    [property: JsonPropertyName("start")] long Start,
    [property: JsonPropertyName("end")] long End);

public sealed record AssetViewerTargetBounds(
    [property: JsonPropertyName("min")] IReadOnlyList<float> Min,
    [property: JsonPropertyName("max")] IReadOnlyList<float> Max);
