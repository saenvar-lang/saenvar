# Saenvar Compiler Driver

`saenvar-driver` provides the initial `saenvarc` CLI and coordinates the existing frontend, semantic analysis, type checker, verified Core IR, optional LLVM object backend, Windows startup adapter, and linker.

The default build has no LLVM dependency and supports source checking. Native object and executable emission require the explicit `llvm` feature and the locally configured LLVM 22.1.8 distribution. The only native target is `x86_64-pc-windows-msvc`.

Run `saenvarc --help` for the general usage, `saenvarc check --help` for source-check options, or `saenvarc build --help` for native-output options. The subcommand forms also accept `-h`. Help is available without LLVM; native generation still requires the explicit `llvm` feature and its matching `LLVM-C.dll`. CLI text remains experimental. See `docs/architecture/PHASE_1_6_IMPLEMENTATION_PLAN.md` and the Phase 1.6 architecture documents for entry, failure, toolchain, and output contracts.

From the repository root, the validated local example command is:

```powershell
.\tools\saenvar-env.ps1 run --package saenvar-driver --features llvm '--' build examples/first_program.saen -O2 -o target/first_program.exe
```

The driver does not run the resulting program. On the authorized Windows target, invoking the generated executable returns process code `42` for this example. The `llvm` feature-on compiler needs the pinned `LLVM-C.dll` at startup; the generated PE does not.

## Diagnostic presentation

The current text renderer prints the existing diagnostic identifier, severity, message, source name, and available location. For a span tied to the loaded source and valid UTF-8 boundaries, it may also show the containing source line. The excerpt is limited to one line of at most 160 Unicode scalars. Longer lines retain the diagnostic and location but omit the excerpt. The source-line gutter and caret gutter use the same width, including for line numbers with multiple digits.

Locations use the source model's one-based Unicode-scalar columns. A caret is shown only when the excerpt contains printable ASCII, where byte offsets and display columns align. For tabs, non-ASCII text, or terminal-sensitive source characters, the excerpt is displayed with non-ASCII and control characters escaped as `\u{...}`, and the caret is omitted with an explicit explanation. Numeric locations still use Unicode-scalar columns. This avoids claiming visual-width accuracy for tabs, combining characters, or wide glyphs. This is plain text and emits no ANSI color sequences.

Control characters and selected bidi/format controls in diagnostic codes, messages, source names, secondary labels, and stage text are represented as `\u{...}` escapes. Source excerpts escape all non-ASCII and non-printable characters before display. When a span belongs to another source, the renderer reports that its location is unavailable instead of mapping it against the loaded file. Invalid UTF-8, invalid span boundaries, or unavailable line mapping use a byte-offset or unavailable-location fallback while retaining the primary diagnostic. If a driver diagnostic has a primary or secondary span but no source object is supplied, the renderer preserves its text labels and explicitly marks the corresponding locations unavailable. Diagnostics without a source or span retain their code, message, severity, and stage without inventing a location.

Diagnostic identifiers and rule meanings are distinct from presentation. Wording, excerpts, caret layout, and other textual formatting remain experimental and are not a stable CLI contract.
