mod support;

use saenvar_ast::{ExpressionKind, ItemKind, StatementKind};
use saenvar_sema::{Namespace, ReferenceSite, ResolutionTarget, SymbolKind};

use support::{fixture, span_text};

#[test]
fn top_level_constants_and_functions_use_separate_namespaces() {
    let fixture = fixture(
        "const collide: i32 = 1; fn collide() -> unit { return; } fn main() -> unit { collide(); return; }",
    );
    assert!(
        fixture.semantic.is_success(),
        "{:?}",
        fixture.semantic.diagnostics
    );

    let same_name: Vec<_> = fixture
        .semantic
        .symbols
        .iter()
        .filter(|symbol| span_text(&fixture.source, symbol.name_span) == "collide")
        .collect();
    assert_eq!(same_name.len(), 2);
    assert_ne!(same_name[0].id, same_name[1].id);
    assert!(same_name.iter().any(|symbol| {
        symbol.kind == SymbolKind::Constant && symbol.namespace == Namespace::Value
    }));
    assert!(same_name.iter().any(|symbol| {
        symbol.kind == SymbolKind::Function && symbol.namespace == Namespace::Function
    }));

    let tree = fixture.parsed.tree.as_ref().expect("syntax tree");
    let ItemKind::Function(main) = &tree.items()[2].kind else {
        panic!("main function expected");
    };
    let body = tree.block(main.body).expect("body");
    let StatementKind::Call(call) = tree
        .statement(body.statements[0])
        .expect("call statement")
        .kind
    else {
        panic!("call statement expected");
    };
    assert!(matches!(
        tree.expression(call).map(|expression| &expression.kind),
        Some(ExpressionKind::Call { .. })
    ));
    let target = fixture
        .semantic
        .references
        .iter()
        .find(|reference| reference.site == ReferenceSite::DirectCallCallee(call))
        .expect("callee resolution");
    let ResolutionTarget::Resolved(symbol_id) = target.target else {
        panic!("call must resolve to function namespace");
    };
    assert_eq!(
        fixture.semantic.symbols[symbol_id.index()].kind,
        SymbolKind::Function
    );
}

#[test]
fn symbol_ids_are_deterministic_for_the_same_source_shape() {
    let first = fixture("fn f(x: i32) -> i32 { let y = x; return y; }");
    let second = fixture("fn f(x: i32) -> i32 { let y = x; return y; }");
    assert!(first.semantic.is_success());
    assert!(second.semantic.is_success());
    let first_ids: Vec<_> = first
        .semantic
        .symbols
        .iter()
        .map(|symbol| (symbol.id.index(), symbol.kind, symbol.namespace))
        .collect();
    let second_ids: Vec<_> = second
        .semantic
        .symbols
        .iter()
        .map(|symbol| (symbol.id.index(), symbol.kind, symbol.namespace))
        .collect();
    assert_eq!(first_ids, second_ids);
    assert!(first_ids.windows(2).all(|pair| pair[0].0 < pair[1].0));
}

#[test]
fn duplicate_function_names_share_one_function_namespace() {
    let fixture = fixture("fn f() -> unit { return; } fn f() -> unit { return; }");
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    assert_eq!(
        fixture.semantic.diagnostics[0].code.as_str(),
        "SAEN-SEM-001"
    );
    assert_eq!(
        fixture
            .semantic
            .symbols
            .iter()
            .filter(|symbol| symbol.kind == SymbolKind::Function)
            .count(),
        2
    );
    assert_eq!(
        fixture
            .semantic
            .symbols
            .iter()
            .filter(|symbol| symbol.kind == SymbolKind::Function && symbol.visible)
            .count(),
        1
    );
}

#[test]
fn duplicate_constants_share_one_value_namespace() {
    let fixture = fixture("const value: i32 = 1; const value: i32 = 2;");
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    assert_eq!(
        fixture.semantic.diagnostics[0].code.as_str(),
        "SAEN-SEM-001"
    );
    assert_eq!(
        fixture
            .semantic
            .symbols
            .iter()
            .filter(|symbol| symbol.kind == SymbolKind::Constant)
            .count(),
        2
    );
    assert_eq!(
        fixture
            .semantic
            .symbols
            .iter()
            .filter(|symbol| symbol.kind == SymbolKind::Constant && symbol.visible)
            .count(),
        1
    );
}
