mod support;

use saenvar_types::TypeCheckStatus;

#[test]
fn calls_check_forward_signatures_arity_and_argument_types() {
    let valid = support::fixture(
        "fn main() -> i32 { return later(42); } fn later(x: i64) -> i32 { return 1; }",
    );
    assert_eq!(
        valid.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        valid.typed.diagnostics
    );
    let mismatch = support::fixture(
        "fn id(x: i32) -> i32 { return x; } fn main() -> i32 { return id(true); }",
    );
    assert!(support::codes(&mismatch).contains(&"SAEN-TYP-007"));
    let arity =
        support::fixture("fn id(x: i32) -> i32 { return x; } fn main() -> i32 { return id(); }");
    assert!(support::codes(&arity).contains(&"SAEN-SEM-003"));
}

#[test]
fn mutual_recursion_uses_collected_signatures() {
    let result = support::fixture(
        "fn even(n: i32) -> bool { if n == 0 { return true; } else { return odd(n - 1); } } fn odd(n: i32) -> bool { if n == 0 { return false; } else { return even(n - 1); } } fn main() -> unit { return; }",
    );
    assert_eq!(
        result.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        result.typed.diagnostics
    );
}
