[CmdletBinding()]
param(
    [string]$FixtureRoot = (Join-Path $PSScriptRoot "..\third-party\fixtures\vrml97-corpus")
)

$ErrorActionPreference = "Stop"

$fixtureRoot = [IO.Path]::GetFullPath($FixtureRoot)
$manifestPath = Join-Path $fixtureRoot "selection-v1.json"
$diagnosticManifestPath = Join-Path $fixtureRoot "diagnostic-v1.json"
$readmePath = Join-Path $fixtureRoot "README.md"
$authorityPath = Join-Path $fixtureRoot "derived-from-pinned-x3d\AUTHORITY.md"
foreach ($required in @($manifestPath, $diagnosticManifestPath, $readmePath, $authorityPath)) {
    if (-not (Test-Path -LiteralPath $required)) {
        throw "Missing derived VRML97 corpus metadata: $required"
    }
}

$manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
$diagnosticManifest = Get-Content -LiteralPath $diagnosticManifestPath -Raw | ConvertFrom-Json
if ($manifest.authority -ne "derived-from-pinned-x3d") {
    throw "Manifest authority must be derived-from-pinned-x3d"
}
if ($manifest.admission_status -ne "candidate-conversion-fidelity-sentinels-pass") {
    throw "Candidate corpus must retain its bounded conversion-fidelity status"
}
foreach ($path in @($readmePath, $authorityPath)) {
    if ((Get-Content -LiteralPath $path -Raw) -notmatch "derived-from-pinned-x3d") {
        throw "Derived authority label absent from $path"
    }
}
if (@($manifest.fixtures).Count -ne 13) {
    throw "The v1 denominator must remain 13 selected derived fixtures"
}
if ($manifest.description -notmatch "13 selected derived VRML97 fixtures generated from 13 pinned") {
    throw "Manifest denominator does not describe the derived source population"
}
if ($diagnosticManifest.authority -ne "tokimu-authored-reduced-diagnostic") {
    throw "Diagnostic manifest must not inherit Web3D/NIST fixture authority"
}

function Assert-Hash {
    param([string]$Path, [string]$Expected, [string]$Label)
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing ${Label}: $Path"
    }
    $actual = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $Expected) {
        throw "$Label checksum mismatch. Expected $Expected, got $actual"
    }
}

function Get-NormalizedNumericSequence {
    param([string]$Text, [string]$Label)
    $culture = [Globalization.CultureInfo]::InvariantCulture
    return @([regex]::Matches($Text, '[-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?') | ForEach-Object {
        $value = 0.0
        if (-not [double]::TryParse($_.Value, [Globalization.NumberStyles]::Float, $culture, [ref]$value)) {
            throw "Invalid numeric token in ${Label}: $($_.Value)"
        }
        $value.ToString('R', $culture)
    })
}

function Assert-NumericSequencePairs {
    param([object]$Sentinel, [string]$SourceText, [string]$DerivedText)
    if ($null -eq $Sentinel.numeric_sequence_pairs) {
        return
    }
    foreach ($pair in @($Sentinel.numeric_sequence_pairs)) {
        $sourceMatch = [regex]::Match($SourceText, [string]$pair.source_pattern)
        $derivedMatch = [regex]::Match($DerivedText, [string]$pair.derived_pattern)
        if (-not $sourceMatch.Success -or $sourceMatch.Groups.Count -lt 2) {
            throw "Numeric source sequence absent for $($Sentinel.fixture): $($pair.field)"
        }
        if (-not $derivedMatch.Success -or $derivedMatch.Groups.Count -lt 2) {
            throw "Numeric derived sequence absent for $($Sentinel.fixture): $($pair.field)"
        }
        $sourceValues = @(Get-NormalizedNumericSequence $sourceMatch.Groups[1].Value "$($Sentinel.fixture) source $($pair.field)")
        $derivedValues = @(Get-NormalizedNumericSequence $derivedMatch.Groups[1].Value "$($Sentinel.fixture) derived $($pair.field)")
        if ($sourceValues.Count -ne $derivedValues.Count -or ($sourceValues -join '|') -ne ($derivedValues -join '|')) {
            throw "Numeric sequence mismatch for $($Sentinel.fixture): $($pair.field) source=$($sourceValues.Count) derived=$($derivedValues.Count)"
        }
    }
}

function Assert-AbsentPatternPairs {
    param([object]$Sentinel, [string]$SourceText, [string]$DerivedText)
    if ($null -eq $Sentinel.absent_pattern_pairs) {
        return
    }
    foreach ($pair in @($Sentinel.absent_pattern_pairs)) {
        $sourceCount = [regex]::Matches($SourceText, [string]$pair.source_pattern).Count
        $derivedCount = [regex]::Matches($DerivedText, [string]$pair.derived_pattern).Count
        if ($sourceCount -ne 0 -or $derivedCount -ne 0) {
            throw "Expected omitted field appeared for $($Sentinel.fixture): $($pair.field) source=$sourceCount derived=$derivedCount"
        }
    }
}

$sourceRoot = Join-Path $fixtureRoot "upstream-x3d"
$derivedRoot = Join-Path $fixtureRoot "derived-from-pinned-x3d"
$evidenceRoot = Join-Path $fixtureRoot "upstream-evidence"
foreach ($evidence in $manifest.evidence_files) {
    Assert-Hash (Join-Path $evidenceRoot $evidence.path) $evidence.sha256 "evidence $($evidence.path)"
}
foreach ($dependency in $manifest.dependencies) {
    Assert-Hash (Join-Path $sourceRoot $dependency.path) $dependency.sha256 "source dependency $($dependency.path)"
    Assert-Hash (Join-Path $derivedRoot $dependency.path) $dependency.sha256 "derived dependency $($dependency.path)"
}

$ids = @{}
$derivedPaths = @{}
foreach ($fixture in $manifest.fixtures) {
    if ($fixture.authority -ne "derived-from-pinned-x3d") {
        throw "Fixture $($fixture.id) lacks derived-from-pinned-x3d authority"
    }
    if ($ids.ContainsKey($fixture.id)) {
        throw "Duplicate fixture id: $($fixture.id)"
    }
    if ($derivedPaths.ContainsKey($fixture.derived)) {
        throw "Duplicate derived path: $($fixture.derived)"
    }
    $ids[$fixture.id] = $true
    $derivedPaths[$fixture.derived] = $true
    if ($fixture.source_revision -notmatch '^\d+$' -or
        $fixture.source_sha256 -notmatch '^[0-9a-f]{64}$' -or
        $fixture.derived_sha256 -notmatch '^[0-9a-f]{64}$') {
        throw "Fixture $($fixture.id) has incomplete pinned provenance"
    }
    if (-not $fixture.expected_stage -or -not $fixture.expected_outcome -or @($fixture.features).Count -eq 0) {
        throw "Fixture $($fixture.id) has incomplete evidence intent"
    }
    if ($null -eq $fixture.historical_reference_declared) {
        throw "Fixture $($fixture.id) does not state historical reference availability"
    }

    $sourcePath = Join-Path $sourceRoot $fixture.source
    $derivedPath = Join-Path $derivedRoot $fixture.derived
    Assert-Hash $sourcePath $fixture.source_sha256 "source $($fixture.id)"
    Assert-Hash $derivedPath $fixture.derived_sha256 "derived fixture $($fixture.id)"
    if ((Get-Content -LiteralPath $derivedPath -TotalCount 1) -ne '#VRML V2.0 utf8') {
        throw "Derived fixture $($fixture.id) lacks the VRML97 header"
    }
    foreach ($dependency in @($fixture.dependencies)) {
        $dependencyPath = Join-Path (Split-Path $derivedPath) $dependency
        if (-not (Test-Path -LiteralPath $dependencyPath)) {
            $dependencyPath = Join-Path $derivedRoot $dependency
        }
        if (-not (Test-Path -LiteralPath $dependencyPath)) {
            throw "Fixture $($fixture.id) references missing derived dependency: $dependency"
        }
    }

    $diagnosticPath = "$derivedPath.conversion-diagnostics.txt"
    if (-not (Test-Path -LiteralPath $diagnosticPath)) {
        throw "Missing conversion diagnostics for $($fixture.id)"
    }
    $diagnostics = Get-Content -LiteralPath $diagnosticPath -Raw
    foreach ($expected in @($fixture.conversion_diagnostics)) {
        if ($diagnostics -notmatch [regex]::Escape($expected)) {
            throw "Expected conversion diagnostic absent for $($fixture.id): $expected"
        }
    }
}

# Conversion identity is not enough: named authored source facts must survive
# in the generated VRML97 before these files can support semantic importer work.
foreach ($sentinel in $manifest.conversion_fidelity_sentinels) {
    $fixture = $manifest.fixtures | Where-Object { $_.id -eq $sentinel.fixture }
    if ($null -eq $fixture) {
        throw "Conversion fidelity sentinel names unknown fixture: $($sentinel.fixture)"
    }
    $sourceText = Get-Content -LiteralPath (Join-Path $sourceRoot $fixture.source) -Raw
    $derivedText = Get-Content -LiteralPath (Join-Path $derivedRoot $fixture.derived) -Raw
    if (($null -ne $sentinel.source_contains) -and -not $sourceText.Contains([string]$sentinel.source_contains)) {
        throw "Conversion fidelity source sentinel disappeared: $($sentinel.fixture) $($sentinel.meaning)"
    }
    foreach ($additional in @($sentinel.additional_source_contains)) {
        if (-not $sourceText.Contains([string]$additional)) {
            throw "Conversion fidelity additional source sentinel disappeared: $($sentinel.fixture) $($sentinel.meaning)"
        }
    }
    if (($null -ne $sentinel.derived_contains) -and -not $derivedText.Contains([string]$sentinel.derived_contains)) {
        throw "Conversion fidelity derived sentinel disappeared: $($sentinel.fixture) $($sentinel.meaning)"
    }
    foreach ($additional in @($sentinel.additional_derived_contains)) {
        if (-not $derivedText.Contains([string]$additional)) {
            throw "Conversion fidelity additional derived sentinel disappeared: $($sentinel.fixture) $($sentinel.meaning)"
        }
    }
    Assert-NumericSequencePairs $sentinel $sourceText $derivedText
    Assert-AbsentPatternPairs $sentinel $sourceText $derivedText
    if ($null -ne $sentinel.source_pattern_count) {
        $count = [regex]::Matches($sourceText, [string]$sentinel.source_pattern).Count
        if ($count -ne [int]$sentinel.source_pattern_count) {
            throw "Conversion fidelity source sentinel count mismatch for $($sentinel.fixture): expected $($sentinel.source_pattern_count), got $count"
        }
    }
    if ($null -ne $sentinel.derived_pattern_count) {
        $count = [regex]::Matches($derivedText, [string]$sentinel.derived_pattern).Count
        if ($count -ne [int]$sentinel.derived_pattern_count) {
            throw "Conversion fidelity sentinel count mismatch for $($sentinel.fixture): expected $($sentinel.derived_pattern_count), got $count"
        }
    }
}

$diagnosticRoot = Join-Path $fixtureRoot "tokimu-reduced-diagnostics"
$diagnosticIds = @{}
foreach ($case in $diagnosticManifest.cases) {
    if ($diagnosticIds.ContainsKey($case.id)) {
        throw "Duplicate diagnostic id: $($case.id)"
    }
    $diagnosticIds[$case.id] = $true
    if (-not $case.stage -or -not $case.expected) {
        throw "Diagnostic case $($case.id) lacks attributed stage/outcome"
    }
    Assert-Hash (Join-Path $diagnosticRoot $case.path) $case.sha256 "diagnostic $($case.id)"
}

Write-Host "Derived VRML97 candidate byte-integrity verification passed"
Write-Host "  admission: candidate; bounded conversion-fidelity sentinels passed"
Write-Host "  authority: $($manifest.authority)"
Write-Host "  selected derived fixtures: $(@($manifest.fixtures).Count)"
Write-Host "  pinned X3D source models: $(@($manifest.fixtures).Count)"
Write-Host "  Tokimu-authored reduced diagnostics: $(@($diagnosticManifest.cases).Count)"
Write-Host "  maintained Web3D converted-X3D denominator: $($manifest.upstream_catalog_denominator.converted_x3d_models)"
Write-Host "  historical original-NIST VRML97 denominator: not claimed"
Write-Host "  semantic importer coverage: bounded by selected fixture claims; not VRML97 conformance"
