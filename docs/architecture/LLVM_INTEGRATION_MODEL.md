# LLVM Integration Model

## Pinned local toolchain

The optional backend is validated with LLVM 22.1.8 from the Phase 0.5 isolated distribution at `.toolchains/llvm/22.1.8/clang+llvm-22.1.8-x86_64-pc-windows-msvc`. The Rust binding is exactly `llvm-sys = 221.1.3`, with `strict-versioning` and `no-llvm-linking`. Cargo is run offline and with the project-local `LLVM_SYS_221_PREFIX` environment variable.

The crate build script canonicalizes the requested prefix and requires it to equal the project-local approved path. It runs that prefix's `llvm-config --version`, requires `22.1.8`, and checks `LLVM-C.lib`, `LLVM-C.dll`, and `include/llvm-c/Core.h`. It then links the selected import library explicitly. It neither downloads LLVM nor searches another installation.

At runtime, the adapter checks `LLVMGetVersion` and obtains the loaded module path through the Windows module API. The canonical loaded path must equal the selected local `LLVM-C.dll`; loading another copy is an error. The loader is not configured through persistent PATH, registry, or system settings. The local bin directory is supplied only in the test/build process environment.

The isolated distribution archive is recorded in the Phase 0.5 manifest (SHA-256 `d96c2cc1736f4eb7fa43cb9bbdf56d93551a9ae0a9aadb9c99c3c3b2b712a234`). At this checkout, `LLVM-C.lib` has SHA-256 `8ca886fd2f0530bf9138d66947b7116382186778307cf220d52c0889d9da2b23`; `LLVM-C.dll` has SHA-256 `33d7f6e569dbcf119d3789a5662b6ba43a6f88f4f0c6df3a95ea27c668118356`. The manifest and the dependency inventory record the exact local sources and package checksums.

## LLVM C API use

The adapter uses `llvm-sys` declarations and the LLVM C API directly. No C++ binding, `llvm-config` link output, embedded Rust LLVM, or silent fallback is used. `llvm-sys` linking is suppressed and `build.rs` links only the approved `LLVM-C.lib`.

The `llvm` feature is opt-in. Default workspace builds, tests, and frontend/IR use remain independent of LLVM. Feature-enabled validation is also required; feature-off success alone is insufficient.

## External Rust packages

The complete pinned external package list, declared license metadata, and Cargo registry checksums are in [PHASE_1_5_DEPENDENCY_INVENTORY.csv](../reports/PHASE_1_5_DEPENDENCY_INVENTORY.csv). Only `llvm-sys` is a direct optional dependency; its eight support packages are transitive. No package is redistributed by this repository. Cargo.lock records exact versions and registry checksums.

## Optimization and object emission

O0 uses LLVM's no-optimization target-machine level. O2 requests LLVM's `default<O2>` pass pipeline, enables verify-each, and verifies the completed module again before object emission. The target machine uses the generic CPU and an empty feature string; host CPU features are not inherited.

Textual LLVM IR is selected test evidence, not a stable Saenvar serialization. Object emission uses the target machine's COFF writer. Temporary output is published only after successful completion.
