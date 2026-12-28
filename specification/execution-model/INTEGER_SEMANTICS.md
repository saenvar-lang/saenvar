# Saenvar Core 0.1 Integer Semantics

**Status: DRAFT.** Checked arithmetic and the failure class below are proposed, not approved or implemented.

## Domains and exact types

The integer domains are listed in [PRIMITIVE_TYPES.md](../type-system/PRIMITIVE_TYPES.md). An operation requires operands of the same exact integer type. Signedness is part of type identity. `isize` and `usize` use the selected target's documented pointer/address integer width; they do not inherit a width from the host compiling the program.

## Checked arithmetic

For a typed operation, first compute the mathematical result. If it is in the result type's domain, return that value. If it is outside the domain, produce `ArithmeticFailure`. No integer operation wraps, saturates, or changes behavior according to debug/release configuration.

| Operation | Normal result | Failure conditions |
|---|---|---|
| `a + b` | Mathematical sum | Result outside the operand type's domain. |
| `a - b` | Mathematical difference | Result outside the operand type's domain; for unsigned operands this includes a negative result (underflow). |
| `a * b` | Mathematical product | Result outside the operand type's domain. |
| `-a` | Mathematical negation for a signed type | Result outside the signed domain, including negating its minimum value. Unsigned use is a type error. |
| `a / b` | Quotient truncated toward zero | `b` is zero, or `a` is the signed minimum and `b` is `-1`. |
| `a % b` | `a - (a / b) * b`; for signed operands the remainder has the dividend's sign or is zero | `b` is zero, or the corresponding quotient is unrepresentable (signed minimum `% -1`). |

For example, `-7 / 3` is `-2` and `-7 % 3` is `-1`; `7 / -3` is `-2` and `7 % -3` is `1`. The division identity holds where the quotient is representable and the divisor is nonzero.

## Compile-time and runtime failures

If a constant expression or a contextually typed literal is outside its type domain, compilation fails with a type/range diagnostic. If a non-constant operation fails while executing, it produces `ArithmeticFailure`: no normal value is produced, the current program terminates, and no later operand or statement executes. Core 0.1 has no recovery handler.

The target implementation may use a trap instruction or a non-returning compiler-support routine, but it must preserve the abstract failure and must not continue with a wrapped value. Any helper symbol or runtime dependency is reported for the target. Hosted process status, freestanding halt/trap mechanism, and failure reporting are target-defined and must be documented before that target is claimed. The failure rule itself is identical across profiles and optimization settings.

No operation in this proposal inherits C or LLVM undefined-overflow behavior. A future language revision may add explicitly named wrapping operations, but none exists in Core 0.1.
