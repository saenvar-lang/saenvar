//! Bounded evaluator for statically checked constant expressions.

use std::collections::HashMap;

use saenvar_ast::{BinaryOperator, ExprId, ExpressionKind, SyntaxTree, UnaryOperator};
use saenvar_lexer::Source;
use saenvar_sema::SymbolId;

use crate::contextual_typing::IntegerValue;
use crate::integer_domain::integer_domain;
use crate::target_properties::TargetProperties;
use crate::type_id::TypeId;

/// Typed value stored for a successfully evaluated top-level constant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConstantValue {
    Integer { ty: TypeId, value: IntegerValue },
    Boolean(bool),
    Unit,
}

impl ConstantValue {
    #[must_use]
    pub const fn ty(self) -> TypeId {
        match self {
            Self::Integer { ty, .. } => ty,
            Self::Boolean(_) => TypeId::BOOL,
            Self::Unit => TypeId::UNIT,
        }
    }
}

/// A constant initializer was ineligible, arithmetically invalid, or exceeded a bounded walk.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConstEvalError {
    NonConstant,
    ArithmeticFailure,
    StepLimit,
    InvalidTree,
    Allocation,
}

/// Borrowed inputs and shared per-analysis budget for one constant evaluation.
pub struct ConstEvalContext<'a> {
    pub source: &'a Source,
    pub tree: &'a SyntaxTree,
    pub expression_types: &'a [Option<TypeId>],
    pub resolved_constants: &'a [Option<SymbolId>],
    pub constant_values: &'a [Option<ConstantValue>],
    pub target: TargetProperties,
    pub remaining_steps: &'a mut usize,
}

#[derive(Clone, Copy)]
enum Task {
    Visit(ExprId),
    FinishGroup(ExprId, ExprId),
    FinishUnary(ExprId, UnaryOperator, ExprId),
    AfterLeft(ExprId, BinaryOperator, ExprId, ExprId),
    FinishBinary(ExprId, BinaryOperator, ExprId, ExprId),
}

/// Evaluates one already type-checked constant expression without recursive tree descent.
///
/// `resolved_constants` is indexed by expression ID and only contains symbol identities for
/// successfully resolved value references. `constant_values` is indexed by SymbolId.
pub fn evaluate_constant(
    context: &mut ConstEvalContext<'_>,
    root: ExprId,
) -> Result<ConstantValue, ConstEvalError> {
    let ConstEvalContext {
        source,
        tree,
        expression_types,
        resolved_constants,
        constant_values,
        target,
        remaining_steps,
    } = context;
    let target = *target;
    let mut values = HashMap::new();
    let mut work = Vec::new();
    work.try_reserve(1)
        .map_err(|_| ConstEvalError::Allocation)?;
    work.push(Task::Visit(root));
    while let Some(task) = work.pop() {
        if **remaining_steps == 0 {
            return Err(ConstEvalError::StepLimit);
        }
        **remaining_steps -= 1;
        match task {
            Task::Visit(id) => {
                let expression = tree.expression(id).ok_or(ConstEvalError::InvalidTree)?;
                let ty = expression_types
                    .get(id.index())
                    .copied()
                    .flatten()
                    .ok_or(ConstEvalError::InvalidTree)?;
                match &expression.kind {
                    ExpressionKind::IntegerLiteral => {
                        let spelling = source
                            .slice(expression.span)
                            .map_err(|_| ConstEvalError::InvalidTree)?;
                        let magnitude =
                            parse_magnitude(spelling).ok_or(ConstEvalError::ArithmeticFailure)?;
                        let value = literal_value(magnitude, ty, target)?;
                        set_value(&mut values, id, ConstantValue::Integer { ty, value })?;
                    }
                    ExpressionKind::BooleanLiteral(value) => {
                        set_value(&mut values, id, ConstantValue::Boolean(*value))?;
                    }
                    ExpressionKind::UnitLiteral => {
                        set_value(&mut values, id, ConstantValue::Unit)?;
                    }
                    ExpressionKind::Name(_) => {
                        let symbol = resolved_constants
                            .get(id.index())
                            .copied()
                            .flatten()
                            .ok_or(ConstEvalError::NonConstant)?;
                        let value = constant_values
                            .get(symbol.index())
                            .copied()
                            .flatten()
                            .ok_or(ConstEvalError::NonConstant)?;
                        set_value(&mut values, id, value)?;
                    }
                    ExpressionKind::Call { .. } => return Err(ConstEvalError::NonConstant),
                    ExpressionKind::Group(child) => {
                        work.try_reserve(2)
                            .map_err(|_| ConstEvalError::Allocation)?;
                        work.push(Task::FinishGroup(id, *child));
                        work.push(Task::Visit(*child));
                    }
                    ExpressionKind::Unary { operator, operand } => {
                        if *operator == UnaryOperator::Negate {
                            if let Some(literal) = grouped_integer_literal(tree, *operand)? {
                                let literal_node = tree
                                    .expression(literal)
                                    .ok_or(ConstEvalError::InvalidTree)?;
                                let spelling = source
                                    .slice(literal_node.span)
                                    .map_err(|_| ConstEvalError::InvalidTree)?;
                                let magnitude = parse_magnitude(spelling)
                                    .ok_or(ConstEvalError::ArithmeticFailure)?;
                                let domain = integer_domain(ty, target)
                                    .map_err(|_| ConstEvalError::ArithmeticFailure)?;
                                if !domain.is_signed() {
                                    return Err(ConstEvalError::ArithmeticFailure);
                                }
                                let positive = i128::try_from(magnitude)
                                    .map_err(|_| ConstEvalError::ArithmeticFailure)?;
                                let negative = positive
                                    .checked_neg()
                                    .ok_or(ConstEvalError::ArithmeticFailure)?;
                                if !domain.contains_signed(negative) {
                                    return Err(ConstEvalError::ArithmeticFailure);
                                }
                                set_value(
                                    &mut values,
                                    id,
                                    ConstantValue::Integer {
                                        ty,
                                        value: IntegerValue::Signed(negative),
                                    },
                                )?;
                            } else {
                                work.try_reserve(2)
                                    .map_err(|_| ConstEvalError::Allocation)?;
                                work.push(Task::FinishUnary(id, *operator, *operand));
                                work.push(Task::Visit(*operand));
                            }
                        } else {
                            work.try_reserve(2)
                                .map_err(|_| ConstEvalError::Allocation)?;
                            work.push(Task::FinishUnary(id, *operator, *operand));
                            work.push(Task::Visit(*operand));
                        }
                    }
                    ExpressionKind::Binary {
                        operator,
                        left,
                        right,
                    } => {
                        work.try_reserve(2)
                            .map_err(|_| ConstEvalError::Allocation)?;
                        work.push(Task::AfterLeft(id, *operator, *left, *right));
                        work.push(Task::Visit(*left));
                    }
                    ExpressionKind::Error => return Err(ConstEvalError::InvalidTree),
                }
            }
            Task::FinishGroup(parent, child) => {
                let value = get_value(&values, child)?;
                set_value(&mut values, parent, value)?;
            }
            Task::FinishUnary(parent, operator, child) => {
                let value = get_value(&values, child)?;
                let result = match (operator, value) {
                    (UnaryOperator::Not, ConstantValue::Boolean(value)) => {
                        ConstantValue::Boolean(!value)
                    }
                    (
                        UnaryOperator::Negate,
                        ConstantValue::Integer {
                            ty,
                            value: IntegerValue::Signed(value),
                        },
                    ) => {
                        let negated = value
                            .checked_neg()
                            .ok_or(ConstEvalError::ArithmeticFailure)?;
                        let domain = integer_domain(ty, target)
                            .map_err(|_| ConstEvalError::ArithmeticFailure)?;
                        if !domain.contains_signed(negated) {
                            return Err(ConstEvalError::ArithmeticFailure);
                        }
                        ConstantValue::Integer {
                            ty,
                            value: IntegerValue::Signed(negated),
                        }
                    }
                    _ => return Err(ConstEvalError::InvalidTree),
                };
                set_value(&mut values, parent, result)?;
            }
            Task::AfterLeft(parent, operator, left, right) => {
                let left_value = get_value(&values, left)?;
                if operator == BinaryOperator::And && left_value == ConstantValue::Boolean(false) {
                    set_value(&mut values, parent, ConstantValue::Boolean(false))?;
                } else if operator == BinaryOperator::Or
                    && left_value == ConstantValue::Boolean(true)
                {
                    set_value(&mut values, parent, ConstantValue::Boolean(true))?;
                } else {
                    work.try_reserve(2)
                        .map_err(|_| ConstEvalError::Allocation)?;
                    work.push(Task::FinishBinary(parent, operator, left, right));
                    work.push(Task::Visit(right));
                }
            }
            Task::FinishBinary(parent, operator, left, right) => {
                let left_value = get_value(&values, left)?;
                let right_value = get_value(&values, right)?;
                let result = apply_binary(operator, left_value, right_value, target)?;
                set_value(&mut values, parent, result)?;
            }
        }
    }
    get_value(&values, root)
}

fn parse_magnitude(text: &str) -> Option<u128> {
    let mut value = 0_u128;
    let mut digits = 0_usize;
    for byte in text.bytes() {
        if byte == b'_' {
            continue;
        }
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value
            .checked_mul(10)?
            .checked_add(u128::from(byte - b'0'))?;
        digits += 1;
    }
    (digits > 0).then_some(value)
}

fn literal_value(
    magnitude: u128,
    ty: TypeId,
    target: TargetProperties,
) -> Result<IntegerValue, ConstEvalError> {
    let domain = integer_domain(ty, target).map_err(|_| ConstEvalError::ArithmeticFailure)?;
    if domain.is_signed() {
        let value = i128::try_from(magnitude).map_err(|_| ConstEvalError::ArithmeticFailure)?;
        if !domain.contains_signed(value) {
            return Err(ConstEvalError::ArithmeticFailure);
        }
        Ok(IntegerValue::Signed(value))
    } else if domain.contains_unsigned(magnitude) {
        Ok(IntegerValue::Unsigned(magnitude))
    } else {
        Err(ConstEvalError::ArithmeticFailure)
    }
}

fn grouped_integer_literal(
    tree: &SyntaxTree,
    mut id: ExprId,
) -> Result<Option<ExprId>, ConstEvalError> {
    loop {
        let expression = tree.expression(id).ok_or(ConstEvalError::InvalidTree)?;
        match expression.kind {
            ExpressionKind::Group(child) => id = child,
            ExpressionKind::IntegerLiteral => return Ok(Some(id)),
            _ => return Ok(None),
        }
    }
}

fn get_value(
    values: &HashMap<ExprId, ConstantValue>,
    id: ExprId,
) -> Result<ConstantValue, ConstEvalError> {
    values.get(&id).copied().ok_or(ConstEvalError::InvalidTree)
}

fn set_value(
    values: &mut HashMap<ExprId, ConstantValue>,
    id: ExprId,
    value: ConstantValue,
) -> Result<(), ConstEvalError> {
    values
        .try_reserve(1)
        .map_err(|_| ConstEvalError::Allocation)?;
    values.insert(id, value);
    Ok(())
}

fn apply_binary(
    operator: BinaryOperator,
    left: ConstantValue,
    right: ConstantValue,
    target: TargetProperties,
) -> Result<ConstantValue, ConstEvalError> {
    use BinaryOperator as Op;
    match (left, right) {
        (ConstantValue::Boolean(a), ConstantValue::Boolean(b)) => match operator {
            Op::And => Ok(ConstantValue::Boolean(a && b)),
            Op::Or => Ok(ConstantValue::Boolean(a || b)),
            Op::Equal => Ok(ConstantValue::Boolean(a == b)),
            Op::NotEqual => Ok(ConstantValue::Boolean(a != b)),
            _ => Err(ConstEvalError::InvalidTree),
        },
        (ConstantValue::Unit, ConstantValue::Unit) => match operator {
            Op::Equal => Ok(ConstantValue::Boolean(true)),
            Op::NotEqual => Ok(ConstantValue::Boolean(false)),
            _ => Err(ConstEvalError::InvalidTree),
        },
        (
            ConstantValue::Integer {
                ty: left_ty,
                value: a,
            },
            ConstantValue::Integer {
                ty: right_ty,
                value: b,
            },
        ) if left_ty == right_ty => {
            let domain =
                integer_domain(left_ty, target).map_err(|_| ConstEvalError::ArithmeticFailure)?;
            if domain.is_signed() {
                let (IntegerValue::Signed(a), IntegerValue::Signed(b)) = (a, b) else {
                    return Err(ConstEvalError::InvalidTree);
                };
                let comparison = match operator {
                    Op::Less => Some(a < b),
                    Op::LessEqual => Some(a <= b),
                    Op::Greater => Some(a > b),
                    Op::GreaterEqual => Some(a >= b),
                    Op::Equal => Some(a == b),
                    Op::NotEqual => Some(a != b),
                    _ => None,
                };
                if let Some(result) = comparison {
                    return Ok(ConstantValue::Boolean(result));
                }
                let result = match operator {
                    Op::Add => a.checked_add(b),
                    Op::Subtract => a.checked_sub(b),
                    Op::Multiply => a.checked_mul(b),
                    Op::Divide => a.checked_div(b),
                    Op::Remainder => {
                        if a == domain.signed_minimum().unwrap_or(i128::MIN) && b == -1 {
                            None
                        } else {
                            a.checked_rem(b)
                        }
                    }
                    _ => return Err(ConstEvalError::InvalidTree),
                }
                .ok_or(ConstEvalError::ArithmeticFailure)?;
                if !domain.contains_signed(result) {
                    return Err(ConstEvalError::ArithmeticFailure);
                }
                Ok(ConstantValue::Integer {
                    ty: left_ty,
                    value: IntegerValue::Signed(result),
                })
            } else {
                let (IntegerValue::Unsigned(a), IntegerValue::Unsigned(b)) = (a, b) else {
                    return Err(ConstEvalError::InvalidTree);
                };
                let comparison = match operator {
                    Op::Less => Some(a < b),
                    Op::LessEqual => Some(a <= b),
                    Op::Greater => Some(a > b),
                    Op::GreaterEqual => Some(a >= b),
                    Op::Equal => Some(a == b),
                    Op::NotEqual => Some(a != b),
                    _ => None,
                };
                if let Some(result) = comparison {
                    return Ok(ConstantValue::Boolean(result));
                }
                let result = match operator {
                    Op::Add => a.checked_add(b),
                    Op::Subtract => a.checked_sub(b),
                    Op::Multiply => a.checked_mul(b),
                    Op::Divide => a.checked_div(b),
                    Op::Remainder => a.checked_rem(b),
                    _ => return Err(ConstEvalError::InvalidTree),
                }
                .ok_or(ConstEvalError::ArithmeticFailure)?;
                if !domain.contains_unsigned(result) {
                    return Err(ConstEvalError::ArithmeticFailure);
                }
                Ok(ConstantValue::Integer {
                    ty: left_ty,
                    value: IntegerValue::Unsigned(result),
                })
            }
        }
        _ => Err(ConstEvalError::InvalidTree),
    }
}
