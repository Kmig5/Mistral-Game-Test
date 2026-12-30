param([switch]$Serve)

$ErrorActionPreference = "Stop"
$ProjectRoot = Split-Path -Parent $PSScriptRoot
$OutputPath = Join-Path $ProjectRoot "dist"
$CargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME ".cargo" }
$RegistrySource = Join-Path $CargoHome "registry/src"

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

    Copy-Item (Join-Path $ProjectRoot "target/wasm32-unknown-unknown/release/mistral-game-test.wasm") $OutputPath -Force
    Copy-Item (Join-Path $ProjectRoot "web/index.html") $OutputPath -Force
    Copy-Item (Join-Path $ProjectRoot "web/game.js") $OutputPath -Force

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
        (Join-Path $OutputPath "lib/Swordsman/Idle.png")
    )
    foreach ($File in $RequiredFiles) {
        if (-not (Test-Path $File -PathType Leaf)) { throw "Fichier manquant : $File" }
    }

    Write-Host "Le site est pret dans : $OutputPath"

    if ($Serve) {
        $PythonCommand = "py"
        if (-not (Get-Command $PythonCommand -ErrorAction SilentlyContinue)) { $PythonCommand = "python" }
        if (-not (Get-Command $PythonCommand -ErrorAction SilentlyContinue)) { throw "Python est necessaire pour lancer le serveur local." }
        Write-Host "Serveur local uniquement sur 127.0.0.1, port 8000. Appuie sur Ctrl+C pour l'arreter."
        & $PythonCommand -m http.server 8000 --bind 127.0.0.1 --directory $OutputPath
        if ($LASTEXITCODE -ne 0) { throw "Le serveur local a echoue." }
    }
}
finally {
    Pop-Location
}
