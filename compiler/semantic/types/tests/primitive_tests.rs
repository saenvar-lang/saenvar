mod support;

use saenvar_types::integer_domain::integer_domain;
use saenvar_types::{PointerWidth, TargetProperties, TypeId};

#[test]
fn fixed_primitive_registry_and_domains_cover_core_types() {
    assert_eq!(TypeId::ALL.len(), 12);
    assert_eq!(
        integer_domain(TypeId::I8, TargetProperties::default())
            .unwrap()
            .signed_minimum(),
        Some(-128)
    );
    assert_eq!(
        integer_domain(TypeId::I64, TargetProperties::default())
            .unwrap()
            .signed_maximum(),
        Some(i64::MAX as i128)
    );
    assert_eq!(
        integer_domain(TypeId::U64, TargetProperties::default())
            .unwrap()
            .unsigned_maximum(),
        Some(u64::MAX as u128)
    );
}

#[test]
fn pointer_width_is_explicit_and_independent_of_host() {
    for (width, bits) in [
        (PointerWidth::Bits16, 16),
        (PointerWidth::Bits32, 32),
        (PointerWidth::Bits64, 64),
    ] {
        let domain = integer_domain(TypeId::USIZE, TargetProperties::new(width)).unwrap();
        assert_eq!(domain.width_bits(), bits);
        assert!(!domain.is_signed());
    }
    assert!(integer_domain(TypeId::ISIZE, TargetProperties::without_pointer_width()).is_err());
}

#[test]
fn target_dependent_source_requires_explicit_width() {
    let fixture = support::fixture_with_target(
        "fn main(x: usize) -> unit { return; }",
        TargetProperties::without_pointer_width(),
    );
    assert!(
        fixture
            .typed
            .diagnostics
            .iter()
            .any(|d| d.code.as_str() == "SAEN-TGT-001")
    );
}

#[test]
fn isize_and_usize_literal_domains_follow_explicit_pointer_width() {
    for (width, maximum) in [
        (PointerWidth::Bits16, "65535"),
        (PointerWidth::Bits32, "4294967295"),
        (PointerWidth::Bits64, "18446744073709551615"),
    ] {
        let input = format!("fn main() -> unit {{ let x: usize = {maximum}; return; }}");
        let result = support::fixture_with_target(&input, TargetProperties::new(width));
        assert!(
            result.typed.diagnostics.is_empty(),
            "{input}: {:?}",
            result.typed.diagnostics
        );
    }
}
