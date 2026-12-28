//! Stable identities for the fixed Core 0.1 primitive type set.

use saenvar_lexer::PrimitiveType;

/// Type identity for exactly one Core 0.1 primitive type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TypeId(u8);

impl TypeId {
    pub const I8: Self = Self(0);
    pub const I16: Self = Self(1);
    pub const I32: Self = Self(2);
    pub const I64: Self = Self(3);
    pub const U8: Self = Self(4);
    pub const U16: Self = Self(5);
    pub const U32: Self = Self(6);
    pub const U64: Self = Self(7);
    pub const ISIZE: Self = Self(8);
    pub const USIZE: Self = Self(9);
    pub const BOOL: Self = Self(10);
    pub const UNIT: Self = Self(11);

    /// All primitive type IDs in their fixed registry order.
    pub const ALL: [Self; 12] = [
        Self::I8,
        Self::I16,
        Self::I32,
        Self::I64,
        Self::U8,
        Self::U16,
        Self::U32,
        Self::U64,
        Self::ISIZE,
        Self::USIZE,
        Self::BOOL,
        Self::UNIT,
    ];

    /// Builds the unique type identity corresponding to a lexer type token.
    #[must_use]
    pub const fn from_primitive(primitive: PrimitiveType) -> Self {
        match primitive {
            PrimitiveType::I8 => Self::I8,
            PrimitiveType::I16 => Self::I16,
            PrimitiveType::I32 => Self::I32,
            PrimitiveType::I64 => Self::I64,
            PrimitiveType::U8 => Self::U8,
            PrimitiveType::U16 => Self::U16,
            PrimitiveType::U32 => Self::U32,
            PrimitiveType::U64 => Self::U64,
            PrimitiveType::Isize => Self::ISIZE,
            PrimitiveType::Usize => Self::USIZE,
            PrimitiveType::Bool => Self::BOOL,
            PrimitiveType::Unit => Self::UNIT,
        }
    }

    /// Converts back to the primitive token classification.
    #[must_use]
    pub const fn primitive(self) -> PrimitiveType {
        match self.0 {
            0 => PrimitiveType::I8,
            1 => PrimitiveType::I16,
            2 => PrimitiveType::I32,
            3 => PrimitiveType::I64,
            4 => PrimitiveType::U8,
            5 => PrimitiveType::U16,
            6 => PrimitiveType::U32,
            7 => PrimitiveType::U64,
            8 => PrimitiveType::Isize,
            9 => PrimitiveType::Usize,
            10 => PrimitiveType::Bool,
            _ => PrimitiveType::Unit,
        }
    }

    /// Zero-based index in the fixed 12-entry primitive registry.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    /// Stable source spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self.0 {
            0 => "i8",
            1 => "i16",
            2 => "i32",
            3 => "i64",
            4 => "u8",
            5 => "u16",
            6 => "u32",
            7 => "u64",
            8 => "isize",
            9 => "usize",
            10 => "bool",
            _ => "unit",
        }
    }
}

impl std::fmt::Display for TypeId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}
