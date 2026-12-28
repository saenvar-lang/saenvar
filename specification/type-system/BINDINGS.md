# Saenvar Core 0.1 Bindings

**Status: DRAFT.** Candidate binding and initialization rules; no complete ownership model is defined.

## Binding forms

| Form | Mutability | Initialization | Reassignment |
|---|---|---|---|
| `let name[: Type] = expression;` | Binding is immutable. | Required at declaration. | Rejected. |
| `var name[: Type] = expression;` | Binding is mutable. | Required at declaration. | Permitted after initialization, with the exact same type. |
| `const NAME: Type = constant_expression;` | Immutable compile-time binding. | Required and compile-time evaluable. | Never permitted. |

Parameters are initialized by call entry and immutable in Core 0.1. There is no implicit default initialization. There is no uninitialized declaration form, zero initialization, or later first assignment. A variable whose initializer cannot be type-checked is not considered initialized.

`let` and `var` describe whether the local binding can be assigned again. They do not specify whether a future resource reachable through that binding can be mutated. Core 0.1 has no pointer/reference types, so it does not yet express that distinction through an example.

## Initialization and evaluation

An initializer is evaluated exactly once, before the new local name becomes visible. It may read other names visible at that point. If evaluation produces `ArithmeticFailure`, the binding is not created and execution terminates. The initializer's type is either the declared annotation or its inferred type under [TYPE_RULES.md](TYPE_RULES.md).

Top-level constants require explicit types. Constants may refer only to earlier constants, so initialization is acyclic by source order. All constants appear before function definitions. Function bodies may reference any top-level constant in the file.

## Assignment

An assignment statement names one visible local `var`. Its right-hand expression is evaluated before the new value is stored. The right-hand type must equal the binding type. There are no compound assignments, destructuring assignments, or assignment expressions. A failed right-hand evaluation leaves no subsequent statement executed; there is no recovery handler in Core 0.1.

## Rejected cases

The language rejects duplicate names in one scope, assignment to `let`, parameters, or `const`, assignment to an unknown name, declaration without an initializer, and a binding whose initializer type does not match its annotation. Shadowing rules are in [SCOPES.md](../execution-model/SCOPES.md).
