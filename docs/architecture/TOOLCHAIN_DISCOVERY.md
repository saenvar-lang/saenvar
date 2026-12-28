# Toolchain Discovery

## Local launcher

`tools/saenvar-env.ps1` is a process-local launcher. It checks the pinned Rust/Cargo 1.100.1 toolchain, LLVM 22.1.8 directory, and Windows SDK 10.0.26100.0 `kernel32.lib`, then temporarily sets `RUSTUP_HOME`, `CARGO_HOME`, `RUSTC`, `RUSTDOC`, `LLVM_SYS_221_PREFIX`, `SAENVAR_WINDOWS_SDK_ROOT`, `SAENVAR_WINDOWS_SDK_VERSION`, and a process-local PATH prefix. Rustup and Cargo homes default under ignored `.toolchains`; `SAENVAR_RUSTUP_HOME` and `SAENVAR_CARGO_HOME` can point to alternative local locations. It restores prior process values in `finally`, preserves Cargo's exit status, and does not write global/user settings or the registry.

The driver derives absolute LLVM tool paths from the configured prefix, canonicalizes them, checks reported versions, and checks the backend's loaded DLL path. The SDK root/version are explicit and the expected import library must exist at the selected path. No fallback search is performed. The script supports offline Cargo invocation, for example:

```powershell
.\tools\saenvar-env.ps1 check --workspace --all-targets --locked --offline
.\tools\saenvar-env.ps1 clippy --workspace --all-targets --locked --offline '--' -D warnings
.\tools\saenvar-env.ps1 run --package saenvar-driver --features llvm '--' build examples/first_program.saen -O2 -o target/first_program.exe
```

Quote Cargo's `--` separator in PowerShell script calls. The separator is parsed by PowerShell before the script runs and a bare token can be consumed. `tools/tests/saenvar-env.tests.ps1` covers quoted separator forwarding, features, arguments with spaces and Unicode, process environment restoration, and native exit-code propagation.

For an installed feature-on `saenvarc.exe`, `LLVM-C.dll` must remain available from the exact selected distribution at process startup. A feature-off compiler can perform `check` without LLVM and rejects `build --emit obj|exe` with `SAEN-DRV-003`.

## Build-time and program-time dependencies

The compiler's feature-on build has LLVM/`llvm-sys` dependencies and dynamically loads LLVM-C.dll. The generated standalone PE imports `kernel32.dll` APIs only; it does not import `LLVM-C.dll`, a CRT, or the test harness. Its target is hosted Windows and still depends on the Windows loader and selected OS APIs.

## Reproduction limits

The exact local toolchain is recorded for this phase. LLVM, the Windows SDK, their redistributable terms, CI installation, and another-machine provisioning require separate publication review. A pinned path and version do not establish a redistributable installer or cross-machine byte-for-byte reproduction.
