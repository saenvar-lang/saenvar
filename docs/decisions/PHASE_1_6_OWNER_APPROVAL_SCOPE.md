# Phase 1.6 Owner Approval Scope

## Authorization

The owner authorizes the Phase 1.6 compiler driver, command-line interface, executable entry-point validation, initial Windows hosted startup adapter, `lld-link` integration, PE executable generation, and standalone execution tests. This approval is limited to Rust 1.100.1, LLVM 22.1.8 / `llvm-sys` 221.1.3 for the optional backend, and `x86_64-pc-windows-msvc` with the existing Windows SDK.

## Normative scope

The review found the executable entry rule consistent with the existing Core 0.1 description: executable mode requires exactly one source function named `main`, no parameters, and result type `i32` or `unit`. The existing diagnostic candidate `SAEN-SEM-006` already names this exact failure category. This phase will approve and implement `SR-EXEC-008` within this executable-unit boundary after its entry-point tests pass. Duplicate declarations continue to use the existing `SAEN-SEM-001` diagnostic from semantic analysis.

The existing source suffix is `.saen`; the `.sae` spelling in the request is illustrative. The CLI will accept any file path and will not gate compilation on its suffix.

The target-specific process mapping is approved for this initial hosted target: successful `i32` results preserve their raw 32-bit Windows process exit value, successful `unit` results map to zero, `ArithmeticFailure` writes `SAENVAR: ArithmeticFailure` to stderr when available and exits with `0xE0000001`, and an unknown private status uses a distinct diagnostic and `0xE0000002`. These values are driver/target behavior, not new source-language values or portable language semantics.

The diagnostic record for executable entry errors uses the existing `SAEN-SEM-006`. This phase adds the bounded driver diagnostic category `SAEN-DRV` for command-line, source I/O, toolchain, linker, and output-publication failures. Driver diagnostics may have no source span when no source location exists. Existing lexer, parser, semantic, type, target, and internal compiler diagnostic identifiers remain unchanged.

## Bounded architectural decisions

- ADR-0003 is extended only to the official driver path that consumes verified Core IR, emits a COFF object through the existing optional LLVM backend, and links the initial executable.
- ADR-0005 is extended only to hosted PE/COFF on `x86_64-pc-windows-msvc`, using the already validated local LLVM tools, `lld-link`, and the explicitly selected Windows SDK `kernel32.lib`.
- ADR-0006 is adopted only for a minimal generated startup adapter that calls the private generated-function contract and imports the authorized Windows process and console APIs. This does not establish a general runtime or freestanding support.
- ADR-0007 is extended only to the internal driver/backend request boundary; no public plugin ABI is established.

No complete ADR or RFC is approved. No additional target, calling convention for user interoperability, CRT, language I/O library, package/module system, or general runtime is approved. The LLVM backend remains optional; `check` and frontend analysis remain available without it, while native emission must fail explicitly when it is disabled.

## Acceptance boundary

Approval of `SR-EXEC-008` requires tests for valid `i32` and `unit` entry points, missing and invalid entry points, preservation of duplicate-name diagnostics, and the distinction between executable mode and module/object mode. Official conformance remains 38 `PASS` and six `NOT_RUN`; this phase adds separately identified entry-point tests and does not add or promote an official conformance case.

The generated program must be produced from Saenvar source through the official frontend, type checker, verified Core IR, LLVM backend, startup adapter, and linker. A test harness or direct LLVM IR input cannot satisfy the standalone executable acceptance criteria.
