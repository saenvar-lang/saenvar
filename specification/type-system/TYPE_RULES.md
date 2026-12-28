# Saenvar Core 0.1 Type Rules

**Status: DRAFT.** These candidate rules are static-checking proposals. Implementations must reject invalid programs before native emission; no compiler currently does so.

## Type environments

Each function body is checked against a symbol environment containing all function signatures, top-level constants, parameters, and visible local bindings. Primitive type identity is exact; equal width does not make signed and unsigned types interchangeable. Function calls resolve only to named function declarations. Overloads and function values do not exist in Core 0.1.

## Bindings, calls, and operators

- An initialized `let` binding is immutable; an initialized `var` binding is mutable. An annotation, when present, must exactly match the initializer type except that an untyped integer literal may be contextually typed as described below.
- Parameters, assignments, and return expressions must match the declared type exactly. There is no implicit numeric widening, narrowing, signed/unsigned conversion, bool conversion, or unit conversion.
- A function call must resolve to a declared function, have exactly the declared number of arguments, and type-check each argument against its parameter type.
- Arithmetic operands must have one identical integer type. Unary `-` accepts signed integer types only; `!` accepts `bool` only.
- Ordering operators accept two values of the same integer type and return `bool`. Equality accepts two values of the same primitive type (`bool`, `unit`, or one integer type) and returns `bool`.
- `if` and `while` conditions must have type `bool`; there is no implicit truthiness.
- Assignment requires a visible mutable local binding and an expression of exactly its type. Constants, parameters, and `let` bindings cannot be assigned.
- `return expression` must match the function result type. `return;` is equivalent to `return ();` and is permitted only for a `unit` result.

## Contextual integer typing

An untyped integer literal receives an expected integer type from a binding annotation, constant annotation, function parameter, or function result context. It is accepted if its mathematical value is in range for that type; otherwise the compiler reports a type/range error. When no expected type is available, a non-negative literal defaults to `i32` if it fits; otherwise it is rejected and requires a future explicit conversion or wider-type mechanism, neither of which is in Core 0.1.

For a unary-minus expression whose operand, after removing any number of enclosing parentheses, is an integer literal, the signed mathematical value is formed before range checking in a signed expected type. Thus `let minimum: i8 = -128;` and `let minimum: i8 = -(128);` are equivalent and representable. Without context the result defaults to `i32` if it fits. This special literal rule does not apply through an arbitrary expression or a typed variable: negating a typed signed minimum is a checked runtime failure. A unary-minus expression in an unsigned expected type is a type error, including `-0`.

For a binary integer operation with an expected integer result type, that type is propagated to untyped integer-literal operands; already typed operands must match it exactly. Without an expected result type, typed operands must have the same type; an untyped literal may adopt the other operand's type if in range. If both operands are untyped literals, each defaults to `i32`. No rule converts an existing typed operand.

## Constants

A top-level constant has an explicit type. Its initializer must be a compile-time expression composed of literals, earlier top-level constants, parentheses, and Core 0.1 operators; calls and local/function values are not constant expressions. Evaluation uses the same operator and checked-overflow rules as runtime evaluation. A constant expression that fails a checked operation is rejected at compile time. Constants are immutable and available to function bodies.

## Return completeness and unreachable code

Every reachable path through a non-`unit` function must end in a value-returning `return`. An `if` without `else` is not exhaustive. An `if` with `else` is return-complete only when both branches are. A `while` is not assumed to terminate and cannot by itself establish return completeness. `break` and `continue` are valid only inside a `while` body.

Statements after an unconditional return, break, or continue are unreachable. They remain subject to syntax and type checking and receive a warning candidate rather than changing the preceding transfer of control. Repeatedly unreachable ranges may be grouped into one diagnostic; exact grouping and wording are diagnostics policy, not type semantics.

## Diagnostic mapping

Type mismatch, incompatible operator operands, invalid literal range, invalid return type, and invalid typed conversion contexts use stable `SAEN-TYP-*` diagnostic candidates. Duplicate/unknown names, invalid call targets/arity, immutable assignment, illegal loop jumps, and missing entry use `SAEN-SEM-*` candidates. The complete proposal is in [DIAGNOSTICS.md](../DIAGNOSTICS.md).
