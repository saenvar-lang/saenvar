# Phase 1.2 — Semantic Analysis and Name Resolution Report

**Result: PASS.** All 30 acceptance gates have evidence recorded below. This result is limited to the five owner-approved semantic rules and does not establish type correctness or execution behavior.

## Executive summary

Phase 1.2 adds the standard-library-only `saenvar-sema` crate. It validates that source, lexer output, parser output, and the entire AST belong together before constructing deterministic symbol and scope tables, resolving value names and direct function calls, and mapping `break`/`continue` to the nearest `while`.

The implementation approves and covers only SR-SCOPE-001 through SR-SCOPE-003 and SR-FN-001 through SR-FN-002. The five new official cases pass. The existing eight lexical and eight syntactic cases remain `PASS`; the other 23 official cases remain `NOT_RUN`. The full workspace has 116 passing tests in both debug and release.

No type checking, constant evaluation, return completeness, entry-point validation, reachability, CFG, IR, backend, LLVM, or code generation was added. There are no external crate dependencies and the semantic crate forbids unsafe Rust.

## Baseline and integrity

- Baseline: CHECKPOINT 002, commit `2a1ab36399a22540b97e452268984229783eeba5`, branch `master`.
- Baseline tracked files: 232. The baseline working tree was clean and `git fsck --full --no-reflogs` passed before implementation.
- The baseline had 74 passing tests in debug and release, 16 conformance cases `PASS`, and 28 `NOT_RUN`.
- [`PHASE_1_2_BASELINE_INVENTORY.csv`](PHASE_1_2_BASELINE_INVENTORY.csv) records 290 unique paths: baseline tracked paths and all 60 Phase 0.5 manifest paths, with SHA-256, Git state, source, and baseline commit.
- Final Phase 0.5 manifest audit: 60 entries checked; 0 missing files, SHA-256 mismatches, or byte-size mismatches.
- `.gitattributes` is unchanged. Its SHA-256 remains `ece22bb46f29649693acc9cc5a51a331c2b24156861ba65ccef62be96c6bfa2c`.
- The isolated Rust toolchain remains Rust 1.100.1 (`rustc 1.100.1 (20ddd0171 2026-11-25)`) and Cargo 1.100.1 (`cargo 1.100.1 (3acc79c0c 2026-11-05)`), host target `x86_64-pc-windows-msvc`. Commands used the existing `.toolchains` directories and `--offline` where supported.
- HEAD remains the baseline commit and the branch remains `master`. No remote was configured. No commit, tag, push, or branch change was made.

## Approved scope and consistency review

The approved rules are SR-SCOPE-001 (lexical visibility), SR-SCOPE-002 (declaration point and shadowing), SR-SCOPE-003 (duplicate and unresolved names), SR-FN-001 (function declaration collection and direct-call lookup), and SR-FN-002 (nearest-loop targets).

The review found one material inconsistency: `CORE_0_1.md` described separate top-level constant and function namespaces, while `SCOPES.md` described one shared namespace and rejected cross-kind collisions. The owner clarified that namespaces are separate and same-spelling constant/function declarations are allowed. The scope text and implementation follow that clarification. Duplicates within one namespace and scope remain errors.

The eight lexical and eight syntax rules are unchanged. The other 23 rules remain `PROPOSED`, including SR-FN-003, SR-TYPE-001 through SR-TYPE-008, SR-EXEC-001 through SR-EXEC-008, SR-SAFE-001 through SR-SAFE-005, and SR-PROFILE-001. No RFC or pending ADR was approved.

## Architecture implemented

The workspace now contains four internal crates:

```text
saenvar-lexer
saenvar-ast ───────┐
saenvar-parser ────┼──> saenvar-sema
saenvar-lexer ─────┘
```

`saenvar-sema` is split into analyzer, declarations, symbol, scope, namespace, resolution, functions, control-flow, diagnostics, and resource-limit modules. It depends only on `saenvar-lexer`, `saenvar-ast`, and `saenvar-parser`. `cargo tree --workspace --locked --offline` showed no third-party dependency.

The AST crate gained read-only arena iterators so the semantic input boundary can validate every allocated node, including orphan entries. It does not expose mutable arenas. The shared diagnostic-code enum gained only the existing semantic IDs SAEN-SEM-001, SAEN-SEM-002, and SAEN-SEM-005.

### Input boundary

`analyze(source, lex_output, parse_output)` refuses semantic success when the source is invalid, either frontend stage has failed, lexical or syntax errors exist, source identities differ, tokens are incomplete or malformed, spans are out of bounds, the final EOF is missing, or the AST contains invalid indices, error nodes, cycles, shared nodes, or orphan nodes. Earlier-stage diagnostics remain in separate output collections. Lexical recovery cannot turn a source with lexical errors into a successful semantic result.

### Symbols and scopes

`SymbolId` and `ScopeId` are deterministic and analysis-local. Symbols retain kind, namespace, scope, declaration/name spans, and AST origin. A function's parameters share a scope with its outer body; nested blocks, `if` branches, and `while` bodies create children. Value lookup searches parent scopes and picks the nearest visible declaration. Function lookup is separate.

For a local binding, the initializer is resolved before its name is inserted. A nested shadow receives a new symbol identity; its initializer can therefore refer to the outer symbol. Same-scope duplicates retain a non-visible record, emit SAEN-SEM-001 at the later name, and identify the earlier name with a secondary span.

Top-level constants and functions occupy separate case-sensitive namespaces. Constants are processed in source order; initializers can structurally reference earlier constants, and function bodies can reference all constants. Constant expressions are not evaluated. Calls inside constant initializers are marked `Deferred(ConstantInitializerCall)` because SR-TYPE-008 is not approved; the overall status is `Incomplete`, never successful.

All function declarations are collected before body resolution. Forward, direct recursive, and mutually recursive direct calls resolve by `SymbolId`. Argument count, argument compatibility, return compatibility, and function values are not checked.

### Loop transfers and diagnostics

The analyzer uses an explicit active-while stack. Each `break` or `continue` maps to the nearest enclosing while statement, even through blocks and conditionals. The stack resets for each function. Outside a loop the map records `OutsideLoop` and SAEN-SEM-005 points to the keyword span.

SAEN-SEM-001 is a same-namespace/scope duplicate; SAEN-SEM-002 is an unresolved value or direct-call name; SAEN-SEM-005 is a loop transfer outside a `while`. Semantic messages are data separate from presentation formatting. No type diagnostics were added.

## Resource limits and safety

The analyzer caps combined semantic records at 1,000,000, the explicit iterative worklist at 1,000,000, and semantic diagnostics at 10,000. It uses iterative walks for expression and statement traversal, checked counters, fallible reservations, safe indexing, and `#![forbid(unsafe_code)]`. A 20,000-term flat expression resolution test passes. These choices are operational bounds and test evidence, not a formal complexity proof or a guarantee against process-wide allocation failure.

## Tests and conformance

The baseline had 74 tests. Phase 1.2 adds one AST iterator test and 41 semantic tests, for **116 total**:

| Area | Passing tests |
|---|---:|
| AST | 4 |
| Lexer | 39 |
| Parser | 32 |
| Semantic analysis | 41 |
| **Total** | **116** |

The nine semantic integration-test files cover symbols, scopes, resolution, functions, loop context, diagnostics, conformance, frontend integration, and resource boundaries. Tests exercise cross-namespace same-spelling declarations, duplicate constants/functions, exact primary and secondary spans, invalid UTF-8, lexical recovery, fatal stage errors, mismatched source identity, malformed ASTs, orphan nodes, constant-call deferral, and long flat expressions.

| Official case | Expected and observed result | Observed evidence |
|---|---|---|
| CORE01-SCOPE-001 | Reject / reject | SAEN-SEM-002 at the out-of-scope `x`; reference is unresolved. |
| CORE01-SCOPE-002 | Accept for authorized subset / accept | Inner and outer `x` have distinct IDs; initializer and final return resolve to the outer ID. |
| CORE01-SCOPE-003 | Reject both variants / reject both | Duplicate primary at later `x`, secondary at earlier `x`; unresolved primary covers `missing`. Codes are SAEN-SEM-001 and SAEN-SEM-002. |
| CORE01-FN-001 | Accept for authorized subset / accept | Three direct callees resolve to function IDs, including forward and mutual-recursion calls. |
| CORE01-FN-002 | Reject / reject | `break` maps to `OutsideLoop`; SAEN-SEM-005 span covers only `break`. |

Final official matrix: 8 lexical `PASS`, 8 syntax `PASS`, 5 semantic `PASS`, and 23 `NOT_RUN`. CORE01-FN-003 remains `NOT_RUN`; syntax acceptance and name resolution do not validate types or reachability.

## Quality assurance

All commands ran in the isolated toolchain. Exit code was 0 for each command. Durations are observed wall-clock times and may vary by host state.

| Command | Exit | Tests | Observed duration | Warnings/failures |
|---|---:|---:|---:|---|
| `cargo check --workspace --all-targets --locked --offline` | 0 | — | 1.111 s | none |
| `cargo test --workspace --all-targets --locked --offline` | 0 | 116 passed, 0 failed | 0.937 s | none |
| `cargo test --workspace --all-targets --release --locked --offline` | 0 | 116 passed, 0 failed | 7.492 s | none |
| `cargo fmt --all --check` | 0 | — | 0.211 s | none |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | — | 0.914 s | none; warnings denied |
| `cargo build --workspace --release --locked --offline` | 0 | — | 0.175 s | none |
| `cargo tree --workspace --locked --offline` | 0 | — | 0.071 s | only internal Saenvar crates |
| `git diff --check` | 0 | — | — | clean after the edited CSV was normalized to repository LF policy |

The first `git diff --check` inspection reported only Git's CRLF normalization notice for the edited CSV. The CSV was normalized to LF, matching the existing `.gitattributes`; the repeated check exited 0 with no output. No persistent Git configuration was changed.

## Acceptance matrix G01–G30

| Gate | Result | Evidence |
|---|---|---|
| G01 | PASS | CHECKPOINT 002 HEAD matched the required semantic-phase baseline. |
| G02 | PASS | Baseline SHA and 290-path SHA-256 inventory recorded. |
| G03 | PASS | The 74 prior tests are included in the 116 passing workspace tests in both profiles. |
| G04 | PASS | Owner scope decision records only the five approved rules and namespace clarification. |
| G05 | PASS | `saenvar-sema` is integrated as one workspace crate. |
| G06 | PASS | Lexical errors, syntax errors, fatal stage failures, and recovered error nodes cannot yield semantic success. |
| G07 | PASS | Deterministic symbol IDs and AST origins are tested. |
| G08 | PASS | Scope IDs, parents, and owners are tested. |
| G09 | PASS | Nested visibility and references after block exit are tested. |
| G10 | PASS | Shadowing produces distinct IDs and correct lookup. |
| G11 | PASS | Initializers resolve before binding insertion; constant declaration order is tested. |
| G12 | PASS | Duplicate local, parameter, constant, and function declarations are tested. |
| G13 | PASS | Unresolved values and function names produce SAEN-SEM-002. |
| G14 | PASS | Function signatures are collected before body analysis. |
| G15 | PASS | Forward direct calls resolve. |
| G16 | PASS | Direct recursion and mutual recursion resolve. |
| G17 | PASS | Separate value/function namespaces and cross-kind same-spelling declarations are tested. |
| G18 | PASS | Nested and nearest loop targets and outside-loop transfers are tested. |
| G19 | PASS | Stable diagnostic IDs and primary/secondary spans are asserted. |
| G20 | PASS | Resolution records and AST/source identities are validated by integration tests. |
| G21 | PASS | Typed resource failures and 20,000-term iterative resolution are tested. |
| G22 | PASS | All five new official cases pass with semantic result evidence. |
| G23 | PASS | All 16 prior lexical/syntactic cases remain `PASS`. |
| G24 | PASS | The other 23 cases remain `NOT_RUN`. |
| G25 | PASS | All 116 tests pass in debug and release. |
| G26 | PASS | Check, fmt, Clippy, and release build pass offline. |
| G27 | PASS | Cargo tree contains no external dependencies; semantic crate forbids unsafe. |
| G28 | PASS | No types, constant evaluation, entry validation, reachability, or IR were implemented. |
| G29 | PASS | All 60 Phase 0.5 manifest entries match their hash and byte size; `.gitattributes` is unchanged. |
| G30 | PASS | Registry, cases, matrix, traceability, roadmap, changelog, and architecture docs record the bounded scope. |

## Limitations and risks

- `SemanticOutput::Complete` means only that the approved name-resolution and loop-context analysis completed without errors. It is not proof of a well-typed or executable program.
- Assignment targets resolve names, but the analyzer does not check `let`/`var` assignment permission or the assignment value's type.
- Direct calls resolve names, but arity and parameter types are not checked. No return type or all-path return rule is checked.
- Constant names are resolved structurally, but constants are not evaluated. Calls in constant initializers remain deferred until a separately approved rule defines them.
- Entry-point validation, reachability, CFG construction, and runtime behavior remain absent.
- IDs are valid only in the output for the current analysis; they are not stable across edits or separate runs.
- Resource limits bound semantic records, diagnostics, and explicit worklist size, but the phase does not claim formal worst-case guarantees or protection from all process-level allocation failures.

## Files changed and added

The final review found 22 modified tracked files and 30 new untracked files, 52 files in total. No historical Phase 0.5 artifact was modified.

Modified tracked files:

```text
CHANGELOG.md
Cargo.lock
Cargo.toml
README.md
ROADMAP.md
compiler/frontend/ast/src/lib.rs
compiler/frontend/ast/tests/ast_tests.rs
compiler/frontend/lexer/src/diagnostic.rs
docs/architecture/COMPILER_ARCHITECTURE.md
docs/architecture/COMPONENT_BOUNDARIES.md
docs/architecture/OVERVIEW.md
docs/design/TRACEABILITY_MATRIX.md
specification/CORE_0_1.md
specification/DIAGNOSTICS.md
specification/README.md
specification/RULE_REGISTRY.md
specification/execution-model/CONTROL_FLOW.md
specification/execution-model/FUNCTIONS.md
specification/execution-model/SCOPES.md
tests/conformance/CORE_0_1_CASES.md
tests/conformance/CORE_0_1_MATRIX.csv
tests/conformance/README.md
```

New files:

```text
compiler/semantic/Cargo.toml
compiler/semantic/README.md
compiler/semantic/src/analyzer.rs
compiler/semantic/src/control_flow.rs
compiler/semantic/src/declarations.rs
compiler/semantic/src/diagnostics.rs
compiler/semantic/src/functions.rs
compiler/semantic/src/lib.rs
compiler/semantic/src/limits.rs
compiler/semantic/src/namespace.rs
compiler/semantic/src/resolution.rs
compiler/semantic/src/scope.rs
compiler/semantic/src/symbol.rs
compiler/semantic/tests/conformance_tests.rs
compiler/semantic/tests/control_flow_tests.rs
compiler/semantic/tests/diagnostics_tests.rs
compiler/semantic/tests/function_tests.rs
compiler/semantic/tests/integration_tests.rs
compiler/semantic/tests/resolution_tests.rs
compiler/semantic/tests/resource_tests.rs
compiler/semantic/tests/scope_tests.rs
compiler/semantic/tests/support/mod.rs
compiler/semantic/tests/symbol_tests.rs
docs/architecture/PHASE_1_2_IMPLEMENTATION_PLAN.md
docs/architecture/SCOPE_AND_RESOLUTION_MODEL.md
docs/architecture/SEMANTIC_ARCHITECTURE.md
docs/architecture/SYMBOL_TABLE_MODEL.md
docs/decisions/PHASE_1_2_OWNER_APPROVAL_SCOPE.md
docs/reports/PHASE_1_2_BASELINE_INVENTORY.csv
docs/reports/PHASE_1_2_SEMANTIC_ANALYSIS_REPORT.md
```

## Recommendations for Phase 1.3

Review and authorize type-system rules separately before implementing them. Prioritize expression and binding type rules, direct-call arity and argument compatibility, and function return rules only after checking their dependencies against the existing proposals. Resolve the deferred constant-call case only under an approved SR-TYPE-008 interpretation. Preserve the current resolution side tables and add typed output only if a later approved architecture requires it. Keep SR-FN-003, execution rules, safety rules, IR, and backend work outside the next scope unless separately authorized.
