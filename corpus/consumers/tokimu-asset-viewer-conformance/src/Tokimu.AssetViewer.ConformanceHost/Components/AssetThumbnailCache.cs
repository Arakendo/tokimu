using Tokimu.AssetViewer.Blazor;

namespace Tokimu.AssetViewer.ConformanceHost.Components;

/// <summary>
/// Consumer-owned, process-local thumbnail cache for the package conformance host.
/// This is application policy, not Tokimu asset identity or cache authority.
/// </summary>
public sealed class AssetThumbnailCache
{
    private const int MaximumEntries = 8;
    private const int MaximumBytes = 4 * 1024 * 1024;
    private readonly object _gate = new();
    private readonly Dictionary<string, CachedAssetThumbnail> _entries = [];
    private readonly LinkedList<string> _insertionOrder = [];
    private long _nextVersion = 1;
    private int _bytes;
    private int _hits;
    private int _misses;
    private int _evictions;

    public CachedAssetThumbnail Store(
        string applicationRecordId,
        AssetViewerPngCaptureByteResult capture)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(applicationRecordId);
        ArgumentNullException.ThrowIfNull(capture);
        if (capture.Bytes.Length <= 0 || capture.Bytes.Length > MaximumBytes)
        {
            throw new InvalidOperationException(
                $"Thumbnail bytes must be between 1 and {MaximumBytes} bytes.");
        }

        lock (_gate)
        {
            if (_entries.Remove(applicationRecordId, out var replaced))
            {
                _bytes -= replaced.Bytes.Length;
                _insertionOrder.Remove(applicationRecordId);
            }

            var entry = new CachedAssetThumbnail(
                applicationRecordId,
                _nextVersion++,
                [.. capture.Bytes],
                capture.Observation.MediaType,
                capture.Observation.PresentationStatus,
                [.. capture.Observation.Warnings.Select(warning => warning.Message)],
                capture.Observation.ContentRevision,
                capture.Observation.SourceWidth,
                capture.Observation.SourceHeight,
                capture.Observation.Width,
                capture.Observation.Height);
            _entries.Add(applicationRecordId, entry);
            _insertionOrder.AddLast(applicationRecordId);
            _bytes += entry.Bytes.Length;

            while (_entries.Count > MaximumEntries || _bytes > MaximumBytes)
            {
                var oldestId = _insertionOrder.First?.Value
                    ?? throw new InvalidOperationException("Thumbnail cache order became inconsistent.");
                _insertionOrder.RemoveFirst();
                var oldest = _entries[oldestId];
                _entries.Remove(oldestId);
                _bytes -= oldest.Bytes.Length;
                _evictions += 1;
            }

            return entry;
        }
    }

    public bool TryGet(string applicationRecordId, out CachedAssetThumbnail? thumbnail)
    {
        lock (_gate)
        {
            if (_entries.TryGetValue(applicationRecordId, out thumbnail))
            {
                _hits += 1;
                return true;
            }

            _misses += 1;
            return false;
        }
    }

    public AssetThumbnailCacheObservation Observe()
    {
        lock (_gate)
        {
            return new AssetThumbnailCacheObservation(
                _entries.Count,
                _bytes,
                _hits,
                _misses,
                _evictions,
                MaximumEntries,
                MaximumBytes);
        }
    }
}

public sealed record CachedAssetThumbnail(
    string ApplicationRecordId,
    long Version,
    byte[] Bytes,
    string MediaType,
    string PresentationStatus,
    IReadOnlyList<string> Warnings,
    long ContentRevision,
    int SourceWidth,
    int SourceHeight,
    int Width,
    int Height);

public sealed record AssetThumbnailCacheObservation(
    int Entries,
    int Bytes,
    int Hits,
    int Misses,
    int Evictions,
    int MaximumEntries,
    int MaximumBytes);
