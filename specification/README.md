# Saenvar Specification

**Status: PARTIALLY APPROVED.** The bounded rules for Phases 1.0 through 1.7 are approved within their documented scopes. This includes the type checker and bounded constant evaluation from Phase 1.3, runtime operations from Phase 1.5, executable entry validation from Phase 1.6, and four Core 0.1 safety-boundary rules from Phase 1.7. The rule registry contains 42 `APPROVED` and two `PROPOSED` rules; approval does not claim complete memory safety.

## Core 0.1 candidate

- [CORE_0_1.md](CORE_0_1.md) defines the partially approved scope and its maturity boundaries.
- [RULE_REGISTRY.md](RULE_REGISTRY.md) assigns `SR-*` identifiers; 42 rules are `APPROVED` within their bounded scopes, and two profile-related rules are `PROPOSED`.
- [grammar/](grammar/) contains the approved lexical and syntactic definitions and their semantic interfaces; current rule approvals and their bounded scopes are listed in the registry.
- [type-system/](type-system/) contains primitive types, type rules, conversions, and bindings.
- [execution-model/](execution-model/) contains expression, integer, scope, function, control-flow, and entry-point proposals.
- [memory-model/](memory-model/) and [profiles/](profiles/) define future-oriented boundaries; they do not claim a complete safety or profile implementation.
- [DIAGNOSTICS.md](DIAGNOSTICS.md) defines the adopted lexical/parser diagnostic IDs and remaining candidate diagnostic records.
- [CONFORMANCE_STRATEGY.md](CONFORMANCE_STRATEGY.md) gives the proposed review-to-validation flow.
- [../tests/conformance/](../tests/conformance/) contains 44 cases: 42 are `PASS` and two profile-related cases are `NOT_RUN`.

## Existing conceptual references

[GLOSSARY.md](GLOSSARY.md) is a conceptual, non-normative vocabulary aid. The five RFCs remain `DRAFT`; ADR-0003 through ADR-0007 remain `PROPOSED`, while ADR-0002 selects Rust for the initial compiler implementation language only. See the [RFC review](../docs/design/RFC_REVIEW_PHASE_0_3.md), [Phase 0.4 approval package](../docs/decisions/PHASE_0_4_APPROVAL_PACKAGE.md), [Phase 1.0 owner approval scope](../docs/decisions/PHASE_1_0_OWNER_APPROVAL_SCOPE.md), and [Phase 1.1 owner approval scope](../docs/decisions/PHASE_1_1_OWNER_APPROVAL_SCOPE.md).

The candidate is not Saenvar's complete language vision and does not define generics, ownership, FFI, concurrency, complete runtime behavior, or freestanding startup. Specification status does not indicate implementation or conformance.
