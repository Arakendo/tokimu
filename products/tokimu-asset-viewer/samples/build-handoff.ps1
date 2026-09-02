[CmdletBinding()]
param(
    [string]$PackageVersion = ""
)

$ErrorActionPreference = "Stop"
$sampleRoot = (Resolve-Path $PSScriptRoot).Path
$productRoot = (Resolve-Path (Join-Path $sampleRoot "..")).Path
$workspaceRoot = (Resolve-Path (Join-Path $productRoot "..\..")).Path
$handoffRoot = Join-Path $workspaceRoot "target\asset-viewer\handoff"
if ([string]::IsNullOrWhiteSpace($PackageVersion)) {
    $PackageVersion = "0.0.0-mvp1.handoff.$([DateTime]::UtcNow.ToString('yyyyMMddHHmmssfff'))"
}

& (Join-Path $sampleRoot "verify-sample.ps1") -PackageVersion $PackageVersion
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer sample verification failed with exit code $LASTEXITCODE."
}

$packageName = "Tokimu.AssetViewer.Blazor.$PackageVersion.nupkg"
$packagePath = Join-Path $workspaceRoot "target\asset-viewer\package\$packageName"
if (-not (Test-Path -LiteralPath $packagePath)) {
    throw "The verified handoff package is unavailable: $packagePath"
}

[System.IO.Directory]::CreateDirectory($handoffRoot) | Out-Null
$archivePath = Join-Path $handoffRoot "Tokimu.AssetViewer.Blazor.Sample-$PackageVersion.zip"
$archive = [System.IO.Compression.ZipFile]::Open(
    $archivePath,
    [System.IO.Compression.ZipArchiveMode]::Create)
try {
    function Add-HandoffFile([string]$sourcePath, [string]$entryPath) {
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $archive,
            $sourcePath,
            $entryPath.Replace("\", "/"),
            [System.IO.Compression.CompressionLevel]::Optimal) | Out-Null
    }

    $projectRoot = Join-Path $sampleRoot "Tokimu.AssetViewer.Blazor.Sample"
    foreach ($file in Get-ChildItem -LiteralPath $projectRoot -Recurse -File) {
        $relative = [System.IO.Path]::GetRelativePath($projectRoot, $file.FullName)
        if ($relative -match '^(?:bin|obj)[\\/]') {
            continue
        }
        Add-HandoffFile $file.FullName "Tokimu.AssetViewer.Sample/src/$relative"
    }
    foreach ($relative in @(
        "README.md",
        "INTEGRATION.md",
        "THIRD-PARTY-NOTICES.md",
        "Authoring\README.md",
        "Authoring\asset-viewer-authoring.ts"
    )) {
        Add-HandoffFile (Join-Path $sampleRoot $relative) "Tokimu.AssetViewer.Sample/docs/$relative"
    }
    Add-HandoffFile $packagePath "Tokimu.AssetViewer.Sample/feed/$packageName"

    $propsEntry = $archive.CreateEntry(
        "Tokimu.AssetViewer.Sample/src/Directory.Build.props",
        [System.IO.Compression.CompressionLevel]::Optimal)
    $writer = [System.IO.StreamWriter]::new($propsEntry.Open())
    try {
        $writer.Write(
            "<Project><PropertyGroup>" +
            "<TokimuAssetViewerPackageVersion>$PackageVersion</TokimuAssetViewerPackageVersion>" +
            "</PropertyGroup></Project>")
    }
    finally {
        $writer.Dispose()
    }

    $readmeEntry = $archive.CreateEntry(
        "Tokimu.AssetViewer.Sample/HANDOFF.md",
        [System.IO.Compression.CompressionLevel]::Optimal)
    $writer = [System.IO.StreamWriter]::new($readmeEntry.Open())
    try {
        $writer.WriteLine("# Tokimu Asset Viewer handoff")
        $writer.WriteLine("")
        $writer.WriteLine("This archive pins Tokimu.AssetViewer.Blazor/$PackageVersion.")
        $writer.WriteLine("")
        $writer.WriteLine('```powershell')
        $writer.WriteLine('dotnet restore src/Tokimu.AssetViewer.Blazor.Sample.csproj --source feed')
        $writer.WriteLine('dotnet run --project src/Tokimu.AssetViewer.Blazor.Sample.csproj --no-restore')
        $writer.WriteLine('```')
        $writer.WriteLine("")
        $writer.WriteLine("Read docs/INTEGRATION.md before deployment.")
    }
    finally {
        $writer.Dispose()
    }
}
finally {
    $archive.Dispose()
}

$inspection = [System.IO.Compression.ZipFile]::OpenRead($archivePath)
try {
    $entryNames = @($inspection.Entries | ForEach-Object FullName)
    if ($entryNames -match '(^|/)(bin|obj)/') {
        throw "The handoff archive contains build output."
    }
    if ($entryNames -match '(?i)(third-party-no-redist|\.cgm$|s1000d)') {
        throw "The handoff archive contains a protected CGM path."
    }
    if ($entryNames -notcontains "Tokimu.AssetViewer.Sample/feed/$packageName" -or
        $entryNames -notcontains "Tokimu.AssetViewer.Sample/src/Directory.Build.props") {
        throw "The handoff archive is missing its pinned package or version property."
    }
}
finally {
    $inspection.Dispose()
}

[ordered]@{
    status = "complete"
    authority = "mvp6-reproducible-package-plus-source-handoff-not-live-browser-conformance"
    package = "Tokimu.AssetViewer.Blazor/$PackageVersion"
    archive = $archivePath
    entries = $entryNames.Count
    buildOutputs = 0
    protectedCgmPaths = 0
} | ConvertTo-Json
