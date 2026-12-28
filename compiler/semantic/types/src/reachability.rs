//! Statement reachability side-table states.

/// Whether a statement can be reached by structural control flow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReachabilityState {
    Reachable,
    Unreachable,
}
