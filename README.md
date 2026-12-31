# Saenvar

**Many forms. One essence.**

Saenvar is an experimental programming language designed around explicit semantics, controlled abstraction, predictable execution, and a modular native compiler architecture.

## Project status

Saenvar is **Pre-Alpha**. The compiler represented in this source snapshot is version candidate `0.1.0-prealpha.1`. Its sanitized publication history is maintained in the owner-maintained GitHub repository `saenvar-lang/saenvar` and is separate from the original local development history. The implemented Core 0.1 subset is still narrow and experimental. It has no stable source, API, ABI, or binary compatibility promise, and no standard library.

The project has completed Phases 0.1–1.7. The official conformance matrix has 42 passing cases and 2 `NOT_RUN`; the rule registry has 42 approved rules and 2 proposed rules. Phase 1.7 approves four bounded safety-boundary rules for the current Core 0.1 subset. This is evidence for the listed subset only. It is not a claim that all Core 0.1 proposals, safety goals, or future use cases are implemented.

Saenvar's design documents explore whether application and low-level programming can share a language with explicit resource control and predictable semantics. These remain design goals. The current scalar subset does not establish complete memory safety, universal portability, bare-metal support, or a production runtime.

## Language example

```rust
fn main() -> i32 {
    return 42;
}
```

The checked-in [first program](examples/first_program.saen) also demonstrates compile-time constants and returns `42` as the Windows process status. There is no print or standard I/O function in the current language subset.

## Supported features

The current compiler accepts the documented Core 0.1 subset, including:

- Strict UTF-8 source, ASCII identifiers, comments, integer and boolean literals.
- Constants, typed functions, initialized local bindings, and direct calls.
- The primitive types `i8`–`i64`, `u8`–`u64`, `isize`, `usize`, `bool`, and `unit`.
- Expressions, exact typed-value compatibility, conditions, `if`/`else`, `while`, `break`, `continue`, and returns.
- Checked integer operations and short-circuit boolean operators on the validated native path.
- Source checking, COFF object emission, and executable emission through `saenvarc`.

Unsupported syntax is rejected. Generics, modules/imports, arrays, pointers, references, user-defined types, a standard library, and general FFI are not part of the current subset.

## Compiler architecture

The Rust workspace is split into nine internal crates: lexer, AST, parser, semantic analysis, type checking, Core IR, generic backend contract, LLVM backend, and driver. The LLVM backend is optional; the frontend and Core IR compile without it. The LLVM adapter re-verifies Core IR before lowering.

## Supported target

Native executable generation has been validated for the hosted Windows x86-64 MSVC target `x86_64-pc-windows-msvc`, using LLVM 22.1.8, `llvm-sys` 221.1.3, `lld-link`, and Windows SDK 10.0.26100.0. This does not imply support for every Windows version, another operating system, a stable ABI, or freestanding execution.

## Getting started

The repository uses Rust/Cargo 1.100.1. Native generation additionally needs the exact LLVM distribution and a compatible Windows SDK. No toolchain, SDK, or external dependency is installed by this repository automatically. See the [Quick Start](docs/QUICKSTART.md) and [toolchain reproduction guide](docs/architecture/TOOLCHAIN_REPRODUCTION_GUIDE.md) for setup and verification steps.

From the repository root, after setting up the documented local toolchain:

```powershell
.\tools\saenvar-env.ps1 run --package saenvar-driver --features llvm '--' build examples/first_program.saen -O2 -o target/first_program.exe
.\target\first_program.exe
$LASTEXITCODE
```

The expected process status is `42`. The compiler does not run the resulting program. A feature-on compiler itself requires the selected `LLVM-C.dll`; a generated executable does not.

## Build and test

```powershell
.\tools\saenvar-env.ps1 -RustOnly check --workspace --all-targets --locked --offline
.\tools\saenvar-env.ps1 -RustOnly test --workspace --all-targets --locked --offline
.\tools\saenvar-env.ps1 -RustOnly test --workspace --all-targets --release --locked --offline
.\tools\saenvar-env.ps1 -RustOnly fmt --all --check
.\tools\saenvar-env.ps1 -RustOnly clippy --workspace --all-targets --locked --offline '--' -D warnings
```

The launcher defaults to strict native mode. Put `-RustOnly` immediately after the script path for feature-off commands that do not need LLVM or the SDK; it validates Rust/Cargo 1.100.1 and uses `target/saenvar-feature-off` by default. It does not run `fetch` implicitly. To enable LLVM, use the default native mode and add `--features saenvar-driver/llvm` to the appropriate Cargo command. In PowerShell, quote the Cargo separator as `'--'`; otherwise PowerShell may consume the bare token before the launcher sees it. The launcher regression test is `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/tests/saenvar-env.tests.ps1`.

## Language specification

[Saenvar Core 0.1](specification/CORE_0_1.md) is partially approved within the 42 rules in [the rule registry](specification/RULE_REGISTRY.md). The two remaining rules concern profile-dependent semantics and remain proposed. The official case status is in [the conformance matrix](tests/conformance/CORE_0_1_MATRIX.csv).

## Roadmap

Completed phase reports and current proposals are listed in [ROADMAP.md](ROADMAP.md). The sanitized publication history begins at a new root commit, separate from the original local development history. Check the repository's Releases page for any tagged source or binary release artifacts; their existence is not implied by this source tree.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) before proposing work. Significant language changes require an RFC review; material architecture choices are recorded as ADRs. The public contribution and enforcement venues remain pending.

## Security

Do not post sensitive vulnerability details in issues or public discussions. See [SECURITY.md](SECURITY.md) and use GitHub's private report form only when the “Report a vulnerability” control is available. If the control is unavailable, do not submit sensitive details through issue forms. This project has not received an independent security audit and does not claim complete memory safety.

## Support

Community support is planned without a service-level agreement. No public support channel is open yet.

## License

Saenvar is licensed under Apache-2.0. See [LICENSE](LICENSE) for the full terms.
