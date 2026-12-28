mod support;

use saenvar_types::TypeCheckStatus;

#[test]
fn exact_types_and_operator_signatures_are_enforced() {
    let conversion =
        support::fixture("fn main() -> i32 { let x: i32 = 1; let y: i64 = x; return 0; }");
    assert!(support::codes(&conversion).contains(&"SAEN-TYP-001"));
    let operators = support::fixture(
        "fn main() -> unit { let a: bool = !false && true || false; let b: bool = 1 < 2; let c: bool = () == (); return; }",
    );
    assert_eq!(
        operators.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        operators.typed.diagnostics
    );
    let invalid = support::fixture("fn main() -> unit { let x: bool = 1 + true; return; }");
    assert!(support::codes(&invalid).contains(&"SAEN-TYP-002"));
}

#[test]
fn integer_context_flows_through_arithmetic_operands() {
    let result = support::fixture("fn main() -> i64 { let x: i64 = 1 + 2 * 3; return x; }");
    assert_eq!(
        result.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        result.typed.diagnostics
    );
    let inferred_peer = support::fixture(
        "fn main() -> i64 { let x: i64 = 1; let y: i64 = 2; return 1 + (x + y); }",
    );
    assert_eq!(
        inferred_peer.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        inferred_peer.typed.diagnostics
    );
}
