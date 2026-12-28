# Saenvar Core 0.1 Primitive Types

**Status: DRAFT.** Type names and domains below are proposed language semantics, not approved physical layouts or ABI guarantees.

## Integer domains

| Type | Abstract value domain | Width dependence | Candidate representation statement |
|---|---|---|---|
| `i8` | Integers from -2^7 through 2^7 - 1 | Fixed 8 value bits | Exactly 8-bit signed two's-complement value representation when stored. |
| `i16` | Integers from -2^15 through 2^15 - 1 | Fixed 16 value bits | Exactly 16-bit signed two's-complement value representation when stored. |
| `i32` | Integers from -2^31 through 2^31 - 1 | Fixed 32 value bits | Exactly 32-bit signed two's-complement value representation when stored. |
| `i64` | Integers from -2^63 through 2^63 - 1 | Fixed 64 value bits | Exactly 64-bit signed two's-complement value representation when stored. |
| `u8` | Integers from 0 through 2^8 - 1 | Fixed 8 value bits | Exactly 8-bit unsigned value representation when stored. |
| `u16` | Integers from 0 through 2^16 - 1 | Fixed 16 value bits | Exactly 16-bit unsigned value representation when stored. |
| `u32` | Integers from 0 through 2^32 - 1 | Fixed 32 value bits | Exactly 32-bit unsigned value representation when stored. |
| `u64` | Integers from 0 through 2^64 - 1 | Fixed 64 value bits | Exactly 64-bit unsigned value representation when stored. |
| `isize` | Signed domain for the selected target's address integer width `P`: -2^(P-1) through 2^(P-1)-1 | `P` is defined by target specification | Same candidate signed representation as an `iP` value; no portable width is promised. |
| `usize` | Unsigned domain for target width `P`: 0 through 2^P - 1 | `P` is defined by target specification | Same candidate unsigned representation as a `uP` value; no portable width is promised. |

The fixed-width ranges are value semantics. A target must provide an exact-width representation for each type it claims to support. Alignment, register passing, stack placement, aggregate layout, and foreign ABI mapping are target-specific and outside Core 0.1. A target without a defined `isize`/`usize` width must reject programs requiring those types before code generation.

## Boolean and unit

| Type | Abstract domain | Operations and limits |
|---|---|---|
| `bool` | Exactly `false` and `true` | `!`, `&&`, `||`, `==`, and `!=`. No integer conversion or truthiness conversion. Physical storage representation is target/compiler-defined and is not an FFI contract. |
| `unit` | Exactly one value, written `()` | Function result and value type; equality of two unit values is true and inequality is false. It has no arithmetic or ordering operations. No nonzero physical size or ABI layout is promised. |

## Literal interpretation

Integer literal tokens denote non-negative mathematical integers without an inherent primitive type. A leading `-` is a unary operator, not part of the token. The typing and range rules are in [TYPE_RULES.md](TYPE_RULES.md) and [INTEGER_SEMANTICS.md](../execution-model/INTEGER_SEMANTICS.md). Boolean literals are `true` and `false`; the unit literal is `()`.

## Physical representation boundary

An abstract value domain says which values and operations a program can observe. Physical layout says how an implementation stores/passes those values on a particular target. Core 0.1 proposes exact bit width for fixed integer types and target-defined widths for `isize`/`usize`, but does not define a C ABI, field layout, bool byte encoding, register convention, or executable calling convention.
