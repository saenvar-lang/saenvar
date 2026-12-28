# Phase 1.2 Semantic Architecture

**Status: IMPLEMENTED WITHIN THE PHASE 1.2 OWNER APPROVAL.** This document describes the `saenvar-sema` implementation for SR-SCOPE-001 through SR-SCOPE-003 and SR-FN-001 through SR-FN-002. It does not define type checking or later compiler stages.

## Position in the frontend

```text
Source + LexOutput + ParseOutput
              |
              v
     semantic input validation
              |
              v
  declaration and function collection
              |
              v
 lexical name and loop resolution
              |
              v
 SemanticOutput (side tables + diagnostics)
```

The `saenvar-sema` crate depends on the internal lexer, AST, and parser crates. It has no external dependencies and forbids unsafe Rust. It does not mutate or rewrite the syntax tree and does not produce HIR, MIR, IR, or executable artifacts.

## Input boundary

The public `analyze` function accepts a `Source`, its `LexOutput`, and its `ParseOutput`. Before semantic work, it verifies strict source validity, matching source IDs, complete lexer output, a final zero-width EOF token, valid and ordered token spans, absence of lexical and syntax errors or fatal failures, presence of a syntax tree, and consistency of the full AST.

AST validation checks every item, block, statement, and expression span against the source. An iterative walk checks arena indices, containment, error nodes, cycles, shared ownership, and orphan arena records. A lexical diagnostic blocks semantic success even if lexical recovery left tokens that the parser accepted. Lexer and parser diagnostics are retained separately in the semantic output.

## Analysis passes

1. Validate stage inputs and the complete syntax tree.
2. Create the module scope and process constants in source order. A constant initializer can resolve earlier constants; its own name is not visible yet. Constant values are not evaluated.
3. Collect all top-level function declarations into a separate function namespace before resolving any body. This permits forward calls, direct recursion, and mutual recursion.
4. Create a function scope for parameters and the outer function body. Walk nested blocks, conditional branches, and loop bodies with lexical child scopes.
5. Resolve each local initializer before introducing its binding into the current scope. Resolve value references through parent scopes and direct callees through the function namespace.
6. Record each `break` and `continue` against the nearest active `while`, or as `OutsideLoop` with SAEN-SEM-005.
7. Return explicit complete, error, incomplete, or failed status.

Top-level constants and functions use distinct case-sensitive namespaces. A constant and a function may share a spelling. Duplicate declarations in the same namespace and scope produce SAEN-SEM-001; lookup in the wrong namespace does not fall back to another namespace.

## Output and failure behavior

`SemanticOutput` is tied to one `SourceId` and contains symbol and scope tables, function records, reference resolutions, loop targets, upstream lexical/parser diagnostics, semantic diagnostics, and an optional typed fatal failure. Reference records distinguish `Resolved(SymbolId)`, `Unresolved`, and `Deferred(reason)`. A deferred reference prevents a complete-success status.

SAEN-SEM-001 points at the later declaration name and carries the earlier declaration name as a secondary location. SAEN-SEM-002 points at the unresolved name. SAEN-SEM-005 points at only the `break` or `continue` keyword.

Calls in constant initializers are recorded as deferred because whether calls are permitted in constant expressions depends on unapproved SR-TYPE-008. No diagnostic or value evaluation is invented for that unresolved rule, and the output is `Incomplete` rather than successful.

## Resource bounds

The implementation caps the combined semantic record count and explicit AST worklist at 1,000,000 entries and semantic diagnostics at 10,000. It uses iterative traversal for statements and expressions, checked counters, fallible reservations, safe indexing, and safe Rust. These operational limits do not prove a formal complexity bound or immunity to process-wide allocation failure. See [the Phase 1.2 report](../reports/PHASE_1_2_SEMANTIC_ANALYSIS_REPORT.md) for evidence and limitations.
