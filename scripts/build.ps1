# Builds the program and puts it in the folder build of the repository.
# The working files of Rust stay on the local disk: on a network drive they are slow.
# Usage: powershell -ExecutionPolicy Bypass -File scripts/build.ps1
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "rusty-mic-target" }
Push-Location $root
try {
    cargo build --release --locked -p app
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    New-Item -ItemType Directory -Force build | Out-Null
    Copy-Item (Join-Path $env:CARGO_TARGET_DIR "release/rusty-mic.exe") build/rusty-mic.exe -Force
    Get-Item build/rusty-mic.exe | Select-Object FullName, Length
} finally { Pop-Location }
