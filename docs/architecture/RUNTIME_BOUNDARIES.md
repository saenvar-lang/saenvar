# Runtime and Library Boundaries

**Status: PROPOSED.** The layered model is a hypothesis for later specification and dependency validation.

## Candidate layers

```text
Language Primitives
  -> Compiler-Generated Support (only when required by selected semantics)
  -> Core Library
  -> Optional Allocation Facilities
  -> Hosted Standard Library
  -> Optional High-Level Runtime
```

Platform services and startup code form explicit target/environment dependencies alongside these layers. A layer may depend on lower layers only through defined interfaces. The names are conceptual; they do not establish package boundaries or public APIs.

| Layer | Candidate responsibility | Candidate dependency boundary |
|---|---|---|
| Language primitives | Operators, control flow, types, and intrinsic semantics defined by the language. | Must not require a general-purpose runtime unless a language rule explicitly says so. |
| Compiler-generated support | Helper routines or metadata required by emitted operations, such as arithmetic helpers or initialization calls. | Must be enumerated by target and operation; it is not automatically a full runtime. |
| Core library | Small foundational types and routines suitable for multiple environments. | Must document whether each routine is freestanding-safe and what target services it needs. |
| Allocation facilities | Allocator interfaces and optional allocation implementations. | No allocation should be implied by a type or operation without a specified rule; allocator source and ownership must be explicit. |
| Hosted standard library | OS-backed I/O, files, networking, processes, and other hosted services. | Requires platform interfaces and libraries; excluded from minimal freestanding programs. |
| Optional high-level runtime | Higher-level facilities such as managed task scheduling or dynamic services, if ever designed. | Entirely optional in this proposal and not a prerequisite for the language core. |
| Platform services and startup | Entry point, OS calls, TLS, process arguments, device or boot services. | Chosen per environment/ABI and explicitly linked. |

## Hosted and freestanding expectations

| Concern | Hosted candidate | Freestanding candidate |
|---|---|---|
| Startup | Platform CRT or explicitly selected startup object and system ABI. | User/target-provided entry code, linker layout, and initialization contract. |
| Core facilities | May use hosted services through the standard library. | Only routines verified to avoid unavailable OS services. |
| Allocation | Optional allocator implementation may obtain memory from OS services. | Allocator must be provided by the program/platform or omitted. |
| Failures and panic | May report through platform I/O or a configured handler. | Requires explicit handler/halt policy; no implicit console or process exit. |
| Atomics | Depends on target support and runtime/library implementation. | Must match hardware and selected target; helper calls may still be needed. |
| Linking | System libraries, startup, and backend helper symbols may be needed. | Linker script/target policy and helper-symbol availability must be listed. |

Freestanding is an environment contract, not a synonym for no support code. “No mandatory runtime” means a minimal program should not require a complete general-purpose language runtime; compiler helpers, startup objects, core routines, or user-provided services may still be necessary and must be disclosed.

## Cross-cutting questions

- **Panic and failures:** decide whether a panic is a language primitive, library facility, handler hook, or some combination. Hosted reporting must not be assumed in freestanding mode.
- **Bounds checking:** define which checks are mandatory, when they can be elided, and whether failures call support code. Disabling a check does not establish safety.
- **Stack unwinding:** decide whether unwinding is supported, which ABI tables are emitted, and what runtime it requires. A no-unwind profile may have different failure behavior.
- **Initialization/finalization:** define global initialization, TLS, destructors, and ordering separately for each environment.
- **Allocators:** decide interfaces, ownership, failure, alignment, and allocator propagation; an arena is not a mandatory global policy without approval.
- **Atomics:** distinguish native instructions from compiler helper calls and library fallback behavior by target.
- **Builtins and helpers:** record every emitted undefined symbol and its provider. Backend-inserted helper dependencies must not be hidden.

## Future evidence of dependencies

For each target, qualification can capture linker map files, undefined/defined symbol tables, object section and relocation inspection, final executable imports, startup objects, and a minimal program linked with recorded flags. Compare artifacts with and without optional libraries. Inspect exported and imported symbols and require an explicit allowlist for freestanding samples. These checks can expose dependencies but do not alone prove semantic correctness or absence of every runtime behavior.

No runtime, library, or startup implementation exists in this phase. The layer order and hosted/freestanding distinctions remain proposals pending RFC and ADR review.
