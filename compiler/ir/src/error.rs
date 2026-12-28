//! Structured failures for lowering and verification.

use saenvar_lexer::Span;

/// Error category for invalid input, malformed IR, or a configured operational limit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IrErrorKind {
    InvalidSource,
    InvalidLexOutput,
    LexicalErrors,
    InvalidParseOutput,
    SyntaxErrors,
    InvalidSemanticOutput,
    SemanticErrors,
    InvalidTypeCheckOutput,
    TypeErrors,
    InvalidAst,
    InvalidSpan,
    InvalidIdentifier,
    DuplicateIdentifier,
    UnknownFunction,
    UnknownBlock,
    MissingEntryBlock,
    MissingTerminator,
    InvalidControlFlow,
    InvalidOperation,
    InvalidCall,
    InvalidReturn,
    InvalidConstant,
    InvalidSlot,
    ImmutableWrite,
    UninitializedRead,
    UndefinedValue,
    DuplicateValueDefinition,
    ValueNotAvailable,
    InvalidMerge,
    InvalidTargetProperties,
    ResourceLimit,
    Allocation,
}

/// One source-linked lowering or verifier error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IrError {
    pub kind: IrErrorKind,
    pub span: Option<Span>,
}

impl IrError {
    #[must_use]
    pub const fn new(kind: IrErrorKind, span: Option<Span>) -> Self {
        Self { kind, span }
    }
}
