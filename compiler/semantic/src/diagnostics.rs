//! Structured semantic diagnostics using the existing Core 0.1 identifiers.

use saenvar_lexer::{Diagnostic, DiagnosticCode, SecondaryLocation, Span};

pub(crate) fn duplicate_name(current: Span, previous: Span) -> Diagnostic {
    Diagnostic {
        code: DiagnosticCode::DuplicateSemanticName,
        severity: saenvar_lexer::Severity::Error,
        message: "duplicate declaration in the same namespace and scope".to_owned(),
        primary: current,
        secondary: vec![SecondaryLocation {
            label: "previous declaration".to_owned(),
            span: previous,
        }],
        rule_id: "SR-SCOPE-003",
    }
}

pub(crate) fn unresolved_name(span: Span) -> Diagnostic {
    Diagnostic::error(
        DiagnosticCode::UnresolvedSemanticName,
        "name has no visible declaration in this namespace",
        span,
        "SR-SCOPE-003",
    )
}

pub(crate) fn transfer_outside_loop(span: Span) -> Diagnostic {
    Diagnostic::error(
        DiagnosticCode::LoopTransferOutsideLoop,
        "loop transfer is not inside a while statement",
        span,
        "SR-FN-002",
    )
}
