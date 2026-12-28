# Saenvar Core 0.1 Program Entry

**Status: PARTIALLY APPROVED.** SR-EXEC-008 is approved only for the source-level executable entry rule: exactly one top-level `main`, no parameters, and result type `i32` or `unit`. The Phase 1.6 Windows startup and process mapping are separately bounded to hosted `x86_64-pc-windows-msvc`; the remaining platform, library, and freestanding questions are still proposals.

## Candidate source signatures

An executable compilation unit must contain exactly one top-level function named `main`, with no parameters and one of these signatures:

```text
fn main() -> i32 { ... }
fn main() -> unit { ... }
```

`main` is not a reserved word and may be used as an ordinary identifier where normal name rules permit. A function with another signature does not satisfy executable-entry requirements. A source program cannot define two functions named `main` because top-level function names are unique.

## Source result versus platform entry

The Saenvar `main` function is not required to have the platform's raw entry-point symbol, calling convention, or startup responsibilities. A future hosted target adapter supplies or configures startup and invokes the source-level function. A `unit` result denotes successful source-level completion and maps to hosted status zero. An `i32` result denotes a requested process status; its exact mapping to any narrower platform status representation must be documented by the target. Core 0.1 defines no startup symbol or ABI.

For a freestanding target, there may be no process status or OS startup. Such a target must define how the source entry is reached and what its return means before it is claimed. Bare-metal support is not established by this rule. The initial Windows adapter maps `unit` to zero, preserves the `i32` bit pattern, and maps `ArithmeticFailure` through a target-specific status; none of those mappings is portable language behavior.

## Program versus library

Core 0.1 defines the source contract for an executable only. A library compilation mode without `main`, exported symbols, or foreign calling conventions is outside this subset. `main`'s return value does not recover from `ArithmeticFailure`; that failure terminates according to the integer-semantics target contract.
