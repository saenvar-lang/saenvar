# Saenvar Core 0.1 Operators

**Status: DRAFT.** Operator tokens and semantics are candidate rules. Integer failure details are in [INTEGER_SEMANTICS.md](INTEGER_SEMANTICS.md).

## Precedence and associativity

| Binding strength, high to low | Operators | Operand types | Result type | Associativity |
|---|---|---|---|---|
| 1 | unary `!` | `bool` | `bool` | Prefix, right-nested. |
| 1 | unary `-` | signed integer only | Same integer type | Prefix, right-nested. |
| 2 | `*` `/` `%` | Two operands of the same integer type | That integer type | Left-to-right. |
| 3 | `+` `-` | Two operands of the same integer type | That integer type | Left-to-right. |
| 4 | `<` `<=` `>` `>=` | Two operands of the same integer type | `bool` | At most one relational operator at this level; chaining is a parse error. |
| 5 | `==` `!=` | Two operands of one identical primitive type | `bool` | At most one equality operator at this level; chaining is a parse error. |
| 6 | `&&` | Two `bool` operands | `bool` | Left-to-right, short-circuit. |
| 7 | `||` | Two `bool` operands | `bool` | Left-to-right, short-circuit. |

Parentheses override precedence. Assignment is a statement, not an operator. No implicit conversions occur between typed operands.

## Operator details

- `+`, `-`, `*`, `/`, and `%` use the integer domain of their exact common operand type and are checked.
- Unary `-` is defined for signed types. Negating the minimum value is `ArithmeticFailure`; unsigned negation is a type error.
- Relational operators use the mathematical ordering for the operand type's domain. Mixed signed/unsigned operands are rejected.
- `==`/`!=` compare equal-typed integer values, booleans, or unit values. Unit equals unit and does not equal any other type.
- `!`, `&&`, and `||` have only boolean meaning. They do not operate on integers or unit values.
- There are no shifts, bitwise operators, compound assignments, increment/decrement operators, exponentiation, or user-defined operators in Core 0.1.

## Constant expressions

The same precedence and operator meanings apply at compile time. A constant expression whose checked arithmetic fails is rejected during compilation with a source diagnostic; it does not create a runtime failure path.
