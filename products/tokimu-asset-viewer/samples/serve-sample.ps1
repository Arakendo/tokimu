[CmdletBinding()]
param(
    [int]$Port = 4184,
    [string]$PackageVersion = ""
)

$ErrorActionPreference = "Stop"
$sampleRoot = (Resolve-Path $PSScriptRoot).Path
$workspaceRoot = (Resolve-Path (Join-Path $sampleRoot "..\..\..")).Path
if ([string]::IsNullOrWhiteSpace($PackageVersion)) {
    $PackageVersion = "0.0.0-mvp1.live.$([DateTime]::UtcNow.ToString('yyyyMMddHHmmssfff'))"
}

& (Join-Path $sampleRoot "verify-sample.ps1") -PackageVersion $PackageVersion
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer sample verification failed with exit code $LASTEXITCODE."
}

$publishRoot = Join-Path $workspaceRoot "target\asset-viewer\sample-publish\$PackageVersion"
$sampleDll = Join-Path $publishRoot "Tokimu.AssetViewer.Blazor.Sample.dll"
if (-not (Test-Path -LiteralPath $sampleDll)) {
    throw "The verified sample publish is unavailable: $sampleDll"
}

$baseUrl = "http://127.0.0.1:$Port"
$witnessUrl = "$baseUrl/?witness=1"
Write-Host "Asset Viewer sample: $baseUrl/"
Write-Host "Deterministic witness: $witnessUrl"
Write-Host ""
Write-Host "From another terminal, retain an external terminal outcome with:"
Write-Host "cargo run -p hello-browser-terminal-observer -- ``"
Write-Host "  --browser `"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe`" ``"
Write-Host "  --url `"$witnessUrl`" ``"
Write-Host "  --startup-timeout-seconds 60 ``"
Write-Host "  --heartbeat-timeout-seconds 60 ``"
Write-Host "  --overall-timeout-seconds 300"
Write-Host ""

Push-Location $publishRoot
try {
    & dotnet $sampleDll --urls $baseUrl
}
finally {
    Pop-Location
}
