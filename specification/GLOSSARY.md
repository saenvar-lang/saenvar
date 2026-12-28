# Saenvar Conceptual Glossary

**Status: PROPOSED; non-normative.** These entries provide working vocabulary for design discussions. They do not establish Saenvar syntax, type rules, or behavior. Future approved specifications may refine or replace a definition and must label the result normative.

| Term | Conceptual working definition | Future normative questions |
|---|---|---|
| **Resource** | A value, storage region, handle, service, or external facility whose availability or release matters to program behavior. | Which values carry obligations, and how are obligations represented and checked? |
| **Ownership** | The conceptual responsibility for a resource's valid use, transfer, and eventual release. It need not mean exclusive ownership unless a future rule says so. | Whether ownership is unique, shared, borrowed, inferred, or programmer-managed. |
| **Lifetime** | The interval in which a resource or reference is valid under the applicable program and platform rules. | Whether lifetimes are lexical, inferred, region-based, dynamic, or mixed. |
| **Borrowing** | Temporary access to a resource while another entity retains some ownership responsibility. | Allowed aliasing, mutation, escape, and concurrency rules. |
| **Allocation** | Obtaining storage for a value or data structure from a static region, stack, heap, arena, caller buffer, device, or other source. | Which operations allocate, how failure is represented, and which allocator supplies storage. |
| **Arena** | An allocation strategy that groups storage and often releases it as a region or at a common boundary. | Reset, nesting, alignment, failure, and lifetime semantics. |
| **Capability** | An explicit or inferred authority to use an operation or access a resource, such as file, network, device, or privileged memory access. | Whether authority is a type, value, effect, profile property, or combination. |
| **Contract** | A statement about conditions and guarantees around an operation, including preconditions, postconditions, and invariants. | Which conditions are proven statically, checked dynamically, or left to callers. |
| **Effect** | An operation's externally relevant behavior or dependency, such as allocation, I/O, mutation, synchronization, or failure. | Effect vocabulary, inference, annotation, and composition rules. |
| **Runtime** | Code or services needed to support language-defined execution beyond the emitted program's own instructions and platform APIs. | Exact boundary among startup, panic/error support, allocation, scheduling, compiler helpers, and libraries. |
| **Freestanding** | An environment where the program is not assumed to have the ordinary hosted operating-system services or startup model. | Required entry, link, I/O, allocation, and platform facilities for each target. |
| **Hosted environment** | An environment that supplies an operating system or platform services expected by a hosted program model. | Minimum services and how their providers are represented. |
| **Undefined behavior** | In language-design discussion, an operation for which a future normative specification imposes no required result or behavior under stated conditions. This entry does not declare any Saenvar operation undefined. | Whether undefined behavior is allowed, its scope, and its relation to checks, optimization, and security. |
| **Implementation-defined behavior** | Behavior selected by a compiler or target implementation where a future specification requires the choice to be documented. | Which choices are permitted and how compiler/target documentation is versioned. |
| **Abstraction cost** | A resource or execution consequence attributable to a language or library abstraction, such as allocation, representation, calls, code size, or required services. | Which costs are guaranteed, measurable, target-dependent, or intentionally unspecified. |
| **Execution profile** | A proposed named combination of available facilities, permissions, checks, and environment assumptions. It is not yet a command-line option or language mode. | Composition, defaults, semantic consistency, and dependency reporting. |
| **Compilation target** | A declared combination of architecture, platform/environment, ABI, and artifact expectations used during compilation. | Target identity format, supported combinations, and versioning. |

## Status distinction

Conceptual entries help authors use consistent words in design documents. A normative definition requires an approved specification with scope, exact behavior, examples, and conformance criteria. Until then, references to these terms are discussion aids and must not be treated as guarantees.
