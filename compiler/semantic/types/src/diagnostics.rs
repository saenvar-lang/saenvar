//! Type diagnostic details layered on the existing shared diagnostic record.

use saenvar_lexer::Span;

use crate::type_id::TypeId;

/// Structured facts associated with a type-phase diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiagnosticDetail {
    /// Index into `TypeCheckOutput::diagnostics`.
    pub diagnostic_index: usize,
    pub kind: DiagnosticType,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticType {
    TypeMismatch {
        expected: TypeId,
        observed: TypeId,
        related: Option<Span>,
    },
    IntegerOutOfRange {
        expected: TypeId,
    },
    ConstantEvaluationFailure,
    NonConstantExpression,
    MissingReturn {
        expected: TypeId,
    },
    WrongArgumentCount {
        expected: usize,
        observed: usize,
    },
    IncompatibleOperands {
        left: TypeId,
        right: TypeId,
    },
}
