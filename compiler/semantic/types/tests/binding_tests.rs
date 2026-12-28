mod support;

use saenvar_types::TypeCheckStatus;

#[test]
fn mutable_bindings_can_be_assigned_and_immutable_bindings_cannot() {
    let valid = support::fixture(
        "fn main() -> unit { var counter: i32 = 0; counter = counter + 1; return; }",
    );
    assert_eq!(
        valid.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        valid.typed.diagnostics
    );
    let invalid =
        support::fixture("fn main() -> unit { let counter: i32 = 0; counter = 1; return; }");
    assert!(support::codes(&invalid).contains(&"SAEN-SEM-004"));
}

#[test]
fn assignment_mismatch_and_parameter_immutability_are_checked() {
    let mismatch = support::fixture("fn main() -> unit { var x: i32 = 0; x = true; return; }");
    assert!(support::codes(&mismatch).contains(&"SAEN-TYP-004"));
    let parameter = support::fixture("fn f(x: i32) -> unit { x = 2; return; }");
    assert!(support::codes(&parameter).contains(&"SAEN-SEM-004"));
}
