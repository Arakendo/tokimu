[CmdletBinding()]
param(
    [int]$Port = 4184,
    [string]$Fixture = "third-party-no-redist/S1000D/Issue2.3/ICN-S1000DBIKE-AAA-DA00000-0-U8025-00504-A-04-1.CGM",
    [string]$ExpectedHash = "077b9440e0675016df5088e9ba7c58c084a7e40c8bfdf2f557b16185d7ebac3f",
    [ValidateSet("ar0034-exact-provisional-host.html", "ar0034-polybezier-host.html")]
    [string]$HostPage = "ar0034-exact-provisional-host.html"
)

$ErrorActionPreference = "Stop"
$workspaceRoot = (Resolve-Path (Join-Path $PSScriptRoot "../../../..")).Path
$protectedRoot = (Resolve-Path (Join-Path $workspaceRoot "third-party-no-redist/S1000D")).Path
$fixturePath = (Resolve-Path (Join-Path $workspaceRoot $Fixture)).Path
$relativeFixture = [IO.Path]::GetRelativePath($protectedRoot, $fixturePath)
if ($relativeFixture -eq ".." -or $relativeFixture.StartsWith("..$([IO.Path]::DirectorySeparatorChar)")) {
    throw "The exact provisional fixture must remain inside third-party-no-redist/S1000D."
}
$actualHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $fixturePath).Hash.ToLowerInvariant()
if ($actualHash -ne $ExpectedHash.ToLowerInvariant()) {
    throw "The selected fixture does not match the explicitly supplied AR-0034 content identity."
}

& (Join-Path $workspaceRoot "products/tokimu-asset-viewer/build-wasm.ps1")
if ($LASTEXITCODE -ne 0) {
    throw "Asset Viewer WASM build failed with exit code $LASTEXITCODE."
}

$webRoot = Join-Path $workspaceRoot "products/tokimu-asset-viewer/src/Tokimu.AssetViewer.Blazor/wwwroot"
$routes = @{
    "/" = @{ Path = Join-Path $PSScriptRoot $HostPage; Type = "text/html; charset=utf-8" }
    "/terminal-observer.js" = @{ Path = Join-Path $PSScriptRoot "terminal-observer.js"; Type = "text/javascript; charset=utf-8" }
    "/tokimu-asset-viewer.js" = @{ Path = Join-Path $webRoot "tokimu-asset-viewer.js"; Type = "text/javascript; charset=utf-8" }
    "/wasm/tokimu_asset_viewer_wasm.js" = @{ Path = Join-Path $webRoot "wasm/tokimu_asset_viewer_wasm.js"; Type = "text/javascript; charset=utf-8" }
    "/wasm/tokimu_asset_viewer_wasm_bg.wasm" = @{ Path = Join-Path $webRoot "wasm/tokimu_asset_viewer_wasm_bg.wasm"; Type = "application/wasm" }
    "/fixture/current.cgm" = @{ Path = $fixturePath; Type = "application/octet-stream" }
}

$listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, $Port)
$listener.Start()
Write-Host "AR-0034 exact hash-restricted witness: http://127.0.0.1:$Port/"
Write-Host "Authority: six allowlisted routes; one hash-verified fixture; no directory mapping or browsing."
try {
    while ($true) {
        $client = $listener.AcceptTcpClient()
        try {
            $stream = $client.GetStream()
            $reader = [IO.StreamReader]::new($stream, [Text.Encoding]::ASCII, $false, 1024, $true)
            $requestLine = $reader.ReadLine()
            while (($header = $reader.ReadLine()) -ne "" -and $null -ne $header) { }
            $parts = @($requestLine -split " ")
            $method = if ($parts.Count -ge 1) { $parts[0] } else { "" }
            $requestPath = if ($parts.Count -ge 2) { ([Uri]::new("http://localhost$($parts[1])")).AbsolutePath } else { "" }
            $route = $routes[$requestPath]
            if ($null -eq $route -or $method -notin @("GET", "HEAD")) {
                $status = "404 Not Found"
                $payload = [byte[]]::new(0)
                $contentType = "text/plain; charset=utf-8"
            } else {
                $status = "200 OK"
                $payload = [IO.File]::ReadAllBytes($route.Path)
                $contentType = $route.Type
            }
            $headers = "HTTP/1.1 $status`r`nContent-Type: $contentType`r`nContent-Length: $($payload.Length)`r`nCache-Control: no-store`r`nX-Content-Type-Options: nosniff`r`nConnection: close`r`n`r`n"
            $headerBytes = [Text.Encoding]::ASCII.GetBytes($headers)
            $stream.Write($headerBytes, 0, $headerBytes.Length)
            if ($method -eq "GET" -and $payload.Length -gt 0) {
                $stream.Write($payload, 0, $payload.Length)
            }
            $stream.Flush()
        } catch {
            Write-Error $_
        } finally {
            $client.Close()
        }
    }
} finally {
    $listener.Stop()
}
