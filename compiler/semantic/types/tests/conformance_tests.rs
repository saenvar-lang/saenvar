mod support;

use saenvar_lexer::Severity;
use saenvar_types::TypeCheckStatus;

#[test]
fn official_type_and_reachability_cases_match_expected_diagnostics() {
    let cases = [
        (
            "fn main() -> i8 { let low: i8 = -128; return low; }",
            true,
            None,
        ),
        (
            "fn main() -> i32 { let x = 2147483648; return x; }",
            false,
            Some("SAEN-TYP-003"),
        ),
        (
            "fn main() -> i32 { let x: i32 = 1; let y: i64 = x; return 0; }",
            false,
            Some("SAEN-TYP-001"),
        ),
        (
            "fn main() -> unit { if 1 {} return; }",
            false,
            Some("SAEN-TYP-006"),
        ),
        (
            "fn main() -> unit { let x: i32 = 1; x = 2; return; }",
            false,
            Some("SAEN-SEM-004"),
        ),
        (
            "fn id(x: i32) -> i32 { return x; } fn main() -> i32 { return id(true); }",
            false,
            Some("SAEN-TYP-007"),
        ),
        (
            "fn main() -> i32 { if true { return 1; } }",
            false,
            Some("SAEN-SEM-007"),
        ),
        (
            "const X: i32 = value(); fn value() -> i32 { return 1; } fn main() -> i32 { return X; }",
            false,
            Some("SAEN-TYP-008"),
        ),
    ];
    for (input, accepts, expected) in cases {
        let result = support::fixture(input);
        assert_eq!(
            result.typed.status == TypeCheckStatus::Complete,
            accepts,
            "input={input}; diagnostics={:?}",
            result.typed.diagnostics
        );
        if let Some(code) = expected {
            let diagnostic = result
                .typed
                .diagnostics
                .iter()
                .find(|d| d.code.as_str() == code)
                .unwrap_or_else(|| {
                    panic!("input={input}; diagnostics={:?}", result.typed.diagnostics)
                });
            let observed = result
                .source
                .slice(diagnostic.primary)
                .expect("diagnostic span is source backed");
            let expected_span_text = match code {
                "SAEN-TYP-003" => "2147483648",
                "SAEN-TYP-001" => "x",
                "SAEN-TYP-006" => "1",
                "SAEN-SEM-004" => "x",
                "SAEN-TYP-007" => "true",
                "SAEN-SEM-007" => "{ if true { return 1; } }",
                "SAEN-TYP-008" => "value()",
                _ => unreachable!("case table contains only expected codes"),
            };
            assert_eq!(observed, expected_span_text, "input={input}");
        }
    }
    let mutable = support::fixture("fn main() -> unit { var x: i32 = 1; x = 2; return; }");
    assert!(
        mutable.typed.diagnostics.is_empty(),
        "{:?}",
        mutable.typed.diagnostics
    );
    let arity =
        support::fixture("fn id(x: i32) -> i32 { return x; } fn main() -> i32 { return id(); }");
    let arity_diagnostic = arity
        .typed
        .diagnostics
        .iter()
        .find(|d| d.code.as_str() == "SAEN-SEM-003")
        .expect("missing arity diagnostic");
    assert_eq!(
        arity.source.slice(arity_diagnostic.primary).unwrap(),
        "id()"
    );
    let unreachable = support::fixture("fn main() -> i32 { return 0; let x: i32 = true; }");
    let mismatch = unreachable
        .typed
        .diagnostics
        .iter()
        .find(|d| d.code.as_str() == "SAEN-TYP-001")
        .expect("type error after return");
    assert_eq!(unreachable.source.slice(mismatch.primary).unwrap(), "true");
    let warning = unreachable
        .typed
        .diagnostics
        .iter()
        .find(|d| d.code.as_str() == "SAEN-SEM-008" && d.severity == Severity::Warning)
        .expect("unreachable warning");
    assert_eq!(
        unreachable.source.slice(warning.primary).unwrap(),
        "let x: i32 = true;"
    );
}
