param([switch]$Serve)

$ErrorActionPreference = "Stop"
$ProjectRoot = Split-Path -Parent $PSScriptRoot
$OutputPath = Join-Path $ProjectRoot "dist"
$CargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME ".cargo" }
$RegistrySource = Join-Path $CargoHome "registry/src"

function Get-StaticContentType {
    param([string]$Path)
    switch ([System.IO.Path]::GetExtension($Path).ToLowerInvariant()) {
        ".html" { "text/html; charset=utf-8" }
        ".js" { "application/javascript; charset=utf-8" }
        ".wasm" { "application/wasm" }
        ".css" { "text/css; charset=utf-8" }
        ".json" { "application/json; charset=utf-8" }
        ".webmanifest" { "application/manifest+json; charset=utf-8" }
        ".png" { "image/png" }
        ".jpg" { "image/jpeg" }
        ".jpeg" { "image/jpeg" }
        ".gif" { "image/gif" }
        ".svg" { "image/svg+xml" }
        ".txt" { "text/plain; charset=utf-8" }
        default { "application/octet-stream" }
    }
}

function Send-StaticResponse {
    param(
        [System.Net.Sockets.NetworkStream]$Stream,
        [string]$Method,
        [int]$StatusCode,
        [string]$Reason,
        [string]$ContentType,
        [byte[]]$Body
    )
    $ContentLength = 0
    if ($null -ne $Body) { $ContentLength = $Body.Length }
    $HeaderLines = @(
        "HTTP/1.1 $StatusCode $Reason",
        "Content-Type: $ContentType",
        "Content-Length: $ContentLength",
        "Connection: close",
        "X-Content-Type-Options: nosniff",
        "",
        ""
    )
    $HeaderBytes = [System.Text.Encoding]::ASCII.GetBytes($HeaderLines -join "`r`n")
    $Stream.Write($HeaderBytes, 0, $HeaderBytes.Length)
    if ($Method -ne "HEAD" -and $null -ne $Body -and $Body.Length -gt 0) {
        $Stream.Write($Body, 0, $Body.Length)
    }
    $Stream.Flush()
}

function Send-ErrorResponse {
    param(
        [System.Net.Sockets.NetworkStream]$Stream,
        [string]$Method,
        [int]$StatusCode,
        [string]$Reason,
        [string]$Message
    )
    $Body = [System.Text.Encoding]::UTF8.GetBytes($Message)
    Send-StaticResponse -Stream $Stream -Method $Method -StatusCode $StatusCode -Reason $Reason -ContentType "text/plain; charset=utf-8" -Body $Body
}

Push-Location $ProjectRoot
try {
    & rustup toolchain install 1.87.0 --profile minimal
    if ($LASTEXITCODE -ne 0) { throw "L installation de Rust 1.87 a echoue." }

    & rustup target add wasm32-unknown-unknown --toolchain 1.87.0
    if ($LASTEXITCODE -ne 0) { throw "L installation de la cible WebAssembly a echoue." }

    & cargo +1.87.0 build --release --target wasm32-unknown-unknown --locked
    if ($LASTEXITCODE -ne 0) { throw "La compilation WebAssembly a echoue." }

    New-Item -ItemType Directory -Force -Path $OutputPath | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $OutputPath "lib") | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $OutputPath "icons") | Out-Null

    Copy-Item (Join-Path $ProjectRoot "target/wasm32-unknown-unknown/release/mistral-game-test.wasm") $OutputPath -Force
    Copy-Item (Join-Path $ProjectRoot "web/index.html") $OutputPath -Force
    Copy-Item (Join-Path $ProjectRoot "web/game.js") $OutputPath -Force
    Copy-Item (Join-Path $ProjectRoot "web/manifest.webmanifest") $OutputPath -Force
    Copy-Item (Join-Path $ProjectRoot "web/sw.js") $OutputPath -Force
    Get-ChildItem -Path (Join-Path $ProjectRoot "web/icons") | Copy-Item -Destination (Join-Path $OutputPath "icons") -Force

    $MacroquadJs = $null
    if (Test-Path $RegistrySource) {
        $MacroquadJs = Get-ChildItem -Path $RegistrySource -Recurse -Filter "mq_js_bundle.js" | Where-Object { $_.FullName -match "macroquad-0\.4\.16" } | Select-Object -First 1
    }
    if ($null -eq $MacroquadJs) { throw "Impossible de trouver mq_js_bundle.js de Macroquad 0.4.16." }
    Copy-Item $MacroquadJs.FullName (Join-Path $OutputPath "mq_js_bundle.js") -Force

    Get-ChildItem -Path (Join-Path $ProjectRoot "lib") | Copy-Item -Recurse -Destination (Join-Path $OutputPath "lib") -Force

    $RequiredFiles = @(
        (Join-Path $OutputPath "mistral-game-test.wasm"),
        (Join-Path $OutputPath "mq_js_bundle.js"),
        (Join-Path $OutputPath "lib/Swordsman/Idle.png"),
        (Join-Path $OutputPath "manifest.webmanifest"),
        (Join-Path $OutputPath "sw.js"),
        (Join-Path $OutputPath "icons/icon-192.png")
    )
    foreach ($File in $RequiredFiles) {
        if (-not (Test-Path -LiteralPath $File -PathType Leaf)) { throw "Fichier manquant : $File" }
    }

    Write-Host "Le site est pret dans : $OutputPath"

    if ($Serve) {
        $OutputFullPath = [System.IO.Path]::GetFullPath($OutputPath)
        $OutputPrefix = $OutputFullPath.TrimEnd([System.IO.Path]::DirectorySeparatorChar) + [System.IO.Path]::DirectorySeparatorChar
        $Listener = New-Object System.Net.Sockets.TcpListener -ArgumentList ([System.Net.IPAddress]::Loopback, 8000)
        $Listener.Start()
        Write-Host "Serveur local uniquement sur 127.0.0.1, port 8000. Appuie sur Ctrl+C pour l'arreter."
        try {
            while ($true) {
                $Client = $Listener.AcceptTcpClient()
                try {
                    $Client.ReceiveTimeout = 5000
                    $Stream = $Client.GetStream()
                    $Reader = New-Object System.IO.StreamReader($Stream, [System.Text.Encoding]::ASCII)
                    $RequestLine = $Reader.ReadLine()
                    if ([string]::IsNullOrWhiteSpace($RequestLine)) { continue }
                    $Parts = $RequestLine -split '\s+'
                    if ($Parts.Count -lt 2) {
                        Send-ErrorResponse -Stream $Stream -Method "GET" -StatusCode 400 -Reason "Bad Request" -Message "Requete invalide."
                        continue
                    }
                    $Method = $Parts[0].ToUpperInvariant()
                    while ($true) {
                        $HeaderLine = $Reader.ReadLine()
                        if ([string]::IsNullOrEmpty($HeaderLine)) { break }
                    }
                    if ($Method -ne "GET" -and $Method -ne "HEAD") {
                        Send-ErrorResponse -Stream $Stream -Method $Method -StatusCode 405 -Reason "Method Not Allowed" -Message "Methode non supportee."
                        continue
                    }
                    $RawPath = ($Parts[1] -split '\?')[0]
                    $DecodedPath = [Uri]::UnescapeDataString($RawPath)
                    $RelativePath = $DecodedPath.TrimStart('/')
                    if ([string]::IsNullOrWhiteSpace($RelativePath)) { $RelativePath = "index.html" }
                    $FilePath = [System.IO.Path]::GetFullPath((Join-Path $OutputFullPath $RelativePath))
                    if (-not $FilePath.StartsWith($OutputPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
                        Send-ErrorResponse -Stream $Stream -Method $Method -StatusCode 403 -Reason "Forbidden" -Message "Acces refuse."
                        continue
                    }
                    if (-not (Test-Path -LiteralPath $FilePath -PathType Leaf)) {
                        Send-ErrorResponse -Stream $Stream -Method $Method -StatusCode 404 -Reason "Not Found" -Message "Fichier introuvable."
                        continue
                    }
                    $Body = [System.IO.File]::ReadAllBytes($FilePath)
                    Send-StaticResponse -Stream $Stream -Method $Method -StatusCode 200 -Reason "OK" -ContentType (Get-StaticContentType $FilePath) -Body $Body
                } catch {
                    try {
                        Send-ErrorResponse -Stream $Stream -Method "GET" -StatusCode 500 -Reason "Internal Server Error" -Message "Erreur serveur."
                    } catch {
                    }
                } finally {
                    $Client.Close()
                }
            }
        } finally {
            $Listener.Stop()
        }
    }
}
finally {
    Pop-Location
}
