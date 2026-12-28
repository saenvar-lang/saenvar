//! Explicit target properties used only where the language domain is target-width dependent.

/// Pointer/address-integer width supported by the Phase 1.3 type evaluator.
///
/// These values parameterize tests and frontend checking; they do not select a native target or
/// define an ABI.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PointerWidth {
    Bits16,
    Bits32,
    Bits64,
}

impl PointerWidth {
    #[must_use]
    pub const fn bits(self) -> u8 {
        match self {
            Self::Bits16 => 16,
            Self::Bits32 => 32,
            Self::Bits64 => 64,
        }
    }
}

/// Explicit properties needed to interpret target-width primitive domains.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TargetProperties {
    pointer_width: Option<PointerWidth>,
}

impl TargetProperties {
    #[must_use]
    pub const fn new(pointer_width: PointerWidth) -> Self {
        Self {
            pointer_width: Some(pointer_width),
        }
    }

    /// Builds properties without a pointer width. Programs not using `isize`/`usize` remain
    /// checkable; using either type produces the existing SAEN-TGT-001 diagnostic.
    #[must_use]
    pub const fn without_pointer_width() -> Self {
        Self {
            pointer_width: None,
        }
    }

    #[must_use]
    pub const fn pointer_width(self) -> Option<PointerWidth> {
        self.pointer_width
    }
}
