# Saenvar Core 0.1 — Candidate Language Subset

**Status: PARTIALLY APPROVED.** SR-LEX-001 through SR-LEX-008 are approved for the Phase 1.0 lexer; SR-SYN-001 through SR-SYN-008 for the bounded Phase 1.1 parser; SR-SCOPE-001 through SR-SCOPE-003 plus SR-FN-001 through SR-FN-002 for bounded Phase 1.2 name resolution and loop context; SR-TYPE-001 through SR-TYPE-008 plus SR-FN-003 for the bounded Phase 1.3 static checks; SR-EXEC-001 through SR-EXEC-007 for the bounded Phase 1.5 operation semantics; SR-EXEC-008 for the Phase 1.6 source-level entry rule in executable mode; and SR-SAFE-001 through SR-SAFE-004 for the Phase 1.7 reviewed boundaries of the current subset. Forty-two rules are approved and two profile-related rules remain proposed. The initial executable evidence is limited to hosted `x86_64-pc-windows-msvc`; it does not approve a portable ABI, another target, a general runtime, profile semantics, or freestanding support. Candidate normative statements are listed in the [rule registry](RULE_REGISTRY.md); explanatory text and examples do not independently establish conformance.

## Purpose

Core 0.1 is a small, single-source-file subset intended to give a future frontend and first executable compiler a precise surface to discuss. It proposes names, primitive values, bindings, functions, arithmetic, conditions, loops, static checking, diagnostics, and an executable entry function. It does not attempt to define Saenvar's complete type, resource, module, safety, ABI, or runtime model.

## Included in the candidate subset

- Strict UTF-8 source text; `.saen` is the proposed source suffix.
- ASCII identifiers, a fixed keyword set, whitespace, line comments, non-nested block comments, decimal integer literals, boolean literals, and punctuation/operators.
- Primitive types `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `isize`, `usize`, `bool`, and `unit`.
- Typed parameters and return annotations, top-level constants, initialized local immutable and mutable bindings, lexical blocks, direct named calls, assignment, `return`, `if`/`else`, `while`, `break`, and `continue`.
- Static name and type checking; limited contextual typing for integer literals; no implicit conversion between already typed values.
- Checked runtime integer arithmetic with `ArithmeticFailure` is approved for SR-EXEC-001 through SR-EXEC-007 within the Phase 1.5 evidence and the bounded Phase 1.6 hosted backend/startup path. This does not define a portable runtime mechanism.
- Executable mode requires exactly one source-level `main()` with no parameters and result `i32` or `unit`. The initial target adapter maps its result to the Windows process status and handles `ArithmeticFailure`; that mapping is target-specific and is not a public ABI.

The presence of an item here does not require it in MVC-01, MVC-02, or MVC-03. The compiler subset may be narrower, but it must reject unsupported syntax and must not claim conformance to unsupported rules. The official matrix has 42 `PASS` and two `NOT_RUN`; dedicated driver tests exercise SR-EXEC-008 without adding a new official matrix row.

## Excluded from executable Core 0.1

Generics, macros, user metaprogramming, garbage collection, concurrency, async/await, a package manager, advanced optimization, a complete module system, a complete ownership/borrowing system, definitive C interoperability, and complete bare-metal support are excluded. These remain possible future project goals; this exclusion does not reject them.

Core 0.1 has no pointer, reference, aggregate, array, dynamic-allocation, foreign-function, assembly, volatile, atomic, or unchecked operation. Its scalar subset therefore does **not** demonstrate a complete memory-safety system. Ownership, borrowing, lifetime, aliasing, allocation, and safety-boundary documents are proposals for later milestones and depend on RFC-0002 and RFC-0004.

## Proposed semantic shape

1. A source file is one compilation unit. It contains zero or more top-level constants followed by function definitions. Imports and multiple-file modules are outside this subset.
2. Function names and top-level constant names occupy distinct, case-sensitive namespaces. Function signatures are collected before bodies, so direct calls may be forward or recursive. Overloading is not supported.
3. Local bindings require an initializer. `let` creates an immutable binding; `var` creates a mutable binding. Binding mutability and the mutability of a future referenced resource are separate concepts.
4. Parameters and function results require type annotations. Local binding annotations are optional. Integer literals are untyped mathematical values until context selects an integer type; absent an integer context, they default to `i32` if representable.
5. Operations on typed integers require the same exact type. There are no implicit numeric conversions and no conversion operator in Core 0.1. A literal adopting a destination type is contextual typing, not conversion of an existing value.
6. Integer arithmetic is checked in every configuration. A failed runtime operation produces the abstract outcome `ArithmeticFailure`, terminates the current program without yielding a normal value, and cannot be changed to wrapping by a profile or optimization setting. The target's concrete trap/handler mechanism and dependency must be documented.
7. Boolean operators `&&` and `||` short-circuit. Operand and function-argument evaluation order is left-to-right.
8. A non-`unit` function must return a value of its declared type on every path. A `unit` function may fall through and may use `return;` or `return ();`.
9. An executable compilation unit has exactly one `main` with no parameters and return type `i32` or `unit`. A platform startup adapter maps this source-level function to the selected target; Core 0.1 does not define a machine ABI.

Detailed candidate rules are in the linked grammar, type, expression, scope, function, entry, diagnostic, and safety documents. Where those documents disagree, the subset is internally inconsistent and the affected gate must not pass until corrected.

## Four distinct maturity claims

| Claim | Meaning | Evidence required |
|---|---|---|
| First native program | One accepted source example becomes a target-native executable and exhibits its documented result. | A real compiler, selected target/ABI/backend/linker, and inspected output. |
| First executable subset | A declared portion of Core 0.1 is parsed, checked, and executed with all unsupported features rejected. | Rule-to-case coverage for that portion and reproducible target results. |
| First qualified experimental compiler | Every claimed rule in the compiler subset is tied to approved specification and conformance evidence; diagnostics, target, and artifacts are qualified and limitations published. | MVC-05 evidence, including the relevant Phase 0.2 MUST requirements; one working program is insufficient. |
| Full Saenvar vision | Progressive abstraction across hosted, systems, embedded, and bare-metal software with coherent semantics and reviewed safety/resource boundaries. | Long-term design decisions, multiple target and use-case validation, and evidence beyond Core 0.1. |

These claims are not interchangeable. Phase 0.4 produces only a draft specification and proposed, unrun cases.

## Specification status and dependencies

This candidate is intended to help resolve RFC-0001 semantics and portions of RFC-0002/0004. RFC-0003 remains relevant to hosted entry and arithmetic-failure support; RFC-0005 remains deferred because there is no FFI in the subset. All five RFCs and six Phase 0.3 ADRs remain in their existing statuses. See the [approval package](../docs/decisions/PHASE_0_4_APPROVAL_PACKAGE.md) for recommendations and decisions requiring owner review.
