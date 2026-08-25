[CmdletBinding()]
param(
    [string]$FixtureRoot = (Join-Path $PSScriptRoot "..\third-party\fixtures\khronos-gltf-sample-assets")
)

$ErrorActionPreference = "Stop"

$fixtureRoot = (Resolve-Path -LiteralPath $FixtureRoot).Path
$provenancePath = Join-Path $fixtureRoot "provenance.json"
$manifestPaths = @(
    (Join-Path $fixtureRoot "selected\selection-v1.toml"),
    (Join-Path $fixtureRoot "selected\expansion-v1.toml")
)
$diagnosticManifestPath = Join-Path $fixtureRoot "selected\diagnostic-v1.toml"

foreach ($required in @($provenancePath) + $manifestPaths + @($diagnosticManifestPath)) {
    if (-not (Test-Path -LiteralPath $required)) {
        throw "Missing Khronos glTF corpus input: $required"
    }
}

$diagnosticManifest = Get-Content -LiteralPath $diagnosticManifestPath -Raw
$diagnosticCases = [regex]::Matches(
    $diagnosticManifest,
    '(?ms)^\[\[case\]\]\s*(.*?)(?=^\[\[case\]\]|\z)'
)
if ($diagnosticCases.Count -eq 0) {
    throw "Diagnostic manifest contains no cases: $diagnosticManifestPath"
}
$diagnosticIds = @{}
foreach ($diagnosticCase in $diagnosticCases) {
    $caseText = $diagnosticCase.Groups[1].Value
    $id = [regex]::Match($caseText, '(?m)^id\s*=\s*"([^"]+)"').Groups[1].Value
    $kind = [regex]::Match($caseText, '(?m)^kind\s*=\s*"([^"]+)"').Groups[1].Value
    $feature = [regex]::Match($caseText, '(?m)^feature\s*=\s*"([^"]+)"').Groups[1].Value
    $stage = [regex]::Match($caseText, '(?m)^stage\s*=\s*"([^"]+)"').Groups[1].Value
    $expected = [regex]::Match($caseText, '(?m)^expected\s*=\s*"([^"]+)"').Groups[1].Value
    $witness = [regex]::Match($caseText, '(?m)^witness\s*=\s*"([^"]+)"').Groups[1].Value
    if (-not $id -or -not $kind -or -not $feature -or -not $stage -or -not $expected -or -not $witness) {
        throw "Diagnostic case is missing required metadata: $caseText"
    }
    if ($diagnosticIds.ContainsKey($id)) {
        throw "Duplicate diagnostic case id: $id"
    }
    $diagnosticIds[$id] = $true
    if ($kind -notin @("malformed", "unsupported", "differential")) {
        throw "Diagnostic case $id has unknown kind: $kind"
    }
    if ($stage -notin @("container", "source-document", "extension-negotiation", "external-buffer", "accessor-decode")) {
        throw "Diagnostic case $id has unknown stage: $stage"
    }
    if ($expected -notin @("reject", "equal")) {
        throw "Diagnostic case $id has unknown expected result: $expected"
    }
}

$provenance = Get-Content -LiteralPath $provenancePath -Raw | ConvertFrom-Json
$revision = $provenance.source.revision
$caseMatches = @()
foreach ($manifestPath in $manifestPaths) {
    $manifest = Get-Content -LiteralPath $manifestPath -Raw
    if ($manifest -notmatch [regex]::Escape("revision = `"$revision`"")) {
        throw "Selection revision does not match provenance revision $revision in $manifestPath"
    }
    $manifestCases = [regex]::Matches(
        $manifest,
        '(?ms)^\[\[case\]\]\s*(.*?)(?=^\[\[case\]\]|\z)'
    )
    if ($manifestCases.Count -eq 0) {
        throw "Selection manifest contains no cases: $manifestPath"
    }
    $caseMatches += $manifestCases
}

foreach ($caseMatch in $caseMatches) {
    $caseText = $caseMatch.Groups[1].Value
    $id = [regex]::Match($caseText, '(?m)^id\s*=\s*"([^"]+)"').Groups[1].Value
    $source = [regex]::Match($caseText, '(?m)^source\s*=\s*"([^"]+)"').Groups[1].Value
    $expectedHash = [regex]::Match(
        $caseText,
        '(?m)^source_sha256\s*=\s*"([0-9a-f]{64})"'
    ).Groups[1].Value
    if (-not $id -or -not $source -or -not $expectedHash) {
        throw "Case is missing id, source, or source_sha256: $caseText"
    }

    $sourcePath = Join-Path (Join-Path $fixtureRoot "upstream") $source
    if (-not (Test-Path -LiteralPath $sourcePath)) {
        throw "Case $id references missing source: $sourcePath"
    }
    $actualHash = (Get-FileHash -LiteralPath $sourcePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualHash -ne $expectedHash) {
        throw "Case $id checksum mismatch. Expected $expectedHash, got $actualHash"
    }

    $dependencyLine = [regex]::Match(
        $caseText,
        '(?m)^dependencies\s*=\s*\[(.*)\]'
    ).Groups[1].Value
    $dependencyHashLine = [regex]::Match(
        $caseText,
        '(?m)^dependency_sha256\s*=\s*\[(.*)\]'
    ).Groups[1].Value
    $dependencies = @(
        [regex]::Matches($dependencyLine, '"([^"]+)"') |
            ForEach-Object { $_.Groups[1].Value }
    )
    $dependencyHashes = @(
        [regex]::Matches($dependencyHashLine, '"([0-9a-f]{64})"') |
            ForEach-Object { $_.Groups[1].Value }
    )
    if ($dependencies.Count -ne $dependencyHashes.Count) {
        throw "Case $id dependency and dependency_sha256 counts differ"
    }
    for ($index = 0; $index -lt $dependencies.Count; $index++) {
        $dependencyPath = Join-Path (Join-Path $fixtureRoot "upstream") $dependencies[$index]
        if (-not (Test-Path -LiteralPath $dependencyPath)) {
            throw "Case $id references missing dependency: $dependencyPath"
        }
        $actualDependencyHash = (
            Get-FileHash -LiteralPath $dependencyPath -Algorithm SHA256
        ).Hash.ToLowerInvariant()
        if ($actualDependencyHash -ne $dependencyHashes[$index]) {
            throw "Case $id dependency checksum mismatch for $($dependencies[$index])"
        }
    }
}

$logicalModels = @(
    $caseMatches |
        ForEach-Object {
            [regex]::Match(
                $_.Groups[1].Value,
                '(?m)^logical_model\s*=\s*"([^"]+)"'
            ).Groups[1].Value
        } |
        Where-Object { $_ } |
        Sort-Object -Unique
)

$triangleBuffer = Join-Path $fixtureRoot "upstream\Models\Triangle\glTF\Triangle.bin"
if (-not (Test-Path -LiteralPath $triangleBuffer)) {
    throw "Missing Triangle external buffer: $triangleBuffer"
}

Write-Host "Khronos glTF corpus verification passed"
Write-Host "  fixture: $fixtureRoot"
Write-Host "  revision: $revision"
Write-Host "  manifests: $($manifestPaths.Count)"
Write-Host "  selected cases: $($caseMatches.Count)"
Write-Host "  logical models: $($logicalModels.Count)"
Write-Host "  reduced diagnostic cases: $($diagnosticCases.Count)"
