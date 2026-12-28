# Saenvar Semantic Analysis

`saenvar-sema` implements the bounded Core 0.1 name-resolution and loop-context rules approved for Phase 1.2. It builds deterministic symbol and scope tables, resolves value references and direct calls, and associates `break`/`continue` with the nearest `while`.

The analyzer validates lexer and parser results and the source-backed AST before semantic traversal. It does not check types, assignment mutability, call arity, constant evaluability, entry-point rules, reachability, or runtime behavior. It uses only internal crates and safe Rust.
