# RFC-0002: Resource and Memory Model

- **Status:** DRAFT
- **Authors:** TBD
- **Created:** 2026-12-26
- **Related principles:** P02, P05, P06
- **Related use cases:** UC-002, UC-003, UC-004, UC-005, UC-007, UC-009
- **Related requirements:** MEM-001, MEM-002, MEM-003, FFI-003, PERF-001

## Motivation

Saenvar intends to support both convenient applications and software that needs explicit control over storage and resource lifetimes. A memory/resource model is foundational to safety, native interoperability, runtime needs, and predictable costs.

## Problem

Ownership, borrowing, lifetime checks, manual allocation, arenas, cleanup, and allocation failure are unresolved. The language must distinguish memory from other resources and must not equate explicit control with safety.

## Conceptual proposal

Specify a checked subset for reference validity and aliasing, define how resource responsibility is transferred and released, and make dynamic allocation paths discoverable. Investigate owned values, borrowing, explicit allocator parameters, scoped allocator contexts, fixed storage, and arena strategies. A small first compiler may support a narrower subset than the long-term model. Exact mechanics remain **TBD**.

## Alternatives

- **Manual conventions only:** low compiler complexity and direct control, but weak static guarantees and greater review burden.
- **Ownership and borrowing checks:** can reject invalid lifetime/alias cases before execution, but may constrain valid patterns and complicate inference.
- **Managed allocation:** can reduce manual release work, but may introduce runtime dependence, pause/latency concerns, or less direct control.
- **Multiple optional mechanisms:** can suit diverse targets but risks fragmented APIs and inconsistent semantics.

## Illustrative examples

- A caller supplies a fixed buffer to a parser, which reports insufficient capacity rather than silently using a heap.
- A service owns a socket and releases it on normal return and error return; a borrowed view cannot outlive the socket's valid scope in the checked subset.
- An arena releases a group of temporary objects at an explicit phase boundary; individual resource cleanup rules still need definition.

These are semantic scenarios, not source syntax.

## Impacts

The model affects type checking, control-flow analysis, allocator libraries, FFI contracts, failure handling, concurrency, diagnostics, and code generation. It may influence whether minimal programs require runtime support.

## Risks and trade-offs

Overly restrictive checks can make hardware patterns difficult; weak checks can invite false safety claims. Explicit allocator propagation can increase API verbosity. Cleanup rules interact with errors, exceptions, cancellation, and foreign resources. Arena use can hide per-object lifetime errors.

## Open questions

See OQ-002, OQ-003, OQ-004, OQ-007, OQ-008, and OQ-013 in [OPEN_QUESTIONS.md](../docs/design/OPEN_QUESTIONS.md). Allocation failure and deterministic cleanup semantics remain unresolved.

## Acceptance criteria

1. A reviewed memory model defines valid references, aliasing, ownership transfer, and the checked/unchecked boundary.
2. A reviewed allocation model states allocator selection, allocation failure, and release behavior for each supported facility.
3. Positive and negative tests cover each implemented lifetime and alias rule.
4. Instrumented tests establish cleanup behavior on all documented normal and failure exits.
5. No proposal claims safety solely because checks are disabled or an allocator is explicit.

## References

- [P02 and P05](../docs/design/PHILOSOPHY.md)
- [Requirements](../docs/design/REQUIREMENTS.md)
- [Glossary](../specification/GLOSSARY.md)
