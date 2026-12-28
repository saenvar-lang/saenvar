# Phase 0.2 Language Philosophy and Requirements Report

**Result: PASS.** All Phase 0.2 acceptance criteria passed the final documentary, structural, traceability, Git, and hash audits recorded below.

## Executive summary

Phase 0.2 translates Saenvar's central hypothesis, **Many forms. One essence.**, into proposed principles, conceptual abstraction levels, representative use cases, requirements, terminology, open questions, and draft RFCs. The work remains documentary. No compiler, runtime, standard library, build system, dependency, grammar, implementation language, or backend was selected or added. No RFC was approved.

## Baseline state

- The current directory resolved to `<PROJECT_ROOT>`.
- `AGENTS.md` and all eleven requested baseline documents were read before edits. `AGENTS.md` remains unchanged.
- Initial `git status --short` showed all project paths as untracked, consistent with no initial commit. The branch was `master`; `git remote -v` returned no remotes; `git diff --check` returned no output.
- The baseline contained 81 files, including 17 Markdown files and 61 `.gitkeep` files. Their relative paths and SHA-256 hashes are recorded in [PHASE_0_2_BASELINE_INVENTORY.csv](PHASE_0_2_BASELINE_INVENTORY.csv). Git's internal `.git` metadata is excluded.
- The Phase 0.1 report describes 83 directories. A correct recursive count currently finds 86 directories outside `.git`: the 83 directories represented by the Phase 0.1 tree plus `.qodo/`, `.qodo/agents/`, and `.qodo/workflows/`. Those three extra directories are not listed in the Phase 0.1 report and contain no files. They were preserved. The earlier 83 count corresponds to the documented tree after excluding `.qodo`; a prefix-only `.git` filter would incorrectly also exclude `.github` and was not used for the final count.

## Files created and modified

### Created

- `docs/design/ABSTRACTION_MODEL.md`
- `docs/design/POSITIONING.md`
- `docs/design/USE_CASES.md`
- `docs/design/REQUIREMENTS.md`
- `docs/design/OPEN_QUESTIONS.md`
- `docs/design/TRACEABILITY_MATRIX.md`
- `specification/GLOSSARY.md`
- `rfcs/TEMPLATE.md`
- `rfcs/RFC-0001-progressive-abstraction.md`
- `rfcs/RFC-0002-resource-and-memory-model.md`
- `rfcs/RFC-0003-runtime-and-execution-profiles.md`
- `rfcs/RFC-0004-safety-boundaries.md`
- `rfcs/RFC-0005-c-interoperability.md`
- `docs/reports/PHASE_0_2_BASELINE_INVENTORY.csv`
- `docs/reports/PHASE_0_2_LANGUAGE_PHILOSOPHY_REPORT.md`

### Modified

- `README.md`
- `ROADMAP.md`
- `CHANGELOG.md`
- `docs/architecture/OVERVIEW.md`
- `docs/design/PHILOSOPHY.md`
- `docs/design/GOALS.md`
- `docs/design/NON_GOALS.md`
- `specification/README.md`
- `rfcs/README.md`

## Documented principles and design content

The philosophy document defines P01 Progressive Abstraction, P02 Explicit Resource Control, P03 Native Execution, P04 No Mandatory Runtime, P05 Verifiable Safety, P06 Predictable Execution, P07 Interoperability, P08 Hardware Accessibility, P09 Contracts and Capabilities, and P10 Semantic Consistency. Each principle is explicitly proposed.

The abstraction model examines Application, Systems, Embedded, and Bare-metal audiences, facilities, restrictions, dependencies, safety intentions, memory needs, and example applications. Profile, capability, library, and execution-environment composition remains unresolved.

The positioning document compares C, C++, Rust, Zig, Go, Swift, and Odin qualitatively. It avoids performance and adoption statistics, links primary language references, and lists research gaps. Comparative statements are tendencies rather than rankings.

## Requirements

There are 36 uniquely identified requirements: three in each of LANG, TYPE, MEM, SAFE, EXEC, PERF, FFI, HW, TOOL, PORT, DIAG, and SPEC. All requirements include description, justification, priority, principle and use-case links, acceptance criteria, dependencies, future validation method, and `PROPOSED` or `TBD` status.

| Priority | Count |
|---|---:|
| MUST | 17 |
| SHOULD | 12 |
| COULD | 4 |
| OUT_OF_SCOPE | 3 |

Twelve MUST requirements are identified as relevant to a first experimental compiler; the others are specification-readiness or later-scope requirements. Priority does not mean approval or implementation.

## Use cases

Ten use cases, UC-001 through UC-010, cover a CLI, network service, C-interoperable native library, data processing, memory-limited embedded system, device driver, kernel module, bare-metal program, game engine, and an application combining abstraction levels. Each contains the requested problem, requirements, constraints, language resources, expected behavior, success criteria, risks/trade-offs, and proposed future validation phase.

## Draft RFCs

Five RFCs are indexed and marked `DRAFT`: progressive abstraction; resource and memory model; runtime and execution profiles; safety boundaries; and C interoperability. Each includes motivation, problem, conceptual proposal, alternatives, illustrative examples, impacts, risks, open questions, and acceptance criteria. None is approved.

## Acceptance matrix G01–G15

| ID | Criterion | Result | Evidence |
|---|---|---|---|
| G01 | Baseline inspected | PASS | Root, `AGENTS.md`, requested documents, Git state, and initial hashes recorded above. |
| G02 | Principles documented | PASS | Ten proposed principles in `docs/design/PHILOSOPHY.md`. |
| G03 | Abstraction model documented | PASS | Four conceptual levels and shared properties in `docs/design/ABSTRACTION_MODEL.md`. |
| G04 | Ten use cases documented | PASS | UC-001–UC-010, each with eight required sections. |
| G05 | Requirements identifiable and verifiable | PASS | 36 unique requirement definitions with all required fields and measurable future criteria. |
| G06 | Conceptual glossary produced | PASS | `specification/GLOSSARY.md`, with conceptual/non-normative status. |
| G07 | Open questions registered | PASS | OQ-001–OQ-016 cover every requested topic with alternatives, trade-offs, and evidence needs. |
| G08 | Five RFCs in DRAFT state | PASS | RFC-0001–RFC-0005 each state `DRAFT`; index verified. |
| G09 | Traceability matrix consistent | PASS | Principles, use cases, every requirement, RFCs, and future validation are cross-linked; duplicate IDs and missing use-case sections were not found. |
| G10 | Markdown integrity | PASS | All 31 Markdown files passed UTF-8, final newline, H1, balanced fences, whitespace, and local-link checks, including this report. |
| G11 | Previous structure preserved | PASS | 61 `.gitkeep` files remain; no prior directory was removed; `.qodo` directories were preserved. |
| G12 | No premature implementation | PASS | Final scan found no implementation source files. |
| G13 | No unauthorized dependencies | PASS | Final scan found no build/dependency manifests; no packages were installed. |
| G14 | Architectural choices remain open | PASS | No implementation language, backend, grammar, or runtime architecture was selected; ADR-0001 was not changed. |
| G15 | Out-of-scope file integrity | PASS | All 72 baseline files outside the nine-file edit scope matched SHA-256; none were missing or changed. |

## Identified inconsistencies

- The Phase 0.1 report does not list three existing `.qodo` directories. They are empty, preserved, and do not change the count of the 83 documented project directories.
- Git cannot distinguish prior work from new work because the initial repository has no commit. The file inventory and explicit untracked-file inspection are therefore used alongside Git status.
- Baseline files remain untracked as before. This is not evidence of changes to every baseline file; hashes distinguish the changed scope.

## Technical trade-offs

- Static safety checks can limit control needed for hardware, foreign code, or custom allocation; explicit unchecked boundaries add review responsibility.
- Making allocation and runtime costs visible can add API verbosity and reduce application convenience.
- Native and freestanding goals require target-specific ABI, startup, linker, and platform evidence; native object output alone would not prove a bootable program.
- Profiles and capabilities may compose usefully, but either can increase type, build, and diagnostic complexity. Libraries and execution environments may cover different parts of the problem.
- Predictable semantics, determinism, memory bounds, latency, and real-time guarantees are distinct properties; no universal timing guarantee is proposed.

## Remaining questions

All 16 design areas remain open, including inference, ownership, allocators, contracts, capabilities, errors, nullability, concurrency, generics, modules, metaprogramming, undefined behavior, unsafe operations, ABI stability, and reproducible builds. The draft RFCs do not settle them.

## Validation evidence

Final checks completed:

- Root path and complete requested baseline inspection.
- Initial commands: `git status --short`, `git branch --show-current`, `git remote -v`, and `git diff --check`.
- Requirement structure scan: 36 definitions, no duplicate IDs, 17 MUST, 12 SHOULD, 4 COULD, and 3 OUT_OF_SCOPE; all required fields present.
- Use-case scan: 10 IDs, no duplicate IDs, all eight numbered sections present.
- RFC scan: five files, all required sections present, all status values `DRAFT`.
- Structure scan: 86 directories outside `.git` (83 documented plus three `.qodo` directories), 96 files, 31 Markdown files, and 61 `.gitkeep` files.
- Explicit untracked-file inspection: all 96 files enumerated; the original 81 remain untracked because the repository has no commit, and 15 Phase 0.2 artifacts were added.
- Implementation/manifest scan: zero implementation source files and zero build/dependency manifests.
- Markdown integrity scan: all 31 files pass UTF-8, final newline, H1, balanced fences, no trailing whitespace, and resolved local links.
- Final SHA-256 comparison: all 72 baseline files outside the nine-file modification scope matched; none were missing.
- Final Git commands: `git status --short` reports the pre-existing untracked repository state plus new files; `git diff --check` returns exit code 0 with no output. Branch remains `master`; no remote is configured.

No check is claimed for a command not run.

## Recommendation for Phase 0.3

After separate authorization, review the five RFCs and use the use cases to decide which alternatives require prototype evidence. Establish a normative specification workflow and resolve only the design questions necessary for that scope. Define conformance fixtures before compiler implementation, retain all undecided choices as proposed/TBD, and choose no backend or implementation language without an evidence-based review. Do not begin implementation as an automatic consequence of this report.
