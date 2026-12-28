//! Name spaces used by Core 0.1 name resolution.

/// Lookup space selected by the syntactic role of a name reference.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Namespace {
    /// Top-level direct-call targets.
    Function,
    /// Constants, parameters, and local bindings.
    Value,
}
