# Internal Call Contract

## Private test ABI

Every generated function returns a private `i32` status. `0` means normal completion and `1` means `ArithmeticFailure`. A non-unit function receives a private output pointer as its first lowered parameter, followed by non-unit source parameters, and writes the result only on its success path. Unit functions have no output pointer. Unit source parameters carry no data and are omitted in this representation.

This convention exists only between generated functions and the private native test harness. It is not a Saenvar language value, C ABI promise, executable entry convention, or production runtime API.

## Calls and propagation

The caller evaluates arguments in Core IR order before calling. It checks the returned status before reading the result slot. A failing callee branches directly to the caller's failure path; the caller does not produce a normal return value after failure. Result storage is allocated in the caller's entry block and is read only on the success edge. A failure leaves the harness's sentinel output unchanged.

Function declarations are created before bodies, allowing forward calls, direct recursion, and mutual recursion. Private symbol names derive from semantic symbol identity rather than source text alone.

## Harness boundary

The test-only C harness calls one selected generated function, captures status and typed output bytes, checks `ArithmeticFailure` separately from a legitimate integer result, and has a two-second execution timeout. It is compiled by the pinned local `clang-cl` and linked with local `lld-link` plus the Windows SDK `kernel32.lib`. It does not use a Saenvar runtime or historical Phase 0.5 object.
