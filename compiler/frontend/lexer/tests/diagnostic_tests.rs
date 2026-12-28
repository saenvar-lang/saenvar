use saenvar_lexer::{Diagnostic, DiagnosticCode, SecondaryLocation, Severity, Source, tokenize};

#[test]
fn lexical_codes_are_stable_and_structured() {
    assert_eq!(DiagnosticCode::InvalidSource.as_str(), "SAEN-LEX-001");
    assert_eq!(DiagnosticCode::MalformedInteger.as_str(), "SAEN-LEX-002");
    assert_eq!(
        DiagnosticCode::InvalidExecutableEntry.as_str(),
        "SAEN-SEM-006"
    );
    assert_eq!(
        DiagnosticCode::UnterminatedBlockComment.as_str(),
        "SAEN-LEX-003"
    );
    assert_eq!(
        DiagnosticCode::InvalidCarriageReturn.as_str(),
        "SAEN-LEX-004"
    );

    let source = Source::from_bytes("bad", b"12__3".to_vec()).expect("source loads");
    let output = tokenize(&source);
    let diagnostic = output.diagnostics.first().expect("diagnostic exists");
    assert_eq!(diagnostic.code, DiagnosticCode::MalformedInteger);
    assert_eq!(diagnostic.severity, Severity::Error);
    assert_eq!(diagnostic.rule_id, "SR-LEX-006");
    assert_eq!(
        (diagnostic.primary.start(), diagnostic.primary.end()),
        (0, 5)
    );
    assert!(output.has_errors());

    let mut with_secondary = Diagnostic::error(
        DiagnosticCode::InvalidSource,
        "test message",
        source.span(0, 1).expect("span is valid"),
        "SR-LEX-008",
    );
    with_secondary.secondary.push(SecondaryLocation {
        label: "related location".to_owned(),
        span: source.span(1, 2).expect("span is valid"),
    });
    assert_eq!(with_secondary.secondary.len(), 1);
}
