# Phase 1.7 — Core 0.1 Boundary Conformance and Safety-Claim Review

## Result

**PASS for the owner-authorized, bounded review.** The owner homologated SR-SAFE-001 through SR-SAFE-004 and CORE01-SAFE-001, CORE01-SAFE-002, CORE01-SAFE-003, and CORE01-SAFE-005. Their statuses are updated in the current rule registry and conformance matrix. SR-SAFE-005 / CORE01-SAFE-004 and SR-PROFILE-001 / CORE01-PROFILE-001 remain `PROPOSED` and `NOT_RUN` because profile semantics are not defined.

This result does not claim complete memory safety, prove absence of all safety issues, or constrain compiler-internal LLVM pointers, storage slots, host allocation, or backend FFI. It applies only to the evaluated Core 0.1 source-language subset and the claims reviewed in this phase.

## Baseline and preservation

The sanitized publication checkout remained on `main` at `b72cb5718a1e5aec6c61b6038ef8124b8ebf5e48`, with 347 tracked files and no staged changes. Its remote configuration was not changed. The development repository remained on `master` at `ddc43935c119335cd7008bba950546e7a330b29b`, with 412 tracked files, a clean working tree, and no remotes.

The Phase 0.5 manifest was rechecked using its `Path`, `Bytes`, and `SHA256` fields: 60 of 60 entries matched. `git fsck --full --no-reflogs` exited 0 in both repositories. The original repository retained its 18 previously documented dangling blobs. The publication checkout reported eight dangling blobs; no garbage collection was run and no claim is made here about their earlier count. `.gitattributes` is unchanged in both repositories. Historical Phase 1.5 and earlier reports were not edited.

## Evidence by approved rule and case

| Rule and case | Fixture and observed result | Coverage and limit |
|---|---|---|
| SR-SAFE-001 / CORE01-SAFE-001 | `fn main() -> unit { let p: pointer = 0; return; }` is rejected. Required `SAEN-PAR-002` Error covers `[27,34)` under `SR-SYN-005`. The parser also emits `SAEN-PAR-001` Error at `[27,27)` under `SR-SYN-005` and `[35,35)` under `SR-SYN-003`. The exact test asserts this complete set and no other diagnostic. | The two recovery diagnostics are accepted only for this fixture, as authorized. This does not create a general tolerance rule for conformance cases. The full grammar admits only integer, `bool`, and `unit` types; expression grammar has unary `!` and `-`, but no pointer/reference, address-of, or dereference production. The AST represents primitive type tokens and the corresponding expression forms only. The companion reference fixture is CORE01-SAFE-002. |
| SR-SAFE-001 and SR-SAFE-004 / CORE01-SAFE-002 | `fn use(x: ref<i32>) -> unit { return; }` is rejected with `SAEN-PAR-002` Error on `[10,13)` under `SR-SYN-002`. | This is a compound case: the unsupported reference type is rejected, and the reviewed Core 0.1, README, SECURITY, Foundations, Safety Boundaries, and release text does not claim complete memory safety. The fixture and documentation do not prove a general safety theorem. |
| SR-SAFE-002 / CORE01-SAFE-003 | `fn main() -> unit { let p = allocate(4); return; }` is rejected with exactly one `SAEN-SEM-002` Error on `[28,36)` under `SR-SCOPE-003`. | No language allocation primitive or standard library is defined. A positive semantic regression declares and calls an ordinary function named `allocate`; the name is not reserved. This does not constrain compiler host allocation or backend storage. |
| SR-SAFE-003 / CORE01-SAFE-005 | `fn main() -> unit { asm(); return; }` is rejected with exactly one `SAEN-SEM-002` Error on `[20,23)` under `SR-SCOPE-003`. | Grammar, AST, and Core IR forms were reviewed for volatile, atomic, assembly, and unchecked source operations. A positive semantic regression declares and calls an ordinary function named `asm`; the spelling is not reserved. This boundary concerns source-language operations, not backend FFI or implementation machinery. |

The diagnostic definitions classify `SAEN-PAR-001`, `SAEN-PAR-002`, and `SAEN-SEM-002` as errors. Byte spans above are half-open and refer to the ASCII fixtures. The published cases are single-fixture boundary checks; the positive regressions ensure `allocate` and `asm` remain ordinary names when declared. No parser or semantic implementation behavior was changed.

## Preserved tests and provenance

The two test sources were copied byte-for-byte from the isolated Phase 1.7 execution snapshot after their lengths and hashes matched the review evidence:

| File | Bytes | SHA-256 | Evidence source |
|---|---:|---|---|
| `compiler/frontend/parser/tests/safety_conformance_tests.rs` | 4040 | `CDBE555EC6DAB66D088F0C189C5A4B81561866EA613BBCD7A2ACC7B23C4617B6` | `target/phase17-execution/compiler/frontend/parser/tests/safety_conformance_tests.rs` |
| `compiler/semantic/tests/safety_conformance_tests.rs` | 2086 | `676D3D709789518B1BC404F86519A14275A0EDA36BC89CC31E180C5EABB54FAF` | `target/phase17-execution/compiler/semantic/tests/safety_conformance_tests.rs` |

The parser suite has three tests: SAFE-001, SAFE-002, and a scalar-type positive regression. The semantic suite has three tests: SAFE-003, SAFE-005, and the declared-`allocate`/`asm` positive regression. Both targeted suites passed in debug and release. The test sources remain unchanged from the verified snapshot.

## Validation environment and results

The published snapshot intentionally does not contain `.toolchains`. A first launcher invocation from that checkout stopped before Cargo because the pinned local `.toolchains` directory was unavailable; no Cargo test ran in that attempt, and the preflight log remains ignored under that checkout's `target/`. Validation then ran in a disposable copy at `target/phase17-validation/checkout`, created from the sanitized publication commit with the current documentation and test changes overlaid. Its `.toolchains` junction pointed to the existing isolated project toolchain; no toolchain was installed or modified. Build output and native harness writes remained in this disposable copy. Rust/Cargo 1.100.1, LLVM/Clang/LLD 22.1.8, Windows SDK 10.0.26100.0, and `x86_64-pc-windows-msvc` were selected. Commands below were invoked through `tools/saenvar-env.ps1` from that disposable copy.

| Validation | Command | Result |
|---|---|---|
| Workspace tests, feature off, debug | `.\tools\saenvar-env.ps1 test --workspace --all-targets --locked --offline` | Exit 0; 184 passed, 0 failed, 0 ignored; 24.0 s. |
| Workspace tests, feature off, release | `.\tools\saenvar-env.ps1 test --workspace --all-targets --release --locked --offline` | Exit 0; 184 passed, 0 failed, 0 ignored; 19.68 s. |
| Workspace tests, LLVM on, debug | `.\tools\saenvar-env.ps1 test --workspace --all-targets --features saenvar-driver/llvm --locked --offline` | Exit 0; 203 passed, 0 failed, 1 ignored; 45.9 s. |
| Workspace tests, LLVM on, release | `.\tools\saenvar-env.ps1 test --workspace --all-targets --release --features saenvar-driver/llvm --locked --offline` | Exit 0; 203 passed, 0 failed, 1 ignored; 39.5 s. |
| Targeted parser tests, debug | `.\tools\saenvar-env.ps1 test -p saenvar-parser --test safety_conformance_tests --locked --offline` | Exit 0; 3 passed. |
| Targeted parser tests, release | `.\tools\saenvar-env.ps1 test -p saenvar-parser --test safety_conformance_tests --release --locked --offline` | Exit 0; 3 passed. |
| Targeted semantic tests, debug | `.\tools\saenvar-env.ps1 test -p saenvar-sema --test safety_conformance_tests --locked --offline` | Exit 0; 3 passed. |
| Targeted semantic tests, release | `.\tools\saenvar-env.ps1 test -p saenvar-sema --test safety_conformance_tests --release --locked --offline` | Exit 0; 3 passed. |
| Workspace check, feature off | `.\tools\saenvar-env.ps1 check --workspace --all-targets --locked --offline` | Exit 0; 2.79 s. |
| Workspace check, LLVM on | `.\tools\saenvar-env.ps1 check --workspace --all-targets --features saenvar-driver/llvm --locked --offline` | Exit 0; 1.41 s. |
| Formatting | `.\tools\saenvar-env.ps1 fmt --all --check` | Exit 0; 0.97 s. |
| Clippy, feature off | `.\tools\saenvar-env.ps1 clippy --workspace --all-targets --locked --offline '--' -D warnings` | Exit 0; 3.46 s; no compiler warnings. |
| Clippy, LLVM on | `.\tools\saenvar-env.ps1 clippy --workspace --all-targets --features saenvar-driver/llvm --locked --offline '--' -D warnings` | Exit 0; 1.95 s; no compiler warnings. |
| Release build, feature off | `.\tools\saenvar-env.ps1 build --workspace --release --locked --offline` | Exit 0; 0.33 s. |
| Release build, LLVM on | `.\tools\saenvar-env.ps1 build --workspace --release --features saenvar-driver/llvm --locked --offline` | Exit 0; 0.29 s. |
| Dependency tree, feature off | `.\tools\saenvar-env.ps1 tree --workspace --locked --offline` | Exit 0; 0.22 s. |
| Dependency tree, LLVM on | `.\tools\saenvar-env.ps1 tree --workspace --features saenvar-driver/llvm --locked --offline` | Exit 0; 0.21 s. |
| Explicit ignored native harness | `.\tools\saenvar-env.ps1 test --package saenvar-backend-llvm --features llvm --locked --offline --test native_harness native_official_execution_matrix_o0_o2 '--' '--ignored' '--nocapture'` | Exit 0; 1 passed, 0 failed, 0 ignored; 37.78 s. |

The explicit harness generated 132 native matrix records (66 O0 and 66 O2): 16 official EXEC runs and 116 additional native regressions. Every record had compile, link, and run exit code 0, no timeout, and an observed outcome accepted by the harness assertions. Four repeatability rows (two generations at each O0/O2 optimization setting) passed. O0/O2 are backend optimization levels, not Saenvar execution profiles. The local matrix SHA-256 is `8C0C7C3A98F361DF0FD430B03130F8DEC3BA7D3B7CED1DF909699937D24EEB8E`; the reproducibility CSV SHA-256 is `2CFEF26B0EEC78D35AE0C6E8B57B9363BE4ADD8CFFA86C209A5D2C40D8FCAAFF`. These generated evidence files are local and ignored; they do not replace or overwrite published historical reports.

The results above are local only. No GitHub Actions run was triggered or claimed for this uncommitted documentation-and-test update.

## Checkpoint revalidation

The checkpoint repeated the complete validation in a fresh disposable copy at `target/phase17-checkpoint/checkout`, again based on the sanitized publication HEAD with all 13 proposed paths overlaid and the same existing `.toolchains` junction. All commands exited 0. The four full workspace test runs again produced 184 passed / 0 failed / 0 ignored feature-off, and 203 passed / 0 failed / 1 ignored with LLVM, in both debug and release. The targeted parser and semantic safety suites each passed 3/3 in debug and release.

| Rerun | Duration | Result |
|---|---:|---|
| Feature-off workspace test, debug | 19.98 s | 184 passed, 0 failed, 0 ignored |
| Feature-off workspace test, release | 17.13 s | 184 passed, 0 failed, 0 ignored |
| LLVM workspace test, debug | 69.74 s | 203 passed, 0 failed, 1 ignored |
| LLVM workspace test, release | 41.19 s | 203 passed, 0 failed, 1 ignored |
| Targeted parser debug / release | 0.23 s / 0.11 s | 3 passed in each run |
| Targeted semantic debug / release | 0.12 s / 0.12 s | 3 passed in each run |
| Check feature-off / LLVM-on | 2.60 s / 1.17 s | Both passed |
| Fmt | 0.73 s | Passed |
| Clippy feature-off / LLVM-on, warnings denied | 2.82 s / 1.69 s | Both passed, no compiler warnings |
| Release build feature-off / LLVM-on | 0.20 s / 0.16 s | Both passed |
| Cargo tree feature-off / LLVM-on | 0.09 s / 0.10 s | Both passed |
| Explicit native harness | 34.27 s | 1 passed, 0 failed, 0 ignored |

The repeated harness again produced 132 native rows with all compile/link/run exit codes 0, no timeouts, and all expected outcomes accepted; four repeatability rows passed. The revalidation matrix SHA-256 is `47A0FB478FDCD0B7B1FE144412282C3F09DC47AC53206DA4C71F0EC5826A65D3`; its reproducibility CSV SHA-256 is `2CFEF26B0EEC78D35AE0C6E8B57B9363BE4ADD8CFFA86C209A5D2C40D8FCAAFF`. The prior run's matrix hash above identifies that earlier run; both runs are kept in separate ignored validation copies.

## Official status after homologation

| Record | Before this phase | After this phase |
|---|---:|---:|
| Official cases | 38 `PASS`, 6 `NOT_RUN` | 42 `PASS`, 2 `NOT_RUN` |
| Rules | 38 `APPROVED`, 6 `PROPOSED` | 42 `APPROVED`, 2 `PROPOSED` |

Remaining: SR-SAFE-005 / CORE01-SAFE-004 and SR-PROFILE-001 / CORE01-PROFILE-001. The historical Phase 1.5 37/7 counts remain unchanged in that report and its contemporaneous materials.

## Files changed

1. `CHANGELOG.md`
2. `README.md`
3. `ROADMAP.md`
4. `docs/design/TRACEABILITY_MATRIX.md`
5. `docs/reports/PHASE_1_7_REPORT.md` (this report)
6. `specification/CORE_0_1.md`
7. `specification/README.md`
8. `specification/RULE_REGISTRY.md`
9. `tests/conformance/CORE_0_1_CASES.md`
10. `tests/conformance/CORE_0_1_MATRIX.csv`
11. `tests/conformance/README.md`
12. `compiler/frontend/parser/tests/safety_conformance_tests.rs` (preserved test source)
13. `compiler/semantic/tests/safety_conformance_tests.rs` (preserved test source)

No source implementation, workflow, Cargo manifest, lockfile, tag, release, original development file, or remote setting was changed. The working changes are not staged, committed, or pushed. No Phase 1.8 work was started.
