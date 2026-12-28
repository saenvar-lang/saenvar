//! Primitive categories and domain access.

use crate::integer_domain::{DomainError, IntegerDomain, integer_domain};
use crate::target_properties::TargetProperties;
use crate::type_id::TypeId;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrimitiveCategory {
    Integer,
    Boolean,
    Unit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrimitiveInfo {
    pub id: TypeId,
    pub category: PrimitiveCategory,
    pub signed: Option<bool>,
    pub fixed_width_bits: Option<u8>,
}

#[must_use]
pub const fn primitive_info(id: TypeId) -> PrimitiveInfo {
    match id {
        TypeId::I8 => info(id, PrimitiveCategory::Integer, Some(true), Some(8)),
        TypeId::I16 => info(id, PrimitiveCategory::Integer, Some(true), Some(16)),
        TypeId::I32 => info(id, PrimitiveCategory::Integer, Some(true), Some(32)),
        TypeId::I64 => info(id, PrimitiveCategory::Integer, Some(true), Some(64)),
        TypeId::U8 => info(id, PrimitiveCategory::Integer, Some(false), Some(8)),
        TypeId::U16 => info(id, PrimitiveCategory::Integer, Some(false), Some(16)),
        TypeId::U32 => info(id, PrimitiveCategory::Integer, Some(false), Some(32)),
        TypeId::U64 => info(id, PrimitiveCategory::Integer, Some(false), Some(64)),
        TypeId::ISIZE => info(id, PrimitiveCategory::Integer, Some(true), None),
        TypeId::USIZE => info(id, PrimitiveCategory::Integer, Some(false), None),
        TypeId::BOOL => info(id, PrimitiveCategory::Boolean, None, None),
        TypeId::UNIT => info(id, PrimitiveCategory::Unit, None, None),
        _ => info(id, PrimitiveCategory::Unit, None, None),
    }
}

const fn info(
    id: TypeId,
    category: PrimitiveCategory,
    signed: Option<bool>,
    fixed_width_bits: Option<u8>,
) -> PrimitiveInfo {
    PrimitiveInfo {
        id,
        category,
        signed,
        fixed_width_bits,
    }
}

#[must_use]
pub const fn is_integer(id: TypeId) -> bool {
    matches!(primitive_info(id).category, PrimitiveCategory::Integer)
}

pub fn domain(id: TypeId, target: TargetProperties) -> Result<IntegerDomain, DomainError> {
    integer_domain(id, target)
}
