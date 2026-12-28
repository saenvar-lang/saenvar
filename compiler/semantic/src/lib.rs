#![forbid(unsafe_code)]

//! Bounded Core 0.1 symbol, scope, name-resolution, and loop-context analysis.

pub mod analyzer;
pub mod control_flow;
pub mod declarations;
pub mod diagnostics;
pub mod functions;
pub mod limits;
pub mod namespace;
pub mod resolution;
pub mod scope;
pub mod symbol;

pub use analyzer::{AnalysisStatus, SemanticOutput, analyze};
pub use control_flow::{LoopTarget, LoopTargetKind};
pub use declarations::DeclarationNode;
pub use functions::FunctionInfo;
pub use limits::{MAX_SEMANTIC_DIAGNOSTICS, MAX_SEMANTIC_RECORDS, SemanticFailure};
pub use namespace::Namespace;
pub use resolution::{DeferredReason, ReferenceResolution, ReferenceSite, ResolutionTarget};
pub use scope::{Scope, ScopeId, ScopeOwner};
pub use symbol::{Symbol, SymbolId, SymbolKind};
