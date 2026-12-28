use crate::span::Span;

/// Stable source diagnostic identifiers used by the bounded frontend and semantic analysis.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DiagnosticCode {
    /// Invalid UTF-8 or unsupported source character.
    InvalidSource,
    /// Malformed integer literal.
    MalformedInteger,
    /// Block comment reached EOF without a closer.
    UnterminatedBlockComment,
    /// Bare CR or unsupported source control character.
    InvalidCarriageReturn,
    /// A required token or grammar construct is missing.
    ExpectedParserConstruct,
    /// A token sequence is outside the approved syntax grammar.
    UnexpectedParserSequence,
    /// A declaration duplicates a name in the same semantic namespace and scope.
    DuplicateSemanticName,
    /// A value or function name has no visible declaration.
    UnresolvedSemanticName,
    /// A loop transfer is not enclosed by a while statement.
    LoopTransferOutsideLoop,
    /// A function call has an invalid target or arity.
    InvalidCall,
    /// An executable compilation unit has no valid source-level main entry.
    InvalidExecutableEntry,
    /// An assignment target is not a mutable local binding.
    ImmutableAssignment,
    /// A non-unit function can reach its end without returning.
    MissingReturn,
    /// A statement follows an unconditional control transfer.
    UnreachableStatement,
    /// Required type does not match the expression type.
    TypeMismatch,
    /// An operator has invalid or incompatible operand types.
    InvalidOperands,
    /// An integer literal is outside the selected domain.
    IntegerOutOfRange,
    /// An assignment value does not match its binding type.
    AssignmentTypeMismatch,
    /// A returned value does not match the function result type.
    ReturnTypeMismatch,
    /// A condition is not boolean.
    ConditionTypeMismatch,
    /// A call argument does not match its parameter type.
    ArgumentTypeMismatch,
    /// A constant expression is ineligible or fails checked evaluation.
    InvalidConstantExpression,
    /// A target-dependent primitive needs an explicit pointer width.
    MissingTargetWidth,
}

impl DiagnosticCode {
    /// Stable public identifier from `specification/DIAGNOSTICS.md`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidSource => "SAEN-LEX-001",
            Self::MalformedInteger => "SAEN-LEX-002",
            Self::UnterminatedBlockComment => "SAEN-LEX-003",
            Self::InvalidCarriageReturn => "SAEN-LEX-004",
            Self::ExpectedParserConstruct => "SAEN-PAR-001",
            Self::UnexpectedParserSequence => "SAEN-PAR-002",
            Self::DuplicateSemanticName => "SAEN-SEM-001",
            Self::UnresolvedSemanticName => "SAEN-SEM-002",
            Self::LoopTransferOutsideLoop => "SAEN-SEM-005",
            Self::InvalidCall => "SAEN-SEM-003",
            Self::InvalidExecutableEntry => "SAEN-SEM-006",
            Self::ImmutableAssignment => "SAEN-SEM-004",
            Self::MissingReturn => "SAEN-SEM-007",
            Self::UnreachableStatement => "SAEN-SEM-008",
            Self::TypeMismatch => "SAEN-TYP-001",
            Self::InvalidOperands => "SAEN-TYP-002",
            Self::IntegerOutOfRange => "SAEN-TYP-003",
            Self::AssignmentTypeMismatch => "SAEN-TYP-004",
            Self::ReturnTypeMismatch => "SAEN-TYP-005",
            Self::ConditionTypeMismatch => "SAEN-TYP-006",
            Self::ArgumentTypeMismatch => "SAEN-TYP-007",
            Self::InvalidConstantExpression => "SAEN-TYP-008",
            Self::MissingTargetWidth => "SAEN-TGT-001",
        }
    }
}

/// Diagnostic severity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    Error,
    Warning,
    Note,
    Help,
}

/// Optional labeled source location associated with a diagnostic.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecondaryLocation {
    /// Human-readable relationship to the primary span.
    pub label: String,
    /// Related half-open source byte range.
    pub span: Span,
}

/// Structured diagnostic; rendering is intentionally left to a presentation layer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    /// Stable identifier.
    pub code: DiagnosticCode,
    /// Error, warning, note, or help level from the diagnostic specification.
    pub severity: Severity,
    /// Short explanatory text that is not a stable API identifier.
    pub message: String,
    /// Primary source location.
    pub primary: Span,
    /// Optional labeled secondary locations.
    pub secondary: Vec<SecondaryLocation>,
    /// Related approved lexical, syntactic, or semantic rule.
    pub rule_id: &'static str,
}

impl Diagnostic {
    /// Creates an error diagnostic with no secondary locations.
    #[must_use]
    pub fn error(
        code: DiagnosticCode,
        message: impl Into<String>,
        primary: Span,
        rule_id: &'static str,
    ) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            primary,
            secondary: Vec::new(),
            rule_id,
        }
    }
}
