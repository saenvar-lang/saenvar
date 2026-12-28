# Phase 1.5 Owner Approval Scope

**Status: AUTHORIZED FOR PHASE 1.5 ONLY.** This record applies the owner's Phase 1.5 authorization to the current Core 0.1 wording after the consistency review below. It does not approve a complete RFC or any technology ADR in full.

## Approved work and bounded decisions

The following work is authorized for this phase:

- Implement an internal, backend-independent code-generation contract over verified Saenvar Core IR.
- Add an optional LLVM 22.1.8 backend using the exact `llvm-sys` 221.1.3 crate and its C API bindings.
- Emit x86-64 Windows MSVC COFF objects for `x86_64-pc-windows-msvc` only, using the locally validated toolchain and an explicit process-local configuration.
- Implement the private backend call contract, checked arithmetic failure propagation, LLVM verification, optional O2 optimization, object emission, object inspection, and test-only native harness described in the Phase 1.5 authorization.
- Approve and implement the current wording of SR-EXEC-001 through SR-EXEC-007 if the authorized tests and documentary review pass. The rules remain proposed until that evidence is recorded and the registry is updated.
- Run CORE01-EXEC-001 through CORE01-EXEC-008 as function-in-module tests. These tests do not compile a standalone Saenvar executable and do not approve SR-EXEC-008.
- Record O0/O2 evidence for SR-SAFE-005 without approving that rule.
- Adopt only the directions of ADR-0003, ADR-0005, and ADR-0007 needed for this backend. Preserve the earlier bounded ADR-0004 adoption.

## Items that remain pending

- SR-EXEC-008, SR-SAFE-001 through SR-SAFE-005, SR-PROFILE-001, and all other currently proposed rules, except the bounded evidence collection for SR-SAFE-005, remain proposed.
- Full ADR-0003, ADR-0005, and ADR-0007 decisions remain open, including additional targets, a public plugin ABI, stable artifact formats, general ABI compatibility, and future backend choices.
- LLVM support outside version 22.1.8, additional targets, executable startup, linker integration into a language driver, a production runtime, public FFI, and a standalone Saenvar entry point remain out of scope.
- No RFC is approved in full.

## Consistency review

The reviewed operator and integer-semantics documents define exact-type arithmetic, checked overflow/underflow, signed division truncating toward zero, dividend-signed remainder, failure for division/remainder by zero and signed minimum divided or remaindered by `-1`, and boolean short-circuit. The expression model requires left-to-right operand and argument evaluation and stops evaluation after an arithmetic failure. The existing Core IR has explicit checked-operation and call success/failure edges, success-only result definitions, source identity, target properties, and an independent verifier. These statements are consistent with the authorized implementation boundary.

The reviewed Core 0.1 status summary and rule registry show 30 approved rules and 14 proposed rules before this phase. The conformance matrix has 30 `PASS` and 14 `NOT_RUN`. The case-description document contains an older summary for the type cases; its existing fixture text and expected outcomes remain authoritative, and only status summaries will be reconciled against the Phase 1.3 report and official matrix before this phase's results are added.

No material semantic contradiction was found in the authorized SR-EXEC-001 through SR-EXEC-007 behavior. Target-specific hosted process exit behavior is intentionally not selected as language semantics: the backend's private status is observed only by the test harness.

## Toolchain scope

The approved external toolchain is the already present LLVM 22.1.8 x86-64 Windows MSVC distribution at the project-local `.toolchains/llvm/22.1.8/` path. The archive's recorded SHA-256 is `d96c2cc1736f4eb7fa43cb9bbdf56d93551a9ae0a9aadb9c99c3c3b2b712a234`; this phase revalidates it and the manifest-listed artifacts. `llvm-sys` is pinned to `=221.1.3`, with `strict-versioning` and `no-llvm-linking`; a project-local build script links only the selected `LLVM-C.lib`. Tool paths and DLL search paths are process-local. There is no fallback to another LLVM installation.

The VS Build Tools 18 MSVC x64 linker, Windows SDK, LLVM tools, and runtime DLL are used only through explicit local paths and child-process environments. No global PATH, registry, Rust toolchain, or system configuration is changed.

## Baseline

- Baseline commit: `cc8edf5a61945f16cee8cd03eb3306a23435f88e`.
- Branch: `master`.
- Tracked baseline files: 321.
- Phase 0.5 manifest entries: 60, all revalidated by size and SHA-256 before this record was created.
- `.gitattributes` SHA-256: `ece22bb46f29649693acc9cc5a51a331c2b24156861ba65ccef62be96c6bfa2c`.
- Existing workspace tests: 165 passing in debug and release.

## Phase 1.5 approval result

The authorized feature-enabled tests, 132 native O0/O2 executions, object inspections, and independent repeat-emission comparisons passed. The owner-authorized rule gate is therefore recorded as approved for SR-EXEC-001 through SR-EXEC-007, and only CORE01-EXEC-001 through CORE01-EXEC-008 are promoted to `PASS`. The resulting registry has 37 approved rules and seven proposed rules; the matrix has 38 `PASS` and six `NOT_RUN`. SR-EXEC-008 and all safety/profile rules remain proposed. Full ADR-0003, ADR-0005, and ADR-0007 remain open beyond their bounded adoption recorded in those ADRs.
