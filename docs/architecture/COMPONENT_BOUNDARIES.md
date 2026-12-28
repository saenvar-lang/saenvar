# Compiler Component Boundaries

**Status: PARTIALLY IMPLEMENTED.** This document gives dependency and ownership boundaries. The official lexer, parser, AST, and bounded Phase 1.2 semantic analyzer implement their approved boundaries; type checking and later components remain future planning.

## Dependency graph

```text
Foundation: IDs, source spans, diagnostics, target-neutral data contracts
         ^              ^                  ^
         |              |                  |
Source Manager -> Lexer -> Parser -> AST -> Semantic Analysis -> Typed HIR
                                                         -> Core IR -> Passes
                                                                        -> Backend Interface
                                                                               -> Backend Adapter
                                                                               -> Object Writer
Compiler Driver -> public stage interfaces ---------------------------------> Linker Process
```

Arrows mean “may depend on the contract of.” There must be no dependency cycle. The driver invokes stages and gathers results; stage implementations do not call back into the driver. The backend adapter must not depend on parser or AST internals. Shared diagnostics and source locations are foundational contracts, not a path for semantic layers to reach backward into mutable compiler state.

## Boundary contracts

| Boundary | Contract crossing the boundary | Must not cross |
|---|---|---|
| Source Manager -> Lexer | Immutable source text, source identity, validated span access. | Filesystem handles or mutable driver state. |
| Lexer -> Parser | Tokens with stable kind and source span; recoverable lexical errors. | Target-specific types or backend objects. |
| Parser -> Semantic Analysis | AST plus syntax-error state and source locations. | Assumptions that unresolved names or inferred types are already valid. |
| Semantic Analysis -> HIR | Phase 1.2 currently exposes source-linked symbol/scope and name/loop resolution side tables with semantic diagnostics. A future typed HIR boundary needs separate approval. | Types, normalized typed constructs, or unresolved ambiguity treated as an implementation default. |
| HIR -> Core IR | Defined source operations, effects/resource facts required by the current subset, locations. | Source syntax dependencies or implicit backend behavior. |
| Passes -> Backend Interface | Verified operations and explicit target request/capabilities. | Unverified or semantically weakened operations. |
| Backend -> Object Writer / Driver | Object bytes/sections or structured error, target and format metadata. | Silent fallback to a different ABI or execution model. |
| Driver -> Linker | Explicit object list, arguments, environment policy, target/link request. | Hidden standard library/runtime dependencies. |

## Failure and ownership rules

Each stage owns the validity of its output and reports structured diagnostics. A consumer validates input at trust boundaries even when the producer promises an invariant. Source files, target descriptions, backend responses, and serialized/intermediate data are treated as untrusted until checked. Output files are published only after a complete successful stage according to a future driver specification.

## Test seams

Stage contracts should permit isolated tests with in-memory source buffers, constructed IR values, fake backend capability responses, and controlled linker invocations. Future tests should verify both accepted inputs and rejection behavior. No testing framework or implementation has been chosen.
