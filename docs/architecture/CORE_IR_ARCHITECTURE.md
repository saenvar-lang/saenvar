# Saenvar Core IR Architecture

**Status: IMPLEMENTED FOR THE BOUNDED PHASE 1.4 SUBSET.** This document describes the observed `saenvar-ir` crate. The IR is project-owned and backend-independent. Its inspection printer is neither a stable syntax nor a serialization format.

## Crate and dependency direction

`compiler/ir` contains the internal `saenvar-ir` crate. It depends on the five internal frontend, semantic, and type crates and has no external dependency. The dependency graph remains acyclic. `#![forbid(unsafe_code)]` applies to the crate. Existing `compiler/ir/hir`, `mir`, and `lir` directories remain reserved and are not separate implemented representations.

## Module model

An `IrModule` records the source identity and byte length, explicit `TargetProperties`, typed top-level constants, and source-ordered functions. It does not require `main`. Top-level constant and function identities use their semantic `SymbolId`s. Function-local `BlockId`, `ValueId`, and `SlotId` values are deterministic indexes within one generated module/function and are not stable across compilations.

Each function carries its typed parameter values, result type, value-type table, virtual slots, entry block, and ordered basic blocks. Source-derived instructions and terminators retain byte spans. Synthetic block records may have no span rather than claiming a source location that was not written.

The Core 0.1 type set is exactly `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `isize`, `usize`, `bool`, and `unit`. `isize`/`usize` use the explicit width stored in the type-check result. No host-width, physical layout, register, stack-address, or ABI assumption is introduced.

Mutable source bindings use typed virtual slots associated with semantic symbols. Immutable bindings and parameters can remain values. A slot is an abstract value location; it is not a machine address or physical stack location. Short-circuit merges use a typed `MergeValue` with an explicit predecessor/value list.

## Control flow

Blocks end in `Jump`, `Branch`, `Return`, or `ArithmeticFailure`, or in a checked operation/call that names success and failure successors. A successful checked operation result is defined by a `SuccessResult` in the success block. Its failure block contains no normal result. `break` targets the matching while exit and `continue` targets its condition block. Statements after a source-level unconditional transfer are not connected as executable IR.

`&&` and `||` are lowered to branches. The right operand is placed on only the required edge; the short path creates the literal result and a merge selects the two path values. No eager boolean binary operation is emitted.

## Implemented operation boundary

The IR represents integer arithmetic, comparisons/equality, boolean negation, calls, loads/stores, constants, and control flow for the validated frontend subset. Checked arithmetic and call-failure edges structurally represent selected candidate execution obligations. They do not implement or approve runtime behavior. No optimizer, interpreter, VM, backend adapter, native artifact, or runtime exists in this crate.

## Determinism and resource controls

IDs are assigned in source and explicit traversal order. The printer walks module, function, block, and instruction vectors in insertion order. Named limits for functions, blocks, values, slots, instructions, edges, and work are in `compiler/ir/src/limits.rs`. These are operational caps and test targets, not a proof of complexity or a guarantee against process-wide allocation failure.
