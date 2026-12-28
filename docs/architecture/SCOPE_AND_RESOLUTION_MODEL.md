# Phase 1.2 Scope and Resolution Model

**Status: IMPLEMENTED WITHIN THE PHASE 1.2 OWNER APPROVAL.** This model implements the approved lexical visibility, declaration-point, duplicate-name, direct-call, and nearest-loop rules.

## Scope tree

Each `Scope` has a deterministic `ScopeId`, optional parent, source span, AST owner, and declaration IDs in source order. The module scope owns top-level declarations. Each function has one scope for its parameters and outer body. Nested blocks, each `if` branch, and each `while` body use child scopes.

Value lookup searches the current scope and then its parents until it finds the nearest visible declaration. Declarations in closed child scopes are not visible to later code outside those scopes. Function lookup uses the separately collected module function namespace.

## Shadowing and duplicates

For `let name = initializer`, the analyzer resolves `initializer` first and then inserts `name`. If an outer declaration with that spelling is visible, the initializer resolves to the outer declaration. The newly inserted inner declaration has a different `SymbolId` and is then selected by subsequent references in that scope.

Nested scopes may shadow outer declarations. A second declaration with the same spelling in one namespace and scope is a duplicate, not shadowing. The later declaration receives SAEN-SEM-001; the diagnostic identifies its name as primary and the previous declaration's name as secondary. The prior declaration remains the visible one for deterministic recovery.

Top-level constants and functions are distinct namespaces. Same-spelling constant/function pairs are allowed. Parameters and local bindings share the value namespace. No name is resolved across namespaces as a fallback.

## Function and constant visibility

All function symbols are collected before body analysis. Direct call sites therefore resolve forward functions and recursive calls without following callee bodies. Function identifiers are not ordinary value expressions.

Constants are processed in source order. A constant initializer sees prior constants; the new constant becomes available only after that initializer. Function bodies see all top-level constants. Structural references are recorded without evaluating constant expressions. A call in a constant initializer is deferred because SR-TYPE-008 remains proposed.

## Loop target map

The statement walker keeps an explicit stack of active `while` statement IDs. A `break` or `continue` maps to the top ID. An `if` or nested block does not change the active loop. Entering a nested `while` temporarily replaces the nearest target; leaving it restores the enclosing target. Each function starts with an empty loop stack.

Outside a loop, the transfer maps to `OutsideLoop` and emits SAEN-SEM-005 over the keyword span. The map is a side table over the existing AST; it is not a control-flow graph and does not perform reachability or termination analysis.

## Invalid input boundary

Resolution is attempted only after validation of the matching source, lex output, parse output, and full AST. Upstream errors, invalid spans or node indices, parser recovery nodes, and inconsistent or orphan arena records prevent semantic success. The analyzer returns typed failure or preserves upstream diagnostics instead of exposing a successful result from partial input.
