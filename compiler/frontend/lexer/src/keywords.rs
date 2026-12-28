use crate::token::{Keyword, PrimitiveType};

/// A reserved spelling's lexical category.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReservedWord {
    /// Declaration or control-flow keyword.
    Keyword(Keyword),
    /// `true` or `false` literal value.
    Boolean(bool),
    /// Fundamental type name.
    Type(PrimitiveType),
}

/// Exact, case-sensitive lookup of the Core 0.1 reserved-word set.
#[must_use]
pub fn lookup(spelling: &str) -> Option<ReservedWord> {
    Some(match spelling {
        "fn" => ReservedWord::Keyword(Keyword::Fn),
        "const" => ReservedWord::Keyword(Keyword::Const),
        "let" => ReservedWord::Keyword(Keyword::Let),
        "var" => ReservedWord::Keyword(Keyword::Var),
        "return" => ReservedWord::Keyword(Keyword::Return),
        "if" => ReservedWord::Keyword(Keyword::If),
        "else" => ReservedWord::Keyword(Keyword::Else),
        "while" => ReservedWord::Keyword(Keyword::While),
        "break" => ReservedWord::Keyword(Keyword::Break),
        "continue" => ReservedWord::Keyword(Keyword::Continue),
        "true" => ReservedWord::Boolean(true),
        "false" => ReservedWord::Boolean(false),
        "i8" => ReservedWord::Type(PrimitiveType::I8),
        "i16" => ReservedWord::Type(PrimitiveType::I16),
        "i32" => ReservedWord::Type(PrimitiveType::I32),
        "i64" => ReservedWord::Type(PrimitiveType::I64),
        "u8" => ReservedWord::Type(PrimitiveType::U8),
        "u16" => ReservedWord::Type(PrimitiveType::U16),
        "u32" => ReservedWord::Type(PrimitiveType::U32),
        "u64" => ReservedWord::Type(PrimitiveType::U64),
        "isize" => ReservedWord::Type(PrimitiveType::Isize),
        "usize" => ReservedWord::Type(PrimitiveType::Usize),
        "bool" => ReservedWord::Type(PrimitiveType::Bool),
        "unit" => ReservedWord::Type(PrimitiveType::Unit),
        _ => return None,
    })
}
