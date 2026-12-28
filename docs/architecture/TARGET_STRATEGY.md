# Initial Target Strategy

**Status: PROPOSED. No target or ABI is approved.** The current development host is Windows 11 x86-64. Local tool availability is not used as an adoption criterion.

## Terms to keep separate

| Term | Meaning in this proposal |
|---|---|
| Host | Machine and operating system on which the compiler process runs. |
| Architecture | Instruction set and execution mode, such as x86-64 or AArch64. |
| Execution environment | Hosted operating system process, freestanding image, or another defined environment. |
| ABI | Calling convention, data layout, symbol rules, and related binary contract. |
| Object format | Container for code, data, symbols, and relocations, such as PE/COFF or ELF. |
| Linker | Tool that combines objects/libraries and resolves symbols/relocations for a target. |
| Startup services | Entry-point setup, process arguments, TLS, constructors, stack/runtime initialization, or equivalent platform work. |
| Runtime/libraries | Compiler support and language/platform library code required by a program. |

These layers are related but not interchangeable. An ELF object does not itself specify a complete freestanding boot contract; PE/COFF does not guarantee an MSVC-compatible ABI or available linker; an architecture does not uniquely determine an ABI.

## Candidate matrix

| Environment | Architecture | Suggested format | Questions before support |
|---|---|---|---|
| Windows hosted | x86-64 | PE/COFF | Select and test an ABI, object writer, linker, SDK/system libraries, startup model, and diagnostic mapping. |
| Linux hosted | x86-64 | ELF | Select ABI, linker, system libraries, process startup, and deployment baseline. |
| Freestanding | x86-64 | ELF or target-appropriate format | Define entry contract, image layout, memory map, linker script, helper-symbol policy, and boot handoff. This is not equivalent to a kernel. |
| Linux hosted | AArch64 | ELF | Validate target data layout, ABI, sysroot/libraries, linker, and cross-build workflow. |
| Embedded | ARM Cortex-M | ELF | Identify a precise core/ABI, instruction set features, linker script, startup/vector table, device support boundary, and atomic/interrupt model. |

## Recommended first executable target

**PROPOSED:** start with a hosted Windows x86-64 target using PE/COFF, conditional on an approved ABI and a reproducible linker/toolchain path. The current host makes native end-to-end diagnostics and artifact inspection direct. The choice does not claim that a usable linker, SDK, or codegen tool is installed; none was detected on PATH during read-only inspection. A small toolchain and ABI availability experiment is a gate before implementation approval. Linux x86-64 ELF remains the fallback if the Windows toolchain contract is not reproducible.

The first output should be a minimal executable with an explicitly stated hosted startup and library model. A separate freestanding x86-64 experiment can follow after object emission, entry-point, link, and artifact rules are explicit. It must not impose a kernel project as the initial compiler requirement.

## Incremental expansion proposal

1. Windows x86-64 hosted executable, exact ABI/toolchain still to be selected.
2. Linux x86-64 hosted ELF, demonstrating a second OS/ABI boundary.
3. Minimal x86-64 freestanding object/image with a documented entry contract and no implied OS kernel.
4. Linux AArch64 hosted ELF.
5. Precisely named ARM Cortex-M profile with selected core, ABI, startup, and linker setup.

The sequence is a proposal and may change after backend and toolchain experiments. Build reproducibility, cross-compilation, licensing, and debug support must be evaluated for each target.

## Evidence and limitations

LLVM's official target documentation lists X86, AArch64, ARM, and other targets; this supports candidate investigation, not Saenvar conformance. Cranelift's current upstream platform documentation lists x86_64 and AArch64, among other ISAs, but does not list Cortex-M. Candidate backend target lists and current Saenvar-specific ABI behavior were not experimentally verified in this phase. See the source registers in the backend and implementation-language evaluations.
