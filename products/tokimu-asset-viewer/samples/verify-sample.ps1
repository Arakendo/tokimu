[CmdletBinding()]
param(
    [string]$PackageVersion = ""
)

$ErrorActionPreference = "Stop"
$sampleRoot = Resolve-Path $PSScriptRoot
$productRoot = Resolve-Path (Join-Path $sampleRoot "..")
$workspaceRoot = Resolve-Path (Join-Path $productRoot "..\..")
$sampleProjectRoot = Join-Path $sampleRoot "Tokimu.AssetViewer.Blazor.Sample"
$project = Join-Path $sampleProjectRoot "Tokimu.AssetViewer.Blazor.Sample.csproj"
$packageFeed = Join-Path $workspaceRoot "target\asset-viewer\package"
if ([string]::IsNullOrWhiteSpace($PackageVersion)) {
    $PackageVersion = "0.0.0-mvp1.sample.$([DateTime]::UtcNow.ToString('yyyyMMddHHmmssfff'))"
}
$publishRoot = Join-Path $workspaceRoot "target\asset-viewer\sample-publish\$PackageVersion"

& (Join-Path $productRoot "tests\packaging\verify-package.ps1") -PackageVersion $PackageVersion
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer package verification failed with exit code $LASTEXITCODE."
}

dotnet restore $project --source $packageFeed `
    -p:TokimuAssetViewerPackageVersion=$PackageVersion --no-cache
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer sample restore failed with exit code $LASTEXITCODE."
}

dotnet publish $project --configuration Release --no-restore --output $publishRoot `
    -p:TokimuAssetViewerPackageVersion=$PackageVersion
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer sample publish failed with exit code $LASTEXITCODE."
}

$required = @(
    "Tokimu.AssetViewer.Blazor.Sample.dll",
    "wwwroot\_content\Tokimu.AssetViewer.Blazor\tokimu-asset-viewer.js",
    "wwwroot\_content\Tokimu.AssetViewer.Blazor\tokimu-asset-viewer.d.ts",
    "wwwroot\_content\Tokimu.AssetViewer.Blazor\wasm\tokimu_asset_viewer_wasm_bg.wasm",
    "wwwroot\app.css",
    "wwwroot\terminal-observer.js"
)
foreach ($relativePath in $required) {
    if (-not (Test-Path -LiteralPath (Join-Path $publishRoot $relativePath))) {
        throw "Published Asset Viewer sample is missing '$relativePath'."
    }
}

$authoringExample = Get-Content -LiteralPath (
    Join-Path $sampleRoot "Authoring\asset-viewer-authoring.ts") -Raw
foreach ($requiredAuthoringCall in @(
    "createAssetViewerSession",
    "bindFileInput",
    "getManifest",
    "setTargetTint",
    "capturePng"
)) {
    if ($authoringExample -notmatch [regex]::Escape($requiredAuthoringCall)) {
        throw "The optional TypeScript example is missing '$requiredAuthoringCall'."
    }
}

$projectText = Get-Content -LiteralPath $project -Raw
if ($projectText -match "ProjectReference" -or $projectText -match "tokimu-asset-viewer[/\\]src") {
    throw "The handoff sample must consume the NuGet package, not product source."
}

$samplePage = Get-Content -LiteralPath (
    Join-Path $sampleProjectRoot "Components\Pages\Home.razor") -Raw
foreach ($requiredCatalogEvidence in @(
    "DemoAssetRecord",
    "OpenRecordAsync",
    "ThumbnailDataUrl",
    "CapturePngAsync"
)) {
    if ($samplePage -notmatch [regex]::Escape($requiredCatalogEvidence)) {
        throw "The database-like handoff example is missing '$requiredCatalogEvidence'."
    }
}

$sampleNotice = Get-Content -LiteralPath (
    Join-Path $sampleRoot "THIRD-PARTY-NOTICES.md") -Raw
if ($sampleNotice -notmatch "Cesium" -or $sampleNotice -notmatch "CC-BY-4.0") {
    throw "The sample Box witness attribution is missing or incomplete."
}

[ordered]@{
    status = "complete"
    authority = "mvp6-package-only-blazor-handoff-sample-publish-not-live-browser-conformance"
    package = "Tokimu.AssetViewer.Blazor/$PackageVersion"
    projectReference = $false
    serverSourceParsing = $false
    databaseLikeCatalog = "in-memory-application-records-with-package-produced-thumbnail-cache"
    publishRoot = $publishRoot
    publishedFilesChecked = $required.Count
    typeScriptExample = "source-example-over-version-matched-packaged-declaration-not-required-by-csharp"
    liveBrowser = "unobserved"
} | ConvertTo-Json
