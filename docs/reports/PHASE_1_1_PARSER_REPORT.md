# Phase 1.1 — Parser and Abstract Syntax Tree Report

**Result: PASS.** The authorized syntax subset is implemented and all acceptance checks recorded below passed. This result covers syntax recognition only; it does not validate the semantics of parsed programs.

## Executive summary

Phase 1.1 adds the standard-library-only `saenvar-ast` and `saenvar-parser` crates to the existing Rust workspace. The parser consumes the official lexer’s source-backed token stream, builds a flat-arena syntax tree, preserves source identity and byte spans, applies the approved expression precedence, and recovers from syntax errors with the existing parser diagnostic identifiers.

Only SR-SYN-001 through SR-SYN-008 were approved after consistency review. The eight lexical rules and their behavior remain unchanged. All eight parser and eight lexer conformance cases pass; the other 28 conformance cases remain `NOT_RUN`. The 39 lexer tests pass again. No semantic analysis, symbol resolution, type checking, IR, LLVM, backend, code generation, CLI, or Phase 1.2 work was added.

## Baseline and integrity

- Baseline: `48a06ca137c5aea51a8d378a3754bab4ddd8bfe1`, branch `master`, 220 tracked files, clean working tree before Phase 1.1.
- The baseline commit remained `48a06ca137c5aea51a8d378a3754bab4ddd8bfe1`; no commit, push, remote, or branch change was made.
- Git object verification and the baseline checks recorded in the Phase 1.1 approval scope passed before implementation. All 60 entries in the Phase 0.5 artifact manifest were rechecked by path, size, and SHA-256 with no mismatch.
- All 195 paths in the Phase 1.0 baseline inventory remain present. 172 retain their inventory hashes; 23 have intentional Phase 1.0/1.1 changes for approval status, implementation, tests, traceability, or release documentation. No Phase 0.5 experiment, evidence file, isolated toolchain, `.qodo` content, or ignored artifact was modified.
- `.gitattributes` is unchanged from the baseline. Git reports its existing CRLF-to-LF normalization notice for `tests/conformance/CORE_0_1_MATRIX.csv`; `git diff --check` exits 0 and reports no whitespace error. The checkpoint-only `blank-at-eof` exception was not used.
- The final working tree contains the intended Phase 1.1 source and documentation changes and is not clean. No files were staged.

## Authorized scope

The owner authorization and consistency review are recorded in [`PHASE_1_1_OWNER_APPROVAL_SCOPE.md`](../decisions/PHASE_1_1_OWNER_APPROVAL_SCOPE.md). The detailed plan is [`PHASE_1_1_IMPLEMENTATION_PLAN.md`](../architecture/PHASE_1_1_IMPLEMENTATION_PLAN.md).

| Rule | Approved syntax behavior implemented |
|---|---|
| SR-SYN-001 | Compilation unit, top-level constants before functions, and declaration order constraints. |
| SR-SYN-002 | Function declarations, parameters, and explicit result types. Parsing a `main` signature does not validate the proposed entry-point rule SR-EXEC-008. |
| SR-SYN-003 | Required semicolon terminators for declarations and statements. |
| SR-SYN-004 | Brace-delimited function, conditional, loop, and nested blocks. |
| SR-SYN-005 | `let` and `var` local declarations with mandatory initializer and optional type annotation. |
| SR-SYN-006 | `if` with optional `else` and `while` statement forms. |
| SR-SYN-007 | Syntactic forms for `return`, `break`, and `continue`. Whether a transfer is valid in context is not checked. |
| SR-SYN-008 | Core 0.1 expressions, written grouping, precedence, associativity, and the restriction to one relational and one equality operator at their respective levels. |

SR-LEX-001 through SR-LEX-008 remain approved with their existing rule wording and lexical behavior. The remaining 28 rules remain `PROPOSED`; no RFC or pending technology ADR was approved.

## Architecture implemented

```text
saenvar-lexer
  ├── saenvar-ast
  └── saenvar-parser ── builds ──> saenvar-ast
```

- `saenvar-ast` depends on `saenvar-lexer` for source identities, spans, and token-related primitives. It defines typed IDs and flat arenas for items, blocks, statements, and expressions. Arena child references avoid recursive ownership chains for long expressions. Grouping and recovered syntax have explicit AST node forms. Identifier text stays in the source buffer and is referred to by span.
- `saenvar-parser` depends only on the lexer and AST crates. It uses deterministic recursive descent for structural grammar productions and one parser per expression precedence level. It validates source identity, token ordering, bounds, UTF-8 boundaries, and a single final EOF before parsing.
- AST nodes retain half-open byte spans associated with the input source. Parser diagnostics use the existing `SAEN-PAR-001` and `SAEN-PAR-002` identifiers and preserve structured severity, message, rule ID, primary span, and optional secondary locations through the lexer’s diagnostic type.
- Recoverable syntax errors produce error nodes and continue at declared synchronization points. Malformed token streams and exhausted limits return a typed fatal `ParseFailure`.

### Precedence and associativity

From tightest to loosest: prefix `!`/`-`; multiplicative `*`/`/`/`%`; additive `+`/`-`; relational `<`/`<=`/`>`/`>=`; equality `==`/`!=`; logical AND `&&`; logical OR `||`. Multiplicative, additive, AND, and OR operators associate left. Relational and equality levels each accept at most one operator. Parenthesized expressions produce group nodes and retain their full written span.

### EBNF coverage and traceability

| EBNF area | Implementation and evidence |
|---|---|
| `source_file`, `const_declaration` | Top-level parser, item arena; SYN-001 and top-level ordering/recovery tests. |
| `function_declaration`, parameters, `type`, `integer_type` | Function and signature parser; SYN-002 and parameter/type tests. |
| `block`, `block_item` | Block arena and statement dispatcher; SYN-004/006 and nested-block tests. |
| Local bindings, assignment, direct-call statements | Statement parser and statement arena; SYN-003/005 and declaration/assignment/call tests. |
| Return, conditional, while, break, continue | Structured statement variants; SYN-006/007 and control-flow-form tests. |
| Expression, logical, equality, comparison, additive, multiplicative | Precedence descent and binary expression nodes; operator-level precedence, associativity, and chained-operator tests. |
| Unary, primary, unit, identifier, direct call, argument list | Prefix and primary parsers; unit, grouping, identifier, call, and argument tests. |

The approved rule-to-case and test mapping is also recorded in [`TRACEABILITY_MATRIX.md`](../design/TRACEABILITY_MATRIX.md). `GRAMMAR.ebnf` production text was not changed; its status header now identifies the approved parser scope.

## Public API and observable behavior

The crate exposes `parse(&Source, &[Token]) -> ParseOutput`. `ParseOutput` contains `tree: Option<SyntaxTree>`, structured `diagnostics`, and an optional typed fatal `failure`; `has_errors()` reports either recoverable diagnostics or a fatal failure. The caller retains the lexer output and source. Lexical diagnostics are not copied into the parser result.

For a valid token stream, parsing returns a source-backed tree even when recoverable syntax errors occurred. Such errors are represented in diagnostics and explicit error nodes. Invalid UTF-8, malformed token streams, allocation failures, and configured resource-limit failures produce a typed failure rather than an incomplete success claim. EOF is the single final zero-width token required by the API.

## Official parser conformance

The integration suite executes each complete official case and checks accept/reject outcome, stable diagnostic identifier, and exact primary byte span. Accepted cases have no parser diagnostics.

| Case | Input | Observed result | Diagnostic and primary byte span |
|---|---|---|---|
| CORE01-SYN-001 | `fn main() -> unit { return; } const later: i32 = 1;` | Reject as expected | SAEN-PAR-002 `[30,35)` |
| CORE01-SYN-002 | `fn main() -> i32 { return 0; }` | Accept as expected | None |
| CORE01-SYN-003 | `fn main() -> i32 { return 0 }` | Reject as expected | SAEN-PAR-001 `[28,28)` |
| CORE01-SYN-004 | `fn main() -> unit return;` | Reject as expected | SAEN-PAR-002 `[18,24)` |
| CORE01-SYN-005 | `fn main() -> unit { let x: i32; return; }` | Reject as expected | SAEN-PAR-001 `[30,30)` |
| CORE01-SYN-006 | `fn main() -> unit { if true {} else {} while false {} return; }` | Accept as expected | None |
| CORE01-SYN-007 | `fn main() -> unit { break }` | Reject as expected | SAEN-PAR-001 `[26,26)` |
| CORE01-SYN-008 | `fn main() -> bool { return 1 < 2 < 3; }` | Reject as expected | SAEN-PAR-002 `[33,34)` |

All eight parser statuses and only those eight parser statuses were updated to `PASS`. All eight lexer statuses remain `PASS`; 28 other cases remain `NOT_RUN`. In particular, SYN-002 establishes syntactic acceptance only and does not test SR-EXEC-008 semantics.

## Tests and validation

The workspace suite has 74 tests: 39 existing lexer tests, 3 AST integration tests, 6 parser unit tests, 9 parser conformance tests (eight official cases plus stable diagnostic identifiers), and 17 parser integration tests. The parser tests cover grammar forms, source identity and spans, precedence and associativity, groups, recovery, malformed delimiters, EOF, invalid token streams, and bounded large/deep inputs. The 20,000-term expression test has a five-second test timeout.

| Command | Exit | Tests / warnings | Observed duration |
|---|---:|---|---:|
| `cargo check --workspace --all-targets --locked --offline` | 0 | 0 warnings | 343 ms |
| `cargo test --workspace --all-targets --locked --offline` | 0 | 74 passed, 0 failed; 0 warnings | 2,094 ms |
| `cargo test --workspace --all-targets --locked --offline --release` | 0 | 74 passed, 0 failed; 0 warnings | 2,629 ms |
| `cargo fmt --all --check` | 0 | clean | 120 ms |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | 0 warnings | 388 ms |
| `cargo build --workspace --release --locked --offline` | 0 | 0 warnings | 90 ms |

Validation used the existing isolated Rust 1.100.1 and Cargo 1.100.1 toolchain, target `x86_64-pc-windows-msvc`, rustfmt 1.11.0, and Clippy 0.1.100. All Cargo commands ran offline with the lockfile. `cargo tree --workspace --locked --offline` showed only `saenvar-lexer`, `saenvar-ast`, and `saenvar-parser`; there are no external dependencies. The parser and AST crates and workspace forbid unsafe Rust.

## Resource limits and limitations

| Resource | Limit | Behavior at limit |
|---|---:|---|
| Input tokens, including EOF | 1,000,000 | `ParseFailure::TokenLimit` |
| AST nodes across arenas | 1,000,000 | `ParseFailure::NodeLimit` |
| Recursive syntax nesting | 64 | `ParseFailure::NestingLimit` |
| Parser diagnostics | 10,000 | `ParseFailure::DiagnosticLimit` |

Fallible reservation is used for parser-owned collections and AST arena growth. The depth limit bounds recursive parsing, and flat arenas avoid recursive drop chains for long left-associative expressions. These are initial operational limits, not a formal complexity proof or an absolute guarantee against process-wide allocator failure. During development, a depth-256 robustness case exhausted the Windows test-thread stack before returning; the configured depth was reduced to 64 and the boundary test now verifies a typed nesting-limit failure. The final debug and release suites pass with this bound.

The parser does not check name binding, declaration visibility beyond the specified top-level ordering, duplicate declarations, type compatibility, condition types, constant values, integer overflow, entry-point requirements, loop context for `break`/`continue`, runtime behavior, or safety guarantees. Those remain outside this authorization. Resource limits are fixed initial policy, and validation covered the existing Windows MSVC target only.

## Acceptance matrix

| Criterion | Result | Evidence |
|---|---|---|
| Baseline and Phase 0.5 evidence preserved | PASS | Baseline commit unchanged; 60/60 manifest entries match; all 195 inventory paths remain present. |
| Owner scope and consistency review recorded | PASS | Approval scope and implementation plan; no material grammar contradiction found. |
| Existing isolated toolchain reused | PASS | Rust/Cargo 1.100.1 and MSVC target; offline commands only. |
| Official AST and parser crates integrated | PASS | Workspace packages `saenvar-ast` and `saenvar-parser`; internal dependencies only. |
| Source identity, spans, AST and EOF API | PASS | Typed IDs, source-backed spans, checked input token stream, AST and span tests. |
| Approved EBNF productions implemented | PASS | EBNF coverage table, official cases, rule registry, and traceability matrix. |
| Precedence and associativity implemented | PASS | Per-level parser and structural AST assertions, including group and chained comparison tests. |
| Stable diagnostics and recovery | PASS | Existing SAEN-PAR-001/002, exact official spans, error nodes and recovery tests. |
| Resource limits and safe Rust | PASS | Explicit token/node/depth/diagnostic bounds; no unsafe code; robustness tests. |
| Eight parser conformance cases | PASS | CORE01-SYN-001 through CORE01-SYN-008 all pass with expected outcomes. |
| Eight lexer cases and 39 lexer tests preserved | PASS | Lexer conformance remains 8/8; all 39 lexer tests pass in both profiles. |
| Remaining cases and rules stay out of scope | PASS | 28 cases remain `NOT_RUN`; 28 rules remain `PROPOSED`. |
| Debug and release tests | PASS | 74/74 pass in both configurations. |
| Check, format, Clippy, release build | PASS | All six recorded commands exit 0 offline; Clippy has warnings denied. |
| No premature semantic/backend work | PASS | No semantic analysis, IR, LLVM, backend, codegen, CLI, or Phase 1.2 implementation. |
| Documentation and traceability updated | PASS | Plan, approval, report, roadmap, changelog, registry, cases, matrix, and traceability reflect bounded authorization. |
| Git publication controls followed | PASS | No staging, commit, push, remote, or branch change. |

## Files changed or added

### Existing files updated

- `CHANGELOG.md`, `Cargo.toml`, `Cargo.lock`, `README.md`, `ROADMAP.md`
- `compiler/frontend/lexer/src/diagnostic.rs` (additive parser codes only; lexical codes and behavior unchanged)
- `docs/architecture/COMPILER_ARCHITECTURE.md`, `COMPONENT_BOUNDARIES.md`, `OVERVIEW.md`
- `docs/design/TRACEABILITY_MATRIX.md`
- `specification/CORE_0_1.md`, `DIAGNOSTICS.md`, `README.md`, `RULE_REGISTRY.md`
- `specification/grammar/GRAMMAR.ebnf` (status header only), `SYNTACTIC_GRAMMAR.md`, `TOKEN_REFERENCE.md`
- `tests/conformance/CORE_0_1_CASES.md`, `CORE_0_1_MATRIX.csv`, `README.md`

### New files

- `compiler/frontend/ast/Cargo.toml`, `README.md`, `src/lib.rs`, `tests/ast_tests.rs`
- `compiler/frontend/parser/Cargo.toml`, `README.md`, `src/lib.rs`, `tests/conformance_tests.rs`, `tests/parser_tests.rs`
- `docs/architecture/PHASE_1_1_IMPLEMENTATION_PLAN.md`
- `docs/decisions/PHASE_1_1_OWNER_APPROVAL_SCOPE.md`
- This report: `docs/reports/PHASE_1_1_PARSER_REPORT.md`

## Recommendations

The bounded parser and AST are complete for the approved Core 0.1 syntax. Any later phase should separately authorize and review semantic rules before implementing semantic analysis. Preserve the 28 `PROPOSED` rules and their `NOT_RUN` cases until their own approval and validation. This report does not authorize Phase 1.2, and no version-control checkpoint was created.
