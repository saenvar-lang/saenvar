# Saenvar Core 0.1 Conformance Cases

**Status: PARTIALLY EXECUTED.** The files define the 44 Core 0.1 cases. Phases 1.0 through 1.7 execute 42 cases within bounded lexical, syntactic, semantic, type, operation, entry-point, and safety-boundary scopes. Two profile-related cases remain `NOT_RUN` because profile semantics are not defined.

## Files and identifiers

- [CORE_0_1_CASES.md](CORE_0_1_CASES.md) gives each conceptual input, expected result, diagnostic, rule, requirement, and milestone.
- [CORE_0_1_MATRIX.csv](CORE_0_1_MATRIX.csv) gives the same 44 case relationships in a tabular format.
- Rule identifiers are in [RULE_REGISTRY.md](../../specification/RULE_REGISTRY.md). Every case has a corresponding candidate `SR-*` rule.

## Status

The matrix records 42 `PASS` cases and two `NOT_RUN` cases (`CORE01-SAFE-004` and `CORE01-PROFILE-001`). Those two cases require profile definitions that remain outside the approved scope. Runtime observations are limited to the specific native test cases and target documented in the Phase 1.5 and 1.6 reports.

## Category coverage

| Category | Case count | Minimum requested |
|---|---:|---:|
| Lexer | 8 | 8 |
| Parser | 8 | 8 |
| Types and semantic analysis | 8 | 8 |
| Expressions and execution | 8 | 8 |
| Scopes and functions | 6 | 4 |
| Safety and negative boundaries | 6 | 4 |
| **Total** | **44** | **40** |

Conformance tests assert the properties listed by each case, including symbol resolution, diagnostic codes and spans, parser recovery, and the exact approved rejection fixtures. A passed case supports only its stated bounded rule and does not establish complete memory safety or conformance to the whole Core 0.1 proposal.

## Future runner expectations

An eventual harness should store source inputs as data files outside this phase, name compiler/spec revisions and target where relevant, compare stable diagnostics rather than relying only on prose, and separate compile-time rejection from runtime results. It should verify that rejected programs produce no usable artifact. No file format or runner is selected here.
