mod support;

use saenvar_types::TypeCheckStatus;

#[test]
fn contextual_literals_cover_signed_minimum_and_unsigned_maximum() {
    let result = support::fixture(
        "fn main() -> unit { let low: i8 = -128; let max: u64 = 18446744073709551615; let defaulted = 42; return; }",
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
            .symbol_types
            .contains(&Some(saenvar_types::TypeId::I32))
    );
    assert!(
        result
            .typed
            .symbol_types
            .contains(&Some(saenvar_types::TypeId::U64))
    );
}

#[test]
fn grouped_signed_minimum_is_contextually_valid_and_unsigned_negation_fails() {
    let accepted = support::fixture("fn main() -> unit { let low: i8 = -((128)); return; }");
    assert_eq!(
        accepted.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        accepted.typed.diagnostics
    );
    let rejected = support::fixture("fn main() -> unit { let bad: u8 = -1; return; }");
    assert!(support::codes(&rejected).contains(&"SAEN-TYP-002"));
}

#[test]
fn default_and_contextual_ranges_are_checked_without_truncation() {
    let defaulted = support::fixture("fn main() -> i32 { let x = 2147483648; return 0; }");
    assert!(support::codes(&defaulted).contains(&"SAEN-TYP-003"));
    let too_wide = support::fixture("fn main() -> unit { let x: i8 = 128; return; }");
    assert!(support::codes(&too_wide).contains(&"SAEN-TYP-003"));
}

#[test]
fn each_fixed_integer_width_accepts_representative_domain_boundaries() {
    let result = support::fixture(
        "fn main() -> unit { let a: i8 = 127; let b: i16 = -32768; let c: i32 = -2147483648; let d: i64 = 9223372036854775807; let e: u8 = 255; let f: u16 = 65535; let g: u32 = 4294967295; let h: u64 = 18446744073709551615; return; }",
    );
    assert!(
        result.typed.diagnostics.is_empty(),
        "{:?}",
        result.typed.diagnostics
    );
}

#[test]
fn each_fixed_integer_width_rejects_values_outside_its_domain() {
    for (ty, value) in [
        ("i8", "128"),
        ("i16", "32768"),
        ("i32", "2147483648"),
        ("i64", "9223372036854775808"),
        ("u8", "256"),
        ("u16", "65536"),
        ("u32", "4294967296"),
        ("u64", "18446744073709551616"),
    ] {
        let input = format!("fn main() -> unit {{ let value: {ty} = {value}; return; }}");
        let result = support::fixture(&input);
        assert!(
            support::codes(&result).contains(&"SAEN-TYP-003"),
            "{input}: {:?}",
            result.typed.diagnostics
        );
    }
}
