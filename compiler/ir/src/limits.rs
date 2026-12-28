//! Operational limits for Core IR construction and verification.

/// Maximum functions in one module.
pub const MAX_IR_FUNCTIONS: usize = 100_000;
/// Maximum constants in one module.
pub const MAX_IR_CONSTANTS: usize = 1_000_000;
/// Maximum blocks in one function.
pub const MAX_IR_BLOCKS_PER_FUNCTION: usize = 1_000_000;
/// Maximum values or slots in one function.
pub const MAX_IR_VALUES_PER_FUNCTION: usize = 1_000_000;
/// Maximum instructions in one function.
pub const MAX_IR_INSTRUCTIONS_PER_FUNCTION: usize = 1_000_000;
/// Maximum combined CFG edges in one function.
pub const MAX_IR_EDGES_PER_FUNCTION: usize = 2_000_000;
/// Maximum verifier transfer/edge processing steps per function.
pub const MAX_IR_VERIFY_STEPS: usize = 4_000_000;
/// Maximum lowering expression work items per function.
pub const MAX_IR_LOWER_WORK: usize = 1_000_000;
/// Maximum structured IR errors retained from one operation.
pub const MAX_IR_ERRORS: usize = 10_000;
