//! Semantic declaration identities and source-backed symbol records.

use saenvar_lexer::Span;

use crate::{DeclarationNode, Namespace, ScopeId};

/// Deterministic, analysis-local identity for one declaration.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SymbolId(usize);

impl SymbolId {
    /// Zero-based index in the owning semantic output's symbol table.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }

    pub(crate) const fn new(index: usize) -> Self {
        Self(index)
    }
}

/// Declaration category recorded without applying type or assignment rules.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SymbolKind {
    Constant,
    Function,
    Parameter,
    ImmutableBinding,
    MutableBinding,
}

/// Source-backed semantic identity for a declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Symbol {
    pub id: SymbolId,
    pub kind: SymbolKind,
    pub namespace: Namespace,
    pub scope: ScopeId,
    pub declaration_span: Span,
    pub name_span: Span,
    pub declaration: DeclarationNode,
    /// False when the declaration duplicated an earlier name and was excluded from lookup.
    pub visible: bool,
}
