param(
    [string]$PackageVersion = ""
)

$ErrorActionPreference = "Stop"

$workspaceRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..\..")).Path
$packageVerifier = Join-Path $workspaceRoot "products\tokimu-asset-viewer\tests\packaging\verify-package.ps1"
$packageFeed = Join-Path $workspaceRoot "target\asset-viewer\package"
$project = Join-Path $PSScriptRoot "src\Tokimu.AssetViewer.ConformanceHost\Tokimu.AssetViewer.ConformanceHost.csproj"
$publishRoot = Join-Path $workspaceRoot "target\asset-viewer\consumer-publish"
if ([string]::IsNullOrWhiteSpace($PackageVersion)) {
    $PackageVersion = "0.0.0-mvp1.local.$([DateTime]::UtcNow.ToString('yyyyMMddHHmmssfff'))"
}

& $packageVerifier -PackageVersion $PackageVersion
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer package verification failed with exit code $LASTEXITCODE."
}

dotnet restore $project --source $packageFeed -p:TokimuAssetViewerPackageVersion=$PackageVersion
if ($LASTEXITCODE -ne 0) {
    throw "Conformance host restore failed with exit code $LASTEXITCODE."
}

dotnet publish $project --configuration Release --no-restore --output $publishRoot -p:TokimuAssetViewerPackageVersion=$PackageVersion
if ($LASTEXITCODE -ne 0) {
    throw "Conformance host publish failed with exit code $LASTEXITCODE."
}

$required = @(
    "Tokimu.AssetViewer.ConformanceHost.dll",
    "wwwroot\_content\Tokimu.AssetViewer.Blazor\tokimu-asset-viewer.js",
    "wwwroot\_content\Tokimu.AssetViewer.Blazor\tokimu-asset-viewer.d.ts",
    "wwwroot\_content\Tokimu.AssetViewer.Blazor\wasm\tokimu_asset_viewer_wasm.js",
    "wwwroot\_content\Tokimu.AssetViewer.Blazor\wasm\tokimu_asset_viewer_wasm_bg.wasm",
    "wwwroot\terminal-observer.js"
)
foreach ($relativePath in $required) {
    if (-not (Test-Path (Join-Path $publishRoot $relativePath))) {
        throw "Published conformance host is missing '$relativePath'."
    }
}

$projectText = Get-Content $project -Raw
if ($projectText -match "ProjectReference" -or $projectText -match "products[/\\]tokimu-asset-viewer") {
    throw "Conformance host must consume only the package, not product source."
}

[ordered]@{
    status = "complete"
    authority = "mvp1-clean-blazor-package-publish-not-live-browser-conformance"
    package = "Tokimu.AssetViewer.Blazor/$PackageVersion"
    targetFramework = "net8.0"
    productProjectReference = $false
    uniqueCandidateVersion = $true
    publishedStaticAssets = $required.Count - 1
    liveBrowser = "unobserved"
} | ConvertTo-Json
