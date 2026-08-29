param(
    [int]$Port = 4181
)

$ErrorActionPreference = "Stop"
$workspaceRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..\..\..")).Path

& (Join-Path $workspaceRoot "products\tokimu-asset-viewer\build-wasm.ps1")
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer WASM build failed with exit code $LASTEXITCODE."
}

Write-Host "Asset Viewer witness: http://127.0.0.1:$Port/products/tokimu-asset-viewer/tests/browser/webgpu-host.html"
python -m http.server $Port --bind 127.0.0.1 --directory $workspaceRoot
