# Saenvar Core 0.1 Scopes and Name Resolution

**Status: PARTIALLY APPROVED.** SR-SCOPE-001 through SR-SCOPE-003 are approved for the Phase 1.2 bounded name-resolution implementation. Other scope and binding semantics remain proposed.

## Namespaces and declarations

Top-level constants and functions occupy distinct case-sensitive namespaces, as stated in [CORE_0_1.md](../CORE_0_1.md). A spelling may be used once in each namespace; duplicates within one namespace are errors. Top-level constants appear before functions and may refer only to earlier constants. All function signatures are visible throughout the function-definition region, permitting forward calls and recursion.

Each function has a parameter/body scope. Parameters are visible throughout its body. A parameter cannot be redeclared in the function's outer body block. Nested blocks create child scopes. `if` branches and each `while` body are blocks and have their own child scopes.

## Declaration point and shadowing

A local binding initializer is resolved before the new name is introduced. The new binding becomes visible immediately after its declaration completes. Therefore a nested `let value = value;` reads an outer `value` if one is visible; it does not read itself.

Two declarations with the same name in one scope are rejected. A declaration in a nested scope may shadow a name from an outer scope. Name lookup selects the nearest visible declaration. Leaving the inner block makes the outer declaration visible again. Shadowing does not mutate or replace the outer binding.

## Invalid name uses

- A name with no visible declaration is an unresolved-name error.
- A local used before its declaration is unresolved unless an outer declaration of that spelling is visible.
- A direct call name must resolve to a function. Calling a constant/local is an error.
- A value expression name must resolve to a constant, parameter, or local binding. Function names are not first-class values.
- Assignment resolves the nearest visible binding and requires it to be a mutable local `var`.
- `break` and `continue` resolve to the innermost active `while`; they are invalid outside a loop.

## Identity and lifetime

Each declaration creates a distinct semantic symbol identity even if an inner declaration uses the same spelling. A local's lexical scope ends at its block's closing brace. Core 0.1 has scalar values only, so this rule is not a reference-lifetime or ownership guarantee and must not be described as a complete memory model.
