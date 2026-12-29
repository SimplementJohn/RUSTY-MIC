# Builds the program and puts it in the folder build of the repository, with its version in the name.
# The working files of Rust stay on the local disk: on a network drive they are slow.
# Usage: powershell -ExecutionPolicy Bypass -File scripts/build.ps1
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "rusty-mic-target" }
$release = Join-Path $env:CARGO_TARGET_DIR "release"

# Windows does not replace a program that runs, but lets it have another name.
function Move-Aside($path) {
    if (-not (Test-Path $path)) { return }
    Get-ChildItem "$path.*.old" | Remove-Item -Force -ErrorAction SilentlyContinue
    try { [IO.File]::Open($path, "Open", "ReadWrite", "None").Close() }
    catch { Move-Item $path "$path.$([DateTime]::Now.Ticks).old" }
}

$version = [regex]::Match((Get-Content (Join-Path $root "Cargo.toml") -Raw), '(?m)^version = "(.+?)"').Groups[1].Value
$program = Join-Path $root "build/rusty-mic-$version.exe"

Push-Location $root
try {
    New-Item -ItemType Directory -Force build | Out-Null
    Move-Aside (Join-Path $release "rusty-mic.exe")
    Move-Aside (Join-Path $release "deps/rusty_mic.exe")
    Move-Aside $program
    cargo build --release --locked -p app
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Copy-Item (Join-Path $release "rusty-mic.exe") $program -Force
    Get-Item $program | Select-Object FullName, Length
} finally { Pop-Location }
