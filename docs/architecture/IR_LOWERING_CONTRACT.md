# Core IR Lowering Contract

## Entry point and result

`saenvar_ir::lower(source, lex, parse, semantic, typed)` accepts the existing source and four frontend stage results and returns `Result<IrModule, Vec<IrError>>`. A module is returned only after `saenvar_ir::verify` accepts it. A failure has a structured internal `IrErrorKind` and optional source span; this phase does not add a source-language diagnostic identifier.

## Input checks

Lowering requires valid UTF-8, complete tokens ending in the source's zero-width EOF, valid ordered token spans, no upstream error diagnostics, a complete parse tree tied to the source, a complete semantic result, and a complete type-check result. It checks each AST arena entry and its references iteratively, rejects error nodes, duplicate/orphan node reachability, invalid spans, unresolved/deferred semantic references, stale symbol origins, invalid loop targets, and inconsistent type tables/signatures/constants. Type-check diagnostics must retain the exact prior-stage diagnostic lists. Warnings are allowed.

The AST is read-only. The lowerer uses semantic symbol identities for local references, constants, and direct callees. A matching source byte sequence does not replace matching `SourceId` provenance.

`TypeCheckOutput` retains the explicit `TargetProperties` used by `check_types`. Lowering copies those properties to the module and never queries host pointer width. This field was added because the pre-Phase-1.4 output accepted the properties but did not retain them.

## Translation

Top-level constants use evaluated values from the type checker. Functions use collected, verified signatures and parameter symbol IDs. Integer, boolean, and unit literals become typed values. Resolved constants become typed constants; local immutable bindings and parameters map to values, while mutable bindings use virtual slots. Assignments evaluate the right-hand value before storing.

Expression tasks use an explicit post-order worklist. Binary operands and call arguments are scheduled left-to-right. Integer add/subtract/multiply/divide/remainder and non-literal signed negation terminate their block with success and failure edges. Direct calls preserve ordered arguments and have a failure edge. A success result is introduced only in its success block. `&&` and `||` create branch-specific blocks and a typed merge. Comparisons and boolean negation are typed non-failing instructions.

`if`/`else` creates explicit branches and joins only when some arm can fall through. `while` creates condition, body, and exit blocks. The semantic loop-target mapping selects the target for each transfer. Unit fallthrough receives an implicit unit return; a non-unit function that falls through is rejected. No `main` check occurs.

## Failure and limitations

Invalid or incomplete input produces no usable module. Lowering failures are not source-language execution failures. Resource and allocation errors remain distinct structured IR error kinds. The crate does not evaluate executable expressions or simulate any generated control flow.
