# Native Code Generation Architecture

## Scope

Phase 1.5 adds an experimental, optional native object backend. The backend accepts only verified Saenvar Core IR, targets `x86_64-pc-windows-msvc`, and emits COFF objects. It does not compile an autonomous Saenvar executable and does not define source-level startup or a public ABI.

## Crate boundaries

- `saenvar-codegen` (`compiler/backend/core`) owns target, optimization, object, capability, request, result, and error types. It has no LLVM dependency and forbids unsafe Rust.
- `saenvar-backend-llvm` (`compiler/backend/llvm`) implements the internal backend contract. Its default feature set does not link LLVM. The explicit `llvm` feature enables the narrow C API adapter.
- `saenvar-ir` remains an LLVM-independent, verified input. The backend calls the Core IR verifier again at its boundary.
- Lexer, parser, semantic analysis, type checking, and Core IR do not depend on either backend crate.

The enabled dependency direction is frontend → semantic/type analysis → Core IR → backend contract → optional LLVM adapter. There is no dependency back from frontend or Core IR to LLVM.

## Emission flow

1. Reject unsupported target and pointer-width requests.
2. Reverify the module against its `Source`; reject invalid provenance or CFG before LLVM lowering.
3. Check bounded function and work counts.
4. Create a private LLVM context, module, builder, target machine, and data layout for the requested target.
5. Predeclare private function symbols and signatures, then lower blocks and edges in IR order.
6. Verify LLVM IR. For O2, run LLVM's `default<O2>` pipeline and verify again.
7. Write requested textual IR evidence and emit a COFF object to a temporary path.
8. Rename the complete temporary object to its requested output path only after successful emission.

The text printer is diagnostic evidence only. It is not an interchange format or stable public API.

## Lowering

Primitive Saenvar type identity is retained when choosing integer width and signed or unsigned operations. `bool` is represented as `i1`; `unit` has no data value. `isize` and `usize` lower to 64-bit values only after the IR's explicit target-width property has matched the target data layout.

Mutable slots use private LLVM storage. `MergeValue` becomes a phi node with the actual LLVM predecessor blocks. The Core IR's branch structure carries short-circuit behavior and evaluation order. Checked arithmetic and calls branch through explicit success and failure paths; no overflow flags or unchecked fallback are introduced.

Functions use a private status-return convention described in [INTERNAL_CALL_CONTRACT.md](INTERNAL_CALL_CONTRACT.md). The test harness is the only caller authorized in this phase.

## Limits and failure behavior

The adapter limits a module to 100,000 functions and an estimated 8,000,000 blocks/instructions/terminators. Work estimates use checked `usize` addition. IR verification precedes allocations in LLVM. LLVM failures, unsupported requests, malformed IR, output I/O errors, and resource-limit failures return structured codegen errors. An object path that already exists is not overwritten.

These are operational limits, not a formal complexity proof or an absolute memory-safety guarantee. LLVM itself remains an external native dependency.

## Deliberate exclusions

There is no CLI driver, linker integration for the Saenvar compiler, runtime, executable startup, `main` validation, public FFI, other target, JIT, interpreter, VM, optimizer owned by Saenvar, or machine-code API. The native harness links test objects only.
