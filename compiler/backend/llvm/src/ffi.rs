//! Narrow safe facade around the LLVM C API. Raw references never leave this module.

use std::ffi::{CStr, CString, c_char, c_void};
use std::path::PathBuf;
use std::ptr::NonNull;
use std::sync::Once;

use llvm_sys::analysis::{LLVMVerifierFailureAction, LLVMVerifyModule};
use llvm_sys::core::*;
use llvm_sys::error::{LLVMDisposeErrorMessage, LLVMGetErrorMessage};
use llvm_sys::prelude::*;
use llvm_sys::target::*;
use llvm_sys::target_machine::*;
use llvm_sys::transforms::pass_builder::*;
use llvm_sys::{
    LLVMBasicBlock, LLVMBuilder, LLVMContext, LLVMIntPredicate, LLVMModule, LLVMType, LLVMValue,
};

static INIT_X86: Once = Once::new();

#[derive(Clone, Copy)]
pub(crate) struct Ty(NonNull<LLVMType>);
#[derive(Clone, Copy)]
pub(crate) struct Val(NonNull<LLVMValue>);
#[derive(Clone, Copy)]
pub(crate) struct Block(NonNull<LLVMBasicBlock>);
#[derive(Clone, Copy)]
pub(crate) struct Function(NonNull<LLVMValue>);

pub(crate) struct Engine {
    context: NonNull<LLVMContext>,
    module: NonNull<LLVMModule>,
    builder: NonNull<LLVMBuilder>,
    target_machine: NonNull<LLVMOpaqueTargetMachine>,
    target_data: NonNull<LLVMOpaqueTargetData>,
}

struct PassOptions(NonNull<llvm_sys::transforms::pass_builder::LLVMOpaquePassBuilderOptions>);

impl Drop for PassOptions {
    fn drop(&mut self) {
        // SAFETY: this wrapper uniquely owns the options returned by LLVMCreatePassBuilderOptions.
        unsafe { LLVMDisposePassBuilderOptions(self.0.as_ptr()) };
    }
}

struct LlvmMessage(NonNull<c_char>);

impl Drop for LlvmMessage {
    fn drop(&mut self) {
        // SAFETY: LLVM message APIs transfer one owned message to this wrapper.
        unsafe { LLVMDisposeMessage(self.0.as_ptr()) };
    }
}

struct LlvmErrorMessage(NonNull<c_char>);

impl Drop for LlvmErrorMessage {
    fn drop(&mut self) {
        // SAFETY: LLVMGetErrorMessage transfers a message that requires this matching disposer.
        unsafe { LLVMDisposeErrorMessage(self.0.as_ptr()) };
    }
}

impl Engine {
    pub(crate) fn new(triple: &str, optimize: bool) -> Result<Self, String> {
        verify_loaded_library()?;
        INIT_X86.call_once(|| {
            // SAFETY: LLVM's target initialization functions are process-global, idempotent, and
            // take no pointers. `Once` prevents concurrent duplicate initialization here.
            unsafe {
                LLVMInitializeX86TargetInfo();
                LLVMInitializeX86Target();
                LLVMInitializeX86TargetMC();
                LLVMInitializeX86AsmPrinter();
            }
        });
        let triple_c = cstring(triple)?;
        // SAFETY: LLVM context creation has no preconditions and returns an owned handle.
        let context = nn(unsafe { LLVMContextCreate() }, "LLVMContextCreate")?;
        let module_name = cstring("saenvar.core.module")?;
        // SAFETY: `context` is live and module_name is NUL-terminated for this call.
        let module = match nn(
            unsafe { LLVMModuleCreateWithNameInContext(module_name.as_ptr(), context.as_ptr()) },
            "LLVMModuleCreateWithNameInContext",
        ) {
            Ok(value) => value,
            Err(error) => {
                // SAFETY: context was created above and no module owns it.
                unsafe { LLVMContextDispose(context.as_ptr()) };
                return Err(error);
            }
        };
        // SAFETY: builder is associated with the live context and independently owned.
        let builder = match nn(
            unsafe { LLVMCreateBuilderInContext(context.as_ptr()) },
            "LLVMCreateBuilderInContext",
        ) {
            Ok(value) => value,
            Err(error) => {
                // SAFETY: module and context are live and owned by this constructor.
                unsafe {
                    LLVMDisposeModule(module.as_ptr());
                    LLVMContextDispose(context.as_ptr());
                }
                return Err(error);
            }
        };
        let mut target = std::ptr::null_mut();
        let mut target_error = std::ptr::null_mut();
        // SAFETY: input triple is a valid C string; output pointers refer to initialized locals.
        let target_status =
            unsafe { LLVMGetTargetFromTriple(triple_c.as_ptr(), &mut target, &mut target_error) };
        if target_status != 0 || target.is_null() {
            let message = take_message(target_error);
            // SAFETY: these handles were created above and are not used after this cleanup.
            unsafe {
                LLVMDisposeBuilder(builder.as_ptr());
                LLVMDisposeModule(module.as_ptr());
                LLVMContextDispose(context.as_ptr());
            }
            return Err(if message.is_empty() {
                "LLVM target lookup failed".into()
            } else {
                message
            });
        }
        let cpu = cstring("generic")?;
        let features = cstring("")?;
        let level = if optimize {
            LLVMCodeGenOptLevel::LLVMCodeGenLevelAggressive
        } else {
            LLVMCodeGenOptLevel::LLVMCodeGenLevelNone
        };
        // SAFETY: target, strings, and enum values remain valid for the call. The returned machine
        // is independently owned and is disposed by Engine::drop.
        let target_machine = match nn(
            unsafe {
                LLVMCreateTargetMachine(
                    target,
                    triple_c.as_ptr(),
                    cpu.as_ptr(),
                    features.as_ptr(),
                    level,
                    LLVMRelocMode::LLVMRelocDefault,
                    LLVMCodeModel::LLVMCodeModelDefault,
                )
            },
            "LLVMCreateTargetMachine",
        ) {
            Ok(value) => value,
            Err(error) => {
                // SAFETY: builder, module, and context are live and owned by this constructor.
                unsafe {
                    LLVMDisposeBuilder(builder.as_ptr());
                    LLVMDisposeModule(module.as_ptr());
                    LLVMContextDispose(context.as_ptr());
                }
                return Err(error);
            }
        };
        // SAFETY: target machine is live and returns a separately owned data-layout handle.
        let target_data = match nn(
            unsafe { LLVMCreateTargetDataLayout(target_machine.as_ptr()) },
            "LLVMCreateTargetDataLayout",
        ) {
            Ok(value) => value,
            Err(error) => {
                // SAFETY: all handles are live and owned by this constructor.
                unsafe {
                    LLVMDisposeTargetMachine(target_machine.as_ptr());
                    LLVMDisposeBuilder(builder.as_ptr());
                    LLVMDisposeModule(module.as_ptr());
                    LLVMContextDispose(context.as_ptr());
                }
                return Err(error);
            }
        };
        // SAFETY: module and target machine are live; LLVM copies the target string.
        unsafe {
            LLVMSetTarget(module.as_ptr(), triple_c.as_ptr());
            LLVMSetModuleDataLayout(module.as_ptr(), target_data.as_ptr());
        }
        Ok(Self {
            context,
            module,
            builder,
            target_machine,
            target_data,
        })
    }

    pub(crate) fn int_type(&self, bits: u32) -> Result<Ty, String> {
        // SAFETY: context is live and bit widths are checked by the caller (1..=128).
        nn(
            unsafe { LLVMIntTypeInContext(self.context.as_ptr(), bits) },
            "LLVMIntTypeInContext",
        )
        .map(Ty)
    }

    pub(crate) fn pointer_type(&self) -> Result<Ty, String> {
        // SAFETY: context is live; address space zero is the target's generic pointer space.
        nn(
            unsafe { LLVMPointerTypeInContext(self.context.as_ptr(), 0) },
            "LLVMPointerTypeInContext",
        )
        .map(Ty)
    }

    pub(crate) fn function_type(&self, result: Ty, params: &[Ty]) -> Result<Ty, String> {
        let mut raw: Vec<_> = params.iter().map(|ty| ty.0.as_ptr()).collect();
        let count =
            u32::try_from(raw.len()).map_err(|_| "LLVM parameter count exceeds u32".to_owned())?;
        // SAFETY: each type belongs to this live context and `raw` is writable for the call.
        nn(
            unsafe { LLVMFunctionType(result.0.as_ptr(), raw.as_mut_ptr(), count, 0) },
            "LLVMFunctionType",
        )
        .map(Ty)
    }

    pub(crate) fn add_function(&self, name: &str, ty: Ty) -> Result<Function, String> {
        let name = cstring(name)?;
        // SAFETY: module and function type are live and name is NUL-terminated.
        nn(
            unsafe { LLVMAddFunction(self.module.as_ptr(), name.as_ptr(), ty.0.as_ptr()) },
            "LLVMAddFunction",
        )
        .map(Function)
    }

    pub(crate) fn function_param(&self, function: Function, index: u32) -> Result<Val, String> {
        // SAFETY: index is produced from the checked signature layout.
        nn(
            unsafe { LLVMGetParam(function.0.as_ptr(), index) },
            "LLVMGetParam",
        )
        .map(Val)
    }

    pub(crate) fn append_block(&self, function: Function, name: &str) -> Result<Block, String> {
        let name = cstring(name)?;
        // SAFETY: function and context are live and the name is NUL-terminated.
        nn(
            unsafe {
                LLVMAppendBasicBlockInContext(
                    self.context.as_ptr(),
                    function.0.as_ptr(),
                    name.as_ptr(),
                )
            },
            "LLVMAppendBasicBlockInContext",
        )
        .map(Block)
    }

    pub(crate) fn position(&self, block: Block) {
        // SAFETY: both handles belong to this engine and remain alive for the translation.
        unsafe { LLVMPositionBuilderAtEnd(self.builder.as_ptr(), block.0.as_ptr()) };
    }

    pub(crate) fn alloca(&self, ty: Ty, name: &str) -> Result<Val, String> {
        let name = cstring(name)?;
        // SAFETY: the builder is positioned in a live block and `ty` belongs to this context.
        nn(
            unsafe { LLVMBuildAlloca(self.builder.as_ptr(), ty.0.as_ptr(), name.as_ptr()) },
            "LLVMBuildAlloca",
        )
        .map(Val)
    }

    pub(crate) fn constant(&self, ty: Ty, bits: u128) -> Result<Val, String> {
        let words = [bits as u64, (bits >> 64) as u64];
        // SAFETY: type belongs to this context; two words provide the full supported 128-bit value.
        nn(
            unsafe { LLVMConstIntOfArbitraryPrecision(ty.0.as_ptr(), 2, words.as_ptr()) },
            "LLVMConstIntOfArbitraryPrecision",
        )
        .map(Val)
    }

    pub(crate) fn constant_integer_bits(&self, value: Val) -> Option<u64> {
        // SAFETY: value is a live LLVM value created by this engine. The `IsA` query is null-safe.
        let constant = unsafe { LLVMIsAConstantInt(value.0.as_ptr()) };
        if constant.is_null() {
            return None;
        }
        // SAFETY: the non-null result is an LLVM constant integer with at most 64 source bits in
        // the currently supported Core 0.1 integer set.
        Some(unsafe { LLVMConstIntGetZExtValue(constant) })
    }

    pub(crate) fn global_constant(&self, name: &str, ty: Ty, value: Val) -> Result<(), String> {
        let name = cstring(name)?;
        // SAFETY: module, type, value, and name all refer to this live context/module.
        let global = nn(
            unsafe { LLVMAddGlobal(self.module.as_ptr(), ty.0.as_ptr(), name.as_ptr()) },
            "LLVMAddGlobal",
        )?;
        unsafe {
            LLVMSetInitializer(global.as_ptr(), value.0.as_ptr());
            LLVMSetGlobalConstant(global.as_ptr(), 1);
            LLVMSetLinkage(global.as_ptr(), llvm_sys::LLVMLinkage::LLVMPrivateLinkage);
        }
        Ok(())
    }

    pub(crate) fn build_load(&self, ty: Ty, ptr: Val, name: &str) -> Result<Val, String> {
        let name = cstring(name)?;
        // SAFETY: pointer was created by this engine and has an allocation of `ty`.
        nn(
            unsafe {
                LLVMBuildLoad2(
                    self.builder.as_ptr(),
                    ty.0.as_ptr(),
                    ptr.0.as_ptr(),
                    name.as_ptr(),
                )
            },
            "LLVMBuildLoad2",
        )
        .map(Val)
    }

    pub(crate) fn build_store(&self, value: Val, ptr: Val) -> Result<(), String> {
        // SAFETY: value and pointer are valid handles from this engine; type agreement is verified.
        nn(
            unsafe { LLVMBuildStore(self.builder.as_ptr(), value.0.as_ptr(), ptr.0.as_ptr()) },
            "LLVMBuildStore",
        )?;
        Ok(())
    }

    pub(crate) fn add(&self, left: Val, right: Val) -> Result<Val, String> {
        self.binary(LLVMBuildAdd, left, right)
    }
    pub(crate) fn sub(&self, left: Val, right: Val) -> Result<Val, String> {
        self.binary(LLVMBuildSub, left, right)
    }
    pub(crate) fn mul(&self, left: Val, right: Val) -> Result<Val, String> {
        self.binary(LLVMBuildMul, left, right)
    }
    pub(crate) fn and(&self, left: Val, right: Val) -> Result<Val, String> {
        self.binary(LLVMBuildAnd, left, right)
    }
    pub(crate) fn or(&self, left: Val, right: Val) -> Result<Val, String> {
        self.binary(LLVMBuildOr, left, right)
    }
    pub(crate) fn xor(&self, left: Val, right: Val) -> Result<Val, String> {
        self.binary(LLVMBuildXor, left, right)
    }
    pub(crate) fn sdiv(&self, left: Val, right: Val) -> Result<Val, String> {
        self.binary(LLVMBuildSDiv, left, right)
    }
    pub(crate) fn udiv(&self, left: Val, right: Val) -> Result<Val, String> {
        self.binary(LLVMBuildUDiv, left, right)
    }
    pub(crate) fn srem(&self, left: Val, right: Val) -> Result<Val, String> {
        self.binary(LLVMBuildSRem, left, right)
    }
    pub(crate) fn urem(&self, left: Val, right: Val) -> Result<Val, String> {
        self.binary(LLVMBuildURem, left, right)
    }

    fn binary(
        &self,
        operation: unsafe extern "C" fn(
            LLVMBuilderRef,
            LLVMValueRef,
            LLVMValueRef,
            *const c_char,
        ) -> LLVMValueRef,
        left: Val,
        right: Val,
    ) -> Result<Val, String> {
        let name = cstring("")?;
        // SAFETY: operand values and builder belong to this live engine.
        nn(
            unsafe {
                operation(
                    self.builder.as_ptr(),
                    left.0.as_ptr(),
                    right.0.as_ptr(),
                    name.as_ptr(),
                )
            },
            "LLVM binary builder",
        )
        .map(Val)
    }

    pub(crate) fn cast(
        &self,
        value: Val,
        target: Ty,
        kind: CastKind,
        name: &str,
    ) -> Result<Val, String> {
        let name = cstring(name)?;
        // SAFETY: the source value and target type are valid in this context; the caller selects a
        // width-correct extension or truncation based on the exact source type.
        let out = unsafe {
            match kind {
                CastKind::SignExtend => LLVMBuildSExt(
                    self.builder.as_ptr(),
                    value.0.as_ptr(),
                    target.0.as_ptr(),
                    name.as_ptr(),
                ),
                CastKind::ZeroExtend => LLVMBuildZExt(
                    self.builder.as_ptr(),
                    value.0.as_ptr(),
                    target.0.as_ptr(),
                    name.as_ptr(),
                ),
                CastKind::Truncate => LLVMBuildTrunc(
                    self.builder.as_ptr(),
                    value.0.as_ptr(),
                    target.0.as_ptr(),
                    name.as_ptr(),
                ),
            }
        };
        nn(out, "LLVM integer cast").map(Val)
    }

    pub(crate) fn icmp(
        &self,
        pred: LLVMIntPredicate,
        left: Val,
        right: Val,
    ) -> Result<Val, String> {
        let name = cstring("")?;
        // SAFETY: both values are integer values of the same verified width.
        nn(
            unsafe {
                LLVMBuildICmp(
                    self.builder.as_ptr(),
                    pred,
                    left.0.as_ptr(),
                    right.0.as_ptr(),
                    name.as_ptr(),
                )
            },
            "LLVMBuildICmp",
        )
        .map(Val)
    }

    pub(crate) fn build_br(&self, target: Block) -> Result<(), String> {
        // SAFETY: both blocks belong to the current function/module.
        nn(
            unsafe { LLVMBuildBr(self.builder.as_ptr(), target.0.as_ptr()) },
            "LLVMBuildBr",
        )?;
        Ok(())
    }

    pub(crate) fn build_cond_br(&self, cond: Val, yes: Block, no: Block) -> Result<(), String> {
        // SAFETY: condition is i1 and both destinations are in the current function.
        nn(
            unsafe {
                LLVMBuildCondBr(
                    self.builder.as_ptr(),
                    cond.0.as_ptr(),
                    yes.0.as_ptr(),
                    no.0.as_ptr(),
                )
            },
            "LLVMBuildCondBr",
        )?;
        Ok(())
    }

    pub(crate) fn build_return(&self, status: Val) -> Result<(), String> {
        // SAFETY: status is the i32 return value of the private function ABI.
        nn(
            unsafe { LLVMBuildRet(self.builder.as_ptr(), status.0.as_ptr()) },
            "LLVMBuildRet",
        )?;
        Ok(())
    }

    pub(crate) fn build_call(
        &self,
        signature: Ty,
        function: Function,
        args: &[Val],
    ) -> Result<Val, String> {
        let mut raw: Vec<_> = args.iter().map(|arg| arg.0.as_ptr()).collect();
        let count = u32::try_from(raw.len())
            .map_err(|_| "LLVM call argument count exceeds u32".to_owned())?;
        let name = cstring("call.status")?;
        // SAFETY: function matches `signature`, all arguments follow its precomputed parameter map.
        nn(
            unsafe {
                LLVMBuildCall2(
                    self.builder.as_ptr(),
                    signature.0.as_ptr(),
                    function.0.as_ptr(),
                    raw.as_mut_ptr(),
                    count,
                    name.as_ptr(),
                )
            },
            "LLVMBuildCall2",
        )
        .map(Val)
    }

    pub(crate) fn phi(&self, ty: Ty) -> Result<Val, String> {
        let name = cstring("merge")?;
        // SAFETY: builder is positioned at the start of the merge block and type belongs here.
        nn(
            unsafe { LLVMBuildPhi(self.builder.as_ptr(), ty.0.as_ptr(), name.as_ptr()) },
            "LLVMBuildPhi",
        )
        .map(Val)
    }

    pub(crate) fn phi_incoming(
        &self,
        phi: Val,
        values: &[Val],
        blocks: &[Block],
    ) -> Result<(), String> {
        if values.len() != blocks.len() {
            return Err("phi values/predecessors length mismatch".into());
        }
        let mut raw_values: Vec<_> = values.iter().map(|value| value.0.as_ptr()).collect();
        let mut raw_blocks: Vec<_> = blocks.iter().map(|block| block.0.as_ptr()).collect();
        let count = u32::try_from(values.len())
            .map_err(|_| "LLVM phi incoming count exceeds u32".to_owned())?;
        // SAFETY: arrays contain live values and blocks; lengths match and count fits the C ABI.
        unsafe {
            LLVMAddIncoming(
                phi.0.as_ptr(),
                raw_values.as_mut_ptr(),
                raw_blocks.as_mut_ptr(),
                count,
            )
        };
        Ok(())
    }

    pub(crate) fn verify(&self) -> Result<(), String> {
        let mut message = std::ptr::null_mut();
        // SAFETY: module is live; LLVM writes an optional owned error message.
        let failed = unsafe {
            LLVMVerifyModule(
                self.module.as_ptr(),
                LLVMVerifierFailureAction::LLVMReturnStatusAction,
                &mut message,
            )
        };
        if failed == 0 {
            return Ok(());
        }
        Err(take_message(message))
    }

    pub(crate) fn optimize_o2(&self) -> Result<(), String> {
        let pipeline = cstring("default<O2>")?;
        // SAFETY: module and target machine are live; options are independently owned.
        let options = PassOptions(nn(
            unsafe { LLVMCreatePassBuilderOptions() },
            "LLVMCreatePassBuilderOptions",
        )?);
        // SAFETY: options is a live handle uniquely owned for the duration of this method.
        unsafe { LLVMPassBuilderOptionsSetVerifyEach(options.0.as_ptr(), 1) };
        // SAFETY: the module, target machine, pipeline string, and options are all live here.
        let error = unsafe {
            LLVMRunPasses(
                self.module.as_ptr(),
                pipeline.as_ptr(),
                self.target_machine.as_ptr(),
                options.0.as_ptr(),
            )
        };
        if error.is_null() {
            return Ok(());
        }
        // SAFETY: error is the unique owned LLVMErrorRef returned by LLVMRunPasses.
        let message = NonNull::new(unsafe { LLVMGetErrorMessage(error) });
        let Some(message) = message else {
            return Err("LLVMRunPasses failed without an error message".into());
        };
        let message = LlvmErrorMessage(message);
        // SAFETY: the owned LLVM error message is NUL-terminated until its wrapper is dropped.
        let text = unsafe { CStr::from_ptr(message.0.as_ptr()) }
            .to_string_lossy()
            .into_owned();
        Err(text)
    }

    pub(crate) fn print_module(&self) -> Result<String, String> {
        // SAFETY: module is live; LLVM returns a message owned by the caller.
        let message = LlvmMessage(nn(
            unsafe { LLVMPrintModuleToString(self.module.as_ptr()) },
            "LLVMPrintModuleToString",
        )?);
        // SAFETY: the owned LLVM message is NUL-terminated until its wrapper is dropped.
        let text = unsafe { CStr::from_ptr(message.0.as_ptr()) }
            .to_string_lossy()
            .into_owned();
        Ok(text)
    }

    pub(crate) fn emit_object(&self, path: &str) -> Result<(), String> {
        let path = cstring(path)?;
        let mut message = std::ptr::null_mut();
        // SAFETY: module and target machine are live; LLVM writes to the caller-selected temp path.
        let failed = unsafe {
            LLVMTargetMachineEmitToFile(
                self.target_machine.as_ptr(),
                self.module.as_ptr(),
                path.as_ptr(),
                LLVMCodeGenFileType::LLVMObjectFile,
                &mut message,
            )
        };
        if failed == 0 {
            return Ok(());
        }
        Err(take_message(message))
    }

    pub(crate) fn pointer_width(&self) -> u32 {
        // SAFETY: target data belongs to this live engine.
        unsafe { LLVMPointerSize(self.target_data.as_ptr()) * 8 }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        // SAFETY: each handle was created exactly once by this Engine and remains owned here.
        // The builder is dropped before the module, data layout and machine before the context.
        unsafe {
            LLVMDisposeBuilder(self.builder.as_ptr());
            LLVMDisposeModule(self.module.as_ptr());
            LLVMDisposeTargetData(self.target_data.as_ptr());
            LLVMDisposeTargetMachine(self.target_machine.as_ptr());
            LLVMContextDispose(self.context.as_ptr());
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum CastKind {
    SignExtend,
    ZeroExtend,
    Truncate,
}

pub(crate) fn llvm_version_and_path() -> Result<(String, PathBuf), String> {
    verify_loaded_library()?;
    let mut major = 0_u32;
    let mut minor = 0_u32;
    let mut patch = 0_u32;
    // SAFETY: pointers refer to writable integers for the documented LLVMGetVersion outputs.
    unsafe { LLVMGetVersion(&mut major, &mut minor, &mut patch) };
    Ok((format!("{major}.{minor}.{patch}"), loaded_library_path()?))
}

fn verify_loaded_library() -> Result<(), String> {
    let (version, path) = llvm_version_and_path_unchecked()?;
    if version != "22.1.8" {
        return Err(format!("loaded LLVM version {version}, expected 22.1.8"));
    }
    let expected = PathBuf::from(env!("SAENVAR_LLVM_EXPECTED_DLL"));
    let expected = expected
        .canonicalize()
        .map_err(|error| format!("approved LLVM DLL path is unavailable: {error}"))?;
    let actual = path
        .canonicalize()
        .map_err(|error| format!("loaded LLVM DLL path cannot be canonicalized: {error}"))?;
    if !actual
        .to_string_lossy()
        .eq_ignore_ascii_case(&expected.to_string_lossy())
    {
        return Err(format!(
            "loaded LLVM DLL {} does not match approved path {}",
            actual.display(),
            expected.display()
        ));
    }
    Ok(())
}

fn llvm_version_and_path_unchecked() -> Result<(String, PathBuf), String> {
    let mut major = 0_u32;
    let mut minor = 0_u32;
    let mut patch = 0_u32;
    // SAFETY: pointers refer to writable integers for the documented LLVMGetVersion outputs.
    unsafe { LLVMGetVersion(&mut major, &mut minor, &mut patch) };
    Ok((format!("{major}.{minor}.{patch}"), loaded_library_path()?))
}

#[cfg(windows)]
fn loaded_library_path() -> Result<PathBuf, String> {
    use std::os::windows::ffi::OsStringExt;
    const DLL: &[u16] = &[76, 76, 86, 77, 45, 67, 46, 100, 108, 108, 0];
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
        fn GetModuleFileNameW(module: *mut c_void, buffer: *mut u16, size: u32) -> u32;
    }
    let mut buffer = vec![0_u16; 32768];
    // SAFETY: DLL is NUL-terminated, buffer is writable and its capacity fits u32.
    let module = unsafe { GetModuleHandleW(DLL.as_ptr()) };
    if module.is_null() {
        return Err("LLVM-C.dll is not loaded".into());
    }
    // SAFETY: `module` is a live handle returned by GetModuleHandleW and buffer is valid.
    let len =
        unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if len == 0 || len >= buffer.len() {
        return Err("could not identify loaded LLVM-C.dll path".into());
    }
    Ok(PathBuf::from(std::ffi::OsString::from_wide(&buffer[..len])))
}

#[cfg(not(windows))]
fn loaded_library_path() -> Result<PathBuf, String> {
    Err("the approved LLVM backend requires Windows".into())
}

fn cstring(value: &str) -> Result<CString, String> {
    CString::new(value).map_err(|_| "string contains an interior NUL byte".into())
}

fn nn<T>(value: *mut T, operation: &str) -> Result<NonNull<T>, String> {
    NonNull::new(value).ok_or_else(|| format!("{operation} returned null"))
}

fn take_message(message: *mut c_char) -> String {
    let Some(message) = NonNull::new(message) else {
        return String::new();
    };
    let message = LlvmMessage(message);
    // SAFETY: LLVM message pointers are NUL-terminated and owned by the wrapper.
    unsafe { CStr::from_ptr(message.0.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}
