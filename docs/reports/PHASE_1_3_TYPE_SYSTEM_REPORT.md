# Phase 1.3 — Type System & Static Semantic Validation Report

**Result: PASS.** The bounded Phase 1.3 implementation and all 36 acceptance gates below have evidence. This result approves only the authorized static type, constant-expression, and structural-reachability subset.

## Executive summary

Phase 1.3 adds the internal `saenvar-types` crate. It checks the 12 Core 0.1 primitive types, contextual integer literals, exact compatibility, operator signatures, binding mutability, function calls, return types and completeness, structural reachability, and eligible constant initializers. The checker consumes validated, source-linked lexer, parser, and semantic outputs and produces typed side tables without modifying the AST.

The existing 116 workspace tests remain passing. The full workspace has 142 passing tests in both debug and release. The eight official type cases and `CORE01-FN-003` pass. Together with the 21 prior passing cases, the conformance matrix has 30 `PASS` and 14 `NOT_RUN` entries. Checked arithmetic is exercised only by constant evaluation; runtime execution rules remain proposed.

No commit, tag, remote, or push was created. Work did not advance to Phase 1.4.

## Baseline and integrity

- CHECKPOINT 003 baseline: `5b72e0ebb43ab8d2cb62ca41ef59f07f40ed8d39`.
- Branch: `master`; the initial working tree was clean; the baseline had 262 tracked files and no remote.
- Baseline `git fsck --full --no-reflogs` exited 0. This checkpoint also reports five dangling blobs; they are preserved and no garbage collection is run: `76c05adfe1ab228cb93580574a3a08268828afd0`, `a1d093c54cb25c1348d4fcf0961393d2d94bd4f5`, `3931bd671e96f75a05f397515eeac282d60d2691`, `0357c969f454ed8b0e743736c20962c8a62e04aa`, and `ea9f7db14590742e83732f7e2dd7edead6d2ae5f`. No dangling commit/tree or repository corruption was found.
- `docs/reports/PHASE_1_3_BASELINE_INVENTORY.csv` records SHA-256, byte size, and Git state for 320 unique baseline paths (262 tracked paths plus all 60 Phase 0.5 manifest paths, with overlaps deduplicated).
- All 60 entries in `experiments/phase_0_5/evidence/ARTIFACT_MANIFEST.csv` were rechecked by file size and SHA-256: 60/60 matched.
- `.gitattributes` remains byte-identical to the baseline: SHA-256 `ece22bb46f29649693acc9cc5a51a331c2b24156861ba65ccef62be96c6bfa2c`.
- The Phase 1.0–1.2 behavior, tests, reports, experimental artifacts, and isolated toolchain were preserved. The shared lexer diagnostic enum was extended additively with the authorized stable identifiers. Phase 0.5 artifacts were not edited.

## Authorized scope

The owner approval in `docs/decisions/PHASE_1_3_OWNER_APPROVAL_SCOPE.md` adopts only SR-TYPE-001 through SR-TYPE-008 and SR-FN-003. The other 21 previously approved rules remain approved. The registry now has 30 approved rules and 14 `PROPOSED` rules.

Checked arithmetic, division and remainder behavior, and boolean short-circuit are applied only while evaluating eligible constants under SR-TYPE-008. SR-EXEC-001 through SR-EXEC-007 remain `PROPOSED`; their runtime behavior and official cases are not validated. SR-EXEC-008, SR-SAFE-001 through SR-SAFE-005, and SR-PROFILE-001 also remain `PROPOSED`. No complete RFC or pending technology ADR was approved.

## Architecture implemented

`saenvar-types` depends only on `saenvar-lexer`, `saenvar-ast`, `saenvar-parser`, and `saenvar-sema`. `cargo tree --workspace --locked --offline` shows only these five internal workspace packages and no external package. The crate uses `#![forbid(unsafe_code)]` and contains no unsafe block.

The type-check entry point accepts one `Source`, `LexOutput`, `ParseOutput`, `SemanticOutput`, and explicit `TargetProperties`. It checks matching source identities, UTF-8 and source-backed spans, complete token/EOF and parser results, semantic status, AST references, symbol/scope IDs, resolution entries, and loop-target records. `Incomplete` semantic output is accepted only for the exact `Deferred(ConstantInitializerCall)` case; each such call is then rejected under SR-TYPE-008. Other failures and deferred reasons block the check.

`TypeCheckOutput` is tied to the input source and tree. It contains symbol and expression type tables, verified function signatures, evaluated constant values, statement reachability, preserved upstream diagnostics, local diagnostics, structured expected/observed type details, status, and an optional fatal failure. Its states are `Complete`, `Errors`, `Blocked`, and `Failed`. `Complete` reports completion of this authorized static pass and does not assert executable validity or runtime behavior.

Expression typing, block-flow summaries, and constant evaluation use bounded iterative worklists. All operands receive static type checks even when constant boolean evaluation skips one operand. Statements marked unreachable remain in the AST and receive type checking.

## Implemented behavior

- **Primitive types:** `i8/i16/i32/i64`, `u8/u16/u32/u64`, `isize/usize`, `bool`, and `unit`. Integer domains are mathematical ranges, separate from host layout. `isize` and `usize` use explicit 16-, 32-, or 64-bit properties and never query host `usize`.
- **Contextual literals:** decimal magnitudes are checked before a type is selected; default `i32`, contextual ranges, signed minimum, unsigned maximum, and out-of-domain values are handled without truncation. The signed-minimum exception passes through groups only.
- **Compatibility and operators:** typed values require exact type identity. No numeric promotions, implicit conversions, casts, or truthiness were added. Conditions and operator operands follow the approved signatures.
- **Bindings and calls:** only initialized `var` locals are assignable. Function signatures are collected before body checking, so forward calls and recursion use the resolved function identity. Arity, argument types, and call result types are checked.
- **Returns and reachability:** non-unit fallthrough is rejected using structural summaries. `while` does not guarantee a return. Each statement after an unconditional transfer receives SAEN-SEM-008 as a warning, while its types are still checked.
- **Constants:** earlier constants and the approved literal, grouping, unary, binary, comparison, equality, and logical forms are evaluated in source order. Arithmetic is checked against the declared domain. Calls and checked arithmetic failures use SAEN-TYP-008. Constant `&&`/`||` evaluation short-circuits after static checking visits both operands.

## Crate tree

```text
compiler/semantic/types/
├── Cargo.toml
├── README.md
├── src/
│   ├── bindings.rs
│   ├── calls.rs
│   ├── const_eval.rs
│   ├── contextual_typing.rs
│   ├── diagnostics.rs
│   ├── integer_domain.rs
│   ├── lib.rs
│   ├── limits.rs
│   ├── literals.rs
│   ├── operators.rs
│   ├── primitive.rs
│   ├── reachability.rs
│   ├── returns.rs
│   ├── target_properties.rs
│   ├── type_checker.rs
│   └── type_id.rs
└── tests/
    ├── binding_tests.rs
    ├── call_tests.rs
    ├── conformance_tests.rs
    ├── constant_tests.rs
    ├── expression_tests.rs
    ├── literal_tests.rs
    ├── primitive_tests.rs
    ├── reachability_tests.rs
    ├── resource_tests.rs
    ├── return_tests.rs
    └── support.rs
```

## Test and conformance results

The isolated toolchain is Rust 1.100.1 (`rustc 1.100.1 (20ddd0171 2026-11-25)`) and Cargo 1.100.1 (`cargo 1.100.1 (3acc79c0c 2026-11-05)`). Commands ran offline with the existing `.toolchains` installation and a locked workspace.

| Command | Exit | Result | Observed duration |
|---|---:|---|---:|
| `cargo check --workspace --all-targets --locked --offline` | 0 | Pass; no warnings | 1.590 s |
| `cargo test --workspace --all-targets --locked --offline` | 0 | 142 passed, 0 failed | 6.481 s |
| `cargo test --workspace --all-targets --release --locked --offline` | 0 | 142 passed, 0 failed | 6.344 s |
| `cargo fmt --all --check` | 0 | Pass | 0.386 s |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | Pass; warnings denied | 0.801 s |
| `cargo build --workspace --release --locked --offline` | 0 | Pass | 0.109 s |
| `cargo tree --workspace --locked --offline` | 0 | Five internal packages; no external dependencies | 0.046 s |

The 26 new tests cover primitive and pointer-width domains; literal boundaries and contextual propagation; exact operators and compatibility; mutable and immutable bindings; call arity and forward/mutual recursion; return completeness; unreachable statements still receiving type diagnostics; constant eligibility and checked arithmetic; invalid frontend/semantic records; large expressions; and very long decimal literals.

| Official cases added in this phase | Result | Evidence asserted |
|---|---|---|
| CORE01-TYP-001 | PASS | Contextual `i8` signed-minimum literal accepted. |
| CORE01-TYP-002 | PASS | Uncontextualized `2147483648` rejected with SAEN-TYP-003 at the literal. |
| CORE01-TYP-003 | PASS | Typed `i32` value used as `i64` rejected with SAEN-TYP-001 at the reference. |
| CORE01-TYP-004 | PASS | Integer condition rejected with SAEN-TYP-006 at the condition. |
| CORE01-TYP-005 | PASS | Immutable `let` reassignment rejected with SAEN-SEM-004 at the target. |
| CORE01-TYP-006 | PASS | Argument mismatch and missing argument variants checked with SAEN-TYP-007 and SAEN-SEM-003; arity span asserted. |
| CORE01-TYP-007 | PASS | Non-unit fallthrough rejected with SAEN-SEM-007 at the function body. |
| CORE01-TYP-008 | PASS | Constant-initializer call rejected with SAEN-TYP-008 at the call. |
| CORE01-FN-003 | PASS | Unreachable statement warned with SAEN-SEM-008 and its `true` initializer still rejected with SAEN-TYP-001. |

The matrix preserves the eight lexical, eight syntactic, and five Phase 1.2 semantic cases as `PASS`. It marks only the eight TYP cases and FN-003 as new `PASS`; the remaining 14 cases are still `NOT_RUN`. No execution, safety, or profile case was promoted.

## Gate matrix G01–G36

| Gate | Result | Evidence |
|---|---|---|
| G01 | PASS | Actual CHECKPOINT 003 SHA verified on `master`. |
| G02 | PASS | Baseline inventory records 320 paths with SHA-256 and state; 60 manifest entries revalidated. |
| G03 | PASS | Existing suite preserved; full suite passes 142/142 in both profiles. |
| G04 | PASS | Owner scope and consistency review approve only nine authorized rules. |
| G05 | PASS | `saenvar-types` integrated into the acyclic workspace dependency graph. |
| G06 | PASS | Invalid and incomplete source, lexical, syntax, AST, and semantic inputs are blocked. |
| G07 | PASS | Primitive domains and boundary tests cover signed and unsigned widths, including 64-bit extrema. |
| G08 | PASS | `isize`/`usize` use explicit 16/32/64-bit properties independent of the host. |
| G09 | PASS | Literal contexts, `i32` default, grouping, and negative-minimum exception are tested. |
| G10 | PASS | Representative minima/maxima for every fixed width and target-sized width are tested. |
| G11 | PASS | Out-of-domain literals emit the documented range diagnostic. |
| G12 | PASS | Exact compatibility rejects implicit conversion; no cast was added. |
| G13 | PASS | Arithmetic, logical, relational, and equality signatures are statically checked. |
| G14 | PASS | `if`/`while` conditions require `bool`. |
| G15 | PASS | Initialization and `let`/`var` assignment permission are checked. |
| G16 | PASS | Direct-call arity uses SAEN-SEM-003. |
| G17 | PASS | Argument type and contextual literal checks are covered. |
| G18 | PASS | Returned values are checked against function results. |
| G19 | PASS | Structural non-unit return completeness is checked; loops do not guarantee return. |
| G20 | PASS | Statements after unconditional transfers are structurally marked unreachable. |
| G21 | PASS | The official unreachable statement also produces its type mismatch diagnostic. |
| G22 | PASS | Ineligible constant calls are rejected; no other deferred semantic state is accepted. |
| G23 | PASS | Eligible earlier-constant expressions evaluate to typed values. |
| G24 | PASS | Overflow, underflow, zero division/remainder, signed-minimum edge cases, truncation, remainder sign, and short-circuit are tested. |
| G25 | PASS | Side tables are indexed by source AST/Symbol IDs and invalid input maps are blocked. |
| G26 | PASS | Official diagnostic codes, severities, and representative primary spans are asserted. |
| G27 | PASS | Explicit record, worklist, diagnostic, and constant-step ceilings are documented and adverse inputs tested. |
| G28 | PASS | CORE01-TYP-001 through CORE01-TYP-008 pass. |
| G29 | PASS | CORE01-FN-003 passes with both warning and type error evidence. |
| G30 | PASS | All 21 previously passing official cases remain passing. |
| G31 | PASS | Exactly 14 remaining cases are `NOT_RUN`. |
| G32 | PASS | Debug and release each pass 142 tests. |
| G33 | PASS | Check, fmt, Clippy, and release build all exit 0 offline. |
| G34 | PASS | Cargo tree has no third-party packages; the new crate forbids unsafe Rust and contains no unsafe block. |
| G35 | PASS | No runtime, HIR/MIR, IR, backend, entry-point, ABI, or code-generation implementation was added. |
| G36 | PASS | Rule registry, diagnostics, conformance matrix, traceability, docs, and baseline evidence updated consistently. |

## Resource limits

The type crate uses operational caps of 1,000,000 combined records, 1,000,000 explicit worklist entries, 10,000 diagnostics, and 1,000,000 total constant-evaluation steps per analysis. Decimal scans use validated source bytes and checked magnitude accumulation; they do not copy an unbounded secondary integer spelling. The checks are bounded and iterative in the covered paths. These limits are not a formal complexity proof or a guarantee against process-wide memory exhaustion.

## Limitations and risks

- No native target, pointer layout, ABI, or calling convention is selected. Pointer-width test properties do not constitute target approval.
- No runtime arithmetic behavior is implemented or validated. Compile-time use of checked operations does not promote any SR-EXEC rule.
- Constant evaluation is restricted to the authorized expression subset and source-ordered constants; this is not a general interpreter.
- There is no entry-point validation, full inference, conversion, ownership, borrowing, HIR/MIR, IR, backend, linker, runtime, or code generation.
- A `Complete` type result means this bounded pass found no errors; it does not certify semantic behavior outside the approved rules.
- Resource caps and fallible reservations reduce input-driven growth but do not establish absolute memory safety or prove absence of all process-level exhaustion.
- Fourteen official cases remain `NOT_RUN`, including runtime execution, safety, and profile cases.

## Relevant hashes

| Path | SHA-256 |
|---|---|
| `.gitattributes` | `ece22bb46f29649693acc9cc5a51a331c2b24156861ba65ccef62be96c6bfa2c` |
| `Cargo.lock` | `ddbc7807b31bc79f4338e6bc92ca117a4e0bdeeaf38a6a78ad0bb2127110c9ce` |
| `compiler/semantic/types/src/type_checker.rs` | `7b3ab46e102567ea79d82cb771f4725dd41ab49e005c059aab610b8982452aa3` |
| `compiler/semantic/types/src/integer_domain.rs` | `9f4dad7fca5d94ecca0b6810f6aa938e1c15d4a4268512c3a6bae1e4047dad89` |
| `tests/conformance/CORE_0_1_MATRIX.csv` | `d3beab4ab95b7b3ee8f832cff80085cc4f9b0d04233416132852c461ef8f1a0c` |
| `docs/reports/PHASE_1_3_BASELINE_INVENTORY.csv` | `a38061f2948e23586f3a067fcf991e98736652e16e73a4e1e987c4a193e132fc` |

## Files changed

Existing files updated: `Cargo.toml`, `Cargo.lock`, `README.md`, `ROADMAP.md`, `CHANGELOG.md`, `compiler/frontend/lexer/src/diagnostic.rs`, `docs/architecture/COMPILER_ARCHITECTURE.md`, `specification/RULE_REGISTRY.md`, `specification/DIAGNOSTICS.md`, `docs/design/TRACEABILITY_MATRIX.md`, and `tests/conformance/CORE_0_1_MATRIX.csv`.

New files: all files under `compiler/semantic/types/`; `docs/decisions/PHASE_1_3_OWNER_APPROVAL_SCOPE.md`; `docs/architecture/PHASE_1_3_IMPLEMENTATION_PLAN.md`; `docs/architecture/TYPE_SYSTEM_ARCHITECTURE.md`; `docs/architecture/CONSTANT_EVALUATION_MODEL.md`; `docs/architecture/STATIC_CONTROL_FLOW_MODEL.md`; `docs/reports/PHASE_1_3_BASELINE_INVENTORY.csv`; and this report.

## Recommendations for a separately authorized Phase 1.4

Review and authorize a distinct plan for an intermediate representation and lowering boundary. Carry forward the source, AST, semantic, and type result identities as explicit inputs. Do not treat this phase's `TypeCheckOutput` as a HIR/MIR contract. Keep target and runtime behavior, including the still-proposed execution and entry-point rules, behind separate specification and owner-approval gates.
