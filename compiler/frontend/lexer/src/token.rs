use crate::keywords::ReservedWord;
use crate::span::Span;

/// Reserved declaration/control-flow words.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Keyword {
    Fn,
    Const,
    Let,
    Var,
    Return,
    If,
    Else,
    While,
    Break,
    Continue,
}

/// Core 0.1 fundamental type tokens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrimitiveType {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    Isize,
    Usize,
    Bool,
    Unit,
}

/// Structured lexical category. Identifier and integer spelling stay in source bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TokenKind {
    Identifier,
    IntegerLiteral,
    BooleanLiteral(bool),
    Keyword(Keyword),
    Type(PrimitiveType),
    LParen,
    RParen,
    LBrace,
    RBrace,
    Colon,
    Semicolon,
    Comma,
    Arrow,
    Assign,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    EqualEqual,
    Bang,
    BangEqual,
    AndAnd,
    OrOr,
    Eof,
}

/// Token kind and source byte range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Token {
    /// Token category.
    pub kind: TokenKind,
    /// Half-open source byte range.
    pub span: Span,
}

impl Token {
    /// Builds a token from its category and checked span.
    #[must_use]
    pub const fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}

impl From<ReservedWord> for TokenKind {
    fn from(word: ReservedWord) -> Self {
        match word {
            ReservedWord::Keyword(keyword) => Self::Keyword(keyword),
            ReservedWord::Boolean(value) => Self::BooleanLiteral(value),
            ReservedWord::Type(ty) => Self::Type(ty),
        }
    }
}
