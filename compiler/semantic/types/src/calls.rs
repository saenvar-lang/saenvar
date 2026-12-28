//! Verified direct-call signature records.

use crate::type_id::TypeId;
use saenvar_sema::SymbolId;

/// Type-checked declaration signature used by direct named calls.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionSignature {
    pub symbol: SymbolId,
    pub item_index: usize,
    pub parameters: Vec<TypeId>,
    pub result: TypeId,
}
