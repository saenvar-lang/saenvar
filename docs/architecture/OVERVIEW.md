# Conceptual Architecture Overview

**Status: PROPOSED outside the bounded Phase 1.0 lexer, Phase 1.1 parser/AST, and Phase 1.2 name-resolution/loop-context scopes.** This document describes the remaining compiler-pipeline hypothesis. The official source manager, lexer, parser, syntax AST, and bounded semantic analyzer exist; type checking, IR, backend, and driver remain unimplemented or unselected.

## Compiler pipeline proposal after Phase 0.3

```text
Compiler Driver -> Source Manager -> Lexer -> Parser -> AST
  -> Semantic Analysis -> Typed HIR -> Minimal Core IR when needed
  -> Optimization / Target Lowering -> Backend Interface
  -> Native Object Artifact -> External Linker
```

**Status: PROPOSED.** This phase refines the earlier pipeline hypothesis, but does not select technology or implement a compiler. HIR, MIR-like core IR, and target lowering are not required to be three separate representations from the first version. The first implementation proposal uses a typed semantic form and introduces one minimal verified control-flow representation when required. A separate LIR remains conditional on concrete target needs.

| Stage | Proposed responsibility |
|---|---|
| Source Code | Provide the user-authored program and any source-level configuration. File formats and module rules are **TBD**. |
| Lexer | Convert source bytes into tokens while tracking locations for diagnostics. SR-LEX-001 through SR-LEX-008 are approved and implemented for Core 0.1; behavior outside that subset remains **TBD**. |
| Parser | Recognize the approved SR-SYN-001 through SR-SYN-008 grammar and report bounded syntax diagnostics. Implemented in `compiler/frontend/parser`; later grammar and recovery changes remain subject to approval. |
| Abstract Syntax Tree | Represent approved syntax with source-backed spans and explicit recovery nodes. Implemented as flat arenas in `compiler/frontend/ast`. |
| Semantic Analysis | Resolve bounded symbol identities, lexical scopes, direct function calls, and nearest-loop transfers in `compiler/semantic`. Type, ownership, lifetime, contract, and capability checks remain **TBD**. |
| Typed HIR | Preserve source-level meaning, resolved symbols, types, normalized constructs, and locations. Exact invariants are **TBD**. |
| Minimal core IR | If needed, represent explicit control flow, values, and specified resource/effect operations for verification and transformation. SSA and block-parameter choices are **TBD**. |
| Optimization and target lowering | Transform verified operations while preserving specified semantics; introduce target-specific layout and calling-convention details only at reviewed boundaries. Passes and invariants are **TBD**. |
| Backend Interface | Query target/operation capabilities, reject unsupported semantics, and request object emission with structured diagnostics. No API is implemented or selected. |
| Object Code | Carry target-specific machine code and metadata as input to linking. Format selection is **TBD**. |
| Linker | Combine object code and required libraries, resolve symbols, and produce a target artifact. Toolchain and linking modes are **TBD**. |
| Native Executable | Resulting platform-native program, if the chosen target and build mode produce one. Artifact formats and runtime requirements are **TBD**. |

The driver is expected to coordinate inputs, diagnostics, stages, and outputs, but its interface is **TBD**. Dependency direction is proposed to be acyclic, with the driver orchestrating stage interfaces and foundational source-location/diagnostic contracts not depending on semantic or backend internals. Optimization placement and guarantees remain **TBD**.

## Candidate artifact and execution boundaries

Native output remains an objective, not an implemented capability. Executables, static and shared libraries, object files, and freestanding images are candidate artifact types for investigation. Their formats, target/ABI combinations, link requirements, and supported release scope remain **TBD**. A compiler producing an object file would not by itself prove that a complete executable or bootable image can be produced.

Design discussions should distinguish a language runtime, platform services, standard-library facilities, startup/entry code, and compiler/linker helper code. A minimal program is not intended to require a complete runtime, but the exact boundary and target requirements remain **TBD**. See the [abstraction model](../design/ABSTRACTION_MODEL.md) and [RFC-0003](../../rfcs/RFC-0003-runtime-and-execution-profiles.md).

## Phase 0.3 evaluation documents

- [Compiler architecture proposal](COMPILER_ARCHITECTURE.md)
- [Component boundaries](COMPONENT_BOUNDARIES.md)
- [IR architecture](IR_ARCHITECTURE.md)
- [Backend evaluation](BACKEND_EVALUATION.md) and [backend interface](BACKEND_INTERFACE.md)
- [Implementation-language evaluation](IMPLEMENTATION_LANGUAGE_EVALUATION.md)
- [Target strategy](TARGET_STRATEGY.md) and [runtime boundaries](RUNTIME_BOUNDARIES.md)
- [Compiler correctness](COMPILER_CORRECTNESS.md), [threat model](COMPILER_THREAT_MODEL.md), and [minimum viable compiler](MINIMUM_VIABLE_COMPILER.md)

## Open architecture choices

- Rust is approved in ADR-0002 only as the initial compiler implementation language; this does not approve backend or target choices.
- **PROPOSED:** a Saenvar-owned semantic model with a replaceable internal backend adapter; LLVM is the first adapter candidate, not an approved backend.
- **PROPOSED:** Windows x86-64 hosted PE/COFF as the first executable target, gated on an ABI and reproducible toolchain experiment.
- **TBD:** exact IR invariants, target ABI, link integration, runtime support, error recovery, and every technology version.
- **TBD:** whether profile/capability/library/hosted-freestanding composition can express abstraction levels without incompatible dialects.

These are review recommendations and evidence plans except for the bounded source, lexer, parser, AST, and name-resolution components already implemented. Other directory names in `compiler/` express intended separation only and do not indicate implemented components.
