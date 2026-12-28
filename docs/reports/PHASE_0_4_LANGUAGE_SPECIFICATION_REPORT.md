# Phase 0.4 Language Specification and Semantic Design Report

**Result: PASS — documentary gates only.** Saenvar Core 0.1 is a DRAFT candidate, every rule is PROPOSED, all 44 conformance cases are `NOT_RUN`, and no compiler exists. This result does not approve the specification or any RFC, ADR, toolchain, language implementation choice, backend, target, or license.

## Executive summary

Phase 0.4 converts the project’s language goals into a reviewable candidate subset for a future lexer, parser, semantic checker, and native compiler. The proposed Core 0.1 surface covers one source file, ASCII identifiers, declarations, scalar types, direct functions, control flow, checked integer arithmetic, and a source-level executable entry convention. Its grammar, semantic rules, diagnostic proposal, memory boundaries, and profile composition are documented.

The phase also adds a candidate rule registry and 44 proposed conformance cases. The matrix names a rule, existing requirement, milestone, expected outcome, candidate diagnostic where relevant, and status for each case. The traceability matrix preserves the 36 Phase 0.2 requirements and maps all ten principles through use cases, requirements, RFCs, rules, cases, and future evidence. Deferred capabilities remain visible rather than being treated as fulfilled by omission.

## Baseline state

- Root verified as `<PROJECT_ROOT>`; the complete `AGENTS.md` was read before editing.
- Reports for Phases 0.1, 0.2, and 0.3 and relevant documents in design, architecture, specification, RFC, and decisions directories were inspected.
- Baseline counts: 117 files, 51 Markdown files, 61 `.gitkeep` files, and 86 directories outside `.git`. The `.qodo` directory tree and its contents were preserved.
- `docs/reports/PHASE_0_4_BASELINE_INVENTORY.csv` records SHA-256 hashes for all 117 baseline files and paths for baseline directories, excluding `.git` and the inventory file itself.
- Git baseline: branch `master`, no commits, no remotes, existing paths shown as untracked; initial `git diff --check` was clean.
- No material discrepancy from the expected Phase 0.3 baseline was found. The six `.gitkeep` files removed were only in directories that received specification or conformance documents.

## Files produced and modified

### Created

- `docs/reports/PHASE_0_4_BASELINE_INVENTORY.csv`
- `docs/reports/PHASE_0_4_LANGUAGE_SPECIFICATION_REPORT.md`
- `docs/design/SYNTAX_EXAMPLES.md`
- `docs/decisions/PHASE_0_4_APPROVAL_PACKAGE.md`
- `specification/CORE_0_1.md`
- `specification/RULE_REGISTRY.md`
- `specification/DIAGNOSTICS.md`
- `specification/grammar/LEXICAL_GRAMMAR.md`
- `specification/grammar/SYNTACTIC_GRAMMAR.md`
- `specification/grammar/GRAMMAR.ebnf`
- `specification/grammar/NAMING_CONVENTIONS.md`
- `specification/grammar/SOURCE_MODEL.md`
- `specification/grammar/TOKEN_REFERENCE.md`
- `specification/type-system/PRIMITIVE_TYPES.md`
- `specification/type-system/TYPE_RULES.md`
- `specification/type-system/TYPE_CONVERSIONS.md`
- `specification/type-system/BINDINGS.md`
- `specification/execution-model/EXPRESSIONS.md`
- `specification/execution-model/OPERATORS.md`
- `specification/execution-model/INTEGER_SEMANTICS.md`
- `specification/execution-model/SCOPES.md`
- `specification/execution-model/FUNCTIONS.md`
- `specification/execution-model/CONTROL_FLOW.md`
- `specification/execution-model/ENTRY_POINT.md`
- `specification/memory-model/FOUNDATIONS.md`
- `specification/memory-model/OWNERSHIP_PROPOSAL.md`
- `specification/memory-model/ALLOCATION_PROPOSAL.md`
- `specification/memory-model/SAFETY_BOUNDARIES.md`
- `specification/profiles/PROFILE_COMPOSITION.md`
- `tests/conformance/README.md`
- `tests/conformance/CORE_0_1_CASES.md`
- `tests/conformance/CORE_0_1_MATRIX.csv`

### Modified

- `README.md`
- `ROADMAP.md`
- `CHANGELOG.md`
- `specification/README.md`
- `docs/design/TRACEABILITY_MATRIX.md`

### Removed placeholders

- `specification/grammar/.gitkeep`
- `specification/type-system/.gitkeep`
- `specification/execution-model/.gitkeep`
- `specification/memory-model/.gitkeep`
- `specification/profiles/.gitkeep`
- `tests/conformance/.gitkeep`

Expected final structure: 143 files, 80 Markdown files, 55 `.gitkeep` files, and 86 directories outside `.git`. No requirement document, RFC body, ADR, `.qodo` file, or file outside the workspace was intentionally changed.

## Core 0.1 proposal

The candidate syntax uses top-level constants followed by typed `fn` definitions, brace-delimited blocks, initialized `let`/`var` bindings, semicolon-terminated simple statements, `return`, `if`/`else`, `while`, and direct named calls. The EBNF defines its notation and is the compact syntax reference. The example set follows that grammar and labels future low-level illustrations as unsupported.

Candidate semantic choices include exact typed operands; limited contextual typing for integer literals; no conversion of already typed values; boolean-only conditions; left-to-right evaluation; short-circuit `&&` and `||`; and checked integer operations with abstract `ArithmeticFailure`. The failure’s target mapping and helper dependencies remain undecided. Signed quotient truncates toward zero and signed remainder follows the dividend’s sign. The source-level `main` is distinct from a native ABI entry symbol and platform startup.

Core 0.1 excludes generics, macros, concurrency, async, packages, advanced optimization, full modules, pointers/references, dynamic allocation, FFI, assembly, volatile, atomic, unchecked operations, and complete ownership/borrowing. These remain future project topics. The scalar subset is not evidence of a complete memory-safety model.

## Rules and conformance cases

The registry contains **44 unique candidate rules**:

| Rule category | Count |
|---|---:|
| Lexical (`SR-LEX`) | 8 |
| Syntax (`SR-SYN`) | 8 |
| Types (`SR-TYPE`) | 8 |
| Execution (`SR-EXEC`) | 8 |
| Scope (`SR-SCOPE`) | 3 |
| Functions (`SR-FN`) | 3 |
| Safety (`SR-SAFE`) | 5 |
| Profiles (`SR-PROFILE`) | 1 |
| **Total** | **44** |

All rule statuses are `PROPOSED`; no rule is `APPROVED`.

| Conformance category | Count | Status |
|---|---:|---|
| Lexer | 8 | `NOT_RUN` |
| Parser | 8 | `NOT_RUN` |
| Types and semantic analysis | 8 | `NOT_RUN` |
| Expressions and execution | 8 | `NOT_RUN` |
| Scopes and functions | 6 | `NOT_RUN` |
| Safety and profile boundaries | 6 | `NOT_RUN` |
| **Total** | **44** | **NOT_RUN** |

Requirement totals remain the original 36: 17 MUST, 12 SHOULD, 4 COULD, and 3 OUT_OF_SCOPE. The original 12 MUST requirements associated with the first experimental compiler remain unchanged. Core 0.1 does not satisfy any implementation requirement merely by specifying a surface or excluding a feature.

## RFC, ADR, and decision status

RFC-0001 through RFC-0005 remain `DRAFT`. ADR-0002 through ADR-0007 remain `PROPOSED`. The approval package recommends Rust for initial compiler evaluation, LLVM as the first backend to evaluate experimentally, Windows x86-64 hosted as the first target candidate, a Saenvar-owned typed semantic IR, incremental introduction of CFG IR, and an internal backend boundary. These are review recommendations only. The Phase 0.3 Rust/LLVM feasibility and target toolchain still require a later authorized experiment.

## Gate matrix G01–G24

| Gate | Result | Evidence |
|---|---|---|
| G01 | PASS | Root and required documents inspected; initial file hashes and directory paths recorded in the baseline CSV. |
| G02 | PASS | Core 0.1 scope and maturity distinctions documented. |
| G03 | PASS | Lexical grammar covers encoding, identifiers, trivia, comments, literals, operators, EOF, and invalid input. |
| G04 | PASS | Syntactic grammar and defined EBNF notation were reviewed against the examples and semantic descriptions. |
| G05 | PASS | Source encoding, extension candidate, line endings, spans, columns, and invalid UTF-8 behavior documented. |
| G06 | PASS | Primitive value domains, target-dependent widths, operations, and representation boundaries documented. |
| G07 | PASS | Literal contextual typing and rejected typed-value conversions documented. |
| G08 | PASS | Operators, precedence, associativity, operand types, and short-circuit behavior documented. |
| G09 | PASS | Overflow, underflow, division by zero, minimum divided by `-1`, and abstract failure behavior documented. |
| G10 | PASS | Initialization, mutability, shadowing, identity, and lexical scope rules documented. |
| G11 | PASS | Function signatures, returns, control flow, recursion, reachability, and source entry documented. |
| G12 | PASS | Core 0.1 memory limits and later ownership/allocation proposals documented. |
| G13 | PASS | Checked-subset boundaries and excluded operations documented without claiming complete memory safety. |
| G14 | PASS | Application, Systems, Embedded, and Bare-metal profile composition remains a proposal with semantic-consistency rule. |
| G15 | PASS | Diagnostic record, candidate identifiers, severities, spans, and expected examples documented. |
| G16 | PASS | 44 cases exceed the requested minimum and meet every category minimum; all are `NOT_RUN`. |
| G17 | PASS | 44 unique rule IDs with status, rationale, requirements, dependencies, cases, and milestone. |
| G18 | PASS | Example syntax, EBNF, candidate semantics, diagnostic references, and arithmetic results were checked; identified discrepancies were corrected. |
| G19 | PASS | Five RFCs remain DRAFT and six technology ADRs remain PROPOSED. |
| G20 | PASS | Approval package presents recommendations, alternatives, evidence gates, risks, and owner decisions. |
| G21 | PASS | Updated chain covers principles, use cases, all 36 requirements, RFCs, rule/case links where in scope, and future milestones. |
| G22 | PASS | Markdown structure, local references, IDs, CSV shape, whitespace, and Git diff checks reviewed. |
| G23 | PASS | No implementation source, manifest, installed dependency, remote, commit, or approved decision was added. |
| G24 | PASS | Final SHA-256 comparison preserves every baseline file outside the five intended modifications and six documented placeholder removals; `.qodo` and all other paths were retained. |

## Unresolved questions, limitations, and trade-offs

- The first four source-level integer families are fixed-width proposals, while `isize` and `usize` depend on a target definition that does not exist yet.
- The source grammar and rules are precise enough for review but remain DRAFT. Owner approval and RFC disposition are required before implementation relies on them.
- Contextual literal typing is intentionally limited. The negative-literal special case is specified after stripping parentheses but does not apply through arbitrary expressions.
- Checked arithmetic is semantically profile-independent, but the failure mechanism, startup integration, helper symbols, and freestanding behavior need target experiments.
- There is no Core 0.1 conversion, FFI, ownership, borrowing, allocation, concurrency, capability, contract, assembly, or hardware-access design.
- The diagnostic IDs are candidates. A number of unsupported-feature cases use existing generic parser/name diagnostics; a dedicated “outside subset” category may be considered later.
- Proposed profile consistency has a review-only case because no profiles or compiler exist.
- No conformance result was executed; no generated object, native executable, ABI, performance, safety, or target claim is established.
- No license or definitive implementation language, backend, target, or compiler architecture decision is approved.

## Validation evidence

- Initial and final Git branch checks report `master`; `git remote -v` returned no remotes. No commit was created.
- Initial and final `git diff --check` completed with no output. All changed and untracked files were inspected through filesystem and hash inventory comparisons because the repository has no initial commit.
- The CSV case matrix contains one header and 44 case rows with `NOT_RUN` status; the Markdown case list contains the same case IDs and category counts.
- The rule registry contains 44 distinct `SR-*` identifiers, each linked to at least one listed case and existing requirement.
- Local Markdown links were checked against the workspace paths. `.gitkeep` removals were limited to the six directories populated in this phase.
- No implementation compiler, runtime, build manifest, dependency, fixture source file, or binary artifact was created.

## Recommendations for Phase 0.5

1. Obtain explicit owner review of Core 0.1 and the recommendations in the approval package; record accepted, rejected, or deferred items without silently changing statuses.
2. Resolve specification ambiguities and RFC dependencies before implementation scope is declared.
3. If authorized, prepare an isolated Rust plus LLVM toolchain feasibility experiment for Windows x86-64 hosted output, including linker selection, ABI/startup mapping, helper-symbol accounting, and artifact inspection.
4. Treat the experiment as toolchain validation, not as a Saenvar compiler, and keep any future implementation behind approved rules and `NOT_RUN` case transitions.
5. Do not advance to Phase 0.5 automatically; this report ends Phase 0.4 only.
