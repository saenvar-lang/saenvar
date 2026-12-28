//! Operational bounds for type checking and constant evaluation.

/// Maximum combined type, expression, signature, constant, and reachability records.
pub const MAX_TYPE_RECORDS: usize = 1_000_000;
/// Maximum entries in one explicit type/control-flow worklist.
pub const MAX_TYPE_WORKLIST: usize = 1_000_000;
/// Maximum diagnostics retained by the type phase.
pub const MAX_TYPE_DIAGNOSTICS: usize = 10_000;
/// Maximum constant-evaluator node visits in one analysis.
pub const MAX_CONST_EVAL_STEPS: usize = 1_000_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypeCheckStatus {
    Complete,
    Errors,
    Blocked,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypeCheckFailure {
    InvalidSource,
    InvalidLexOutput,
    LexingFailed,
    LexicalErrors,
    ParsingFailed,
    SyntaxErrors,
    MissingSyntaxTree,
    SourceIdentityMismatch,
    InvalidAst,
    InvalidSemanticOutput,
    SemanticErrors,
    OtherDeferredReason,
    NodeLimit,
    RecordLimit,
    WorklistLimit,
    DiagnosticLimit,
    ConstantStepLimit,
    Allocation,
}
