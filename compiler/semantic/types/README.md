# Saenvar Type Checker

`saenvar-types` implements the bounded Core 0.1 primitive type rules, contextual integer literals, operator checking, bindings, calls, returns, structural reachability, and compile-time constant evaluation approved for Phase 1.3. It consumes source-linked lexer, parser, and `saenvar-sema` outputs and returns typed side tables without rewriting the AST.

The crate uses only internal Saenvar crates and safe Rust. It does not implement runtime arithmetic, a target ABI, entry-point validation, HIR/MIR, or code generation. See `docs/architecture/PHASE_1_3_IMPLEMENTATION_PLAN.md` for the exact scope and limits.
