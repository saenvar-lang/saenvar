mod support;

use saenvar_lexer::{DiagnosticCode, Severity};
use saenvar_sema::{AnalysisStatus, SemanticFailure};

use support::{fixture, span_text};

#[test]
fn semantic_codes_keep_their_existing_ids_and_error_severity() {
    assert_eq!(
        DiagnosticCode::DuplicateSemanticName.as_str(),
        "SAEN-SEM-001"
    );
    assert_eq!(
        DiagnosticCode::UnresolvedSemanticName.as_str(),
        "SAEN-SEM-002"
    );
    assert_eq!(
        DiagnosticCode::LoopTransferOutsideLoop.as_str(),
        "SAEN-SEM-005"
    );
    let fixture = fixture("fn f() -> unit { break; }");
    assert_eq!(fixture.semantic.status, AnalysisStatus::Errors);
    assert_eq!(fixture.semantic.diagnostics[0].severity, Severity::Error);
    assert_eq!(
        span_text(&fixture.source, fixture.semantic.diagnostics[0].primary),
        "break"
    );
    assert_eq!(fixture.semantic.diagnostics[0].rule_id, "SR-FN-002");
}

#[test]
fn duplicate_diagnostic_points_to_new_and_previous_declarations() {
    let fixture = fixture("fn f(x: i32, x: i32) -> unit { return; }");
    let diagnostic = &fixture.semantic.diagnostics[0];
    assert_eq!(diagnostic.code.as_str(), "SAEN-SEM-001");
    assert_eq!(span_text(&fixture.source, diagnostic.primary), "x");
    assert_eq!(diagnostic.secondary.len(), 1);
    assert_eq!(diagnostic.secondary[0].label, "previous declaration");
    assert_eq!(
        span_text(&fixture.source, diagnostic.secondary[0].span),
        "x"
    );
    assert_eq!(diagnostic.rule_id, "SR-SCOPE-003");
}

#[test]
fn upstream_failures_have_distinct_typed_semantic_failures() {
    let syntax = fixture("fn f() -> unit { let x: i32; }");
    assert_eq!(syntax.semantic.failure, Some(SemanticFailure::SyntaxErrors));

    let lexical = fixture("fn f() -> unit { @ return; }");
    assert_eq!(
        lexical.semantic.failure,
        Some(SemanticFailure::LexicalErrors)
    );
}
