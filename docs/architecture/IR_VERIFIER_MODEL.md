# Core IR Verifier Model

The verifier is callable independently as `saenvar_ir::verify(&module, &source)`. `lower` calls it before returning a module. The verifier does not trust the lowerer's internal construction path; tests also build or mutate modules directly.

## Structural checks

The verifier checks source identity/length, source-backed spans, unique function and constant symbols, function-local block/value/slot indexes, a valid entry block, complete terminators, valid targets, signatures, call arity, and return types. Instruction and terminator types are checked independently. Constants must have a matching primitive type and lie in the configured abstract domain. Pointer-sized primitives require an explicit width.

Every value ID must have one definition. Parameters are entry values; constants, slot loads, boolean operations, comparisons, and merge values are instruction definitions. Checked results must be introduced in the sole success successor of their operation or call. Failure successors must end in `ArithmeticFailure`. The representation has a terminator field separate from the instruction vector, so instructions cannot be appended after a terminator.

## Control-flow and availability

Edges are collected from terminators and checked against existing blocks and configured edge limits. The verifier walks the graph iteratively, rejects unreachable blocks, and computes immediate dominators with a bounded iterative algorithm. Dominator intervals then verify that each ordinary value definition is available at every use. Same-block definitions must precede their uses.

Mutable slots require one static initialization. The initialization block must dominate every load and assignment, and same-block initialization must occur first. Assignments require a mutable slot and an exactly matching value type. The verifier treats a loop-body declaration's one static initialization instruction as executing on each dynamic iteration; it does not treat the slot as persistent storage outside its lexical lifetime.

`MergeValue` has explicit incoming predecessor/value pairs. The incoming predecessors must match the block's CFG predecessor set, each pair must be unique, the value type must match the merge result, and each incoming value must be available at the corresponding predecessor terminator. This rejects a value defined on only one side of a join when the other edge supplies no value.

## Bounds and limits

The verifier caps blocks, values, slots, instructions, edges, retained errors, and transfer work. It uses iterative graph walks. Exceeding a limit produces a structured resource error. The implementation is tested on a 20,000-term expression; these controls are not a formal termination/complexity proof or an absolute guarantee against memory exhaustion.
