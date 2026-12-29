# Changelog

Notable project changes are recorded here. This file began with Phase 0.1.

## 2026-12-29 — Phase 1.7 — PASS

- Homologated SR-SAFE-001 through SR-SAFE-004 and CORE01-SAFE-001, CORE01-SAFE-002, CORE01-SAFE-003, and CORE01-SAFE-005 for the bounded current Core 0.1 subset. The official totals are 42 `APPROVED` rules and two `PROPOSED`, with 42 `PASS` cases and two `NOT_RUN`.
- Preserved parser and semantic conformance regression tests from the isolated Phase 1.7 review. For CORE01-SAFE-001 only, the required SAEN-PAR-002 diagnostic at `[27,34)` is accompanied by two documented SAEN-PAR-001 recovery diagnostics; this is not a general conformance tolerance.
- The safety-boundary review does not establish complete memory safety and does not prohibit compiler-internal pointer, storage, allocation, or backend FFI mechanisms. SR-SAFE-005 and SR-PROFILE-001 remain proposed.
- See `docs/reports/PHASE_1_7_REPORT.md` for test commands, native harness evidence, diagnostic details, file hashes, and limitations.

## 2026-12-28 — Phase 1.6.1 — PARTIAL, publication preparation only

- Prepared the candidate version `0.1.0-prealpha.1`, public README, Quick Start, release notes, license comparison, and reproduction guidance. No project license was selected and no release/tag was created.
- Fixed `tools/saenvar-env.ps1` argument handling for PowerShell script invocations, exact subprocess status propagation, and process-only toolchain setup; added regression coverage for feature arguments, quoted `--`, Unicode/spaced paths, and environment restoration.
- Prepared Rust/LLVM provisioning verifiers, least-privilege Windows CI workflows, issue/PR templates, and governance drafts. Remote CI has not run.
- Prepared local history and publication-file audits, recommending a separately sanitized snapshot. Original history and protected Phase 0.5 evidence remain unchanged; no remote, commit, or push was created.
- See `docs/reports/CI_VALIDATION_REPORT.md` for the prepared workflow scope and remote-validation boundary. The detailed local readiness report is retained only in the local audit tree.

## 2026-12-28 — Phase 1.6 — PASS

- Added the `saenvar-driver` crate and `saenvarc` CLI for staged checking, COFF object emission, and standalone executable builds. The driver reuses all existing frontend, semantic, type, IR, and backend stages.
- Added executable-only `main()` validation and approved SR-EXEC-008 in that bounded source-unit scope. Module checks and object emission do not require the executable entry signature.
- Added a generated Windows startup adapter and an explicit `lld-link` path for the hosted `x86_64-pc-windows-msvc` target. The first standalone sample returns 42; executable mappings for `unit` and `ArithmeticFailure` were tested at O0/O2.
- The official matrix remains 38 `PASS` and six `NOT_RUN`. No portable ABI, general runtime, freestanding target, or public linker/backend interface was approved.
- See `docs/reports/PHASE_1_6_COMPILER_DRIVER_REPORT.md` for command results, the O0/O2 execution matrix, PE inspection, dependency boundaries, and remaining publication questions.

## 2026-12-27 — Phase 1.5 — PASS

- Added `saenvar-codegen` and optional `saenvar-backend-llvm`. The adapter pins LLVM 22.1.8 and `llvm-sys` 221.1.3, checks the selected toolchain identity, re-verifies Core IR, verifies LLVM IR before and after O2, and emits x86-64 Windows COFF objects.
- Added private checked-operation and call-failure lowering plus a test-only native harness. All eight official `CORE01-EXEC` fixtures and 58 additional programs ran in O0/O2 (132 native executions); independent O0/O2 repeat emissions matched in IR, normalized object metadata, object bytes, and observed result.
- Approved only SR-EXEC-001 through SR-EXEC-007 and their eight cases. SR-EXEC-008, safety/profile rules, production runtime behavior, public ABI, startup, and standalone executable generation remain out of scope.
- The previous 165 workspace tests remain preserved. See `docs/reports/PHASE_1_5_NATIVE_CODEGEN_REPORT.md` for the complete gate matrix, commands, dependencies, object evidence, and limitations.

## 2026-12-27 — Phase 1.4 — PASS

- Added the internal, standard-library-only `saenvar-ir` crate with source-linked typed CFG data, lowering from validated frontend/type outputs, an independent verifier, and deterministic inspection output.
- Adopted only the bounded IR direction from ADR-0004. Checked-operation and call-failure edges represent structural contracts; no execution rule, backend, runtime, or native code generation was approved or implemented.
- Added structural tests with dedicated `IR-*` IDs for lowering, input boundaries, resource limits, and verifier rejection behavior. All 165 workspace tests pass in debug and release; offline check, fmt, Clippy with warnings denied, release build, and Git integrity checks pass with no external dependencies.
- The official conformance matrix remains 30 `PASS` and 14 `NOT_RUN`. See the Phase 1.4 report for the gate matrix and validation evidence.

## 2026-12-27 — Phase 1.3 — PASS

- Added the standard-library-only `saenvar-types` crate for the authorized Core 0.1 primitive types, contextual integer literals, exact compatibility, operators, mutable bindings, direct-call checking, return completeness, structural reachability, and bounded constant evaluation.
- Approved only SR-TYPE-001 through SR-TYPE-008 and SR-FN-003. Checked arithmetic is used only while evaluating constants; SR-EXEC-001 through SR-EXEC-007 remain `PROPOSED`, as do the safety and profile rules.
- All eight type cases and CORE01-FN-003 pass, preserving the 21 prior cases. The other 14 cases remain `NOT_RUN`; no runtime, IR, backend, target ABI, or code generation was added.
- See `docs/reports/PHASE_1_3_TYPE_SYSTEM_REPORT.md` for test commands, gate evidence, limits, diagnostics, and baseline integrity.

## 2026-12-27 — Phase 1.2 — PASS

- Added the standard-library-only `saenvar-sema` crate for deterministic symbol identities, lexical scopes, namespace-aware name resolution, direct-call resolution, and nearest-`while` transfer targets. The stage validates lexer/parser inputs and the complete AST before analysis.
- Approved only SR-SCOPE-001 through SR-SCOPE-003 and SR-FN-001 through SR-FN-002. Top-level constant and function names remain in separate namespaces per owner clarification; the other 23 rules remain `PROPOSED`.
- All five new semantic conformance cases pass while preserving the eight lexer and eight parser cases. Type checking, constant evaluation, return completeness, reachability, IR, and code generation remain out of scope.
- See `docs/reports/PHASE_1_2_SEMANTIC_ANALYSIS_REPORT.md` for test commands, gate evidence, limits, and baseline integrity.

## 2026-12-27 — Phase 1.1 — PASS

- Added the standard-library-only `saenvar-ast` and `saenvar-parser` crates. The parser covers the approved Core 0.1 EBNF subset, builds source-backed flat AST arenas, preserves operator precedence and associativity, and recovers with the existing SAEN-PAR-001/002 identifiers.
- Approved only SR-SYN-001 through SR-SYN-008 after consistency review. The eight lexical rules remain unchanged; the other 28 rules remain `PROPOSED`. No semantic analysis, type checking, symbol resolution, IR, LLVM, backend, or code generation was added.
- All eight parser and eight lexer conformance cases pass. All 74 workspace tests pass in debug and release. Offline check, format, Clippy with warnings denied, and release build pass on the existing isolated toolchain.
- See `docs/reports/PHASE_1_1_PARSER_REPORT.md` for the acceptance matrix, diagnostics and spans, commands, limits, and baseline evidence.

## 2026-12-27 — Phase 1.0 — PASS

- Added the official Rust Cargo workspace and standard-library-only `saenvar-lexer` crate with source storage, checked byte spans, line maps, token and keyword types, structured lexical diagnostics, deterministic scanning, and bounded recovery.
- Approved only SR-LEX-001 through SR-LEX-008 and scoped the Rust decision in ADR-0002. The remaining 36 rules/cases, five RFCs, and ADR-0003 through ADR-0007 remain unapproved or `NOT_RUN` as appropriate.
- All eight official lexical conformance cases and the additional automated test suite passed in debug and release. The lexer is independent of LLVM and implements no parser, AST, semantic analysis, IR, or code generation.
- See `docs/reports/PHASE_1_0_LEXER_REPORT.md` for commands, timings, gate evidence, and limitations.

## 2026-12-26 — Phase 0.4 — PASS

- Added the draft Saenvar Core 0.1 scope, lexical and syntactic grammar, semantic proposals, diagnostic model, candidate rule registry, progressive-profile composition, and syntax examples.
- Added 44 proposed conformance cases and a CSV matrix; every case remains `NOT_RUN`. Added the Phase 0.4 baseline inventory, approval package, and expanded traceability without changing the 36 original requirements.
- RFCs remain DRAFT and ADRs remain PROPOSED. No compiler, implementation source, dependency, build manifest, commit, or remote was added.
- Final documentary and structural audit passed; see `docs/reports/PHASE_0_4_LANGUAGE_SPECIFICATION_REPORT.md` for the gate matrix, counts, and evidence.

## 2026-12-26 — Phase 0.3 — PASS

- Added documentary evaluations of compiler implementation languages, native code-generation backends, component boundaries, IR strategy, target candidates, runtime boundaries, correctness, and compiler threats.
- Added a minimum-compiler milestone proposal, RFC readiness review, conformance strategy, and six PROPOSED ADRs. All five language RFCs remain DRAFT; no technology is approved.
- No compiler/runtime implementation, dependencies, build manifest, commit, or remote was added.
- Final audit passed: 117 files, 51 Markdown files, 61 `.gitkeep` files, 86 directories outside `.git`, all 96 baseline files present, and all 89 baseline files outside the seven modified-document paths preserved by SHA-256.

## 2026-12-26 — Phase 0.2 — PASS

- Expanded the proposed language philosophy with ten principles and a four-level abstraction model; documentary and structural audits passed.
- Added ten representative use cases, 36 proposed requirements, conceptual terminology, 16 open questions, a traceability matrix, and five draft RFCs in DRAFT state.
- No compiler, runtime, standard library, dependency, build manifest, grammar, implementation language, or backend was added or selected.

## 2026-12-26 — Phase 0.1 (unreleased)

- Established the initial monorepo directory layout and foundational project documentation.
- Recorded the compiler pipeline as a conceptual hypothesis; no compiler or runtime implementation was added.
- Initialized a local Git repository without creating a commit or remote.
