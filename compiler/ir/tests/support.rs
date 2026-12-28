#![allow(dead_code)]

use saenvar_lexer::{Source, tokenize};
use saenvar_parser::parse;
use saenvar_sema::{SemanticOutput, analyze};
use saenvar_types::{PointerWidth, TargetProperties, TypeCheckOutput, check_types};

pub struct Fixture {
    pub source: Source,
    pub lex: saenvar_lexer::LexOutput,
    pub parse: saenvar_parser::ParseOutput,
    pub semantic: SemanticOutput,
    pub typed: TypeCheckOutput,
}

pub fn fixture(text: &str) -> Fixture {
    fixture_with_target(text, TargetProperties::new(PointerWidth::Bits64))
}

pub fn fixture_with_target(text: &str, target: TargetProperties) -> Fixture {
    let source =
        Source::from_bytes("ir-test", text.as_bytes().to_vec()).expect("valid test source");
    let lex = tokenize(&source);
    let parse = parse(&source, &lex.tokens);
    let semantic = analyze(&source, &lex, &parse);
    let typed = check_types(&source, &lex, &parse, &semantic, target);
    Fixture {
        source,
        lex,
        parse,
        semantic,
        typed,
    }
}
