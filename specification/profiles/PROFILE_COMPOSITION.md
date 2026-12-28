# Saenvar Profile Composition Proposal

**Status: DRAFT.** No profile name, flag, capability syntax, or compilation mode is approved.

## Design direction

Application, Systems, Embedded, and Bare-metal remain conceptual levels from the Phase 0.2 abstraction model. They should not automatically become four dialects or separate compilers. A future composition may combine:

- **Capabilities** that state authority to use an operation or service.
- **Libraries** that supply reusable higher-level facilities.
- **Execution environments** that state hosted or freestanding platform assumptions.
- **Allocation constraints** that require or forbid an allocator or dynamic allocation.
- **Runtime dependencies** that state required helpers, startup, libraries, or runtime components.
- **Target descriptions** that identify architecture, OS/environment, ABI, and artifact constraints.

These dimensions answer different questions. A target does not itself grant source authority; a library does not prove safety; a profile must not silently alter operation meaning.

## Shared-operation examples

| Operation | Application | Systems | Embedded | Bare-metal | Candidate invariant |
|---|---|---|---|---|---|
| `i32` addition within range | May be used in application code. | May be used in control/data code. | May be used in firmware logic. | May be used in freestanding code if supported. | Same mathematical result. |
| `i32` addition overflow | May terminate with arithmetic failure. | Same rule. | Same rule. | Same abstract failure; target must supply a documented trap/helper mechanism. | Never silently wraps or changes by profile/build mode. |
| `&&` | Short-circuits. | Short-circuits. | Short-circuits. | Short-circuits. | Right operand is skipped when left is false. |
| File service | May be provided by a hosted library. | Available only with a declared provider. | Usually target-specific or unavailable. | Not assumed. | Import availability may differ; arithmetic and boolean meaning do not. |

The level columns are examples of potential facility availability, not promises that these profiles exist or that Core 0.1 has file services. Core 0.1 defines no file operation.

## Composition constraints

- A facility unavailable in an environment must be rejected or require a declared provider; the compiler cannot silently substitute a semantically different operation.
- Runtime services, allocators, startup code, and platform APIs must be separately discoverable.
- Safety checks may vary only where an approved specification explicitly defines the difference and preserves the stated meaning of shared well-typed operations.
- A profile selection cannot make overflow wrapping, evaluation order, type compatibility, or failure semantics change without a distinct approved language rule.
- Mixing modules from conceptual levels should use shared specified interfaces, not implicit privilege elevation.

## Open decisions

The owner must decide whether profiles exist at all, how they relate to targets and capabilities, what is compile-time versus runtime, and how dependencies are reported. RFC-0001 and RFC-0003 remain DRAFT. The examples are proposed consistency tests, not approved source syntax or executable cases.
