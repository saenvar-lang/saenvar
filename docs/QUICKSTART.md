# Quick Start

Saenvar is a Windows x86-64 Pre-Alpha compiler. This guide assumes a Windows host with PowerShell and the MSVC Windows SDK. It has not been validated on a second physical machine.

## 1. Get the source

Obtain source from the GitHub repository `saenvar-lang/saenvar`, subject to its current visibility and access settings. Its sanitized publication history begins with a new root commit and is separate from the original local development history.

## 2. Prepare the toolchain

Install the pinned Rust/Cargo 1.100.1 toolchain and the Windows SDK 10.0.26100.0 using the procedures in the [toolchain reproduction guide](architecture/TOOLCHAIN_REPRODUCTION_GUIDE.md). Obtain LLVM 22.1.8 from its official release and pass the archive through `tools/provision-llvm.ps1`, which checks the recorded SHA-256 before extracting it.

The repository does not install toolchains or download Cargo dependencies automatically. Once the local prerequisites are provisioned, fetch the exact lockfile dependency set with `cargo fetch --locked`; subsequent validation commands can run offline. The LLVM-enabled build has nine external packages in its Cargo graph; the default feature-off workspace has none.

## 3. Build and check the compiler

From the repository root:

```powershell
.\tools\saenvar-env.ps1 check --workspace --all-targets --locked --offline
.\tools\saenvar-env.ps1 build --workspace --release --locked --offline
.\tools\saenvar-env.ps1 build --package saenvar-driver --release --features llvm --locked --offline
.\target\release\saenvarc.exe --version
```

The expected version output is `saenvarc 0.1.0-prealpha.1`. An LLVM-enabled `saenvarc` requires the matching `LLVM-C.dll` at process startup, including for source-check commands. A feature-off binary can check source but cannot emit native output.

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
.\tools\saenvar-env.ps1 run --package saenvar-driver --features llvm '--' build examples/first_program.saen -O2 -o target/first_program.exe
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
