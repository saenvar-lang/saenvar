# RFC Readiness Review — Phase 0.3

**Review state: DRAFT. All five RFCs remain DRAFT.** This is a readiness assessment, not owner approval or normative specification.

## RFC-0001 — Progressive Abstraction

1. **Decisions before implementation:** define what an execution/profile distinction can change; module composition; semantic consistency; required abstraction and cost disclosures.
2. **Dependencies:** RFC-0002 resource model, RFC-0003 execution profiles, RFC-0004 safety boundaries.
3. **Open questions:** whether levels are represented by capabilities, libraries, build profiles, environments, or a combination; how mixed-level modules compose; which costs are contractual.
4. **Experiments:** small application and systems modules sharing one interface; compare diagnostics and generated dependencies under candidate profiles.
5. **Minimum approval criteria:** terminology and scope defined; no unqualified security/performance promises; conflicts with memory and runtime RFCs resolved or explicitly deferred; owner review recorded.
6. **Conformance cases:** same shared operation across available profiles; unavailable capability rejection; mixed-level module boundary; declared allocation/runtime cost.

## RFC-0002 — Resource and Memory Model

1. **Decisions before implementation:** ownership/lifetime rules, aliasing, allocation provenance and failure, resource release on control-flow exits, foreign-resource transfer, and unchecked responsibilities.
2. **Dependencies:** RFC-0004 safety boundary and RFC-0005 foreign ownership; RFC-0003 for allocation/runtime support.
3. **Open questions:** manual memory options, arenas, borrowing model, cycles, allocator injection, panic/error cleanup, and concurrency relation.
4. **Experiments:** representative valid/invalid lifetime and alias cases; allocation trace and missing allocator; early return/error cleanup; FFI handle transfer.
5. **Minimum approval criteria:** a bounded checked subset and its exclusions; normative lifecycle and allocator-failure rules; executable acceptance criteria; documented interactions with concurrency and FFI.
6. **Conformance cases:** use-after-release rejection in checked scope; permitted non-overlapping mutation; explicit allocation source; exact release behavior on each supported exit.

## RFC-0003 — Runtime and Execution Profiles

1. **Decisions before implementation:** define hosted/freestanding contract, startup responsibility, profile composition, helper dependencies, link model, and discovery of runtime/library needs.
2. **Dependencies:** RFC-0001 profile semantics and RFC-0002 allocation/resource rules; target/ABI decisions and portions of RFC-0005 for hosted C libraries.
3. **Open questions:** profile granularity; standard library availability; panic behavior; unwind; init/fini; cross-compilation and dependency metadata.
4. **Experiments:** link-map and symbol inspection for a hosted program and a minimal freestanding sample; deliberate omission of a required helper; compare target startup paths.
5. **Minimum approval criteria:** explicit environment and dependency vocabulary; no hidden runtime claim; startup and failure behavior stated per profile; per-target limitations listed.
6. **Conformance cases:** hosted facility availability; freestanding link with declared support only; missing support rejection; artifact dependency report matches observed link inputs.

## RFC-0004 — Safety Boundaries

1. **Decisions before implementation:** checked guarantees, unsafe/unchecked boundary, programmer obligations, contracts static versus dynamic, diagnostics, pointer/hardware exceptions, and concurrency scope.
2. **Dependencies:** RFC-0002 memory rules, RFC-0001 semantic consistency; target operations from RFC-0003 and RFC-0005 where applicable.
3. **Open questions:** exact unchecked construct, whether unsafe operations are lexically scoped, contract failure behavior, atomics and volatile semantics, and which guarantees survive optimization.
4. **Experiments:** rejected and accepted memory cases; bounds and contract checks; volatile/atomic mapping on a named target; optimizer tests for safety-sensitive operations.
5. **Minimum approval criteria:** guarantee scope and exclusions are explicit; absence of checks is never described as safety; each rule has an observable test and defined failure/obligation.
6. **Conformance cases:** invalid checked access rejected; unchecked operation identified with required preconditions; runtime contract failure behavior; profile change does not silently make an operation safe.

## RFC-0005 — C Interoperability

1. **Decisions before implementation:** supported ABI/type subset, symbol naming, calling conventions, layout, pointer validity, ownership transfer, callbacks, and error mapping.
2. **Dependencies:** RFC-0002 resource ownership and RFC-0004 safety boundaries; RFC-0003 target/runtime linking.
3. **Open questions:** aggregate and variadic support, unwind across the boundary, C integer mapping, nullability, thread callbacks, and versioned ABI policy.
4. **Experiments:** two-way call tests, layout/offset checks, ownership/error-path fixtures, and target-specific object inspection against a selected C toolchain.
5. **Minimum approval criteria:** named target ABI and types; unsupported cases rejected; ownership/error behavior explicit; licensing and toolchain dependencies reviewed.
6. **Conformance cases:** Saenvar calls C and C calls Saenvar; layout and symbol checks; resource transfer on success/failure; forbidden cross-boundary behavior rejected or documented.

## Cross-RFC ordering and conflicts

An implementation subset cannot rely on a draft statement. RFC-0002, RFC-0004, and RFC-0003 have cyclic subject-matter interactions: memory safety needs runtime and failure rules, while runtime allocation and failures depend on memory rules. The owner may sequence reviews, but each RFC must identify agreed interfaces and unresolved dependencies rather than assume another draft is settled. RFC-0005 depends on those boundaries and a named target ABI. RFC-0001 integrates their constraints and should not imply that abstraction levels have a finalized syntax or build mechanism.

Potential conflicts include convenience versus explicit allocation, checks versus hardware control, portable semantics versus target intrinsics, no mandatory runtime versus rich failures, and profile availability versus semantic consistency. The RFCs should state measurable trade-offs and narrow guarantees instead of collapsing them into a single “safe” or “zero-cost” claim.

## Future specification workflow

```text
Draft RFC
  -> Technical Review
  -> Owner Approval
  -> Normative Specification
  -> Conformance Case
  -> Implementation
  -> Validation
```

Until owner approval is recorded, RFCs remain proposals. Approval should identify exact revision and unresolved items; only then may normative rules receive stable identifiers. Conformance cases precede implementation claims for each rule.
