$ErrorActionPreference = "Stop"

$packageRoot = Split-Path -Parent $PSCommandPath
$workspaceRoot = Resolve-Path (Join-Path $packageRoot "..\..\..\..")
$outputRoot = Join-Path $packageRoot "web\pkg"
$wasmPath = Join-Path $workspaceRoot "target\wasm32-unknown-unknown\release\hello-material-factors-web.wasm"

& cargo build `
    --manifest-path (Join-Path $packageRoot "Cargo.toml") `
    --target wasm32-unknown-unknown `
    --release
if ($LASTEXITCODE -ne 0) {
    throw "hello-material-factors-web WASM build failed with exit code $LASTEXITCODE."
}

New-Item -ItemType Directory -Force $outputRoot | Out-Null
wasm-bindgen $wasmPath `
    --target web `
    --out-dir $outputRoot `
    --out-name hello-material-factors-web
if ($LASTEXITCODE -ne 0) {
    throw "wasm-bindgen generation failed with exit code $LASTEXITCODE."
}

Write-Host "Built AR-0040 browser material-factor evidence at $outputRoot"
