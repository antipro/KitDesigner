$ErrorActionPreference = "Stop"

$env:RUSTUP_HOME = Join-Path $PSScriptRoot ".rustup-local"
$env:RUSTUP_TOOLCHAIN = "1.98.1-x86_64-pc-windows-msvc"

Push-Location $PSScriptRoot
try {
    cargo run
    # cargo run -p testrix-cli -- version
}
finally {
    Pop-Location
}
