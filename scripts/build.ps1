# Build, test and deploy Audio Keep-Alive.
# Usage:  pwsh -File scripts\build.ps1 [-SkipTests] [-SkipDeploy]
param(
    [switch]$SkipTests,
    [switch]$SkipDeploy
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

# This machine has Rust installed for the user profile, not on the system PATH.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
$env:CARGO_HOME = $cargoHome
$env:RUSTUP_HOME = $rustupHome
$env:Path = (Join-Path $cargoHome 'bin') + ';' + $env:Path

if (-not $SkipDeploy) {
    $running = Get-Process -Name 'AudioKeepAlive' -ErrorAction SilentlyContinue
    if ($running) {
        throw "AudioKeepAlive is running (PID $($running.Id -join ', ')). Exit the app before replacing dist\AudioKeepAlive.exe, then run this script again."
    }
}

Push-Location $root
try {
    if (-not $SkipTests) {
        Write-Host '== cargo test --bin AudioKeepAlive ==' -ForegroundColor Cyan
        & cargo test --bin AudioKeepAlive
        if ($LASTEXITCODE -ne 0) { throw "cargo test failed with exit code $LASTEXITCODE" }
    }

    Write-Host '== cargo build --release --bin AudioKeepAlive ==' -ForegroundColor Cyan
    & cargo build --release --bin AudioKeepAlive
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }

    $built = Join-Path $root 'target\release\AudioKeepAlive.exe'
    if (-not (Test-Path $built)) { throw "Build output not found: $built" }

    if ($SkipDeploy) {
        Write-Host "Built: $built"
        return
    }

    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Force $dist | Out-Null
    $target = Join-Path $dist 'AudioKeepAlive.exe'
    Copy-Item $built $target -Force
    $hash = (Get-FileHash $target -Algorithm SHA256).Hash
    Write-Host "Deployed: $target"
    Write-Host "SHA256:   $hash"
    Write-Host 'Start it with: Start-Process -FilePath "' + $target + '" -WorkingDirectory "' + $root + '"'
}
finally {
    Pop-Location
}
