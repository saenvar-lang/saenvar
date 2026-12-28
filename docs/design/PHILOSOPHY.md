# Design Philosophy

**Status: PROPOSED.** Saenvar's slogan is **Many forms. One essence.** The project explores this hypothesis: the amount of control a programmer must exercise should track the needs of the software, without requiring a change of language when the required abstraction level changes. This is a design direction, not evidence that the goals have been achieved.

## Core hypothesis

Applications, libraries, systems software, operating-system components, firmware, and bare-metal programs should be able to share a coherent semantic foundation. Higher-level facilities may improve productivity, while lower-level operations remain available through explicit, reviewable boundaries. It remains open whether this should be composed through profiles, capabilities, libraries, execution environments, or another model.

## Proposed principles

### P01 — Progressive Abstraction

Support higher-level abstractions while preserving access to lower-level mechanisms when a use case requires them. Investigate composition within one language model rather than separate incompatible dialects. Evaluate both the transition between levels and the costs each abstraction introduces. **Status: PROPOSED.**

### P02 — Explicit Resource Control

Make allocation, resource lifetime, release, execution cost, runtime dependencies, and external-resource access understandable. Provide a path to control consequential resource behavior where required. The balance between compiler-managed rules, library conventions, and programmer responsibility is **TBD**. **Status: PROPOSED.**

### P03 — Native Execution

Treat native compilation as a central objective. Investigate executables, shared and static libraries, object files, and artifacts for freestanding environments. No artifact format, backend, linker, target list, or achieved performance is implied. **Status: PROPOSED.**

### P04 — No Mandatory Runtime

A minimal program should not be required to use a garbage collector, scheduler, operating system, or complete runtime. Distinguish the language runtime from platform services, standard-library facilities, startup code, compiler support, and linker-provided helpers. Their exact boundaries are **TBD**. **Status: PROPOSED.**

### P05 — Verifiable Safety

Investigate checkable memory, type, concurrency, and resource-management rules. Define explicit boundaries for operations whose correctness depends on programmer obligations. Disabling a check does not make an operation safe; any removed guarantee and remaining obligation must be stated. No safety guarantee is claimed at this stage. **Status: PROPOSED.**

### P06 — Predictable Execution

Favor understandable semantics and observable costs. Keep semantic predictability, determinism, memory use, latency, and real-time guarantees distinct. Timing claims require evidence about hardware, target, compiler, configuration, and execution environment; the language alone cannot establish a universal timing bound. **Status: PROPOSED.**

### P07 — Interoperability

Treat C interoperability as an initial objective. Investigate ABI and data layout, external calls, pointers, ownership of foreign resources, existing libraries, and error translation. Compatibility must be specified per target and ABI rather than inferred from similar source syntax. **Status: PROPOSED.**

### P08 — Hardware Accessibility

Preserve a route to registers, physical and virtual addresses, memory-mapped devices, atomics, architecture-specific instructions, assembly integration, and volatile access. Target permissions and safety obligations must be explicit. **Status: PROPOSED.**

### P09 — Contracts and Capabilities

Investigate ways to express preconditions, postconditions, invariants, permissions, effects, and access restrictions. Distinguish facts established statically from checks performed at runtime and from obligations that remain unverified. **Status: PROPOSED.**

### P10 — Semantic Consistency

An operation should not acquire an arbitrary new meaning solely because a compilation profile changed. Availability, permissions, checks, and platform-dependent behavior may differ when those differences are explicit and documented. The semantic rules and profile composition are **TBD**. **Status: PROPOSED.**

## Trade-offs to resolve

Progressive abstraction may increase language and implementation complexity. Stronger static checks may reject programs that are valid under a particular hardware or platform contract. Explicit control can increase code and learning burden. Convenience facilities can require runtime services or obscure cost. These tensions must be evaluated against the use cases in [USE_CASES.md](USE_CASES.md), not settled by the slogan alone.

Requirements, open questions, and draft proposals are tracked in [REQUIREMENTS.md](REQUIREMENTS.md), [OPEN_QUESTIONS.md](OPEN_QUESTIONS.md), and the [RFC index](../../rfcs/README.md). No principle in this document is an implemented feature or a normative language rule.
