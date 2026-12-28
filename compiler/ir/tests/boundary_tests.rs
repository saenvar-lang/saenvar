mod support;

use saenvar_ir::{IrErrorKind, lower};
use saenvar_types::{PointerWidth, TargetProperties, TypeCheckStatus};

#[test]
fn ir_boundary_001_rejects_lexically_invalid_input_even_when_recovery_produces_tokens() {
    let fixture = support::fixture("fn main() -> unit { @ return; }");
    assert!(!fixture.lex.diagnostics.is_empty());
    assert_ne!(fixture.typed.status, TypeCheckStatus::Complete);
    let errors = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect_err("lexical errors block IR output");
    assert_eq!(errors[0].kind, IrErrorKind::LexicalErrors);
}

#[test]
fn ir_boundary_002_carries_explicit_target_properties_from_the_type_checker() {
    let target = TargetProperties::new(PointerWidth::Bits16);
    let fixture = support::fixture_with_target(
        "const LOW: isize = -32768; fn identity(value: usize) -> usize { return value; }",
        target,
    );
    assert_eq!(
        fixture.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        fixture.typed.diagnostics
    );
    let module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("target properties are carried as an explicit checker result");
    assert_eq!(fixture.typed.target_properties(), target);
    assert_eq!(module.target_properties, target);
}
