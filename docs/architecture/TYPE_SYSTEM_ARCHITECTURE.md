# Phase 1.3 — Type System Architecture

**Scope:** the bounded Core 0.1 static type checker authorized for SR-TYPE-001 through SR-TYPE-008 and SR-FN-003. This document does not approve runtime execution rules, a target ABI, or code generation.

## Pipeline boundary

`saenvar-types` consumes one `Source`, its `LexOutput`, `ParseOutput`, `SemanticOutput`, and explicit `TargetProperties`. It verifies source identity, the complete token/EOF shape, parser and semantic status, symbol and scope IDs, AST reference sites, deferred reasons, and loop-target records before reading semantic facts.

Lexer/parser errors and semantic errors block type checking and remain separately available in `TypeCheckOutput`. Complete semantic output is accepted. Incomplete semantic output is accepted only when every deferred reference is `Deferred(ConstantInitializerCall)` and all other input records validate. Those calls receive SAEN-TYP-008; they are never treated as successful name resolutions.

## Primitive model

`TypeId` identifies exactly `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `isize`, `usize`, `bool`, and `unit`. `PrimitiveInfo` distinguishes category, signedness, and fixed value width. `IntegerDomain` defines mathematical ranges independently from physical layout.

`isize` and `usize` require an explicit `PointerWidth` property. The implementation accepts 16-, 32-, and 64-bit property fixtures. It does not query the host width or claim a supported native target, layout, or ABI. Missing width uses SAEN-TGT-001.

## Type-check output

The checker adds source-linked side tables without changing the AST:

- `symbol_types` is indexed by the existing `SymbolId`.
- `expression_types` is indexed by the existing `ExprId` and holds `Known`, `Undetermined`, or `Invalid`.
- `function_signatures` retains the resolved function symbol, AST item index, exact parameter types, and result type.
- `constant_values` is indexed by `SymbolId` and is populated only after successful evaluation.
- `reachability` is indexed by `StmtId`.
- `diagnostics` and `details` carry stable diagnostic IDs, spans, severity, expected/observed type facts, and related declarations when applicable.

`Complete` means the authorized type and constant checks completed without errors; an unreachable warning may still be present. `Errors` means checking completed and found source errors. `Blocked` means a preceding source/syntax/semantic error prevented this stage. `Failed` means an invalid input record or resource/invariant failure prevented a complete result. None of these results is an HIR or MIR.

## Context and compatibility

Bindings, constants, parameters, calls, returns, and arithmetic operands supply expected types. Integer tokens remain mathematical magnitudes until a context is available. A context-free literal defaults to `i32` only if representable. A directly negated literal can represent the signed minimum after removing only parenthesized groups; the exception does not cross another operator or a typed name.

Arithmetic result context propagates to literal operands. Without a result context, an untyped arithmetic literal may adopt a typed integer peer; otherwise uncontextualized literals default to `i32`. Existing typed values are never converted. Relational operands require one exact integer type; equality permits one exact primitive type; boolean operators and conditions require `bool`.

The scanner uses explicit expression work items over the parser's flat arenas. A delayed operand-context task allows a literal to adopt the type of a complex typed peer without recursive descent. Invalid children become `Invalid` and suppress dependent cascades.

## Calls and bindings

All function signatures are collected before function bodies are checked. Direct calls retain the symbol selected by `saenvar-sema`; no body is expanded per call. Arity uses SAEN-SEM-003, argument type mismatch uses SAEN-TYP-007, and the call expression's type is its declared result.

Local bindings are processed in source order. Their initializer is checked before the local `SymbolId` receives a type. An annotated initializer must match exactly; an unannotated initializer adopts its determined type. Only `var` is assignable. Parameters and constants are immutable; assignment permission uses SAEN-SEM-004 and assignment value mismatch uses SAEN-TYP-004.

## Diagnostics

The stage uses existing identifiers only: SAEN-SEM-003, SAEN-SEM-004, SAEN-SEM-007, SAEN-SEM-008, SAEN-TYP-001 through SAEN-TYP-008, and SAEN-TGT-001. It preserves upstream diagnostics and associates expected/observed facts in a typed detail side table. Messages are explanatory and are not stable API keys. See [`DIAGNOSTICS.md`](../../specification/DIAGNOSTICS.md).

## Limits and exclusions

The checker caps the combined input record count, expression/control-flow worklists, diagnostics, and total constant evaluation steps at 1,000,000, 1,000,000, 10,000, and 1,000,000 respectively. Decimal scans are bounded by validated source bytes and use checked magnitude accumulation. Worklists use iterative traversal for expressions, blocks, and constant evaluation. Allocation failures become typed failures where the API owns the allocation.

The limits are operational ceilings, not a formal complexity proof or an absolute process-memory guarantee. Runtime arithmetic is not evaluated. There are no casts, general inference, ownership/borrowing, entry-point checks, HIR/MIR, backend, runtime, or code generation.
