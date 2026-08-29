[CmdletBinding()]
param(
    [string]$FixtureRoot = (Join-Path $PSScriptRoot "..\third-party\fixtures\vrml97-corpus"),
    [string]$ToolCache = (Join-Path $PSScriptRoot "..\target\vrml97-tool-cache")
)

$ErrorActionPreference = "Stop"

$fixtureRoot = [IO.Path]::GetFullPath($FixtureRoot)
$toolCache = [IO.Path]::GetFullPath($ToolCache)
$manifestPath = Join-Path $fixtureRoot "selection-v1.json"
$manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
$sourceRoot = Join-Path $fixtureRoot "upstream-x3d"
$derivedRoot = Join-Path $fixtureRoot "derived-from-pinned-x3d"
$evidenceRoot = Join-Path $fixtureRoot "upstream-evidence"
$dtdRoot = Join-Path $toolCache "dtd"

function Get-PinnedFile {
    param(
        [Parameter(Mandatory)] [string]$Url,
        [Parameter(Mandatory)] [string]$Destination,
        [Parameter(Mandatory)] [string]$Sha256
    )

    New-Item -ItemType Directory -Force -Path (Split-Path $Destination) | Out-Null
    if (-not (Test-Path -LiteralPath $Destination)) {
        Write-Host "Fetching $Url"
        Invoke-WebRequest -UseBasicParsing -Uri $Url -OutFile $Destination
    }
    $actual = (Get-FileHash -LiteralPath $Destination -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $Sha256) {
        throw "Checksum mismatch for $Destination. Expected $Sha256, got $actual"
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

if ($manifest.authority -ne "derived-from-pinned-x3d") {
    throw "Unexpected corpus authority: $($manifest.authority)"
}

$stylesheetName = "X3dToVrml97-r$($manifest.generator.stylesheet_revision).xslt"
$stylesheetPath = Join-Path $toolCache $stylesheetName
Get-PinnedFile $manifest.generator.stylesheet_url $stylesheetPath $manifest.generator.stylesheet_sha256
Get-PinnedFile $manifest.generator.processor_url (Join-Path $toolCache "Saxon-HE-10.9.jar") $manifest.generator.processor_sha256
Get-PinnedFile $manifest.generator.resolver_url (Join-Path $toolCache "xml-resolver-1.2.jar") $manifest.generator.resolver_sha256

foreach ($dtd in $manifest.dtd_files) {
    Get-PinnedFile $dtd.url (Join-Path $dtdRoot $dtd.path) $dtd.sha256
}
foreach ($evidence in $manifest.evidence_files) {
    Get-PinnedFile $evidence.url (Join-Path $evidenceRoot $evidence.path) $evidence.sha256
}
foreach ($dependency in $manifest.dependencies) {
    $upstreamDependency = Join-Path $sourceRoot $dependency.path
    Get-PinnedFile $dependency.url $upstreamDependency $dependency.sha256
    $derivedDependency = Join-Path $derivedRoot $dependency.path
    New-Item -ItemType Directory -Force -Path (Split-Path $derivedDependency) | Out-Null
    Copy-Item -LiteralPath $upstreamDependency -Destination $derivedDependency -Force
}

$sourceBase = "https://svn.code.sf.net/p/x3d/code/!svn/ver"
foreach ($fixture in $manifest.fixtures) {
    $sourceUrl = "$sourceBase/$($fixture.source_revision)/www.web3d.org/x3d/content/examples/ConformanceNist/$($fixture.source)"
    Get-PinnedFile $sourceUrl (Join-Path $sourceRoot $fixture.source) $fixture.source_sha256
}

$catalogPath = Join-Path $toolCache "catalog.xml"
$catalog = @"
<?xml version="1.0" encoding="UTF-8"?>
<catalog xmlns="urn:oasis:names:tc:entity:xmlns:xml:catalog">
  <public publicId="ISO//Web3D//DTD X3D 3.0//EN" uri="dtd/x3d-3.0.dtd"/>
  <system systemId="https://www.web3d.org/specifications/x3d-3.0.dtd" uri="dtd/x3d-3.0.dtd"/>
</catalog>
"@
[IO.File]::WriteAllText($catalogPath, $catalog, [Text.UTF8Encoding]::new($false))

$classPath = @(
    (Join-Path $toolCache "Saxon-HE-10.9.jar"),
    (Join-Path $toolCache "xml-resolver-1.2.jar")
) -join [IO.Path]::PathSeparator

foreach ($fixture in $manifest.fixtures) {
    $sourcePath = Join-Path $sourceRoot $fixture.source
    $derivedPath = Join-Path $derivedRoot $fixture.derived
    $diagnosticPath = "$derivedPath.conversion-diagnostics.txt"
    New-Item -ItemType Directory -Force -Path (Split-Path $derivedPath) | Out-Null

    $diagnostics = @(
        & java -cp $classPath net.sf.saxon.Transform `
            "-catalog:$catalogPath" `
            "-s:$sourcePath" `
            "-xsl:$stylesheetPath" `
            "-o:$derivedPath" `
            fileEncoding=VRML97 `
            outputDiagnostics=true 2>&1
    )
    if ($LASTEXITCODE -ne 0) {
        throw "VRML97 conversion failed for $($fixture.id): $($diagnostics -join [Environment]::NewLine)"
    }
    [IO.File]::WriteAllLines(
        $diagnosticPath,
        [string[]]$diagnostics,
        [Text.UTF8Encoding]::new($false)
    )

    $actual = (Get-FileHash -LiteralPath $derivedPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $fixture.derived_sha256) {
        throw "Derived checksum mismatch for $($fixture.id). Expected $($fixture.derived_sha256), got $actual"
    }

    $warningLines = @($diagnostics | Where-Object { $_ -match '\[warning\]|\[error\]' })
    $expectedDiagnostics = @($fixture.conversion_diagnostics)
    foreach ($expected in $expectedDiagnostics) {
        if (-not ($diagnostics -match [regex]::Escape($expected))) {
            throw "Expected conversion diagnostic absent for $($fixture.id): $expected"
        }
    }
    foreach ($warningLine in $warningLines) {
        if ($expectedDiagnostics.Count -eq 0 -or -not ($expectedDiagnostics | Where-Object { $warningLine -match [regex]::Escape($_) })) {
            throw "Unexpected conversion warning for $($fixture.id): $warningLine"
        }
    }
}

foreach ($sentinel in $manifest.conversion_fidelity_sentinels) {
    $fixture = $manifest.fixtures | Where-Object { $_.id -eq $sentinel.fixture }
    if ($null -eq $fixture) {
        throw "Conversion fidelity sentinel names unknown fixture: $($sentinel.fixture)"
    }

    $sourceText = Get-Content -LiteralPath (Join-Path $sourceRoot $fixture.source) -Raw
    $derivedText = Get-Content -LiteralPath (Join-Path $derivedRoot $fixture.derived) -Raw
    if (($null -ne $sentinel.source_contains) -and -not $sourceText.Contains([string]$sentinel.source_contains)) {
        throw "Conversion fidelity sentinel source fact absent for $($sentinel.fixture): $($sentinel.meaning)"
    }
    foreach ($additional in @($sentinel.additional_source_contains)) {
        if (-not $sourceText.Contains([string]$additional)) {
            throw "Conversion fidelity sentinel additional source fact absent for $($sentinel.fixture): $($sentinel.meaning)"
        }
    }
    if (($null -ne $sentinel.derived_contains) -and -not $derivedText.Contains([string]$sentinel.derived_contains)) {
        throw "Conversion fidelity sentinel derived fact absent for $($sentinel.fixture): $($sentinel.meaning)"
    }
    foreach ($additional in @($sentinel.additional_derived_contains)) {
        if (-not $derivedText.Contains([string]$additional)) {
            throw "Conversion fidelity sentinel additional derived fact absent for $($sentinel.fixture): $($sentinel.meaning)"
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

& (Join-Path $PSScriptRoot "verify-vrml97-corpus.ps1") -FixtureRoot $fixtureRoot
