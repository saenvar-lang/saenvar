# Saenvar Core 0.1 Conformance Cases

**Status: PARTIALLY EXECUTED.** Forty-two of the 44 cases are `PASS`; `CORE01-SAFE-004` and `CORE01-PROFILE-001` remain `NOT_RUN` because profile semantics are not defined. Phases 1.0 through 1.7 validate the bounded lexical, syntactic, semantic, type, execution, entry-point, and safety-boundary scope. These results do not establish complete memory safety or conformance to all proposed Core 0.1 behavior. Rule and requirement identifiers refer to [the rule registry](../../specification/RULE_REGISTRY.md) and the unchanged Phase 0.2 requirements.

Each case lists its specification rule, requirement, intended milestone, source input or byte-level input, expected outcome, expected diagnostic when applicable, and status. `SAEN-LEX-001` through `SAEN-LEX-004`, `SAEN-PAR-001`/`002`, and Phase 1.2's SAEN-SEM-001, SAEN-SEM-002, and SAEN-SEM-005 are adopted within their bounded scopes; other diagnostic identifiers remain candidates from [DIAGNOSTICS.md](../../specification/DIAGNOSTICS.md).

## Lexer (8)

### CORE01-LEX-001 — ASCII identifier
- Rule: `SR-LEX-003`; requirement: `SPEC-001`; milestone: MVC-01.
- Input: `fn _item9() -> unit { return; }`
- Expected: `EXPECTED_ACCEPT`; `_item9` is one identifier token.
- Diagnostic: none. Status: `PASS`.

### CORE01-LEX-002 — Exact keyword spelling
- Rule: `SR-LEX-004`; requirement: `SPEC-001`; milestone: MVC-01.
- Input: `fn Fn() -> unit { return; }`
- Expected: `EXPECTED_ACCEPT`; lowercase `fn` is a keyword and `Fn` is an identifier.
- Diagnostic: none. Status: `PASS`.

### CORE01-LEX-003 — Strict UTF-8 and leading BOM
- Rule: `SR-LEX-001`; requirement: `TOOL-002`; milestone: MVC-01.
- Input: valid UTF-8 bytes for `fn main() -> unit { return; }`, once without BOM and once with one leading UTF-8 BOM; an otherwise identical byte sequence containing an invalid UTF-8 encoding is the negative variant.
- Expected: the first two variants are `EXPECTED_ACCEPT`; invalid encoding is `EXPECTED_REJECT`.
- Diagnostic: `SAEN-LEX-001` for invalid encoding. Status: `PASS`.

### CORE01-LEX-004 — Defined line endings
- Rule: `SR-LEX-002`; requirement: `TOOL-002`; milestone: MVC-01.
- Input variants (the escape sequences denote source bytes): `fn main() -> unit {\nreturn;\n}`; the same text with `\r\n` at both line endings; and the negative variant `fn main() -> unit {\rreturn;\r}`.
- Expected: LF and CRLF are `EXPECTED_ACCEPT`; bare CR is `EXPECTED_REJECT`.
- Diagnostic: `SAEN-LEX-004` for each bare CR. Status: `PASS` after Phase 1.0 execution.

### CORE01-LEX-005 — Comment termination and nesting
- Rule: `SR-LEX-005`; requirement: `TOOL-002`; milestone: MVC-01.
- Input: `fn main() -> unit { /* outer /* inner */ return; }`
- Expected: `EXPECTED_ACCEPT`; block comments close at the first `*/` and do not nest, leaving `return; }` as source.
- Diagnostic: none. Status: `PASS`.

### CORE01-LEX-006 — Decimal separator placement
- Rule: `SR-LEX-006`; requirement: `SPEC-001`; milestone: MVC-01.
- Input: `const count: i32 = 1_000; fn main() -> i32 { return count; }`
- Expected: `EXPECTED_ACCEPT`; the integer token has mathematical value 1000.
- Diagnostic: none. Status: `PASS`.

### CORE01-LEX-007 — Malformed integer separators
- Rule: `SR-LEX-006`; requirement: `TOOL-002`; milestone: MVC-01.
- Input: `fn main() -> i32 { return 12__3; }`
- Expected: `EXPECTED_REJECT`; adjacent separators are not part of an integer token.
- Diagnostic: `SAEN-LEX-002`. Status: `PASS`.

### CORE01-LEX-008 — Longest operator and unsupported character
- Rule: `SR-LEX-007`, `SR-LEX-008`; requirement: `TOOL-002`; milestone: MVC-01.
- Input: `fn main() -> bool { return true && false; } @`
- Expected: `EXPECTED_REJECT`; `&&` is one longest-match operator token and `@` is an invalid character.
- Diagnostic: `SAEN-LEX-001` at `@`. Status: `PASS`.

## Parser (8)

### CORE01-SYN-001 — Top-level declaration order
- Rule: `SR-SYN-001`; requirement: `SPEC-001`; milestone: MVC-01.
- Input: `fn main() -> unit { return; } const later: i32 = 1;`
- Expected: `EXPECTED_REJECT`; a constant cannot follow a function definition.
- Diagnostic: `SAEN-PAR-002`. Status: `PASS`.

### CORE01-SYN-002 — Typed function signature
- Rule: `SR-SYN-002`, `SR-EXEC-008`; requirement: `TYPE-001`; milestone: MVC-01.
- Input: `fn main() -> i32 { return 0; }`
- Expected: `EXPECTED_ACCEPT`; empty parameter list and explicit result type parse.
- Diagnostic: none. Status: `PASS`.

### CORE01-SYN-003 — Statement terminator
- Rule: `SR-SYN-003`; requirement: `TOOL-002`; milestone: MVC-01.
- Input: `fn main() -> i32 { return 0 }`
- Expected: `EXPECTED_REJECT`; `return` requires a semicolon.
- Diagnostic: `SAEN-PAR-001`. Status: `PASS`.

### CORE01-SYN-004 — Brace-delimited blocks
- Rule: `SR-SYN-004`; requirement: `SPEC-001`; milestone: MVC-01.
- Input: `fn main() -> unit return;`
- Expected: `EXPECTED_REJECT`; function body must be a block.
- Diagnostic: `SAEN-PAR-002`. Status: `PASS`.

### CORE01-SYN-005 — Initialized local declaration
- Rule: `SR-SYN-005`; requirement: `TYPE-001`; milestone: MVC-01.
- Input: `fn main() -> unit { let x: i32; return; }`
- Expected: `EXPECTED_REJECT`; a local binding requires an initializer.
- Diagnostic: `SAEN-PAR-001`. Status: `PASS`.

### CORE01-SYN-006 — Structured conditional and loop
- Rule: `SR-SYN-006`; requirement: `LANG-002`; milestone: MVC-01.
- Input: `fn main() -> unit { if true {} else {} while false {} return; }`
- Expected: `EXPECTED_ACCEPT`; each control-flow body is a block.
- Diagnostic: none. Status: `PASS`.

### CORE01-SYN-007 — Control-transfer statement form
- Rule: `SR-SYN-007`; requirement: `TOOL-002`; milestone: MVC-01.
- Input: `fn main() -> unit { break }`
- Expected: `EXPECTED_REJECT`; `break` requires a semicolon (the loop-context rule is a separate semantic check).
- Diagnostic: `SAEN-PAR-001`. Status: `PASS`.

### CORE01-SYN-008 — Chained comparison is not an expression form
- Rule: `SR-SYN-008`; requirement: `LANG-002`; milestone: MVC-01.
- Input: `fn main() -> bool { return 1 < 2 < 3; }`
- Expected: `EXPECTED_REJECT`; the grammar permits at most one comparison operator at that precedence.
- Diagnostic: `SAEN-PAR-002`. Status: `PASS`.

## Scope and function resolution (6)

### CORE01-SCOPE-001 — Lexical visibility ends with block
- Rule: `SR-SCOPE-001`; requirement: `TYPE-001`; milestone: MVC-02.
- Input: `fn main() -> i32 { { let x: i32 = 1; } return x; }`
- Expected and observed: `EXPECTED_REJECT`; the post-block `x` has no visible value declaration.
- Expected and observed diagnostic: `SAEN-SEM-002`, primary span covers the final `x`; no secondary span.
- Observed semantic result: one unresolved value reference; no successful semantic status. Status: `PASS`.

### CORE01-SCOPE-002 — Shadowing after initializer scope
- Rule: `SR-SCOPE-002`; requirement: `TYPE-001`; milestone: MVC-02.
- Input: `fn main() -> i32 { let x: i32 = 1; { let x: i32 = x + 1; } return x; }`
- Expected and observed: `EXPECTED_ACCEPT` for the authorized name-resolution subset.
- Expected and observed semantic result: two distinct local `SymbolId` values; the inner initializer reference and final return reference both resolve to the outer binding; the inner binding enters scope after its initializer. No diagnostic. Status: `PASS`.

### CORE01-SCOPE-003 — Duplicate and unresolved names
- Rule: `SR-SCOPE-003`; requirement: `TYPE-001`; milestone: MVC-02.
- Input variants: `fn main() -> unit { let x: i32 = 1; let x: i32 = 2; return; }` and `fn main() -> i32 { return missing; }`.
- Expected and observed: both variants are `EXPECTED_REJECT`.
- Expected and observed diagnostics: duplicate reports `SAEN-SEM-001` at the later `x`, with the earlier `x` as one secondary location; unresolved use reports `SAEN-SEM-002` on `missing`.
- Observed spans: primary and secondary spans slice to `x` and `x`; unresolved primary span slices to `missing`. Status: `PASS`.

### CORE01-FN-001 — Forward call and recursion
- Rule: `SR-FN-001`; requirement: `LANG-002`; milestone: MVC-02.
- Input: `fn main() -> i32 { return even(4); } fn even(n: i32) -> i32 { if n == 0 { return 1; } else { return odd(n - 1); } } fn odd(n: i32) -> i32 { if n == 0 { return 0; } else { return even(n - 1); } }`
- Expected and observed: `EXPECTED_ACCEPT` for the authorized name-resolution subset.
- Expected and observed semantic result: all three direct-call callee references resolve to the matching function symbols, covering a forward call and mutual recursion. No diagnostic. Argument types and arity are not checked. Status: `PASS`.

### CORE01-FN-002 — Loop transfer target
- Rule: `SR-FN-002`; requirement: `LANG-002`; milestone: MVC-02.
- Input: `fn main() -> unit { break; }`
- Expected and observed: `EXPECTED_REJECT`; no enclosing `while` exists.
- Expected and observed diagnostic: `SAEN-SEM-005`, primary span covers the `break` keyword only.
- Observed semantic result: the transfer maps to `OutsideLoop`. Status: `PASS`.

### CORE01-FN-003 — Unreachable statement handling
- Rule: `SR-FN-003`; requirement: `TOOL-002`; milestone: MVC-02.
- Input: `fn main() -> i32 { return 0; let x: i32 = true; }`
- Expected: `EXPECTED_REJECT` for the type mismatch, while the unreachable statement is still checked and receives the proposed unreachable warning.
- Diagnostic: `SAEN-TYP-001` plus `SAEN-SEM-008` warning candidate. Status: `NOT_RUN`.

## Types (8)

### CORE01-TYP-001 — Fixed-width domains and contextual literal
- Rule: `SR-TYPE-001`, `SR-TYPE-002`; requirement: `TYPE-001`; milestone: MVC-02.
- Input: `fn main() -> i8 { let low: i8 = -128; return low; }`
- Expected: `EXPECTED_ACCEPT`; the contextual signed literal equals the minimum `i8` value.
- Diagnostic: none. Status: `NOT_RUN`.

### CORE01-TYP-002 — Default literal range
- Rule: `SR-TYPE-002`; requirement: `TYPE-001`; milestone: MVC-02.
- Input: `fn main() -> i32 { let x = 2147483648; return x; }`
- Expected: `EXPECTED_REJECT`; without a wider expected type, the literal cannot default to `i32`.
- Diagnostic: `SAEN-TYP-003`. Status: `NOT_RUN`.

### CORE01-TYP-003 — No numeric conversion
- Rule: `SR-TYPE-003`; requirement: `TYPE-001`; milestone: MVC-02.
- Input: `fn main() -> i32 { let x: i32 = 1; let y: i64 = x; return 0; }`
- Expected: `EXPECTED_REJECT`; an already typed `i32` value does not implicitly convert to `i64`.
- Diagnostic: `SAEN-TYP-001`. Status: `NOT_RUN`.

### CORE01-TYP-004 — Boolean-only condition
- Rule: `SR-TYPE-004`; requirement: `TYPE-001`; milestone: MVC-02.
- Input: `fn main() -> unit { if 1 {} return; }`
- Expected: `EXPECTED_REJECT`; integer truthiness is not defined.
- Diagnostic: `SAEN-TYP-006`. Status: `NOT_RUN`.

### CORE01-TYP-005 — Binding mutability
- Rule: `SR-TYPE-005`; requirement: `TYPE-001`; milestone: MVC-02.
- Input: `fn main() -> unit { let x: i32 = 1; x = 2; return; }`
- Expected: `EXPECTED_REJECT`; immutable `let` cannot be reassigned. Replacing `let` with `var` is the positive counterpart.
- Diagnostic: `SAEN-SEM-004`. Status: `NOT_RUN`.

### CORE01-TYP-006 — Call arity and argument type
- Rule: `SR-TYPE-006`; requirement: `TYPE-001`; milestone: MVC-02.
- Input: `fn id(x: i32) -> i32 { return x; } fn main() -> i32 { return id(true); }`
- Expected: `EXPECTED_REJECT`; argument type must match exactly. A separate arity variant omits the argument and must also reject.
- Diagnostic: `SAEN-TYP-007` for mismatch; `SAEN-SEM-003` for arity. Status: `NOT_RUN`.

### CORE01-TYP-007 — Return completeness
- Rule: `SR-TYPE-007`; requirement: `TYPE-001`; milestone: MVC-02.
- Input: `fn main() -> i32 { if true { return 1; } }`
- Expected: `EXPECTED_REJECT`; an `if` without `else` does not return on every path.
- Diagnostic: `SAEN-SEM-007`. Status: `NOT_RUN`.

### CORE01-TYP-008 — Constant expression restrictions
- Rule: `SR-TYPE-008`; requirement: `MEM-002`; milestone: MVC-02.
- Input: `const X: i32 = value(); fn value() -> i32 { return 1; } fn main() -> i32 { return X; }`
- Expected: `EXPECTED_REJECT`; calls are not constant expressions.
- Diagnostic: `SAEN-TYP-008`. Status: `NOT_RUN`.

## Expressions and execution (8)

### CORE01-EXEC-001 — Addition overflow
- Rule: `SR-EXEC-001`; requirement: `LANG-002`; milestone: MVC-03.
- Input: `fn main() -> i8 { return 127 + 1; }`
- Expected: `EXPECTED_RUNTIME_FAILURE` with abstract `ArithmeticFailure`, never a wrapped value.
- Diagnostic: none at compile time. Status: `PASS`; O0/O2 returned `ArithmeticFailure`, with no normal result exposed.

### CORE01-EXEC-002 — Signed negation underflow
- Rule: `SR-EXEC-001`; requirement: `SAFE-001`; milestone: MVC-03.
- Input: `fn main() -> i8 { let low: i8 = -128; return -low; }`
- Expected: `EXPECTED_RUNTIME_FAILURE` with `ArithmeticFailure`.
- Diagnostic: none at compile time. Status: `PASS`; O0/O2 returned `ArithmeticFailure`, with no normal result exposed.

### CORE01-EXEC-003 — Negative division and remainder
- Rule: `SR-EXEC-002`; requirement: `LANG-002`; milestone: MVC-03.
- Input: `fn main() -> i32 { return (-7 / 3) * 10 + (-7 % 3); }`
- Expected: `EXPECTED_ACCEPT`; quotient truncates toward zero and remainder has the dividend's sign, yielding `-21`.
- Diagnostic: none. Status: `PASS`; the native harness observed `-21` in O0 and O2.

### CORE01-EXEC-004 — Division by zero
- Rule: `SR-EXEC-003`; requirement: `SAFE-001`; milestone: MVC-03.
- Input: `fn main() -> i32 { return 4 / 0; }`
- Expected: `EXPECTED_RUNTIME_FAILURE` with `ArithmeticFailure`.
- Diagnostic: none at compile time. Status: `PASS`; O0/O2 returned `ArithmeticFailure`, with no normal result exposed.

### CORE01-EXEC-005 — Minimum divided by negative one
- Rule: `SR-EXEC-004`; requirement: `SAFE-001`; milestone: MVC-03.
- Input: `fn main() -> i8 { let low: i8 = -128; return low / -1; }`
- Expected: `EXPECTED_RUNTIME_FAILURE` with `ArithmeticFailure`.
- Diagnostic: none at compile time. Status: `PASS`; O0/O2 returned `ArithmeticFailure`, with no normal result exposed.

### CORE01-EXEC-006 — Boolean short-circuit
- Rule: `SR-EXEC-006`; requirement: `LANG-002`; milestone: MVC-03.
- Input: `fn fail() -> bool { let x: i32 = 1 / 0; return x == 0; } fn main() -> i32 { if false && fail() { return 1; } return 0; }`
- Expected: `EXPECTED_ACCEPT`; execution returns 0 without evaluating `fail()`.
- Diagnostic: none. Status: `PASS`; O0/O2 returned 0 without evaluating `fail()`.

### CORE01-EXEC-007 — Left-to-right argument evaluation
- Rule: `SR-EXEC-005`; requirement: `LANG-002`; milestone: MVC-03.
- Input: `fn fail() -> i32 { return 1 / 0; } fn spin() -> i32 { while true {} return 0; } fn pair(a: i32, b: i32) -> i32 { return a; } fn main() -> i32 { return pair(fail(), spin()); }`
- Expected: `EXPECTED_RUNTIME_FAILURE`; left-to-right evaluation reaches `fail()` before `spin()`.
- Diagnostic: none. Status: `PASS`; O0/O2 observed failure in the first argument before the later loop; the run completed under the two-second timeout.

### CORE01-EXEC-008 — Same-type comparison
- Rule: `SR-EXEC-007`; requirement: `TYPE-001`; milestone: MVC-03.
- Input: `fn main() -> i32 { if 2 < 3 && true == true { return 1; } else { return 0; } }`
- Expected: `EXPECTED_ACCEPT`; integer ordering and boolean equality produce `true`; result is 1.
- Diagnostic: none. Status: `PASS`; the native harness observed 1 in O0 and O2.

## Safety and profile boundaries (6)

### CORE01-SAFE-001 — Pointer types excluded
- Rule: `SR-SAFE-001`; requirement: `MEM-001`; milestone: MVC-04.
- Input: illustrative `fn main() -> unit { let p: pointer = 0; return; }`
- Expected: `EXPECTED_REJECT`; references and address-of operations are outside Core 0.1.
- Diagnostic: required `SAEN-PAR-002` Error at `[27,34)`. The exact fixture also emits `SAEN-PAR-001` Error at `[27,27)` and `[35,35)` during parser recovery. Those two additional diagnostics are accepted only for this fixture; this case does not establish a general conformance-test tolerance rule. Status: `PASS`.

### CORE01-SAFE-002 — Reference parameters excluded
- Rule: `SR-SAFE-001`, `SR-SAFE-004`; requirement: `MEM-001`; milestone: MVC-04.
- Input: illustrative `fn use(x: ref<i32>) -> unit { return; }`
- Expected: `EXPECTED_REJECT`; reference types are not in the Core 0.1 type grammar. This case does not establish a complete memory-safety guarantee.
- Diagnostic: `SAEN-PAR-002` Error over the unsupported `ref` type form at `[10,13)`. Status: `PASS`.

### CORE01-SAFE-003 — Dynamic allocation excluded
- Rule: `SR-SAFE-002`; requirement: `MEM-002`; milestone: MVC-04.
- Input: illustrative `fn main() -> unit { let p = allocate(4); return; }`
- Expected: `EXPECTED_REJECT`; no allocation primitive or standard library is defined by Core 0.1.
- Diagnostic: `SAEN-SEM-002` Error on unresolved `allocate` at `[28,36)`. A separately declared ordinary function named `allocate` resolves normally; the name is not reserved. Status: `PASS`.

### CORE01-SAFE-004 — Profile cannot change overflow meaning
- Rule: `SR-SAFE-005`; requirement: `LANG-001`; milestone: MVC-03.
- Input: `fn main() -> i8 { return 127 + 1; }`, considered under two hypothetical future profiles.
- Expected: `REVIEW_ONLY`; both supported profiles must preserve checked failure semantics; no compiler execution is claimed.
- Diagnostic: none. Status: `NOT_RUN`.

### CORE01-SAFE-005 — Hardware and unchecked operations excluded
- Rule: `SR-SAFE-003`; requirement: `HW-001`; milestone: MVC-04.
- Input: illustrative `fn main() -> unit { asm(); return; }`
- Expected: `EXPECTED_REJECT`; assembly, volatile, atomic, and unchecked operations are outside the subset.
- Diagnostic: `SAEN-SEM-002` Error on unresolved `asm` at `[20,23)`. A separately declared ordinary function named `asm` resolves normally; the name is not reserved. Status: `PASS`.

### CORE01-PROFILE-001 — Shared operation semantics
- Rule: `SR-PROFILE-001`; requirement: `LANG-001`; milestone: MVC-05.
- Input: `fn main() -> i32 { return 6 * 7; }`, reviewed across future Application, Systems, Embedded, and Bare-metal compositions where supported.
- Expected: `REVIEW_ONLY`; every supporting profile yields the same value and no profile-specific reinterpretation.
- Diagnostic: none. Status: `NOT_RUN`.

## Coverage summary

| Category | Cases |
|---|---:|
| Lexer | 8 |
| Parser | 8 |
| Types | 8 |
| Expressions and execution | 8 |
| Scopes and functions | 6 |
| Safety and profile boundaries | 6 |
| **Total** | **44** |

The `PASS` rows record cases actually executed for the approved bounded subsets. The eight `CORE01-EXEC` cases ran as function-in-module tests through a private harness at LLVM optimization levels O0 and O2; those levels are not execution profiles. The four passed safety-boundary cases validate only the documented current subset and do not prove complete memory safety. `CORE01-SAFE-004` and `CORE01-PROFILE-001` remain `NOT_RUN` because profiles are not defined.
