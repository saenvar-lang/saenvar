# Quick Start

Saenvar is a Windows x86-64 Pre-Alpha compiler. This guide assumes a Windows host with PowerShell and the MSVC Windows SDK. It has not been validated on a second physical machine.

## 1. Get the source

The public source repository is `saenvar-lang/saenvar`. Clone its `main` branch:

```powershell
git clone https://github.com/saenvar-lang/saenvar.git
Set-Location saenvar
```

Its sanitized publication history begins with a new root commit and is separate from the original local development history.

## 2. Prepare the toolchain

Provision the pinned Rust/Cargo 1.100.1 toolchain using the procedures in the [toolchain reproduction guide](architecture/TOOLCHAIN_REPRODUCTION_GUIDE.md). Feature-off source checking needs Rust/Cargo only. Native generation additionally needs the Windows SDK 10.0.26100.0 and LLVM 22.1.8 from its official release; `tools/provision-llvm.ps1` checks the recorded SHA-256 before extracting LLVM.

The repository does not install toolchains or populate the Cargo cache automatically. A first `cargo fetch --locked` may be needed for a new `CARGO_HOME` or when the selected cache lacks metadata or packages required by the current lockfile, target, and commands. Run it with the pinned Cargo executable and intended `CARGO_HOME` only when registry access is available. It may fetch packages used only by the LLVM feature; fetching does not enable LLVM. A sufficiently populated existing cache can be reused.

`CARGO_NET_OFFLINE=true` or Cargo's `net.offline` configuration prevents Cargo from contacting a registry. Do not change a proxy or network policy to force a fetch. If registry access is unavailable, cache preparation is blocked and the offline commands below require a cache that is already sufficient.

The convenience launcher validates Rust, LLVM, and the Windows SDK for every Cargo invocation, including `fetch`. For Rust-only feature-off source checking without LLVM or the SDK, use the direct Cargo setup and optional cache-preparation block below.
## 3. Build and check the compiler

From the repository root:

```powershell
.\tools\saenvar-env.ps1 check --workspace --all-targets --locked --offline
.\tools\saenvar-env.ps1 build --workspace --release --locked --offline
.\tools\saenvar-env.ps1 build --package saenvar-driver --release --features llvm --locked --offline
.\tools\saenvar-env.ps1 run --package saenvar-driver --features llvm --locked --offline '--' --version
```

The expected version output is `saenvarc 0.1.0-prealpha.1`. Run the version command through the local launcher so its process-local LLVM path is available. An LLVM-enabled `saenvarc` requires the matching `LLVM-C.dll` at process startup, including for source-check commands. The launcher currently validates the full LLVM and Windows SDK selection for every Cargo invocation; use the Rust-only commands below when you need a feature-off compiler without LLVM.

### Source checking without LLVM

After provisioning the project-local Rust toolchain, configure the Rust-only environment in the current PowerShell process:

```powershell
$repo = (Get-Location).Path
$env:RUSTUP_HOME = Join-Path $repo '.toolchains/rustup'
$env:CARGO_HOME = Join-Path $repo '.toolchains/cargo'
$rustBin = Join-Path $env:RUSTUP_HOME 'toolchains/1.100.1-x86_64-pc-windows-msvc/bin'
$env:RUSTC = Join-Path $rustBin 'rustc.exe'
$env:RUSTDOC = Join-Path $rustBin 'rustdoc.exe'
$env:CARGO_TARGET_DIR = Join-Path $repo 'target/saenvar-feature-off'
$cargo = Join-Path $rustBin 'cargo.exe'
```

The variables above are process-local. This path does not set `LLVM_SYS_221_PREFIX` and does not require the LLVM distribution or Windows SDK.

#### Prepare the Cargo cache when needed

Run this separate block only for a new or insufficient Cargo cache, while registry access is permitted by the current environment:

```powershell
& $cargo fetch --locked
if ($LASTEXITCODE -ne 0) { throw "Cargo fetch failed: $LASTEXITCODE" }
```

If `CARGO_NET_OFFLINE=true` or Cargo's `net.offline` setting is active, this fetch will remain offline and may fail when registry metadata is missing. Do not unset or override network restrictions to force access. If the cache is already sufficient for the current lockfile, target, and commands, skip this block.

#### Build and check offline

After the fetch succeeds, or after confirming that the existing cache is sufficient, use the independent offline block:

```powershell
& $cargo check --workspace --all-targets --locked --offline
if ($LASTEXITCODE -ne 0) { throw "Cargo check failed: $LASTEXITCODE" }
& $cargo build --package saenvar-driver --release --locked --offline
if ($LASTEXITCODE -ne 0) { throw "Cargo build failed: $LASTEXITCODE" }
& (Join-Path $env:CARGO_TARGET_DIR 'release/saenvarc.exe') check examples/first_program.saen
if ($LASTEXITCODE -ne 0) { throw "saenvarc check failed: $LASTEXITCODE" }
```

The default feature-off workspace has no active external packages, but Cargo may still need registry metadata to resolve optional entries in `Cargo.lock`. An offline build with an empty cache can therefore fail before compilation. A successful fetch covers the lockfile and configuration used at that time; lockfile, target, or command changes may require additional cache preparation.

For command-specific usage, run `saenvarc check --help` or `saenvarc build --help` (`-h` is also accepted immediately after either subcommand). The check help is available in a feature-off compiler; build help describes the LLVM prerequisite but does not itself load the backend.

## 4. Compile and run the first program

The source is:

```rust
fn main() -> i32 {
    return 42;
}
```

The checked-in `examples/first_program.saen` adds two compile-time constants and returns the same value:

```saen
const BASE: i32 = 20;
const TOTAL: i32 = BASE + 22;

fn main() -> i32 {
    return TOTAL;
}
```

Compile and run it:

```powershell
.\tools\saenvar-env.ps1 run --package saenvar-driver --features llvm --locked --offline '--' build examples/first_program.saen -O2 -o target/first_program.exe
.\target\first_program.exe
$LASTEXITCODE
```

The program's expected process status is `42`. Saenvar has no standard library for printing text; this example communicates through its `i32` process result. The driver does not run the executable as part of compilation.

## 5. Run tests

```powershell
.\tools\saenvar-env.ps1 test --workspace --all-targets --locked --offline
.\tools\saenvar-env.ps1 test --workspace --all-targets --release --locked --offline
.\tools\saenvar-env.ps1 test --workspace --all-targets --locked --offline --features saenvar-driver/llvm
.\tools\saenvar-env.ps1 test --workspace --all-targets --release --locked --offline --features saenvar-driver/llvm
```

The explicit Phase 1.5 native harness command is:

```powershell
.\tools\saenvar-env.ps1 test -p saenvar-backend-llvm --features llvm --test native_harness '--' --ignored --nocapture
```

In PowerShell, quote the separator token as `'--'` when forwarding arguments through the launcher. A bare `--` is parsed by PowerShell and may not be passed to the script. The launcher regression tests can be run with `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/tests/saenvar-env.tests.ps1`.

## Limitations

The target is hosted `x86_64-pc-windows-msvc` only. The ABI, CLI, Core IR printer, and generated executable convention are experimental. No standard library, package manager, other target, portable ABI, freestanding mode, or production runtime is provided.
