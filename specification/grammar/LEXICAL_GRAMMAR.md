# Saenvar Core 0.1 Lexical Grammar

**Status: APPROVED only for SR-LEX-001 through SR-LEX-008 in Phase 1.0.** This approval does not approve grammar productions or rules outside that lexical subset. The token inventory is in [TOKEN_REFERENCE.md](TOKEN_REFERENCE.md), and the complete syntax is in [GRAMMAR.ebnf](GRAMMAR.ebnf).

## Character input

Decode source bytes as strict UTF-8. A single UTF-8 BOM is permitted only at byte offset zero and is ignored for tokenization. Invalid UTF-8 is one fatal lexical diagnostic at the first invalid byte; the lexer does not continue through undecodable bytes. Source spans still use offsets into the original byte sequence, including a leading BOM.

Identifiers are ASCII only in Core 0.1. Unicode scalar values are allowed in comments but do not form whitespace or identifiers. A non-ASCII scalar outside a comment is an invalid character. This restriction avoids Unicode normalization, confusable, and version-table questions in the first subset; it does not settle future Unicode identifier support.

## Whitespace and line endings

Whitespace is U+0020 SPACE and U+0009 TAB. LF (U+000A) and CRLF (U+000D U+000A) are line terminators. A bare CR is a lexical error. A CRLF sequence is one line break. Tabs count as one source column, not as a visual tab stop.

## Comments

- A line comment begins with `//` and ends immediately before LF, CRLF, or end-of-file.
- A block comment begins with `/*` and ends at the first following `*/`. Block comments do not nest.
- Comments are discarded as separators. They cannot join token fragments: `na/* comment */me` is two identifiers and is a syntax error where one identifier is required.
- An unterminated block comment is a lexical error spanning from its opening delimiter to end-of-file.

## Identifiers and keywords

An identifier starts with ASCII `A`–`Z`, `a`–`z`, or `_`; remaining characters are ASCII letters, digits, or `_`. The language is case-sensitive. An identifier exactly equal to a reserved keyword is emitted as that keyword token, never as an identifier.

Reserved words are: `fn`, `const`, `let`, `var`, `return`, `if`, `else`, `while`, `break`, `continue`, `true`, `false`, `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `isize`, `usize`, `bool`, and `unit`. `main` is not reserved.

## Integer literals

Core 0.1 supports decimal integer literals only. A literal is either `0`, or a nonzero decimal digit followed by zero or more decimal digits or underscore-plus-digit pairs. Underscores may therefore appear only between digits. Leading zeroes, doubled/trailing underscores, base prefixes, decimal points, exponent markers, and suffixes are not supported. A digit-starting sequence immediately followed by an identifier character is one malformed numeric token, not two valid adjacent tokens.

The sign is not part of the literal token. `-` is a unary operator. The semantic documents define contextual typing and the special range check for a negative literal in a signed context. Hexadecimal/binary notation and literal suffixes are deferred.

## Tokenization and invalid input

Use maximal munch for the fixed operator set, preferring two-character tokens `->`, `==`, `!=`, `<=`, `>=`, `&&`, and `||` over their one-character prefixes. A lone `&` or `|` is invalid; bitwise operators are outside Core 0.1. NUL and any character not covered by whitespace, comments, identifiers, literals, or punctuation/operators are invalid tokens. End-of-file is emitted once after the last token.

The lexical diagnostic ID proposal is in [DIAGNOSTICS.md](../DIAGNOSTICS.md). This document defines neither Unicode identifiers nor source normalization beyond strict UTF-8 decoding.
