# Traceability Matrix

**Status: PARTIALLY IMPLEMENTED.** This matrix links design principles to use cases, requirements, draft RFCs, and validation evidence. Forty-two bounded rules are approved and two remain proposed. The Phase 1.7 overlay records four approved safety-boundary rules and four passing cases for the current Core 0.1 subset; this does not establish complete memory safety.

**Phase 1.0–1.7 overlays:** 42 of the 44 official cases pass and two profile-related cases remain `NOT_RUN`. Phase 1.4 adds structural IR evidence; Phase 1.5 runs runtime cases through a private native harness; Phase 1.6 adds separately identified executable-entry and standalone-driver evidence; Phase 1.7 validates the four bounded safety-boundary cases. The current subset makes no complete memory-safety claim.

## Principle-to-validation links

| Design principle | Representative use cases | Requirement IDs | Draft RFC | Future validation |
|---|---|---|---|---|
| P01 Progressive Abstraction | UC-001, UC-009, UC-010 | LANG-003, TYPE-003, PERF-001, DIAG-003 | RFC-0001 | Cross-level module integration and user evaluation |
| P02 Explicit Resource Control | UC-002, UC-004, UC-005, UC-009 | MEM-002, MEM-003, SAFE-003, EXEC-003, PERF-001, FFI-003 | RFC-0002, RFC-0003, RFC-0005 | Allocation/resource instrumentation and lifecycle tests |
| P03 Native Execution | UC-001, UC-003, UC-004, UC-008 | EXEC-001, EXEC-002, PORT-001, PORT-002 | RFC-0003 | Object/link tests and artifact inspection per target |
| P04 No Mandatory Runtime | UC-005, UC-007, UC-008 | MEM-002, EXEC-002, EXEC-003, PORT-002 | RFC-0003 | Link-map and symbol audit on a named freestanding target |
| P05 Verifiable Safety | UC-003, UC-006, UC-007, UC-010 | TYPE-001, MEM-001, SAFE-001, SAFE-002, SAFE-003, PERF-002, DIAG-001, SPEC-001, SPEC-002, SPEC-003 | RFC-0002, RFC-0004, RFC-0005 | Positive/negative conformance tests and safety-boundary audit |
| P06 Predictable Execution | UC-002, UC-004, UC-005, UC-009 | LANG-002, PERF-001, PERF-002, PERF-003, TOOL-003, PORT-001, SPEC-003 | RFC-0001, RFC-0003 | Semantic conformance, allocation inspection, target-specific measurement |
| P07 Interoperability | UC-003, UC-006, UC-007 | TYPE-002, FFI-001, FFI-002, FFI-003, PORT-003 | RFC-0005 | Cross-compiler calls, layout checks, ownership/error integration tests |
| P08 Hardware Accessibility | UC-005, UC-006, UC-007, UC-008 | TYPE-002, SAFE-001, HW-001, HW-002, HW-003, PORT-002 | RFC-0004, RFC-0005 | Target/emulator tests, disassembly and link-map inspection |
| P09 Contracts and Capabilities | UC-003, UC-006, UC-010 | SAFE-001, SAFE-003, FFI-003 | RFC-0004, RFC-0005 | Static/dynamic contract fixtures and boundary review |
| P10 Semantic Consistency | UC-001, UC-003, UC-010 | LANG-001, LANG-002, LANG-003, EXEC-003, PORT-001, PORT-003, SPEC-001, SPEC-003 | RFC-0001, RFC-0003 | Cross-profile and cross-target semantic conformance |

## Requirement-level mapping

| Requirement | Principle(s) | Use case(s) | RFC | Future validation |
|---|---|---|---|---|
| LANG-001 | P01, P10 | UC-001, UC-010 | RFC-0001 | Paired profile conformance |
| LANG-002 | P06, P10 | UC-001, UC-002, UC-004 | RFC-0001 | Semantic specification audit and conformance tests |
| LANG-003 | P01, P10 | UC-009, UC-010 | RFC-0001 | Cross-level module integration |
| TYPE-001 | P05, P09 | UC-001, UC-003, UC-010 | RFC-0004 | Paired valid/invalid type tests |
| TYPE-002 | P07, P08 | UC-003, UC-006, UC-007 | RFC-0005 | C/Saenvar layout comparison |
| TYPE-003 | P01, P05 | UC-001, UC-004, UC-009 | RFC-0001 | Generic prototype and diagnostics |
| MEM-001 | P02, P05 | UC-003, UC-004, UC-010 | RFC-0002, RFC-0004 | Lifetime/alias conformance tests |
| MEM-002 | P02, P04, P06 | UC-001, UC-004, UC-005, UC-009 | RFC-0002, RFC-0003 | Allocation trace and failure tests |
| MEM-003 | P02, P09 | UC-002, UC-003, UC-007, UC-009 | RFC-0002 | Instrumented lifecycle tests |
| SAFE-001 | P05, P08, P09 | UC-005, UC-006, UC-007, UC-008, UC-010 | RFC-0004 | Static boundary enforcement tests |
| SAFE-002 | P05, P06, P09 | UC-002, UC-006, UC-009 | RFC-0004 | Concurrency conformance and race tests |
| SAFE-003 | P05, P06, P09 | UC-001, UC-003, UC-006 | RFC-0004 | Static/runtime contract tests |
| EXEC-001 | P03, P06 | UC-001, UC-003, UC-004 | RFC-0003 | Target object and linked program test |
| EXEC-002 | P03, P04 | UC-005, UC-007, UC-008 | RFC-0003 | Freestanding symbol and link-map audit |
| EXEC-003 | P02, P04, P10 | UC-001, UC-002, UC-005, UC-010 | RFC-0003 | Dependency report versus link map |
| PERF-001 | P02, P06 | UC-002, UC-004, UC-005, UC-009 | RFC-0001, RFC-0003 | Cost documentation and allocation inspection |
| PERF-002 | P05, P06, P10 | UC-004, UC-009 | RFC-0001 | Differential/property/regression tests |
| PERF-003 | P06 | UC-002, UC-004, UC-005, UC-009 | RFC-0003 | Audit all timing claims for target scope |
| FFI-001 | P07, P10 | UC-003, UC-006, UC-007 | RFC-0005 | Two-way C integration tests |
| FFI-002 | P07, P08 | UC-003, UC-006, UC-010 | RFC-0005 | Cross-language size/offset/alignment checks |
| FFI-003 | P02, P05, P07, P09 | UC-003, UC-006, UC-007 | RFC-0002, RFC-0005 | Instrumented ownership/error-path tests |
| HW-001 | P05, P06, P08 | UC-005, UC-006, UC-008 | RFC-0004 | Target codegen and emulator/device test |
| HW-002 | P05, P08, P10 | UC-006, UC-007, UC-008, UC-009 | RFC-0004 | Target compile, disassembly, and integration tests |
| HW-003 | P08, P10 | UC-006, UC-007, UC-008 | RFC-0004 | Target documentation audit |
| TOOL-001 | P03, P07, P10 | UC-001, UC-003, UC-005 | RFC-0003 | Driver tests and object-header inspection |
| TOOL-002 | P05 | UC-001, UC-003 | RFC-0004 | Golden diagnostics and malformed-input tests |
| TOOL-003 | P03, P06 | UC-003, UC-007, UC-008 | RFC-0003 | Repeated clean-build comparison |
| PORT-001 | P03, P06, P10 | UC-001, UC-003, UC-004 | RFC-0003 | Per-target compile/link matrix |
| PORT-002 | P03, P04, P08 | UC-005, UC-007, UC-008 | RFC-0003 | Provider accounting and boot test |
| PORT-003 | P07, P10 | UC-003, UC-006, UC-010 | RFC-0005 | ABI documentation and compatibility audit |
| DIAG-001 | P05 | UC-001, UC-010 | RFC-0004 | Source-span diagnostic tests |
| DIAG-002 | P05 | UC-001, UC-003 | RFC-0004 | Registry uniqueness and tool integration tests |
| DIAG-003 | P01, P05 | UC-001, UC-010 | RFC-0001, RFC-0004 | Golden suggestions and usability review |
| SPEC-001 | P05, P10 | UC-001, UC-003, UC-010 | RFC-0001 | Rule-to-spec implementation audit |
| SPEC-002 | P05, P09 | UC-001, UC-003, UC-006, UC-010 | RFC-0004 | Conformance run and rule coverage report |
| SPEC-003 | P05, P06, P07, P10 | UC-003, UC-005, UC-006, UC-008 | RFC-0003, RFC-0005 | Cross-target specification audit |

## Coverage and consistency audit

- **Requirement justification:** Every requirement states a design rationale and at least one principle and use case.
- **Use-case coverage:** UC-001 through UC-010 each cite one or more requirement IDs; there are no untraced use cases.
- **Identifier uniqueness:** Requirement IDs use their category prefix and three-digit sequence. RFC and use-case IDs use separate namespaces. A final automated duplicate-ID scan is required.
- **Acceptance applicability:** Criteria define future observable checks. Criteria that depend on an undecided type, profile, ABI, or target remain gated by the listed dependency; no such criterion is marked as already passed.
- **Potential conflicts:** P05 safety checks can reduce P02/P08 control or reject valid hardware patterns. P02 explicitness and P06 cost visibility can increase P01 application verbosity. P04 minimal runtime can restrict P01 convenience libraries. These conflicts are surfaced in the linked RFCs and are not resolved here.
- **No direct contradiction found:** P10 permits documented differences in availability and checks while prohibiting arbitrary semantic changes. P05 requires explicit obligations where checks do not establish safety. Requirements about hardware, timing, and portability scope claims to selected targets.
- **Dependencies:** No dependency or compiler-backend decision is made. Target, ABI, memory, profile, and module prerequisites are explicitly marked as future work.

The matrix provides traceability, not proof that a proposed design is coherent in implementation. Each RFC review should update this matrix when a question is accepted, rejected, or deferred.

## Phase 0.3 architecture and qualification mapping

This supplemental map does not modify the 36 Phase 0.2 requirement definitions. Recommendations and future validation remain proposals.

| Architecture concern | Requirements | RFC / ADR | Future evidence |
|---|---|---|---|
| Implementation-language choice | TOOL-001, TOOL-002, PORT-001, DIAG-001, SPEC-001, SPEC-002 | ADR-0002 PROPOSED | Equivalent small frontend/backend integration prototypes on declared Windows and Linux hosts; dependency and license review. |
| Backend semantics and capabilities | LANG-001, EXEC-001, PERF-002, PORT-001, SPEC-001, SPEC-002 | RFC-0001, RFC-0003; ADR-0003 and ADR-0007 PROPOSED | Backend operation conformance, unsupported-operation rejection, object inspection, and semantic tests. |
| IR layering and verification | TYPE-001, MEM-001, SAFE-001, PERF-002, SPEC-001, SPEC-002 | RFC-0002, RFC-0004; ADR-0004 PROPOSED | Typed IR verifier, pass invariants, positive/negative semantic cases, differential/property tests. |
| Initial target and ABI | EXEC-001, PORT-001, TOOL-001, TYPE-002, FFI-001, SPEC-001 | RFC-0003, RFC-0005; ADR-0005 PROPOSED | Reproducible target toolchain, cross-language ABI/layout tests, object/link/artifact inspection. |
| Runtime, libraries, and freestanding dependencies | MEM-002, EXEC-002, EXEC-003, PORT-002, PERF-001, SPEC-003 | RFC-0002, RFC-0003; ADR-0006 PROPOSED | Hosted/freestanding link maps and symbol/provider inventories; allocator and failure-path tests. |
| Frontend and semantic milestones | LANG-001, TYPE-001, TOOL-001, TOOL-002, DIAG-001, SPEC-001, SPEC-002 | RFC-0001, RFC-0004; MVC-01–MVC-02 | Rule-specific parser, type, diagnostic, and negative compilation cases. |
| Resource and safety subset | MEM-001, MEM-002, SAFE-001, SPEC-001, SPEC-002 | RFC-0002, RFC-0004; MVC-04 | Approved memory/safety rules, paired cases, allocation-path inspection, explicit unchecked-boundary audit. |
| Experimental compiler qualification | LANG-001, TYPE-001, MEM-001, MEM-002, SAFE-001, EXEC-001, TOOL-001, TOOL-002, PORT-001, DIAG-001, SPEC-001, SPEC-002 | MVC-05 | Evidence for all 12 first-experimental MUST requirements; output of one program alone is insufficient. |
| C and freestanding exploration | TYPE-002, FFI-001, FFI-002, FFI-003, EXEC-002, EXEC-003, PORT-002, PORT-003, SAFE-001, SPEC-003 | RFC-0002–RFC-0005; MVC-06 | Target ABI cases, two-way call and ownership/error tests, helper symbol and link-map audit. |

### Phase 0.3 conflict register

| Tension | Related requirements/principles | Review question |
|---|---|---|
| Safety checks and explicit control | P05/P08; SAFE-001, HW-001, HW-002 | Which hardware operations need a checked contract, and where must caller obligations be explicit? |
| Application productivity and visible cost | P01/P02/P06; MEM-002, PERF-001 | Which costs are part of an API contract, and which may remain implementation details? |
| Minimal runtime and failure handling | P04/P05; EXEC-002, EXEC-003, MEM-002 | What support symbols or startup services are permitted in each environment? |
| Portability and target-specific behavior | P07/P08/P10; TYPE-002, PORT-001–PORT-003 | Which operations have portable semantics, and which require a named target capability? |
| Backend optimization and semantic preservation | P05/P06/P10; PERF-002, LANG-001 | Which source rules must be explicit before an optimization is considered legal? |

These tensions are design work, not contradictions proven resolved. A later revision should update this table when normative rules or ADR outcomes are approved.

## Phase 0.4 specification traceability

The following tables record the Phase 0.4 proposal state as it existed at that phase. The later Phase 1.0 approval and execution overlay is recorded below.

This extension keeps the Phase 0.2 requirement definitions unchanged. A case is proposed and `NOT_RUN`; a rule is `PROPOSED`. “Core 0.1 relation” describes documentary scope only and never means that an implementation requirement is satisfied.

### Principle-to-case chains

| Principle | Use case | Requirement | RFC | Candidate specification rule | Proposed case | Future milestone and limitation |
|---|---|---|---|---|---|---|
| P01 Progressive Abstraction | UC-010 | LANG-003 | RFC-0001 | Deferred; no Core 0.1 rule establishes mixed-level modules | — | Long-term profile/module work; the single-file subset cannot validate it |
| P02 Explicit Resource Control | UC-005 | MEM-002 | RFC-0002, RFC-0003 | SR-SAFE-002 (exclusion boundary only) | CORE01-SAFE-003 | MVC-04; allocation control itself remains deferred |
| P03 Native Execution | UC-001 | EXEC-001 | RFC-0003 | SR-EXEC-008 (source entry convention only) | CORE01-SYN-002 | MVC-03; native artifact generation and linking are not specified by this rule |
| P04 No Mandatory Runtime | UC-008 | EXEC-002 | RFC-0003 | Deferred; Core 0.1 does not define freestanding startup | — | MVC-06; no freestanding claim follows from the subset |
| P05 Verifiable Safety | UC-001 | TYPE-001 | RFC-0004 | SR-TYPE-001, SR-TYPE-004 | CORE01-TYP-001, CORE01-TYP-004 | MVC-02; scalar type checks do not prove memory safety |
| P06 Predictable Execution | UC-004 | LANG-002 | RFC-0001, RFC-0003 | SR-EXEC-001, SR-EXEC-002 | CORE01-EXEC-001, CORE01-EXEC-003 | MVC-03; the failure mechanism still needs a target/runtime design |
| P07 Interoperability | UC-003 | FFI-001 | RFC-0005 | Deferred; no Core 0.1 FFI rule | — | MVC-06; ABI behavior and C calls remain unvalidated |
| P08 Hardware Accessibility | UC-006 | HW-001 | RFC-0004 | SR-SAFE-003 (exclusion boundary only) | CORE01-SAFE-005 | MVC-04; hardware and volatile semantics remain deferred |
| P09 Contracts and Capabilities | UC-010 | SAFE-001 | RFC-0004 | SR-SAFE-004 | CORE01-SAFE-002 | MVC-04; no contract or capability mechanism is defined |
| P10 Semantic Consistency | UC-010 | LANG-001 | RFC-0001, RFC-0003 | SR-PROFILE-001 | CORE01-PROFILE-001 | MVC-05; review-only case, not an executed cross-profile check |

### Requirement applicability to Core 0.1

The table covers every original Phase 0.2 requirement ID. “Candidate semantics” means proposed specification text exists; “Boundary only” means the subset states an exclusion or limit; “Deferred” means the requirement needs later language scope, implementation, target, or evidence. No row is marked satisfied.

| Requirement | Core 0.1 relation | Proposed case(s) | Future milestone or evidence stage |
|---|---|---|---|
| LANG-001 | Candidate semantics: no profile-dependent arithmetic result | CORE01-SAFE-004, CORE01-PROFILE-001 | MVC-03, MVC-05 cross-profile validation |
| LANG-002 | Candidate semantics: operators, order, control flow, checked failure | CORE01-SYN-006, CORE01-SYN-008, CORE01-EXEC-001–008 | MVC-03 |
| LANG-003 | Deferred: no generics or mixed-level modules | — | Long-term module/profile design |
| TYPE-001 | Candidate semantics: scalar types, exact matching, bindings, returns | CORE01-TYP-001–008 | MVC-02 |
| TYPE-002 | Deferred: no C-compatible layout contract | — | MVC-06 and ABI conformance |
| TYPE-003 | Deferred: no generic type mechanism | — | Future type-system RFC |
| MEM-001 | Boundary only: pointers/references excluded; no complete memory-safety claim | CORE01-SAFE-001, CORE01-SAFE-002 | MVC-04 ownership/aliasing proposal and cases |
| MEM-002 | Boundary only: allocation is excluded; constant evaluation is limited | CORE01-TYP-008, CORE01-SAFE-003 | MVC-04 and MVC-06 allocator/runtime evidence |
| MEM-003 | Deferred: no resource lifecycle or deterministic release construct | — | MVC-04 |
| SAFE-001 | Boundary only: no unchecked or pointer operations in the subset | CORE01-EXEC-002, CORE01-EXEC-004, CORE01-EXEC-005, CORE01-SAFE-001–005 | MVC-04/MVC-05; defined subset does not prove broader safety |
| SAFE-002 | Deferred: concurrency is excluded | — | Future concurrency and race conformance work |
| SAFE-003 | Deferred: contracts and check classes are not implemented or fully specified | — | Future contract RFC and conformance work |
| EXEC-001 | Partial: source entry shape is proposed; native object/executable behavior is absent | CORE01-SYN-002 | MVC-03 target/backend integration |
| EXEC-002 | Deferred: freestanding execution is not part of Core 0.1 | — | MVC-06 |
| EXEC-003 | Deferred: no dependency report or artifact metadata model | — | MVC-06/runtime boundary validation |
| PERF-001 | Deferred: no complete abstraction-cost model | — | Resource model and target inspection |
| PERF-002 | Deferred: advanced optimization is excluded | — | Optimization correctness phase after normative semantics |
| PERF-003 | Out of scope as a universal guarantee; Core 0.1 makes no timing promise | — | Any future timing claim requires named target evidence |
| FFI-001 | Deferred: no foreign declarations or exports | — | MVC-06 |
| FFI-002 | Deferred: no foreign data layout contract | — | MVC-06 ABI/layout fixtures |
| FFI-003 | Deferred: no foreign ownership, nullability, or error contract | — | MVC-06 and memory/FFI RFC review |
| HW-001 | Boundary only: volatile access is excluded | CORE01-SAFE-005 | MVC-04 target-specific rules |
| HW-002 | Boundary only: assembly/architecture instructions are excluded | CORE01-SAFE-005 | MVC-04 target-specific rules |
| HW-003 | Deferred: no physical-address portability claim | — | Target-specific memory-map documentation |
| TOOL-001 | Partial: target strategy exists, but there is no driver or target selection implementation | — | MVC-03 |
| TOOL-002 | Partial: source spans and bounded lexical/syntax diagnostic records are implemented; broader diagnostic qualification remains open | CORE01-LEX-003–008, CORE01-SYN-001, CORE01-SYN-003–008, CORE01-TYP-002–008 | MVC-01/02 implementation and MVC-05 diagnostic qualification |
| TOOL-003 | Deferred: reproducible build inputs and artifact identity are not defined | — | Later build/toolchain phase |
| PORT-001 | Partial: candidate targets are documented, not supported by a compiler | — | MVC-03 target compile/link matrix |
| PORT-002 | Deferred: no freestanding service provider contract | — | MVC-06 link-map and startup evidence |
| PORT-003 | Deferred: no cross-target ABI guarantee; target ABIs remain future-specific | — | MVC-06 named ABI specification |
| DIAG-001 | Partial: primary spans and structured lexical/syntax diagnostics are implemented for the approved subset | CORE01-LEX-003–008, CORE01-SYN-001, CORE01-SYN-003–008, CORE01-TYP-002–008 | MVC-01/02 implementation and MVC-05 qualification |
| DIAG-002 | Partial: lexical and parser identifiers used by implemented subsets are stable; remaining candidate IDs are not adopted | All negative cases with a diagnostic ID | Owner review and MVC-05 registry audit |
| DIAG-003 | Deferred: suggestions and editor behavior are not specified | — | Later diagnostics/tooling work |
| SPEC-001 | Partial: rules have IDs; 21 are approved for bounded lexer/parser/name-resolution scopes and 23 remain proposed | All 44 cases | Owner review, RFC disposition, then MVC-05 audit |
| SPEC-002 | Partial: 44 cases are mapped; 21 pass and 23 remain NOT_RUN | CORE01-LEX-001–008 through CORE01-PROFILE-001 | MVC-05 automated coverage evidence |
| SPEC-003 | Partial: source and selected integer target-dependence are described; complete target-specific behavior is not | CORE01-LEX-003, CORE01-LEX-004, CORE01-TYP-001 | MVC-06 and cross-target specification review |

### Phase 0.4 consistency notes (historical snapshot)

- Each conformance case names at least one candidate rule and an existing requirement ID; cases do not alter requirement priorities or wording.
- At the Phase 0.4 snapshot, the 44 cases covered 8 lexer, 8 parser, 8 type/semantic, 8 expression/execution, 6 scope/function, and 6 safety/profile cases; all were `NOT_RUN` then. Current execution status is recorded in the Phase 1.0–1.2 overlays below.
- Requirement chains that reach no Core 0.1 rule or case are explicitly shown as deferred; omission is not evidence of satisfaction.
- The grammar, examples, and candidate rules define only a scalar, single-source subset. P02, P04, P07, P08, and P09 goals beyond explicit exclusions remain unvalidated.
- Potential tension remains between checked arithmetic and minimal runtime requirements: `ArithmeticFailure` semantics are proposed, while its target-specific implementation and support dependencies are undecided.
- Potential tension remains between limited literal inference and predictable typing, and between low-level explicit control and the absence of pointers/FFI in Core 0.1. These are review topics, not resolved architectural facts.

This matrix extends traceability; it does not change the 36 original requirements.

## Phase 1.0 lexical implementation and test evidence

| Approved rule | Official case | Additional test evidence | Observed result |
|---|---|---|---|
| SR-LEX-001 | CORE01-LEX-003 | `source_tests.rs`; invalid UTF-8 case in `lexer_tests.rs` | Strict UTF-8, one leading BOM, original byte offsets, and first-invalid-byte diagnostic verified |
| SR-LEX-002 | CORE01-LEX-004 | `line_map_tests.rs`; bare-CR recovery test in `lexer_tests.rs` | LF and CRLF accepted; bare CR diagnosed; line and EOF coordinates verified |
| SR-LEX-003 | CORE01-LEX-001 | `lexer_tests.rs` | ASCII start/continuation set verified |
| SR-LEX-004 | CORE01-LEX-002 | `lexer_tests.rs` | Exact case-sensitive reserved spellings verified; `main`, `Fn`, and `_item9` remain identifiers |
| SR-LEX-005 | CORE01-LEX-005 | `lexer_tests.rs` | Line/block comments, first closer, EOF and unterminated comment behavior verified |
| SR-LEX-006 | CORE01-LEX-006, CORE01-LEX-007 | `lexer_tests.rs` | Decimal forms, separators, malformed runs, and independent sign verified |
| SR-LEX-007 | CORE01-LEX-008 | `lexer_tests.rs` | All paired operators win over their one-byte prefixes |
| SR-LEX-008 | CORE01-LEX-008 | `lexer_tests.rs`; `diagnostic_tests.rs` | Invalid characters produce SAEN-LEX-001 and scanning resumes without an invalid token |

Shared source, span, diagnostic, and resource properties for the lexer are covered in its unit and integration tests. The eight official cases passed in Phase 1.0. Parser conformance and test evidence are recorded below.

## Phase 1.1 parser and AST implementation evidence

| Approved rule | Official case | Additional test evidence | Observed result |
|---|---|---|---|
| SR-SYN-001 | CORE01-SYN-001 | `parser_tests.rs`; top-level recovery test | Constants precede functions; a later constant is rejected with SAEN-PAR-002 |
| SR-SYN-002 | CORE01-SYN-002 | `parser_tests.rs`; parameter and type tests | Typed function signatures and explicit results parse |
| SR-SYN-003 | CORE01-SYN-003 | Conformance span assertion; statement recovery tests | Missing semicolon produces SAEN-PAR-001 at the insertion point |
| SR-SYN-004 | CORE01-SYN-004 | AST and nested-block tests | Function and nested blocks require braces and retain block spans |
| SR-SYN-005 | CORE01-SYN-005 | AST binding and recovery tests | `let`/`var` require initialization; optional annotation is represented |
| SR-SYN-006 | CORE01-SYN-006 | `parser_tests.rs` | `if`, optional `else`, and `while` parse with block bodies |
| SR-SYN-007 | CORE01-SYN-007 | Conformance span assertion; control-transfer tests | `return`, `break`, and `continue` forms and terminators parse |
| SR-SYN-008 | CORE01-SYN-008 | Precedence, associativity, grouping, and chain tests | EBNF precedence is preserved; same-level comparison chains are rejected |

The parser uses `saenvar-ast` flat arenas and retains source IDs and byte spans. Its syntax tests do not validate executable-entry rules or type behavior. Phase 1.2 semantic test and conformance evidence follows. At the end of Phase 1.1, 28 conformance cases were still `NOT_RUN`; Phase 1.2 changes only five of those rows to `PASS`.

## Phase 1.2 semantic analysis and name-resolution evidence

| Approved rule | Official case | Additional test evidence | Observed result |
|---|---|---|---|
| SR-SCOPE-001 | CORE01-SCOPE-001 | `scope_tests.rs`; nested parent and block-exit checks | A value declared in a nested block is unresolved after scope exit; SAEN-SEM-002 points at the use. |
| SR-SCOPE-002 | CORE01-SCOPE-002 | `scope_tests.rs`, `resolution_tests.rs` | Distinct inner/outer SymbolIds; the initializer and later outer use resolve to the outer symbol because insertion follows initializer resolution. |
| SR-SCOPE-003 | CORE01-SCOPE-003 | `symbol_tests.rs`, `resolution_tests.rs`, `diagnostics_tests.rs` | Same-scope duplicates use SAEN-SEM-001 with later primary and prior secondary name spans; unresolved value and function references use SAEN-SEM-002. |
| SR-FN-001 | CORE01-FN-001 | `function_tests.rs`, `symbol_tests.rs` | Forward calls, direct recursion, and mutual recursion resolve to function symbols in the separate function namespace. Call arity and argument types are not checked. |
| SR-FN-002 | CORE01-FN-002 | `control_flow_tests.rs` | `break`/`continue` map to the nearest while; outside-loop use maps to `OutsideLoop` and emits SAEN-SEM-005 on the keyword. |

The public semantic entry point requires one source identity across source, lexer output, parser output, and AST. Lexical/parser errors, fatal stage failures, invalid UTF-8, incomplete token streams, bad spans or arena references, error nodes, and unreachable AST arena records block semantic success. Upstream diagnostics are retained separately. Constant initializer calls are explicitly deferred because SR-TYPE-008 was pending in Phase 1.2; this produced an incomplete result instead of claiming semantic success.

Phase 1.2 added 42 tests to the 74 baseline workspace tests: one AST iterator test and 41 semantic tests. Its validated total was 116 tests in debug and release, with 21 official cases `PASS` and 23 `NOT_RUN`.

## Phase 1.3 type system and static validation evidence

| Approved rule | Official case | Additional test evidence | Observed result |
|---|---|---|---|
| SR-TYPE-001 | CORE01-TYP-001 | `primitive_tests.rs`, `literal_tests.rs` | Twelve primitive identities and exact signed/unsigned domains are represented; `isize`/`usize` use explicit 16/32/64-bit properties, including `u64::MAX` and signed minimum fixtures. |
| SR-TYPE-002 | CORE01-TYP-001, CORE01-TYP-002 | `literal_tests.rs`, `expression_tests.rs` | Contextual literal typing, `i32` default limits, arithmetic context propagation, parenthesized signed minimum, and out-of-range diagnostics are checked without truncation. |
| SR-TYPE-003 | CORE01-TYP-003 | `expression_tests.rs`, `binding_tests.rs`, `call_tests.rs`, `return_tests.rs` | Typed values require exact type identity for operands, initializers, assignments, parameters, and returns; no implicit conversions are added. |
| SR-TYPE-004 | CORE01-TYP-004 | `expression_tests.rs`, `constant_tests.rs` | Boolean conditions and operator signatures are checked; constant `&&`/`||` short-circuit only during evaluation after all operand types are checked. |
| SR-TYPE-005 | CORE01-TYP-005 | `binding_tests.rs` | Only initialized mutable `var` locals can be assigned; immutable assignments use SAEN-SEM-004 and incompatible assignment values use SAEN-TYP-004. |
| SR-TYPE-006 | CORE01-TYP-006 | `call_tests.rs` | Collected signatures support forward and mutual recursion; arity and contextual argument types are diagnosed with existing IDs and source spans. |
| SR-TYPE-007 | CORE01-TYP-007 | `return_tests.rs` | Return value compatibility and structural all-path completeness are checked; loops do not guarantee function completion. |
| SR-TYPE-008 | CORE01-TYP-008 | `constant_tests.rs` | Earlier constants and permitted expressions evaluate with checked arithmetic; calls and arithmetic failures use SAEN-TYP-008. Runtime execution rules remain proposed. |
| SR-FN-003 | CORE01-FN-003 | `reachability_tests.rs`, `conformance_tests.rs` | Each unreachable statement receives the warning SAEN-SEM-008 and is still type-checked, including an observed type mismatch after `return`. |

The type entry point validates source, lexer, parser, semantic, AST, resolution, and loop-target inputs before analysis. Its output uses source-linked side tables and explicit `Complete`, `Errors`, `Blocked`, and `Failed` states. Expression, block-flow, and constant-evaluation walks are iterative and bounded. The implementation adds 26 tests to the previous 116; 142 tests pass in both debug and release. The official matrix has 30 `PASS` and 14 `NOT_RUN` cases. Checked arithmetic is compile-time only; no runtime execution, entry-point rule, IR, backend, ABI, or code generation is validated.

## Phase 1.4 Core IR structural evidence

| Structural contract | IR test IDs | Evidence |
|---|---|---|
| Empty module and no entry-point requirement | `IR-CFG-001` | Empty source lowers to a verified module with no functions. |
| Checked operations and abstract failure edges | `IR-CFG-002` | Each checked operation has a success result definition and a failure block ending in `ArithmeticFailure`. |
| Short-circuit control flow and typed merge | `IR-CFG-003` | Nested logical expressions produce explicit branches and predecessor/value merges. |
| Semantic identity preservation | `IR-CFG-004` | Shadowed declarations keep distinct `SymbolId`s while lowering. |
| Frontend validity and explicit target width | `IR-BOUNDARY-001`, `IR-BOUNDARY-002` | Lexical errors block lowering even when token recovery completes; pointer width comes from the type-check output. |
| Values, calls, branches, loops, and reachability lowering | `IR-LOWER-001` through `IR-LOWER-008` | Tests cover typed constants/slots, control flow, short-circuit, left-to-right calls, warning acceptance, loop transfer targets, recursion, and a flat 20,000-term expression. |
| Operational rejection limits and provenance | `IR-RESOURCE-001` through `IR-RESOURCE-003` | Missing explicit width, mismatched source identity, and a module exceeding the function count limit are rejected. |
| Independent verifier rejection behavior | `IR-VERIFY-001` through `IR-VERIFY-006` | Missing terminators, invalid edges, undefined values, invalid constants, uninitialized slots, incomplete merges, cross-source spans, and a success result moved onto a failure path are rejected. Repeated printing is deterministic. |

These 23 IDs describe Phase 1.4 IR structure and are not entries in `CORE_0_1_MATRIX.csv`. The 30 approved language rules and 30 official `PASS` cases are unchanged; 14 cases remain `NOT_RUN`. The verifier checks the IR shape only and does not execute arithmetic or prove runtime outcomes.

## Phase 1.5 backend and native execution evidence

| Approved rule | Official case | Additional native evidence | Observed result |
|---|---|---|---|
| SR-EXEC-001 | CORE01-EXEC-001, CORE01-EXEC-002 | `NATIVE-TYP-*`; signed/unsigned add, subtract, and multiply boundaries across widths | Checked overflow/underflow and signed minimum negation returned the private failure status in O0/O2 without exposing an output value. |
| SR-EXEC-002 | CORE01-EXEC-003 | `NATIVE-U64-DIVISION`; signed minimum remainder cases | Signed quotient truncates toward zero and the remainder follows the dividend sign; unsigned division produced the expected value. |
| SR-EXEC-003 | CORE01-EXEC-004 | `NATIVE-REMAINDER-ZERO` | Zero division and remainder take the explicit failure edge before LLVM division/remainder. |
| SR-EXEC-004 | CORE01-EXEC-005 | `NATIVE-I16/I32/I64-DIV-MIN-MINUS1`; corresponding remainder cases | Signed minimum divided or remaindered by `-1` returns the explicit failure status. |
| SR-EXEC-005 | CORE01-EXEC-007 | `NATIVE-NESTED-FAILURE`; forward and recursive call cases | The first argument's failure occurs before a later looping argument; nested call status propagates. |
| SR-EXEC-006 | CORE01-EXEC-006 | `NATIVE-SHORT-CIRCUIT-OR` | Both skipped-RHS paths avoid a nested divide-by-zero call and return the expected result. |
| SR-EXEC-007 | CORE01-EXEC-008 | `NATIVE-SIGNED-COMPARISON`; `NATIVE-UNSIGNED-COMPARISON` | Signed and unsigned ordering predicates, plus boolean equality, return the expected values. |

`PHASE_1_5_NATIVE_RUN_MATRIX.csv` contains 132 native records: eight official and 58 additional programs, each executed at O0 and O2. `PHASE_1_5_OBJECT_INSPECTION.csv` records official object headers, sections, symbols, relocations, and hashes. `PHASE_1_5_OPERATION_MAPPING.csv`, `PHASE_1_5_DEPENDENCY_INVENTORY.csv`, `PHASE_1_5_TOOLCHAIN_INVENTORY.csv`, and `PHASE_1_5_UNSAFE_INVENTORY.csv` record operation lowering, pinned dependencies, selected tools, and unsafe boundaries. Independent repeat emission evidence is in `PHASE_1_5_REPRODUCIBILITY.csv`.

Only SR-EXEC-001 through SR-EXEC-007 are approved by Phase 1.5 evidence. Phase 1.6 separately approves SR-EXEC-008 for executable source-unit entry validation. SR-SAFE-001 through SR-SAFE-005 and SR-PROFILE-001 remain proposed. Official conformance remains 38 `PASS` cases and six `NOT_RUN` cases; the driver entry tests have dedicated IDs and do not add a matrix case.

## Phase 1.6 driver and standalone executable evidence

| Rule or contract | Dedicated evidence | Observed result |
|---|---|---|
| SR-EXEC-008 | `ENTRY-001` through `ENTRY-006`; CLI and standalone driver tests | Accepts no-argument `main` returning `i32` or `unit`; rejects missing, parameterized, and other-result entries; duplicate names preserve `SAEN-SEM-001`; module/object mode remains independent of entry validation. |
| End-to-end source path | `saenvar-driver` CLI tests; `PHASE_1_6_STANDALONE_RUN_MATRIX.csv` | The source goes through the official lexer, parser, semantic analysis, type checker, verified Core IR, LLVM object backend, startup adapter, and linker. Generated programs run independently of the compiler/harness. |
| Checked operations and failure mapping | Standalone O0/O2 matrix | Successful raw i32 bits, `unit`, short-circuit, argument order, and arithmetic failure outcomes match the case expectations at both optimization levels. |
| CLI and outputs | `cli_tests.rs`, `standalone_tests.rs` | Invalid options, absent source, syntax/type errors, unusual suffixes, Unicode/spaced paths, timeout, duplicate output, and mode-specific entry behavior are covered. |
| PE and dependency boundary | `PHASE_1_6_PE_INSPECTION.csv` | Reference PE is AMD64/console, has the generated startup entry, imports the selected `kernel32.dll`, and has no LLVM-C, CRT, or harness import. |
| Repeatability | `PHASE_1_6_REPRODUCIBILITY.csv` | Two independent O0 and O2 builds each for return-42, call, and failure programs; functional and byte-level comparisons are recorded separately. |

At the end of Phase 1.6, the official Core 0.1 matrix had 38 `PASS` and six `NOT_RUN` cases. SR-EXEC-008 applies only to executable mode for this first hosted target. It does not specify a public ABI or make the target portable.

## Phase 1.7 safety-boundary evidence

Phase 1.7 approves SR-SAFE-001 through SR-SAFE-004 within the evaluated Core 0.1 subset and marks CORE01-SAFE-001, CORE01-SAFE-002, CORE01-SAFE-003, and CORE01-SAFE-005 `PASS`. Parser evidence covers the two unsupported type-form fixtures; semantic evidence covers unresolved `allocate` and `asm` names and confirms both spellings remain ordinary identifiers when declared. The additional `SAEN-PAR-001` recovery diagnostics in CORE01-SAFE-001 are accepted only for that fixture, in addition to required `SAEN-PAR-002` at `[27,34)`. SR-SAFE-005 / CORE01-SAFE-004 and SR-PROFILE-001 / CORE01-PROFILE-001 remain proposed and not run. These boundary results do not imply complete memory safety and do not constrain compiler-internal LLVM pointers, storage slots, host allocation, or backend FFI.
