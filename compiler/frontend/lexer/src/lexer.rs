use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::keywords;
use crate::source::{Source, Utf8Issue};
use crate::span::{Span, SpanError};
use crate::token::{Token, TokenKind};

/// Maximum emitted tokens, including EOF.
pub const MAX_TOKENS: usize = 1_000_000;
/// Maximum recoverable diagnostics for a single source.
pub const MAX_DIAGNOSTICS: usize = 10_000;

/// Fatal API/resource condition. It does not invent a diagnostic identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LexFailure {
    /// Token output reached the configured ceiling before EOF could be emitted.
    TokenLimit { limit: usize },
    /// Recoverable diagnostics reached the configured ceiling.
    DiagnosticLimit { limit: usize },
    /// A checked output allocation failed.
    Allocation,
    /// An internal byte-range invariant failed while creating a span.
    InternalSpan(SpanError),
}

/// Tokens and diagnostics from one lexical pass.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LexOutput {
    /// Tokens in source order. Complete outputs end with one EOF token.
    pub tokens: Vec<Token>,
    /// Recoverable lexical diagnostics in source order.
    pub diagnostics: Vec<Diagnostic>,
    /// Set when tokenization could not finish because of a resource or invariant failure.
    pub failure: Option<LexFailure>,
}

impl LexOutput {
    /// True if a source diagnostic or fatal API failure exists.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.failure.is_some() || !self.diagnostics.is_empty()
    }

    /// True if the scanner reached EOF and emitted its marker.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.failure.is_none()
            && self
                .tokens
                .last()
                .is_some_and(|token| token.kind == TokenKind::Eof)
    }
}

/// Deterministic scanner over one validated source buffer.
pub struct Lexer<'a> {
    source: &'a Source,
    text: &'a str,
    bytes: &'a [u8],
    cursor: usize,
    output: LexOutput,
}

impl<'a> Lexer<'a> {
    /// Creates a scanner for a source whose bytes have already validated as UTF-8.
    pub fn new(source: &'a Source) -> Result<Self, Utf8Issue> {
        let text = source.text()?;
        Ok(Self {
            source,
            text,
            bytes: source.bytes(),
            cursor: usize::from(text.starts_with('\u{feff}') && text.len() >= 3) * 3,
            output: LexOutput::default(),
        })
    }

    /// Scans through EOF, recovering after supported lexical errors.
    #[must_use]
    pub fn scan(mut self) -> LexOutput {
        while self.cursor < self.bytes.len() && self.output.failure.is_none() {
            let start = self.cursor;
            match self.bytes[self.cursor] {
                b' ' | b'\t' | b'\n' => self.cursor += 1,
                b'\r' => self.scan_carriage_return(),
                b'/' if self.peek(1) == Some(b'/') => self.scan_line_comment(),
                b'/' if self.peek(1) == Some(b'*') => self.scan_block_comment(),
                b'/' => self.emit_one(TokenKind::Slash),
                b'a'..=b'z' | b'A'..=b'Z' | b'_' => self.scan_identifier(),
                b'0'..=b'9' => self.scan_integer(),
                b'(' => self.emit_one(TokenKind::LParen),
                b')' => self.emit_one(TokenKind::RParen),
                b'{' => self.emit_one(TokenKind::LBrace),
                b'}' => self.emit_one(TokenKind::RBrace),
                b':' => self.emit_one(TokenKind::Colon),
                b';' => self.emit_one(TokenKind::Semicolon),
                b',' => self.emit_one(TokenKind::Comma),
                b'+' => self.emit_one(TokenKind::Plus),
                b'-' if self.peek(1) == Some(b'>') => self.emit_pair(TokenKind::Arrow),
                b'-' => self.emit_one(TokenKind::Minus),
                b'*' => self.emit_one(TokenKind::Star),
                b'%' => self.emit_one(TokenKind::Percent),
                b'=' if self.peek(1) == Some(b'=') => self.emit_pair(TokenKind::EqualEqual),
                b'=' => self.emit_one(TokenKind::Assign),
                b'!' if self.peek(1) == Some(b'=') => self.emit_pair(TokenKind::BangEqual),
                b'!' => self.emit_one(TokenKind::Bang),
                b'<' if self.peek(1) == Some(b'=') => self.emit_pair(TokenKind::LessEqual),
                b'<' => self.emit_one(TokenKind::Less),
                b'>' if self.peek(1) == Some(b'=') => self.emit_pair(TokenKind::GreaterEqual),
                b'>' => self.emit_one(TokenKind::Greater),
                b'&' if self.peek(1) == Some(b'&') => self.emit_pair(TokenKind::AndAnd),
                b'|' if self.peek(1) == Some(b'|') => self.emit_pair(TokenKind::OrOr),
                _ => self.scan_invalid_character(start),
            }
        }

        if self.output.failure.is_none() {
            let eof = self.source.eof_span();
            self.push_token(Token::new(TokenKind::Eof, eof));
        }
        self.output
    }

    fn scan_carriage_return(&mut self) {
        let start = self.cursor;
        if self.peek(1) == Some(b'\n') {
            self.cursor += 2;
        } else {
            self.cursor += 1;
            self.add_diagnostic(
                DiagnosticCode::InvalidCarriageReturn,
                "bare carriage return is not a valid line ending",
                start,
                self.cursor,
                "SR-LEX-002",
            );
        }
    }

    fn scan_line_comment(&mut self) {
        self.cursor += 2;
        while self.cursor < self.bytes.len() && self.output.failure.is_none() {
            match self.bytes[self.cursor] {
                b'\n' => return,
                b'\r' if self.peek(1) == Some(b'\n') => return,
                b'\r' => {
                    let start = self.cursor;
                    self.cursor += 1;
                    self.add_diagnostic(
                        DiagnosticCode::InvalidCarriageReturn,
                        "bare carriage return is not a valid line ending",
                        start,
                        self.cursor,
                        "SR-LEX-002",
                    );
                }
                _ => self.advance_scalar(),
            }
        }
    }

    fn scan_block_comment(&mut self) {
        let start = self.cursor;
        self.cursor += 2;
        while self.cursor < self.bytes.len() && self.output.failure.is_none() {
            if self.bytes[self.cursor] == b'*' && self.peek(1) == Some(b'/') {
                self.cursor += 2;
                return;
            }
            if self.bytes[self.cursor] == b'\r' {
                if self.peek(1) == Some(b'\n') {
                    self.cursor += 2;
                } else {
                    let bad_cr = self.cursor;
                    self.cursor += 1;
                    self.add_diagnostic(
                        DiagnosticCode::InvalidCarriageReturn,
                        "bare carriage return is not a valid line ending",
                        bad_cr,
                        self.cursor,
                        "SR-LEX-002",
                    );
                }
            } else {
                self.advance_scalar();
            }
        }
        if self.output.failure.is_none() {
            self.add_diagnostic(
                DiagnosticCode::UnterminatedBlockComment,
                "block comment is not terminated before end of file",
                start,
                self.bytes.len(),
                "SR-LEX-005",
            );
        }
    }

    fn scan_identifier(&mut self) {
        let start = self.cursor;
        self.cursor += 1;
        while self.cursor < self.bytes.len() && is_identifier_continue(self.bytes[self.cursor]) {
            self.cursor += 1;
        }
        let spelling = match self.text.get(start..self.cursor) {
            Some(spelling) => spelling,
            None => {
                self.output.failure = Some(LexFailure::InternalSpan(SpanError::OutOfBounds {
                    offset: self.cursor,
                    source_len: self.bytes.len(),
                }));
                return;
            }
        };
        let kind = keywords::lookup(spelling)
            .map(Into::into)
            .unwrap_or(TokenKind::Identifier);
        self.emit_range(kind, start, self.cursor);
    }

    fn scan_integer(&mut self) {
        let start = self.cursor;
        while self.cursor < self.bytes.len()
            && (self.bytes[self.cursor].is_ascii_digit() || self.bytes[self.cursor] == b'_')
        {
            self.cursor += 1;
        }
        // A suffix or base marker adjacent to digits is part of one malformed number.
        while self.cursor < self.bytes.len() && is_identifier_continue(self.bytes[self.cursor]) {
            self.cursor += 1;
        }
        let valid = self
            .text
            .get(start..self.cursor)
            .is_some_and(is_valid_integer_spelling);
        if valid {
            self.emit_range(TokenKind::IntegerLiteral, start, self.cursor);
        } else {
            self.add_diagnostic(
                DiagnosticCode::MalformedInteger,
                "malformed decimal integer literal",
                start,
                self.cursor,
                "SR-LEX-006",
            );
        }
    }

    fn scan_invalid_character(&mut self, start: usize) {
        let length = self
            .text
            .get(start..)
            .and_then(|suffix| suffix.chars().next())
            .map_or(1, char::len_utf8);
        self.cursor = self.cursor.saturating_add(length).min(self.bytes.len());
        self.add_diagnostic(
            DiagnosticCode::InvalidSource,
            "character is not part of the Saenvar Core 0.1 lexical subset",
            start,
            self.cursor,
            "SR-LEX-008",
        );
    }

    fn advance_scalar(&mut self) {
        let length = self
            .text
            .get(self.cursor..)
            .and_then(|suffix| suffix.chars().next())
            .map_or(1, char::len_utf8);
        self.cursor = self.cursor.saturating_add(length).min(self.bytes.len());
    }

    fn emit_one(&mut self, kind: TokenKind) {
        let start = self.cursor;
        self.cursor += 1;
        self.emit_range(kind, start, self.cursor);
    }

    fn emit_pair(&mut self, kind: TokenKind) {
        let start = self.cursor;
        self.cursor += 2;
        self.emit_range(kind, start, self.cursor);
    }

    fn emit_range(&mut self, kind: TokenKind, start: usize, end: usize) {
        match Span::new(self.source.id(), start, end, self.source.len()) {
            Ok(span) => self.push_token(Token::new(kind, span)),
            Err(error) => self.output.failure = Some(LexFailure::InternalSpan(error)),
        }
    }

    fn add_diagnostic(
        &mut self,
        code: DiagnosticCode,
        message: &'static str,
        start: usize,
        end: usize,
        rule_id: &'static str,
    ) {
        if self.output.diagnostics.len() >= MAX_DIAGNOSTICS {
            self.output.failure = Some(LexFailure::DiagnosticLimit {
                limit: MAX_DIAGNOSTICS,
            });
            return;
        }
        let span = match Span::new(self.source.id(), start, end, self.source.len()) {
            Ok(span) => span,
            Err(error) => {
                self.output.failure = Some(LexFailure::InternalSpan(error));
                return;
            }
        };
        if self.output.diagnostics.try_reserve(1).is_err() {
            self.output.failure = Some(LexFailure::Allocation);
            return;
        }
        self.output
            .diagnostics
            .push(Diagnostic::error(code, message, span, rule_id));
    }

    fn push_token(&mut self, token: Token) {
        if self.output.tokens.len() >= MAX_TOKENS {
            self.output.failure = Some(LexFailure::TokenLimit { limit: MAX_TOKENS });
            return;
        }
        if self.output.tokens.try_reserve(1).is_err() {
            self.output.failure = Some(LexFailure::Allocation);
            return;
        }
        self.output.tokens.push(token);
    }

    fn peek(&self, distance: usize) -> Option<u8> {
        self.cursor
            .checked_add(distance)
            .and_then(|offset| self.bytes.get(offset))
            .copied()
    }
}

/// Tokenizes a source, returning source diagnostics and fatal resource state separately.
#[must_use]
pub fn tokenize(source: &Source) -> LexOutput {
    match Lexer::new(source) {
        Ok(lexer) => lexer.scan(),
        Err(issue) => tokenize_invalid_utf8(source, issue),
    }
}

fn tokenize_invalid_utf8(source: &Source, issue: Utf8Issue) -> LexOutput {
    let mut output = LexOutput::default();
    let end = issue.valid_up_to.saturating_add(1).min(source.len());
    let span = match Span::new(source.id(), issue.valid_up_to, end, source.len()) {
        Ok(span) => span,
        Err(error) => {
            output.failure = Some(LexFailure::InternalSpan(error));
            return output;
        }
    };
    if output.diagnostics.try_reserve(1).is_err() {
        output.failure = Some(LexFailure::Allocation);
        return output;
    }
    output.diagnostics.push(Diagnostic::error(
        DiagnosticCode::InvalidSource,
        "source is not valid UTF-8",
        span,
        "SR-LEX-001",
    ));
    let eof = source.eof_span();
    if output.tokens.try_reserve(1).is_err() {
        output.failure = Some(LexFailure::Allocation);
        return output;
    }
    output.tokens.push(Token::new(TokenKind::Eof, eof));
    output
}

fn is_identifier_continue(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn is_valid_integer_spelling(spelling: &str) -> bool {
    if spelling == "0" {
        return true;
    }
    let bytes = spelling.as_bytes();
    if !bytes
        .first()
        .is_some_and(|first| (b'1'..=b'9').contains(first))
    {
        return false;
    }
    let mut index = 1;
    while index < bytes.len() {
        match bytes[index] {
            b'0'..=b'9' => index += 1,
            b'_' if bytes.get(index + 1).is_some_and(u8::is_ascii_digit) => index += 2,
            _ => return false,
        }
    }
    true
}

#[cfg(test)]
mod unit_tests {
    use super::{is_identifier_continue, is_valid_integer_spelling};

    #[test]
    fn decimal_spelling_validator_accepts_only_the_approved_forms() {
        for valid in ["0", "7", "42", "1_000", "999999999999999999999999999999"] {
            assert!(is_valid_integer_spelling(valid), "{valid}");
        }
        for invalid in ["", "00", "01", "0_1", "1__0", "1_", "1name", "0xff"] {
            assert!(!is_valid_integer_spelling(invalid), "{invalid}");
        }
    }

    #[test]
    fn identifier_continuation_is_ascii_letter_digit_or_underscore() {
        for accepted in *b"aZ09_" {
            assert!(is_identifier_continue(accepted));
        }
        for rejected in [b' ', b'-', b'.', 0xc3, 0xa9] {
            assert!(!is_identifier_continue(rejected));
        }
    }
}
