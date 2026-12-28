# Phase 1.3 Owner Approval Scope

**Decision: APPROVED for the bounded static type-checking and constant-evaluation work described here.** This decision adopts SR-TYPE-001 through SR-TYPE-008 and SR-FN-003 after review of the existing Core 0.1 documents. It preserves all 21 rules approved in earlier phases. It does not approve SR-EXEC-001 through SR-EXEC-007 as runtime rules, SR-EXEC-008, SR-SAFE-001 through SR-SAFE-005, SR-PROFILE-001, a complete RFC, or a pending technology ADR.

## Baseline

- CHECKPOINT 003 commit: `5b72e0ebb43ab8d2cb62ca41ef59f07f40ed8d39` on `master`.
- The baseline has 262 tracked files and a clean working tree. `git fsck --full --no-reflogs` exits 0. It reports five dangling blobs from the prior checkpoint's staged text normalization; no dangling commit or tree and no repository corruption were observed.
- The existing 116 tests pass in debug and release on isolated Rust/Cargo 1.100.1.
- The conformance matrix has 21 `PASS` and 23 `NOT_RUN` rows.
- All 60 Phase 0.5 manifest entries match their recorded SHA-256 and byte sizes.
- [`PHASE_1_3_BASELINE_INVENTORY.csv`](../reports/PHASE_1_3_BASELINE_INVENTORY.csv) records 320 unique baseline paths: 262 tracked files and all 60 experimental manifest paths, with overlaps deduplicated.

## Consistency review

The reviewed type, binding, function, control-flow, expression, operator, integer, scope, and diagnostic documents provide a consistent bounded specification for the nine authorized rules. No material contradiction requires a specification change.

The following interpretations follow existing text and do not broaden it:

- Integer literal magnitudes are mathematical values until a type context is known. A bare positive literal without context defaults to `i32` only if in range. The special signed-negation literal rule applies after removing any number of parenthesized `Group` nodes around the direct literal operand; it does not apply through another operation or to a typed variable.
- An expected integer result type propagates to untyped integer literals in arithmetic operands. Without such a result context, an untyped literal can adopt the other operand's integer type; two untyped integer operands default to `i32`. Existing typed values are never converted.
- Relational operators require equal integer types. Equality/inequality require one identical primitive type, including `bool` and `unit`. Boolean logical operators require `bool` operands. Conditions require `bool`.
- Parameters and constants are not assignable. A `let` is immutable; a `var` is assignable only with the exact existing type. Annotations and function signatures retain the explicit types already represented in the AST and symbol table.
- An unresolved direct-call name retains the already-approved SAEN-SEM-002 result, including a spelling declared only in the value namespace. A resolved function with wrong arity uses SAEN-SEM-003; an argument type mismatch uses SAEN-TYP-007. A resolved non-function target is an invalid semantic side table and fails the input boundary.
- A function is return-complete only when every structural path returns a value. An `if` requires an `else` and both branches complete. A `while` does not establish return completeness. `return;` is valid only for a `unit` function; incompatible return values use SAEN-TYP-005 and a non-unit function that may fall through uses SAEN-SEM-007.
- Each statement in an unreachable suffix receives SAEN-SEM-008 with warning severity, while the statement remains type checked. This chooses one diagnostic per unreachable statement from the documented non-normative diagnostic grouping options.
- Calls are not constant expressions. Constant evaluation is limited to the listed literals, earlier constants, grouping, and operators. All expression operands are statically type checked, including operands skipped by constant `&&`/`||` evaluation; evaluation itself short-circuits.
- Checked arithmetic rules SR-EXEC-001 through SR-EXEC-007 are used only by constant evaluation. No runtime arithmetic operation, runtime `ArithmeticFailure` handling, or CORE01-EXEC case is implemented or promoted.
- `isize`/`usize` domains come only from explicit `TargetProperties`; they never inherit host `usize`. The type crate supports 16-, 32-, and 64-bit pointer-width property fixtures. These are evaluator configurations, not approved targets or ABI claims.

## Approved rules

| Rule | Bounded approved behavior |
|---|---|
| SR-TYPE-001 | Give each primitive type its exact abstract domain and operations. Derive `isize`/`usize` domains from an explicit pointer-width property. |
| SR-TYPE-002 | Contextually type integer literals when an expected integer type exists; otherwise default to `i32` only if representable. Preserve the parenthesized negative-literal exception. |
| SR-TYPE-003 | Require exact type identity for already-typed values; add no implicit conversions. |
| SR-TYPE-004 | Enforce the specified boolean conditions, unary operators, logical operators, comparisons, and primitive equality signatures. |
| SR-TYPE-005 | Enforce initialized binding types and reassignment permission for mutable local `var` only. |
| SR-TYPE-006 | Check direct-call arity, argument types, contextual literal arguments, and return type of the call. |
| SR-TYPE-007 | Check return value types and structural return completeness for non-unit functions. |
| SR-TYPE-008 | Reject ineligible constant expressions and evaluate eligible constants using checked arithmetic and boolean short-circuit. |
| SR-FN-003 | Diagnose statements after unconditional transfer as unreachable, continue checking their types, and preserve warning severity. |

## Explicit boundaries

- The semantic analyzer's `Incomplete` output is accepted only when its deferred records are exactly `Deferred(ConstantInitializerCall)`, its source identity and maps validate, and there are no upstream or semantic errors. Those calls are then rejected under SR-TYPE-008. Other semantic failures or deferred reasons block type checking and are preserved.
- Static signatures for arithmetic operations do not approve their runtime behavior. SR-EXEC-001 through SR-EXEC-007 remain `PROPOSED`, and their official cases remain `NOT_RUN`.
- The target-width property model does not approve ADR-0005, a native target, layout, calling convention, or backend.
- SR-EXEC-008 entry-point checking remains proposed. No main signature is singled out for approval or rejection by this phase.
- SR-SAFE-001 through SR-SAFE-005 and SR-PROFILE-001 remain proposed. No ownership, borrowing, pointers, references, or profile claims are implemented.
- The type output is a source-linked side-table result. It does not replace the AST and is not HIR or MIR.

After approval, 30 of the registry's 44 rules are approved and 14 remain `PROPOSED`. The eight lexical, eight syntactic, and five prior semantic cases remain passing. This phase adds only CORE01-TYP-001 through CORE01-TYP-008 and CORE01-FN-003; the other 14 cases remain `NOT_RUN`.

## Implementation record

The architecture, tests, resource limits, and gates are in [`PHASE_1_3_IMPLEMENTATION_PLAN.md`](../architecture/PHASE_1_3_IMPLEMENTATION_PLAN.md). Results will be recorded in [`PHASE_1_3_TYPE_SYSTEM_REPORT.md`](../reports/PHASE_1_3_TYPE_SYSTEM_REPORT.md).
