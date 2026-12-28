# Phase 1.5 — Native Code Generation Report

**Result: PASS**

## Executive summary

Phase 1.5 adds an optional experimental LLVM backend that consumes verified Saenvar Core IR and emits x86-64 Windows MSVC COFF objects. The backend uses the project-local LLVM 22.1.8 distribution through the LLVM C API binding `llvm-sys` 221.1.3. It supports O0 and LLVM's O2 default pipeline, verifies LLVM modules before emission and after optimization, and runs generated objects only through a private, test-only native harness.

The backend remains optional. With its feature disabled, the frontend, semantic/type analysis, Core IR, and generic code-generation contract compile and test without LLVM. No command-line driver, standalone Saenvar executable, language entry-point rule, public ABI, production runtime, additional target, or Phase 1.6 work was added.

## Baseline and integrity

- CHECKPOINT 005 baseline: `cc8edf5a61945f16cee8cd03eb3306a23435f88e` (`feat: implement Saenvar Core IR and typed control-flow lowering`).
- Branch: `master`; baseline had 321 tracked files and a clean worktree. The current work is not committed and no remote is configured.
- Baseline workspace: six crates, 165 tests, 30 approved rules, 30 `PASS`, and 14 `NOT_RUN` cases.
- `docs/reports/PHASE_1_5_BASELINE_INVENTORY.csv` records 379 unique paths: the 321 tracked paths plus the 60 Phase 0.5 manifest paths with two overlapping paths deduplicated. Initial byte lengths and SHA-256 hashes are recorded.
- All 60 Phase 0.5 manifest records were rechecked by byte length and SHA-256: 60 matched, zero mismatches.
- `.gitattributes` is unchanged; SHA-256 is `ece22bb46f29649693acc9cc5a51a331c2b24156861ba65ccef62be96c6bfa2c`.
- `git fsck --full --no-reflogs` completed successfully. Thirteen dangling blobs remain preserved; no garbage collection was run. Seven are listed in the Phase 1.4 evidence and six more were present in the Phase 1.5 baseline.
- No toolchain or global system setting was changed. Generated objects and test executables stayed in ignored `target` output directories.

The supplied CHECKPOINT 005 commit is the Core IR commit `cc8edf5…`; its parent is the earlier type-system commit `1fba58e…`. This report uses the actual HEAD and commit history, not the parent's SHA, as the Phase 1.5 baseline.

## Authorized scope and rule status

This phase implemented the bounded approvals for ADR-0003, ADR-0005, and ADR-0007 needed by the initial LLVM backend, while retaining the prior bounded ADR-0004 adoption. The ADRs remain open for their other unresolved decisions. The implementation applies only to LLVM 22.1.8, `x86_64-pc-windows-msvc`, and COFF objects.

Native evidence covers SR-EXEC-001 through SR-EXEC-007, which are recorded as approved. The eight `CORE01-EXEC-001` through `CORE01-EXEC-008` rows are now `PASS`. The official matrix totals 38 `PASS` and six `NOT_RUN`; the rule registry totals 37 `APPROVED` and seven `PROPOSED`. SR-EXEC-008, all safety rules, and the profile rule remain proposed. O0/O2 observations for SR-SAFE-005 are evidence only and do not approve it.

Official execution used the original fixture text as a function-in-module test. A fixture function named `main` was called through the private harness; this was not standalone executable compilation and did not establish entry-point or startup semantics.

## Implemented architecture

The workspace now has eight crates: the previous six plus `saenvar-codegen` and `saenvar-backend-llvm`. The generic code-generation crate owns target, object format, capabilities, request/result, and structured errors without depending on LLVM. The LLVM backend depends on the generic contract and Core IR and enables its external binding only through an explicit `llvm` feature.

The backend request binds a source to an `IrModule`, a target, optimization level, and output/evidence paths. At the boundary, lowering independently reruns Core IR verification and checks source identity and length, IR validity, target, pointer width, supported operations, and operational caps. It rejects invalid inputs without returning a usable object.

The only target is `x86_64-pc-windows-msvc`, with a 64-bit pointer width and COFF output. The target machine provides the LLVM data layout. CPU selection is generic and feature selection is empty; host-specific CPU features are not inherited.

The type mapping preserves Saenvar `TypeId` and signedness. Fixed-width integers map to equal-width LLVM integers; `isize`/`usize` map to i64 only when the Core IR carries 64-bit target properties; `bool` maps to i1; `unit` has no observable data value. Equal LLVM widths do not make distinct Saenvar types interchangeable.

Functions are predeclared and named deterministically from semantic symbol IDs. Immutable values and parameters use SSA values; mutable virtual slots use private entry-block allocas with loads/stores. CFG edges remain explicit, and `MergeValue` lowers to phi nodes using the actual LLVM predecessors. Calls preserve argument order and propagate failure before making a result available. Short-circuit operations remain control flow.

The private call contract returns a status and writes a non-unit result through an out pointer only after success. The status distinguishes success from abstract `ArithmeticFailure`; the contract is private to this backend/harness and is not a language ABI. The harness refuses to read a result on failure.

Checked add/subtract/multiply/negate use widened arithmetic and compare against the source type's domain. Division and remainder branch around zero and signed minimum divided/remaindered by -1 before executing LLVM operations. Signed and unsigned comparisons use their matching predicates. No wrapping result is passed off as successful arithmetic.

The LLVM module is verified before emission, optionally optimized with LLVM's default O2 pipeline, verified again, then emitted as COFF. Emission writes to a temporary sibling and only publishes the requested object on success.

## LLVM toolchain and dependencies

Rust and Cargo are both 1.100.1. The selected LLVM distribution and tools are 22.1.8. `llvm-config`, `clang-cl`, `lld-link`, `llvm-readobj`, `llvm-objdump`, and `llvm-nm` were invoked through the existing local toolchain. The native harness used the installed MSVC x64 linker toolchain and Windows SDK 10.0.26100.0 `kernel32.lib` through explicit paths.

The exact optional binding is `llvm-sys = 221.1.3`, with `strict-versioning` and `no-llvm-linking`; a project-local build script explicitly links the selected `LLVM-C.lib`. It checks the exact local prefix, `llvm-config` version, and selected library/runtime/header paths. Runtime preflight verifies the LLVM version and canonical loaded `LLVM-C.dll` path. A negative control with an incorrect `LLVM_SYS_221_PREFIX` failed with an explicit missing-path error, without falling back to another LLVM.

With LLVM disabled, the workspace dependency tree contains no external crates. With `saenvar-backend-llvm/llvm` enabled, the tree contains nine external registry packages: `llvm-sys 221.1.3`, `anyhow 1.0.105`, `cc 1.16.0`, `find-msvc-tools 0.1.18`, `lazy_static 1.5.1`, `libc 0.2.192`, `regex-lite 0.1.9`, `semver 1.0.28`, and `shlex 2.0.1`. Versions, package checksums, license metadata, and purpose are in `PHASE_1_5_DEPENDENCY_INVENTORY.csv`.

Recorded native distribution identities include:

- LLVM archive SHA-256: `d96c2cc1736f4eb7fa43cb9bbdf56d93551a9ae0a9aadb9c99c3c3b2b712a234`.
- `LLVM-C.lib` SHA-256: `8ca886fd2f0530bf9138d66947b7116382186778307cf220d52c0889d9da2b23`.
- `LLVM-C.dll` SHA-256: `33d7f6e569dbcf119d3789a5662b6ba43a6f88f4f0c6df3a95ea27c668118356`.
- Observed LLVM license: Apache-2.0 WITH LLVM-exception. No project license was added.

## FFI boundary and resource limits

The generic backend crate uses `#![forbid(unsafe_code)]`. The LLVM crate denies unsafe code by default and permits it only in the private C API facade `ffi.rs`. The source inventory found 56 unsafe blocks in that file and zero in the generic contract, lowering implementation, or tests. Unsafe calls have local SAFETY comments. Handles and LLVM messages use null checks, ownership wrappers, and RAII with dependency-safe destruction order. This is a source review and test result, not a formal proof of memory safety.

Lowering applies bounded work and allocation checks and uses the existing Core IR resource limits. The test suite includes a 20,000-term expression and malformed/inconsistent inputs. Limits reduce uncontrolled work but do not prove a formal complexity bound or eliminate all system-level memory exhaustion risks.

## Native execution and object evidence

The native matrix has 66 source cases: the eight official fixtures and 58 additional cases, each compiled and executed at O0 and O2, for 132 recorded native runs. The harness compiles a small C caller, links it with each object, and executes a child process with a two-second timeout. It records source and object hashes, exact compile/link/run commands, exit codes, timings, expected/observed outcome, object metadata, symbols, and relocations. Across the matrix there were zero compile, link, or run failures, zero timeouts, and zero undefined object symbols. All eight official cases passed at both optimization levels.

Additional cases cover all twelve primitive types, fixed-width signed/unsigned boundaries, checked arithmetic edges, division/remainder errors, unit values, mutable slots, shadowing, forward and recursive calls, nested loops and transfers, short-circuit, and failure propagation. They are backend regression evidence, not additional official conformance cases.

An independent reproducibility run emitted the same source twice at O0 and twice at O2. Within each optimization level, raw LLVM IR, normalized object metadata, and object byte hashes matched; the harness returned 42 in all four runs. This establishes observed repeatability for those runs, not a general guarantee across machines or LLVM builds.

The official object inspection records COFF x86-64 metadata, sections, symbols, and relocations for all 16 official O0/O2 objects. For the sample below, an O0 object was 465 bytes, had four sections, no undefined symbols, and no relocations. `llvm-objdump` showed a store of 42 through the private result pointer, a zero success status, and `ret`; `llvm-nm` showed only the generated function and `@feat.00` as defined symbols.

### Example source and generated representation

Saenvar source:

```saenvar
const BASE: i32 = 20;
const TOTAL: i32 = BASE + 22;

fn main() -> i32 {
    return TOTAL;
}
```

Relevant Core IR (IDs are compilation-local):

```text
module source=89 bytes=86 pointer_width=Some(Bits64)
const %s0: i32 = Integer { ty: TypeId(2), value: Signed(20) }
const %s1: i32 = Integer { ty: TypeId(2), value: Signed(42) }
fn @main#2() -> i32 {
  bb0:
    %v0: i32 = const Integer { ty: TypeId(2), value: Signed(42) }
    return %v0
}
```

Unoptimized LLVM IR:

```llvm
; ModuleID = 'saenvar.core.module'
source_filename = "saenvar.core.module"
target datalayout = "e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-windows-msvc"

@__saenvar_const_0000000000000000 = private constant i32 20
@__saenvar_const_0000000000000001 = private constant i32 42

define i32 @__saenvar_fn_0000000000000002(ptr %0) {
bb0:
  store i32 42, ptr %0, align 4
  ret i32 0
}
```

Selected x86-64 disassembly:

```text
0000000000000000 <__saenvar_fn_0000000000000002>:
  0: c7 01 2a 00 00 00  movl $0x2a,(%rcx)
  6: 31 c0              xorl %eax,%eax
  8: c3                 retq
```

The private harness observed typed result `42`. The example is evidence of the test-only function call contract, not a standalone Saenvar executable. The corresponding raw O0 and optimized O2 LLVM text is preserved in `evidence/PHASE_1_5_CONSTANT_CHAIN_O0_RAW.ll` and `evidence/PHASE_1_5_CONSTANT_CHAIN_O2_OPTIMIZED.ll`, respectively. Their SHA-256 values are `5f049c5c3cbda7874e1cf11e2b68d42d8ec5aea26ea85987bbac9e965d60698f` and `c4dfeb8718a19e5f4263ff692b77ff0f4ce3eb9bc06451e26f099ad9995c77fa`.

## Validation results

All commands below used the locked workspace and offline mode. Feature-on commands explicitly enabled `saenvar-backend-llvm/llvm`; the feature-off commands verify LLVM independence.

| Validation | Feature off | LLVM feature on |
|---|---:|---:|
| `cargo check --workspace --all-targets --locked --offline` | PASS, exit 0 | PASS, exit 0 |
| `cargo test --workspace --all-targets --locked --offline` | 165 passed, exit 0 | 172 passed, 1 ignored, exit 0 |
| `cargo test --workspace --all-targets --release --locked --offline` | 165 passed, exit 0 | 172 passed, 1 ignored, exit 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | PASS, no warnings | PASS, no warnings |
| `cargo build --workspace --release --locked --offline` | PASS, exit 0 | PASS, exit 0 |
| `cargo tree --workspace --locked --offline` | no external packages | nine packages listed above |

Shared validation: `cargo fmt --all --check` passed. The ignored native integration test was explicitly run with the LLVM feature; it passed and produced the 132 native runs plus four reproducibility executions. `git diff --check` passed at the final audit. The negative wrong-prefix toolchain control failed as expected and is not counted as a backend validation failure.

Cargo was invoked from `.toolchains/rustup/toolchains/1.100.1-x86_64-pc-windows-msvc/bin/cargo.exe`. The process environment set `CARGO_HOME` to `.toolchains/cargo`, `RUSTUP_HOME` to `.toolchains/rustup`, `RUSTC`/`RUSTDOC` to the pinned toolchain, and `LLVM_SYS_221_PREFIX` to the selected LLVM distribution. For feature-enabled test processes, that distribution's `bin` directory was prepended to the child process PATH so Windows could load the selected `LLVM-C.dll`. The first feature-enabled test invocation omitted that process-local PATH entry and stopped with `STATUS_DLL_NOT_FOUND`; it was rerun with the pinned directory and passed in debug and release. These settings were process-local; no persistent or global settings changed.

Representative exact feature-enabled commands:

```powershell
cargo check --workspace --all-targets --locked --offline --features saenvar-backend-llvm/llvm
cargo test --workspace --all-targets --locked --offline --features saenvar-backend-llvm/llvm
cargo test --workspace --all-targets --release --locked --offline --features saenvar-backend-llvm/llvm
cargo clippy --workspace --all-targets --locked --offline --features saenvar-backend-llvm/llvm -- -D warnings
cargo build --workspace --release --locked --offline --features saenvar-backend-llvm/llvm
cargo test -p saenvar-backend-llvm --features llvm --test native_harness -- --ignored --nocapture
```

## Acceptance gates G01–G50

| Gate | Result | Evidence |
|---|---|---|
| G01 | PASS | Actual CHECKPOINT 005 HEAD and commit message recorded above. |
| G02 | PASS | Baseline SHA inventory created before implementation. |
| G03 | PASS | Baseline inventory has 379 unique baseline/manifest paths. |
| G04 | PASS | Owner scope decision file records bounded authorization. |
| G05 | PASS | ADR-0003/0005/0007 bounded adoption recorded; full ADRs remain open. |
| G06 | PASS | Eight-crate workspace builds with locked offline mode. |
| G07 | PASS | Dependency direction is acyclic: generic contract -> LLVM backend. |
| G08 | PASS | Default workspace tree has no external packages. |
| G09 | PASS | Unsafe denied outside the private LLVM FFI facade. |
| G10 | PASS | Backend checks source identity, Core IR, and target at entry. |
| G11 | PASS | Core IR verifier is rerun before LLVM lowering. |
| G12 | PASS | Preflight/capability checks reject unsupported cases. |
| G13 | PASS | Sole target and machine-derived data layout are explicit. |
| G14 | PASS | Pointer width and IR target properties are checked. |
| G15 | PASS | Twelve primitive mappings preserve exact type and signedness decisions. |
| G16 | PASS | Functions and calls, including forward/recursive calls, are exercised. |
| G17 | PASS | Constants and virtual slots are lowered and tested. |
| G18 | PASS | CFG blocks, branches, loops, break, and continue are tested. |
| G19 | PASS | Returns and unreachable control-flow structure are preserved. |
| G20 | PASS | Checked operations have explicit success/failure paths. |
| G21 | PASS | Arithmetic failure is a distinct private status with no normal result. |
| G22 | PASS | Short-circuit is represented through control flow and natively exercised. |
| G23 | PASS | Core IR order and call argument order are preserved in lowering. |
| G24 | PASS | LLVM module verification occurs before emission. |
| G25 | PASS | Lowering uses verified types and emits type-consistent LLVM IR in tests. |
| G26 | PASS | Core IR verifier checks availability; merge values are phi-lowered and exercised. |
| G27 | PASS | Malformed IR, source mismatch, and incompatible pointer width are rejected. |
| G28 | PASS | Source identity and spans remain attached through the generic request. |
| G29 | PASS | LLVM IR and object inspection are deterministic in repeated tests. |
| G30 | PASS | Operational caps and 20,000-term regression are covered. |
| G31 | PASS | All 165 feature-off tests still pass. |
| G32 | PASS | Seven feature-on backend tests and the native harness pass. |
| G33 | PASS | Feature-off/on check, fmt, Clippy, and release builds pass. |
| G34 | PASS | Debug and release suites pass with LLVM feature enabled. |
| G35 | PASS | Matrix remains 38 `PASS`, six `NOT_RUN`; only EXEC rows promoted. |
| G36 | PASS | All 60 manifest artifacts match original size and SHA-256. |
| G37 | PASS | `.gitattributes` SHA remains unchanged. |
| G38 | PASS | `git diff --check` and `git fsck --full --no-reflogs` pass. |
| G39 | PASS | Architecture, dependency, target, operation, unsafe, and conformance evidence recorded. |
| G40 | PASS | No Phase 1.6 files or work were started. |
| G41 | PASS | 56 unsafe blocks are confined to `ffi.rs`; inventory includes ownership notes. |
| G42 | PASS | Invalid source/IR/target/toolchain prefix cases reject cleanly. |
| G43 | PASS | All 165 prior tests pass feature-off in debug and release. |
| G44 | PASS | Feature-on backend tests and 132 native O0/O2 runs pass. |
| G45 | PASS | Formatter, Clippy, and release builds pass with warnings denied. |
| G46 | PASS | Debug/release feature-off and feature-on suites pass. |
| G47 | PASS | Manifest SHA/size verification is 60/60 with no changes. |
| G48 | PASS | Baseline identity, clean initial state, diff check, and Git fsck documented. |
| G49 | PASS | Rule registry, cases, matrix, ADR notes, and traceability agree. |
| G50 | PASS | Phase 1.6 was not started. |

## Files and evidence

The change set consists of workspace/summary updates, two backend crates, bounded ADR and conformance updates, architecture/authorization documents, and the inventories/matrices listed below. `PHASE_1_5_CHANGE_INVENTORY.csv` contains 42 records (13 modified baseline paths and 29 new deliverables); it intentionally omits its own self-hash.

- `PHASE_1_5_BASELINE_INVENTORY.csv` — initial paths, sizes, hashes, and state.
- `PHASE_1_5_NATIVE_RUN_MATRIX.csv` — 132 native O0/O2 executions with command/outcome fields.
- `PHASE_1_5_OBJECT_INSPECTION.csv` — 16 official O0/O2 object inspections.
- `PHASE_1_5_REPRODUCIBILITY.csv` — two generations per optimization level.
- `PHASE_1_5_OPERATION_MAPPING.csv` — Core IR to LLVM operation coverage.
- `PHASE_1_5_DEPENDENCY_INVENTORY.csv` — external package versions, licenses, checksums, purposes.
- `PHASE_1_5_TOOLCHAIN_INVENTORY.csv` — tool versions and selected local paths.
- `PHASE_1_5_UNSAFE_INVENTORY.csv` — unsafe boundary and review notes.
- `evidence/PHASE_1_5_CONSTANT_CHAIN_O0_RAW.ll` and `evidence/PHASE_1_5_CONSTANT_CHAIN_O2_OPTIMIZED.ll` — selected textual LLVM modules generated from the native constant-chain case.

## Limitations and risks

- This backend is experimental, uses one Windows/MSVC target, and does not establish general Windows support.
- The private status/out-pointer contract is not a public or stable ABI. No startup, linker driver, or standalone executable exists.
- Reproducibility was observed for the recorded source and local toolchain only; timestamps or other environments may affect binary identity.
- Unsafe FFI code remains necessary for LLVM C API calls. RAII and tests reduce known risks but are not proof that no memory safety issue exists.
- The nine optional third-party packages are used only when the LLVM feature is enabled. Their manifests/checksums/license metadata are recorded; redistribution or project licensing was not authorized.
- Operational caps and timeouts are practical controls, not formal complexity or resource-exhaustion guarantees.
- The official function-in-module test mode does not approve the future entry-point rule.

## Recommendation for Phase 1.6

Treat Phase 1.5 as a backend foundation only. Before adding a driver or standalone artifacts, separately authorize and specify entry-point/startup behavior, linker integration, executable/runtime responsibilities, deployment and DLL discovery, supported target scope, and the public/private boundary of failure reporting. Preserve the current generic contract and LLVM optionality while those decisions are reviewed.

No commit, tag, branch, remote, push, or Phase 1.6 implementation was performed.
