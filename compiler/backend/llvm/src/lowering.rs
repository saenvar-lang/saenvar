use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use saenvar_codegen::{
    BackendCapabilities, CodegenBackend, CodegenError, CodegenErrorKind, CodegenRequest,
    EmittedObject, ObjectFormat, OptimizationLevel, Target,
};
use saenvar_ir::{
    CheckedOp, CompareOp, InstructionKind, IrFunction, IrModule, MergeIncoming, StoreMode,
    TerminatorKind, ValueId,
};
use saenvar_sema::SymbolId;
use saenvar_types::{ConstantValue, IntegerValue, PointerWidth, TypeId};

use crate::ffi::{self, Block, CastKind, Engine, Function, Ty, Val};

const LLVM_VERSION: &str = "22.1.8";
const MAX_BACKEND_WORK: usize = 8_000_000;
const MAX_BACKEND_FUNCTIONS: usize = 100_000;
static TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy)]
enum RuntimeValue {
    Unit,
    Data(Val),
}

#[derive(Clone, Copy)]
struct FunctionInfo<'a> {
    function: Function,
    function_type: Ty,
    signature: &'a IrFunction,
    has_output_pointer: bool,
}

struct CheckedBinaryRequest {
    op: CheckedOp,
    ty: TypeId,
    left: Val,
    right: Val,
    success: Block,
    failure: Block,
    llvm_function: Function,
}

pub struct LlvmBackend;

impl LlvmBackend {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Deterministic backend-to-harness symbol for one analysis-local function identity.
    #[must_use]
    pub fn symbol_name(symbol: SymbolId) -> String {
        private_symbol_name(symbol)
    }
}

impl Default for LlvmBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[must_use]
pub fn private_symbol_name(symbol: SymbolId) -> String {
    format!("__saenvar_fn_{:016x}", symbol.index())
}

impl CodegenBackend for LlvmBackend {
    fn capabilities(&self) -> Result<BackendCapabilities, CodegenError> {
        let (version, path) = ffi::llvm_version_and_path().map_err(|message| {
            CodegenError::new(CodegenErrorKind::ToolchainIdentityMismatch, message, None)
        })?;
        Ok(BackendCapabilities {
            backend: "LLVM C API",
            version: format!("{version} ({})", path.display()),
            target: Target::WindowsX86_64Msvc,
            object_format: ObjectFormat::Coff,
            cpu: "generic",
            features: "",
        })
    }

    fn emit(&self, request: &CodegenRequest<'_>) -> Result<EmittedObject, CodegenError> {
        if request.target != Target::WindowsX86_64Msvc {
            return Err(error(
                CodegenErrorKind::UnsupportedTarget,
                "only x86_64-pc-windows-msvc is supported",
                None,
            ));
        }
        let width = request.module.target_properties.pointer_width();
        if width != Some(PointerWidth::Bits64) {
            return Err(error(
                CodegenErrorKind::InvalidTargetProperties,
                "Core IR pointer width must be explicitly 64 bits for the selected target",
                None,
            ));
        }
        if request.module.functions.len() > MAX_BACKEND_FUNCTIONS {
            return Err(error(
                CodegenErrorKind::ResourceLimit,
                "function count exceeds the backend limit",
                None,
            ));
        }
        saenvar_ir::verify(request.module, request.source).map_err(|issues| {
            let first = issues.first().copied();
            error(
                CodegenErrorKind::InvalidIr,
                format!("Core IR verification failed: {issues:?}"),
                first.and_then(|issue| issue.span),
            )
        })?;

        let work = request
            .module
            .functions
            .iter()
            .try_fold(0_usize, |total, function| {
                let block_work = function.blocks.iter().try_fold(0_usize, |sum, block| {
                    sum.checked_add(block.instructions.len())?.checked_add(1)
                })?;
                total.checked_add(block_work)
            })
            .ok_or_else(|| {
                error(
                    CodegenErrorKind::ResourceLimit,
                    "backend work estimate overflowed",
                    None,
                )
            })?;
        if work > MAX_BACKEND_WORK {
            return Err(error(
                CodegenErrorKind::ResourceLimit,
                "backend work estimate exceeds the operational cap",
                None,
            ));
        }

        let optimize = request.optimization == OptimizationLevel::O2;
        let engine = Engine::new(request.target.triple(), optimize)
            .map_err(|message| error(CodegenErrorKind::LlvmFailure, message, None))?;
        if engine.pointer_width() != u32::from(request.target.pointer_width()) {
            return Err(error(
                CodegenErrorKind::InvalidTargetProperties,
                "LLVM target data layout is not 64-bit",
                None,
            ));
        }
        lower_module(&engine, request.module)?;
        engine
            .verify()
            .map_err(|message| error(CodegenErrorKind::VerificationFailure, message, None))?;
        if let Some(path) = &request.unoptimized_ir_path {
            write_text(
                path,
                &engine
                    .print_module()
                    .map_err(|message| error(CodegenErrorKind::LlvmFailure, message, None))?,
            )?;
        }
        if optimize {
            engine
                .optimize_o2()
                .map_err(|message| error(CodegenErrorKind::LlvmFailure, message, None))?;
            engine.verify().map_err(|message| {
                error(
                    CodegenErrorKind::VerificationFailure,
                    format!("post-O2 verification failed: {message}"),
                    None,
                )
            })?;
        }
        if let Some(path) = &request.optimized_ir_path {
            write_text(
                path,
                &engine
                    .print_module()
                    .map_err(|message| error(CodegenErrorKind::LlvmFailure, message, None))?,
            )?;
        }

        let object_path = &request.object_path;
        if object_path.exists() {
            return Err(error(
                CodegenErrorKind::EmissionFailure,
                format!(
                    "refusing to overwrite existing object {}",
                    object_path.display()
                ),
                None,
            ));
        }
        if let Some(parent) = nonempty_parent(object_path) {
            fs::create_dir_all(parent).map_err(|e| io_error("create object directory", e))?;
        }
        let temporary = temp_path(object_path)?;
        let temp_string = temporary.to_str().ok_or_else(|| {
            error(
                CodegenErrorKind::IoFailure,
                "temporary object path is not valid UTF-8",
                None,
            )
        })?;
        let emission = engine.emit_object(temp_string);
        if let Err(message) = emission {
            let _ = fs::remove_file(&temporary);
            return Err(error(CodegenErrorKind::EmissionFailure, message, None));
        }
        if let Err(problem) = fs::rename(&temporary, object_path) {
            let _ = fs::remove_file(&temporary);
            return Err(io_error("publish emitted object", problem));
        }
        let bytes = fs::metadata(object_path)
            .map_err(|e| io_error("inspect emitted object", e))?
            .len();
        Ok(EmittedObject {
            path: object_path.clone(),
            target: request.target,
            format: request.target.object_format(),
            bytes,
            backend: format!("LLVM {LLVM_VERSION} C API"),
            runtime_dependencies: Vec::new(),
        })
    }
}

fn lower_module(engine: &Engine, module: &IrModule) -> Result<(), CodegenError> {
    let status_ty = engine.int_type(32).map_err(llvm_error)?;
    let pointer_ty = engine.pointer_type().map_err(llvm_error)?;
    let mut infos = HashMap::<SymbolId, FunctionInfo<'_>>::new();
    infos.try_reserve(module.functions.len()).map_err(|_| {
        error(
            CodegenErrorKind::AllocationFailure,
            "function map allocation failed",
            None,
        )
    })?;

    for function in &module.functions {
        let mut param_types = Vec::new();
        param_types
            .try_reserve(function.parameters.len().saturating_add(1))
            .map_err(|_| {
                error(
                    CodegenErrorKind::AllocationFailure,
                    "function signature allocation failed",
                    Some(function.span),
                )
            })?;
        let has_output_pointer = function.result != TypeId::UNIT;
        if has_output_pointer {
            param_types.push(pointer_ty);
        }
        for parameter in &function.parameters {
            if parameter.ty != TypeId::UNIT {
                param_types.push(type_for(engine, parameter.ty)?);
            }
        }
        let function_type = engine
            .function_type(status_ty, &param_types)
            .map_err(llvm_error)?;
        let name = private_symbol_name(function.symbol);
        let function_value = engine
            .add_function(&name, function_type)
            .map_err(llvm_error)?;
        infos.insert(
            function.symbol,
            FunctionInfo {
                function: function_value,
                function_type,
                signature: function,
                has_output_pointer,
            },
        );
    }

    for constant in &module.constants {
        if constant.ty == TypeId::UNIT {
            continue;
        }
        let ty = type_for(engine, constant.ty)?;
        let value = constant_value(engine, constant.value)?;
        engine
            .global_constant(
                &format!("__saenvar_const_{:016x}", constant.symbol.index()),
                ty,
                value,
            )
            .map_err(llvm_error)?;
    }

    for function in &module.functions {
        let info = *infos.get(&function.symbol).ok_or_else(|| {
            error(
                CodegenErrorKind::InvalidIr,
                "predeclared function missing",
                Some(function.span),
            )
        })?;
        lower_function(engine, function, info, &infos)?;
    }
    Ok(())
}

fn lower_function(
    engine: &Engine,
    source_function: &IrFunction,
    info: FunctionInfo<'_>,
    functions: &HashMap<SymbolId, FunctionInfo<'_>>,
) -> Result<(), CodegenError> {
    let mut llvm_blocks = Vec::new();
    llvm_blocks
        .try_reserve(source_function.blocks.len())
        .map_err(|_| {
            error(
                CodegenErrorKind::AllocationFailure,
                "block map allocation failed",
                Some(source_function.span),
            )
        })?;
    for (index, _) in source_function.blocks.iter().enumerate() {
        llvm_blocks.push(
            engine
                .append_block(info.function, &format!("bb{index}"))
                .map_err(llvm_error)?,
        );
    }

    let mut values = filled_vec(source_function.value_types.len(), None)?;
    let mut slots = filled_vec(source_function.slots.len(), None)?;
    let mut pending_phis: Vec<(Val, Vec<MergeIncoming>)> = Vec::new();
    let phi_count = source_function
        .blocks
        .iter()
        .flat_map(|block| &block.instructions)
        .filter(|instruction| matches!(instruction.kind, InstructionKind::MergeValue { .. }))
        .count();
    pending_phis.try_reserve_exact(phi_count).map_err(|_| {
        error(
            CodegenErrorKind::AllocationFailure,
            "phi worklist allocation failed",
            Some(source_function.span),
        )
    })?;

    for (block_index, block) in source_function.blocks.iter().enumerate() {
        engine.position(llvm_blocks[block_index]);
        for instruction in &block.instructions {
            if let InstructionKind::MergeValue { result, incoming } = &instruction.kind {
                let ty = source_function
                    .value_types
                    .get(result.0)
                    .copied()
                    .ok_or_else(|| {
                        error(
                            CodegenErrorKind::InvalidIr,
                            "merge value type is missing",
                            instruction.span,
                        )
                    })?;
                if ty == TypeId::UNIT {
                    assign_value(&mut values, *result, RuntimeValue::Unit, instruction.span)?;
                } else {
                    let phi = engine.phi(type_for(engine, ty)?).map_err(llvm_error)?;
                    assign_value(
                        &mut values,
                        *result,
                        RuntimeValue::Data(phi),
                        instruction.span,
                    )?;
                    let mut edges = Vec::new();
                    edges.try_reserve_exact(incoming.len()).map_err(|_| {
                        error(
                            CodegenErrorKind::AllocationFailure,
                            "phi incoming allocation failed",
                            instruction.span,
                        )
                    })?;
                    edges.extend_from_slice(incoming);
                    pending_phis.push((phi, edges));
                }
            }
        }
    }

    engine.position(llvm_blocks[source_function.entry.0]);
    for slot in &source_function.slots {
        if slot.ty == TypeId::UNIT {
            continue;
        }
        let pointer = engine
            .alloca(type_for(engine, slot.ty)?, &format!("slot{}", slot.id.0))
            .map_err(llvm_error)?;
        slots[slot.id.0] = Some(pointer);
    }
    let mut arg_index = u32::from(info.has_output_pointer);
    for parameter in &source_function.parameters {
        let value = if parameter.ty == TypeId::UNIT {
            RuntimeValue::Unit
        } else {
            let arg = engine
                .function_param(info.function, arg_index)
                .map_err(llvm_error)?;
            arg_index = arg_index.checked_add(1).ok_or_else(|| {
                error(
                    CodegenErrorKind::ResourceLimit,
                    "parameter index overflow",
                    Some(parameter.span),
                )
            })?;
            RuntimeValue::Data(arg)
        };
        assign_value(&mut values, parameter.value, value, Some(parameter.span))?;
    }
    let output_ptr = if info.has_output_pointer {
        Some(
            engine
                .function_param(info.function, 0)
                .map_err(llvm_error)?,
        )
    } else {
        None
    };

    let mut operation_results = filled_vec(source_function.blocks.len(), None)?;
    let mut operation_output_ptrs = filled_vec(source_function.blocks.len(), None)?;
    engine.position(llvm_blocks[source_function.entry.0]);
    for (block_index, block) in source_function.blocks.iter().enumerate() {
        if let Some(saenvar_ir::Terminator {
            kind: TerminatorKind::Call { callee, .. },
            ..
        }) = &block.terminator
        {
            let callee_info = functions.get(callee).copied().ok_or_else(|| {
                error(
                    CodegenErrorKind::InvalidIr,
                    "call target was not predeclared",
                    block.span,
                )
            })?;
            if callee_info.signature.result != TypeId::UNIT {
                operation_output_ptrs[block_index] = Some(
                    engine
                        .alloca(
                            type_for(engine, callee_info.signature.result)?,
                            &format!("call.result.{block_index}"),
                        )
                        .map_err(llvm_error)?,
                );
            }
        }
    }
    for (block_index, block) in source_function.blocks.iter().enumerate() {
        engine.position(llvm_blocks[block_index]);
        for instruction in &block.instructions {
            lower_instruction(
                engine,
                source_function,
                instruction,
                &mut values,
                &slots,
                &operation_results,
                &operation_output_ptrs,
            )?;
        }
        let term = block.terminator.as_ref().ok_or_else(|| {
            error(
                CodegenErrorKind::InvalidIr,
                "block is missing a terminator",
                block.span,
            )
        })?;
        match &term.kind {
            TerminatorKind::Jump { target } => {
                engine.build_br(llvm_blocks[target.0]).map_err(llvm_error)?
            }
            TerminatorKind::Branch {
                condition,
                then_block,
                else_block,
            } => {
                let cond = data_value(&values, *condition, term.span)?;
                engine
                    .build_cond_br(cond, llvm_blocks[then_block.0], llvm_blocks[else_block.0])
                    .map_err(llvm_error)?;
            }
            TerminatorKind::CheckedUnary {
                op,
                operand,
                success,
                failure,
            } => {
                let value = data_value(&values, *operand, term.span)?;
                let ty = source_function
                    .value_types
                    .get(operand.0)
                    .copied()
                    .ok_or_else(|| {
                        error(
                            CodegenErrorKind::InvalidIr,
                            "checked unary operand type missing",
                            term.span,
                        )
                    })?;
                let result = checked_unary(
                    engine,
                    *op,
                    ty,
                    value,
                    llvm_blocks[success.0],
                    llvm_blocks[failure.0],
                )?;
                operation_results[block_index] = Some(result);
            }
            TerminatorKind::CheckedBinary {
                op,
                left,
                right,
                success,
                failure,
            } => {
                let left_value = data_value(&values, *left, term.span)?;
                let right_value = data_value(&values, *right, term.span)?;
                let ty = source_function
                    .value_types
                    .get(left.0)
                    .copied()
                    .ok_or_else(|| {
                        error(
                            CodegenErrorKind::InvalidIr,
                            "checked binary operand type missing",
                            term.span,
                        )
                    })?;
                let (result, output_ptr) = checked_binary(
                    engine,
                    CheckedBinaryRequest {
                        op: *op,
                        ty,
                        left: left_value,
                        right: right_value,
                        success: llvm_blocks[success.0],
                        failure: llvm_blocks[failure.0],
                        llvm_function: info.function,
                    },
                )?;
                operation_results[block_index] = result;
                operation_output_ptrs[block_index] = output_ptr;
            }
            TerminatorKind::Call {
                callee,
                arguments,
                success,
                failure,
            } => {
                let callee_info = functions.get(callee).copied().ok_or_else(|| {
                    error(
                        CodegenErrorKind::InvalidIr,
                        "call target was not predeclared",
                        term.span,
                    )
                })?;
                let callee_ir = callee_info.signature;
                if arguments.len() != callee_ir.parameters.len() {
                    return Err(error(
                        CodegenErrorKind::InvalidIr,
                        "call arity differs from verified signature",
                        term.span,
                    ));
                }
                let call_result_ptr = operation_output_ptrs[block_index];
                if callee_info.has_output_pointer != call_result_ptr.is_some() {
                    return Err(error(
                        CodegenErrorKind::InvalidIr,
                        "preallocated call result storage disagrees with the callee signature",
                        term.span,
                    ));
                }
                let mut call_args = Vec::new();
                call_args
                    .try_reserve(arguments.len().saturating_add(1))
                    .map_err(|_| {
                        error(
                            CodegenErrorKind::AllocationFailure,
                            "call argument allocation failed",
                            term.span,
                        )
                    })?;
                if let Some(ptr) = call_result_ptr {
                    call_args.push(ptr);
                }
                for (value_id, parameter) in arguments.iter().zip(&callee_ir.parameters) {
                    if parameter.ty != TypeId::UNIT {
                        call_args.push(data_value(&values, *value_id, term.span)?);
                    }
                }
                let status = engine
                    .build_call(callee_info.function_type, callee_info.function, &call_args)
                    .map_err(llvm_error)?;
                let zero = engine
                    .constant(type_for(engine, TypeId::I32)?, 0)
                    .map_err(llvm_error)?;
                let succeeded = engine
                    .icmp(llvm_sys::LLVMIntPredicate::LLVMIntEQ, status, zero)
                    .map_err(llvm_error)?;
                engine
                    .build_cond_br(succeeded, llvm_blocks[success.0], llvm_blocks[failure.0])
                    .map_err(llvm_error)?;
                operation_results[block_index] = Some(if callee_ir.result == TypeId::UNIT {
                    RuntimeValue::Unit
                } else {
                    RuntimeValue::Data(call_result_ptr.ok_or_else(|| {
                        error(
                            CodegenErrorKind::InvalidIr,
                            "non-unit call has no result slot",
                            term.span,
                        )
                    })?)
                });
            }
            TerminatorKind::Return { value } => {
                if source_function.result != TypeId::UNIT {
                    let returned = data_value(&values, *value, term.span)?;
                    let output_ptr = output_ptr.ok_or_else(|| {
                        error(
                            CodegenErrorKind::InvalidIr,
                            "non-unit function has no result pointer",
                            term.span,
                        )
                    })?;
                    engine
                        .build_store(returned, output_ptr)
                        .map_err(llvm_error)?;
                }
                let status = engine
                    .constant(type_for(engine, TypeId::I32)?, 0)
                    .map_err(llvm_error)?;
                engine.build_return(status).map_err(llvm_error)?;
            }
            TerminatorKind::ArithmeticFailure => {
                let status = engine
                    .constant(type_for(engine, TypeId::I32)?, 1)
                    .map_err(llvm_error)?;
                engine.build_return(status).map_err(llvm_error)?;
            }
        }
    }

    for (phi, incoming) in pending_phis {
        let mut phi_values = Vec::new();
        let mut phi_blocks = Vec::new();
        phi_values.try_reserve(incoming.len()).map_err(|_| {
            error(
                CodegenErrorKind::AllocationFailure,
                "phi incoming allocation failed",
                Some(source_function.span),
            )
        })?;
        phi_blocks.try_reserve(incoming.len()).map_err(|_| {
            error(
                CodegenErrorKind::AllocationFailure,
                "phi predecessor allocation failed",
                Some(source_function.span),
            )
        })?;
        for edge in incoming {
            phi_values.push(data_value(&values, edge.value, None)?);
            phi_blocks.push(*llvm_blocks.get(edge.predecessor.0).ok_or_else(|| {
                error(
                    CodegenErrorKind::InvalidIr,
                    "phi predecessor block is out of range",
                    None,
                )
            })?);
        }
        engine
            .phi_incoming(phi, &phi_values, &phi_blocks)
            .map_err(llvm_error)?;
    }
    Ok(())
}

fn lower_instruction(
    engine: &Engine,
    function: &IrFunction,
    instruction: &saenvar_ir::Instruction,
    values: &mut [Option<RuntimeValue>],
    slots: &[Option<Val>],
    operation_results: &[Option<RuntimeValue>],
    operation_output_ptrs: &[Option<Val>],
) -> Result<(), CodegenError> {
    match instruction.kind {
        InstructionKind::Constant { result, value } => {
            let lowered = if value_is_unit(function, result) {
                RuntimeValue::Unit
            } else {
                RuntimeValue::Data(constant_value(engine, value)?)
            };
            assign_value(values, result, lowered, instruction.span)?;
        }
        InstructionKind::LoadSlot { result, slot } => {
            let slot_info = function.slots.get(slot.0).ok_or_else(|| {
                error(
                    CodegenErrorKind::InvalidIr,
                    "load slot is out of range",
                    instruction.span,
                )
            })?;
            let value = if slot_info.ty == TypeId::UNIT {
                RuntimeValue::Unit
            } else {
                let pointer = slots.get(slot.0).copied().flatten().ok_or_else(|| {
                    error(
                        CodegenErrorKind::InvalidIr,
                        "non-unit slot has no storage",
                        instruction.span,
                    )
                })?;
                RuntimeValue::Data(
                    engine
                        .build_load(type_for(engine, slot_info.ty)?, pointer, "slot.load")
                        .map_err(llvm_error)?,
                )
            };
            assign_value(values, result, value, instruction.span)?;
        }
        InstructionKind::StoreSlot { slot, value, mode } => {
            let slot_info = function.slots.get(slot.0).ok_or_else(|| {
                error(
                    CodegenErrorKind::InvalidIr,
                    "store slot is out of range",
                    instruction.span,
                )
            })?;
            if mode == StoreMode::Assign && !slot_info.mutable {
                return Err(error(
                    CodegenErrorKind::InvalidIr,
                    "assignment targets an immutable slot",
                    instruction.span,
                ));
            }
            if slot_info.ty != TypeId::UNIT {
                let pointer = slots.get(slot.0).copied().flatten().ok_or_else(|| {
                    error(
                        CodegenErrorKind::InvalidIr,
                        "non-unit slot has no storage",
                        instruction.span,
                    )
                })?;
                engine
                    .build_store(data_value(values, value, instruction.span)?, pointer)
                    .map_err(llvm_error)?;
            }
        }
        InstructionKind::BooleanNot { result, operand } => {
            let value = data_value(values, operand, instruction.span)?;
            let one = engine
                .constant(type_for(engine, TypeId::BOOL)?, 1)
                .map_err(llvm_error)?;
            let out = engine.xor(value, one).map_err(llvm_error)?;
            assign_value(values, result, RuntimeValue::Data(out), instruction.span)?;
        }
        InstructionKind::Compare {
            result,
            op,
            left,
            right,
        } => {
            let left_value = values.get(left.0).copied().flatten().ok_or_else(|| {
                error(
                    CodegenErrorKind::InvalidIr,
                    "comparison left operand is unavailable",
                    instruction.span,
                )
            })?;
            let right_value = values.get(right.0).copied().flatten().ok_or_else(|| {
                error(
                    CodegenErrorKind::InvalidIr,
                    "comparison right operand is unavailable",
                    instruction.span,
                )
            })?;
            let out = match (left_value, right_value) {
                (RuntimeValue::Unit, RuntimeValue::Unit) => {
                    let equal = matches!(op, CompareOp::Equal);
                    engine
                        .constant(type_for(engine, TypeId::BOOL)?, u128::from(equal))
                        .map_err(llvm_error)?
                }
                (RuntimeValue::Data(lhs), RuntimeValue::Data(rhs)) => {
                    let operand_type =
                        function.value_types.get(left.0).copied().ok_or_else(|| {
                            error(
                                CodegenErrorKind::InvalidIr,
                                "comparison operand type missing",
                                instruction.span,
                            )
                        })?;
                    engine
                        .icmp(compare_predicate(op, operand_type), lhs, rhs)
                        .map_err(llvm_error)?
                }
                _ => {
                    return Err(error(
                        CodegenErrorKind::InvalidIr,
                        "comparison mixes unit and data values",
                        instruction.span,
                    ));
                }
            };
            assign_value(values, result, RuntimeValue::Data(out), instruction.span)?;
        }
        InstructionKind::SuccessResult { result, operation } => {
            let value =
                if let Some(pointer) = operation_output_ptrs.get(operation.0).copied().flatten() {
                    let ty = function.value_types.get(result.0).copied().ok_or_else(|| {
                        error(
                            CodegenErrorKind::InvalidIr,
                            "success result type missing",
                            instruction.span,
                        )
                    })?;
                    RuntimeValue::Data(
                        engine
                            .build_load(type_for(engine, ty)?, pointer, "call.value")
                            .map_err(llvm_error)?,
                    )
                } else {
                    operation_results
                        .get(operation.0)
                        .copied()
                        .flatten()
                        .ok_or_else(|| {
                            error(
                                CodegenErrorKind::InvalidIr,
                                "success result has no translated operation",
                                instruction.span,
                            )
                        })?
                };
            assign_value(values, result, value, instruction.span)?;
        }
        InstructionKind::MergeValue { .. } => {}
    }
    Ok(())
}

fn checked_unary(
    engine: &Engine,
    op: CheckedOp,
    ty: TypeId,
    operand: Val,
    success: Block,
    failure: Block,
) -> Result<RuntimeValue, CodegenError> {
    if op != CheckedOp::Negate || !is_signed(ty) {
        return Err(error(
            CodegenErrorKind::UnsupportedOperation,
            "only signed checked negation is supported in the unary operation",
            None,
        ));
    }
    let width = bit_width(ty).ok_or_else(|| {
        error(
            CodegenErrorKind::InvalidIr,
            "negation type has no integer width",
            None,
        )
    })?;
    let wide_ty = engine.int_type(width * 2).map_err(llvm_error)?;
    let input = engine
        .cast(operand, wide_ty, CastKind::SignExtend, "neg.input")
        .map_err(llvm_error)?;
    let zero = engine.constant(wide_ty, 0).map_err(llvm_error)?;
    let wide_result = engine.sub(zero, input).map_err(llvm_error)?;
    let min = signed_min(width);
    let max = signed_max(width);
    let below = engine
        .icmp(
            llvm_sys::LLVMIntPredicate::LLVMIntSLT,
            wide_result,
            engine.constant(wide_ty, min as u128).map_err(llvm_error)?,
        )
        .map_err(llvm_error)?;
    let above = engine
        .icmp(
            llvm_sys::LLVMIntPredicate::LLVMIntSGT,
            wide_result,
            engine.constant(wide_ty, max as u128).map_err(llvm_error)?,
        )
        .map_err(llvm_error)?;
    let overflow = engine.or(below, above).map_err(llvm_error)?;
    let truth = engine
        .constant(type_for(engine, TypeId::BOOL)?, 1)
        .map_err(llvm_error)?;
    let valid = engine.xor(overflow, truth).map_err(llvm_error)?;
    let narrow = engine
        .cast(
            wide_result,
            type_for(engine, ty)?,
            CastKind::Truncate,
            "neg.result",
        )
        .map_err(llvm_error)?;
    engine
        .build_cond_br(valid, success, failure)
        .map_err(llvm_error)?;
    Ok(RuntimeValue::Data(narrow))
}

fn checked_binary(
    engine: &Engine,
    request: CheckedBinaryRequest,
) -> Result<(Option<RuntimeValue>, Option<Val>), CodegenError> {
    let CheckedBinaryRequest {
        op,
        ty,
        left,
        right,
        success,
        failure,
        llvm_function,
    } = request;
    let width = bit_width(ty).ok_or_else(|| {
        error(
            CodegenErrorKind::InvalidIr,
            "checked operation type has no integer width",
            None,
        )
    })?;
    let signed = is_signed(ty);
    match op {
        CheckedOp::Add | CheckedOp::Subtract | CheckedOp::Multiply => {
            let wide_ty = engine.int_type(width * 2).map_err(llvm_error)?;
            let cast = if signed {
                CastKind::SignExtend
            } else {
                CastKind::ZeroExtend
            };
            let a = engine
                .cast(left, wide_ty, cast, "checked.left")
                .map_err(llvm_error)?;
            let b = engine
                .cast(right, wide_ty, cast, "checked.right")
                .map_err(llvm_error)?;
            let result = match op {
                CheckedOp::Add => engine.add(a, b),
                CheckedOp::Subtract => engine.sub(a, b),
                CheckedOp::Multiply => engine.mul(a, b),
                _ => {
                    return Err(error(
                        CodegenErrorKind::InvalidIr,
                        "unsupported arithmetic operation in widened lowering",
                        None,
                    ));
                }
            }
            .map_err(llvm_error)?;
            let outside = if signed {
                let below = engine
                    .icmp(
                        llvm_sys::LLVMIntPredicate::LLVMIntSLT,
                        result,
                        engine
                            .constant(wide_ty, signed_min(width) as u128)
                            .map_err(llvm_error)?,
                    )
                    .map_err(llvm_error)?;
                let above = engine
                    .icmp(
                        llvm_sys::LLVMIntPredicate::LLVMIntSGT,
                        result,
                        engine
                            .constant(wide_ty, signed_max(width) as u128)
                            .map_err(llvm_error)?,
                    )
                    .map_err(llvm_error)?;
                engine.or(below, above).map_err(llvm_error)?
            } else {
                engine
                    .icmp(
                        llvm_sys::LLVMIntPredicate::LLVMIntUGT,
                        result,
                        engine
                            .constant(wide_ty, unsigned_max(width))
                            .map_err(llvm_error)?,
                    )
                    .map_err(llvm_error)?
            };
            let truth = engine
                .constant(type_for(engine, TypeId::BOOL)?, 1)
                .map_err(llvm_error)?;
            let valid = engine.xor(outside, truth).map_err(llvm_error)?;
            let narrow = engine
                .cast(
                    result,
                    type_for(engine, ty)?,
                    CastKind::Truncate,
                    "checked.result",
                )
                .map_err(llvm_error)?;
            engine
                .build_cond_br(valid, success, failure)
                .map_err(llvm_error)?;
            Ok((Some(RuntimeValue::Data(narrow)), None))
        }
        CheckedOp::Divide | CheckedOp::Remainder => {
            let operand_ty = type_for(engine, ty)?;
            let left_bits = engine.constant_integer_bits(left);
            let right_bits = engine.constant_integer_bits(right);
            let known_failure = right_bits == Some(0)
                || (signed
                    && left_bits == Some(1_u64 << (width - 1))
                    && right_bits == Some(unsigned_max(width) as u64));
            if known_failure {
                // The source success block is unreachable. Define its verifier-required result as
                // an ordinary zero constant without creating an LLVM div/rem-by-invalid-constant
                // instruction (which LLVM would fold to poison even in that dead block).
                engine.build_br(failure).map_err(llvm_error)?;
                return Ok((
                    Some(RuntimeValue::Data(
                        engine.constant(operand_ty, 0).map_err(llvm_error)?,
                    )),
                    None,
                ));
            }
            let zero = engine.constant(operand_ty, 0).map_err(llvm_error)?;
            let is_zero = engine
                .icmp(llvm_sys::LLVMIntPredicate::LLVMIntEQ, right, zero)
                .map_err(llvm_error)?;
            let not_zero = engine
                .xor(
                    is_zero,
                    engine
                        .constant(type_for(engine, TypeId::BOOL)?, 1)
                        .map_err(llvm_error)?,
                )
                .map_err(llvm_error)?;
            let valid = if signed {
                let min = engine
                    .constant(operand_ty, signed_min(width) as u128)
                    .map_err(llvm_error)?;
                let minus_one = engine.constant(operand_ty, u128::MAX).map_err(llvm_error)?;
                let lhs_min = engine
                    .icmp(llvm_sys::LLVMIntPredicate::LLVMIntEQ, left, min)
                    .map_err(llvm_error)?;
                let rhs_neg_one = engine
                    .icmp(llvm_sys::LLVMIntPredicate::LLVMIntEQ, right, minus_one)
                    .map_err(llvm_error)?;
                let both = engine.and(lhs_min, rhs_neg_one).map_err(llvm_error)?;
                let not_bad = engine
                    .xor(
                        both,
                        engine
                            .constant(type_for(engine, TypeId::BOOL)?, 1)
                            .map_err(llvm_error)?,
                    )
                    .map_err(llvm_error)?;
                engine.and(not_zero, not_bad).map_err(llvm_error)?
            } else {
                not_zero
            };
            let calculate = engine
                .append_block(llvm_function, "div.safe")
                .map_err(llvm_error)?;
            engine
                .build_cond_br(valid, calculate, failure)
                .map_err(llvm_error)?;
            engine.position(calculate);
            let result = match (op, signed) {
                (CheckedOp::Divide, true) => engine.sdiv(left, right),
                (CheckedOp::Divide, false) => engine.udiv(left, right),
                (CheckedOp::Remainder, true) => engine.srem(left, right),
                (CheckedOp::Remainder, false) => engine.urem(left, right),
                _ => {
                    return Err(error(
                        CodegenErrorKind::InvalidIr,
                        "invalid operation in division lowering",
                        None,
                    ));
                }
            }
            .map_err(llvm_error)?;
            engine.build_br(success).map_err(llvm_error)?;
            Ok((Some(RuntimeValue::Data(result)), None))
        }
        CheckedOp::Negate => Err(error(
            CodegenErrorKind::InvalidIr,
            "binary checked terminator carries unary negation",
            None,
        )),
    }
}

fn type_for(engine: &Engine, ty: TypeId) -> Result<Ty, CodegenError> {
    let bits = bit_width(ty).ok_or_else(|| {
        error(
            CodegenErrorKind::UnsupportedOperation,
            format!("{ty} has no data type"),
            None,
        )
    })?;
    engine.int_type(bits).map_err(llvm_error)
}

fn bit_width(ty: TypeId) -> Option<u32> {
    match ty {
        TypeId::I8 | TypeId::U8 => Some(8),
        TypeId::I16 | TypeId::U16 => Some(16),
        TypeId::I32 | TypeId::U32 => Some(32),
        TypeId::I64 | TypeId::U64 | TypeId::ISIZE | TypeId::USIZE => Some(64),
        TypeId::BOOL => Some(1),
        TypeId::UNIT => None,
        _ => None,
    }
}

fn is_signed(ty: TypeId) -> bool {
    matches!(
        ty,
        TypeId::I8 | TypeId::I16 | TypeId::I32 | TypeId::I64 | TypeId::ISIZE
    )
}

fn signed_min(width: u32) -> i128 {
    -(1_i128 << (width - 1))
}
fn signed_max(width: u32) -> i128 {
    (1_i128 << (width - 1)) - 1
}
fn unsigned_max(width: u32) -> u128 {
    (1_u128 << width) - 1
}

fn constant_value(engine: &Engine, value: ConstantValue) -> Result<Val, CodegenError> {
    match value {
        ConstantValue::Integer { ty, value } => {
            let bits = match value {
                IntegerValue::Signed(number) => number as u128,
                IntegerValue::Unsigned(number) => number,
            };
            engine
                .constant(type_for(engine, ty)?, bits)
                .map_err(llvm_error)
        }
        ConstantValue::Boolean(value) => engine
            .constant(type_for(engine, TypeId::BOOL)?, u128::from(value))
            .map_err(llvm_error),
        ConstantValue::Unit => Err(error(
            CodegenErrorKind::UnsupportedOperation,
            "unit has no LLVM data value",
            None,
        )),
    }
}

fn compare_predicate(op: CompareOp, ty: TypeId) -> llvm_sys::LLVMIntPredicate {
    use llvm_sys::LLVMIntPredicate as P;
    let signed = is_signed(ty);
    match (op, signed) {
        (CompareOp::Equal, _) => P::LLVMIntEQ,
        (CompareOp::NotEqual, _) => P::LLVMIntNE,
        (CompareOp::Less, true) => P::LLVMIntSLT,
        (CompareOp::LessEqual, true) => P::LLVMIntSLE,
        (CompareOp::Greater, true) => P::LLVMIntSGT,
        (CompareOp::GreaterEqual, true) => P::LLVMIntSGE,
        (CompareOp::Less, false) => P::LLVMIntULT,
        (CompareOp::LessEqual, false) => P::LLVMIntULE,
        (CompareOp::Greater, false) => P::LLVMIntUGT,
        (CompareOp::GreaterEqual, false) => P::LLVMIntUGE,
    }
}

fn assign_value(
    values: &mut [Option<RuntimeValue>],
    id: ValueId,
    value: RuntimeValue,
    span: Option<saenvar_lexer::Span>,
) -> Result<(), CodegenError> {
    let destination = values.get_mut(id.0).ok_or_else(|| {
        error(
            CodegenErrorKind::InvalidIr,
            "value id is out of range",
            span,
        )
    })?;
    if destination.is_some() {
        return Err(error(
            CodegenErrorKind::InvalidIr,
            "value id was translated twice",
            span,
        ));
    }
    *destination = Some(value);
    Ok(())
}

fn data_value(
    values: &[Option<RuntimeValue>],
    id: ValueId,
    span: Option<saenvar_lexer::Span>,
) -> Result<Val, CodegenError> {
    match values.get(id.0).copied().flatten() {
        Some(RuntimeValue::Data(value)) => Ok(value),
        Some(RuntimeValue::Unit) => Err(error(
            CodegenErrorKind::InvalidIr,
            "unit value used where LLVM data is required",
            span,
        )),
        None => Err(error(
            CodegenErrorKind::InvalidIr,
            "LLVM value is unavailable during lowering",
            span,
        )),
    }
}

fn value_is_unit(function: &IrFunction, value: ValueId) -> bool {
    function
        .value_types
        .get(value.0)
        .is_some_and(|ty| *ty == TypeId::UNIT)
}

fn temp_path(object: &Path) -> Result<PathBuf, CodegenError> {
    let name = object
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            error(
                CodegenErrorKind::IoFailure,
                "object path has no UTF-8 file name",
                None,
            )
        })?;
    let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);
    Ok(object.with_file_name(format!(
        ".{name}.saenvar-{}-{id}.tmp.obj",
        std::process::id()
    )))
}

fn filled_vec<T: Clone>(length: usize, value: T) -> Result<Vec<T>, CodegenError> {
    let mut values = Vec::new();
    values.try_reserve_exact(length).map_err(|_| {
        error(
            CodegenErrorKind::AllocationFailure,
            "backend table allocation failed",
            None,
        )
    })?;
    values.resize(length, value);
    Ok(values)
}

fn nonempty_parent(path: &Path) -> Option<&Path> {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
}

fn write_text(path: &Path, text: &str) -> Result<(), CodegenError> {
    if let Some(parent) = nonempty_parent(path) {
        fs::create_dir_all(parent).map_err(|e| io_error("create LLVM IR evidence directory", e))?;
    }
    fs::write(path, text).map_err(|e| io_error("write LLVM IR evidence", e))
}

fn llvm_error(message: String) -> CodegenError {
    error(CodegenErrorKind::LlvmFailure, message, None)
}
fn io_error(action: &str, error_value: std::io::Error) -> CodegenError {
    error(
        CodegenErrorKind::IoFailure,
        format!("{action}: {error_value}"),
        None,
    )
}
fn error(
    kind: CodegenErrorKind,
    message: impl Into<String>,
    span: Option<saenvar_lexer::Span>,
) -> CodegenError {
    CodegenError::new(kind, message, span)
}
