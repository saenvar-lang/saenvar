# Compiler Architecture Proposal

**Status: PARTIALLY IMPLEMENTED.** The overall architecture remains a proposal. The source manager, lexer, bounded syntax parser and AST, Phase 1.2 name-resolution/loop-context analyzer, and Phase 1.3 static type checker are implemented within their owner-approved scopes. Phase 1.4 adds a source-linked typed Core IR with CFG lowering and an independent verifier. Constant evaluation remains limited to the approved compile-time subset. No separate HIR, backend, runtime, or code generation is implemented.

## Conceptual pipeline

```text
Compiler Driver
  -> Source Manager
  -> Lexer
  -> Parser
  -> AST
  -> Semantic Analysis
  -> TypeCheckOutput
  -> Minimal Core IR (typed CFG)
  -> Optimization and Target Lowering
  -> Backend Interface
  -> Native Object Artifact
  -> External Linker
```

The first compiler need not create HIR, MIR, and LIR as three independent graphs. The proposal starts with syntax trees, a typed semantic form, and only the smallest verified control-flow representation needed by implemented language features. Separate target-level IR may be introduced when more than one target or a concrete lowering need justifies it.

## Components

| Component | Responsibility and input -> output | Invariants and permitted dependencies | Failure behavior | Future test strategy |
|---|---|---|---|---|
| Compiler Driver | Parse invocation and coordinate source, target, output, and linker requests -> compilation result. | Orchestration only; may depend on public stage interfaces, not private stage internals. | Stable diagnostic and nonzero result for invalid input/configuration; no partial success claim. | CLI golden tests, option conflict tests, end-to-end fixtures. |
| Source Manager | Read source identities and text -> immutable source buffers and spans. | Owns source identity/span mapping; depends only on filesystem abstraction and diagnostics foundation. | Report I/O, encoding, or path failures without panics escaping the process. | File/path fixtures, encoding and boundary tests. |
| Lexer | Source text -> tokens with source spans. | Every token maps to a valid source span; no semantic interpretation. | Recover where possible and emit bounded lexical diagnostics. | Token golden tests, malformed-input fuzzing. |
| Parser | Tokens -> AST and syntax diagnostics. | AST nodes retain source locations; parser does not resolve names or assign runtime meaning. | Error recovery must progress and bound recursion/resource use. | Positive/negative grammar fixtures, fuzz and recursion tests. |
| AST | Parsed source -> structured syntax tree. | Represents syntax faithfully enough for diagnostics; no target/backend dependency. | Invalid or recovered nodes are explicitly marked, not treated as valid semantic input. | Structural snapshots and malformed-tree checks. |
| Semantic Analysis | Validated source, lexer/parser outputs, and AST -> symbol/scope tables, reference and loop side tables, and structured diagnostics. | `saenvar-sema` depends only on internal frontend crates; only approved name-resolution and loop-context rules are applied. Output does not contain types or rewrite the AST. | Invalid upstream input or unresolved names prevent complete semantic success; unapproved constant-call interpretation is marked incomplete. | Scope/name/loop conformance, source-span assertions, invalid-stage boundary tests, resource tests. |
| Type Checking | Validated source, lexer/parser outputs, AST, and semantic side tables -> symbol/expression type facts, verified signatures, constant values, reachability facts, and structured diagnostics. | `saenvar-types` depends on internal frontend and semantic crates; it uses explicit target-width properties and adds no implicit conversions. Typed results are source-linked side tables and do not rewrite the AST. | Invalid upstream records block checking; type errors produce an `Errors` result; constant calls are rejected under the approved constant-expression rule. | Primitive and literal boundaries, operator/binding/call/return fixtures, constant arithmetic, reachability spans, input-boundary and resource tests. |
| Core IR | Validated source, AST, semantic tables, and type-check output -> typed CFG. | Saenvar-owned, backend-independent values and explicit control flow; source spans and semantic symbol identities are retained; every module passes the independent verifier. | Invalid stage inputs or invalid IR return structured errors; no module is returned from failed lowering. | Lowering, CFG, availability, malformed-IR, determinism, and resource tests. |
| Optimization and Target Lowering | Verified core IR plus target description -> equivalent optimized/lowered IR. | Every pass states preconditions and preserves specified observations; target-independent passes do not inspect backend internals. | Reject unsupported operation/target combinations; no silent substitution. | Differential pass tests, property testing, IR verification after each pass. |
| Backend Interface | Lowered operations and target request -> backend object or structured failure. | Reports capabilities; only supports explicitly mapped semantics, ABI, and object format. | Precise unsupported-feature or backend failure diagnostic. | Backend conformance suite and artifact inspection. |
| Native Object Artifact | Object bytes plus target metadata -> file. | Metadata identifies target/format; output only claimed successful after emission completes. | Remove or mark incomplete output on failure according to future CLI spec. | Parse symbols/sections/relocations and compare expected properties. |
| External Linker | Object files and explicitly requested libraries -> executable/library. | Link invocation is explicit and target-compatible; toolchain services are not hidden language semantics. | Preserve linker diagnostics and report missing tools/libraries. | Controlled end-to-end link fixtures, map/symbol inspection. |

## Dependency direction

Allowed dependencies flow from orchestration toward stage interfaces and from later stages to earlier-stage data contracts; foundational source locations, IDs, and diagnostics do not depend on semantic or backend layers. A lexer must not call the driver; semantic analysis must not call a linker; backend code must not reinterpret source syntax. Cross-stage services should be narrow values/interfaces rather than reverse callbacks into implementation details.

## First experimental slice

The first native experiment can use a limited parser, type checker, and minimal integer/control-flow subset. The first emitted executable does not establish complete language semantics, safety, portability, or compiler qualification. The supported subset and omitted operations must be listed and rejected explicitly.

## Open design risks

The final source language, error model, generic system, module model, memory rules, ABI, target support, and backend remain undecided. The architecture must be revised if the approved semantic rules cannot be represented without loss. See the IR, backend, target, and milestone proposals for decision points.
