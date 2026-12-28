# Compiler Implementation Language Evaluation

**Status: Historical PROPOSED evaluation from 2026-12-26.** At the time of this evaluation, no implementation language had been selected. Phase 1.0 later approved Rust for the initial compiler implementation language in ADR-0002, without approving a backend or target. Scores below remain provisional judgments about Saenvar's stated requirements, not measurements of candidate compilers or developer productivity.

## Scope and scoring method

The compiler implementation language is distinct from the Saenvar source language, target architecture, and backend. The evaluation assumes a compiler initially developed on Windows x86-64, with Linux host support also desired, a project-owned semantic model, and native object output through an external backend/toolchain. It does not assume that any tool is installed; a read-only PATH check found only Python among `rustc`, `cargo`, CMake, MSVC, Clang, GCC, Zig, `ld`, and `lld`. Tool availability is environment evidence, not an adoption criterion.

Scores use the requested 1–5 scale: **1** is a material mismatch, **2** weak, **3** adequate with important gaps, **4** strong, and **5** especially aligned. An integer score is provided only as a provisional comparative judgment; a score is not a factual property of a language. Confidence is lower for maintainability and productivity because no Saenvar team prototype or user study exists.

## Weighted score matrix

| Criterion | Weight | Rust | C++ | C | Zig |
|---|---:|---:|---:|---:|---:|
| Safety and reliability | 20% | 5 | 2 | 2 | 2 |
| Backend integration | 15% | 4 | 5 | 4 | 3 |
| Maintainability | 15% | 4 | 3 | 2 | 3 |
| Resource control | 10% | 4 | 5 | 5 | 5 |
| Ecosystem maturity | 10% | 5 | 5 | 5 | 3 |
| Compiler portability | 10% | 4 | 4 | 5 | 4 |
| Development and test tools | 10% | 5 | 4 | 4 | 4 |
| Productivity | 5% | 4 | 3 | 2 | 3 |
| Future self-hosting viability | 5% | 4 | 5 | 4 | 4 |
| **Weighted total / 5** | **100%** | **4.40** | **3.80** | **3.50** | **3.25** |

Calculation: sum of `(criterion score × criterion weight)` divided by 100. The criteria and weights are the owner's proposed rubric. They are not objective truths and are not approved by this document.

## Score rationale by criterion

| Criterion | Evidence and rationale for relative scores |
|---|---|
| Safety and reliability | Rust scores 5 because safe Rust statically checks ownership/borrowing classes and the official compiler itself is written in Rust; unsafe FFI still requires obligations. C++ (2), C (2), and Zig (2) permit lower-level memory operations without a comparable general ownership proof. C++ RAII helps resource cleanup but is not a whole-program memory-safety guarantee. Zig safety modes and diagnostics need a separate operation-by-operation audit; no general memory-safety guarantee is assumed. |
| Backend integration | C++ scores 5 for direct use of LLVM's C++ API and existing compiler ecosystem. Rust scores 4 because Cranelift is Rust-native and LLVM has a usable C interface, but binding/version coordination and API coverage need a prototype. C scores 4 through LLVM's C API, with a narrower abstraction and more manual interface work. Zig scores 3: its compiler uses LLVM where its self-hosted backend does not cover a target, but consuming those internals as a separate compiler's stable library interface is not established. |
| Maintainability | Rust (4) offers strong types and ownership to constrain compiler state and memory mistakes. C++ (3) has mature conventions and abstractions but a larger feature surface and manual lifetime hazards. C (2) has a small core but requires more discipline and bespoke abstractions for large compiler data structures. Zig (3) emphasizes explicitness, but current release/API evolution and the smaller contributor pool increase project-specific risk. These are hypotheses, not measured maintenance rates. |
| Resource control | C++, C, and Zig score 5 because storage and representation can be controlled directly. Rust scores 4: ownership helps resource validity, while allocation and layout remain available through libraries and explicit APIs; the compiler still needs to manage arenas, interning, and parallel memory use deliberately. |
| Ecosystem maturity | Rust, C++, and C score 5 for established native compiler, testing, and platform ecosystems; the precise library choices still require review. Zig scores 3 because tagged releases and useful cross-compilation exist, but its 0.x release status and current backend/target gaps create more change risk. |
| Compiler portability | C scores 5 because mature C toolchains are available across many hosts and targets. Rust, C++, and Zig score 4: all have documented Windows/Linux paths, but build dependencies, target support, ABI details, or bootstrap requirements vary. None is presumed portable without CI on named hosts. |
| Development and test tools | Rust scores 5 for Cargo/rustc and compiler testing facilities; C++ (4) and C (4) have mature debuggers, sanitizers, and build ecosystems but require a project to assemble conventions/tooling; Zig (4) provides integrated tooling, with release stability to review. Actual Saenvar test needs are not yet prototyped. |
| Productivity | Rust (4) benefits from compiler-oriented types and diagnostics but carries a learning curve. C++ (3) has powerful libraries and tools but substantial language complexity. C (2) is straightforward at the syntax level but needs more hand-built data structure and safety discipline. Zig (3) has explicit APIs but a smaller ecosystem. No comparative time study exists, so confidence is low. |
| Future self-hosting viability | C++ (5) and Rust (4) have direct precedent in large compilers written in the same language; Zig (4) is itself self-hosted but its compiler's target/backend support is still evolving; C (4) is a practical bootstrap language but may make higher-level compiler structures more laborious. These scores indicate plausibility, not that Saenvar should self-host. |

## Candidate analysis

### Rust — provisional leading candidate

- **Benefits:** Ownership and type checking are useful for compiler data structures and parallel work; Rust has a mature test/build toolchain. `rustc` is self-hosted and its compiler guide documents backend paths for LLVM, Cranelift, and GCC.
- **Disadvantages and maintenance risks:** Learning curve; compile-time and build complexity; backend FFI and native dependency versions can be difficult. Unsafe bindings still need auditing. Rust's compiler bootstrap has a staged toolchain process, so source bootstrap is not independent of an existing Rust compiler.
- **Dependencies:** Rust toolchain and Cargo; a native linker/toolchain; backend crates or C/C++ interfaces if selected. Exact versions and licenses must be reviewed before adoption.
- **Windows/Linux:** Official Rust installation paths exist for Windows and Unix-like systems. Windows may require Visual Studio C++ build tools. No local toolchain was present on PATH, and no build was attempted.
- **Native-toolchain limits:** Rust's own compiler commonly uses LLVM and documents Cranelift/GCC backend support, but this does not make LLVM's C++ APIs directly safe or stable from Rust. An interface prototype is required.

### C++

- **Benefits:** Direct access to LLVM's primary API surface, broad compiler/library precedent, control over allocation and layout, and mature Windows/Linux native tooling.
- **Disadvantages and maintenance risks:** Manual lifetime and alias reasoning remain significant; large language surface and build variants can complicate conventions. C++ ABI and standard-library differences can leak into plugins or dependencies.
- **Dependencies:** Host C++ compiler and standard library, build generator, and selected native libraries. LLVM itself requires a modern C++ host toolchain; an LLVM dependency also introduces version and build-size management.
- **Windows/Linux:** LLVM documents Windows x64 builds using Visual Studio or Clang with Visual Studio present, and Linux builds using GCC/Clang. GCC's host/target notes also document Windows MinGW and Linux configurations. These are upstream build facts, not a tested Saenvar matrix.
- **Native-toolchain limits:** Best direct fit for LLVM; native target/link behavior remains dependent on linker, SDK, sysroot, and target ABI.

### C

- **Benefits:** Small language core, direct resource control, broad toolchain availability, easy boundary with C APIs, and a possible small bootstrap component.
- **Disadvantages and maintenance risks:** Manual memory and error discipline make large semantic and IR code easier to corrupt; generic data structures, invariants, and ownership conventions need project-built abstractions. C does not by itself simplify backend semantics.
- **Dependencies:** C compiler, platform headers, build/linker tools, and any LLVM C API or other library. Debug information and backend coverage may require lower-level APIs or a C++ bridge.
- **Windows/Linux:** GCC/Clang/MSVC-family C toolchains cover relevant environments, but exact versions and ABIs differ. The C language standard itself does not supply a cross-platform linker or SDK.
- **Native-toolchain limits:** C can call LLVM's C API, including target-machine object emission, but API coverage is narrower than LLVM's C++ surface. This should be tested against required debug, target, and low-level facilities.

### Zig

- **Benefits:** Explicit resource management and a compiler toolchain with native, cross-compilation, and C/C++ integration features. The language can be used to write low-level systems code.
- **Disadvantages and maintenance risks:** Smaller ecosystem; language/compiler evolution in the 0.x series; compiler and standard-library interfaces should not be treated as stable embedding APIs. A self-hosted compiler does not prove that all desired targets are covered by its own backend.
- **Dependencies:** Zig compiler release and, for source/bootstrap or target gaps, external bootstrap/toolchain components. The 0.17.1 platform table says x86-64 Windows machine code generation is available through an external backend such as LLVM, while generation without LLVM is not listed as supported there.
- **Windows/Linux:** The official download page lists stable 0.17.1 binaries for Windows x86-64 and Linux x86-64/AArch64. This is release distribution evidence, not an assessment of Saenvar integration.
- **Native-toolchain limits:** Useful driver compatibility and cross-compilation do not imply a supported embeddable backend API. Current Windows x86-64 target facts make it a less direct way to avoid LLVM for this project's first target.

## Sensitivity analysis

Two alternative weight sets show how the ranking changes. Scores are unchanged; only weights differ.

| Scenario | Safety | Backend | Maintainability | Resources | Ecosystem | Portability | Tools | Productivity | Self-host | Rust | C++ | C | Zig |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Owner's proposed weights | 20 | 15 | 15 | 10 | 10 | 10 | 10 | 5 | 5 | 4.40 | 3.80 | 3.50 | 3.25 |
| Backend-heavy review | 10 | 40 | 10 | 10 | 10 | 5 | 5 | 5 | 5 | 4.25 | 4.30 | 3.75 | 3.25 |
| Safety-heavy review | 30 | 10 | 15 | 10 | 5 | 5 | 10 | 5 | 10 | 4.45 | 3.55 | 3.20 | 3.15 |

The backend-heavy scenario narrowly places C++ above Rust; the safety-heavy scenario favors Rust. This demonstrates that the total is sensitive to values chosen by reviewers. The score table should support discussion, not substitute for a small integration experiment or owner approval.

## Recommendation for review

**PROPOSED:** use Rust as the leading implementation-language candidate for a future compiler prototype, with C++ retained as the alternative if direct LLVM integration materially outweighs memory-safety and maintenance goals. Evaluate a narrow Rust-to-LLVM C API path and a Rust-native Cranelift path against the first target before an ADR is approved. C may be considered for a minimal bootstrap utility, not assumed as the full compiler language. Zig remains a research candidate pending stability and backend-interface evidence.

This is a technical recommendation, not a selection. The recommendation could change after prototype effort, team experience, target needs, dependency review, or approval.

## Evidence register

| Source | Version/date checked | Evidence used | Limits |
|---|---|---|---|
| [Rust compiler development guide: overview](https://rustc-dev-guide.rust-lang.org/overview.html) and [code generation](https://rustc-dev-guide.rust-lang.org/backend/codegen.html) | Current guide, consulted 2026-12-26 | `rustc` is implemented in Rust; LLVM is usual codegen, with documented Cranelift and GCC paths; compiler stages and bootstrap are described. | Living guide; no Saenvar-specific integration test. |
| [Rust installation](https://rust-lang.org/tools/install/) and [Rust compiler license](https://rustc-dev-guide.rust-lang.org/licenses.html) | Current pages, consulted 2026-12-26 | Windows and Unix-like installation paths; Windows C++ build tools note; rustc source generally dual MIT/Apache-2.0. | Installation docs do not prove a particular target or backend combination. |
| [LLVM getting started](https://llvm.org/docs/GettingStarted.html), [CMake build](https://llvm.org/docs/CMake.html), [C target-machine API](https://llvm.org/doxygen/group__LLVMCTarget.html), and [developer policy](https://llvm.org/docs/DeveloperPolicy.html) | Current docs, consulted 2026-12-26 | Host platforms/toolchain requirements, target list, object emission API, C++ build requirements, and Apache-2.0 WITH LLVM-exception. | Target presence does not guarantee ABI, linker, debug-info, or freestanding behavior for Saenvar. |
| [GCC install notes](https://gcc.gnu.org/install/specific.html) | Current page (last modified 2026-09-17), consulted 2026-12-26 | Host/target-specific Linux and Windows/MinGW notes. | Not a complete guarantee for every distribution or supported version. |
| [Clang user manual](https://clang.llvm.org/docs/UsersManual.html) | Current page, consulted 2026-12-26 | C/C++ feature families, target-specific behavior, and toolchain component caveats. | Per-version feature table and external linker/sysroot still matter. |
| [Zig 0.17.1 download](https://ziglang.org/download/), [0.17.1 release notes](https://ziglang.org/news/0.17.1-released/), and [x86-64 Windows support table](https://ziglang.org/learn/platform-support/x86_64-windows/) | Stable 0.17.1, released 2026-11-03; consulted 2026-12-26 | Available Windows/Linux archives and target-specific reliance on LLVM for x86-64 Windows. | Tagged release facts may change; target table is not an embedding API guarantee. |
| [Cranelift overview](https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/README.md), [Wasmtime platform support](https://github.com/bytecodealliance/wasmtime/blob/main/docs/stability-platform-support.md), and [Wasmtime license](https://github.com/bytecodealliance/wasmtime/blob/main/LICENSE) | Current repository pages, consulted 2026-12-26 | Cranelift's role, listed native ISAs, and project license. | Wasmtime's production use does not prove all Saenvar AOT, debug, or freestanding needs. |

The following evidence is absent: a Saenvar compiler prototype in any candidate, team productivity data, target conformance runs, measured memory/build times, and dependency/license review for a concrete pinned dependency graph.
