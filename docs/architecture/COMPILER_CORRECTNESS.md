# Compiler Correctness Strategy

**Status: PROPOSED. No correctness or security guarantee is established by this planning document.**

## Correctness obligations

The compiler should preserve specified source behavior through parsing, semantic analysis, IR construction, optimization, target lowering, object emission, and linking. Each stage needs explicit input/output invariants. A successful native executable alone does not show that source meaning was preserved or that safety requirements hold.

| Risk area | Future strategy |
|---|---|
| Malformed input | Error-tolerant tokenization/parsing with bounded recovery; fuzz bytes and structured syntax; ensure malformed input produces diagnostics rather than process corruption. |
| Integer and bounds errors inside compiler | Checked arithmetic for size/index calculations where practical; boundary/property tests; review allocation and indexing sites. |
| Resource exhaustion | Limits or cancellation for input size, nesting, instantiation, and pass work; predictable diagnostic on exhaustion. Exact defaults remain TBD. |
| Unbounded recursion | Iterative traversal or explicit depth/resource limits at parser, type, and IR passes. |
| Invalid IR | Verify structural and semantic invariants at stage boundaries; malformed IR fixtures must be rejected before code generation. |
| Wrong code generation | Backend conformance, object inspection, target execution tests, and differential tests against another implementation where meaningful. |
| Incorrect optimization | State each pass's assumptions; verify IR after transformation; use property-based and differential tests plus minimized regressions. |
| Diagnostics | Golden tests for primary spans, phase, stable rule/diagnostic identity when defined, and malformed source cases. |
| Dependency compromise | Pin and review source/version/license/transitive dependencies, protect build inputs, and verify fetched artifacts in a future approved supply-chain process. |
| Accidental undefined behavior | Audit compiler implementation language operations and FFI boundaries; use sanitizer or equivalent tooling when available; make checked/unchecked boundaries explicit in implementation. |
| Artifact mismatch | Inspect symbols, sections, relocations, imports, ABI attributes, and link maps for each declared target. |

## Candidate validation methods

- **Fuzz testing:** generate malformed source and IR; require termination within resource bounds and no crash/memory corruption.
- **Property-based testing:** check invariants such as parse/format stability only if a canonical representation is later defined, type/IR structural properties, and transformations over generated valid IR.
- **Differential testing:** compare observable behavior across backends or against a reference interpreter/compiler for a specified common subset; document where semantics or targets differ.
- **Golden diagnostics:** lock intended rule identity, primary span, and stable output fields without making prose unnecessarily immutable.
- **IR verification:** run verifiers before/after transformations and reject invalid states.
- **Backend conformance:** test each claimed operation, target, ABI, and unsupported case.
- **Negative compilation tests:** ensure invalid programs fail in the intended phase and do not produce usable artifacts.
- **Artifact inspection:** check headers, sections, relocations, symbols, imports, and runtime dependencies.

These methods provide complementary evidence. None alone establishes full compiler correctness. Fuzzing and property tests can miss defects; differential agreement can share bugs; golden tests can preserve an incorrect expectation; backend conformance is bounded by its cases.

## Future release qualification

Qualification should name exact compiler revision, normative specification revision, supported subset, host, target/ABI, backend/toolchain versions, test results, skipped cases, known limitations, and artifact evidence. A target or feature not tested must not be described as qualified. No validation suite has been run in this phase.
