//! Independent structural, typing, CFG, and value-availability verification.

use std::collections::{HashMap, HashSet};

use saenvar_lexer::Source;
use saenvar_sema::SymbolId;
use saenvar_types::integer_domain::integer_domain;
use saenvar_types::{ConstantValue, IntegerValue, TypeId};

use crate::error::{IrError, IrErrorKind};
use crate::limits::{
    MAX_IR_BLOCKS_PER_FUNCTION, MAX_IR_CONSTANTS, MAX_IR_EDGES_PER_FUNCTION, MAX_IR_ERRORS,
    MAX_IR_FUNCTIONS, MAX_IR_INSTRUCTIONS_PER_FUNCTION, MAX_IR_VALUES_PER_FUNCTION,
    MAX_IR_VERIFY_STEPS,
};
use crate::module::{
    BlockId, CheckedOp, CompareOp, InstructionKind, IrFunction, IrModule, SlotId, StoreMode,
    TerminatorKind, ValueId,
};

#[derive(Clone, Copy)]
struct DefSite {
    block: usize,
    instruction: usize,
    at_entry: bool,
}

/// Verifies a module independently from the lowering implementation.
pub fn verify(module: &IrModule, source: &Source) -> Result<(), Vec<IrError>> {
    let mut errors = Vec::new();
    if module.constants.len() > MAX_IR_CONSTANTS || module.functions.len() > MAX_IR_FUNCTIONS {
        return Err(vec![IrError::new(IrErrorKind::ResourceLimit, None)]);
    }
    if source.text().is_err()
        || module.source_id != source.id()
        || module.source_len != source.len()
    {
        push_error(&mut errors, IrErrorKind::InvalidSource, None);
    }
    for constant in &module.constants {
        if !valid_span(source, constant.span) {
            push_error(&mut errors, IrErrorKind::InvalidSpan, Some(constant.span));
        }
        if constant.value.ty() != constant.ty
            || !valid_constant(constant.value, constant.ty, module.target_properties)
        {
            push_error(
                &mut errors,
                IrErrorKind::InvalidConstant,
                Some(constant.span),
            );
        }
    }

    let mut all_symbols = HashSet::new();
    let Some(symbol_count) = module.constants.len().checked_add(module.functions.len()) else {
        return Err(vec![IrError::new(IrErrorKind::ResourceLimit, None)]);
    };
    if all_symbols.try_reserve(symbol_count).is_err() {
        return Err(vec![IrError::new(IrErrorKind::Allocation, None)]);
    }
    for constant in &module.constants {
        if !all_symbols.insert(constant.symbol) {
            push_error(
                &mut errors,
                IrErrorKind::DuplicateIdentifier,
                Some(constant.span),
            );
        }
    }
    let mut functions_by_symbol = HashMap::new();
    if functions_by_symbol
        .try_reserve(module.functions.len())
        .is_err()
    {
        return Err(vec![IrError::new(IrErrorKind::Allocation, None)]);
    }
    for function in &module.functions {
        if !all_symbols.insert(function.symbol) {
            push_error(
                &mut errors,
                IrErrorKind::DuplicateIdentifier,
                Some(function.span),
            );
        }
        if functions_by_symbol
            .insert(function.symbol, function)
            .is_some()
        {
            push_error(
                &mut errors,
                IrErrorKind::DuplicateIdentifier,
                Some(function.span),
            );
        }
    }
    for function in &module.functions {
        verify_function(module, source, function, &functions_by_symbol, &mut errors);
        if errors.len() >= MAX_IR_ERRORS {
            break;
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn verify_function(
    module: &IrModule,
    source: &Source,
    function: &IrFunction,
    functions: &HashMap<SymbolId, &IrFunction>,
    errors: &mut Vec<IrError>,
) {
    if !valid_span(source, function.span) {
        push_error(errors, IrErrorKind::InvalidSpan, Some(function.span));
    }
    if function.blocks.is_empty() || function.entry.0 >= function.blocks.len() {
        push_error(errors, IrErrorKind::MissingEntryBlock, Some(function.span));
        return;
    }
    if function.blocks.len() > MAX_IR_BLOCKS_PER_FUNCTION
        || function.value_types.len() > MAX_IR_VALUES_PER_FUNCTION
        || function.slots.len() > MAX_IR_VALUES_PER_FUNCTION
        || function.parameters.len() > MAX_IR_VALUES_PER_FUNCTION
    {
        push_error(errors, IrErrorKind::ResourceLimit, Some(function.span));
        return;
    }
    if !has_width(function.result, module) {
        push_error(
            errors,
            IrErrorKind::InvalidTargetProperties,
            Some(function.span),
        );
    }
    for ty in &function.value_types {
        if !has_width(*ty, module) {
            push_error(
                errors,
                IrErrorKind::InvalidTargetProperties,
                Some(function.span),
            );
        }
    }
    for (index, slot) in function.slots.iter().enumerate() {
        if slot.id.0 != index || !valid_span(source, slot.span) || !has_width(slot.ty, module) {
            push_error(errors, IrErrorKind::InvalidSlot, Some(slot.span));
        }
    }
    let mut parameter_symbols = HashSet::new();
    if parameter_symbols
        .try_reserve(function.parameters.len())
        .is_err()
    {
        push_error(errors, IrErrorKind::Allocation, Some(function.span));
        return;
    }
    for parameter in &function.parameters {
        if !parameter_symbols.insert(parameter.symbol)
            || !valid_span(source, parameter.span)
            || !has_width(parameter.ty, module)
        {
            push_error(errors, IrErrorKind::InvalidIdentifier, Some(parameter.span));
        }
    }

    let block_count = function.blocks.len();
    let mut successors = match filled_vec(block_count, Vec::<usize>::new()) {
        Ok(values) => values,
        Err(()) => {
            push_error(errors, IrErrorKind::Allocation, Some(function.span));
            return;
        }
    };
    let mut predecessors = match filled_vec(block_count, Vec::<usize>::new()) {
        Ok(values) => values,
        Err(()) => {
            push_error(errors, IrErrorKind::Allocation, Some(function.span));
            return;
        }
    };
    let mut edges = 0_usize;
    let mut defs = match filled_vec(function.value_types.len(), None::<DefSite>) {
        Ok(values) => values,
        Err(()) => {
            push_error(errors, IrErrorKind::Allocation, Some(function.span));
            return;
        }
    };
    let mut slot_initializers = match filled_vec(function.slots.len(), None::<DefSite>) {
        Ok(values) => values,
        Err(()) => {
            push_error(errors, IrErrorKind::Allocation, Some(function.span));
            return;
        }
    };
    let mut total_instructions = 0_usize;

    for parameter in &function.parameters {
        if !valid_span(source, parameter.span)
            || function.value_types.get(parameter.value.0).copied() != Some(parameter.ty)
            || !define(
                &mut defs,
                parameter.value,
                DefSite {
                    block: function.entry.0,
                    instruction: 0,
                    at_entry: true,
                },
            )
        {
            push_error(
                errors,
                IrErrorKind::DuplicateValueDefinition,
                Some(parameter.span),
            );
        }
    }

    for (block_index, block) in function.blocks.iter().enumerate() {
        if block.id.0 != block_index {
            push_error(errors, IrErrorKind::DuplicateIdentifier, block.span);
        }
        if block.span.is_some_and(|span| !valid_span(source, span)) {
            push_error(errors, IrErrorKind::InvalidSpan, block.span);
        }
        if block.terminator.is_none() {
            push_error(errors, IrErrorKind::MissingTerminator, block.span);
            continue;
        }
        total_instructions = match total_instructions.checked_add(block.instructions.len()) {
            Some(total) if total <= MAX_IR_INSTRUCTIONS_PER_FUNCTION => total,
            _ => {
                push_error(errors, IrErrorKind::ResourceLimit, block.span);
                return;
            }
        };
        for (instruction_index, instruction) in block.instructions.iter().enumerate() {
            if instruction
                .span
                .is_some_and(|span| !valid_span(source, span))
            {
                push_error(errors, IrErrorKind::InvalidSpan, instruction.span);
            }
            verify_instruction(
                module,
                function,
                block_index,
                instruction_index,
                instruction,
                &mut defs,
                &mut slot_initializers,
                errors,
            );
        }
        let term = block.terminator.as_ref().map(|term| &term.kind);
        if block
            .terminator
            .as_ref()
            .is_some_and(|term| term.span.is_some_and(|span| !valid_span(source, span)))
        {
            push_error(
                errors,
                IrErrorKind::InvalidSpan,
                block.terminator.as_ref().and_then(|term| term.span),
            );
        }
        if let Some(term) = term {
            match term {
                TerminatorKind::Jump { target } => add_edge(
                    block_index,
                    *target,
                    &mut successors,
                    &mut predecessors,
                    &mut edges,
                    errors,
                ),
                TerminatorKind::Branch {
                    then_block,
                    else_block,
                    ..
                } => {
                    if then_block == else_block {
                        push_error(
                            errors,
                            IrErrorKind::InvalidControlFlow,
                            block.terminator.as_ref().and_then(|term| term.span),
                        );
                    }
                    add_edge(
                        block_index,
                        *then_block,
                        &mut successors,
                        &mut predecessors,
                        &mut edges,
                        errors,
                    );
                    add_edge(
                        block_index,
                        *else_block,
                        &mut successors,
                        &mut predecessors,
                        &mut edges,
                        errors,
                    );
                }
                TerminatorKind::CheckedUnary {
                    success, failure, ..
                }
                | TerminatorKind::CheckedBinary {
                    success, failure, ..
                }
                | TerminatorKind::Call {
                    success, failure, ..
                } => {
                    add_edge(
                        block_index,
                        *success,
                        &mut successors,
                        &mut predecessors,
                        &mut edges,
                        errors,
                    );
                    add_edge(
                        block_index,
                        *failure,
                        &mut successors,
                        &mut predecessors,
                        &mut edges,
                        errors,
                    );
                    if *success == *failure {
                        push_error(
                            errors,
                            IrErrorKind::InvalidControlFlow,
                            block.terminator.as_ref().and_then(|term| term.span),
                        );
                    }
                }
                TerminatorKind::Return { .. } | TerminatorKind::ArithmeticFailure => {}
            }
        }
    }
    if edges > MAX_IR_EDGES_PER_FUNCTION {
        push_error(errors, IrErrorKind::ResourceLimit, Some(function.span));
        return;
    }
    if errors.len() >= MAX_IR_ERRORS {
        return;
    }

    for (index, block) in function.blocks.iter().enumerate() {
        let Some(term) = block.terminator.as_ref() else {
            continue;
        };
        verify_terminator(module, function, index, term, functions, errors);
        if let TerminatorKind::CheckedUnary {
            success, failure, ..
        }
        | TerminatorKind::CheckedBinary {
            success, failure, ..
        }
        | TerminatorKind::Call {
            success, failure, ..
        } = term.kind
        {
            if !is_arithmetic_failure(function, failure) {
                push_error(errors, IrErrorKind::InvalidControlFlow, term.span);
            }
            let success_count = function
                .blocks
                .get(success.0)
                .map(|success_block| {
                    success_block.instructions.iter().filter(|instruction| {
                        matches!(instruction.kind, InstructionKind::SuccessResult { operation, .. } if operation.0 == index)
                    }).count()
                })
                .unwrap_or(0);
            if success_count != 1 {
                push_error(errors, IrErrorKind::InvalidOperation, term.span);
            }
            if predecessors
                .get(success.0)
                .is_none_or(|incoming| incoming.len() != 1 || incoming[0] != index)
            {
                push_error(errors, IrErrorKind::InvalidOperation, term.span);
            }
        }
    }

    let (reachable, idom, mut steps) =
        compute_dominators(function.entry.0, &successors, &predecessors, errors);
    if reachable.iter().any(|is_reachable| !is_reachable) {
        for (index, reachable) in reachable.iter().enumerate() {
            if !reachable {
                push_error(
                    errors,
                    IrErrorKind::InvalidControlFlow,
                    function.blocks.get(index).and_then(|block| block.span),
                );
            }
        }
    }
    let Some(idom) = idom else { return };
    let (tin, tout) = dominator_intervals(&idom, function.entry.0, errors);
    for (block_index, block) in function.blocks.iter().enumerate() {
        for (instruction_index, instruction) in block.instructions.iter().enumerate() {
            match &instruction.kind {
                InstructionKind::Constant { .. } | InstructionKind::SuccessResult { .. } => {}
                InstructionKind::BooleanNot { operand, .. } => {
                    check_value_use(
                        *operand,
                        block_index,
                        instruction_index,
                        &defs,
                        &tin,
                        &tout,
                        errors,
                        &mut steps,
                        instruction.span,
                    );
                }
                InstructionKind::Compare { left, right, .. } => {
                    check_value_use(
                        *left,
                        block_index,
                        instruction_index,
                        &defs,
                        &tin,
                        &tout,
                        errors,
                        &mut steps,
                        instruction.span,
                    );
                    check_value_use(
                        *right,
                        block_index,
                        instruction_index,
                        &defs,
                        &tin,
                        &tout,
                        errors,
                        &mut steps,
                        instruction.span,
                    );
                }
                InstructionKind::LoadSlot { slot, .. } => verify_slot_read(
                    *slot,
                    block_index,
                    instruction_index,
                    &slot_initializers,
                    &function.slots,
                    &tin,
                    &tout,
                    errors,
                    instruction.span,
                ),
                InstructionKind::StoreSlot { slot, value, mode } => {
                    check_value_use(
                        *value,
                        block_index,
                        instruction_index,
                        &defs,
                        &tin,
                        &tout,
                        errors,
                        &mut steps,
                        instruction.span,
                    );
                    let value_is_available = value_available(
                        *value,
                        block_index,
                        instruction_index,
                        true,
                        &defs,
                        &tin,
                        &tout,
                    );
                    if value_is_available && *mode == StoreMode::Assign {
                        verify_slot_read(
                            *slot,
                            block_index,
                            instruction_index,
                            &slot_initializers,
                            &function.slots,
                            &tin,
                            &tout,
                            errors,
                            instruction.span,
                        );
                    }
                }
                InstructionKind::MergeValue { incoming, .. } => {
                    verify_merge(
                        block_index,
                        incoming,
                        &predecessors,
                        &defs,
                        &tin,
                        &tout,
                        errors,
                        &mut steps,
                    );
                }
            }
            if steps > MAX_IR_VERIFY_STEPS {
                push_error(errors, IrErrorKind::ResourceLimit, instruction.span);
                return;
            }
        }
        if let Some(term) = &block.terminator {
            match &term.kind {
                TerminatorKind::Jump { .. } | TerminatorKind::ArithmeticFailure => {}
                TerminatorKind::Branch { condition, .. }
                | TerminatorKind::CheckedUnary {
                    operand: condition, ..
                } => {
                    check_value_use(
                        *condition,
                        block_index,
                        block.instructions.len(),
                        &defs,
                        &tin,
                        &tout,
                        errors,
                        &mut steps,
                        term.span,
                    );
                }
                TerminatorKind::CheckedBinary { left, right, .. } => {
                    check_value_use(
                        *left,
                        block_index,
                        block.instructions.len(),
                        &defs,
                        &tin,
                        &tout,
                        errors,
                        &mut steps,
                        term.span,
                    );
                    check_value_use(
                        *right,
                        block_index,
                        block.instructions.len(),
                        &defs,
                        &tin,
                        &tout,
                        errors,
                        &mut steps,
                        term.span,
                    );
                }
                TerminatorKind::Call { arguments, .. } => {
                    for argument in arguments {
                        check_value_use(
                            *argument,
                            block_index,
                            block.instructions.len(),
                            &defs,
                            &tin,
                            &tout,
                            errors,
                            &mut steps,
                            term.span,
                        );
                    }
                }
                TerminatorKind::Return { value } => check_value_use(
                    *value,
                    block_index,
                    block.instructions.len(),
                    &defs,
                    &tin,
                    &tout,
                    errors,
                    &mut steps,
                    term.span,
                ),
            }
        }
    }
    for (index, def) in defs.iter().enumerate() {
        if def.is_none() {
            push_error(
                errors,
                IrErrorKind::UndefinedValue,
                function.value_types.get(index).map(|_| function.span),
            );
        }
    }
    for (index, initializer) in slot_initializers.iter().enumerate() {
        if initializer.is_none() {
            let span = function.slots.get(index).map(|slot| slot.span);
            push_error(errors, IrErrorKind::UninitializedRead, span);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn verify_instruction(
    module: &IrModule,
    function: &IrFunction,
    block: usize,
    instruction_index: usize,
    instruction: &crate::module::Instruction,
    defs: &mut [Option<DefSite>],
    slot_initializers: &mut [Option<DefSite>],
    errors: &mut Vec<IrError>,
) {
    let site = DefSite {
        block,
        instruction: instruction_index,
        at_entry: false,
    };
    let mut define_result = |value: ValueId, expected: Option<TypeId>| {
        if function.value_types.get(value.0).copied().is_none()
            || expected.is_some_and(|ty| function.value_types.get(value.0).copied() != Some(ty))
            || !define(defs, value, site)
        {
            push_error(
                errors,
                IrErrorKind::DuplicateValueDefinition,
                instruction.span,
            );
        }
    };
    match &instruction.kind {
        InstructionKind::Constant { result, value } => {
            define_result(*result, Some(value.ty()));
            if function
                .value_types
                .get(result.0)
                .is_some_and(|ty| !valid_constant(*value, *ty, module.target_properties))
            {
                push_error(errors, IrErrorKind::InvalidConstant, instruction.span);
            }
        }
        InstructionKind::LoadSlot { result, slot } => {
            let ty = function.slots.get(slot.0).map(|slot| slot.ty);
            define_result(*result, ty);
            if ty.is_none() {
                push_error(errors, IrErrorKind::InvalidSlot, instruction.span);
            }
        }
        InstructionKind::StoreSlot { slot, value, mode } => {
            let Some(slot_record) = function.slots.get(slot.0) else {
                push_error(errors, IrErrorKind::InvalidSlot, instruction.span);
                return;
            };
            if function.value_types.get(value.0).copied() != Some(slot_record.ty) {
                push_error(errors, IrErrorKind::InvalidOperation, instruction.span);
            }
            if *mode == StoreMode::Assign && !slot_record.mutable {
                push_error(errors, IrErrorKind::ImmutableWrite, instruction.span);
            }
            if *mode == StoreMode::Initialize {
                if slot_initializers[slot.0].replace(site).is_some() {
                    push_error(errors, IrErrorKind::InvalidSlot, instruction.span);
                }
            } else if !slot_record.mutable {
                push_error(errors, IrErrorKind::ImmutableWrite, instruction.span);
            }
        }
        InstructionKind::BooleanNot { result, operand } => {
            define_result(*result, Some(TypeId::BOOL));
            if function.value_types.get(operand.0).copied() != Some(TypeId::BOOL) {
                push_error(errors, IrErrorKind::InvalidOperation, instruction.span);
            }
        }
        InstructionKind::Compare {
            result,
            op,
            left,
            right,
        } => {
            define_result(*result, Some(TypeId::BOOL));
            let left_type = function.value_types.get(left.0).copied();
            let right_type = function.value_types.get(right.0).copied();
            let valid = left_type.is_some()
                && left_type == right_type
                && (matches!(op, CompareOp::Equal | CompareOp::NotEqual)
                    || left_type.is_some_and(is_integer_type));
            if !valid {
                push_error(errors, IrErrorKind::InvalidOperation, instruction.span);
            }
        }
        InstructionKind::SuccessResult { result, operation } => {
            let Some(operation_block) = function.blocks.get(operation.0) else {
                push_error(errors, IrErrorKind::UnknownBlock, instruction.span);
                return;
            };
            let Some(term) = operation_block.terminator.as_ref() else {
                push_error(errors, IrErrorKind::InvalidOperation, instruction.span);
                return;
            };
            let expected = match term.kind {
                TerminatorKind::CheckedUnary {
                    success, operand, ..
                } if success.0 == block => function.value_types.get(operand.0).copied(),
                TerminatorKind::CheckedBinary {
                    success,
                    left,
                    right,
                    ..
                } if success.0 == block
                    && function.value_types.get(left.0) == function.value_types.get(right.0) =>
                {
                    function.value_types.get(left.0).copied()
                }
                TerminatorKind::Call {
                    success, callee, ..
                } if success.0 == block => module
                    .functions
                    .iter()
                    .find(|candidate| candidate.symbol == callee)
                    .map(|candidate| candidate.result),
                _ => None,
            };
            define_result(*result, expected);
            if instruction_index != 0 || expected.is_none() {
                push_error(errors, IrErrorKind::InvalidOperation, instruction.span);
            }
        }
        InstructionKind::MergeValue { result, incoming } => {
            define_result(*result, None);
            if instruction_index != 0 || incoming.is_empty() {
                push_error(errors, IrErrorKind::InvalidMerge, instruction.span);
            }
            let result_type = function.value_types.get(result.0).copied();
            if incoming
                .iter()
                .any(|edge| function.value_types.get(edge.value.0).copied() != result_type)
            {
                push_error(errors, IrErrorKind::InvalidMerge, instruction.span);
            }
        }
    }
}

fn verify_terminator(
    module: &IrModule,
    function: &IrFunction,
    block: usize,
    term: &crate::module::Terminator,
    functions: &HashMap<SymbolId, &IrFunction>,
    errors: &mut Vec<IrError>,
) {
    match &term.kind {
        TerminatorKind::Jump { .. } | TerminatorKind::ArithmeticFailure => {}
        TerminatorKind::Branch { condition, .. } => {
            if function.value_types.get(condition.0).copied() != Some(TypeId::BOOL) {
                push_error(errors, IrErrorKind::InvalidControlFlow, term.span);
            }
        }
        TerminatorKind::CheckedUnary { op, operand, .. } => {
            let ty = function.value_types.get(operand.0).copied();
            if *op != CheckedOp::Negate
                || ty.is_none_or(|ty| !is_signed_integer(ty, module.target_properties))
            {
                push_error(errors, IrErrorKind::InvalidOperation, term.span);
            }
        }
        TerminatorKind::CheckedBinary {
            op, left, right, ..
        } => {
            let left_type = function.value_types.get(left.0).copied();
            let right_type = function.value_types.get(right.0).copied();
            if !matches!(
                op,
                CheckedOp::Add
                    | CheckedOp::Subtract
                    | CheckedOp::Multiply
                    | CheckedOp::Divide
                    | CheckedOp::Remainder
            ) || left_type != right_type
                || left_type.is_none_or(|ty| !is_integer_type(ty))
            {
                push_error(errors, IrErrorKind::InvalidOperation, term.span);
            }
        }
        TerminatorKind::Call {
            callee, arguments, ..
        } => {
            let Some(callee_fn) = functions.get(callee) else {
                push_error(errors, IrErrorKind::UnknownFunction, term.span);
                return;
            };
            if arguments.len() != callee_fn.parameters.len()
                || arguments
                    .iter()
                    .zip(&callee_fn.parameters)
                    .any(|(argument, parameter)| {
                        function.value_types.get(argument.0).copied() != Some(parameter.ty)
                    })
            {
                push_error(errors, IrErrorKind::InvalidCall, term.span);
            }
        }
        TerminatorKind::Return { value } => {
            if function.value_types.get(value.0).copied() != Some(function.result) {
                push_error(errors, IrErrorKind::InvalidReturn, term.span);
            }
        }
    }
    let _ = block;
}

fn compute_dominators(
    entry: usize,
    successors: &[Vec<usize>],
    predecessors: &[Vec<usize>],
    errors: &mut Vec<IrError>,
) -> (Vec<bool>, Option<Vec<Option<usize>>>, usize) {
    let count = successors.len();
    let mut reachable = match filled_vec(count, false) {
        Ok(values) => values,
        Err(()) => {
            push_error(errors, IrErrorKind::Allocation, None);
            return (Vec::new(), None, 0);
        }
    };
    let mut postorder = Vec::new();
    if postorder.try_reserve_exact(count).is_err() {
        push_error(errors, IrErrorKind::Allocation, None);
        return (reachable, None, 0);
    }
    let mut stack = Vec::new();
    if stack.try_reserve(1).is_err() {
        push_error(errors, IrErrorKind::Allocation, None);
        return (reachable, None, 0);
    }
    stack.push((entry, 0_usize));
    reachable[entry] = true;
    let mut steps = 0_usize;
    while let Some((node, next)) = stack.last_mut() {
        if !bump_step(&mut steps) {
            push_error(errors, IrErrorKind::ResourceLimit, None);
            return (reachable, None, steps);
        }
        if *next < successors[*node].len() {
            let target = successors[*node][*next];
            *next += 1;
            if !reachable[target] {
                reachable[target] = true;
                if stack.try_reserve(1).is_err() {
                    push_error(errors, IrErrorKind::Allocation, None);
                    return (reachable, None, steps);
                }
                stack.push((target, 0));
            }
        } else {
            postorder.push(*node);
            stack.pop();
        }
    }
    postorder.reverse();
    let mut order = match filled_vec(count, usize::MAX) {
        Ok(values) => values,
        Err(()) => {
            push_error(errors, IrErrorKind::Allocation, None);
            return (reachable, None, steps);
        }
    };
    for (index, block) in postorder.iter().copied().enumerate() {
        order[block] = index;
    }
    let mut idom = match filled_vec(count, None::<usize>) {
        Ok(values) => values,
        Err(()) => {
            push_error(errors, IrErrorKind::Allocation, None);
            return (reachable, None, steps);
        }
    };
    idom[entry] = Some(entry);
    let mut changed = true;
    while changed {
        changed = false;
        for block in postorder.iter().copied().skip(1) {
            if !bump_step(&mut steps) {
                push_error(errors, IrErrorKind::ResourceLimit, None);
                return (reachable, None, steps);
            }
            let mut candidate = None;
            for predecessor in predecessors[block]
                .iter()
                .copied()
                .filter(|predecessor| idom[*predecessor].is_some())
            {
                if !bump_step(&mut steps) {
                    push_error(errors, IrErrorKind::ResourceLimit, None);
                    return (reachable, None, steps);
                }
                candidate = Some(match candidate {
                    None => predecessor,
                    Some(existing) => {
                        match intersect(existing, predecessor, &idom, &order, &mut steps) {
                            Some(block) => block,
                            None => {
                                push_error(errors, IrErrorKind::ResourceLimit, None);
                                return (reachable, None, steps);
                            }
                        }
                    }
                });
            }
            if candidate.is_some() && idom[block] != candidate {
                idom[block] = candidate;
                changed = true;
            }
        }
    }
    (reachable, Some(idom), steps)
}

fn intersect(
    mut left: usize,
    mut right: usize,
    idom: &[Option<usize>],
    order: &[usize],
    steps: &mut usize,
) -> Option<usize> {
    while left != right {
        if !bump_step(steps) {
            return None;
        }
        if order[left] > order[right] {
            left = idom[left].unwrap_or(left);
        } else {
            right = idom[right].unwrap_or(right);
        }
    }
    Some(left)
}

fn bump_step(steps: &mut usize) -> bool {
    let Some(next) = steps.checked_add(1) else {
        return false;
    };
    *steps = next;
    next <= MAX_IR_VERIFY_STEPS
}

fn dominator_intervals(
    idom: &[Option<usize>],
    entry: usize,
    errors: &mut Vec<IrError>,
) -> (Vec<usize>, Vec<usize>) {
    let mut children = match filled_vec(idom.len(), Vec::<usize>::new()) {
        Ok(values) => values,
        Err(()) => {
            push_error(errors, IrErrorKind::Allocation, None);
            return (Vec::new(), Vec::new());
        }
    };
    for (node, parent) in idom.iter().enumerate() {
        if node != entry
            && let Some(parent) = parent
        {
            if let Some(child_list) = children.get_mut(*parent) {
                if child_list.try_reserve(1).is_err() {
                    push_error(errors, IrErrorKind::Allocation, None);
                    return (Vec::new(), Vec::new());
                }
                child_list.push(node);
            } else {
                push_error(errors, IrErrorKind::InvalidControlFlow, None);
            }
        }
    }
    let mut tin = match filled_vec(idom.len(), usize::MAX) {
        Ok(values) => values,
        Err(()) => {
            push_error(errors, IrErrorKind::Allocation, None);
            return (Vec::new(), Vec::new());
        }
    };
    let mut tout = match filled_vec(idom.len(), usize::MAX) {
        Ok(values) => values,
        Err(()) => {
            push_error(errors, IrErrorKind::Allocation, None);
            return (Vec::new(), Vec::new());
        }
    };
    let mut clock = 0_usize;
    let mut stack = Vec::new();
    if stack.try_reserve(1).is_err() {
        push_error(errors, IrErrorKind::Allocation, None);
        return (tin, tout);
    }
    stack.push((entry, false));
    while let Some((node, exiting)) = stack.pop() {
        if exiting {
            tout[node] = clock;
            let Some(next_clock) = clock.checked_add(1) else {
                push_error(errors, IrErrorKind::ResourceLimit, None);
                return (tin, tout);
            };
            clock = next_clock;
        } else {
            tin[node] = clock;
            let Some(next_clock) = clock.checked_add(1) else {
                push_error(errors, IrErrorKind::ResourceLimit, None);
                return (tin, tout);
            };
            clock = next_clock;
            if stack.try_reserve(1).is_err() {
                push_error(errors, IrErrorKind::Allocation, None);
                return (tin, tout);
            }
            stack.push((node, true));
            if let Some(children) = children.get(node) {
                if stack.try_reserve(children.len()).is_err() {
                    push_error(errors, IrErrorKind::Allocation, None);
                    return (tin, tout);
                }
                for child in children.iter().rev() {
                    stack.push((*child, false));
                }
            }
        }
    }
    (tin, tout)
}

fn filled_vec<T: Clone>(length: usize, value: T) -> Result<Vec<T>, ()> {
    let mut values = Vec::new();
    values.try_reserve_exact(length).map_err(|_| ())?;
    values.resize(length, value);
    Ok(values)
}

fn value_available(
    value: ValueId,
    use_block: usize,
    use_instruction: usize,
    allow_entry_definition: bool,
    defs: &[Option<DefSite>],
    tin: &[usize],
    tout: &[usize],
) -> bool {
    let Some(Some(def)) = defs.get(value.0) else {
        return false;
    };
    if def.block == use_block {
        return def.at_entry && allow_entry_definition || def.instruction < use_instruction;
    }
    tin.get(def.block)
        .copied()
        .is_some_and(|start| start != usize::MAX)
        && tin
            .get(use_block)
            .copied()
            .is_some_and(|start| start != usize::MAX)
        && tin[def.block] <= tin[use_block]
        && tout[def.block] >= tout[use_block]
}

#[allow(clippy::too_many_arguments)]
fn verify_merge(
    block: usize,
    incoming: &[crate::module::MergeIncoming],
    predecessors: &[Vec<usize>],
    defs: &[Option<DefSite>],
    tin: &[usize],
    tout: &[usize],
    errors: &mut Vec<IrError>,
    steps: &mut usize,
) {
    let Some(expected) = predecessors.get(block) else {
        push_error(errors, IrErrorKind::UnknownBlock, None);
        return;
    };
    if incoming.len() > MAX_IR_VERIFY_STEPS {
        push_error(errors, IrErrorKind::ResourceLimit, None);
        return;
    }
    let mut expected_set = HashSet::new();
    let mut incoming_set = HashSet::new();
    if expected_set.try_reserve(expected.len()).is_err()
        || incoming_set.try_reserve(incoming.len()).is_err()
    {
        push_error(errors, IrErrorKind::Allocation, None);
        return;
    }
    expected_set.extend(expected.iter().copied());
    if expected_set.len() != expected.len() || expected.len() != incoming.len() {
        push_error(errors, IrErrorKind::InvalidMerge, None);
    }
    for edge in incoming {
        let Some(next_step) = steps.checked_add(1) else {
            push_error(errors, IrErrorKind::ResourceLimit, None);
            return;
        };
        *steps = next_step;
        if *steps > MAX_IR_VERIFY_STEPS {
            push_error(errors, IrErrorKind::ResourceLimit, None);
            return;
        }
        if !expected_set.contains(&edge.predecessor.0)
            || !incoming_set.insert(edge.predecessor.0)
            || !value_available(
                edge.value,
                edge.predecessor.0,
                usize::MAX,
                true,
                defs,
                tin,
                tout,
            )
        {
            push_error(errors, IrErrorKind::InvalidMerge, None);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn verify_slot_read(
    slot: SlotId,
    block: usize,
    instruction: usize,
    initializers: &[Option<DefSite>],
    slots: &[crate::module::IrSlot],
    tin: &[usize],
    tout: &[usize],
    errors: &mut Vec<IrError>,
    span: Option<saenvar_lexer::Span>,
) {
    if slots.get(slot.0).is_none() {
        push_error(errors, IrErrorKind::InvalidSlot, span);
        return;
    }
    let available = initializers
        .get(slot.0)
        .copied()
        .flatten()
        .is_some_and(|def| {
            if def.block == block {
                def.instruction < instruction
            } else {
                tin.get(def.block)
                    .copied()
                    .is_some_and(|start| start != usize::MAX)
                    && tin
                        .get(block)
                        .copied()
                        .is_some_and(|start| start != usize::MAX)
                    && tin[def.block] <= tin[block]
                    && tout[def.block] >= tout[block]
            }
        });
    if !available {
        push_error(errors, IrErrorKind::UninitializedRead, span);
    }
}

fn add_edge(
    from: usize,
    target: BlockId,
    successors: &mut [Vec<usize>],
    predecessors: &mut [Vec<usize>],
    edges: &mut usize,
    errors: &mut Vec<IrError>,
) {
    if target.0 >= successors.len() {
        push_error(errors, IrErrorKind::UnknownBlock, None);
        return;
    }
    let Some(next) = edges.checked_add(1) else {
        push_error(errors, IrErrorKind::ResourceLimit, None);
        return;
    };
    if next > MAX_IR_EDGES_PER_FUNCTION {
        push_error(errors, IrErrorKind::ResourceLimit, None);
        return;
    }
    if successors[from].try_reserve(1).is_err() || predecessors[target.0].try_reserve(1).is_err() {
        push_error(errors, IrErrorKind::Allocation, None);
        return;
    }
    *edges = next;
    successors[from].push(target.0);
    predecessors[target.0].push(from);
}

fn define(defs: &mut [Option<DefSite>], value: ValueId, site: DefSite) -> bool {
    let Some(slot) = defs.get_mut(value.0) else {
        return false;
    };
    if slot.is_some() {
        false
    } else {
        *slot = Some(site);
        true
    }
}

#[allow(clippy::too_many_arguments)]
fn check_value_use(
    value: ValueId,
    block: usize,
    instruction: usize,
    defs: &[Option<DefSite>],
    tin: &[usize],
    tout: &[usize],
    errors: &mut Vec<IrError>,
    steps: &mut usize,
    span: Option<saenvar_lexer::Span>,
) {
    let Some(next) = (*steps).checked_add(1) else {
        push_error(errors, IrErrorKind::ResourceLimit, span);
        return;
    };
    *steps = next;
    if *steps > MAX_IR_VERIFY_STEPS {
        push_error(errors, IrErrorKind::ResourceLimit, span);
    } else if !value_available(value, block, instruction, true, defs, tin, tout) {
        push_error(errors, IrErrorKind::ValueNotAvailable, span);
    }
}

fn valid_constant(
    value: ConstantValue,
    ty: TypeId,
    target: saenvar_types::TargetProperties,
) -> bool {
    if value.ty() != ty {
        return false;
    }
    match value {
        ConstantValue::Boolean(_) => ty == TypeId::BOOL,
        ConstantValue::Unit => ty == TypeId::UNIT,
        ConstantValue::Integer {
            ty: value_ty,
            value,
        } => {
            let Ok(domain) = integer_domain(value_ty, target) else {
                return false;
            };
            match value {
                IntegerValue::Signed(number) => {
                    domain.is_signed() && domain.contains_signed(number)
                }
                IntegerValue::Unsigned(number) => {
                    !domain.is_signed() && domain.contains_unsigned(number)
                }
            }
        }
    }
}

fn has_width(ty: TypeId, module: &IrModule) -> bool {
    !matches!(ty, TypeId::ISIZE | TypeId::USIZE)
        || module.target_properties.pointer_width().is_some()
}

fn is_integer_type(ty: TypeId) -> bool {
    matches!(
        ty,
        TypeId::I8
            | TypeId::I16
            | TypeId::I32
            | TypeId::I64
            | TypeId::U8
            | TypeId::U16
            | TypeId::U32
            | TypeId::U64
            | TypeId::ISIZE
            | TypeId::USIZE
    )
}

fn is_signed_integer(ty: TypeId, target: saenvar_types::TargetProperties) -> bool {
    integer_domain(ty, target).is_ok_and(|domain| domain.is_signed())
}

fn is_arithmetic_failure(function: &IrFunction, block: BlockId) -> bool {
    function
        .blocks
        .get(block.0)
        .and_then(|block| block.terminator.as_ref())
        .is_some_and(|term| term.kind == TerminatorKind::ArithmeticFailure)
}

fn valid_span(source: &Source, span: saenvar_lexer::Span) -> bool {
    span.source_id() == source.id() && source.slice(span).is_ok()
}

fn push_error(errors: &mut Vec<IrError>, kind: IrErrorKind, span: Option<saenvar_lexer::Span>) {
    if errors.len() < MAX_IR_ERRORS {
        errors.push(IrError::new(kind, span));
    }
}
