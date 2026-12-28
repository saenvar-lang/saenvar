# Phase 1.0 — Official Lexer Implementation Report

**Result: PASS.** All 28 Phase 1.0 gates have evidence. This report covers only the owner-approved lexer subset and the initial compiler implementation language decision.

## Executive summary

Phase 1.0 added the first official Cargo workspace and a standard-library-only Rust library crate, `saenvar-lexer`. The crate provides immutable source bytes, strict UTF-8 validation, checked byte spans, scalar-column line maps, token and keyword types, structured lexical diagnostics, deterministic scanning, and bounded recovery.

Only SR-LEX-001 through SR-LEX-008 are approved. All eight official lexical cases passed in debug and release. The other 36 conformance cases remain `NOT_RUN`. No parser, AST, semantic analysis, IR, code generation, CLI, target, or backend was added. The crate has no external dependencies and is independent of LLVM.

## Baseline and repository state

- Workspace root: `<PROJECT_ROOT>`.
- Initial Git branch: `master`; there was no initial commit and no remote. Baseline files were untracked, so file hashes and path lists were used to distinguish existing files from Phase 1.0 changes.
- The Phase 1.0 inventory recorded 195 non-ignored baseline files and their SHA-256 values in [`PHASE_1_0_BASELINE_INVENTORY.csv`](PHASE_1_0_BASELINE_INVENTORY.csv). It excludes `.git`, `.toolchains`, Cargo output, experimental `target/` and `artifacts/` output, and other ignored caches. The inventory file itself is a new evidence file and is not self-hashed.
- Eighteen files from that 195-file inventory were intentionally updated for approval, implementation status, test status, traceability, and release notes. The other 177 baseline files have matching hashes and remain present.
- The Phase 0.5 audit listed 48 experiment files. All 47 independently hashable entries still match; its own `FINAL_UNTRACKED_AUDIT.csv` entry is excluded because an audit file cannot contain a stable hash of itself. All 60 paths in the Phase 0.5 `ARTIFACT_MANIFEST.csv`, including ignored generated artifacts and the isolated toolchain files listed there, match the recorded sizes and SHA-256 values.
- `.toolchains/`, `.qodo/`, all Phase 0.5 experiments and evidence, and the pre-existing compiler directories remain in place. No Phase 0.5 manifest or experiment source was edited.
- The existing `.gitignore` rule `/target/` already ignores the workspace build directory. No additional Cargo ignore rule was needed; `Cargo.lock` remains visible for version control.

## Approved scope

The owner's authorization and clarifications are recorded in [`PHASE_1_0_OWNER_APPROVAL_SCOPE.md`](../decisions/PHASE_1_0_OWNER_APPROVAL_SCOPE.md). Rust is recorded in [ADR-0002](../decisions/ADR-0002.md) as the initial compiler implementation language, scoped to this decision. ADR-0003 through ADR-0007 remain `PROPOSED`; the five RFCs remain `DRAFT`.

The approved lexical behavior is:

| Rule | Implemented behavior |
|---|---|
| SR-LEX-001 | Strict UTF-8; one leading BOM is accepted and skipped by scanning. Original bytes and byte offsets are retained. Invalid encoding produces SAEN-LEX-001 at the first invalid byte and stops token scanning. |
| SR-LEX-002 | LF and CRLF are accepted line breaks. Bare CR produces SAEN-LEX-004 and scanning recovers. |
| SR-LEX-003 | Identifiers use ASCII letters/underscore to start and ASCII letters/digits/underscore to continue. |
| SR-LEX-004 | Keyword lookup is exact and case-sensitive. The documented keyword set is reserved; `main`, `as`, and differently cased spellings remain identifiers. |
| SR-LEX-005 | `//` comments end at a line break or EOF. `/* ... */` comments end at the first closer and do not nest. An unterminated block comment produces SAEN-LEX-003 through EOF. |
| SR-LEX-006 | Decimal integer spelling and internal underscore placement are validated lexically. The sign is a separate token. Malformed numeric runs produce SAEN-LEX-002 and do not emit an integer token. |
| SR-LEX-007 | The scanner prefers the fixed two-character operator set over one-character prefixes. |
| SR-LEX-008 | Unsupported characters produce SAEN-LEX-001, are omitted from the token stream, and do not prevent scanning later valid text. |

The owner clarified that the first presented column after a leading BOM is column 1 while offsets still include all three BOM bytes. CORE01-LEX-004 now has explicit LF, CRLF, and bare-CR byte variants; its original one-line input did not contain a line break to replace.

## Architecture implemented

The workspace is rooted at the repository root and contains one package:

```text
Cargo.toml
Cargo.lock
rust-toolchain.toml
compiler/frontend/lexer/
├── Cargo.toml
├── README.md
├── src/
│   ├── lib.rs
│   ├── source.rs
│   ├── span.rs
│   ├── line_map.rs
│   ├── token.rs
│   ├── keywords.rs
│   ├── diagnostic.rs
│   └── lexer.rs
└── tests/
    ├── source_tests.rs
    ├── span_tests.rs
    ├── lexer_tests.rs
    ├── diagnostic_tests.rs
    ├── line_map_tests.rs
    ├── conformance_tests.rs
    └── resource_tests.rs
```

The code and source/span behavior are described in [`LEXER_ARCHITECTURE.md`](../architecture/LEXER_ARCHITECTURE.md) and [`SOURCE_AND_SPAN_MODEL.md`](../architecture/SOURCE_AND_SPAN_MODEL.md). No parser or AST code is present under the existing parser and AST directories.

## Public API

The library accepts a `Source`, validates UTF-8, and returns a `LexOutput` containing tokens, diagnostics, and an optional typed fatal failure. Complete scans contain one final EOF token. Invalid UTF-8 returns one source diagnostic plus EOF and no other tokens. A recoverable lexical diagnostic does not produce a token for the malformed unit and scanning continues.

`Token` stores only `TokenKind` and `Span`; identifier and integer spellings are read with checked slicing from the source. Integer literals are not converted to a Rust integer type. `Diagnostic` stores a stable code, severity, message, primary span, optional secondary locations, and related rule ID; display formatting is separate.

Source loading/I/O errors, invalid UTF-8, span representation errors, allocation failures, and lexer resource limits use distinct result or failure types. No new diagnostic code was added.

## Resource limits and safety

| Resource | Limit | Behavior at limit |
|---|---:|---|
| Source bytes | 16 MiB | `SourceError::TooLarge` |
| Emitted tokens, including EOF | 1,000,000 | Incomplete `LexOutput` with `LexFailure::TokenLimit` |
| Recoverable diagnostics | 10,000 | Incomplete `LexOutput` with `LexFailure::DiagnosticLimit` |
| Line-map entries | 1,000,000 | `LineMapError::TooManyLines` |
| Sparse column checkpoints | 1,100,000 | `LineMapError::TooManyCheckpoints` |

Scanner tests use a five-second timeout for bounded adversarial token and line-map inputs. The scanner is iterative, advances explicitly, and uses fallible reserve for token, diagnostic, and line-start vectors. The crate and workspace forbid unsafe Rust. These controls are not a formal complexity proof or an absolute guarantee against process-wide allocation failure.

## Automated tests

| Test file | Tests |
|---|---:|
| `lexer.rs` unit tests | 2 validator and ASCII continuation tests |
| `conformance_tests.rs` | 8 official cases, including all documented positive and negative variants |
| `lexer_tests.rs` | 11 identifier, keyword, literal, comment, operator, error-recovery, and EOF tests |
| `line_map_tests.rs` | 7 Unicode, BOM, LF/CRLF/CR, EOF, boundary, line-limit, and repeated long-line lookup tests |
| `source_tests.rs` | 4 byte preservation, UTF-8, reader, size-limit, and checked-slice tests |
| `span_tests.rs` | 2 ordering, bounds, empty/EOF, and cross-source tests |
| `diagnostic_tests.rs` | 1 stable-code and structure test |
| `resource_tests.rs` | 4 large-input, token-limit, diagnostic-limit, and source-limit tests |
| **Total** | **39** |

All 39 tests passed in both debug and release. The conformance tests assert complete expected token-kind sequences and exact token/diagnostic spans, not just case acceptance.

## Official conformance results

Notation uses `kind@[start,end)` with byte offsets. For each case, the expected sequence below is also the observed sequence asserted by the test. Expected and observed diagnostics are listed separately and match. `EOF` spans are zero-width at original source byte length.

### CORE01-LEX-001 — SR-LEX-003

- Input: `fn _item9() -> unit { return; }`.
- Expected tokens and spans = observed tokens and spans: `fn@[0,2), IDENT@[3,9), LPAREN@[9,10), RPAREN@[10,11), ARROW@[12,14), TYPE(unit)@[15,19), LBRACE@[20,21), return@[22,28), SEMICOLON@[28,29), RBRACE@[30,31), EOF@[31,31)`.
- Expected diagnostics: none. Observed diagnostics: none. **PASS**.

### CORE01-LEX-002 — SR-LEX-004

- Input: `fn Fn() -> unit { return; }`.
- Expected tokens and spans = observed tokens and spans: `fn@[0,2), IDENT@[3,5), LPAREN@[5,6), RPAREN@[6,7), ARROW@[8,10), TYPE(unit)@[11,15), LBRACE@[16,17), return@[18,24), SEMICOLON@[24,25), RBRACE@[26,27), EOF@[27,27)`. `Fn` is an identifier.
- Expected diagnostics: none. Observed diagnostics: none. **PASS**.

### CORE01-LEX-003 — SR-LEX-001

- Input variants: valid program bytes `fn main() -> unit { return; }` without BOM; the same bytes prefixed by `EF BB BF`; and a negative variant with byte `FF` inserted at offset 3.
- Without BOM, expected tokens and spans = observed: `fn@[0,2), IDENT@[3,7), LPAREN@[7,8), RPAREN@[8,9), ARROW@[10,12), TYPE(unit)@[13,17), LBRACE@[18,19), return@[20,26), SEMICOLON@[26,27), RBRACE@[28,29), EOF@[29,29)`.
- With BOM, expected tokens and spans = observed: `fn@[3,5), IDENT@[6,10), LPAREN@[10,11), RPAREN@[11,12), ARROW@[13,15), TYPE(unit)@[16,20), LBRACE@[21,22), return@[23,29), SEMICOLON@[29,30), RBRACE@[31,32), EOF@[32,32)`.
- Invalid UTF-8 expected tokens and spans = observed: `EOF@[30,30)` only. Expected diagnostic: SAEN-LEX-001 at `[3,4)`. Observed: SAEN-LEX-001 at `[3,4)`. **PASS**.

### CORE01-LEX-004 — SR-LEX-002

- Input variants: `fn main() -> unit {\nreturn;\n}`; the same text with CRLF bytes at both breaks; and `fn main() -> unit {\rreturn;\r}`. Escapes denote bytes.
- LF expected tokens and spans = observed: `fn@[0,2), IDENT@[3,7), LPAREN@[7,8), RPAREN@[8,9), ARROW@[10,12), TYPE(unit)@[13,17), LBRACE@[18,19), return@[20,26), SEMICOLON@[26,27), RBRACE@[28,29), EOF@[29,29)`.
- CRLF expected tokens and spans = observed: `fn@[0,2), IDENT@[3,7), LPAREN@[7,8), RPAREN@[8,9), ARROW@[10,12), TYPE(unit)@[13,17), LBRACE@[18,19), return@[21,27), SEMICOLON@[27,28), RBRACE@[30,31), EOF@[31,31)`.
- Bare-CR expected tokens and spans = observed: `fn@[0,2), IDENT@[3,7), LPAREN@[7,8), RPAREN@[8,9), ARROW@[10,12), TYPE(unit)@[13,17), LBRACE@[18,19), return@[20,26), SEMICOLON@[26,27), RBRACE@[28,29), EOF@[29,29)`.
- Expected diagnostics: none for LF/CRLF; two SAEN-LEX-004 spans `[19,20)` and `[27,28)` for bare CR. Observed diagnostics: exact match. **PASS**.

### CORE01-LEX-005 — SR-LEX-005

- Input: `fn main() -> unit { /* outer /* inner */ return; }`.
- Expected tokens and spans = observed: `fn@[0,2), IDENT@[3,7), LPAREN@[7,8), RPAREN@[8,9), ARROW@[10,12), TYPE(unit)@[13,17), LBRACE@[18,19), return@[41,47), SEMICOLON@[47,48), RBRACE@[49,50), EOF@[50,50)`. The first `*/` ends the comment.
- Expected diagnostics: none. Observed diagnostics: none. **PASS**.

### CORE01-LEX-006 — SR-LEX-006

- Input: `const count: i32 = 1_000; fn main() -> i32 { return count; }`.
- Expected tokens and spans = observed: `const@[0,5), IDENT@[6,11), COLON@[11,12), TYPE(i32)@[13,16), ASSIGN@[17,18), INT@[19,24), SEMICOLON@[24,25), fn@[26,28), IDENT@[29,33), LPAREN@[33,34), RPAREN@[34,35), ARROW@[36,38), TYPE(i32)@[39,42), LBRACE@[43,44), return@[45,51), IDENT@[52,57), SEMICOLON@[57,58), RBRACE@[59,60), EOF@[60,60)`.
- The integer's expected spelling is `1_000`; observed source slice is `1_000`. The lexer performs no machine-integer or semantic conversion.
- Expected diagnostics: none. Observed diagnostics: none. **PASS**.

### CORE01-LEX-007 — SR-LEX-006

- Input: `fn main() -> i32 { return 12__3; }`.
- Expected tokens and spans = observed: `fn@[0,2), IDENT@[3,7), LPAREN@[7,8), RPAREN@[8,9), ARROW@[10,12), TYPE(i32)@[13,16), LBRACE@[17,18), return@[19,25), SEMICOLON@[31,32), RBRACE@[33,34), EOF@[34,34)`. No integer token is emitted.
- Expected diagnostic: SAEN-LEX-002 over malformed spelling `[26,31)`. Observed: SAEN-LEX-002 over `[26,31)`, source slice `12__3`. **PASS**.

### CORE01-LEX-008 — SR-LEX-007 and SR-LEX-008

- Input: `fn main() -> bool { return true && false; } @`.
- Expected tokens and spans = observed: `fn@[0,2), IDENT@[3,7), LPAREN@[7,8), RPAREN@[8,9), ARROW@[10,12), TYPE(bool)@[13,17), LBRACE@[18,19), return@[20,26), BOOL(true)@[27,31), AND_AND@[32,34), BOOL(false)@[35,40), SEMICOLON@[40,41), RBRACE@[42,43), EOF@[45,45)`.
- Expected diagnostic: SAEN-LEX-001 at `@`, `[44,45)`. Observed: SAEN-LEX-001 at `[44,45)`; `&&` is one token. **PASS**.

## Quality assurance

Toolchain: rustc 1.100.1 (2026-11-25), Cargo 1.100.1 (2026-11-05), rustfmt 1.11.0-stable, Clippy 0.1.100, host/target `x86_64-pc-windows-msvc`. The target's local standard-library directory exists. Cargo was invoked directly from `.toolchains/rustup/toolchains/1.100.1-x86_64-pc-windows-msvc/bin`, with local `RUSTUP_HOME` and `CARGO_HOME`; all Cargo validation commands used `--offline`. No toolchain install or update was run.

| Command | Exit | Tests passed | Observed wall time | Warnings |
|---|---:|---:|---:|---:|
| `cargo check --workspace --all-targets --locked --offline` | 0 | — | 30,365 ms | 0 |
| `cargo test --workspace --all-targets --locked --offline` | 0 | 39 | 5,718 ms | 0 |
| `cargo test --workspace --all-targets --release --locked --offline` | 0 | 39 | 4,044 ms | 0 |
| `cargo fmt --all --check` | 0 | — | 169 ms | 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | — | 599 ms | 0 |
| `cargo build --workspace --release --locked --offline` | 0 | — | 106 ms | 0 |

Early development Clippy passes found two test-only style issues (`useless_format` and `byte_char_slices`). Both were corrected before the final command above; the final Clippy run passed with warnings denied. `cargo tree --workspace --locked --offline` lists only `saenvar-lexer v0.1.0`, with no external dependencies.

## Gate matrix

| Gate | Result | Evidence |
|---|---|---|
| G01 | PASS | Requested Phase 0.1–0.5 reports, recommendation, plan, specifications, registry, cases, matrix, traceability, ADRs, and `AGENTS.md` were inspected before implementation. Baseline hash inventory recorded. |
| G02 | PASS | Owner scope and clarifications recorded; only eight lexical rules approved. |
| G03 | PASS | Existing isolated Rust/Cargo versions and Windows target verified before use. |
| G04 | PASS | Minimal root workspace and `saenvar-lexer` package compile and test. |
| G05 | PASS | Cargo tree contains no external dependencies; no LLVM/backend imports. |
| G06 | PASS | Byte-owning source manager with in-memory and reader interfaces implemented. |
| G07 | PASS | Strict UTF-8, BOM bytes, invalid-byte reporting, and one-BOM scanning tested. |
| G08 | PASS | Checked half-open byte spans, empty/EOF spans, bounds, source identity, and checked text slicing tested. |
| G09 | PASS | Scalar columns, BOM, multibyte comments, LF, CRLF, bare CR, empty files, and EOF after line breaks tested. |
| G10 | PASS | Structured token kinds, payload classification, source spans, and EOF represented. |
| G11 | PASS | ASCII identifiers, exact keywords, casing, and unreserved names tested. |
| G12 | PASS | Whitespace, line/block comments, first closer, and unterminated comments tested. |
| G13 | PASS | Integer separators and malformed runs tested without fixed-width conversion. |
| G14 | PASS | All fixed paired operators use longest match. |
| G15 | PASS | Invalid characters and bare CR diagnose and recover; malformed units do not emit misleading tokens. |
| G16 | PASS | Complete scans emit exactly one final EOF; incomplete resource failures are distinguishable. |
| G17 | PASS | SAEN-LEX-001 through SAEN-LEX-004 are stable structured codes with spans and rule IDs. |
| G18 | PASS | CORE01-LEX-001 through CORE01-LEX-008 pass with exact tokens, spans, and diagnostics. |
| G19 | PASS | The remaining 36 matrix cases remain `NOT_RUN`. |
| G20 | PASS | Bounded large identifiers, huge digit strings, long comments, invalid-character floods, token ceilings, line ceilings, and five-second test timeouts pass. |
| G21 | PASS | `unsafe_code = "forbid"` in workspace lints and `#![forbid(unsafe_code)]` in crate; no unsafe block or function exists. |
| G22 | PASS | Required workspace check and release build commands exit 0. |
| G23 | PASS | Debug and release test commands each pass all 39 tests. |
| G24 | PASS | Formatter and Clippy with `-D warnings` exit 0. |
| G25 | PASS | 47 Phase 0.5 experiment files and all 60 artifact-manifest entries retain matching hashes; `.qodo`, toolchain, and evidence remain present. |
| G26 | PASS | Each approved rule maps to an official case and additional tests in the architecture and traceability documents. |
| G27 | PASS | No parser, AST, semantic analysis, IR, driver, or code-generation source was added. |
| G28 | PASS | Approval scope, spec statuses, eight matrix rows, remaining statuses, ADR-0002, and release notes reflect the bounded scope. |

## Relevant SHA-256 values

All 195 pre-phase baseline hashes are in [`PHASE_1_0_BASELINE_INVENTORY.csv`](PHASE_1_0_BASELINE_INVENTORY.csv). Key final implementation hashes are:

| Path | SHA-256 |
|---|---|
| `Cargo.toml` | `8a3081c0b2d13abea3ea8d55b12905d2416a43fafec1474b6536ef810826c8a8` |
| `Cargo.lock` | `bc8bfabb7c66df8142ef3729c8c4c11cb72f20aa3eb49459f02c6c614647f577` |
| `rust-toolchain.toml` | `998bbd1dfdddf103dbccac8d0d02671509fc4c87cc89d5ce1312aa93c7446a83` |
| `compiler/frontend/lexer/src/lib.rs` | `cb428fc48ec7c5a41105ba1747aaa2bba83cbb511997c5be9140fa73c42f4fb5` |
| `compiler/frontend/lexer/src/source.rs` | `45a90134de15b710d2aaa74f5e3a70650ed0aef50f9438dbf2df5e197a9fe18b` |
| `compiler/frontend/lexer/src/span.rs` | `a795cf260bf45570ece69440ef37fde7f23c6f1ba2f6ef52b942e686d05049e1` |
| `compiler/frontend/lexer/src/line_map.rs` | `207deb294ba285c856444bc289d8648df65d28c8686a941dbb6018a6d52d3314` |
| `compiler/frontend/lexer/src/token.rs` | `d37cc0d4f64886a3af02ae08914af3c5a8dc2154fc6d65fa224501eee045e056` |
| `compiler/frontend/lexer/src/keywords.rs` | `be7b2935c28eebb3d682f70255df8036f0c57660243d9a0155c66a108d19f7b3` |
| `compiler/frontend/lexer/src/diagnostic.rs` | `07bc823df151afeae8c2c17640fb8e14b429500849ad10a20339d27e982abc2e` |
| `compiler/frontend/lexer/src/lexer.rs` | `11bce7f70a985d2d894e4546002246d19b0b6b536eda161b61433f23e85c0709` |
| `compiler/frontend/lexer/tests/conformance_tests.rs` | `a63966baf0c86b7737a3b945608c7d6b9f7f55dd375210c07cfdbde7a222db57` |
| `tests/conformance/CORE_0_1_MATRIX.csv` | `a56cfef3629b57dac228d7e326114cadb5a72335e3dadc8df8c0555255b23394` |

The Phase 0.5 artifact manifest has 60 entries and no missing or changed files. No Phase 0.5 executable was rebuilt as part of this phase.

## Files changed and added

### Existing files updated

- `README.md`, `ROADMAP.md`, `CHANGELOG.md`
- `docs/decisions/ADR-0002.md`, `docs/decisions/README.md`
- `docs/design/TRACEABILITY_MATRIX.md`
- `docs/architecture/OVERVIEW.md`
- `docs/architecture/IMPLEMENTATION_LANGUAGE_EVALUATION.md`
- `docs/decisions/PHASE_0_5_TECHNOLOGY_RECOMMENDATION.md`
- `docs/decisions/README.md`
- `specification/CORE_0_1.md`, `specification/RULE_REGISTRY.md`, `specification/DIAGNOSTICS.md`
- `specification/README.md`
- `specification/grammar/LEXICAL_GRAMMAR.md`, `specification/grammar/SOURCE_MODEL.md`, `specification/grammar/TOKEN_REFERENCE.md`
- `tests/conformance/CORE_0_1_CASES.md`, `tests/conformance/CORE_0_1_MATRIX.csv`

### New files

- Workspace: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`.
- Crate: `compiler/frontend/lexer/Cargo.toml`, `README.md`, eight source modules, and seven integration test files.
- Approval and architecture: `docs/decisions/PHASE_1_0_OWNER_APPROVAL_SCOPE.md`, `docs/architecture/LEXER_ARCHITECTURE.md`, `docs/architecture/SOURCE_AND_SPAN_MODEL.md`.
- Evidence: this report and `docs/reports/PHASE_1_0_BASELINE_INVENTORY.csv`.

## Limitations and risks

- The specification remains only partially approved. Tokenizing a parser case does not validate its syntax; parser and semantic cases remain unrun.
- The lexer has no diagnostic renderer, CLI, incremental mode, multi-file manager, parser, or compiler driver.
- Source, token, diagnostic, and line-map limits are fixed initial policy. They are not language semantics and may need separate review for future workloads.
- Invalid UTF-8 has a byte-accurate primary span, but scalar coordinates cannot be derived through invalid bytes.
- The process allocator can abort on global out-of-memory conditions. The implementation does not claim absolute safety or formal complexity guarantees.
- Validation used the existing Windows MSVC-host toolchain only. No Linux or alternate target build was run.
- The five Phase 0.5/Phase 0.3 technology ADRs and all RFCs outside ADR-0002 remain proposed/draft.

## Recommendations

For Phase 1.1, prepare a parser proposal with explicit token-to-grammar coverage, malformed-input recovery, parser diagnostics, and tests, then obtain separate approval before implementation. Keep SR-SYN and all semantic rules proposed until reviewed.

For version control, recommend one local checkpoint commit on the existing `master` branch after owner review of this report and the untracked-file list. No commit, push, remote, or branch change was made. Await separate authorization before creating the checkpoint.
