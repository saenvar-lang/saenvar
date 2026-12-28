# Phase 1.6 Implementation Plan

## Baseline and prerequisites

Baseline HEAD is `e3d77da3d9f754542b8c33e30852ec6d63766b19` on `master`, with 351 tracked files, a clean worktree, no remote, and 16 pre-existing dangling Git blobs. The 60 Phase 0.5 manifest records match size and SHA-256. The baseline inventory is `docs/reports/PHASE_1_6_BASELINE_INVENTORY.csv` (409 unique paths: 351 tracked paths plus 60 manifest paths, with two overlaps). The initial `saenvar-backend-llvm` harness re-run passes in its ignored per-process output directory; its historical CSV side effect was restored byte-for-byte from HEAD.

The prior Rust suite passes with LLVM disabled (165 tests in debug and release), with LLVM enabled (172 passed and one ignored in debug and release), and the explicitly invoked ignored native harness (one test passed, covering its O0/O2 native and repeatability rows). Rust/Cargo 1.100.1, LLVM 22.1.8, `llvm-sys` 221.1.3, `lld-link` 22.1.8, and Windows SDK 10.0.26100.0 are already present locally. No installation or global environment change is planned.

## Crate and dependency layout

Add one `saenvar-driver` crate at `compiler/driver`, with library and `saenvarc` binary targets. The default feature set is empty. The crate depends on the existing lexer, parser, semantic analyzer, type checker, Core IR, generic code-generation contract, and optional LLVM backend. The `llvm` feature enables only the existing `saenvar-backend-llvm/llvm` path. No new external package is needed.

The dependency direction is orchestration toward existing stage APIs. The driver owns CLI parsing, diagnostic rendering, entry-point policy, toolchain resolution, temporary artifact lifecycle, linker invocation, and publication. It does not duplicate frontend, semantic, type-checking, Core IR lowering, verification, or LLVM operation lowering.

## Pipeline and validity boundaries

1. Parse CLI arguments and reject unknown, conflicting, missing, or malformed options before opening outputs.
2. Read a bounded source through `Source::from_file` and preserve the source name/identity.
3. Run `tokenize`, `parse`, `analyze`, and `check_types` in order; each failed or incomplete stage blocks all dependent stages. Render every completed stage's structured diagnostics to stderr.
4. In executable mode, validate exactly one `main()` with no parameters and result type `i32` or `unit`. Module checks and object builds do not apply this requirement.
5. Run official Core IR `lower` and independent `verify` with the explicit 64-bit target properties.
6. For object or executable builds, require the optional LLVM feature, preflight the exact local backend identity, and emit to an isolated temporary directory.
7. For executable builds, compile the minimal startup adapter with the pinned local `clang-cl`, link the Saenvar object and startup object with absolute-path `lld-link` and `kernel32.lib`, inspect success status, then publish the completed PE atomically where the filesystem permits.

Warnings do not block a valid compilation. A process or stage error does. A module check writes no artifact. A failed compile/link never exposes a final output as successful.

## Entry point and startup contract

Use `SAEN-SEM-006` on the main declaration for an invalid signature and at EOF for a missing main. Duplicate function names remain diagnosed by `SAEN-SEM-001` before entry validation. Main validation reads AST declarations and exact primitive annotations, then resolves the corresponding function through the existing semantic symbol table.

The startup adapter calls the backend's existing private symbol using the private status/output-parameter contract. It reads the output only when status is success. It maps successful `i32` bits directly to the Windows process status and `unit` to zero. It reports abstract arithmetic failure when `WriteFile` succeeds, exits with target code `0xE0000001`, and maps an unknown private status to a separate diagnostic and `0xE0000002`. Failure handling still exits if stderr is unavailable. The generated PE imports only the expected kernel32 APIs and has no CRT, compiler DLL, harness, or general runtime dependency.

The adapter will use `clang-cl` with stack-protection options left enabled and `/Zl` to avoid default library directives. Its source will avoid local vulnerable buffers, so it does not request CRT security-cookie helpers. Any unexpected undefined helper is a link error; the implementation will not add libraries silently.

## CLI and outputs

Support `--help`, `--version`, `check`, and `build`. `check` defaults to module mode and may accept `--kind module|executable`; it never emits artifacts. `build` supports `--emit obj|exe`, `-o`, `-O0`, `-O2`, and the sole target `x86_64-pc-windows-msvc`. Object mode defaults to module policy; executable mode requires the approved entry point. The default target and output behavior are documented. Source file extensions are not used as a validation gate.

Use direct process argument arrays, never a shell string. Resolve tools from the configured local LLVM prefix and an explicitly selected SDK directory/version. Capture stdout/stderr and exit codes under a bounded timeout. Reject an existing destination by default and reject any destination that aliases the source. Generate in an exclusive per-build temporary directory; only a completed object or executable is eligible for publication. Do not run the generated program after ordinary CLI compilation.

Compiler process exit codes are documented separately from Saenvar program exit codes. Source/stage diagnostics retain their existing identifiers and spans. Add stable `SAEN-DRV-001` through `SAEN-DRV-005` identifiers for CLI, source I/O, toolchain/backend, linker, and output-publication errors.

## Resource and toolchain limits

Retain the lexer 16 MiB source limit and existing parser, semantic, type, IR, and backend caps. Use bounded process timeouts (default 30 seconds for compiler tools; test executions use short per-case timeouts), bounded stdout/stderr capture, explicit argument counts, and `try_reserve` for driver-owned collections where practical. The driver must not claim formal complexity or absolute exhaustion protection. Temporary-directory cleanup is limited to the directory created for that invocation; no existing user output is deleted.

Toolchain discovery uses process-local variables only. The local PowerShell launcher sets `RUSTUP_HOME`, `CARGO_HOME`, `RUSTC`, `RUSTDOC`, `LLVM_SYS_221_PREFIX`, the LLVM bin PATH prefix, and explicit Windows SDK root/version. It validates executable paths and reported versions before native work. It does not alter machine/user PATH or registry state. The PE's runtime import table is inspected separately from the compiler's build-time LLVM DLL dependency.

## Testing plan

- Unit tests: CLI grammar, entry-point rules, diagnostic rendering, output collision checks, toolchain identity, startup source contract, exit mapping, and argument construction.
- Integration tests: `check` across valid/invalid source and module/executable modes; object build without main; LLVM-disabled native-build rejection; linker/toolchain/output failures; Unicode and spaced paths; preservation of existing output/source.
- Standalone tests: compile real Saenvar sources through the driver and execute generated PEs in isolated directories. Cover `i32` exit bit patterns, explicit/implicit unit, constants, calls/recursion, variables, control flow, checked arithmetic failures, short circuit, left-to-right propagation, and failure-code collisions at O0/O2.
- Artifact tests: inspect PE AMD64/console/entry/imports/sections/symbols with pinned `llvm-readobj`, `llvm-objdump`, and `llvm-nm`; confirm no `LLVM-C.dll`, CRT, harness, or unexpected unresolved symbol dependency.
- Reproducibility tests: two independent O0 and O2 builds for return 42, calls, and arithmetic failure; compare object/PE hashes and normalized metadata while distinguishing byte identity from functional identity.
- Regression: rerun all existing Cargo checks/tests/fmt/Clippy/build/tree with LLVM on and off and invoke the prior ignored native test in a unique output context. Preserve historical evidence files byte-for-byte.

## Acceptance and deliverables

Acceptance requires the G01-G50 evidence in the phase request, a valid first program returning 42, approved entry-point tests, verified PE imports, O0/O2 standalone matrices, clean source-level checks, and preserved 38 official `PASS` / six `NOT_RUN` rows except for no official-case promotion. The final report will distinguish completed, partial, and blocked gates and list exact commands and limitations. No commit, tag, branch, remote, push, Phase 1.6.1, or Phase 1.7 work is in scope.
