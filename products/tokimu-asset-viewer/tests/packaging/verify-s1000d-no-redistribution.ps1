param(
    [string]$FixtureRoot,
    [string]$PackagePath
)

$ErrorActionPreference = "Stop"
$repositoryRoot = (Resolve-Path (Join-Path $PSScriptRoot "../../../..")).Path
if ([string]::IsNullOrWhiteSpace($FixtureRoot)) {
    $FixtureRoot = Join-Path $repositoryRoot "third-party-no-redist/S1000D"
}
if ([string]::IsNullOrWhiteSpace($PackagePath)) {
    $PackagePath = Join-Path $repositoryRoot "target/asset-viewer/package/Tokimu.AssetViewer.Blazor.0.0.0-mvp1.nupkg"
}

if (-not (Test-Path -LiteralPath $FixtureRoot -PathType Container)) {
    throw "Local S1000D fixture root is unavailable: $FixtureRoot"
}
if (-not (Test-Path -LiteralPath $PackagePath -PathType Leaf)) {
    throw "Asset Viewer package is unavailable: $PackagePath"
}

if (-not ("Tokimu.NoRedistribution.ByteSearch" -as [type])) {
    Add-Type -TypeDefinition @"
namespace Tokimu.NoRedistribution
{
    public static class ByteSearch
    {
        public static bool Contains(byte[] haystack, byte[] needle)
        {
            if (needle == null || needle.Length == 0 || haystack.Length < needle.Length)
                return false;
            int[] skip = new int[256];
            for (int index = 0; index < skip.Length; index++)
                skip[index] = needle.Length;
            for (int index = 0; index < needle.Length - 1; index++)
                skip[needle[index]] = needle.Length - 1 - index;
            int offset = 0;
            while (offset <= haystack.Length - needle.Length)
            {
                int index = needle.Length - 1;
                while (index >= 0 && haystack[offset + index] == needle[index])
                    index--;
                if (index < 0)
                    return true;
                offset += skip[haystack[offset + needle.Length - 1]];
            }
            return false;
        }
    }
}
"@
}

if (-not [Tokimu.NoRedistribution.ByteSearch]::Contains([byte[]](1, 2, 3, 4, 5), [byte[]](3, 4)) -or
    [Tokimu.NoRedistribution.ByteSearch]::Contains([byte[]](1, 2, 3), [byte[]](2, 4))) {
    throw "The exact-payload search self-test failed."
}

function Get-Sha256([byte[]]$Bytes) {
    $algorithm = [System.Security.Cryptography.SHA256]::Create()
    try {
        return [Convert]::ToHexString($algorithm.ComputeHash($Bytes)).ToLowerInvariant()
    }
    finally {
        $algorithm.Dispose()
    }
}

$fixtureFiles = @(Get-ChildItem -LiteralPath $FixtureRoot -Recurse -File -Filter *.CGM)
$uniqueFixtures = @{}
foreach ($file in $fixtureFiles) {
    $bytes = [System.IO.File]::ReadAllBytes($file.FullName)
    $hash = Get-Sha256 $bytes
    if (-not $uniqueFixtures.ContainsKey($hash)) {
        $uniqueFixtures[$hash] = [pscustomobject]@{
            Hash = $hash
            Length = $bytes.Length
            Bytes = $bytes
        }
    }
}
if ($fixtureFiles.Count -eq 0 -or $uniqueFixtures.Count -eq 0) {
    throw "The local S1000D fixture root contains no CGM files."
}

$protectedLengths = @{}
foreach ($fixture in $uniqueFixtures.Values) {
    $protectedLengths[[int64]$fixture.Length] = $true
}

$trackedPaths = @(& git -C $repositoryRoot ls-files)
if ($LASTEXITCODE -ne 0) {
    throw "git ls-files failed while auditing tracked content."
}
$trackedProtectedPaths = @(
    $trackedPaths | Where-Object {
        $_ -match '(?i)^third-party-no-redist/S1000D/' -or $_ -match '(?i)\.cgm$' -and $_ -match '(?i)s1000d'
    }
)
if ($trackedProtectedPaths.Count -ne 0) {
    throw "Protected S1000D fixture paths are tracked: $($trackedProtectedPaths -join ', ')"
}

$trackedExactMatches = [System.Collections.Generic.List[string]]::new()
$trackedHashCandidates = 0
foreach ($relativePath in $trackedPaths) {
    $fullPath = Join-Path $repositoryRoot $relativePath
    if (-not (Test-Path -LiteralPath $fullPath -PathType Leaf)) {
        continue
    }
    $length = (Get-Item -LiteralPath $fullPath).Length
    if (-not $protectedLengths.ContainsKey([int64]$length)) {
        continue
    }
    $trackedHashCandidates++
    $hash = (Get-FileHash -LiteralPath $fullPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($uniqueFixtures.ContainsKey($hash)) {
        $trackedExactMatches.Add($relativePath)
    }
}
if ($trackedExactMatches.Count -ne 0) {
    throw "Tracked files contain exact protected S1000D payloads: $($trackedExactMatches -join ', ')"
}

$payloadScanFiles = [System.Collections.Generic.List[System.IO.FileInfo]]::new()
$assetRoot = Join-Path $repositoryRoot "products/tokimu-asset-viewer/src/Tokimu.AssetViewer.Blazor/wwwroot"
$sampleRoot = Join-Path $repositoryRoot "products/tokimu-asset-viewer/samples"
foreach ($root in @($assetRoot, $sampleRoot)) {
    if (Test-Path -LiteralPath $root -PathType Container) {
        foreach ($file in Get-ChildItem -LiteralPath $root -Recurse -File) {
            $payloadScanFiles.Add($file)
        }
    }
}

$embeddedMatches = [System.Collections.Generic.List[string]]::new()
$wasmFilesScanned = 0
foreach ($file in $payloadScanFiles) {
    $candidate = [System.IO.File]::ReadAllBytes($file.FullName)
    if ($file.Extension -ieq ".wasm") {
        $wasmFilesScanned++
    }
    foreach ($fixture in $uniqueFixtures.Values) {
        if ([Tokimu.NoRedistribution.ByteSearch]::Contains($candidate, $fixture.Bytes)) {
            $embeddedMatches.Add($file.FullName)
            break
        }
    }
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [System.IO.Compression.ZipFile]::OpenRead((Resolve-Path $PackagePath).Path)
$packageEntries = 0
$packagePayloadEntries = 0
try {
    foreach ($entry in $archive.Entries) {
        if ([string]::IsNullOrEmpty($entry.Name)) {
            continue
        }
        $packageEntries++
        if ($entry.FullName -match '(?i)\.cgm$' -or $entry.FullName -match '(?i)(?:^|/)(?:third-party-no-redist|s1000d)(?:/|$)') {
            throw "The package contains a protected path: $($entry.FullName)"
        }
        $stream = $entry.Open()
        try {
            $memory = [System.IO.MemoryStream]::new()
            try {
                $stream.CopyTo($memory)
                $candidate = $memory.ToArray()
            }
            finally {
                $memory.Dispose()
            }
        }
        finally {
            $stream.Dispose()
        }
        $packagePayloadEntries++
        foreach ($fixture in $uniqueFixtures.Values) {
            if ([Tokimu.NoRedistribution.ByteSearch]::Contains($candidate, $fixture.Bytes)) {
                $embeddedMatches.Add("package:$($entry.FullName)")
                break
            }
        }
    }
}
finally {
    $archive.Dispose()
}
if ($embeddedMatches.Count -ne 0) {
    throw "Generated or packaged files embed exact protected S1000D payloads: $($embeddedMatches -join ', ')"
}

$npmArchives = @(Get-ChildItem -LiteralPath (Join-Path $repositoryRoot "target/asset-viewer") -Recurse -File -Filter *.tgz -ErrorAction SilentlyContinue)
if ($npmArchives.Count -ne 0) {
    throw "An npm archive exists but this verifier has no admitted npm package profile: $($npmArchives.FullName -join ', ')"
}

[pscustomobject]@{
    status = "complete"
    authority = "exact-payload-and-protected-path-audit-not-arbitrary-derivative-proof"
    localFixtureFiles = $fixtureFiles.Count
    uniqueFixturePayloads = $uniqueFixtures.Count
    trackedFiles = $trackedPaths.Count
    trackedHashCandidates = $trackedHashCandidates
    trackedExactMatches = $trackedExactMatches.Count
    generatedAndHandoffFilesScanned = $payloadScanFiles.Count
    wasmFilesScanned = $wasmFilesScanned
    packageEntries = $packageEntries
    packagePayloadEntriesScanned = $packagePayloadEntries
    embeddedExactPayloadMatches = $embeddedMatches.Count
    npmArchives = $npmArchives.Count
    limitations = @(
        "does-not-prove-absence-of-arbitrary-semantic-or-lossy-derivatives",
        "does-not-replace-license-or-provenance-review"
    )
} | ConvertTo-Json -Depth 4
