# Minimum Viable Compiler Proposal

**Status: PROPOSED. Milestones are planning gates, not implementation evidence or approved schedule.** Requirement IDs refer to the unmodified Phase 0.2 proposal in docs/design/REQUIREMENTS.md.

## Milestones

| Milestone | Proposed scope | Requirement mapping | Dependencies and exit evidence |
|---|---|---|---|
| MVC-01 — Frontend skeleton | Read source, tokenize, parse, produce AST, and report basic diagnostics. | TOOL-001, TOOL-002, DIAG-001; SPEC-001, SPEC-002 as governance gates. | First approve a tiny normative syntax subset and fixture expectations. Exit with valid/invalid parser cases, source spans, and bounded malformed-input behavior. |
| MVC-02 — Semantic core | Resolve symbols, define fundamental types and expressions, and reject implemented type errors. | LANG-001, TYPE-001, DIAG-001, SPEC-001, SPEC-002. | Requires approved expression/profile/type rules. Exit with paired valid and invalid semantic cases and diagnostics. |
| MVC-03 — Minimal native execution | Functions, arithmetic, elementary control flow, native object generation, linking, and one native program. | EXEC-001, PORT-001, LANG-001, TOOL-001, TOOL-002, DIAG-001, SPEC-001, SPEC-002. | Requires approved subset semantics, a selected target/ABI/backend, and a documented linker path. Verify object and executable artifacts and specified observable result. |
| MVC-04 — Resource and safety subset | Minimal lifetime and alias rules, explicit unchecked boundary, and documented allocation strategy. | MEM-001, MEM-002, SAFE-001, TYPE-001, SPEC-001, SPEC-002. | Requires approved RFC-0002/RFC-0004 rules and failure behavior. Exit with positive/negative lifetime and boundary cases and allocation-provider evidence. |
| MVC-05 — Experimental compiler qualification | Conformance of implemented semantics, diagnostics, declared target, artifact inspection, validation of each implemented rule, and explicit limitations. | The 12 first-experimental MUST requirements: LANG-001, TYPE-001, MEM-001, MEM-002, SAFE-001, EXEC-001, TOOL-001, TOOL-002, PORT-001, DIAG-001, SPEC-001, SPEC-002. | Requires approved normative rules, traceability, conformance suite, named host/target/toolchain/backend versions, completed validation, artifact evidence, and published limitations. This gate is not met by producing one executable. |
| MVC-06 — C interoperability and freestanding exploration | Evaluate C calls, minimal ABI contracts, explicit runtime dependencies, and first freestanding experiment. | TYPE-002, FFI-001, FFI-002, FFI-003, EXEC-002, EXEC-003, PORT-002, PORT-003, SPEC-003, SAFE-001. | Requires target-specific ABI and ownership/error rules plus startup/link design. Exit evidence includes cross-language calls/layout tests and freestanding symbol/map inspection. |

## Qualification boundary

MVC-03 demonstrates only that a narrow program can pass through a selected pipeline on a declared target. It does not establish the first experimental compiler as qualified. MVC-05 requires evidence for all 12 MUST requirements listed above, including semantic consistency, type rejection, resource rules, safety boundaries, target portability claim, diagnostics, and spec-to-test traceability. A MUST label is a proposed priority and does not itself prove completion.

## Future normative dependencies

Before any milestone implementation, each supported language rule needs an approved normative source and a conformance case. RFCs 0001–0004 must resolve the subset's semantics and resource/safety/execution boundaries; RFC-0005 is needed for MVC-06 C interoperability. Target, ABI, backend, linker, runtime, and diagnostic contracts need review through the proposed ADR process. The milestone order may change if experiments show a different dependency order.

No milestone dates, staffing commitments, code, tests, manifests, or acceptance results are created here.
