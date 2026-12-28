# Saenvar Safety Boundaries

**Status: DRAFT.** This document proposes boundary criteria without defining an `unsafe` keyword or claiming a safety guarantee.

## Core 0.1 guarantees and exclusions

The candidate Core 0.1 checker can reject selected invalid names, type mismatches, immutable assignments, and invalid control flow before code generation. Core 0.1 has no pointers, references, memory access, allocation, FFI, atomics, volatile access, assembly, or privileged operation. It therefore cannot validate pointer safety, resource cleanup, data-race freedom, or hardware access.

These are scope statements, not proof that the future language's safe subset is memory-safe. They do not satisfy the full lifetime/alias requirement MEM-001 or the unchecked-boundary requirement SAFE-001 for operations that are not present.

## Future boundary criteria

Before a low-level or unchecked operation is accepted, a proposal should identify:

1. The exact operation and which guarantees stop at the boundary.
2. Preconditions for pointer validity, alignment, access rights, aliasing, initialization, and lifetime as applicable.
3. Whether each precondition is statically proven, checked at runtime, target-provided, or a caller obligation.
4. Which obligations remain in force even if checks are disabled or unavailable.
5. How operations compose with ownership, borrows, failure, optimization, concurrency, and foreign calls.
6. The diagnostic and conformance cases that demonstrate boundary enforcement and rejection.

Disabling a check does not make an operation safe. A compiler must not silently infer safety from a missing check. Optimizations must use only assumptions granted by an approved rule.

## Candidate boundary mechanisms

RFC-0004 may compare lexically scoped unchecked blocks, per-function declarations, capability-gated operations, and fine-grained intrinsic contracts. A broad escape hatch may be easier to use but harder to audit; fine-grained contracts improve visibility but add annotation and specification work. Core 0.1 chooses none of these syntaxes.

## Dependencies

RFC-0002 must define resource/lifetime/alias foundations. RFC-0004 must define checked guarantees, unchecked obligations, and contract classes. Hardware and FFI additions also require named target/ABI and external ownership rules. MVC-04 is the earliest proposed validation point; no safety-boundary tests have been run.
