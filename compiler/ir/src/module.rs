//! Backend-independent typed Core IR data model.

use saenvar_lexer::{SourceId, Span};
use saenvar_sema::SymbolId;
use saenvar_types::{ConstantValue, TargetProperties, TypeId};

/// Index into one module's function list.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FunctionId(pub usize);

/// Index into one function's block list.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BlockId(pub usize);

/// Index into one function's value-type table.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ValueId(pub usize);

/// Index into one function's virtual-slot table.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SlotId(pub usize);

/// Module constants retain their semantic identity and checked type/value pair.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IrConstant {
    pub symbol: SymbolId,
    pub ty: TypeId,
    pub value: ConstantValue,
    pub span: Span,
}

/// A complete source-linked Core IR module.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IrModule {
    pub source_id: SourceId,
    pub source_len: usize,
    pub target_properties: TargetProperties,
    pub constants: Vec<IrConstant>,
    pub functions: Vec<IrFunction>,
}

/// Typed function signature and explicit control-flow graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IrFunction {
    pub symbol: SymbolId,
    pub name: String,
    pub parameters: Vec<IrParameter>,
    pub result: TypeId,
    pub value_types: Vec<TypeId>,
    pub slots: Vec<IrSlot>,
    pub blocks: Vec<BasicBlock>,
    pub entry: BlockId,
    pub span: Span,
}

/// Function argument represented by a typed entry value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IrParameter {
    pub symbol: SymbolId,
    pub value: ValueId,
    pub ty: TypeId,
    pub span: Span,
}

/// A typed virtual local slot. `mutable` is derived from the resolved source binding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IrSlot {
    pub id: SlotId,
    pub symbol: SymbolId,
    pub ty: TypeId,
    pub mutable: bool,
    pub span: Span,
}

/// One basic block. A block has exactly one terminator after its instruction list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasicBlock {
    pub id: BlockId,
    pub span: Option<Span>,
    pub instructions: Vec<Instruction>,
    pub terminator: Option<Terminator>,
}

/// Source-derived or compiler-synthesized operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub kind: InstructionKind,
    pub span: Option<Span>,
}

/// Typed operations that do not create additional control-flow edges.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InstructionKind {
    Constant {
        result: ValueId,
        value: ConstantValue,
    },
    LoadSlot {
        result: ValueId,
        slot: SlotId,
    },
    StoreSlot {
        slot: SlotId,
        value: ValueId,
        mode: StoreMode,
    },
    BooleanNot {
        result: ValueId,
        operand: ValueId,
    },
    Compare {
        result: ValueId,
        op: CompareOp,
        left: ValueId,
        right: ValueId,
    },
    /// Defines the result on the success block of the named checked operation or call.
    SuccessResult {
        result: ValueId,
        operation: BlockId,
    },
    /// Defines a value selected from every incoming predecessor of this block.
    MergeValue {
        result: ValueId,
        incoming: Vec<MergeIncoming>,
    },
}

/// Initialization and later assignment are distinguished for source slots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StoreMode {
    Initialize,
    Assign,
}

/// Explicit predecessor/value pair for a control-flow merge temporary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MergeIncoming {
    pub predecessor: BlockId,
    pub value: ValueId,
}

/// Non-failing comparisons and equality operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompareOp {
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Equal,
    NotEqual,
}

/// Checked integer operation that may transfer to an abstract failure path.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckedOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Negate,
}

/// Explicit control-flow transfer at the end of a block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Terminator {
    pub kind: TerminatorKind,
    pub span: Option<Span>,
}

/// Every control-flow edge and operation failure is represented explicitly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TerminatorKind {
    Jump {
        target: BlockId,
    },
    Branch {
        condition: ValueId,
        then_block: BlockId,
        else_block: BlockId,
    },
    CheckedUnary {
        op: CheckedOp,
        operand: ValueId,
        success: BlockId,
        failure: BlockId,
    },
    CheckedBinary {
        op: CheckedOp,
        left: ValueId,
        right: ValueId,
        success: BlockId,
        failure: BlockId,
    },
    Call {
        callee: SymbolId,
        arguments: Vec<ValueId>,
        success: BlockId,
        failure: BlockId,
    },
    Return {
        value: ValueId,
    },
    ArithmeticFailure,
}
