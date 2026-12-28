# Phase 1.1 Owner Approval Scope

**Decision: APPROVED for the bounded parser and AST work described here.** This record reflects the owner's Phase 1.1 authorization and does not approve any complete RFC or pending technology ADR.

## Baseline

- Official baseline commit: `48a06ca137c5aea51a8d378a3754bab4ddd8bfe1`.
- Branch: `master`.
- Baseline tree: 220 tracked files, clean working tree.
- Phase 1.0 lexer evidence: 39/39 tests and 8/8 lexical conformance cases passed.
- Integrity confirmed before Phase 1.1 work: commit object and tree verified, `git fsck --full --no-reflogs` passed, and all 60 Phase 0.5 artifact-manifest hashes and sizes matched.

## Approved rules

The owner approved the existing rule statements, subject to consistency review against the existing EBNF:

- SR-SYN-001 — compilation-unit structure and top-level declaration order.
- SR-SYN-002 — typed function declarations with explicit result types.
- SR-SYN-003 — statement and declaration terminators.
- SR-SYN-004 — brace-delimited function, control-flow, and nested blocks.
- SR-SYN-005 — initialized local `let` and `var` declarations with optional type annotation.
- SR-SYN-006 — `if`/optional `else` and `while` statement forms.
- SR-SYN-007 — `return`, `break`, and `continue` statement forms.
- SR-SYN-008 — expression precedence, associativity, and one relational/equality operator per level.

The review found no material grammar contradiction requiring a rule-statement change. No syntax production or operator meaning was added. A stale registry status sentence was corrected as documentation maintenance only.

The existing diagnostic identifiers `SAEN-PAR-001` and `SAEN-PAR-002` are used for missing grammar constructs and token sequences outside the grammar, respectively. No diagnostic identifier is added or repurposed.

## Statuses retained

- SR-LEX-001 through SR-LEX-008 remain approved with their Phase 1.0 wording and behavior unchanged.
- Exactly the eight SR-SYN rules listed above are approved for this bounded phase.
- The other 28 rules in the 44-rule registry remain `PROPOSED`.
- The eight syntax conformance cases may validate syntax only. Their references to proposed semantic or execution rules do not approve or validate those rules.
- No RFC is approved in full. ADR-0003 through ADR-0007 remain unchanged and proposed.

## Implementation boundary

Authorized: two standard-library-only Rust crates, `saenvar-ast` and `saenvar-parser`, integrated with the existing lexer; structured parser diagnostics using existing IDs; syntax recovery; source-backed spans; bounded resources; tests and documentation for the approved grammar.

Not authorized by this decision: name resolution, symbol tables, type checking or inference, semantic validation of loop transfers or `main`, constant evaluation, runtime or overflow semantics, IR, LLVM, code generation, CLI/driver, new external dependencies, parser rules outside SR-SYN-001 through SR-SYN-008, a Phase 1.2 implementation, or Git commit/push/remote creation.

## Implementation and verification record

The detailed architecture and acceptance criteria are in [`PHASE_1_1_IMPLEMENTATION_PLAN.md`](../architecture/PHASE_1_1_IMPLEMENTATION_PLAN.md). Results, remaining limitations, and the final acceptance matrix will be recorded in [`PHASE_1_1_PARSER_REPORT.md`](../reports/PHASE_1_1_PARSER_REPORT.md).
