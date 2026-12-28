# Process Failure Contract

## Compiler process

The initial `saenvarc` process returns `0` on success, `1` for source, stage, toolchain, linker, or output failure, and `2` for malformed CLI arguments. Structured stage diagnostics preserve the upstream identifier, severity, source span, and secondary locations. Driver diagnostics use `SAEN-DRV-001` through `SAEN-DRV-005`. The compiler does not print a backtrace by default.

## Saenvar process on the initial Windows target

The startup adapter distinguishes the private function-call status from the user `i32` output. A successful `i32` is returned as its raw 32-bit Windows process status; a successful `unit` returns zero. `ArithmeticFailure` prints `SAENVAR: ArithmeticFailure` when stderr is available and exits using raw bits `0xE0000001`. An unknown internal status uses a distinct message and `0xE0000002`.

Any `i32` result is legal, so it can numerically equal either target-specific failure code. Consumers must consider stderr and execution context; a process code alone does not prove that an arithmetic failure occurred. If stderr is redirected or unavailable, the status alone is ambiguous. A failure still terminates without returning a normal Saenvar value.

This is a bounded Windows target mapping, not a portable language-level process contract.
