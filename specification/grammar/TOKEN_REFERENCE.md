# Saenvar Core 0.1 Token Reference

**Status: PARTIALLY APPROVED for the lexical token categories used by SR-LEX-003 through SR-LEX-007 and the syntax needed by SR-SYN-001 through SR-SYN-008.** Token category definitions support parsing; candidate type and execution interpretations remain proposed.

## Reserved-word tokens

| Token spelling | Role in approved syntax |
|---|---|
| `fn`, `const`, `let`, `var` | Function, constant, immutable-binding, and mutable-binding declarations. |
| `return`, `if`, `else`, `while`, `break`, `continue` | Return and control-flow statements. |
| `true`, `false` | Boolean literals. |
| `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `isize`, `usize` | Integer type tokens. |
| `bool`, `unit` | Boolean and unit type tokens. |

`main` is an ordinary identifier. Identifier spelling and reserved-word behavior are defined in [LEXICAL_GRAMMAR.md](LEXICAL_GRAMMAR.md).

## Punctuation and operators

| Spelling | Token | Candidate syntactic role |
|---|---|---|
| `(` `)` | LPAREN, RPAREN | Parameters, arguments, grouping, unit literal. |
| `{` `}` | LBRACE, RBRACE | Function and control-flow blocks. |
| `:` `;` `,` | COLON, SEMICOLON, COMMA | Type annotations, statement/declaration termination, lists. |
| `->` | ARROW | Function result type. |
| `=` | ASSIGN | Binding initialization and assignment statement. |
| `+` `-` | PLUS, MINUS | Integer addition/subtraction and unary negation. |
| `*` `/` `%` | STAR, SLASH, PERCENT | Integer multiplication/division/remainder. |
| `<` `<=` `>` `>=` | LT, LE, GT, GE | Integer ordering comparison. |
| `==` `!=` | EQ_EQ, BANG_EQ | Same-type primitive equality/inequality. |
| `!` | BANG | Boolean negation. |
| `&&` `||` | AND_AND, OR_OR | Short-circuit boolean conjunction/disjunction. |
| `//` `/*` `*/` | Comment delimiters | Discarded separators; block comments do not nest. |
| `EOF` | EOF | Exactly one end-of-input marker after the last token. |

Token names in the middle column are explanatory labels, not mandatory compiler enum names. A lexer may preserve raw spelling and source span. A lone `&` or `|`, brackets, dot, and string/character delimiters are invalid characters in this subset. `+=` and `-=` are not compound tokens: their characters lex as the listed `+`/`-` and `=` tokens, after which the parser rejects an unsupported compound-assignment form. `as` is an ordinary identifier token, not a reserved word; it is syntactically valid wherever the grammar accepts an identifier.

## Literal and identifier token classes

`IDENTIFIER` follows the ASCII rule in the lexical grammar. `INTEGER_LITERAL` is unsigned decimal digits with the specified internal underscore rule; a minus is always a separate `MINUS` token. `BOOLEAN_LITERAL` consists of the reserved words `true` and `false`. `UNIT_LITERAL` is the adjacent token pair `(` `)` in expression position; it is not a single lexical token.

## Longest-match examples

| Source text | Candidate tokenization |
|---|---|
| `a<=b` | IDENTIFIER, LE, IDENTIFIER |
| `a->b` | IDENTIFIER, ARROW, IDENTIFIER |
| `x!=0` | IDENTIFIER, BANG_EQ, INTEGER_LITERAL |
| `a && b` | IDENTIFIER, AND_AND, IDENTIFIER |
| `a & b` | IDENTIFIER, invalid `&`, IDENTIFIER |
| `12_name` | One malformed numeric token; lexical diagnostic, not integer plus identifier. |

Comments and whitespace separate tokens but do not merge token fragments.
