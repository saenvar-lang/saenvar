# Saenvar Parser

`saenvar-parser` parses the authorized Core 0.1 syntactic subset from the official lexer's token stream. It builds `saenvar-ast` arenas with source-identity-preserving byte spans and structured `SAEN-PAR-001` / `SAEN-PAR-002` diagnostics.

The parser validates grammar only. It does not resolve names, validate loop context or the executable entry point, infer or check types, evaluate constants, or assign runtime meaning to operators. Recoverable malformed productions are retained as explicit AST error nodes. Input-token and source spans are validated before parsing.

The parser uses safe Rust and has explicit token, node, nesting, and diagnostic limits. It has no external dependencies.
