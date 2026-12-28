# Phase 1.3 — Type System and Static Semantic Validation Plan

**Status: APPROVED IMPLEMENTATION PLAN.** The owner approval is recorded in [`PHASE_1_3_OWNER_APPROVAL_SCOPE.md`](../decisions/PHASE_1_3_OWNER_APPROVAL_SCOPE.md). Work is limited to SR-TYPE-001 through SR-TYPE-008 and SR-FN-003.

## Baseline

- CHECKPOINT 003: `5b72e0ebb43ab8d2cb62ca41ef59f07f40ed8d39`, branch `master`, clean tree, 262 tracked files.
- The 116 existing workspace tests pass in debug and release on isolated Rust/Cargo 1.100.1.
- The matrix contains 21 `PASS` and 23 `NOT_RUN`; all 60 Phase 0.5 manifest entries pass size and SHA-256 verification.
- [`PHASE_1_3_BASELINE_INVENTORY.csv`](../reports/PHASE_1_3_BASELINE_INVENTORY.csv) contains 320 unique tracked and manifest paths tied to this commit.

## Scope and reviewed semantics

Implement the nine authorized static rules and no runtime code. Preserve the exact integer domains, contextual literal behavior, operator signatures, binding/call/return checks, structural reachability and constant-expression restrictions in the referenced specification. Only constant evaluation may apply the checked arithmetic and short-circuit behavior needed by SR-TYPE-008. Do not mark SR-EXEC-001 through SR-EXEC-007 or their cases approved.

An untyped positive literal without context defaults to `i32` if representable. A direct negative literal may use the signed mathematical result before range checking, even inside parenthesis groups; this exception stops at a non-group operand. Expected integer context propagates through arithmetic; already-typed expressions must match exactly. There is no general inference, conversion, cast, or target-dependent host fallback.

Type checking accepts a complete `SemanticOutput`. It may also process the exact Phase 1.2 deferred constant-call case when every deferred reference is `ConstantInitializerCall`, source/maps are valid, and no upstream/semantic errors exist; it then emits SAEN-TYP-008 for each ineligible call. Every other non-complete semantic state blocks the check and is preserved.

## Crate and dependency architecture

Add `compiler/semantic/types` as package `saenvar-types`. It depends only on the four internal crates required to validate and consume lexer, parser, AST, and semantic results: `saenvar-lexer`, `saenvar-ast`, `saenvar-parser`, and `saenvar-sema`. The existing dependency direction stays acyclic. The crate forbids unsafe Rust and adds no external dependency.

The proposed module split is:

```text
types/
  type_id, primitive, integer_domain, target_properties,
  type_checker, contextual_typing, literals, operators,
  bindings, calls, returns, reachability, const_eval,
  diagnostics, limits
```

Modules share one type-check invocation and output, so one crate is sufficient. Internal organization can combine small modules when that keeps the implementation clearer.

## Type model and target properties

- Use a compact `TypeId` that identifies exactly one of the 12 Core 0.1 primitive types.
- Keep primitive category, integer signedness, and fixed width distinct from physical representation or ABI layout.
- Model signed domains in a representation able to express `i64::MIN`; model unsigned domains able to express `u64::MAX`.
- Supply pointer width explicitly via `TargetProperties`; support 16/32/64-bit width fixtures. Never query `std::mem::size_of::<usize>()` or inherit host width.
- `isize`/`usize` with absent target width receive the existing SAEN-TGT-001 diagnostic only when the source uses the type; the type checker can still validate programs that do not need those types.
- Give integer literals a checked decimal-magnitude parser. Use checked accumulation into a representation that covers `u64` magnitude and signed minimum magnitude; once the value is above the greatest supported type domain, retain an overflow marker instead of a truncated value. Bound per-literal work by source bytes and never panic.

## Input validity boundary

Expose a type-check entry point taking `&Source`, `&LexOutput`, `&ParseOutput`, `&SemanticOutput`, and explicit `TargetProperties`. Verify matching source IDs, valid UTF-8, complete lexer/parser data, source-backed AST spans and node IDs, semantic status and failures, symbol/scope IDs, reference sites, function records, loop maps, and resolution targets before reading type facts.

`AnalysisStatus::Complete` is eligible. `AnalysisStatus::Incomplete` is eligible only for the exact deferred constant-call records described above. `Errors` and `Failed`, unknown deferred reasons, inconsistent side tables, unresolved references, or source mismatch block type checking. Preserve upstream semantic and syntax diagnostics; do not report successful typed output from a partial stage.

## Type checking and contextual propagation

Walk all functions, statements, and expressions through the flat AST arenas with explicit worklists and post-order frames. Do not recursively descend expression chains. Each expression type record is one of `Known(TypeId)`, `Undetermined`, or `Invalid`; invalid child results suppress dependent cascades without hiding unrelated errors.

Use the expected type from binding annotations, assignment targets, parameter positions, return annotations, and constant annotations. For arithmetic, propagate an expected integer result type into untyped literal operands; otherwise infer an exact integer type from a typed peer or default uncontextualized literal peers to `i32`. For relational/equality operators, type the operands from a typed peer or their default and return `bool`; the expected `bool` result does not become an operand integer context. Groups preserve context and the direct negative-literal exception.

Check exact types for initializers, assignments, call arguments, and return values. Check unary and binary operator signatures, conditions, and equality domains. Use the existing diagnostics: SAEN-TYP-001 through SAEN-TYP-007, SAEN-SEM-003, and SAEN-SEM-004. An unresolved direct-call name retains SAEN-SEM-002 from Phase 1.2, including a spelling declared only in the value namespace. A resolved function with wrong argument count uses SAEN-SEM-003; a resolved non-function target is invalid semantic input.

Parameters and constants are immutable; only `var` locals accept assignment. A mutability error is SAEN-SEM-004. An assignment value mismatch is SAEN-TYP-004. A call argument mismatch is SAEN-TYP-007. A return value mismatch, including `return;` in a non-unit function, is SAEN-TYP-005. Missing return completeness is SAEN-SEM-007. Conditions use SAEN-TYP-006; unsupported operators or operand combinations use SAEN-TYP-002.

## Return analysis and reachability

Compute structural flow summaries iteratively for each block. Distinguish normal fallthrough, value return, `break`, and `continue`; do not let loop transfer count as return. A `while` retains a fallthrough possibility regardless of its condition. An `if` without `else` falls through; an `if` with `else` is return-complete only if both arms return-completely.

Track a reachable flag while visiting each block. After an unconditional return, break, continue, or a conditional whose all arms unconditionally transfer, mark subsequent statements unreachable. Emit SAEN-SEM-008 warning on each unreachable statement, then check that statement's types normally. Do not remove or rewrite AST statements. A `break`/`continue` makes only the remaining portion of its current loop body unreachable; it does not make code after the loop unreachable.

## Constant evaluation

First type-check every constant expression, including all boolean operands. Then evaluate constants in source order and store typed values by constant `SymbolId`. Permit integer, boolean, unit, earlier-constant, group, unary, binary, comparison, equality, and logical forms only. Calls and other ineligible forms receive SAEN-TYP-008. Keep semantic resolution's explicit deferred-call record as evidence; do not reinterpret it as a successful name resolution.

Use checked operations against the actual declared type domain. Report out-of-domain literal values as SAEN-TYP-003; report checked constant arithmetic failure or non-constant eligibility as SAEN-TYP-008. Division/remainder by zero and signed-minimum `/` or `% -1` are caught without host overflow. Constant `&&`/`||` evaluation short-circuits, while the static type pass has already visited both operands. This module is not a general interpreter and implements no runtime arithmetic.

## Output model

Return a `TypeCheckOutput` tied to source and AST identities, with:

- `SymbolTypeMap` for parameters, constants, and local bindings;
- `ExpressionTypeMap` with known, undetermined, or invalid states;
- verified function signatures;
- typed constant values for successfully evaluated constants;
- `ReachabilityMap` for statements;
- structured diagnostics and type-detail side records for expected/observed types;
- explicit status (`Complete`, `Errors`, `Blocked`, or `Failed`) and typed fatal failure.

This is an additive side-table result. It does not mutate AST or SemanticOutput and is not HIR/MIR.

## Resource limits

Initial semantic-type limits:

| Resource | Limit | Failure behavior |
|---|---:|---|
| Total type/output records | 1,000,000 | Typed resource failure |
| Explicit expression/control-flow worklist | 1,000,000 | Typed resource failure |
| Type/semantic diagnostics | 10,000 | Typed resource failure |
| Primitive type identities | Exactly 12 | Fixed table; no source-controlled growth |
| Constant evaluation steps | 1,000,000 | Typed constant/resource failure |
| Decimal literal scan | At most the source's validated byte length | Checked magnitude; no unbounded secondary copy |

Use checked arithmetic, fallible reservations, iterative walks, and safe Rust. These operational caps are not a formal complexity proof or a promise against process-wide allocation failure. Do not change lexer, parser, or Phase 1.2 limits.

## Tests and conformance

Keep all 116 previous tests passing in debug and release. Add the ten requested test files for primitives, literals, expressions, bindings, calls, returns, reachability, constants, conformance, and resources. Cover all 12 primitive types, fixed-domain boundaries, 16/32/64 pointer-width properties, host-width independence, signed minimum contextual typing through groups, unsigned maximum, long literals, exact compatibility, every operator signature, assignments, arity and argument typing, call return types, structural return paths, unreachable statement type checking, constant eligibility, checked arithmetic, short-circuit, malformed inputs, invalid semantic maps, and limits.

Execute only the eight TYP cases and FN-003 as new official cases. Preserve 21 prior `PASS`, mark these nine as `PASS` only after their semantic facts and diagnostics/spans are asserted, and leave the other 14 `NOT_RUN`. Do not promote any EXEC case because of compile-time arithmetic evaluation.

## Acceptance criteria

1. CHECKPOINT 003 SHA and baseline inventory are verified.
2. Scope approval adopts exactly the nine authorized rules; all 21 prior rules remain approved and 14 remain proposed after this phase.
3. `saenvar-types` is integrated with internal dependencies only and forbids unsafe Rust.
4. Invalid/incomplete lexer, parser, semantic, source, AST, symbol, scope, and resolution inputs cannot produce successful type output.
5. Primitive domains and explicit target-width behavior match the existing documents without host inference or ABI claims.
6. Contextual literals, exact compatibility, bindings, operator signatures, calls, returns, and constant evaluation match the proposed rules.
7. Structural return and reachability analysis handles loops and conditionals iteratively, type-checks unreachable statements, and emits stable warning/error codes.
8. The existing 116 tests remain green; eight TYP cases and FN-003 pass; other 14 cases remain `NOT_RUN`.
9. Debug/release tests, check, fmt, Clippy, release build, and Cargo tree pass offline with no external dependencies or warnings.
10. All 60 Phase 0.5 manifest entries, `.gitattributes`, and prior artifacts remain unchanged.
11. No runtime arithmetic, target, entry validation, safety rule, HIR/MIR, backend, runtime, or code generation is added.
12. Documentation, matrices, traceability, diagnostics, gate evidence, and final report match observable results; no commit, tag, remote, push, or Phase 1.4 work is done.
