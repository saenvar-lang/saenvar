# Phase 1.4 — Implementation Plan

**Status: APPROVED IMPLEMENTATION PLAN.** Work is limited to the owner scope in [`PHASE_1_4_OWNER_APPROVAL_SCOPE.md`](../decisions/PHASE_1_4_OWNER_APPROVAL_SCOPE.md).

## Baseline and scope

The baseline is CHECKPOINT 004, commit `1fba58e51e9ec0972893b47203c3677bf1391a68`, branch `master`. Its working tree was clean. The workspace has five internal crates, 142 passing tests in both debug and release, 30 passing official cases, 14 `NOT_RUN` cases, and 60 verified Phase 0.5 artifacts. The pre-change inventory contains 356 unique versioned and manifest paths. The existing seven dangling Git blobs are retained; no garbage collection is performed.

Implement one internal `saenvar-ir` crate at `compiler/ir`. Keep the pre-existing `hir`, `mir`, and `lir` reservation directories. The crate will depend only on `saenvar-lexer`, `saenvar-ast`, `saenvar-parser`, `saenvar-sema`, and `saenvar-types`. It will use the standard library, forbid unsafe Rust, and add no third-party dependency.

## Architecture

The crate will contain a source-linked module, deterministic function/block/value/slot IDs, exact primitive `TypeId`s, typed constants, function signatures, parameters, virtual locals, instructions, terminators, a lowering boundary, an independent verifier, and a deterministic inspection printer. IDs are compilation-local and assigned in stable source and traversal order.

Mutable source bindings use typed virtual slots keyed by resolved `SymbolId`; immutable bindings and parameters may be represented as values. Constants use the evaluated `ConstantValue` associated with their resolved symbol. No physical address or register meaning is assigned to a slot.

Control flow uses explicit `Jump`, `Branch`, `Return`, and abstract `ArithmeticFailure` terminators. Checked integer arithmetic and direct calls terminate their current block with success and failure successors; their result is available only on the success edge. Failure paths end in the abstract failure terminator and define no value. Calls retain ordered argument values and a failure edge so a callee failure can propagate without defining runtime recovery or ABI behavior.

`&&` and `||` lower to branches. The left operand is evaluated first; the right operand exists only on its required path. A typed `MergeValue` names the value supplied by each predecessor. No eager binary logical instruction is emitted.

Integer comparison, equality, and boolean negation are ordinary typed instructions. Integer add/subtract/multiply/divide/remainder and signed negation use checked terminators. `unit` is represented explicitly. A unit function may receive an implicit unit return on fallthrough; a non-unit function must already have a terminating return on every accepted path. No `main` requirement is introduced.

## Frontend and type-check input boundary

The public lowering entry point receives the source, lexer output, parser output, semantic output, and type-check output. It validates source identity and spans; lexer EOF, token ordering, and errors; parser completeness and error nodes; semantic status, symbol identities, reference and loop maps; type-check status, preserved upstream diagnostics, record lengths, known expression types, signatures, and evaluated constants. Warnings are retained and do not block lowering. Errors, incomplete or inconsistent tables, deferred references, and resource failures return structured IR errors without a usable module.

The current `TypeCheckOutput` does not retain the explicit `TargetProperties` passed to `check_types`. Phase 1.4 will make that provenance available additively in the type-check output and validate it when lowering. This preserves explicit pointer-width domains without inferring width from the host.

The AST is read-only. Lowering uses semantic `SymbolId`s to resolve values and callees, and verifies all side-table indexes before use. Existing diagnostic structures remain intact; IR contract and verifier failures use a separate structured `IrError` model rather than inventing a source-language diagnostic code.

## Traversal and operation lowering

Expression lowering uses an explicit post-order worklist so flat expression chains do not create recursive Rust stack growth. Logical operators schedule path-specific blocks and merge temporaries. Statement and block lowering preserves the parser's existing nesting bound; `if`, `while`, `break`, and `continue` create explicit blocks and edges. Loop transfers use the semantic loop-target map and target the corresponding exit or condition block.

Bindings and assignments are associated with semantic IDs, calls use resolved function IDs, and returns use type-checked values. Statements after an unconditional transfer are already statically checked upstream but are not connected to reachable IR flow. Source spans are retained on source-derived values, instructions, and terminators; synthesized blocks carry no invented source span.

## Verifier

The verifier is independent from lowering and accepts a directly constructed `IrModule`. It checks unique IDs, valid function and block references, source-linked spans, signatures and call arity/types, operand/result types, constant domains, branch targets, terminator placement, returns, slot mutability, and all value/slot uses.

For availability, it walks reachability iteratively and computes immediate dominators with a bounded worklist. Normal instruction definitions must dominate each use; checked operation and call results are represented by a `SuccessResult` only in the unique success successor. Mutable-slot initialization must dominate every load and later assignment. `MergeValue` operands are checked on their named predecessor edges, and the predecessor set must exactly match the CFG. Unreachable blocks are rejected. The verifier has explicit operation limits and reports malformed graphs or limit exhaustion as structured errors.

## Limits and failure behavior

Use named limits for functions (100,000), constants (1,000,000), blocks, values, slots, instructions (1,000,000 each), edges (2,000,000), and verifier work (4,000,000). Edge counts and traversal counters use checked arithmetic. Vectors reserve fallibly where practical. Exceeding a limit returns an explicit resource or allocation failure. These are operational bounds, not a formal complexity proof or an absolute memory-safety guarantee.

## Tests and traceability

Retain and rerun all 142 existing tests. Add integration tests for empty and populated modules, primitive and pointer-width properties, constants, immutable/mutable bindings, shadowing, calls, returns, conditionals, nested loops and transfers, unreachable statements, left-to-right argument construction, checked-operation success/failure edges, short-circuit flow, and deterministic output. Construct malformed IR directly to test every verifier family, including use-before-definition, partial merge initialization, invalid failure-edge values, and bad spans. Include the 20,000-element expression regression and resource-limit cases.

New IR tests use `IR-*` identifiers and link to the Phase 1.4 structural contracts. They do not change `CORE_0_1_MATRIX.csv` rule approval or the count of 30 `PASS` and 14 `NOT_RUN` cases.

## Acceptance and validation

Acceptance requires: valid scoped ADR adoption; a workspace-integrated internal crate; complete input rejection checks; faithful typed CFG lowering for the supported subset; explicit arithmetic/call failure paths; short-circuit and evaluation order preservation; independently verified structure, types, and data availability; deterministic printing; bounded resource behavior; preserved historical tests, cases, manifests, and `.gitattributes`; and complete English technical documentation.

Run the requested locked/offline workspace `check`, debug and release tests, `fmt`, Clippy with warnings denied, release build, Cargo tree, `git diff --check`, and `git fsck --full --no-reflogs`. No Git commit, tag, remote, push, or Phase 1.5 transition will be performed.
