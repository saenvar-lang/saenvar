# Saenvar Core 0.1 Naming Conventions

**Status: PROPOSED.** These are source-style recommendations, not additional grammar restrictions.

## Identifier rules

Core 0.1 identifiers are ASCII and case-sensitive. The grammar is defined in [LEXICAL_GRAMMAR.md](LEXICAL_GRAMMAR.md). `main` is an ordinary identifier with a special role only when selecting an executable entry function.

## Style recommendations

| Name kind | Proposed style | Example |
|---|---|---|
| Functions and local bindings | lower_snake_case | `sum_values`, `result` |
| Parameters | lower_snake_case | `left`, `limit` |
| Top-level constants | UPPER_SNAKE_CASE | `MAX_COUNT` |
| Primitive types | fixed lowercase spelling | `i32`, `bool`, `unit` |

Style violations are not compile errors in Core 0.1. An identifier beginning with `_` is permitted; unused-name policy is deferred to diagnostics/tooling. Leading underscores have no privacy or compiler-intrinsic meaning.

## Unicode consideration

Unicode identifier support is deferred. Any future extension should select and pin a Unicode identifier profile, normalization and confusable policy, and version-update rule rather than accepting arbitrary non-ASCII characters. Unicode Standard Annex #31 is a relevant design reference, not an adopted Saenvar rule.

## Versioning

Names are case-sensitive; `count` and `Count` are distinct identifiers. Reserved words cannot be used as identifiers. Adding a future keyword may make previously valid source invalid and therefore requires compatibility review.
