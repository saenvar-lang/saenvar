//! Binding-related type facts.

use crate::type_id::TypeId;

/// Type and reassignment policy for one local binding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BindingType {
    pub ty: TypeId,
    pub mutable: bool,
}
