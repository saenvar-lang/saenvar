# RFC-0003: Runtime and Execution Profiles

- **Status:** DRAFT
- **Authors:** TBD
- **Created:** 2026-12-26
- **Related principles:** P03, P04, P06, P10
- **Related use cases:** UC-001, UC-002, UC-005, UC-007, UC-008, UC-010
- **Related requirements:** EXEC-001, EXEC-002, EXEC-003, PERF-001, PERF-003, PORT-001, PORT-002, TOOL-001, TOOL-003

## Motivation

Saenvar targets native hosted and freestanding programs. A minimal program should not need a complete runtime, while useful hosted facilities may rely on platform services or runtime components.

## Problem

The words runtime, standard library, platform service, startup code, compiler helper, and linker support currently lack project-specific normative boundaries. The relationship between execution profiles and the four abstraction levels is also undecided.

## Conceptual proposal

Classify dependencies into at least these conceptual groups: language runtime; platform services; standard-library facilities; startup/entry support; compiler/linker helper code. Investigate whether an execution profile declares availability and requirements, while a compilation target declares architecture, environment, ABI, and artifact expectations. A profile must not silently redefine shared operations. No profile names, flags, or composition rules are settled.

## Alternatives

- **Single hosted runtime:** simplifies application services but conflicts with minimal-runtime goals.
- **No language runtime in any program:** simplifies the boundary but may shift too much work to every program and library.
- **One profile per environment:** easy to describe, but can multiply combinations and blur semantic consistency.
- **Capabilities/libraries without profiles:** can keep the language uniform, but target dependencies and permission sets may be harder to report.
- **Hybrid profiles plus capabilities:** may separate availability from authority, at a cost in design and tooling complexity.

## Illustrative examples

- A CLI may use OS argument and file services supplied by a platform library while not requiring a garbage collector.
- A freestanding image may contain startup code supplied by the application or target package, with no hosted I/O or scheduler symbols.
- A network service may choose a scheduler library; selecting that library introduces a documented dependency without changing arithmetic semantics.

These examples do not define build flags or runtime behavior.

## Impacts

The proposal affects target selection, compiler driver behavior, link outputs, standard-library partitioning, dependency metadata, startup, panic/failure policy, and cross-compilation.

## Risks and trade-offs

The runtime boundary can become artificial when compiler-generated helpers or library code are involved. Profiles may multiply test combinations. Minimal-runtime requirements can reduce application convenience. Linker behavior may make dependency attribution target-specific.

## Open questions

See OQ-004, OQ-006, OQ-007, OQ-009, OQ-011, and OQ-016 in [OPEN_QUESTIONS.md](../docs/design/OPEN_QUESTIONS.md). Target identity, startup and runtime classification, and dependency reporting remain TBD.

## Acceptance criteria

1. A reviewed taxonomy distinguishes language runtime, platform services, standard library, startup code, and compiler/linker helpers with examples.
2. A hosted and a freestanding example list their complete required services and providers.
3. The freestanding example links without undeclared OS, collector, scheduler, or language-runtime symbols.
4. A target/profile conformance test demonstrates identical shared-operation semantics wherever both configurations support the operation.

## References

- [P03, P04, P06, and P10](../docs/design/PHILOSOPHY.md)
- [Abstraction model](../docs/design/ABSTRACTION_MODEL.md)
- [Requirements](../docs/design/REQUIREMENTS.md)
