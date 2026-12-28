# Conformance Strategy Proposal

**Status: PROPOSED. No normative language rule or test fixture is defined by this document.**

## Purpose and gate

Conformance cases will make approved specification rules observable as compiler acceptance, rejection, diagnostics, or runtime results. An RFC example is illustrative and is not automatically a conformance test. Implementation may begin only against an approved normative rule and its required conformance case, subject to the project's governance decision.

## Identifier convention proposal

Reserve a category-prefixed identifier for each normative rule, such as LANG-RULE-0001, MEM-RULE-0001, or SAFE-RULE-0001. The convention is illustrative, not official. A registry should record the rule text, source revision, status, related requirements, and superseding identifier. IDs must remain unique and not be reused after withdrawal. Explanatory notes should be marked separately from normative text.

## Fixture organization proposal

Future test data could use directories named by normative rule ID and cases with explicit expected outcome, for example a passing source case, a compile-time rejection case with expected diagnostic ID, or a runtime result case. A fixture manifest may later record target, ABI, profile, compiler options, expected artifacts, and required external services. This proposal does not establish a source grammar, filename syntax, file format, runner, or repository layout.

Each case should state:

- The rule and specification revision under test.
- Whether it is a positive, negative, diagnostic, or runtime case.
- Required target/environment and any platform-dependent assumptions.
- Expected compiler phase and observable result.
- Whether execution requires libraries or runtime support.
- Known exclusions and reason the case is relevant.

Negative cases should fail for the intended rule rather than an unrelated parse or toolchain error. Runtime cases should define observable behavior and permitted environmental variation. Cross-target cases should not assert identical binaries when only semantic equivalence is required.

## Coverage and reporting

For an experimental subset, report rule-to-case coverage and distinguish missing cases, unimplemented rules, skipped target cases, and failed validation. A passing test suite establishes evidence for executed cases only; it does not prove all language behavior or memory safety. Compiler outputs should be inspected where object format, symbols, relocations, or runtime dependencies form part of a rule.

## Current state

All rule IDs suggested here are examples. No normative specification has been approved, and no conformance fixtures, runner, or implementation exist. Future governance must decide how specification revisions and expected diagnostic identifiers are managed.
