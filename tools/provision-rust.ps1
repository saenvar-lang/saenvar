param(
    [Parameter(Mandatory = $true)]
    [string] $RustupInstallerPath
)

$ErrorActionPreference = 'Stop'
$expectedHash = '0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b'
$installerName = 'rustup-init-1.29.4-x86_64-pc-windows-msvc.exe'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$installer = (Resolve-Path -LiteralPath $RustupInstallerPath -ErrorAction Stop).Path
if ([IO.Path]::GetFileName($installer) -cne $installerName) {
    throw "Expected the pinned installer filename $installerName."
}
if ((Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash.ToLowerInvariant() -cne $expectedHash) {
    throw 'rustup-init SHA-256 mismatch; refusing to execute it.'
}

$rustupHome = Join-Path $repoRoot '.toolchains/rustup'
$cargoHome = Join-Path $repoRoot '.toolchains/cargo'
$oldRustupHome = [Environment]::GetEnvironmentVariable('RUSTUP_HOME', 'Process')
$oldCargoHome = [Environment]::GetEnvironmentVariable('CARGO_HOME', 'Process')
$oldPath = [Environment]::GetEnvironmentVariable('PATH', 'Process')
try {
    $env:RUSTUP_HOME = $rustupHome
    $env:CARGO_HOME = $cargoHome
    & $installer -y --no-modify-path --default-toolchain none --default-host x86_64-pc-windows-msvc --profile minimal
    if ($LASTEXITCODE -ne 0) {
        throw "rustup-init failed with exit code $LASTEXITCODE."
    }

    $rustup = Join-Path $cargoHome 'bin/rustup.exe'
    if (-not (Test-Path -LiteralPath $rustup -PathType Leaf)) {
        throw 'The expected project-local rustup executable was not created.'
    }
    & $rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) {
        throw "Rust 1.100.1 provisioning failed with exit code $LASTEXITCODE."
    }
}
finally {
    [Environment]::SetEnvironmentVariable('RUSTUP_HOME', $oldRustupHome, 'Process')
    [Environment]::SetEnvironmentVariable('CARGO_HOME', $oldCargoHome, 'Process')
    [Environment]::SetEnvironmentVariable('PATH', $oldPath, 'Process')
}

Write-Output 'Project-local Rust/Cargo 1.100.1 provisioning completed.'
