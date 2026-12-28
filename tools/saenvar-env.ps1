$CargoArgs = @($args)

$ErrorActionPreference = 'Stop'
# PowerShell 7 can promote native stderr progress to a terminating record. Cargo's exit code
# is the result; its diagnostic stream must still be passed through unchanged.
$PSNativeCommandUseErrorActionPreference = $false
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path

function Get-ConfiguredPath {
    param(
        [Parameter(Mandatory = $true)][string] $EnvironmentName,
        [Parameter(Mandatory = $true)][string] $DefaultPath
    )

    $configured = [Environment]::GetEnvironmentVariable($EnvironmentName, 'Process')
    if ([string]::IsNullOrWhiteSpace($configured)) {
        return $DefaultPath
    }
    return [IO.Path]::GetFullPath($configured)
}

function Get-NativeVersionLine {
    param(
        [Parameter(Mandatory = $true)][string] $Executable,
        [Parameter(Mandatory = $true)][string[]] $Arguments,
        [Parameter(Mandatory = $true)][string] $Label
    )

    $versionOutput = & $Executable @Arguments 2>&1
    $versionExitCode = $LASTEXITCODE
    $versionLine = ($versionOutput | Out-String).Trim()
    if ($versionExitCode -ne 0) {
        throw "$Label version query failed with exit code $versionExitCode."
    }
    return $versionLine
}

$rustupHome = Get-ConfiguredPath 'SAENVAR_RUSTUP_HOME' (Join-Path $repoRoot '.toolchains/rustup')
$cargoHome = Get-ConfiguredPath 'SAENVAR_CARGO_HOME' (Join-Path $repoRoot '.toolchains/cargo')
$toolchainRoot = Join-Path $repoRoot '.toolchains'
$toolchainEntry = Get-Item -LiteralPath $toolchainRoot -Force
if (($toolchainEntry.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
    $toolchainTarget = [string]$toolchainEntry.Target
    if (-not [IO.Path]::IsPathRooted($toolchainTarget)) {
        $toolchainTarget = Join-Path (Split-Path -Parent $toolchainRoot) $toolchainTarget
    }
    $toolchainRoot = [IO.Path]::GetFullPath($toolchainTarget)
}
$llvmCandidate = Join-Path $toolchainRoot 'llvm/22.1.8/clang+llvm-22.1.8-x86_64-pc-windows-msvc'
if (-not (Test-Path -LiteralPath $llvmCandidate -PathType Container)) {
    throw 'Required local LLVM 22.1.8 directory is unavailable.'
}
# Canonicalize junctions before adding LLVM to PATH. The backend compares the loaded
# DLL identity with llvm-sys's canonical prefix, so both must use the same path.
$llvmRoot = (Resolve-Path -LiteralPath $llvmCandidate).Path
$sdkRoot = Get-ConfiguredPath 'SAENVAR_WINDOWS_SDK_ROOT' (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits/10')
$sdkVersion = [Environment]::GetEnvironmentVariable('SAENVAR_WINDOWS_SDK_VERSION', 'Process')
if ([string]::IsNullOrWhiteSpace($sdkVersion)) {
    $sdkVersion = '10.0.26100.0'
}

$rustToolchainRoot = Join-Path $rustupHome 'toolchains/1.100.1-x86_64-pc-windows-msvc'
$rustBin = Join-Path $rustToolchainRoot 'bin'
$cargo = Join-Path $rustBin 'cargo.exe'
$rustc = Join-Path $rustBin 'rustc.exe'
$rustdoc = Join-Path $rustBin 'rustdoc.exe'
$llvmConfig = Join-Path $llvmRoot 'bin/llvm-config.exe'
$lldLink = Join-Path $llvmRoot 'bin/lld-link.exe'
$sdkKernel32 = Join-Path $sdkRoot "Lib/$sdkVersion/um/x64/kernel32.lib"

foreach ($required in @($cargo, $rustc, $rustdoc, $llvmConfig, $lldLink, $sdkKernel32)) {
    if (-not (Test-Path -LiteralPath $required -PathType Leaf)) {
        throw "Required local toolchain file is unavailable: $required"
    }
}

$rustVersion = Get-NativeVersionLine $rustc @('--version') 'rustc'
$cargoVersion = Get-NativeVersionLine $cargo @('--version') 'cargo'
$llvmVersion = Get-NativeVersionLine $llvmConfig @('--version') 'LLVM'
if ($rustVersion -notmatch '^rustc 1\.100\.1(?:\s|$)') {
    throw 'Configured rustc is not the pinned Rust 1.100.1 toolchain.'
}
if ($cargoVersion -notmatch '^cargo 1\.100\.1(?:\s|$)') {
    throw 'Configured Cargo is not the pinned Cargo 1.100.1 toolchain.'
}
if ($llvmVersion -ne '22.1.8') {
    throw 'Configured LLVM is not the pinned LLVM 22.1.8 distribution.'
}

$oldEnvironment = @{}
foreach ($name in @('RUSTUP_HOME', 'CARGO_HOME', 'RUSTC', 'RUSTDOC', 'LLVM_SYS_221_PREFIX', 'SAENVAR_WINDOWS_SDK_ROOT', 'SAENVAR_WINDOWS_SDK_VERSION', 'PATH')) {
    $oldEnvironment[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
}

$cargoExitCode = 2
try {
    $env:RUSTUP_HOME = $rustupHome
    $env:CARGO_HOME = $cargoHome
    $env:RUSTC = $rustc
    $env:RUSTDOC = $rustdoc
    $env:LLVM_SYS_221_PREFIX = $llvmRoot
    $env:SAENVAR_WINDOWS_SDK_ROOT = $sdkRoot
    $env:SAENVAR_WINDOWS_SDK_VERSION = $sdkVersion
    $env:PATH = (Join-Path $llvmRoot 'bin') + ';' + $oldEnvironment['PATH']

    if (-not $CargoArgs -or $CargoArgs.Count -eq 0) {
        Write-Output 'Usage: .\tools\saenvar-env.ps1 <cargo arguments>'
        $cargoExitCode = 2
    }
    else {
        $savedErrorActionPreference = $ErrorActionPreference
        try {
            $ErrorActionPreference = 'Continue'
            & $cargo @CargoArgs
            $cargoExitCode = $LASTEXITCODE
        }
        catch {
            [Console]::Error.WriteLine($_.Exception.Message)
            $cargoExitCode = 1
        }
        finally {
            $ErrorActionPreference = $savedErrorActionPreference
        }
    }
}
finally {
    foreach ($name in $oldEnvironment.Keys) {
        [Environment]::SetEnvironmentVariable($name, $oldEnvironment[$name], 'Process')
    }
}

# Preserve the native status for both `& script.ps1 ...` and `powershell -File script.ps1 ...`.
$global:LASTEXITCODE = $cargoExitCode
$processArguments = [Environment]::GetCommandLineArgs()
$fileArgumentIndex = [Array]::IndexOf($processArguments, '-File')
$isDirectFileLaunch = $false
if ($fileArgumentIndex -ge 0 -and $fileArgumentIndex + 1 -lt $processArguments.Length) {
    try {
        $invokedFile = [IO.Path]::GetFullPath($processArguments[$fileArgumentIndex + 1])
        $thisFile = [IO.Path]::GetFullPath($PSCommandPath)
        $isDirectFileLaunch = $invokedFile.Equals($thisFile, [StringComparison]::OrdinalIgnoreCase)
    }
    catch {
        $isDirectFileLaunch = $false
    }
}
if ($isDirectFileLaunch) {
    exit $cargoExitCode
}
return $cargoExitCode
