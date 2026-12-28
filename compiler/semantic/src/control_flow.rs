//! Nearest-enclosing-loop target associations.

use saenvar_ast::StmtId;

/// Resolved target for one `break` or `continue` statement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoopTargetKind {
    While(StmtId),
    OutsideLoop,
}

/// One loop-transfer result, including invalid outside-loop occurrences.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoopTarget {
    pub transfer: StmtId,
    pub kind: LoopTargetKind,
}
