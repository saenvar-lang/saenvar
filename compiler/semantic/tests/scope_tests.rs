mod support;

use saenvar_ast::ItemKind;
use saenvar_sema::{DeclarationNode, ScopeOwner, SymbolKind};

use support::{fixture, span_text};

#[test]
fn shadow_initializer_and_outer_return_resolve_to_outer_symbol() {
    let fixture = fixture("fn main() -> i32 { let x: i32 = 1; { let x: i32 = x + 1; } return x; }");
    assert!(
        fixture.semantic.is_success(),
        "{:?}",
        fixture.semantic.diagnostics
    );
    let xs: Vec<_> = fixture
        .semantic
        .symbols
        .iter()
        .filter(|symbol| span_text(&fixture.source, symbol.name_span) == "x")
        .collect();
    assert_eq!(xs.len(), 2);
    assert_ne!(xs[0].id, xs[1].id);
    assert!(
        xs.iter()
            .all(|symbol| symbol.kind == SymbolKind::ImmutableBinding)
    );

    let outer = xs[0].id;
    assert!(matches!(
        xs[0].declaration,
        DeclarationNode::LocalBinding { .. }
    ));
    assert!(matches!(
        xs[1].declaration,
        DeclarationNode::LocalBinding { .. }
    ));

    let resolved_xs: Vec<_> = fixture
        .semantic
        .references
        .iter()
        .filter(|reference| span_text(&fixture.source, reference.name_span) == "x")
        .collect();
    assert_eq!(resolved_xs.len(), 2);
    assert!(
        resolved_xs.iter().all(|reference| {
            reference.target == saenvar_sema::ResolutionTarget::Resolved(outer)
        })
    );
}

#[test]
fn parameter_and_outer_function_block_are_one_duplicate_scope() {
    let fixture = fixture("fn f(x: i32) -> unit { let x: i32 = 1; return; }");
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    let diagnostic = &fixture.semantic.diagnostics[0];
    assert_eq!(diagnostic.code.as_str(), "SAEN-SEM-001");
    assert_eq!(span_text(&fixture.source, diagnostic.primary), "x");
    assert_eq!(diagnostic.secondary.len(), 1);
    assert_eq!(
        span_text(&fixture.source, diagnostic.secondary[0].span),
        "x"
    );
}

#[test]
fn nested_blocks_have_parent_scopes_and_do_not_leak_declarations() {
    let fixture = fixture("fn f() -> i32 { { let hidden: i32 = 1; } return hidden; }");
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    assert_eq!(
        fixture.semantic.diagnostics[0].code.as_str(),
        "SAEN-SEM-002"
    );

    let scopes = &fixture.semantic.scopes;
    let function_scope = scopes
        .iter()
        .find(|scope| matches!(scope.owner, ScopeOwner::Function { .. }))
        .expect("function scope");
    let nested_scope = scopes
        .iter()
        .find(|scope| matches!(scope.owner, ScopeOwner::Block(_)))
        .expect("nested block scope");
    assert_eq!(nested_scope.parent, Some(function_scope.id));
    assert_eq!(function_scope.parent, Some(scopes[0].id));

    let hidden = fixture
        .semantic
        .symbols
        .iter()
        .find(|symbol| span_text(&fixture.source, symbol.name_span) == "hidden")
        .expect("local symbol");
    assert_eq!(hidden.scope, nested_scope.id);
    assert!(matches!(
        hidden.declaration,
        DeclarationNode::LocalBinding { .. }
    ));
}

#[test]
fn function_and_local_symbols_retain_ast_origins() {
    let fixture = fixture("fn f() -> unit { let x = 1; return; }");
    assert!(fixture.semantic.is_success());
    let tree = fixture.parsed.tree.as_ref().expect("tree");
    let ItemKind::Function(function) = &tree.items()[0].kind else {
        panic!("function expected");
    };
    let body = tree.block(function.body).expect("body");
    let local_id = body.statements[0];
    assert!(fixture.semantic.symbols.iter().any(|symbol| {
        matches!(symbol.declaration, DeclarationNode::LocalBinding { statement } if statement == local_id)
    }));
}
