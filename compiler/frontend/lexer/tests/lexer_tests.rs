use saenvar_lexer::{DiagnosticCode, Keyword, PrimitiveType, Source, TokenKind, tokenize};

fn lex(text: &str) -> (Source, saenvar_lexer::LexOutput) {
    let source = Source::from_bytes("test.saen", text.as_bytes().to_vec()).expect("source loads");
    let output = tokenize(&source);
    (source, output)
}

#[test]
fn identifiers_keywords_and_types_use_exact_ascii_spellings() {
    let (_source, output) = lex("fn Fn main _item9 let var const return bool unit i8");
    let kinds: Vec<_> = output.tokens.iter().map(|token| token.kind).collect();
    assert_eq!(
        kinds,
        [
            TokenKind::Keyword(Keyword::Fn),
            TokenKind::Identifier,
            TokenKind::Identifier,
            TokenKind::Identifier,
            TokenKind::Keyword(Keyword::Let),
            TokenKind::Keyword(Keyword::Var),
            TokenKind::Keyword(Keyword::Const),
            TokenKind::Keyword(Keyword::Return),
            TokenKind::Type(PrimitiveType::Bool),
            TokenKind::Type(PrimitiveType::Unit),
            TokenKind::Type(PrimitiveType::I8),
            TokenKind::Eof,
        ]
    );
}

#[test]
fn booleans_and_all_approved_reserved_words_are_classified() {
    let (_source, output) = lex(
        "fn const let var return if else while break continue true false i8 i16 i32 i64 u8 u16 u32 u64 isize usize bool unit",
    );
    assert_eq!(output.diagnostics.len(), 0);
    assert_eq!(output.tokens.len(), 25);
    assert_eq!(output.tokens[10].kind, TokenKind::BooleanLiteral(true));
    assert_eq!(output.tokens[11].kind, TokenKind::BooleanLiteral(false));
    assert_eq!(output.tokens[24].kind, TokenKind::Eof);
}

#[test]
fn comments_and_whitespace_preserve_following_offsets_and_do_not_join_tokens() {
    let (source, output) = lex("na/* café /* first closer */me // tail\r\nnext");
    assert_eq!(output.diagnostics.len(), 0);
    assert_eq!(output.tokens[0].kind, TokenKind::Identifier);
    assert_eq!(source.slice(output.tokens[0].span).expect("slice"), "na");
    assert_eq!(output.tokens[1].kind, TokenKind::Identifier);
    assert_eq!(source.slice(output.tokens[1].span).expect("slice"), "me");
    assert_eq!(source.slice(output.tokens[2].span).expect("slice"), "next");
}

#[test]
fn line_and_closed_block_comments_may_end_at_eof() {
    for (text, token_end) in [("x // final", 10), ("x/* done */", 11)] {
        let (source, output) = lex(text);
        assert!(output.diagnostics.is_empty());
        assert_eq!(output.tokens.len(), 2);
        assert_eq!(output.tokens[0].kind, TokenKind::Identifier);
        assert_eq!(
            source.slice(output.tokens[0].span).expect("identifier"),
            "x"
        );
        assert_eq!(output.tokens[1].kind, TokenKind::Eof);
        assert_eq!(output.tokens[1].span.start(), token_end);
        assert!(output.is_complete());
    }
}

#[test]
fn integer_forms_are_checked_without_machine_integer_conversion() {
    let (source, output) = lex("0 42 1_000 999999999999999999999999999999999999999");
    assert_eq!(output.diagnostics.len(), 0);
    for token in &output.tokens[..4] {
        assert_eq!(token.kind, TokenKind::IntegerLiteral);
        assert!(
            !source
                .slice(token.span)
                .expect("integer spelling")
                .is_empty()
        );
    }
    assert_eq!(output.tokens[4].kind, TokenKind::Eof);

    for malformed in ["12__3", "01", "0_1", "12_", "12name", "0xff"] {
        let (_source, malformed_output) = lex(malformed);
        assert_eq!(malformed_output.diagnostics.len(), 1, "{malformed}");
        assert_eq!(
            malformed_output.diagnostics[0].code,
            DiagnosticCode::MalformedInteger,
            "{malformed}"
        );
        assert_eq!(malformed_output.tokens.len(), 1, "{malformed}");
        assert_eq!(malformed_output.tokens[0].kind, TokenKind::Eof);
    }
}

#[test]
fn signed_numbers_emit_a_separate_minus_token() {
    let (_source, output) = lex("-42");
    assert_eq!(
        output
            .tokens
            .iter()
            .map(|token| token.kind)
            .collect::<Vec<_>>(),
        [TokenKind::Minus, TokenKind::IntegerLiteral, TokenKind::Eof]
    );
}

#[test]
fn operators_use_longest_match_and_invalid_characters_recover() {
    let (source, output) = lex("= == ! != < <= > >= && || -> & | @ x");
    assert_eq!(
        output
            .tokens
            .iter()
            .map(|token| token.kind)
            .collect::<Vec<_>>(),
        [
            TokenKind::Assign,
            TokenKind::EqualEqual,
            TokenKind::Bang,
            TokenKind::BangEqual,
            TokenKind::Less,
            TokenKind::LessEqual,
            TokenKind::Greater,
            TokenKind::GreaterEqual,
            TokenKind::AndAnd,
            TokenKind::OrOr,
            TokenKind::Arrow,
            TokenKind::Identifier,
            TokenKind::Eof,
        ]
    );
    assert_eq!(output.diagnostics.len(), 3);
    assert!(output.diagnostics.iter().all(|diagnostic| {
        diagnostic.code == DiagnosticCode::InvalidSource && diagnostic.rule_id == "SR-LEX-008"
    }));
    assert_eq!(
        source
            .slice(output.tokens[11].span)
            .expect("recovered token"),
        "x"
    );
}

#[test]
fn bare_cr_is_rejected_even_inside_comments_and_scanning_continues() {
    let (source, output) = lex("a\rb // c\rd\n/* e\rf */ x");
    assert_eq!(output.diagnostics.len(), 3);
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code == DiagnosticCode::InvalidCarriageReturn)
    );
    assert_eq!(source.slice(output.tokens[0].span).expect("token"), "a");
    assert_eq!(source.slice(output.tokens[1].span).expect("token"), "b");
    assert_eq!(source.slice(output.tokens[2].span).expect("token"), "x");
    assert!(output.is_complete());
}

#[test]
fn unterminated_comment_is_one_diagnostic_spanning_to_eof() {
    let (source, output) = lex("/* open\nbody");
    let diagnostic = output.diagnostics.first().expect("diagnostic");
    assert_eq!(diagnostic.code, DiagnosticCode::UnterminatedBlockComment);
    assert_eq!(
        (diagnostic.primary.start(), diagnostic.primary.end()),
        (0, source.len())
    );
    assert_eq!(output.tokens.last().expect("EOF").kind, TokenKind::Eof);
}

#[test]
fn empty_source_has_only_zero_width_eof() {
    let (_source, output) = lex("");
    assert!(output.diagnostics.is_empty());
    assert_eq!(output.tokens.len(), 1);
    assert_eq!(output.tokens[0].kind, TokenKind::Eof);
    assert!(output.tokens[0].span.is_empty());
}

#[test]
fn invalid_utf8_stops_lexing_and_reports_first_bad_byte() {
    let source = Source::from_bytes("invalid", vec![b'a', 0xff, b'x']).expect("source retained");
    let output = tokenize(&source);
    assert_eq!(output.diagnostics.len(), 1);
    assert_eq!(output.diagnostics[0].code, DiagnosticCode::InvalidSource);
    assert_eq!(
        (
            output.diagnostics[0].primary.start(),
            output.diagnostics[0].primary.end()
        ),
        (1, 2)
    );
    assert_eq!(
        output
            .tokens
            .iter()
            .map(|token| token.kind)
            .collect::<Vec<_>>(),
        [TokenKind::Eof]
    );
}
