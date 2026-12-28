mod support;

#[test]
fn return_types_and_structural_completeness_are_checked() {
    let mismatch = support::fixture("fn main() -> i32 { return true; }");
    assert!(support::codes(&mismatch).contains(&"SAEN-TYP-005"));
    let missing = support::fixture("fn main() -> i32 { if true { return 1; } }");
    assert!(support::codes(&missing).contains(&"SAEN-SEM-007"));
    let both = support::fixture("fn main() -> i32 { if true { return 1; } else { return 2; } }");
    assert!(
        both.typed.diagnostics.is_empty(),
        "{:?}",
        both.typed.diagnostics
    );
}

#[test]
fn unit_fallthrough_and_return_inside_loop_do_not_claim_loop_completion() {
    let unit = support::fixture("fn main() -> unit { let x: unit = (); }");
    assert!(
        unit.typed.diagnostics.is_empty(),
        "{:?}",
        unit.typed.diagnostics
    );
    let loop_only = support::fixture("fn main() -> i32 { while true { return 1; } }");
    assert!(support::codes(&loop_only).contains(&"SAEN-SEM-007"));
}
