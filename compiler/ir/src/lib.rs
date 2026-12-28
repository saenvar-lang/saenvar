#![forbid(unsafe_code)]

//! Backend-independent typed CFG IR, lowering, verification, and inspection output.

pub mod error;
pub mod limits;
pub mod lowering;
pub mod module;
pub mod printer;
pub mod verifier;

pub use error::{IrError, IrErrorKind};
pub use lowering::lower;
pub use module::{
    BasicBlock, BlockId, CheckedOp, CompareOp, FunctionId, Instruction, InstructionKind,
    IrConstant, IrFunction, IrModule, IrParameter, IrSlot, MergeIncoming, SlotId, StoreMode,
    Terminator, TerminatorKind, ValueId,
};
pub use printer::write_ir;
pub use verifier::verify;
