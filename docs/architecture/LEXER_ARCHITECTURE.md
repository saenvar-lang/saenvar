# Lexer Architecture

**Status: Implemented for the approved Phase 1.0 lexical subset.** This document describes observable behavior in `compiler/frontend/lexer`; it does not describe a parser or a complete compiler.

## Crate boundary

The official workspace currently contains one library crate, `saenvar-lexer`. It uses Rust's standard library only and has no LLVM, backend, parser, AST, semantic-analysis, or driver dependency. The root workspace forbids unsafe Rust through its lint configuration, and the crate repeats `#![forbid(unsafe_code)]`.

The module direction is:

```text
source ───────> span
line_map
keywords ─────> token
lexer ────────> source, span, token, keywords, diagnostic
```

`Source` owns one immutable byte buffer and source identity. `Span` stores a source identity plus a half-open byte interval. Tokens keep only kind and span; consumers retrieve spelling through checked source slicing. Diagnostics store stable codes, severity, message, primary span, optional secondary locations, and related rule ID. Text rendering is not part of the diagnostic data type.

## Scan order and behavior

`tokenize(&Source)` first checks strict UTF-8. For invalid bytes it returns one `SAEN-LEX-001` error at the first invalid byte, does not scan any token, and returns a zero-width EOF marker when output allocation succeeds. Valid input is scanned left to right with an explicit byte cursor.

The scanner:

1. Skips only space, tab, LF, CRLF, and comments.
2. Treats one initial UTF-8 BOM as ignored input. Its bytes remain in the source and every later byte offset remains absolute.
3. Recognizes ASCII identifiers and the exact case-sensitive Core 0.1 reserved spellings. `main` and `as` are ordinary identifiers.
4. Recognizes boolean literals and fundamental type tokens separately from ordinary keywords.
5. Validates decimal integer spelling without converting it to a machine integer. A sign remains a separate token. Leading zeroes, invalid separators, and identifier suffixes cause `SAEN-LEX-002` over the complete malformed numeric run.
6. Checks comment openers before treating `/` as an operator, closes a block comment at its first `*/`, and does not nest block comments.
7. Uses longest match for `->`, `==`, `!=`, `<=`, `>=`, `&&`, and `||`.
8. Reports invalid source characters and bare CR, advances past each recoverable error, and continues to later tokens.

An offending invalid character or malformed integer does not produce a token. An unterminated block comment produces one diagnostic whose span includes the opener through EOF. Comments separate neighboring tokens and never join their text.

Every complete scan ends with exactly one EOF token at `[source length, source length)`. A resource or internal invariant failure leaves `LexOutput::failure` set and may leave the token list without EOF; callers can distinguish incomplete output with `is_complete()`.

## Public API

```rust
use saenvar_lexer::{Source, SourceError, tokenize};

fn inspect_example() -> Result<(), SourceError> {
    let source = Source::from_bytes("example.saen", b"fn main() -> unit {}".to_vec())?;
    let result = tokenize(&source);
    assert!(!result.has_errors());
    Ok(())
}
```

`Source::from_bytes`, `Source::from_reader`, and `Source::from_file` return source/resource or read failures separately from lexical diagnostics. `Source::text` never substitutes invalid bytes. `Source::slice` validates the source identity, bounds, UTF-8 validity, and scalar boundaries. Tokens do not own copies of identifier or integer spelling.

The public result exposes token and diagnostic vectors and an optional typed fatal failure. There is no text formatter, parser-facing tree, CLI contract, or compilation driver in this phase.

## Resource behavior

The limits are 16 MiB per source, 1,000,000 output tokens including EOF, 10,000 recoverable diagnostics, 1,000,000 line-map entries, and 1,100,000 sparse column checkpoints. Each scanner step consumes one ASCII byte, an operator pair, a comment delimiter, or one validated Unicode scalar. Long integers remain source slices. Token, diagnostic, line-start, and checkpoint vectors use fallible reserve calls.

The implementation avoids recursive scanning and unbounded diagnostic output. Sparse line-map checkpoints bound scalar counting per location query to roughly one checkpoint interval, plus binary search over checkpoints. These choices are operational bounds, not a formal complexity proof or a guarantee against process-wide allocator failure. The source name and short diagnostic messages use ordinary Rust strings; Rust's process allocator may abort on global out-of-memory conditions.

## Known limitations

- The crate implements lexical recognition only. It does not reject token sequences that require a parser.
- It does not infer integer values, check typed overflow, or perform semantic conversions.
- It has no diagnostic renderer, source cache, multi-file manager, CLI, or incremental scanner.
- Line-map locations for an invalid UTF-8 suffix are only derivable up to the first invalid byte; source spans remain byte-addressed.
- The initial source and output limits are fixed constants rather than configurable policy.

## Rule-to-test map

| Approved rules | Primary coverage |
|---|---|
| SR-LEX-001 | `source_tests.rs`, CORE01-LEX-003 |
| SR-LEX-002 | `line_map_tests.rs`, CORE01-LEX-004 |
| SR-LEX-003 and SR-LEX-004 | `lexer_tests.rs`, CORE01-LEX-001, CORE01-LEX-002 |
| SR-LEX-005 | `lexer_tests.rs`, CORE01-LEX-005 |
| SR-LEX-006 | `lexer_tests.rs`, CORE01-LEX-006, CORE01-LEX-007 |
| SR-LEX-007 and SR-LEX-008 | `lexer_tests.rs`, CORE01-LEX-008 |
| Cross-cutting source/span/diagnostic/resource behavior | `source_tests.rs`, `span_tests.rs`, `line_map_tests.rs`, `diagnostic_tests.rs`, `resource_tests.rs` |
