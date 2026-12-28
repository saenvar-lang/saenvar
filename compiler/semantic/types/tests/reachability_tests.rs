mod support;

use saenvar_lexer::Severity;
use saenvar_types::ReachabilityState;

#[test]
fn unreachable_statements_are_warned_and_still_type_checked() {
    let result = support::fixture("fn main() -> i32 { return 0; let x: i32 = true; }");
    assert!(
        result
            .typed
            .diagnostics
            .iter()
            .any(|d| d.code.as_str() == "SAEN-SEM-008" && d.severity == Severity::Warning)
    );
    assert!(support::codes(&result).contains(&"SAEN-TYP-001"));
    assert!(
        result
            .typed
            .reachability
            .contains(&ReachabilityState::Unreachable)
    );
}

#[test]
fn both_terminating_if_arms_make_following_code_unreachable() {
    let result =
        support::fixture("fn main() -> unit { if true { return; } else { return; } let x = 1; }");
    assert!(
        result
            .typed
            .diagnostics
            .iter()
            .any(|d| d.code.as_str() == "SAEN-SEM-008" && d.severity == Severity::Warning)
    );
}
