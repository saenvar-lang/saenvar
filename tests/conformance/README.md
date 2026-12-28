# Saenvar Core 0.1 Conformance Cases

**Status: PARTIALLY EXECUTED.** The files define the 44 Core 0.1 cases. Lexer and parser integration tests execute the 16 authorized lexical and syntactic cases. Phase 1.2 semantic tests execute five approved scope/function cases for name resolution and loop context; they do not validate types or provide a compiler driver.

## Files and identifiers

- [CORE_0_1_CASES.md](CORE_0_1_CASES.md) gives each conceptual input, expected result, diagnostic, rule, requirement, and milestone.
- [CORE_0_1_MATRIX.csv](CORE_0_1_MATRIX.csv) gives the same 44 case relationships in a tabular format.
- Rule identifiers are in [RULE_REGISTRY.md](../../specification/RULE_REGISTRY.md). Every case has a corresponding candidate `SR-*` rule.

## Status

The eight lexical, eight syntactic, and five scope/function cases are `PASS`. The other 23 cases remain `NOT_RUN`. `EXPECTED_ACCEPT` and `EXPECTED_REJECT` in those remaining rows describe unexecuted expectations. Runtime outcomes such as `ArithmeticFailure` and nontermination are semantic proposals, not observations.

## Category coverage

| Category | Proposed count | Minimum requested |
|---|---:|---:|
| Lexer | 8 | 8 |
| Parser | 8 | 8 |
| Types and semantic analysis | 8 | 8 |
| Expressions and execution | 8 | 8 |
| Scopes and functions | 6 | 4 |
| Safety and negative boundaries | 6 | 4 |
| **Total** | **44** | **40** |

Phase 1.2 conformance asserts resolved symbol identities, namespace, diagnostic codes and spans, and loop-target results for the five passed cases. An accepted result means only that the authorized semantic subset completed; it does not establish type correctness or executable behavior.

## Future runner expectations

An eventual harness should store source inputs as data files outside this phase, name compiler/spec revisions and target where relevant, compare stable diagnostics rather than relying only on prose, and separate compile-time rejection from runtime results. It should verify that rejected programs produce no usable artifact. No file format or runner is selected here.
