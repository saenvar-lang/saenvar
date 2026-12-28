# Compiler Driver Architecture

## Boundary

`saenvar-driver` is an orchestration crate. It owns the initial `saenvarc` command line, diagnostic presentation, executable-entry policy, toolchain preflight, temporary artifact handling, startup compilation, and linker process. It calls the existing lexer, parser, semantic analyzer, type checker, Core IR lowering/verifier, and backend contracts without reimplementing their language logic.

The crate has no default features. A build without `llvm` can check source and rejects native emission explicitly. The optional `llvm` feature enables the already existing LLVM adapter; that executable requires the matching `LLVM-C.dll` to start, including when the command only checks source.

## Pipeline

```text
CLI -> bounded Source -> lexer -> parser -> semantic analysis -> type checker
    -> optional executable entry check -> Core IR lower + verify
    -> optional LLVM object -> optional startup object -> lld-link -> PE inspection
    -> publish completed artifact
```

Each stage stops the dependent stages on error or incomplete input. Warnings are printed and do not block otherwise valid output. The source is never rewritten. The parser and later stages retain the source identity and original byte spans.

## CLI and process result

The initial commands are `--help`, `--version`, `check`, and `build`. `check` defaults to module policy. `check --kind executable` also validates the entry convention but writes no files. `build --emit obj` uses module policy and can emit a function named `main` with an ordinary signature. `build` defaults to an executable and O0; `-O2` selects the LLVM O2 pipeline. The only accepted target is `x86_64-pc-windows-msvc`.

Compiler process codes are: `0` for success, `1` for a source/tool/output failure, and `2` for invalid CLI syntax. They are separate from Saenvar program exit values. Diagnostics go to stderr; successful command summaries go to stdout. The driver never starts a generated program during an ordinary build.

## Output lifecycle

The destination parent is resolved, an existing output is rejected, and a sibling private temporary directory is created exclusively for the invocation. Objects and executables are emitted there; the final destination is published only after all required stages and PE inspection succeed. Cleanup is limited to the driver's own temporary directory. No existing user file is removed. The source path is checked against the final destination to prevent source overwrite.

## Operational limits

Source size and frontend limits remain owned by existing crates. CLI argument count is capped at 256. Tool processes have a 30-second timeout and captured stdout/stderr are each retained up to 1 MiB. The driver kills the direct child on timeout. It does not claim process-tree termination, formal complexity bounds, or absolute protection against OS resource exhaustion.

## Explicit limits

The first driver is Windows hosted and tied to one LLVM distribution and one Windows SDK selection. It does not establish a stable command-line compatibility promise, public backend ABI, portable executable format, general runtime, freestanding startup, project license, or release process.
