# Project Requirements

**Status: PROPOSED.** A priority expresses intended importance for review; it is neither approval nor implementation evidence. `MUST` and `SHOULD` distinguish candidate acceptance scope from preferred scope. Requirements marked **Long-term** are not first-compiler commitments. Exact syntax and mechanisms remain open.

## LANG — Language semantics

### LANG-001 — Profile semantic consistency
- **Description:** A profile may change available facilities, permissions, or checking, but may not silently change the meaning of a shared well-typed operation.
- **Justification:** Preserve P10 and allow modules to compose (UC-010).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P01, P10. **Use cases:** UC-001, UC-010.
- **Acceptance:** The same conformance program has the same specified result under every profile in which its required facilities are available; a profile difference is either a diagnostic or a documented dependency difference.
- **Dependencies:** Normative expression and profile model; RFC-0001, RFC-0003.
- **Future validation:** Profile-paired conformance tests and semantic review.
- **Status:** PROPOSED.

### LANG-002 — Defined operation behavior
- **Description:** Each normative operation shall specify its observable result and whether evaluation order, failure, and side effects are defined, constrained, or intentionally unspecified.
- **Justification:** Users need to reason about behavior independently of incidental compiler choices (P06).
- **Priority:** MUST; specification readiness.
- **Principles:** P06, P10. **Use cases:** UC-001, UC-002, UC-004.
- **Acceptance:** A spec audit finds no normative operation used by an accepted conformance case without a stated result and evaluation/failure rule.
- **Dependencies:** Expression, error, and execution semantics; RFC-0001.
- **Future validation:** Specification review plus positive, negative, and cross-profile tests.
- **Status:** PROPOSED.

### LANG-003 — Cross-level module composition
- **Description:** Modules aimed at different abstraction levels shall use shared specified interfaces without requiring incompatible language dialects.
- **Justification:** This is the central progressive-abstraction hypothesis (P01; UC-010).
- **Priority:** MUST; long-term.
- **Principles:** P01, P10. **Use cases:** UC-009, UC-010.
- **Acceptance:** An integration example imports and calls modules identified with two proposed levels while preserving the specified type and value rules at the boundary.
- **Dependencies:** Module system, profile/capability composition, stable type rules; RFC-0001.
- **Future validation:** Multi-module compiler integration and conformance suite.
- **Status:** PROPOSED.

## TYPE — Type system

### TYPE-001 — Static type error rejection
- **Description:** Programs violating a statically decidable type rule shall be rejected before native code emission.
- **Justification:** Make type safety checkable rather than relying on convention (P05).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P05, P09. **Use cases:** UC-001, UC-003, UC-010.
- **Acceptance:** For each implemented type rule, a valid fixture proceeds past type checking and a paired invalid fixture is rejected with the violated rule identified.
- **Dependencies:** Core type specification and diagnostics; RFC-0004.
- **Future validation:** Type conformance tests and compiler-stage tests.
- **Status:** PROPOSED.

### TYPE-002 — Explicit foreign representation
- **Description:** Types crossing a foreign ABI boundary shall have a specified representation and alignment for each supported target ABI.
- **Justification:** Source-level type similarity does not establish binary compatibility (P07).
- **Priority:** SHOULD; long-term.
- **Principles:** P07, P08. **Use cases:** UC-003, UC-006, UC-007.
- **Acceptance:** For every accepted FFI type, compiler-reported size, alignment, and field offsets match the declared target ABI fixture.
- **Dependencies:** Target/ABI registry and aggregate layout rules; RFC-0005.
- **Future validation:** Cross-language layout tests on each claimed target.
- **Status:** PROPOSED.

### TYPE-003 — Generic abstraction
- **Description:** Evaluate whether reusable parameterized types and procedures are needed and specify their checking and code-generation model if adopted.
- **Justification:** Reuse can reduce duplication but may increase language and compiler complexity (P01).
- **Priority:** COULD; long-term.
- **Principles:** P01, P05. **Use cases:** UC-001, UC-004, UC-009.
- **Acceptance:** If adopted, one specification defines constraints, type checking, and instantiation; positive and invalid generic examples have deterministic expected diagnostics.
- **Dependencies:** Type inference, compile-time evaluation, modules; open question OQ-010.
- **Future validation:** RFC review and prototype compile-time/diagnostic tests.
- **Status:** TBD.

## MEM — Memory model

### MEM-001 — Checkable lifetime and alias rules
- **Description:** The core model shall state which references may outlive storage and which aliases may be used for mutation; violations within the checked subset shall be rejected.
- **Justification:** Give memory-safety claims a finite, testable scope (P05).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P02, P05. **Use cases:** UC-003, UC-004, UC-010.
- **Acceptance:** For each implemented lifetime/alias rule, paired valid and invalid fixtures produce the specified compile outcome; no guarantee is claimed for the explicitly excluded subset.
- **Dependencies:** Ownership, borrowing, pointer, and unsafe-operation decisions; RFC-0002, RFC-0004.
- **Future validation:** Memory-model review and compile-time conformance tests.
- **Status:** PROPOSED.

### MEM-002 — Visible allocation strategy
- **Description:** Any operation that can allocate dynamically shall identify the allocation facility or receive it through a specified context/parameter; the chosen approach remains TBD.
- **Justification:** Let callers reason about memory source and failure (P02, P06).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P02, P04, P06. **Use cases:** UC-001, UC-004, UC-005, UC-009.
- **Acceptance:** For each dynamic allocation in accepted library/compiler fixtures, inspection identifies the allocator path and allocation-failure behavior; no undeclared implicit heap allocation occurs.
- **Dependencies:** Allocation APIs, error model, runtime/library boundary; RFC-0002, RFC-0003.
- **Future validation:** Static audit, allocator instrumentation, and negative tests for absent allocators.
- **Status:** PROPOSED.

### MEM-003 — Resource release behavior
- **Description:** The specification shall define how owned resources are released on normal scope exit and on each supported early-exit or error path.
- **Justification:** Resources include handles and foreign resources as well as memory (P02).
- **Priority:** SHOULD; long-term.
- **Principles:** P02, P09. **Use cases:** UC-002, UC-003, UC-007, UC-009.
- **Acceptance:** A resource-lifecycle fixture observes exactly one specified release on every documented exit path and no use after release in the checked subset.
- **Dependencies:** Ownership, control-flow, and error semantics; RFC-0002.
- **Future validation:** Instrumented lifecycle tests and static control-flow analysis.
- **Status:** PROPOSED.

## SAFE — Safety

### SAFE-001 — Explicit unchecked-operation boundary
- **Description:** Operations outside verified guarantees shall be marked by a specified boundary with documented preconditions and programmer obligations; disabling checks shall not imply safety.
- **Justification:** Keep trusted and unverified reasoning distinct (P05).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P05, P08, P09. **Use cases:** UC-005, UC-006, UC-007, UC-008, UC-010.
- **Acceptance:** Every accepted operation outside the checked subset is identifiable in source or its declaration and lists its required assumptions; invalid examples are not described as safe merely because a check is absent.
- **Dependencies:** Pointer, capability, and contract rules; RFC-0004.
- **Future validation:** Static rule audit and compiler tests for boundary enforcement.
- **Status:** PROPOSED.

### SAFE-002 — Concurrency guarantee scope
- **Description:** Any concurrency safety guarantee shall name the data-race, synchronization, atomic-ordering, and unsafe-code conditions under which it holds.
- **Justification:** Avoid treating concurrency safety as an unqualified label (P05, P06).
- **Priority:** SHOULD; long-term.
- **Principles:** P05, P06, P09. **Use cases:** UC-002, UC-006, UC-009.
- **Acceptance:** A conformance document identifies accepted and rejected conflicting-access cases and tests each stated guarantee on the supported concurrency model.
- **Dependencies:** Concurrency, ownership, memory model, and scheduler decisions; OQ-009.
- **Future validation:** Static concurrency tests, race instrumentation where available, and spec review.
- **Status:** TBD.

### SAFE-003 — Contract check classification
- **Description:** A contract shall identify whether each condition is statically proven, checked at runtime, or remains a caller obligation.
- **Justification:** Make verification boundaries and runtime cost visible (P09).
- **Priority:** COULD; long-term.
- **Principles:** P05, P06, P09. **Use cases:** UC-001, UC-003, UC-006.
- **Acceptance:** Each supported contract fixture reports or specifies one of the three check classes and exhibits the prescribed behavior when the condition is violated.
- **Dependencies:** Contract syntax/semantics and failure handling; OQ-005, RFC-0004.
- **Future validation:** Contract conformance tests and generated-code/runtime-check review.
- **Status:** TBD.

## EXEC — Execution

### EXEC-001 — Native artifact output
- **Description:** The experimental compiler shall produce a native object artifact for at least one explicitly declared target; executable and library linking may be delegated to external tools.
- **Justification:** Native compilation is central while backend choice remains open (P03).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P03, P06. **Use cases:** UC-001, UC-003, UC-004.
- **Acceptance:** A documented source fixture emits an object accepted by the selected target linker, and the resulting program exhibits its specified observable result.
- **Dependencies:** Minimal source subset, target/ABI definition, code-generation decision; architecture overview.
- **Future validation:** Compiler integration test and artifact inspection.
- **Status:** PROPOSED.

### EXEC-002 — Optional platform/runtime services
- **Description:** Minimal and freestanding programs shall be specifiable without a mandatory garbage collector, scheduler, OS, or complete language runtime.
- **Justification:** Preserve small-program and bare-metal use (P04).
- **Priority:** SHOULD; long-term.
- **Principles:** P03, P04. **Use cases:** UC-005, UC-007, UC-008.
- **Acceptance:** A selected freestanding fixture links with no undeclared OS, collector, scheduler, or language-runtime symbols; its startup and support code are listed explicitly.
- **Dependencies:** Execution model, target ABI, startup and panic/error policy; RFC-0003.
- **Future validation:** Link-map and symbol audit on a named target.
- **Status:** PROPOSED.

### EXEC-003 — Declared execution dependencies
- **Description:** A program's required runtime, platform, and library services shall be discoverable from its declared build inputs or emitted artifact metadata.
- **Justification:** Make execution assumptions reviewable across levels (P02, P04).
- **Priority:** MUST; long-term.
- **Principles:** P02, P04, P10. **Use cases:** UC-001, UC-002, UC-005, UC-010.
- **Acceptance:** For a defined target fixture, the dependency report matches the services observed in its link map; removing a required service produces a diagnostic or link failure naming it.
- **Dependencies:** Build model, library model, target metadata; RFC-0003.
- **Future validation:** Dependency-report comparison with link-map inspection.
- **Status:** PROPOSED.

## PERF — Performance and cost

### PERF-001 — Observable resource costs
- **Description:** Documented abstractions shall state whether they can allocate, call runtime services, or change storage representation when those facts are part of their contract.
- **Justification:** Explain abstraction costs without promising universal speed (P02, P06).
- **Priority:** SHOULD; long-term.
- **Principles:** P02, P06. **Use cases:** UC-002, UC-004, UC-005, UC-009.
- **Acceptance:** Every abstraction included in the accepted cost model has a documented cost category and a test or inspection method for each category it claims to expose.
- **Dependencies:** Library and execution models; RFC-0001, RFC-0003.
- **Future validation:** Static allocation analysis, artifact inspection, and target measurements where relevant.
- **Status:** PROPOSED.

### PERF-002 — Optimization semantic preservation
- **Description:** Compiler optimizations shall preserve all observable behavior defined by the language for programs within the specified subset.
- **Justification:** Performance work must not silently change program meaning (P06, P10).
- **Priority:** MUST; once optimization begins.
- **Principles:** P05, P06, P10. **Use cases:** UC-004, UC-009.
- **Acceptance:** Each implemented optimization has a correctness argument or differential test suite showing equivalent specified results on its supported input subset.
- **Dependencies:** Normative semantics and IR invariants; architecture overview, future optimization RFCs.
- **Future validation:** Differential, property-based, and regression tests.
- **Status:** PROPOSED.

### PERF-003 — Universal timing guarantee
- **Description:** A universal latency or real-time guarantee independent of hardware, platform, compiler, and execution environment is not a project requirement.
- **Justification:** Such a guarantee cannot be established by language rules alone (P06).
- **Priority:** OUT_OF_SCOPE.
- **Principles:** P06. **Use cases:** UC-002, UC-004, UC-005, UC-009.
- **Acceptance:** No normative document claims a universal timing bound; every future bound names its target, assumptions, and validation evidence.
- **Dependencies:** Target-specific real-time analysis, if later proposed.
- **Future validation:** Documentation and claim audit.
- **Status:** PROPOSED.

## FFI — Interoperability

### FFI-001 — Explicit C ABI boundary
- **Description:** Foreign function declarations and exports shall identify a C-compatible ABI for each supported target rather than relying on source-level resemblance.
- **Justification:** Make C interoperation a testable goal (P07).
- **Priority:** MUST; first FFI-capable compiler milestone.
- **Principles:** P07, P10. **Use cases:** UC-003, UC-006, UC-007.
- **Acceptance:** A two-way C integration fixture links and calls functions in both directions on each declared ABI target, and mismatched ABI declarations are rejected or diagnosed.
- **Dependencies:** Target/ABI model, calling convention, symbol rules; RFC-0005.
- **Future validation:** Cross-compiler integration tests and exported-symbol inspection.
- **Status:** PROPOSED.

### FFI-002 — Foreign data layout contract
- **Description:** Types crossing C boundaries shall state compatible size, alignment, field layout, and pointer representation for a declared ABI.
- **Justification:** Prevent accidental reliance on undocumented layout (P07, P08).
- **Priority:** SHOULD; long-term.
- **Principles:** P07, P08. **Use cases:** UC-003, UC-006, UC-010.
- **Acceptance:** Layout fixtures compiled by a C compiler and the Saenvar compiler agree on all declared offsets, sizes, and alignments.
- **Dependencies:** TYPE-002 and FFI-001; RFC-0005.
- **Future validation:** Cross-language layout conformance tests.
- **Status:** PROPOSED.

### FFI-003 — Foreign ownership and errors
- **Description:** FFI contracts shall define resource ownership transfer, lifetime, nullability, and error translation for every supported boundary shape.
- **Justification:** ABI compatibility alone does not define safe resource use (P02, P05, P07).
- **Priority:** SHOULD; long-term.
- **Principles:** P02, P05, P07, P09. **Use cases:** UC-003, UC-006, UC-007.
- **Acceptance:** Each supported boundary fixture specifies owner and error outcome for success and failure paths and passes leak/double-release and error-mapping tests.
- **Dependencies:** Ownership, nullability, error model; RFC-0002, RFC-0005.
- **Future validation:** Instrumented FFI integration tests and contract review.
- **Status:** TBD.

## HW — Hardware

### HW-001 — Volatile access semantics
- **Description:** Volatile memory access shall have specified observable access behavior and shall be distinguished from atomicity and inter-thread synchronization.
- **Justification:** MMIO access and shared-memory ordering solve different problems (P08).
- **Priority:** SHOULD; long-term.
- **Principles:** P05, P06, P08. **Use cases:** UC-005, UC-006, UC-008.
- **Acceptance:** A target conformance fixture preserves the specified volatile reads/writes, while a separate invalid fixture cannot use volatile access as proof of atomic synchronization.
- **Dependencies:** Memory model, target architecture definitions; RFC-0004.
- **Future validation:** Compiler code-generation tests and target/emulator integration.
- **Status:** PROPOSED.

### HW-002 — Architecture-specific operations
- **Description:** Assembly and architecture-specific instructions shall be explicitly target-scoped and expose their required inputs, outputs, clobbers, and privilege assumptions.
- **Justification:** Keep low-level access available while identifying portability and safety obligations (P08).
- **Priority:** SHOULD; long-term.
- **Principles:** P05, P08, P10. **Use cases:** UC-006, UC-007, UC-008, UC-009.
- **Acceptance:** An operation unavailable on the selected target is rejected; supported test fixtures preserve declared inputs/outputs and list required target features.
- **Dependencies:** Target model, unsafe boundary, assembler integration; RFC-0004.
- **Future validation:** Target-specific compile tests, disassembly checks, and hardware/emulator tests.
- **Status:** PROPOSED.

### HW-003 — Uniform physical-address semantics
- **Description:** One portable meaning for arbitrary physical addresses across all targets is not required.
- **Justification:** Address maps and privileges are platform-specific (P08, P10).
- **Priority:** OUT_OF_SCOPE.
- **Principles:** P08, P10. **Use cases:** UC-006, UC-007, UC-008.
- **Acceptance:** Specifications identify physical-address behavior as target-defined and do not claim a universal mapping.
- **Dependencies:** Target-specific memory map contracts.
- **Future validation:** Target documentation audit.
- **Status:** PROPOSED.

## TOOL — Toolchain

### TOOL-001 — Explicit compilation target
- **Description:** A compiler invocation shall resolve to a declared target triple or equivalent target identity before target-dependent code generation.
- **Justification:** Native artifact and ABI behavior depend on the target (P03, P07).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P03, P07, P10. **Use cases:** UC-001, UC-003, UC-005.
- **Acceptance:** A supported-target fixture records the resolved architecture, operating environment, and ABI; an unsupported target fails before artifact emission.
- **Dependencies:** Target registry and driver design; architecture overview.
- **Future validation:** Driver tests and artifact-header inspection.
- **Status:** PROPOSED.

### TOOL-002 — Source-located diagnostics
- **Description:** Syntax and semantic errors shall identify the source file and a location span for the primary error.
- **Justification:** Make compiler failures actionable and testable (P05).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P05. **Use cases:** UC-001, UC-003.
- **Acceptance:** For each diagnostic fixture, output identifies the expected file and span and does not point outside the source text.
- **Dependencies:** Source manager and diagnostic model; architecture overview.
- **Future validation:** Golden diagnostic tests and malformed-input tests.
- **Status:** PROPOSED.

### TOOL-003 — Reproducible artifacts
- **Description:** Evaluate whether equivalent source, toolchain, target, and declared inputs should produce byte-identical artifacts; any accepted exception shall be documented.
- **Justification:** Reproducibility supports audit and deployment but may depend on linker and platform metadata (P06).
- **Priority:** COULD; long-term.
- **Principles:** P03, P06. **Use cases:** UC-003, UC-007, UC-008.
- **Acceptance:** If adopted, two clean builds with identical declared inputs produce identical hashes or a documented normalized diff on the specified target.
- **Dependencies:** Build input model, timestamps, linker, debug metadata; OQ-016.
- **Future validation:** Repeated clean-build comparisons.
- **Status:** TBD.

## PORT — Portability

### PORT-001 — Declared target availability
- **Description:** Each compiler release shall document the exact target/ABI combinations it accepts and the artifacts it can emit for them.
- **Justification:** Prevent broad portability claims based only on architecture-neutral source (P03, P10).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P03, P06, P10. **Use cases:** UC-001, UC-003, UC-004.
- **Acceptance:** Every listed target has at least one compile/link conformance result; unlisted targets are rejected or marked unsupported.
- **Dependencies:** Target registry, linker and runtime interfaces.
- **Future validation:** Per-target CI/conformance matrix when available.
- **Status:** PROPOSED.

### PORT-002 — Freestanding service declaration
- **Description:** A freestanding target description shall identify required startup, platform, runtime, and linker-provided services.
- **Justification:** Distinguish native code generation from a usable bare-metal artifact (P03, P04).
- **Priority:** SHOULD; long-term.
- **Principles:** P03, P04, P08. **Use cases:** UC-005, UC-007, UC-008.
- **Acceptance:** For each supported freestanding target, artifact/link tests account for every non-language service dependency and identify its provider.
- **Dependencies:** EXEC-002/003, ABI and startup model; RFC-0003.
- **Future validation:** Link-map audit and emulator or hardware boot test.
- **Status:** PROPOSED.

### PORT-003 — Universal ABI compatibility
- **Description:** Identical binary layout and calling convention across all architectures and operating systems is not required.
- **Justification:** Native ABIs are target-specific; portability should be explicit rather than assumed (P07, P10).
- **Priority:** OUT_OF_SCOPE.
- **Principles:** P07, P10. **Use cases:** UC-003, UC-006, UC-010.
- **Acceptance:** Every ABI-dependent guarantee names a target ABI and no document claims universal binary compatibility.
- **Dependencies:** Target-specific ABI specifications.
- **Future validation:** Documentation and FFI matrix audit.
- **Status:** PROPOSED.

## DIAG — Diagnostics

### DIAG-001 — Primary error location
- **Description:** Every compiler-reported source error shall include a valid primary source location when source text is available.
- **Justification:** Make failures reviewable and support tooling (P05).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P05. **Use cases:** UC-001, UC-010.
- **Acceptance:** All diagnostic fixtures with source input include a file and non-empty in-range span; command-line and internal failures are classified separately.
- **Dependencies:** TOOL-002 and source map.
- **Future validation:** Golden diagnostic and source-span tests.
- **Status:** PROPOSED.

### DIAG-002 — Stable diagnostic identity
- **Description:** User-facing diagnostics should have stable identifiers independent of wording so tools and documentation can refer to them.
- **Justification:** Support IDEs, linting, and regression tests without parsing prose (P05).
- **Priority:** SHOULD; long-term.
- **Principles:** P05. **Use cases:** UC-001, UC-003.
- **Acceptance:** Every stable diagnostic has a unique identifier; tests can select it without matching the full message text.
- **Dependencies:** Diagnostic taxonomy and output format.
- **Future validation:** Diagnostic registry uniqueness and tooling integration tests.
- **Status:** PROPOSED.

### DIAG-003 — Actionable explanations
- **Description:** Where a violated rule has a safe, unambiguous correction, diagnostics may provide a linked explanation or suggestion without changing program semantics.
- **Justification:** Reduce the cost of explicit rules while avoiding misleading automated fixes.
- **Priority:** COULD; long-term.
- **Principles:** P01, P05. **Use cases:** UC-001, UC-010.
- **Acceptance:** Every published suggestion is attached to a tested diagnostic case and does not alter source unless the user explicitly applies it.
- **Dependencies:** Diagnostic taxonomy, editor/tool interfaces.
- **Future validation:** Golden tests and usability review.
- **Status:** TBD.

## SPEC — Specification

### SPEC-001 — Normative status labeling
- **Description:** Every language rule shall be clearly marked normative or explanatory and point to an approved specification source before implementation relies on it.
- **Justification:** Separate concepts, proposals, and settled behavior (P05, P10).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P05, P10. **Use cases:** UC-001, UC-003, UC-010.
- **Acceptance:** A specification audit finds no implemented rule without a normative identifier and no proposal presented as approved.
- **Dependencies:** Specification governance and RFC disposition process.
- **Future validation:** Traceability and implementation-to-spec audit.
- **Status:** PROPOSED.

### SPEC-002 — Conformance case for accepted rules
- **Description:** Each implemented normative rule shall have at least one positive or negative conformance case appropriate to its behavior.
- **Justification:** Tie design intent to observable compiler behavior (P05).
- **Priority:** MUST; first experimental compiler.
- **Principles:** P05, P09. **Use cases:** UC-001, UC-003, UC-006, UC-010.
- **Acceptance:** Every rule in the experimental compiler subset maps to a test that demonstrates its required acceptance, rejection, or runtime result.
- **Dependencies:** Normative rule IDs, test harness, compiler subset definition.
- **Future validation:** Automated conformance run and coverage report.
- **Status:** PROPOSED.

### SPEC-003 — Document platform-dependent behavior
- **Description:** Implementation-defined behavior and target-dependent limitations shall be enumerated for each supported target; undefined behavior shall be precisely scoped.
- **Justification:** Avoid portability assumptions and make responsibility boundaries explicit (P05, P07, P10).
- **Priority:** SHOULD; long-term.
- **Principles:** P05, P06, P07, P10. **Use cases:** UC-003, UC-005, UC-006, UC-008.
- **Acceptance:** A spec review finds each target-dependent rule referenced by a conformance case in a target table and each undefined operation in a named rule.
- **Dependencies:** Execution, memory, ABI, and target specifications; glossary.
- **Future validation:** Cross-target specification audit and differential tests.
- **Status:** PROPOSED.
