# Phase 0.4 Approval Package

**Status: PROPOSED.** This package groups recommendations for owner review. It does not approve an RFC, ADR, language rule, implementation technology, license, target, or specification.

## Decisions recommended for review

| Topic | Candidate recommendation | Alternatives retained or deferred | Evidence needed before an implementation commitment |
|---|---|---|---|
| Initial compiler implementation language | Rust | C++ if direct backend integration materially changes engineering cost; C and Zig remain evaluated alternatives | Small equivalent frontend and backend integration experiment on Windows and Linux; dependency, license, build, debugging, and maintenance review |
| First code-generation backend | Evaluate LLVM first experimentally | Cranelift, restricted C transpilation, custom backend, and a hybrid adapter remain alternatives | Minimal object generation, target/toolchain integration, runtime-helper audit, licensing review, and semantic conformance experiment |
| First target | Windows x86-64 hosted | Linux x86-64 hosted is a comparison/fallback; freestanding and other architectures later | Reproducible compiler/linker toolchain, explicit ABI/startup mapping, object and linked artifact inspection |
| Semantic IR | Saenvar-owned typed semantic representation | Direct AST lowering and earlier/later CFG conversion remain alternatives | Type/effect/value representation prototype and verifier requirements tied to approved rules |
| Control-flow IR | Introduce CFG-oriented IR incrementally when control-flow analysis or lowering needs it | Keep a structured typed representation through an initial minimal compiler if sufficient | Compare pass invariants, diagnostics/source mapping, return analysis, and backend lowering on MVC-02/03 cases |
| Backend boundary | Internal backend interface separated from language specification | A single tightly coupled backend is a smaller short-term option; multiple backends are not a Phase 0.4 promise | Capability model and unsupported-operation behavior tested against one real backend, then a second adapter experiment if justified |
| Core 0.1 surface | Continue review of the proposed single-file, statically checked subset | Alternative syntax, literal inference, and error behavior remain open until owner review | Rule-by-rule RFC review and conformance-case review; no implementation may treat DRAFT rules as normative |

## Technical rationale

The proposed subset gives a future frontend a bounded surface: one source unit, explicit function signatures, primitive scalar values, initialized bindings, direct calls, structured control flow, and checked arithmetic. A typed Saenvar-owned representation could preserve source semantics before backend-specific lowering. A CFG representation can be introduced only when return analysis, control-flow validation, or native emission requires it.

LLVM is a candidate because Phase 0.3 documented it as a broad native code-generation infrastructure option. That evaluation is not proof that it is the best fit for Saenvar, nor that hosted Windows x86-64 output or freestanding support is already viable. Rust is the leading language candidate from the Phase 0.3 weighted evaluation, but that ranking is provisional and sensitive to criteria weights. The exact toolchain path and its maintenance burden need experiments.

## RFC disposition readiness

| RFC | Required owner/reviewer decision areas | Dependencies and experiments | Minimum acceptance evidence |
|---|---|---|---|
| RFC-0001 — Progressive Abstraction | Meaning shared across application, systems, embedded, and bare-metal compositions; semantic consistency and capabilities | Core semantics, profile composition, cross-profile examples | Explicit supported-operation contract, availability rules, and paired profile cases |
| RFC-0002 — Resource and Memory Model | Ownership, borrowing, lifetimes, allocation, arenas, release, aliasing, and external resources | Type model, effects, FFI, unsafe boundaries; later MVC-04 prototypes | Coherent examples for moves, borrows, aliasing, failure paths, and allocation providers with conformance cases |
| RFC-0003 — Runtime and Execution Profiles | Hosted/freestanding startup, helper support, libraries, failure handling, profile composition | Target/ABI, backend lowering, runtime boundary and link-map experiment | Named targets with explicit startup and symbol dependencies; hosted/freestanding artifact audits |
| RFC-0004 — Safety Boundaries | Checked/unchecked operations, caller obligations, memory and concurrency safety claims | Ownership model, hardware operations, contracts, diagnostics | Rule-level boundary examples and positive/negative cases showing obligations and failure behavior |
| RFC-0005 — C Interoperability | ABI, layout, calls, pointers, ownership, errors, and compatibility guarantees | Target ABI, memory model, calling conventions | Two-way C prototype, layout checks, ownership/error-path cases, and compatibility scope |

All five RFCs remain `DRAFT`. Their approval requires a separate review and owner action.

## Phase 0.3 ADR review

| ADR | Subject | Phase 0.4 contribution | Status after this phase |
|---|---|---|---|
| ADR-0002 | Compiler implementation language | Rust recommendation is supported as a candidate; prepare the toolchain experiment | `PROPOSED` |
| ADR-0003 | Initial code-generation backend | LLVM is recommended for first evaluation; no backend is selected | `PROPOSED` |
| ADR-0004 | Intermediate representation strategy | Saenvar-owned typed semantic IR, incremental CFG conversion recommended for review | `PROPOSED` |
| ADR-0005 | Initial target | Windows x86-64 hosted recommended as candidate | `PROPOSED` |
| ADR-0006 | Runtime and library boundaries | Retain separation of language semantics, compiler helpers, libraries, platform services, and startup | `PROPOSED` |
| ADR-0007 | Compiler modularity and backend interface | Internal backend interface recommended; portability is not presumed trivial | `PROPOSED` |

## Risks and consequences

- Rust plus LLVM may require a more involved integration, toolchain distribution, build, and licensing workflow than the recommendation implies.
- LLVM's target availability does not automatically establish a valid Saenvar ABI, startup path, freestanding environment, or helper-free output.
- A project-owned semantic IR increases initial design work but reduces reliance on backend-specific behavior as the language definition.
- An interface can expose capability mismatches but cannot make backend replacement trivial; lowering, ABI, debug information, and runtime-helper behavior differ.
- Checked arithmetic needs an implementable failure path in hosted and minimal environments. Core semantics do not yet choose a trap, handler, or support routine.
- Core 0.1 deliberately excludes pointers, allocation, FFI, and hardware operations. It cannot validate the project's broader safety or low-level goals.
- The first target recommendation follows the current development environment but still needs a reproducible target toolchain and owner approval.
- No license is selected; all technology and third-party licensing questions remain open.

## Owner approval requested

The owner is asked to review, separately, the candidate Core 0.1 language rules; the five RFC dispositions; ADR-0002 through ADR-0007 recommendations; the first implementation-language experiment; LLVM evaluation; hosted Windows x86-64 target experiment; semantic IR/CFG direction; diagnostic candidates; and whether the listed alternatives and evidence gates are adequate. Until those actions occur, statuses remain DRAFT or PROPOSED.

## Next evidence phase

Phase 0.5 should first record owner disposition, then prepare a reproducible and isolated toolchain evaluation plan. It may install or build tools only if that phase is authorized. The experiment should prove environment compatibility, object/link artifact production, helper dependencies, and diagnostic/tooling workflow without claiming that the Saenvar compiler is implemented. No work in Phase 0.5 is started by this package.
