//! Deterministic human-readable inspection output. This is not a stable serialization format.

use std::fmt::{self, Write};

use crate::module::{InstructionKind, IrModule, TerminatorKind};

/// Writes a stable inspection form in module/function/block insertion order.
pub fn write_ir(module: &IrModule, output: &mut impl Write) -> fmt::Result {
    writeln!(
        output,
        "module source={} bytes={} pointer_width={:?}",
        module.source_id.value(),
        module.source_len,
        module.target_properties.pointer_width()
    )?;
    for constant in &module.constants {
        writeln!(
            output,
            "const %s{}: {} = {:?}",
            constant.symbol.index(),
            constant.ty,
            constant.value
        )?;
    }
    for function in &module.functions {
        write!(output, "fn @{}#{}(", function.name, function.symbol.index())?;
        for (index, parameter) in function.parameters.iter().enumerate() {
            if index > 0 {
                output.write_str(", ")?;
            }
            write!(output, "%v{}: {}", parameter.value.0, parameter.ty)?;
        }
        writeln!(output, ") -> {} {{", function.result)?;
        for slot in &function.slots {
            writeln!(
                output,
                "  %slot{}: {} symbol=#{} mutable={}",
                slot.id.0,
                slot.ty,
                slot.symbol.index(),
                slot.mutable
            )?;
        }
        for block in &function.blocks {
            writeln!(output, "  bb{}:", block.id.0)?;
            for instruction in &block.instructions {
                write!(output, "    ")?;
                match &instruction.kind {
                    InstructionKind::Constant { result, value } => writeln!(
                        output,
                        "%v{}: {} = const {:?}",
                        result.0,
                        value_type(function, *result),
                        value
                    )?,
                    InstructionKind::LoadSlot { result, slot } => writeln!(
                        output,
                        "%v{}: {} = load %slot{}",
                        result.0,
                        value_type(function, *result),
                        slot.0
                    )?,
                    InstructionKind::StoreSlot { slot, value, mode } => {
                        writeln!(output, "store.{mode:?} %slot{}, %v{}", slot.0, value.0)?
                    }
                    InstructionKind::BooleanNot { result, operand } => writeln!(
                        output,
                        "%v{}: {} = not %v{}",
                        result.0,
                        value_type(function, *result),
                        operand.0
                    )?,
                    InstructionKind::Compare {
                        result,
                        op,
                        left,
                        right,
                    } => writeln!(
                        output,
                        "%v{}: {} = {:?} %v{}, %v{}",
                        result.0,
                        value_type(function, *result),
                        op,
                        left.0,
                        right.0
                    )?,
                    InstructionKind::SuccessResult { result, operation } => writeln!(
                        output,
                        "%v{}: {} = success_result bb{}",
                        result.0,
                        value_type(function, *result),
                        operation.0
                    )?,
                    InstructionKind::MergeValue { result, incoming } => {
                        write!(
                            output,
                            "%v{}: {} = merge ",
                            result.0,
                            value_type(function, *result)
                        )?;
                        for (index, edge) in incoming.iter().enumerate() {
                            if index > 0 {
                                output.write_str(", ")?;
                            }
                            write!(output, "[bb{}: %v{}]", edge.predecessor.0, edge.value.0)?;
                        }
                        output.write_char('\n')?;
                    }
                }
            }
            write!(output, "    ")?;
            if let Some(term) = &block.terminator {
                match &term.kind {
                    TerminatorKind::Jump { target } => writeln!(output, "jump bb{}", target.0)?,
                    TerminatorKind::Branch {
                        condition,
                        then_block,
                        else_block,
                    } => writeln!(
                        output,
                        "branch %v{}, bb{}, bb{}",
                        condition.0, then_block.0, else_block.0
                    )?,
                    TerminatorKind::CheckedUnary {
                        op,
                        operand,
                        success,
                        failure,
                    } => writeln!(
                        output,
                        "checked.{op:?} %v{} success bb{} failure bb{}",
                        operand.0, success.0, failure.0
                    )?,
                    TerminatorKind::CheckedBinary {
                        op,
                        left,
                        right,
                        success,
                        failure,
                    } => writeln!(
                        output,
                        "checked.{op:?} %v{}, %v{} success bb{} failure bb{}",
                        left.0, right.0, success.0, failure.0
                    )?,
                    TerminatorKind::Call {
                        callee,
                        arguments,
                        success,
                        failure,
                    } => {
                        write!(output, "call @#{}(", callee.index())?;
                        for (index, argument) in arguments.iter().enumerate() {
                            if index > 0 {
                                output.write_str(", ")?;
                            }
                            write!(output, "%v{}", argument.0)?;
                        }
                        writeln!(output, ") success bb{} failure bb{}", success.0, failure.0)?;
                    }
                    TerminatorKind::Return { value } => writeln!(output, "return %v{}", value.0)?,
                    TerminatorKind::ArithmeticFailure => {
                        writeln!(output, "fail ArithmeticFailure")?
                    }
                }
            } else {
                writeln!(output, "<missing terminator>")?;
            }
        }
        writeln!(output, "}}")?;
    }
    Ok(())
}

fn value_type(function: &crate::module::IrFunction, value: crate::module::ValueId) -> String {
    function
        .value_types
        .get(value.0)
        .map_or_else(|| "<invalid>".to_owned(), ToString::to_string)
}
