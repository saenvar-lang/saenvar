# Saenvar Core 0.1 Control Flow

**Status: PARTIALLY APPROVED for SR-FN-002 only.** Phase 1.2 resolves `break` and `continue` to the nearest enclosing `while` and diagnoses transfers outside loops. Conditions, execution order, return completeness, and reachability remain proposed.

## Blocks and sequencing

Statements in a block execute in source order. A declaration, assignment, call statement, or transfer of control ends with `;`. Braced blocks do not end with a semicolon. A nested block executes in place and creates a lexical scope.

## Conditional statement

`if condition { then_block }` evaluates `condition` once. It must have type `bool`. If true, only the then block executes. With `else { else_block }`, only the selected block executes. `else if` is not a separate syntactic form; it can be written as a nested `if` inside an `else` block. `if` is a statement and does not produce a value.

## While loop

`while condition { body }` evaluates the condition before each iteration. A false result exits; a true result executes the body and then returns to condition evaluation. The condition must be `bool`. No minimum or maximum iteration count is implied. The compiler does not prove termination for `while true` in Core 0.1.

## Loop transfers

`break;` exits the innermost enclosing `while`. `continue;` skips the remaining statements in the innermost body and evaluates that loop's condition again. Both are semantic errors outside a loop. In nested loops they do not affect an outer loop.

## Return and reachability

`return` exits the current function. A non-unit function must return a matching value on every path. A `unit` function may fall through. Statements after an unconditional return, break, or continue are unreachable, still syntax/type checked, and receive a warning candidate. Unreachable code never executes.

For return completeness, a block is complete when a return statement is reached, or an `if` with an `else` has both branches complete. A loop is not considered complete, regardless of its condition, because Core 0.1 does not establish that it cannot exit.
