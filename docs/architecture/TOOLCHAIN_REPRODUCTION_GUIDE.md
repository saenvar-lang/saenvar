# Toolchain Reproduction Guide

## Supported development configuration

The only validated native configuration is Windows x86-64 with:

| Component | Required selection |
|---|---|
| Rust and Cargo | 1.100.1, MSVC host |
| Rust target | `x86_64-pc-windows-msvc` |
| LLVM distribution | 22.1.8, Windows x86-64 MSVC archive |
| LLVM C binding | `llvm-sys` 221.1.3, lockfile pinned |
| Windows SDK | 10.0.26100.0, `kernel32.lib` present |
| Linker | LLVM `lld-link` 22.1.8 |

This pins versions and a tested development arrangement. It does not establish support for all Windows releases or another physical machine.

## Local, project-scoped directories

The compiler backend requires the LLVM distribution at the repository-relative path `.toolchains/llvm/22.1.8/clang+llvm-22.1.8-x86_64-pc-windows-msvc`. Keep toolchains, Cargo caches, and generated output under ignored local directories. The launcher derives the repository root from its own script location; it contains no user profile or OneDrive path.

Rustup and Cargo homes default to `.toolchains/rustup` and `.toolchains/cargo`. They can be redirected for the current process with `SAENVAR_RUSTUP_HOME` and `SAENVAR_CARGO_HOME`. Default native mode validates exact `rustc`, Cargo, and LLVM versions and checks that the selected SDK import library exists. It resolves a `.toolchains` junction before adding LLVM to the process-local `PATH`, keeping the loaded DLL path consistent with the backend's canonical-prefix check. The backend independently rejects an LLVM prefix outside its repository-relative approved path. Rust-only mode validates pinned `rustc` and Cargo and does not configure LLVM, the SDK, or `PATH`.

The launcher defaults to strict native mode and performs full Rust, LLVM, and SDK validation before every Cargo command, including `fetch`. Add the first-argument switch `-RustOnly` for feature-off commands that require only the pinned Rust/Cargo toolchain. Rust-only mode uses `.toolchains/rustup` and `.toolchains/cargo` by default, and writes Cargo build output under `target/saenvar-feature-off`; `SAENVAR_RUSTUP_HOME`, `SAENVAR_CARGO_HOME`, and process-level `CARGO_TARGET_DIR` can select alternate paths. The mode does not inspect or set LLVM or SDK paths and rejects explicit LLVM feature selection.

## Provision Rust

The Phase 0.5 environment recorded rustup-init 1.29.4, with SHA-256 `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`. Its official archive URL is `https://static.rust-lang.org/rustup/archive/1.29.4/x86_64-pc-windows-msvc/rustup-init.exe`. The prepared `tools/provision-rust.ps1` requires a locally obtained installer, verifies this hash before execution, selects repository-local Rustup/Cargo homes, and requests Rust/Cargo 1.100.1 with rustfmt, Clippy, and the MSVC target.

The script has not been run in this readiness phase. Future setup requires network access for Rust toolchain components unless a previously verified cache is available. After provisioning, `rustc --version` and `cargo --version` must report 1.100.1 through the launcher before builds are accepted.

## Provision LLVM

The selected official LLVM archive is `clang+llvm-22.1.8-x86_64-pc-windows-msvc.tar.xz`. Its Phase 0.5 verified SHA-256 is `d96c2cc1736f4eb7fa43cb9bbdf56d93551a9ae0a9aadb9c99c3c3b2b712a234` (862,053,924 bytes). The official release asset is available from the [LLVM 22.1.8 release](https://github.com/llvm/llvm-project/releases/tag/llvmorg-22.1.8).

Obtain the archive through an approved channel, then run the prepared verifier/extractor with its local path:

```powershell
$archive = Join-Path $env:TEMP 'clang+llvm-22.1.8-x86_64-pc-windows-msvc.tar.xz'
powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/provision-llvm.ps1 -ArchivePath $archive
```

The script refuses a mismatched hash and an existing destination, stages extraction under ignored `.toolchains`, and checks `llvm-config --version` before moving the directory into its canonical location. The archive is not redistributed by this repository. The LLVM distribution has its own `Apache-2.0 WITH LLVM-exception` terms; those terms do not select Saenvar's license.

## Windows SDK

Install the Windows SDK through Microsoft's supported Visual Studio/Build Tools installation channel. Select version 10.0.26100.0 and verify that `Lib/10.0.26100.0/um/x64/kernel32.lib` exists. The SDK installer and SDK contents are not included or redistributed here. The Windows runner image may change; CI fails closed if its expected SDK path is absent. This guide does not claim a separately verified SDK installer hash.

## Cargo dependencies and offline build

With the pinned Rust/Cargo toolchain configured, run `tools/saenvar-env.ps1 -RustOnly fetch --locked` only during initial cache preparation when registry access is available and the selected cache needs packages or registry metadata. Cargo verifies registry packages against the checksums in `Cargo.lock`; this can fetch packages used only by the LLVM feature without enabling that feature. The default feature-off workspace has no active external Cargo dependencies, but Cargo may still need registry metadata to resolve optional lockfile entries in a fresh `CARGO_HOME`. `CARGO_NET_OFFLINE=true` or Cargo `net.offline` configuration prevents registry access; do not change proxy or network policy to force a fetch. `check`, `build`, and `test` do not run fetch implicitly. Use an already sufficient cache or an environment where registry access is authorized. Then use Rust-only mode with `--locked --offline` for feature-off validation. A cache may need refreshing after lockfile, target, or command changes. LLVM-enabled builds use the nine packages listed in [`PHASE_1_5_DEPENDENCY_INVENTORY.csv`](../reports/PHASE_1_5_DEPENDENCY_INVENTORY.csv).

Example validation commands:

```powershell
.\tools\saenvar-env.ps1 -RustOnly check --workspace --all-targets --locked --offline
.\tools\saenvar-env.ps1 -RustOnly test --workspace --all-targets --locked --offline
.\tools\saenvar-env.ps1 -RustOnly test --workspace --all-targets --release --locked --offline
.\tools\saenvar-env.ps1 -RustOnly clippy --workspace --all-targets --locked --offline '--' -D warnings
.\tools\saenvar-env.ps1 -RustOnly build --workspace --release --locked --offline
.\tools\saenvar-env.ps1 tree --workspace --locked --offline --features saenvar-driver/llvm
```

When calling a Cargo command that takes arguments after its own `--`, quote that token as `'--'` in PowerShell. PowerShell parses a bare token before passing arguments to the script. Put `-RustOnly` immediately after the script path when selecting that mode. The launcher regression script covers mode selection, the separator, spaces, Unicode, process environment restoration, offline policy, and child exit status. Feature-on commands and the native harness use the default strict native mode.

## Build-time versus generated-program dependencies

The feature-on compiler loads the selected LLVM-C.dll and needs the matching LLVM toolchain. Generated standalone executables do not import LLVM-C.dll. The tested Saenvar executable imports `kernel32.dll`; it remains a hosted Windows program and depends on the Windows loader and the Windows API used by the startup adapter.

## Integrity and reproduction limits

The LLVM archive hash and rustup-init hash above were recorded in Phase 0.5 evidence. A local version check alone is not an artifact identity check; the LLVM backend additionally validates the canonical distribution and loaded DLL identity. Rust components and the SDK are not re-downloaded in this phase. Fresh-checkout tests on this machine share the existing system SDK and local toolchain/cache and are not evidence from a second physical machine.
