# Phase 1.2 Symbol Table Model

**Status: IMPLEMENTED WITHIN THE PHASE 1.2 OWNER APPROVAL.** Symbol identity supports bounded name resolution only; it does not imply a type system, runtime object model, or mutability checking.

## Symbol identity

Each declaration receives a deterministic, analysis-local `SymbolId`. IDs are stable for one source traversal and index the `SemanticOutput` symbol table; they are not persistent across edits or separate analyses. A symbol records:

- `SymbolKind`: constant, function, parameter, immutable binding, or mutable binding.
- `Namespace`: value or function.
- Owning `ScopeId`.
- Declaration and name spans tied to the source.
- The originating AST declaration node.
- A visibility flag; a duplicate declaration is retained as a record but is not selected for lookup.

Text spelling locates a declaration within a namespace and scope. Spelling alone is not symbol identity.

## Namespaces and lookup

The module has separate, case-sensitive namespaces:

| Namespace | Declarations | Use sites |
|---|---|---|
| Value | Top-level constants, parameters, local `let`, local `var` | Name expressions and assignment targets |
| Function | Top-level function declarations | Direct-call callees |

The same spelling may occur once in both namespaces. Duplicate names in the same namespace and scope are rejected. Function names are not first-class values. A value lookup does not resolve to a function, and a direct-call lookup does not resolve to a constant or local.

Function signatures are collected before function bodies. Therefore direct calls may refer forward and may be recursive. No overload selection, argument-count checking, or argument-type checking occurs.

## Declaration points

Parameters are entered in function source order. The function's outer body reuses the parameter scope, so a local cannot redeclare a parameter there. A local initializer is resolved before the binding is inserted. A duplicate local initializer is still traversed before duplicate detection, and the earlier declaration remains visible for error recovery.

Top-level constants are handled in source order: an initializer may resolve earlier constants but not itself or later constants. Function bodies see the complete set of top-level constants. The analyzer records constant-name references but does not evaluate values. Calls in constant initializers remain explicitly deferred under unapproved SR-TYPE-008.

## Resolution records

Every recorded reference preserves its AST site, namespace, source name span, and one of:

- `Resolved(SymbolId)` — a declaration was found in the required namespace.
- `Unresolved` — no declaration was visible; SAEN-SEM-002 is emitted.
- `Deferred(reason)` — an unapproved rule controls interpretation; this prevents complete semantic success.

Duplicate declarations emit SAEN-SEM-001 with a primary span at the later name and a secondary span at the earlier name. These diagnostics preserve source identity and half-open byte spans from the lexer/AST pipeline.
