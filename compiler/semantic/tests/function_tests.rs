mod support;

use saenvar_ast::{ItemKind, StatementKind};
use saenvar_sema::{ResolutionTarget, SymbolKind};

use support::{fixture, span_text};

#[test]
fn forward_and_mutually_recursive_calls_resolve_after_signature_collection() {
    let input = "fn main() -> i32 { return even(4); } fn even(n: i32) -> i32 { if n == 0 { return 1; } else { return odd(n - 1); } } fn odd(n: i32) -> i32 { if n == 0 { return 0; } else { return even(n - 1); } }";
    let fixture = fixture(input);
    assert!(
        fixture.semantic.is_success(),
        "{:?}",
        fixture.semantic.diagnostics
    );
    assert_eq!(fixture.semantic.functions.len(), 3);
    let calls: Vec<_> = fixture
        .semantic
        .references
        .iter()
        .filter(|reference| {
            matches!(
                reference.site,
                saenvar_sema::ReferenceSite::DirectCallCallee(_)
            )
        })
        .collect();
    assert_eq!(calls.len(), 3);
    assert!(calls.iter().all(|reference| {
        matches!(reference.target, ResolutionTarget::Resolved(_))
            && fixture.semantic.symbols.iter().any(|symbol| {
                Some(symbol.id)
                    == match reference.target {
                        ResolutionTarget::Resolved(id) => Some(id),
                        _ => None,
                    }
                    && symbol.kind == SymbolKind::Function
            })
    }));
}

#[test]
fn direct_recursion_resolves_to_the_same_function_symbol() {
    let fixture =
        fixture("fn recur(n: i32) -> unit { if n == 0 { return; } else { recur(n - 1); } }");
    assert!(
        fixture.semantic.is_success(),
        "{:?}",
        fixture.semantic.diagnostics
    );
    let function = fixture
        .semantic
        .symbols
        .iter()
        .find(|symbol| {
            symbol.kind == SymbolKind::Function
                && span_text(&fixture.source, symbol.name_span) == "recur"
        })
        .expect("function symbol");
    let call = fixture
        .semantic
        .references
        .iter()
        .find(|reference| {
            matches!(
                reference.site,
                saenvar_sema::ReferenceSite::DirectCallCallee(_)
            )
        })
        .expect("recursive call");
    assert_eq!(call.target, ResolutionTarget::Resolved(function.id));
}

#[test]
fn duplicate_parameters_are_same_scope_duplicates() {
    let fixture = fixture("fn f(x: i32, x: i32) -> unit { return; }");
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    assert_eq!(
        fixture.semantic.diagnostics[0].code.as_str(),
        "SAEN-SEM-001"
    );
    assert_eq!(
        span_text(&fixture.source, fixture.semantic.diagnostics[0].primary),
        "x"
    );
}

#[test]
fn call_arity_and_argument_types_are_not_checked_in_this_phase() {
    let fixture = fixture(
        "fn takes_one(value: i32) -> i32 { return value; } fn main() -> unit { takes_one(); return; }",
    );
    assert!(
        fixture.semantic.is_success(),
        "{:?}",
        fixture.semantic.diagnostics
    );
    assert!(
        fixture
            .semantic
            .references
            .iter()
            .any(|reference| matches!(reference.target, ResolutionTarget::Resolved(_)))
    );
}

#[test]
fn ordinary_call_and_value_contexts_keep_separate_lookup_namespaces() {
    let fixture = fixture(
        "fn item() -> unit { return; } fn main() -> unit { let item: i32 = 1; item(); return; }",
    );
    assert!(
        fixture.semantic.is_success(),
        "{:?}",
        fixture.semantic.diagnostics
    );
    let call = fixture
        .semantic
        .references
        .iter()
        .find(|reference| {
            reference.namespace == saenvar_sema::Namespace::Function
                && span_text(&fixture.source, reference.name_span) == "item"
        })
        .expect("function call lookup");
    let ResolutionTarget::Resolved(id) = call.target else {
        panic!("function call should resolve");
    };
    assert_eq!(
        fixture.semantic.symbols[id.index()].kind,
        SymbolKind::Function
    );

    let tree = fixture.parsed.tree.as_ref().expect("tree");
    let ItemKind::Function(main) = &tree.items()[1].kind else {
        panic!("main function expected");
    };
    let body = tree.block(main.body).expect("body");
    assert!(matches!(
        tree.statement(body.statements[0])
            .map(|statement| &statement.kind),
        Some(StatementKind::Binding { .. })
    ));
}

#[test]
fn function_names_are_not_first_class_value_names() {
    let fixture = fixture(
        "fn worker() -> unit { return; } fn main() -> unit { let value = worker; return; }",
    );
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    assert_eq!(
        fixture.semantic.diagnostics[0].code.as_str(),
        "SAEN-SEM-002"
    );
    assert_eq!(
        span_text(&fixture.source, fixture.semantic.diagnostics[0].primary),
        "worker"
    );
}
