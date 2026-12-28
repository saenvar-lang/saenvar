# Core IR Operation Contracts

**Scope:** structural contracts represented by Phase 1.4. This file does not approve SR-EXEC-001 through SR-EXEC-007 or SR-SAFE-005, and it does not define runtime behavior.

## Values and ordinary instructions

Every value has one exact primitive `TypeId`. Constants preserve their checked mathematical integer, boolean, or unit value. Loads, stores, boolean negation, comparisons, equality, and merge results verify their operand and result types. Stores retain whether a mutable slot is initialized or subsequently assigned.

## Checked operations

Integer addition, subtraction, multiplication, division, remainder, and signed negation use explicit checked-operation terminators. Each terminator names a normal-success successor and an abstract-failure successor. A success result is defined only in the success block. The failure block ends in `ArithmeticFailure`; no wrapped, truncated, saturated, or synthetic normal value is produced there.

Division/remainder by zero and the signed-minimum divided or remaindered by `-1` are obligations represented by the checked operation's failure edge. The IR does not select a trap, exception, process status, helper routine, or platform behavior.

## Calls and evaluation order

Call arguments are stored in left-to-right order. The lowerer emits argument-producing work in source order, then a call terminator with a success result path and an abstract failure path. The latter preserves the possibility that the callee produces `ArithmeticFailure`; it defines no recovery or ABI protocol.

## Short-circuit and control flow

`&&` branches to its right operand only when the left operand is true; `||` branches to its right operand only when the left operand is false. The other path creates the corresponding boolean constant. A typed `MergeValue` selects the value from the predecessor that reaches the merge.

`if`, `while`, `break`, `continue`, and returns become explicit CFG edges or terminators. These structures can be verified without executing them. No IR inspection test marks an EXEC, SAFE, or PROFILE conformance case as passed.
