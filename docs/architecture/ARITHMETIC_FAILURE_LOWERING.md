# Arithmetic Failure Lowering

## Abstract result

Potentially failing integer operations produce either `Success(value)` or `ArithmeticFailure` in the Core IR. The LLVM adapter preserves those control-flow outcomes. It does not turn a failure into wrapping, saturation, an unspecified value, or a normal result.

## Checked add, subtract, multiply, and negation

For a source integer of width `N`, operands are sign-extended or zero-extended to `2N` bits, according to the source `TypeId`. The operation is calculated at that wider width. The backend compares the mathematical result with the source type's lower and upper domain bounds, then branches to success or failure before narrowing. No `nsw` or `nuw` promise is attached to a potentially overflowing source-width operation.

This construction covers fixed-width signed and unsigned types and the explicit 64-bit target-sized types without relying on host arithmetic.

## Division and remainder

The backend checks divisor zero first. For signed operations it also checks source minimum with divisor `-1`. A failing condition branches to `ArithmeticFailure` before LLVM `sdiv`/`srem` can execute. Other signed division truncates toward zero and signed remainder follows the specified dividend-sign rule. Unsigned operations use `udiv`/`urem` after the zero check.

If both operands are compile-time constants and failure is certain, lowering branches directly to the failure block and does not build a poison-producing division instruction. This is required to keep O0 and O2 behavior aligned.

## Evaluation order and boolean flow

Core IR order determines operand and argument evaluation. `&&` and `||` lower through branches; the RHS is reachable only on the required path. A failure from an earlier operand or nested call propagates before later work. LLVM is verified before optimization and after O2.

## Scope of evidence

The native O0/O2 matrix executes all eight authorized `CORE01-EXEC` cases and 58 additional targeted cases. It verifies values, statuses, non-exposure of results after failure, and the relevant ordering/short-circuit behavior. These results support SR-EXEC-001 through SR-EXEC-007. Phase 1.6 separately approves SR-EXEC-008 for executable entry validation and tests target-specific startup failure propagation. Phase 1.7 homologated SR-SAFE-001 through SR-SAFE-004 for the evaluated Core 0.1 subset and its recorded limits; this does not claim complete memory safety or constrain compiler-internal mechanisms. SR-SAFE-005 and SR-PROFILE-001 remain `PROPOSED`. See the [Phase 1.7 report](../reports/PHASE_1_7_REPORT.md).
