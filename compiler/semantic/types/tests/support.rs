#![allow(dead_code)]

use saenvar_lexer::{Source, tokenize};
use saenvar_parser::parse;
use saenvar_sema::{SemanticOutput, analyze};
use saenvar_types::{PointerWidth, TargetProperties, TypeCheckOutput, check_types};

pub struct Fixture {
    pub source: Source,
    pub lexical: saenvar_lexer::LexOutput,
    pub parsed: saenvar_parser::ParseOutput,
    pub semantic: SemanticOutput,
    pub typed: TypeCheckOutput,
}

pub fn fixture(text: &str) -> Fixture {
    fixture_with_target(text, TargetProperties::new(PointerWidth::Bits64))
}

pub fn fixture_with_target(text: &str, target: TargetProperties) -> Fixture {
    let source = Source::from_bytes("types-test", text.as_bytes().to_vec()).expect("source bytes");
    let lexical = tokenize(&source);
    let parsed = parse(&source, &lexical.tokens);
    let semantic = analyze(&source, &lexical, &parsed);
    let typed = check_types(&source, &lexical, &parsed, &semantic, target);
    Fixture {
        source,
        lexical,
        parsed,
        semantic,
        typed,
    }
}

pub fn codes(fixture: &Fixture) -> Vec<&'static str> {
    fixture
        .typed
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}
