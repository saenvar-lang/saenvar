//! Lexical scope identities and source boundaries.

use saenvar_lexer::Span;

use saenvar_ast::BlockId;

use crate::SymbolId;

/// Deterministic, analysis-local identity for one lexical scope.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ScopeId(usize);

impl ScopeId {
    /// Zero-based index in the owning semantic output's scope table.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }

    pub(crate) const fn new(index: usize) -> Self {
        Self(index)
    }
}

/// AST construct that owns a lexical scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopeOwner {
    Module,
    Function { item_index: usize, body: BlockId },
    Block(BlockId),
}

/// Lexical scope with its parent, AST/source boundary, and declarations in source order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scope {
    pub id: ScopeId,
    pub parent: Option<ScopeId>,
    pub span: Span,
    pub owner: ScopeOwner,
    pub declarations: Vec<SymbolId>,
}
