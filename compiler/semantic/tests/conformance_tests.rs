mod support;

use saenvar_ast::{ItemKind, StatementKind};
use saenvar_sema::{LoopTargetKind, ReferenceSite, ResolutionTarget};

use support::{fixture, span_text};

#[test]
fn core01_scope_001_rejects_use_after_nested_scope() {
    let input = "fn main() -> i32 { { let x: i32 = 1; } return x; }";
    let fixture = fixture(input);
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    let diagnostic = &fixture.semantic.diagnostics[0];
    assert_eq!(diagnostic.code.as_str(), "SAEN-SEM-002");
    let name = input.rfind('x').expect("reference offset");
    assert_eq!(
        (diagnostic.primary.start(), diagnostic.primary.end()),
        (name, name + 1)
    );
    assert!(!fixture.semantic.is_success());
}

#[test]
fn core01_scope_002_initializer_resolves_outer_shadowed_binding() {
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

    let references: Vec<_> = fixture
        .semantic
        .references
        .iter()
        .filter(|reference| span_text(&fixture.source, reference.name_span) == "x")
        .collect();
    assert_eq!(references.len(), 2);
    assert!(
        references
            .iter()
            .all(|reference| { reference.target == ResolutionTarget::Resolved(xs[0].id) })
    );
    assert!(
        references
            .iter()
            .any(|reference| { matches!(reference.site, ReferenceSite::ValueExpression(_)) })
    );
}

#[test]
fn core01_scope_003_reports_duplicate_and_unresolved_variants() {
    let duplicate_input = "fn main() -> unit { let x: i32 = 1; let x: i32 = 2; return; }";
    let duplicate = fixture(duplicate_input);
    assert_eq!(duplicate.semantic.diagnostics.len(), 1);
    let diagnostic = &duplicate.semantic.diagnostics[0];
    assert_eq!(diagnostic.code.as_str(), "SAEN-SEM-001");
    let first = duplicate_input.find("let x").expect("first declaration") + 4;
    let second = duplicate_input
        .rfind("let x")
        .expect("duplicate declaration")
        + 4;
    assert_eq!(
        (diagnostic.primary.start(), diagnostic.primary.end()),
        (second, second + 1)
    );
    assert_eq!(diagnostic.secondary.len(), 1);
    assert_eq!(
        (
            diagnostic.secondary[0].span.start(),
            diagnostic.secondary[0].span.end()
        ),
        (first, first + 1)
    );

    let missing_input = "fn main() -> i32 { return missing; }";
    let missing = fixture(missing_input);
    assert_eq!(missing.semantic.diagnostics.len(), 1);
    let diagnostic = &missing.semantic.diagnostics[0];
    assert_eq!(diagnostic.code.as_str(), "SAEN-SEM-002");
    let start = missing_input.find("missing").expect("name offset");
    assert_eq!(
        (diagnostic.primary.start(), diagnostic.primary.end()),
        (start, start + 7)
    );
}

#[test]
fn core01_fn_001_resolves_forward_and_mutual_calls() {
    let fixture = fixture(
        "fn main() -> i32 { return even(4); } fn even(n: i32) -> i32 { if n == 0 { return 1; } else { return odd(n - 1); } } fn odd(n: i32) -> i32 { if n == 0 { return 0; } else { return even(n - 1); } }",
    );
    assert!(
        fixture.semantic.is_success(),
        "{:?}",
        fixture.semantic.diagnostics
    );
    assert_eq!(fixture.semantic.functions.len(), 3);
    let call_resolutions: Vec<_> = fixture
        .semantic
        .references
        .iter()
        .filter(|reference| matches!(reference.site, ReferenceSite::DirectCallCallee(_)))
        .collect();
    assert_eq!(call_resolutions.len(), 3);
    for reference in call_resolutions {
        let callee = span_text(&fixture.source, reference.name_span);
        let expected = fixture
            .semantic
            .symbols
            .iter()
            .find(|symbol| {
                symbol.kind == saenvar_sema::SymbolKind::Function
                    && span_text(&fixture.source, symbol.name_span) == callee
            })
            .expect("function symbol for call");
        assert_eq!(reference.target, ResolutionTarget::Resolved(expected.id));
    }
}

#[test]
fn core01_fn_002_rejects_break_outside_loop_at_keyword_span() {
    let input = "fn main() -> unit { break; }";
    let fixture = fixture(input);
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    let diagnostic = &fixture.semantic.diagnostics[0];
    assert_eq!(diagnostic.code.as_str(), "SAEN-SEM-005");
    let start = input.find("break").expect("break offset");
    assert_eq!(
        (diagnostic.primary.start(), diagnostic.primary.end()),
        (start, start + 5)
    );
    assert_eq!(span_text(&fixture.source, diagnostic.primary), "break");
    assert_eq!(
        fixture.semantic.loop_targets[0].kind,
        LoopTargetKind::OutsideLoop
    );

    let tree = fixture.parsed.tree.as_ref().expect("syntax tree");
    let ItemKind::Function(function) = &tree.items()[0].kind else {
        panic!("function expected");
    };
    let body = tree.block(function.body).expect("body");
    assert!(matches!(
        tree.statement(body.statements[0])
            .map(|statement| &statement.kind),
        Some(StatementKind::Break)
    ));
}
