# Technical Positioning

**Status: PROPOSED.** This is a qualitative comparison of design paradigms, not a ranking. It makes no benchmark, adoption, security, or performance claims. The comparison was checked against the linked language references on 2026-12-26; version-specific details and target behavior still require focused research.

## Qualitative comparison

| Language | Abstraction and complexity | Safety and memory control | Predictability and runtime | Interoperability and low-level fit |
|---|---|---|---|---|
| C | Small core with facilities shaped heavily by libraries and platform conventions; abstraction is available through conventions and libraries | Programmer manages resources and pointer validity; the standard defines undefined and implementation-specific behavior that callers must account for | Native use is common; runtime and library dependencies depend on implementation and build choices | Direct access and C ABI make it a baseline for systems and foreign interfaces; details remain target-specific |
| C++ | Broad abstraction range, including templates and library abstractions; expressive power brings substantial language and toolchain surface | RAII and the type system support resource discipline, but do not establish whole-program memory safety; raw operations remain available | Native execution; hosted and freestanding implementation support differ, and runtime/library needs depend on selected facilities | Strong low-level and C ecosystem fit; C++ ABI and cross-toolchain compatibility require care |
| Rust | High-level facilities coexist with systems access; ownership and borrowing add a distinct static reasoning model and learning burden | Ownership and borrowing provide compile-time checks in safe Rust; `unsafe` exposes operations with programmer obligations and does not erase every other check | Native and `no_std` paths exist; a minimal binary still needs target-specific entry and panic decisions, and allocation facilities are separate from `core` | C ABI can be declared explicitly; layouts and resource contracts need careful boundary design; low-level use is a central use case |
| Zig | A systems-oriented surface emphasizes explicit control flow and allocator parameters; language evolution and toolchain behavior must be checked by release | Allocation strategy is supplied explicitly to APIs; the programmer remains responsible for memory correctness, with checks depending on the build and operation | Documentation describes no language runtime and supports freestanding-oriented use; platform setup and chosen libraries remain dependencies | C integration and target-oriented compilation are design strengths; ABI, target coverage, and compatibility must still be checked per release |
| Go | Compact, high-level package model with built-in concurrency constructs; lower-level concerns are often handled through packages and toolchain facilities | Strong static typing with garbage-collected storage; explicit manual ownership is not the primary model | The language specification describes garbage-collected storage and concurrency support; implementation runtime and platform services are material dependencies | C interaction is available through toolchain facilities, with boundary costs and constraints; ordinary Go is less aligned with no-OS targets |
| Swift | High-level value and reference abstractions support application work; Embedded Swift omits some dynamic features through compile-time specialization | ARC manages class-instance lifetimes, while value types and unsafe pointer APIs have different behavior and obligations | Native compilation is used on supported platforms; Embedded Swift still requires a small set of runtime entry points supplied by the platform | C interoperability is established; Embedded Swift documents C/C++ integration and bare-metal use, with target ABI and runtime-entry requirements to verify |
| Odin | Systems and data-oriented design with explicit custom allocators and a context mechanism; the language prioritizes a constrained set of approaches | Manual memory management places allocation and lifetime responsibility on the programmer; strong typing does not itself prove memory safety | Native toolchain and library/runtime boundaries should be evaluated per target; allocator choice is visible in APIs and context | Foreign blocks and C calling conventions are documented; direct low-level work is an intended fit, with target and ABI support to verify |

This table summarizes broad tendencies and deliberately avoids numerical ratings. “Predictability” is not a single property: stable semantics, deterministic results, bounded memory, latency, and real-time guarantees need separate evidence.

## What Saenvar is trying to investigate

The proposed problem is the cost of moving between application-level convenience and systems-level control: teams may need distinct languages, divergent safety models, or hidden runtime assumptions as requirements change. Saenvar asks whether one coherent semantic foundation can make those transitions explicit and composable. Whether this problem is sufficiently important, and whether one language can solve it without excess complexity, remains to be demonstrated.

## What Saenvar need not reinvent

- Native object formats, linkers, platform ABIs, C calling conventions, and established libraries should be reused where appropriate rather than re-created without evidence.
- Memory safety, ownership, borrowing, allocation strategies, contracts, capabilities, and effect systems have substantial prior art. Saenvar should compare those designs before proposing new terminology or mechanisms.
- Hosted I/O, networking, concurrency, diagnostics, and operating-system services can be supplied by libraries or platforms when their dependencies are explicit.
- Existing languages already demonstrate useful trade-offs. Reusing proven concepts does not require copying their syntax or exact semantics.

## Differentiators that need evidence

1. A useful application-to-bare-metal path with shared semantics and no incompatible dialects.
2. A safety model that offers checkable guarantees while retaining explicit resource and hardware control.
3. Costs and runtime dependencies that can be identified in source, specifications, and generated artifacts.
4. C interoperability that handles layout, ownership, errors, and ABI variation clearly.
5. A language surface small enough to learn and implement despite the breadth of intended targets.

These claims require reviewed specifications, working prototypes, conformance and interoperability tests, target-specific measurements, and usability evidence. None is established by this document.

## Research references

- C committee status and C23 reference material: [WG14 project status](https://www.open-std.org/JTC1/SC22/WG14/www/projects) and [C11 committee draft N1570](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf). N1570 is an older draft and is not cited as the current C standard.
- C++: [current public working draft](https://eel.is/c++draft/intro.scope) and its [hosted/freestanding scope](https://eel.is/c++draft/intro). It is a working draft, not a substitute for a purchased ISO edition.
- Rust: [ownership and borrowing](https://doc.rust-lang.org/stable/book/ch04-02-references-and-borrowing.html), [unsafe Rust](https://doc.rust-lang.org/stable/book/ch20-01-unsafe-rust.html), [`no_std`](https://doc.rust-lang.org/std/keyword.no_std.html), and [external ABI blocks](https://doc.rust-lang.org/reference/items/external-blocks.html).
- Zig: [0.15.1 language documentation](https://ziglang.org/documentation/0.15.1/) and its [overview](https://ziglang.org/learn/overview/). Claims are version-sensitive.
- Go: [language specification](https://go.dev/ref/spec), which describes Go as strongly typed and garbage-collected and documents concurrency support, plus the [`cgo` command reference](https://go.dev/cmd/cgo/) for C interaction.
- Swift: [Automatic Reference Counting](https://docs.swift.org/latest/documentation/the-swift-programming-language/automaticreferencecounting/), [C interoperability](https://docs.swift.org/main/documentation/swift/c-interoperability/), and [Embedded Swift](https://docs.swift.org/latest/documentation/embeddedswift/).
- Odin: [language overview](https://odin-lang.org/docs/overview/) and [binding to C](https://odin-lang.org/news/binding-to-c/). The C binding article is older and target-specific behavior requires current verification.

## Research gaps

- Verify exact C23 and current C++ freestanding requirements against the applicable published editions before using them as normative comparison points.
- Review current Rust target support, panic strategy, allocator requirements, and C ABI behavior for selected platforms.
- Recheck Zig's runtime, safety modes, ABI, and target support after version changes.
- Compare Go and Swift runtime/startup requirements on concrete hosted targets; verify Embedded Swift's target, ABI, and required entry points for each low-level target considered.
- Confirm Odin's current compiler maturity, target list, runtime composition, ABI behavior, and memory-safety limitations from current primary documentation.
- Conduct user studies and target-specific experiments before making claims about complexity, productivity, latency, footprint, or performance.
