#![forbid(unsafe_code)]

//! Backend-independent native code-generation contract.

use std::path::PathBuf;

use saenvar_ir::IrModule;
use saenvar_lexer::{Source, Span};

/// The single native target authorized for the initial backend.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    WindowsX86_64Msvc,
}

impl Target {
    #[must_use]
    pub const fn triple(self) -> &'static str {
        match self {
            Self::WindowsX86_64Msvc => "x86_64-pc-windows-msvc",
        }
    }

    #[must_use]
    pub const fn pointer_width(self) -> u8 {
        match self {
            Self::WindowsX86_64Msvc => 64,
        }
    }

    #[must_use]
    pub const fn object_format(self) -> ObjectFormat {
        match self {
            Self::WindowsX86_64Msvc => ObjectFormat::Coff,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjectFormat {
    Coff,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OptimizationLevel {
    O0,
    O2,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    IntegerWidths,
    SignedCheckedArithmetic,
    UnsignedCheckedArithmetic,
    DivisionAndRemainder,
    BooleanControlFlow,
    DirectCalls,
    MutableSlots,
    UnitValues,
    CoffObjectEmission,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapabilityState {
    Supported,
    Unsupported,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackendCapabilities {
    pub backend: &'static str,
    pub version: String,
    pub target: Target,
    pub object_format: ObjectFormat,
    pub cpu: &'static str,
    pub features: &'static str,
}

impl BackendCapabilities {
    #[must_use]
    pub const fn state(&self, _capability: Capability) -> CapabilityState {
        CapabilityState::Supported
    }
}

/// Input to an emission request. The backend must verify the IR again.
pub struct CodegenRequest<'a> {
    pub source: &'a Source,
    pub module: &'a IrModule,
    pub target: Target,
    pub optimization: OptimizationLevel,
    pub object_path: PathBuf,
    pub unoptimized_ir_path: Option<PathBuf>,
    pub optimized_ir_path: Option<PathBuf>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmittedObject {
    pub path: PathBuf,
    pub target: Target,
    pub format: ObjectFormat,
    pub bytes: u64,
    pub backend: String,
    pub runtime_dependencies: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CodegenErrorKind {
    UnsupportedTarget,
    UnsupportedOperation,
    InvalidSource,
    InvalidIr,
    InvalidTargetProperties,
    ToolchainUnavailable,
    ToolchainVersionMismatch,
    ToolchainIdentityMismatch,
    LlvmFailure,
    VerificationFailure,
    EmissionFailure,
    IoFailure,
    ResourceLimit,
    AllocationFailure,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodegenError {
    pub kind: CodegenErrorKind,
    pub message: String,
    pub span: Option<Span>,
}

impl CodegenError {
    #[must_use]
    pub fn new(kind: CodegenErrorKind, message: impl Into<String>, span: Option<Span>) -> Self {
        Self {
            kind,
            message: message.into(),
            span,
        }
    }
}

/// Internal backend contract. Implementations may not treat the IR printer as interchange.
pub trait CodegenBackend {
    fn capabilities(&self) -> Result<BackendCapabilities, CodegenError>;

    fn emit(&self, request: &CodegenRequest<'_>) -> Result<EmittedObject, CodegenError>;
}
