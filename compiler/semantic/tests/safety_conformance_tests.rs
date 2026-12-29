use saenvar_lexer::{Severity, Source, tokenize};
use saenvar_parser::parse;
use saenvar_sema::analyze;

fn run(
    input: &str,
) -> (
    Source,
    saenvar_parser::ParseOutput,
    saenvar_sema::SemanticOutput,
) {
    let source = Source::from_bytes("safety-conformance", input.as_bytes().to_vec())
        .expect("valid UTF-8 source");
    let lexed = tokenize(&source);
    assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);
    let parsed = parse(&source, &lexed.tokens);
    assert!(parsed.failure.is_none(), "{:?}", parsed.failure);
    assert!(!parsed.has_errors(), "{:?}", parsed.diagnostics);
    let semantic = analyze(&source, &lexed, &parsed);
    (source, parsed, semantic)
}

fn assert_unresolved_call(input: &str, name: &str, expected_span: (usize, usize)) {
    let (source, _parsed, semantic) = run(input);
    assert!(!semantic.is_success());
    assert_eq!(semantic.diagnostics.len(), 1, "{:?}", semantic.diagnostics);

    let diagnostic = &semantic.diagnostics[0];
    assert_eq!(diagnostic.code.as_str(), "SAEN-SEM-002");
    assert_eq!(diagnostic.severity, Severity::Error);
    assert_eq!(
        (diagnostic.primary.start(), diagnostic.primary.end()),
        expected_span
    );
    assert_eq!(
        source.slice(diagnostic.primary).expect("valid source span"),
        name
    );
}

#[test]
fn core01_safe_003_rejects_unresolved_allocation_name() {
    assert_unresolved_call(
        "fn main() -> unit { let p = allocate(4); return; }",
        "allocate",
        (28, 36),
    );
}

#[test]
fn core01_safe_005_rejects_unresolved_assembly_name() {
    assert_unresolved_call("fn main() -> unit { asm(); return; }", "asm", (20, 23));
}

#[test]
fn allocate_and_asm_are_ordinary_names_when_declared() {
    let input = "fn asm() -> unit { return; } fn allocate(n: i32) -> i32 { return n; } fn main() -> i32 { asm(); return allocate(4); }";
    let (_source, _parsed, semantic) = run(input);
    assert!(
        semantic.is_success(),
        "declared ordinary functions were rejected: {:?}",
        semantic.diagnostics
    );
}
