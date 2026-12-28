use saenvar_ast::{BinaryOperator, ExpressionKind, ItemKind, StatementKind};
use saenvar_lexer::Source;
use saenvar_lexer::tokenize;
use saenvar_parser::{ParseFailure, parse};

fn parsed(input: &str) -> saenvar_parser::ParseOutput {
    let source = Source::from_bytes("parser-test", input.as_bytes().to_vec()).expect("source");
    let lexed = tokenize(&source);
    assert!(lexed.diagnostics.is_empty());
    parse(&source, &lexed.tokens)
}

fn function_body_statement(
    output: &saenvar_parser::ParseOutput,
    index: usize,
) -> saenvar_ast::StmtId {
    let tree = output.tree.as_ref().expect("tree");
    let ItemKind::Function(function) = &tree.items()[0].kind else {
        panic!("function item expected");
    };
    tree.block(function.body).expect("body").statements[index]
}

#[test]
fn parses_constants_parameters_bindings_assignment_calls_and_control_flow() {
    let input = "const LIMIT: i32 = 7; fn main(arg: i32) -> unit { let x = arg; var y: i32 = x; y = consume(y, ()); consume(y); if true { {} } else {} while false { continue; break; } return; }";
    let output = parsed(input);
    assert!(output.failure.is_none(), "{:?}", output.failure);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let tree = output.tree.expect("tree");
    assert_eq!(tree.items().len(), 2);
    assert!(matches!(tree.items()[0].kind, ItemKind::Constant(_)));
    let ItemKind::Function(function) = &tree.items()[1].kind else {
        panic!("function item expected");
    };
    assert_eq!(function.parameters.len(), 1);
    let body = tree.block(function.body).expect("function body");
    assert!(body.statements.iter().any(|id| matches!(
        tree.statement(*id).map(|statement| &statement.kind),
        Some(StatementKind::Binding { mutable: false, .. })
    )));
    assert!(body.statements.iter().any(|id| matches!(
        tree.statement(*id).map(|statement| &statement.kind),
        Some(StatementKind::Binding { mutable: true, .. })
    )));
    assert!(body.statements.iter().any(|id| matches!(
        tree.statement(*id).map(|statement| &statement.kind),
        Some(StatementKind::Assignment { .. })
    )));
    assert!(body.statements.iter().any(|id| matches!(
        tree.statement(*id).map(|statement| &statement.kind),
        Some(StatementKind::If {
            else_block: Some(_),
            ..
        })
    )));
    assert!(body.statements.iter().any(|id| matches!(
        tree.statement(*id).map(|statement| &statement.kind),
        Some(StatementKind::While { .. })
    )));
}

#[test]
fn multiplication_binds_tighter_than_addition_and_subtraction() {
    let output = parsed("fn f() -> i32 { return 1 + 2 * 3 - 4; }");
    assert!(!output.has_errors(), "{:?}", output.diagnostics);
    let tree = output.tree.as_ref().expect("tree");
    let return_id = function_body_statement(&output, 0);
    let StatementKind::Return(Some(root)) = tree.statement(return_id).expect("return").kind else {
        panic!("return expression expected");
    };
    let root = tree.expression(root).expect("root");
    let ExpressionKind::Binary {
        operator: BinaryOperator::Subtract,
        left,
        ..
    } = root.kind
    else {
        panic!("subtraction must be the root");
    };
    let left = tree.expression(left).expect("left");
    let ExpressionKind::Binary {
        operator: BinaryOperator::Add,
        right,
        ..
    } = left.kind
    else {
        panic!("addition must be the left child");
    };
    assert!(matches!(
        tree.expression(right).map(|expr| &expr.kind),
        Some(ExpressionKind::Binary {
            operator: BinaryOperator::Multiply,
            ..
        })
    ));
}

#[test]
fn additive_operators_are_left_associative_and_grouping_is_retained() {
    let output = parsed("fn f() -> i32 { return 10 - 3 - 2; }");
    let tree = output.tree.as_ref().expect("tree");
    let StatementKind::Return(Some(root)) = tree
        .statement(function_body_statement(&output, 0))
        .expect("return")
        .kind
    else {
        panic!("return expression expected");
    };
    let ExpressionKind::Binary {
        operator: BinaryOperator::Subtract,
        left,
        ..
    } = tree.expression(root).expect("root").kind
    else {
        panic!("left-associated subtraction expected");
    };
    assert!(matches!(
        tree.expression(left).map(|expr| &expr.kind),
        Some(ExpressionKind::Binary {
            operator: BinaryOperator::Subtract,
            ..
        })
    ));

    let grouped = parsed("fn f() -> i32 { return (1 + 2) * 3; }");
    assert!(!grouped.has_errors());
    let grouped_tree = grouped.tree.as_ref().expect("tree");
    let StatementKind::Return(Some(root)) = grouped_tree
        .statement(function_body_statement(&grouped, 0))
        .expect("return")
        .kind
    else {
        panic!("return expression expected");
    };
    let ExpressionKind::Binary {
        operator: BinaryOperator::Multiply,
        left,
        ..
    } = grouped_tree.expression(root).expect("root").kind
    else {
        panic!("multiplication expected");
    };
    assert!(matches!(
        grouped_tree.expression(left).map(|expr| &expr.kind),
        Some(ExpressionKind::Group(_))
    ));
}

#[test]
fn empty_parameter_argument_and_unit_forms_parse() {
    let output = parsed("fn f() -> unit { consume(); let value = (); return; }");
    assert!(!output.has_errors(), "{:?}", output.diagnostics);
    let tree = output.tree.as_ref().expect("tree");
    let ItemKind::Function(function) = &tree.items()[0].kind else {
        panic!("function expected");
    };
    assert!(function.parameters.is_empty());
    assert!(tree.expression_count() >= 2);
}

#[test]
fn parser_recovers_and_continues_with_later_function() {
    let output = parsed("fn bad() -> unit { let x: i32; } fn good() -> unit { return; }");
    assert!(output.failure.is_none());
    assert!(!output.diagnostics.is_empty());
    let tree = output.tree.as_ref().expect("recovered tree");
    assert_eq!(tree.items().len(), 2);
    assert!(matches!(tree.items()[1].kind, ItemKind::Function(_)));
    let ItemKind::Function(bad) = &tree.items()[0].kind else {
        panic!("recovered function retained");
    };
    let body = tree.block(bad.body).expect("bad body");
    assert!(matches!(
        tree.statement(body.statements[0])
            .map(|statement| &statement.kind),
        Some(StatementKind::Error)
    ));
}

#[test]
fn syntax_errors_without_semicolons_do_not_loop() {
    let output = parsed("fn f() -> unit { true; 1; return; }");
    assert!(output.failure.is_none());
    assert_eq!(output.diagnostics.len(), 2);
    let tree = output.tree.expect("tree");
    assert_eq!(tree.items().len(), 1);
}

#[test]
fn deeply_nested_groups_hit_a_typed_resource_limit() {
    let depth = saenvar_parser::MAX_PARSE_DEPTH + 1;
    let input = format!(
        "fn f() -> bool {{ return {}true{}; }}",
        "(".repeat(depth),
        ")".repeat(depth)
    );
    let output = parsed(&input);
    assert_eq!(output.failure, Some(ParseFailure::NestingLimit));
    assert!(output.tree.is_none());
}

#[test]
fn excessive_diagnostics_hit_the_documented_limit() {
    let mut input = String::from("fn f() -> unit {");
    for _ in 0..10_010 {
        input.push_str("true;");
    }
    input.push('}');
    let output = parsed(&input);
    assert_eq!(output.failure, Some(ParseFailure::DiagnosticLimit));
    assert!(output.diagnostics.len() <= saenvar_parser::MAX_PARSE_DIAGNOSTICS);
}

#[test]
fn all_expression_levels_follow_the_ebnf_precedence_order() {
    let output = parsed("fn f() -> bool { return !a || b && c == d < e + f * -g; }");
    assert!(!output.has_errors(), "{:?}", output.diagnostics);
    let tree = output.tree.as_ref().expect("tree");
    let StatementKind::Return(Some(root)) = tree
        .statement(function_body_statement(&output, 0))
        .expect("return")
        .kind
    else {
        panic!("return expression expected");
    };
    let ExpressionKind::Binary {
        operator: BinaryOperator::Or,
        left,
        right,
    } = tree.expression(root).expect("or root").kind
    else {
        panic!("logical OR must be the root");
    };
    assert!(matches!(
        tree.expression(left).map(|expr| &expr.kind),
        Some(ExpressionKind::Unary { .. })
    ));
    let ExpressionKind::Binary {
        operator: BinaryOperator::And,
        right: equality,
        ..
    } = tree.expression(right).expect("and child").kind
    else {
        panic!("logical AND must bind tighter than OR");
    };
    let ExpressionKind::Binary {
        operator: BinaryOperator::Equal,
        right: comparison,
        ..
    } = tree.expression(equality).expect("equality child").kind
    else {
        panic!("equality must bind tighter than AND");
    };
    let ExpressionKind::Binary {
        operator: BinaryOperator::Less,
        right: additive,
        ..
    } = tree.expression(comparison).expect("comparison child").kind
    else {
        panic!("relational must bind tighter than equality");
    };
    let ExpressionKind::Binary {
        operator: BinaryOperator::Add,
        right: multiplicative,
        ..
    } = tree.expression(additive).expect("additive child").kind
    else {
        panic!("addition must bind tighter than comparison");
    };
    assert!(matches!(
        tree.expression(multiplicative).map(|expr| &expr.kind),
        Some(ExpressionKind::Binary {
            operator: BinaryOperator::Multiply,
            right,
            ..
        }) if matches!(tree.expression(*right).map(|expr| &expr.kind), Some(ExpressionKind::Unary { .. }))
    ));
}

#[test]
fn comparison_then_equality_is_allowed_but_same_level_chains_are_rejected() {
    let valid = parsed("fn f() -> bool { return a < b == c; }");
    assert!(!valid.has_errors(), "{:?}", valid.diagnostics);
    let invalid = parsed("fn f() -> bool { return a == b == c; }");
    assert!(invalid.has_errors());
    assert_eq!(invalid.diagnostics.len(), 1);
    assert_eq!(invalid.diagnostics[0].code.as_str(), "SAEN-PAR-002");
}

#[test]
fn missing_top_level_semicolon_recovers_at_the_next_function() {
    let output = parsed("const A: i32 = 1 fn good() -> unit { return; }");
    assert!(output.failure.is_none());
    assert_eq!(output.diagnostics.len(), 1);
    let tree = output.tree.expect("tree");
    assert_eq!(tree.items().len(), 2);
    assert!(matches!(tree.items()[1].kind, ItemKind::Function(_)));
}

#[test]
fn return_without_expression_still_reports_only_a_missing_terminator() {
    let output = parsed("fn f() -> unit { return }");
    assert_eq!(output.diagnostics.len(), 1);
    assert_eq!(output.diagnostics[0].code.as_str(), "SAEN-PAR-001");
    assert_eq!(output.diagnostics[0].rule_id, "SR-SYN-003");
}

#[test]
fn parser_does_not_apply_semantic_loop_or_entrypoint_rules() {
    let output = parsed("fn main(value: i32) -> i32 { break; }");
    assert!(
        !output.has_errors(),
        "syntax-only parser rejected source: {:?}",
        output.diagnostics
    );
}

#[test]
fn trailing_parameter_and_argument_commas_are_rejected() {
    let output = parsed("fn f(x: i32,) -> unit { f(1,); }");
    assert!(output.failure.is_none());
    assert_eq!(output.diagnostics.len(), 2);
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code.as_str() == "SAEN-PAR-001")
    );
}

#[test]
fn nested_prefix_operators_are_preserved_in_the_ast() {
    let output = parsed("fn f() -> bool { return !-!true; }");
    assert!(!output.has_errors(), "{:?}", output.diagnostics);
    let tree = output.tree.as_ref().expect("tree");
    let StatementKind::Return(Some(root)) = tree
        .statement(function_body_statement(&output, 0))
        .expect("return")
        .kind
    else {
        panic!("return expression expected");
    };
    let ExpressionKind::Unary {
        operator: saenvar_ast::UnaryOperator::Not,
        operand,
    } = tree.expression(root).expect("outer prefix").kind
    else {
        panic!("outer not expected");
    };
    assert!(matches!(
        tree.expression(operand).map(|expr| &expr.kind),
        Some(ExpressionKind::Unary {
            operator: saenvar_ast::UnaryOperator::Negate,
            ..
        })
    ));
}

#[test]
fn parsed_node_spans_retain_the_input_source_identity() {
    let input = "fn f(x: i32) -> i32 { return x + 1; }";
    let source = Source::from_bytes("span-test", input.as_bytes().to_vec()).expect("source");
    let lexed = tokenize(&source);
    let output = parse(&source, &lexed.tokens);
    assert!(!output.has_errors());
    let tree = output.tree.expect("tree");
    assert_eq!(tree.span().source_id(), source.id());
    let ItemKind::Function(function) = &tree.items()[0].kind else {
        panic!("function expected");
    };
    assert_eq!(function.span.source_id(), source.id());
    assert_eq!(function.name.span.source_id(), source.id());
    assert_eq!(function.parameters[0].span.source_id(), source.id());
    let body = tree.block(function.body).expect("body");
    assert_eq!(body.span.source_id(), source.id());
    let StatementKind::Return(Some(expression)) =
        tree.statement(body.statements[0]).expect("statement").kind
    else {
        panic!("return expected");
    };
    let expression = tree.expression(expression).expect("expression");
    assert_eq!(expression.span.source_id(), source.id());
    assert!(source.slice(expression.span).is_ok());
}

#[test]
fn large_left_associative_chain_uses_flat_arenas() {
    let term_count = 20_000;
    let mut input = String::with_capacity(term_count * 2 + 32);
    input.push_str("fn f() -> i32 { return ");
    for index in 0..term_count {
        if index > 0 {
            input.push('+');
        }
        input.push('1');
    }
    input.push_str("; }");
    let started = std::time::Instant::now();
    let output = parsed(&input);
    let elapsed = started.elapsed();
    assert!(!output.has_errors(), "{:?}", output.diagnostics);
    assert!(elapsed < std::time::Duration::from_secs(5), "{elapsed:?}");
    assert_eq!(
        output.tree.expect("tree").expression_count(),
        term_count * 2 - 1
    );
}
