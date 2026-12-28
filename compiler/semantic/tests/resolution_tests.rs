mod support;

use saenvar_ast::{ItemKind, StatementKind};
use saenvar_lexer::{LexFailure, LexOutput, Source, tokenize};
use saenvar_parser::{ParseFailure, ParseOutput, parse};
use saenvar_sema::{ReferenceSite, ResolutionTarget, SemanticFailure, analyze};

use support::{fixture, span_text};

#[test]
fn assignment_targets_resolve_without_mutability_checks() {
    let fixture = fixture("fn main() -> unit { let x: i32 = 1; x = 2; missing(); return; }");
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    assert_eq!(
        fixture.semantic.diagnostics[0].code.as_str(),
        "SAEN-SEM-002"
    );
    let assignment = fixture
        .semantic
        .references
        .iter()
        .find(|reference| matches!(reference.site, ReferenceSite::AssignmentTarget(_)))
        .expect("assignment target resolution");
    assert!(matches!(assignment.target, ResolutionTarget::Resolved(_)));
    assert_eq!(
        span_text(&fixture.source, fixture.semantic.diagnostics[0].primary),
        "missing"
    );
}

#[test]
fn lexical_recovery_diagnostics_block_semantic_success() {
    let source = Source::from_bytes(
        "lexical-recovery",
        b"fn main() -> unit { @ return; }".to_vec(),
    )
    .expect("source");
    let lex = tokenize(&source);
    let parsed = parse(&source, &lex.tokens);
    assert!(parsed.diagnostics.is_empty());
    let output = analyze(&source, &lex, &parsed);
    assert_eq!(output.failure, Some(SemanticFailure::LexicalErrors));
    assert!(!output.is_success());
    assert_eq!(output.lexical_diagnostics.len(), 1);
    assert!(output.symbols.is_empty());
}

#[test]
fn syntax_errors_block_semantic_success_and_are_preserved() {
    let fixture = fixture("fn main() -> unit { let x: i32; return; }");
    assert!(fixture.parsed.has_errors());
    assert_eq!(
        fixture.semantic.failure,
        Some(SemanticFailure::SyntaxErrors)
    );
    assert_eq!(
        fixture.semantic.syntax_diagnostics,
        fixture.parsed.diagnostics
    );
    assert!(fixture.semantic.symbols.is_empty());
}

#[test]
fn parser_tree_from_another_source_is_rejected() {
    let first =
        Source::from_bytes("first", b"fn f() -> unit { return; }".to_vec()).expect("first source");
    let first_lex = tokenize(&first);
    let first_parse = parse(&first, &first_lex.tokens);
    let second = Source::from_bytes("second", b"fn f() -> unit { return; }".to_vec())
        .expect("second source");
    let second_lex = tokenize(&second);
    let output = analyze(&second, &second_lex, &first_parse);
    assert_eq!(
        output.failure,
        Some(SemanticFailure::SourceIdentityMismatch)
    );
    assert!(!output.is_success());
}

#[test]
fn incomplete_lex_output_cannot_reach_semantic_analysis() {
    let source = Source::from_bytes("incomplete-lex", b"fn f() -> unit { return; }".to_vec())
        .expect("source");
    let lex = LexOutput::default();
    let parsed_lex = tokenize(&source);
    let parsed = parse(&source, &parsed_lex.tokens);
    let output = analyze(&source, &lex, &parsed);
    assert_eq!(output.failure, Some(SemanticFailure::InvalidLexOutput));
    assert!(!output.is_success());
}

#[test]
fn lexer_and_parser_fatal_failures_are_preserved() {
    let source =
        Source::from_bytes("fatal-stage", b"fn f() -> unit { return; }".to_vec()).expect("source");
    let parsed = parse(&source, &tokenize(&source).tokens);
    let lex = LexOutput {
        tokens: Vec::new(),
        diagnostics: Vec::new(),
        failure: Some(LexFailure::TokenLimit { limit: 17 }),
    };
    let output = analyze(&source, &lex, &parsed);
    assert_eq!(
        output.failure,
        Some(SemanticFailure::LexingFailed(LexFailure::TokenLimit {
            limit: 17
        }))
    );

    let lex = tokenize(&source);
    let fatal_parse = ParseOutput {
        tree: None,
        diagnostics: Vec::new(),
        failure: Some(ParseFailure::TokenLimit),
    };
    let output = analyze(&source, &lex, &fatal_parse);
    assert_eq!(
        output.failure,
        Some(SemanticFailure::ParsingFailed(ParseFailure::TokenLimit))
    );
}

#[test]
fn invalid_utf8_source_cannot_reach_semantic_analysis() {
    let source = Source::from_bytes("invalid-utf8", vec![0xff]).expect("source");
    let lex = tokenize(&source);
    let parsed = parse(&source, &lex.tokens);
    let output = analyze(&source, &lex, &parsed);
    assert_eq!(output.failure, Some(SemanticFailure::InvalidSource));
    assert!(!output.lexical_diagnostics.is_empty());
    assert!(!output.is_success());
}

#[test]
fn names_in_constant_initializers_see_only_earlier_constants() {
    let fixture = fixture(
        "const FIRST: i32 = SECOND; const SECOND: i32 = 1; fn f() -> i32 { return SECOND; }",
    );
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    assert_eq!(
        fixture.semantic.diagnostics[0].code.as_str(),
        "SAEN-SEM-002"
    );
    assert_eq!(
        span_text(&fixture.source, fixture.semantic.diagnostics[0].primary),
        "SECOND"
    );

    let tree = fixture.parsed.tree.as_ref().expect("tree");
    let ItemKind::Function(function) = &tree.items()[2].kind else {
        panic!("function expected");
    };
    let body = tree.block(function.body).expect("body");
    let StatementKind::Return(Some(expression)) =
        tree.statement(body.statements[0]).expect("return").kind
    else {
        panic!("return expression expected");
    };
    assert!(fixture.semantic.references.iter().any(|reference| {
        reference.site == ReferenceSite::ValueExpression(expression)
            && matches!(reference.target, ResolutionTarget::Resolved(_))
    }));
}

#[test]
fn constant_calls_are_explicitly_deferred_to_unapproved_type_rules() {
    let fixture = fixture("const X: i32 = value(); fn value() -> i32 { return 1; }");
    assert_eq!(
        fixture.semantic.status,
        saenvar_sema::AnalysisStatus::Incomplete
    );
    assert!(!fixture.semantic.is_success());
    assert!(fixture.semantic.diagnostics.is_empty());
    assert!(fixture.semantic.references.iter().any(|reference| {
        matches!(
            reference.target,
            ResolutionTarget::Deferred(saenvar_sema::DeferredReason::ConstantInitializerCall)
        )
    }));
}
