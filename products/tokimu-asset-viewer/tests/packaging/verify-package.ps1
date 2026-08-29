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
    $required = @(
        "lib/net8.0/Tokimu.AssetViewer.Blazor.dll",
        "staticwebassets/tokimu-asset-viewer.js",
        "staticwebassets/tokimu-asset-viewer.d.ts",
        "staticwebassets/wasm/tokimu_asset_viewer_wasm.js",
        "staticwebassets/wasm/tokimu_asset_viewer_wasm_bg.wasm",
        "PACKAGE.md"
    )

    foreach ($entry in $required) {
        if ($entries -notcontains $entry) {
            throw "Package is missing required entry '$entry'."
        }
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
    staticWebAsset = "_content/Tokimu.AssetViewer.Blazor/tokimu-asset-viewer.js"
} | ConvertTo-Json
