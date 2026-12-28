//! Static operator signature helpers.

use saenvar_ast::{BinaryOperator, UnaryOperator};

use crate::type_id::TypeId;

/// Returns the fixed result type for operators whose operands must be boolean.
#[must_use]
pub const fn boolean_unary_result(operator: UnaryOperator) -> Option<TypeId> {
    match operator {
        UnaryOperator::Not => Some(TypeId::BOOL),
        UnaryOperator::Negate => None,
    }
}

/// Whether a binary operator requires boolean operands.
#[must_use]
pub const fn is_boolean_binary(operator: BinaryOperator) -> bool {
    matches!(operator, BinaryOperator::And | BinaryOperator::Or)
}

/// Whether a binary operator requires integer operands and returns that same type.
#[must_use]
pub const fn is_integer_binary(operator: BinaryOperator) -> bool {
    matches!(
        operator,
        BinaryOperator::Multiply
            | BinaryOperator::Divide
            | BinaryOperator::Remainder
            | BinaryOperator::Add
            | BinaryOperator::Subtract
    )
}

/// Whether a binary operator requires same-type integer operands and returns bool.
#[must_use]
pub const fn is_relational(operator: BinaryOperator) -> bool {
    matches!(
        operator,
        BinaryOperator::Less
            | BinaryOperator::LessEqual
            | BinaryOperator::Greater
            | BinaryOperator::GreaterEqual
    )
}
