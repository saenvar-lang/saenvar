# Executable Entry Point Contract

## Source rule

Under approved SR-EXEC-008, executable compilation requires exactly one top-level function named `main`, with no parameters and return type `i32` or `unit`. This is checked only for `check --kind executable` and executable builds. Module checks and object emission do not apply the source entry rule.

The semantic analyzer continues to own duplicate function declarations. A duplicate `main` therefore retains `SAEN-SEM-001`. Missing `main`, parameters, or a return type other than `i32`/`unit` use `SAEN-SEM-006`, with the primary span on the invalid declaration or at EOF when the declaration is missing.

## Resolution and call

After validating the syntax-level shape, the driver finds the semantic function symbol associated with the exact AST declaration and passes that `SymbolId` to the backend's existing private symbol naming function. Textual name matching is not used as the final call identity.

The generated startup calls the already implemented private status ABI. An `i32` result is passed through an output pointer and is read only if status is success. A `unit` function has no output pointer. This private call convention is not a source-level ABI or interoperability promise.

## Scope

This rule does not validate a public C ABI, an external linker name, command-line arguments, environment variables, another target, or a freestanding entry point. The initial Windows startup policy is documented separately in `WINDOWS_STARTUP_MODEL.md`.
