mod support;

use saenvar_lexer::Source;
use saenvar_parser::parse;
use saenvar_sema::analyze;
use saenvar_types::{
    PointerWidth, TargetProperties, TypeCheckFailure, TypeCheckStatus, check_types,
};

#[test]
fn flat_long_expression_is_checked_iteratively() {
    let terms = std::iter::repeat_n("1", 20_000)
        .collect::<Vec<_>>()
        .join(" + ");
    let input = format!("fn main() -> i32 {{ return {terms}; }}");
    let result = support::fixture(&input);
    assert_eq!(
        result.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        result.typed.failure
    );
}

#[test]
fn invalid_source_and_corrupt_semantic_records_are_blocked() {
    let source = Source::from_bytes("bad-utf8", vec![0xff]).expect("bounded bytes");
    let lexical = saenvar_lexer::tokenize(&source);
    let parsed = parse(&source, &lexical.tokens);
    let semantic = analyze(&source, &lexical, &parsed);
    let typed = check_types(
        &source,
        &lexical,
        &parsed,
        &semantic,
        TargetProperties::new(PointerWidth::Bits64),
    );
    assert_eq!(typed.failure, Some(TypeCheckFailure::InvalidSource));

    let mut good = support::fixture("fn main() -> unit { return; }");
    good.semantic.symbols.clear();
    let typed = check_types(
        &good.source,
        &good.lexical,
        &good.parsed,
        &good.semantic,
        TargetProperties::default(),
    );
    assert_eq!(typed.failure, Some(TypeCheckFailure::InvalidSemanticOutput));
}

#[test]
fn very_long_decimal_literal_is_rejected_without_panicking() {
    let digits = "9".repeat(10_000);
    let input = format!("fn main() -> unit {{ let x = {digits}; return; }}");
    let result = support::fixture(&input);
    assert!(
        result
            .typed
            .diagnostics
            .iter()
            .any(|d| d.code.as_str() == "SAEN-TYP-003")
    );
}
