# Saenvar Core 0.1 Syntactic Grammar

**Status: PARTIALLY APPROVED.** The grammar productions corresponding to SR-SYN-001 through SR-SYN-008 are approved for Phase 1.1. [GRAMMAR.ebnf](GRAMMAR.ebnf) is the compact grammar source and must remain equivalent to this text. Semantic and execution interpretations remain outside this approval.

## Compilation unit

A Core 0.1 source file contains zero or more typed `const` declarations, followed by zero or more function definitions, then end-of-file. A constant cannot occur after the first function. There are no imports, module declarations, attributes, visibility markers, or function prototypes.

## Declarations and blocks

A function definition begins with `fn`, a name, a parenthesized comma-separated parameter list, an arrow, a return type, and a braced block. Every parameter has a name and type. Every function has an explicit result type, including `unit`.

Top-level constants use `const NAME: Type = expression;`. Local bindings use `let name[: Type] = expression;` or `var name[: Type] = expression;`. Both require an initializer. A binding annotation is optional only when the initializer has a statically inferable type. Assignment is a separate statement, `name = expression;`.

Blocks contain declarations, assignments, direct-call statements, returns, `if`, `while`, `break`, `continue`, and nested blocks. A call used as a statement ends with a semicolon. Other arbitrary expression statements are not allowed. Declarations and simple statements require semicolons; compound control statements and function definitions do not.

## Expressions

Expressions include integer, boolean, and unit literals; names; direct calls; parenthesized expressions; unary `!` and `-`; and the arithmetic, comparison, equality, and short-circuit boolean operators listed in [OPERATORS.md](../execution-model/OPERATORS.md). There are no assignment expressions, casts, function values, indexing operations, field access, or bitwise operations.

Precedence from highest to lowest is unary; multiplication/division/remainder; addition/subtraction; relational comparison; equality; logical AND; logical OR. Multiplicative and additive groups are left-associative. Each comparison/equality level permits at most one operator, so chained comparisons are rejected syntactically. AND and OR are left-associative. Parentheses override precedence.

## Control flow and returns

`if condition { ... }` may have an `else { ... }`. `else if` is represented by an `if` statement inside the `else` block, not a separate grammar form. `while condition { ... }` repeats while its boolean condition is true. `break;` and `continue;` target the innermost enclosing `while`; use outside a loop is a semantic error.

`return expression;` is valid only when the expression has the function's declared result type. `return;` is shorthand for returning the unit value and is valid only in a `unit` function. A non-unit function must return on every possible path. The checker does not prove that a loop terminates, even when its condition is a literal.

## Parse errors versus semantic errors

Missing delimiters, malformed lists, missing semicolons, and invalid declaration shape are parse errors. Duplicate declarations, unknown names, a call to a non-function, wrong argument count, invalid loop jumps, incompatible types, invalid entry signature, and missing returns are semantic/type errors. The stable diagnostic proposal is in [DIAGNOSTICS.md](../DIAGNOSTICS.md).

Examples must match both this explanation and the EBNF. Any discrepancy is a specification defect, not an invitation for an implementation to choose its preferred interpretation.
