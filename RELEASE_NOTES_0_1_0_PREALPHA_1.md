# Saenvar 0.1.0-prealpha.1 — Candidate Release Notes

**Status: prepared candidate; not published, tagged, or licensed.**

## Implemented subset

- Rust frontend with source validation, spans, lexer, parser, AST, name resolution, static type checking, and bounded constant evaluation.
- Project-owned typed Core IR, lowering, and independent IR verification.
- Optional LLVM 22.1.8 backend using `llvm-sys` 221.1.3.
- `saenvarc` source checking, object emission, and hosted Windows executable generation.
- Checked integer operations and a target-specific startup adapter for the initial executable path.

## Example

```saen
fn main() -> i32 {
    return 42;
}
```

`examples/first_program.saen` uses constants and returns the same process status. The language has no standard library or printing facility.

## Validated platform and dependencies

The only native configuration validated is hosted Windows x86-64 `x86_64-pc-windows-msvc`, with Rust/Cargo 1.100.1, LLVM 22.1.8, `llvm-sys` 221.1.3, `lld-link` 22.1.8, and Windows SDK 10.0.26100.0. Feature-off frontend and IR builds do not depend on external Cargo packages; the LLVM-enabled graph has nine external packages.

The candidate does not claim validation on other Windows versions, operating systems, architectures, a second physical machine, or a freestanding environment.

## Validation evidence

The Phase 1.6 baseline recorded 178 feature-off tests and 197 feature-on tests passing, plus one ignored native harness test that is run explicitly. The Phase 1.5 harness recorded 132 O0/O2 native case runs and four repeatability checks. The standalone matrix recorded 50 test executions plus five examples, and 12 O0/O2 reproducibility checks. See the Phase 1.6 and Phase 1.5 reports for the original local evidence. Phase 1.6.1 reruns are recorded separately and do not overwrite those reports.

The official Core 0.1 conformance matrix remains 38 `PASS` and 6 `NOT_RUN`; the rule registry remains 38 `APPROVED` and 6 `PROPOSED`.

## Known limitations

- Pre-Alpha semantics, CLI, source suffix, Core IR printer, and internal ABI can change.
- No standard library, package manager, general module system, public ABI, FFI, or production runtime is provided.
- No complete memory-safety guarantee, security certification, performance claim, universal Windows support, or portability claim is made.
- A feature-on compiler requires the selected LLVM-C.dll; generated executables do not.
- The project license, organization, repository visibility, support channel, security contact, and contribution terms remain pending owner review.

## Build procedure

See [Quick Start](docs/QUICKSTART.md) and [Toolchain Reproduction Guide](docs/architecture/TOOLCHAIN_REPRODUCTION_GUIDE.md). Setup requires the pinned Rust toolchain, verified LLVM distribution, compatible Windows SDK, and locked Cargo dependency set. No setup is performed automatically.

## Next work

Phase 1.6.1 prepares publication materials and CI definitions. The next language/compiler phase must receive separate authorization. No later phase is started by this candidate.
