# Source and Span Model

**Status: Implemented for Phase 1.0.** This model describes the lexer library's current source and location behavior.

## Source identity and bytes

Each `Source` receives a process-unique `SourceId` from an atomic monotonic counter. The source owns the bytes passed to `from_bytes` or read by `from_reader`/`from_file`. Bytes are not newline-normalized, transcoded lossily, or stripped of a BOM.

The accepted source size is at most 16 MiB. Reader operations are bounded and distinguish I/O failures, allocation failure, and a source that exceeds the byte limit. `Source::from_bytes` retains invalid UTF-8 bytes within the size limit so the lexer can report the first invalid byte. `Source::text` returns a UTF-8 error rather than a replacement string.

One leading UTF-8 BOM is permitted. The lexer starts scanning after its three bytes. Offsets always refer to the original buffer, so the first token in a BOM-prefixed file begins at byte 3. A BOM anywhere else is an unsupported source character.

## Spans

A `Span` is the half-open byte interval `[start, end)` associated with one `SourceId`. Construction checks `start <= end <= source length`. Empty spans are valid and the source's EOF span is `[length, length)`.

Span ranges are byte-oriented and may represent raw invalid-byte diagnostics. Operations that return text additionally validate source identity, source bounds, and UTF-8 scalar boundaries. A span from one source cannot be sliced from another source. No unsafe conversion is used.

## Lines and columns

`LineMap` indexes LF bytes and keeps sparse scalar-column checkpoints at no more than 256 byte intervals on a line. LF and CRLF each create one new line, with the next byte at column 1. A bare CR does not create a line; the lexer diagnoses it, and later same-line scalar columns include it. Columns are one-based Unicode-scalar counts. A tab is one scalar column and is not expanded to a visual tab stop.

The leading BOM is excluded from the presented column count. Thus byte offset 3 in a BOM-prefixed file is line 1, column 1, while the corresponding span still starts at byte 3. This Phase 1.0 convention was explicitly clarified by the owner.

An offset inside a multibyte scalar is not a valid textual location and returns `LineMapError::NotCharBoundary`. The source byte offset remains available for the diagnostic. For invalid UTF-8, a caller may map the valid prefix through `Utf8Issue::valid_up_to`; no scalar column is inferred through invalid bytes.

An EOF immediately after LF or CRLF maps to column 1 of the next line. Empty source maps EOF to line 1, column 1.

## Scope

This model does not define editor tab rendering, Unicode identifiers, source normalization, multi-file import resolution, incremental edits, or a user-facing diagnostic renderer. It does not claim that a valid source span proves a source program is syntactically or semantically valid.
