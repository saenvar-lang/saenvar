param(
    [Parameter(Mandatory = $true)]
    [string] $ArchivePath
)

$ErrorActionPreference = 'Stop'
$expectedHash = 'd96c2cc1736f4eb7fa43cb9bbdf56d93551a9ae0a9aadb9c99c3c3b2b712a234'
$archiveName = 'clang+llvm-22.1.8-x86_64-pc-windows-msvc.tar.xz'
$distributionName = 'clang+llvm-22.1.8-x86_64-pc-windows-msvc'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$archive = (Resolve-Path -LiteralPath $ArchivePath -ErrorAction Stop).Path
if ([IO.Path]::GetFileName($archive) -cne $archiveName) {
    throw "Expected the pinned archive filename $archiveName."
}
if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant() -cne $expectedHash) {
    throw 'LLVM archive SHA-256 mismatch; refusing to extract it.'
}

$llvmParent = Join-Path $repoRoot '.toolchains/llvm'
$versionParent = Join-Path $llvmParent '22.1.8'
$destination = Join-Path $versionParent $distributionName
if (Test-Path -LiteralPath $destination) {
    throw 'The canonical LLVM destination already exists; refusing to overwrite local toolchain files.'
}

$stage = Join-Path $llvmParent ('.staging-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $stage -Force | Out-Null
try {
    $tar = Get-Command tar.exe -ErrorAction Stop
    & $tar.Source -xf $archive -C $stage
    if ($LASTEXITCODE -ne 0) {
        throw "Archive extraction failed with exit code $LASTEXITCODE."
    }

    $stagedDistribution = Join-Path $stage $distributionName
    $llvmConfig = Join-Path $stagedDistribution 'bin/llvm-config.exe'
    $llvmDll = Join-Path $stagedDistribution 'bin/LLVM-C.dll'
    $llvmImport = Join-Path $stagedDistribution 'lib/LLVM-C.lib'
    foreach ($required in @($llvmConfig, $llvmDll, $llvmImport)) {
        if (-not (Test-Path -LiteralPath $required -PathType Leaf)) {
            throw "Extracted LLVM distribution is incomplete: $required"
        }
    }
    $versionOutput = & $llvmConfig --version
    if ($LASTEXITCODE -ne 0 -or (($versionOutput | Out-String).Trim() -cne '22.1.8')) {
        throw 'Extracted llvm-config did not identify LLVM 22.1.8.'
    }

    New-Item -ItemType Directory -Path $versionParent -Force | Out-Null
    Move-Item -LiteralPath $stagedDistribution -Destination $destination
    Write-Output 'Verified LLVM 22.1.8 distribution is ready under the repository-local .toolchains directory.'
}
finally {
    if (Test-Path -LiteralPath $stage) {
        Remove-Item -LiteralPath $stage -Recurse -Force
    }
}
