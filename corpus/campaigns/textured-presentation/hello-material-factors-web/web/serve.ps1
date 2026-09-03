param([int]$Port = 4190)

Push-Location $PSScriptRoot
try {
    python -m http.server $Port --bind 127.0.0.1
}
finally {
    Pop-Location
}
