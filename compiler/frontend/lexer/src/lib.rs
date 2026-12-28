#![forbid(unsafe_code)]

//! Saenvar Core 0.1 source model and official lexical subset.

pub mod diagnostic;
pub mod keywords;
pub mod lexer;
pub mod line_map;
pub mod source;
pub mod span;
pub mod token;

pub use diagnostic::{Diagnostic, DiagnosticCode, SecondaryLocation, Severity};
pub use lexer::{LexFailure, LexOutput, Lexer, MAX_DIAGNOSTICS, MAX_TOKENS, tokenize};
pub use line_map::{LineMap, LineMapError, MAX_COLUMN_CHECKPOINTS, MAX_LINE_COUNT, SourceLocation};
pub use source::{MAX_SOURCE_BYTES, Source, SourceError, SourceId, Utf8Issue};
pub use span::{Span, SpanError};
pub use token::{Keyword, PrimitiveType, Token, TokenKind};
