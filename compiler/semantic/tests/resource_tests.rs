mod support;

use std::time::{Duration, Instant};

use saenvar_ast::{
    AstBuilder, Block, Expression, ExpressionKind, FunctionDecl, Identifier, Item, ItemKind,
    Statement, StatementKind, TypeRef,
};
use saenvar_lexer::{PrimitiveType, Source, tokenize};
use saenvar_parser::parse;
use saenvar_sema::{SemanticFailure, analyze};

use support::fixture;

#[test]
fn long_flat_expression_resolution_is_iterative_and_bounded() {
    let terms = 20_000;
    let mut input = String::with_capacity(terms * 2 + 40);
    input.push_str("fn f() -> i32 { return ");
    for index in 0..terms {
        if index != 0 {
            input.push('+');
        }
        input.push('1');
    }
    input.push_str("; }");
    let started = Instant::now();
    let fixture = fixture(&input);
    assert!(
        fixture.semantic.is_success(),
        "{:?}",
        fixture.semantic.failure
    );
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn semantic_diagnostic_limit_is_a_typed_failure() {
    let count = 10_001;
    let mut input = String::with_capacity(count * 16 + 32);
    input.push_str("fn f() -> unit { ");
    for _ in 0..count {
        input.push_str("missing();");
    }
    input.push_str("return; }");
    let fixture = fixture(&input);
    assert_eq!(
        fixture.semantic.failure,
        Some(SemanticFailure::DiagnosticLimit)
    );
    assert_eq!(fixture.semantic.diagnostics.len(), 10_000);
    assert!(!fixture.semantic.is_success());
}

#[test]
fn invalid_ast_child_id_is_rejected_before_resolution() {
    let input = "fn f() -> unit { return; }";
    let source = Source::from_bytes("invalid-ast", input.as_bytes().to_vec()).expect("source");
    let lex = tokenize(&source);
    let mut parsed = parse(&source, &lex.tokens);

    let whole = source.span(0, source.len()).expect("whole source span");
    let mut foreign_builder = AstBuilder::new(source.id());
    let _first = foreign_builder
        .push_expression(Expression {
            kind: ExpressionKind::IntegerLiteral,
            span: whole,
        })
        .expect("first foreign expression");
    let out_of_range = foreign_builder
        .push_expression(Expression {
            kind: ExpressionKind::IntegerLiteral,
            span: whole,
        })
        .expect("second foreign expression");

    let mut builder = AstBuilder::new(source.id());
    let expression = builder
        .push_expression(Expression {
            kind: ExpressionKind::Group(out_of_range),
            span: whole,
        })
        .expect("group expression");
    let statement = builder
        .push_statement(Statement {
            kind: StatementKind::Return(Some(expression)),
            span: whole,
        })
        .expect("return statement");
    let body = builder
        .push_block(Block {
            statements: vec![statement],
            span: whole,
        })
        .expect("function body");
    builder
        .push_item(Item {
            kind: ItemKind::Function(FunctionDecl {
                name: Identifier { span: whole },
                parameters: Vec::new(),
                result: TypeRef {
                    primitive: PrimitiveType::Unit,
                    span: whole,
                },
                body,
                span: whole,
            }),
            span: whole,
        })
        .expect("function item");
    let malformed = builder.finish(whole).expect("tree");
    parsed.tree = Some(malformed);
    let output = analyze(&source, &lex, &parsed);
    assert_eq!(output.failure, Some(SemanticFailure::InvalidAst));
    assert!(!output.is_success());
}

#[test]
fn orphan_ast_arena_entries_are_rejected() {
    let input = "fn f() -> unit { return; }";
    let source = Source::from_bytes("orphan-ast", input.as_bytes().to_vec()).expect("source");
    let lex = tokenize(&source);
    let mut parsed = parse(&source, &lex.tokens);
    let mut builder = AstBuilder::new(source.id());
    let whole = source.span(0, source.len()).expect("whole source span");
    let body = builder
        .push_block(Block {
            statements: Vec::new(),
            span: whole,
        })
        .expect("function body");
    builder
        .push_item(Item {
            kind: ItemKind::Function(FunctionDecl {
                name: Identifier { span: whole },
                parameters: Vec::new(),
                result: TypeRef {
                    primitive: PrimitiveType::Unit,
                    span: whole,
                },
                body,
                span: whole,
            }),
            span: whole,
        })
        .expect("function item");
    builder
        .push_expression(Expression {
            kind: ExpressionKind::IntegerLiteral,
            span: whole,
        })
        .expect("orphan expression");
    let tree = builder.finish(whole).expect("tree");
    parsed.tree = Some(tree);
    let output = analyze(&source, &lex, &parsed);
    assert_eq!(output.failure, Some(SemanticFailure::InvalidAst));
}

#[test]
fn recovered_error_nodes_are_rejected_even_without_parser_diagnostics() {
    let input = "fn f() -> unit { return; }";
    let source = Source::from_bytes("error-node-ast", input.as_bytes().to_vec()).expect("source");
    let lex = tokenize(&source);
    let mut parsed = parse(&source, &lex.tokens);
    let mut builder = AstBuilder::new(source.id());
    let whole = source.span(0, source.len()).expect("whole source span");
    let error_statement = builder
        .push_statement(Statement {
            kind: StatementKind::Error,
            span: whole,
        })
        .expect("error statement");
    let body = builder
        .push_block(Block {
            statements: vec![error_statement],
            span: whole,
        })
        .expect("body");
    builder
        .push_item(Item {
            kind: ItemKind::Function(FunctionDecl {
                name: Identifier { span: whole },
                parameters: Vec::new(),
                result: TypeRef {
                    primitive: PrimitiveType::Unit,
                    span: whole,
                },
                body,
                span: whole,
            }),
            span: whole,
        })
        .expect("function item");
    parsed.tree = Some(builder.finish(whole).expect("tree"));
    let output = analyze(&source, &lex, &parsed);
    assert_eq!(output.failure, Some(SemanticFailure::InvalidAst));
    assert!(!output.is_success());
}
