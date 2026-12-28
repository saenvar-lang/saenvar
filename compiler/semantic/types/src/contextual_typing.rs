//! Checked contextual typing for mathematical integer literal values.

use crate::integer_domain::{DomainError, integer_domain};
use crate::target_properties::TargetProperties;
use crate::type_id::TypeId;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LiteralFitError {
    NonIntegerContext,
    UnsignedNegation,
    OutOfRange,
    MissingPointerWidth,
    TooLarge,
}

/// Exact mathematical integer value used before/after static contextualization.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntegerValue {
    Signed(i128),
    Unsigned(u128),
}

pub fn contextual_integer(
    magnitude: u128,
    negative: bool,
    expected: TypeId,
    target: TargetProperties,
) -> Result<IntegerValue, LiteralFitError> {
    let domain = integer_domain(expected, target).map_err(|error| match error {
        DomainError::NotInteger => LiteralFitError::NonIntegerContext,
        DomainError::MissingPointerWidth => LiteralFitError::MissingPointerWidth,
    })?;
    if negative {
        if !domain.is_signed() {
            return Err(LiteralFitError::UnsignedNegation);
        }
        let signed_magnitude = i128::try_from(magnitude).map_err(|_| LiteralFitError::TooLarge)?;
        let value = signed_magnitude
            .checked_neg()
            .ok_or(LiteralFitError::TooLarge)?;
        if !domain.contains_signed(value) {
            return Err(LiteralFitError::OutOfRange);
        }
        Ok(IntegerValue::Signed(value))
    } else if domain.is_signed() {
        let value = i128::try_from(magnitude).map_err(|_| LiteralFitError::TooLarge)?;
        if !domain.contains_signed(value) {
            return Err(LiteralFitError::OutOfRange);
        }
        Ok(IntegerValue::Signed(value))
    } else {
        if !domain.contains_unsigned(magnitude) {
            return Err(LiteralFitError::OutOfRange);
        }
        Ok(IntegerValue::Unsigned(magnitude))
    }
}
