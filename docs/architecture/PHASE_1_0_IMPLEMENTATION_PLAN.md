# Phase 1.0 implementation plan — official lexer preparation

**Status: PROPOSED; implementation is not authorized by this plan.** This plan concerns the future official lexer after the owner has approved the relevant language rules and technology ADRs.

## Preconditions

- Owner approval of the lexical portions of Core 0.1, grammar, source model, diagnostic conventions, and relevant ADRs/RFCs.
- Reconfirm Rust/toolchain/backend decisions; Phase 0.5 probes are evidence, not approval.
- Define the lexer rule registry subset and expected conformance fixtures. Official Core 0.1 cases remain NOT_RUN until an implementation is explicitly authorized and executed.

## Proposed Rust module boundaries

- `source`: immutable source file identity, UTF-8 bytes, and line-start index.
- `span`: half-open byte offsets tied to a source identity; checked construction and bounds.
- `diagnostic`: stable diagnostic code, severity, primary span, optional secondary spans, message and suggestion data.
- `token`: token kind, span, and payload for literals/identifiers without owning duplicate source text where practical.
- `lexer`: cursor/state machine over validated UTF-8 bytes, producing tokens and recoverable lexical diagnostics.
- `keywords`: explicit keyword lookup separate from identifier scanning.
- `line_map`: maps byte offsets to user-facing line and column according to a specified convention.
- `tests`: table-driven accepted/rejected inputs, span assertions, and diagnostic goldens.

Dependency direction: `lexer -> token, source, span, diagnostic, keywords`; `source -> span` only if the chosen representation requires it; lower-level token/span types must not depend on parser or compiler driver. Avoid cyclic imports.

## Source and span handling

- Read bytes first, validate UTF-8 explicitly, and report invalid byte ranges without lossy decoding.
- Keep canonical spans as byte offsets because they index the original UTF-8 buffer. Derive line/column only for presentation.
- Treat CRLF and LF according to the approved source model; test both, including EOF immediately after either line ending.
- Use checked arithmetic for offset growth and reject spans outside the source buffer.
- Preserve source identity across multiple files; a span is not just an unqualified pair of integers.

## Scanner work sequence

1. Source loading, UTF-8 errors, newline index and EOF span.
2. ASCII identifier start/continuation proposal and keyword recognition.
3. Whitespace and line/block comments, including termination and nesting decisions.
4. Integer and boolean literals, with malformed/range diagnostics as specified.
5. Delimiters and longest-match operators.
6. Stable token stream and end-of-file behavior.
7. Recovery strategy that emits diagnostics without inventing valid tokens after malformed input.

## Tests and diagnostics

Each approved lexical rule needs positive and negative fixtures. Assert token sequence, payload, exact byte spans, EOF behavior, and stable diagnostic identifiers. Golden tests should not make localized message wording normative unless the specification requires that. Fuzz/property testing is a later addition after the API and resource limits are defined. Do not implement parser, semantic analysis, code generation, runtime, or language syntax beyond the approved lexical subset.

## Acceptance criteria for a future authorized implementation

- Every approved lexical rule is covered by at least one positive and one relevant negative fixture.
- UTF-8 validity, CRLF/LF, EOF, comments, identifiers, keywords, numeric literals, delimiters and operator matching have deterministic specified behavior.
- Spans are valid half-open byte ranges and map to documented line/column results.
- Diagnostics use stable IDs and distinguish source errors from internal failures.
- Formatting, linting, unit/conformance tests, and resource-bound tests pass on the declared Windows target.
- Implementation remains isolated from parser and semantic modules through the stated dependency direction.
