[CmdletBinding()]
param(
    [string]$Root = "third-party-no-redist/S1000D",
    [string]$Output = "target/asset-viewer/s1000d-compatibility-input.json"
)

$ErrorActionPreference = "Stop"
$workspaceRoot = Resolve-Path (Join-Path $PSScriptRoot "../../../..")
$outputPath = [IO.Path]::GetFullPath((Join-Path $workspaceRoot $Output))
$relativeOutput = [IO.Path]::GetRelativePath($workspaceRoot, $outputPath).Replace('\', '/')
if ($relativeOutput -eq ".." -or $relativeOutput.StartsWith("../", [StringComparison]::Ordinal)) {
    throw "The browser audit output must remain inside the Tokimu workspace."
}
$outputDirectory = Split-Path -Parent $outputPath
New-Item -ItemType Directory -Force -Path $outputDirectory | Out-Null

$candidateRoot = [IO.Path]::GetFullPath((Join-Path $workspaceRoot $Root))
if (-not (Test-Path -LiteralPath $candidateRoot -PathType Container)) {
    $skipped = [ordered]@{
        schema = "tokimu-asset-viewer-local-s1000d-audit-input-v2"
        status = "skipped"
        reason = "local-no-redistribution-root-unavailable"
        files = @()
        authority = "local-no-redistribution-input-index-not-package-or-conformance-evidence"
    }
    [IO.File]::WriteAllText(
        $outputPath,
        (($skipped | ConvertTo-Json -Depth 5) + "`n"),
        [Text.UTF8Encoding]::new($false))
    $skipped | ConvertTo-Json -Depth 5
    exit 0
}

$relativeRoot = [IO.Path]::GetRelativePath($workspaceRoot, $candidateRoot).Replace('\', '/')
if ($relativeRoot -eq ".." -or $relativeRoot.StartsWith("../", [StringComparison]::Ordinal)) {
    throw "The browser audit root must remain inside the Tokimu workspace."
}

$cgmInventoryPath = Join-Path $outputDirectory "s1000d-cgm-inventory.json"
& cargo run -q -p cgm-corpus --bin s1000d-cgm-scan -- `
    --root $candidateRoot `
    --output $cgmInventoryPath
if ($LASTEXITCODE -ne 0) {
    throw "S1000D CGM scan failed with exit code $LASTEXITCODE."
}

$cgmInventory = Get-Content -LiteralPath $cgmInventoryPath -Raw | ConvertFrom-Json
$cgmByPath = @{}
foreach ($record in $cgmInventory.files) {
    $cgmByPath[$record.relativePath.Replace('\', '/')] = $record
}

$records = [Collections.Generic.List[object]]::new()
$files = Get-ChildItem -LiteralPath $candidateRoot -Recurse -File |
    Sort-Object { [IO.Path]::GetRelativePath($candidateRoot, $_.FullName).Replace('\', '/') }
foreach ($file in $files) {
    $relativePath = [IO.Path]::GetRelativePath($candidateRoot, $file.FullName).Replace('\', '/')
    $workspacePath = "$relativeRoot/$relativePath"
    $extension = $file.Extension.TrimStart('.').ToLowerInvariant()
    $sha256 = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    $cgm = $null
    if ($extension -eq "cgm") {
        $source = $cgmByPath[$relativePath]
        if ($null -eq $source) {
            throw "CGM inventory omitted '$relativePath'."
        }
        $cgm = [ordered]@{
            sourceStatus = $source.outcomes.source.status
            sourceReason = $source.outcomes.source.reason
            vectorStatus = $source.outcomes.vector.status
            vectorReason = $source.outcomes.vector.reason
            elements = $source.counts.elements
            primitives = $source.counts.primitives
            lowerablePrimitives = $source.counts.lowerablePrimitives
            loweringFailures = @($source.loweringFailures).Count
            diagnosticOutlineStatus = $source.diagnosticOutlineCandidate.status
            diagnosticOutlineReason = $source.diagnosticOutlineCandidate.reason
            retainedDeferredFeatureKinds = $source.diagnosticOutlineCandidate.retainedDeferredFeatureKinds
        }
    }
    $records.Add([ordered]@{
        relativePath = $relativePath
        workspacePath = $workspacePath
        issue = $relativePath.Split('/')[0]
        fileName = $file.Name
        extension = $extension
        sourceBytes = $file.Length
        sha256 = $sha256
        contentGroup = "sha256:$sha256"
        cgm = $cgm
    })
}

$formatCounts = [ordered]@{}
foreach ($group in ($records | Group-Object { $_.extension } | Sort-Object Name)) {
    $formatCounts[$group.Name] = $group.Count
}
$uniqueContents = @($records | ForEach-Object { $_.sha256 } | Sort-Object -Unique).Count
$result = [ordered]@{
    schema = "tokimu-asset-viewer-local-s1000d-audit-input-v2"
    status = "complete"
    sourceRoot = $relativeRoot
    summary = [ordered]@{
        files = $records.Count
        uniqueContents = $uniqueContents
        formatCounts = $formatCounts
        cgmFiles = @($records | Where-Object { $_.extension -eq "cgm" }).Count
        cgmUniqueContents = @(
            $records |
                Where-Object { $_.extension -eq "cgm" } |
                ForEach-Object { $_.sha256 } |
                Sort-Object -Unique
        ).Count
    }
    files = $records
    authority = "local-no-redistribution-input-index-not-package-or-conformance-evidence"
}

[IO.File]::WriteAllText(
    $outputPath,
    (($result | ConvertTo-Json -Depth 8) + "`n"),
    [Text.UTF8Encoding]::new($false))
[PSCustomObject]$result | Select-Object schema, status, sourceRoot, summary, authority |
    ConvertTo-Json -Depth 5
