# Saenvar Core 0.1 Syntax Examples

**Status: DRAFT.** These examples illustrate the proposed Core 0.1 grammar and semantics. They are not compiled, and none is an implementation result. The subset's formal candidate source is [CORE_0_1.md](../../specification/CORE_0_1.md); grammar is in [GRAMMAR.ebnf](../../specification/grammar/GRAMMAR.ebnf).

## Minimal executable source

```saen
fn main() -> i32 {
    return 42;
}
```

The source-level `main` has no parameters and returns `i32`. A native startup symbol, ABI, and process exit mapping remain target responsibilities.

## Arithmetic and functions

```saen
fn sum(a: i32, b: i32) -> i32 {
    return a + b;
}

fn main() -> i32 {
    return sum(20, 22);
}
```

The operands and parameters have identical types. Arithmetic uses the proposed checked semantics.

## Constants and local bindings

```saen
const LIMIT: i32 = 3;

fn main() -> i32 {
    let start: i32 = 0;
    var current: i32 = start;
    current = current + LIMIT;
    return current;
}
```

`let` creates an immutable binding and `var` a mutable binding. Both are initialized at declaration. Mutability of a binding is distinct from any future resource that it might refer to.

## Conditional and loop

```saen
fn classify(value: i32) -> i32 {
    if value < 0 {
        return -1;
    } else {
        return 1;
    }
}

fn count_to_limit() -> i32 {
    var current: i32 = 0;
    while current < 3 {
        current = current + 1;
    }
    return current;
}

fn main() -> i32 {
    return count_to_limit();
}
```

Conditions have type `bool`; blocks are brace-delimited. The loop's termination is not a general language guarantee.

## Boolean operators and unit result

```saen
fn ready(left: bool, right: bool) -> bool {
    return left && right;
}

fn observe(value: bool) -> unit {
    return ();
}

fn main() -> unit {
    observe(ready(true, false) == false);
    return;
}
```

`&&` and `||` are proposed short-circuit operators. The `unit` return forms are equivalent. Function calls used as statements require a semicolon.

## Expected type and scope errors

```saen
fn main() -> unit {
    let value: i32 = 1;
    value = 2;
    return;
}
```

Expected rejection: assignment to an immutable binding (`SAEN-SEM-004`).

```saen
fn main() -> i32 {
    return missing_name;
}
```

Expected rejection: unresolved identifier (`SAEN-SEM-002`).

```saen
fn main() -> unit {
    if 1 {
        return;
    }
}
```

Expected rejection: condition is not `bool` (`SAEN-TYP-006`).

## Arithmetic failure example

```saen
fn main() -> i8 {
    return 127 + 1;
}
```

This is proposed to type-check, then produce the abstract runtime outcome `ArithmeticFailure`. A target-specific mechanism and any helper dependency must be specified before implementation qualification. A profile or build mode must not turn the result into wrapping arithmetic.

## Syntax outside Core 0.1

The following snippets illustrate possible future design topics only. They are not Core 0.1 syntax, are not reserved spellings, and make no promise about future syntax:

```text
// Illustrative only: capability-scoped memory-mapped access.
device_register.write(value)

// Illustrative only: borrowing with a stated lifetime.
inspect(&resource)

// Illustrative only: target-scoped assembly.
assembly_block(...)
```

Pointers, references, borrowing, capabilities, device access, and assembly require future RFC and specification review. These illustrations intentionally do not define grammar or semantics.
