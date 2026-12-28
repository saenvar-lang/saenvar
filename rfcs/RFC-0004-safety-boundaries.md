# RFC-0004: Safety Boundaries

- **Status:** DRAFT
- **Authors:** TBD
- **Created:** 2026-12-26
- **Related principles:** P05, P08, P09, P10
- **Related use cases:** UC-003, UC-005, UC-006, UC-007, UC-008, UC-010
- **Related requirements:** TYPE-001, MEM-001, SAFE-001, SAFE-002, SAFE-003, HW-001, HW-002, TOOL-002, DIAG-001, DIAG-002, SPEC-002

## Motivation

Memory, type, concurrency, contract, and resource guarantees are central to Saenvar's design hypothesis. Low-level operations are still needed for hardware and foreign interfaces, so responsibility boundaries must be explicit.

## Problem

The project has not defined what “safe” means, which checks are static or dynamic, which operations escape guarantees, or how programmer obligations are communicated. Turning checks off cannot establish that an operation is valid.

## Conceptual proposal

Describe safety guarantees by a named checked subset and explicit assumptions. Investigate a source-visible boundary for operations that require programmer proof, with obligations documented per operation or API. Keep static proof, runtime checking, target/hardware contracts, and caller responsibility distinct. Preserve checks that remain meaningful inside an unchecked boundary. The syntax, term “unsafe,” and guarantee set remain **TBD**.

## Alternatives

- **No safety distinction:** direct low-level freedom, but no reliable way to identify which code has compiler-checked guarantees.
- **All operations checked with no escape:** strong uniformity, but may prevent MMIO, custom allocators, foreign calls, and kernel work.
- **One broad unchecked mode:** easy boundary, but coarse review and a risk of overbroad assumptions.
- **Fine-grained operations and contracts:** precise obligations, but more annotations and specification work.
- **Capabilities combined with contracts:** can bind authority and assumptions, with increased type/inference complexity.

## Illustrative examples

- A memory-mapped register access states address validity, alignment, privilege, and ordering assumptions. A volatile access does not by itself establish atomic synchronization.
- A raw pointer dereference is permitted only when its validity preconditions are met; an absent bounds check does not prove those preconditions.
- A contract may be statically proven, checked at runtime, or remain an explicit caller obligation. Each case has different evidence and cost.

Examples are conceptual and establish no source syntax.

## Impacts

Safety boundaries affect types, borrowing, contracts, diagnostics, code review, optimization assumptions, FFI, hardware APIs, and concurrency. Documentation must avoid implying that unchecked code is guaranteed safe.

## Risks and trade-offs

Broad boundaries may hide defects; overly fine boundaries add friction. Static analysis is incomplete and can reject valid patterns. Runtime checks can cost time and require failure support. Hardware contracts may be impossible for the compiler to verify.

## Open questions

See OQ-005, OQ-006, OQ-008, OQ-009, OQ-012, OQ-013, and OQ-014 in [OPEN_QUESTIONS.md](../docs/design/OPEN_QUESTIONS.md). The safety vocabulary and contract failure behavior remain unresolved.

## Acceptance criteria

1. A reviewed document lists guarantees and assumptions for every accepted checked subset.
2. Every unchecked operation has a specified boundary and explicit preconditions; tests prove that the boundary is enforced.
3. A test demonstrates that disabling a check does not suppress unrelated checks or change an operation's meaning unless a specification explicitly says so.
4. Static, runtime, and caller-obligation contract cases have separate acceptance tests.
5. Volatile and atomic semantics are specified and tested separately.

## References

- [P05, P08, P09, and P10](../docs/design/PHILOSOPHY.md)
- [Requirements](../docs/design/REQUIREMENTS.md)
- [Glossary](../specification/GLOSSARY.md)
