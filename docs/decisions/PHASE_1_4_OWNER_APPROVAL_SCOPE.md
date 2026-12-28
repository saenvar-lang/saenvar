# Phase 1.4 — Owner Approval Scope

**Status: APPROVED FOR THE BOUNDED PHASE 1.4 IMPLEMENTATION.** This record captures the owner's authorization for a Saenvar-owned, backend-independent, typed control-flow IR and its mandatory verifier. It does not approve the complete ADR-0004 or any runtime, backend, ABI, or target decision.

## Baseline

- Checkpoint 004: `1fba58e51e9ec0972893b47203c3677bf1391a68` on `master`.
- Initial working tree: clean; no remotes.
- Existing workspace: five internal crates, 142 tests passing in debug and release.
- Existing conformance matrix: 30 `PASS`, 14 `NOT_RUN`; rule registry: 30 `APPROVED`, 14 `PROPOSED`.
- All 60 Phase 0.5 manifest entries matched their recorded byte sizes and SHA-256 hashes.
- `docs/reports/PHASE_1_4_BASELINE_INVENTORY.csv` records 356 unique versioned and manifest paths before Phase 1.4 edits.

## Adopted within this phase

The owner authorizes the following bounded direction from ADR-0004:

1. Core IR is owned by Saenvar and independent of external backends.
2. The first representation is a typed CFG with explicit basic blocks, control-flow edges, source origins, and a required independent verifier.
3. Lowering reuses the validated source, AST, semantic side tables, and type-check facts from the existing frontend.
4. Virtual typed slots and temporary values are permitted. Global SSA, phi nodes, a separate LIR, stable public IR APIs, serialization, and optimization are not required or decided.
5. `isize` and `usize` retain explicit target-width properties. Those properties describe the language integer domains only and do not select an architecture, data layout, ABI, or native target.

The implementation may represent the contracts for checked arithmetic, division/remainder failure, left-to-right evaluation, short-circuit control flow, and failure propagation described by SR-EXEC-001 through SR-EXEC-007 and SR-SAFE-005. This is structural representation only. The work does not approve those rules, implement runtime behavior, or mark their conformance cases as passed.

## Unchanged approval status

- The 30 previously approved rules remain approved; the other 14 rules remain `PROPOSED`.
- The existing 30 official conformance cases remain `PASS`; the other 14 remain `NOT_RUN`.
- The eight lexical, eight syntactic, five name-resolution/loop-context, and nine type/reachability cases retain their existing meaning. IR tests use separate IDs and do not promote EXEC, SAFE, or PROFILE cases.
- ADR-0004 is adopted only for the direction listed above. Its open questions remain open.
- ADRs concerning LLVM, native targets, runtime, and concrete backend interfaces remain `PROPOSED`. No RFC is approved in full.

## Explicit exclusions

This authorization excludes backend adapters, LLVM/Cranelift, target-specific code, ABI or calling conventions, object files, executable generation, runtime implementation, an interpreter or VM, optimization, entry-point validation, new syntax, and approval of execution or safety rules. No commit, tag, remote, push, or Phase 1.5 work is authorized.
