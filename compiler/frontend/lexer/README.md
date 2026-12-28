# Saenvar Core 0.1 Lexer

This crate implements the owner-approved lexical subset SR-LEX-001 through SR-LEX-008. It provides strict UTF-8 source storage, byte spans, a scalar-column line map, tokenization, and structured lexical diagnostics. It has no parser, AST, semantic analysis, backend, or external crate dependencies.

## Public API

Create a `Source` from bytes or a reader, then call `tokenize(&source)`. The result contains tokens, diagnostics, and an optional resource failure. A complete result ends in exactly one `TokenKind::Eof`. Invalid UTF-8 produces one `SAEN-LEX-001` diagnostic and an EOF marker; no other tokens are produced for that source. Recoverable lexical errors omit the offending token, keep scanning, and preserve later valid tokens.

Token text is obtained through `Source::slice(token.span)`, so token values do not duplicate source text. Integer literals retain their original spelling in the source and are not converted to a Rust integer type.

## Limits

- Maximum accepted source size: 16 MiB.
- Maximum emitted tokens, including EOF: 1,000,000.
- Maximum recoverable lexical diagnostics: 10,000.
- Maximum line-map entries: 1,000,000.
- Maximum sparse column checkpoints: 1,100,000.

Exceeding a limit returns a typed resource error or an incomplete `LexOutput`; the crate does not add an unapproved diagnostic code. These limits bound common output allocations but are not a formal memory or time guarantee. Scanner work is linear in bytes consumed, with checked vector growth and no recursive scanning.

## Rules and validation

See [`docs/architecture/LEXER_ARCHITECTURE.md`](../../../docs/architecture/LEXER_ARCHITECTURE.md), [`docs/architecture/SOURCE_AND_SPAN_MODEL.md`](../../../docs/architecture/SOURCE_AND_SPAN_MODEL.md), and `docs/reports/PHASE_1_0_LEXER_REPORT.md` at the repository root for architecture and conformance evidence.
