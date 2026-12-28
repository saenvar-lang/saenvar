# Representative Use Cases

**Status: PROPOSED.** These scenarios define evaluation needs, not implemented applications or promises of support. Validation phases below are planning labels only: Phase 0.3 (specification decisions), Phase 1 (hosted experimental compiler), Phase 2 (native interoperability and performance evaluation), and Phase 3 (embedded and freestanding evaluation). Their scope and sequence remain subject to review.

## UC-001 — Command-line application

1. **Problem:** Build a maintainable hosted tool that parses inputs, reports errors, and writes results.
2. **Requirements:** LANG-001, EXEC-001, TOOL-002, DIAG-001, PORT-001.
3. **Constraints:** OS and filesystem services are available; startup and library costs must be known; no specific CLI syntax is assumed.
4. **Language resources:** Argument and text handling, structured error results, module composition, diagnostics, and optional allocation facilities.
5. **Expected behavior:** The program can use hosted services while its platform and library dependencies are discoverable.
6. **Success criteria:** A future conformance example builds for one declared hosted target, accepts documented inputs, returns documented status/results, and reports a source-located compile error for a deliberately invalid program.
7. **Risks and trade-offs:** Ergonomic libraries can add startup, allocation, or runtime dependencies; too much explicit plumbing can hurt ordinary application work.
8. **Future validation:** Phase 1, after hosted execution and diagnostic requirements are specified.

## UC-002 — Network service

1. **Problem:** Serve concurrent requests with explicit control over resource use and failure handling.
2. **Requirements:** LANG-002, MEM-003, SAFE-002, EXEC-003, PERF-001.
3. **Constraints:** Network APIs and scheduling are platform services; latency depends on workload, OS, hardware, compiler, and configuration.
4. **Language resources:** Concurrency primitives or libraries, bounded queues, cancellation/lifetime rules, resource cleanup, and observable allocation paths.
5. **Expected behavior:** The service states which facilities schedule work and how request resources are released on success, failure, and cancellation.
6. **Success criteria:** A future prototype passes specified concurrency and cleanup tests; any latency or memory claim is reported with a reproducible workload and target, without treating it as a language-wide guarantee.
7. **Risks and trade-offs:** Stronger static concurrency rules may restrict patterns; runtime scheduling can conflict with minimal-runtime goals; blocking and cancellation semantics are open.
8. **Future validation:** Phase 2, after concurrency and runtime contracts are specified.

## UC-003 — Native library interoperable with C

1. **Problem:** Expose a reusable Saenvar library to a C host and call a C library from Saenvar.
2. **Requirements:** FFI-001, FFI-002, FFI-003, TOOL-003, PORT-003.
3. **Constraints:** ABI and layouts vary by target; foreign callers may violate assumptions; errors and resource ownership cross the boundary.
4. **Language resources:** Explicit C ABI declarations, defined layout rules, pointer contracts, ownership transfer rules, and error mapping.
5. **Expected behavior:** Boundary declarations identify the target ABI and make lifetime, nullability, and error responsibilities reviewable.
6. **Success criteria:** A paired C/Saenvar test exchanges documented scalar and aggregate values, invokes both directions, and verifies error and resource-release behavior on each declared target.
7. **Risks and trade-offs:** ABI drift, incompatible layouts, unwinding across the boundary, and allocator mismatch can cause failures that static checks cannot automatically prevent.
8. **Future validation:** Phase 2, after an ABI specification and target matrix exist.

## UC-004 — High-performance data processing

1. **Problem:** Process large datasets with an explicit memory layout and measurable resource cost.
2. **Requirements:** MEM-002, PERF-001, PERF-002, TYPE-002, EXEC-001.
3. **Constraints:** Results depend on data distribution, hardware, compiler, optimization settings, and memory system.
4. **Language resources:** Predictable representation, explicit allocation, slices or equivalent views, vector/atomic facilities where justified, and profiling hooks.
5. **Expected behavior:** The program can select a memory strategy and inspect generated behavior without changing the meaning of its operations through a profile switch.
6. **Success criteria:** A future benchmark suite produces correct output and records compiler, target, input, memory use, and timing methodology; no advantage is claimed without comparable baselines.
7. **Risks and trade-offs:** Low-level control increases complexity; abstraction costs may differ by target; unsafe optimizations can invalidate correctness.
8. **Future validation:** Phase 2, after semantics are stable enough for representative benchmarks.

## UC-005 — Memory-limited embedded system

1. **Problem:** Run firmware on a target with limited RAM, flash, and platform services.
2. **Requirements:** MEM-002, EXEC-002, PERF-001, PORT-002, TOOL-001.
3. **Constraints:** Board startup, linker script, interrupt model, hardware, and vendor ABI are target-specific; resource ceilings must come from the board specification.
4. **Language resources:** Static storage, bounded or caller-provided allocation, freestanding output, target-specific diagnostics, and explicit peripheral access.
5. **Expected behavior:** The application builds without unrequested hosted services and its declared memory/runtime dependencies can be inspected.
6. **Success criteria:** A future board prototype links and boots with documented startup support, stays within board-provided memory limits, and passes an integration test on the named board or simulator.
7. **Risks and trade-offs:** Toolchain availability, interrupt safety, memory fragmentation, and missing diagnostics can constrain use; no universal memory bound is implied.
8. **Future validation:** Phase 3, after at least one board and toolchain are selected for evaluation.

## UC-006 — Device driver

1. **Problem:** Communicate with a device through registers, interrupts, DMA, or a platform driver interface.
2. **Requirements:** HW-001, HW-002, SAFE-001, PORT-003, FFI-001.
3. **Constraints:** Device register behavior, ordering, privileges, and driver ABI are hardware/OS-specific.
4. **Language resources:** Volatile MMIO semantics, atomics/barriers, pointer and alignment rules, interrupt-safe resource handling, and foreign kernel interfaces.
5. **Expected behavior:** Device operations state their ordering and safety assumptions; volatile access is not treated as a substitute for synchronization.
6. **Success criteria:** A future driver test on a documented device or emulator verifies register reads/writes, ordering assumptions, and error paths against the device contract.
7. **Risks and trade-offs:** Incorrect hardware assumptions may not be caught by language checks; platform API changes and privilege boundaries remain external.
8. **Future validation:** Phase 3, after hardware and OS interfaces are selected.

## UC-007 — Kernel module

1. **Problem:** Add a component to an operating-system kernel without relying on a hosted process runtime.
2. **Requirements:** EXEC-002, FFI-001, HW-002, SAFE-001, TOOL-003.
3. **Constraints:** Kernel ABI, calling convention, allocator, synchronization, and initialization are controlled by the target OS.
4. **Language resources:** Freestanding library output, C-compatible boundary, explicit allocation and ownership, atomics, and controlled unsafe operations.
5. **Expected behavior:** The module links against declared kernel services and includes no unintended user-space startup or runtime component.
6. **Success criteria:** A named kernel integration test loads the module, exercises a documented service, and verifies unload/error cleanup; artifact inspection confirms only declared dependencies.
7. **Risks and trade-offs:** Kernel bugs can crash the system; ABI compatibility and safety claims must be scoped to the target and kernel contract.
8. **Future validation:** Phase 3 or later, after the chosen kernel ABI and module format are specified.

## UC-008 — Bare-metal program

1. **Problem:** Start and control a processor without an operating system.
2. **Requirements:** EXEC-002, HW-001, HW-003, PORT-002, TOOL-003.
3. **Constraints:** Reset vector, startup code, memory map, linker script, calling convention, and peripheral behavior are architecture/board-specific.
4. **Language resources:** Freestanding object/executable generation, explicit entry and startup integration, assembly interop, fixed memory, and MMIO rules.
5. **Expected behavior:** Required startup helpers and runtime components are explicitly supplied or absent, and the resulting image conforms to the selected board contract.
6. **Success criteria:** A documented image builds, passes static artifact/map checks, and boots in a named emulator or on a named board to produce an observable test result.
7. **Risks and trade-offs:** A source-level success does not guarantee valid hardware behavior; debugging and tool support may be limited.
8. **Future validation:** Phase 3, after target, ABI, and startup specifications exist.

## UC-009 — Game engine

1. **Problem:** Combine data-oriented hot loops, graphics/audio APIs, tools, and higher-level editor or asset workflows.
2. **Requirements:** LANG-003, MEM-002, PERF-001, HW-002, FFI-002.
3. **Constraints:** Platform APIs, GPU drivers, frame timing, asset sizes, and build requirements vary by platform.
4. **Language resources:** Explicit allocators/arenas, predictable layout, native library calls, optional higher-level tooling, and profiling.
5. **Expected behavior:** High-level modules and low-level frame-critical modules can share types and call boundaries with documented costs and ownership.
6. **Success criteria:** A future prototype runs one representative workload, checks memory/resource cleanup across repeated frames, and reports target-specific frame and memory measurements with method and baseline.
7. **Risks and trade-offs:** Arena lifetime mistakes, ABI-heavy platform code, and complexity across multiple profiles; performance can be dominated by libraries and hardware.
8. **Future validation:** Phase 2, with later platform expansion only after APIs and measurements are reproducible.

## UC-010 — Application combining abstraction levels

1. **Problem:** Compose hosted application logic with a systems module and a constrained or hardware-facing module.
2. **Requirements:** LANG-003, EXEC-003, PORT-003, SAFE-001, FFI-002.
3. **Constraints:** Module boundaries must preserve a coherent type/semantic model while allowing explicitly different permissions and dependencies.
4. **Language resources:** Stable module interfaces, capability/effect declarations, explicit unsafe and foreign boundaries, and profile-aware dependency reporting.
5. **Expected behavior:** One module can request low-level authority without silently granting that authority to unrelated application code; cross-level values follow shared rules.
6. **Success criteria:** A future integration test builds modules at two proposed levels, verifies shared-value behavior, rejects an undeclared privileged operation, and reports the final runtime/platform dependencies.
7. **Risks and trade-offs:** Capability propagation and profile composition can increase type and build complexity; abstractions may leak target assumptions.
8. **Future validation:** Phase 0.3 for semantics and boundaries, then Phase 1 or later for a compiler prototype.
