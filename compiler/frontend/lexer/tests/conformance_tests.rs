use saenvar_lexer::{DiagnosticCode, Keyword, PrimitiveType, Source, TokenKind, tokenize};

fn run(input: Vec<u8>) -> (Source, saenvar_lexer::LexOutput) {
    let source = Source::from_bytes("conformance.saen", input).expect("input within source limit");
    let output = tokenize(&source);
    (source, output)
}

fn assert_tokens(
    source: &Source,
    output: &saenvar_lexer::LexOutput,
    expected: &[(TokenKind, usize, usize)],
) {
    let observed: Vec<_> = output
        .tokens
        .iter()
        .map(|token| (token.kind, token.span.start(), token.span.end()))
        .collect();
    assert_eq!(observed, expected);
    for token in &output.tokens {
        assert_eq!(token.span.source_id(), source.id());
        assert!(token.span.end() <= source.len());
    }
}

fn assert_complete(output: &saenvar_lexer::LexOutput) {
    assert_eq!(
        output.tokens.last().map(|token| token.kind),
        Some(TokenKind::Eof)
    );
    assert!(output.is_complete());
}

#[test]
fn core01_lex_001_ascii_identifier() {
    let (source, output) = run(b"fn _item9() -> unit { return; }".to_vec());
    assert_tokens(
        &source,
        &output,
        &[
            (TokenKind::Keyword(Keyword::Fn), 0, 2),
            (TokenKind::Identifier, 3, 9),
            (TokenKind::LParen, 9, 10),
            (TokenKind::RParen, 10, 11),
            (TokenKind::Arrow, 12, 14),
            (TokenKind::Type(PrimitiveType::Unit), 15, 19),
            (TokenKind::LBrace, 20, 21),
            (TokenKind::Keyword(Keyword::Return), 22, 28),
            (TokenKind::Semicolon, 28, 29),
            (TokenKind::RBrace, 30, 31),
            (TokenKind::Eof, 31, 31),
        ],
    );
    assert!(output.diagnostics.is_empty());
    assert_complete(&output);
}

#[test]
fn core01_lex_002_exact_keyword_case() {
    let (source, output) = run(b"fn Fn() -> unit { return; }".to_vec());
    assert_tokens(
        &source,
        &output,
        &[
            (TokenKind::Keyword(Keyword::Fn), 0, 2),
            (TokenKind::Identifier, 3, 5),
            (TokenKind::LParen, 5, 6),
            (TokenKind::RParen, 6, 7),
            (TokenKind::Arrow, 8, 10),
            (TokenKind::Type(PrimitiveType::Unit), 11, 15),
            (TokenKind::LBrace, 16, 17),
            (TokenKind::Keyword(Keyword::Return), 18, 24),
            (TokenKind::Semicolon, 24, 25),
            (TokenKind::RBrace, 26, 27),
            (TokenKind::Eof, 27, 27),
        ],
    );
    assert!(output.diagnostics.is_empty());
    assert_complete(&output);
}

#[test]
fn core01_lex_003_utf8_bom_and_invalid_encoding_variants() {
    let plain = b"fn main() -> unit { return; }".to_vec();
    let (plain_source, plain_output) = run(plain.clone());
    let plain_expected = [
        (TokenKind::Keyword(Keyword::Fn), 0, 2),
        (TokenKind::Identifier, 3, 7),
        (TokenKind::LParen, 7, 8),
        (TokenKind::RParen, 8, 9),
        (TokenKind::Arrow, 10, 12),
        (TokenKind::Type(PrimitiveType::Unit), 13, 17),
        (TokenKind::LBrace, 18, 19),
        (TokenKind::Keyword(Keyword::Return), 20, 26),
        (TokenKind::Semicolon, 26, 27),
        (TokenKind::RBrace, 28, 29),
        (TokenKind::Eof, 29, 29),
    ];
    assert_tokens(&plain_source, &plain_output, &plain_expected);
    assert!(plain_output.diagnostics.is_empty());

    let mut with_bom = vec![0xef, 0xbb, 0xbf];
    with_bom.extend_from_slice(&plain);
    let (bom_source, bom_output) = run(with_bom);
    let bom_expected = [
        (TokenKind::Keyword(Keyword::Fn), 3, 5),
        (TokenKind::Identifier, 6, 10),
        (TokenKind::LParen, 10, 11),
        (TokenKind::RParen, 11, 12),
        (TokenKind::Arrow, 13, 15),
        (TokenKind::Type(PrimitiveType::Unit), 16, 20),
        (TokenKind::LBrace, 21, 22),
        (TokenKind::Keyword(Keyword::Return), 23, 29),
        (TokenKind::Semicolon, 29, 30),
        (TokenKind::RBrace, 31, 32),
        (TokenKind::Eof, 32, 32),
    ];
    assert_tokens(&bom_source, &bom_output, &bom_expected);
    assert!(bom_output.diagnostics.is_empty());
    assert_ne!(plain_source.id(), bom_source.id());

    let mut invalid = plain;
    invalid.splice(3..3, [0xff]);
    let (invalid_source, invalid_output) = run(invalid);
    assert_tokens(
        &invalid_source,
        &invalid_output,
        &[(TokenKind::Eof, 30, 30)],
    );
    assert_eq!(invalid_output.diagnostics.len(), 1);
    assert_eq!(
        invalid_output.diagnostics[0].code,
        DiagnosticCode::InvalidSource
    );
    assert_eq!(
        (
            invalid_output.diagnostics[0].primary.start(),
            invalid_output.diagnostics[0].primary.end()
        ),
        (3, 4)
    );
    assert_complete(&invalid_output);
}

#[test]
fn core01_lex_004_lf_crlf_and_bare_cr_variants() {
    let (lf_source, lf_output) = run(b"fn main() -> unit {\nreturn;\n}".to_vec());
    let common = [
        (TokenKind::Keyword(Keyword::Fn), 0, 2),
        (TokenKind::Identifier, 3, 7),
        (TokenKind::LParen, 7, 8),
        (TokenKind::RParen, 8, 9),
        (TokenKind::Arrow, 10, 12),
        (TokenKind::Type(PrimitiveType::Unit), 13, 17),
        (TokenKind::LBrace, 18, 19),
    ];
    let lf_expected = [
        common[0],
        common[1],
        common[2],
        common[3],
        common[4],
        common[5],
        common[6],
        (TokenKind::Keyword(Keyword::Return), 20, 26),
        (TokenKind::Semicolon, 26, 27),
        (TokenKind::RBrace, 28, 29),
        (TokenKind::Eof, 29, 29),
    ];
    assert_tokens(&lf_source, &lf_output, &lf_expected);
    assert!(lf_output.diagnostics.is_empty());

    let (crlf_source, crlf_output) = run(b"fn main() -> unit {\r\nreturn;\r\n}".to_vec());
    let crlf_expected = [
        common[0],
        common[1],
        common[2],
        common[3],
        common[4],
        common[5],
        common[6],
        (TokenKind::Keyword(Keyword::Return), 21, 27),
        (TokenKind::Semicolon, 27, 28),
        (TokenKind::RBrace, 30, 31),
        (TokenKind::Eof, 31, 31),
    ];
    assert_tokens(&crlf_source, &crlf_output, &crlf_expected);
    assert!(crlf_output.diagnostics.is_empty());

    let (bare_source, bare_output) = run(b"fn main() -> unit {\rreturn;\r}".to_vec());
    let bare_expected = [
        common[0],
        common[1],
        common[2],
        common[3],
        common[4],
        common[5],
        common[6],
        (TokenKind::Keyword(Keyword::Return), 20, 26),
        (TokenKind::Semicolon, 26, 27),
        (TokenKind::RBrace, 28, 29),
        (TokenKind::Eof, 29, 29),
    ];
    assert_tokens(&bare_source, &bare_output, &bare_expected);
    assert_eq!(bare_output.diagnostics.len(), 2);
    assert_eq!(
        bare_output
            .diagnostics
            .iter()
            .map(|d| (d.code, d.primary.start(), d.primary.end()))
            .collect::<Vec<_>>(),
        [
            (DiagnosticCode::InvalidCarriageReturn, 19, 20),
            (DiagnosticCode::InvalidCarriageReturn, 27, 28)
        ]
    );
}

#[test]
fn core01_lex_005_non_nested_block_comment_closes_at_first_delimiter() {
    let (source, output) = run(b"fn main() -> unit { /* outer /* inner */ return; }".to_vec());
    assert_tokens(
        &source,
        &output,
        &[
            (TokenKind::Keyword(Keyword::Fn), 0, 2),
            (TokenKind::Identifier, 3, 7),
            (TokenKind::LParen, 7, 8),
            (TokenKind::RParen, 8, 9),
            (TokenKind::Arrow, 10, 12),
            (TokenKind::Type(PrimitiveType::Unit), 13, 17),
            (TokenKind::LBrace, 18, 19),
            (TokenKind::Keyword(Keyword::Return), 41, 47),
            (TokenKind::Semicolon, 47, 48),
            (TokenKind::RBrace, 49, 50),
            (TokenKind::Eof, 50, 50),
        ],
    );
    assert!(output.diagnostics.is_empty());
    assert_complete(&output);
}

#[test]
fn core01_lex_006_decimal_separator_and_value_spelling() {
    let (source, output) =
        run(b"const count: i32 = 1_000; fn main() -> i32 { return count; }".to_vec());
    assert_tokens(
        &source,
        &output,
        &[
            (TokenKind::Keyword(Keyword::Const), 0, 5),
            (TokenKind::Identifier, 6, 11),
            (TokenKind::Colon, 11, 12),
            (TokenKind::Type(PrimitiveType::I32), 13, 16),
            (TokenKind::Assign, 17, 18),
            (TokenKind::IntegerLiteral, 19, 24),
            (TokenKind::Semicolon, 24, 25),
            (TokenKind::Keyword(Keyword::Fn), 26, 28),
            (TokenKind::Identifier, 29, 33),
            (TokenKind::LParen, 33, 34),
            (TokenKind::RParen, 34, 35),
            (TokenKind::Arrow, 36, 38),
            (TokenKind::Type(PrimitiveType::I32), 39, 42),
            (TokenKind::LBrace, 43, 44),
            (TokenKind::Keyword(Keyword::Return), 45, 51),
            (TokenKind::Identifier, 52, 57),
            (TokenKind::Semicolon, 57, 58),
            (TokenKind::RBrace, 59, 60),
            (TokenKind::Eof, 60, 60),
        ],
    );
    assert_eq!(
        source
            .slice(output.tokens[5].span)
            .expect("literal spelling"),
        "1_000"
    );
    assert!(output.diagnostics.is_empty());
    assert_complete(&output);
}

#[test]
fn core01_lex_007_malformed_integer_separator() {
    let (source, output) = run(b"fn main() -> i32 { return 12__3; }".to_vec());
    assert_tokens(
        &source,
        &output,
        &[
            (TokenKind::Keyword(Keyword::Fn), 0, 2),
            (TokenKind::Identifier, 3, 7),
            (TokenKind::LParen, 7, 8),
            (TokenKind::RParen, 8, 9),
            (TokenKind::Arrow, 10, 12),
            (TokenKind::Type(PrimitiveType::I32), 13, 16),
            (TokenKind::LBrace, 17, 18),
            (TokenKind::Keyword(Keyword::Return), 19, 25),
            (TokenKind::Semicolon, 31, 32),
            (TokenKind::RBrace, 33, 34),
            (TokenKind::Eof, 34, 34),
        ],
    );
    assert_eq!(output.diagnostics.len(), 1);
    let diagnostic = &output.diagnostics[0];
    assert_eq!(diagnostic.code, DiagnosticCode::MalformedInteger);
    assert_eq!(
        (diagnostic.primary.start(), diagnostic.primary.end()),
        (26, 31)
    );
    assert_eq!(
        source
            .slice(diagnostic.primary)
            .expect("malformed spelling"),
        "12__3"
    );
}

#[test]
fn core01_lex_008_longest_operator_and_invalid_character_recovery() {
    let (source, output) = run(b"fn main() -> bool { return true && false; } @".to_vec());
    assert_tokens(
        &source,
        &output,
        &[
            (TokenKind::Keyword(Keyword::Fn), 0, 2),
            (TokenKind::Identifier, 3, 7),
            (TokenKind::LParen, 7, 8),
            (TokenKind::RParen, 8, 9),
            (TokenKind::Arrow, 10, 12),
            (TokenKind::Type(PrimitiveType::Bool), 13, 17),
            (TokenKind::LBrace, 18, 19),
            (TokenKind::Keyword(Keyword::Return), 20, 26),
            (TokenKind::BooleanLiteral(true), 27, 31),
            (TokenKind::AndAnd, 32, 34),
            (TokenKind::BooleanLiteral(false), 35, 40),
            (TokenKind::Semicolon, 40, 41),
            (TokenKind::RBrace, 42, 43),
            (TokenKind::Eof, 45, 45),
        ],
    );
    assert_eq!(output.diagnostics.len(), 1);
    let diagnostic = &output.diagnostics[0];
    assert_eq!(diagnostic.code, DiagnosticCode::InvalidSource);
    assert_eq!(
        (diagnostic.primary.start(), diagnostic.primary.end()),
        (44, 45)
    );
    assert_eq!(
        source.slice(diagnostic.primary).expect("invalid character"),
        "@"
    );
}
