# Windows Startup Model

## Initial target

The first standalone executable targets hosted `x86_64-pc-windows-msvc`, emits PE/COFF, and uses the explicit Windows SDK x64 `kernel32.lib`. The linker entry symbol is the generated `saenvar_startup`; the Saenvar source function `main` is not the PE entry symbol.

## Generated adapter

The driver writes a small C adapter and compiles it using the selected LLVM `clang-cl` with `/GS`, `/Zl`, and an explicit target. It declares only `ExitProcess`, `GetStdHandle`, and `WriteFile`, links only the selected `kernel32.lib` plus the two generated objects, and uses `/nodefaultlib`. The generated PE has the console subsystem and enabled ASLR/DEP/high-entropy VA options. No CRT or general runtime is linked.

On private status `0`, the adapter exits with the `i32` result bits or zero for `unit`. It does not read the result output on failure. Status `1` is reported as `SAENVAR: ArithmeticFailure` on stderr if the handle is available, then passed to `ExitProcess` as `0xE0000001`. Other status values use a separate internal-status message and `0xE0000002`. The process terminates even if stderr is unavailable.

## Boundary

These status values and imports are specific to this initial target. They do not define another platform's process semantics, public ABI, Windows-version support range, startup library, freestanding support, or executable interoperability contract. Generated executables are tested without the compiler's LLVM DLL path; the compiler binary built with LLVM still requires the selected `LLVM-C.dll` to load.
