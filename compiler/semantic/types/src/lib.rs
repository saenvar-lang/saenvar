#![forbid(unsafe_code)]

//! Bounded Core 0.1 static type checking and constant evaluation.

pub mod bindings;
pub mod calls;
pub mod const_eval;
pub mod contextual_typing;
pub mod diagnostics;
pub mod integer_domain;
pub mod limits;
pub mod literals;
pub mod operators;
pub mod primitive;
pub mod reachability;
pub mod returns;
pub mod target_properties;
pub mod type_checker;
pub mod type_id;

pub use const_eval::ConstantValue;
pub use contextual_typing::IntegerValue;
pub use diagnostics::{DiagnosticDetail, DiagnosticType};
pub use limits::{TypeCheckFailure, TypeCheckStatus};
pub use primitive::{PrimitiveCategory, PrimitiveInfo};
pub use reachability::ReachabilityState;
pub use target_properties::{PointerWidth, TargetProperties};
pub use type_checker::{ExpressionType, TypeCheckOutput, check_types};
pub use type_id::TypeId;
