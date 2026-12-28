# Phase 1.4 — Core IR Report

**Result: PASS.** The bounded, backend-independent Core IR, typed lowering boundary, independent verifier, and deterministic inspection printer are implemented and validated. This result does not approve runtime execution rules, a backend, a target ABI, or code generation.

## Executive summary

The new internal `saenvar-ir` crate lowers validated Core 0.1 source, lexer, parser, semantic, and type-check outputs into a source-linked typed control-flow graph. Its verifier independently checks module structure, types, control-flow targets, value availability, slot initialization, constants, and spans before `lower` returns a module. Short-circuit logic is represented by branches and explicit predecessor/value merges. Checked arithmetic and calls have explicit success and abstract failure paths.

The implementation adds 23 IR integration tests to the 142-test baseline. All 165 workspace tests pass in both debug and release. The official language matrix remains 30 `PASS` and 14 `NOT_RUN`; the 30 approved rules and 14 proposed rules are unchanged. The Phase 1.4 change set contains 34 paths: 11 intentionally modified baseline files and 23 new files.

## Baseline and integrity

- CHECKPOINT 004 baseline: `1fba58e51e9ec0972893b47203c3677bf1391a68` on `master`.
- Initial working tree was clean and no remote was configured. No commit, tag, remote, push, or branch change was made in Phase 1.4.
- The baseline inventory contains 356 unique tracked and Phase 0.5 manifest paths. Hash and byte-size comparison found 11 changed baseline files, each intentionally modified for the authorized workspace, IR architecture, traceability, status, or explicit type-check target-property provenance. The other 345 paths match the inventory.
- All 60 entries in `experiments/phase_0_5/evidence/ARTIFACT_MANIFEST.csv` match their recorded byte sizes and SHA-256 digests.
- `.gitattributes` is unchanged: SHA-256 `ece22bb46f29649693acc9cc5a51a331c2b24156861ba65ccef62be96c6bfa2c`.
- `git diff --check` exited 0. `git fsck --full --no-reflogs` exited 0. It reported the seven pre-existing dangling blobs listed below; they were retained and no garbage collection was run.

```text
76c05adfe1ab228cb93580574a3a08268828afd0
a1d093c54cb25c1348d4fcf0961393d2d94bd4f5
086128ca3d2d380db0fc04064403b8d6496cd58a
3931bd671e96f75a05f397515eeac282d60d2691
90a10ed38d9b17ae2c042691d2e3bfc727cda02a
0357c969f454ed8b0e743736c20962c8a62e04aa
ea9f7db14590742e83732f7e2dd7edead6d2ae5f
```

## Authorized scope and architectural decision

The owner authorized bounded adoption of the ADR-0004 direction: Saenvar owns the IR; it is a typed CFG; it reuses validated frontend and type-check facts; and an independent verifier is mandatory. The scoped adoption is recorded in `docs/decisions/PHASE_1_4_OWNER_APPROVAL_SCOPE.md` and `docs/decisions/ADR-0004.md`.

No complete ADR or RFC was approved. Global SSA, phi nodes, a separate LIR, a stable public IR API, serialization, optimization, backend interfaces, ABI, runtime, native target, and code generation remain undecided or out of scope. SR-EXEC-001 through SR-EXEC-007 and SR-SAFE-005 remain `PROPOSED`; the IR represents selected structural obligations only.

## Architecture implemented

The workspace now has six internal crates: `saenvar-lexer`, `saenvar-ast`, `saenvar-parser`, `saenvar-sema`, `saenvar-types`, and `saenvar-ir`. The dependency graph is acyclic and `cargo tree` contains no third-party packages. The new crate uses only the Rust standard library and has `#![forbid(unsafe_code)]`.

`IrModule` stores source identity and length, explicit type-checker `TargetProperties`, typed constants, and source-ordered functions. Functions preserve semantic `SymbolId`s and contain typed parameters, exact primitive result types, virtual mutable slots, values, basic blocks, instructions, and terminators. Block, value, slot, and function-list IDs are deterministic indexes for one lowering result. `isize` and `usize` use the explicit pointer-width property retained by `TypeCheckOutput`; host width is never queried.

The public lowering boundary is:

```text
lower(&Source, &LexOutput, &ParseOutput, &SemanticOutput, &TypeCheckOutput)
    -> Result<IrModule, Vec<IrError>>
```

Lowering rejects invalid or inconsistent provenance, incomplete stages, upstream errors, error or orphan AST nodes, unresolved references, stale semantic origins, inconsistent type tables, missing constants, and invalid loop maps. Valid warnings do not block lowering. The AST is read-only. A module is returned only after the independent verifier accepts it.

Expression lowering uses an explicit post-order worklist. Arguments and ordinary binary operands are emitted left to right. Mutable bindings use typed virtual slots; immutable bindings and parameters can remain values. `if`, `while`, `break`, and `continue` become explicit CFG edges. Loop transfers use resolved semantic targets. Unit fallthrough receives an implicit unit return; non-unit fallthrough is rejected. No `main` requirement is applied.

Integer arithmetic and non-literal signed negation have explicit checked success and failure successors. Calls preserve ordered argument values and have an abstract failure successor. A `SuccessResult` is defined only at the success block. `&&` and `||` use a branch, a path-specific right operand, a short-path constant, and a typed `MergeValue`. These forms represent obligations and flow structure; they do not execute or define platform failure behavior.

## Verifier and printer

The verifier is independently callable with `verify(&IrModule, &Source)`. It validates source identity, spans, module and function IDs, unique definitions, function signatures, call targets and types, constants and numeric domains, pointer-width properties, block terminators and targets, operation types, return types, slot mutability, and value uses. It iteratively finds reachable blocks and computes dominators. Ordinary definitions must dominate uses. Checked results must occur in the unique success successor. Slot initialization must dominate loads and assignments. Merge inputs must match the CFG predecessor set, have matching types, and be available on their corresponding incoming edges. Unreachable blocks are rejected.

The deterministic printer follows insertion order and is for human inspection and tests only. It is not a stable syntax or serialization format.

## Example

Source:

```rust
fn main() -> i32 { return 40 + 2; }
```

Observed printer output (the source ID is assigned at runtime and may differ in another process):

```text
module source=1 bytes=35 pointer_width=Some(Bits64)
fn @main#0() -> i32 {
  bb0:
    %v0: i32 = const Integer { ty: TypeId(2), value: Signed(40) }
    %v1: i32 = const Integer { ty: TypeId(2), value: Signed(2) }
    checked.Add %v0, %v1 success bb2 failure bb1
  bb1:
    fail ArithmeticFailure
  bb2:
    %v2: i32 = success_result bb0
    return %v2
}
```

The graph has separate success and failure paths; the returned value is defined only on the success path. The failure node is an abstract IR event, not a runtime trap or process status.

## Tests and conformance

- Baseline tests preserved: 142.
- New IR tests: 23, using the `IR-*` IDs documented in `docs/design/TRACEABILITY_MATRIX.md`.
- Debug: 165 passed, 0 failed across 42 test targets/groups.
- Release: 165 passed, 0 failed across 42 test targets/groups.
- Official Core 0.1 matrix: 30 `PASS`, 14 `NOT_RUN`; no official execution, safety, or profile cases were promoted.
- Robustness evidence includes a 20,000-term expression, invalid-stage input, invalid source provenance, malformed CFG and value definitions, cross-source spans, invalid constants, incomplete merges, a result placed on an arithmetic failure path, and rejection of a module above the function limit.

## Validation record

Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)` and `cargo 1.100.1 (3acc79c0c 2026-11-05)`, from the existing isolated toolchain. All Cargo commands used `--locked --offline` as requested. Durations are observed wall-clock seconds, rounded to two decimals.

| Command | Exit | Duration | Result |
|---|---:|---:|---|
| `cargo check --workspace --all-targets --locked --offline` | 0 | 0.66 s | pass; 0 warnings |
| `cargo test --workspace --all-targets --locked --offline` | 0 | 5.40 s | 165 passed, 0 failed |
| `cargo test --workspace --all-targets --release --locked --offline` | 0 | 4.68 s | 165 passed, 0 failed |
| `cargo fmt --all --check` | 0 | 0.50 s | pass |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | 0.69 s | pass; 0 warnings |
| `cargo build --workspace --release --locked --offline` | 0 | 0.17 s | pass |
| `cargo tree --workspace --locked --offline` | 0 | 0.03 s | six internal crates; no external dependency |
| `git diff --check` | 0 | 0.06 s | pass |
| `git fsck --full --no-reflogs` | 0 | 0.25 s | pass; seven dangling blobs retained |

## Gate matrix

| Gate | Result | Evidence |
|---|---|---|
| G01 | PASS | HEAD matched CHECKPOINT 004 baseline `1fba58e51e9ec0972893b47203c3677bf1391a68`. |
| G02 | PASS | Initial `git status --short` was empty. |
| G03 | PASS | 356-path SHA-256 baseline inventory created before edits. |
| G04 | PASS | Bounded owner approval recorded in the Phase 1.4 scope document. |
| G05 | PASS | ADR-0004 marked partially adopted only for Phase 1.4. |
| G06 | PASS | `saenvar-ir` is a workspace member and builds offline. |
| G07 | PASS | Cargo dependency graph is acyclic and internal. |
| G08 | PASS | `cargo tree` lists no external package. |
| G09 | PASS | `#![forbid(unsafe_code)]`; no unsafe implementation. |
| G10 | PASS | Source, lexer, parser, semantic, and type outputs are validated before lowering. |
| G11 | PASS | All 12 primitive `TypeId`s are retained in typed values and signatures. |
| G12 | PASS | Explicit pointer-width property is carried from type checking and tested. |
| G13 | PASS | Typed constants, numeric domains, and operational caps are verified. |
| G14 | PASS | Values, calls, declarations, and constants preserve semantic `SymbolId`s. |
| G15 | PASS | Bindings and assignments lower to values and verified mutable slots. |
| G16 | PASS | Functions and direct calls lower by resolved symbol identity. |
| G17 | PASS | Conditional branches and joins are represented as CFG blocks. |
| G18 | PASS | Loops and nearest semantic break/continue targets are represented. |
| G19 | PASS | Returns, unit fallthrough, and omission of unreachable statements are covered. |
| G20 | PASS | Checked arithmetic terminators have explicit success and failure successors. |
| G21 | PASS | Failure successors terminate with abstract `ArithmeticFailure`. |
| G22 | PASS | Logical short-circuit uses branches and typed merges. |
| G23 | PASS | Operand and argument construction order is covered by tests. |
| G24 | PASS | Independent verifier checks structure, CFG edges, IDs, spans, and terminators. |
| G25 | PASS | Verifier checks primitive operation, call, constant, slot, and return types. |
| G26 | PASS | Dominator and predecessor-edge checks validate availability and merges. |
| G27 | PASS | Directly malformed IR cases are rejected with structured errors. |
| G28 | PASS | Source spans are retained and cross-source spans are rejected. |
| G29 | PASS | Repeated lowering of the same source yields identical printer output. |
| G30 | PASS | 20,000-term lowering and function-limit rejection are tested. |
| G31 | PASS | The prior 142 tests remain; the workspace reports 165 total. |
| G32 | PASS | The 23 new IR tests pass in debug and release. |
| G33 | PASS | Check, fmt, Clippy, and release build all exit 0. |
| G34 | PASS | Debug and release workspace tests both report 165/165. |
| G35 | PASS | Official matrix remains 30 `PASS`, 14 `NOT_RUN`. |
| G36 | PASS | All 60 Phase 0.5 manifest entries match size and SHA-256. |
| G37 | PASS | `.gitattributes` digest matches the baseline. |
| G38 | PASS | `git diff --check` and `git fsck` exit 0. |
| G39 | PASS | Architecture, plan, approval, status, and test traceability documents are updated. |
| G40 | PASS | No backend, runtime, optimizer, interpreter, VM, ABI, or native generation was added. |

## Files changed

Modified baseline files:

- `Cargo.toml`, `Cargo.lock`, `README.md`, `ROADMAP.md`, `CHANGELOG.md`.
- `compiler/semantic/types/src/type_checker.rs` (retain explicit `TargetProperties` in `TypeCheckOutput`).
- `docs/architecture/COMPILER_ARCHITECTURE.md`, `docs/architecture/IR_ARCHITECTURE.md`.
- `docs/decisions/ADR-0004.md`, `docs/design/TRACEABILITY_MATRIX.md`.
- `specification/CORE_0_1.md` (only the status summary; updated under the owner's explicit clarification).

Added files:

- `compiler/ir/Cargo.toml`, `compiler/ir/README.md`, and `compiler/ir/src/{error,lib,limits,lowering,module,printer,verifier}.rs`.
- `compiler/ir/tests/{boundary_tests,conformance_tests,lowering_tests,resource_tests,support,verifier_tests}.rs`.
- `docs/decisions/PHASE_1_4_OWNER_APPROVAL_SCOPE.md`.
- `docs/architecture/PHASE_1_4_IMPLEMENTATION_PLAN.md`, `CORE_IR_ARCHITECTURE.md`, `IR_LOWERING_CONTRACT.md`, `IR_OPERATION_SEMANTICS.md`, and `IR_VERIFIER_MODEL.md`.
- `docs/reports/PHASE_1_4_BASELINE_INVENTORY.csv` and this report.

Checkpoint 005's staged whitespace check found one extra final LF in each of five new documents: `CORE_IR_ARCHITECTURE.md`, `IR_LOWERING_CONTRACT.md`, `IR_OPERATION_SEMANTICS.md`, `IR_VERIFIER_MODEL.md`, and `PHASE_1_4_OWNER_APPROVAL_SCOPE.md`. One trailing LF byte was removed from each file; no content lines or historical files were changed.

## Limitations and risks

- `ArithmeticFailure` represents an abstract event only. No executable failure behavior has been selected or implemented.
- The printer output is inspection-only and not a compatibility or serialization contract.
- IDs are local to a lowering result except semantic IDs preserved from the frontend; they are not a persistent cross-build identity scheme.
- Mutable slots are virtual IR locations, not stack positions or addresses. No SSA conversion, memory model, ABI, or target layout exists.
- Resource caps, iterative traversal, and fallible reservations reduce uncontrolled work but are not a formal complexity proof or an absolute guarantee against process-wide memory exhaustion.
- The type checker currently supplies the explicit pointer-width properties used by this IR. This is not an approved native target selection.

## Relevant hashes

- Baseline commit: `1fba58e51e9ec0972893b47203c3677bf1391a68`.
- Unchanged `.gitattributes`: `ece22bb46f29649693acc9cc5a51a331c2b24156861ba65ccef62be96c6bfa2c`.
- Phase 0.5 artifact manifest: SHA-256 `82a6da7a3ea0a47f339beb052be19f04c34c61ddd610030923bcd3002103d5f1`; all 60 recorded file hashes verified.
- Phase 1.4 baseline inventory: SHA-256 `d286f012202767b66cbba4cce09024a86a52d3aab22e2974bd5b36967a9e2363`.
- `Cargo.lock`: SHA-256 `d73f8b35232a58c8f88f0771c38cdbfb3eda01033505de0edb6261a6ee4e927e`.
- `compiler/ir/src/lib.rs`: SHA-256 `8787abd8807042b663139142c8a59dbc4380c6405a7c5297a27d86a9bf169c12`.
- `compiler/ir/src/lowering.rs`: SHA-256 `3283aa5a0db7030a1b77af6c5b9d38390d99491fba400fe2c9f5e3d8cbe56e76`.
- `compiler/ir/src/verifier.rs`: SHA-256 `034d34baa4cc9527e5b9f8bd07337e646b3f5c62fb6e85bda516c8b17625a17a`.
- `PHASE_1_4_BASELINE_INVENTORY.csv` records the pre-change hashes for the 356 baseline paths. The current hashes listed above cover the retained configuration, artifact manifest, lockfile, inventory, and core IR implementation files; the complete content changes are visible in the working tree diff.

## Recommendations for later work

Before any backend phase, review and authorize a concrete backend contract, target properties beyond integer width, ABI and runtime failure policy, and whether any IR layer or printer format needs a stability promise. Keep the current checked-operation failure representation abstract until those choices are made. No Phase 1.5 work is started by this report.
