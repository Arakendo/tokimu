[CmdletBinding()]
param(
    [string]$Configuration = "Release",
    [string]$PackageVersion = "0.0.0-mvp1"
)

$ErrorActionPreference = "Stop"

$productRoot = Resolve-Path (Join-Path $PSScriptRoot "../..")
$workspaceRoot = Resolve-Path (Join-Path $productRoot "../..")
$project = Join-Path $productRoot "src/Tokimu.AssetViewer.Blazor/Tokimu.AssetViewer.Blazor.csproj"
$output = Join-Path $workspaceRoot "target/asset-viewer/package"
$wasmBuild = Join-Path $productRoot "build-wasm.ps1"
$noticeGenerator = Join-Path $productRoot "generate-third-party-notices.ps1"

& $noticeGenerator -Mode Verify
if ($LASTEXITCODE -ne 0) {
    throw "Third-party notice verification failed with exit code $LASTEXITCODE."
}

& $wasmBuild -Profile release
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer WASM asset generation failed with exit code $LASTEXITCODE."
}

& dotnet pack $project --configuration $Configuration --output $output -p:PackageVersion=$PackageVersion
if ($LASTEXITCODE -ne 0) {
    throw "dotnet pack failed with exit code $LASTEXITCODE."
}

$packageName = "Tokimu.AssetViewer.Blazor.$PackageVersion.nupkg"
$packages = @(Get-ChildItem -LiteralPath $output -Filter $packageName)
if ($packages.Count -ne 1) {
    throw "Expected exactly one MVP 1 package, found $($packages.Count)."
}
$package = $packages[0]
if ($null -eq $package) {
    throw "The expected MVP 0 package was not produced."
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [System.IO.Compression.ZipFile]::OpenRead($package.FullName)
try {
    $entries = @($archive.Entries | ForEach-Object FullName)
    $staticWebAssetEntries = @($entries | Where-Object { $_ -like "staticwebassets/*" })
    $cgmPayloadEntries = @($entries | Where-Object { $_ -match '(?i)\.cgm$' })
    $noRedistributionEntries = @(
        $entries | Where-Object {
            $_ -match '(?i)(?:^|/)(?:third-party-no-redist|s1000d)(?:/|$)'
        }
    )
    if ($cgmPayloadEntries.Count -ne 0) {
        throw "The package unexpectedly contains CGM payloads: $($cgmPayloadEntries -join ', ')."
    }
    if ($noRedistributionEntries.Count -ne 0) {
        throw "The package unexpectedly contains no-redistribution paths: $($noRedistributionEntries -join ', ')."
    }
    $required = @(
        "lib/net8.0/Tokimu.AssetViewer.Blazor.dll",
        "staticwebassets/tokimu-asset-viewer.js",
        "staticwebassets/tokimu-asset-viewer.d.ts",
        "staticwebassets/ASSET-HASHES.sha256",
        "staticwebassets/wasm/tokimu_asset_viewer_wasm.js",
        "staticwebassets/wasm/tokimu_asset_viewer_wasm_bg.wasm",
        "PACKAGE.md",
        "THIRD-PARTY-NOTICES.md"
    )

    foreach ($entry in $required) {
        if ($entries -notcontains $entry) {
            throw "Package is missing required entry '$entry'."
        }
    }

    $unexpectedDebugEntries = @(
        $entries | Where-Object { $_ -match '\.(?:pdb|snupkg)$' }
    )
    if ($unexpectedDebugEntries.Count -ne 0) {
        throw "The prerelease package unexpectedly contains symbol artifacts: $($unexpectedDebugEntries -join ', ')."
    }

    $noticeEntry = $archive.GetEntry("THIRD-PARTY-NOTICES.md")
    $noticeStream = $noticeEntry.Open()
    try {
        $packagedNoticeBytes = [System.IO.MemoryStream]::new()
        try {
            $noticeStream.CopyTo($packagedNoticeBytes)
            $sourceNoticeBytes = [System.IO.File]::ReadAllBytes(
                (Join-Path $productRoot "src/Tokimu.AssetViewer.Blazor/THIRD-PARTY-NOTICES.md"))
            $sourceNoticeHash = [Convert]::ToHexString(
                [System.Security.Cryptography.SHA256]::HashData($sourceNoticeBytes))
            $packagedNoticeHash = [Convert]::ToHexString(
                [System.Security.Cryptography.SHA256]::HashData($packagedNoticeBytes.ToArray()))
            if ($sourceNoticeHash -ne $packagedNoticeHash) {
                throw "The packaged third-party notice differs from the verified source notice."
            }
        }
        finally {
            $packagedNoticeBytes.Dispose()
        }
    }
    finally {
        $noticeStream.Dispose()
    }

    $assemblyEntry = $archive.GetEntry("lib/net8.0/Tokimu.AssetViewer.Blazor.dll")
    $assemblyBytes = [System.IO.MemoryStream]::new()
    try {
        $assemblyStream = $assemblyEntry.Open()
        try {
            $assemblyStream.CopyTo($assemblyBytes)
        }
        finally {
            $assemblyStream.Dispose()
        }
        $assembly = [System.Reflection.Assembly]::Load($assemblyBytes.ToArray())
    }
    finally {
        $assemblyBytes.Dispose()
    }

    $protocolType = $assembly.GetType("Tokimu.AssetViewer.Blazor.AssetViewerProtocol", $true)
    $protocolField = $protocolType.GetField("Version")
    $dotnetProtocol = $protocolField.GetRawConstantValue()

    $moduleEntry = $archive.GetEntry("staticwebassets/tokimu-asset-viewer.js")
    $moduleStream = $moduleEntry.Open()
    try {
        $moduleReader = [System.IO.StreamReader]::new($moduleStream)
        try {
            $moduleSource = $moduleReader.ReadToEnd()
        }
        finally {
            $moduleReader.Dispose()
        }
    }
    finally {
        $moduleStream.Dispose()
    }

    $escapedProtocol = [regex]::Escape($dotnetProtocol)
    $protocolPattern = 'protocolVersion\s*=\s*["'']' + $escapedProtocol + '["'']'
    if ($moduleSource -notmatch $protocolPattern) {
        throw "The packaged browser protocol does not match the .NET protocol '$dotnetProtocol'."
    }

    $declarationEntry = $archive.GetEntry("staticwebassets/tokimu-asset-viewer.d.ts")
    $declarationStream = $declarationEntry.Open()
    try {
        $declarationReader = [System.IO.StreamReader]::new($declarationStream)
        try {
            $declarationSource = $declarationReader.ReadToEnd()
        }
        finally {
            $declarationReader.Dispose()
        }
    }
    finally {
        $declarationStream.Dispose()
    }

    function Get-DeclaredProperties([string]$source, [string]$typeName) {
        $typePattern = '(?m)^(?:export\s+)?type\s+' + [regex]::Escape($typeName) + '\s*='
        $typeMatch = [regex]::Match($source, $typePattern)
        if (-not $typeMatch.Success) {
            throw "The packaged TypeScript declaration is missing '$typeName'."
        }
        $tail = $source.Substring($typeMatch.Index)
        $nextDeclaration = [regex]::Match(
            $tail.Substring($typeMatch.Length),
            '(?m)^\s*(?:export\s+)?(?:const|type|interface|function)\s+')
        $blockLength = if ($nextDeclaration.Success) {
            $typeMatch.Length + $nextDeclaration.Index
        }
        else {
            $tail.Length
        }
        $block = $tail.Substring(0, $blockLength)
        return @(
            [regex]::Matches($block, '(?:^|[\{;])\s*([A-Za-z][A-Za-z0-9]*)\??\s*:', 'Multiline') |
                ForEach-Object { $_.Groups[1].Value } |
                Sort-Object -Unique
        )
    }

    function Get-SerializedProperties([System.Reflection.Assembly]$loadedAssembly, [string]$typeName) {
        $fullName = "Tokimu.AssetViewer.Blazor.$typeName"
        $type = $loadedAssembly.GetType($fullName, $true)
        return @(
            $type.GetProperties() |
                ForEach-Object {
                    $attribute = $_.GetCustomAttributes($false) |
                        Where-Object {
                            $_.GetType().FullName -eq "System.Text.Json.Serialization.JsonPropertyNameAttribute"
                        } |
                        Select-Object -First 1
                    if ($null -eq $attribute) {
                        throw "$fullName.$($_.Name) lacks JsonPropertyNameAttribute."
                    }
                    $attribute.Name
                } |
                Sort-Object -Unique
        )
    }

    $dtoTypes = @(
        "AssetViewerSessionObservation",
        "AssetViewerCapabilityObservation",
        "AssetViewerFormatCapabilityObservation",
        "AssetViewerLifecycleObservation",
        "AssetViewerInputObservation",
        "AssetViewerConsoleObservation",
        "AssetViewerManifest",
        "AssetViewerManifestWarning",
        "AssetViewerManifestSource",
        "AssetViewerManifestTarget",
        "AssetViewerPickResult",
        "AssetViewerPickObservation",
        "AssetViewerSourceSpan",
        "AssetViewerTargetBounds",
        "AssetViewerCameraObservation",
        "AssetViewerColor",
        "AssetViewerTargetPresentationObservation",
        "AssetViewerResolvedPresentation",
        "AssetViewerPngCaptureOptions",
        "AssetViewerPngCaptureByteResult",
        "AssetViewerPngCaptureObservation"
    )
    foreach ($dtoType in $dtoTypes) {
        $declared = @(Get-DeclaredProperties $declarationSource $dtoType)
        $serialized = @(Get-SerializedProperties $assembly $dtoType)
        $difference = Compare-Object $declared $serialized
        if ($null -ne $difference) {
            $detail = $difference |
                ForEach-Object { "$($_.InputObject):$($_.SideIndicator)" }
            throw "DTO property mismatch for '$dtoType': $($detail -join ', ')."
        }
    }

    $hashEntry = $archive.GetEntry("staticwebassets/ASSET-HASHES.sha256")
    $hashStream = $hashEntry.Open()
    try {
        $hashReader = [System.IO.StreamReader]::new($hashStream)
        try {
            $hashLines = @(
                $hashReader.ReadToEnd() -split "`r?`n" |
                    Where-Object { $_ -ne "" }
            )
        }
        finally {
            $hashReader.Dispose()
        }
    }
    finally {
        $hashStream.Dispose()
    }
    if ($hashLines.Count -ne 4) {
        throw "The package asset hash manifest must contain exactly four entries."
    }
    foreach ($hashLine in $hashLines) {
        if ($hashLine -notmatch '^([0-9a-f]{64})  (.+)$') {
            throw "Invalid package asset hash line '$hashLine'."
        }
        $expectedHash = $Matches[1]
        $assetPath = $Matches[2]
        if ($assetPath.Contains("..") -or [System.IO.Path]::IsPathRooted($assetPath)) {
            throw "Invalid package asset hash path '$assetPath'."
        }
        $assetEntry = $archive.GetEntry("staticwebassets/$assetPath")
        if ($null -eq $assetEntry) {
            throw "The package asset hash manifest names missing asset '$assetPath'."
        }
        $assetStream = $assetEntry.Open()
        try {
            $sha256 = [System.Security.Cryptography.SHA256]::Create()
            try {
                $actualHash = [Convert]::ToHexString($sha256.ComputeHash($assetStream)).ToLowerInvariant()
            }
            finally {
                $sha256.Dispose()
            }
        }
        finally {
            $assetStream.Dispose()
        }
        if ($actualHash -ne $expectedHash) {
            throw "Package asset hash mismatch for '$assetPath'."
        }
    }
}
finally {
    $archive.Dispose()
}

[ordered]@{
    status = "complete"
    authority = "mvp2-provisional-manifest-over-mvp1-host-package-not-general-asset-api"
    package = $package.Name
    targetFramework = "net8.0"
    protocol = $dotnetProtocol
    validatedDtoTypes = $dtoTypes.Count
    validatedAssetHashes = $hashLines.Count
    packageEntries = $entries.Count
    staticWebAssetEntries = $staticWebAssetEntries.Count
    cgmPayloadEntries = $cgmPayloadEntries.Count
    noRedistributionEntries = $noRedistributionEntries.Count
    thirdPartyNotice = "verified-product-local-release-wasm-closure"
    symbolPolicy = "no-pdb-or-snupkg-in-prerelease-package"
    staticWebAsset = "_content/Tokimu.AssetViewer.Blazor/tokimu-asset-viewer.js"
} | ConvertTo-Json
