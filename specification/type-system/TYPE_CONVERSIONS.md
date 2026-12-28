# Saenvar Core 0.1 Type Conversions

**Status: DRAFT.** Core 0.1 proposes no explicit conversion operator and no conversion between already typed values.

## Candidate conversion table

| Source | Destination | Core 0.1 status |
|---|---|---|
| Integer type `T` | The same exact integer type `T` | Identity only; no operation is required. |
| Integer type `T1` | Different integer type `T2` | Rejected, including safe widening and same-width signed/unsigned pairs. |
| `bool` | Integer type or the reverse | Rejected. |
| `unit` | Any other type or the reverse | Rejected. |
| Untyped integer literal | Expected integer type | Contextual typing if the mathematical value is in range; this is not a conversion from a typed value. |

There is no `as` operator, constructor-style cast, implicit promotion, wrapping cast, bit reinterpretation, or target-dependent cast in the candidate grammar. `isize`/`usize` do not implicitly convert to fixed-width integers even when the selected target widths match.

## Rationale and future alternatives

Rejecting conversions keeps the first type checker small and prevents a cast from hiding a range or signedness decision. It also limits interoperability and data-processing use; this is a deliberate Core 0.1 restriction, not a claim that future Saenvar should have no conversions.

Future proposals could consider checked explicit conversion, a separate wrapping conversion, or bit reinterpretation with target-specific constraints. Each would need exact source syntax, compile-time and runtime range behavior, diagnostics, cost/dependency rules, and conformance cases. No choice is made here.
