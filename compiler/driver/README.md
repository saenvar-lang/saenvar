# Saenvar Compiler Driver

`saenvar-driver` provides the initial `saenvarc` CLI and coordinates the existing frontend, semantic analysis, type checker, verified Core IR, optional LLVM object backend, Windows startup adapter, and linker.

The default build has no LLVM dependency and supports source checking. Native object and executable emission require the explicit `llvm` feature and the locally configured LLVM 22.1.8 distribution. The only native target is `x86_64-pc-windows-msvc`.

Run `saenvarc --help` for the initial CLI. See `docs/architecture/PHASE_1_6_IMPLEMENTATION_PLAN.md` and the Phase 1.6 architecture documents for entry, failure, toolchain, and output contracts.

From the repository root, the validated local example command is:

```powershell
.\tools\saenvar-env.ps1 run --package saenvar-driver --features llvm '--' build examples/first_program.saen -O2 -o target/first_program.exe
```

The driver does not run the resulting program. On the authorized Windows target, invoking the generated executable returns process code `42` for this example. The `llvm` feature-on compiler needs the pinned `LLVM-C.dll` at startup; the generated PE does not.
