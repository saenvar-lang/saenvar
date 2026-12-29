use saenvar_lexer::{Severity, Source, tokenize};
use saenvar_parser::parse;

fn assert_rejected_type_form(input: &str, unexpected_text: &str) {
    let source = Source::from_bytes("safety-conformance", input.as_bytes().to_vec())
        .expect("valid UTF-8 source");
    let lexed = tokenize(&source);
    assert!(
        lexed.diagnostics.is_empty(),
        "fixture must reach the parser: {:?}",
        lexed.diagnostics
    );

    let parsed = parse(&source, &lexed.tokens);
    assert!(
        parsed.failure.is_none(),
        "unexpected fatal failure: {:?}",
        parsed.failure
    );
    assert!(parsed.has_errors(), "unsupported type form was accepted");
    let observed: Vec<_> = parsed
        .diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.code.as_str(),
                diagnostic.primary.start(),
                diagnostic.primary.end(),
                source
                    .slice(diagnostic.primary)
                    .expect("diagnostic span belongs to source")
                    .to_owned(),
            )
        })
        .collect();
    assert!(
        observed.iter().any(|(code, _, _, text)| {
            *code == "SAEN-PAR-002" && text.contains(unexpected_text)
        }),
        "expected SAEN-PAR-002 over {unexpected_text:?}: {observed:?}"
    );
}

#[test]
fn core01_safe_001_rejects_pointer_type_annotation() {
    let input = "fn main() -> unit { let p: pointer = 0; return; }";
    let source = Source::from_bytes("CORE01-SAFE-001", input.as_bytes().to_vec())
        .expect("valid UTF-8 source");
    let lexed = tokenize(&source);
    assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);

    let parsed = parse(&source, &lexed.tokens);
    assert!(parsed.failure.is_none(), "{:?}", parsed.failure);
    assert!(parsed.has_errors(), "unsupported pointer type was accepted");

    let mut observed: Vec<_> = parsed
        .diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.code.as_str(),
                diagnostic.severity,
                diagnostic.primary.start(),
                diagnostic.primary.end(),
                diagnostic.rule_id,
                diagnostic.message.as_str(),
            )
        })
        .collect();
    observed.sort_by_key(|(code, _, start, end, _, _)| (*start, *end, *code));

    assert_eq!(
        observed,
        vec![
            (
                "SAEN-PAR-001",
                Severity::Error,
                27,
                27,
                "SR-SYN-005",
                "expected token or syntax construct",
            ),
            (
                "SAEN-PAR-002",
                Severity::Error,
                27,
                34,
                "SR-SYN-005",
                "token sequence does not match the approved syntax grammar",
            ),
            (
                "SAEN-PAR-001",
                Severity::Error,
                35,
                35,
                "SR-SYN-003",
                "expected token or syntax construct",
            ),
        ],
        "the fixture requires PAR-002; the two PAR-001 entries are the parser's documented recovery consequences, and no other diagnostic is expected"
    );
}

#[test]
fn core01_safe_002_rejects_reference_parameter_type() {
    assert_rejected_type_form("fn use(x: ref<i32>) -> unit { return; }", "ref");
}

#[test]
fn scalar_type_annotations_and_parameters_remain_valid() {
    let input = "fn use(x: i32) -> i32 { return x; }";
    let source = Source::from_bytes("safety-positive-regression", input.as_bytes().to_vec())
        .expect("valid UTF-8 source");
    let lexed = tokenize(&source);
    assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);

    let parsed = parse(&source, &lexed.tokens);
    assert!(parsed.failure.is_none(), "{:?}", parsed.failure);
    assert!(
        !parsed.has_errors(),
        "ordinary scalar parameter was rejected: {:?}",
        parsed.diagnostics
    );
}
