//! Function signature collection records.

use saenvar_ast::BlockId;

use crate::SymbolId;

/// Collected function identity available before any function body is resolved.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FunctionInfo {
    pub symbol: SymbolId,
    pub item_index: usize,
    pub body: BlockId,
}
