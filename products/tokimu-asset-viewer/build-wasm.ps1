[CmdletBinding()]
param(
    [ValidateSet("debug", "release")]
    [string]$Profile = "release"
)

$ErrorActionPreference = "Stop"

$productRoot = Resolve-Path $PSScriptRoot
$workspaceRoot = Resolve-Path (Join-Path $productRoot "../..")
$output = Join-Path $productRoot "src/Tokimu.AssetViewer.Blazor/wwwroot/wasm"
$cargoArguments = @("build", "-p", "tokimu-asset-viewer-wasm", "--target", "wasm32-unknown-unknown")
if ($Profile -eq "release") {
    $cargoArguments += "--release"
}

& cargo @cargoArguments
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer WASM build failed with exit code $LASTEXITCODE."
}

$wasm = Join-Path $workspaceRoot "target/wasm32-unknown-unknown/$Profile/tokimu_asset_viewer_wasm.wasm"
if (-not (Test-Path -LiteralPath $wasm)) {
    throw "Asset Viewer WASM output is unavailable at '$wasm'."
}

New-Item -ItemType Directory -Force -Path $output | Out-Null
& wasm-bindgen $wasm --target web --out-dir $output --out-name tokimu_asset_viewer_wasm
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer wasm-bindgen generation failed with exit code $LASTEXITCODE."
}

[ordered]@{
    status = "complete"
    authority = "mvp1-product-wasm-binding-generation"
    profile = $Profile
    output = $output
} | ConvertTo-Json
