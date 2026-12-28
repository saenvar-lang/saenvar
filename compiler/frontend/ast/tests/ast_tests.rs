use saenvar_ast::{AstBuildError, AstBuilder, BinaryOperator, Block, Expression, ExpressionKind};
use saenvar_lexer::Source;

#[test]
fn builder_preserves_source_identity_and_typed_arena_ids() {
    let source = Source::from_bytes("ast", b"1".to_vec()).expect("source");
    let span = source.span(0, 1).expect("span");
    let mut builder = AstBuilder::new(source.id());
    let expression = builder
        .push_expression(Expression {
            kind: ExpressionKind::IntegerLiteral,
            span,
        })
        .expect("expression");
    assert_eq!(expression.index(), 0);
    assert_eq!(builder.expression_span(expression), Some(span));
    let tree = builder.finish(source.eof_span()).expect("tree");
    assert_eq!(tree.source_id(), source.id());
    assert_eq!(
        tree.expression(expression).map(|node| node.span),
        Some(span)
    );
}

#[test]
fn builder_rejects_nodes_from_another_source() {
    let source_a = Source::from_bytes("a", b"x".to_vec()).expect("source");
    let source_b = Source::from_bytes("b", b"x".to_vec()).expect("source");
    let wrong_span = source_b.span(0, 1).expect("span");
    let mut builder = AstBuilder::new(source_a.id());
    let result = builder.push_block(Block {
        statements: Vec::new(),
        span: wrong_span,
    });
    assert!(matches!(
        result,
        Err(AstBuildError::WrongSource { expected, actual })
            if expected == source_a.id() && actual == source_b.id()
    ));
}

#[test]
fn group_and_binary_nodes_keep_their_full_spans() {
    let source = Source::from_bytes("ast", b"(1 + 2)".to_vec()).expect("source");
    let full = source.span(0, 7).expect("span");
    let inner = source.span(1, 6).expect("span");
    let mut builder = AstBuilder::new(source.id());
    let one = builder
        .push_expression(Expression {
            kind: ExpressionKind::IntegerLiteral,
            span: source.span(1, 2).expect("span"),
        })
        .expect("one");
    let two = builder
        .push_expression(Expression {
            kind: ExpressionKind::IntegerLiteral,
            span: source.span(5, 6).expect("span"),
        })
        .expect("two");
    let sum = builder
        .push_expression(Expression {
            kind: ExpressionKind::Binary {
                operator: BinaryOperator::Add,
                left: one,
                right: two,
            },
            span: inner,
        })
        .expect("sum");
    let group = builder
        .push_expression(Expression {
            kind: ExpressionKind::Group(sum),
            span: full,
        })
        .expect("group");
    let tree = builder.finish(full).expect("tree");
    assert_eq!(tree.expression(group).map(|node| node.span), Some(full));
    assert!(matches!(
        tree.expression(sum).map(|node| &node.kind),
        Some(ExpressionKind::Binary {
            operator: BinaryOperator::Add,
            ..
        })
    ));
}

#[test]
fn read_only_arena_iterators_return_tree_local_ids() {
    let source = Source::from_bytes("ast", b"(1 + 2)".to_vec()).expect("source");
    let full = source.span(0, 7).expect("span");
    let mut builder = AstBuilder::new(source.id());
    let one = builder
        .push_expression(Expression {
            kind: ExpressionKind::IntegerLiteral,
            span: source.span(1, 2).expect("span"),
        })
        .expect("one");
    let two = builder
        .push_expression(Expression {
            kind: ExpressionKind::IntegerLiteral,
            span: source.span(5, 6).expect("span"),
        })
        .expect("two");
    let sum = builder
        .push_expression(Expression {
            kind: ExpressionKind::Binary {
                operator: BinaryOperator::Add,
                left: one,
                right: two,
            },
            span: source.span(1, 6).expect("span"),
        })
        .expect("sum");
    builder
        .push_expression(Expression {
            kind: ExpressionKind::Group(sum),
            span: full,
        })
        .expect("group");
    let tree = builder.finish(full).expect("tree");
    assert_eq!(tree.expressions().count(), tree.expression_count());
    assert_eq!(
        tree.expressions()
            .map(|(id, _)| id.index())
            .collect::<Vec<_>>(),
        vec![0, 1, 2, 3]
    );
    assert_eq!(tree.blocks().count(), tree.block_count());
    assert_eq!(tree.statements().count(), tree.statement_count());
}
