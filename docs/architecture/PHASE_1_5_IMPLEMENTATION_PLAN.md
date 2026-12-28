# Phase 1.5 Implementation Plan

## Goal and boundary

Add native object generation from independently verified Core IR. The initial backend targets only `x86_64-pc-windows-msvc` and COFF. The frontend, type checker, Core IR, and generic code-generation contract remain usable without LLVM. This phase does not add a CLI driver, standalone Saenvar executable, entry-point rule, production runtime, additional target, or public ABI.

## Baseline and review

The baseline is commit `cc8edf5a61945f16cee8cd03eb3306a23435f88e` on `master`, with a clean worktree, 321 tracked files, 165 passing tests, 30 approved rules, 30 passing official cases, and 14 `NOT_RUN` cases. The 60 Phase 0.5 manifest entries have been checked by byte size and SHA-256. The 379-row inventory combines the 321 tracked paths with the manifest paths, deduplicating the two tracked lockfiles. `.gitattributes` remains unchanged. `git fsck` reports 13 pre-existing dangling blobs; they are preserved and no garbage collection is run.

The existing LLVM distribution is 22.1.8 and its archive SHA-256 matches the Phase 0.5 evidence. The exact `llvm-sys` package 221.1.3 is cached locally. MSVC x64 build tools and Windows SDK libraries are present. No dependency installation or toolchain change is planned.

## Architecture and dependency direction

```text
saenvar-lexer / saenvar-ast / saenvar-parser / saenvar-sema / saenvar-types
                                      -> saenvar-ir
                                      -> saenvar-codegen
                                      -> saenvar-backend-llvm [feature: llvm]
```

`saenvar-codegen` owns target, object-format, optimization, capability, request, result, and structured error types. It depends on verified Core IR and source data, not on LLVM. `saenvar-backend-llvm` depends on that contract and `saenvar-ir`; its optional `llvm` feature enables the sole authorized external binding. The generic crate and all existing frontend/IR crates retain `#![forbid(unsafe_code)]`. Only the LLVM crate's narrow FFI wrapper module may contain unsafe calls.

The LLVM feature build script requires the exact local prefix, checks `llvm-config --version` for 22.1.8, checks the selected include/library/runtime files and canonical paths, and emits a link search path for that prefix only. No PATH lookup or alternate installation is used. The application-facing preflight verifies the loaded LLVM version and actual DLL path before creating a context or target machine.

## Backend request and pipeline

The generic request contains a source reference, an `IrModule`, requested target, optimization level, output path, and optional LLVM IR evidence paths. The LLVM backend independently invokes `saenvar_ir::verify` at the boundary. It rejects source identity/length mismatches, verifier errors, non-64-bit pointer properties, unsupported target/operations, and allocation or resource failures before returning an artifact.

```text
Source + verified Core IR
  -> source/IR/target preflight
  -> deterministic LLVM module construction
  -> LLVM verifier
  -> optional LLVM default O2 pipeline
  -> LLVM verifier again
  -> x86_64-pc-windows-msvc target machine (generic CPU, no host feature inheritance)
  -> COFF object
  -> independent object inspection
```

The target machine supplies the data layout. Its canonical triple and pointer width must match the module's explicit `TargetProperties`. Emission uses `LLVM-C.lib` from the pinned directory and the corresponding `LLVM-C.dll`; no embedded rustc LLVM or alternate installation fallback is permitted.

## IR-to-LLVM mapping

- Saenvar integer primitives map to equal-width LLVM integers; signedness and exact `TypeId` remain in the lowering decision and determine extension and comparisons. `isize`/`usize` map to i64 only when Core IR records 64-bit pointer width. `bool` maps to i1. `unit` has no data representation and unit parameters are omitted from the private machine signature.
- Each Saenvar function has a deterministic private symbol derived from its semantic `SymbolId`. The private function returns an i32 status (`0` success, `1` abstract arithmetic failure). A non-unit result is written through a leading out pointer only on success. This is a backend-to-test contract, not a language or public ABI.
- Parameters and immutable values map to LLVM SSA values. Mutable virtual slots map to entry-block allocas with loads/stores. Top-level non-unit constants map to private constant globals; unit constants carry no data.
- Basic blocks map deterministically to LLVM blocks. Jumps and branches remain explicit. `MergeValue` becomes a phi whose incoming source is the actual LLVM predecessor corresponding to each verified Core IR edge.
- Checked add/subtract/multiply/negate use widened mathematical operations, compare against the source integer domain, and branch to success or `ArithmeticFailure`; no wrapping value reaches a successful result. Division/remainder first branch around zero and signed-minimum/`-1`, then execute `sdiv`/`srem` only on the safe path. Signedness-specific ordering uses `icmp slt/sle/sgt/sge` or unsigned predicates.
- Calls evaluate Core IR arguments in their already established left-to-right order, pass the private result slot when needed, branch on status, and propagate failure before reading a result. Short-circuit remains CFG and is not converted to eager boolean arithmetic.

## FFI and resource safety

The FFI wrapper owns context, module, builder, target machine, pass options, and LLVM messages with RAII. Every pointer returned where null is possible is checked. Message buffers are disposed with the matching LLVM API. Drop order is builder, module, context and pass options before their dependencies; the target machine stays alive through optimization and object emission. All unsafe blocks have local `SAFETY` comments describing non-null, lifetime, ownership, and buffer invariants.

The backend uses the existing Core IR caps as its hard input ceiling, plus bounded LLVM work estimates and fallible `try_reserve` calls for its own maps. Emission refuses output when instruction/block/function counts exceed configured backend caps. File output uses a temporary sibling and publishes the requested object only after module verification and successful emission. The implementation documents operational limits without claiming a formal complexity proof or absolute memory safety.

## Tests and conformance

Preserve all 165 existing tests with the LLVM feature off. Add unit tests for target/capability checks, type mapping, symbol determinism, operation mapping, invalid inputs, RAII/error conversion, and verifier rejection. Feature-enabled tests inspect generated object metadata with `llvm-readobj`, `llvm-objdump`, and `llvm-nm`.

A native test harness compiles a small C caller using the existing local Clang/MSVC-compatible toolchain, links each object with the Windows SDK `kernel32.lib`, invokes only the private generated function, and checks status plus typed result. It is a child process with a two-second timeout. It is not a Saenvar driver or production runtime. The eight exact official fixture strings are run at O0 and O2. Additional generated source cases cover all integer widths and signedness, overflow and underflow, division/remainder edges, calls, slots, control flow, and short-circuit. The official fixture text and expected results are not changed.

O0 and O2 execution results, object inspections, mapping coverage, dependency and license inventory, DLL identity, unsafe inventory, and repeated-generation reproducibility are recorded in CSV/text evidence. Functional equality is required; byte-identical object output is measured and explained separately.

## Documentation and acceptance

Update the rule registry and only the eight `CORE01-EXEC-*` matrix rows after successful native evidence. Update status summaries in Core 0.1 and the case document to reflect 37 approved rules / 7 proposed rules and 38 passing cases / 6 `NOT_RUN` cases, while preserving SR-EXEC-008 and all safety/profile cases. Add the Phase 1.5 owner scope, this plan, backend contract/architecture docs, tool/dependency inventories, native run matrix, unsafe inventory, and final report.

Acceptance requires: feature-off and feature-on checks/tests/Clippy/build; all 16 official O0/O2 native runs; all additional backend tests; COFF metadata inspection; no unexplained external symbols; exact toolchain identity; zero external packages except the approved `llvm-sys` dependency tree; zero unsafe outside the LLVM wrapper; all 60 historical artifact hashes unchanged; `.gitattributes` unchanged; and documented evidence for every G01–G50. If any mandatory native or feature-enabled check cannot run, the result is PARTIAL or BLOCKED rather than PASS.
