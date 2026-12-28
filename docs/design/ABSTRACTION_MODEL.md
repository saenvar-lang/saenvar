# Progressive Abstraction Model

**Status: PROPOSED.** The four levels below are use-case lenses for design exploration. They are not language modes, approved profiles, or evidence of target support. No syntax or compiler flag is defined here.

## Conceptual levels

| Level | Purpose | Intended audience | Expected facilities | Constraints and admitted dependencies | Intended safety model | Memory needs | Illustrative applications |
|---|---|---|---|---|---|---|---|
| Application | Productivity for hosted applications | Application developers and teams | High-level collections and I/O libraries, diagnostics, ergonomic error handling, optional concurrency facilities | May use platform services and selected library/runtime components; startup and allocation costs should be inspectable | Prefer statically checkable invariants; allow explicit runtime checks and reviewed escape hatches | Dynamic memory may be available, but allocation source and lifetime expectations should be discoverable | CLI tools, network services, desktop applications |
| Systems | Direct control over memory and resources | Systems and library developers | Explicit allocation strategy, layouts, lifetimes, atomics, C interoperability, target-aware operations | Platform APIs and allocators are explicit dependencies; hidden allocation and mandatory scheduling are not assumed | Strong local checks where feasible, with explicit obligations around raw pointers and foreign boundaries | Fixed, arena, caller-provided, or dynamic storage depending on requirements | Native libraries, data processing, engines, system services |
| Embedded | Operation under constrained resources | Firmware and embedded developers | Static storage, bounded or caller-provided allocation, peripheral access, target-specific atomics and diagnostics | Small platform support may be used; memory, startup, and device dependencies must be declared | Checkable bounds and ownership where feasible; device and interrupt boundaries require explicit contracts | Tight budgets, often fixed or statically bounded; exact limits belong to a board/target specification | Sensor controller, communication firmware, small real-time component |
| Bare-metal | Execution without an operating system | Kernel, boot, firmware, and hardware developers | Freestanding entry and linking, object output, ABI control, assembly hooks, MMIO and CPU-specific operations | No OS, hosted startup, scheduler, allocator, or runtime is assumed; platform support can be supplied by the program | Explicit unsafe or privileged boundaries with stated preconditions; no claim that disabling checks is safe | Caller-defined regions, static memory, or a deliberately supplied allocator; heap is optional | Boot stage, kernel module, device driver, standalone board program |

## Properties to share across levels

The following are proposed invariants across all levels:

1. Core type and value meanings remain consistent; profile selection must not silently redefine an operation (P10).
2. Resource ownership and external effects are documented in APIs, even if the exact enforcement varies (P02, P09).
3. Any safety guarantee names its scope and assumptions; privileged or unchecked operations retain explicit obligations (P05, P08).
4. Platform-dependent behavior, ABI assumptions, and required services are visible (P03, P04, P07, P10).
5. Diagnostics identify the source location and violated rule when the compiler can do so (requirements DIAG).
6. A level can depend on facilities from another level through ordinary, specified interfaces; level labels do not create incompatible dialects (P01).

## Composition questions

Several compositions remain open. A compilation profile could select available facilities and checks, but must avoid semantic drift. Capabilities could grant access to effects or privileged operations, but may add type-system and inference complexity. Libraries could provide higher-level abstractions without language modes, but cannot alone describe compiler-enforced safety or runtime requirements. Execution environments could identify hosted or freestanding assumptions, but do not settle resource or safety rules. A combined model may be needed.

The open questions and trade-offs are recorded in [OPEN_QUESTIONS.md](OPEN_QUESTIONS.md). RFC-0001 and RFC-0003 explore progressive abstraction and execution composition. A later RFC must define the chosen terms and acceptance tests before any profile becomes normative.
