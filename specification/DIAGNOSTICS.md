# Saenvar Core 0.1 Diagnostic Proposal

**Status: PARTIALLY APPROVED for the diagnostic record fields and the identifiers used by the bounded Phase 1.0 through 1.6 implementations.** Phase 1.3 adopts SAEN-SEM-003, SAEN-SEM-004, SAEN-SEM-007, SAEN-SEM-008, SAEN-TYP-001 through SAEN-TYP-008, and SAEN-TGT-001 only for the authorized static checks. Phase 1.6 adopts SAEN-SEM-006 for executable entry validation and SAEN-DRV-001 through SAEN-DRV-005 for initial driver failures. Runtime arithmetic failure remains a source-language outcome mapped by one target-specific startup, not a general driver diagnostic. Message wording and output formatting are not normative.

## Diagnostic record

A source diagnostic should contain a stable identifier, severity, primary message, primary source span when source is available, optional secondary spans, and related candidate rule identifier. Optional notes or suggestions may explain a safe correction. Suggestions never change source automatically. Diagnostic wording can evolve while the identifier and rule meaning remain stable within a reviewed specification revision.

| Field | Candidate rule |
|---|---|
| Identifier | `SAEN-<CATEGORY>-NNN`, where category is one of `LEX`, `PAR`, `SEM`, `TYP`, `MEM`, `CAP`, `TGT`, `ICE`, or the Phase 1.6 driver category `DRV`; `NNN` is a zero-padded sequence unique within the category. |
| Severity | `error`, `warning`, `note`, or `help`. Errors prevent successful artifact emission; warnings do not change program semantics. |
| Primary location | Half-open source byte span with derived one-based line/scalar-column coordinates; required for source errors when the source is available. |
| Secondary locations | Zero or more labeled spans, such as a prior declaration or the matching branch. |
| Rule relation | Candidate `SR-*` rule that explains the violation, when one exists. |
| Message | Short actionable statement without assuming a particular editor or terminal. |
| Suggestion | Optional and non-normative; must not imply an automatic fix is always correct. |

`MEM`, `CAP`, and many `TGT` diagnostics are reserved categories for future rules; a category does not mean those features exist in Core 0.1.

## Candidate Core 0.1 identifiers

| Identifier | Severity | Meaning |
|---|---|---|
| SAEN-LEX-001 | error | Invalid UTF-8 or invalid source character. |
| SAEN-LEX-002 | error | Malformed integer literal. |
| SAEN-LEX-003 | error | Unterminated block comment. |
| SAEN-LEX-004 | error | Bare CR or unsupported line/source control character. |
| SAEN-PAR-001 | error | Expected token or construct is missing. |
| SAEN-PAR-002 | error | Token sequence does not match Core 0.1 grammar. |
| SAEN-SEM-001 | error | Duplicate declaration in a scope or top-level namespace. |
| SAEN-SEM-002 | error | Name is not declared at this use. |
| SAEN-SEM-003 | error | Call target or argument count is invalid. |
| SAEN-SEM-004 | error | Assignment target is not a mutable local binding. |
| SAEN-SEM-005 | error | `break` or `continue` is not inside a `while`. |
| SAEN-SEM-006 | error | Required executable entry is absent, duplicated, or has an invalid signature. |
| SAEN-SEM-007 | error | A non-unit function can reach its end without returning a value. |
| SAEN-SEM-008 | warning | Statement is unreachable after an unconditional control transfer. |
| SAEN-TYP-001 | error | Expression type does not match the required type. |
| SAEN-TYP-002 | error | Operator has an invalid operand type or incompatible operand types. |
| SAEN-TYP-003 | error | Integer literal is outside the selected type's domain. |
| SAEN-TYP-004 | error | Assignment type does not match the binding type. |
| SAEN-TYP-005 | error | Returned value does not match the function result type. |
| SAEN-TYP-006 | error | `if` or `while` condition is not `bool`. |
| SAEN-TYP-007 | error | Call argument type does not match its parameter. |
| SAEN-TYP-008 | error | Constant initializer is not constant-evaluable or fails checked compile-time arithmetic. |
| SAEN-TGT-001 | error | Selected target does not define a required `isize`/`usize` width. |
| SAEN-TGT-002 | error | Selected target cannot provide the declared entry/failure mapping. |
| SAEN-ICE-001 | error | Internal compiler failure; source is not identified as the cause. |
| SAEN-DRV-001 | error | Invalid command-line syntax or option. |
| SAEN-DRV-002 | error | Source file cannot be loaded or exceeds the source manager limit. |
| SAEN-DRV-003 | error | Required backend or configured toolchain is unavailable or incompatible. |
| SAEN-DRV-004 | error | Startup compilation, linker invocation, PE inspection, or tool process failed. |
| SAEN-DRV-005 | error | Output destination or temporary artifact management failed. |

Identifiers are reserved after adoption and are not reused for a different rule. Phase 1.2 adopts SAEN-SEM-001 for duplicate declarations in one namespace and scope, SAEN-SEM-002 for unresolved names, and SAEN-SEM-005 for `break`/`continue` outside a `while`. Phase 1.3 adopts SAEN-SEM-003 for invalid call target/arity, SAEN-SEM-004 for a non-mutable assignment target, SAEN-SEM-007 for a non-unit function that can fall through, SAEN-SEM-008 as a warning on each unreachable statement, all SAEN-TYP-001 through SAEN-TYP-008 meanings in the table, and SAEN-TGT-001 when `isize`/`usize` requires an absent explicit pointer width. Phase 1.6 adopts SAEN-SEM-006 for a missing or invalid executable entry; duplicate `main` declarations retain SAEN-SEM-001. SAEN-TGT-002 and all `MEM`/`CAP` meanings remain unapproved. SAEN-DRV identifiers apply only to the compiler driver and are not source-language conformance meanings. SAEN-TYP-008 checked arithmetic failures apply only to eligible constant evaluation in Phase 1.3; runtime `ArithmeticFailure` is separately covered by the bounded Phase 1.5/1.6 path. A diagnostic without source text may have no source span and must be classified separately from a source error.

## Expected examples

| Source issue | Expected candidate identifier | Primary/secondary location expectation |
|---|---|---|
| `let x: i8 = 128;` | SAEN-TYP-003 | Primary span covers the literal; message names `i8` range rule. |
| `missing + 1` | SAEN-SEM-002 | Primary span covers `missing`. |
| `var x: i32 = 0; x = true;` | SAEN-TYP-004 | Primary span covers the assignment value; secondary span may identify `x` declaration. |
| `if 1 {}` | SAEN-TYP-006 | Primary span covers the condition; message states `bool` is required. |
| `break;` outside a loop | SAEN-SEM-005 | Primary span covers `break`. |
| `fn main() -> i32 {}` | SAEN-SEM-007 | Primary span may be function body; declaration span is secondary. |
| `/* never closed` | SAEN-LEX-003 | Primary span begins at `/*` and ends at EOF. |

Message wording and output formatting remain non-normative. The diagnostic meanings implemented for the approved lexical, parser, name-resolution, and type-checking subsets are linked to conformance and integration evidence; all other candidate identifiers remain unapproved.
