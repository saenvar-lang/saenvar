//! Structural return-completeness helpers.

/// Flow facts used by the type phase's structural return analysis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReturnFlow {
    /// Every path through this block executes a value-returning `return`.
    pub always_returns: bool,
    /// No path through this statement can continue in the containing block.
    pub always_transfers: bool,
}
