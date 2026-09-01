[CmdletBinding()]
param(
    [ValidateSet("Generate", "Verify")]
    [string]$Mode = "Verify",
    [string]$NoticePath,
    [string]$SupplementDirectory
)

$ErrorActionPreference = "Stop"

$productRoot = Resolve-Path $PSScriptRoot
$workspaceRoot = Resolve-Path (Join-Path $productRoot "../..")
$output = if ([string]::IsNullOrWhiteSpace($NoticePath)) {
    Join-Path $productRoot "src/Tokimu.AssetViewer.Blazor/THIRD-PARTY-NOTICES.md"
}
else {
    [System.IO.Path]::GetFullPath($NoticePath)
}
$lockPath = Join-Path $workspaceRoot "Cargo.lock"
$supplementRoot = if ([string]::IsNullOrWhiteSpace($SupplementDirectory)) {
    Join-Path $productRoot "license-supplements"
}
else {
    [System.IO.Path]::GetFullPath($SupplementDirectory)
}
$supplementManifest = Join-Path $supplementRoot "supplements.json"
$targetTriple = "wasm32-unknown-unknown"
$rootPackageName = "tokimu-asset-viewer-wasm"

function Get-Sha256([byte[]]$bytes) {
    $sha256 = [System.Security.Cryptography.SHA256]::Create()
    try {
        return [Convert]::ToHexString($sha256.ComputeHash($bytes)).ToLowerInvariant()
    }
    finally {
        $sha256.Dispose()
    }
}

function Get-LockRecord([string]$lockSource, [object]$package) {
    $records = [regex]::Matches(
        $lockSource,
        '(?ms)^\[\[package\]\]\r?\n(?<body>.*?)(?=^\[\[package\]\]|\z)')
    $matches = @()
    foreach ($record in $records) {
        $body = $record.Groups["body"].Value
        $name = [regex]::Match($body, '(?m)^name = "([^"]+)"$').Groups[1].Value
        $version = [regex]::Match($body, '(?m)^version = "([^"]+)"$').Groups[1].Value
        $sourceMatch = [regex]::Match($body, '(?m)^source = "([^"]+)"$')
        $source = if ($sourceMatch.Success) { $sourceMatch.Groups[1].Value } else { $null }
        if ($name -eq $package.name -and $version -eq $package.version -and $source -eq $package.source) {
            $matches += $body
        }
    }
    if ($matches.Count -ne 1) {
        throw "Expected one Cargo.lock record for $($package.name) $($package.version), found $($matches.Count)."
    }
    $checksumMatch = [regex]::Match($matches[0], '(?m)^checksum = "([0-9a-f]{64})"$')
    if ($null -ne $package.source -and -not $checksumMatch.Success) {
        throw "Registry package $($package.name) $($package.version) lacks a Cargo.lock checksum."
    }
    if ($checksumMatch.Success) {
        return $checksumMatch.Groups[1].Value
    }
    return "local-pinned-source"
}

function Get-SelectedLicenses([string]$expression) {
    switch ($expression) {
        "Apache-2.0" { return @("Apache-2.0") }
        "MIT" { return @("MIT") }
        "Zlib" { return @("Zlib") }
        "CC0-1.0" { return @("CC0-1.0") }
        "Apache-2.0 AND MIT" { return @("Apache-2.0", "MIT") }
        "(MIT OR Apache-2.0) AND Unicode-3.0" { return @("MIT", "Unicode-3.0") }
        default {
            if ($expression -match '(^|[ (/])MIT($|[ )/])' -and $expression -notmatch '\bAND\b') {
                return @("MIT")
            }
            throw "Unsupported or ambiguous license expression '$expression'."
        }
    }
}

function Test-LicenseText([string]$license, [string]$text) {
    switch ($license) {
        "MIT" { return $text.Contains("Permission is hereby granted, free of charge") }
        "Apache-2.0" { return $text.Contains("Apache License") -and $text.Contains("Version 2.0") }
        "Zlib" { return $text.Contains("This software is provided 'as-is'") }
        "CC0-1.0" { return $text.Contains("CC0 1.0 Universal") }
        "Unicode-3.0" { return $text.Contains("UNICODE LICENSE V3") -or $text.Contains("Unicode License v3") }
        default { throw "No text validator exists for '$license'." }
    }
}

function Get-LicenseFile([object]$package, [string]$license) {
    $packageRoot = Split-Path $package.manifest_path
    $files = @(Get-ChildItem -LiteralPath $packageRoot -File)
    $namePattern = switch ($license) {
        "MIT" { '(?i)(MIT)' }
        "Apache-2.0" { '(?i)(APACHE)' }
        "Zlib" { '(?i)(ZLIB)' }
        "CC0-1.0" { '(?i)(CC0)' }
        "Unicode-3.0" { '(?i)(UNICODE)' }
    }
    $candidates = @($files | Where-Object { $_.Name -match $namePattern })
    if ($candidates.Count -eq 0 -and $package.license -eq $license) {
        $candidates = @($files | Where-Object { $_.Name -match '^(?i:LICENSE|COPYING)(?:\..*)?$' })
    }
    if ($candidates.Count -eq 0) {
        $candidates = @($files | Where-Object { $_.Name -match '^(?i:LICENSE|COPYING)' })
    }
    $validated = @()
    foreach ($candidate in $candidates) {
        $text = [System.IO.File]::ReadAllText($candidate.FullName)
        if (Test-LicenseText $license $text) {
            $validated += $candidate
        }
    }
    $provenance = $null
    if ($validated.Count -eq 0) {
        $key = "$($package.name)|$($package.version)|$license"
        if ($supplementByKey.ContainsKey($key)) {
            $record = $supplementByKey[$key]
            $supplement = Join-Path $supplementRoot $record.file
            if (-not (Test-Path -LiteralPath $supplement)) {
                throw "$key needs the pinned supplement '$supplement'."
            }
            $actualHash = Get-Sha256 ([System.IO.File]::ReadAllBytes($supplement))
            if ($actualHash -ne $record.sha256) {
                throw "Pinned supplement hash mismatch for '$key'."
            }
            $supplementText = [System.IO.File]::ReadAllText($supplement)
            if (-not (Test-LicenseText $license $supplementText)) {
                throw "Pinned supplement does not validate as '$license' for '$key'."
            }
            $usedSupplementKeys[$key] = $true
            $provenance = "supplement:$($record.sourceUrl)@$($record.sourceRevision)"
            $validated = @(Get-Item -LiteralPath $supplement)
        }
    }
    if ($validated.Count -ne 1) {
        throw "Expected one '$license' text for $($package.name) $($package.version), found $($validated.Count)."
    }
    $resolvedProvenance = if ($null -eq $provenance) { "crate-archive:$($validated[0].Name)" } else { $provenance }
    return [pscustomobject]@{
        File = $validated[0]
        Provenance = $resolvedProvenance
    }
}

function Escape-TableCell([string]$value) {
    return $value.Replace("|", "\|").Replace("`r", " ").Replace("`n", " ")
}

if (-not (Test-Path -LiteralPath $supplementManifest)) {
    throw "License supplement manifest is missing at '$supplementManifest'."
}
$supplementRecords = @([System.IO.File]::ReadAllText($supplementManifest) | ConvertFrom-Json)
$supplementByKey = @{}
$usedSupplementKeys = @{}
foreach ($record in $supplementRecords) {
    $key = "$($record.package)|$($record.version)|$($record.license)"
    if ($supplementByKey.ContainsKey($key)) {
        throw "Duplicate license supplement '$key'."
    }
    $supplementByKey[$key] = $record
}

$metadataSource = & cargo metadata --locked --format-version 1 --filter-platform $targetTriple
if ($LASTEXITCODE -ne 0) {
    throw "cargo metadata failed with exit code $LASTEXITCODE."
}
$treeSource = & cargo tree --locked --package $rootPackageName --target $targetTriple `
    --edges normal --prefix none --format '{p}'
if ($LASTEXITCODE -ne 0) {
    throw "cargo tree failed with exit code $LASTEXITCODE."
}
$activatedPackageKeys = @{}
foreach ($line in $treeSource) {
    $match = [regex]::Match($line, '^(?<name>\S+) v(?<version>\S+)')
    if (-not $match.Success) {
        throw "Could not parse cargo tree package identity '$line'."
    }
    $activatedPackageKeys["$($match.Groups['name'].Value)|$($match.Groups['version'].Value)"] = $true
}
$metadata = $metadataSource | ConvertFrom-Json
$packageById = @{}
$packagesByTreeKey = @{}
foreach ($package in $metadata.packages) {
    $packageById[$package.id] = $package
    $treeKey = "$($package.name)|$($package.version)"
    if (-not $packagesByTreeKey.ContainsKey($treeKey)) {
        $packagesByTreeKey[$treeKey] = @()
    }
    $packagesByTreeKey[$treeKey] += $package
}
foreach ($treeKey in $activatedPackageKeys.Keys) {
    if (-not $packagesByTreeKey.ContainsKey($treeKey)) {
        throw "Activated cargo tree identity '$treeKey' is missing from metadata."
    }
    if ($packagesByTreeKey[$treeKey].Count -gt 1) {
        $identities = @($packagesByTreeKey[$treeKey] | ForEach-Object { $_.id }) -join ", "
        throw "Activated cargo tree identity '$treeKey' is ambiguous in metadata: $identities."
    }
}
$nodeById = @{}
foreach ($node in $metadata.resolve.nodes) {
    $nodeById[$node.id] = $node
}
$rootPackage = @($metadata.packages | Where-Object name -eq $rootPackageName)
if ($rootPackage.Count -ne 1) {
    throw "Expected one '$rootPackageName' package, found $($rootPackage.Count)."
}

$reachable = @{}
$queue = [System.Collections.Generic.Queue[string]]::new()
$queue.Enqueue($rootPackage[0].id)
while ($queue.Count -gt 0) {
    $id = $queue.Dequeue()
    if ($reachable.ContainsKey($id)) {
        continue
    }
    $package = $packageById[$id]
    $runtimeLibraryTargets = @($package.targets | Where-Object { $_.kind -contains "lib" })
    $procMacroTargets = @($package.targets | Where-Object { $_.kind -contains "proc-macro" })
    if ($procMacroTargets.Count -gt 0 -and $runtimeLibraryTargets.Count -eq 0) {
        continue
    }
    $reachable[$id] = $true
    foreach ($dependency in $nodeById[$id].deps) {
        $normalKinds = @($dependency.dep_kinds | Where-Object { $null -eq $_.kind })
        $dependencyPackage = $packageById[$dependency.pkg]
        $dependencyKey = "$($dependencyPackage.name)|$($dependencyPackage.version)"
        if ($normalKinds.Count -gt 0 -and $activatedPackageKeys.ContainsKey($dependencyKey)) {
            $queue.Enqueue($dependency.pkg)
        }
    }
}

$thirdPartyPackages = @(
    $reachable.Keys |
        ForEach-Object { $packageById[$_] } |
        Where-Object {
            $null -ne $_.source -or
            [System.IO.Path]::GetFullPath($_.manifest_path).StartsWith(
                [System.IO.Path]::GetFullPath((Join-Path $workspaceRoot "third-party")),
                [System.StringComparison]::OrdinalIgnoreCase)
        } |
        Sort-Object name, version, source
)
if ($thirdPartyPackages.Count -eq 0) {
    throw "The release WASM third-party closure is unexpectedly empty."
}

$lockSource = [System.IO.File]::ReadAllText($lockPath)
$textByHash = [ordered]@{}
$records = @()
foreach ($package in $thirdPartyPackages) {
    if ([string]::IsNullOrWhiteSpace($package.license)) {
        throw "$($package.name) $($package.version) has no license expression."
    }
    $selectedLicenses = @(Get-SelectedLicenses $package.license)
    $licenseRecords = @()
    foreach ($selectedLicense in $selectedLicenses) {
        $selection = Get-LicenseFile $package $selectedLicense
        $file = $selection.File
        $bytes = [System.IO.File]::ReadAllBytes($file.FullName)
        $hash = Get-Sha256 $bytes
        $text = [System.IO.File]::ReadAllText($file.FullName).Replace("`r`n", "`n").Replace("`r", "`n")
        if (-not $textByHash.Contains($hash)) {
            $textByHash[$hash] = [ordered]@{
                kind = "license"
                names = [System.Collections.Generic.List[string]]::new()
                text = $text.TrimEnd("`n")
            }
        }
        $textByHash[$hash].names.Add("$($package.name) $($package.version)/$($file.Name)")
        $licenseRecords += "$selectedLicense/$($file.Name)@$hash [$($selection.Provenance)]"
    }
    $noticeRecords = @()
    $packageRoot = Split-Path $package.manifest_path
    $noticeFiles = @(Get-ChildItem -LiteralPath $packageRoot -File | Where-Object { $_.Name -match '^(?i:NOTICE)(?:\..*)?$' })
    foreach ($file in $noticeFiles) {
        $bytes = [System.IO.File]::ReadAllBytes($file.FullName)
        $hash = Get-Sha256 $bytes
        $text = [System.IO.File]::ReadAllText($file.FullName).Replace("`r`n", "`n").Replace("`r", "`n")
        if (-not $textByHash.Contains($hash)) {
            $textByHash[$hash] = [ordered]@{
                kind = "notice"
                names = [System.Collections.Generic.List[string]]::new()
                text = $text.TrimEnd("`n")
            }
        }
        $textByHash[$hash].names.Add("$($package.name) $($package.version)/$($file.Name)")
        $noticeRecords += "$($file.Name)@$hash"
    }
    $manifestPath = [System.IO.Path]::GetFullPath($package.manifest_path)
    $sourceIdentity = if ($null -ne $package.source) {
        $package.source
    }
    else {
        $relative = [System.IO.Path]::GetRelativePath($workspaceRoot, (Split-Path $manifestPath))
        "path+" + $relative.Replace("\", "/")
    }
    $repository = if ($null -eq $package.repository) { "unreported" } else { $package.repository }
    $records += [ordered]@{
        name = $package.name
        version = $package.version
        source = $sourceIdentity
        repository = $repository
        declared = $package.license
        selected = $selectedLicenses -join " AND "
        checksum = Get-LockRecord $lockSource $package
        licenses = $licenseRecords -join "; "
        notices = if ($noticeRecords.Count -eq 0) { "none found" } else { $noticeRecords -join "; " }
    }
}

$unusedSupplements = @($supplementByKey.Keys | Where-Object { -not $usedSupplementKeys.ContainsKey($_) })
if ($unusedSupplements.Count -ne 0) {
    throw "Unused license supplements do not match the current release closure: $($unusedSupplements -join ', ')."
}

$builder = [System.Text.StringBuilder]::new()
[void]$builder.AppendLine("# Tokimu Asset Viewer Third-Party Notices")
[void]$builder.AppendLine()
[void]$builder.AppendLine(('This file is generated from the pinned Cargo.lock and the root-package Cargo feature/target-resolved normal-library dependency graph for the Asset Viewer release WASM target (`{0}`). Dev, build, native-only, inactive optional, and proc-macro-only packages are excluded. Inclusion means the crate is in the target''s activated normal dependency closure; it is a conservative redistribution inventory, not a claim that binary analysis attributed individual machine instructions to a crate.' -f $targetTriple))
[void]$builder.AppendLine()
[void]$builder.AppendLine("For disjunctive license expressions, the product selects MIT when an exact upstream MIT text is present. Conjunctive expressions retain every required branch. Generation fails on unknown expressions, missing texts, or ambiguous selections.")
[void]$builder.AppendLine()
[void]$builder.AppendLine("| Crate | Version | Closure role | Source | Repository | Declared | Selected | Cargo checksum | License texts | NOTICE files |")
[void]$builder.AppendLine("|---|---:|---|---|---|---|---|---|---|---|")
foreach ($record in $records) {
    $cells = @(
        $record.name,
        $record.version,
        "release-wasm-normal-library",
        $record.source,
        $record.repository,
        $record.declared,
        $record.selected,
        $record.checksum,
        $record.licenses,
        $record.notices
    ) | ForEach-Object { Escape-TableCell $_ }
    [void]$builder.AppendLine("| $($cells -join ' | ') |")
}
[void]$builder.AppendLine()
[void]$builder.AppendLine("## Retained License And NOTICE Texts")
foreach ($hash in @($textByHash.Keys | Sort-Object)) {
    $entry = $textByHash[$hash]
    [void]$builder.AppendLine()
    [void]$builder.AppendLine(('### {0}: `{1}`' -f $entry.kind, $hash))
    [void]$builder.AppendLine()
    $uses = @($entry.names | Sort-Object | ForEach-Object { '`' + $_ + '`' }) -join ', '
    [void]$builder.AppendLine("Used by: $uses")
    [void]$builder.AppendLine()
    [void]$builder.AppendLine("````text")
    [void]$builder.AppendLine($entry.text)
    [void]$builder.AppendLine("````")
}
$expected = $builder.ToString().Replace("`r`n", "`n")

if ($Mode -eq "Generate") {
    [System.IO.File]::WriteAllText($output, $expected, [System.Text.UTF8Encoding]::new($false))
}
else {
    if (-not (Test-Path -LiteralPath $output)) {
        throw "Generated notice is missing at '$output'."
    }
    $actual = [System.IO.File]::ReadAllText($output).Replace("`r`n", "`n").Replace("`r", "`n")
    if ($actual -ne $expected) {
        throw "Generated third-party notice is stale; run generate-third-party-notices.ps1 -Mode Generate."
    }
}

[ordered]@{
    status = "complete"
    mode = $Mode.ToLowerInvariant()
    authority = "asset-viewer-product-local-release-wasm-notice-inventory"
    target = $targetTriple
    packages = $records.Count
    retainedTexts = $textByHash.Count
    output = $output
} | ConvertTo-Json
