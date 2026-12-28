# Phase 1.3 — Static Control-Flow Model

**Scope:** structural return completeness under SR-TYPE-007 and unreachable-statement checking under SR-FN-003. This is not a control-flow graph, optimizer, or reachability proof for arbitrary conditions.

## Structural summaries

Each block receives two internal facts: whether every path returns and whether no path falls through the block. Summaries are computed with an explicit post-order worklist over the parser's block arena.

- `return` transfers control and counts as a structural return, even when its value separately has a type error.
- `break` and `continue` transfer out of the current block but do not satisfy function return completeness.
- A nested block inherits its child's summary.
- An `if` without `else` may fall through. An `if` with `else` transfers only if both branches transfer; it always returns only if both branches return.
- A `while` may exit regardless of its condition and never establishes function return completeness.

The first unconditional transfer in a block determines the block summary. Later statements do not change return completeness.

## Reachability diagnostics

Within each block, statements are visited in source order. Statements after `return`, `break`, `continue`, a transferring nested block, or an `if` whose two branches both transfer are marked `Unreachable` and receive SAEN-SEM-008 with warning severity. The statements remain in the AST and are still type-checked.

A `while` does not make statements after the loop unreachable. A break or continue makes only the remainder of its containing loop-body block unreachable. The semantic analyzer's loop-target side table is validated against the AST's nearest enclosing `while` before this phase proceeds.

## Limits

Block summaries and reachability use iterative worklists bounded by 1,000,000 entries. Diagnostics are bounded by 10,000. No constant value changes structural reachability; for example, `if true` without an `else` remains non-exhaustive for return analysis.
