$ErrorActionPreference = 'Stop'
$env:RUSTUP_HOME = 'D:\Software\AumeDev\rustup'
$env:CARGO_HOME = 'D:\Software\AumeDev\cargo'
$env:Path = "D:\Software\AumeDev\cargo\bin;D:\Software\AumeDev\binutils\mingw64\bin;$env:Path"
$env:RUSTFLAGS = '-C linker=rust-lld -C linker-flavor=ld.lld -C link-self-contained=yes'
Push-Location $PSScriptRoot
try {
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'target\release\aume.exe') -Destination (Join-Path $PSScriptRoot 'Aume.exe') -Force
    Write-Host 'Build complete: Aume.exe'
} finally { Pop-Location }

