# RFC-0005: C Interoperability

- **Status:** DRAFT
- **Authors:** TBD
- **Created:** 2026-12-26
- **Related principles:** P02, P05, P07, P08, P10
- **Related use cases:** UC-003, UC-006, UC-007, UC-010
- **Related requirements:** TYPE-002, FFI-001, FFI-002, FFI-003, PORT-003, SPEC-003

## Motivation

C interfaces are a practical bridge to existing native libraries, operating-system APIs, and low-level components. Saenvar treats C interoperability as an initial objective but has not defined its ABI or safety model.

## Problem

Calling a C function requires more than matching names. Calling convention, symbol/link behavior, layout, alignment, pointer validity, ownership, errors, and unwinding vary by target and must be handled. C headers and target ABIs may not be available to every compiler invocation.

## Conceptual proposal

Define an explicit target-specific C ABI boundary for imported and exported functions. Identify external symbol and library dependencies. Specify which data representations are C-compatible and expose layout information suitable for validation. Require contracts for pointer validity, nullability, ownership transfer, allocation/release, and error mapping. Keep Saenvar's internal ABI separate unless a later decision establishes compatibility guarantees.

## Alternatives

- **C ABI as the sole foreign boundary:** familiar and broadly useful, but does not directly solve C++ or every system ABI.
- **Multiple explicit ABIs:** target-compatible, but increases compiler and test scope.
- **Generated bindings from C headers:** can reduce manual declarations, but needs a parser/toolchain integration and a policy for macros and conditional declarations.
- **Manual declarations only:** simpler initial compiler scope, but creates drift and type-mismatch risk.
- **Source-level wrappers:** can hide complexity and enforce contracts, but add maintenance and may obscure ownership if poorly designed.

## Illustrative examples

- A Saenvar function exports a scalar operation to a C host under one named target ABI; the test compares call results and exported symbol name.
- A Saenvar caller imports a C function returning a handle. Its declaration records who releases the handle and what error or null result means.
- A struct crosses the boundary only after the compiler and C fixture agree on target-specific field offsets, size, and alignment.

Examples do not define syntax, layout, or ABI guarantees.

## Impacts

The design affects target support, type layout, pointer and ownership rules, module visibility, linker behavior, diagnostics, error semantics, and version compatibility. C interoperability does not automatically provide C++ compatibility or stable Saenvar binary interfaces.

## Risks and trade-offs

Incorrect declarations can cause memory corruption despite type checking. Platform ABIs differ. C callers may violate contracts. Error and unwind behavior can cross language boundaries unsafely. Generated header support could expand scope.

## Open questions

See OQ-007, OQ-008, OQ-014, and OQ-015 in [OPEN_QUESTIONS.md](../docs/design/OPEN_QUESTIONS.md). Struct/union mapping, variadic functions, callbacks, unwinding, and binding generation need separate evidence.

## Acceptance criteria

1. A reviewed specification identifies a named C ABI and supported target for each interop claim.
2. Tests exercise calls in both directions, exported symbols, scalar arguments, and at least one aggregate layout per declared target.
3. Every pointer or resource crossing the boundary has a documented validity, nullability, ownership, and release contract.
4. Error and unwind behavior is tested; unsupported behavior fails explicitly rather than being assumed compatible.
5. C compiler and Saenvar compiler layout reports agree for every accepted foreign aggregate fixture.

## References

- [P07 Interoperability](../docs/design/PHILOSOPHY.md)
- [Requirements](../docs/design/REQUIREMENTS.md)
- [Glossary](../specification/GLOSSARY.md)
