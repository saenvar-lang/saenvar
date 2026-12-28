//! Initial semantic-analysis resource bounds.

use saenvar_lexer::LexFailure;
use saenvar_parser::ParseFailure;

/// Maximum combined symbols, scopes, and reference records accepted in one analysis.
pub const MAX_SEMANTIC_RECORDS: usize = 1_000_000;
/// Maximum diagnostics emitted by the semantic stage.
pub const MAX_SEMANTIC_DIAGNOSTICS: usize = 10_000;
/// Maximum explicit worklist entries used by iterative AST walks.
pub const MAX_SEMANTIC_WORKLIST: usize = 1_000_000;

/// Fatal input, invariant, or resource failure that prevents complete analysis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SemanticFailure {
    InvalidSource,
    InvalidLexOutput,
    LexingFailed(LexFailure),
    LexicalErrors,
    ParsingFailed(ParseFailure),
    SyntaxErrors,
    MissingSyntaxTree,
    SourceIdentityMismatch,
    InvalidAst,
    NodeLimit,
    SymbolLimit,
    ScopeLimit,
    ReferenceLimit,
    DiagnosticLimit,
    WorklistLimit,
    Allocation,
}
