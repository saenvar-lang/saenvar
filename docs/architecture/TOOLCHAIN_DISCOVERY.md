# Toolchain Discovery

## Local launcher

`tools/saenvar-env.ps1` is a process-local launcher. Its default native mode checks pinned Rust/Cargo 1.100.1, LLVM 22.1.8, and Windows SDK 10.0.26100.0 `kernel32.lib`, then temporarily configures the Rust, LLVM, and SDK environment and adds LLVM to the process-local PATH. Put `-RustOnly` first after the script path to validate Rust/Cargo without inspecting LLVM or the SDK; this mode uses `target/saenvar-feature-off` unless `CARGO_TARGET_DIR` is already set. Rustup and Cargo homes default under ignored `.toolchains`; `SAENVAR_RUSTUP_HOME` and `SAENVAR_CARGO_HOME` can point to alternative local locations. Both modes restore launcher-managed process values in `finally`, preserve Cargo's exit status, and do not change global/user settings; an explicitly requested Cargo fetch can update the selected cache.

The driver derives absolute LLVM tool paths from the configured prefix, canonicalizes them, checks reported versions, and checks the backend's loaded DLL path. The SDK root/version are explicit and the expected import library must exist at the selected path. No fallback search is performed. Both modes respect Cargo's effective offline policy and neither runs `fetch` implicitly. Examples:

```powershell
.\tools\saenvar-env.ps1 -RustOnly check --workspace --all-targets --locked --offline
.\tools\saenvar-env.ps1 -RustOnly clippy --workspace --all-targets --locked --offline '--' -D warnings
.\tools\saenvar-env.ps1 run --package saenvar-driver --features llvm '--' build examples/first_program.saen -O2 -o target/first_program.exe
```

Quote Cargo's `--` separator in PowerShell script calls. The separator is parsed by PowerShell before the script runs and a bare token can be consumed. `tools/tests/saenvar-env.tests.ps1` covers explicit mode selection, quoted separator forwarding, arguments and paths with spaces and Unicode, process environment restoration, offline policy, explicit-only fetch, and exit-code propagation.

For an installed feature-on `saenvarc.exe`, `LLVM-C.dll` must remain available from the exact selected distribution at process startup. A feature-off compiler can perform `check` without LLVM and rejects `build --emit obj|exe` with `SAEN-DRV-003`.

## Build-time and program-time dependencies

The compiler's feature-on build has LLVM/`llvm-sys` dependencies and dynamically loads LLVM-C.dll. The generated standalone PE imports `kernel32.dll` APIs only; it does not import `LLVM-C.dll`, a CRT, or the test harness. Its target is hosted Windows and still depends on the Windows loader and selected OS APIs.

## Reproduction limits

The exact local toolchain is recorded for this phase. LLVM, the Windows SDK, their redistributable terms, CI installation, and another-machine provisioning require separate publication review. A pinned path and version do not establish a redistributable installer or cross-machine byte-for-byte reproduction.
