[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"

$productRoot = Resolve-Path (Join-Path $PSScriptRoot "../..")
$workspaceRoot = Resolve-Path (Join-Path $productRoot "../..")
$generator = Join-Path $productRoot "generate-third-party-notices.ps1"
$sourceNotice = Join-Path $productRoot "src/Tokimu.AssetViewer.Blazor/THIRD-PARTY-NOTICES.md"
$sourceSupplements = Join-Path $productRoot "license-supplements"
$testParent = [System.IO.Path]::GetFullPath((Join-Path $workspaceRoot "target/asset-viewer"))
$testRoot = Join-Path $testParent ("notice-drift-" + [guid]::NewGuid().ToString("N"))
$testNotice = Join-Path $testRoot "THIRD-PARTY-NOTICES.md"
$testSupplements = Join-Path $testRoot "license-supplements"

New-Item -ItemType Directory -Force -Path $testRoot | Out-Null
try {
    Copy-Item -LiteralPath $sourceNotice -Destination $testNotice
    Copy-Item -LiteralPath $sourceSupplements -Destination $testSupplements -Recurse

    & $generator -Mode Verify -NoticePath $testNotice -SupplementDirectory $testSupplements | Out-Null

    [System.IO.File]::AppendAllText($testNotice, "`nstale-notice-probe`n")
    $staleNoticeRejected = $false
    try {
        & $generator -Mode Verify -NoticePath $testNotice -SupplementDirectory $testSupplements | Out-Null
    }
    catch {
        $staleNoticeRejected = $_.Exception.Message.Contains("notice is stale")
    }
    if (-not $staleNoticeRejected) {
        throw "The notice generator accepted a stale generated notice."
    }

    Copy-Item -LiteralPath $sourceNotice -Destination $testNotice -Force
    $supplement = Join-Path $testSupplements "lyon_geom-1.0.19-MIT.txt"
    [System.IO.File]::AppendAllText($supplement, "`ntampered-supplement-probe`n")
    $supplementDriftRejected = $false
    try {
        & $generator -Mode Verify -NoticePath $testNotice -SupplementDirectory $testSupplements | Out-Null
    }
    catch {
        $supplementDriftRejected = $_.Exception.Message.Contains("supplement hash mismatch")
    }
    if (-not $supplementDriftRejected) {
        throw "The notice generator accepted a changed pinned license supplement."
    }

    Copy-Item -LiteralPath (Join-Path $sourceSupplements "lyon_geom-1.0.19-MIT.txt") `
        -Destination $supplement -Force
    Remove-Item -LiteralPath $supplement
    $missingSupplementRejected = $false
    try {
        & $generator -Mode Verify -NoticePath $testNotice -SupplementDirectory $testSupplements | Out-Null
    }
    catch {
        $missingSupplementRejected = $_.Exception.Message.Contains("needs the pinned supplement")
    }
    if (-not $missingSupplementRejected) {
        throw "The notice generator accepted a missing pinned license supplement."
    }

    [ordered]@{
        status = "complete"
        authority = "asset-viewer-product-local-notice-drift-falsifiers"
        staleNoticeRejected = $staleNoticeRejected
        changedSupplementRejected = $supplementDriftRejected
        missingSupplementRejected = $missingSupplementRejected
    } | ConvertTo-Json
}
finally {
    $resolvedTestRoot = [System.IO.Path]::GetFullPath($testRoot)
    $expectedPrefix = $testParent.TrimEnd("\") + "\notice-drift-"
    if (-not $resolvedTestRoot.StartsWith($expectedPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "Refusing to remove unexpected notice-test path '$resolvedTestRoot'."
    }
    if (Test-Path -LiteralPath $resolvedTestRoot) {
        Remove-Item -LiteralPath $resolvedTestRoot -Recurse -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $resolvedTestRoot) {
        $remaining = @(Get-ChildItem -LiteralPath $resolvedTestRoot -Force)
        if ($remaining.Count -ne 0) {
            throw "Notice-test cleanup left material files under '$resolvedTestRoot'."
        }
        Remove-Item -LiteralPath $resolvedTestRoot -Force
    }
}
