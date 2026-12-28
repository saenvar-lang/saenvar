# Phase 1.2 Owner Approval Scope

**Decision: APPROVED for the bounded name-resolution and loop-context implementation described here.** This approval adopts only SR-SCOPE-001 through SR-SCOPE-003 and SR-FN-001 through SR-FN-002 after consistency review. It does not approve SR-FN-003, any SR-TYPE, SR-EXEC, SR-SAFE, or SR-PROFILE rule, a complete RFC, or a pending technology ADR.

## Baseline

- CHECKPOINT 002 commit: `2a1ab36399a22540b97e452268984229783eeba5` on `master`.
- The baseline had 232 tracked files and a clean working tree. `git fsck --full --no-reflogs` passed.
- The existing 74 workspace tests passed in debug and release on Rust/Cargo 1.100.1 with locked offline commands.
- The conformance matrix had 16 `PASS` rows and 28 `NOT_RUN` rows.
- All 60 Phase 0.5 manifest entries matched their recorded SHA-256 and byte sizes.
- [`PHASE_1_2_BASELINE_INVENTORY.csv`](../reports/PHASE_1_2_BASELINE_INVENTORY.csv) records 290 unique paths: all 232 tracked baseline files and all manifest artifacts, with hash and Git state.

## Consistency review and owner clarification

The five rule statements are consistent with the syntax tree and the scope, binding, function, control-flow, and diagnostic proposals, with one material conflict found in the namespace wording. `CORE_0_1.md` says top-level constants and functions occupy distinct case-sensitive namespaces; `execution-model/SCOPES.md` said they shared one namespace and a cross-kind collision was an error.

The owner clarified that the namespaces are separate and a top-level constant and function may have the same spelling. This clarification is recorded as the controlling Phase 1.2 interpretation and the contradictory sentence in `SCOPES.md` is reconciled to match it. Within each namespace, duplicate declarations remain errors. Function calls look up the function namespace; value names look up constants, parameters, and local bindings.

The other reviewed points are explicit in the current proposal text:

- Parameters and the outer function body share the function's declaration scope; a parameter cannot be redeclared in that outer body block. Nested blocks, conditional branches, and loop bodies create child scopes.
- A local initializer resolves before its new binding is inserted. A nested declaration may shadow an outer declaration; same-scope duplicates do not replace the prior visible declaration.
- Constant initializers can refer only to earlier top-level constants. Function bodies can refer to all top-level constants. Constants are indexed and references resolved structurally; their expressions are not evaluated.
- Function signatures are collected before function bodies and are visible throughout the function-definition region, supporting forward direct calls and recursion.
- `break` and `continue` target the nearest enclosing `while`, including through nested blocks and conditionals.

No rule statement is broadened. The owner clarification resolves the existing namespace conflict rather than adding overloading, modules, imports, or function values.

## Approved rules

| Rule | Bounded approved behavior |
|---|---|
| SR-SCOPE-001 | Resolve values through lexical parent scopes; an out-of-scope name is not visible. |
| SR-SCOPE-002 | Introduce a local only after its initializer is resolved; allow nested shadowing and preserve the outer symbol identity. |
| SR-SCOPE-003 | Reject duplicates within one namespace and scope; diagnose unresolved value and function names. |
| SR-FN-001 | Collect top-level function signatures before bodies and resolve forward, recursive, and mutually recursive direct calls. No argument-count or type checks. |
| SR-FN-002 | Associate `break` and `continue` with the nearest enclosing `while`; diagnose either transfer outside a loop. |

## Boundaries retained

- The existing eight lexical and eight syntactic rules remain approved and unchanged.
- After these five rules are approved, 21 of the registry's 44 rules are approved and the other 23 remain `PROPOSED`.
- Only CORE01-SCOPE-001 through CORE01-SCOPE-003 and CORE01-FN-001 through CORE01-FN-002 are in this phase. CORE01-FN-003 and the other 23 cases remain `NOT_RUN`.
- SR-TYPE-005 remains proposed. `let`/`var` are classified in symbol records, but assignment permission and parameter mutability are not checked.
- SR-TYPE-006 remains proposed. Calls are resolved by function identity, but argument count and compatibility are not checked.
- SR-TYPE-008 remains proposed. Constant names are resolved according to the approved declaration visibility; constant-expression eligibility, evaluation, and values are not checked. Any visibility behavior that depends on those unapproved rules remains deferred.
- SR-EXEC-008 remains proposed; no entry-point rule is checked. SR-FN-003 remains proposed; no reachability or unreachable-code diagnostic is produced.
- No ownership, borrowing, type system, HIR/MIR/LIR, LLVM, code generation, runtime, or external dependency is authorized.

## Implementation record

The architecture, safety limits, tests, and acceptance criteria are in [`PHASE_1_2_IMPLEMENTATION_PLAN.md`](../architecture/PHASE_1_2_IMPLEMENTATION_PLAN.md). Results and any remaining limits will be recorded in [`PHASE_1_2_SEMANTIC_ANALYSIS_REPORT.md`](../reports/PHASE_1_2_SEMANTIC_ANALYSIS_REPORT.md).
