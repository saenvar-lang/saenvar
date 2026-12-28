$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$launcher = Join-Path $repoRoot 'tools/saenvar-env.ps1'
$toolchainRoot = Join-Path $repoRoot '.toolchains'
$llvmRoot = Join-Path $toolchainRoot 'llvm/22.1.8/clang+llvm-22.1.8-x86_64-pc-windows-msvc'
$sdkRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits/10'
$sdkVersion = '10.0.26100.0'
$tempRoot = Join-Path $repoRoot ('target/phase16_1/launcher-tests-' + [Guid]::NewGuid().ToString('N'))
$unicodeWorkspace = Join-Path $tempRoot 'workspace with spaces Ω'
$metadataPath = Join-Path $tempRoot 'metadata.json'

function Assert-True {
    param([bool] $Condition, [string] $Message)
    if (-not $Condition) {
        throw $Message
    }
}

function Invoke-LauncherProcess {
    param([string[]] $Arguments)
    $savedPreference = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        $output = & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $launcher @Arguments 2>&1
        $code = $LASTEXITCODE
        return [pscustomobject]@{ Output = ($output | Out-String); ExitCode = $code }
    }
    finally {
        $ErrorActionPreference = $savedPreference
    }
}

New-Item -ItemType Directory -Path (Join-Path $unicodeWorkspace 'src') -Force | Out-Null
@'
[package]
name = "saenvar-launcher-path-test"
version = "0.0.0"
edition = "2024"

[workspace]
'@ | Set-Content -LiteralPath (Join-Path $unicodeWorkspace 'Cargo.toml') -Encoding utf8
'pub fn marker() {}' | Set-Content -LiteralPath (Join-Path $unicodeWorkspace 'src/lib.rs') -Encoding utf8

$environmentNames = @(
    'RUSTUP_HOME', 'CARGO_HOME', 'RUSTC', 'RUSTDOC', 'LLVM_SYS_221_PREFIX',
    'SAENVAR_WINDOWS_SDK_ROOT', 'SAENVAR_WINDOWS_SDK_VERSION', 'SAENVAR_RUSTUP_HOME',
    'SAENVAR_CARGO_HOME', 'PATH'
)
$oldEnvironment = @{}
foreach ($name in $environmentNames) {
    $oldEnvironment[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
}

try {
    $env:SAENVAR_RUSTUP_HOME = Join-Path $toolchainRoot 'rustup'
    $env:SAENVAR_CARGO_HOME = Join-Path $toolchainRoot 'cargo'
    $env:SAENVAR_WINDOWS_SDK_ROOT = $sdkRoot
    $env:SAENVAR_WINDOWS_SDK_VERSION = $sdkVersion
    $env:RUSTUP_HOME = 'launcher-test-rustup-home'
    $env:CARGO_HOME = 'launcher-test-cargo-home'
    $env:RUSTC = 'launcher-test-rustc'
    $env:RUSTDOC = 'launcher-test-rustdoc'
    $env:LLVM_SYS_221_PREFIX = 'launcher-test-llvm-prefix'
    $launcherBaseline = @{}
    foreach ($name in $environmentNames) {
        $launcherBaseline[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
    }

    $manifest = Join-Path $unicodeWorkspace 'Cargo.toml'
    $savedPreference = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        $null = & $launcher metadata --manifest-path $manifest --offline --no-deps --format-version 1 > $metadataPath 2>&1
        $launcherExitCode = $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $savedPreference
    }
    Assert-True ($launcherExitCode -eq 0) 'Launcher did not preserve a manifest path containing spaces and Unicode.'
    Assert-True ((Get-Content -LiteralPath $metadataPath -Raw) -match 'saenvar-launcher-path-test') 'Metadata did not describe the Unicode-path test workspace.'

    foreach ($name in @('RUSTUP_HOME', 'CARGO_HOME', 'RUSTC', 'RUSTDOC', 'LLVM_SYS_221_PREFIX', 'PATH')) {
        Assert-True ([Environment]::GetEnvironmentVariable($name, 'Process') -ceq $launcherBaseline[$name]) "Launcher did not restore process environment variable $name."
    }

    $featureOutputPath = Join-Path $tempRoot 'feature-metadata.json'
    try {
        $ErrorActionPreference = 'Continue'
        $null = & $launcher metadata --features saenvar-driver/llvm --no-deps --format-version 1 > $featureOutputPath 2>&1
        $launcherExitCode = $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $savedPreference
    }
    Assert-True ($launcherExitCode -eq 0) 'Launcher did not forward a Cargo feature selector.'
    Assert-True ((Get-Content -LiteralPath $featureOutputPath -Raw) -match 'saenvar-backend-llvm') 'Feature-enabled workspace metadata omitted the LLVM backend.'

    $separator = Invoke-LauncherProcess @('test', '-p', 'saenvar-lexer', '--', '--list')
    Assert-True ($separator.ExitCode -eq 0) 'Launcher did not forward the quoted Cargo test separator and trailing test arguments.'
    Assert-True ($separator.Output -match 'source_tests|span_tests|lexer_tests|diagnostic_tests') 'Cargo --list output did not reach the test harness.'

    $invalid = Invoke-LauncherProcess @('__saenvar_invalid_cargo_subcommand__')
    Assert-True ($invalid.ExitCode -eq 101) "Launcher did not preserve Cargo's nonzero process exit code (observed $($invalid.ExitCode))."
}
finally {
    foreach ($name in $environmentNames) {
        [Environment]::SetEnvironmentVariable($name, $oldEnvironment[$name], 'Process')
    }
}

Write-Output 'PASS: launcher argument forwarding, feature forwarding, Unicode/spaced paths, environment restoration, and process exit status.'
