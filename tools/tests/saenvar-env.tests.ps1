$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$launcher = Join-Path $repoRoot 'tools/saenvar-env.ps1'
$tempRoot = Join-Path $env:TEMP ('saenvar-launcher-tests-' + [Guid]::NewGuid().ToString('N'))
$unicodeRoot = Join-Path $tempRoot 'fixture with spaces Ω'
$rustupHome = Join-Path $unicodeRoot 'rustup home'
$toolchainBin = Join-Path $rustupHome 'toolchains/1.100.1-x86_64-pc-windows-msvc/bin'
$cargoHome = Join-Path $unicodeRoot 'cargo home'
$targetOverride = Join-Path $unicodeRoot 'build output with spaces Ω'
$capturePath = Join-Path $tempRoot 'cargo-calls.txt'
$manifestPath = Join-Path $unicodeRoot 'Cargo.toml'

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

function Invoke-LauncherInProcess {
    param([string[]] $Arguments)
    $savedPreference = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        $output = & $launcher @Arguments 2>&1
        return [pscustomobject]@{ Output = ($output | Out-String); ExitCode = $global:LASTEXITCODE }
    }
    catch {
        return [pscustomobject]@{ Output = ($_.Exception.Message | Out-String); ExitCode = 1 }
    }
    finally {
        $ErrorActionPreference = $savedPreference
    }
}

New-Item -ItemType Directory -Path $toolchainBin -Force | Out-Null
New-Item -ItemType Directory -Path $cargoHome -Force | Out-Null
New-Item -ItemType Directory -Path $targetOverride -Force | Out-Null
@'
[package]
name = "saenvar-launcher-path-test"
version = "0.0.0"
edition = "2024"

[workspace]
'@ | Set-Content -LiteralPath $manifestPath -Encoding utf8

$stubSource = @'
using System;
using System.IO;
using System.Text;

public static class SaenvarLauncherStub
{
    public static int Main(string[] args)
    {
        string executable = Path.GetFileNameWithoutExtension(Environment.GetCommandLineArgs()[0]);
        if (String.Equals(executable, "rustc", StringComparison.OrdinalIgnoreCase))
        {
            Console.WriteLine("rustc 1.100.1 (launcher test stub)");
            return 0;
        }
        if (String.Equals(executable, "cargo", StringComparison.OrdinalIgnoreCase))
        {
            if (args.Length == 1 && args[0] == "--version")
            {
                Console.WriteLine("cargo 1.100.1 (launcher test stub)");
                return 0;
            }
            string capture = Environment.GetEnvironmentVariable("SAENVAR_TEST_CARGO_CAPTURE");
            string record = String.Join("|", args)
                + "\tOFFLINE=" + (Environment.GetEnvironmentVariable("CARGO_NET_OFFLINE") ?? "<unset>")
                + "\tCARGO_HOME=" + (Environment.GetEnvironmentVariable("CARGO_HOME") ?? "<unset>")
                + "\tCARGO_TARGET_DIR=" + (Environment.GetEnvironmentVariable("CARGO_TARGET_DIR") ?? "<unset>")
                + Environment.NewLine;
            File.AppendAllText(capture, record, Encoding.UTF8);
            int result;
            if (Int32.TryParse(Environment.GetEnvironmentVariable("SAENVAR_TEST_CARGO_EXIT"), out result))
            {
                return result;
            }
            return 0;
        }
        return 0;
    }
}
'@
Add-Type -TypeDefinition $stubSource -Language CSharp -OutputAssembly (Join-Path $toolchainBin 'stub.exe') -OutputType ConsoleApplication
Copy-Item -LiteralPath (Join-Path $toolchainBin 'stub.exe') -Destination (Join-Path $toolchainBin 'cargo.exe')
Copy-Item -LiteralPath (Join-Path $toolchainBin 'stub.exe') -Destination (Join-Path $toolchainBin 'rustc.exe')
Copy-Item -LiteralPath (Join-Path $toolchainBin 'stub.exe') -Destination (Join-Path $toolchainBin 'rustdoc.exe')
New-Item -ItemType File -Path $capturePath | Out-Null

$environmentNames = @(
    'RUSTUP_HOME', 'CARGO_HOME', 'RUSTC', 'RUSTDOC', 'CARGO_TARGET_DIR',
    'LLVM_SYS_221_PREFIX', 'SAENVAR_WINDOWS_SDK_ROOT', 'SAENVAR_WINDOWS_SDK_VERSION',
    'SAENVAR_RUSTUP_HOME', 'SAENVAR_CARGO_HOME', 'SAENVAR_TEST_CARGO_CAPTURE',
    'SAENVAR_TEST_CARGO_EXIT', 'CARGO_NET_OFFLINE', 'PATH'
)
$originalEnvironment = @{}
foreach ($name in $environmentNames) {
    $originalEnvironment[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
}

try {
    $env:SAENVAR_RUSTUP_HOME = $rustupHome
    $env:SAENVAR_CARGO_HOME = $cargoHome
    $env:SAENVAR_TEST_CARGO_CAPTURE = $capturePath
    $env:SAENVAR_TEST_CARGO_EXIT = '0'
    $env:CARGO_NET_OFFLINE = 'true'
    $env:RUSTUP_HOME = 'launcher-test-original-rustup-home'
    $env:CARGO_HOME = 'launcher-test-original-cargo-home'
    $env:RUSTC = 'launcher-test-original-rustc'
    $env:RUSTDOC = 'launcher-test-original-rustdoc'
    $env:CARGO_TARGET_DIR = $targetOverride
    $env:LLVM_SYS_221_PREFIX = Join-Path $unicodeRoot 'missing LLVM prefix'
    $env:SAENVAR_WINDOWS_SDK_ROOT = Join-Path $unicodeRoot 'missing SDK root'
    $env:SAENVAR_WINDOWS_SDK_VERSION = 'missing-sdk-version'

    $launcherBaseline = @{}
    foreach ($name in $environmentNames) {
        $launcherBaseline[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
    }

    $checkArguments = @('-RustOnly', 'check', '--manifest-path', $manifestPath, '--locked', '--offline')
    $check = Invoke-LauncherInProcess $checkArguments
    Assert-True ($check.ExitCode -eq 0) "Rust-only mode failed with unavailable LLVM/SDK paths. Output: $($check.Output)"
    $records = @(Get-Content -LiteralPath $capturePath)
    Assert-True ($records.Count -eq 1) 'A Cargo check triggered an unexpected additional Cargo command, such as fetch.'
    $expectedCheck = "check|--manifest-path|$manifestPath|--locked|--offline`tOFFLINE=true`tCARGO_HOME=$cargoHome`tCARGO_TARGET_DIR=$targetOverride"
    Assert-True ($records[0] -ceq $expectedCheck) 'Rust-only mode did not forward Cargo arguments or the configured paths exactly.'

    foreach ($name in $environmentNames) {
        Assert-True ([Environment]::GetEnvironmentVariable($name, 'Process') -ceq $launcherBaseline[$name]) "Launcher did not restore process environment variable $name."
    }

    $env:CARGO_TARGET_DIR = $null
    $fetch = Invoke-LauncherProcess @('-RustOnly', 'fetch', '--locked')
    Assert-True ($fetch.ExitCode -eq 0) "Explicit Rust-only fetch was not forwarded to Cargo. Output: $($fetch.Output)"
    $records = @(Get-Content -LiteralPath $capturePath)
    Assert-True ($records.Count -eq 2) 'Rust-only command count changed unexpectedly; check must not invoke fetch automatically.'
    $defaultTarget = Join-Path $repoRoot 'target/saenvar-feature-off'
    $expectedFetch = "fetch|--locked`tOFFLINE=true`tCARGO_HOME=$cargoHome`tCARGO_TARGET_DIR=$defaultTarget"
    Assert-True ($records[1] -ceq $expectedFetch) 'Explicit fetch did not preserve offline policy or use the documented default target directory.'

    $env:SAENVAR_TEST_CARGO_EXIT = '42'
    $separator = Invoke-LauncherProcess @('-RustOnly', 'test', '-p', 'saenvar-lexer', '--', '--list')
    Assert-True ($separator.ExitCode -eq 42) "Launcher did not preserve Cargo's nonzero process exit status (observed $($separator.ExitCode))."
    $records = @(Get-Content -LiteralPath $capturePath)
    Assert-True ($records.Count -eq 3) 'The separator test caused an unexpected Cargo invocation count.'
    Assert-True ($records[2].StartsWith('test|-p|saenvar-lexer|--|--list' + "`t", [StringComparison]::Ordinal)) 'Launcher did not forward the quoted Cargo separator and trailing arguments.'

    $env:SAENVAR_TEST_CARGO_EXIT = '0'
    $feature = Invoke-LauncherProcess @('-RustOnly', 'check', '--features', 'saenvar-driver/llvm')
    Assert-True ($feature.ExitCode -ne 0 -and $feature.Output -match 'cannot enable LLVM') 'Rust-only mode did not reject an explicit LLVM feature request clearly.'
    $allFeatures = Invoke-LauncherProcess @('-RustOnly', 'check', '--all-features')
    Assert-True ($allFeatures.ExitCode -ne 0 -and $allFeatures.Output -match 'cannot enable LLVM') 'Rust-only mode did not reject --all-features clearly.'
    $records = @(Get-Content -LiteralPath $capturePath)
    Assert-True ($records.Count -eq 3) 'An incompatible Rust-only feature request reached Cargo.'

    $missingCargo = Join-Path $toolchainBin 'cargo.exe'
    $savedCargo = Join-Path $toolchainBin 'cargo.exe.saved'
    Move-Item -LiteralPath $missingCargo -Destination $savedCargo
    try {
        $missing = Invoke-LauncherProcess @('-RustOnly', 'check')
        Assert-True ($missing.ExitCode -ne 0 -and $missing.Output -match 'Required local toolchain file is unavailable:' -and $missing.Output -match 'cargo\.exe') 'A missing pinned Cargo executable did not produce a clear failure.'
    }
    finally {
        Move-Item -LiteralPath $savedCargo -Destination $missingCargo
    }

    $missingRustc = Join-Path $toolchainBin 'rustc.exe'
    $savedRustc = Join-Path $toolchainBin 'rustc.exe.saved'
    Move-Item -LiteralPath $missingRustc -Destination $savedRustc
    try {
        $missing = Invoke-LauncherProcess @('-RustOnly', 'check')
        Assert-True ($missing.ExitCode -ne 0 -and $missing.Output -match 'Required local toolchain file is unavailable:' -and $missing.Output -match 'rustc\.exe') 'A missing pinned rustc executable did not produce a clear failure.'
    }
    finally {
        Move-Item -LiteralPath $savedRustc -Destination $missingRustc
    }

    $native = Invoke-LauncherProcess @('check', '--locked', '--offline')
    $missingLlvm = $native.Output -match 'Required local LLVM 22\.1\.8 directory is unavailable'
    $missingSdk = $native.Output -match 'Required local toolchain file is unavailable:' -and $native.Output -match 'kernel32\.lib'
    Assert-True ($native.ExitCode -ne 0 -and ($missingLlvm -or $missingSdk)) 'Default native mode did not refuse missing LLVM or SDK prerequisites.'
    $records = @(Get-Content -LiteralPath $capturePath)
    Assert-True ($records.Count -eq 3) 'Default native mode reached Cargo without required LLVM/SDK prerequisites.'
}
finally {
    foreach ($name in $environmentNames) {
        [Environment]::SetEnvironmentVariable($name, $originalEnvironment[$name], 'Process')
    }
}

Write-Output 'PASS: explicit Rust-only selection, LLVM/SDK bypass and native refusal, exact argument and -- forwarding, Unicode/spaced paths, process environment restoration, nonzero exit status, missing Rust/Cargo handling, offline policy, and explicit-only fetch.'
