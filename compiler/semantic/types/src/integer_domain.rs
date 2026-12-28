//! Abstract integer domains independent of host integer layout.

use crate::target_properties::TargetProperties;
use crate::type_id::TypeId;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DomainError {
    NotInteger,
    MissingPointerWidth,
}

/// Signedness and value width of one Core 0.1 integer type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntegerDomain {
    signed: bool,
    width_bits: u8,
}

impl IntegerDomain {
    /// Whether this domain contains negative values.
    #[must_use]
    pub const fn is_signed(self) -> bool {
        self.signed
    }

    /// Bit width used to define this abstract integer value domain.
    #[must_use]
    pub const fn width_bits(self) -> u8 {
        self.width_bits
    }
}

impl IntegerDomain {
    #[must_use]
    pub const fn signed_minimum(self) -> Option<i128> {
        if self.signed {
            Some(-(1_i128 << (self.width_bits - 1)))
        } else {
            None
        }
    }

    #[must_use]
    pub const fn signed_maximum(self) -> Option<i128> {
        if self.signed {
            Some((1_i128 << (self.width_bits - 1)) - 1)
        } else {
            None
        }
    }

    #[must_use]
    pub const fn unsigned_maximum(self) -> Option<u128> {
        if self.signed {
            None
        } else {
            Some((1_u128 << self.width_bits) - 1)
        }
    }

    #[must_use]
    pub const fn contains_signed(self, value: i128) -> bool {
        match (self.signed_minimum(), self.signed_maximum()) {
            (Some(minimum), Some(maximum)) => value >= minimum && value <= maximum,
            _ => false,
        }
    }

    #[must_use]
    pub const fn contains_unsigned(self, value: u128) -> bool {
        match self.unsigned_maximum() {
            Some(maximum) => value <= maximum,
            None => false,
        }
    }
}

pub fn integer_domain(ty: TypeId, target: TargetProperties) -> Result<IntegerDomain, DomainError> {
    let fixed = match ty {
        TypeId::I8 => Some((true, 8)),
        TypeId::I16 => Some((true, 16)),
        TypeId::I32 => Some((true, 32)),
        TypeId::I64 => Some((true, 64)),
        TypeId::U8 => Some((false, 8)),
        TypeId::U16 => Some((false, 16)),
        TypeId::U32 => Some((false, 32)),
        TypeId::U64 => Some((false, 64)),
        TypeId::ISIZE | TypeId::USIZE => target
            .pointer_width()
            .map(|width| (ty == TypeId::ISIZE, width.bits())),
        TypeId::BOOL | TypeId::UNIT => return Err(DomainError::NotInteger),
        _ => return Err(DomainError::NotInteger),
    };
    fixed
        .map(|(signed, width_bits)| IntegerDomain { signed, width_bits })
        .ok_or(DomainError::MissingPointerWidth)
}
