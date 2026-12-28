# Saenvar Core 0.1 Source Model

**Status: PARTIALLY APPROVED for the source behavior used by SR-LEX-001 and SR-LEX-002 in Phase 1.0.** The remaining source-file and compilation-unit statements are not approved. The source bytes and spans retain the BOM's three byte offsets; for presentation, the first character after a leading BOM is column 1, as recorded in the [Phase 1.0 owner approval scope](../../docs/decisions/PHASE_1_0_OWNER_APPROVAL_SCOPE.md).

## Source files

The candidate suffix is `.saen`, matched case-insensitively by the host filesystem only when the compiler chooses input files; source-language identifiers remain case-sensitive. A Core 0.1 compilation unit is one source file. Import paths, package manifests, module search paths, and multi-file name resolution are outside this subset.

The compiler reads source as bytes and decodes strict UTF-8. A single leading UTF-8 BOM is accepted and ignored by tokenization. Invalid encoding produces one source diagnostic at the first invalid byte and prevents lexical analysis of that file. No newline normalization is applied to stored source bytes.

## Line endings and columns

LF and CRLF are both valid line endings. CRLF is one line break. A bare CR is invalid source. Line numbers and columns are one-based. Columns count Unicode scalar values, not bytes or visual display cells; a TAB advances by one column. A position after LF or CRLF is column 1 of the next line.

## Source positions and spans

Every source position has:

- A zero-based byte offset into the original UTF-8 byte sequence. A leading BOM is included in offsets.
- A one-based line number.
- A one-based scalar-count column.

A source span is half-open: `[start, end)`. The end position is the first position after the covered bytes. The EOF span has equal start and end at the byte length and corresponding final line/column. A token span excludes surrounding whitespace/comments. Invalid UTF-8 is located by byte offset even when a valid character column cannot be computed beyond it.

Diagnostics should store byte offsets as the stable range and derive line/column for display. A UI may render tabs at a visual tab stop, but that display choice does not change source columns or spans.

## Non-ASCII characters

Valid Unicode scalars may appear in comments and are preserved in source text. Outside comments, Core 0.1 accepts only the ASCII grammar characters and the explicitly listed whitespace. Unicode identifiers, string literals, character literals, normalization, bidirectional-control policy, and Unicode-version pinning are deferred. The chosen ASCII identifier subset and a future Unicode research reference are documented in [NAMING_CONVENTIONS.md](NAMING_CONVENTIONS.md).

## Evidence references

Strict UTF-8 decoding follows the encoding constraints described by [RFC 3629](https://www.rfc-editor.org/rfc/rfc3629). Unicode identifier design may later consult [Unicode Standard Annex #31](https://www.unicode.org/reports/tr31/), currently published as Unicode 18.0.0; Saenvar does not adopt that annex in Core 0.1. The edition and relevant profile would need to be pinned before any Unicode identifiers became normative.
