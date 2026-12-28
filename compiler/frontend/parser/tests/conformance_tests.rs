use saenvar_lexer::{DiagnosticCode, Source, tokenize};
use saenvar_parser::parse;

fn run(input: &str) -> (bool, Vec<(String, usize, usize)>) {
    let source = Source::from_bytes("conformance", input.as_bytes().to_vec()).expect("source");
    let lexed = tokenize(&source);
    assert!(lexed.diagnostics.is_empty(), "conformance input must lex");
    let output = parse(&source, &lexed.tokens);
    assert!(
        output.failure.is_none(),
        "fatal parser failure: {:?}",
        output.failure
    );
    let diagnostics = output
        .diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.code.as_str().to_owned(),
                diagnostic.primary.start(),
                diagnostic.primary.end(),
            )
        })
        .collect();
    (!output.has_errors(), diagnostics)
}

#[test]
fn core01_syn_001_rejects_constant_after_function() {
    let input = "fn main() -> unit { return; } const later: i32 = 1;";
    let (accepted, diagnostics) = run(input);
    let start = input.find("const later").expect("const offset");
    assert!(!accepted);
    assert_eq!(
        diagnostics,
        vec![("SAEN-PAR-002".to_owned(), start, start + 5)]
    );
}

#[test]
fn core01_syn_002_accepts_typed_function_signature() {
    let (accepted, diagnostics) = run("fn main() -> i32 { return 0; }");
    assert!(accepted);
    assert!(diagnostics.is_empty());
}

#[test]
fn core01_syn_003_requires_return_terminator() {
    let input = "fn main() -> i32 { return 0 }";
    let (accepted, diagnostics) = run(input);
    let close = input.find('}').expect("brace offset");
    assert!(!accepted);
    assert_eq!(diagnostics, vec![("SAEN-PAR-001".to_owned(), close, close)]);
}

#[test]
fn core01_syn_004_requires_brace_delimited_function_body() {
    let input = "fn main() -> unit return;";
    let (accepted, diagnostics) = run(input);
    let start = input.find("return").expect("return offset");
    assert!(!accepted);
    assert_eq!(
        diagnostics,
        vec![("SAEN-PAR-002".to_owned(), start, start + 6)]
    );
}

#[test]
fn core01_syn_005_requires_local_initializer() {
    let input = "fn main() -> unit { let x: i32; return; }";
    let (accepted, diagnostics) = run(input);
    let semicolon = input.find(';').expect("semicolon offset");
    assert!(!accepted);
    assert_eq!(
        diagnostics,
        vec![("SAEN-PAR-001".to_owned(), semicolon, semicolon)]
    );
}

#[test]
fn core01_syn_006_accepts_conditional_and_loop_blocks() {
    let input = "fn main() -> unit { if true {} else {} while false {} return; }";
    let (accepted, diagnostics) = run(input);
    assert!(accepted);
    assert!(diagnostics.is_empty());
}

#[test]
fn core01_syn_007_requires_break_terminator() {
    let input = "fn main() -> unit { break }";
    let (accepted, diagnostics) = run(input);
    let close = input.find('}').expect("brace offset");
    assert!(!accepted);
    assert_eq!(diagnostics, vec![("SAEN-PAR-001".to_owned(), close, close)]);
}

#[test]
fn core01_syn_008_rejects_chained_relational_operators() {
    let input = "fn main() -> bool { return 1 < 2 < 3; }";
    let (accepted, diagnostics) = run(input);
    let second = input.rfind('<').expect("second comparison offset");
    assert!(!accepted);
    assert_eq!(
        diagnostics,
        vec![("SAEN-PAR-002".to_owned(), second, second + 1)]
    );
}

#[test]
fn parser_codes_keep_their_existing_stable_identifiers() {
    assert_eq!(
        DiagnosticCode::ExpectedParserConstruct.as_str(),
        "SAEN-PAR-001"
    );
    assert_eq!(
        DiagnosticCode::UnexpectedParserSequence.as_str(),
        "SAEN-PAR-002"
    );
}
