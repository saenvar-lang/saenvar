mod support;

use saenvar_types::TypeCheckStatus;

#[test]
fn earlier_constants_and_checked_arithmetic_are_evaluated() {
    let result = support::fixture(
        "const BASE: i32 = 20; const TOTAL: i32 = BASE + 22; fn main() -> i32 { return TOTAL; }",
    );
    assert_eq!(
        result.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        result.typed.diagnostics
    );
    assert!(
        result
            .typed
            .constant_values
            .iter()
            .filter(|value| value.is_some())
            .count()
            == 2
    );
    let overflow = support::fixture("const BAD: i8 = 127 + 1; fn main() -> unit { return; }");
    assert!(support::codes(&overflow).contains(&"SAEN-TYP-008"));
}

#[test]
fn constant_calls_are_rejected_and_boolean_evaluation_short_circuits() {
    let call = support::fixture(
        "const X: i32 = value(); fn value() -> i32 { return 1; } fn main() -> i32 { return X; }",
    );
    assert!(support::codes(&call).contains(&"SAEN-TYP-008"));
    let skipped =
        support::fixture("const X: bool = false && (1 / 0 == 0); fn main() -> unit { return; }");
    assert_eq!(
        skipped.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        skipped.typed.diagnostics
    );
}

#[test]
fn checked_constant_arithmetic_covers_division_remainder_and_short_circuit() {
    for input in [
        "const X: i32 = 1 / 0; fn main() -> unit { return; }",
        "const X: i32 = 1 % 0; fn main() -> unit { return; }",
        "const X: i8 = -128 / -1; fn main() -> unit { return; }",
        "const X: i8 = -128 % -1; fn main() -> unit { return; }",
    ] {
        let result = support::fixture(input);
        assert!(
            support::codes(&result).contains(&"SAEN-TYP-008"),
            "{input}: {:?}",
            result.typed.diagnostics
        );
    }
    let signed = support::fixture(
        "const Q: i32 = -7 / 3; const R: i32 = -7 % 3; const S: i32 = 7 % -3; fn main() -> unit { return; }",
    );
    use saenvar_types::{ConstantValue, IntegerValue};
    let values: Vec<_> = signed
        .typed
        .constant_values
        .iter()
        .flatten()
        .copied()
        .collect();
    assert!(values.contains(&ConstantValue::Integer {
        ty: saenvar_types::TypeId::I32,
        value: IntegerValue::Signed(-2)
    }));
    assert!(values.contains(&ConstantValue::Integer {
        ty: saenvar_types::TypeId::I32,
        value: IntegerValue::Signed(-1)
    }));
    assert!(values.contains(&ConstantValue::Integer {
        ty: saenvar_types::TypeId::I32,
        value: IntegerValue::Signed(1)
    }));
    let skipped_right =
        support::fixture("const X: bool = true || (1 / 0 == 0); fn main() -> unit { return; }");
    assert!(
        skipped_right.typed.diagnostics.is_empty(),
        "{:?}",
        skipped_right.typed.diagnostics
    );
}
