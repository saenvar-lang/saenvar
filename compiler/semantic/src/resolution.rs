//! Side-table results for identifier references.

use saenvar_ast::{ExprId, StmtId};
use saenvar_lexer::Span;

use crate::{Namespace, SymbolId};

/// AST location and role for one identifier use.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReferenceSite {
    ValueExpression(ExprId),
    DirectCallCallee(ExprId),
    AssignmentTarget(StmtId),
}

/// Explicit reason a reference is left for an unapproved rule.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeferredReason {
    /// Whether direct calls are allowed in constant expressions is part of unapproved SR-TYPE-008.
    ConstantInitializerCall,
}

/// Result for one reference; unresolved and deferred outcomes are never successful bindings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolutionTarget {
    Resolved(SymbolId),
    Unresolved,
    Deferred(DeferredReason),
}

/// Source-backed mapping from one AST reference site to its explicit result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReferenceResolution {
    pub site: ReferenceSite,
    pub namespace: Namespace,
    pub name_span: Span,
    pub target: ResolutionTarget,
}
