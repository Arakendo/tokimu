param(
    [int]$Port = 4182
)

$ErrorActionPreference = "Stop"
$project = Join-Path $PSScriptRoot "src\Tokimu.AssetViewer.ConformanceHost\Tokimu.AssetViewer.ConformanceHost.csproj"
$packageVersion = "0.0.0-mvp1.local.$([DateTime]::UtcNow.ToString('yyyyMMddHHmmssfff'))"

& (Join-Path $PSScriptRoot "verify-package-consumer.ps1") -PackageVersion $packageVersion
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer package consumer verification failed with exit code $LASTEXITCODE."
}

$url = "http://127.0.0.1:$Port/tokimu-asset-viewer/"
Write-Host "Asset Viewer package-only non-root host: $url"
Write-Host "External observer target: $url"
dotnet run --project $project --configuration Release --no-restore `
    -p:TokimuAssetViewerPackageVersion=$packageVersion `
    --urls "http://127.0.0.1:$Port"
