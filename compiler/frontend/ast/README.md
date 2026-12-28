# Saenvar AST

`saenvar-ast` contains source-backed syntax-tree types for the approved Core 0.1 grammar. It depends on the official lexer for source identity, spans, and primitive type tokens. The tree records syntax only; it does not resolve names, infer types, validate control-flow semantics, or lower to IR.

Items, blocks, statements, and expressions live in flat arenas addressed by typed IDs. This avoids recursive ownership chains for long expressions and permits recovered syntax to be represented explicitly with error nodes. Identifier and literal spellings remain in the source buffer and are addressed by spans.
