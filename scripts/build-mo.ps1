param([string]$GameDir)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    & (Join-Path $PSScriptRoot "prepare.ps1")
    $target = Join-Path $PWD 'target'
    cargo build --locked --release --no-default-features --bin vera20k --target-dir $target
    if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
    $exe = Join-Path $target 'release\vera20k.exe'
    if ($GameDir) {
        $dest = Join-Path $GameDir 'SignalFront.exe'
        [System.IO.File]::Copy($exe,$dest,$false)
    }
    Write-Output $exe
} finally { Pop-Location }
