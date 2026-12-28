# Backend Target Contract

## Initial target

| Property | Required value |
|---|---|
| Triple | `x86_64-pc-windows-msvc` |
| Architecture | x86-64 |
| Environment | Windows hosted |
| Object format | COFF |
| Pointer width | 64 bits |
| CPU selection | LLVM `generic` |
| Feature string | empty |

The target machine supplies the data layout. The backend compares its pointer width with the explicit pointer-width property stored in Core IR and rejects a mismatch. It does not reinterpret pointer-sized Saenvar types.

This target record does not approve general Windows support, a public MSVC ABI, a startup convention, freestanding execution, or another operating system or architecture.

## Value mapping

| Saenvar type | LLVM computational representation | Operation selection |
|---|---|---|
| `i8`, `i16`, `i32`, `i64` | `i8`, `i16`, `i32`, `i64` | signed comparisons/division/remainder |
| `u8`, `u16`, `u32`, `u64` | `i8`, `i16`, `i32`, `i64` | unsigned comparisons/division/remainder |
| `isize`, `usize` | `i64` for this target | signed or unsigned according to `TypeId` |
| `bool` | `i1` | boolean control and equality |
| `unit` | no data value | status-only calls and returns |

Equal LLVM widths do not make Saenvar types interchangeable. The type checker and verified IR preserve exact `TypeId` identity.

## Symbols and object boundary

Backend symbols are deterministic within a compilation and derived from `SymbolId` as `__saenvar_fn_<16 lowercase hex digits>`. They are private implementation names, not a source-level or stable external symbol contract. The object contains no startup code and need not contain `main`.

## Capabilities

The internal capability record reports this one target, format, LLVM version/path, generic CPU, and empty features. Requests outside this target or outside the verified Core IR operation set fail explicitly. This is a single-backend implementation contract, not a public plugin ABI.
