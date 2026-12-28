# Phase 1.1 — Parser and AST Implementation Plan

**Status: APPROVED IMPLEMENTATION PLAN.** Owner authorization is recorded in [`PHASE_1_1_OWNER_APPROVAL_SCOPE.md`](../decisions/PHASE_1_1_OWNER_APPROVAL_SCOPE.md). This plan covers only SR-SYN-001 through SR-SYN-008 and the parser diagnostic identifiers required by the existing syntax cases.

## Baseline and review result

- Baseline commit: `48a06ca137c5aea51a8d378a3754bab4ddd8bfe1` on `master`, with 220 tracked files and a clean working tree before Phase 1.1 changes.
- The root workspace and existing `saenvar-lexer` crate are preserved. Phase 0.5 artifacts and the isolated Rust toolchain remain outside the official Cargo workspace.
- The eight authorized syntax rules are consistent with `specification/grammar/GRAMMAR.ebnf` and the prose in `SYNTACTIC_GRAMMAR.md`. The grammar is deterministic with one-token lookahead after the lexer has classified identifiers, keywords, primitive types, and operators.
- The rule registry contained a stale final sentence calling all 44 rules proposals even though its header and table already marked the eight lexical rules approved. That status text will be corrected without changing any rule statement.
- `SAEN-PAR-001` and `SAEN-PAR-002` already exist and are required by the eight official parser cases. No new diagnostic identifier is planned.

## Approved boundary

Implement syntax recognition and syntax-tree construction for compilation units, constants, functions, parameters, types, blocks, initialized local bindings, assignments, direct-call statements, returns, conditionals, loops, break/continue, and Core 0.1 expressions. Reject token sequences outside that grammar and recover deterministically.

Do not resolve names, check loop context, infer or verify types, validate `main`, evaluate constants, assign runtime meanings, or produce IR. Parsing `fn main() -> i32` confirms only its syntax; it does not validate the unapproved `SR-EXEC-008` entry-point rule.

## Component architecture

```text
saenvar-lexer
    │ Source, Token, TokenKind, Span, Diagnostic
    ├───────────────┐
    ▼               ▼
saenvar-ast     saenvar-parser
    ▲               │ builds AST values
    └───────────────┘
```

- `saenvar-ast` depends only on `saenvar-lexer` for source identities, spans, and primitive token types. It has no parser or backend dependency.
- `saenvar-parser` depends on `saenvar-lexer` and `saenvar-ast`. It does not call semantic, IR, target, or LLVM components.
- AST nodes retain half-open byte spans from the same source identity. Identifier spelling remains in source bytes; AST identifiers retain spans rather than duplicating strings.
- The AST uses flat arenas for items, blocks, statements, and expressions. Child references are typed arena IDs. This keeps large left-associative expressions and recovered trees from producing recursive ownership/drop chains.
- Parenthesized expressions have an explicit group node so their source extent and written grouping survive parsing.
- Recovered productions use explicit error item, statement, or expression nodes. They are never presented as successfully parsed constructs.

## Parser strategy

Use iterative recursive descent for the grammar's structural productions and precedence levels. The lexer supplies a complete, ordered token slice with one EOF token. The parser validates token source identity, bounds, ordering, and EOF placement before parsing.

Precedence, from tightest to loosest:

| Level | Operators | Associativity / grammar constraint |
|---|---|---|
| Unary | `!`, `-` | Prefix, recursively nestable |
| Multiplicative | `*`, `/`, `%` | Left-associative |
| Additive | `+`, `-` | Left-associative |
| Relational | `<`, `<=`, `>`, `>=` | At most one at this level |
| Equality | `==`, `!=` | At most one at this level |
| Logical AND | `&&` | Left-associative |
| Logical OR | `||` | Left-associative |

The relational and equality levels each consume at most one operator. A second operator at the same level emits `SAEN-PAR-002` at that operator and recovers through the remaining comparison operands. Operators at different levels remain composable, for example `a < b == c` follows the EBNF and is syntactically accepted.

## EBNF coverage

| EBNF production | Parser implementation | AST form / test evidence |
|---|---|---|
| `source_file`, `const_declaration` | ordered top-level parser | program items / official SYN-001 and parser tests |
| `function_declaration`, `parameter_list`, `parameter`, `type`, `integer_type` | function/signature parser | function, parameter, type nodes / SYN-002 |
| `block`, `block_item` | block and statement dispatcher | block arena and statement nodes / SYN-004, SYN-006 |
| `local_binding`, `assignment_statement`, `call_statement` | simple-statement parsers | binding, assignment, call statement / SYN-003, SYN-005 |
| `return_statement`, `if_statement`, `while_statement`, `break_statement`, `continue_statement` | control-statement parsers | structured statement nodes / SYN-006, SYN-007 |
| `expression` through `logical_or` | precedence descent | binary expression arena / precedence tests |
| `logical_and`, `equality`, `comparison`, `additive`, `multiplicative` | one parser per precedence level | exact precedence and associativity tests; chained same-level operators rejected |
| `unary`, `primary`, `unit_literal`, `identifier_primary`, `direct_call`, `argument_list` | prefix and primary parsers | unary, group, literal, name, and call nodes / parser tests |

## Diagnostics and recovery

- Use the existing stable IDs `SAEN-PAR-001` (expected token or construct missing) and `SAEN-PAR-002` (token sequence outside the grammar). Message wording remains non-normative.
- Primary spans point to the unexpected token or a zero-width insertion position at the current token, including EOF. All spans retain the original source identity.
- Synchronize top-level parsing at `const`, `fn`, or EOF; block parsing at statement starts, `;`, `}`, or EOF; argument and parameter parsing at `,`, the matching close delimiter, or EOF.
- Every recovery path consumes a token, reaches a synchronization token that the enclosing production consumes, or terminates at EOF. It must not retry the same cursor state indefinitely.
- The parser returns a tree with error nodes for recoverable syntax errors and a separate fatal failure for malformed token streams or exhausted resources.

## Resource and safety limits

| Resource | Limit | Result at the limit |
|---|---:|---|
| Input tokens including EOF | 1,000,000 | `ParseFailure::TokenLimit` |
| AST arena nodes across item, block, statement, and expression arenas | 1,000,000 | `ParseFailure::NodeLimit` |
| Recursive production depth | 64 | `ParseFailure::NestingLimit` |
| Parse diagnostics | 10,000 | `ParseFailure::DiagnosticLimit` |

Arena and child-list growth uses fallible reserve before insertion. Parsing uses safe Rust only. The depth limit bounds recursive descent; the flat arenas avoid recursively dropping long expression chains. These limits are initial policy, not a formal complexity proof or a guarantee against process-wide allocator failure.

## Test plan

- Keep and rerun all 39 existing lexer tests in debug and release.
- Add AST arena-ID, span, source-identity, group, and error-node tests.
- Add parser unit and integration tests for each production, optional and empty lists, malformed delimiters, missing semicolons, recovery progress, and EOF states.
- Add table-driven precedence and associativity tests for every operator level, mixed levels, parenthesized overrides, unary chains, and chained relational/equality rejection.
- Add all eight official parser cases with expected outcome, exact stable diagnostic code, and primary span assertions. Update only those eight matrix states after execution.
- Add bounded robustness tests for large flat programs, long operator chains, deeply nested groups/blocks, invalid token streams, and diagnostic/node/depth limits. No fuzzing or external test dependency is introduced.

## Acceptance criteria

1. The eight authorized syntax rules are recorded as approved; the eight lexical rules remain unchanged and approved; all other 28 rules remain `PROPOSED`.
2. Both new crates build within the existing workspace, with no external dependency and no unsafe code.
3. The parser produces source-backed AST spans, implements the EBNF and precedence exactly, and recovers deterministically with only existing parser diagnostic IDs.
4. All eight lexer and eight parser conformance cases pass; the remaining 28 cases stay `NOT_RUN`.
5. All lexer and parser tests pass in debug and release; check, fmt, Clippy with warnings denied, and release build pass offline on the existing toolchain.
6. Documentation and traceability reflect only the authorized syntax scope. No semantic, IR, LLVM, code generation, Phase 1.2, or version-control publication work is included.
