# Technology recommendation — Phase 0.5

**Status at Phase 0.5 close: PROPOSED for owner approval; no ADR or RFC was accepted by this document.** Phase 1.0 later approved Rust as the initial compiler implementation language in ADR-0002 only. This historical recommendation does not approve a backend, target, or RFC.
**Evidence cutoff:** 2026-12-26.

## Recommendation

**Recommended outcome: continue with Rust and investigate LLVM further.** The experimental combination has now worked on this host: a Rust program called the external LLVM 22.1.8 C API through `llvm-sys`, created and verified modules, emitted Windows x86-64 COFF, and produced PE executables. All 15 lowering experiments produced their expected result at O0 and O2, including a real LLVM `default<O2>` module pipeline. Two independently clean builds both ran the return-42 PE successfully.

This is sufficient evidence to continue the combination as an experimental direction. It is not evidence to accept ADRs 0002–0007, approve the language rules, qualify a complete compiler, promise the full Saenvar runtime model, or establish freestanding support.

## ADR reassessment

| ADR | Current recommendation | Evidence and qualification |
|---|---|---|
| ADR-0002 — Compiler implementation language | At Phase 0.5 close, keep Rust as the leading candidate for owner review; Phase 1.0 has since approved this choice in a bounded scope | Rust 1.100.1 with MSVC passed the Phase 0.5 checks, and the Phase 1.0 lexer passed its own checks. This says nothing conclusive about large-compiler maintainability, team productivity, or self-hosting. |
| ADR-0003 — Initial code generation backend | Continue evaluating LLVM 22.1.8 | Direct C API context/module/type/function/CFG construction, verification, target/data-layout setup and COFF emission all ran. `llvm-sys` default linking was not straightforward on MSVC: static metadata requested missing `xml2s.lib`, and its dynamic mode is unsupported for MSVC. The probe uses `no-llvm-linking` and explicit `LLVM-C.lib`/`LLVM-C.dll` linkage. The workaround is real direct integration, and a production dependency/build strategy still needs design review. |
| ADR-0004 — Intermediate representation strategy | Retain a Saenvar-owned typed semantic representation; add CFG lowering where it earns its cost | Direct hand-built LLVM modules covered constants, checked integer operations, calls, branches, and a phi loop. No Saenvar parser or production IR exists. This validates selected backend primitives, not an IR design. |
| ADR-0005 — Initial compilation target | Keep Windows x86-64 hosted as the first target candidate | `x86_64-pc-windows-msvc` COFF and PE were emitted/linked; the PE process returned 42. It used a custom entry and `/nodefaultlib`; this is a narrow experiment, not qualification of a conventional CRT startup, C ABI, or all Windows runtime requirements. |
| ADR-0006 — Runtime and library boundaries | Keep language semantics, compiler helpers, libraries, platform services, and optional runtime distinct | The sample PE had no import table or CRT and used a direct custom entry. It still relies on Windows loader/process behavior. The LLVM generator itself imports local `LLVM-C.dll`. No freestanding claim follows. |
| ADR-0007 — Compiler modularity/backend interface | Keep backend implementation behind an internal boundary with explicit capability checks | The probe explicitly rejects EXP-014 before LLVM emission. Results survived O0 and O2 in all implemented cases. No second backend was tried; replacing LLVM is not demonstrated as simple. |

## Integration approach assessment

- **Low-level `llvm-sys`: selected for the experiment.** It exposes LLVM's C API closely, provides strict-version matching, and made target/version behavior visible. It also exposes pointer-heavy APIs and requires explicit lifecycle discipline. The crate's normal MSVC linking route was not directly usable with this archive, so the probe links `LLVM-C.lib` itself through a local `build.rs` while retaining the binding and version checks.
- **Higher-level Inkwell: deferred.** Its project describes a safer typed wrapper around `llvm-sys` and lists support through LLVM 23. It could reduce boilerplate but adds a wrapper dependency and its own version/feature compatibility surface. It was not installed or tested in this phase; no compatibility or maintenance result is claimed.
- **Handwritten Rust declarations for the C API: not selected.** This would avoid `llvm-sys` but require maintaining function signatures, enum values, and pointer ownership manually. That is a poor trade for this probe when a version-matched binding is available.
- **External LLVM tools: useful for inspection, not the primary integration.** `llvm-readobj`, `llvm-objdump`, and `llvm-nm` inspected artifacts. Merely invoking `llc`/`opt` as subprocesses would not demonstrate programmatic direct API integration and was not substituted for it.

## Contingencies

1. Before any implementation phase, evaluate whether the C API import-library bridge can be made reproducible with the chosen LLVM distribution or whether LLVM must be built locally from official source.
2. If production maintenance of `llvm-sys` + the MSVC bridge is unacceptable, compare a higher-level binding and another backend in a separately approved experiment.
3. If Windows hosted startup/ABI needs exceed this prototype, revisit the first target independently; do not auto-switch to Linux or Cranelift.
4. If a semantic probe fails under the optimized pipeline, pause approval and revise the lowering/contract before expanding implementation.

## Scope and evidence limitations

The experiment uses one Windows host and tiny hand-built modules. It supplies no benchmark, comparative performance claim, security proof, full ABI or FFI proof, C interoperability test, freestanding result, target matrix, multi-backend comparison, or compiler qualification. At the Phase 0.5 cutoff all five RFCs and ADRs 0002–0007 were pending. At the Phase 1.0 cutoff, only ADR-0002 and SR-LEX-001 through SR-LEX-008 have since been approved; the remaining rules and 36 remaining conformance cases remain proposed/`NOT_RUN`.
