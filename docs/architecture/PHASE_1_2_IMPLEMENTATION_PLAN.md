# Phase 1.2 — Semantic Analysis and Name Resolution Plan

**Status: APPROVED IMPLEMENTATION PLAN.** This plan covers only SR-SCOPE-001 through SR-SCOPE-003 and SR-FN-001 through SR-FN-002. The bounded approval and namespace clarification are recorded in [`PHASE_1_2_OWNER_APPROVAL_SCOPE.md`](../decisions/PHASE_1_2_OWNER_APPROVAL_SCOPE.md).

## Baseline and evidence

- Baseline commit: `2a1ab36399a22540b97e452268984229783eeba5`, branch `master`.
- Baseline state before this phase's inventory and planning documents: 232 tracked files, clean working tree, no remote; `git fsck --full --no-reflogs` passed.
- `cargo test --workspace --all-targets --locked --offline` and its release-profile equivalent both passed all 74 existing tests.
- The matrix contains 16 existing `PASS` cases and 28 `NOT_RUN` cases. All 60 Phase 0.5 manifest paths match recorded size and SHA-256.
- The baseline inventory is [`PHASE_1_2_BASELINE_INVENTORY.csv`](../reports/PHASE_1_2_BASELINE_INVENTORY.csv), tied to the commit above.

## Scope and specification boundary

The implementation covers lexical value scopes, symbol identity, same-scope duplicate detection, unresolved names, function signature collection and direct-call resolution, and nearest-loop transfer targets. The owner resolved the only material specification contradiction: function names and top-level constant names are separate case-sensitive namespaces, and cross-kind same-spelling declarations are permitted. The wording in `specification/execution-model/SCOPES.md` has been reconciled with `CORE_0_1.md`.

Parameters and the outer function-body block share a scope. Nested blocks and each `if` branch and `while` body create child scopes. A local initializer is walked before the new symbol enters the current scope. Top-level constant initializers see earlier constants; function bodies see all constants. Function signatures are collected before resolving bodies.

This phase does not implement types, assignment permission, call arity, constant evaluation, entry-point validation, control-flow reachability, ownership, IR, or code generation. If a constant-expression or visibility question depends on SR-TYPE-008 or another unapproved rule, the result remains explicitly deferred.

## Crate and dependency architecture

Add one crate, `compiler/semantic`, package `saenvar-sema`, to the root workspace:

```text
saenvar-lexer ─┬─> saenvar-ast ─┐
               └─> saenvar-parser ─┴─> saenvar-sema
```

`saenvar-sema` depends only on the three internal crates `saenvar-lexer`, `saenvar-ast`, and `saenvar-parser`. There are no external crates, LLVM dependencies, or unsafe blocks. Existing experimental directories remain outside the workspace.

Organize the crate into `analyzer`, `symbol`, `scope`, `namespace`, `resolution`, `declarations`, `functions`, `control_flow`, `diagnostics`, and `limits` modules. One crate is sufficient because all components share one analysis invocation and result model.

## Safe frontend input boundary

Expose an analyzer entry point that takes `&Source`, `&LexOutput`, and `&ParseOutput`. Before declaration collection or traversal, validate:

1. Source bytes are valid UTF-8.
2. Lexing completed, has no lexical error diagnostics, and every token span is ordered, in bounds, and tied to `source.id()`, with exactly one final EOF.
3. Parsing has no fatal failure or syntax diagnostic, contains a tree, and the tree's source ID equals `source.id()`.
4. Every AST span belongs to that source and can be sliced; all arena references are in range; no item, statement, or expression is an error node.

The AST crate currently offers indexed accessors but no arena iterators. Add read-only iterators for blocks, statements, and expressions so the semantic preflight can validate the full arenas, including orphan nodes, without exposing mutable storage. A lexical diagnostic or fatal lexer failure blocks semantic success even if recovery left a token sequence that the parser could accept. Return prior-stage diagnostics in separate collections and keep the analysis status non-successful on any upstream error.

## Data model

- `SymbolId` and `ScopeId` are typed, zero-based identities allocated deterministically in source traversal order for each analysis.
- Each `Symbol` records `SymbolKind`, `Namespace`, owning `ScopeId`, declaration span, name span, and an AST origin. Kinds are constant, function, parameter, immutable local, and mutable local.
- `Namespace::Function` contains only top-level function declarations. `Namespace::Value` contains top-level constants, parameters, and locals. Namespace is part of each lookup key.
- Each lexical `Scope` records its ID, optional parent, source span, AST owner, and declarations in source order. A lexical lookup walks parents iteratively and returns the nearest matching value declaration. The module's function namespace is collected separately.
- The `ResolutionMap` is a deterministic side table keyed by reference site: name expression, direct-call callee, or assignment target. Each record explicitly contains `Resolved(SymbolId)`, `Unresolved`, or `Deferred` when an unapproved constant-expression rule controls interpretation.
- The `LoopTargetMap` associates each `break`/`continue` statement ID with the nearest `while` statement ID or an explicit outside-loop result.
- `SemanticOutput` retains the source ID, symbol and scope tables, reference and loop maps, lexical/parser diagnostics, semantic diagnostics, and a typed fatal failure. It exposes success only when input validation and all authorized semantic passes completed with no errors. Error/deferred records cannot be reported as successful resolution.

## Analysis passes

1. **Input validation:** validate lexical/parser outputs and AST structure; stop before semantic passes on invalid or recovered inputs.
2. **Module declarations:** traverse top-level constants in source order. Resolve structural constant-name references against earlier value declarations, then insert each constant. Collect all function signatures in their separate namespace before traversing any function body. Same spelling across the function and constant namespaces is allowed; duplicates within one namespace produce SAEN-SEM-001.
3. **Function scopes:** create one scope per function. Insert parameters in source order. The outer body reuses that scope so a local cannot redeclare a parameter. Nested blocks, branches, and loop bodies create child scopes.
4. **Statement and expression resolution:** visit statements in source order. For a local binding, resolve its initializer first, then allocate and insert its symbol. Resolve ordinary names in the value namespace and callees in the function namespace. Do not check types, assignment mutability, or call arity.
5. **Loop context:** walk block contents with an explicit loop-target stack. Enter a target when visiting a `while` body; each transfer records the top target. The stack is local to a function and cannot leak between functions.
6. **Finalize:** return an explicit complete/error/incomplete result. No AST node is rewritten and no HIR/MIR is created.

Duplicate declarations receive a primary span at the later name and a secondary span at the previous declaration. The original declaration remains the one visible for error recovery. Unresolved references use the name span. A duplicate declaration's initializer is resolved before the duplicate is rejected, consistent with declaration-point visibility.

## Diagnostics

Reuse the existing meanings: SAEN-SEM-001 for a duplicate in one namespace/scope, SAEN-SEM-002 for an unresolved name, and SAEN-SEM-005 for `break`/`continue` outside `while`. Add only these three variants to the shared diagnostic-code enum, preserving every existing lexical and parser ID. Use error severity and primary/secondary spans from the original source. Do not add type, arity, mutability, entry-point, constant-evaluation, or reachability diagnostics.

## Resource and safety limits

The analyzer is iterative for statement and expression traversal, including long left-associative expression chains. Initial caps are:

| Resource | Limit | Failure |
|---|---:|---|
| Symbols | 1,000,000 | typed symbol-limit failure |
| Scopes | 1,000,000 | typed scope-limit failure |
| Resolutions and loop-target entries | 1,000,000 combined | typed reference-limit failure |
| Semantic diagnostics | 10,000 | typed diagnostic-limit failure |
| Explicit traversal worklist | 1,000,000 entries | typed traversal-limit failure |

Use checked counters and `try_reserve` for vectors and hash maps. IDs remain deterministic because output ordering comes from source traversal, not hash-map iteration. These are operational bounds, not a proof of asymptotic complexity or a promise against process-wide allocation failure. Do not change lexer/parser limits.

## Test plan

Keep all 74 existing tests passing in debug and release. Add the nine requested test files for symbol IDs, scopes, reference resolution, function collection, loop context, diagnostics, five official cases, end-to-end composition, and resources.

Cover exact shadow-initializer identity; same-scope duplicates and nested shadowing; parameter/outer-block collisions; earlier-only constant initializer references and all-constant function visibility; forward, direct recursive, and mutual calls; cross-kind top-level same names; unresolved references after scope exit; nearest targets in nested loops and conditionals; transfer isolation between functions; exact primary/secondary spans; lexical recovery/error nodes/source mismatch/invalid arena IDs; and large flat expression traversal under a timeout. Assert that assignment mutability, argument counts, and type compatibility are not diagnosed.

Each of CORE01-SCOPE-001, CORE01-SCOPE-002, CORE01-SCOPE-003, CORE01-FN-001, and CORE01-FN-002 must assert its symbol/resolution/scope/loop result in addition to its outcome, diagnostic code, and span. Do not change CORE01-FN-003. Update only these five matrix rows after actual execution.

## Acceptance criteria

1. The namespace clarification is present in the bounded approval record and the conflicting `SCOPES.md` phrase matches it.
2. The `saenvar-sema` crate builds in the existing workspace with only internal dependencies and forbids unsafe Rust.
3. Invalid lexer/parser outputs, source identity mismatches, error nodes, invalid spans, and bad AST IDs cannot produce semantic success.
4. Symbol IDs, scope IDs, declaration-point visibility, shadowing, duplicates, unresolved names, and function lookup match the approved rules.
5. Forward/recursive calls resolve without type or arity checks; transfers target the nearest loop or receive SAEN-SEM-005.
6. The 74 existing tests remain passing, five new official cases pass, and the other 23 cases remain `NOT_RUN`.
7. Debug/release tests, workspace check, fmt, Clippy with warnings denied, and release build pass offline; Cargo tree contains no external dependency.
8. All 60 Phase 0.5 manifest entries and the baseline remain unchanged; `.gitattributes` is unchanged.
9. The registry has exactly 21 approved and 23 proposed rules; no type, reachability, entry, safety, IR, or backend feature is implemented.
10. Documentation, test mappings, diagnostic IDs, and report match observable implementation. No commit, remote, push, or Phase 1.3 work is performed.
