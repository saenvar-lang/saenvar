# RFC-0001: Progressive Abstraction

- **Status:** DRAFT
- **Authors:** TBD
- **Created:** 2026-12-26
- **Related principles:** P01, P06, P10
- **Related use cases:** UC-001, UC-004, UC-009, UC-010
- **Related requirements:** LANG-001, LANG-002, LANG-003, TYPE-003, PERF-001, PERF-002

## Motivation

Saenvar's central hypothesis is that developers should be able to move between application-level abstractions and explicit systems mechanisms without changing to an incompatible language dialect. This proposal asks how to make that hypothesis testable.

## Problem

The project has not established whether abstraction levels should be represented through profiles, capabilities, libraries, execution environments, or a composition. A poor choice could change operation meaning across profiles, duplicate language concepts, hide runtime costs, or make low-level authority too easy to obtain.

## Conceptual proposal

Treat Application, Systems, Embedded, and Bare-metal as design lenses. Preserve a common semantic core for shared types and operations. Compose higher-level facilities through separately describable libraries and platform services. Any profile or capability mechanism must make availability, permissions, checks, and dependencies visible while preserving P10 semantic consistency. The mechanism and terminology remain **TBD**.

## Alternatives

- **Separate dialects:** may tailor each level, but risks incompatibility and duplicate rules.
- **Profiles only:** can make supported facilities easy to select, but risks turning profiles into semantic modes.
- **Capabilities only:** can express authority at operations, but may complicate inference and API design.
- **Libraries only:** reuses ordinary module boundaries, but cannot by itself define compiler-enforced safety or target permissions.
- **Combined model:** may cover multiple concerns but increases the number of concepts and interactions.

## Illustrative examples

- An application module uses a hosted file service; a systems module receives a caller-selected allocator; a hardware-facing module accesses a device under target-specific permission. Shared scalar and record values retain one specified meaning at module boundaries.
- Selecting a target where a file service is unavailable may make that import unavailable or require a provider. It must not silently alter arithmetic or ownership rules in unrelated modules.

These examples express desired review questions and do not define source syntax.

## Impacts

The model affects module interfaces, type checking, dependency reporting, safety boundaries, library design, and compiler diagnostics. It may influence runtime size but does not select a backend or runtime architecture.

## Risks and trade-offs

Abstraction can obscure cost; explicit authority can burden ordinary application code; capabilities and profiles can create extra type/build complexity; keeping one semantics may constrain convenient target-specific behavior.

## Open questions

See OQ-001, OQ-006, OQ-010, and OQ-011 in [OPEN_QUESTIONS.md](../docs/design/OPEN_QUESTIONS.md). The role of profiles versus capabilities, and module-level declarations, remains unresolved.

## Acceptance criteria

1. A reviewed model defines shared semantic rules and separately identifies availability, permission, checking, and dependency differences.
2. A cross-level example covers at least two abstraction levels and states every required platform/runtime service.
3. A conformance plan includes a valid cross-level call and a rejected undeclared privileged operation.
4. Review documents one alternative rejected or deferred and the evidence behind that disposition.

## References

- [Philosophy](../docs/design/PHILOSOPHY.md)
- [Abstraction model](../docs/design/ABSTRACTION_MODEL.md)
- [Requirements](../docs/design/REQUIREMENTS.md)
