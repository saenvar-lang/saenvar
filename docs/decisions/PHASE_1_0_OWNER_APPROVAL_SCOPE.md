# Phase 1.0 Owner Approval Scope

**Status: APPROVED WITH BOUNDARIES.** This record captures the owner's Phase 1.0 authorization and the two clarifications supplied during baseline review. It does not approve other language rules or technology decisions.

## Approved for Phase 1.0

- Rust as the initial compiler implementation language, recorded in ADR-0002.
- The existing isolated Rust 1.100.1 and Cargo 1.100.1 toolchain for `x86_64-pc-windows-msvc`.
- A minimal official Cargo workspace and a standard-library-only `saenvar-lexer` crate.
- The lexical rule set SR-LEX-001 through SR-LEX-008, after consistency review against the source, lexical grammar, token reference, diagnostic proposal, and lexer cases.
- The source, token, span, line-map, and lexical diagnostic definitions needed to implement those eight rules.
- An explicit LF/CRLF fixture for CORE01-LEX-004. The original case requested newline variants but supplied a one-line input with no line ending to replace. The fixture now states LF, CRLF, and bare-CR byte variants without changing SR-LEX-002.
- A leading UTF-8 BOM is ignored for tokenization and source offsets retain all three BOM bytes. For presented columns, the first character after the leading BOM is column 1.

The lexical rules use the spellings and behavior in `specification/grammar/LEXICAL_GRAMMAR.md`, `SOURCE_MODEL.md`, `TOKEN_REFERENCE.md`, and the four lexical diagnostic identifiers in `specification/DIAGNOSTICS.md`. This approval is reflected in `specification/RULE_REGISTRY.md`.

## Pending and explicitly outside this approval

- The remaining 36 rules in `specification/RULE_REGISTRY.md` remain `PROPOSED`.
- The five language RFCs remain `DRAFT`; this record does not approve any RFC in full.
- ADR-0003 through ADR-0007 remain `PROPOSED`. No backend, IR, target, ABI, runtime, linker, or code-generation technology is selected.
- No parser, AST, semantic analysis, type checking, execution, driver, CLI, or code generation is authorized by this Phase 1.0 scope.
- No external dependency, LLVM binding, Inkwell, `llvm-sys`, or backend bridge is authorized for the lexer.
- The approval is limited to the initial compiler implementation language and the eight lexical rules; it does not settle the eventual compiler architecture or all future implementation requirements.

## Operational limits and evidence boundaries

The 16 MiB source, 1,000,000-token, 10,000-diagnostic, 1,000,000-line-map-entry, and 1,100,000-column-checkpoint limits are implementation resource limits, not new language semantics. They are documented and surfaced as typed resource failures. No formal complexity or absolute memory-safety guarantee is claimed.

The owner authorization applies to the existing specification content and the clarifications recorded above. It does not authorize future semantic changes. Any newly discovered material ambiguity outside these clarifications must be documented and reviewed before implementing the affected rule.
