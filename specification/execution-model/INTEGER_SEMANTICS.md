# Saenvar Core 0.1 Integer Semantics

**Document maturity: DRAFT — this document is not approved in full as an independent normative specification.** The rule statuses below refer to individually approved rules and their bounded scopes; they do not approve this document, an RFC, or an ADR as a whole.

## Approved rule scope

The rule registry records SR-TYPE-001 through SR-TYPE-003 and SR-TYPE-008 as `APPROVED` for their bounded Core 0.1 scope, and SR-EXEC-001 through SR-EXEC-007 as `APPROVED` for the bounded Phase 1.5 execution semantics. SR-SAFE-005 and SR-PROFILE-001 remain `PROPOSED`; CORE01-SAFE-004 and CORE01-PROFILE-001 remain `NOT_RUN`. The current implementation evidence is limited to the validated subset and target described below. The approved rules do not establish a portable ABI, arbitrary target support, a complete runtime, or a complete memory-safety model.

## Domains and exact types

The integer domains are listed in [PRIMITIVE_TYPES.md](../type-system/PRIMITIVE_TYPES.md). An operation on already typed integer values requires operands of the same exact integer type; signedness is part of type identity. `isize` and `usize` use explicit properties supplied for the selected target, not the host compiler's pointer width.

## Approved checked integer operations — SR-EXEC-001 through SR-EXEC-004

For the approved typed integer operations, compute the mathematical result. If it is in the result type's domain, return that value. If it is outside the domain, the operation produces the abstract outcome `ArithmeticFailure`; it does not produce an ordinary wrapped or saturated result.

| Operation | Normal result | Failure conditions | Rule |
|---|---|---|---|
| `a + b` | Mathematical sum | Result outside the operand type's domain. | SR-EXEC-001 |
| `a - b` | Mathematical difference | Result outside the operand type's domain; for unsigned operands this includes a negative result (underflow). | SR-EXEC-001 |
| `a * b` | Mathematical product | Result outside the operand type's domain. | SR-EXEC-001 |
| `-a` | Mathematical negation for a signed type | Result outside the signed domain, including negating its minimum value. Unsigned use is a type error. | SR-EXEC-001 |
| `a / b` | Quotient truncated toward zero | `b` is zero, or `a` is the signed minimum and `b` is `-1`. | SR-EXEC-002, SR-EXEC-003, SR-EXEC-004 |
| `a % b` | `a - (a / b) * b`; for signed operands the remainder has the dividend's sign or is zero | `b` is zero, or the corresponding quotient is unrepresentable (signed minimum `% -1`). | SR-EXEC-002, SR-EXEC-003, SR-EXEC-004 |

Examples: `-7 / 3` is `-2` and `-7 % 3` is `-1`; `7 / -3` is `-2` and `7 % -3` is `1`. The division identity applies where the quotient is representable and the divisor is nonzero.

## Compile-time and runtime outcomes

For constant initializers, SR-TYPE-008 permits only eligible compile-time expressions and rejects checked arithmetic failure at compile time. Out-of-range integer literals are handled by the approved type and contextual-literal rules. Such a compile-time rejection is not a runtime `ArithmeticFailure` test.

For a non-constant operation covered by SR-EXEC-001 through SR-EXEC-004, the abstract runtime outcome is `ArithmeticFailure`, not a normal value. SR-EXEC-005 requires left-to-right operand/argument evaluation; a failure prevents later operands and arguments from being evaluated. The current Core 0.1 subset has no source-level recovery construct: the failed computation propagates through callers and does not resume at a later source statement. This is the language-level failure outcome, not a claim that every target must use the same process status or reporting mechanism. `&&` and `||` short-circuit under SR-EXEC-006. Comparison and same-type primitive equality semantics are covered by SR-EXEC-007 and their operator documents rather than redefined here.

The Phase 1.5 private call contract distinguishes success from `ArithmeticFailure` and makes a non-unit result available only after success. This is a private backend/harness contract, not a public language ABI. Phase 1.6 approves one concrete process mapping for hosted `x86_64-pc-windows-msvc`: `i32` success preserves its raw 32-bit process status, `unit` success maps to zero, and arithmetic failure prints `SAENVAR: ArithmeticFailure` when stderr is available and exits with raw bits `0xE0000001`; an unknown private status uses a distinct diagnostic and `0xE0000002`. These target-specific details are not portable language semantics. Because a legal `i32` result can equal either bit pattern, the process code alone does not identify arithmetic failure.

## Target implementation boundary

The current native evidence is for hosted `x86_64-pc-windows-msvc`, with the selected LLVM/SDK toolchain and the bounded backend and startup contracts. The target contract is documented separately in [PROCESS_FAILURE_CONTRACT.md](../../docs/architecture/PROCESS_FAILURE_CONTRACT.md). No general rule is approved here for how a future target, freestanding environment, or runtime helper implements or reports failure. A proposed future-target qualification criterion is to document its concrete mechanism and show that it preserves any applicable approved abstract operation outcome. Before a future target is described as supported, its contract and evidence must be presented for review; this does not homologate a general portability rule.

The Phase 1.5 report records 66 source cases (eight official `CORE01-EXEC` cases and 58 targeted regressions), each run at O0 and O2 for 132 native executions; all eight official cases passed at both levels. Phase 1.5 used a private function-in-module native harness. Phase 1.6 separately validated a standalone executable/startup path for the initial hosted target. These are bounded implementation results, not evidence for two profiles or another target.

In the current LLVM backend, add/subtract/multiply/negation calculate in a widened representation and check the source domain before narrowing; division/remainder check zero and signed-minimum/`-1` before the LLVM division operation. The report records no `nsw`/`nuw` promises for potentially overflowing source-width operations. The approved source operation outcomes do not inherit C or LLVM undefined-overflow behavior. These details describe the implemented backend only; they do not settle future target mechanisms or configuration-level conformance obligations.

## Proposed cross-configuration questions — not approved

The following is an unresolved design question, not an additional approved rule: whether every future configuration that accepts a checked operation must preserve its specified abstract result/failure and evaluation behavior, and what “configuration” includes. The earlier draft's general statements about identical behavior across profiles and optimization settings, future target failure mechanisms, and reporting any target helper/runtime dependency are not approved cross-configuration or future-target rules; any such obligation requires separate review and an evidence plan. Leaving SR-SAFE-005 and SR-PROFILE-001 proposed does not suspend SR-EXEC-001 through SR-EXEC-007 within their approved scopes: build and optimization choices on the current validated target must preserve those outcomes and the specified evaluation order and short-circuit behavior. This does not establish a general portability rule or define the identity of future configurations.

The Phase 1.5/1.6 O0/O2 evidence compares backend optimization settings on the current target; O0/O2 are not language execution profiles and do not establish cross-profile conformance. Build settings must be evaluated against the approved operation semantics, but this document does not claim that the proposed profile/configuration invariant has been homologated.

No Core 0.1 wrapping operator is currently defined by the approved subset. This statement does not decide whether a future language revision may add an explicitly named operation.

## Evidence references

- [Rule registry](../RULE_REGISTRY.md), entries SR-TYPE-001–003, SR-TYPE-008, and SR-EXEC-001–007.
- [Expression semantics](EXPRESSIONS.md), left-to-right evaluation, stop-on-failure behavior, and absence of recovery or exception catching in Core 0.1.
- [Phase 1.5 owner approval scope](../../docs/decisions/PHASE_1_5_OWNER_APPROVAL_SCOPE.md), approved rule boundary and final gate.
- [Phase 1.5 native code generation report](../../docs/reports/PHASE_1_5_NATIVE_CODEGEN_REPORT.md), checked lowering, native matrix, harness boundary, and target limits.
- [Phase 1.6 owner approval scope](../../docs/decisions/PHASE_1_6_OWNER_APPROVAL_SCOPE.md), bounded hosted target-specific process mapping.
- [Phase 1.7 report](../../docs/reports/PHASE_1_7_REPORT.md), limited homologation of SR-SAFE-001 through SR-SAFE-004 and its stated safety-claim limits.
- [Process failure contract](../../docs/architecture/PROCESS_FAILURE_CONTRACT.md) and [arithmetic failure lowering](../../docs/architecture/ARITHMETIC_FAILURE_LOWERING.md), current concrete implementation contracts.
- [Core 0.1](../CORE_0_1.md), including its candidate “Proposed semantic shape”; that section's cross-configuration statement remains distinct from approved rule status.

## Explicitly not decided here

This document does not decide the meaning of “profile,” adopt A2, settle cross-target diagnostics or exit-code equivalence, create a wrapping mode, alter arithmetic, promote a rule/case, approve an RFC/ADR, or add implementation support.
