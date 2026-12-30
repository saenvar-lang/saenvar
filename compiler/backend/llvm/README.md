# saenvar-backend-llvm

Optional LLVM 22.1.8 backend for verified Saenvar Core IR. Enable the `llvm` feature with the project-local `LLVM_SYS_221_PREFIX` pointing to the pinned distribution. The backend targets only `x86_64-pc-windows-msvc` COFF. Its call/status convention is private and has no compatibility guarantee.

## Checked runtime arithmetic regression

`tests/phase18_5_checked_add_runtime.rs` is a supplemental native regression probe. It emits `fn add_one(x: i8) -> i8 { return x + 1; }` as verified `x86_64-pc-windows-msvc` code, then invokes it from a separately compiled caller with runtime inputs `126` and `127`. It checks normal result `127`, the private backend failure status for overflow, and that the result-out slot remains unchanged on failure. That slot and status are test details, not a public Saenvar ABI. This probe does not change conformance status.

The crate-level `cfg` enables this probe's test items only with the `llvm` feature on a Windows x86-64 host. It uses the project-local Rust/Cargo 1.100.1 launcher, LLVM/`llvm-sys` 22.1.8/221.1.3, LLVM `clang-cl` and `lld-link`, and Windows SDK 10.0.26100.0. The launcher supplies `LLVM_SYS_221_PREFIX` and the SDK paths. Outputs go under ignored `target/phase18_5/` in an atomically reserved directory whose name includes a process ID, timestamp, and collision suffix. Existing evidence is never overwritten.

The subprocess helper drains stdout and stderr concurrently, retains at most 1 MiB per stream, and continues draining excess output. Regression checks write more than 1 MiB to each pipe, verify the capture cap, preserve a nonzero child's diagnostic, and check timeout cleanup. Timeout handling kills and waits for the direct child process; standard-library process control does not provide a process-tree kill guarantee. The probe invokes `clang-cl`, `lld-link`, and its test executable directly.

Run the runtime probe with LLVM enabled:

```powershell
& .\tools\saenvar-env.ps1 test -p saenvar-backend-llvm --features llvm --test phase18_5_checked_add_runtime --locked --offline '--' --nocapture
```

The test also runs as part of the LLVM-enabled workspace `--all-targets` test commands. With the feature disabled, the crate-level `cfg` excludes this test and Cargo does not activate the optional `llvm-sys` dependency. The convenience `saenvar-env.ps1` launcher validates LLVM unconditionally; an LLVM-free Cargo configuration should invoke the pinned local Cargo binary directly with the local Rust environment, without setting `LLVM_SYS_221_PREFIX`. The separate constant-overflow regression remains in `saenvar-types` and can run in that LLVM-free configuration:

```powershell
$repo = (Get-Location).Path
$env:RUSTUP_HOME = Join-Path $repo '.toolchains\rustup'
$env:CARGO_HOME = Join-Path $repo '.toolchains\cargo'
$rustBin = Join-Path $env:RUSTUP_HOME 'toolchains\1.100.1-x86_64-pc-windows-msvc\bin'
$env:RUSTC = Join-Path $rustBin 'rustc.exe'
$env:RUSTDOC = Join-Path $rustBin 'rustdoc.exe'
& (Join-Path $rustBin 'cargo.exe') test -p saenvar-types --test constant_tests --locked --offline
```

The backend request uses optimization level `O0` for this probe. This is a code-generation setting, not an execution profile, and the probe does not compare optimization settings or configurations.
