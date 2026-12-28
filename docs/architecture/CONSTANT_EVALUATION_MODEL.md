# Phase 1.3 — Constant Evaluation Model

**Scope:** the compile-time subset of SR-TYPE-008. Arithmetic operations used here do not approve SR-EXEC-001 through SR-EXEC-007 as runtime semantics.

## Eligibility

A top-level constant has an explicit primitive type. Its initializer can contain integer, boolean, and unit literals; earlier top-level constants; parenthesized groups; unary operators; arithmetic; integer comparisons; same-type equality; and boolean operators. Calls, function/local values, and any other form are rejected with SAEN-TYP-008.

The existing semantic analyzer defers direct calls in constant initializers. The type checker accepts only that exact deferred reason after validating all source and resolution records, then rejects each call as non-constant. Other incomplete semantic states block the type phase.

## Two distinct passes

1. Static checking visits every operand and validates all types, including a right operand that constant boolean evaluation may skip.
2. Evaluation walks typed expressions with an explicit worklist. `&&` skips the right side when the left side is false; `||` skips it when the left side is true.

Constants are evaluated in source order. A resolved constant reference reads a value already stored for that earlier `SymbolId`; later constants are not available. Results are stored only after the value type matches the declaration.

## Values and checked arithmetic

Values are typed integers, booleans, or unit. Signed values use an `i128` mathematical carrier and unsigned values use `u128`; the declared `IntegerDomain` remains authoritative. These carriers are implementation details and do not define source-language layout.

Addition, subtraction, multiplication, division, remainder, and signed negation use checked host operations followed by a type-domain check. Division or remainder by zero, signed-minimum divided or remaindered by `-1`, negation outside the signed domain, and any result outside the declared domain produce SAEN-TYP-008. No wrapping, truncation, saturation, or debug/release-dependent result is accepted.

Division follows truncation toward zero. Signed remainder retains the dividend's sign. These rules are applied only while evaluating constants. No runtime failure mechanism is defined here.

## Work and memory bounds

One total budget of 1,000,000 evaluator work items is shared across all constants in one type-check run. The evaluator stores values only for expression IDs visited by that initializer, rather than allocating a source-sized value array for every constant. Its traversal is iterative and short-circuit-aware. A budget exhaustion becomes `TypeCheckFailure::ConstantStepLimit`; checked arithmetic or eligibility failure becomes a source diagnostic.

## Examples

```saenvar
const BASE: i32 = 20;
const TOTAL: i32 = BASE + 22;
const SAFE: bool = false && (1 / 0 == 0);
```

`TOTAL` evaluates to typed `i32` value 42. `SAFE` is statically type-checked on both sides, then evaluates to false without evaluating the division. A call such as `const X: i32 = value();` is rejected as non-constant.
