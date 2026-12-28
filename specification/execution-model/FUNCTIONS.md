# Saenvar Core 0.1 Functions

**Status: PARTIALLY APPROVED.** SR-FN-001 is approved for signature collection and direct-call name resolution in Phase 1.2. Argument checking, return analysis, and the remaining function semantics stay proposed.

## Declarations

A function is declared at top level as `fn name(parameters) -> result_type { body }`. Parameter names are local bindings and every parameter has an explicit primitive type. Every function has an explicit result type, including `unit`. Empty parameter lists are written `()`.

Function names are unique in the compilation unit. There is no overloading, generic parameter, default argument, variadic argument, function pointer, closure, `extern` declaration, or separate prototype in Core 0.1. A function can be defined before or after its direct callers; the checker first collects all signatures. Direct recursion and mutual recursion are permitted.

## Calls

A call uses a visible function name and a parenthesized argument list. The number of arguments must match exactly. Each argument has the corresponding parameter type; an integer literal may take that expected type if in range. Already typed values are not converted. Arguments are evaluated left-to-right before control enters the callee.

Arguments are values. Core 0.1 has no references or aggregate parameters. A call returning `unit` may be a call statement ending in `;`, or a unit-valued expression in another type-correct position.

## Returns

`return expression;` returns one value matching the function result type. `return;` is equivalent to `return ();` and is valid only for a `unit` function. A `unit` function may reach its closing brace; that is an implicit unit return. A non-unit function must return a value on every possible path.

The checker recognizes a direct return and an exhaustive `if` whose two blocks are return-complete. It does not infer that `while` terminates, nor does it treat a loop as satisfying a non-unit return requirement. `break` and `continue` affect only the nearest loop.

## Recursion and resources

Recursive calls are semantically allowed. Core 0.1 defines no stack limit, tail-call guarantee, exception/unwind model, or recovery from target resource exhaustion. A target must document its execution constraints; a stack exhaustion event must not be misreported as a normal function result. The subset does not define foreign calls or a calling convention.
