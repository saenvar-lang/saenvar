# Saenvar Core 0.1 Expression Semantics

**Status: DRAFT.** These are candidate evaluation rules. They are not approved and have no implementation.

## Expression forms

Core 0.1 expressions are integer, boolean, and unit literals; visible local/parameter/constant names; direct named function calls; parenthesized expressions; unary `!` and `-`; arithmetic; integer comparisons; primitive equality; and boolean `&&`/`||`. Exact operator domains are in [OPERATORS.md](OPERATORS.md).

There are no assignment expressions, conditional expressions, closures, function values, field/index access, pointer operations, casts, bitwise operations, or overloaded operators. `if` and `while` are statements and produce no expression value.

## Evaluation order

Evaluation is left-to-right wherever an expression has multiple evaluated parts:

1. A binary operator evaluates its left operand. If it completes normally, it evaluates the right operand. It then applies the operator.
2. A direct function call evaluates arguments from first to last. Only after every argument completes does the callee begin.
3. `&&` evaluates its right operand only if the left operand is `true`.
4. `||` evaluates its right operand only if the left operand is `false`.
5. A `let`/`var` initializer is evaluated before the new binding becomes visible. An assignment evaluates the right-hand expression before storing the value.
6. `if` evaluates its condition once and executes exactly one selected branch, if any. `while` evaluates its condition before each iteration and executes the body only when the value is `true`.

If a subexpression produces `ArithmeticFailure`, evaluation terminates there. Later operands/arguments and later statements are not evaluated. No recovery or exception-catching facility is in Core 0.1.

## Values and typing

An expression has exactly one static type or is rejected. Conditions require `bool`; there is no integer truthiness. Integer literal contextual typing and exact same-type requirements are defined in [TYPE_RULES.md](../type-system/TYPE_RULES.md). Parentheses do not change a value's type or evaluation order.

The `unit` value is written `()`. It may be stored, passed to a `unit` parameter, returned as `()`, or returned with `return;`. Equality of two unit values is `true`; inequality is `false`.

## Observable behavior boundary

Core 0.1 has no I/O, external calls, shared memory, or global mutable state. Observable outcomes are a function result, the executable's `main` result under a target mapping, nontermination, or `ArithmeticFailure`. Later features may add effects only through separately specified operations and dependencies.
