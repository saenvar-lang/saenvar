# Phase 0.3 Compiler Architecture and Technology Evaluation Report

**Result: PASS.** All 18 Phase 0.3 documentary and structural gates passed. This result does not approve the proposed language, backend, target, or ADR recommendations.

## Executive summary

Phase 0.3 turns the compiler design question into a set of documented alternatives, component contracts, technology evaluations, and reviewable proposals. The leading language candidate is Rust; the initial backend direction is Saenvar-owned semantics and IR with an LLVM adapter candidate; Windows x86-64 hosted PE/COFF is the proposed first executable target, conditional on a reproducible toolchain and ABI experiment. None is selected or approved. All six new ADRs are PROPOSED, and all five language RFCs remain DRAFT.

The phase is documentary. No compiler, runtime, library, build manifest, dependency, target toolchain, or conformance fixture was implemented or installed. Recommendation is not experimental validation.

## Baseline state

- Root: <PROJECT_ROOT>; verified as the current directory.
- AGENTS.md was read in full. All Phase 0.2 design documents, prior reports, overview, traceability matrix, ADRs, and five RFCs were inspected before editing.
- Baseline inventory: 96 files and SHA-256 hashes, excluding .git metadata, recorded in PHASE_0_3_BASELINE_INVENTORY.csv. Expected baseline counts were 31 Markdown files, 61 .gitkeep files, and 86 directories outside .git; the Phase 0.1 tree documented 83 of the directories, with three empty .qodo directories preserved.
- Git initially showed all existing project paths as untracked, branch master, no remotes, zero commits, and a clean git diff --check. Local config values recorded: repositoryformatversion=0, filemode=false, bare=false, logallrefupdates=true, symlinks=false, ignorecase=true.
- No material discrepancy from the reported Phase 0.2 baseline was identified. Empty .qodo directories were retained.

## Files created and modified

### Created

- docs/reports/PHASE_0_3_BASELINE_INVENTORY.csv
- docs/architecture/IMPLEMENTATION_LANGUAGE_EVALUATION.md
- docs/architecture/BACKEND_EVALUATION.md
- docs/architecture/COMPILER_ARCHITECTURE.md
- docs/architecture/COMPONENT_BOUNDARIES.md
- docs/architecture/IR_ARCHITECTURE.md
- docs/architecture/BACKEND_INTERFACE.md
- docs/architecture/TARGET_STRATEGY.md
- docs/architecture/RUNTIME_BOUNDARIES.md
- docs/design/RFC_REVIEW_PHASE_0_3.md
- specification/CONFORMANCE_STRATEGY.md
- docs/architecture/COMPILER_CORRECTNESS.md
- docs/architecture/COMPILER_THREAT_MODEL.md
- docs/architecture/MINIMUM_VIABLE_COMPILER.md
- docs/decisions/ADR-0002.md through ADR-0007.md
- This report.

### Modified

- README.md
- ROADMAP.md
- CHANGELOG.md
- docs/architecture/OVERVIEW.md
- docs/decisions/README.md
- docs/design/TRACEABILITY_MATRIX.md (supplemental Phase 0.3 map only)
- specification/README.md

The 36 original requirement definitions, AGENTS.md, Phase 0.2 documents other than the traceability supplement, and all five RFC bodies were preserved.

## Evaluation results

### Compiler implementation language

| Candidate | Weighted score / 5 |
|---|---:|
| Rust | 4.40 |
| C++ | 3.80 |
| C | 3.50 |
| Zig | 3.25 |

Weights were safety/reliability 20%, backend integration 15%, maintainability 15%, resource control 10%, ecosystem 10%, compiler portability 10%, development/test tools 10%, productivity 5%, and future self-hosting viability 5%. Scores are provisional engineering judgments, not measurements. A backend-heavy sensitivity set puts C++ at 4.30 and Rust at 4.25; a safety-heavy set puts Rust at 4.45, C++ at 3.55, C at 3.20, and Zig at 3.15. The ordering therefore depends on review priorities.

**Recommendation for approval:** Rust is the leading prototype candidate, with C++ retained if direct LLVM integration is shown to outweigh safety and maintenance goals. A small equivalent integration experiment and owner review are still required. The scores do not establish Saenvar self-hosting.

### Code-generation backends

LLVM offers broad documented target and optimization infrastructure and object-generation APIs, with build size, C++ toolchain, version, ABI, and helper-dependency costs. Cranelift has native object APIs and documented x86_64/AArch64 support, but the cited ISA list does not include Cortex-M; AOT/freestanding needs remain unvalidated. A custom backend gives control but requires ownership of instruction selection, register allocation, encoding, calling conventions, object emission, relocations, debug information, and target optimization. C transpilation is a constrained bootstrap possibility, not semantic authority, due to C semantics and external toolchain behavior. A hybrid, project-owned semantic model with internal adapters is recommended for review, with LLVM as the first candidate and Cranelift retained for comparison.

Indicative effort hypotheses, assuming one experienced engineer, one narrow target, an existing linker, and no frontend/spec/runtime work: LLVM narrow adapter 2–5 engineer-months; Cranelift 2–5; restricted C emitter 1–3 plus separate validation; custom x86-64 backend 8–18, or 24–48+ for broader production/debug/multi-target work; hybrid contract plus first adapter 3–7. These estimates may be wrong by at least 2x and are not empirical measurements.

### Architecture and target

The proposed pipeline has a driver, source manager, lexer, parser, AST, semantic analysis, typed HIR, a minimal CFG-oriented core IR when justified, optimization/target lowering, backend interface, object output, and external linker. Dependency direction is acyclic. Three independent HIR/MIR/LIR graphs are not required initially; SSA form, phi nodes versus block parameters, and separate LIR remain subject to prototype evidence.

The proposed first target is hosted Windows x86-64 PE/COFF because it matches the current development host, gated on a reproducible ABI, linker, and toolchain experiment. Linux x86-64 ELF is the fallback. Later candidate expansion is freestanding x86-64, Linux AArch64, then a precisely defined ARM Cortex-M environment. A freestanding experiment does not imply a kernel.

Runtime boundaries separate language primitives, compiler-generated helper support, core library, optional allocation facilities, hosted standard library, optional higher-level runtime, and platform startup/services. “No mandatory runtime” does not mean no helper symbols. Future map, symbol, section, relocation, import, and provider inspection is proposed; no artifacts were available to inspect.

## Requirements and use cases

The original 36 requirements remain unchanged: 3 per each of LANG, TYPE, MEM, SAFE, EXEC, PERF, FFI, HW, TOOL, PORT, DIAG, and SPEC. Original priority totals are MUST 17, SHOULD 12, COULD 4, OUT_OF_SCOPE 3. Twelve MUST requirements are relevant to a first experimental compiler: LANG-001, TYPE-001, MEM-001, MEM-002, SAFE-001, EXEC-001, TOOL-001, TOOL-002, PORT-001, DIAG-001, SPEC-001, and SPEC-002. Producing a native program alone does not satisfy them.

UC-001 through UC-010 remain the representative use cases: CLI, network service, C-interoperable native library, high-performance data processing, constrained embedded software, device driver, kernel module, bare-metal program, game engine, and mixed abstraction-level modules. MVC-01 through MVC-06 map milestones to existing requirement IDs and identify future specification/conformance gates.

## RFC and ADR state

- RFC-0001 Progressive Abstraction — DRAFT.
- RFC-0002 Resource and Memory Model — DRAFT.
- RFC-0003 Runtime and Execution Profiles — DRAFT.
- RFC-0004 Safety Boundaries — DRAFT.
- RFC-0005 C Interoperability — DRAFT.
- ADR-0002 compiler implementation language — PROPOSED.
- ADR-0003 initial code generation backend — PROPOSED.
- ADR-0004 IR strategy — PROPOSED.
- ADR-0005 initial target — PROPOSED.
- ADR-0006 runtime/library boundaries — PROPOSED.
- ADR-0007 modularity/backend interface — PROPOSED.

No RFC or ADR is approved by this phase.

## Research integrity and evidence gaps

Technology evaluations cite official project documentation and record consultation date, version/date where available, evidence, and limitations. Current primary references include the Rust compiler development guide; LLVM Getting Started, CMake and target APIs; GCC and Clang manuals; Zig 0.17.1 release/support pages; and Cranelift/Wasmtime platform, object API, and license pages. Zig 0.17.1 is listed as the latest stable release dated 2026-11-02; its release announcement is dated November 03, 2026. Living upstream pages can change.

No candidate was built, installed, benchmarked, or integrated. Missing evidence includes team skill/productivity, reproducible Windows/Linux target paths, exact ABI and linker, generated debug information, freestanding behavior, pinned transitive dependency/license inventory, artifact sizes, compile times, and Saenvar-specific correctness. Estimated effort is not empirical data.

## Inconsistencies, risks, and trade-offs

- No material baseline count or file-integrity discrepancy was found; the existing empty .qodo directories explain the documented 83 versus observed 86 directory totals.
- Backend-heavy weighting slightly favors C++ while safety-heavy weighting favors Rust; the score cannot settle owner priorities.
- Safety guarantees may constrain hardware access; application convenience may hide allocation or runtime costs unless boundaries are explicit.
- A minimal runtime and a useful hosted library require different dependencies; profile differences must preserve shared operation meaning.
- Backend abstractions and target-specific ABI/debug facilities can diverge; replacement may require substantial adapter work.
- Requirements that depend on unsettled semantics, ABI, or targets remain proposed and gated; none was changed to force this architecture.

Questions on typing/inference, ownership/borrowing, allocation, contracts/capabilities, errors/nullability, concurrency, generics/modules/metaprogramming, undefined/unsafe behavior, ABI compatibility, and reproducible builds remain open.

## Acceptance matrix G01–G18

All gates below were checked against the final Phase 0.3 files.

| Gate | Criterion | Result | Evidence |
|---|---|---|---|
| G01 | Baseline inspected and recorded | PASS | Root and required prior documents inspected; CSV records 96 path/SHA-256 rows; all 96 remain present. |
| G02 | Four implementation languages evaluated | PASS | Rust, C++, C, and Zig weighted scores and two sensitivity scenarios documented. |
| G03 | Five backend strategies evaluated | PASS | LLVM, Cranelift, custom, C transpilation, and hybrid compared with effort assumptions and source limits. |
| G04 | Conceptual architecture documented | PASS | Compiler pipeline, responsibilities, invariants, and first-slice limits recorded. |
| G05 | Component boundaries and dependency direction defined | PASS | Inputs/outputs, invariants, failure/test strategy, and acyclic dependency direction documented. |
| G06 | IR strategy analyzed | PASS | HIR, core/MIR-like IR, LIR, SSA, blocks, phi/block parameters, source locations, and verification discussed. |
| G07 | Backend interface proposed | PASS | Capability, semantic, target, emission, and error boundary documented; unsupported semantics fail explicitly. |
| G08 | Initial target strategy grounded | PASS | Five candidate environments/architectures compared; one conditional first-target recommendation and expansion sequence recorded. |
| G09 | Runtime/library boundaries documented | PASS | Hosted/freestanding, helper symbols, startup, allocation, panic, bounds, unwind, atomics, and inspection plans distinguished. |
| G10 | Five RFCs reviewed and remain DRAFT | PASS | All five reviewed; status scan found five DRAFT and zero changed RFC bodies. |
| G11 | Conformance strategy documented | PASS | Normative-ID and fixture conventions proposed without defining grammar or approved rules. |
| G12 | Compiler threat model documented | PASS | Threats and future controls recorded without claiming security guarantees. |
| G13 | Milestones traceable | PASS | MVC-01–MVC-06 map to existing requirements; all requirement references resolve. |
| G14 | Six ADRs are PROPOSED | PASS | ADR-0002–ADR-0007 found; all six status fields are PROPOSED. |
| G15 | References and evidence gaps recorded | PASS | Official sources, consultation date/version where available, evidence, and limits recorded; experiments explicitly absent. |
| G16 | Document integrity and traceability | PASS | 51 Markdown files pass UTF-8, heading, final-newline, fence, whitespace, and local-link checks; 36 requirement IDs are unique with zero unknown requirement/use-case references. |
| G17 | No premature implementation or unauthorized dependencies | PASS | Scan found zero compiler implementation source files and zero build/dependency manifests; none were installed. |
| G18 | Out-of-scope baseline hashes preserved | PASS | All baseline files are present; hashes match for all 89 paths outside the seven authorized modified-document paths. |

## Final validation evidence

Final evidence:

- Counts outside .git: 117 files, 51 Markdown files, 61 .gitkeep files, and 86 directories. The additions are 20 Markdown documents and one CSV inventory.
- CSV inventory contains 96 original files. All 96 paths still exist. Seven baseline files changed, all within the requested document-update scope; the other 89 hashes match. The explicit untracked file list contains 117 files: the 96 baseline files and 21 additions.
- Markdown scan: all 51 files decode as UTF-8, end with a newline, begin with an H1, have balanced fenced blocks, and contain no trailing whitespace. Local file links resolve; no local fragment links were present.
- Traceability scan: 36 requirement definitions, zero duplicate IDs, zero unknown requirement references, and zero unknown use-case references.
- Status scan: five RFCs, all DRAFT; six Phase 0.3 ADRs, all PROPOSED.
- Implementation/dependency scan: zero implementation source files and zero build/dependency manifests. No dependencies were installed.
- Git checks: branch master, zero commits, no remotes; git status --short and git ls-files --others --exclude-standard were run; git diff --check returned no output.
- No compiler/backend integration, executable, benchmark, artifact, or security validation was performed or claimed.

## Recommendations for Phase 0.4

After owner review, select only the RFC questions needed for a narrowly scoped normative language subset. Define normative rule IDs and conformance fixtures, resolve minimum expression/type/error/memory/profile semantics, and then conduct small backend and target feasibility prototypes before accepting ADR recommendations. Record the precise host, ABI, linker, dependency versions, and outputs. Keep broader language features and freestanding/kernel ambitions gated until their evidence exists.

This report does not authorize Phase 0.4 or compiler implementation.
