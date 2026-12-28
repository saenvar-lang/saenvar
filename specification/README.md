# Saenvar Specification

**Status: PARTIALLY APPROVED.** SR-LEX-001 through SR-LEX-008 and SR-SYN-001 through SR-SYN-008 are approved and implemented for Phases 1.0 and 1.1. SR-SCOPE-001 through SR-SCOPE-003 and SR-FN-001 through SR-FN-002 are approved and implemented for bounded Phase 1.2 name resolution and loop context. The remaining 23 rules remain proposed; type checking, constant evaluation, and reachability are not implemented.

## Core 0.1 candidate

- [CORE_0_1.md](CORE_0_1.md) defines the partially approved scope and its maturity boundaries.
- [RULE_REGISTRY.md](RULE_REGISTRY.md) assigns `SR-*` identifiers; 21 bounded lexical, syntactic, scope, and function rules are `APPROVED`, and the other 23 are `PROPOSED`.
- [grammar/](grammar/) contains the partially approved source, lexical, and bounded syntactic definitions; only the five named scope/function rules are approved semantically.
- [type-system/](type-system/) contains primitive types, type rules, conversions, and bindings.
- [execution-model/](execution-model/) contains expression, integer, scope, function, control-flow, and entry-point proposals.
- [memory-model/](memory-model/) and [profiles/](profiles/) define future-oriented boundaries; they do not claim a complete safety or profile implementation.
- [DIAGNOSTICS.md](DIAGNOSTICS.md) defines the adopted lexical/parser diagnostic IDs and remaining candidate diagnostic records.
- [CONFORMANCE_STRATEGY.md](CONFORMANCE_STRATEGY.md) gives the proposed review-to-validation flow.
- [../tests/conformance/](../tests/conformance/) contains 44 cases: eight lexical, eight syntactic, and five scope/function cases `PASS`; the remaining 23 are `NOT_RUN`.

## Existing conceptual references

[GLOSSARY.md](GLOSSARY.md) is a conceptual, non-normative vocabulary aid. The five RFCs remain `DRAFT`; ADR-0003 through ADR-0007 remain `PROPOSED`, while ADR-0002 selects Rust for the initial compiler implementation language only. See the [RFC review](../docs/design/RFC_REVIEW_PHASE_0_3.md), [Phase 0.4 approval package](../docs/decisions/PHASE_0_4_APPROVAL_PACKAGE.md), [Phase 1.0 owner approval scope](../docs/decisions/PHASE_1_0_OWNER_APPROVAL_SCOPE.md), and [Phase 1.1 owner approval scope](../docs/decisions/PHASE_1_1_OWNER_APPROVAL_SCOPE.md).

The candidate is not Saenvar's complete language vision and does not define generics, ownership, FFI, concurrency, complete runtime behavior, or freestanding startup. Specification status does not indicate implementation or conformance.
