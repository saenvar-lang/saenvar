# saenvar-ir

`saenvar-ir` lowers complete Core 0.1 frontend and type-check results into a source-linked, backend-independent typed CFG. It exposes an independent verifier and a deterministic human-readable inspection printer. The printed form is not a stable API or serialization format.

The crate uses only internal workspace crates and the Rust standard library, forbids unsafe code, and does not implement a backend, runtime, optimizer, ABI, or native code generation. Arithmetic and calls carry explicit abstract failure edges; this represents a contract and does not implement runtime behavior.

The public lowering function returns a module only after verification. Inputs with errors, incomplete stages, inconsistent source identity, unresolved references, or incomplete type facts are rejected with structured `IrError` values. Valid upstream warnings do not block lowering.

Operational limits are declared in `src/limits.rs`. They bound records and verifier work but are not a formal complexity proof or a guarantee against process-wide allocation failure.
