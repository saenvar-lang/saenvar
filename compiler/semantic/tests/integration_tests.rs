mod support;

use saenvar_sema::{AnalysisStatus, Namespace, ResolutionTarget, SymbolKind};

use support::{fixture, span_text};

#[test]
fn full_frontend_pipeline_preserves_source_identity_and_stage_evidence() {
    let fixture =
        fixture("const GLOBAL: i32 = 1; fn main(arg: i32) -> unit { let local = GLOBAL; return; }");
    assert!(
        fixture.semantic.is_success(),
        "{:?}",
        fixture.semantic.diagnostics
    );
    assert_eq!(fixture.semantic.status, AnalysisStatus::Complete);
    assert_eq!(fixture.semantic.source_id, fixture.source.id());
    assert!(fixture.semantic.lexical_diagnostics.is_empty());
    assert!(fixture.semantic.syntax_diagnostics.is_empty());
    assert!(
        fixture
            .semantic
            .scopes
            .iter()
            .all(|scope| { scope.span.source_id() == fixture.semantic.source_id })
    );
    assert!(fixture.semantic.symbols.iter().all(|symbol| {
        symbol.name_span.source_id() == fixture.semantic.source_id
            && symbol.declaration_span.source_id() == fixture.semantic.source_id
    }));
    assert!(fixture.semantic.references.iter().any(|reference| {
        span_text(&fixture.source, reference.name_span) == "GLOBAL"
            && reference.namespace == Namespace::Value
            && matches!(reference.target, ResolutionTarget::Resolved(_))
    }));
    assert!(fixture.semantic.symbols.iter().any(|symbol| {
        symbol.kind == SymbolKind::Parameter
            && span_text(&fixture.source, symbol.name_span) == "arg"
    }));
}

#[test]
fn parser_error_nodes_and_diagnostics_never_become_semantic_success() {
    let fixture = fixture("fn f() -> unit { let value: i32; }");
    assert!(!fixture.semantic.is_success());
    assert_eq!(
        fixture.semantic.failure,
        Some(saenvar_sema::SemanticFailure::SyntaxErrors)
    );
    assert!(!fixture.semantic.syntax_diagnostics.is_empty());
}
