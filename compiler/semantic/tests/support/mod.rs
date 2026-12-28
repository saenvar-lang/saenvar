#![allow(dead_code)]

use saenvar_lexer::{LexOutput, Source, tokenize};
use saenvar_parser::{ParseOutput, parse};
use saenvar_sema::{SemanticOutput, analyze};

pub struct Fixture {
    pub source: Source,
    pub lex: LexOutput,
    pub parsed: ParseOutput,
    pub semantic: SemanticOutput,
}

pub fn fixture(text: &str) -> Fixture {
    let source = Source::from_bytes("semantic-test", text.as_bytes().to_vec()).expect("source");
    let lex = tokenize(&source);
    let parsed = parse(&source, &lex.tokens);
    let semantic = analyze(&source, &lex, &parsed);
    Fixture {
        source,
        lex,
        parsed,
        semantic,
    }
}

pub fn span_text(source: &Source, span: saenvar_lexer::Span) -> &str {
    source.slice(span).expect("valid source span")
}
